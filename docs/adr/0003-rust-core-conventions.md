---
id: ADR-0003
title: Rust core conventions for quantities and units, numeric precision, error model, and crate layout
status: accepted
date: 2026-12-14
deciders: [Joshua Farr]
supersedes: null
superseded_by: null
related: [ADR-0002]
---

# ADR-0003: Rust core conventions for quantities and units, numeric precision, error model, and crate layout

## Context
[ADR-0002](0002-platform-and-local-first-architecture.md) puts BrewTheory's domain and calculation logic in a pure Rust
core, behind a thin, typed Tauri command layer. Every M1 calculator, and later the recipe designer, batches, and water
chemistry, builds on four foundations that are expensive to change once code depends on them:

1. **How quantities and units are represented.** Brewing mixes SI and US customary units, absolute temperatures with
   temperature differences, and non-SI scales that convert non-linearly (gravity in SG/°Plato/°Brix; color in SRM/EBC/°Lovibond).
2. **Numeric precision and rounding.**
3. **How errors and questionable results are reported.**
4. **How the core is split into crates** and which dependencies each crate may have.

Brewing math has some particular traits:
- Most formulas are **empirical approximations** with published sources, limited validity ranges, and competing models
  (e.g. IBU: Tinseth, Rager, Garetz).
- Correctness is the product's core value. A wrong strike temperature or priming-sugar amount ruins a batch.

## Decision drivers
- **D1 Unit safety:** mixing incompatible quantities, or confusing an absolute temperature with a temperature rise, should be
  a compile error where possible.
- **D2 Brewing scales are first-class:** gravity, color, bitterness, carbonation, and diastatic power with correct (often non-linear) conversions.
- **D3 Transparency:** every formula traces to a cited source; the model used is explicit; results outside a model's validated range are flagged.
- **D4 Agent-friendliness:** conventions are easy for agents to follow and enforce mechanically (types, lints), and compiler errors stay readable.
- **D5 Boundary-friendly:** values cross the Tauri command boundary as simple, typed, serializable data with generated TS types.
- **D6 Build cost:** acceptable compile times and dependency weight.

---

## Decision 1: Quantity and unit representation

### Options
- **1A: Plain `f64` with naming conventions** (`volume_l`, `temp_c`). Simple and fast to compile, but no safety (fails D1) and
  conversions get scattered around the code.
- **1B: Custom newtypes for everything** (`Mass`, `Volume`, `Temperature`, `TemperatureDelta`, `Gravity`, …), hand-written.
  Full control, readable errors, light builds. But every derived quantity (evaporation rate L/h, mash thickness L/kg, specific
  heat, PPG) needs hand-written arithmetic, and that reimplements a units library.
- **1C: `uom` for everything.** Zero-cost dimensional analysis with dimensions checked at compile time. Derived quantities come free,
  and it distinguishes `ThermodynamicTemperature` from `TemperatureInterval`. But it can't express brewing scales (SG↔°Plato is a
  polynomial, not a unit factor). It also has heavy generics (compile time, verbose types, harder errors for agents).
- **1D: Hybrid.** `uom` for physical dimensions, plus hand-written newtypes for brewing scales.

### Decision: 1D (hybrid)
- **Physical quantities** use `uom` (f64 storage, SI base internally): mass, volume, absolute temperature, temperature interval,
  time, pressure, mass concentration (mg/L ≙ ppm in water), and derived rates and ratios as needed.
  The core uses **short type aliases** (`Mass`, `Volume`, `Temperature`, `TemperatureDelta`, …) in a `units` module,
  so most code never spells out `uom` generics.
- **Brewing scales** are newtypes with a single canonical representation and explicit conversions:

  | Type | Canonical | Other scales / units |
  |---|---|---|
  | `Gravity` | specific gravity (SG) | °Plato, °Brix (with a refractometer wort-correction factor), gravity points |
  | `Color` | SRM | EBC, °Lovibond (non-linear) |
  | `Bitterness` | IBU | n/a |
  | `Carbonation` | volumes of CO₂ | g/L |
  | `DiastaticPower` | °Lintner | °WK |
  | `Percentage` / `Fraction` | fraction 0–1 | percent (for alpha acid, efficiency, attenuation, ABV) |

