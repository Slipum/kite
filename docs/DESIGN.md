# Design system

The look of Kite. The goal: a precise, fast tool with bright, confident color,
large readable text, and no decoration that gets in the way of requests and responses.

**Theme statement:** *technical + bold + bright red.*
Light and dark follow the system theme. References: Insomnia (layout, status chips),
modern dark UI kits (pills, soft cards), Claude / OpenAI / Gemini marks (flat abstract logo).

## Layout

```
┌──────────────────────────────────────────────────────────────┐
│ [logo] [METHOD v] [ URL .................................. ] [Send] │  request bar, full width
├──────────────────────────────┬┬──────────────────────────────┤
│ Headers | Body | Options     ││ 200  · 120 ms · 1.5 KB       │
│ [x] Key        Value     [del]││ Body | Headers          Pretty│
│ [x] Key        Value     [del]││                              │
│ [ ] (blank row)              ││  response text               │
└──────────────────────────────┴┴──────────────────────────────┘
        left: request        divider        right: response
```

- The request bar spans the whole window.
- Below it two cards share the width. Tabs are always above their content, never beside it.
- The divider between the cards is draggable, like the split in Windows or macOS apps.
  The cursor changes to a horizontal resize arrow; the line turns red on hover and drag.
  Each pane keeps at least 220 pt. Double-click the divider to reset to equal halves.
  If the window is too narrow for two minimum panes, they share the width equally.
- Everything stays inside the window: panes are sized from the usable width
  (window width minus margins, divider and spacing), and long content scrolls inside its card.
- Headers are key/value rows, like Postman: a switch, a key field, a value field, a delete button.
  A blank row is always kept at the end, so typing in it adds the next one.

## Principles

1. **Content first.** Surfaces are neutral; red marks what you can act on.
2. **One bright accent.** Vivid red, the color of the kite in the logo. Everything else is neutral or semantic.
3. **Meaning has a color.** HTTP methods and status classes always use the same color.
4. **Big and bold.** Body text is 15.5 pt Medium, controls are 38-42 pt tall, labels are Bold.
5. **Room to breathe.** Every text field has inner padding (14 x 11), so text never touches the border.
6. **Readable everywhere.** Text and key colors pass WCAG contrast in both themes (checked by tests).
7. **Icons support text, never replace it.**

## Color

Generated from OKLCH values by `scripts/design/palette.py`, which also checks contrast.
Rust values live in `crates/kite-ui/src/theme/palette.rs`; unit tests there check contrast too.

| Token | Dark | Light | Use |
|---|---|---|---|
| `bg` | `#090B0F` | `#F5F6F8` | Window background, input fields |
| `surface` | `#121418` | `#FFFFFF` | Cards, popups |
| `surface_alt` | `#1D1F24` | `#EDEFF3` | Buttons, selected tabs, stripes |
| `border` | `#2F3137` | `#D6D9E0` | Borders, dividers |
| `text` | `#F0F2F6` | `#12161F` | Main text |
| `text_weak` | `#ABAEB6` | `#595D69` | Secondary text, hints |
| `accent` | `#FF3A38` | `#E10016` | Send button, selection, focus, empty-state icon |
| `on_accent` | `#1B0605` | `#FFFFFF` | Text on accent fills |
| `success` | `#3CE074` | `#008130` | 2xx, GET |
| `warning` | `#FFC31A` | `#AA6500` | 4xx, PUT |
| `danger` | `#FF6895` | `#C9235B` | 5xx, errors, DELETE |
| `info` | `#77BAFF` | `#0267C7` | 1xx, POST |
| `purple` | `#D198FF` | `#7F36BC` | PATCH |

Danger is a rose-pink on purpose, so errors do not look like the brand red.
Cancel is a quiet (secondary) button for the same reason.

Method colors: GET success, POST info, PUT warning, PATCH purple, DELETE danger, HEAD accent, OPTIONS weak text.
Status colors: 1xx info, 2xx success, 3xx accent, 4xx warning, 5xx danger.

## Typography

- **Fira Sans** (SIL Open Font License 1.1, see `assets/fonts/OFL.txt`): Medium for text, Bold for headings,
  buttons and tabs. Supports Latin and Cyrillic.
- **Hack** (bundled with egui) for code, bodies, and response text.

| Style | Size |
|---|---|
| Heading | 21 (bold) |
| Body, Button | 15.5 |
| Small | 13.5 |
| Monospace | 14.5 |
| Primary button | 16 (bold) |

## Spacing and shape

- Item spacing 12, button padding 16 x 9, control height 38, primary button 116 x 42.
- Text field padding 14 x 11.
- Corner radius: 10 for controls and tabs, 14 for cards, 12 for chips.
- Cards have a 1 px border and 16 px padding. The window has a 16 px margin.

## Icons

[Phosphor](https://phosphoricons.com) (MIT), regular weight, loaded as an icon font through the `egui-phosphor` crate.
All icons are named once in `crates/kite-ui/src/icons.rs`. Use those names in code, not raw glyphs.

| Name | Used for |
|---|---|
| `SEND`, `STOP` | Send and Cancel buttons, empty state |
| `HEADERS`, `BODY` | Tabs |
| `SETTINGS`, `REDIRECT`, `SECURITY`, `TIME` | Options tab |
| `PRETTY` | Pretty-print toggle |
| `OK`, `INFO`, `ERROR` | Status chips and messages |
| `SIZE` | Response size |
| `TRASH` | Delete a header row |

## Components

Small widgets in `crates/kite-ui/src/widgets/`, one per file:

| Widget | Purpose |
|---|---|
| `card` | Rounded, bordered container |
| `pane` | A card with a fixed size, so two panes share a row exactly |
| `chip` | Tinted label (status, time, size) |
| `buttons` | `primary` (accent fill), `secondary` (quiet), `icon` (no frame) |
| `tab_bar` | Pill tabs; also used as a segmented control for the body kind |
| `inputs` | Text fields with inner padding: single line, code editor, read-only |
| `kv_rows` | Headers editor (key/value rows) |

## Logo

A flat, abstract kite: a two-tone red diamond with a curved tail, centered. Minimal like the Claude,
OpenAI and Gemini marks; one idea, no gradients in the mark itself. The app icon puts it on a dark rounded square.
Source of truth: `scripts/design/make_icons.py`. It writes everything in `assets/icons/`:

| File | Use |
|---|---|
| `kite.svg` | Master logo with background |
| `kite-mark.svg`, `mark-128.png`, `mark-128.rgba` | Mark without background (request bar, README) |
| `icon-{16..512}.png` | Linux icons, window icon (256) |
| `kite.ico` | Windows executable |
| `kite.icns` | macOS app bundle |
| `kite-1024.png` | Large preview, store listings |

Rules: do not recolor the mark; keep clear space around it of at least the width of the tail;
do not place it on a busy background.

### Regenerating

```sh
pip install pillow numpy
python3 scripts/design/palette.py      # print palette values and contrast checks
python3 scripts/design/make_icons.py   # rewrite assets/icons/
```

## Screenshots

`docs/images/screenshot-dark.png` and `docs/images/screenshot-light.png` are used in the README.
Retake them after any visible UI change.
