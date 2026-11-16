#!/usr/bin/env python3
"""Generate application icons from the transparent GitHUD logo SVG.

Renders `resources/GitHUD_Logo.svg` at 3x, crops the git-tree emblem, and
builds the COSMIC squircle icon, hicolor/transparent sizes, and symbolic icons.
Requires the `cairosvg` Python package.
"""

import io
from pathlib import Path
from PIL import Image, ImageDraw
import numpy as np
import cairosvg

ROOT_DIR = Path("/home/vigilante/KI_PROJECTS/cosmic-applet-githud")
SVG_PATH = ROOT_DIR / "resources" / "GitHUD_Logo.svg"

if not SVG_PATH.exists():
    raise FileNotFoundError(f"Logo SVG not found at {SVG_PATH}")

# 1. Render the full lockup at 3x and crop a square around the emblem.
# In the 1024x570 viewBox the emblem occupies roughly x=302..722, y=0..420.
SCALE = 3
logo = Image.open(
    io.BytesIO(cairosvg.svg2png(url=str(SVG_PATH), scale=SCALE))
).convert("RGBA")
print(f"Rendered {SVG_PATH.name} at {logo.width}x{logo.height}")

emblem_crop = logo.crop((302 * SCALE, 0, (302 + 420) * SCALE, 420 * SCALE))
emblem_transparent = emblem_crop.resize((420, 420), Image.Resampling.LANCZOS)

# 2. Save the transparent emblem used by documentation/packaging.
(ROOT_DIR / "images").mkdir(parents=True, exist_ok=True)
(ROOT_DIR / "resources" / "images").mkdir(parents=True, exist_ok=True)
emblem_transparent.save(ROOT_DIR / "images" / "GitHUD_Emblem_Transparent.png", "PNG")
emblem_transparent.save(
    ROOT_DIR / "resources" / "images" / "GitHUD_Emblem_Transparent.png", "PNG"
)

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
emblem_scaled = emblem_crop.resize((680, 680), Image.Resampling.LANCZOS)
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
    res_trans = emblem_crop.resize((s, s), Image.Resampling.LANCZOS)
    res_trans.save(trans_dir / "com.system76.CosmicAppletGitHud.png", "PNG")

# 5. Create high-contrast symbolic icon strictly from the emblem
arr_trans = np.array(emblem_crop)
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

print("All icon assets generated from resources/GitHUD_Logo.svg.")
