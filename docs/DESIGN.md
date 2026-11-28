# Design system

The look of Kite. The goal: a tool that feels precise and fast, like Zed or Linear,
without decoration that gets in the way of reading requests and responses.

**Theme statement:** *technical + calm + precise.*
Dial: balanced. Density: compact-to-default. Light and dark follow the system theme.

## Principles

1. **Content first.** Colors are neutral; the accent marks what you can act on.
2. **One accent.** Sky-blue cyan, from the kite in the logo. Everything else is neutral or semantic.
3. **Meaning has a color.** HTTP methods and status classes always use the same color.
4. **Readable everywhere.** Text and key UI colors pass WCAG contrast in both themes (checked by tests).
5. **Icons support text, never replace it.** Every icon sits next to a label.

## Color

Generated from OKLCH values by `scripts/design/palette.py`, which also checks contrast.
Rust values live in `crates/kite-ui/src/theme/palette.rs`; unit tests there check contrast too.

| Token | Dark | Light | Use |
|---|---|---|---|
| `bg` | `#0A0F13` | `#F4F7FA` | Window background, input fields |
| `surface` | `#13181D` | `#FFFFFF` | Cards, popups |
| `surface_alt` | `#1F2329` | `#EDF1F5` | Buttons, stripes |
| `border` | `#31363B` | `#D4DAE0` | Borders, dividers |
| `text` | `#EBEFF2` | `#141B24` | Main text |
| `text_weak` | `#A2A8AF` | `#555F69` | Secondary text, hints |
| `accent` | `#41C9EE` | `#007FA6` | Primary action, selection, links |
| `accent_hover` | `#67DCFE` | `#006C91` | Hover on accent |
| `on_accent` | `#05161F` | `#FFFFFF` | Text on accent and danger fills |
| `success` | `#67D283` | `#1D7D3E` | 2xx, GET |
| `warning` | `#F1BF4E` | `#9D6300` | 4xx, PUT |
| `danger` | `#FD736D` | `#C92F33` | 5xx, errors, DELETE, Cancel |
| `info` | `#84B2FD` | `#3065BE` | 1xx, POST |
| `purple` | `#BE9DF7` | `#7444B4` | PATCH |

Method colors: GET success, POST info, PUT warning, PATCH purple, DELETE danger, HEAD accent, OPTIONS weak text.
Status colors: 1xx info, 2xx success, 3xx accent, 4xx warning, 5xx danger.

## Typography

- **Inter** for all UI text (Regular), **Inter SemiBold** for headings and buttons.
  Licensed under the SIL Open Font License 1.1: see `assets/fonts/OFL.txt`.
- **Hack** (bundled with egui) for code, bodies, and headers.

| Style | Size |
|---|---|
| Heading | 18 (semibold) |
| Body, Button | 14 |
| Small | 12 |
| Monospace | 13 |
| App name in the header | 22 (semibold) |

## Spacing and shape

- Item spacing 10, button padding 12x6, control height 30.
- Corner radius: 8 for controls, 10 for cards, 12 for windows.
- Cards have a 1 px border and 14 px padding.

## Icons

[Phosphor](https://phosphoricons.com) (MIT), regular weight, loaded as an icon font through the `egui-phosphor` crate.
All icons are named once in `crates/kite-ui/src/icons.rs`. Use those names in code, not raw glyphs.

| Name | Used for |
|---|---|
| `SEND`, `STOP` | Send and Cancel buttons, empty state |
| `HEADERS`, `BODY` | Section titles, response tabs |
| `SETTINGS`, `REDIRECT`, `SECURITY`, `TIME` | Network options |
| `PRETTY` | Pretty-print toggle |
| `OK`, `INFO`, `ERROR`, `CANCELLED` | Status chips and messages |
| `SIZE` | Response size |

## Components

Small widgets in `crates/kite-ui/src/widgets/`, one per file:

| Widget | Purpose |
|---|---|
| `card` | Rounded, bordered container |
| `chip` | Tinted label (status, time, size) |
| `buttons::primary`, `buttons::danger` | Filled action buttons with an icon |
| `section_title` | Small heading with an accent icon |

## Logo

A kite made of four cyan facets on a dark rounded square; three dots form its tail (a request leaving).
Source of truth: `scripts/design/make_icons.py`. It writes everything in `assets/icons/`:

| File | Use |
|---|---|
| `kite.svg` | Master logo with background |
| `kite-mark.svg`, `mark-128.png`, `mark-128.rgba` | Mark without background (header, README) |
| `icon-{16..512}.png` | Linux icons, window icon (256) |
| `kite.ico` | Windows executable |
| `kite.icns` | macOS app bundle |
| `kite-1024.png` | Large preview, store listings |

Rules: keep the clear space around the mark at least the width of one tail dot times 4;
do not recolor the facets; do not place the mark on a busy background.

### Regenerating

```sh
pip install pillow numpy
python3 scripts/design/palette.py      # print palette values and contrast checks
python3 scripts/design/make_icons.py   # rewrite assets/icons/
```

## Screenshots

`docs/images/screenshot-dark.png` and `docs/images/screenshot-light.png` are used in the README.
Retake them after any visible UI change.
