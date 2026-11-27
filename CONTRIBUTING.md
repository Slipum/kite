# Contributing to Kite

Thanks for helping. Read [`docs/SPEC.md`](docs/SPEC.md) and
[`docs/PROJECT_MAP.md`](docs/PROJECT_MAP.md) first.

## Code rules

- A function has at most 30 lines. A file has at most 200 lines.
- A file holds one component. A folder holds only similar components.
- Prefer readable code. Optimize only with a measurement and a comment.
- Every module ships with tests that cover all equivalence classes
  (see [`docs/USE_CASES.md`](docs/USE_CASES.md)).

## Before you open a pull request

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/check_file_length.sh
```

CI runs the same checks on Linux, macOS and Windows.

## Commits and PRs

- Keep a pull request focused on one change.
- Update `CHANGELOG.md` and `docs/PROJECT_MAP.md` when behavior or structure changes.
- Documentation is written in English.
