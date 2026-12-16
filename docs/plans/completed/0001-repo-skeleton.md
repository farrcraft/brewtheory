---
id: PLAN-0001
title: Repository skeleton — clean slate, workspaces, tooling, CI
status: done
created: 2026-12-14
updated: 2026-12-15
spec: null               # infrastructure plan; implements ADR-0005 (no product spec)
milestone: M0
adrs: [ADR-0001, ADR-0002, ADR-0003, ADR-0004, ADR-0005]
---

# PLAN-0001: Repository skeleton

## Scope
This plan implements [ADR-0005](../../adr/0005-repo-layout-and-tooling.md) and the enforcement hooks that ADR-0002 to ADR-0004 rely on.
It produces an **empty but fully wired** repository: `just check` is green locally and in CI, the architectural rules are
mechanically enforced, and agents have a `CLAUDE.md` entry point.

This is infrastructure, so it has no product spec. Its verification targets are the plan criteria (**PC-n**) below.

**Deferred to PLAN-0002 (Spike 1: hello calculator, from ADR-0002, ADR-0003 and ADR-0004):**
- Real calculation code and `uom` evaluation.
- Mobile project generation (`tauri android init` / `ios init`) and the `mobile` CI workflow.
- Measurements on iOS and Android.

### Plan criteria
- **PC-1** The default branch is `main` on GitHub and locally. `master` no longer exists on the remote.
- **PC-2** Tag `legacy-2022` exists on the remote and points to the last commit that contains the legacy code.
- **PC-3** The working tree has no legacy code. `LICENSE` is MIT, and every manifest declares `license = "MIT"`.
- **PC-4** The layout matches ADR-0005 Decision 2: Cargo workspace, `crates/bt-units` and `crates/bt-calc`, `apps/brewtheory`
  with `src-tauri` as a workspace member, and a pnpm workspace.
- **PC-5** `just setup`, `just fmt`, `just lint`, `just test`, `just e2e`, `just bindings`, `just deps`, and `just check` all run
  successfully on Windows (the primary dev machine) and on Linux CI.
- **PC-6** `just dev` serves the UI in a browser against **mock commands**. `just dev-app` launches the desktop app, and one real
  command round-trips (UI → Rust → UI) using **generated** TS bindings.
- **PC-7** The enforcement checks fail when their rule is broken. Each check is verified by a deliberate violation that is
  shown failing and then reverted:
  - (a) a core crate depending on a banned crate,
  - (b) a wrong-direction workspace dependency,
  - (c) `unwrap()` in a core crate,
  - (d) stale bindings,
  - (e) a docs front-matter error,
  - (f) a disallowed license.
- **PC-8** The CI workflows `ci`, `build`, and `security` are green on a PR. gitleaks runs. Renovate is configured.
- **PC-9** Branch protection on `main` requires PRs and the `ci` and `build` checks. Secret scanning and push protection are enabled.
- **PC-10** `CLAUDE.md` and the PR template exist and match `docs/process/`.

## Approach
- **Bootstrap order:**
  1. Preserve and commit the docs.
  2. Rename the branch.
  3. Tag the legacy code, then remove it.
  4. Build the skeleton bottom-up: Rust → app → tooling → CI.
  5. Turn on protection last.
- **Direct commits until T4.** T1–T4 commit straight to `main` because no CI or protection exists yet. From T5 on, all work
  goes through PRs, so the CI built in T8 can validate itself.
- **Scaffold the app from the official template**, `create-tauri-app` with React + TS and pnpm, then reshape it to the
  ADR-0005 layout. This is preferred over hand-writing Tauri config.
- **Keep code minimal.** Each crate gets one trivial public function and a test, so every tool has real input. A single
  `app_info` command (returns the app name and version) is enough to prove the bindings, mock, and E2E path.
- **Keep custom checks small and reproducible across platforms:**
  - **Crate direction:** a short Rust `xtask`, or a script over `cargo metadata`, run through `just`.
  - **Docs lint:** a TypeScript script run with Node, validating front matter, statuses, links, and index membership.

