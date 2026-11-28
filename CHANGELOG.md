# Changelog

All notable changes to this project are documented here.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- Project specification, use cases and project map in `docs/`.
- `kite-core`: data model, project storage, variables, response checks, JSON formatting.
- `kite-net`: sending requests (all methods and body kinds), cancel, timeout, redirects, proxy, TLS option.
- `kite-ui`: quick request window with response viewer.
- Visual design: dark and light themes that follow the system, Inter font, Phosphor icons,
  colored HTTP methods and status chips (`docs/DESIGN.md`).
- Kite logo and app icons for macOS, Windows and Linux (`assets/icons/`).
- Release workflow: builds, tests and publishes packages for macOS, Linux and Windows
  with checksums (`docs/RELEASING.md`).
- CI: formatting, Clippy (pedantic), tests and file length check.
