---
id: PLAN-0003
title: Units, scales, and unit preferences in the core and at the boundary
status: done
created: 2026-12-20
updated: 2026-12-22
spec: SPEC-0001
milestone: M1
adrs: [ADR-0002, ADR-0003, ADR-0005, ADR-0006, ADR-0008]
---

# PLAN-0003: Units, scales, and unit preferences in the core and at the boundary

## Scope
This plan delivers [SPEC-0001](../../specs/0001-units-scales-and-preferences.md) **below the UI**: the full unit table in
`bt-units` and `bt-calc`, every conversion, validation, locale-aware formatting and input parsing, the preferences model,
on-device persistence, and the Tauri commands and mock fixtures that expose them. It builds on the slice that
[PLAN-0002](0002-hello-calculator-spike.md) left: quantity newtypes, `Gravity`, `Plato`, SG → °P, and the
minimal formatter.

**Why there's no UI in this plan.** SPEC-0001's screens (the **Units** settings screen and the per-field unit switch) are
built from SPEC-0002's shell: its field component, its touch targets, and where Units settings live (SPEC-0002 R-4).
SPEC-0002's plan can't start until the **UI components and styling ADR** is accepted
([M1 § Key ADRs](../../roadmap/M1-calculators.md#key-adrs-needed)). Building these screens here would mean building them twice.
So this plan ends at the command layer, where every SPEC-0001 rule is already enforced and tested, and **SPEC-0002's plan
finishes the UI-level ACs** listed below. This split was approved by the owner ([open question 1](#open-questions)).

**Targeted ACs:**

| AC | Here | Finished by SPEC-0002's plan |
|---|---|---|
| AC-1 to AC-13 (conversions) | fully: core golden and property tests | |
| AC-14, AC-15 (invalid input) | the core rejects the input with a coded error and the limit formatted in the field's unit | the field shows the error (SPEC-0002 R-11) |
| AC-16, AC-17 (warnings, metadata) | fully: core and command tests | the formula detail shows the metadata (SPEC-0002 R-13) |
| AC-18, AC-20, AC-29, AC-30 (display, locale) | fully: core and command tests | |
| AC-19 (same string on two screens) | one formatter in the core; the commands return its strings | E2E across two calculators |
| AC-21, AC-22 (system and overrides) | fully: core tests and command tests | the Units screen |
| AC-23, AC-24 (switch a field; change a preference) | the conversion and its display, without drift | the per-field switch and live redisplay |
| AC-25, AC-26, AC-27 (first launch, restart, corrupt store) | fully: core and app-crate tests with a temporary store | |
| AC-28 (no network) | | E2E with the network blocked, on the Units screen |
| AC-31 ("use by default" action) | the command that sets the override | the action and its E2E |

**Results (2026-12-22):** the "Here" column is done, and each AC has the tests that [§ Test strategy](#test-strategy) names.
AC-26 was also checked by restarting the real app on Windows and on the Android emulator (T7b, in the
[Changelog](#changelog)). The right-hand column, with all of AC-28, is still open.

**SPEC-0001 becomes `implemented` when SPEC-0002's plan finishes the right-hand column**, not at the end of this plan.

**Out of scope:** the PLAN-0002 spike screen stays throwaway. T6 ports it to the new conversion command so the E2E and
`mobile` smoke stay green, and SPEC-0002's plan deletes it. SPEC-0002's calculator state (last inputs, default models,
R-33) isn't stored here, but T7's store is laid out so that it can be added beside the preferences without a migration.

**No new ADR is needed.** The hand-written quantity types follow ADR-0003's own fallback clause (Decision 1, option 1B),
which the owner took on 2026-12-16. [ADR-0006](../../adr/0006-quantity-newtypes.md) (accepted 2026-12-20) records it and supersedes ADR-0003 Decision 1;
tasks cite ADR-0006 for quantity representation.

## Approach

### Crates and where each rule lives
ADR-0003 Decision 5 layers the core as `app → bt-calc → bt-units`. This plan keeps PLAN-0002's split: **exact and
definitional** conversions live in `bt-units`, and **cited empirical models** live in `bt-calc`, which turns their range
checks into warnings (PLAN-0002 open question 3, owner 2026-12-16).

| Rule | Crate | Why there |
|---|---|---|
| Unit codes, labels, precision, quantity kinds and size classes, physical limits | `bt-units` | Definitions, no models |
| Linear conversions (volume, mass, temperature, time, rate, pressure) | `bt-units` | Exact by definition (NIST SP 811) |
| SRM ↔ EBC (25 / 12.7) and vol ↔ g/L (1.9768) | `bt-units` | Follow from method definitions and a measured constant; no validated range |
| SG ↔ °P ↔ °Bx and SRM ↔ °L | `bt-calc` | Empirical fits with validated ranges, so they warn |
| The single `convert(kind, value, from, to)` entry point | `bt-calc` | It needs both crates, and it returns `Calculated<f64>` |
| Formatting, input parsing, locale context | `bt-units` | Formatting is owned by the core (ADR-0003 Decision 1) |
| The preferences model (system, overrides, resolution) | `bt-units` | Pure domain rules (SPEC-0001 R-16 to R-20) |
| The stored preferences document, file I/O, session state, commands | app crate | I/O and serialization (ADR-0003 Decision 5) |

### The unit table
- **`Unit`** grows from 4 codes to SPEC-0001's whole table. The codes are checked against the BeerJSON 1.0 schema in T1, as
  SPEC-0001 § Data & interoperability asks. For a unit BeerJSON lacks (the volume rates L/h and gal/h, probably), T1 composes
  a code from BeerJSON's parts (e.g. `l/hr`) and notes it in the unit's doc comment.
- **`QuantityKind`**: volume (large, small), mass (large, small), temperature, temperature difference, time, volume rate,
  pressure, gravity, color, carbonation, percentage. Each kind is table-driven: its allowed units, its Metric and US
  default units, and its physical limits. That one table is what T1's tests, the preferences, and the command layer all read.
- **Temperature difference reuses the `C` and `F` codes.** The kind comes from the field, not the code, so
  `{ value: 5, unit: "C" }` is a rise of 5 °C in a difference field. Every command that takes a quantity also takes its kind.
- **Physical limits for non-SG gravity and °L input** are derived from the SG limits through the same fit the conversion
  uses, so a value that's valid in °P is always valid in SG.

### Conversions
- **°P → SG** (new, AC-9) **inverts Buhl's cubic numerically** (bracketed Newton with a bisection fallback over
  0.950–1.300 SG, a fixed iteration cap, and no panics), instead of using a second published fit. A second fit would make
  SG → °P → SG drift by more than AC-9's 1 × 10⁻⁶ SG. The cubic is monotonic over that range (PLAN-0002 T2's property
  test), so the root is unique. The source is Buhl eq. 41, cited as "inverse of".
- **°Bx = °P numerically** (SPEC-0001 § Gravity). It's a cited identity, with the same validated range and warning as °P.
- **SRM ↔ °L** uses SPEC-0001's fit, cited to [S7] as a secondary source. Its metadata says that the primary source is
  unknown and that the fit worsens for dark colors (owner, Q8).
- **Conversion metadata (R-9, AC-17):** each non-linear conversion has a `ConversionInfo` in the core: a stable model id,
  the citation, a note (for example "many guides round this to 1.97"), and the validated range. **The core owns the model
  ids and the citation text.** That answers PLAN-0002's retro question: bibliographic text isn't localized, and keeping
  it in Rust next to the `# Source` doc comment means there's one place to fix it.

### Display and input
- **Locale context.** The core takes a `NumberFormat { decimal_separator }` and never reads the OS itself (no I/O in
  `bt-*`). Where the separator comes from is [open question 2](#open-questions). The recommendation is that the UI reads
  the platform's own value once at startup (`Intl.NumberFormat().formatToParts(1.1)` gives the decimal symbol, and
  `navigator.language` gives the region) and passes both, unprocessed, to `load_preferences`. That gives the real app and
  the browser mock the same path, and Playwright can test a German locale. The core accepts only `.` and `,`, and anything
  else falls back to `.`.
- **Formatting** gains the locale separator, keeps no grouping, and keeps the PLAN-0002 rules (per-unit precision,
  trailing zeros, no "-0").
- **Field input crosses the boundary as text.** `parse_quantity(text, kind, unit)` trims the text, accepts `.` or `,` as the
  decimal separator (R-23, AC-30), rejects empty, non-numeric, and non-finite text (R-10, AC-14), and checks the kind's
  physical limits (R-11, AC-15). Parsing in the core keeps the "1,050 means 1.050" rule out of the UI. Values that are
  already quantities still cross as `{ value, unit }` (ADR-0003 Decision 1). This extends ADR-0003's boundary convention
  rather than changing it, and [open question 3](#open-questions) asks the owner to confirm that.
- **Errors carry display strings for their limits.** SPEC-0002 R-16 has the UI render messages from codes and params,
  but the UI may not round. So `units.out_of_range` gains `min_display` and `max_display` ("−459.7 °F"), formatted in the
  field's unit and locale, next to the raw numbers.

### Preferences
- **The model** is `UnitPreferences { system, overrides }`, with `unit_for(kind)`, `set_system`, `set_override` (which
  rejects a unit outside the kind), `clear_override`, and `reset_overrides`. Overrides survive system changes (R-17, AC-22).
- **The first-launch default** comes from `default_system_for_region(Option<&str>)`: US for `US` and the ISO 3166-1 codes of
  its territories (`AS`, `GU`, `MP`, `PR`, `UM`, `VI`), and Metric for any other code or no region (R-20, AC-25).
- **Defaults aren't written on first launch.** The store is written only when the user changes something, so first launch
  never touches the disk.

### Persistence (app crate)
- **A versioned JSON document** at `<app config dir>/preferences.json`, with
  `{ "version": 1, "system": "us", "overrides": { "gravity": "plato" } }`. Its kind and unit names are the stable codes,
  never Rust enum names. Tauri's path API gives the directory on every platform, including Android and iOS.
- **Written atomically:** write to a temporary file, then rename. A crash mid-write leaves the old file.
- **Reads never fail the app** (R-21, AC-27): a missing, unreadable, or unparseable file, an unknown version, or an
  unknown kind or unit gives the region defaults. The problem is logged and the bad file is left in place until the
  next write replaces it.
- **Hand-written, not `tauri-plugin-store`** ([open question 4](#open-questions)). It needs only `serde_json` (already
  used) and `std::fs`, and it's tested against a temporary directory without a running app. The plugin adds a JS package,
  a capability, and its own file format for a single file. SPEC-0002's calculator state goes in a second file next to
  this one, so a corrupt calculator state can't reset the units (SPEC-0002 R-35).
- **Session state:** a `Mutex<Session { number_format, preferences, store }>` in Tauri managed state. Every command
  formats with the session's locale and resolves units from its preferences.

### Commands
These replace the spike's `convert_gravity`.

| Command | Returns | Used for |
|---|---|---|
| `load_preferences(locale)` | `PreferencesDto`: the system, then for each kind its unit, whether it's overridden, and its allowed units with labels | Startup; the Units screen; unit pickers |
| `set_unit_system(system)`, `set_unit_override(kind, unit)`, `clear_unit_override(kind)`, `reset_unit_overrides()` | `PreferencesDto` | The Units screen; "use by default" (AC-31) |
| `parse_quantity(text, kind, unit)` | `{ value, display }` or a coded error | Every input field |
| `convert_quantity(value, kind, to)` | `{ value, display, warnings, model }` | Per-field switches (AC-23); redisplay after a preference change (AC-24) |
| `conversion_info(kind, from, to)` | `ConversionInfoDto` or `null` for exact conversions | The formula detail (AC-17) |

**The tauri-specta type names** (PLAN-0002 retro): live with `number | null` and the `_Serialize` / `_Deserialize` split.
`client.ts` keeps re-exporting them under plain aliases, as it does for `GravityResult`, so only one file sees the
generated names. Revisit if the aliases outgrow a short block.

### The mock
- **Stateless commands** (`parse_quantity`, `convert_quantity`, `conversion_info`) answer from fixtures keyed by their
  arguments plus the locale, as `convert_gravity` does now.
- **Preference commands are stateful.** The mock holds the current stored document (in memory, and in `localStorage` so
  a browser reload behaves like a restart). Each answer is a fixture keyed by (the document before, the call) and gives
  the document after and the `PreferencesDto`. The mock **stores and looks up** and never resolves a unit itself. The
  `mock_fixtures` test replays every fixture through the real session, as it does today. This plan adds the fixtures the
  command tests need; SPEC-0002's plan adds the ones its screens need.

## Affected areas
| Path | Change |
|---|---|
| `crates/bt-units/src/unit.rs` | The full unit table: codes, labels, `ALL` |
| `crates/bt-units/src/kind.rs` (new) | `QuantityKind`, size classes, allowed units, defaults, physical limits |
| `crates/bt-units/src/quantity.rs` | Color and carbonation exact conversions; per-kind linear dispatch |
| `crates/bt-units/src/format.rs` | Locale separator; precision for every unit |
| `crates/bt-units/src/parse.rs` (new) | Text input parsing and validation |
| `crates/bt-units/src/preferences.rs` (new) | `UnitSystem`, `UnitPreferences`, region defaults |
| `crates/bt-units/src/units_error.rs` | New variants (e.g. `NotANumber`, `UnitNotAllowed`) with codes |
| `crates/bt-calc/src/gravity.rs` | °P → SG inverse; °Bx |
| `crates/bt-calc/src/color.rs` (new) | SRM ↔ °L |
| `crates/bt-calc/src/convert.rs` (new) | The `convert` entry point and `ConversionInfo` |
| `apps/brewtheory/src-tauri/src/` | `store.rs` and `session.rs` (new); commands and DTOs; `build.rs` and the capability; remove `convert_gravity` |
| `apps/brewtheory/src-tauri/Cargo.toml`, `Cargo.lock` | `tempfile` as a dev-dependency (MIT / Apache-2.0) |
| `apps/brewtheory/src/bindings/` | Regenerated |
| `apps/brewtheory/src/commands/` | Client, Tauri, and mock implementations; fixtures |
| `apps/brewtheory/src/HelloCalculator.tsx`, `apps/brewtheory/src/main.tsx` | Port the spike screen to `convert_quantity`; call `load_preferences` at startup |
| `docs/specs/0001-units-scales-and-preferences.md` | Changelog notes for the codes and the AC split (no requirement changes) |
| `docs/plans/`, `docs/roadmap/M1-calculators.md` | This plan's checklist and retro; M1 links it |

## Tasks
Each task is one agent session and one PR. T1 comes first. T2 and T4 can then run in parallel with each other. T3 needs
T2. T5 needs T1. T6 and T7 come last, in order.

### T1: The unit table and quantity kinds
- **ACs:** SPEC-0001/AC-20; the core half of AC-14 and AC-15
- **Depends on:** none · **Parallel:** no
- **Work:**
  - Check SPEC-0001's codes against the BeerJSON 1.0 schema (the `*UnitType` enums in its JSON Schema files). Record the
    result in the PR, and in the SPEC-0001 changelog if a code differs.
  - Extend `Unit` to every unit in the unit table, with codes, labels, and precisions.
  - Add `QuantityKind` and its table: allowed units, Metric and US defaults, physical limits in each unit.
  - `Quantity::new(kind, value, unit)` validates finiteness, whether the unit is allowed, and the physical limits, with the
    limit reported in the given unit.
- **Verification:** table-driven tests that every unit has SPEC-0001's precision (AC-20) and every kind has SPEC-0001's
  defaults and limits; rejection tests for −1 L, −300 °C, 1.350 SG, and NaN (the core half of AC-14 and AC-15).
  `just check` green.
- [x] done (PR: #38)

### T2: Exact conversions across every linear kind
- **ACs:** SPEC-0001/AC-1 to AC-7, AC-11, AC-13
- **Depends on:** T1 · **Parallel:** yes, with T4 and T5
- **Work:** per-kind dispatch over `quantity.rs`'s existing factors; SRM ↔ EBC (25 / 12.7) and vol ↔ g/L (1.9768) as cited
  constants; `bt-units`' half of the conversion API for exact kinds.
- **Verification:** golden tests for AC-1 to AC-6, AC-11, and AC-13 with their stated tolerances; a property test over
  every linear unit pair in the table, across its physical range (AC-7). `just check` green, including
  `check-citations` for the new constants.
- [x] done (PR: #42)

### T3: Empirical conversions, the `convert` entry point, and metadata
- **ACs:** SPEC-0001/AC-8 (kept), AC-9, AC-10, AC-12, AC-16, AC-17
- **Depends on:** T2 · **Parallel:** no
- **Work:** °P → SG by inverting Buhl's cubic; °Bx = °P; SRM ↔ °L; `convert(kind, value, from, to) -> Result<Calculated<f64>, CalcError>`
  covering every kind; `ConversionInfo` for every non-linear pair, with model ids, citations, notes, and validated
  ranges.
- **Verification:** AC-8 stays green; a property test of SG → °P → SG within 1 × 10⁻⁶ from 0.950 to 1.300 (AC-9); 12.0 °P =
  12.0 °Bx and SG → °Bx = SG → °P (AC-10); 10 °L = 12.786 SRM ± 0.001, plus a round trip (AC-12); warnings at 1.140 and
  0.996 SG (AC-16); a table-driven test that every non-linear pair has a citation and a range (AC-17). `just check` green.
- [x] done (PR: #43)

### T4: Locale-aware formatting and text input
- **ACs:** SPEC-0001/AC-18, AC-29, AC-30; the core half of AC-14, AC-15, and AC-19
- **Depends on:** T1 · **Parallel:** yes, with T2 and T5
- **Work:** `NumberFormat` with the decimal separator; formatting for every unit without grouping; `parse_quantity` text
  parsing (`.` or `,`, trimmed, rejecting empty, non-numeric, and non-finite text); out-of-range errors carry their limits
  formatted in the field's unit and locale.
- **Verification:** 1.05 SG → "1.050" and "1,050"; 18.927 L → "18.93 L" and "18,93 L"; 1000 L → "1000.00 L" and never
  "1,000.00 L" (AC-29); −0.04 °C → "0.0 °C" (AC-18); "1.050" and "1,050" both parse to 1.050 SG in either locale (AC-30);
  "", "abc", "NaN", and "Infinity" are rejected (AC-14); −460 °F is rejected with `min_display` "-459.7 °F" (AC-15).
  `just check` green.
- [x] done (PR: #48)

### T5: The preferences model
- **ACs:** SPEC-0001/AC-21, AC-22, AC-25; the core half of AC-23 and AC-24
- **Depends on:** T1 · **Parallel:** yes, with T2 and T4
- **Work:** `UnitSystem`, `UnitPreferences`, and `default_system_for_region`.
- **Verification:** every kind's US and Metric defaults (AC-21); overrides survive Metric → US and are cleared by
  reset (AC-22); `US`, `PR`, `DE`, and no region (AC-25); 18.93 L ↔ 5.00 gal shown without drift through repeated
  switches, using T2's conversion (the core half of AC-23); after a preference change, a set of values resolved to the new
  units equals their converted values (the core half of AC-24). `just check` green.
- [x] done (PR: #49)

### T6: The stateless commands, bindings, and mock
- **ACs:** SPEC-0001/AC-17 and AC-29 at the boundary; keeps PLAN-0002's E2E green
- **Depends on:** T3, T4 · **Parallel:** no
- **Work:** `parse_quantity`, `convert_quantity`, and `conversion_info`, with their DTOs, registration, `build.rs`, and the
  capability. Session state holds only the locale in this task: `load_preferences` arrives in T7, and until then the
  session uses the `.` separator. Regenerate the bindings. Add client methods and fixtures (including a German-locale
  case). Port the spike screen to `convert_quantity` and delete `convert_gravity`.
- **Verification:** app-crate command tests, and the `mock_fixtures` test over the new fixtures. Vitest for the client and
  mock. `just check` and `just e2e` (Chromium and WebKit) green. `just dev-app` shows a real conversion.
- [x] done (PR: #50)

### T7: Preferences commands, the store, and close-out
- **ACs:** SPEC-0001/AC-21, AC-22, AC-25, AC-26, AC-27 at the boundary; AC-31's command
- **Depends on:** T5, T6 · **Parallel:** no
- **Work:** `store.rs` (the versioned document, atomic writes, fallback reads); the full session; `load_preferences` and the four
  set commands; stateful mock fixtures; the UI calls `load_preferences` at startup with the platform locale. Close the
  plan: the AC table in Scope gets its results, and the retro lists what SPEC-0002's plan inherits.
- **Verification:**
  - App-crate tests against a temporary directory: set the system and overrides, drop the session, load a new one, and the
    same preferences are in effect (AC-26). Missing, empty, malformed, version 99, and unknown-unit files each start with
    region defaults and no error (AC-27). `set_unit_override(volume_large, gal)` resolves every large-volume field to gal
    (AC-31's command).
  - The `mock_fixtures` test passes over the stateful fixtures. `just check` and `just e2e` are green.
  - `just dev-app` on Windows: change a preference through the devtools console, restart, and it's kept. On the Android
    emulator, the same check through the WebView inspector, recorded in the PR. iOS is covered by SPEC-0002's native
    smoke (AC-34).
- [x] T7a, the store: done (PR: #56)
- [x] T7b, the commands, mock, startup call, and close-out: done (PR: #TBD)

## Test strategy

| AC | Verification |
|---|---|
| AC-1 to AC-6, AC-11, AC-13 | `bt-units` golden tests, with each tolerance from the spec (T2) |
| AC-7 | `bt-units` property test over every linear unit pair (T2) |
| AC-8 | `bt-calc` golden test against NBS C440 Table 114, kept from PLAN-0002 (T3) |
| AC-9 | `bt-calc` property test, 0.950–1.300 SG (T3) |
| AC-10, AC-12, AC-16 | `bt-calc` unit tests (T3) |
| AC-17 | `bt-calc` table-driven test (T3), and an app-crate test of `conversion_info` (T6) |
| AC-14, AC-15, AC-18, AC-29, AC-30 | `bt-units` unit tests (T4), and app-crate tests and fixtures (T6); field rendering is SPEC-0002's plan |
| AC-19 | One formatter, tested in T4; the two-screen E2E is SPEC-0002's plan |
| AC-20 | `bt-units` table-driven test (T1) |
| AC-21, AC-22, AC-25 | `bt-units` unit tests (T5), and app-crate command tests (T7) |
| AC-23, AC-24 | `bt-units` and `bt-calc` tests of conversion and resolution (T5); UI E2E in SPEC-0002's plan |
| AC-26, AC-27 | App-crate integration tests with `tempfile` (T7); manual restart on desktop and the Android emulator (T7) |
| AC-28, AC-31 (the action) | SPEC-0002's plan, which builds the Units screen and the per-field switch |

Every new fixture is replayed through the real command by `mock_fixtures`, so no expected value in TypeScript is written
by hand.

## Risks & mitigations
- **The WebView's locale may not match the OS region** (e.g. an English UI on a German device, or Android WebView reporting
  only the language). Mitigation: T7 records what `navigator.language` and the decimal symbol report on Windows, the
  Android emulator, and the iOS simulator. If the region is missing, R-20 already says to use Metric. If that answer is
  wrong for real users, a native locale read in the app crate is a small change behind the same command.
- **The stateful mock outgrows its fixtures.** Every pair of (document, call) is a fixture. Mitigation: this plan records
  only the sequences its tests use. If SPEC-0002's screens need far more, that plan decides whether to generate them
  (the "live input" question in PLAN-0002's retro).
- **BeerJSON lacks some codes** (the volume rates). Mitigation: T1 composes codes from BeerJSON's parts and documents each
  one. The codes are stable from then on, because the stored document uses them.
- **Task size.** T1 and T7 are the largest. If either passes about 400 changed non-generated lines, it splits at a natural seam
  (T1: the codes, then the kinds; T7: the store, then the commands), and the split is recorded in the Changelog.

## Rollback
Each task is one PR on `main`, and nothing outside the app touches it: no migration, no remote data. A task's PR reverts
cleanly, and later tasks depend on earlier ones, so they revert in reverse order. The stored document is versioned and
written only on a user change, so reverting T7 leaves at most an unread `preferences.json` behind.

## Open questions
All answered by the owner on 2026-12-20, when they approved the plan: each takes the recommended option.

1. [x] **The UI split.** This plan stops at the command layer, and SPEC-0002's plan builds the Units screen and per-field
   switch and finishes AC-19, AC-23, AC-24, AC-28, and AC-31 ([Scope](#scope)). The alternative is to wait for the UI components
   ADR and build those screens here. **Recommended:** the split. The core work isn't blocked, and the screens get built once.
   **Answer (owner, 2026-12-20):** the split.
2. [x] **Where the locale comes from.** **Recommended:** the UI reads the platform's decimal symbol and region once
   (`Intl.NumberFormat`, `navigator.language`) and passes them unprocessed to `load_preferences`. The real app and the mock
   share that path, and E2E can test it. **Alternative:** read the OS locale in the app crate (e.g. with the `sys-locale`
   crate), plus a decimal-separator table in the core. That's closer to the OS region, but it adds a dependency and a data
   table, and the browser mock can't reach it.
   **Answer (owner, 2026-12-20):** the UI reads the platform's values and passes them through.
3. [x] **Field text crosses the boundary.** `parse_quantity` takes the raw field text, so the "." / "," rule lives in the
   core ([Approach](#display-and-input)). Is that within ADR-0003's boundary convention, or should a short ADR record it?
   **Recommended:** within it. It's the "UI never converts" rule applied to parsing, and quantities still cross as
   `{ value, unit }`.
   **Answer (owner, 2026-12-20):** within ADR-0003; no new ADR.
4. [x] **The store.** **Recommended:** a hand-written versioned JSON file, rather than `tauri-plugin-store`
   ([Approach](#persistence-app-crate)).
   **Answer (owner, 2026-12-20):** the hand-written file.
5. [x] **A converted °L can be below the °L input limit.** SRM 0 converts to 0.561 °L, and inputs below 0.6 °L are
   rejected (SPEC-0001 § Color, Validity). `convert` returns it, because it validates inputs, not results. It shows as
   "0.6 °L", which parses back. **Recommended:** keep it. A field keeps its full-precision value and converts it rather
   than parsing its display (R-8), so it never re-validates a converted value. SPEC-0002's plan should keep it that way.
   The alternative is to clamp results to the input limits, which would break the round trip for colors near 0.
   Found in T3, for the owner.
   **Answer (owner, 2026-12-20):** keep the °L result as it is. Don't clamp converted values.

## Changelog
- 2026-12-20: drafted
- 2026-12-20: approved by the owner, with the recommended answer to each open question
- 2026-12-20: ADR-0006 accepted; added to `adrs`
- 2026-12-20: T1 implemented. Details the task text left open:
  - **BeerJSON codes:** all of SPEC-0001's codes match BeerJSON 1.0, and the volume rates are `l/hr` and `gal/hr`.
    Recorded in the SPEC-0001 changelog.
  - **The default time unit is minutes** in both systems, because SPEC-0001 § Default units doesn't name one. This is for
    owner review, and is noted in the SPEC-0001 changelog.
  - **°P and °Bx limits are constants in `bt-units`** (`Gravity::MIN_PLATO` and `MAX_PLATO`, Buhl's fit at 0.950 and
    1.300 SG), because `bt-units` can't call `bt-calc`. A `bt-calc` test keeps them equal to `gravity_to_plato` at the SG
    limits.
  - **Kinds have stable codes** (`volume_large`, …), with `from_code`, ready for T7's stored document. They add two error
    codes, `units.unknown_kind` and `units.unit_not_allowed`, which the app crate already maps.
- 2026-12-20: T2 implemented. Details the task text left open:
  - **The `bt-units` half of the API** is `quantity::convert_exact(Quantity, Unit) -> Result<Option<f64>, UnitsError>`.
    It takes a `Quantity`, so its input is already checked against the kind's limits. `Ok(None)` marks a pair that
    needs a model (any two gravity scales, or °L with SRM or EBC), which T3's `convert` sends to `bt-calc`. Converting a
    unit to itself returns the value unchanged for every kind, gravity included.
  - **The constants** are `factors::EBC_PER_SRM` (25 / 12.7) and `factors::CO2_GRAMS_PER_LITER_PER_VOLUME` (1.9768),
    next to the other factors.
  - **AC-2's "1 lb → g"** crosses size classes (lb is a large mass, g a small one), so the test converts 1 lb to kg.
  - **AC-7's property test** samples each of the 34 exact ordered pairs over its physical range, up to 10⁶ where the
    kind has no upper limit.
- 2026-12-20: T3 implemented. Details the task text left open:
  - **°P → SG** is `plato_to_gravity`: Newton's method on Buhl's cubic inside a shrinking bracket over 0.950–1.300 SG,
    bisecting whenever a Newton step would leave it, stopping at 10⁻¹⁴ SG (`PLATO_INVERSE_TOLERANCE_SG`) or after 100
    steps. °P outside `Gravity::MIN_PLATO` to `MAX_PLATO` is rejected with the limits in °P.
  - **Every gravity direction warns from one range, stated in SG** (1.00000–1.12913, the NBS table's 0–30 °Bx), since
    the model is a function of SG. °P ↔ °Bx returns the value unchanged and takes its warning from the °P → SG check.
  - **`convert(kind, value, from, to)`** validates the input as a `Quantity`, takes exact pairs from `convert_exact`, and
    sends gravity and °L pairs to their models. A new `CalcError::NoConversion` (`calc.no_conversion`) guards the
    dispatch. A test converts every pair of every kind, so it can't fire for the unit table.
  - **`conversion_info` covers R-9's whole set:** every pair of gravity, color (SRM ↔ EBC too, for its "1.97" note), and
    carbonation units. It returns `None` for a unit to itself and for the SI kinds. The plan's "`null` for exact
    conversions" means those SI kinds.
  - **Validity is `Limits` plus a unit**, not `ValidatedRange`, because SRM ↔ EBC, °L, and CO₂ have no upper bound.
    The gravity entry states the same range as the warning, and a test checks this.
  - **Notes are stable codes** (`conversion.ebc_factor_often_1_97`, `conversion.lovibond_primary_source_unknown`, …).
    The UI renders them as text, as it does for error and warning codes, so prose stays out of the core. Citations
    are text, as planned. SPEC-0002's plan writes the note texts. This is for owner review.
  - [Open question 5](#open-questions): a converted °L can be below the °L input limit.
- 2026-12-20: the owner answered open question 5: a converted °L is kept as it is, even below the °L input limit
- 2026-12-21: T4 implemented. Details the task text left open:
  - **`NumberFormat::from_decimal_separator(&str)`** takes the platform's symbol as it is and falls back to "." for
    anything but ",". `format(value, unit, number_format)` takes it as a parameter. The spike command passes the default
    until T6 adds the session.
  - **Errors stay locale-free.** `UnitsError::OutOfRange` keeps its raw limits, and
    `UnitsError::limits_display(number_format)` formats them. So `Quantity::new` and `convert` need no locale, and
    their out-of-range errors get the same strings. T6 adds `min_display` and `max_display` to the error DTO from it,
    because that's where the session's locale is.
  - **`parse_quantity` takes only plain decimals:** an optional sign, digits, and at most one "." or ",". Exponents
    ("1e3") and grouped numbers ("1,000.5") are rejected. The new error is `units.not_a_number`, which the app crate
    already maps. It covers empty text too.
  - **A displayed limit is rounded, so it can be just outside the limit.** Absolute zero shows as "-459.7 °F" (AC-15's own
    example), but typing −459.7 is rejected, because the limit is −459.67. Of the current limits, only this one rounds
    outward.
  - `parse_quantity` joins `check-citations`' exemption list, as `format` did: it converts nothing.
- 2026-12-21: T5 implemented. Details the task text left open:
  - **`UnitSystem` has stable codes,** `metric` and `us`, with `from_code`, ready for T7's stored document. An unknown
    code is the new error `units.unknown_system`, which the app crate already maps.
  - **An override equal to the system's default is kept as an override.** A US brewer who picks gal keeps gal after
    switching to Metric (R-17). The Units screen therefore marks it as overridden.
  - **`default_system_for_region` takes a bare region code** ("US", in either case), not a language tag. "en-US" gives
    Metric, so T7 must take the region out of `navigator.language` before calling it.
  - AC-23's core test is in `bt-units`. AC-24's is in `bt-calc`, because it covers every kind, gravity included.
  - `default_system_for_region` joins `check-citations`' exemption list: it converts nothing.
- 2026-12-22: T6 implemented. Details the task text left open:
  - **The logic is in `Session`** (`session.rs`), and the Tauri commands only forward to it. So the command tests and
    `mock_fixtures` run any locale without an app. It's managed state without a `Mutex`, because nothing changes it
    yet; T7 adds the `Mutex` with the first command that does.
  - **Every range the UI shows comes formatted.** Besides `units.out_of_range`, the `calc.outside_validated_range` warning
    also has `min_display` and `max_display`, and `conversion_info`'s `validity` has `minDisplay` and `maxDisplay`. The plan
    named only the error, but the UI may not round these either (R-15).
  - **`model` is the core's id** (`gravity.buhl_2023_eq41`). It replaces the spike's `source` and its `buhl-2023-eq41`, and
    `app.unsupported_unit` is gone, because every gravity scale now converts.
  - **Kinds and units cross as strings,** like `QuantityDto.unit`, so an unknown code is a coded error from the core.
  - **The mock's locale** is a `createMockClient` parameter, "." by default, until T7's `load_preferences` sets it.
- 2026-12-22: [ADR-0008](../../adr/0008-code-organization.md) accepted; added to `adrs`. The app crate and the command client
  now have a folder per feature, with no behavior change. T7 builds on that:
  - T6's logic moved from `Session` to `units/service.rs`, and `Session` only holds state. The preference commands, their
    DTOs, and their logic go in a feature folder, not in `Session`.
  - The client methods are grouped by feature (`commands.units.convertQuantity`), and each feature's fixtures are in
    `src/commands/<feature>/fixtures/`.
  - `just lint` now checks ADR-0008's size and import rules. A new shared module in the app crate, if T7 needs one, has to
    be added to `SHARED` in `xtask/src/structure/imports.rs`. `quantity.rs` is now the folder `quantity/`, with the same
    public paths.
  - The [affected areas](#affected-areas) table and the task texts keep their original paths.
- 2026-12-22: T7 split into T7a (the store) and T7b (everything else), at the seam that § Risks names. T7a implemented.
  Details the task text left open:
  - **The store is in the `preferences` feature folder** (ADR-0008): `document.rs` has the JSON format, and `store.rs` the
    file. `Session` is a shared module and can't refer to a feature, so T7b can't put the store inside it as § Persistence
    describes. The session holds the core's `UnitPreferences`, and the store is managed beside it.
  - **`load` returns `None` when there is nothing usable,** and the caller applies the region's defaults, so the store
    doesn't need the region. A missing file isn't logged, because every first launch has one.
  - **One bad entry rejects the whole document,** including a known unit under the wrong kind.
  - **Saves don't lock.** They share one temporary file, so T7b must hold the session's lock while it saves.
  - `serde_json` is now a normal dependency of the app crate, not only a test one.
- 2026-12-22: T7b implemented. Details the task text left open:
  - **The store isn't managed state.** Each preferences command makes a `PreferencesStore` from the app's config directory.
    Tauri opens the window before the app's `setup` hook could register one, and the UI loads the preferences as soon as it
    mounts.
  - **A change is stored first, then put in effect.** If it can't be stored, the command returns the new code
    `preferences.save_failed` and the old preferences stay in effect. So the app never shows a choice that a restart would
    lose.
  - **A change before `load_preferences` is refused** with `app.internal`. Applying it to the defaults would overwrite
    stored preferences that were never read.
  - **`load_preferences` takes `{ decimalSeparator, language }`** as the platform reports them. The app crate takes the
    region out of the language tag (`preferences/locale.rs`). A tag without a region ("en") gives Metric.
  - **The UI shows calculators only once loading has finished,** because the session's locale formats their numbers. If
    loading fails, it says so and shows them with the defaults.
  - **A mock fixture has the document `before` and `after` the call.** The mock keeps the stored document in `localStorage`,
    and `mock_fixtures` replays each fixture on a real store. The mock has fixtures for the `en-US` and `de-DE` locales
    only, so a browser with another one shows the loading error in `just dev`.
  - **T7a's test of a unit under the wrong kind** used `srm`, which is an unknown code. It now uses `SRM`.
  - **Restart check (AC-26):** Metric and a gal override for large volumes were set through the WebView's debugging port,
    and were in effect after a restart, on Windows and on the Android emulator (API 35). The first launch wrote no file.
    Windows ran a debug build of the app instead of `just dev-app`.
  - **What the platforms report** (§ Risks):

    | Platform | `navigator.language` | Decimal symbol |
    |---|---|---|
    | Windows 11, WebView2, English (US) | `en-US` | `.` |
    | Android emulator, English (US) | `en-US` | `.` |
    | Android emulator, the app's language set to German | `de-DE` | `,` |
    | iOS simulator | not measured: it needs the Mac | |

    Every one has a region. A device whose region differs from its language wasn't tried.
- 2026-12-22: done; moved to `completed/`

## Retro (on completion)
**What differed from the plan:**
- **T7 was split** into the store (T7a) and the commands (T7b), at the seam that § Risks named.
- **ADR-0008 arrived between T6 and T7,** so the code is in feature folders and not at the paths in
  [§ Affected areas](#affected-areas). The session holds only state, and the store is beside it.
- **Every range the UI shows comes formatted from the core,** not only the limits in errors (T6).

**What SPEC-0002's plan inherits:**
- **The right-hand column of the AC table** in [§ Scope](#scope), after which SPEC-0001 can become `implemented`.
- **`commands.preferences`** answers every call with all the preferences in effect. `App.tsx` only waits for the first
  answer, so the plan decides where the UI keeps it. A field's switch and AC-24's redisplay use `convertQuantity`.
- **Texts for the codes:** errors (now with `preferences.save_failed`), warnings, and the conversion notes (T3).
- **More mock fixtures,** one for each pair of document and call that its screens use. A `PreferencesDto` takes about
  120 lines, so decide early whether to generate them.
- **The calculator state's store** is a second file beside `preferences.json`. `PreferencesStore` has the atomic write to
  share, and its saves need a lock around them.
- **Converted values aren't validated again** ([open question 5](#open-questions)).
- **Removing the spike screen** and its E2E tests. One of them covers the German locale and needs a replacement.

**Follow-ups:**
- **Read the iOS simulator's locale values** in the next session on the Mac.
- **A device whose region differs from its language** (English on a German device) gets the language's region. If that
  proves wrong for real users, read the region natively in the app crate, behind the same command (§ Risks).
- **The default time unit, minutes,** still awaits the owner's review (T1; also in the SPEC-0001 changelog).
