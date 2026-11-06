//! Applet state and the three-way window router.
//!
//! Task 3 routes `core.main_window_id()` to the panel icon and `popup_id`
//! to the popup. Task 5 adds the layer-shell HUD id.

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Instant;

use cosmic::app::{Core, Task};
use cosmic::cctk::sctk::shell::wlr_layer::{Anchor, KeyboardInteractivity, Layer};
use cosmic::iced::core::window;
use cosmic::iced::runtime::platform_specific::wayland::layer_surface::{
    IcedMargin, SctkLayerSurfaceSettings,
};
use cosmic::iced::window::Id;
use cosmic::iced::Rectangle;
use cosmic::surface::action::{app_layer_shell, app_popup, destroy_popup, LiveSettings};
use cosmic::Element;

use crate::config::{load_config, save_config, APP_ID};
use crate::git_backend::watcher::RepoWatcher;
use crate::git_backend::{spawn_repo_pipeline, RepoUpdate};
use crate::model::{DagLayout, GitHudConfig, WatchedRepo};

pub mod graph_canvas;
pub mod hud_view;
pub mod popup_view;

pub struct GitHudApp {
    pub core: Core,
    pub popup_id: Option<Id>,
    pub hud_surface_id: Option<Id>,
    pub config: GitHudConfig,
    pub repos_data: HashMap<PathBuf, DagLayout>,
    pub last_activity: HashMap<PathBuf, Instant>,
    pub active_repo_idx: usize,
    pub watchers: Vec<RepoWatcher>,
}

#[derive(Clone, Debug)]
pub enum Message {
    PopupClosed(Id),
    Surface(cosmic::surface::Action<Message>),
    RepoUpdated(RepoUpdate),
    ToggleHud(usize, bool),
    SelectRepo(usize),
    AddRepo(PathBuf),
    RemoveRepo(usize),
}

impl GitHudApp {
    #[must_use]
    pub fn has_any_dirty_repo(&self) -> bool {
        self.repos_data
            .values()
            .any(|layout| layout.has_uncommitted_changes)
    }
}

