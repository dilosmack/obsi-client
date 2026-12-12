"""Generate Obsi Client app icons from the OC master logo.

Master logo: src/assets/logo-source.png (1024x1024, copied from the
designer's "Ikon 1024x1024@2x.png"). Outputs the Tauri icon set in
src-tauri/icons/ plus a web-sized copy at src/assets/logo.png.
"""
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "src" / "assets" / "logo-source.png"

img = Image.open(SRC).convert("RGBA")
img.resize((512, 512), Image.LANCZOS).save(ROOT / "src" / "assets" / "logo.png", optimize=True)

out = ROOT / "src-tauri" / "icons"
out.mkdir(parents=True, exist_ok=True)
img.resize((256, 256), Image.LANCZOS).save(out / "128x128@2x.png", optimize=True)
img.resize((128, 128), Image.LANCZOS).save(out / "128x128.png", optimize=True)
img.resize((32, 32), Image.LANCZOS).save(out / "32x32.png", optimize=True)
img.save(out / "icon.ico", sizes=[(256, 256), (128, 128), (64, 64), (48, 48), (32, 32), (16, 16)])
print("icons regenerated from", SRC)
