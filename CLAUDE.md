# BrewTheory

A brewer's personal workbench for designing recipes, running brew day, and tracking every batch.
It works anywhere, even offline in the garage. See [docs/vision.md](docs/vision.md).

The project is being **rebuilt from scratch**. Current milestone: **M0 Discovery & Foundations**
([docs/roadmap/](docs/roadmap/README.md)).

## Stack (accepted ADRs, in [docs/adr/](docs/adr/README.md))
- **Tauri 2** native apps for desktop and mobile; local-first, fully offline ([ADR-0002](docs/adr/0002-platform-and-local-first-architecture.md))
- **Rust core** in layered crates `bt-units` → `bt-calc` → (`bt-domain`) → app crate ([ADR-0003](docs/adr/0003-rust-core-conventions.md))
- **React + TypeScript + Vite** UI in the Tauri webview ([ADR-0004](docs/adr/0004-ui-framework.md)): native HTML elements,
  CSS Modules, and design tokens ([ADR-0010](docs/adr/0010-ui-components-and-styling.md)).
  Tokens and usage rules: [docs/design/](docs/design/README.md).
  Our own router and plain React state; follow its React conventions in any UI work ([ADR-0011](docs/adr/0011-ui-architecture.md))
- Cargo + pnpm workspaces, `just` task runner, GitHub Actions; **MIT** license; default branch `main` ([ADR-0005](docs/adr/0005-repo-layout-and-tooling.md)); CI scoped to
  the change ([ADR-0007](docs/adr/0007-change-scoped-ci.md))

## How we work
This is a docs-as-code, AI-driven SDLC ([ADR-0001](docs/adr/0001-record-architecture-decisions.md)). Before starting any
task, read:
1. [docs/process/ai-workflow.md](docs/process/ai-workflow.md): roles, the session protocol, and guardrails
2. [docs/process/lifecycle.md](docs/process/lifecycle.md): artifact statuses and the Definition of Ready and Done
3. The artifact you are working on (spec, plan, or task), plus the ADRs and specs it links to

Each session plays **one role on one artifact** (draft a spec, draft an ADR, write a plan, implement one plan task, or review).

## Hard rules
- **Only the owner accepts.** Never set a spec to `accepted`, or a plan to `approved`, on your own. An ADR's PR is its
  proposal and the owner's merge is its acceptance, so write a new ADR as `accepted` from the start.
- **Decisions go in ADRs.** A new architectural decision becomes an ADR in a PR. It is never buried in code or PR text.
  If an implementation must deviate from an accepted spec or ADR, stop and surface the conflict.
- **Legacy technology carries no weight.** `docs/legacy/` and `reference/` inform features and domain understanding only.
  Never edit them. The 2022 Go/Electron code lives only under the `legacy-2022` tag (GPL-3.0). Don't restore or build on it.
- **Core purity:** `bt-*` crates have no I/O, Tauri, async runtime, clock, or randomness dependencies, and no panics
  (`unwrap`, `expect`, `panic!`, or indexing; tests are exempt). The crate manifests' lints, `crates/clippy.toml`,
  `cargo xtask check-arch` (layer direction and per-layer dependency allowlist), and `cargo xtask deny-core` enforce this.
  Don't loosen them to make code compile.
- **All units and calculations live in Rust.** The UI never converts units or applies domain rules. ESLint's
  `boundary/no-arithmetic` rejects arithmetic, rounding, and number parsing in it. Code that measures pixels or counts disables it with a reason.
- **Formulas cite their sources** and state their validity ranges. Calculations have golden tests and property tests.
  `cargo xtask check-citations` (in `just lint`) requires `# Source` and `# Validity` doc sections on every public
  calculation (a `pub fn` returning `Calculated`), every `f64`/`f32` `const` or `static` in `bt-*`, and every public free
  function in `bt-units` (minus a listed exemption set). The rules live in `xtask/src/citations.rs`.
- **TS bindings are generated** from Rust (`just bindings`, into `apps/brewtheory/src/bindings/`). Never hand-edit them.
  The mock client answers only from fixtures in `apps/brewtheory/src/commands/<feature>/fixtures/`, which are
  generated too (`just fixtures`): list a request in `src-tauri/examples/export_fixtures/`, never write an answer by hand.
  The app crate's `mock_fixtures` test fails if they are stale.
