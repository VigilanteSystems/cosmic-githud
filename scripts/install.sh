#!/usr/bin/env bash
# Production installer for cosmic-applet-git-hud
# Supports local source builds, pre-built CDN tarballs, and user/system installs.

set -euo pipefail

PREFIX="${HOME}/.local"
BIN_DIR="${PREFIX}/bin"
APP_DIR="${PREFIX}/share/applications"
ICON_DIR="${PREFIX}/share/icons/hicolor/scalable/apps"
UNINSTALL=false

print_usage() {
    cat <<EOF
Usage: $(basename "$0") [OPTIONS]

Options:
  --user        Install to user directory ($HOME/.local) [default]
  --system      Install system-wide (/usr/local, requires sudo)
  --uninstall   Remove installed files and desktop shortcuts
  -h, --help    Show this help message
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --user)
            PREFIX="${HOME}/.local"
            BIN_DIR="${PREFIX}/bin"
            APP_DIR="${PREFIX}/share/applications"
            ICON_DIR="${PREFIX}/share/icons/hicolor/scalable/apps"
            shift
            ;;
        --system)
            PREFIX="/usr/local"
            BIN_DIR="${PREFIX}/bin"
            APP_DIR="${PREFIX}/share/applications"
            ICON_DIR="${PREFIX}/share/icons/hicolor/scalable/apps"
            shift
            ;;
        --uninstall)
            UNINSTALL=true
            shift
            ;;
        -h|--help)
            print_usage
            exit 0
            ;;
        *)
            echo "Unknown option: $1" >&2
            print_usage
            exit 1
            ;;
    esac
done

PANEL_WINGS_FILE="${HOME}/.config/cosmic/com.system76.CosmicPanel.Panel/v1/plugins_wings"

if [[ "$UNINSTALL" == true ]]; then
    echo "==> Uninstalling cosmic-applet-git-hud from ${PREFIX}..."
    rm -f "${BIN_DIR}/cosmic-applet-git-hud"
    rm -f "${APP_DIR}/com.system76.CosmicAppletGitHud.desktop"
    rm -f "${ICON_DIR}/com.system76.CosmicAppletGitHud.svg"
    rm -f "${ICON_DIR}/com.system76.CosmicAppletGitHud-symbolic.svg"

    if [[ -f "${PANEL_WINGS_FILE}" ]]; then
        sed -i '/"com.system76.CosmicAppletGitHud",/d' "${PANEL_WINGS_FILE}" || true
    fi

    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database "${APP_DIR}" 2>/dev/null || true
    fi
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -q "${PREFIX}/share/icons/hicolor" 2>/dev/null || true
    fi

    echo "==> Successfully uninstalled."
    exit 0
fi

echo "==> Installing cosmic-applet-git-hud to ${PREFIX}..."

mkdir -p "${BIN_DIR}" "${APP_DIR}" "${ICON_DIR}"

# Locate source directory
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"

# Check if release binary exists, build if in source tree without binary
BINARY_PATH="${ROOT_DIR}/target/release/cosmic-applet-git-hud"
if [[ ! -f "${BINARY_PATH}" ]]; then
    if [[ -f "${ROOT_DIR}/Cargo.toml" ]] && command -v cargo >/dev/null 2>&1; then
        echo "==> Building release binary with cargo..."
        (cd "${ROOT_DIR}" && cargo build --release)
    else
        echo "Error: Release binary not found at ${BINARY_PATH}" >&2
        exit 1
    fi
fi

# Install binary
echo "==> Installing executable to ${BIN_DIR}/cosmic-applet-git-hud..."
install -m 755 "${BINARY_PATH}" "${BIN_DIR}/cosmic-applet-git-hud"

# Install full-color and symbolic icons
if [[ -f "${ROOT_DIR}/resources/com.system76.CosmicAppletGitHud.svg" ]]; then
    echo "==> Installing full-color icon to ${ICON_DIR}..."
    install -m 644 "${ROOT_DIR}/resources/com.system76.CosmicAppletGitHud.svg" "${ICON_DIR}/com.system76.CosmicAppletGitHud.svg"
fi

