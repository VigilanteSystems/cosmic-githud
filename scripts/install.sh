#!/usr/bin/env bash
# Production installer for cosmic-githud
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
    echo "==> Uninstalling cosmic-githud from ${PREFIX}..."
    rm -f "${BIN_DIR}/cosmic-githud"
    rm -f "${APP_DIR}/de.vigilantesystems.cosmic-githud.desktop"
    rm -f "${ICON_DIR}/de.vigilantesystems.cosmic-githud.svg"
    rm -f "${ICON_DIR}/de.vigilantesystems.cosmic-githud-symbolic.svg"

    if [[ -f "${PANEL_WINGS_FILE}" ]]; then
        sed -i '/"de.vigilantesystems.cosmic-githud",/d' "${PANEL_WINGS_FILE}" || true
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

echo "==> Installing cosmic-githud to ${PREFIX}..."

mkdir -p "${BIN_DIR}" "${APP_DIR}" "${ICON_DIR}"

# Locate source directory
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"

# Check if release binary exists, build if in source tree without binary
BINARY_PATH="${ROOT_DIR}/target/release/cosmic-githud"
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
echo "==> Installing executable to ${BIN_DIR}/cosmic-githud..."
install -m 755 "${BINARY_PATH}" "${BIN_DIR}/cosmic-githud"

# Install full-color and symbolic icons across all standard resolutions
for size in 16 22 24 32 48 64 128 256 512 1024; do
    src_icon="${ROOT_DIR}/resources/icons/hicolor/${size}x${size}/apps/de.vigilantesystems.cosmic-githud.png"
    target_dir="${PREFIX}/share/icons/hicolor/${size}x${size}/apps"
    if [[ -f "${src_icon}" ]]; then
        mkdir -p "${target_dir}"
        install -m 644 "${src_icon}" "${target_dir}/de.vigilantesystems.cosmic-githud.png"
    fi
done

# Clean up legacy placeholder SVG icons if present (ensures desktop loads official GitHUD logo)
rm -f "${ICON_DIR}/de.vigilantesystems.cosmic-githud.svg"
rm -f "${ICON_DIR}/de.vigilantesystems.cosmic-githud-symbolic.svg"
rm -f "${PREFIX}/share/icons/hicolor/symbolic/apps/de.vigilantesystems.cosmic-githud-symbolic.svg"
rm -f "${PREFIX}/share/icons/de.vigilantesystems.cosmic-githud-symbolic.svg"
FLATPAK_ICON_DIR="${HOME}/.local/share/flatpak/exports/share/icons/hicolor/scalable/apps"
FLATPAK_SYMBOLIC_DIR="${HOME}/.local/share/flatpak/exports/share/icons/hicolor/symbolic/apps"
if [[ -d "${FLATPAK_ICON_DIR}" ]]; then
    rm -f "${FLATPAK_ICON_DIR}/de.vigilantesystems.cosmic-githud.svg"
    rm -f "${FLATPAK_ICON_DIR}/de.vigilantesystems.cosmic-githud-symbolic.svg"
fi
if [[ -d "${FLATPAK_SYMBOLIC_DIR}" ]]; then
    rm -f "${FLATPAK_SYMBOLIC_DIR}/de.vigilantesystems.cosmic-githud-symbolic.svg"
fi

# Install primary scalable and high-res icons
if [[ -f "${ROOT_DIR}/resources/de.vigilantesystems.cosmic-githud.png" ]]; then
    echo "==> Installing full-color PNG icon to ${ICON_DIR}..."
    install -m 644 "${ROOT_DIR}/resources/de.vigilantesystems.cosmic-githud.png" "${ICON_DIR}/de.vigilantesystems.cosmic-githud.png"
    if [[ -d "${FLATPAK_ICON_DIR}" ]]; then
        install -m 644 "${ROOT_DIR}/resources/de.vigilantesystems.cosmic-githud.png" "${FLATPAK_ICON_DIR}/de.vigilantesystems.cosmic-githud.png"
    fi
fi

# Install symbolic icons for panel and tray
mkdir -p "${PREFIX}/share/icons/hicolor/symbolic/apps"
if [[ -f "${ROOT_DIR}/resources/de.vigilantesystems.cosmic-githud-symbolic.png" ]]; then
    echo "==> Installing symbolic PNG icon to ${ICON_DIR} and symbolic/apps..."
    install -m 644 "${ROOT_DIR}/resources/de.vigilantesystems.cosmic-githud-symbolic.png" "${ICON_DIR}/de.vigilantesystems.cosmic-githud-symbolic.png"
    install -m 644 "${ROOT_DIR}/resources/de.vigilantesystems.cosmic-githud-symbolic.png" "${PREFIX}/share/icons/hicolor/symbolic/apps/de.vigilantesystems.cosmic-githud-symbolic.png"
    install -m 644 "${ROOT_DIR}/resources/de.vigilantesystems.cosmic-githud-symbolic.png" "${PREFIX}/share/icons/de.vigilantesystems.cosmic-githud-symbolic.png"
    if [[ -d "${FLATPAK_SYMBOLIC_DIR}" ]]; then
        install -m 644 "${ROOT_DIR}/resources/de.vigilantesystems.cosmic-githud-symbolic.png" "${FLATPAK_SYMBOLIC_DIR}/de.vigilantesystems.cosmic-githud-symbolic.png"
    fi
