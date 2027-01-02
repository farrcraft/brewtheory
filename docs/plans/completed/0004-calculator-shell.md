---
id: PLAN-0004
title: Calculator shell, result scale, and unit screens
status: done
created: 2026-12-24
updated: 2027-01-02
spec: SPEC-0002
milestone: M1
adrs: [ADR-0002, ADR-0003, ADR-0004, ADR-0005, ADR-0008, ADR-0010, ADR-0011]
---

# PLAN-0004: Calculator shell, result scale, and unit screens

## Scope
This plan delivers all of [SPEC-0002](../../specs/0002-calculator-shell-and-brew-day-ergonomics.md), **AC-1 to AC-42**. It also
finishes the UI half of [SPEC-0001](../../specs/0001-units-scales-and-preferences.md) that
[PLAN-0003](0003-units-scales-and-preferences.md#scope) left open: **AC-14, AC-15, AC-17, AC-19, AC-21 to AC-24,
AC-28, and AC-31**. When it is done, both specs can become `implemented`.

It also does ADR-0010's [work for this plan](../../adr/0010-ui-components-and-styling.md#consequences): tokens, fonts, shared
components, the token check, the browser baseline, and the native checks.

**Out of scope:**
- **Real calculators.** They come with SPEC-0003 to SPEC-0006. This plan builds two reference calculators, which release
  builds don't contain. Until SPEC-0003's plan adds the first real one, a release build's home screen has no calculators.
- **The mobile performance budget ADR.** The first real calculator gives it something to measure.
- **Release signing and Android's `INTERNET` permission,** which belong to the release ADR.

## Approach

### Decisions that need an ADR first
[ADR-0004](../../adr/0004-ui-framework.md) left its UI architecture follow-up open (routing, async state, forms).
[ADR-0011](../../adr/0011-ui-architecture.md) (T1) settles it, and no UI task starts until it is merged. It confirmed all four
answers this plan assumed. It also has the React conventions that every UI task follows.

| Question | Answer | Why |
|---|---|---|
| Navigation | A small router of our own on the browser's History API | There are four kinds of screen. Tauri's Android back handler already calls the WebView's `goBack` when it has history (`AppPlugin.kt`, tauri 2.13.1), so history entries should make R-3 work without native code |
| Open sheets | Opening one adds a history entry, so back closes the sheet before it leaves the screen | ADR-0010 asks for Android back to close the dialog |
| Shared state | React context and hooks, with no state or query library | All data is local. There is nothing to cache, retry, or refetch |
| Code splitting | The calculator, Units, and About screens load as separate chunks | ADR-0004 asks for it from the start |

### Where the code lives
| Part | Place | Notes |
|---|---|---|
| Scale geometry and labels | `bt-calc`, `scale.rs` | R-37: a domain rule that needs the formatter |
| Reading a number without its limits, and formatting one without its unit | `bt-units` | Needed by restored inputs, and by fields and the plate, which show the unit apart |
| What a calculator *is*, and how one is evaluated | App crate, new shared module `calculator/` | Added to `SHARED` in `xtask/src/structure/imports.rs`. Features don't import each other, so the types they share must sit below them |
| List, evaluate, and stored-state commands | App crate, feature `calculators/` | Knows only the registry |
| Reference calculators | App crate, feature `reference/` | Compiled only with `debug_assertions` |
| The registry | Composed in `lib.rs` | Each later spec adds its feature's definitions here |
| Screens | `src/features/`: `home`, `calculator`, `units`, `about` | |
| Controls, navigation, message texts, and state that outlives a screen | `src/components/`, `src/navigation/`, `src/messages/`, `src/session/` | Shared, so they import no feature |

**A definition is data plus a pure function.** It holds R-32's items: name, group, description, inputs, results, models,
formula metadata, and scales. The function takes valid quantities and returns results from `bt-calc`. Definitions carry
their English names, labels, and help text. Errors, warnings, and notes still cross as codes, and the UI holds their texts.

### One command evaluates a calculator
`evaluate_calculator` takes the whole form and returns the whole screen's state. A single answer can't mix old and new
values, which is the simplest way to keep R-11's promise that a stale result is never shown.

**Request:** the calculator's id; for each input, an entry and an optional unit; for each result, an optional unit and model.
- An entry is **typed** (raw text) or **held** (a `{ value, unit }` quantity). A field is typed while the brewer edits it. A
  unit switch, a preference change, or a restore makes it held. The core always converts the held original, so repeated
  switching can't drift (SPEC-0001 R-8).
- A missing unit means the preferred one, and a missing model means the brewer's default or else the recommended one. The
  core resolves both, not the UI.

**Answer:**
- For each input: its text, unit, quantity if the text is a number, and error if there is one.
- For each result: its state (a value, the missing inputs, or blocked by an invalid input), number, unit label, warnings, model
  and whether that is recommended or the brewer's default, formula detail, and scale. The scale is there in every state (R-41).

**In the UI,** only the answer to the latest request is used. While one is on its way the last answer stays for at most
300 ms, then the result shows "calculating". A failed command shows the generic message, never the previous result.

### The scale
`bt-calc` gets a `ScaleSpec` (ends, numbered steps, and minor graduations for one unit) and a function that returns a
`Scale`: labels and graduations with positions in percent, the marker, and the untested regions.
- **The marker** is a position plus `within`, `below`, or `above`. The last two draw an arrowhead at the end (R-39).
- **Untested regions** come only from a validated range on the result's own quantity (R-40).
- **The UI does no arithmetic.** It passes the percentages to CSS custom properties through the DOM's style API, which our
  security policy should allow. T11 confirms this under the real policy.

### Reference calculators
The spec describes the reference calculator as part of the mock layer. It has to exist in Rust, because the mock answers
only what a real command answered (`mock_fixtures`), and AC-34 runs it on a phone. It is labelled as a test tool, and its
formula says it isn't a brewing formula.

| | Reference A | Reference B |
|---|---|---|
| Inputs | Volume (large, default 20 L) and gravity | Gravity |
| Primary result | A temperature from both inputs, with two models, a scale in °C and °F, and a validated range on the result for one model | Gravity in °P, with one model and no scale |
| Secondary result | Gravity in °P: a real unit conversion that depends only on gravity | none |
| Warning range | Gravity, 1.000–1.129 SG | the same |
| Covers | Most ACs, including AC-8 (an independent result) and AC-11 (a conversion's detail) | AC-18 (one model), AC-19 (the same string on two screens), AC-35 (no scale) |

They sit in a "Development" group after the four M1 groups. Empty groups are hidden.

### Stored calculator state
A second versioned file, `calculators.json`, sits beside `preferences.json`. It holds each calculator's inputs as
`{ value, unit }` and the default models (R-33). The atomic write moves out of `PreferencesStore` into a shared module.
- **One bad entry affects one calculator** (R-35), unlike the preferences, where it rejects the document. An unknown
  version empties the whole state.
- **Every change is saved without a timer** (R-15). One save runs at a time, and the latest state waits behind it, so fast
  typing doesn't queue up disk writes.
- **An out-of-range value is stored and restored with its error** (R-34). If it can't be converted to the preferred unit, it
  is shown in the unit it was entered in.
- **Unreadable text such as "1.0.5" isn't stored,** because it isn't a quantity ([open question 2](#open-questions)).

### Mocks and live typing
PLAN-0002 left this open: results update on every keystroke, and the mock knows only recorded answers.
- **Fixtures are generated.** The Rust side lists the requests, including each prefix of a typed value ("1", "1.", "1.0"), and
  a new `just fixtures` recipe runs them through the real functions and writes the answers. `mock_fixtures` fails if the
  committed files are stale, as `bindings-check` does. The preferences fixtures move to it too.
- **An unrecorded input** in `just dev` says that the mock has no answer for it.
- **The mock stores calculator state** in `localStorage` and returns it as saved. It stores and looks up, and computes nothing.
- **The mock and its fixtures load as a separate chunk,** so the native app doesn't load them at startup.

The alternative, compiling the core to WebAssembly for the browser build, is in [open question 3](#open-questions).

### Accessibility and layout checks
T9 adds one E2E helper that runs AC-19 to AC-23's checks on a screen: target sizes and spacing, text sizes, contrast, axe, and
horizontal scrolling, at both test sizes and appearances. Every later UI task adds its screen or state to it, so problems
show up with the screen that causes them.

## Affected areas
| Path | Change |
|---|---|
| `crates/bt-units/`, `crates/bt-calc/` | Number reading and formatting helpers; `scale.rs` |
| `apps/brewtheory/src-tauri/src/` | `calculator/`, `calculators/`, `reference/`, a shared atomic write; commands, capability, and `build.rs` |
| `apps/brewtheory/src/` | Styles, fonts, components, navigation, messages, session, features, command client; the spike screen is deleted |
| `apps/brewtheory/e2e/` | New specs and the ergonomics helper; the spike's specs are deleted |
| `apps/brewtheory/vite.config.ts`, Tauri config, `gen/apple` | Build target; iOS deployment target 16.4 |
| `eslint.config.js`, `tools/repo-tools/`, `xtask/`, `justfile` | Token and arithmetic checks, license list, shared module, `just fixtures` |
| `.github/workflows/mobile.yml` | Native smoke test |
| `docs/` | ADR-0011, design rules, this plan, index and spec updates |

## Tasks
Each task is one agent session and one PR. T1, T2, and T4 can start as soon as the plan is
approved.

**SPEC-0003's plan can start once T10 and T11 are merged.** The remaining tasks don't change how a calculator is defined.

### Phase 1: foundations

### T1: ADR-0011, UI architecture
- **ACs:** none directly; enables SPEC-0002/AC-2 to AC-4
- **Depends on:** none
- **Parallel:** true
- **Work:** compare at least two options each for navigation and shared state, and settle the table
  [above](#decisions-that-need-an-adr-first). Record the React conventions agents need. Update this plan if an answer differs.
- **Verification:** `just docs-lint`; the owner's merge accepts it
- [x] done (PR: #62)

### T2: Tokens, fonts, and the browser baseline
- **ACs:** SPEC-0002/AC-27; groundwork for AC-20 and AC-21
- **Depends on:** none
- **Parallel:** true
- **Work:** `tokens.css` with ADR-0010's palette, type, and spacing; the four Barlow files with their license; the Vite build
  target; iOS 16.4 in the Tauri config and the Xcode project. Replace `index.css`. Add the lint that rejects raw colors and
  `px` font sizes outside the tokens. Write the design system's usage rules into `docs/design/`.
- **Verification:** tests of the lint with good and bad CSS; a test of the palette's contrast ratios; an E2E test that
  switches the appearance; the `mobile` workflow, run by hand on the branch
- [x] done (PR: #63)

### T3: Native probes
- **ACs:** de-risks SPEC-0002/AC-3, AC-22, AC-23, AC-34
- **Depends on:** T2
- **Parallel:** true
- **Work:** throwaway pages on the Android emulator and the iOS simulator that answer five questions. Record the answers here.
  1. Does Android back follow `history.pushState` entries, and close a `<dialog>`?
  2. Does `rem` text follow the system's text size? WKWebView may need `font: -apple-system-body` on the root element, which would also
     change the default root size.
  3. How much of the 254 px plate stays visible at 360 × 640 with the keyboard open, and does a sticky plate work?
  4. Which system setting is the largest one up to 200 % on each platform?
  5. Can the iOS edge swipe (SPEC-0002 R-3) be turned on, and does it follow `history.pushState` entries? Tauri has no setting for
     it, so it needs a native call. If that isn't worth it, the owner decides what happens to R-3.

  It also adds the message for a WebView below the baseline ([open question 5](#open-questions)).
- **Verification:** screenshots and measurements in the [results](#t3-results). iOS needs the owner's Mac or a CI run
- [x] done (PR: #64)

### Phase 2: the core and the boundary

### T4: The result scale in the core
- **ACs:** SPEC-0002/AC-36 to AC-39 (core half)
- **Depends on:** none
- **Parallel:** true
- **Work:** `ScaleSpec`, `Scale`, and the `bt-units` helpers for reading and formatting a bare number.
- **Verification:** unit tests for the ends, a value beyond each end, untested regions, and locale; property tests that
  positions stay within 0–100 % and keep the order of values
- [x] done (PR: #65)

### T5: Calculator definitions and evaluation
- **ACs:** SPEC-0002/AC-6 to AC-9, AC-15 to AC-18, AC-39 (logic); SPEC-0001/AC-14, AC-15, AC-23, AC-24 (logic)
- **Depends on:** T4
- **Parallel:** true
- **Work:** the shared `calculator/` module (definition types, evaluation, registry) and the two reference calculators.
- **Verification:** Rust tests of every result state, typed and held entries, unit and model resolution, and the group order;
  a test that a release registry has no reference calculators
- [x] done (PR: #66)

### T6: Commands and generated fixtures
Two PRs, as [Risks](#risks--mitigations) allows: **T6a**, the generator and the separate mock chunk, then **T6b**, the commands.
- **ACs:** SPEC-0002/AC-1, AC-7, AC-10, AC-11 (boundary)
- **Depends on:** T5
- **Parallel:** false
- **Work:** `list_calculators` and `evaluate_calculator` with their DTOs, bindings, and client. `just fixtures`, the stale check, and
  the mock as a separate chunk. Move the preferences fixtures to the generator.
- **Verification:** `mock_fixtures`; mock tests; the native bundle's first chunk contains no fixtures
- [x] T6a done (PR: #67)
- [x] T6b done (PR: #68)

### T7: Stored calculator state
- **ACs:** SPEC-0002/AC-13, AC-31 to AC-33 (storage)
- **Depends on:** T6
- **Parallel:** true
- **Work:** the shared atomic write, the `calculators.json` document and store, commands to load state, save inputs, and set or
  reset a default model, and the mock's storage.
- **Verification:** Rust tests in a temporary directory: round trip, corrupt file, unknown version, one bad calculator, an
  unknown model, and an out-of-range input
- [x] done (PR: #69)

### Phase 3: the interface

### T8: Shared components
Two PRs, as [Risks](#risks--mitigations) allows: **T8a**, the message texts, then **T8b**, the controls and icons.
- **ACs:** SPEC-0002/AC-14, AC-15, AC-26; SPEC-0001/AC-14, AC-15 (component half)
- **Depends on:** T1, T2
- **Parallel:** true
- **Work:** button, number field, unit button, radio rows, sheet, message, and icons. The texts for every error, warning, and
  conversion-note code, with the generic fallback. Controls grow with their text (`min-height`, never a fixed `height`;
  [T3](#text-size)). The sheet takes its open state and close request from outside and returns
  focus to the control that opened it (ADR-0011).
- **Verification:** component tests, including `inputmode` with and without negatives (iOS's decimal keyboard has no minus sign, so
  negative fields need another mode); a Rust-backed test that every known code has a text; Playwright for the sheet's
  focus, Escape, and focus return
- [x] T8a done (PR: #70)
- [x] T8b done (PR: #71)

### T9: Navigation, the home screen, and the ergonomics checks
Two PRs, as [Risks](#risks--mitigations) allows: **T9a**, navigation, home, and startup, then **T9b**, the ergonomics helper and T3's
text-size and viewport work.
- **ACs:** SPEC-0002/AC-1, AC-2, AC-3; AC-19 to AC-23 for home
- **Depends on:** T1, T3, T6, T8
- **Parallel:** false
- **Work:** the router, the home screen, a calculator route, and startup. Delete the spike screen and its tests. Add
  `@axe-core/playwright` and the ergonomics helper. Connect sheets to history, and add the lint that keeps `history`,
  `location`, and browser storage in the modules allowed to use them (ADR-0011). From the [T3 results](#t3-results): text size
  on iOS, the text scale, the safe areas, and a screen area that follows the visual viewport.
- **Verification:** component test with calculators in all groups; E2E for opening, home, and browser back; the helper, with
  its own tests on pages that break each rule; `mobile` still finds the UI
- [x] T9a done (PR: #72)
- [x] T9b done (PR: #73)

### T10: The calculator screen
- **ACs:** SPEC-0002/AC-6 to AC-9, AC-14 to AC-16, AC-22, AC-25; SPEC-0001/AC-14, AC-15, AC-19
- **Depends on:** T9
- **Parallel:** false
- **Work:** fields, the plate with its value, unit, and model, secondary results, empty, error, and warning states, live updates,
  the live region, and phone and desktop layouts. The plate gets smaller while the keyboard is open, and the reading's size is
  capped with the text scale ([T3](#t3-results)).
- **Verification:** component tests with delayed and reordered answers, and with a failed command; E2E typing on both
  reference calculators; the ergonomics helper
- [x] done (PR: #74)

### T11: The scale on the plate
- **ACs:** SPEC-0002/AC-35 to AC-42
- **Depends on:** T10
- **Parallel:** true
- **Work:** the track, liquid, graduations, numbers, marker, arrowhead, and untested pattern. Fewer numbers when space is short,
  always keeping both ends.
- **Verification:** component tests from fixtures; E2E for overlap, equal height with and without a value, focus, and the
  accessibility tree; a run under the app's security policy. AC-36's model change and AC-37's unit switch are tested here
  by command arguments, and end to end in T12 and T13
- [x] done (PR: #75)

### T12: Formula detail and models
- **ACs:** SPEC-0002/AC-10, AC-11, AC-16 to AC-18, AC-33, AC-36; SPEC-0001/AC-17
- **Depends on:** T7, T10
- **Parallel:** true
- **Work:** the detail sheet, the model choice, "use this model by default", and "Reset to recommended model".
- **Verification:** component tests for one and two models and for a conversion; E2E for switching, reloading, and closing with back
- [x] done (PR: #76)

### T13: Units
- **ACs:** SPEC-0002/AC-4, AC-37; SPEC-0001/AC-21 to AC-24, AC-28, AC-31
- **Depends on:** T10
- **Parallel:** true
- **Work:** the Units screen, the per-field unit sheet on inputs and results, and "use this unit by default". Every open
  calculator redisplays after a preference change.
- **Verification:** component tests; E2E for the switch there and back, overrides, the way back to the same inputs, and a German
  locale, with the network blocked; the ergonomics helper
- [x] done (PR: #77)

### T14: Restore and Clear
- **ACs:** SPEC-0002/AC-12, AC-13, AC-31, AC-32
- **Depends on:** T7, T13
- **Parallel:** false
- **Work:** load and save inputs, keep one-off switches in memory, and Clear with Undo for at least 10 seconds or until the next edit.
- **Verification:** component tests with fake timers; E2E that reloads without warning, right after a keystroke; E2E with corrupt
  stored state; a restart of the real app on Windows and the Android emulator
- [x] done (PR: #78)

### T15: About and third-party licenses
- **ACs:** SPEC-0002/AC-5
- **Depends on:** T9
- **Parallel:** true
- **Work:** the About screen, and a repo tool that collects the names, versions, and license texts of the crates, npm packages, and
  fonts that ship. It runs as part of the UI build, so dependency updates don't leave a committed list stale.
- **Verification:** tool tests, including a failure when a shipped package has no license text; component test; E2E; the
  ergonomics helper
- [x] done (PR: #79)

### Phase 4: finish

### T16: Whole-app checks
- **ACs:** SPEC-0002/AC-19 to AC-24, AC-28 to AC-30; SPEC-0001/AC-28
- **Depends on:** T11 to T15
- **Parallel:** false
- **Work:** the complete screen matrix, with sheets open and with warnings and errors showing; 200 % text; landscape; a keyboard-only
  run; every screen with the network blocked. A lint for AC-30 that rejects rounding and number parsing (`toFixed`, `Math`,
  `parseFloat`, `Number()`) and arithmetic in the calculator and units features.
- **Verification:** `just e2e` on both engines; lint tests with good and bad code
- [x] done (PR: #80)

### T17: Native smoke test, and close
- **ACs:** SPEC-0002/AC-3 (Android back), AC-31 (ended by the system), AC-34
- **Depends on:** T14, T16
- **Parallel:** false
- **Work:** an Appium test in the `mobile` workflow on both platforms, on Reference A, plus Android back and a restore after the
  app is killed. [T3's notes](#for-the-native-test) say what to expect of Appium. Then fill in the retro, set both specs to `implemented`, and close the plan.
- **Verification:** a green `mobile` run on the branch, and a red one with a deliberate layout fault
- [x] done (PR: #81)

## Test strategy
E2E runs on Chromium and WebKit against the browser build with mocks. Expected values come from generated fixtures, so none are
written by hand in TypeScript.

**SPEC-0002**

| AC | Verification |
|---|---|
| AC-1 to AC-3 | Component and E2E (T9); Android back natively (T17) |
| AC-4 | E2E (T13) |
| AC-5 | Component and E2E (T15) |
| AC-6 to AC-9 | Rust (T5), component and E2E (T10) |
| AC-10, AC-11 | Rust (T6), component and E2E (T12) |
| AC-12, AC-13 | Component and E2E (T14) |
| AC-14, AC-15 | Component (T8), E2E (T10) |
| AC-16 to AC-18 | Rust (T5), component and E2E (T12) |
| AC-19 to AC-23 | Ergonomics helper on each screen (from T9), full matrix (T16) |
| AC-24 | Keyboard-only E2E (T16) |
| AC-25 | Component and E2E: the live region's text, and focus (T10). A manual screen-reader pass is noted in T16's PR |
| AC-26 | Component: input attributes (T8) |
| AC-27 | E2E with an emulated appearance change (T2) |
| AC-28, AC-29 | E2E (T16) |
| AC-30 | Lint (T16) |
| AC-31, AC-32 | Rust (T7), E2E (T14); AC-31 natively (T17) |
| AC-33 | Rust (T7), E2E (T12) |
| AC-34 | Appium in `mobile` (T17) |
| AC-35 to AC-42 | Rust (T4, T5), component and E2E (T11); AC-36 and AC-37 end to end (T12, T13) |

**SPEC-0001, the UI half**

| AC | Verification |
|---|---|
| AC-14, AC-15 | Component (T8), E2E (T10) |
| AC-17 | Component and E2E: the conversion's formula detail (T12) |
| AC-19 | E2E: the same gravity on both reference calculators (T10) |
| AC-21 to AC-24, AC-31 | Component and E2E (T13) |
| AC-28 | E2E with the network blocked (T13, T16) |

## Risks & mitigations
- **The shell becomes the next infrastructure rabbit hole.** Seventeen PRs is a lot. Mitigation: SPEC-0003's plan can start after
  T11, and the reference calculators stay at two.
- **The evaluation model doesn't fit a real calculator.** Two invented calculators prove little. Mitigation: T5 checks the
  definition types on paper against SPEC-0004's refractometer and SPEC-0005's bottle estimator, whose results may not be
  one quantity each, and notes the gaps in this plan.
- **System text size doesn't reach the WebView on iOS.** Mitigation: T3 finds out before any screen is built.
- **The plate and the keyboard don't fit on a small phone.** R-26's "stay visible" is a SHOULD. Mitigation: T3 measures it, and
  the plate can shrink while a field has focus.
- **Generated fixtures grow large.** Mitigation: compact JSON, only the typing sequences that tests use, and the size
  reported in T6's PR.
- **Appium is slow or flaky.** `mobile` isn't a required check. Mitigation: time-box it to one session. The fallback is to extend
  `mobile-smoke.ts`, which can't check the iOS keyboard, so the owner would have to accept that gap in AC-34.
- **Task size.** T5, T6, T8, T9, and T10 are the most likely to pass 400 changed lines. Each splits at a natural seam, recorded in
  the changelog: T5 into engine and reference calculators, T6 into commands and generator, T8 into controls and texts, T9
  into navigation and ergonomics checks, and T10 into fields and results.

## Rollback
Each task is one PR and reverts cleanly, later ones first. Nothing leaves the device. `calculators.json` is a new, versioned file,
so reverting T7 leaves at most an unread file behind and doesn't touch the unit preferences. The iOS deployment target can be
lowered again, because no release has shipped.

## Open questions
The owner answered 1 to 6 on 2026-12-24, when they approved the plan, and 7 and 8 (from T3 and T15) on 2027-01-02. Each takes the
recommended option.

1. [x] **The specs disagree about one-off unit switches.** SPEC-0001 AC-31 says a switched field is back in the preferred unit
   "when the calculator is reopened or the app restarts". SPEC-0002 R-15 and AC-13 keep the switch until the app restarts.
   **Recommended:** follow SPEC-0002, the later decision, and drop "the calculator is reopened or" from SPEC-0001 AC-31.
   This must be settled before T13.
   **Answer (owner, 2026-12-24):** follow SPEC-0002. SPEC-0001 AC-31 is corrected.
2. [x] **Unreadable text after a restart.** SPEC-0002 R-15 says no input on screen is lost, but R-33 stores quantities, and "1.0.5"
   isn't one. **Recommended:** keep it while the app runs, and restore the field empty after a restart. The alternative
   stores raw text too, which widens R-33.
   **Answer (owner, 2026-12-24):** keep it while the app runs, and restore the field empty after a restart.
3. [x] **How the browser build handles live typing.** **Recommended:** generated fixtures. They keep today's rule and add no build
   target, but free typing in `just dev` mostly has no answer. **Alternative:** the core as WebAssembly, which makes the browser build
   behave like the app. It needs an ADR, a new crate for the evaluation code, and a change to the fixtures rule in
   `CLAUDE.md`. It is worth revisiting when real calculators arrive.
   **Answer (owner, 2026-12-24):** generated fixtures.
4. [x] **Switching the unit of a field without a valid value.** Someone types "12" in an SG field, gets an error, and switches to
   °P. SPEC-0001 R-18 says a switch converts, but there is no valid value to convert. **Recommended:** keep the text and read it
   in the new unit, which is what they meant.
   **Answer (owner, 2026-12-24):** keep the text and read it in the new unit.
5. [x] **WebViews below the baseline** (ADR-0010, item 7). **Recommended:** show a plain page that asks for a system or WebView update,
   instead of a broken screen, and set the macOS minimum to 13.3, the release that brought Safari 16.4. The alternative is
   to raise the minimum versions only, which can't cover Android or Linux.
   **Answer (owner, 2026-12-24):** show the update page, and set the macOS minimum to 13.3.
6. [x] **Appium for AC-34,** as [PLAN-0002 recommended](0002-hello-calculator-spike.md#automating-spec-0002-ac-34).
   **Recommended:** yes, as a dev dependency used only by the `mobile` workflow.
   **Answer (owner, 2026-12-24):** yes.
7. [x] **The iOS edge swipe** (SPEC-0002 R-3, which names it as an extra to the home control). T3 turned WKWebView's setting on,
   but a simulated swipe never went back ([results](#edge-swipe)). We don't know whether the app or the simulated gesture is at
   fault. Keeping it takes `unsafe` code in the app crate, a direct dependency on `objc2`, and a check by hand.
   **Recommended:** move the swipe to SPEC-0002's **Later** and the backlog. The home control still goes back in one tap.
   **Alternative:** try it by hand on the Mac first, and keep it if it works. This must be settled before T17.
   **Answer (owner, 2027-01-02):** move it to Later. SPEC-0002 R-3 no longer asks for it.
8. [x] **Android's own libraries on the About screen.** The APK also contains AndroidX, Material Components, and the Kotlin libraries
   that Gradle adds. SPEC-0002 R-5 covers them, but T15 lists only crates, npm packages, and fonts, and only Gradle knows the full
   set. **Recommended:** before the first APK goes to anyone else, add a step to the Android build that lists them, as part of the
   release work. **Alternative:** name the five direct dependencies by hand in `third-party.json` now, which leaves out what
   they bring along. This must be settled before SPEC-0002 becomes `implemented` in T17.
   **Answer (owner, 2027-01-02):** with the release work, before the first APK goes to anyone else. It is in the
   [backlog](../../roadmap/backlog.md#from-plan-0004).

## T3 results
Measured on 2026-12-24 with a throwaway build. **Android:** the Pixel 9 emulator, Android 15, WebView 159, also set to
360 × 640. **iOS:** simulators of the iPhone 17 (iOS 26.5) and the iPhone SE (3rd generation) on a CI runner. No physical
device was used.

### Back on Android
- **Back follows `history.pushState` entries,** by button and by gesture. With a sheet open over a calculator, the first back
  closed the sheet, the second went home, and the third left the app.
- **A `<dialog>` with no history entry of its own doesn't stop back.** Back left the calculator instead, and on home it left the
  app. So every sheet needs an entry, as ADR-0011 decides.
- **Entries added without a real tap are skipped.** After two entries added by script, one back left the app. The app adds
  entries only when something is tapped, but a test that clicks through JavaScript would fail here.

### Text size

| | Android | iOS |
|---|---|---|
| Follows the system's setting | Yes, with no work | Only with `font: -apple-system-body` on the root element |
| What grows | Every font size, `px` too. **Lengths in `rem` don't:** at 200 %, `10rem` is still 160 px wide | Everything in `rem`, lengths too |
| Default root size | 16 px | 17 px with that font, so the whole design is 6 % larger |
| A change while the app runs | The page reloads at `/` | Applies at once |
| The largest setting up to 200 % | `font_scale 2.0`, exactly 200 % | `accessibility-large`, 33 px or 194 %. The largest of all is 53 px, 312 % |

- **Use `min-height`, not `height`,** for anything that holds text. Android would clip the text otherwise.
- **CSS alone can't cap the reading's size on Android.** The scale is applied after `min()` and `clamp()`, so
  `min(6rem, 26vw)` still doubled, to 187 px. Script can read the scale as the root's computed font size divided by its default,
  and put it in a custom property to divide by.
- **Limit `-apple-system-body` to iOS.** macOS supports it too, at a different size. `@supports (-webkit-touch-callout: none)`
  should tell them apart, but T3 didn't test that.
- **The Android reload** goes to home. Stored inputs (R-15) cover what was typed.

### The plate and the keyboard
The keyboard shrinks only the *visual* viewport on both platforms, so `position: sticky` doesn't notice it. With the keyboard open, 385 px of 640 are left on Android, 344 px on the iPhone SE, and 436 px on the iPhone 17.

| Layout | Android, 360 × 640 | iOS |
|---|---|---|
| Plate not sticky | 124 px of 254 visible at the first field, 0 at the fourth | Scrolls away |
| Plate `position: sticky` | The same | The same |
| **Screen area sized to `visualViewport`**, scrolling inside, plate sticky in it | All 254 px, with the focused field below it | All 254 px, with the focused field below it, also on the SE |

| Android, sticky | Android, visual viewport | iPhone SE, visual viewport |
|---|---|---|
| ![The plate has scrolled out of sight above the fourth field](../images/0004-t3-android-sticky.png) | ![The plate and the fourth field are both visible above the keyboard](../images/0004-t3-android-viewport.png) | ![The plate and the fourth field are both visible above the keyboard](../images/0004-t3-ios-se-viewport.png) |

- **The plate still has to shrink while the keyboard is open.** Android draws the app under the status bar, so
  `env(safe-area-inset-top)` (52 px here) comes off the 385 px. That leaves 333 px, and the plate with one labelled field needs
  about 350. At 112 px high it fit easily.
- **iOS keeps the page out of the safe areas itself,** but leaves white bars above and below it. `viewport-fit=cover` with safe-area
  padding, or a native background color, should remove them. Not tested.
- **Keys:** Android's decimal keyboard has a minus sign, a comma, and a period. iOS's has only the locale's separator, as T8 assumes.

### Edge swipe
- **It can be turned on.** `setAllowsBackForwardNavigationGestures`, called through Tauri's `with_webview`, reads back as on. It
  needs `unsafe` code and the `objc2` crate.
- **It isn't shown to work.** Three kinds of simulated swipe, on and off, never went back, while `history.back()` did. There was no
  control test to show that a simulated swipe can trigger the gesture at all. See [open question 7](#open-questions).

### The update page
`public/baseline.js` shows it when the webview lacks a feature from either side of the baseline. It appeared on Android 11 with
WebView 83, in the real app. An Android 7 emulator (the oldest version we support) hung in CI, so that version isn't tested.

![The update page on Android 11](../images/0004-t3-update-page-webview-83.png)

### For the native test
- Appium's XCUITest driver starts on the CI runner, but **a session took 8 to 10 minutes to start**, longer than Node's `fetch`
  waits (5 minutes).
- **Appium never found the web view on iOS.** `/contexts` listed only the native one. T17 has to solve this, or read the page some
  other way. T3 had the app run scripts from files and write back the answers.
- Tap through the native tree, so that history entries count on Android.

## Changelog
- 2026-12-24: drafted
- 2026-12-24: approved by the owner, with the recommended answer to each open question
- 2026-12-24: T1: [ADR-0011](../../adr/0011-ui-architecture.md) confirms the assumed answers. What changed here:
  - Android back is handled by Tauri's `AppPlugin`, not by wry, whose handler Tauri turns off. The outcome is the same.
  - T3 also checks the iOS edge swipe, which is off by default and has no Tauri setting.
  - T8 and T9 split the sheet's work, and T9 gains a lint for `history`, `location`, and browser storage.
  - State that outlives a screen lives in the new shared module `src/session/`.
- 2026-12-24: T2: the tokens, fonts, token check, and browser baseline are in, with the usage rules in
  [docs/design/](../../design/README.md). Notes for later tasks:
  - Type styles are separate size, weight, and line-height tokens, not `font` shorthands, because the shorthand resets tabular
    figures.
  - The motion tokens become 0 ms under `prefers-reduced-motion`, so components need no rule of their own.
  - The beer (SRM) colors of the design system aren't tokens yet. They need a cited source, and no M1 task uses them.
  - The token check reads stylesheets only. Colors in SVG or TypeScript are left to review (T8's icons, T9's mark).
  - T3 also sets the macOS minimum to 13.3, from [open question 5](#open-questions), together with the update page.
- 2026-12-24: T3: the five questions are answered in the [T3 results](#t3-results), except whether the iOS edge swipe works
  ([open question 7](#open-questions)). The update page is in, and the macOS minimum is 13.3. T8, T9, T10, and T17 gained work
  from the results. ADR-0010 Decision 3 expects `rem` spacing to follow the text size, which Android doesn't do. The decision
  stands, and the design rules now say how to allow for it.
- 2026-12-24: T4: `ScaleSpec`, `Scale`, and the number helpers are in. Notes for T5:
  - The model's validated range on the result's own quantity is passed to `ScaleSpec::scale` in any unit of the kind, and the
    core converts it. The caller decides whether a range is on the result's quantity, because only the definition knows.
  - A wrong definition, such as ends that aren't whole steps apart, or numbers that need more decimals, is
    `calc.invalid_scale`. It is found when the scale is built, so T5 needs a test that builds every scale in the registry.
  - A value within a millionth of the track from an end counts as at that end, so 212 °F isn't drawn beyond 100 °C.
- 2026-12-24: T5: the `calculator/` module and the two reference calculators are in. It is one PR, although it passes 400 lines:
  the engine's tests run on the reference calculators, so the engine alone would have arrived untested. What to know:
  - **A result has a fourth state, failed,** for valid inputs that have no result, such as one too large to represent. Failing
    the whole command instead would hide the results that do work (AC-8). T8 needs a text for it, and T10 has to show it.
  - An input that the request leaves out starts at its default. One sent as empty text stays empty, so Clear (T14) sends nothing.
  - A result can have a fixed unit, such as "Gravity in °P". It offers no unit switch.
  - An empty input is named before an invalid one. The invalid field shows its own error.
  - A unit conversion has a model id but no display name. T6 or T12 has to give it one (R-18).
  - A range warning doesn't say which input it is about, and states its range in the model's unit, not the field's. R-12 and
    R-16 ask for both. T6 has to add them where it maps warnings.
- 2026-12-24: T5: the definition types, checked on paper against later calculators. The first plan that needs one of these adds it:
  - **SPEC-0003's converters fit,** with a fixed unit for each result.
  - **SPEC-0004's refractometer doesn't fit yet.** Its wort correction factor is a plain number, which no quantity kind covers. A
    refractometer reading must stay in °Bx, but an input can't limit its units. Final gravity and ABV share one model choice, but
    each result here has its own.
  - **SPEC-0005's bottle estimator doesn't fit yet.** A number of bottles is a count, which no quantity kind covers either. One
    result per bottle size fits as secondary results if the sizes are fixed, but a list that the brewer extends doesn't.
  - Optional inputs, and rules across inputs such as "final gravity is below original gravity", aren't there either (R-32 item 2).
- 2026-12-25: T6 is two PRs, split as the risks section allows, with the generator first so that the new commands' fixtures are
  generated from the start. T6a: `just fixtures` and the stale check are in, the units and preferences fixtures are generated
  with the same data as before, and the mock loads as its own chunk. What to know:
  - Requests are listed in `src-tauri/examples/export_fixtures/`. The `mock_fixtures` tests share that code.
  - Prefixes of typed values, and T5's notes about range warnings and conversion names, are T6b's.
  - Choosing the command client is asynchronous now. Tests import the mock from `commands/mock`; app code never may.
- 2026-12-25: T6b: `list_calculators` and `evaluate_calculator` are in. What to know:
  - **A range warning says what it is about** in its `input` or `output` parameter, and states its range in the unit shown there
    (R-12, R-16). The formula detail's ranges are in that unit too. The engine does this, not the mapping to DTOs, because it
    knows the fields. The labels to show for those ids are in the calculator list.
  - **Unit conversions have a display name** (R-18), beside their citation in `bt-calc`. A formula's detail and a conversion's
    have one shape, so T12 needs one component. An exact conversion has none.
  - A field's answer says whether it takes negative numbers, for T8's keyboard. It depends on the unit: a gravity can be negative in
    °P, but not in SG.
  - The first model in a result's list is the recommended one. T12 compares the brewer's default with it.
  - Evaluating before the preferences are loaded is an error, so T9 has to load them first. An unknown calculator has a code of
    its own, `calculators.unknown_calculator`.
  - Default models are empty until T7 stores them.
  - The evaluation fixtures take 93 KB for 39 requests. The mock compares the whole form, the locale, and the preferences in
    effect. Later tasks add the requests their tests need to `export_fixtures/fixtures/calculators.rs`.
- 2026-12-25: T7: the calculators' inputs and default models are stored in `calculators.json`. What to know:
  - **The commands** are `load_calculators`, `save_calculator_inputs`, `set_default_model`, and `reset_default_model`. T9 has to call
    `load_calculators` at startup, along with `load_preferences`: evaluating before both have run is an error.
  - **What to save for a field** (T14) is the `quantity` in its last answer, or `null` if it has none, which restores it empty. An
    input the brewer hasn't touched is left out and starts at its default, so Clear saves no inputs.
  - Loading returns only the inputs. The default models stay in Rust, and every answer already says which one is the brewer's
    (T12). After changing one, evaluate again.
  - A bad entry drops everything stored for its calculator, default models too. A model that is no longer offered doesn't make an
    entry bad.
  - The commands that use the file run off the main thread, and evaluating doesn't wait for them.
  - `serde_json` now has its `float_roundtrip` feature. Without it, a number could change in its last digit at each restart.
  - The mock keeps the state in `localStorage` and returns it unchecked. Evaluation fixtures record the default models in effect.
- 2026-12-25: T8 is two PRs, split as the risks section allows, with the texts first because the controls show them. T8a:
  `src/messages/` has a text for every error, warning, and conversion note. What to know:
  - **`fixtures/codes.json` lists every code that can reach the UI,** with parameters from the real mapping. `just fixtures`
    generates it. `bt-units` and `bt-calc` list their own codes, and generating fails if one of them is missing.
  - An error has a different text at a field, at a result that failed (T5), and for a whole command. There is a function for
    each place. A field's error names the field, as SPEC-0001 R-10 asks.
  - An unknown warning shows "This value can't be used", as SPEC-0002 R-16 says, although a value with a warning is still
    used. The test for missing texts keeps this from happening. An unknown note isn't shown, because R-16 doesn't cover notes.
  - The texts for empty results, such as "Enter final Brix", have no code. T10 adds them with the screen.
- 2026-12-25: T8b: `src/components/` has the buttons, number field, radio rows, sheet, message, and icons. What to know:
  - **Fields that take negative numbers ask for the full keyboard** (`inputmode="text"`). iOS's decimal and numeric keyboards have
    no minus sign. So a temperature field opens letters first, on Android too, where the decimal keyboard did have one in T3.
  - **Our buttons take focus when pressed,** because WebKit doesn't do it. That is how the sheet knows what opened it, so open
    sheets only from our buttons.
  - The sheet can ask to close twice, if Escape is pressed twice before its owner closes it. T9's "go back" has to count that once.
  - Choosing a radio row mustn't close its sheet (T12, T13), because the arrow keys choose as they move.
  - **A gallery page** (`src/test/gallery/`) shows the components for `e2e/components.spec.ts`. Playwright builds and serves it
    apart from the app, whose build doesn't contain it.
  - There is no "more" icon and no button for the plate yet. The first task that needs one adds it (T10 for the plate).
- 2026-12-25: T9 is two PRs, because navigation and the ergonomics checks are separate jobs. T9a: `src/navigation/`, the home screen,
  a calculator route, startup, and the lint are in, and the spike screen is gone. What to know:
  - **Every screen starts with `ScreenHeader`,** which sets the window's title, takes focus, and has the button that goes back.
  - **`useSheet(name)` connects a `Sheet` to history.** Closing a sheet that is already closed does nothing, so a second Escape can't
    leave the screen.
  - A new screen is added to `Screen` in `navigation/screen.ts`. Units (T13) and About (T15) aren't there yet, so home has no
    buttons for them, and their paths show home.
  - **Home shows the app's version** until T15 moves it to About. The Android smoke test looks for that line, so T15 has to change
    `mobile-smoke.ts` too.
  - Startup calls `load_calculators` but drops the saved inputs it returns. T14 uses them.
  - The calculator screen shows only the name and description. T10 adds the rest.
  - The spike's E2E test of numbers on a German device went with it. T13 tests that again.
- 2026-12-25: T9b: the ergonomics checks, and T3's text-size and viewport work, are in. What to know:
  - **`expectErgonomic(page, state)` checks whatever the page shows** (`e2e/ergonomics.ts`). New screens and states go in
    `e2e/screens.spec.ts`. It doesn't know which result is the primary one, so T10 adds that result's size, 7 : 1 contrast, and place
    in the viewport (AC-20 to AC-22). It enlarges text the way iOS does and the way Android does, because each breaks different layouts.
  - One axe rule is off: `label-content-name-mismatch`, which is experimental and wants a home row's description in its name.
  - **The `body` scrolls, not the page** (`base.css`). `src/display.ts` fits it above the keyboard, so T10's plate can be sticky in
    it. While the keyboard is open, the root element has `--viewport-height`.
  - **`--text-scale` is how much the webview enlarges every font size,** measured on an element of 100 px. T3 suggested the root's size
    divided by its default, but on iOS that also counts the growth of `rem`, so dividing by it would make a `vw` cap too small.
  - Checked on the Android 15 emulator, also at 360 × 640: at 200 % text the scale is 2 and `min(6rem, 26vw / var(--text-scale))` stays at
    93.6 px, and the area ends at the keyboard with the focused field in view. The app has no field yet, so the test added some.
- 2026-12-26: T10: the calculator screen is in, as one PR, although it passes 400 lines: about half of it is tests, and fields without
  results would have had little to show. What to know:
  - **`useLatestAnswer` in `src/commands/`** is ADR-0011's one hook for requests that follow typing. An answer can be loading, answered,
    late, or failed, and only an answered one is shown as current. The 300 ms count from the first request without an answer, so
    steady typing can't keep an old result on the screen.
  - **`useCalculatorForm` in `src/session/` keeps each form while the app runs,** so inputs already survive a visit to home. T13 puts unit
    switches in it, and evaluates again after a preference change. T14 saves and restores it.
  - **`shown.ts` turns an answer into what each result shows,** for the plate, the secondary results, and the live region.
  - **The `body` is a size container,** and layouts use `@container`. The plate's number is half as large below 30 rem of height, and the
    inputs are beside the results from 40 rem of width, so also on a phone in landscape.
  - The warnings under the plate scroll with the inputs, because two of them and the plate would fill what a keyboard leaves of a
    small phone. The plate shows a warning icon meanwhile.
  - The live region waits until the results have been still for 500 ms, so that a screen reader doesn't read one for each digit.
  - Units are plain text, and there is no "How is this calculated?" yet. T13 and T12 add those controls. The button for the plate
    that T8b left to T10 is T12's too, because T10 has nothing to press there.
  - The keyboard's effect was tested by setting `display.ts`'s properties in the browser, not on a phone. T17 checks the real one.
- 2026-12-26: T11: the scale is on the plate, as the approved mockups draw it. The arrowhead for a value beyond an end is new. What to know:
  - **`shown.ts` takes the marker away** while an answer is late or has failed, because it would be an earlier result. The rest of
    the scale stays.
  - **The plate leaves out numbers by measuring them** (`leastInterval.ts`), at an even interval that keeps both ends. A scale whose number of
    steps is prime has no such interval, so it goes straight to its two ends. SPEC-0003 to SPEC-0006 should prefer 4, 6, or 8 steps.
  - **With the keyboard open the plate is about 142 px high,** not the 112 px that T3 tried. In the browser, a field and its label still fit
    below it in the 333 px that are left. T17 checks that on a phone.
  - **`display.ts` scrolls a field into view when it gets focus.** WebKit ignores `scroll-margin` then, and the higher plate covered the
    label when focus moved back to an earlier field.
  - The security policy allows the positions. An E2E test serves the page with the policy from `tauri.conf.json`, in Chromium and WebKit.
    It wasn't run in the native app.
  - The mock now has answers for a brewer whose default is the gentle model. `useGentleModel` in `e2e/models.ts` opens the app that
    way, which T12 can use.
  - The ergonomics checks wait two frames after each change of size, so that the numbers have been measured again.
- 2026-12-27: T12: every result has a "How is this calculated?" button, which opens its formula detail with the choice of a model. What to know:
  - **`useEvaluation` in the calculator feature** holds the form and its answer. `change` replaces the form and evaluates it. `evaluate` asks
    again for the form as it is by then, for after a command. T13's unit switches and T14's Clear can use both.
  - **"Reset to recommended model" also ends a one-off switch,** so the result uses the recommended model at once. "Use this model by default"
    isn't offered for the recommended model, because Reset does that.
  - **The detail repeats the result and its warnings.** On a phone the sheet covers the plate, and the screen's live region is silent behind
    a modal sheet, so the detail has its own.
  - **An exact conversion** has no model or source, so its detail only says that it is exact. No calculator has one yet.
  - **With the keyboard open, the plate's button is an icon** beside the number, so that the plate stays below 150 px.
  - **A sheet's body takes focus,** so that the keyboard can scroll one that holds only text. The ergonomics checks don't count it as a
    control, and they scroll it to its top first.
  - A reload keeps the sheet open, because it is in the history entry.
  - `testing.tsx` in the calculator feature opens a calculator in component tests, and T13 and T14 can use it. The evaluation fixtures
    take 149 KB now.
- 2026-12-29: T13: the Units screen, and a unit switch on every field and result that has more than one unit. What to know:
  - **`usePreferences` in `src/session/`** holds the preferences, and its `change` runs a command that changes them. It first asks the core
    what each open form holds, because a typed text is read in the preferred unit, which is about to change. Every calculator
    screen evaluates again when the preferences change.
  - **Only quantities whose preferred unit changes are touched.** What was typed is then held, so "1.050" SG shows as "12.4" °P. One-off
    switches of those quantities end, so that every such field shows the new unit (SPEC-0001 AC-31).
  - **A text without a valid value is read in the new unit** after a change of the preferences too, as open question 4 decides for a switch.
  - **`withFieldUnit` ignores a switch while the core's last answer is about an earlier text.** Otherwise the number would be read in the wrong
    unit. A brewer can't be that quick, because the switch is in a sheet.
  - **A result keeps its unit button without a value,** because the numbers on its scale are in that unit.
  - **Choosing a unit on the Units screen always counts as the brewer's own choice,** also if it is the system's default. "Use the US default"
    in the same sheet ends that.
  - `Choice` in `src/components/` is the radio rows with a status, an error, and actions. The model choice uses it too.
  - For T14: a restored input can be held with an error. A unit switch then reads its text in the new unit.
  - For T15: home's header has only Units so far.
  - The evaluation fixtures take 187 KB now.
- 2026-12-31: T14: inputs are saved as they are typed and restored after a restart, and every calculator has Clear with Undo. What to know:
  - **`src/session/saved.ts`** decides what to save and when. Each answer to the form as it is now is saved, unless the same inputs are
    saved already. If the brewer leaves the screen before the answer comes, it is still saved.
  - **Clear also ends one-off switches of units and models,** because an untouched form is how a calculator starts. Undo brings them back.
    R-15 says that switches last until a restart, but it also calls Clear the way to start afresh.
  - **Undo has no timer.** It stays until the next edit, also after a visit to another screen, which R-14 allows ("at least 10 seconds").
    A brewer who needs longer isn't cut off. It doesn't survive a restart.
  - **A change of the preferences redisplays what was cleared too.** Otherwise Undo would read an old "1.050" in the new unit.
  - **If saving fails, the calculator says so** and keeps working. The next answer tries again.
  - Checked in the real app, a debug build: on Windows and on the Android 15 emulator, both inputs came back after the app was killed
    right after the last key, and on Android also after the system's own way of ending a background app (`am kill`).
  - A test that reloads a calculator now finds its inputs there, held instead of typed. The mock needs a fixture for that form.
  - The evaluation fixtures take 215 KB now.
- 2026-12-31: T15: the About screen is in, with the licenses of 292 crates, 4 npm packages, the fonts, and Rust's standard library. What to know:
  - **`tools/repo-tools/src/third-party.ts` makes the list during the UI build,** through a plugin in `vite.config.ts`. Every UI build now
    needs `cargo`, also in CI's E2E job, but compiles no Rust for it. `just deps` checks the list too, so a gap shows up in `just check`.
  - **32 crates are published without a license text.** `third-party.json` has those texts, mostly from the crates' repositories. An update that
    adds such a crate fails the build until its text is added there. So does an entry that is no longer needed.
  - **It is one list for all systems.** It leaves out procedural macros and build tools, which aren't in the app. Android's
    own libraries are missing ([open question 8](#open-questions)).
  - **The list is in About's own chunk,** 614 KB or 81 KB compressed, and isn't loaded before About is opened.
  - **The version moved from home to About.** The Android smoke test now waits for home's About button and fails if the app says that
    something couldn't be loaded.
  - **The header of a screen wraps.** With text at 200 %, two buttons left no room for the title on home.
- 2027-01-01: T16: the whole-app checks are in. They found two faults, which are fixed. What to know:
  - **With large text, the plate could cover everything else.** With iOS's text at 200 %, as the browser tests imitate it, it was as high as a phone in landscape, and in one
    state also as high as one in portrait. It stuck to the top, so no field could be reached. Now it sticks only while it takes at most half of
    the screen area, and otherwise scrolls away. SPEC-0002 R-26 says that it SHOULD stay visible, so that is allowed.
  - **WebKit drops `:focus-visible` from a radio that an arrow key moves to,** so the choice lost its focus ring. `RadioRows` now
    notes that the keyboard is in use.
  - **`expectErgonomic` also checks that every control can be reached** by scrolling, and isn't under something else. It checks 200 % text in
    landscape too.
  - **`boundary/no-arithmetic`** (`tools/repo-tools/src/ui-arithmetic.ts`) covers the whole UI, not only the calculator and units
    features. It can't tell a quantity from a pixel, so the seven files that measure or count disable it with a reason.
  - `e2e/keyboard.spec.ts` is the keyboard-only run, and `e2e/offline.spec.ts` visits every screen with the network blocked. A new
    screen belongs in the second one too.
  - **The manual screen-reader pass for AC-25 is still to do.** It needs a person with a screen reader.
  - The evaluation fixtures take 241 KB now.
- 2027-01-02: T17: the native smoke test is in (`tools/native-smoke`), and runs in `mobile` after the launch smoke. It found three faults, which
  are fixed. What to know:
  - **On a mid-size phone the plate scrolled away while typing.** A Pixel 9's keyboard leaves 576 px. That was too high for the small plate, and
    the full one took more than half of it, so T16's rule kept it from sticking. The plate is now small below 39 rem, not 30.
  - **On WebViews older than 139, the keyboard covered the field and the status bar covered the header.** They are within our baseline (Chrome 111),
    but don't tell the page about either. `MainActivity.kt` now keeps the webview clear of both there. T3 and the checks since then ran on
    WebView 159, so nobody saw it. CI's Android 15 image has an older one, so CI tests the one way and a current emulator the other.
  - **`just deps` checked only the licenses of the root package.** It now checks the whole workspace. Nothing that ships had a wrong one.
  - **The test finds a control in the page and taps its place on the screen,** because Android's native tree has no names for home's rows. It
    runs the same layout checks as the browser tests (`e2e/layoutProblems.ts`).
  - **Appium on iOS:** `additionalWebviewBundleIds` makes it find the webview, and a WebDriverAgent that is already built brings the start of a
    session down to 2 or 3 minutes, from 8 to 10.
  - **`sharp` is left out of the install** (`pnpm-workspace.yaml`), because its binaries contain LGPL code. Appium's drivers use it only to compare pictures.
  - **Reopening the app within moments of leaving it with back can end it again** on a slow device: the old activity is still ending, and takes
    the process with it. This appears to come from Tauri, not from our code. The test waits for the process to end.

## Retro (on completion)
**What differed from the plan:**
- **Some tasks were larger than planned.** T6, T8, and T9 were split at the seams that § Risks names. T5, T10, and T17 stayed whole but
  passed 400 lines.
- **The checks on real screens found the most.** T16 and T17 came last and found five faults in finished screens, most of them about how little room
  a phone leaves. The next plan should run the native test with its first screen, not its last.
- **The browser can't stand in for the keyboard.** Setting `display.ts`'s properties by hand tested one height, and the fault was at another.
- **The iOS edge swipe** isn't there ([open question 7](#open-questions)).

**What SPEC-0003's plan inherits:**
- **How to add a calculator:** a definition and a pure function in its own feature, registered in `lib.rs`. T5's changelog lists what the
  definitions can't express yet, for SPEC-0004 and SPEC-0005.
- **Scales with 4, 6, or 8 steps** lose numbers evenly when space is short. A prime number of steps doesn't (T11).
- **New screens and states** go in `e2e/screens.spec.ts` and `e2e/offline.spec.ts`, and their requests in `export_fixtures/`.
- **The native test uses Reference A,** which release builds don't have. `mobile` builds debug apps, so that can stay.

**Follow-ups:**
- **A pass with a screen reader** (AC-25). The automated checks pass, but nobody has listened to it yet.
- **List Android's own libraries on the About screen** before the first APK goes to anyone else ([open question 8](#open-questions)).
- **The mobile performance budget ADR,** once the first real calculator gives it something to measure.
