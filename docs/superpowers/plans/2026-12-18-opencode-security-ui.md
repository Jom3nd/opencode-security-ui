# OpenCode Security UI Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a local Leptos application that operates the five `opencode-security` commands through a restricted Rust backend, live session interaction, history, reports, and a black/green terminal interface.

**Architecture:** A Rust workspace contains a WASM/Leptos CSR frontend, an Axum loopback server, and shared serializable contracts. The server owns all OpenCode HTTP/SSE communication and SQLite history; the browser never receives OpenCode tokens or persists provider keys.

**Tech Stack:** Rust 1.88+, Leptos 0.8 CSR, nocomponents 0.6, Tailwind 4/Trunk, Axum 0.8, Tokio, Reqwest, Rusqlite, Serde, Pulldown-Cmark/Ammonia, OpenCode V2.5.1 HTTP API.

**Spec:** `docs/superpowers/specs/2026-12-18-opencode-security-ui-design.md`

## Global Constraints

- Target OpenCode `v2.5.1` and `opencode-security` commit `86c6691697ded6c6500df83ea21569dfa175a964`; commit an OpenAPI snapshot for fixtures.
- OpenCode, Axum, browser, and scanned repositories are on one machine; accept only loopback OpenCode URLs.
- Use Leptos 0.8 CSR and install the styled `nocomponents` source with `cargo nocli`; do not introduce React or another UI library.
- Commands are restricted to `opencode-security-scan`, `opencode-security-changes`, `opencode-security-deps`, `opencode-security-patch`, and `opencode-security-refresh`.
- Never expose arbitrary shell/command execution, apply patches, commit, push, auto-approve permissions, or claim fake progress.
- Never store secrets in WASM, localStorage, SQLite, SSE, logs, or error responses; never call `GET /api/credential`.
- Scan/changes/deps require a report; patches update an explicitly selected existing report; refresh has no report artifact.
- Preserve `verified`/`unverified`, coverage, and `UNTESTED` labels exactly; dependency advisories are not panel findings.
- Bind to loopback by default, use same-origin APIs, sanitize report HTML, and restrict artifact reads to known run products.
- Use black/green terminal styling with accessible contrast, keyboard support, reduced motion, and a diagonal lower-left CONFIG trigger.

## Review Focus

- Windows paths containing spaces, accents, or UNC prefixes must survive validation and command arguments unchanged — pinned by Task 1 path tests.
- Duplicate/out-of-order SSE events and missed events during reconnect must not duplicate logs or invent success — pinned by Task 4 reducer/reconnect tests.
- Hostile Markdown links/HTML and `../` artifact paths must not execute script or escape the report directory — pinned by Tasks 4 and 9 security tests.
- `always` permission requires an explicit second confirmation; rejection must resume a truthful session state rather than appear as success — pinned by Task 8 interaction tests.
- Provider keys and Authorization values inside upstream errors must be redacted and absent from persisted history/responses — pinned by Tasks 2 and 5 secret tests.

---

### Task 1: Workspace and Shared Operation Contracts

**Files:**
- Create: `Cargo.toml`, `.gitignore`, `rust-toolchain.toml`
- Create: `crates/shared/Cargo.toml`, `crates/shared/src/lib.rs`, `crates/shared/src/operation.rs`, `crates/shared/src/run.rs`
- Create: `crates/server/Cargo.toml`, `crates/server/src/main.rs`
- Create: `web/Cargo.toml`, `web/src/main.rs`
- Test: `crates/shared/src/operation.rs` unit tests

**Interfaces:**
- Produces: `Operation { Repository, Changes, Dependencies, Patches, Refresh }`, `Effort { Low, Medium, High, Max }`, `PatchSelection { All, High, Ids(Vec<String>) }`.
- Produces: `CreateRunRequest { directory, operation, area, reference, effort, selection, report_directory, model }` with owned `String`/`Option<String>` fields.
- Produces: `CreateRunRequest::command_spec(&self) -> Result<CommandSpec, ValidationError>` and `CommandSpec { name: &'static str, text: String, effort: Option<Effort> }`.
- Produces: `RunRecord`, `RunState`, `RunFilter`, and `ArtifactKind` Serde types used by server and web.

