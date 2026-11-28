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
│   ├── SPEC.md                goals, requirements, decisions
│   ├── USE_CASES.md           flows and equivalence classes
│   └── PROJECT_MAP.md         this file
├── scripts/
│   └── check_file_length.sh   fails above 200 lines per file
├── .github/
│   ├── workflows/ci.yml       fmt, clippy, tests, file length
│   ├── workflows/release.yml  build, package, publish (planned)
│   └── ISSUE_TEMPLATE/
└── crates/
    ├── kite-core/             pure logic, no UI, no network
    ├── kite-net/              sending requests
    └── kite-ui/               egui desktop app, binary `kite`
```

## Crates

| Crate | Responsibility | Depends on |
|---|---|---|
| `kite-core` | Data model, project files, variables, checks, cURL export, Markdown docs | serde, serde_json, toml |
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
| `curl.rs` | Request to cURL string | planned |
| `docs.rs` | Project to Markdown | planned |

## `kite-net` modules (planned)

| Module | Purpose |
|---|---|
| `client.rs` | Build the HTTP client from settings |
| `send.rs` | Send a resolved request, return a `Response` |
| `body.rs` | Convert body kinds to wire format |
| `cancel.rs` | Cancellation handle |

## `kite-ui` modules (planned)

| Module | Purpose |
|---|---|
| `main.rs` | Entry point |
| `state/` | App state, background channel |
| `panels/` | Sidebar tree, request editor, response viewer, environment editor, settings |
| `widgets/` | Reusable widgets, one per file |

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