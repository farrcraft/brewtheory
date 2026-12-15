---
id: PLAN-NNNN
title: <What is being built>
status: draft            # draft | approved | in-progress | done | abandoned
created: YYYY-MM-DD
updated: YYYY-MM-DD
spec: SPEC-NNNN
adrs: []
---

# PLAN-NNNN: <Title>

## Scope
Which spec (or which slice of it) this plan delivers. List the targeted ACs:
`SPEC-NNNN/AC-1, AC-2, …`. Anything deliberately deferred goes here too.

## Approach
The design in brief: components or modules touched, data model changes, key algorithms,
interfaces between parts. Link ADRs for any constraint. **If you hit a new architectural decision,
stop and write a proposed ADR.**

## Affected areas
| Path / module | Change |
|---|---|
| `…` | … |

## Tasks
Each task = one agent session = one PR. Order matters unless `parallel: true`.

### T1: <name>
- **ACs:** SPEC-NNNN/AC-1
- **Depends on:** none
- **Parallel:** false
- **Work:** …
- **Verification:** <test names, commands, or manual check>
- [ ] done (PR: #…)

### T2: <name>
…

## Test strategy
How each AC will be verified (unit, property, integration, e2e, manual), plus test data and fixtures.

| AC | Verification |
|---|---|
| AC-1 | unit: `…` |

## Risks & mitigations
- …

## Rollback
How to back out if needed.

## Changelog
- YYYY-MM-DD: drafted

## Retro (on completion)
What differed from the plan, and follow-ups.
