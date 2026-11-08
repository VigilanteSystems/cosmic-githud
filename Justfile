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
    install -Dm755 target/release/cosmic-applet-git-hud {{bindir}}/cosmic-applet-git-hud
    install -Dm644 resources/com.system76.CosmicAppletGitHud.desktop {{datadir}}/applications/com.system76.CosmicAppletGitHud.desktop
    install -Dm644 resources/com.system76.CosmicAppletGitHud.png {{icondir}}/scalable/apps/com.system76.CosmicAppletGitHud.png
    install -Dm644 resources/com.system76.CosmicAppletGitHud-symbolic.png {{icondir}}/symbolic/apps/com.system76.CosmicAppletGitHud-symbolic.png
    for size in 16x16 22x22 24x24 32x32 48x48 64x64 128x128 256x256 512x512 1024x1024; do install -Dm644 "resources/icons/hicolor/$size/apps/com.system76.CosmicAppletGitHud.png" "{{icondir}}/$size/apps/com.system76.CosmicAppletGitHud.png"; done

# Uninstall files from user environment
uninstall:
    rm -f {{bindir}}/cosmic-applet-git-hud
    rm -f {{datadir}}/applications/com.system76.CosmicAppletGitHud.desktop
    rm -f {{icondir}}/scalable/apps/com.system76.CosmicAppletGitHud.png
    rm -f {{icondir}}/symbolic/apps/com.system76.CosmicAppletGitHud-symbolic.png
    for size in 16x16 22x22 24x24 32x32 48x48 64x64 128x128 256x256 512x512 1024x1024; do rm -f "{{icondir}}/$size/apps/com.system76.CosmicAppletGitHud.png"; done
