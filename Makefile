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
	@# Stop the pre-rename daemon on a live install. Skip when DESTDIR stages a package.
	@if [ -z "$(DESTDIR)" ]; then \
		systemctl --user disable --now cosmic-applet-git-hud 2>/dev/null || true; \
		rm -f "$(HOME)/.config/systemd/user/cosmic-applet-git-hud.service"; \
		rm -f "$(HOME)/.config/autostart/cosmic-applet-git-hud.desktop"; \
		systemctl --user daemon-reload 2>/dev/null || true; \
	fi
	rm -f $(DESTDIR)$(bindir)/cosmic-applet-git-hud
	rm -f $(DESTDIR)$(datadir)/applications/com.system76.CosmicAppletGitHud.desktop
	rm -f $(DESTDIR)$(datadir)/applications/de.vigilantesystems.GitHUD.desktop
	rm -f $(DESTDIR)$(icondir)/scalable/apps/com.system76.CosmicAppletGitHud.png
	rm -f $(DESTDIR)$(icondir)/scalable/apps/com.system76.CosmicAppletGitHud-symbolic.png
	rm -f $(DESTDIR)$(icondir)/symbolic/apps/com.system76.CosmicAppletGitHud-symbolic.png
	rm -f $(DESTDIR)$(icondir)/scalable/apps/de.vigilantesystems.GitHUD.png
	rm -f $(DESTDIR)$(icondir)/scalable/apps/de.vigilantesystems.GitHUD-symbolic.png
	rm -f $(DESTDIR)$(icondir)/symbolic/apps/de.vigilantesystems.GitHUD-symbolic.png
	for size in $(ICON_SIZES); do \
		rm -f $(DESTDIR)$(icondir)/$$size/apps/com.system76.CosmicAppletGitHud.png; \
		rm -f $(DESTDIR)$(icondir)/$$size/apps/de.vigilantesystems.GitHUD.png; \
	done
	install -Dm755 target/release/cosmic-githud $(DESTDIR)$(bindir)/cosmic-githud
	install -Dm644 resources/de.vigilantesystems.cosmic-githud.desktop $(DESTDIR)$(datadir)/applications/de.vigilantesystems.cosmic-githud.desktop
	install -Dm644 resources/de.vigilantesystems.cosmic-githud.png $(DESTDIR)$(icondir)/scalable/apps/de.vigilantesystems.cosmic-githud.png
	install -Dm644 resources/de.vigilantesystems.cosmic-githud-symbolic.png $(DESTDIR)$(icondir)/symbolic/apps/de.vigilantesystems.cosmic-githud-symbolic.png
	for size in $(ICON_SIZES); do \
		install -Dm644 resources/icons/hicolor/$$size/apps/de.vigilantesystems.cosmic-githud.png \
			$(DESTDIR)$(icondir)/$$size/apps/de.vigilantesystems.cosmic-githud.png; \
	done

uninstall:
	rm -f $(DESTDIR)$(bindir)/cosmic-githud
	rm -f $(DESTDIR)$(datadir)/applications/de.vigilantesystems.cosmic-githud.desktop
	rm -f $(DESTDIR)$(icondir)/scalable/apps/de.vigilantesystems.cosmic-githud.png
	rm -f $(DESTDIR)$(icondir)/symbolic/apps/de.vigilantesystems.cosmic-githud-symbolic.png
	for size in $(ICON_SIZES); do \
		rm -f $(DESTDIR)$(icondir)/$$size/apps/de.vigilantesystems.cosmic-githud.png; \
	done

.PHONY: all build check test install uninstall
