<p align="center">
  <img src="assets/icons/kite-1024.png" alt="Kite" width="140">
</p>

<h1 align="center">Kite</h1>

<p align="center">
  A fast, open-source desktop HTTP client written in Rust.<br>
  A lightweight alternative to Postman.
</p>

<p align="center">
  <a href="https://github.com/slipum/kite/actions/workflows/ci.yml"><img src="https://github.com/slipum/kite/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/slipum/kite/releases"><img src="https://img.shields.io/github/v/release/slipum/kite?include_prereleases" alt="Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-blue.svg" alt="License"></a>
</p>

> **Status:** early development. Projects, tabs and environments work; checks, cURL export and
> docs generation are next. See [`docs/SPEC.md`](docs/SPEC.md) for the current status.

<!--
Add screenshots after running the app, then remove this comment:

<p align="center">
  <img src="docs/images/screenshot-dark.png" alt="Kite, dark theme" width="48%">
  <img src="docs/images/screenshot-light.png" alt="Kite, light theme" width="48%">
</p>
-->

## Why Kite

- **Fast.** Native UI with no browser engine: quick start, low memory use.
- **Files, not a cloud.** Requests are plain TOML files in a folder. Keep them in git.
- **Local only.** No accounts, no sync, no telemetry.
- **Looks right.** Bright red accent, big bold text, dark and light themes that follow your system,
  icons next to every action. See [`docs/DESIGN.md`](docs/DESIGN.md).

## Features

Available now:

- All HTTP methods and body types: raw, JSON, URL-encoded, multipart, file
- Headers as key/value rows with on/off switches, like Postman
- **Projects**: a project is a folder; every request is a TOML file you can keep in git
- **Sidebar** with the folder tree: open a project, create, rename and delete folders and requests
- **Request tabs** with unsaved-change dots; Ctrl/Cmd+S saves, Ctrl/Cmd+T opens, Ctrl/Cmd+W closes a tab
- **Environments** with `{{variables}}`, switchable from the request bar
- Autosave (optional, in the Options tab)
- Response viewer with Pretty JSON, raw body, headers, status, time and size
- Cancel a running request; redirects, timeout, proxy and TLS verification options
- Resizable sidebar and request/response panes (drag the dividers, double-click to reset)

Planned for the first stable release:

- Declarative response checks in the window (the file format and engine exist)
- Copy a request as cURL
- Generate project documentation as Markdown

See [`docs/SPEC.md`](docs/SPEC.md) and [`docs/USE_CASES.md`](docs/USE_CASES.md).

## Supported platforms

<!-- PLATFORMS:START -->
[![Linux](https://img.shields.io/badge/Linux-glibc%202.35%2B%20%C2%B7%20aarch64%2C%20x86__64-FCC624?style=flat-square&labelColor=1D1F24&logo=linux&logoColor=black)](https://github.com/slipum/kite/releases)
[![macOS](https://img.shields.io/badge/macOS-11%2B%20%C2%B7%20aarch64%2C%20x86__64-000000?style=flat-square&labelColor=1D1F24&logo=apple&logoColor=white)](https://github.com/slipum/kite/releases)
[![Windows](https://img.shields.io/badge/Windows-10%2B%20%C2%B7%20x86__64-0078D4?style=flat-square&labelColor=1D1F24&logo=windows&logoColor=white)](https://github.com/slipum/kite/releases)
<!-- PLATFORMS:END -->

The badges above are rewritten by the release workflow from the targets that were actually built.

Tested in CI on:
[![Ubuntu](https://img.shields.io/badge/Ubuntu-latest-E95420?style=flat-square&labelColor=1D1F24&logo=ubuntu&logoColor=white)](.github/workflows/ci.yml)
[![Arch Linux](https://img.shields.io/badge/Arch%20Linux-rolling-1793D1?style=flat-square&labelColor=1D1F24&logo=archlinux&logoColor=white)](.github/workflows/ci.yml)
[![macOS](https://img.shields.io/badge/macOS-latest-000000?style=flat-square&labelColor=1D1F24&logo=apple&logoColor=white)](.github/workflows/ci.yml)
[![Windows](https://img.shields.io/badge/Windows-latest-0078D4?style=flat-square&labelColor=1D1F24&logo=windows&logoColor=white)](.github/workflows/ci.yml)

## Install

Download a package from [GitHub Releases](https://github.com/slipum/kite/releases) and check it against `SHA256SUMS`.

| Platform | Install |
|---|---|
| macOS | Open the `.dmg`, drag Kite to Applications. First launch: `xattr -d com.apple.quarantine /Applications/Kite.app` |
| Ubuntu, Debian | `sudo apt install ./kite_<version>_<arch>.deb` |
| Any Linux | Make the `.AppImage` executable and run it, or unpack the `.tar.gz` |
| Windows | Unzip and run `kite.exe` (SmartScreen: More info, Run anyway) |

The binaries are not code-signed. Details in [`docs/RELEASING.md`](docs/RELEASING.md).
Homebrew and AUR packages are planned.

## Build from source

Requires the latest stable [Rust](https://rustup.rs) and a C compiler (used by the TLS library).

```sh
git clone https://github.com/slipum/kite.git
cd kite
cargo build --release
./target/release/kite
```

On Linux, install the windowing libraries first:

```sh
# Debian, Ubuntu
sudo apt install build-essential cmake libxkbcommon-dev libwayland-dev libx11-dev \
  libxcursor-dev libxi-dev libxrandr-dev libgl1-mesa-dev

# Arch
sudo pacman -S base-devel cmake libxkbcommon wayland libx11 libxcursor libxi libxrandr mesa
```

Run the checks before a pull request:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
bash scripts/check_file_length.sh
```

## Documentation

| File | Content |
|---|---|
| [`docs/SPEC.md`](docs/SPEC.md) | Goals, requirements, decisions, implementation status |
| [`docs/USE_CASES.md`](docs/USE_CASES.md) | User flows and test classes |
| [`docs/PROJECT_MAP.md`](docs/PROJECT_MAP.md) | Map of crates, modules and files |
| [`docs/DESIGN.md`](docs/DESIGN.md) | Colors, type, icons, logo |
| [`docs/RELEASING.md`](docs/RELEASING.md) | How releases are built and published |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | Code rules and workflow |

## Credits

- [egui](https://github.com/emilk/egui) and eframe for the interface
- [Phosphor Icons](https://phosphoricons.com) (MIT)
- [Fira Sans](https://github.com/mozilla/Fira) typeface (SIL Open Font License 1.1)

## License

Apache License 2.0. See [`LICENSE`](LICENSE).