- **Construction validates.** Each type has fallible constructors (`Gravity::from_sg(1.050)?`) that reject non-finite and
  physically impossible values ("parse, don't validate"). Once you have an instance, it is valid.
- **All unit conversion happens in Rust.** The UI never converts units. The core also owns **display formatting** (per-unit
  default precision, metric/US system preference), so every screen shows the same numbers the same way.
- **At the boundary,** quantities are serialized as `{ "value": number, "unit": "<code>" }`, which is BeerJSON-compatible in shape.
  A stable set of unit codes is defined in the core.
- **Fallback:** if Spike 1 shows unacceptable compile times or ergonomics with `uom`, replace it with option 1B behind the same
  type aliases. The aliases are what make that swap cheap.

## Decision 2: Numeric precision and rounding

### Options
- **2A: `f64` throughout.**
- **2B: Decimal everywhere** (`rust_decimal`).
- **2C: `f64` for physical and calculated values; decimal or integer minor units for money only.**

### Decision: 2C
- **Calculations use `f64`.** Brewing formulas are empirical and transcendental (`powf`, `exp`); decimal types add cost without adding accuracy.
- **The core never rounds intermediate or returned values.** Rounding happens only in display formatting (Decision 1).
- **No exact equality on computed values.** Tests compare with `approx` and a documented tolerance for each assertion.
  Results may differ in the last few ulps across platforms, and that's acceptable.
- **Money** (inventory cost, purchases; post-M1) uses integer minor units or `rust_decimal`, decided when that spec exists.

## Decision 3: Error and result model

### Options
- **3A: Panics plus `anyhow` everywhere.** Easy to write, but opaque, can't be matched on, and panics crash the app.
- **3B: Typed error enums (`thiserror`) in the core, with a separate notion of *warnings* for results that are valid but questionable.**
- **3C: Return `Option`s and NaN sentinels.** Loses the reason for failure.

### Decision: 3B
- **No panics in core crates.** Core crates enable `#![forbid(unsafe_code)]` and deny `clippy::unwrap_used`, `expect_used`,
  `panic`, and `indexing_slicing` (tests are exempt).
- **Errors are typed enums** (`thiserror`), one per module area, and they carry structured context (e.g.
  `InputOutOfRange { field, min, max, actual }`). `anyhow` is allowed only in the app/adapter layer.
- **Warnings are not errors.** When a formula computes a result but the inputs fall outside the model's validated range (e.g.
  refractometer correction at high gravity), it returns `Calculated<T> { value: T, warnings: Vec<CalcWarning> }`. This keeps
  "can't compute" separate from "computed, but use with care", and lets the UI show both.
- **Errors cross the boundary as codes, not messages:** `{ "code": "calc.input_out_of_range", "params": { … } }`.
  Codes are stable and the UI renders the human-readable text, which keeps localization possible. Internal and system
  failures reach the UI only as a generic code; the details are logged on the Rust side.

## Decision 4: Calculation conventions
- **Every public calculation is a pure function** that takes typed inputs and returns `Result<Calculated<T>, E>`.
- **Competing models are explicit enum parameters** (`IbuModel::Tinseth | Rager | Garetz`). There's no hidden default in the
  core; defaults are a product decision made in specs and passed in by the caller.
- **Every formula's doc comment cites its source** (publication or author, and the equation) and states its validity range.
  Named constants also cite their source. Agents must not introduce an uncited formula.