- [ ] **Step 1: Prepare the pinned Rust toolchain**

Install `rustup` using the official Windows installer if absent, then run `rustup toolchain install 1.88.0 --profile minimal`, `rustup default 1.88.0`, and `rustup target add wasm32-unknown-unknown`. Verify `rustc --version` reports 1.88.0 and `cargo --version` succeeds. Keep tool installation outside the repository.

- [ ] **Step 2: Write failing command-contract tests**

Cover all five exact command names, default `Medium` effort for repository/changes, area/ref text preservation, patches as `<report-directory> <selection>`, valid mixed IDs `F1,F23`, and refresh/deps with empty arguments. Add rejection cases for relative paths, invalid IDs, missing patch report/selection, and arguments supplied to refresh/deps. Add Windows cases `C:\Users\João\My Project`, `C:\repo with spaces`, and `\\server\share\repo`, asserting no quoting or normalization is inserted into area/ref/report text.

- [ ] **Step 3: Run the tests and confirm the contracts are absent**

Run: `cargo test -p opencode-security-shared command_spec -- --nocapture`
Expected: FAIL because the workspace/types/functions do not exist.

- [ ] **Step 4: Implement the minimal workspace and shared contracts**

Create workspace members `crates/shared`, `crates/server`, and `web`; use edition 2024 and resolver 3. Add Serde, `thiserror`, and `url` only where needed. Implement validation and command construction without shell quoting. `RunState` uses the spec's seven persisted states; `ArtifactKind` includes Markdown, Jsonl, Sarif, Stamp, PatchIndex, PatchesJsonl, Patch, and PatchNote.

- [ ] **Step 5: Verify shared tests and workspace checks**

Run: `cargo test -p opencode-security-shared` and `cargo check --workspace`
Expected: all command/path tests PASS; empty server/web entry points compile.

- [ ] **Step 6: Commit the testable workspace**

```bash
git add Cargo.toml Cargo.lock .gitignore rust-toolchain.toml crates web
 git commit -m "feat: add workspace and operation contracts"
```

### Task 2: Safe Configuration and SQLite History

**Files:**
- Create: `crates/server/src/config.rs`, `crates/server/src/error.rs`, `crates/server/src/history.rs`, `crates/server/migrations/0001_history.sql`
- Modify: `crates/server/Cargo.toml`, `crates/server/src/main.rs`
- Test: `crates/server/src/config.rs`, `crates/server/src/history.rs`

**Interfaces:**
- Consumes: Task 1 `RunRecord`, `RunState`, and `RunFilter`.
- Produces: `ServerConfig::from_env() -> Result<ServerConfig, ConfigError>` with `opencode_url`, `opencode_token: Option<SecretString>`, `bind_addr`, and `database_path`.
- Produces: `History::open(&Path) -> Result<Self, ServerError>`, `insert_run`, `update_run`, `get_run`, `list_runs`, and `remove_from_history`.
- Produces: `ServerError` with a sanitized public message and a redacted internal representation.

- [ ] **Step 1: Write failing configuration and history tests**

Reject `https://example.com`, private IPs, non-http(s) schemes, and non-loopback bind defaults; accept `http://127.0.0.1:4096`, `http://localhost:4096`, and `http://[::1]:4096`. Assert `Debug`/public errors never contain `OPENCODE_TOKEN` or a sample provider key. Test SQLite insert/get/update, operation/state/text filters, cursor pagination, restart persistence, and removal from history without deleting an upstream session or report.

- [ ] **Step 2: Run tests and confirm the modules are missing**

Run: `cargo test -p opencode-security-server config::tests history::tests`
Expected: FAIL because config/history modules do not exist.

- [ ] **Step 3: Implement configuration, redacted errors, and migration**

