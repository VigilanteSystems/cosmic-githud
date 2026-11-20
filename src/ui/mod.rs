//! Applet state and window router.
//!
//! Manages the transparent layer-shell desktop HUD, the StatusNotifierItem (SNI) tray,
//! and the floating centered preferences window.

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::path::PathBuf;

use cosmic::app::{Core, Task};
use cosmic::cctk::sctk::shell::wlr_layer::{Anchor, KeyboardInteractivity, Layer};
use cosmic::iced::core::window;
use cosmic::iced::runtime::platform_specific::wayland::layer_surface::{
    IcedMargin, SctkLayerSurfaceSettings,
};
use cosmic::iced::runtime::platform_specific::wayland::CornerRadius;
use cosmic::iced::window::Id;
use cosmic::surface::action::{app_layer_shell, destroy_layer_shell, LiveSettings};
use cosmic::Element;

use crate::config::{load_config, save_config, APP_ID};
use crate::git_backend::watcher::RepoWatcher;
use crate::git_backend::{spawn_repo_pipeline, RepoUpdate};
use crate::ipc::{cleanup_settings_socket, cleanup_socket, spawn_ipc_listener, IpcCommand};
use crate::model::{
    color_to_hex, color_to_hsv, hsv_to_hex, parse_hex_color, split_ttl, unix_now, BubbleSize,
    DagLayout, GitHudConfig, HudPosition, WatchedRepo,
};

pub mod hud_view;
pub mod settings;

/// Terminate this instance cleanly and clear IPC sockets.
///
/// Single-instance enforcement already guarantees only one primary process
/// (via the bound Unix socket), so no broad `pkill` is needed. A name-based
/// `pkill` would also match unrelated processes (shells, editors) whose
/// command line merely mentions the app name.
pub fn terminate_all_instances() {
    cleanup_socket();
    cleanup_settings_socket();
    std::process::exit(0);
}

/// Open a URL in the user's default browser.
fn open_url(url: &str) {
    if std::process::Command::new("xdg-open")
        .arg(url)
        .spawn()
        .is_err()
    {
        let _ = std::process::Command::new("gio")
            .args(["open", url])
            .spawn();
    }
}

