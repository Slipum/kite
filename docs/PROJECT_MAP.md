# Project map

Short map for quick orientation. Keep it updated; detailed behavior lives in `USE_CASES.md`.

## Workspace layout

```
kite/
├── Cargo.toml                 workspace, shared lints
├── clippy.toml                too-many-lines-threshold = 30
├── rustfmt.toml
├── LICENSE                    Apache-2.0
├── README.md                  install, usage, supported platforms (auto table)
├── CONTRIBUTING.md
├── CHANGELOG.md
├── docs/
│   ├── SPEC.md                goals, requirements, decisions, status
│   ├── USE_CASES.md           flows and equivalence classes
│   ├── PROJECT_MAP.md         this file
│   ├── DESIGN.md              colors, type, icons, logo
│   ├── RELEASING.md           how releases are built and published
│   └── images/                README screenshots
├── assets/
│   ├── icons/                 logo and app icons (generated)
│   ├── fonts/                 Fira Sans + license
│   ├── linux/kite.desktop     Linux launcher entry
│   └── macos/Info.plist.template
├── scripts/
│   ├── check_file_length.sh   fails above 200 lines per file
│   ├── package.sh             builds .dmg, .deb, .AppImage, archives
│   ├── update_readme_platforms.sh   rewrites the README platform badges (shields.io)
│   └── design/                palette.py, make_icons.py
├── .github/
│   ├── workflows/ci.yml       fmt, clippy, tests, file length; Arch Linux job
│   ├── workflows/release.yml  build, test, package, publish on a v* tag
│   └── ISSUE_TEMPLATE/
└── crates/
    ├── kite-core/             pure logic, no UI, no network
    ├── kite-net/              sending requests
    └── kite-ui/               egui desktop app, binary `kite`
```

## Crates

| Crate | Responsibility | Depends on |
|---|---|---|
| `kite-core` | Data model, project files, variables, checks, JSON formatting, cURL export, Markdown docs | serde, serde_json, toml |
| `kite-net` | Build and send HTTP requests, cancel, timeouts, TLS, proxy | kite-core, reqwest, tokio |
| `kite-ui` | Window, tabs, panels, state, settings | kite-core, kite-net, eframe |

Rule: `kite-core` never imports `kite-net` or `kite-ui`. Logic goes to `kite-core` so it is easy to test.

## `kite-core` modules

Status: done = implemented with tests, planned = not started.

| Module | Purpose | Status |
|---|---|---|
| `model/` | One type per file: `method`, `header`, `body`, `check`, `request`, `folder`, `environment`, `project`, `response` (runtime only, not stored) | done |
| `storage/` | `tree.rs` loads the project tree; `open.rs` opens and creates projects; `folder_ops.rs`, `request_ops.rs`, `node_ops.rs` create, rename, move, delete; `file_name.rs` makes safe file names; `toml_file.rs` reads and writes TOML; `error.rs` | done |
| `variables/` | `text.rs` replaces `{{name}}` in text; `request.rs` does it for a whole request | done |
| `checks/` | `mod.rs` runs checks; one file per kind: `status.rs`, `header.rs`, `json_check.rs`, `time.rs`; `json_path.rs` parses paths like `data.items[0].id` | done |
| `pretty.rs` | Pretty-print a JSON body, keeping key order | done |
| `curl.rs` | Request to cURL string | planned |
| `docs.rs` | Project to Markdown | planned |

## `kite-net` modules

| Module | Purpose | Status |
|---|---|---|
| `lib.rs` | Public API: `build_client`, `send`, `send_cancellable`, `cancel_pair`, `NetOptions`, `NetError`, `Client` | done |
| `options.rs` | `NetOptions`: timeout, redirects, TLS verification, proxy; validation | done |
| `client.rs` | Build the HTTP client from options | done |
| `send.rs` | Send a resolved request, return a `Response` | done |
| `headers.rs` | Add headers; empty names ignored, duplicates kept | done |
| `body.rs` | Add the body by kind, default `Content-Type` for JSON and urlencoded | done |
| `multipart.rs` | Build a multipart form from `name=value` / `name=@path` lines | done |
| `url.rs` | Trim the URL, assume `http://` without a scheme | done |
| `cancel.rs` | Cancellation handle and token | done |
| `error.rs` | `NetError` and error-chain formatting | done |
| `test_server.rs` | Tiny local HTTP server for tests (test builds only) | done |

## `kite-ui` modules

Current screen: request bar on top, then two panes separated by a draggable divider (request on the left, response on the right).
It is a "quick request" form (UC-3, UC-4, UC-5, UC-6, UC-12 in part).
Projects, sidebar tree, request tabs, and environments are not in the window yet.

| Module | Purpose | Status |
|---|---|---|
| `main.rs` | Entry point, window options, window icon | done |
| `build.rs` | Embeds `kite.ico` into the Windows executable | done |
| `app.rs` | App state (`KiteApp`), polling of the running request, layout (bar + two panes + divider) | done |
| `split.rs` | Pure width math for the draggable divider: minimum widths, ratio, drag | done |
| `assets.rs` | Compiled-in images: window icon, logo texture | done |
| `icons.rs` | Icon names mapped to Phosphor glyphs | done |
| `worker.rs` | Tokio runtime on background threads, `Job` with cancel handle and result channel | done |
| `headers_form.rs` | Headers editor state: key/value rows with switches, trailing blank row | done |
| `request_form.rs` | Editable request state, body hints | done |
| `options_form.rs` | Editable network options, conversion to `NetOptions` | done |
| `response_view.rs` | Response prepared for display: text, pretty JSON, size, 1 MB cut-off | done |
| `theme/` | `palette.rs` colors for dark and light, `visuals.rs` egui styles and type scale, `fonts.rs` Fira Sans and icon font, `semantic.rs` method and status colors, `contrast.rs` WCAG check (tests only) | done |
| `widgets/` | One small widget per file: `card`, `pane`, `chip`, `buttons`, `tab_bar`, `inputs`, `kv_rows` | done |
| `panels/top_bar.rs` | Logo, method, URL, Send/Cancel | done |
| `panels/request_panel.rs` | Left pane: Headers, Body, Options tabs | done |
| `panels/options_panel.rs` | Network options | done |
| `panels/response_panel.rs` | Status chips, Body and Headers tabs, empty state | done |
| `panels/` (sidebar, request tabs, environments) | Project tree, request tabs, environment editor | planned |

Not unit-tested: drawing code in `panels/` and `widgets/` (checked by hand).
Everything with logic (forms, response preparation, worker, palette contrast, theme values) has tests.

## Project folder format (user data)

```
my-api/
├── project.toml           name, description, active environment
├── environments/
│   └── dev.toml           [variables] base_url = "http://localhost:8080"
└── users/                 a folder = a group of requests
    ├── folder.toml        name, description
    └── get-user.toml      one request per file
```

Request file sketch:

```toml
name = "Get user"
description = "Returns one user by id."
method = "GET"
url = "{{base_url}}/users/{{user_id}}"

[[headers]]
name = "Accept"
value = "application/json"

[body]
kind = "json"
content = '{"id": "{{user_id}}"}'

[[checks]]
kind = "status"
equals = 200

[[checks]]
kind = "json_path"
path = "data.id"
equals = "42"
```

Body `kind` is one of `none`, `raw`, `json`, `urlencoded`, `multipart`, `file`;
`content` is always a string (format per kind is in `model/body.rs`).

Check `kind` is one of `status`, `status_range`, `header`, `json_path`, `time`
(fields are in `model/check.rs`). `equals` compares text; `time` means strictly below `under_ms`.
