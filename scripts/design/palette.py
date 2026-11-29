#!/usr/bin/env python3
"""Generates the Kite color palette from OKLCH values and checks WCAG contrast.

Run: python3 scripts/design/palette.py
Prints Rust-ready hex values. Keep crates/kite-ui/src/theme/palette.rs in sync.
"""
import math


def oklch_to_srgb(lightness, chroma, hue_deg):
    h = math.radians(hue_deg)
    a, b = chroma * math.cos(h), chroma * math.sin(h)
    l_ = lightness + 0.3963377774 * a + 0.2158037573 * b
    m_ = lightness - 0.1055613458 * a - 0.0638541728 * b
    s_ = lightness - 0.0894841775 * a - 1.2914855480 * b
    l, m, s = l_ ** 3, m_ ** 3, s_ ** 3
    r = 4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s
    g = -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s
    bl = -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s
    return tuple(encode(max(0.0, min(1.0, c))) for c in (r, g, bl))


def encode(c):
    return 12.92 * c if c <= 0.0031308 else 1.055 * c ** (1 / 2.4) - 0.055


def to_hex(rgb):
    return "#%02X%02X%02X" % tuple(round(c * 255) for c in rgb)


def luminance(rgb):
    def lin(c):
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
    r, g, b = (lin(c) for c in rgb)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast(a, b):
    la, lb = luminance(a), luminance(b)
    hi, lo = max(la, lb), min(la, lb)
    return (hi + 0.05) / (lo + 0.05)


NEUTRAL_HUE, NEUTRAL_C = 270, 0.010
RED = 27  # brand hue: vivid red
DARK = {
    "bg": (0.150, NEUTRAL_C, NEUTRAL_HUE),
    "surface": (0.190, NEUTRAL_C, NEUTRAL_HUE),
    "surface_alt": (0.240, NEUTRAL_C, NEUTRAL_HUE),
    "border": (0.315, NEUTRAL_C, NEUTRAL_HUE),
    "text": (0.96, 0.006, NEUTRAL_HUE),
    "text_weak": (0.75, 0.012, NEUTRAL_HUE),
    "accent": (0.66, 0.235, RED),
    "on_accent": (0.16, 0.04, RED),
    "success": (0.80, 0.20, 150),
    "warning": (0.85, 0.17, 85),
    "danger": (0.72, 0.19, 5),
    "info": (0.78, 0.14, 255),
    "purple": (0.78, 0.17, 305),
}
LIGHT = {
    "bg": (0.972, 0.004, NEUTRAL_HUE),
    "surface": (1.0, 0.0, NEUTRAL_HUE),
    "surface_alt": (0.952, 0.006, NEUTRAL_HUE),
    "border": (0.885, 0.010, NEUTRAL_HUE),
    "text": (0.20, 0.02, NEUTRAL_HUE),
    "text_weak": (0.48, 0.02, NEUTRAL_HUE),
    "accent": (0.57, 0.235, RED),
    "on_accent": (1.0, 0.0, RED),
    "success": (0.52, 0.16, 150),
    "warning": (0.57, 0.14, 70),
    "danger": (0.55, 0.20, 8),
    "info": (0.52, 0.17, 255),
    "purple": (0.50, 0.20, 305),
}
CHECKS = [("text", "bg", 7.0), ("text", "surface", 7.0), ("text_weak", "surface", 4.5),
          ("accent", "surface", 3.0), ("on_accent", "accent", 4.5),
          ("success", "surface", 3.0), ("warning", "surface", 3.0),
          ("danger", "surface", 3.0), ("info", "surface", 3.0),
          ("purple", "surface", 3.0)]


def build(tokens):
    return {name: oklch_to_srgb(*value) for name, value in tokens.items()}


def report(title, colors):
    print(f"# {title}")
    for name, rgb in colors.items():
        print(f"  {name:13} {to_hex(rgb)}")
    for fg, bg, need in CHECKS:
        ratio = contrast(colors[fg], colors[bg])
        flag = "ok " if ratio >= need else "LOW"
        print(f"  {flag} {fg} on {bg}: {ratio:.2f} (need {need})")


if __name__ == "__main__":
    report("dark", build(DARK))
    report("light", build(LIGHT))
