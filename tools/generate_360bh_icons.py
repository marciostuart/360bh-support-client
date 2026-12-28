"""Generate platform icons from the 360BH logo. Requires Pillow."""
from pathlib import Path
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
LOGO = Image.open(ROOT / "flutter/assets/360bh-logo.webp").convert("RGBA")
LOGO = LOGO.crop(LOGO.getbbox())
BACKGROUND = (24, 32, 24, 255)


def icon(size, transparent=False):
    canvas = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0) if transparent else BACKGROUND)
    if not transparent:
        draw = ImageDraw.Draw(canvas)
        draw.rounded_rectangle((30, 30, 994, 994), radius=180, outline=(142, 227, 35), width=14)
    logo = LOGO.copy()
    logo.thumbnail((660, 400), Image.Resampling.LANCZOS)
    canvas.alpha_composite(logo, ((1024 - logo.width) // 2, (1024 - logo.height) // 2))
    return canvas.resize((size, size), Image.Resampling.LANCZOS)


def png(path, size, transparent=False, opaque=False):
    image = icon(size, transparent)
    if opaque:
        image = image.convert("RGB")
    path.parent.mkdir(parents=True, exist_ok=True)
    image.save(path, "PNG")


png(ROOT / "flutter/assets/icon.png", 256)
png(ROOT / "res/icon.png", 512)
for path in [ROOT / "res/icon.ico", ROOT / "res/tray-icon.ico",
             ROOT / "flutter/assets/icon.ico",
             ROOT / "flutter/windows/runner/resources/app_icon.ico"]:
    icon(256).save(path, "ICO", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])

android = ROOT / "flutter/android/app/src/main/res"
for path in android.glob("mipmap-*/ic_launcher*.png"):
    with Image.open(path) as existing:
        size = existing.width
    png(path, size, transparent="foreground" in path.name)

for path in (ROOT / "flutter/ios/Runner/Assets.xcassets/AppIcon.appiconset").glob("*.png"):
    with Image.open(path) as existing:
        size = existing.width
    png(path, size, opaque=True)

icon(1024).save(ROOT / "flutter/macos/Runner/AppIcon.icns", "ICNS")
