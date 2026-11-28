#!/usr/bin/env python3
"""Draws the Kite logo and writes every icon the app and packages need.

Run from the repository root: python3 scripts/design/make_icons.py
Needs Pillow and numpy. The geometry below is the single source of truth:
it writes assets/icons/kite.svg and rasterizes the same shapes with Pillow.
"""
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

OUT = Path("assets/icons")
SCALE = 4  # supersampling factor for smooth edges
BASE = 1024

# Colors from scripts/design/palette.py (dark theme).
BG_TOP, BG_BOTTOM = (19, 28, 38), (8, 12, 17)
FACETS = {  # triangle name -> color
    "top_left": (103, 220, 254),
    "top_right": (65, 201, 238),
    "bottom_left": (36, 150, 190),
    "bottom_right": (22, 112, 148),
}
SPAR = (8, 12, 17)

# Kite geometry on a 1024 canvas.
TOP, RIGHT, BOTTOM, LEFT, CENTER = (512, 150), (690, 392), (512, 720), (334, 392), (512, 392)
TAIL = [(478, 780, 17), (526, 832, 14), (486, 884, 11)]  # x, y, radius
INSET, RADIUS = 100, 185  # rounded square of the icon (Apple grid)


def triangles():
    return {
        "top_left": [TOP, LEFT, CENTER],
        "top_right": [TOP, RIGHT, CENTER],
        "bottom_left": [BOTTOM, LEFT, CENTER],
        "bottom_right": [BOTTOM, RIGHT, CENTER],
    }


def write_svg():
    facets = "\n".join(
        f'  <polygon points="{" ".join(f"{x},{y}" for x, y in pts)}" fill="rgb{FACETS[name]}"/>'
        for name, pts in triangles().items()
    )
    tail = "\n".join(f'  <circle cx="{x}" cy="{y}" r="{r}" fill="rgb{FACETS["top_right"]}"/>' for x, y, r in TAIL)
    svg = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  <title>Kite</title>
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="rgb{BG_TOP}"/>
      <stop offset="1" stop-color="rgb{BG_BOTTOM}"/>
    </linearGradient>
  </defs>
  <rect x="{INSET}" y="{INSET}" width="{BASE - 2 * INSET}" height="{BASE - 2 * INSET}" rx="{RADIUS}" fill="url(#bg)"/>
{facets}
  <path d="M{TOP[0]} {TOP[1]} L{BOTTOM[0]} {BOTTOM[1]} M{LEFT[0]} {LEFT[1]} L{RIGHT[0]} {RIGHT[1]}" stroke="rgb{SPAR}" stroke-width="8" fill="none"/>
{tail}
</svg>
"""
    (OUT / "kite.svg").write_text(svg)
    mark = svg.replace(f'  <rect x="{INSET}" y="{INSET}" width="{BASE - 2 * INSET}" height="{BASE - 2 * INSET}" rx="{RADIUS}" fill="url(#bg)"/>\n', "")
    (OUT / "kite-mark.svg").write_text(mark)


def gradient_background(size):
    top, bottom = np.array(BG_TOP, float), np.array(BG_BOTTOM, float)
    t = np.linspace(0, 1, size)[:, None, None]
    rows = top * (1 - t) + bottom * t
    return Image.fromarray(np.repeat(rows, size, axis=1).astype(np.uint8), "RGB")


def draw_shapes(draw, factor):
    for name, pts in triangles().items():
        draw.polygon([(x * factor, y * factor) for x, y in pts], fill=FACETS[name])
    draw.line([(TOP[0] * factor, TOP[1] * factor), (BOTTOM[0] * factor, BOTTOM[1] * factor)], fill=SPAR, width=max(1, round(8 * factor)))
    draw.line([(LEFT[0] * factor, LEFT[1] * factor), (RIGHT[0] * factor, RIGHT[1] * factor)], fill=SPAR, width=max(1, round(8 * factor)))
    for x, y, r in TAIL:
        draw.ellipse([(x - r) * factor, (y - r) * factor, (x + r) * factor, (y + r) * factor], fill=FACETS["top_right"])


def render_icon():
    size = BASE * SCALE
    canvas = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    bg = gradient_background(size).convert("RGBA")
    mask = Image.new("L", (size, size), 0)
    box = [INSET * SCALE, INSET * SCALE, (BASE - INSET) * SCALE, (BASE - INSET) * SCALE]
    ImageDraw.Draw(mask).rounded_rectangle(box, radius=RADIUS * SCALE, fill=255)
    canvas.paste(bg, (0, 0), mask)
    draw_shapes(ImageDraw.Draw(canvas), SCALE)
    return canvas.resize((BASE, BASE), Image.LANCZOS)


def render_mark(size):
    big = Image.new("RGBA", (size * SCALE, size * SCALE), (0, 0, 0, 0))
    factor = size * SCALE / BASE
    draw_shapes(ImageDraw.Draw(big), factor)
    return big.resize((size, size), Image.LANCZOS)


def crop_icon(icon):
    """The icon without its transparent margin, for Windows and Linux."""
    return icon.crop((INSET - 20, INSET - 20, BASE - INSET + 20, BASE - INSET + 20))


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    write_svg()
    icon = render_icon()
    icon.save(OUT / "kite-1024.png")
    tight = crop_icon(icon)
    for size in (16, 32, 48, 64, 128, 256, 512):
        tight.resize((size, size), Image.LANCZOS).save(OUT / f"icon-{size}.png")
    tight.resize((256, 256), Image.LANCZOS).save(OUT / "kite.ico", sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    icon.save(OUT / "kite.icns")
    render_mark(128).save(OUT / "mark-128.png")
    (OUT / "mark-128.rgba").write_bytes(render_mark(128).tobytes())
    print("icons written to", OUT)


if __name__ == "__main__":
    main()