/// Initialization flags passed from `main` to `Application::init`.
#[derive(Default, Debug)]
pub struct AppFlags {
    pub listener: Option<std::os::unix::net::UnixListener>,
    pub open_settings_on_start: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorTarget {
    Repo(usize),
    RepoBg(usize),
    HudBg,
}

pub struct GitHudApp {
    pub core: Core,
    pub popup_id: Option<Id>,
    pub hud_surface_id: Option<Id>,
    pub settings_window_id: Option<Id>,
    pub config: GitHudConfig,
    pub repos_data: HashMap<PathBuf, DagLayout>,
    pub last_activity: HashMap<PathBuf, i64>,
    pub active_repo_idx: usize,
    pub picker_hue: f32,
    pub picker_sat: f32,
    pub picker_val: f32,
    pub picker_hex: String,
    pub watchers: Vec<RepoWatcher>,
    pub update_tx: tokio::sync::mpsc::Sender<RepoUpdate>,
    pub active_color_target: Option<ColorTarget>,
    pub autostart_enabled: bool,
}

#[derive(Clone, Debug)]
pub enum Message {
    PopupClosed(Id),
    CloseSettings,
    OpenSettingsWindow,
    SettingsOpened(Id),
    Surface(cosmic::surface::Action<Message>),
    RepoUpdated(RepoUpdate),
    ToggleHud(usize, bool),
    SelectRepo(usize),
    PickFolder,
    FolderPicked(Option<PathBuf>),
    AddRepo(PathBuf),
    RemoveRepo(usize),
    SetHudPosition(HudPosition),
    SetBubbleSize(BubbleSize),
    SetBubbleAgeShrink(bool),
    SetHudShowRepoName(bool),
    ToggleAutostart(bool),
    SetRepoColor(usize, Option<String>),
    SetRepoTtl(Option<u64>),
    SetTtlHours(u64),
    SetTtlMinutes(u64),
    SetTtlSeconds(u64),
    OpenColorPicker(ColorTarget),
    CloseColorPicker,
    SetPickerHue(f32),
    SetPickerSv(f32, f32),
    SetPickerHex(String),
    SetPickerOpacity(f32),
    SelectPickerSwatch(String),
    ApplyPicker,
    OpenUrl(String),
    Ipc(IpcCommand),
    Tick,
    QuitApp,
}

pub const RIM_MARGIN: i32 = 8;

/// Map [`HudPosition`] enum to Wayland layer-shell anchor and screen margins.
#[must_use]
pub fn position_to_layer_settings(position: HudPosition) -> (Anchor, IcedMargin) {
    match position {
        HudPosition::TopRight => (
            Anchor::TOP | Anchor::RIGHT,
            IcedMargin {
                top: RIM_MARGIN,
                right: RIM_MARGIN,
                bottom: 0,
                left: 0,
            },
        ),
        HudPosition::TopLeft => (
            Anchor::TOP | Anchor::LEFT,
            IcedMargin {
                top: RIM_MARGIN,
                right: 0,
                bottom: 0,
                left: RIM_MARGIN,
            },
        ),
        HudPosition::BottomRight => (
            Anchor::BOTTOM | Anchor::RIGHT,
            IcedMargin {
                top: 0,
                right: RIM_MARGIN,
                bottom: RIM_MARGIN,
                left: 0,
            },
        ),
        HudPosition::BottomLeft => (
            Anchor::BOTTOM | Anchor::LEFT,
            IcedMargin {
                top: 0,
                right: 0,
                bottom: RIM_MARGIN,
                left: RIM_MARGIN,
            },
        ),
        HudPosition::CenterLeft => (
            Anchor::LEFT,
            IcedMargin {
                top: 0,
                right: 0,
                bottom: 0,
                left: RIM_MARGIN,
            },
        ),
        HudPosition::CenterRight => (
            Anchor::RIGHT,
            IcedMargin {
                top: 0,
                right: RIM_MARGIN,
                bottom: 0,
                left: 0,
            },
        ),
        HudPosition::TopCenter => (
            Anchor::TOP,
            IcedMargin {
                top: RIM_MARGIN,
                right: 0,
                bottom: 0,
                left: 0,
            },
        ),
        HudPosition::BottomCenter => (
            Anchor::BOTTOM,
            IcedMargin {
                top: 0,
                right: 0,
                bottom: RIM_MARGIN,
                left: 0,
            },
        ),
        HudPosition::Center => (
            Anchor::empty(),
            IcedMargin {
                top: 0,
                right: 0,
                bottom: 0,
                left: 0,
            },
        ),
    }
}

/// Layer-shell live settings for the HUD.
///
/// Blur stays off. The surface is a click-through overlay, not a window, so
/// COSMIC window-background frosting must not paint a rectangle behind the
/// bubbles. `Some(false)` is reapplied on theme updates.
#[must_use]
pub fn hud_live_settings() -> LiveSettings {
    LiveSettings {
        corners: Some(CornerRadius {
            top_left: 0,
            top_right: 0,
            bottom_left: 0,
            bottom_right: 0,
        }),
        blur: Some(false),
        ..Default::default()
    }
}

/// Helper to create or recreate the layer-shell HUD surface task.
pub fn create_hud_surface_task() -> Task<Message> {
    let hud_action = app_layer_shell::<GitHudApp>(
        |_| hud_live_settings(),
        move |state: &mut GitHudApp| {
            let id = Id::unique();
            state.hud_surface_id = Some(id);
            let (anchor, margin) = position_to_layer_settings(state.config.position);
            let (width, height) = hud_view::hud_surface_size(state.config.bubble_size.scale());
            SctkLayerSurfaceSettings {
                id,
                layer: Layer::Top,
                keyboard_interactivity: KeyboardInteractivity::None,
                input_zone: Some(Vec::new()), // Empty input region = click-through
                anchor,
                namespace: "git-hud".to_string(),
                margin,
                size: Some((Some(width), Some(height))),
                ..Default::default()
            }
        },
        Some(Box::new(|state: &GitHudApp| {
            Element::from(hud_view::view_hud(state)).map(cosmic::Action::App)
        })),
    );
    cosmic::task::message(cosmic::Action::Surface(hud_action))
}

impl GitHudApp {
    /// Recompute the picker hex string from its HSV state.
    fn sync_picker_hex(&mut self) {
        self.picker_hex = hsv_to_hex(self.picker_hue, self.picker_sat, self.picker_val);
    }

