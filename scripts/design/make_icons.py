#!/usr/bin/env python3
"""Draws the Kite logo and writes every icon the app and packages need.

Run from the repository root: python3 scripts/design/make_icons.py
Needs Pillow and numpy. The geometry below is the single source of truth:
it writes assets/icons/kite.svg and rasterizes the same shapes with Pillow.

The mark: an abstract two-tone red kite with a curved tail, centered.
"""
import math
from pathlib import Path

import numpy as np
from PIL import Image, ImageChops, ImageDraw

OUT = Path("assets/icons")
SCALE = 4  # supersampling factor for smooth edges
BASE = 1024

RED = (255, 58, 56)       # brand red, same as the dark-theme accent
RED_DARK = (205, 22, 38)  # shaded half of the kite
BG_TOP, BG_BOTTOM = (22, 23, 29), (9, 11, 15)

# Kite geometry on a 1024 canvas (before scaling).
BODY = [(512, 150), (690, 388), (512, 706), (334, 388)]
TAIL = [(512, 690), (512, 790), (610, 800), (560, 900)]  # cubic bezier
CORNER = 38
TAIL_R = 15
INSET, RADIUS = 100, 185  # rounded square of the app icon (Apple grid)
ICON_SCALE = 0.74         # size of the mark inside the app icon
MARK_SCALE = 0.92         # size of the mark in the transparent version


def inset_polygon(points, d):
    """Moves every edge of a convex polygon inward by d."""
    cx = sum(p[0] for p in points) / len(points)
    cy = sum(p[1] for p in points) / len(points)

    def inward_normal(a, b):
        dx, dy = b[0] - a[0], b[1] - a[1]
        length = math.hypot(dx, dy)
        n = (-dy / length, dx / length)
        mx, my = (a[0] + b[0]) / 2, (a[1] + b[1]) / 2
        return n if (cx - mx) * n[0] + (cy - my) * n[1] > 0 else (-n[0], -n[1])

    out = []
    for i, p in enumerate(points):
        n1 = inward_normal(points[i - 1], p)
        n2 = inward_normal(p, points[(i + 1) % len(points)])
        bx, by = n1[0] + n2[0], n1[1] + n2[1]
        k = 2 * d / (bx * bx + by * by)
        out.append((p[0] + bx * k, p[1] + by * k))
    return out


def bezier(points, t):
    u = 1 - t
    return tuple(
        u ** 3 * a + 3 * u * u * t * b + 3 * u * t * t * c + t ** 3 * d
        for a, b, c, d in zip(*points)
    )


def group_shift():
    """Vertical shift that centers body + tail (the body is centered horizontally)."""
    ys = [p[1] for p in BODY] + [bezier(TAIL, i / 100)[1] for i in range(101)]
    return 512 - (min(ys) + max(ys)) / 2


def transform(scale):
    shift = group_shift()

    def apply(p):
        x, y = p[0], p[1] + shift
        return (512 + (x - 512) * scale, 512 + (y - 512) * scale)

    return apply


def draw_rounded(draw, points, radius, factor, fill):
    ip = inset_polygon(points, radius)
    draw.polygon([(x * factor, y * factor) for x, y in ip], fill=fill)
    for i, a in enumerate(ip):
        b = ip[(i + 1) % len(ip)]
        draw.line([(a[0] * factor, a[1] * factor), (b[0] * factor, b[1] * factor)],
                  fill=fill, width=round(2 * radius * factor))
        draw.ellipse([(a[0] - radius) * factor, (a[1] - radius) * factor,
                      (a[0] + radius) * factor, (a[1] + radius) * factor], fill=fill)