Use `secrecy::SecretString`, `url`, `rusqlite` with `bundled`, and `chrono` UTC timestamps. Store only the spec-approved metadata and nullable report/source-report paths. Use foreign-key-free single-table migration with indexes for updated time, operation, and state; parameterized queries only.

- [ ] **Step 4: Verify configuration and persistence**

Run: `cargo test -p opencode-security-server`
Expected: all loopback, redaction, filter, pagination, and restart tests PASS.

- [ ] **Step 5: Commit safe persistence**

```bash
git add crates/server
git commit -m "feat: add safe config and run history"
```

### Task 3: Typed OpenCode Client and Run Orchestration

**Files:**
- Create: `crates/server/src/opencode.rs`, `crates/server/src/runs.rs`, `crates/server/tests/support/mod.rs`
- Create: `docs/contracts/opencode-v2.5.1.openapi.json`
- Test: `crates/server/tests/run_orchestration.rs`

**Interfaces:**
- Consumes: Tasks 1–2 request/config/history interfaces.
- Produces: `OpenCodeClient` methods `info`, `list_commands`, `list_integrations`, `list_providers`, `list_models`, `create_session`, `run_command`, `interrupt`, `list_messages`, `list_forms`, `reply_form`, `list_permissions`, `reply_permission`, `fs_list`, `fs_find`, and `fs_read`.
- Produces: `RunService::create_run(CreateRunRequest) -> Result<RunRecord, ServerError>` and `RunService::cancel_run(&str) -> Result<RunRecord, ServerError>`.
- Produces: mock OpenCode fixture helpers used by all server integration tests.

- [ ] **Step 1: Save the contract and write a failing orchestration test**

Save the OpenCode V2.5.1 OpenAPI document without editing it. In the mock, assert session location/title/metadata and command body `{ name, text }`. Test successful creation, missing required command, session-create failure, command-dispatch failure persisted as `failed`, and interrupt mapping. Assert the client never requests `/api/credential`.

- [ ] **Step 2: Run the integration test**

Run: `cargo test -p opencode-security-server --test run_orchestration -- --nocapture`
Expected: FAIL because client/service are not implemented.

- [ ] **Step 3: Implement the restricted client and service**

Use Reqwest with JSON, authorization only from `ServerConfig`, explicit non-2xx handling, and `serde_json::Value` DTOs only at the OpenCode boundary. Create one session per run with `source=opencode-security-ui`, `runID`, operation, and effort metadata. Check the command allowlist at the selected directory before dispatch. Generate run IDs with UUID v4; never accept an upstream command name from the browser.

- [ ] **Step 4: Verify orchestration and existing tests**

Run: `cargo test -p opencode-security-server`
Expected: exact request bodies and all failure-state assertions PASS.

- [ ] **Step 5: Commit the integration boundary**

```bash
git add crates/server docs/contracts/opencode-v2.5.1.openapi.json
git commit -m "feat: orchestrate security runs through opencode"
```

### Task 4: Live Events, Reconciliation, and Operation Artifacts

**Files:**
- Create: `crates/server/src/events.rs`, `crates/server/src/artifacts.rs`, `crates/server/src/report.rs`
- Modify: `crates/server/src/runs.rs`, `crates/server/src/opencode.rs`
- Test: `crates/server/tests/events_and_artifacts.rs`

**Interfaces:**
- Consumes: Task 3 client/service and Task 2 history.
- Produces: `EventHub::subscribe() -> broadcast::Receiver<ServerEvent>`, `EventHub::run(shutdown)`, and `RunService::sync_run(&str)`.
- Produces: `ArtifactManager::discover(&RunRecord, &[String]) -> Result<ArtifactSet, ServerError>` and `read_artifact(&RunRecord, ArtifactKind, Option<&str>)`.
- Produces: `sanitize_markdown(&str) -> Result<String, ServerError>` for report display.

- [ ] **Step 1: Write failing event and artifact tests**

