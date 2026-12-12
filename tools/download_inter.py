"""Download Inter (latin woff2, weights 400-800) from Google Fonts into src/assets/fonts/."""
import re
import urllib.request
from pathlib import Path

UA = (
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) "
    "AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Safari/537.36"
)
CSS_URL = "https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700;800&display=swap"

out_dir = Path(__file__).resolve().parent.parent / "src" / "assets" / "fonts"
out_dir.mkdir(parents=True, exist_ok=True)

req = urllib.request.Request(CSS_URL, headers={"User-Agent": UA})
css = urllib.request.urlopen(req, timeout=30).read().decode("utf-8")

blocks = re.findall(r"/\*\s*([a-z-]+)\s*\*/\s*@font-face\s*\{(.*?)\}", css, re.S)
# Google Fonts v21 serves ONE variable-font woff2 (same URL for every weight):
# keep a single inter-var.woff2 and declare font-weight: 100 900 in CSS.
saved = []
seen_urls = set()
for subset, body in blocks:
    if subset != "latin":
        continue
    url = re.search(r"url\((https://[^)]+?\.woff2)\)", body).group(1)
    if url in seen_urls:
        continue
    seen_urls.add(url)
    dest = out_dir / "inter-var.woff2"
    data = urllib.request.urlopen(
        urllib.request.Request(url, headers={"User-Agent": UA}), timeout=30
    ).read()
    dest.write_bytes(data)
    saved.append(len(data))

print("saved: inter-var.woff2 (" + ", ".join(str(n) for n in saved) + " bytes)")
if not saved:
    raise SystemExit("ERROR: tidak ada @font-face latin yang ditemukan")
