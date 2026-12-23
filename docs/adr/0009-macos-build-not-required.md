---
id: ADR-0009
title: The macOS desktop build is not a required check (amends ADR-0007)
status: proposed
date: 2026-12-22
deciders: [Joshua Farr]
supersedes: null
superseded_by: null
related: [ADR-0005, ADR-0007]
---

# ADR-0009: The macOS desktop build is not a required check

> **Scope: this ADR changes one rule of [ADR-0007](0007-change-scoped-ci.md):** what the required `build` check waits for.
> The rest of ADR-0007 stays accepted and unchanged.

## Context
[ADR-0007](0007-change-scoped-ci.md) keeps `ci` and `build` as the required checks, and `build` passes only when all of its
jobs passed or were skipped. One of them is the macOS desktop build.

GitHub often has no hosted macOS runner free. The job then waits 15 minutes and fails without starting: "The job was not
acquired by Runner of type hosted even after multiple attempts". Of the last 60 `build` runs, 4 failed, and this was the
cause every time. No macOS build failed on its own merits. On [#53](https://github.com/farrcraft/brewtheory/pull/53) it
happened twice in a row, which blocked a PR whose other checks had all passed.

## Decision drivers
- **D1 No false blocks:** a PR isn't held up by something that says nothing about the change.
- **D2 macOS breakage is still noticed** soon after it is introduced.
- **D3 Simplicity** (ADR-0007 D4): no paid runners, retry scripts, or machines to maintain.

## Options considered

### Option A: Keep it required, and re-run by hand
**Pros:** nothing merges without a macOS build. **Cons:** each miss costs at least 15 minutes and a person's attention, and
the re-run can miss too.

### Option B: Run it on every app PR, but don't require it
`build` waits only for Linux and Windows. **Pros:** nothing false blocks a merge, and the macOS result still shows on the
PR. **Cons:** a real macOS failure doesn't block a merge either, so someone has to look at it.

### Option C: Run it only on `main`
**Pros:** PRs use no macOS runners. **Cons:** a macOS problem is found only after the merge, even when a runner was free.

### Option D: Treat "no runner" as a pass, and keep real failures blocking
**Pros:** the most precise rule. **Cons:** `build` still waits 15 minutes for each miss, and it needs a script that reads
GitHub's annotation text.

| Driver | A: required | B: not required | C: `main` only | D: detect |
|---|---|---|---|---|
| D1 No false blocks | ❌ | ✅ | ✅ | ⚠️ 15-minute wait |
| D2 Breakage noticed | ✅ | ✅ on the PR | ⚠️ after merging | ✅ |
| D3 Simplicity | ✅ | ✅ | ✅ | ❌ |

## Decision
We will take **Option B**.

- The required `build` check needs the Linux and Windows desktop builds to pass or be skipped. It doesn't wait for macOS.
- The macOS build runs when it did before (PRs that touch the app, pushes to `main`, manual runs), as its own job named
  `desktop (macos-26, not required)`.
- **A macOS build that ran and failed is a real failure.** Fix it before merging, or log why not in the PR. One that never
  got a runner can be ignored.
- The required checks stay `ci` and `build`, so branch rules don't change.

## Consequences
- **Positive:** a shortage of macOS runners no longer blocks merges, and `build` finishes as soon as Linux and Windows do.
- **Negative / trade-offs accepted:**
  - A macOS-only break can be merged if nobody looks at the job. The next run that gets a runner shows it.
  - A miss still shows a red job on the PR, and still marks the whole `build` run as failed in the Actions list.
- **Follow-ups:** a release needs a macOS build that passed. The `release` workflow's ADR or plan should require one.

## References
- [ADR-0007](0007-change-scoped-ci.md) § Decision; [ADR-0005](0005-repo-layout-and-tooling.md) Decision 7
- `build` runs that failed for lack of a runner: 50982309049, 51133034897, 51144355688, 51218888569 (both attempts)

## Status history
- 2026-12-22: proposed, at the owner's request