Simulate `session.execution.*`, duplicate event IDs, out-of-order completion, disconnect/reconnect, forms, and permissions. Assert duplicates do not duplicate terminal entries and reconnect calls session/message/form/permission sync before declaring state. Fixture scan/changes/deps reports, refresh with no artifacts, patches under the selected report, stale/no-patch outcomes, missing reports, ambiguous multiple new directories, `../secret`, absolute path escape, and hostile Markdown (`<script>`, `javascript:`, event attributes).

- [ ] **Step 2: Run tests and confirm the behavior is absent**

Run: `cargo test -p opencode-security-server --test events_and_artifacts -- --nocapture`
Expected: FAIL because events/artifacts/report modules are missing.

- [ ] **Step 3: Implement event reconciliation and artifact rules**

Use one upstream SSE connection with bounded Tokio broadcast, filtered server events, capped per-run log buffers, and reconnect with bounded backoff. On reconnect, reconcile authoritative resources rather than replaying. Snapshot existing report directories at run start and require exactly one corroborated new report for scan/changes/deps. Refresh succeeds with no report. Patch reads only the selected source report's `patches/` products and treats stale/declined as session outcomes.

- [ ] **Step 4: Implement safe report parsing**

Parse JSONL/stamp without changing verdicts. Render Markdown with raw HTML disabled and sanitize generated HTML/URLs with Ammonia; preserve code blocks and tables. Validate every artifact path against canonical associated report roots and an allowlisted filename pattern.

- [ ] **Step 5: Verify all server tests**

Run: `cargo test -p opencode-security-server`
Expected: reconnection, dedupe, operation-specific artifacts, traversal, and XSS tests PASS.

- [ ] **Step 6: Commit live execution support**

```bash
git add crates/server
git commit -m "feat: stream sessions and safely read artifacts"
```

### Task 5: Same-Origin HTTP API

**Files:**
- Create: `crates/server/src/http/mod.rs`, `crates/server/src/http/catalog.rs`, `crates/server/src/http/runs.rs`, `crates/server/src/http/interactions.rs`
- Modify: `crates/server/src/main.rs`
- Test: `crates/server/tests/http_api.rs`

**Interfaces:**
- Consumes: Tasks 1–4 public server interfaces.
- Produces: `build_router(AppState) -> Router` implementing every internal route in spec §7.2.
- Produces: JSON `ApiError { code, message }`, same-origin SSE `/api/events`, and static-safe server setup used by Task 10.

- [ ] **Step 1: Write failing route-contract tests**

Cover health/connection/catalog, directory listing, five run types, run list/detail/messages, cancellation, forms, permissions, reports, and event stream. Assert invalid commands/paths return 400, unknown runs 404, upstream auth errors do not leak secrets, non-loopback upstream config fails startup, and `POST /api/catalog/integrations/:id/key` returns no key. Include a mock error containing `Authorization: Bearer top-secret` and assert it is absent from response, `Debug`, and SQLite.

- [ ] **Step 2: Run the API tests**

Run: `cargo test -p opencode-security-server --test http_api -- --nocapture`
Expected: FAIL because routes are not registered.

- [ ] **Step 3: Implement the Axum facade**

Use typed extractors and shared request types; cap JSON bodies at 64 KiB except bounded report downloads. Do not add permissive CORS or a generic upstream proxy. Stream hub events as SSE with heartbeat. Clear key material from request structures after forwarding as far as Rust ownership permits; responses contain only integration connection state.

- [ ] **Step 4: Verify the complete HTTP contract**

Run: `cargo test -p opencode-security-server`
Expected: all API and previous tests PASS; no secret fixture appears in captured output.

- [ ] **Step 5: Commit the local API**

```bash
git add crates/server
git commit -m "feat: expose restricted same origin api"
```

### Task 6: Leptos Foundation, nocomponents, and Terminal Shell

