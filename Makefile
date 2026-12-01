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
