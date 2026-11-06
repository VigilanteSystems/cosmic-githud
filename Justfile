prefix := env_var_or_default("prefix", home_directory() / ".local")
bindir := prefix / "bin"
datadir := prefix / "share"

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

# Install binary, desktop entry, and icon to user environment
install: build
    install -Dm755 target/release/cosmic-applet-git-hud {{bindir}}/cosmic-applet-git-hud
    install -Dm644 resources/com.system76.CosmicAppletGitHud.desktop {{datadir}}/applications/com.system76.CosmicAppletGitHud.desktop
    install -Dm644 resources/com.system76.CosmicAppletGitHud.svg {{datadir}}/icons/hicolor/scalable/apps/com.system76.CosmicAppletGitHud.svg

# Uninstall files from user environment
uninstall:
    rm -f {{bindir}}/cosmic-applet-git-hud
    rm -f {{datadir}}/applications/com.system76.CosmicAppletGitHud.desktop
    rm -f {{datadir}}/icons/hicolor/scalable/apps/com.system76.CosmicAppletGitHud.svg
