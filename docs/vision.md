---
title: BrewTheory Product Vision
status: draft            # draft | accepted
updated: 2026-12-14
---

# BrewTheory: Product Vision

> **Draft.** This is seeded from the decisions made on 2026-12-14. The sections marked *TBD* need the owner's input.

## One-liner
**A brewer's personal workbench for designing recipes, running brew day, and tracking every batch.
It works anywhere, even offline in the garage.**

## Audience
- **Primary:** an individual homebrewer using BrewTheory as a **personal tool** across their own devices.
- **Deferred:** multi-user community features (sharing, public recipes, forking others' recipes). The
  architecture shouldn't preclude them, but no M1–M2 work goes toward them.

## Product principles
1. **Local-first.** The user's data lives on their device. Every core feature works **fully offline**.
   Sync between the user's own devices is a convenience, not a dependency.
2. **Useful from the first milestone.** Ship brewing value before infrastructure (see the [inventory lessons](inventory/README.md#cross-cutting-lessons)).
3. **Trustworthy math.** Calculations are transparent (show formulas and units), cite their sources, and are
   tested heavily.
4. **Your data is portable.** Open formats for import and export; no lock-in.
5. *TBD*

## Scope by horizon

| Horizon | Focus |
|---|---|
| **M1** | **Calculators/tools**, built on a shared, tested calculation and units core |
| Next | Recipe designer, equipment profiles, reference catalogs |
| Later | Batches and brew-day logging, inventory, water chemistry, sync across devices |
| Someday / maybe | Community and sharing, device integrations (Tilt, iSpindel) |

*(Ordering beyond M1 is provisional and is set in the [roadmap](roadmap/README.md).)*

## Non-goals (for now)
- Multi-user accounts, social features, a public recipe database
- Commercial brewery or production features
- *TBD*

## Open questions
- [x] One-liner: accepted 2026-12-14
- [ ] Which calculators make the M1 cut? (candidates in the [feature catalog](inventory/README.md#tools--calculators-f-d-tools-was-the-planned-mvp-area))
- [x] Target devices: **desktop and mobile**, as Tauri 2 native apps ([ADR-0002](adr/0002-platform-and-local-first-architecture.md))
- [ ] Sync scope and timing
