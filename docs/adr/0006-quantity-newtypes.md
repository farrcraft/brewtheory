---
id: ADR-0006
title: Quantity representation with hand-written newtypes (supersedes ADR-0003 Decision 1)
status: accepted
date: 2026-12-20
deciders: [Joshua Farr]
supersedes: ADR-0003
superseded_by: null
related: [ADR-0003, ADR-0005, SPEC-0001, PLAN-0002, PLAN-0003]
---

# ADR-0006: Quantity representation with hand-written newtypes

> **Scope: this ADR replaces only Decision 1 of [ADR-0003](0003-rust-core-conventions.md)** (quantity and unit
> representation). ADR-0003's Decisions 2 to 5 (precision, errors and warnings, calculation conventions, crate layout)
> stay accepted and unchanged. ADR-0003 stays `accepted`, and its status history points here, so readers know that its
> Decision 1 is no longer current.

## Context
[ADR-0003](0003-rust-core-conventions.md) Decision 1 chose a **hybrid** (option 1D): the `uom` crate for physical
quantities, behind short type aliases, and hand-written newtypes for brewing scales. It also set a fallback. If Spike 1
showed unacceptable compile times or ergonomics with `uom`, the aliases would be swapped for option 1B, hand-written
newtypes for everything.

[PLAN-0002](../plans/completed/0002-hello-calculator-spike.md) T1 was that spike. It measured `uom` against thresholds
the owner had confirmed in advance ([the verdict](../plans/completed/0002-hello-calculator-spike.md#uom-verdict-t1)):

- **Compile time passed.** `uom` cost 6–12 s once on a clean build, and nothing measurable incrementally.
- **Error readability failed.** Three of the five seeded mistakes, including adding a mass to a volume and passing a
  volume where a mass is expected, reported typenum dimension exponents (`expected Z0, found PInt<UInt<UInt<UTerm, B1>, B1>>`)
  and never named the quantities. The aliases didn't help, because Rust prints the expanded type.
- **Correctness needed a workaround.** `uom` 0.38 rounds its US customary factors to seven significant digits (the gallon
  is 3.785412 L), which fails [SPEC-0001](../specs/0001-units-scales-and-preferences.md) R-6, AC-1, and AC-2. It also has no
  L/h or gal/h. Exact units were possible only through `uom`'s `unit!` macro, with a crate-level `#[macro_use]` and a
  standing rule never to use `uom`'s own US units.

The owner took the fallback on 2026-12-16. T1 replaced `uom` with newtypes in the same PR (#18), and removed it from the
workspace and from `cargo xtask check-arch`'s core allowlist. ADR-0003 is immutable once accepted, so its Decision 1 still
reads as if `uom` is current. This ADR records the decision that is actually in force (requested by the owner,
2026-12-20, from PLAN-0002's retro).

## Decision drivers
ADR-0003's drivers, of which these four bear on this decision:
- **D1 Unit safety:** mixing incompatible quantities, or an absolute temperature with a temperature difference, is a
  compile error.
- **D2 Brewing scales are first-class**, with correct, often non-linear conversions.
- **D4 Agent-friendliness:** compiler errors stay readable, and the conventions are enforceable mechanically.
- **D6 Build cost:** acceptable compile times and dependency weight.

One driver comes from the accepted spec:
- **D7 Exact factors:** defined units convert with their exact definitions, within 1 part in 10⁹ (SPEC-0001 R-6, R-7).

## Options considered

### Option A: Keep the hybrid (ADR-0003 1D), with exact units through `unit!`
Keep `uom` for physical quantities, and define exact US units and the volume rates with `uom`'s `unit!` macro, as T1's
workaround did. **Pros:** derived quantities and their arithmetic come free, and the dimension checks are complete.
**Cons:** it failed the error-readability threshold that the owner set for this case (D4). It needs a standing rule
(never use `uom`'s rounded US units) that nothing enforces yet. It adds `typenum`-heavy generics to every signature.

### Option B: Hand-written newtypes for everything (ADR-0003 1B, the fallback)
One newtype per physical quantity, stored as `f64` in an SI base unit, with exact cited factors and only the arithmetic
the calculations need. Brewing scales stay newtypes, as in ADR-0003. **Pros:** a mix-up reads "expected `Mass`, found
`Volume`", and all five seeded mistakes named both types. Every factor is exact and cited in one place. It adds no
dependencies. **Cons:** every cross-kind operation (rate × time, and later mass ÷ volume or energy) is written by hand,
and a missing one is a missing feature rather than a free result.

### Option C: Newtypes that wrap `uom` privately
Public newtypes as in B, each holding a `uom` quantity inside. **Pros:** readable public errors, and `uom`'s dimension
arithmetic is available inside the crate. **Cons:** every public operator still has to be written out, so it saves
little over B. It keeps the rounded-factor hazard, and it keeps `uom`'s generics in the build. Other typenum-based unit
crates (e.g. `dimensioned`) share A's error-readability problem, so they weren't evaluated separately.

| Driver | A: hybrid | B: newtypes | C: wrapped `uom` |
|---|---|---|---|
| D1 Unit safety | ✅ complete dimension checks | ✅ for every kind M1 uses; new kinds are added by hand | ✅ |
| D2 Brewing scales | ✅ newtypes | ✅ newtypes | ✅ newtypes |
| D4 Agent-friendliness | ❌ 3 of 5 errors unreadable; an unenforced rule | ✅ 5 of 5 readable | ⚠️ readable errors, but two layers to maintain |
| D6 Build cost | ⚠️ 6–12 s once; heavy generics | ✅ no dependencies | ⚠️ as A |
| D7 Exact factors | ⚠️ only through `unit!` and a rule | ✅ cited constants | ⚠️ as A |

## Decision
**Option B.** This decision **replaces ADR-0003 Decision 1** in full. Everything Decision 1 said that didn't depend on
`uom` is restated here, so that a reader doesn't need the superseded text.

- **Physical quantities are hand-written newtypes** in `bt-units`, each stored as `f64` in its SI base unit: `Mass`,
  `Volume`, `Temperature`, `TemperatureDelta`, `Time`, `Pressure`, and `VolumeRate` (as of M1). A new kind is added when a
  spec needs one.
- **Each newtype has a constructor and a read-out per supported unit** (`Volume::from_us_gallons`, `Volume::liters`). Every
  factor is a named constant that cites its source and states its validity, as `cargo xtask check-citations` enforces
  (ADR-0003 Decision 4).
- **Arithmetic is explicit.** Same-kind arithmetic (add, subtract, negate, scale by `f64`, and the ratio of two values of
  one kind) comes from one macro. A cross-kind operator (e.g. `VolumeRate × Time = Volume`) exists only once a calculation
  needs it, and it is written for the named types so a mismatch names both.
- **An absolute `Temperature` and a `TemperatureDelta` are different types.** Two temperatures subtract to a delta, a delta
  adds to a temperature, and two temperatures never add (SPEC-0001 R-4).
- **Brewing scales stay newtypes with one canonical representation**, as ADR-0003's table lists (`Gravity` in SG, `Color`
  in SRM, `Carbonation` in volumes, …). Exact and definitional conversions live in `bt-units`, and cited empirical models
  live in `bt-calc` (PLAN-0002 open question 3).
- **Where validation happens.** Brewing-scale newtypes validate on construction ("parse, don't validate"), so a `Gravity`
  is always within its physical limits. **Physical newtypes may hold any finite value**, because calculations need
  intermediate values outside input limits (a negative volume difference, a temperature drop). User and boundary input
  is validated against each quantity kind's physical limits before it becomes a quantity (SPEC-0001 R-10, R-11;
  [PLAN-0003](../plans/completed/0003-units-scales-and-preferences.md) T1). This restates ADR-0003's "construction validates" for
  the types it can apply to.
- **Unchanged from ADR-0003 Decision 1:**
  - all unit conversion happens in Rust, and the UI never converts;
  - the core owns display formatting;
  - quantities cross the boundary as `{ "value": number, "unit": "<code>" }`, using a stable set of unit codes that the
    core defines (BeerJSON identifiers where they exist).
- **No dimensional-analysis crate in the core** (`uom` or similar) without a new ADR. `cargo xtask check-arch`'s
  per-layer allowlist already enforces this.

## Consequences
- **Positive:**
  - Type errors name the quantities involved, which is what agents and reviewers read first.
  - Every factor is exact, cited, and in one module, so SPEC-0001's 10⁻⁹ tolerances hold by construction.
  - The core has no unit-library dependency, and nothing to upgrade or audit there.
  - The docs match the code again: ADR-0003 Decision 1 no longer reads as current.
- **Negative / trade-offs accepted:**
  - Each derived quantity and cross-kind operator is hand-written and needs its own tests. ADR-0003 already accepted this
    cost for the fallback. It grows with the recipe designer (M2), where mash thickness, specific heat, and extract
    potential arrive.
  - Dimension checks cover only the operators that exist. A formula that needs a missing operator has to drop to `f64`
    through `.si()` or add the operator. Reviewers should prefer adding the operator.
- **Follow-ups:**
  - **Done on acceptance (2026-12-20):** ADR-0003's status history says "Decision 1 superseded by ADR-0006", with
    `superseded_by` left `null` and the status left `accepted`, because its other decisions still stand. Its row in
    the [ADR index](README.md) says the same.
  - **Revisit before M2** if hand-written derived quantities multiply (for example, more than about ten cross-kind
    operators). That would be a new ADR, not an edit to this one.

## References
- [ADR-0003](0003-rust-core-conventions.md) Decision 1 and its fallback clause
- [PLAN-0002 § `uom` verdict](../plans/completed/0002-hello-calculator-spike.md#uom-verdict-t1): the thresholds, the
  timings, and the five seeded mistakes before and after the fallback
- [SPEC-0001 § Linear conversions](../specs/0001-units-scales-and-preferences.md#linear-conversions-exact-by-definition): the
  exact factors (NIST SP 811)
- `crates/bt-units/src/quantity.rs`: the newtypes and their cited factors
- `uom` 0.38 (docs.rs/uom); Alexis King, "Parse, don't validate" (2019)

## Status history
- 2026-12-20: proposed
- 2026-12-20: accepted by the owner