    #[must_use]
    pub fn has_any_dirty_repo(&self) -> bool {
        self.repos_data
            .values()
            .any(|layout| layout.has_uncommitted_changes)
    }

    /// Destroy and recreate the layer-shell HUD surface.
    fn recreate_hud_surface(&mut self) -> Task<Message> {
        if let Some(old_id) = self.hud_surface_id.take() {
            let destroy_task =
                cosmic::task::message(cosmic::Action::Surface(destroy_layer_shell(old_id)));
            let create_task = create_hud_surface_task();
            cosmic::task::batch([destroy_task, create_task])
        } else {
            Task::none()
        }
    }

    /// Open or focus the floating centered settings window.
    ///
    /// Registered through libcosmic so blur and corner radius follow the
    /// desktop window-transparency setting. The window itself is transparent
    /// so the theme's translucent background can composite.
    pub fn open_settings_window(&mut self) -> Task<Message> {
        if let Some(id) = self.settings_window_id {
            return cosmic::iced::window::gain_focus(id);
        }

        let (id, action) = cosmic::surface::action::app_window::<GitHudApp>(
            |_| LiveSettings::default(),
            |_| cosmic::iced::window::Settings {
                position: cosmic::iced::window::Position::Centered,
                size: cosmic::iced::Size::new(680.0, 720.0),
                min_size: Some(cosmic::iced::Size::new(500.0, 360.0)),
                decorations: false,
                exit_on_close_request: false,
                resizable: true,
                transparent: true,
                ..Default::default()
            },
            Some(Box::new(|state: &GitHudApp| {
                Element::from(settings_window_shell(state)).map(cosmic::Action::App)
            })),
        );

        self.settings_window_id = Some(id);
        cosmic::task::message(cosmic::Action::Surface(action))
    }
}

/// Header plus settings body. One `WindowBackground` so the theme's
/// translucent or solid window fill is a single layer.
fn settings_window_shell(app: &GitHudApp) -> Element<'_, Message> {
    let focused = app
        .core
        .focused_window()
        .is_some_and(|id| Some(id) == app.settings_window_id);

    let header = cosmic::widget::header_bar()
        .title("Cosmic GitHUD")
        .on_close(Message::CloseSettings)
        .focused(focused);

    cosmic::widget::container(cosmic::widget::column![
        header,
        settings::view_settings_window(app)
    ])
    .class(cosmic::theme::Container::WindowBackground)
    .width(cosmic::iced::Length::Fill)
    .height(cosmic::iced::Length::Fill)
    .into()
}