## Affected areas
| Path | Change |
|---|---|
| `cmd/ desktop/ internal/ proto/ third_party/ vendor/ go.mod go.sum Makefile` | **Removed** (preserved under `legacy-2022`) |
| `LICENSE`, `README.md`, `.gitignore`, `.gitattributes` | Rewritten for MIT and the new stack |
| `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `deny.toml` | New (workspace, lints, pinned toolchain, deny policy) |
| `crates/bt-units/`, `crates/bt-calc/` | New, minimal |
| `apps/brewtheory/` | New Tauri + React app |
| `package.json`, `pnpm-workspace.yaml`, `pnpm-lock.yaml`, `.node-version`, `.npmrc` | New (`save-exact=true`) |
| `justfile`, `xtask/` or `tools/` | New task runner and custom checks |
| `eslint.config.js`, `.prettierrc`, `.prettierignore`, `rustfmt.toml` (only if needed) | New |
| `.github/workflows/{ci,build,security}.yml`, `.github/pull_request_template.md`, `renovate.json` | New |
| `CLAUDE.md` | Exists (created early); commands section completed in T9 |
| `docs/` | Status updates; the M0 checklist |

## Tasks

### T1: Commit the M0 docs
- **Criteria:** none (preserves work)
- **Depends on:** none · **Parallel:** no · **Actor:** agent, with owner approval to commit
- **Work:** Commit the inventory, process, templates, ADR-0001 to ADR-0005, vision, roadmap, this plan, the `docs/legacy/`
  move, and the `.gitignore` entry for `reference/`, to `master`. Push.
- **Verification:** `git status` is clean, apart from untracked `reference/` (ignored). Owner pushes manually; `git status -sb` shows `master` level with `origin/master`.
- [x] done (`ded85b0`)

### T2: Rename the default branch to `main`
- **Criteria:** PC-1
- **Depends on:** T1 · **Parallel:** no · **Actor:** owner, or an agent with explicit approval (this changes the public repo)
- **Work:**
  - `gh api -X POST repos/farrcraft/brewtheory/branches/master/rename -f new_name=main`
  - Locally: `git branch -m master main && git fetch origin && git branch -u origin/main main && git remote set-head origin -a`.
- **Verification:**
  - `gh repo view --json defaultBranchRef` shows `main`.
  - `git ls-remote --heads origin` lists no `master`.
- [x] done (verified: GitHub default branch `main`, no remote `master`)

### T3: Tag the legacy code
- **Criteria:** PC-2
- **Depends on:** T2 · **Parallel:** no · **Actor:** agent, with approval to push the tag
- **Work:** `git tag -a legacy-2022 -m "Final state of the 2022 Go/Electron codebase (GPL-3.0)"` on the current `main` head. The owner pushes the tag.
- **Verification:** `git ls-remote --tags origin legacy-2022` resolves to the expected commit.
- [x] tag created locally on `ded85b0` (annotated tag object `b916f9a`); pushed by the owner with T10, see the 2026-12-15 T10 changelog entry

### T4: Clean slate and MIT license
- **Criteria:** PC-3
- **Depends on:** T3 · **Parallel:** no · **Actor:** agent (last direct commit)
- **Work:**
  - `git rm` all legacy paths (see Affected areas).
  - Replace `LICENSE` with the MIT text (© 2026 Joshua Farr).
  - Rewrite the root `README.md`: what BrewTheory is, its status, links to `docs/`, and a note on `legacy-2022`.
  - Replace `.gitignore` for Rust, Node, Tauri, and OS cruft, keeping `reference/`.
  - Review `.gitattributes`, including line-ending normalization (`* text=auto eol=lf`) for a Windows dev box.
- **Verification:**
  - `git ls-files` shows only `docs/`, `LICENSE`, `README.md`, and dotfiles.
  - `LICENSE` is MIT.
  - `git show legacy-2022 --stat` still has the legacy code.
- [x] done (local commit; awaiting owner push)

### T5: Rust workspace and core crates
- **Criteria:** PC-4 (partial), PC-5 (partial), PC-7a/b/c/f
- **Depends on:** T4 · **Parallel:** no · **Actor:** agent · **PR:** yes
- **Work:**
  - Root `Cargo.toml` workspace (resolver 3, edition 2024, `license = "MIT"`), shared `[workspace.dependencies]`, and
    `[workspace.lints]` (clippy `-D warnings` baseline).
  - `rust-toolchain.toml` pinned to the current stable (1.99.1 at the time of writing), with `rustfmt` and `clippy`. The
    mobile targets are added in PLAN-0002.
  - `crates/bt-units` and `crates/bt-calc`:
    - each with ADR-0003's strict lints (`unsafe_code = "forbid"`, deny `unwrap_used`, `expect_used`, `panic`,
      `indexing_slicing`);
    - one trivial function and a test;
    - `bt-calc` depends on `bt-units`.
  - `deny.toml`:
    - the MIT-compatible license allowlist;
    - RustSec advisories;
    - sources restricted to crates.io;
    - `[bans]` that forbid `tauri*`, `tokio`, `async-std`, `reqwest`, `hyper`, and other I/O-oriented crates as dependencies of `bt-*`.
  - The crate-direction check (an xtask or script) asserts `app → domain → calc → units`.
- **Verification:**
  - `cargo test --workspace`, `cargo clippy --workspace -- -D warnings`, and `cargo deny check` all pass.
  - PC-7a, PC-7b, PC-7c, and PC-7f are each shown failing on a deliberate violation, which is then reverted. Record the
    output in the PR description.
- [x] done (branch `plan-0001/t5-rust-workspace`; see the 2026-12-15 changelog entry)

### T6: Tauri + React app scaffold with generated bindings and mock commands
- **Criteria:** PC-4, PC-6, PC-7d
- **Depends on:** T5 · **Parallel:** no · **Actor:** agent · **PR:** yes
- **Work:**
  - Enable pnpm through Corepack (`corepack enable`). Root `package.json` with `packageManager`, `pnpm-workspace.yaml`,
    `.node-version` (24.x), and `.npmrc` (`save-exact=true`).
  - Scaffold with `create-tauri-app` (React + TS + pnpm) and restructure it into `apps/brewtheory/`. Make `src-tauri` a Cargo
    workspace member with `license = "MIT"`.
  - Add tauri-specta. Add an `app_info` command (name and version) through a DTO in the app crate. Generate bindings into
    `apps/brewtheory/src/bindings/`, and mark the generated files clearly.
  - Add `src/commands/`, a single command client interface with a Tauri implementation and a **mock** implementation. The
    mock is selected when the app isn't running inside Tauri (or by an env flag).
  - Set TS `strict: true`. Make a minimal UI that shows the app info.
  - Testing:
    - Vitest + Testing Library: one component test using the mock.
    - Playwright: one E2E test against the browser build with mocks, run **offline** after first load (ADR-0002).
  - Tighten the default capabilities in `src-tauri/capabilities/` to only what's needed.
- **Verification:**
  - `pnpm -r test` passes, and the Playwright test passes.
  - Running the app in Tauri dev shows the info from Rust.
  - After editing the command signature without regenerating, the drift check fails (PC-7d). Revert.
- [x] done (branch `plan-0001/t6-tauri-app`; see the 2026-12-15 T6 changelog entry)

### T7: Task runner, lint and format configs, docs lint
- **Criteria:** PC-5, PC-7e
- **Depends on:** T6 · **Parallel:** no · **Actor:** agent · **PR:** yes
- **Work:**
  - Install `just` (e.g. `winget install Casey.Just`; document it in `just setup` and the README).
  - Write the `justfile` with every ADR-0005 recipe:
    - `setup`, `dev`, `dev-app`, `fmt`, `lint`, `test`, `e2e`, `bindings`, `deps`, `check`, `build-desktop`;
    - the mobile recipes are stubs that point to PLAN-0002.
    - Set `windows-shell` so recipes work on Windows.
  - ESLint flat config (typescript-eslint type-checked, react-hooks), Prettier, and `rustfmt` defaults.
  - The docs lint script checks:
    - front-matter schema per artifact type (id, title, status from the allowed set, dates);
    - that relative links resolve;
    - that every spec, ADR, and plan appears in its directory index.
  - JS license check and audit (`pnpm licenses` with an allowlist, plus `pnpm audit`, or OSV-Scanner) wired into `just deps`.
- **Verification:**
  - `just check` passes on Windows.
  - A broken front-matter status fails the docs lint (PC-7e). Revert.
- [x] done (branch `plan-0001/t7-task-runner`; see the 2026-12-15 T7 changelog entry)

### T8: CI workflows, Renovate, PR template
- **Criteria:** PC-8, PC-10 (template)
- **Depends on:** T7 · **Parallel:** no · **Actor:** agent · **PR:** yes (this PR validates its own workflows)
- **Work:**
  - `ci.yml` (every PR and push to `main`, ubuntu): toolchain setup from the pin files, rust-cache, pnpm cache,
    `just check`, `just e2e` (Playwright browsers cached), and the gitleaks action.
  - `build.yml` (path-filtered PRs plus `main`; ubuntu, windows, macos): an unsigned `tauri build` smoke test.
  - `security.yml` (weekly): `cargo deny check advisories`, JS audit.
  - Least-privilege `permissions:` per workflow. Third-party actions pinned to a commit SHA (Renovate keeps them updated).
  - `renovate.json`:
    - a weekly schedule, grouped by ecosystem (cargo, npm, github-actions, toolchains);
    - security updates immediately;
    - no automerge for major updates;
    - exact pinning.
  - `.github/pull_request_template.md`: plan, task, and AC references, a verification summary, and docs-updated checkboxes.
- **Verification:**
  - All three workflows are green on the PR. `security.yml` is triggered manually once.
  - The Renovate config validates (`renovate-config-validator`).
- [x] done (PR #4 merged; `ci` and `build` green on all three OSes; manual `security` run 49629168068 green)

### T9: `CLAUDE.md` and process docs alignment
- **Criteria:** PC-10
- **Depends on:** T7 (the commands must exist) · **Parallel:** can run alongside T8 (different files) · **Actor:** agent · **PR:** yes
- **Work:**
  - Finish `CLAUDE.md`, which was created early on 2026-12-14 with the stack, process pointers, and hard rules:
    - replace the "Commands: not yet available" note with the real `just` recipes;
    - remove the "Repository state" section about the legacy code (gone after T4);
    - check that the hard rules still match the configured lints and checks.
  - Update `docs/process/ai-workflow.md` and `lifecycle.md` so that the DoD says "`just check` green".
  - Tick the M0 exit criteria that are now met.
- **Verification:**
  - The docs lint passes.
  - A fresh agent session, given only `CLAUDE.md`, can state how to run checks and where the process lives (manual check by the owner).
- [x] done (branch `plan-0001/t9-claude-md`; see the 2026-12-15 T9 changelog entry. The fresh-session check is the owner's)

### T10: Repository protection settings
- **Criteria:** PC-9
- **Depends on:** T8 (the checks must exist to be required) · **Parallel:** no · **Actor:** owner, or an agent with explicit approval
- **Work:**
  - Branch protection or a ruleset on `main`:
    - PRs required;
    - required status checks `ci` and `build`;
    - linear history (squash merge only);
    - no force pushes or deletions.
  - Enable secret scanning and push protection. Enable the Renovate GitHub App for the repo.
- **Verification:**
  - `gh api repos/farrcraft/brewtheory/rulesets` (or the branch-protection endpoint) shows the rules.
  - A direct push to `main` is rejected.
- [x] done (ruleset `main` active; direct push rejected with GH013; see the 2026-12-15 T10 changelog entry)

## Test strategy
| Criterion | Verification |
|---|---|
| PC-1, PC-2 | `gh`/`git ls-remote` queries (T2, T3) |
| PC-3, PC-4 | `git ls-files` and a tree review (T4–T6) |
| PC-5 | `just check` locally on Windows (T7) and on Linux CI (T8) |
| PC-6 | Playwright E2E (browser + mock, offline); manual `just dev-app` run (T6) |
| PC-7a–f | A deliberate violation shown failing, then reverted. Each one is recorded in its PR description (T5–T7) |
| PC-8 | Green workflow runs on the T8 PR |
| PC-9 | API query and a rejected direct push (T10) |
| PC-10 | File review; owner's fresh-session check (T9) |

## Risks & mitigations
- **Windows-specific breakage** (path separators, shell differences in `just` recipes, CRLF):
  - set `windows-shell` in the `justfile`;
  - normalize to LF via `.gitattributes`;
  - prefer cross-platform tools (Node/Rust scripts) over shell pipelines in custom checks.
- **The tauri-specta API changes between versions.** Pin the version and record its setup in the T6 PR. If the integration
  breaks badly, fall back to `ts-rs`-style type export plus a thin hand-written invoke wrapper. That counts as a deviation and
  is logged in the Changelog.
- **macOS and Windows desktop builds are slow or flaky in CI.** Path filters, caching, and a non-required status for
  macOS at first are acceptable, if logged.
- **The branch rename breaks local clones or bookmarks.** GitHub redirects the old URLs, and T2 includes the local fix-up commands.
- **cargo-deny bans can't express rules specific to `bt-*` crates.** Use its per-crate wrappers/`deny` features where they
  can. Otherwise enforce the purity rule in the crate-direction check instead (also an allowlist of permitted dependencies
  per core crate).

## Rollback
- **T1–T4:** the legacy code stays fully available through the `legacy-2022` tag.
- **The branch rename:** it can be reversed the same way.
- **T5–T10:** each task is an individual PR, so it can be reverted on its own.

## Changelog
- 2026-12-14: drafted
- 2026-12-14: approved by owner
- 2026-12-14: the owner performs all `git push` operations (branches and tags) manually; agents commit or tag locally and hand off the push
- 2026-12-14: T1–T4 executed; T4 also updated `CLAUDE.md` "Repository state" (no longer describes legacy code in the root)
- 2026-12-14: `CLAUDE.md` created ahead of the plan at the owner's request; T9 now finishes it rather than creating it
- 2026-12-15: T5 implemented. How it differs from the task text:
  - **Core-purity bans live in `deny.core.toml`, not `deny.toml`.** cargo-deny can't scope a ban to some workspace members,
    and the app crate (T6) legitimately pulls in Tauri and Tokio. `cargo xtask deny-core` runs `cargo deny check bans` with
    that config once per `bt-*` crate, using the crate as the only graph root and excluding dev-dependencies. This is the
    fallback the Risks section anticipated; it is still cargo-deny `[bans]`, as ADR-0005 Decision 5 requires.
  - **The crate-direction check is a Rust `xtask`** (`cargo xtask check-arch`, using `cargo_metadata`). Besides the layer
    direction (dev-dependencies included), it enforces ADR-0003's per-layer allowlist of direct external dependencies
    (normal and build) for `bt-*` crates, rejects any dependency on a non-core workspace crate, and asserts
    `license = "MIT"` in every workspace manifest (PC-3).
  - **Added:** `crates/clippy.toml` exempts tests from the no-panic lints (ADR-0003) and uses `disallowed_types` and
    `disallowed_methods` to ban std file, network, process, clock, thread, and environment access in core crates. The core
    lints also deny `float_cmp`, `unreachable`, `unimplemented`, and printing to stdout or stderr.
  - The core crates repeat the workspace lint baseline in their own `[lints]` tables, because Cargo can't extend an inherited table.
  - cargo-deny 0.22.3 is a local prerequisite (`cargo install --locked cargo-deny`) until `just setup` (T7) checks for it.
- 2026-12-15: T6 implemented. How it differs from the task text, and what T7 inherits:
  - **pnpm through Corepack without admin rights:** `corepack enable` can't write to `C:\Program Files\nodejs`, so the shim
    goes in a user directory on `PATH`: `corepack enable pnpm --install-directory "$APPDATA/npm"`. `just setup` (T7) should
    document this. pnpm is pinned to 12.29.0 in `packageManager`; Node to 24.19.0 in `.node-version`.
  - **`saveExact` is set in both `.npmrc` and `pnpm-workspace.yaml`**, because recent pnpm versions read their own settings
    from the workspace file.
  - **pnpm's minimum release age stays on.** vite 8.4.4 was published the same day and pnpm wanted to exclude it from the
    age gate; it is pinned to 8.4.2 instead.
  - **TypeScript is pinned to 6.0.3, not 7.x:** typescript-eslint (needed for T7's type-checked rules) supports `<6.1.0`.
  - **Drift check:** besides the planned `just bindings` + `git diff --exit-code` (T7/T8), the app crate has a
    `bindings_are_current` test that exports into a temp file and compares it with the committed bindings, so plain
    `cargo test --workspace` catches drift (PC-7d shown failing on an added `AppInfo` field, then reverted). Bindings are
    regenerated with `cargo run -p brewtheory --example export_bindings`; `just bindings` (T7) should call that.
  - **Bindings are type-checked** (no `@ts-nocheck`); they carry `/* eslint-disable */`. T7's Prettier config must ignore
    `apps/brewtheory/src/bindings/`.
  - **Least privilege:** `build.rs` declares the app's commands to Tauri's ACL, and the only capability grants just
    `allow-app-info` (no `core:default`, no opener plugin). The production CSP is `default-src 'self'` plus Tauri IPC.
  - **The mock client is chosen** in Vite's `mock` mode (`pnpm dev:mock`) or when the page isn't inside Tauri. The UI shows a
    "Mock commands" banner whenever the mock is active, so mock data is never mistaken for real data.
  - **E2E offline scope:** the browser build can't cold-start offline without a service worker, so the Playwright test
    asserts that no request leaves the app origin and that the loaded app keeps working after going offline. Offline cold
    start is a property of the native app (local assets). Only Chromium runs for now; WebKit comes with PLAN-0002.
  - **PC-6 round trip** verified by launching `pnpm tauri dev` with WebView2's remote-debugging port and reading the live DOM
    through Playwright over CDP: it shows `BrewTheory` / `Version 0.0.0` from Rust, with no mock banner.
  - **Release profile** moved to the root `Cargo.toml` (Cargo ignores profiles in member manifests).
  - **For T7's JS license check:** two packages fall outside ADR-0005's listed licenses. `lru-cache` is BlueOak-1.0.0
    (permissive, OSI-approved) and `lightningcss` is MPL-2.0 ("allowed with care"); both are build-time only, via Vite.
    T7 should decide on an explicit allowlist entry or exception with a reason.

- 2026-12-15: T7 implemented. How it differs from the task text, and what T8 and T9 inherit:
  - **Repository checks are a pnpm workspace package, `tools/repo-tools`,** in TypeScript with no runtime dependencies.
    Node 24 runs the files directly (type stripping), so `just` calls `node tools/repo-tools/src/<check>.ts`. It holds the
    docs lint, the JS license check, and the setup doctor, with `node:test` tests that `pnpm -r test` runs.
  - **The docs lint checks more than listed:** ids match file names, referenced artifact ids exist, `updated` is not
    before `created`, a superseded spec or ADR names its replacement, unknown front-matter fields are rejected, each index
    row shows the artifact's current status, and `#anchors` resolve to headings. `docs/legacy/` is skipped (read-only), and
    templates are link-checked only. PC-7e shown: setting ADR-0004's status to `aproved` failed with two problems
    (bad status, index row out of sync); reverted.
  - **Prettier doesn't format Markdown.** It would rewrite every doc, including accepted ADRs, which are immutable; the
    docs lint covers docs instead. The existing TS already matched Prettier at `printWidth: 120`; only `tauri.conf.json`
    was reformatted.
  - **JS licenses:** `pnpm licenses list` covers every installed package, dev tools included. The policy in
    `tools/repo-tools/js-licenses.json` mirrors `deny.toml`. Three dev-only packages are exceptions with reasons:
    `minimatch` and `@isaacs/nonrecursive-glob-match` (BlueOak-1.0.0, under ESLint) and `caniuse-lite` (CC-BY-4.0 data,
    under the React hooks plugin). T6's `lru-cache` and `lightningcss` are no longer in the tree. Unused exceptions fail
    the check. The JS audit is `pnpm audit`.
  - **`just bindings-check` runs the `bindings_are_current` test** instead of `git diff`, so a regenerated but unstaged
    bindings file doesn't fail locally. T8's CI should still run `just bindings` and `git diff --exit-code` as ADR-0005
    Decision 5 states.
  - **ESLint found two real issues, fixed:** `server.hmr` options are deprecated in Vite 8 (now `server.ws`), and a
    number in a template literal in `playwright.config.ts`. The root `package.json` is now `"type": "module"` for
    `eslint.config.js`.
  - **clippy now runs with `--all-targets`** (tests, examples, xtask), and ESLint with `--max-warnings 0`.
  - **Tool versions:** just 1.59.0 (installed with winget). cargo-deny has no lockfile, so the doctor pins it as
    `CARGO_DENY_VERSION` (0.22.3) in `tools/repo-tools/src/doctor.ts`; T8's CI should install that version.
  - **The `justfile` runs recipes in Windows PowerShell 5.1** (`powershell.exe`), and each recipe line is a single command, so the
    same recipes run under sh on Linux and macOS (T8 verifies that).

