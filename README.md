# Kite

[![CI](https://github.com/Slipum/kite/actions/workflows/ci.yml/badge.svg)](https://github.com/Slipum/kite/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

A fast, open-source desktop HTTP client written in Rust. A lightweight alternative to Postman.

> **Status:** early development. Nothing is released yet.

## Why Kite

- **Fast.** Native UI, no browser engine, low memory use.
- **Files, not a cloud.** Requests are plain TOML files in a folder. Keep them in git.
- **Local only.** No accounts, no sync, no telemetry.

## Planned features (MVP)

- All HTTP methods, headers, query params, and body types
- Folders to group requests, one project per folder
- Environments and `{{variables}}`
- Response viewer: Pretty, Raw, Headers
- Declarative response checks (status, header, JSON path, time)
- Copy a request as cURL
- Generate project documentation as Markdown

See [`docs/SPEC.md`](docs/SPEC.md) and [`docs/USE_CASES.md`](docs/USE_CASES.md).

## Supported platforms

<!-- PLATFORMS:START -->
Filled automatically by CI after the first release.
<!-- PLATFORMS:END -->

## Install

Packages will be published with the first release: GitHub Releases, Homebrew, AUR, `.deb`, AppImage.

> Binaries are not code-signed. On macOS, run `xattr -d com.apple.quarantine /path/to/kite` once.

## Build from source

Requires the latest stable [Rust](https://rustup.rs).

```sh
git clone https://github.com/slipum/kite.git
cd kite
cargo build --release
./target/release/kite
```

Linux GUI build dependencies will be listed here once the UI crate is added.

## Project layout

See [`docs/PROJECT_MAP.md`](docs/PROJECT_MAP.md).

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md).

## License

Apache License 2.0. See [`LICENSE`](LICENSE).