- **Reference tests:** each calculation has golden tests against published or worked example values, with citations, plus
  `proptest` invariants where meaningful (conversion round-trips within tolerance, monotonicity such as "more sugar → higher
  gravity", identities).

## Decision 5: Crate layout and dependency rules

### Options
- **5A: A single `core` crate with modules.** Simplest, but nothing enforces the boundaries and everything rebuilds on any change.
- **5B: A few layered crates.**
- **5C: Many fine-grained crates (one per domain area).** Premature for the current scope.

### Decision: 5B
A Cargo workspace with layered crates, introduced only when needed:

| Crate | Contents | Introduced | May depend on |
|---|---|---|---|
| `bt-units` | Quantity aliases, brewing-scale newtypes, conversions, unit codes, display formatting | M1 | `uom`, `thiserror`, `serde` (feature) |
| `bt-calc` | Pure calculation functions, models, `Calculated<T>`, warnings | M1 | `bt-units` + the above |
| `bt-domain` | Entities and aggregates (recipe, equipment, batch, …) and domain rules | when the recipe designer starts | `bt-calc`, `bt-units` |
| app crate (Tauri `src-tauri`) | Commands, DTOs, TS type export, adapters (storage, files, devices), logging | M1 | anything |

- **Dependency direction** is strictly `app → domain → calc → units`. Core crates (`bt-*`) must not depend on Tauri, async
  runtimes, file or network I/O, clocks, or randomness. **CI enforces this** with a dependency allowlist check (e.g.
  `cargo-deny` bans or a `cargo metadata` script; the exact tool goes in the tooling ADR).
- **DTOs live in the app crate.** Core types may derive `serde` behind a feature flag, but the types exposed to TypeScript
  (generated, e.g. with specta/tauri-specta) are DTOs owned by the command layer. That keeps the core free of UI and binding concerns.
- **Edition 2024** for all crates. Toolchain pinning and MSRV policy go in the tooling ADR.
- Final crate names and the workspace location are confirmed in the repo-layout ADR; the **layering is what this ADR decides**.

---

## Consequences
- **Positive:**
  - Unit mix-ups and absolute-vs-delta temperature errors are caught at compile time.
  - Brewing scales are correct and centralized.
  - Every number on screen goes through one conversion and formatting path.
  - Calculations are pure, cited, model-explicit, and heavily tested.
  - Errors and warnings are structured and ready for localization.
  - Mechanical rules (lints, dependency checks) let agents follow the conventions reliably.
- **Negative / trade-offs:**
  - `uom` adds compile-time and type complexity (mitigated by the aliases and a fallback plan).
  - A DTO layer means some mapping boilerplate.
  - Strict no-panic lints make some code more verbose.
  - The citation requirement slows formula work. That's deliberate.
- **Follow-ups:**
  - **Spike 1** (from ADR-0002) adds: `uom` compile-time impact and agent ergonomics; a round-trip of a
    `{value, unit}` DTO and an error code through tauri-specta into TypeScript.
  - **Domain model / interchange ADR:** BeerJSON as canonical vs. import/export only. This ADR already aligns the boundary shape with BeerJSON.
  - **Calculations reference:** `docs/reference/calculations.md` (or one spec per calculator) collecting formulas, sources, and validity ranges.
  - **Testing strategy ADR:** broader conventions (UI, E2E, CI), building on the core testing rules here.

## References
- `uom` crate (docs.rs/uom). Dimensional analysis; `ThermodynamicTemperature` vs. `TemperatureInterval`
- `thiserror`, `approx`, `proptest`, `specta` / `tauri-specta` crates
- BeerJSON 1.0 schema: unit-tagged values as the interchange shape
- Alexis King, "Parse, don't validate" (2019)
- Formula sources to be cited per calculation (e.g. Tinseth IBU; ASBC tables for SG↔°Plato)

## Status history
- 2026-12-14: proposed
- 2026-12-14: accepted
- 2026-12-20: Decision 1 superseded by [ADR-0006](0006-quantity-newtypes.md) (hand-written quantity newtypes, the
  fallback taken after PLAN-0002 T1). Decisions 2 to 5 stand.
