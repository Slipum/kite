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
│   ├── workflows/release.yml  build, package, publish
│   └── ISSUE_TEMPLATE/
└── crates/
    ├── kite-core/             pure logic, no UI, no network
    ├── kite-net/              sending requests
    └── kite-ui/               egui desktop app, binary `kite`
```

## Crates

| Crate | Responsibility | Depends on |
|---|---|---|
| `kite-core` | Data model, project files, variables, checks, cURL export, Markdown docs | serde, toml |
| `kite-net` | Build and send HTTP requests, cancel, timeouts, TLS, proxy | kite-core, reqwest, tokio |
| `kite-ui` | Window, tabs, panels, state, settings | kite-core, kite-net, eframe |

Rule: `kite-core` never imports `kite-net` or `kite-ui`. Logic goes to `kite-core` so it is easy to test.

## `kite-core` modules (planned)

| Module | Purpose |
|---|---|
| `model/` | Request, Folder, Project, Environment types (one file per type) |
| `storage/` | Read and write TOML files, list project tree |
| `variables.rs` | Resolve `{{name}}` from the active environment |
| `checks/` | One file per check kind: status, header, json_path, time |
| `curl.rs` | Request to cURL string |
| `docs.rs` | Project to Markdown |

## `kite-net` modules (planned)

| Module | Purpose |
|---|---|
| `client.rs` | Build the HTTP client from settings |
| `send.rs` | Send a resolved request, return a response |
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

[[checks]]
kind = "status"
equals = 200
```
