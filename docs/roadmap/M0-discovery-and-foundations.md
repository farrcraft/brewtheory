---
id: M0
title: Discovery & Foundations
status: active
target: when ready
---

# M0: Discovery & Foundations

## Goal
We know what BrewTheory is now, who it's for, what the first release does, and which stack builds it.
An agent can pick up an accepted spec and implement it with no further setup.

## Exit criteria
- [x] Legacy inventory complete ([docs/inventory](../inventory/README.md))
- [x] SDLC process, templates, and indexes drafted ([docs/process](../process/README.md))
- [x] ADR-0001 (process) accepted
- [x] Vision written ([`docs/vision.md`](../vision.md), accepted 2026-12-15): audience/personas, principles, non-goals
- [x] Inventory open questions answered or deliberately deferred ([inventory § Answers](../inventory/README.md#answers), 2026-12-15)
- [x] Foundational ADRs accepted ([ADR-0002](../adr/0002-platform-and-local-first-architecture.md) to [ADR-0005](../adr/0005-repo-layout-and-tooling.md)): platform, core language/runtime, frameworks, repo layout and tooling.
  The storage engine and domain model/interchange ADRs are **deliberately deferred to before M2**, because M1 needs neither
  (owner, 2026-12-15). Their key answers are already recorded in the [inventory](../inventory/README.md#answers).
- [ ] M1 defined, with its specs drafted
  ([M1](M1-calculators.md) drafted 2026-12-15 for owner review; SPEC-0001 and SPEC-0002 drafted; SPEC-0003 to SPEC-0006 reserved, not yet drafted)
- [x] `CLAUDE.md` at the repo root pointing agents at the process and commands
- [x] Legacy 2022 code moved out of the working tree (archived or removed) so the new scaffold starts clean
- [x] Repo skeleton with CI (build, lint, test, doc lint, secret scanning) running green on an empty project
  ([PLAN-0001](../plans/completed/0001-repo-skeleton.md), done; `ci` and `build` green on PR #4 and required on `main`; secret scanning and push protection on)

## Specs
| Spec | Title | Status |
|---|---|---|
| (n/a) | M0 produces the vision and ADRs; specs for M1 are drafted at the end (see [M1 § Specs](M1-calculators.md#specs)) | |

## Key ADRs needed
See [adr/README.md § Anticipated decisions](../adr/README.md#anticipated-decisions-not-yet-written), items 1–9.

## Later
- Any feature implementation: that starts in [M1](M1-calculators.md).

## Not doing
n/a: M0 is discovery; what the product won't do is in the vision's [non-goals](../vision.md#non-goals-for-now).

## Notes / risks
- **Risk:** M0 turning into another infrastructure rabbit hole, which is the failure mode of all four previous attempts.
  Mitigation: time-box it, and keep the repo skeleton minimal and sized for M1.