impl cosmic::Application for GitHudApp {
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = APP_ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Message>) {
        let mut config = load_config();

        // If config is completely empty, automatically register current directory
        if config.repos.is_empty() {
            if let Ok(current_dir) = std::env::current_dir() {
                let name = current_dir
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("current")
                    .to_string();
                config.repos.push(WatchedRepo {
                    name,
                    path: current_dir,
                    show_on_hud: true,
                });
                let _ = save_config(&config);
            }
        }

        let mut app = GitHudApp {
            core,
            popup_id: None,
            hud_surface_id: None,
            config,
            repos_data: HashMap::new(),
            last_activity: HashMap::new(),
            active_repo_idx: 0,
            watchers: Vec::new(),
        };

        // Spawn watcher pipelines for configured repos
        let (update_tx, update_rx) = tokio::sync::mpsc::channel::<RepoUpdate>(32);
        for repo in &app.config.repos {
            if let Ok(watcher) = spawn_repo_pipeline(
                repo.path.clone(),
                app.config.max_commits_hud,
                update_tx.clone(),
            ) {
                app.watchers.push(watcher);
            }
        }

        let stream_task: Task<Message> =
            cosmic::task::stream(cosmic::iced::futures::stream::unfold(
                update_rx,
                |mut rx: tokio::sync::mpsc::Receiver<RepoUpdate>| async move {
                    let update = rx.recv().await?;
                    Some((Message::RepoUpdated(update), rx))
                },
            ));

        // Create the transparent, click-through desktop HUD surface on Layer::Bottom
        let hud_action = app_layer_shell::<GitHudApp>(
            |_| LiveSettings::default(),
            move |state: &mut GitHudApp| {
                let id = Id::unique();
                state.hud_surface_id = Some(id);
                SctkLayerSurfaceSettings {
                    id,
                    layer: Layer::Bottom,
                    keyboard_interactivity: KeyboardInteractivity::None,
                    input_zone: Some(Vec::new()), // Empty input region = click-through
                    anchor: Anchor::TOP | Anchor::RIGHT,
                    namespace: "git-hud".to_string(),
                    margin: IcedMargin {
                        top: 36,
                        right: 20,
                        ..Default::default()
                    },
                    ..Default::default()
                }
            },
            Some(Box::new(|state: &GitHudApp| {
                Element::from(hud_view::view_hud(state)).map(cosmic::Action::App)
            })),
        );
        let hud_task = cosmic::task::message(cosmic::Action::Surface(hud_action));

        let combined_task = cosmic::task::batch([stream_task, hud_task]);

        (app, combined_task)
    }

    fn on_close_requested(&self, id: window::Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::PopupClosed(id) => {
                if self.popup_id == Some(id) {
                    self.popup_id = None;
                }
            }
            Message::Surface(action) => {
                return cosmic::task::message(cosmic::Action::Surface(action));
            }
            Message::RepoUpdated(update) => {
                self.last_activity
                    .insert(update.repo_path.clone(), Instant::now());
                self.repos_data.insert(update.repo_path, update.layout);
            }
            Message::ToggleHud(idx, enabled) => {
                if let Some(repo) = self.config.repos.get_mut(idx) {
                    repo.show_on_hud = enabled;
                    let _ = save_config(&self.config);
                }
            }
            Message::SelectRepo(idx) => {
                if idx < self.config.repos.len() {
                    self.active_repo_idx = idx;
                }
            }
            Message::AddRepo(path) => {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("repo")
                    .to_string();
                self.config.repos.push(WatchedRepo {
                    name,
                    path,
                    show_on_hud: true,
                });
                let _ = save_config(&self.config);
            }
            Message::RemoveRepo(idx) => {
                if idx < self.config.repos.len() {
                    let removed = self.config.repos.remove(idx);
                    self.repos_data.remove(&removed.path);
                    self.last_activity.remove(&removed.path);
                    let _ = save_config(&self.config);
                    if self.active_repo_idx >= self.config.repos.len()
                        && !self.config.repos.is_empty()
                    {
                        self.active_repo_idx = self.config.repos.len() - 1;
                    }
                }
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let have_popup = self.popup_id;
        let is_dirty = self.has_any_dirty_repo();

        let icon_btn = self
            .core
            .applet
            .icon_button("vcs-branch-symbolic")
            .on_press_with_rectangle(move |offset, bounds| {
                if let Some(id) = have_popup {
                    Message::Surface(destroy_popup(id))
                } else {
                    Message::Surface(app_popup::<GitHudApp>(
                        |_| Default::default(),
                        move |state: &mut GitHudApp| {
                            let new_id = Id::unique();
                            state.popup_id = Some(new_id);
                            let mut popup_settings = state.core.applet.get_popup_settings(
                                state.core.main_window_id().unwrap(),
                                new_id,
                                None,
                                None,
                                None,
                            );
                            popup_settings.positioner.anchor_rect = Rectangle {
                                x: (bounds.x - offset.x) as i32,
                                y: (bounds.y - offset.y) as i32,
                                width: bounds.width as i32,
                                height: bounds.height as i32,
                            };
                            popup_settings
                        },
                        Some(Box::new(|state: &GitHudApp| popup_view::view_popup(state))),
                    ))
                }
            });

        let applet_elem: Element<Message> = if is_dirty {
            cosmic::widget::row![icon_btn, cosmic::widget::text("●").size(10)]
                .align_y(cosmic::iced::Alignment::Center)
                .into()
        } else {
            Element::from(icon_btn)
        };

        Element::from(self.core.applet.applet_tooltip::<Message>(
            applet_elem,
            "Git HUD",
            self.popup_id.is_some(),
            Message::Surface,
            None,
        ))
    }

    fn view_window(&self, id: window::Id) -> Element<'_, Message> {
        if Some(id) == self.hud_surface_id {
            hud_view::view_hud(self)
        } else {
            cosmic::widget::text("Git HUD").into()
        }
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}