- 2026-12-15: T8 implemented. How it differs from the task text, and what T10 inherits:
  - **Required checks are aggregator jobs.** Each workflow ends in one job whose name is the required check: `ci` (needs
    `just check`, `just e2e`, and `gitleaks`) and `build`. T10 requires exactly those two job names.
  - **`build` runs on every PR, and the path filter decides inside the workflow.** A required check from a workflow skipped
    by `on.pull_request.paths` stays pending forever and blocks the merge. So a `changes` job diffs the PR's merge commit
    against its base, and the desktop matrix runs only when app inputs changed (`apps/`, `crates/`, manifests, lockfiles,
    toolchain pins, `justfile`, the workflow itself). Skipped native builds count as a pass. Pushes to `main` always build.
  - **The `ci` job runs `just check`, then the ADR-0005 drift diff** (`just bindings` + `git diff --exit-code`), in the
    `check` job. CI installs `just` and `cargo-deny` as prebuilt binaries (`taiki-e/install-action`), pinned to just 1.59.0 and
    cargo-deny 0.22.3, and runs the setup doctor, so version drift between CI and `doctor.ts` fails the build.
  - **Linux needs Tauri's WebKitGTK dev packages for `just check` too,** because clippy and tests compile the app crate.
  - **gitleaks-action is not MIT** (a custom license since v2). It is free for repositories owned by a personal account
    (`farrcraft` is one), and it is CI tooling, not a dependency of the shipped app. If the repo moves to an organization,
    it needs a `GITLEAKS_LICENSE` secret, or a switch to the MIT `gitleaks` binary. PR comments are turned off, so the job needs only read permissions.
  - **Renovate keeps the tool pins in step:** a `# renovate:` comment marks `JUST_VERSION` and `CARGO_DENY_VERSION` in the
    workflows and `CARGO_DENY_VERSION` in `doctor.ts`. A regex manager tracks `rust-toolchain.toml`. Node (`.node-version`)
    and pnpm (`packageManager`) use Renovate's built-in managers. All five go in one `toolchains` group. Renovate also
    waits 3 days before proposing a new release (in step with pnpm's age gate); security updates skip that wait and the
    weekly schedule. Validated with `renovate-config-validator --strict` (renovate 45.28.5) as repo config.
  - **Verification so far:** `just check` green on Windows; actionlint 1.7.12 clean; Prettier clean. The CI runs themselves
    happen when the owner pushes the branch.

- 2026-12-15: T9 implemented:
  - **`CLAUDE.md`:** the Commands section lists the real recipes and says `just check` defines green. A short layout map
    replaces "Repository state"; the `legacy-2022` warning moved into the legacy hard rule.
  - **Hard rules checked against the configuration.** "Exact versions" was wrong for Rust: ADR-0005 makes JS versions exact
    and leaves Rust to `Cargo.lock`, so the rule now says that. Core purity names the lints and xtasks that enforce it.
    The owner-pushes rule (2026-12-14 entry) became a hard rule. The formula-citation rule has no mechanical check yet;
    it stays a review item until calculation code exists (PLAN-0002).
  - **Process docs:** the lifecycle DoD now requires `just check` green locally and the `ci` and `build` checks on the PR.
    The ai-workflow session protocol runs `just check` before closing; its automation list moves the docs lint and the
    PR template from "candidates" to "in place".
  - **M0:** the `CLAUDE.md` and "repo skeleton with CI green" exit criteria are ticked. CI was green on PR #4.

- 2026-12-15: T10 done. What was applied and checked:
  - **Ruleset `main`:** active on the default branch with no bypass actors, applied by the owner in the UI. It contains:
    - `deletion` and `non_fast_forward`;
    - `required_linear_history`;
    - `pull_request`: squash only, 0 approvals, because a solo owner can't approve their own PR;
    - `required_status_checks`: `ci` and `build` from GitHub Actions (integration 15368), without the up-to-date
      requirement.

    The UI also added `require_extra_approval_for_unattributed_changes`.
  - **Repo merge settings:** merge commits and rebase merges turned off (API), so the UI offers only squash, in line
    with the ruleset.
  - **Secret scanning and push protection** turned on by the owner. The setting is under Settings → Advanced Security →
    Secret Protection.
  - **Renovate GitHub App** installed by the owner. It skipped onboarding because `renovate.json` exists, and opened
    the Dependency Dashboard (issue #6).
  - **The direct-push check,** run as the owner at the owner's request: an empty commit pushed to `refs/heads/main` was
    rejected with `GH013` ("Changes must be made through a pull request", "2 of 2 required status checks are
    expected"). `main` stayed at `9b992d7`.
  - **PC-2 gap found:** the `legacy-2022` tag from T3 was never pushed. The owner pushes it with this branch.

## Retro (on completion)
**What differed from the plan:**
- **The core-purity bans are in `deny.core.toml`, run per crate by `cargo xtask deny-core`.** cargo-deny can't scope
  bans to some workspace members. The crate-direction check grew into an xtask that also enforces ADR-0003's
  dependency allowlist and the MIT manifests (T5).
- **The repo checks are a TypeScript workspace package, `tools/repo-tools`, with no runtime dependencies.** The docs lint
  checks much more than the plan listed (T7).
- **Prettier doesn't format Markdown,** so accepted ADRs aren't rewritten; the docs lint covers docs (T7).
- **The required checks are aggregator jobs.** `build` path-filters inside the workflow, so a required check is never
  left pending (T8).
- **The legacy tag wasn't pushed when T3 ran.** That was only noticed while closing T10, so the PR that closes the plan
  carries the push.
- **The owner, not an agent, applied the protection settings,** apart from the squash-only merge setting.

**Follow-ups:**
- **PLAN-0002:** real calculation code and `uom`, mobile projects and the `mobile` workflow, WebKit E2E, and a check
  that formulas cite their sources.
- **gitleaks-action:** it needs a `GITLEAKS_LICENSE` secret or a switch to the MIT binary if the repo moves to an
  organization.
- **T9's fresh-session check of `CLAUDE.md`** is still the owner's.
