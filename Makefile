prefix ?= $(HOME)/.local
bindir = $(prefix)/bin
datadir = $(prefix)/share

all: build

build:
	cargo build --release

check:
	cargo clippy --all-targets -- -D warnings
	cargo fmt --check

test:
	cargo test

install: build
	install -Dm755 target/release/cosmic-applet-git-hud $(DESTDIR)$(bindir)/cosmic-applet-git-hud
	install -Dm644 resources/com.system76.CosmicAppletGitHud.desktop $(DESTDIR)$(datadir)/applications/com.system76.CosmicAppletGitHud.desktop
	install -Dm644 resources/com.system76.CosmicAppletGitHud.svg $(DESTDIR)$(datadir)/icons/hicolor/scalable/apps/com.system76.CosmicAppletGitHud.svg

uninstall:
	rm -f $(DESTDIR)$(bindir)/cosmic-applet-git-hud
	rm -f $(DESTDIR)$(datadir)/applications/com.system76.CosmicAppletGitHud.desktop
	rm -f $(DESTDIR)$(datadir)/icons/hicolor/scalable/apps/com.system76.CosmicAppletGitHud.svg

.PHONY: all build check test install uninstall
