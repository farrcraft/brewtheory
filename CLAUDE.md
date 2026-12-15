# BrewTheory

A brewer's personal workbench for designing recipes, running brew day, and tracking every batch.
It works anywhere, even offline in the garage. See [docs/vision.md](docs/vision.md).

The project is being **rebuilt from scratch**. Current milestone: **M0 Discovery & Foundations**
([docs/roadmap/](docs/roadmap/README.md)).

## Stack (accepted ADRs, in [docs/adr/](docs/adr/README.md))
- **Tauri 2** native apps for desktop and mobile; local-first, fully offline ([ADR-0002](docs/adr/0002-platform-and-local-first-architecture.md))
- **Rust core** in layered crates `bt-units` → `bt-calc` → (`bt-domain`) → app crate ([ADR-0003](docs/adr/0003-rust-core-conventions.md))
- **React + TypeScript + Vite** UI in the Tauri webview ([ADR-0004](docs/adr/0004-ui-framework.md))
- Cargo + pnpm workspaces, `just` task runner, GitHub Actions; **MIT** license; default branch `main` ([ADR-0005](docs/adr/0005-repo-layout-and-tooling.md))

## How we work
This is a docs-as-code, AI-driven SDLC ([ADR-0001](docs/adr/0001-record-architecture-decisions.md)). Before starting any
task, read:
1. [docs/process/ai-workflow.md](docs/process/ai-workflow.md): roles, the session protocol, and guardrails
2. [docs/process/lifecycle.md](docs/process/lifecycle.md): artifact statuses and the Definition of Ready and Done
3. The artifact you are working on (spec, plan, or task), plus the ADRs and specs it links to

Each session plays **one role on one artifact** (draft a spec, draft an ADR, write a plan, implement one plan task, or review).

## Hard rules
- **Only the owner accepts.** Never set a spec or ADR to `accepted`, or a plan to `approved`, on your own.
- **Decisions go in ADRs.** A new architectural decision becomes a `proposed` ADR. It is never buried in code or PR text.
  If an implementation must deviate from an accepted spec or ADR, stop and surface the conflict.
- **Legacy technology carries no weight.** `docs/legacy/` and `reference/` inform features and domain understanding only.
  Never edit them.
- **Core purity:** `bt-*` crates have no I/O, Tauri, async runtime, clock, or randomness dependencies, and no panics
  (`unwrap`, `expect`, `panic!`, or indexing).
- **All units and calculations live in Rust.** The UI never converts units or applies domain rules.
- **Formulas cite their sources** and state their validity ranges. Calculations have golden tests and property tests.
- **TS bindings are generated** from Rust. Never hand-edit them.
- **Docs change with the code.** Update the spec, plan checklist, and indexes in the same PR.
- **Dependencies:** licenses must be MIT-compatible and permissive (no GPL, LGPL, or AGPL); exact versions; lockfiles committed.

## Commands
> **Not yet available.** The `just` recipes are created by [PLAN-0001](docs/plans/0001-repo-skeleton.md). Once they
> exist, `just check` defines green for every PR. Planned recipes: `setup`, `dev` (UI in the browser with mock
> commands), `dev-app`, `fmt`, `lint`, `test`, `e2e`, `bindings`, `deps`, `check`, `build-desktop`.

## Repository state
Until PLAN-0001 task T4 runs, the repo root still contains the **2022 Go/Electron code** (`cmd/`, `desktop/`, `internal/`,
`proto/`, `third_party/`, `vendor/`, `go.*`, `Makefile`). It is slated for removal, so ignore it and don't build on it.
It will be preserved under the `legacy-2022` tag.
