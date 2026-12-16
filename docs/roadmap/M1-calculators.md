---
id: M1
title: Calculators
status: planned
target: when ready
---

# M1: Calculators

> **Draft for owner review (2026-12-15).** The scope comes from the accepted [vision § M1 cut](../vision.md#m1-the-calculator-cut).
> The spec breakdown, the infrastructure M1 carries, and the exit criteria are proposals. The
> [open questions](#open-questions) need the owner's answer before this milestone becomes `active`.

## Goal
A brewer can install BrewTheory on their computer or phone and, with no connection, get trustworthy answers for unit
conversion, gravity and ABV, carbonation, and yeast pitching, in the units they choose.

## Exit criteria
**Product**
- [ ] Every spec below is `implemented`: its acceptance criteria have passing verification.
- [ ] Every calculator works **fully offline**. The app makes no network requests at runtime; an E2E test with the network
      blocked proves it.
- [ ] The user's unit preferences (default system, plus per-quantity overrides) persist across restarts. Per
      [inventory Q5](../inventory/README.md#answers), they are the only data M1 keeps.
- [ ] The brew-day ergonomics criteria (defined in [SPEC-0002](#specs)) are met on every calculator screen, at phone and
      desktop sizes.

**Trustworthy math** ([ADR-0003](../adr/0003-rust-core-conventions.md) Decision 4)
- [ ] Every formula and named constant in `bt-calc` cites its source and states its validity range, and **a CI check
      enforces it** (the [PLAN-0001](../plans/completed/0001-repo-skeleton.md) follow-up).
- [ ] Every calculation has golden tests against cited worked examples, plus property tests where an invariant exists.
- [ ] Inputs outside a model's validated range return a warning, and the UI shows it next to the result.
- [ ] Where the literature offers competing models, the result names the model used. The user can see the formula and its
      source (vision principle 3 and the "model choice" open question, settled in [SPEC-0002](#specs)).

**Shipping**
- [ ] The app builds and runs on Windows, macOS, Linux, and Android, and on iOS at least in the simulator (see
      [open question 2](#open-questions)).
- [ ] An installable build is produced from a tagged commit, so a brewer other than the owner can install it.
- [ ] Each calculator group was usable on `main` as soon as its spec was implemented: M1 ships incrementally, not at the end
      (vision risk mitigation).

## Specs
In delivery order. IDs are reserved here; each spec is drafted in its own session from [the template](../templates/spec.md).

| Spec | Title | Covers | Depends on | Status |
|---|---|---|---|---|
| SPEC-0001 | Units, scales, and unit preferences | The supported units and scales for every M1 quantity (volume, mass, temperature and temperature change, pressure, gravity, color, CO₂, …); conversions and their accuracy; display precision; the default system and per-value overrides; how preferences persist | n/a | not drafted |
| SPEC-0002 | Calculator shell and brew-day ergonomics | How the user finds and opens a calculator; the common input → result pattern (live update, invalid input, warnings, the formula-and-source detail); model choice; measurable ergonomics criteria (touch targets, contrast, type size); phone and desktop layouts | SPEC-0001 | not drafted |
| SPEC-0003 | Unit conversion calculator | Volume, mass, temperature, gravity (SG / °P / Brix), color (SRM / EBC / °L) | SPEC-0001, SPEC-0002 | not drafted |
| SPEC-0004 | Gravity and ABV calculators | ABV, hydrometer temperature correction, refractometer conversion (including in the presence of alcohol), attenuation, gravity adjustment and dilution, boil-off | SPEC-0001, SPEC-0002 | not drafted |
| SPEC-0005 | Carbonation calculators | CO₂ volumes, forced-carbonation pressure, priming sugar, bottle estimator | SPEC-0001, SPEC-0002 | not drafted |
| SPEC-0006 | Yeast calculators | Pitch rate, yeast starter sizing | SPEC-0001, SPEC-0002 | not drafted |

**Why six specs rather than four groups:** the [lifecycle](../process/lifecycle.md#specs-the-what) gives cross-cutting
concerns their own specs. Units and the calculator shell are shared by all four groups. Putting them in the first group's
spec would make that spec too large and hide decisions the other three depend on.

**Infrastructure plan (no spec):** PLAN-0002, the "hello calculator" spike that [ADR-0002](../adr/0002-platform-and-local-first-architecture.md)
calls Spike 1 and that [PLAN-0001](../plans/completed/0001-repo-skeleton.md) deferred: the first real `bt-units` and
`bt-calc` code on `uom`, mobile projects and the `mobile` CI workflow, WebKit E2E, the formula-citation check, and the first
bundle-size and startup measurements on iOS and Android. It runs **alongside SPEC-0001 and SPEC-0002 drafting** and must
finish before the first spec's implementation plan is approved, because it can trigger the
[ADR-0003 `uom` fallback](../adr/0003-rust-core-conventions.md).

## Key ADRs needed
- **UI components and styling** (an [ADR-0004](../adr/0004-ui-framework.md) follow-up): headless accessible primitives
  plus a styling system and design-system direction. Needed before SPEC-0002's implementation plan.
- **Release, signing, and distribution** (an [ADR-0005](../adr/0005-repo-layout-and-tooling.md) follow-up): code signing,
  notarization, the Android keystore, app stores vs. direct download, and the update channel. Needed before the "installable
  build" exit criterion.
- **Mobile performance budget:** [ADR-0004](../adr/0004-ui-framework.md) says the tooling ADR sets the initial bundle and
  time-to-interactive targets, but [ADR-0005](../adr/0005-repo-layout-and-tooling.md) doesn't. Proposed: PLAN-0002 measures,
  then a short ADR (or an ADR-0005 successor) sets the budget and the CI check.
- **Not needed for M1:** storage engine and domain model (before M2), reference data (no catalogs in M1), sync.
  Preference persistence is an implementation detail of SPEC-0001's plan ([inventory Q5](../inventory/README.md#answers)).

## Out of scope (deferred to later milestones)
- Recipes, equipment profiles, and batches. Calculators take their inputs directly (e.g. boil-off rate, batch volume); they
  don't read them from a saved profile.
- Reference catalogs. No yeast-strain, sugar, or style database: inputs are values the user types, or cited constants
  (e.g. the fermentable fraction of table sugar). See [inventory Q7](../inventory/README.md#answers).
- Recipe-level calculations: IBU, recipe color, mash and strike temperature, efficiency, and water chemistry.
- Saving calculator inputs or results, history, export and import, sync.
- Localization beyond English. Errors already cross the boundary as codes ([ADR-0003](../adr/0003-rust-core-conventions.md)
  Decision 3), so it stays possible.
- App-store listings, unless the release ADR chooses them.

## Notes / risks
- **Risk: a wide first milestone.** The inventory lessons say every earlier attempt stalled before shipping. Mitigations:
  each group ships on its own as soon as its spec is implemented; SPEC-0001 and SPEC-0002 are kept to what the four groups
  need; and PLAN-0002 is time-boxed.
- **Risk: infrastructure creep, again.** PLAN-0002 and the two ADRs are the only infrastructure M1 carries. Anything else
  waits until a spec needs it.
- **Risk: sources disagree.** Refractometer correction and yeast pitch rates have several published models. Each spec must
  name its default model and source, and SPEC-0002 settles whether the user can switch models. That's why yeast comes last.
- **Risk: Tauri mobile maturity** ([ADR-0002](../adr/0002-platform-and-local-first-architecture.md) trade-offs). PLAN-0002
  surfaces this early. If mobile is blocked, desktop calculators still ship, and the gap is recorded rather than worked around.
- Non-beer framing (vision personas): gravity, ABV, carbonation, and yeast calculators don't assume beer. Each spec
  covers a mead, cider, or wine scenario where the math applies.

## Open questions
1. **Spike placement.** [ADR-0002](../adr/0002-platform-and-local-first-architecture.md) labels Spike 1 "(M0)", but M0
   excludes feature implementation and its exit criteria don't list the spike. Proposed: PLAN-0002 is M1's first plan, as
   above. Alternative: add it to M0's exit criteria.
2. **iOS in M1.** Shipping to an iPhone needs an Apple Developer Program membership. Proposed: M1 requires iOS to build and
   run in the simulator (as the `mobile` workflow already plans), and a device or TestFlight build is a release-ADR decision.
3. **What "shipped" means.** Proposed: unsigned desktop installers and an Android APK attached to a GitHub release, with
   signing as soon as the release ADR settles it. Alternative: M1 ends at "builds in CI", and releasing is its own milestone.
4. **Spec order within the groups.** The vision orders the groups unit conversion → gravity/ABV → carbonation → yeast.
   Should SPEC-0004 split (e.g. ABV and corrections first, adjustment and dilution second) if it exceeds three plans?
   Proposed: decide when it's drafted.
