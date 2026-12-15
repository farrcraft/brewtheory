---
id: ADR-0001
title: Record architecture decisions and run a docs-as-code SDLC
status: accepted
date: 2026-12-14
deciders: [Joshua Farr]
supersedes: null
superseded_by: null
related: []
---

# ADR-0001: Record architecture decisions and run a docs-as-code SDLC

## Context
BrewTheory is being rebuilt from scratch after four stalled attempts (2015–2022; see
[inventory](../inventory/README.md)). Most of the work will be done by AI agents working across
many short sessions. Decisions made in chat or only in code are lost between sessions, and
earlier attempts left little record of *why* choices such as the MySQL→Postgres switch were made.

## Decision drivers
- Agents need durable, linkable context that fits in a session
- Humans must keep control of direction and decisions
- Low ceremony: a solo or small team shouldn't drown in process
- Traceability from intent to code to tests

## Options considered

### Option A: Ad-hoc (issues + chat + code comments)
**Pros:** no overhead. **Cons:** context is scattered and hard for agents to load; decisions are lost; this is how the earlier attempts ran.

### Option B: External tools (issue tracker or wiki as the source of truth)
**Pros:** good UI and workflows. **Cons:** docs sit apart from the code; agents need extra integrations; harder to version alongside the code.

### Option C: Docs-as-code in `docs/` (specs, ADRs, plans, roadmap) with front matter
**Pros:** versioned with the code; agents read it natively; reviewable in PRs; machine-readable.
**Cons:** needs discipline to keep indexes and statuses current (mitigated later by a CI doc linter).

## Decision
Adopt **Option C**, as described in [`docs/process/`](../process/README.md): lightweight
Nygard/MADR-style ADRs in `docs/adr/`, specs in `docs/specs/`, implementation plans in `docs/plans/`, and
milestones in `docs/roadmap/`, all using the templates in `docs/templates/`.

## Consequences
- **Positive:** agents get a consistent context-loading protocol; decisions stay auditable; artifacts link to each other.
- **Negative:** some overhead per feature; indexes can drift until automated checks exist.
- **Follow-ups:** add a doc linter to CI once a CI pipeline exists; consider agent skills or slash commands for each stage.

## Status history
- 2026-12-14: proposed
- 2026-12-14: accepted
