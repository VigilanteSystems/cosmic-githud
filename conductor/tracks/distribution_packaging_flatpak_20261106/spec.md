# Specification: Production Distribution, Flatpak Packaging, and Installation Automation

## Context
Provide clean distribution and installation mechanisms for `cosmic-applet-git-hud` (including Flatpak manifest for COSMIC app stores/Flathub, automated POSIX installation script for standalone/CDN release tarballs, and a production-grade GitHub README with visual diagrams and documentation).

## Functional Requirements
1. **Automated Install Script (`scripts/install.sh`)**:
   * Supports user installation (`--user`, default: `~/.local`) and system-wide installation (`--system`, `/usr/local`).
   * Validates prerequisites (Wayland session, COSMIC desktop check).
   * Installs binary, desktop entries (both App Library application and COSMIC panel applet), SVG icon, and updates desktop/icon caches.
   * Provides `--uninstall` flag to cleanly remove all installed files.
2. **Flatpak Packaging**:
   * Create standard Flathub / COSMIC App Store manifest `com.system76.CosmicAppletGitHud.yaml`.
   * Configure Wayland socket, IPC, filesystem permissions for git repositories (`xdg-run/wayland-1`, `--filesystem=home:ro`, `--filesystem=host`).
3. **GitHub Documentation (`README.md`)**:
   * Architecture overview (zero-polling watcher, calm ambient bubbler, 9-position HUD, external client launcher).
   * Visual layout ASCII mockups / component flow diagrams.
   * Quickstart, build instructions, and installation guide.
   * Troubleshooting section explaining the GPU VRAM / WGPU exhaustion behavior on Wayland.