**Files:**
- Create: `web/Trunk.toml`, `web/index.html`, `web/nocomponents.toml`, `web/styles/globals.css`, `web/styles/terminal.css`
- Create: `web/src/lib.rs`, `web/src/app.rs`, `web/src/api.rs`, `web/src/state.rs`, `web/src/view_model.rs`
- Create: `web/src/components/mod.rs`, `web/src/components/shell.rs`, `web/src/components/status.rs`, `web/src/components/settings.rs`, `web/src/pages/mod.rs`
- Modify: `web/Cargo.toml`, `web/src/main.rs`
- Test: `web/src/view_model.rs` unit tests and production build

**Interfaces:**
- Consumes: shared contracts and Task 5 JSON API shapes.
- Produces: `App`, `AppShell`, `ConnectionStatus`, `SettingsSheet`, and `AppState` context.
- Produces: `ApiClient` for same-origin requests and `VisualPreferences` limited to scanlines/reduced motion.
- Produces: routes `/`, `/history`, `/runs/:id`, and `/runs/:id/report` with placeholder pages replaced by later tasks.

- [ ] **Step 1: Install frontend tooling and initialize nocomponents**

Run `cargo install trunk --locked` and `cargo install nocomponents-cli --locked` if absent. From `web`, run `cargo nocli init --trunk`, then add `button card input textarea label select native_select radio_group tabs table data_table badge dialog alert_dialog sheet drawer scroll_area progress skeleton spinner toast tooltip separator empty alert dropdown_menu code`. Confirm installed sources are under `web/src/components/nc` and icons under `web/src/icons/nc`; retain `nocomponents.lock` and license notices.

- [ ] **Step 2: Write failing view-model and theme checks**

Test visual preference parsing defaults to scanlines enabled and reduced motion from the system, never storing arbitrary keys. Add static theme assertions for exact base colors `#050705` and `#090D0A`, the local monospace stack, diagonal fixed CONFIG trigger, focus-visible rules, and `prefers-reduced-motion`.

- [ ] **Step 3: Run frontend tests before the shell exists**

Run: `cargo test -p opencode-security-web --lib`
Expected: FAIL because view model/styles do not exist.

- [ ] **Step 4: Implement the app shell and design system**

Use `ThemeProvider`/`ToastProvider`, Leptos Router, and installed nocomponents. Center the canvas at 1180px; add header, online/offline status, navigation, subtle grid/scanlines, green focus rings, severity colors, responsive single-column layout, and diagonal lower-left CONFIG button opening a Sheet. Keep animation cosmetic and disabled under reduced motion.

- [ ] **Step 5: Verify WASM and browser bundle**

Run: `cargo test -p opencode-security-web --lib`, `cargo check -p opencode-security-web --target wasm32-unknown-unknown`, and `trunk build` from `web`.
Expected: tests PASS and Trunk emits `web/dist` without errors.

- [ ] **Step 6: Commit the visual foundation**

```bash
git add web Cargo.lock
git commit -m "feat: add leptos terminal application shell"
```

### Task 7: Operation Console and Directory Picker

**Files:**
- Create: `web/src/pages/console.rs`, `web/src/components/operation_selector.rs`, `web/src/components/run_form.rs`, `web/src/components/directory_picker.rs`, `web/src/components/prerequisites.rs`
- Modify: `web/src/api.rs`, `web/src/view_model.rs`, `web/src/pages/mod.rs`
- Test: `web/src/view_model.rs`, `crates/server/tests/http_api.rs` regression

**Interfaces:**
- Consumes: `ApiClient`, shared `CreateRunRequest`, and `/api/fs/list`, catalog commands/models, and `POST /api/runs`.
- Produces: `ConsolePage`, `OperationSelector`, `RunForm`, `DirectoryPicker`, and validated `RunFormModel::to_request()`.

- [ ] **Step 1: Write failing form-model tests**

Assert operation-specific visible/required fields, `medium` default, dependency/refresh network acknowledgement, patch source-report requirement, selection validation, and no mutation of Windows paths. Assert missing commands produce a prerequisites model rather than an enabled submit button.

- [ ] **Step 2: Run the frontend tests**