def draw_mark(size, scale):
    """The kite on a transparent canvas of size x size pixels."""
    pixels = size * SCALE
    factor = pixels / BASE
    move = transform(scale)
    body = [move(p) for p in BODY]
    tail = [move(p) for p in TAIL]
    radius = CORNER * scale
    tail_r = TAIL_R * scale
    img = Image.new("RGBA", (pixels, pixels), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    draw_rounded(draw, body, radius, factor, RED)
    for i in range(241):
        x, y = bezier(tail, i / 240)
        draw.ellipse([(x - tail_r) * factor, (y - tail_r) * factor,
                      (x + tail_r) * factor, (y + tail_r) * factor], fill=RED)
    shade_right_half(img, body, radius, factor)
    return img.resize((size, size), Image.LANCZOS)


def shade_right_half(img, body, radius, factor):
    """Paints the right half of the kite body in the darker red."""
    half = Image.new("L", img.size, 0)
    axis_x = body[0][0] * factor
    ImageDraw.Draw(half).rectangle([axis_x, 0, img.size[0], img.size[1]], fill=255)
    shape = Image.new("L", img.size, 0)
    draw_rounded(ImageDraw.Draw(shape), body, radius, factor, 255)
    mask = ImageChops.multiply(half, shape)
    img.paste(Image.new("RGBA", img.size, RED_DARK + (255,)), (0, 0), mask)


def gradient_background(size):
    top, bottom = np.array(BG_TOP, float), np.array(BG_BOTTOM, float)
    t = np.linspace(0, 1, size)[:, None, None]
    rows = top * (1 - t) + bottom * t
    return Image.fromarray(np.repeat(rows, size, axis=1).astype(np.uint8), "RGB")


def draw_icon():
    size = BASE * SCALE
    canvas = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    mask = Image.new("L", (size, size), 0)
    box = [INSET * SCALE, INSET * SCALE, (BASE - INSET) * SCALE, (BASE - INSET) * SCALE]
    ImageDraw.Draw(mask).rounded_rectangle(box, radius=RADIUS * SCALE, fill=255)
    canvas.paste(gradient_background(size).convert("RGBA"), (0, 0), mask)
    mark = draw_mark(BASE, ICON_SCALE)
    big = mark.resize((size, size), Image.LANCZOS)
    canvas.alpha_composite(big)
    return canvas.resize((BASE, BASE), Image.LANCZOS)


def svg_group(scale):
    move = transform(scale)
    body = [move(p) for p in BODY]
    tail = [move(p) for p in TAIL]
    radius, tail_r = CORNER * scale, TAIL_R * scale
    pts = " ".join(f"{x:.1f},{y:.1f}" for x, y in inset_polygon(body, radius))
    stroke = f'stroke-width="{2 * radius:.1f}" stroke-linejoin="round"'
    p0, p1, p2, p3 = tail
    return f"""  <polygon points="{pts}" fill="rgb{RED}" stroke="rgb{RED}" {stroke}/>
  <polygon points="{pts}" fill="rgb{RED_DARK}" stroke="rgb{RED_DARK}" {stroke} clip-path="url(#right-half)"/>
  <path d="M{p0[0]:.1f} {p0[1]:.1f} C{p1[0]:.1f} {p1[1]:.1f} {p2[0]:.1f} {p2[1]:.1f} {p3[0]:.1f} {p3[1]:.1f}" fill="none" stroke="rgb{RED}" stroke-width="{2 * tail_r:.1f}" stroke-linecap="round"/>"""


def write_svgs():
    head = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">\n  <title>Kite</title>\n'
    defs = '  <defs>\n    <clipPath id="right-half"><rect x="512" y="0" width="512" height="1024"/></clipPath>\n'
    gradient = f"""    <linearGradient id="bg" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="rgb{BG_TOP}"/>
      <stop offset="1" stop-color="rgb{BG_BOTTOM}"/>
    </linearGradient>
  </defs>
"""
    square = f'  <rect x="{INSET}" y="{INSET}" width="{BASE - 2 * INSET}" height="{BASE - 2 * INSET}" rx="{RADIUS}" fill="url(#bg)"/>\n'
    (OUT / "kite.svg").write_text(head + defs + gradient + square + svg_group(ICON_SCALE) + "\n</svg>\n")
    (OUT / "kite-mark.svg").write_text(head + defs + "  </defs>\n" + svg_group(MARK_SCALE) + "\n</svg>\n")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    write_svgs()
    icon = draw_icon()
    icon.save(OUT / "kite-1024.png")
    tight = icon.crop((INSET - 20, INSET - 20, BASE - INSET + 20, BASE - INSET + 20))
    for size in (16, 32, 48, 64, 128, 256, 512):
        tight.resize((size, size), Image.LANCZOS).save(OUT / f"icon-{size}.png")
    tight.resize((256, 256), Image.LANCZOS).save(
        OUT / "kite.ico", sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    icon.save(OUT / "kite.icns")
    mark = draw_mark(128, MARK_SCALE)
    mark.save(OUT / "mark-128.png")
    (OUT / "mark-128.rgba").write_bytes(mark.tobytes())
    print("icons written to", OUT)


if __name__ == "__main__":
    main()
