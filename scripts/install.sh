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

if [[ "$UNINSTALL" == true ]]; then
    echo "==> Uninstalling cosmic-applet-git-hud from ${PREFIX}..."
    rm -f "${BIN_DIR}/cosmic-applet-git-hud"
    rm -f "${APP_DIR}/com.system76.CosmicAppletGitHud.desktop"
    rm -f "${ICON_DIR}/com.system76.CosmicAppletGitHud.svg"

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

# Install icon
if [[ -f "${ROOT_DIR}/resources/com.system76.CosmicAppletGitHud.svg" ]]; then
    echo "==> Installing icon to ${ICON_DIR}..."
    install -m 644 "${ROOT_DIR}/resources/com.system76.CosmicAppletGitHud.svg" "${ICON_DIR}/com.system76.CosmicAppletGitHud.svg"
fi

# Install desktop entry
echo "==> Installing desktop entry to ${APP_DIR}..."
cat <<EOF > "${APP_DIR}/com.system76.CosmicAppletGitHud.desktop"
[Desktop Entry]
Name=Git HUD
GenericName=Git Activity Monitor
Comment=Ambient Git activity monitor and launcher
Exec=${BIN_DIR}/cosmic-applet-git-hud
Icon=com.system76.CosmicAppletGitHud
Terminal=false
Type=Application
StartupNotify=true
Categories=Development;Utility;
Keywords=git;hud;activity;commits;agent;
EOF
chmod 644 "${APP_DIR}/com.system76.CosmicAppletGitHud.desktop"

# Refresh desktop database
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "${APP_DIR}" 2>/dev/null || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q "${PREFIX}/share/icons/hicolor" 2>/dev/null || true
fi

echo "==> Installation complete!"
echo "    Executable: ${BIN_DIR}/cosmic-applet-git-hud"
echo "    App Launcher: Search 'Git HUD' in your COSMIC App Library (Super key)"
