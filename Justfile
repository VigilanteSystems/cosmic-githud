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
    systemctl --user disable --now cosmic-applet-git-hud 2>/dev/null || true
    rm -f "{{home_directory()}}/.config/systemd/user/cosmic-applet-git-hud.service"
    rm -f "{{home_directory()}}/.config/autostart/cosmic-applet-git-hud.desktop"
    systemctl --user daemon-reload 2>/dev/null || true
    rm -f {{bindir}}/cosmic-applet-git-hud
    rm -f {{datadir}}/applications/com.system76.CosmicAppletGitHud.desktop
    rm -f {{datadir}}/applications/de.vigilantesystems.GitHUD.desktop
    rm -f {{icondir}}/scalable/apps/com.system76.CosmicAppletGitHud.png
    rm -f {{icondir}}/scalable/apps/com.system76.CosmicAppletGitHud-symbolic.png
    rm -f {{icondir}}/symbolic/apps/com.system76.CosmicAppletGitHud-symbolic.png
    rm -f {{icondir}}/scalable/apps/de.vigilantesystems.GitHUD.png
    rm -f {{icondir}}/scalable/apps/de.vigilantesystems.GitHUD-symbolic.png
    rm -f {{icondir}}/symbolic/apps/de.vigilantesystems.GitHUD-symbolic.png
    for size in 16x16 22x22 24x24 32x32 48x48 64x64 128x128 256x256 512x512 1024x1024; do rm -f "{{icondir}}/$size/apps/com.system76.CosmicAppletGitHud.png" "{{icondir}}/$size/apps/de.vigilantesystems.GitHUD.png"; done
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
