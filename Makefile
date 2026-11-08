prefix ?= $(HOME)/.local
bindir = $(prefix)/bin
datadir = $(prefix)/share
icondir = $(datadir)/icons/hicolor
ICON_SIZES = 16x16 22x22 24x24 32x32 48x48 64x64 128x128 256x256 512x512 1024x1024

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
	install -Dm644 resources/com.system76.CosmicAppletGitHud.png $(DESTDIR)$(icondir)/scalable/apps/com.system76.CosmicAppletGitHud.png
	install -Dm644 resources/com.system76.CosmicAppletGitHud-symbolic.png $(DESTDIR)$(icondir)/symbolic/apps/com.system76.CosmicAppletGitHud-symbolic.png
	for size in $(ICON_SIZES); do \
		install -Dm644 resources/icons/hicolor/$$size/apps/com.system76.CosmicAppletGitHud.png \
			$(DESTDIR)$(icondir)/$$size/apps/com.system76.CosmicAppletGitHud.png; \
	done

uninstall:
	rm -f $(DESTDIR)$(bindir)/cosmic-applet-git-hud
	rm -f $(DESTDIR)$(datadir)/applications/com.system76.CosmicAppletGitHud.desktop
	rm -f $(DESTDIR)$(icondir)/scalable/apps/com.system76.CosmicAppletGitHud.png
	rm -f $(DESTDIR)$(icondir)/symbolic/apps/com.system76.CosmicAppletGitHud-symbolic.png
	for size in $(ICON_SIZES); do \
		rm -f $(DESTDIR)$(icondir)/$$size/apps/com.system76.CosmicAppletGitHud.png; \
	done

.PHONY: all build check test install uninstall
