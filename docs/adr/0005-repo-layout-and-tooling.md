---
id: ADR-0005
title: Repository layout, toolchains, dependency policy, and CI
status: accepted
date: 2026-12-14
deciders: [Joshua Farr]
supersedes: null
superseded_by: null
related: [ADR-0002, ADR-0003, ADR-0004]
---

# ADR-0005: Repository layout, toolchains, dependency policy, and CI

## Context
ADRs 0002–0004 fix the stack: **Tauri 2** native apps (desktop and mobile), a **Rust core** split into layered crates
(`bt-units` → `bt-calc` → later `bt-domain` → app crate), and a **React + TypeScript + Vite** UI with command bindings generated
from Rust. Several rules from those ADRs need mechanical enforcement:
- **Core purity:** `bt-*` crates have no Tauri, I/O, clock, or randomness dependencies.
- **No panics in core:** the lints from ADR-0003.
- **No drift in generated bindings.**
- **A browser-plus-mock UI dev and test loop.**

The repo (`github.com/farrcraft/brewtheory`, historically GPL-3.0) still contains the 2022 Go/Electron code at its root. That code has no
role in the new stack. Most work will be done by AI agents, so the repo needs **one obvious way** to build, test, and check
everything, the same locally and in CI, on Windows, macOS, and Linux.

## Decision drivers
1. **D1 One entry point:** a small set of commands (`check`, `test`, `dev`, …) that agents and humans run identically, locally and in CI.
2. **D2 Cross-platform dev:** works on Windows (the primary dev machine), macOS (needed for iOS builds), and Linux (CI).
3. **D3 Enforcement over convention:** architectural rules are checked by tools, not by review alone.
4. **D4 Supply-chain hygiene:** reproducible builds, reviewed dependency updates, license and advisory checks, secret scanning.
5. **D5 Fast feedback:** PR checks finish quickly. Expensive native builds run when they add value.
6. **D6 Clean slate:** the legacy code doesn't confuse agents or tools, and its history stays available.

---

## Decision 1: Repository strategy and legacy code

**Options:** (a) a new repository; (b) the same repository with legacy code removed from the default branch; (c) an orphan branch.

**Decision: (b).**
- Tag the current head as **`legacy-2022`**.
- In one commit, remove all legacy code from the working tree: `cmd/`, `desktop/`, `internal/`, `proto/`, `third_party/`,
  `vendor/`, `go.mod`, `go.sum`, `Makefile`. This keeps issues, stars, and history in one place, and leaves agents no legacy
  code to wander into.
- `docs/legacy/` stays as read-only history (per the process docs).
- **The default branch is renamed from `master` to `main`** (owner decision, 2026-12-14). Use GitHub's branch rename, which
  retargets open PRs and branch protection and redirects old `master` URLs. Then update local clones
  (`git branch -m master main`, `git fetch origin`, `git branch -u origin/main main`, `git remote set-head origin -a`).
  Do the rename before branch protection and CI are set up, so that both are created against `main`.
- **The license changes to MIT** for all work going forward (owner decision, 2026-12-14). Replace `LICENSE` with the MIT text
  in the same cleanup commit, and set `license = "MIT"` in every `Cargo.toml` and `package.json`. The project has a single
  copyright holder, so no third-party consent is needed. Code under the `legacy-2022` tag stays available under its original
  GPL-3.0 terms.

## Decision 2: Layout (one repo for Rust and JS)

```
brewtheory/
├─ Cargo.toml                 # Cargo workspace: [workspace], shared deps, [workspace.lints]
├─ Cargo.lock
├─ rust-toolchain.toml        # pinned stable Rust + targets (wasm not needed; android/ios targets listed)
├─ deny.toml                  # cargo-deny: licenses, advisories, sources, bans (core purity)
├─ package.json               # root scripts only; "packageManager" pins pnpm
├─ pnpm-workspace.yaml
├─ pnpm-lock.yaml
├─ .node-version              # pinned Node LTS
├─ justfile                   # the single task entry point (Decision 4)
├─ CLAUDE.md                  # agent entry point: process pointers, commands, conventions
├─ crates/
│  ├─ bt-units/               # ADR-0003
│  └─ bt-calc/                # ADR-0003 (bt-domain added later)
├─ apps/
│  └─ brewtheory/             # the Tauri app
│     ├─ package.json         # React UI package
│     ├─ vite.config.ts
│     ├─ index.html
│     ├─ src/                 # React + TS UI
│     │  ├─ bindings/         # GENERATED from Rust (tauri-specta); never hand-edited
│     │  └─ commands/         # the single command client + its mock implementation (ADR-0004)
│     ├─ e2e/                 # Playwright tests (browser + mock build)
│     └─ src-tauri/           # app crate: commands, DTOs, adapters; a Cargo workspace member
│        ├─ Cargo.toml
│        ├─ tauri.conf.json
│        ├─ capabilities/
│        └─ gen/              # Tauri mobile projects (android/, apple/), committed per Tauri guidance
├─ docs/
└─ .github/
   ├─ workflows/
   └─ pull_request_template.md
```