fi

# Install desktop entries:
# Desktop application entry for launcher and autostart
echo "==> Installing application desktop entry to ${APP_DIR}..."
install -m 644 "${ROOT_DIR}/resources/de.vigilantesystems.cosmic-githud.desktop" "${APP_DIR}/de.vigilantesystems.cosmic-githud.desktop"

# Mirror application entry into Flatpak exports share if present
FLATPAK_APP_DIR="${HOME}/.local/share/flatpak/exports/share/applications"
if [[ -d "${FLATPAK_APP_DIR}" ]]; then
    install -m 644 "${ROOT_DIR}/resources/de.vigilantesystems.cosmic-githud.desktop" "${FLATPAK_APP_DIR}/de.vigilantesystems.cosmic-githud.desktop"
fi

# Clean up legacy standalone settings launcher if present
rm -f "${APP_DIR}/de.vigilantesystems.cosmic-githud.Settings.desktop"
if [[ -d "${FLATPAK_APP_DIR}" ]]; then
    rm -f "${FLATPAK_APP_DIR}/de.vigilantesystems.cosmic-githud.Settings.desktop"
fi

# Ensure Git HUD is NOT embedded directly into COSMIC Panel wings (SNI status area handles tray icon)
if [[ -f "${PANEL_WINGS_FILE}" ]]; then
    sed -i '/"de.vigilantesystems.cosmic-githud",/d' "${PANEL_WINGS_FILE}" || true
fi

# Drop the pre-rename unit, binary, and desktop id so only cosmic-githud stays enabled.
if command -v systemctl >/dev/null 2>&1; then
    systemctl --user disable --now cosmic-applet-git-hud 2>/dev/null || true
fi
rm -f "${HOME}/.config/systemd/user/cosmic-applet-git-hud.service"
rm -f "${HOME}/.config/autostart/cosmic-applet-git-hud.desktop"
rm -f "${BIN_DIR}/cosmic-applet-git-hud"
rm -f "${APP_DIR}/com.system76.CosmicAppletGitHud.desktop"
rm -f "${ICON_DIR}/com.system76.CosmicAppletGitHud.png"
rm -f "${ICON_DIR}/com.system76.CosmicAppletGitHud-symbolic.png"
rm -f "${APP_DIR}/de.vigilantesystems.GitHUD.desktop"
rm -f "${ICON_DIR}/de.vigilantesystems.GitHUD.png"
rm -f "${ICON_DIR}/de.vigilantesystems.GitHUD-symbolic.png"

# Install systemd user service if systemctl is available
USER_SYSTEMD_DIR="${HOME}/.config/systemd/user"
if [[ -f "${ROOT_DIR}/resources/cosmic-githud.service" ]]; then
    mkdir -p "${USER_SYSTEMD_DIR}"
    install -m 644 "${ROOT_DIR}/resources/cosmic-githud.service" "${USER_SYSTEMD_DIR}/cosmic-githud.service"
    if command -v systemctl >/dev/null 2>&1; then
        systemctl --user daemon-reload 2>/dev/null || true
        systemctl --user enable cosmic-githud 2>/dev/null || true
        systemctl --user restart cosmic-githud 2>/dev/null || true
    fi
fi

# Update XDG autostart if present
AUTOSTART_DIR="${HOME}/.config/autostart"
if [[ -d "${AUTOSTART_DIR}" ]]; then
    cat <<EOF > "${AUTOSTART_DIR}/cosmic-githud.desktop"
[Desktop Entry]
Name=Cosmic GitHUD
GenericName=Git Activity Monitor
Comment=Ambient Git activity monitor for COSMIC Desktop HUD and Status Area
Exec=cosmic-githud --daemon
Icon=de.vigilantesystems.cosmic-githud
Terminal=false
Type=Application
StartupNotify=false
Categories=COSMIC;Utility;Development;
Keywords=git;hud;activity;commits;cosmic;status;
X-GNOME-Autostart-Delay=2
EOF
    chmod 644 "${AUTOSTART_DIR}/cosmic-githud.desktop"
fi

# Refresh desktop database and icon caches
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "${APP_DIR}" 2>/dev/null || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q "${PREFIX}/share/icons/hicolor" 2>/dev/null || true
fi

echo "==> Installation complete!"
echo "    Executable: ${BIN_DIR}/cosmic-githud"
echo "    Systemd service: cosmic-githud.service (running via StatusNotifierItem on all monitors)"
