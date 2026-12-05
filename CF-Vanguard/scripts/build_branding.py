#!/usr/bin/env python3
"""Composite the app's branding from credited non-AI artwork only.

Requires requirements-assets.txt. No model, generated landscape, or game UI
screenshot is used. Source artwork remains unchanged; outputs are reproducible.
"""

from __future__ import annotations

import hashlib
import json
from pathlib import Path
import shutil
import subprocess

from PIL import Image, ImageDraw, ImageFilter, ImageOps

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "assets/branding"
RESAMPLE = Image.Resampling.LANCZOS


def artwork(relative: str) -> Image.Image:
    return Image.open(ROOT / relative).convert("RGBA")


def english_wordmark() -> Image.Image:
    image = artwork("assets/branding/sources/vanguard-wordmark.png")
    # Remove only the original Japanese subtitle, retaining the complete English V/wordmark.
    ImageDraw.Draw(image).rectangle(
        (118, 210, image.width, image.height), fill=(0, 0, 0, 0)
    )
    return image.crop(image.getbbox())


def app_icon() -> Image.Image:
    # Center-crop the user-selected series image without adding or redrawing artwork.
    # Keep the tile inset, rather than filling the Dock's entire square slot.
    # Supersample the rounded mask so every exported size has smooth corners.
    image = artwork("assets/branding/sources/vanguard-series-icon.jpg")
    size, inset, radius, supersample = 1024, 100, 185, 4
    tile_size = size - 2 * inset
    tile = ImageOps.fit(image, (tile_size, tile_size), RESAMPLE, centering=(0.5, 0.5))
    mask = Image.new("L", (tile_size * supersample, tile_size * supersample))
    ImageDraw.Draw(mask).rounded_rectangle(
        (0, 0, mask.width - 1, mask.height - 1),
        radius=radius * supersample,
        fill=255,
    )
    mask = mask.resize((tile_size, tile_size), RESAMPLE)
    tile.putalpha(mask)

    shadow_mask = Image.new("L", (size, size))
    shadow_mask.paste(mask.point(lambda alpha: alpha // 4), (inset, inset + 10))
    shadow = Image.new("RGBA", (size, size))
    shadow.putalpha(shadow_mask.filter(ImageFilter.GaussianBlur(14)))
    shadow.alpha_composite(tile, (inset, inset))
    return shadow


def game_logo() -> Image.Image:
    # Retain the source pixels. Runtime text supplies the era subtitle at display DPI.
    return english_wordmark()


def export_icons(master: Image.Image) -> None:
    iconset = OUTPUT / "AppIcon.iconset"
    iconset.mkdir(exist_ok=True)
    for size in [16, 32, 64, 128, 256, 512, 1024]:
        image = master.resize((size, size), RESAMPLE)
        image.save(OUTPUT / f"app-icon-{size}.png", optimize=True)
        if size <= 64:
            (OUTPUT / f"app-icon-{size}.rgba").write_bytes(image.tobytes())
    for points in [16, 32, 128, 256, 512]:
        for density in [1, 2]:
            pixels = points * density
            suffix = "@2x" if density == 2 else ""
            master.resize((pixels, pixels), RESAMPLE).save(
                iconset / f"icon_{points}x{points}{suffix}.png", optimize=True
            )
    master.save(
        OUTPUT / "app-icon.ico", sizes=[(n, n) for n in [16, 32, 48, 64, 128, 256]]
    )
    if shutil.which("iconutil"):
        subprocess.run(
            [
                "iconutil",
                "-c",
                "icns",
                str(iconset),
                "-o",
                str(OUTPUT / "AppIcon.icns"),
            ],
            check=True,
        )
    else:
        master.save(OUTPUT / "AppIcon.icns", format="ICNS")


def manifest() -> None:
    inputs = [
        (
            "assets/branding/sources/vanguard-series-icon.jpg",
            "https://www.imdb.com/title/tt26758084/",
            "App icon: user-selected series image; centered square crop in an 824 px rounded tile with 100 px transparent inset, 185 px corner radius, and a subtle shadow on a 1024 px canvas",
        ),
        (
            "assets/branding/sources/vanguard-wordmark.png",
            "https://en.cf-vanguard.com/business/media-kit/logos/",
            "Game title logo: official media-kit wordmark; Japanese subtitle omitted from the English output",
        ),
    ]
    data = {
        "method": "Deterministic Pillow crop, rounded alpha mask, transparent padding, and shadow for the selected series app icon; native-resolution English crop of the official wordmark for the title logo. Runtime draws subtitle text at display resolution. No image generation or AI assets.",
        "reference_game": "assets/branding/sources/lock-on-victory-logo.png (publisher layout reference only)",
        "inputs": [
            {
                "file": f,
                "source": url,
                "use": use,
                "sha256": hashlib.sha256((ROOT / f).read_bytes()).hexdigest(),
            }
            for f, url, use in inputs
        ],
        "outputs": {
            p.name: hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted(OUTPUT.iterdir())
            if p.is_file() and p.suffix in {".png", ".rgba", ".icns", ".ico"}
        },
    }
    (OUTPUT / "provenance.json").write_text(json.dumps(data, indent=2) + "\n")


def main() -> None:
    OUTPUT.mkdir(exist_ok=True)
    icon = app_icon()
    icon.save(OUTPUT / "app-icon.png", optimize=True)
    game_logo().save(OUTPUT / "game-logo.png", optimize=True)
    export_icons(icon)
    manifest()
    print(
        "Built app-icon.png, game-logo.png, PNG/ICO/ICNS icon sizes, and provenance.json."
    )


if __name__ == "__main__":
    main()
