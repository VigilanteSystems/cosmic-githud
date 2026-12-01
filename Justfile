prefix := env_var_or_default("prefix", home_directory() / ".local")
bindir := prefix / "bin"
datadir := prefix / "share"
icondir := datadir / "icons" / "hicolor"

# Default recipe: build release binary
default: build

# Build release binary
build:
    cargo build --release

# Run clippy and format check
check:
    cargo clippy --all-targets -- -D warnings
    cargo fmt --check

# Run full test suite
test:
    cargo test

# Install binary, desktop entry, and icons to user environment
install: build
    install -Dm755 target/release/cosmic-githud {{bindir}}/cosmic-githud
    install -Dm644 resources/de.vigilantesystems.cosmic-githud.desktop {{datadir}}/applications/de.vigilantesystems.cosmic-githud.desktop
    install -Dm644 resources/de.vigilantesystems.cosmic-githud.png {{icondir}}/scalable/apps/de.vigilantesystems.cosmic-githud.png
    install -Dm644 resources/de.vigilantesystems.cosmic-githud-symbolic.png {{icondir}}/symbolic/apps/de.vigilantesystems.cosmic-githud-symbolic.png
    for size in 16x16 22x22 24x24 32x32 48x48 64x64 128x128 256x256 512x512 1024x1024; do install -Dm644 "resources/icons/hicolor/$size/apps/de.vigilantesystems.cosmic-githud.png" "{{icondir}}/$size/apps/de.vigilantesystems.cosmic-githud.png"; done

# Uninstall files from user environment
uninstall:
    rm -f {{bindir}}/cosmic-githud
    rm -f {{datadir}}/applications/de.vigilantesystems.cosmic-githud.desktop
    rm -f {{icondir}}/scalable/apps/de.vigilantesystems.cosmic-githud.png
    rm -f {{icondir}}/symbolic/apps/de.vigilantesystems.cosmic-githud-symbolic.png
    for size in 16x16 22x22 24x24 32x32 48x48 64x64 128x128 256x256 512x512 1024x1024; do rm -f "{{icondir}}/$size/apps/de.vigilantesystems.cosmic-githud.png"; done
