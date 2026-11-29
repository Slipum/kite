# Releasing

Releases are built by GitHub Actions (`.github/workflows/release.yml`) when you push a version tag.

## Steps

1. Update `version` in the root `Cargo.toml` (`[workspace.package]`), run `cargo build` so `Cargo.lock` follows.
2. Move the notes from `Unreleased` to a new section in `CHANGELOG.md`.
3. Commit and push to `main`; wait for CI to pass.
4. Tag and push:
   ```sh
   git tag v0.1.0
   git push origin v0.1.0
   ```

The workflow checks that the tag equals the version in `Cargo.toml`, then builds on every target,
runs the tests, packages, and publishes a GitHub Release with checksums.
It also rewrites the "Supported platforms" badges (shields.io) in `README.md` and pushes that commit to `main`.
If `main` is protected, allow `github-actions[bot]` to push, or the last job will fail (the release itself is already published).

## What is published

| Platform | Files |
|---|---|
| Linux x86_64, aarch64 | `.tar.gz`, `.deb`, `.AppImage` |
| macOS Apple Silicon, Intel | `.dmg`, `.tar.gz` (contains the binary) |
| Windows x86_64 | `.zip` |
| All | `SHA256SUMS` |

Install from GitHub Packages is not offered: GitHub Packages hosts containers and language packages,
not desktop installers. GitHub Releases is the equivalent place.

## Signing

Nothing is signed with a paid certificate (the project is free and open source).

- **macOS:** the app bundle gets an ad-hoc signature, which Apple Silicon needs to run at all.
  Gatekeeper still warns for downloaded apps. Users run once:
  `xattr -d com.apple.quarantine /Applications/Kite.app`.
- **Windows:** SmartScreen may warn about an unknown publisher. "More info", then "Run anyway".
- **Linux:** no signing needed.

## Not done yet

- Homebrew tap and AUR package. They need a separate repository / account and a token,
  see the open questions in `docs/SPEC.md`.
- The AppImage does not bundle system libraries (OpenGL, xkbcommon). It works on normal desktops.
- Build dependencies of `aws-lc-rs` (a C compiler, CMake) must exist on the runner. GitHub's images have them.