impl cosmic::Application for GitHudApp {
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = AppFlags;
    type Message = Message;
    const APP_ID: &'static str = APP_ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, flags: Self::Flags) -> (Self, Task<Message>) {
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
                    color: None,
                    bg_color: None,
                    bg_opacity: None,
                });
                let _ = save_config(&config);
            }
        }

        let (update_tx, update_rx) = tokio::sync::mpsc::channel::<RepoUpdate>(32);

        let mut app = GitHudApp {
            core,
            popup_id: None,
            hud_surface_id: None,
            settings_window_id: None,
            config,
            repos_data: HashMap::new(),
            last_activity: HashMap::new(),
            active_repo_idx: 0,
            picker_hue: 0.0,
            picker_sat: 1.0,
            picker_val: 1.0,
            picker_hex: String::new(),
            watchers: Vec::new(),
            update_tx: update_tx.clone(),
            active_color_target: None,
            autostart_enabled: crate::autostart::is_autostart_enabled(),
        };

        // Spawn Freedesktop StatusNotifierItem (SNI) tray on D-Bus
        crate::tray::spawn_tray();

        // Spawn watcher pipelines for configured repos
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

        let (ipc_tx, ipc_rx) = tokio::sync::mpsc::channel::<IpcCommand>(8);
        if let Some(listener) = flags.listener {
            let _ = spawn_ipc_listener(listener, ipc_tx);
        }

        let ipc_task: Task<Message> = cosmic::task::stream(cosmic::iced::futures::stream::unfold(
            ipc_rx,
            |mut rx: tokio::sync::mpsc::Receiver<IpcCommand>| async move {
                let cmd = rx.recv().await?;
                Some((Message::Ipc(cmd), rx))
            },
        ));

        let (signal_tx, signal_rx) = tokio::sync::mpsc::channel::<()>(1);
        tokio::spawn(async move {
            use tokio::signal::unix::{signal, SignalKind};
            let mut sigterm = signal(SignalKind::terminate()).ok();
            let mut sigint = signal(SignalKind::interrupt()).ok();
            tokio::select! {
                () = async {
                    if let Some(term) = &mut sigterm {
                        let _ = term.recv().await;
                    } else {
                        std::future::pending::<()>().await;
                    }
                } => {},
                () = async {
                    if let Some(int) = &mut sigint {
                        let _ = int.recv().await;
                    } else {
                        std::future::pending::<()>().await;
                    }
                } => {},
            }
            let _ = signal_tx.send(()).await;
        });

        let signal_task: Task<Message> =
            cosmic::task::stream(cosmic::iced::futures::stream::unfold(
                signal_rx,
                |mut rx: tokio::sync::mpsc::Receiver<()>| async move {
                    rx.recv().await?;
                    Some((Message::QuitApp, rx))
                },
            ));

        let hud_task = create_hud_surface_task();

        let settings_task = if flags.open_settings_on_start {
            app.open_settings_window()
        } else {
            Task::none()
        };

        let combined_task =
            cosmic::task::batch([stream_task, signal_task, ipc_task, hud_task, settings_task]);

        (app, combined_task)
    }

    fn on_close_requested(&self, id: window::Id) -> Option<Message> {
        if self.settings_window_id == Some(id) {
            Some(Message::CloseSettings)
        } else {
            Some(Message::PopupClosed(id))
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::CloseSettings => {
                if let Some(id) = self.settings_window_id.take() {
                    return cosmic::iced::window::close(id);
                }
            }
            Message::OpenSettingsWindow => {
                return self.open_settings_window();
            }
            Message::SettingsOpened(id) => {
                self.settings_window_id = Some(id);
            }
            Message::PopupClosed(id) => {
                if self.popup_id == Some(id) {
                    self.popup_id = None;
                }
            }
            Message::Surface(action) => {
                return cosmic::task::message(cosmic::Action::Surface(action));
            }
            Message::RepoUpdated(update) => {
                if !update.is_initial {
                    self.last_activity
                        .insert(update.repo_path.clone(), unix_now());
                } else if let Some(first_node) = update.layout.nodes.first() {
                    if first_node.commit.timestamp > 0 {
                        self.last_activity
                            .insert(update.repo_path.clone(), first_node.commit.timestamp);
                    }
                }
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
            Message::PickFolder => {
                return cosmic::task::future(async {
                    let folder = rfd::AsyncFileDialog::new()
                        .set_title("Select Git Repository Directory")
                        .pick_folder()
                        .await;
                    Message::FolderPicked(folder.map(|h| h.path().to_path_buf()))
                });
            }
            Message::FolderPicked(Some(path)) => {
                if !self.config.repos.iter().any(|r| r.path == path) {
                    let name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("repo")
                        .to_string();
                    self.config.repos.push(WatchedRepo {
                        name,
                        path: path.clone(),
                        show_on_hud: true,
                        color: None,
                        bg_color: None,
                        bg_opacity: None,
                    });
                    let _ = save_config(&self.config);

                    if let Ok(watcher) = spawn_repo_pipeline(
                        path,
                        self.config.max_commits_hud,
                        self.update_tx.clone(),
                    ) {
                        self.watchers.push(watcher);
                    }
                }
            }
            Message::FolderPicked(None) => {}
            Message::SetHudPosition(pos) => {
                self.config.position = pos;
                let _ = save_config(&self.config);
                return self.recreate_hud_surface();
            }
            Message::SetBubbleSize(size) => {
                self.config.bubble_size = size;
                let _ = save_config(&self.config);
                return self.recreate_hud_surface();
            }
            Message::SetBubbleAgeShrink(enabled) => {
                self.config.bubble_age_shrink = enabled;
                let _ = save_config(&self.config);
            }
            Message::SetHudShowRepoName(enabled) => {
                self.config.hud_show_repo_name = enabled;
                let _ = save_config(&self.config);
            }
            Message::ToggleAutostart(enabled) => {
                let _ = crate::autostart::set_autostart_enabled(enabled);
                self.autostart_enabled = crate::autostart::is_autostart_enabled();
            }
            Message::SetRepoColor(idx, color) => {
                if let Some(repo) = self.config.repos.get_mut(idx) {
                    repo.color = color;
                    let _ = save_config(&self.config);
                }
            }
            Message::SetRepoTtl(ttl) => {
                self.config.hud_repo_ttl_secs = ttl;
                let _ = save_config(&self.config);
            }
            Message::SetTtlHours(hours) => {
                let (_, m, s) = split_ttl(self.config.hud_repo_ttl_secs);
                let total = hours * 3_600 + m * 60 + s;
                self.config.hud_repo_ttl_secs = if total == 0 { None } else { Some(total) };
                let _ = save_config(&self.config);
            }
            Message::SetTtlMinutes(minutes) => {
                let (h, _, s) = split_ttl(self.config.hud_repo_ttl_secs);
                let total = h * 3_600 + minutes * 60 + s;
                self.config.hud_repo_ttl_secs = if total == 0 { None } else { Some(total) };
                let _ = save_config(&self.config);
            }
            Message::SetTtlSeconds(seconds) => {
                let (h, m, _) = split_ttl(self.config.hud_repo_ttl_secs);
                let total = h * 3_600 + m * 60 + seconds;
                self.config.hud_repo_ttl_secs = if total == 0 { None } else { Some(total) };
                let _ = save_config(&self.config);
            }
            Message::OpenColorPicker(target) => {
                // Clicking the trigger while the picker is open closes it.
                if self.active_color_target == Some(target) {
                    self.active_color_target = None;
                } else {
                    let current_hex = match target {
                        ColorTarget::Repo(idx) => self
                            .config
                            .repos
                            .get(idx)
                            .and_then(|r| r.color.clone())
                            .unwrap_or_else(|| "#4ade80".to_string()),
                        ColorTarget::RepoBg(idx) => self
                            .config
                            .repos
                            .get(idx)
                            .and_then(|r| r.bg_color.clone())
                            .or_else(|| self.config.hud_bg_color.clone())
                            .unwrap_or_else(|| "#14141e".to_string()),
                        ColorTarget::HudBg => self
                            .config
                            .hud_bg_color
                            .clone()
                            .unwrap_or_else(|| "#14141e".to_string()),
                    };
                    let color = parse_hex_color(&current_hex)
                        .unwrap_or(cosmic::iced::Color::from_rgb8(0x14, 0x14, 0x1e));
                    let (h, s, v) = color_to_hsv(color);
                    self.picker_hue = h;
                    self.picker_sat = s;
                    self.picker_val = v;
                    self.picker_hex = color_to_hex(color);
                    self.active_color_target = Some(target);
                }
            }
            Message::SetPickerHue(hue) => {
                self.picker_hue = hue;
                self.sync_picker_hex();
            }
            Message::SetPickerSv(sat, val) => {
                self.picker_sat = sat.clamp(0.0, 1.0);
                self.picker_val = val.clamp(0.0, 1.0);
                self.sync_picker_hex();
            }
            Message::SetPickerHex(input) => {
                self.picker_hex = input.clone();
                if let Some(color) = parse_hex_color(&input) {
                    let (h, s, v) = color_to_hsv(color);
                    self.picker_hue = h;
                    self.picker_sat = s;
                    self.picker_val = v;
                }
            }
            Message::SelectPickerSwatch(hex) => {
                self.picker_hex = hex.clone();
                if let Some(color) = parse_hex_color(&hex) {
                    let (h, s, v) = color_to_hsv(color);
                    self.picker_hue = h;
                    self.picker_sat = s;
                    self.picker_val = v;
                }
            }
            Message::SetPickerOpacity(opacity) => {
                let opacity = opacity.clamp(0.0, 1.0);
                match self.active_color_target {
                    Some(ColorTarget::HudBg) => {
                        self.config.hud_bg_opacity = Some(opacity);
                    }
                    Some(ColorTarget::RepoBg(idx)) => {
                        if let Some(repo) = self.config.repos.get_mut(idx) {
                            repo.bg_opacity = Some(opacity);
                        }
                    }
                    _ => {}
                }
                let _ = save_config(&self.config);
            }
            Message::ApplyPicker => {
                if let Some(color) = parse_hex_color(&self.picker_hex) {
                    let hex = color_to_hex(color);
                    match self.active_color_target {
                        Some(ColorTarget::Repo(idx)) => {
                            if let Some(repo) = self.config.repos.get_mut(idx) {
                                repo.color = Some(hex);
                            }
                        }
                        Some(ColorTarget::RepoBg(idx)) => {
                            if let Some(repo) = self.config.repos.get_mut(idx) {
                                repo.bg_color = Some(hex);
                            }
                        }
                        Some(ColorTarget::HudBg) => {
                            self.config.hud_bg_color = Some(hex);
                        }
                        None => {}
                    }
                    let _ = save_config(&self.config);
                }
                self.active_color_target = None;
            }
            Message::OpenUrl(url) => {
                open_url(&url);
            }
            Message::CloseColorPicker => {
                self.active_color_target = None;
            }
            Message::AddRepo(path) => {
                if !self.config.repos.iter().any(|r| r.path == path) {
                    let name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("repo")
                        .to_string();
                    self.config.repos.push(WatchedRepo {
                        name,
                        path: path.clone(),
                        show_on_hud: true,
                        color: None,
                        bg_color: None,
                        bg_opacity: None,
                    });
                    let _ = save_config(&self.config);

                    if let Ok(watcher) = spawn_repo_pipeline(
                        path,
                        self.config.max_commits_hud,
                        self.update_tx.clone(),
                    ) {
                        self.watchers.push(watcher);
                    }
                }
            }
            Message::RemoveRepo(idx) => {
                if idx < self.config.repos.len() {
                    let removed = self.config.repos.remove(idx);
                    self.repos_data.remove(&removed.path);
                    self.last_activity.remove(&removed.path);
                    if idx < self.watchers.len() {
                        self.watchers.remove(idx);
                    }
                    let _ = save_config(&self.config);
                    if self.active_repo_idx >= self.config.repos.len()
                        && !self.config.repos.is_empty()
                    {
                        self.active_repo_idx = self.config.repos.len() - 1;
                    }
                }
            }
            Message::Ipc(cmd) => match cmd {
                IpcCommand::ShowSettings => {
                    return self.open_settings_window();
                }
                IpcCommand::ToggleSettings => {
                    if let Some(id) = self.settings_window_id.take() {
                        return cosmic::iced::window::close(id);
                    }
                    return self.open_settings_window();
                }
                IpcCommand::ToggleHud => {
                    if let Some(old_id) = self.hud_surface_id.take() {
                        return cosmic::task::message(cosmic::Action::Surface(
                            destroy_layer_shell(old_id),
                        ));
                    }
                    return create_hud_surface_task();
                }
                IpcCommand::ReloadConfig => {
                    let new_config = load_config();
                    let surface_changed = new_config.position != self.config.position
                        || new_config.bubble_size != self.config.bubble_size;
                    self.config = new_config;
                    if surface_changed {
                        return self.recreate_hud_surface();
                    }
                }
                IpcCommand::Quit => {
                    return self.update(Message::QuitApp);
                }
                IpcCommand::Ping => {}
            },
            Message::Tick => {}
            Message::QuitApp => {
                terminate_all_instances();
            }
        }
        Task::none()
    }

    fn subscription(&self) -> cosmic::iced::Subscription<Self::Message> {
        cosmic::iced::time::every(std::time::Duration::from_secs(1)).map(|_| Message::Tick)
    }

    fn view(&self) -> Element<'_, Message> {
        // Fallback for root applet context; no un-decorated floating icon button rendered.
        cosmic::widget::text("").into()
    }

    fn view_window(&self, id: window::Id) -> Element<'_, Message> {
        if Some(id) == self.hud_surface_id {
            hud_view::view_hud(self)
        } else if Some(id) == self.settings_window_id {
            settings_window_shell(self)
        } else {
            cosmic::widget::text("").into()
        }
    }
}

