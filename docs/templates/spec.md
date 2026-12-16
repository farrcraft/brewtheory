---
id: SPEC-NNNN
title: <Short feature name>
status: draft            # draft | review | accepted | implemented | superseded | rejected
created: YYYY-MM-DD
updated: YYYY-MM-DD
milestone: M<n>
depends_on: []           # [SPEC-0001, ...]
adrs: []                 # [ADR-0003, ...]
superseded_by: null
---

# SPEC-NNNN: <Title>

<!-- Every section is required. If one doesn't apply, write "n/a" and why. The docs lint checks this. -->

## Summary
One paragraph that says what this is and why it matters to a brewer.

## Problem / motivation
What user need or pain does this address? Link legacy context in `docs/inventory/` where relevant.

## Goals
- …

## Later
Good ideas this spec deliberately leaves out, to stop scope creep. Each one also goes in the
[backlog](../roadmap/backlog.md) with a link back here.
- …

## Not doing
Things BrewTheory won't do, with the reason, so nobody proposes them again without new information.
- …

## Users & scenarios
- **As a** <persona>, **I want** <capability>, **so that** <outcome>.
- A scenario walkthrough, if useful.

## Requirements
Describe behavior, not implementation. Use MUST / SHOULD / MAY.

- **R-1** The system MUST …
- **R-2** …

## Domain rules & calculations
Formulas, units, rounding, valid ranges, and references (with citations). Link glossary terms.

## Acceptance criteria
Each criterion must be independently testable. Use Given/When/Then where it helps.

- **AC-1** Given …, when …, then …
- **AC-2** …

## UX notes
Key screens, flows, and states (empty, loading, error). Sketches or links.

## Data & interoperability
Entities touched, import/export (e.g. BeerJSON) implications.

## Open questions
- [ ] Q1: … (owner, and whether it blocks acceptance)

## Changelog
- YYYY-MM-DD: created
