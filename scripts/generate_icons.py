#!/usr/bin/env python3
"""Generate application icon resolutions and symbolic icons from the square icon master.

The master is `resources/GitHUD_AppIcon.png` (emblem on a dark squircle). The
transparent logo lockup used by the app/README is `GitHUD_Logo.svg`/`.png` and is
not an icon source.
"""

import os
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter
import numpy as np

ROOT_DIR = Path("/home/vigilante/KI_PROJECTS/cosmic-applet-githud")
LOGO_PATH = ROOT_DIR / "resources" / "GitHUD_AppIcon.png"

if not LOGO_PATH.exists():
    raise FileNotFoundError(f"Icon master not found at {LOGO_PATH}")

logo = Image.open(LOGO_PATH).convert("RGBA")
width, height = logo.size
print(f"Loaded master GitHUD_AppIcon.png: {width}x{height}")

# 1. Clean emblem crop (420x420 centered on emblem x=512, y=470)
# Emblem content sits at y: 306..634, x: 404..621.
# Text starts at y=696. Taking y: 260..680 completely isolates the emblem with equal margins.
crop_box = (302, 260, 722, 680)
emblem_crop = logo.crop(crop_box)

# 2. Extract transparent emblem using alpha keying on the dark background
arr = np.array(emblem_crop, dtype=np.float32)
bg_top = np.array([13, 21, 48], dtype=np.float32)
bg_bottom = np.array([25, 23, 56], dtype=np.float32)
ys = np.linspace(0, 1, arr.shape[0])[:, None, None]
bg_grad = bg_top * (1 - ys) + bg_bottom * ys
diff = np.linalg.norm(arr[:, :, :3] - bg_grad, axis=2)
alpha = np.clip((diff - 22.0) / 35.0, 0.0, 1.0) * 255.0
arr[:, :, 3] = alpha
emblem_transparent = Image.fromarray(arr.astype(np.uint8))

# Save transparent emblem
(ROOT_DIR / "images").mkdir(parents=True, exist_ok=True)
(ROOT_DIR / "resources" / "images").mkdir(parents=True, exist_ok=True)
emblem_transparent.save(ROOT_DIR / "images" / "GitHUD_Emblem_Transparent.png", "PNG")
emblem_transparent.save(ROOT_DIR / "resources" / "images" / "GitHUD_Emblem_Transparent.png", "PNG")

# 3. Create 1024x1024 Master App Icon with COSMIC Squircle design
master_icon = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))

# Squircle mask (outer padding: 64px, corner radius: 190px)
squircle_mask = Image.new("L", (1024, 1024), 0)
mask_draw = ImageDraw.Draw(squircle_mask)
mask_draw.rounded_rectangle([64, 64, 960, 960], radius=190, fill=255)

# Gradient background sampled from the logo palette
grad_arr = np.zeros((1024, 1024, 4), dtype=np.uint8)
c_top = np.array([12, 20, 44], dtype=np.float32)
c_bot = np.array([34, 22, 58], dtype=np.float32)
y_weights = np.linspace(0, 1, 1024)[:, None, None]
rgb_grad = (c_top * (1 - y_weights) + c_bot * y_weights).astype(np.uint8)
grad_arr[:, :, :3] = rgb_grad
grad_arr[:, :, 3] = np.array(squircle_mask)
app_icon_base = Image.fromarray(grad_arr, "RGBA")

# Subtle inner cyber border
border_draw = ImageDraw.Draw(app_icon_base)
border_draw.rounded_rectangle([64, 64, 960, 960], radius=190, outline=(68, 92, 136, 220), width=6)

# Composite emblem into center (scaled to 680x680 inside the 896x896 squircle)
emblem_scaled = emblem_transparent.resize((680, 680), Image.Resampling.LANCZOS)
emblem_x = (1024 - 680) // 2
emblem_y = (1024 - 680) // 2
app_icon_base.alpha_composite(emblem_scaled, (emblem_x, emblem_y))

# Save master app icons
app_icon_base.save(ROOT_DIR / "images" / "GitHUD_Icon.png", "PNG")
app_icon_base.save(ROOT_DIR / "resources" / "com.system76.CosmicAppletGitHud.png", "PNG")

# 4. Generate all standard desktop resolutions for apps/com.system76.CosmicAppletGitHud.png
sizes = [16, 22, 24, 32, 48, 64, 128, 256, 512, 1024]
for s in sizes:
    hicolor_dir = ROOT_DIR / "resources" / "icons" / "hicolor" / f"{s}x{s}" / "apps"
    hicolor_dir.mkdir(parents=True, exist_ok=True)
    res_img = app_icon_base.resize((s, s), Image.Resampling.LANCZOS)
    res_img.save(hicolor_dir / "com.system76.CosmicAppletGitHud.png", "PNG")

    # Also transparent icon variant
    trans_dir = ROOT_DIR / "resources" / "icons" / "transparent" / f"{s}x{s}"
    trans_dir.mkdir(parents=True, exist_ok=True)
    res_trans = emblem_transparent.resize((s, s), Image.Resampling.LANCZOS)
    res_trans.save(trans_dir / "com.system76.CosmicAppletGitHud.png", "PNG")

# 5. Create high-contrast symbolic icon strictly from the emblem
arr_trans = np.array(emblem_transparent)
lum = 0.299 * arr_trans[:, :, 0] + 0.587 * arr_trans[:, :, 1] + 0.114 * arr_trans[:, :, 2]
symbolic_alpha = np.clip((lum / 255.0) * (arr_trans[:, :, 3] / 255.0) * 1.8, 0.0, 1.0) * 255.0
symbolic_arr = np.zeros_like(arr_trans)
symbolic_arr[:, :, :3] = 255
symbolic_arr[:, :, 3] = symbolic_alpha.astype(np.uint8)
symbolic_master = Image.fromarray(symbolic_arr, "RGBA")

symbolic_dir = ROOT_DIR / "resources" / "icons" / "hicolor" / "symbolic" / "apps"
symbolic_dir.mkdir(parents=True, exist_ok=True)

# 128x128 symbolic
sym_128 = symbolic_master.resize((128, 128), Image.Resampling.LANCZOS)
sym_128.save(symbolic_dir / "com.system76.CosmicAppletGitHud-symbolic.png", "PNG")
sym_128.save(ROOT_DIR / "resources" / "com.system76.CosmicAppletGitHud-symbolic.png", "PNG")

# 16x16 symbolic (sharpened for tiny display in tray)
sym_16 = symbolic_master.resize((16, 16), Image.Resampling.LANCZOS)
sym_16.save(symbolic_dir / "com.system76.CosmicAppletGitHud-symbolic-16.png", "PNG")

print("All icon assets generated strictly from resources/GitHUD_AppIcon.png.")