impl Drop for GitHudApp {
    fn drop(&mut self) {
        cleanup_socket();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_all_hud_positions_to_layer_shell_anchors() {
        let (top_right, margin_tr) = position_to_layer_settings(HudPosition::TopRight);
        assert!(top_right.contains(Anchor::TOP));
        assert!(top_right.contains(Anchor::RIGHT));
        assert_eq!(margin_tr.top, RIM_MARGIN);
        assert_eq!(margin_tr.right, RIM_MARGIN);

        let (top_left, margin_tl) = position_to_layer_settings(HudPosition::TopLeft);
        assert!(top_left.contains(Anchor::TOP));
        assert!(top_left.contains(Anchor::LEFT));
        assert_eq!(margin_tl.top, RIM_MARGIN);
        assert_eq!(margin_tl.left, RIM_MARGIN);

        let (bottom_right, margin_br) = position_to_layer_settings(HudPosition::BottomRight);
        assert!(bottom_right.contains(Anchor::BOTTOM));
        assert!(bottom_right.contains(Anchor::RIGHT));
        assert_eq!(margin_br.bottom, RIM_MARGIN);
        assert_eq!(margin_br.right, RIM_MARGIN);

        let (bottom_left, margin_bl) = position_to_layer_settings(HudPosition::BottomLeft);
        assert!(bottom_left.contains(Anchor::BOTTOM));
        assert!(bottom_left.contains(Anchor::LEFT));
        assert_eq!(margin_bl.bottom, RIM_MARGIN);
        assert_eq!(margin_bl.left, RIM_MARGIN);

        let (center_left, margin_cl) = position_to_layer_settings(HudPosition::CenterLeft);
        assert_eq!(center_left, Anchor::LEFT);
        assert_eq!(margin_cl.left, RIM_MARGIN);

        let live = hud_live_settings();
        assert_eq!(live.blur, Some(false));
        assert_eq!(live.corners.map(|c| c.top_left), Some(0));

        let (center_right, margin_cr) = position_to_layer_settings(HudPosition::CenterRight);
        assert_eq!(center_right, Anchor::RIGHT);
        assert_eq!(margin_cr.right, RIM_MARGIN);

        let (top_center, margin_tc) = position_to_layer_settings(HudPosition::TopCenter);
        assert_eq!(top_center, Anchor::TOP);
        assert_eq!(margin_tc.top, RIM_MARGIN);

        let (bottom_center, margin_bc) = position_to_layer_settings(HudPosition::BottomCenter);
        assert_eq!(bottom_center, Anchor::BOTTOM);
        assert_eq!(margin_bc.bottom, RIM_MARGIN);

        let (center, margin_c) = position_to_layer_settings(HudPosition::Center);
        assert_eq!(center, Anchor::empty());
        assert_eq!(margin_c.top, 0);
        assert_eq!(margin_c.right, 0);
    }
}
