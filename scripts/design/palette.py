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


NEUTRAL_HUE, NEUTRAL_C = 250, 0.012
DARK = {
    "bg": (0.165, NEUTRAL_C, NEUTRAL_HUE),
    "surface": (0.205, NEUTRAL_C, NEUTRAL_HUE),
    "surface_alt": (0.255, NEUTRAL_C, NEUTRAL_HUE),
    "border": (0.33, NEUTRAL_C, NEUTRAL_HUE),
    "text": (0.95, 0.006, NEUTRAL_HUE),
    "text_weak": (0.73, 0.012, NEUTRAL_HUE),
    "accent": (0.78, 0.125, 220),
    "accent_hover": (0.84, 0.115, 220),
    "on_accent": (0.19, 0.03, 235),
    "success": (0.78, 0.15, 150),
    "warning": (0.83, 0.14, 85),
    "danger": (0.72, 0.17, 25),
    "info": (0.76, 0.12, 260),
    "purple": (0.76, 0.13, 300),
}
LIGHT = {
    "bg": (0.975, 0.005, NEUTRAL_HUE),
    "surface": (1.0, 0.0, NEUTRAL_HUE),
    "surface_alt": (0.955, 0.007, NEUTRAL_HUE),
    "border": (0.885, 0.01, NEUTRAL_HUE),
    "text": (0.22, 0.02, NEUTRAL_HUE),
    "text_weak": (0.48, 0.02, NEUTRAL_HUE),
    "accent": (0.55, 0.12, 225),
    "accent_hover": (0.49, 0.115, 225),
    "on_accent": (1.0, 0.0, 225),
    "success": (0.52, 0.13, 150),
    "warning": (0.55, 0.12, 70),
    "danger": (0.55, 0.19, 25),
    "info": (0.52, 0.15, 260),
    "purple": (0.50, 0.17, 300),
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