if [[ -f "${ROOT_DIR}/resources/com.system76.CosmicAppletGitHud-symbolic.svg" ]]; then
    echo "==> Installing symbolic icon to ${ICON_DIR}..."
    install -m 644 "${ROOT_DIR}/resources/com.system76.CosmicAppletGitHud-symbolic.svg" "${ICON_DIR}/com.system76.CosmicAppletGitHud-symbolic.svg"
    # Also install to Flatpak export icons if present (ensures cosmic-panel sees icon in its XDG_DATA_DIRS)
    FLATPAK_ICON_DIR="${HOME}/.local/share/flatpak/exports/share/icons/hicolor/scalable/apps"
    if [[ -d "${FLATPAK_ICON_DIR}" ]]; then
        install -m 644 "${ROOT_DIR}/resources/com.system76.CosmicAppletGitHud-symbolic.svg" "${FLATPAK_ICON_DIR}/com.system76.CosmicAppletGitHud-symbolic.svg"
    fi
fi

# Install desktop entries:
# 1. Panel Applet entry (com.system76.CosmicAppletGitHud.desktop)
echo "==> Installing COSMIC Panel applet metadata to ${APP_DIR}..."
cat <<EOF > "${APP_DIR}/com.system76.CosmicAppletGitHud.desktop"
[Desktop Entry]
Name=Git HUD
GenericName=Git Activity Monitor
Comment=Ambient Git activity monitor for COSMIC Panel and Desktop HUD
Exec=${BIN_DIR}/cosmic-applet-git-hud --applet
Icon=com.system76.CosmicAppletGitHud-symbolic
Terminal=false
Type=Application
StartupNotify=false
Categories=COSMIC;
Keywords=git;hud;activity;commits;agent;COSMIC;Applet;
NoDisplay=true
X-CosmicApplet=true
X-CosmicShrinkable=true
X-HostWaylandDisplay=true
X-CosmicHoverPopup=Auto
EOF
chmod 644 "${APP_DIR}/com.system76.CosmicAppletGitHud.desktop"

# Mirror panel applet entry into Flatpak exports share if present (cosmic-panel searches XDG_DATA_DIRS)
FLATPAK_APP_DIR="${HOME}/.local/share/flatpak/exports/share/applications"
if [[ -d "${FLATPAK_APP_DIR}" ]]; then
    install -m 644 "${APP_DIR}/com.system76.CosmicAppletGitHud.desktop" "${FLATPAK_APP_DIR}/com.system76.CosmicAppletGitHud.desktop"
fi

# 2. Desktop Application launcher entry (com.system76.CosmicAppletGitHud.Settings.desktop)
echo "==> Installing Application launcher shortcut to ${APP_DIR}..."
cat <<EOF > "${APP_DIR}/com.system76.CosmicAppletGitHud.Settings.desktop"
[Desktop Entry]
Name=Git HUD Preferences
GenericName=Git Activity Monitor Settings
Comment=Configure Watched Repositories, External Git Client, and HUD Position
Exec=${BIN_DIR}/cosmic-applet-git-hud
Icon=com.system76.CosmicAppletGitHud-symbolic
Terminal=false
Type=Application
StartupNotify=false
Categories=COSMIC;Development;Utility;
Keywords=git;hud;activity;commits;agent;COSMIC;
Actions=ToggleHud;Quit;

[DesktopAction ToggleHud]
Name=Toggle HUD Overlay
Exec=${BIN_DIR}/cosmic-applet-git-hud --toggle-hud

[DesktopAction Quit]
Name=Stop Git HUD
Exec=${BIN_DIR}/cosmic-applet-git-hud --quit
EOF
chmod 644 "${APP_DIR}/com.system76.CosmicAppletGitHud.Settings.desktop"

# Register in COSMIC Panel right wing if not present
if [[ -f "${PANEL_WINGS_FILE}" ]]; then
    if ! grep -q "com.system76.CosmicAppletGitHud" "${PANEL_WINGS_FILE}"; then
        echo "==> Registering Git HUD into COSMIC Panel right wing..."
        if grep -q "com.system76.CosmicAppletTime" "${PANEL_WINGS_FILE}"; then
            sed -i 's/"com.system76.CosmicAppletTime"/"com.system76.CosmicAppletGitHud",\n    "com.system76.CosmicAppletTime"/' "${PANEL_WINGS_FILE}"
        else
            sed -i 's/"com.system76.CosmicAppletPower"/"com.system76.CosmicAppletGitHud",\n    "com.system76.CosmicAppletPower"/' "${PANEL_WINGS_FILE}"
        fi
    fi
fi

# Refresh desktop database and icon caches
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "${APP_DIR}" 2>/dev/null || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q "${PREFIX}/share/icons/hicolor" 2>/dev/null || true
fi

echo "==> Installation complete!"
echo "    Executable: ${BIN_DIR}/cosmic-applet-git-hud"
echo "    COSMIC Panel Applet: registered in taskbar next to Weather and Time."