Notes:
- **`crates/` vs `apps/`:** reusable, platform-free code lives in `crates/`. Deployable apps live in `apps/`. A shared TS
  package area (`packages/`) is added only when a second TS consumer exists.
- **The app crate is a Cargo workspace member.** `cargo test --workspace` and clippy cover everything.
- **Crate names** `bt-units` and `bt-calc` are confirmed as proposed in ADR-0003.

## Decision 3: Toolchains

| Concern | Decision | Rationale |
|---|---|---|
| Rust | Stable, **pinned to an exact version** in `rust-toolchain.toml` (with components `rustfmt`, `clippy` and the mobile targets); bumped deliberately via automated PRs | Reproducible across machines and CI. No MSRV policy is needed: this is an application, not a published library |
| Rust edition | 2024 | ADR-0003 |
| Node | Current **Active LTS**, pinned in `.node-version` | Most version managers and `actions/setup-node` read it |
| JS package manager | **pnpm**, pinned via `packageManager` (Corepack) | Strict dependency isolation (no phantom deps), fast, good workspaces. *Alternatives:* npm (slower, looser), Bun (less mature for this toolchain), Yarn (no advantage) |
| Tauri CLI | The `@tauri-apps/cli` dev dependency (pnpm), version-locked | No global installs needed |

## Decision 4: Task runner (single entry point)

**Options:** (a) npm scripts only; (b) Make; (c) `cargo xtask`; (d) **`just`**.

**Decision: `just`.**
- It is a single small binary that works on Windows, macOS, and Linux. On Windows it is configured to use PowerShell or
  Git Bash, so no Make or POSIX quirks.
- The recipes are readable and agents use them reliably. `cargo xtask` is kept in reserve for logic too complex for a recipe
  (e.g. custom checks written in Rust).

Canonical recipes (the contract that `CLAUDE.md` and CI use):

| Recipe | Does |
|---|---|
| `just setup` | Install JS deps, verify toolchains |
| `just dev` | Run the UI in the browser against **mock commands** (fast loop, no native build) |
| `just dev-app` | Run the full Tauri desktop app |
| `just fmt` | Format everything (rustfmt + Prettier) |
| `just lint` | clippy (workspace lints, `-D warnings`) + ESLint + `tsc --noEmit` |
| `just test` | `cargo test --workspace` (including proptest) + Vitest |
| `just e2e` | Playwright against the browser-plus-mock build |
| `just bindings` | Regenerate TS bindings from Rust |
| `just deps` | cargo-deny (licenses, advisories, sources, core-purity bans) + JS audit |
| `just check` | **Everything a PR must pass:** fmt-check, lint, test, bindings drift, deps, docs lint |
| `just build-desktop` / `build-android` / `build-ios` | Native builds |

## Decision 5: Lint, format, and enforcement

- **Rust:**
  - `rustfmt` (default config).
  - Clippy with `[workspace.lints]` in the root `Cargo.toml`.
  - Core crates (`bt-*`) add ADR-0003's stricter lints (`unsafe_code = "forbid"`, deny `unwrap_used`, `expect_used`, `panic`,
    `indexing_slicing`) in their own manifests.
- **TypeScript:**
  - `tsc` in strict mode.
  - **ESLint** (flat config) with typescript-eslint's type-checked rules and `eslint-plugin-react-hooks`. The hooks rules are the
    main guard against the React pitfalls named in ADR-0004.
  - **Prettier** for formatting. *Alternative:* Biome (faster, single tool). It's rejected for now because the React hooks rule
    set is most authoritative in ESLint. Revisit if lint time becomes a problem.
- **Core purity (ADR-0003):**
  - `cargo-deny` `[bans]` rules forbid `tauri*`, async runtimes, HTTP/network, and filesystem crates for `bt-*`.
  - A small `cargo metadata`-based check (a `just` recipe) asserts the allowed dependency direction between workspace crates
    (`app → domain → calc → units`).
