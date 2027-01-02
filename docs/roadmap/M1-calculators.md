---
id: M1
title: Calculators
status: planned
target: when ready
---

# M1: Calculators

> **Drafted 2026-12-15; [open questions](#open-questions) answered by the owner on 2026-12-15.** The scope comes from the
> accepted [vision § M1 cut](../vision.md#m1-the-calculator-cut). The milestone stays `planned` until the owner makes it `active`.

## Goal
A brewer can install BrewTheory on their computer or phone and, with no connection, get trustworthy answers for unit
conversion, gravity and ABV, carbonation, and yeast pitching, in the units they choose.

## Exit criteria
**Product**
- [ ] Every spec below is `implemented`: its acceptance criteria have passing verification.
- [ ] Every calculator works **fully offline**. The app makes no network requests at runtime; an E2E test with the network
      blocked proves it.
- [ ] The user's unit preferences (default system, plus per-quantity overrides), each calculator's last inputs, and their
      default models persist across restarts. They are the only data M1 keeps: [inventory Q5](../inventory/README.md#answers)
      (preferences only), widened by the owner's answers to [SPEC-0002](../specs/0002-calculator-shell-and-brew-day-ergonomics.md#open-questions)
      Q1 and Q2.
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
- [ ] The app builds and runs on Windows, macOS, Linux, and Android, and on iOS in the simulator. A device or TestFlight
      build isn't required ([open question 2](#open-questions)).
- [ ] A tagged GitHub release carries CI-built desktop installers and an Android APK, so a brewer other than the owner can
      install the app. They may be unsigned; signing follows the release ADR and doesn't block M1
      ([open question 3](#open-questions)).
- [ ] Each calculator group was usable on `main` as soon as its spec was implemented: M1 ships incrementally, not at the end
      (vision risk mitigation).

## Specs
In delivery order. IDs are reserved here; each spec is drafted in its own session from [the template](../templates/spec.md).

| Spec | Title | Covers | Depends on | Status |
|---|---|---|---|---|
| [SPEC-0001](../specs/0001-units-scales-and-preferences.md) | Units, scales, and unit preferences | The supported units and scales for every M1 quantity (volume, mass, temperature and temperature change, pressure, gravity, color, CO₂, …); conversions and their accuracy; display precision; the default system and per-value overrides; how preferences persist | n/a | implemented |
| [SPEC-0002](../specs/0002-calculator-shell-and-brew-day-ergonomics.md) | Calculator shell and brew-day ergonomics | How the user finds and opens a calculator; the common input → result pattern (live update, invalid input, warnings, the formula-and-source detail); model choice; the result scale; measurable ergonomics criteria (touch targets, contrast, type size); phone and desktop layouts | SPEC-0001 | implemented |
| [SPEC-0003](../specs/0003-unit-conversion-calculators.md) | Unit conversion calculators | Volume, mass, temperature, gravity (SG / °P / Brix), color (SRM / EBC / °L) | SPEC-0001, SPEC-0002 | draft |
| SPEC-0004 | Gravity and ABV calculators | ABV, hydrometer temperature correction, refractometer conversion (including in the presence of alcohol), attenuation, gravity adjustment and dilution, boil-off | SPEC-0001, SPEC-0002 | not drafted |
| SPEC-0005 | Carbonation calculators | CO₂ volumes, forced-carbonation pressure, priming sugar, bottle estimator | SPEC-0001, SPEC-0002 | not drafted |
| SPEC-0006 | Yeast calculators | Pitch rate, yeast starter sizing | SPEC-0001, SPEC-0002 | not drafted |

**Plans:** [PLAN-0003](../plans/completed/0003-units-scales-and-preferences.md) (done 2026-12-22) delivers SPEC-0001 below the UI: the core,
persistence, and commands. [PLAN-0004](../plans/completed/0004-calculator-shell.md) (done 2027-01-02) delivers SPEC-0002, builds SPEC-0001's
screens, and finishes its UI-level ACs.

**Why six specs rather than four groups:** the [lifecycle](../process/lifecycle.md#specs-the-what) gives cross-cutting
concerns their own specs. Units and the calculator shell are shared by all four groups. Putting them in the first group's
spec would make that spec too large and hide decisions the other three depend on.

**Infrastructure plan (no spec):** [PLAN-0002](../plans/completed/0002-hello-calculator-spike.md) (done 2026-12-20), the "hello calculator" spike that [ADR-0002](../adr/0002-platform-and-local-first-architecture.md)
calls Spike 1 and that [PLAN-0001](../plans/completed/0001-repo-skeleton.md) deferred: the first real `bt-units` and
`bt-calc` code, mobile projects and the `mobile` CI workflow, WebKit E2E, the formula-citation check, and the first
bundle-size and startup measurements on iOS and Android. It took the
[ADR-0003 `uom` fallback](../adr/0003-rust-core-conventions.md): the quantities are hand-written newtypes. Its
[retro](../plans/completed/0002-hello-calculator-spike.md#retro-on-completion) lists what SPEC-0001's and SPEC-0002's plans
inherit.

## Key ADRs needed
- ~~**UI components and styling**~~ → [ADR-0010](../adr/0010-ui-components-and-styling.md): native HTML elements, CSS
  Modules, and design tokens.
- **Release, signing, and distribution** (an [ADR-0005](../adr/0005-repo-layout-and-tooling.md) follow-up): code signing,
  notarization, the Android keystore, app stores vs. direct download, and the update channel. The release workflow is
  needed for the GitHub-release exit criterion, but signing doesn't block M1 ([open question 3](#open-questions)).
- **Mobile performance budget:** [ADR-0004](../adr/0004-ui-framework.md) says the tooling ADR sets the initial bundle and
  time-to-interactive targets, but [ADR-0005](../adr/0005-repo-layout-and-tooling.md) doesn't. PLAN-0002 has measured
  the [baselines](../plans/completed/0002-hello-calculator-spike.md#results); a short ADR (or an ADR-0005 successor) now
  sets the budget and the CI check.
- **Not needed for M1:** storage engine and domain model (before M2), reference data (no catalogs in M1), sync.
  Persisting preferences and calculator state is an implementation detail of the SPEC-0001 and SPEC-0002 plans
  ([inventory Q5](../inventory/README.md#answers)); it is small, versioned, device-local data, not the M2 storage engine.

## Later
Deferred to later milestones; each item is also in the [backlog](backlog.md#from-m1).

- Recipes, equipment profiles, and batches. Calculators take their inputs directly (e.g. boil-off rate, batch volume); they
  don't read them from a saved profile.
- Reference catalogs. No yeast-strain, sugar, or style database: inputs are values the user types, or cited constants
  (e.g. the fermentable fraction of table sugar). See [inventory Q7](../inventory/README.md#answers).
- Recipe-level calculations: IBU, recipe color, mash and strike temperature, efficiency, and water chemistry.
- Saving calculator results, history, export and import, sync. (Each calculator's last inputs *are* restored in M1, per
  [SPEC-0002](../specs/0002-calculator-shell-and-brew-day-ergonomics.md) R-15.)
- Localization beyond English. Errors already cross the boundary as codes ([ADR-0003](../adr/0003-rust-core-conventions.md)
  Decision 3), so it stays possible.
- App-store listings, unless the release ADR chooses them.

## Not doing
n/a: M1 rules nothing out beyond the vision's product-wide [non-goals](../vision.md#non-goals-for-now) (accounts,
telemetry, a hosted service, commercial-brewery features).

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
All answered by the owner on 2026-12-15.

1. [x] **Spike placement.** [ADR-0002](../adr/0002-platform-and-local-first-architecture.md) labels Spike 1 "(M0)", but M0
   excludes feature implementation and its exit criteria don't list the spike.
   **Answer:** PLAN-0002 is M1's first plan, as described [above](#specs). It isn't an M0 exit criterion.
2. [x] **iOS in M1.** Shipping to an iPhone needs an Apple Developer Program membership.
   **Answer:** M1 requires iOS to build and run in the simulator (as the `mobile` workflow already plans). A device or
   TestFlight build is a release-ADR decision and doesn't block M1.
3. [x] **What "shipped" means.**
   **Answer:** a tagged GitHub release with CI-built desktop installers and an Android APK. They may be unsigned; signing
   comes as soon as the release ADR settles it, and doesn't block M1.
4. [x] **The size of SPEC-0004** (gravity and ABV, six calculators).
   **Answer:** one spec stays reserved. Whoever drafts it splits it (e.g. ABV and corrections first, then adjustment,
   dilution, and boil-off) if it clearly needs more than three plans.
