"""Encode missing or outdated AVIF copies of the gallery previews. Requires Pillow.

Prints each copy with the size of the JPEG and of the AVIF in bytes.
"""

from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]

if __name__ == "__main__":
    for series in ("noir", "folio"):
        for path in sorted((ROOT / "docs/images" / series).glob("*.jpg")):
            copy = path.with_suffix(".avif")
            if (
                copy.exists()
                and copy.stat().st_size
                and copy.stat().st_mtime >= path.stat().st_mtime
            ):
                continue
            # Write to a side file first, so an interrupted run never leaves a broken copy.
            part = copy.with_suffix(".part")
            with Image.open(path) as image:
                # Quality 60 and speed 6 are choices whose reasons are not recorded.
                image.save(part, "AVIF", quality=60, speed=6)
            part.replace(copy)
            print(copy.relative_to(ROOT), path.stat().st_size, copy.stat().st_size)
