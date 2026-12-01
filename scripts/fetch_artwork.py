"""Optional public-domain cover photography for CI, never fetched at runtime."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from urllib.parse import quote
from urllib.request import Request, urlopen
import hashlib

PHOTOS = {
    "cinema": "Movie theater seats (Unsplash).jpg",
    "live": "Davide-ragusa-gcDwzUGuUoI-unsplash.jpg",
    "gaming": "Dark Xbox controller (Unsplash).jpg",
    "music": "Front row audience (Unsplash).jpg",
}
def fetch(item):
    key, name = item
    name = name.replace(" ", "_")
    h = hashlib.md5(name.encode()).hexdigest()
    filename = quote(name, safe="")
    url = f"https://upload.wikimedia.org/wikipedia/commons/thumb/{h[0]}/{h[:2]}/{filename}/960px-{filename}"
    path = Path("assets") / f"photo-{key}.jpg"
    try:
        req = Request(url, headers={"User-Agent": "NovaTV/0.4 (https://github.com/ItzNotMe-Creator/Nova-TV; offline build artwork)"})
        with urlopen(req, timeout=15) as result:
            data = result.read(8_000_001)
        if not (data.startswith(b"\xff\xd8") and len(data) <= 8_000_000):
            raise ValueError("invalid or oversized JPEG")
        path.write_bytes(data)
        print(f"Embedded {key} ({len(data)} bytes)")
    except Exception as e:
        print(f"Artwork {key} unavailable; using built-in graphic: {e}")
with ThreadPoolExecutor(max_workers=4) as executor:
    list(executor.map(fetch, PHOTOS.items()))