Run: `cargo test -p opencode-security-web --lib console`
Expected: FAIL because `RunFormModel` is absent.

- [ ] **Step 3: Implement the console**

Create five centered operation cards with concise labels and keyboard selection. Render only fields relevant to the operation, using installed inputs/selects/radio groups/dialogs. Add path entry plus accessible folder browser; never upload files. Display network/trust notices and submit to the backend, navigating to the returned run ID. Show offline/prerequisite/loading/error states without demo success data.

- [ ] **Step 4: Verify frontend and API integration build**

Run: `cargo test -p opencode-security-web --lib`, `cargo test -p opencode-security-server --test http_api`, and `trunk build` from `web`.
Expected: all tests/build PASS.

- [ ] **Step 5: Commit the operation console**

```bash
git add web crates/server/tests/http_api.rs
git commit -m "feat: configure and launch security operations"
```

### Task 8: Live Run, Forms, Permissions, and Cancellation

**Files:**
- Create: `web/src/pages/run.rs`, `web/src/components/terminal_log.rs`, `web/src/components/run_timeline.rs`, `web/src/components/permission_dialog.rs`, `web/src/components/dynamic_form.rs`
- Modify: `web/src/api.rs`, `web/src/state.rs`, `web/src/view_model.rs`, `web/src/pages/mod.rs`
- Test: `web/src/view_model.rs` interaction/reducer tests

**Interfaces:**
- Consumes: run/messages/events/forms/permissions/cancel endpoints from Task 5.
- Produces: `RunPage`, `RunViewModel::apply(ServerEvent)`, `TerminalLog`, `RunTimeline`, `DynamicForm`, and `PermissionDialog`.

- [ ] **Step 1: Write failing live-state tests**

Test event dedupe, bounded terminal entries, observed-only timeline phases, awaiting-input/running transitions, form field types, permission `once`/`always`/`reject`, mandatory second confirmation for `always`, rejection returning to authoritative sync, cancellation confirmation, and SSE reconnect triggering full run/message/form/permission reload.

- [ ] **Step 2: Run the interaction tests**

Run: `cargo test -p opencode-security-web --lib run_view`
Expected: FAIL because live run view models are absent.

- [ ] **Step 3: Implement live execution UI**

Use `web_sys::EventSource` for same-origin events, close it on page disposal, and reconcile after `server.connected`/errors. Render summarized events with expandable technical details, elapsed time, optional real tokens/cost, auto-scroll pause, interrupt AlertDialog, dynamic forms, and permission dialogs. No percentage bar unless an upstream event supplies an actual bounded value.

- [ ] **Step 4: Verify interaction and production compilation**

Run: `cargo test -p opencode-security-web --lib`, `cargo check -p opencode-security-web --target wasm32-unknown-unknown`, and `trunk build` from `web`.
Expected: PASS with no browser-only API missing from `web-sys` features.

- [ ] **Step 5: Commit live run interaction**

```bash
git add web Cargo.lock
git commit -m "feat: interact with live security sessions"
```

### Task 9: History, Reports, Patches, and Settings

**Files:**
- Create: `web/src/pages/history.rs`, `web/src/pages/report.rs`, `web/src/components/history_table.rs`, `web/src/components/findings_table.rs`, `web/src/components/report_view.rs`, `web/src/components/patch_list.rs`
- Modify: `web/src/components/settings.rs`, `web/src/api.rs`, `web/src/view_model.rs`, `crates/server/src/report.rs`
- Test: `web/src/view_model.rs`, `crates/server/tests/events_and_artifacts.rs`, `crates/server/tests/http_api.rs`

**Interfaces:**
- Consumes: history, report, integration/provider/model, key-connect, and permission-safe catalog APIs.
- Produces: `HistoryPage`, `ReportPage`, `FindingsTable`, `ReportView`, `PatchList`, and complete `SettingsSheet`.

- [ ] **Step 1: Add failing report/history/settings tests**

