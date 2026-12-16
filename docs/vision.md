---
title: BrewTheory Product Vision
status: accepted         # draft | accepted
updated: 2026-12-15
---

# BrewTheory: Product Vision

> **Accepted by the owner on 2026-12-15.** Seeded 2026-12-14; personas, the M1 cut, sync, and principles were filled in
> on 2026-12-15. The open questions below are deferred to the ADRs and specs they name.

## One-liner
**A brewer's personal workbench for designing recipes, running brew day, and tracking every batch.
It works anywhere, even offline in the garage.**

## Audience
BrewTheory is a **personal tool**: one brewer, using it across their own devices.
Multi-user community features (sharing, public recipes, forking others' recipes) are **deferred**. The architecture
shouldn't preclude them, but no M1 or M2 work goes toward them.

### Personas

| Persona | Who they are | What they need from BrewTheory | Priority |
|---|---|---|---|
| **The all-grain hobbyist** | Brews regularly, designs their own recipes, and wants each batch to be repeatable | Fast, reliable numbers on brew day; recipes and batches that remember their equipment and losses | **Primary.** When needs conflict, this persona wins. |
| **The technical tinkerer** | Reads the papers, has opinions on IBU models, and adjusts their water | To see the formula, its source, and its validity range; to choose between models where the literature disagrees | Secondary. Shapes the "trustworthy math" principle. |
| **The newer or extract brewer** | Follows recipes, is still learning, and brews less often | Sensible defaults, plain-language labels, and no wall of options before they get an answer | Secondary. The UI must not scare them off. |
| **The mead, cider, or wine maker** | Ferments honey, fruit, or grapes instead of (or as well as) grain | Gravity, ABV, yeast, and carbonation tools that don't assume beer | Secondary. Served wherever the math is shared with beer. |

**What the personas imply:**
- Advanced detail is **available but not in the way**. The tinkerer can always drill into the formula and model choice. The
  newer brewer gets one default answer first.
- **Beer is the reference domain, but not the only one.** Where a calculation applies to any fermentation (gravity, ABV,
  carbonation, pitch rates), it isn't framed as beer-only. Beer-specific features (mash, hops, style guidelines) stay
  beer-specific. How far the *domain model* goes beyond beer is a question for the domain-model ADR (see open questions).

## Product principles
1. **Local-first.** The user's data lives on their device. Every core feature works **fully offline**.
   Sync between the user's own devices is a convenience, not a dependency.
2. **Useful from the first milestone.** Ship brewing value before infrastructure (see the [inventory lessons](inventory/README.md#cross-cutting-lessons)).
3. **Trustworthy math.** Calculations are transparent (show formulas and units), cite their sources, state their validity
   ranges, and are tested heavily.
4. **Your data is portable.** Open formats for import and export; no lock-in.
5. **Private by default.** No accounts, no telemetry, and no ads. Nothing leaves the device unless the user explicitly
   sends it (an export, or sync once it exists).
6. **Built for brew day.** The app is usable on a phone in a garage: glanceable, with large touch targets, readable at
   arm's length, and forgiving of wet hands. Brew-day screens favor the one number you need now over a dense dashboard.
7. **Metric and US units are equals.** Both unit systems are first-class everywhere. The user sets a default and can
   override the unit of any individual value. Every gravity and color scale in common use (SG, °P, Brix; SRM, EBC, °L) is
   supported as an input and an output.

## Scope by horizon

| Horizon | Focus |
|---|---|
| **M1** | **Calculators/tools**, built on a shared, tested calculation and units core (see [M1 cut](#m1-the-calculator-cut)) |
| Next | Recipe designer, equipment profiles, reference catalogs |
| Later | Batches and brew-day logging, inventory, water chemistry, **sync across the user's devices** |
| Someday / maybe | Community and sharing, device integrations (Tilt, iSpindel) |

*(Ordering beyond M1 is provisional and is set in the [roadmap](roadmap/README.md).)*

### M1: the calculator cut
All four calculator groups from the [feature catalog](inventory/README.md#tools--calculators-f-d-tools-was-the-planned-mvp-area)
are in M1:

| Group | Calculators |
|---|---|
| **Unit conversion** | Volume, mass, temperature, gravity (SG / °P / Brix), color (SRM / EBC / °L) |
| **Gravity and ABV** | ABV, hydrometer temperature correction, refractometer conversion (including in the presence of alcohol), attenuation, gravity adjustment and dilution, boil-off |
| **Carbonation** | CO₂ volumes, forced-carbonation pressure, priming sugar, bottle estimator |
| **Yeast** | Pitch rate, yeast starter sizing |

Water profile, also in the legacy "Tools" list, isn't in M1; water chemistry sits in the "Later" horizon.

**Risk:** four groups is a wide first milestone, and the inventory lessons say every earlier attempt stalled before
shipping anything. The mitigation is to **ship M1 incrementally**: each group is a separate spec that is usable on its own,
in the order above. Unit conversion and gravity/ABV come first because every other calculator builds on them. Yeast comes
last because its models disagree most and need the most careful sourcing.

### Sync
Sync between a user's own devices is in the **"Later"** horizon. Until then, users move data between devices
with **file export and import** in open formats (principle 4). Neither is needed for M1, because calculators keep no
user data beyond preferences. The sync approach gets its own ADR when it is near ([ADR-0002](adr/0002-platform-and-local-first-architecture.md)
already requires that nothing blocks adding it).

## Non-goals (for now)
- Multi-user accounts, social features, a public recipe database
- Commercial brewery or production features (scaling to production, costing for sale, compliance reporting)
- A hosted service: no feature requires a server, and none is planned before sync
- Accounts, telemetry, analytics, or advertising of any kind (principle 5)

## Open questions
- [x] One-liner: accepted 2026-12-14
- [x] Target devices: **desktop and mobile**, as Tauri 2 native apps ([ADR-0002](adr/0002-platform-and-local-first-architecture.md))
- [x] Personas: all-grain hobbyist (primary), technical tinkerer, newer/extract brewer, mead/cider/wine maker (owner, 2026-12-15)
- [x] Which calculators make the M1 cut? All four groups: unit conversion, gravity/ABV, carbonation, yeast (owner, 2026-12-15)
- [x] Sync scope and timing: "Later" horizon; export/import until then (owner, 2026-12-15)
- [x] **Non-beer depth.** The domain model (recipes, batches) **covers mead, cider, and wine**, not just the calculators.
      BeerJSON is **interchange only**: we own the domain model and map to and from BeerJSON at the edges (owner, 2026-12-15).
      The domain-model and interchange ADR, due before M2, records this and works out the details.
- [ ] **Model choice in the UI.** Where the literature offers several models (refractometer, pitch rate), does the user pick
      one, or do we pick one default and show the others only as detail? To be settled in the M1 specs.
- [ ] **Brew-day ergonomics, measured.** Principle 6 needs testable criteria (minimum touch-target size, contrast,
      font size at arm's length) before specs can cite it. Proposed: define them in the first M1 UI spec.
