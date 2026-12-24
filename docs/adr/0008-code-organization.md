---
id: ADR-0008
title: Code organization by feature, with automated size and import checks
status: accepted
date: 2026-12-22
deciders: [Joshua Farr]
supersedes: null
superseded_by: null
related: [ADR-0003, ADR-0004, ADR-0005, PLAN-0003]
---

# ADR-0008: Code organization by feature, with automated size and import checks

## Context
[ADR-0003](0003-rust-core-conventions.md) Decision 5 fixes the layers (`app → domain → calc → units`), and
[ADR-0005](0005-repo-layout-and-tooling.md) fixes the repository layout. Nothing says how code is organized *inside* the
app crate, a core crate, or the UI. Code is therefore grouped by technical type, and those files grow with every feature.

After PLAN-0003/T6, with one feature in the app, the owner noticed that every DTO lives in one file. A review found the
same pattern elsewhere (line counts exclude Rust's inline test modules):

| File | Lines | Problem |
|---|---|---|
| `src-tauri/src/dto.rs` | 277 | Shapes every feature shares (quantity, error, warning) are mixed with units-only ones |
| `src-tauri/src/session.rs` | 104 | Holds the session's state *and* the logic of every command, so it grows into a god object |
| `src-tauri/src/commands.rs` | 94 | Every feature adds its commands here |
| `src/commands/client.ts`, `tauri.ts`, `mock.ts` | 47, 43, 89 | Every feature edits all three |
| `bt-units/src/quantity.rs` | 696 | Four jobs: factors, quantity types, temperature, and conversion dispatch |
| `tools/repo-tools/src/docs-lint.ts` | 485 | Every docs rule in one file |

PLAN-0003/T7 is about to add five commands and a store, and M1 then adds four groups of calculators. Moving the code is
cheap now and gets more expensive with each of them.

## Decision drivers
- **D1 Readability:** a person can find and read all of one feature without scrolling past the others.
- **D2 Change isolation:** adding a feature mostly adds files. It rarely edits files that other features also edit, which
  also lets agents work in parallel.
- **D3 Mechanical enforcement** (ADR-0003 D4): agents write most of the code, so a rule that isn't checked will drift.
- **D4 Low ceremony:** no structure that the current size doesn't justify.

## Options considered

### Option A: No rule; split files when they hurt
**Pros:** no ceremony, and nothing to maintain. **Cons:** this is how the files above came about. Each task adds "just one
more" to a file, and no single task owns the split.

### Option B: By technical type, one folder per type
`dto/`, `commands/`, and `services/`, with a file per feature in each. **Pros:** small files; a familiar layout. **Cons:**
one feature is spread over every folder, so reading or changing it means visiting all of them (D1, D2).

### Option C: By feature inside the existing crates, with checks
A folder per feature holds its commands, DTOs, and logic. A small shared module holds what crosses features. Size and
import rules are checked by `just lint`. **Pros:** a feature reads top to bottom in one place, and adding one adds a
folder. The checks reuse `xtask`, clippy, and ESLint. **Cons:** someone has to judge what is shared, and the checks need
some code of our own.

### Option D: A crate and a package per feature
**Pros:** the compiler enforces the boundaries. **Cons:** ADR-0003 Decision 5 already rejected fine-grained crates (5C) as
premature. Each one adds a manifest, a lint table, and workspace wiring for a few hundred lines (D4).

| Driver | A: no rule | B: by type | C: by feature | D: crates |
|---|---|---|---|---|
| D1 Readability | ❌ | ⚠️ | ✅ | ✅ |
| D2 Change isolation | ❌ | ⚠️ | ✅ | ✅ |
| D3 Enforcement | ❌ | ⚠️ size only | ✅ our own checks | ✅ compiler |
| D4 Low ceremony | ✅ | ✅ | ✅ | ❌ |

## Decision
We will take **Option C**.

### 1. The app crate is organized by feature
```text
src-tauri/src/
  lib.rs            app setup and the command registry
  app_info.rs       a feature small enough for one file
  session.rs        the managed state, and access to it
  boundary/         shapes every feature shares: quantity, error, warning, params
  units/            a feature
    mod.rs          its public surface
    commands.rs     Tauri commands
    dto.rs          the DTOs only this feature uses
    service.rs      its logic
```

- **Commands are thin.** They take their arguments and managed state, call the feature's logic, and return.
- **State holds state.** `session.rs` has no feature logic. Feature logic is plain functions that take what they need
  (such as a `NumberFormat`), so tests need no app.
- **A DTO starts in its feature** and moves to `boundary/` when a second feature uses it.
- A feature starts as one file and becomes a folder when it needs one. Folders use `mod.rs`, so all of a feature is inside
  its folder.
- Command names stay unique across the app, because Tauri's command names have no namespaces.

### 2. The UI mirrors it
- `src/features/<name>/` holds a feature's components, hooks, and tests. Its `index.ts` exports what `App` uses.
  Components that several features share go in `src/components/`.
- `src/commands/` is still the single command-client module (ADR-0004), split inside by feature: `commands/units/` has that
  feature's client interface, Tauri and mock implementations, and fixtures. Calls read `commands.units.convertQuantity(…)`.
- Routing, async state, forms, and styling are **not** decided here. They belong to ADR-0004's follow-up ADRs.

### 3. Core crates are organized by domain concept
`bt-calc` has one module per calculation area, and `bt-units` one per concept. A module that outgrows its file becomes a
folder, and its public paths don't change. `quantity.rs` splits into factors, quantity types, temperature, and exact
conversion.

### 4. Features don't import each other
A feature may import the shared modules (`boundary`, `session`; in the UI, `components` and `commands`) and the `bt-*`
crates, but never another feature. Code that two features need moves down: to a shared module, or to a core crate if it's a
domain rule. Shared modules never import a feature. The app's root (`lib.rs`, `App`) is what composes features.

### 5. A file has one job, and an abstraction has two uses
- Closely related small types share a file. One type per file is **not** the rule.
- A trait, generic, or shared helper is added at its second real use, not in anticipation. An exception is a seam that a
  test needs.

### 6. What is checked
All of it runs in `just lint`, so it is part of `just check`.

| Rule | Limit | Checked by |
|---|---|---|
| File length | 400 lines. Rust's inline test modules, separate test files, and generated files don't count | a new `cargo xtask check-structure` (Rust); ESLint `max-lines` (TypeScript) |
| Function length | 100 lines, tests exempt | clippy `too_many_lines`; ESLint `max-lines-per-function` |
| Function complexity | 15 (TypeScript), tests exempt | ESLint `complexity` |
| Features don't import each other | none allowed | `check-structure` (Rust); an ESLint import restriction (TypeScript) |

- **A limit is a prompt to split by responsibility,** not to cut a file at line 400. If a longer file really has one job, it
  goes on an exception list with a reason. As in `check-citations`, a stale entry fails the check.
- Rust has no complexity limit: clippy's `cognitive_complexity` isn't one of its stable, recommended lints.
- **Rules 1, 2, 3, and 5 also need judgment.** They become a short section in the PR template, for the agent and human
  reviewers.

## Consequences
- **Positive:** a feature can be read, reviewed, and changed in one place. New calculators add folders instead of growing
  shared files. The rules hold without anyone remembering them.
- **Negative / trade-offs accepted:**
  - One round of moves with no user-visible value, just before T7. `git blame` needs `-C` to follow moved code.
  - `check-structure` is more tooling to maintain, and an import check that reads source can miss unusual paths.
  - Moving code down when a second feature needs it is an extra step, on purpose.
  - The limits are chosen, not derived. They fit today's code: only the two files above 400 lines and two functions in
    `docs-lint.ts` exceed them. Changing a number later doesn't need a new ADR if the reason is in the PR.
- **Follow-ups, after acceptance and before PLAN-0003/T7:**
  1. A PR that moves the app crate and the command client to this structure, with no behavior change. The generated
     bindings' types and the fixtures' answers stay the same, which the existing tests check.
  2. A PR that splits `quantity.rs` and `docs-lint.ts`, turns the checks on, and updates CLAUDE.md and the PR template.
  3. A note in PLAN-0003's changelog that T7 builds on the new structure.
- ADR-0004's **UI architecture** follow-up stays open, now without the folder structure.

## References
- [ADR-0003](0003-rust-core-conventions.md) Decision 5, [ADR-0004](0004-ui-framework.md) § Decision and Follow-ups
- [PLAN-0003](../plans/completed/0003-units-scales-and-preferences.md) T6 and T7
- Clippy lint list: `too_many_lines` (pedantic), `cognitive_complexity` (nursery)
- ESLint rules: `max-lines`, `max-lines-per-function`, `complexity`, `no-restricted-imports`

## Status history
- 2026-12-22: proposed
- 2026-12-22: accepted by the owner