- **Bindings drift:** CI runs `just bindings` and fails on `git diff --exit-code`.
- **Docs lint** (from ADR-0001's follow-ups):
  - A small script validates spec, ADR, plan, and milestone front matter (required fields, allowed statuses).
  - It checks that relative links resolve and that every artifact appears in its index.
- **Pre-commit hooks** are optional (e.g. lefthook running `just fmt` + fast lints). **CI is the authority.**

## Decision 6: Dependency and supply-chain policy

- **Lockfiles are committed** (`Cargo.lock`, `pnpm-lock.yaml`). CI installs with `--frozen-lockfile` / `--locked`.
- **JS dependencies use exact versions** (`save-exact`). Rust relies on `Cargo.lock` for exact resolution.
- **No vendoring.** Integrity comes from lockfile checksums. `cargo-deny` `[sources]` allows only crates.io; pnpm uses the npm registry only.
- **Updates come through Renovate:**
  - Grouped and scheduled weekly; one PR per ecosystem group.
  - Security updates go immediately.
  - Updates never auto-merge without passing CI, and major bumps always need human review.
  - Toolchain pins (Rust, Node, pnpm) are included.
- **Licenses:** `cargo-deny` `[licenses]` and a JS license checker enforce a **permissive allowlist** so that the shipped apps can
  be distributed under MIT terms:
  - **Allowed:** MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, 0BSD, BSL-1.0, Unicode-3.0, CC0-1.0.
  - **Allowed with care:** MPL-2.0. Its file-level copyleft is fine for unmodified dependencies; any modified MPL files must stay MPL.
  - **Denied:** GPL, LGPL, and AGPL in any version, plus any license that isn't listed. An exception needs an explicit entry in
    `deny.toml` (or the JS equivalent) with a reason.
- **Advisories:** `cargo-deny` `[advisories]` (RustSec) and `pnpm audit` (or OSV-Scanner) run on every PR and on a weekly schedule.
- **Secret scanning:** gitleaks in CI from day one, plus GitHub secret scanning and push protection enabled on the repo.
- **Before adding a dependency,** agents check: Is it maintained? Is the license allowed? Is it needed, or could a few lines of
  our own code do the job? A new runtime dependency in a core crate is noted in the PR description.

## Decision 7: CI (GitHub Actions)

| Workflow | Trigger | Runs on | Jobs |
|---|---|---|---|
| **`ci`** | every PR + push to `main` | ubuntu | `just check` (fmt, lint, test, bindings drift, deps, docs lint, gitleaks); `just e2e` |
| **`build`** | PRs touching `apps/` or `crates/` (path filter), + `main` | ubuntu, windows, macos | Desktop build (`tauri build`, unsigned) as a compile-and-package smoke test |
| **`mobile`** | `main` + nightly + manual dispatch | ubuntu (Android), macos (iOS) | Android build; iOS simulator build (unsigned) |
| **`security`** | weekly schedule | ubuntu | Advisory re-scan of locked deps |
| **`release`** | tag `v*` | matrix | Deferred: signing, notarization, and distribution get their own ADR when there is something to release |

- Caching: `Swatinem/rust-cache` and the pnpm store cache, to keep PR feedback fast (D5).
- Branch protection on `main`: PRs required; the `ci` and `build` checks required; linear history (squash merge).

## Decision 8: Git and PR conventions

- **Trunk-based:** short-lived branches off `main`, merged with squash via PR.
- **The PR template** (from ADR-0001 and `docs/process/lifecycle.md`) requires the plan task and AC references
  (`PLAN-0004/T3`, `SPEC-0002/AC-1`), a verification summary, and docs-updated checkboxes.
- **Commit and PR titles** are imperative and concise. Conventional Commits prefixes are *optional*, not enforced.
- **`CLAUDE.md`** at the repo root is the agent entry point. It points to `docs/process/`, lists the `just` recipes, and
  summarizes the hard rules (core purity, no UI domain logic, generated bindings, docs updates). It stays short and links out
  rather than duplicating.

---

## Consequences
- **Positive:**
  - One command (`just check`) defines "green" for agents, humans, and CI.
  - The architectural rules from ADR-0002 to ADR-0004 are mechanically enforced.
  - Reproducible toolchains everywhere.
  - Supply-chain and license hygiene from the first commit.
  - Legacy code is out of the way but preserved under a tag.
  - The permissive MIT license keeps reuse simple, and the dependency allowlist keeps it true for the shipped binaries.
- **Negative / trade-offs:**
  - Contributors must install `just` and pnpm (both small; `just setup` checks for them).
  - Native and mobile builds are slow and only partly gated on PRs.
  - iOS builds need macOS runners, which cost more.
  - Several small custom checks (crate-direction and docs lint) to maintain.
  - The MIT allowlist excludes copyleft libraries, so some otherwise useful dependencies are unavailable.
- **Follow-ups:**
  - **Implementation:** an M0 plan (`PLAN-0001`) for the repo skeleton: rename `master` → `main`, tag legacy, remove legacy code, switch `LICENSE` to MIT, workspace scaffolding,
    `justfile`, CI workflows, `CLAUDE.md`, PR template, Renovate config, docs lint. Spike 1 (the hello-calculator app) builds on that skeleton.
  - **ADR: release, signing, and distribution** (Apple Developer Program, Windows code signing, Android keystore, update channel) once there's a release candidate.
  - **Testing strategy ADR:** test pyramid, coverage expectations, golden-data conventions, native smoke tests.
  - Reference data (styles, ingredient catalogs) is licensed separately from code. The reference-data ADR must confirm that
    any dataset's license allows redistribution inside an MIT-licensed app.

## References
- [ADR-0001](0001-record-architecture-decisions.md), [ADR-0002](0002-platform-and-local-first-architecture.md),
  [ADR-0003](0003-rust-core-conventions.md), [ADR-0004](0004-ui-framework.md)
- Tauri 2 docs: project structure, mobile (`gen/`), CI with `tauri-action`
- `just`, pnpm, cargo-deny, Renovate, gitleaks, tauri-specta, Playwright docs

## Status history
- 2026-12-14: proposed
- 2026-12-14: accepted
- 2026-12-21: Decision 7 superseded by [ADR-0007](0007-change-scoped-ci.md) (change-scoped CI checks). The other
  decisions stand.