- **Every error, warning, and note code has a text** in `apps/brewtheory/src/messages/`. List a new code in
  `src-tauri/examples/export_fixtures/fixtures/messages.rs`, run `just fixtures`, and the UI's tests ask for its text.
- **Code is organized by feature** ([ADR-0008](docs/adr/0008-code-organization.md)). A feature's commands, DTOs, and logic
  live in its own folder, and its command client in `src/commands/<feature>/`. Features never import each other: shared
  code moves down to `boundary/`, `calculator/`, `session.rs`, `storage.rs`, or a `bt-*` crate. Commands only forward, and the session only holds state.
  `cargo xtask check-structure`, clippy, and ESLint (all in `just lint`) reject imports between features, files over 400
  lines, functions over 100, and TypeScript complexity over 15; tests are exempt. Split by responsibility rather than
  at the limit. An exception needs a reason: `LONG_FILES` in `xtask/src/structure/length.rs` for a Rust file,
  `#[expect(clippy::too_many_lines, reason = "…")]` for a function, `eslint-disable <rule> -- <reason>` in TypeScript.
- **Docs change with the code.** Update the spec, plan checklist, and indexes in the same PR.
- **Dependencies:** licenses must be MIT-compatible and permissive (no GPL, LGPL, or AGPL). JS versions are exact
  (`save-exact`); Rust resolves exactly through `Cargo.lock`. Lockfiles are committed. `just deps` checks licenses
  (`deny.toml`, `tools/repo-tools/js-licenses.json`) and advisories. The About screen lists every license that ships, and the UI
  build fails if a package has no license text: add it to `tools/repo-tools/third-party.json`.
- **Agents push only task branches.** Commit on a task branch, then push it. Never push to `main` and never force-push;
  the owner merges.

## Commands
Every task runs through [`just`](https://just.systems); run `just` to list the recipes. Tool prerequisites are in the
[README](README.md#development). **`just check` defines green for every PR**, and CI runs the same recipe. A docs-only
PR (only Markdown, none under `.github/`) runs just its docs lint in CI, and `main` always runs the full check
([ADR-0007](docs/adr/0007-change-scoped-ci.md)).

| Recipe | What it does |
|---|---|
| `just setup` | Check tool versions, then install the Rust toolchain, JS dependencies, and the Playwright browsers (Chromium, WebKit) |
| `just dev` | UI in the browser against **mock** commands (no native build) |
| `just dev-app` | Full Tauri desktop app |
| `just fmt` / `just fmt-check` | rustfmt + Prettier (Markdown isn't formatted; `docs-lint` covers docs) |
| `just lint` | clippy `-D warnings`, `cargo xtask check-arch`, `cargo xtask check-citations`, `cargo xtask check-structure`, `tsc`, ESLint, design tokens |
| `just test` | `cargo test` (incl. proptest), Vitest, the repo tools' tests |
| `just e2e` | Playwright on Chromium and WebKit against the browser build with mocks (not part of `check`; CI runs it) |
| `just bindings` / `just bindings-check` | Regenerate the TS bindings / fail if the committed ones are stale |
| `just fixtures` | Regenerate the mock client's fixtures from the real commands (`just test` fails if they are stale) |
| `just deps` | cargo-deny, core-purity bans, `pnpm audit`, JS license check, a license text for everything that ships |
| `just docs-lint` | Front matter, statuses, indexes, and links in `docs/` |
| `just check` | `fmt-check` + `lint` + `test` + `bindings-check` + `deps` + `docs-lint` |
| `just build-desktop` | Unsigned desktop build |
| `just build-android` | Unsigned debug APK (`--target x86_64` for the emulator only). Setup: [README](README.md#android) |
| `just build-ios` | Unsigned debug simulator app for Apple silicon; macOS only. Setup: [README](README.md#ios) |

Before opening a PR, run `just check`, plus `just e2e` if the UI changed. Fill in
[the PR template](.github/pull_request_template.md). The required CI checks are `ci` and `build`.
The macOS desktop build isn't required, because GitHub often has no runner for it. If it ran and failed, treat that as real
([ADR-0009](docs/adr/0009-macos-build-not-required.md)).

## Repository layout
`crates/bt-*` (pure Rust core) · `apps/brewtheory/` (React UI; `src-tauri/` is the app crate) · `xtask/` (Rust checks) ·
`tools/repo-tools/` (docs lint, JS licenses, setup doctor) · `tools/native-smoke/` (Appium, for the `mobile` workflow) · `docs/` (specs, ADRs, plans, design, process).
