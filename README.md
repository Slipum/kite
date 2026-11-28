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

> **Status:** early development. The quick request screen works; projects, tabs and environments
> are being added. See [`docs/SPEC.md`](docs/SPEC.md) for the current status.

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
- **Looks right.** Dark and light themes that follow your system, one accent color, icons next to every action.
  See [`docs/DESIGN.md`](docs/DESIGN.md).

## Features

Available now:

- All HTTP methods, headers, and body types: raw, JSON, URL-encoded, multipart, file
- Response viewer with Pretty JSON, raw body, headers, status, time and size
- Cancel a running request; redirects, timeout, proxy and TLS verification options

Planned for the first release:

- Folders to group requests, one project per folder
- Environments and `{{variables}}`
- Declarative response checks (status, header, JSON path, time)
- Copy a request as cURL
- Generate project documentation as Markdown

## Supported platforms

<!-- PLATFORMS:START -->
| Platform | Architecture | Built on | Packages |
|---|---|---|---|
| Linux | aarch64 | Ubuntu 22.04.5 LTS | .deb, .AppImage, .tar.gz |
| Linux | x86_64 | Ubuntu 22.04.5 LTS | .deb, .AppImage, .tar.gz |
| Windows | x86_64 | Windows Server (GitHub runner) | .zip |
| macOS | aarch64 | macOS 26.7.2 | .dmg, .tar.gz |
| macOS | x86_64 | macOS 26.7.2 | .dmg, .tar.gz |
<!-- PLATFORMS:END -->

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
- [Inter](https://rsms.me/inter/) typeface (SIL Open Font License 1.1)

## License

Apache License 2.0. See [`LICENSE`](LICENSE).
