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
- [ ] Vision written ([`docs/vision.md`](../vision.md), full draft awaiting the owner's acceptance): audience/personas, principles, non-goals
- [ ] Inventory open questions answered or deliberately deferred
- [ ] Foundational ADRs accepted: platform, core language/runtime, frameworks, storage, domain model/interchange, repo layout and tooling
- [ ] M1 defined, with its specs drafted
- [x] `CLAUDE.md` at the repo root pointing agents at the process and commands
- [x] Legacy 2022 code moved out of the working tree (archived or removed) so the new scaffold starts clean
- [x] Repo skeleton with CI (build, lint, test, doc lint, secret scanning) running green on an empty project
  ([PLAN-0001](../plans/0001-repo-skeleton.md), done; `ci` and `build` green on PR #4 and required on `main`; secret scanning and push protection on)

## Specs
| Spec | Title | Status |
|---|---|---|
| (n/a) | M0 produces the vision and ADRs; specs for M1 are drafted at the end | |

## Key ADRs needed
See [adr/README.md § Anticipated decisions](../adr/README.md#anticipated-decisions-not-yet-written), items 1–9.

## Out of scope
Any feature implementation.

## Notes / risks
- **Risk:** M0 turning into another infrastructure rabbit hole, which is the failure mode of all four previous attempts.
  Mitigation: time-box it, and keep the repo skeleton minimal and sized for M1.