Cover empty/loading/filter/pagination models, verified versus unverified banners, severity counts only from JSONL/stamp, OSV labels, Markdown sanitization, all download kinds, patches always `UNTESTED`, refresh without report action, and stale patch outcome. Assert settings list connection state without secrets, key field clears after successful save, key is absent from localStorage/view state after submission, and model choices include only enabled models.

- [ ] **Step 2: Run the new tests**

Run: `cargo test -p opencode-security-web --lib` and `cargo test -p opencode-security-server report`
Expected: FAIL on the new behavior before implementation.

- [ ] **Step 3: Implement history and report screens**

Use nocomponents table/data-table, badges, skeleton, empty, tabs, and code components. Provide filters and cursor pagination, truthful status/verification, sanitized Markdown, findings, coverage/intel/revision metadata, downloads, and patch notes/diffs with no apply action.

- [ ] **Step 4: Complete the diagonal settings panel**

Show OpenCode version/public URL, integration/provider connection state, key form, enabled model selector, and visual toggles. Forward keys only to the same-origin backend; clear input immediately after the request settles and retain no secret in application state. Persist only visual preferences.

- [ ] **Step 5: Verify all frontend/server behavior**

Run: `cargo test --workspace`, `cargo check -p opencode-security-web --target wasm32-unknown-unknown`, and `trunk build` from `web`.
Expected: all tests and production WASM build PASS.

- [ ] **Step 6: Commit the complete user workflow**

```bash
git add web crates/server
git commit -m "feat: add history reports patches and settings"
```

### Task 10: Production Serving, Documentation, and Full Verification

**Files:**
- Modify: `crates/server/src/main.rs`, `crates/server/src/http/mod.rs`, `README.md`, `.env.example`, `.gitignore`
- Create: `crates/server/tests/production.rs`
- Test: complete workspace and release builds

**Interfaces:**
- Consumes: every previous task.
- Produces: release Axum server serving `web/dist` with SPA fallback and a documented local startup/configuration workflow.

- [ ] **Step 1: Write failing production-serving tests**

Assert `/` returns the app shell, unknown client routes receive `index.html`, missing assets return 404, API routes are not swallowed by SPA fallback, dotfiles/database are never served, and the listener defaults to loopback. Document that security scans require the separately installed skill and authorized repository.

- [ ] **Step 2: Run the production tests**

Run: `cargo test -p opencode-security-server --test production`
Expected: FAIL until static serving/fallback is implemented.

- [ ] **Step 3: Implement production serving and documentation**

Use Tower HTTP static services with bounded cache policy for hashed assets and no directory listing. Add README prerequisites, Rust/Trunk setup, development commands, production build/run, environment variables, threat/trust notes, and explicit statement that patches are not applied. `.env.example` contains placeholders only; ignore `.env`, SQLite, `dist`, target, and real reports.

- [ ] **Step 4: Run all required verification**

Run, in order:
1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace`
4. `trunk build --release` from `web`
5. `cargo build -p opencode-security-server --release`

Expected: every command exits 0. No real scan or external provider call is required; integration evidence comes from the versioned OpenCode mock.

- [ ] **Step 5: Inspect the final repository state**

Run `git status --short` and inspect the release output paths. Confirm no secrets, database, build artifacts, or unrelated Desktop files are tracked. Do not claim a live OpenCode scan was performed.

- [ ] **Step 6: Commit the production-ready application**

```bash
git add README.md .env.example .gitignore crates/server Cargo.lock
git commit -m "chore: finalize production build and documentation"
```

## Self-Review Result

- Spec coverage: all five operations, local-only topology, secrets, history, artifacts, forms, permissions, visual system, accessibility, and release verification map to Tasks 1–10.
- Type consistency: shared operation/run/artifact types flow from Task 1 through server and web without alternate command names or status values.
- Review focus: each of the five high-risk input classes has concrete unit or integration coverage in its owning task.
- Proportion: steps define interfaces, exact assertions, commands, and deliverables; implementation bodies remain with the executor.
