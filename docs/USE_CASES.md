# Use cases

Each use case lists the main flow, alternatives, and equivalence classes (EC).
One typical value per EC is enough for a test. IDs: `UC-n`, classes `EC-n.m`.

## UC-1 Open or create a project

Flow: choose a folder, the app reads `project.toml` and builds the tree.
- Alt: folder has no `project.toml`, so offer to create a project there.
- EC-1.1 valid project folder
- EC-1.2 empty folder (create new)
- EC-1.3 folder with broken `project.toml` (show error, do not crash)
- EC-1.4 folder without read permission (show error)
- EC-1.5 request file with invalid TOML (skip file, show warning in the tree)

## UC-2 Manage folders and requests

Flow: create, rename, move (drag in tree), delete (with confirmation) a folder or request.
- EC-2.1 valid unique name
- EC-2.2 empty name (rejected)
- EC-2.3 name already used in the same folder (rejected)
- EC-2.4 name with characters invalid for a file name (sanitized for the file, original kept in `name`)
- EC-2.5 move into its own child folder (rejected)

## UC-3 Edit a request

Flow: open a request in a tab, edit method, URL, query params, headers, body, description.
- EC-3.1 each of the 7 methods
- EC-3.2 valid URL, URL without scheme (assume `http://`), empty URL (Send disabled)
- EC-3.3 header: valid, empty name (ignored), duplicate names (both sent)
- EC-3.4 body kinds: none, raw, JSON, urlencoded, multipart, binary file
- EC-3.5 JSON body: valid, invalid (warning, still sendable)
- EC-3.6 binary file: exists, missing (error before send)

## UC-4 Send a request

Flow: press Send, variables are resolved, the request goes out in the background, the UI stays responsive, the response appears.
- EC-4.1 success 2xx
- EC-4.2 3xx with redirects on / off
- EC-4.3 4xx and 5xx (shown as normal responses)
- EC-4.4 connection error (DNS, refused, TLS), shown with a clear message
- EC-4.5 timeout exceeded
- EC-4.6 unresolved variable (error before send, names the variable)
- EC-4.7 TLS verification on / off against a self-signed certificate

## UC-5 Cancel a request

Flow: press Cancel while a request runs; it stops and the tab returns to idle.
- EC-5.1 cancel in flight
- EC-5.2 cancel after completion (no-op)

## UC-6 View a response

Flow: switch between Pretty, Raw, Headers; read status, time, size; copy; save to file.
- EC-6.1 JSON body (Pretty formats it)
- EC-6.2 non-JSON text (Pretty shows it as is)
- EC-6.3 binary or invalid UTF-8 (no text view, offer save)
- EC-6.4 empty body
- EC-6.5 body below the size limit (rendered)
- EC-6.6 body above the size limit (not rendered, offer save to file)

## UC-7 Environments and variables

Flow: create environments, define variables, pick the active environment; `{{name}}` is replaced in URL, headers, and body.
- EC-7.1 variable defined in the active environment
- EC-7.2 variable not defined (UC-4 error)
- EC-7.3 no active environment (only variable-free requests work)
- EC-7.4 variable value containing another `{{x}}` (not expanded again)
- EC-7.5 malformed placeholder such as `{{name` (kept as literal text)

## UC-8 Checks

Flow: add checks to a request; after sending, each shows pass or fail.
Kinds: status equals or in range, header exists or equals, JSON path exists or equals, time under N ms.
- EC-8.1 each kind passing
- EC-8.2 each kind failing
- EC-8.3 JSON path on a non-JSON body (fails with a clear reason)
- EC-8.4 JSON path to a missing key
- EC-8.5 checks on a failed request (marked skipped)

## UC-9 Tabs

Flow: open several requests in tabs; unsaved edits are restored after restart.
- EC-9.1 one tab, many tabs
- EC-9.2 close a tab with unsaved edits (ask to save)
- EC-9.3 request deleted on disk while open (mark tab as missing)

## UC-10 Copy as cURL

Flow: choose Copy as cURL; the resolved request is placed in the clipboard.
- EC-10.1 method with and without body
- EC-10.2 values with quotes and spaces (escaped)
- EC-10.3 multipart and binary bodies
- EC-10.4 unresolved variables (error, same as UC-4)

## UC-11 Generate documentation

Flow: choose Export docs; a Markdown file is written with a table of contents, folders as sections, and per request: description, method and URL, headers, body example, checks.
- EC-11.1 project with folders and requests
- EC-11.2 empty project (title only)
- EC-11.3 request without description (section without text)
- EC-11.4 output file exists (ask to overwrite)
- EC-11.5 output path not writable (error)

## UC-12 Settings

Flow: set timeout, follow redirects, TLS verification, proxy, max response size.
- EC-12.1 valid values
- EC-12.2 timeout zero or negative (rejected)
- EC-12.3 invalid proxy URL (rejected)
- EC-12.4 max size zero (rejected)
- EC-12.5 settings file missing or broken (defaults)
