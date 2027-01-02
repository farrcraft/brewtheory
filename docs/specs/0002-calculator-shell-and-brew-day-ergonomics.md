---
id: SPEC-0002
title: Calculator shell and brew-day ergonomics
status: implemented
created: 2026-12-15
updated: 2027-01-02
milestone: M1
depends_on: [SPEC-0001]
adrs: [ADR-0002, ADR-0003, ADR-0004, ADR-0010]
superseded_by: null
---

# SPEC-0002: Calculator shell and brew-day ergonomics

## Summary
This spec defines everything every M1 calculator has in common: how the brewer finds and opens a calculator, how a
calculator takes inputs and shows its result, how invalid inputs, warnings, and the formula and its source appear, how
competing models are handled, and the measurable ergonomics that make the app usable on a phone in a garage. The four
calculator specs (SPEC-0003 to SPEC-0006) then define only their own fields and math, and every calculator looks and
behaves the same way.

## Problem / motivation
- Vision principle 6, **built for brew day**, asks for large touch targets, readability at arm's length, and tolerance
  of wet hands, but gives no numbers. The vision's open question "brew-day ergonomics, measured" assigns those numbers to
  the first M1 UI spec, which is this one. Without them, no screen can be checked against the principle.
- Vision principle 3, **trustworthy math**, requires that results show their formula, source, and validity range, and the
  vision's open question "model choice in the UI" asks whether the user picks between competing models. The M1 milestone
  ([Notes / risks](../roadmap/M1-calculators.md#notes--risks)) assigns that decision to this spec. Refractometer
  correction (SPEC-0004) and yeast pitch rate (SPEC-0006) depend on it.
- The personas pull in two directions: the **newer brewer** needs one clear answer with no wall of options, and the
  **technical tinkerer** wants the formula and the choice of model. The shell must serve both: detail available, but not
  in the way.
- M1 has about seventeen calculators across four specs. If each spec invented its own input pattern, error display, and
  layout, the app would be inconsistent, and every spec would repeat the same decisions. The legacy attempts never built
  a calculator ([inventory lesson 5](../inventory/README.md#cross-cutting-lessons)), so there is no prior pattern to keep.

## Goals
- A brewer reaches any calculator within two taps of launching the app, and gets a result without configuring anything.
- Every calculator follows one input → result pattern: results update as the brewer types, invalid inputs and warnings
  appear next to the field or result they belong to, and a stale result is never shown.
- Every result can show its formula, model, source, and validity range on request, and no screen shows them by default.
- One rule for competing models, which every calculator spec follows.
- Measurable ergonomics criteria (touch targets, contrast, type size, layout at phone and desktop sizes) that every M1
  screen meets and an automated test can check.
- The primary result shows at a glance where it falls on a graduated scale, wherever a scale means something.
- A checklist of what each calculator spec must define, so SPEC-0003 to SPEC-0006 fill in only their own content.

## Later
Each item is also in the [backlog](../roadmap/backlog.md#from-spec-0002).
- **Search, favorites, and "recently used" calculators.** M1 has few enough calculators for one list. Favorites and
  recents would also be more stored data, beyond what [SPEC-0001](0001-units-scales-and-preferences.md) R-22 lists.
- **Opening the last-used calculator on launch.** M1 restores each calculator's inputs (R-15) but always opens to the
  home screen.
- **Copy or share a result.** Useful, but not needed for a brewer to get an answer.
- **Keeping the screen awake** while a calculator is open.
- **A manual light/dark theme switch.** M1 follows the operating system's setting (R-27); a manual switch is a stored
  preference.
- **A brew-day "big number" mode** that shows only the primary result, in very large type, for reading across a room.
- **The edge swipe on iOS** as a second way back, next to the home control. It needs native code, and a simulated swipe never
  worked ([PLAN-0004](../plans/completed/0004-calculator-shell.md#edge-swipe)).
- **Target ranges on a scale**, such as a beer style's range, and **a scale colored like the beer**. They need reference
  data that M1 doesn't have, and they arrive with the recipe designer (Q7).

## Not doing
- **A "Calculate" button.** Results update as inputs change (R-9). A button adds a step, and a result that is out of date
  until the button is pressed is the stale-result problem this spec rules out.
- **Gesture-only actions** (swipe, long-press, pinch, shake). They are unreliable with wet or gloved hands and hidden
  from the newer brewer. Every action has a visible control (R-24).
- **A hidden default model.** Where models compete, the result always names the model used (R-18), per
  [ADR-0003](../adr/0003-rust-core-conventions.md) Decision 4.
- **Showing the formula detail by default.** It would put the tinkerer's detail in the newer brewer's way. It is one tap
  away (R-13).
- **Setting a value by dragging the scale.** The scale only displays a result. Dragging is imprecise with wet hands and
  would be a gesture-only action (R-24).
- **A scale that rescales itself to fit the value.** The marker would then sit in much the same place for every result and
  say nothing (R-38).

## Users & scenarios
- **As an** all-grain hobbyist on brew day, **I want** to open the boil-off calculator from my phone with wet hands and
  read the answer at arm's length, **so that** I can adjust my top-up water without putting the phone down or zooming.
- **As a** newer brewer, **I want** to see a calculator list in plain words and get one answer, **so that** I don't have
  to know which formula or model to use before I start.
- **As a** technical tinkerer, **I want** to see the formula, its source, its validity range, and the model used, and to
  try another model and make it my default, **so that** I can judge the result and compare it with the literature.
- **As a** mead maker, **I want** the gravity and ABV calculators to make sense for a honey must, **so that** I don't feel
  I'm using a beer-only tool. (The calculator specs supply the content; this spec requires plain, non-beer-specific
  wording where the math is shared, R-6.)
- **Scenario: refractometer reading on brew day.** The brewer opens the app (home: the calculator list), taps "Gravity &
  ABV", then "Refractometer". They type their original Brix; the result is empty because the final Brix is still missing,
  and it says what's missing. They type the final Brix, and the corrected final gravity and ABV appear at once, in large
  type, with "Model: <default model>" under them. One value is outside the model's validated range, so a warning sits next
  to the result. The brewer taps "How is this calculated?" and sees the formula, the paper it comes from, its validated
  range, and the alternative models. They switch to another model to compare, and the result updates and names the new
  model. When they come back later, even after restarting the app, their inputs are still there.
- **Scenario: a mistyped value.** The brewer types "1.0.5" in an SG field. The field shows "Enter a number", the result
  that depends on it disappears instead of showing the last good value, and the other fields and results are untouched.

## Requirements

### Finding a calculator
- **R-1** The app MUST open to a **home screen** that lists every M1 calculator, grouped under the four groups in the
  [M1 cut](../vision.md#m1-the-calculator-cut) (Unit conversion; Gravity & ABV; Carbonation; Yeast), in that order. Each
  entry shows the calculator's name and a one-line plain-language description.
- **R-2** Any calculator MUST be reachable from launch in **at most two taps** (or clicks). Scrolling the home list is
  allowed, and doesn't count as a tap.
- **R-3** From any calculator, the brewer MUST be able to return to the home screen in one tap, and the platform's back
  action (Android back, browser-style back on desktop) MUST do the same. iOS has no such action; its edge swipe is [Later](#later).
- **R-4** The **Units** settings screen ([SPEC-0001 UX notes](0001-units-scales-and-preferences.md#ux-notes)) MUST be
  reachable in one tap from the home screen and from every calculator, and returning from it MUST bring the brewer back
  to where they were, with their inputs intact.
- **R-5** An **About** screen MUST show the app version, a one-paragraph statement that the app works offline, keeps only
  the brewer's unit preferences, last inputs, and default models (R-33), and sends nothing off the device, and the licenses
  of the third-party software it includes. It is reachable from the home screen.
- **R-6** Calculator names, descriptions, and field labels MUST use plain language, explain abbreviations on first use or
  in the field's help, and MUST NOT assume beer where the calculation applies to any fermentation (vision, "what the
  personas imply").

### The calculator pattern
- **R-7** Every calculator MUST show its **inputs** and its **results** on one screen. Exactly one result is the
  **primary result** (the number the brewer came for, named in the calculator's spec); any others are secondary.
- **R-8** Each input field MUST show a label, its unit (switchable per [SPEC-0001](0001-units-scales-and-preferences.md)
  R-18), and, where the calculator's spec gives one, a short help text. Fields start **empty** unless the calculator's spec
  gives a default (e.g. a hydrometer calibration temperature), in which case they start with that default, shown as a
  real value, not a placeholder.
- **R-9** Results MUST update **as the brewer types**, with no explicit "Calculate" action. A result appears as soon as
  every input it depends on is present and valid.
- **R-10** While an input a result depends on is **missing**, that result MUST show an empty state that says which
  inputs are still needed (e.g. "Enter final Brix"), not "0" or "NaN".
- **R-11** While an input is **invalid** (SPEC-0001 R-10 and R-11, or a rule from the calculator's spec), the field MUST
  show its error next to it, and every result that depends on it MUST show no value. **A result computed from earlier
  inputs MUST never be shown as current.** Results that don't depend on the invalid input keep showing.
- **R-12** A result that carries **warnings** (SPEC-0001 R-12, [ADR-0003](../adr/0003-rust-core-conventions.md)
  Decision 3) MUST show the result *and* each warning next to it. A warning is visually distinct from an error (by text
  and icon, not color alone) and states what is out of range and the validated range.
- **R-13** Every result MUST offer a **formula detail**, opened by a visible control on the result ("How is this
  calculated?"), that shows: the formula in readable form with each variable named and its unit; the model's name; the
  source citation (author, title, year, and equation or table); the validated range of the inputs; and any warnings in
  effect. For results that are unit conversions, it shows the conversion's metadata from SPEC-0001 R-9. The detail works
  offline and can be closed in one tap, returning to the calculator unchanged.
- **R-14** Each calculator MUST offer a **Clear** action that empties every input (and restores spec defaults). It MUST be
  undoable for at least 10 seconds or until the next edit, because it is the only destructive action in M1.
- **R-15** Each calculator's **inputs** MUST be kept and restored when the brewer comes back to it: within a session,
  **after a restart, and after the operating system ends the app in the background** (owner, Q2). Inputs are saved as
  they are typed, so no input that was on screen is lost. They are restored as the physical values entered and shown in
  the brewer's preferred units. One-off per-field unit switches ([SPEC-0001](0001-units-scales-and-preferences.md) R-18)
  and one-off model switches (R-19) last until the app restarts and aren't restored, which keeps SPEC-0001 AC-31 true.
  Clear (R-14) is how the brewer starts afresh.
- **R-16** Every error, warning, and empty-state message MUST be rendered from the code and parameters the core returns
  ([ADR-0003](../adr/0003-rust-core-conventions.md) Decision 3), in English, with values formatted in the field's current
  unit. An unknown code MUST show a generic message ("This value can't be used") and never crash the screen.

### The result scale
A bare number doesn't say whether it is high or low. A hydrometer does, because the reading sits against its graduations.
The result scale does the same for the primary result ([ADR-0010](../adr/0010-ui-components-and-styling.md) Decision 5).

- **R-36** The primary result MUST show a **scale**: a horizontal graduated track with numbers and a marker at the result's
  value. The exception is a result whose calculator spec says that no range would be meaningful, with the reason (R-32).
  Secondary results have no scale.
- **R-37** Every scale MUST come from the core with the result (R-31): its two ends, its graduations, its formatted numbers,
  and the positions of the marker and of any untested region. The UI only draws them. Numbers are formatted per
  [SPEC-0001](0001-units-scales-and-preferences.md) R-23 and MAY have fewer decimals than the result.
- **R-38** A scale's ends MUST be fixed for each result and unit. They MUST NOT change with the inputs or the model, so the
  brewer can compare results by the marker's position. Only the untested region (R-40) may differ between models. When the
  result's unit changes, the scale changes to the one for the new unit, with round numbers in that unit.
- **R-39** When a value is **beyond an end**, the marker MUST sit at that end and MUST look different from a marker for a
  value exactly at the end, by more than color. The result still shows its true value. Being off the scale is not a
  warning or an error in itself.
- **R-40** Where the model's validated range limits **the result's own quantity**, the scale MUST mark the part outside that
  range as **untested**, by pattern and not by color alone. In a unit conversion this includes the input's range, because
  input and result are the same quantity. A limit on any other input MUST NOT be drawn, because it has no single position
  on the result's scale. Its warning (R-12) covers it.
- **R-41** While the result has no value (R-10, R-11), the scale MUST stay in place with its graduations and **no marker**, so
  the layout doesn't jump and no earlier value is implied.
- **R-42** The scale MUST NOT be the only place that anything is said. A value in an untested region always carries its warning
  in words (R-12), and the validated range is always in the formula detail (R-13). Screen readers therefore skip the scale.
- **R-43** The scale is not a control: it takes no focus and no input. When space is short (R-26, R-28), it MAY show fewer
  numbers, but always those at its two ends. The result's value takes priority over the scale.

### Competing models
- **R-17** Where the literature offers competing models for a result, the calculator's spec MUST name **one recommended
  model**, with the reason for choosing it, and list the alternatives it offers. The recommended model is used until the
  brewer chooses their own default (R-19). A calculator with one model offers no choice.
- **R-18** A result computed with a model MUST **name the model** next to the result (e.g. "Model: Terrill cubic"), always,
  not only in the formula detail.
- **R-19** The brewer MUST be able to **switch the model** for a result from the formula detail. The switch updates the
  result at once, and the formula detail then shows the chosen model's formula and source. Like a per-field unit switch
  (SPEC-0001 R-18), the switch applies to the current calculation, and next to it the brewer MUST be offered a one-step
  **"use this model by default"** action, which makes it their default model for that result in that calculator
  (owner, Q1). The formula detail MUST show whether the model in use is the recommended one or the brewer's default, and
  MUST offer **"Reset to recommended model"** when the brewer's default differs.
- **R-20** Model choice MUST NOT appear on the calculator's main screen (only in the formula detail), so the newer brewer
  sees one answer and no option they need to understand first.

### Brew-day ergonomics
- **R-21** Every M1 screen MUST meet the [ergonomics criteria](#ergonomics-criteria) at both test sizes, in both light and
  dark appearance.
- **R-22** Every screen MUST meet **WCAG 2.2 level AA**, and the stricter thresholds in the ergonomics criteria where they
  differ. In particular: every control has an accessible name; every function works with a keyboard alone on desktop;
  focus is always visible; and screen readers announce updated results without moving focus.
- **R-23** Numeric fields MUST bring up a **numeric keyboard with a decimal separator** on phones, and one that allows a
  minus sign where the field accepts negative values (e.g. a temperature difference).
- **R-24** Every action MUST be available through a visible control. No action depends on a gesture, a hover, or a
  long-press alone ([Not doing](#not-doing)).
- **R-25** Controls MUST be spaced so that a touch on one can't activate its neighbor (see the spacing criterion), and the
  Clear action MUST NOT sit next to the primary result or the field the brewer is most likely to tap.
- **R-26** On a phone, the **primary result MUST be visible without scrolling** when a calculator opens, and SHOULD stay
  visible while the brewer edits any input, with the on-screen keyboard open.
- **R-27** The app MUST follow the operating system's **light or dark appearance**, and both MUST meet the contrast
  criteria. Dark appearance matters in a dim garage; light appearance in sunlight.
- **R-28** Text MUST respect the operating system's text-size setting (and browser zoom on desktop) up to 200 % without
  content being cut off, overlapping, or needing horizontal scrolling (WCAG 1.4.4 and 1.4.10).
- **R-29** Every screen MUST work in both portrait and landscape on a phone.

### Offline and boundary
- **R-30** Every screen MUST work with no network. The app MUST load no remote fonts, images, scripts, or formula
  rendering services. (The M1 exit criterion's network-blocked E2E test covers this.)
- **R-31** The shell MUST NOT compute, convert, or round anything ([ADR-0004](../adr/0004-ui-framework.md), CLAUDE.md
  "All units and calculations live in Rust"). Each result, its warnings, its model, and its formula metadata come from
  the core.

### Stored calculator state
- **R-33** M1 stores, on the device only: the unit preferences ([SPEC-0001](0001-units-scales-and-preferences.md) R-21),
  each calculator's last inputs (R-15), and the brewer's default models (R-19). Nothing else is stored, and nothing is sent
  off the device (SPEC-0001 R-22, vision principle 5).
- **R-34** A restored input MUST be validated like a newly typed one: if the current app rejects it (for example, after an
  update changes a limit), the field shows its error (R-11); the value is never silently changed.
- **R-35** If stored calculator state is missing, unreadable, or from an unknown version, the affected calculator MUST start
  empty (with its spec defaults) and work normally, and the app MUST NOT crash. A stored default model that the app no
  longer offers falls back to the recommended model.

### What each calculator spec defines
- **R-32** Each calculator spec (SPEC-0003 to SPEC-0006) MUST define, for each of its calculators:
  1. its **name**, **group**, and one-line **description** (R-1, R-6);
  2. each **input**: label, help text, quantity kind and size class ([SPEC-0001](0001-units-scales-and-preferences.md)
     R-2), default value if any, whether it is required, and any validation beyond SPEC-0001's physical limits;
  3. each **result**: label, quantity kind, which inputs it depends on, and which one is the **primary result**;
  4. its **models**: the recommended model and why, the alternatives, and for each its formula, source, and validated range (R-17);
  5. its **warnings and errors** beyond SPEC-0001's, with the condition and the message;
  6. at least one worked example (inputs → expected result), which becomes a golden test, and a mead, cider, or wine
     scenario where the math applies ([M1 § Notes / risks](../roadmap/M1-calculators.md#notes--risks));
  7. the primary result's **scale** (R-36): for each unit the result can be shown in, its ends and numbered steps, and why
     those ends suit brewing values, including mead, cider, or wine where the math applies; or that it has no scale, and why.

## Domain rules & calculations
This spec adds no formulas. It sets the rules the shell applies to results from the core:
- **Dependency:** a result is shown only when every input it depends on (per its calculator's spec, R-32) is present and
  valid (R-9 to R-11).
- **Warnings:** a result with warnings is still a result (ADR-0003 Decision 3, SPEC-0001 R-12). It is shown with its
  warnings, never hidden.
- **Display:** values are formatted by the core per [SPEC-0001](0001-units-scales-and-preferences.md) R-13 to R-15 and
  R-23. Percentages and other dimensionless results follow the same rules.
- **Scale:** each scale is linear in the unit shown. The core works out positions from the unrounded value, as a share of the
  distance between the two ends. A scale's ends are a display choice, not a physical limit or a validated range: they never
  reject an input or cause a warning.

### Ergonomics criteria
These make vision principle 6 testable. Sizes are in CSS pixels (the webview's logical pixels, which match Apple points
and Android dp at default text size).

| Criterion | Threshold | Basis |
|---|---|---|
| **Touch target size** | Every interactive control's target is at least **48 × 48 px** | Material Design's 48 dp minimum; above Apple's 44 pt (Human Interface Guidelines) and WCAG 2.2 SC 2.5.5 (44 px, AAA), chosen for wet hands |
| **Target spacing** | At least **8 px** between the targets of adjacent controls | Material Design's 8 dp spacing guidance; WCAG 2.2 SC 2.5.8 |
| **Body and input text** | At least **16 px**; no text smaller than **14 px** | 16 px also stops iOS from zooming the page when a field gets focus |
| **Primary result text** | At least **32 px**, and at least twice the body size | Readable at arm's length (about 60–70 cm) on a phone; a judgment, not from a standard, confirmed by the owner (Q3) |
| **Text contrast** | At least **4.5 : 1** for all text, including large text; at least **7 : 1** for the primary result and its unit | WCAG 2.2 SC 1.4.3 (AA) for all text, and SC 1.4.6 (AAA) for the primary result, for glare and dim light |
| **Non-text contrast** | At least **3 : 1** for control borders, focus indicators, icons that carry meaning, and a scale's marker, graduations, and untested pattern | WCAG 2.2 SC 1.4.11 |
| **Not color alone** | Errors and warnings are told apart by text and icon, not only by color | WCAG 2.2 SC 1.4.1 |
| **Phone test size** | **360 × 640 px**, portrait and landscape; content also reflows at **320 px** wide | A common small Android viewport; WCAG 2.2 SC 1.4.10 (320 px reflow) |
| **Desktop test size** | **1280 × 800 px**; the window can also shrink to the phone test width and still work | A common laptop size |

At the desktop test size, inputs and results MAY sit side by side; at the phone test size they stack, with the primary
result placed per R-26.

## Acceptance criteria
Verified by component tests (Vitest and Testing Library) and E2E tests (Playwright against the browser build with mock
commands), at both test sizes and both appearances, with an automated accessibility check where noted. A **reference
calculator** in the mock command layer (two inputs, a primary and a secondary result, two models, a warning range on an
input, and a primary result with a scale in two units and an untested region) lets the shell be tested before any
calculator spec is implemented.

**Finding a calculator**
- **AC-1** Given a fresh launch, then the home screen lists every registered calculator under its group, in M1 group
  order, each with a name and description.
- **AC-2** Given the home screen at either test size, then every calculator opens in at most two taps or clicks
  (scrolling allowed).
- **AC-3** Given any calculator, when the brewer taps the home control or uses the platform back action, then the home
  screen shows.
- **AC-4** Given a calculator with inputs entered, when the brewer opens Units from it and returns, then they are back in
  that calculator with the same inputs.
- **AC-5** Given the About screen, then it shows the app version, the offline-and-privacy statement, and the third-party
  license list.

**Calculator pattern**
- **AC-6** Given the reference calculator with no inputs, then each result shows an empty state naming the missing inputs,
  and no number.
- **AC-7** Given every input is valid, when the brewer types a character in a field, then the results update without any
  other action.
- **AC-8** Given a valid result is showing, when the brewer makes an input it depends on invalid, then the field shows its
  error, the dependent result shows no value (the previous value is gone), and a result that doesn't depend on that input
  still shows its value.
- **AC-9** Given an input in the reference calculator's warning range, then the result shows a value *and* a warning next
  to it that states the validated range; the warning has an icon and text that differ from an error's.
- **AC-10** Given a result, when the brewer opens its formula detail, then it shows the formula, each variable with its
  unit, the model name, the source citation, the validated range, and any current warnings; when they close it, the
  calculator is unchanged.
- **AC-11** Given a unit-conversion result, then its formula detail shows the conversion's source and validity range from
  SPEC-0001 (AC-17 there).
- **AC-12** Given inputs entered, when the brewer taps Clear, then every input is empty (or back at its spec default) and
  an Undo control appears; when they tap Undo within 10 seconds, then the inputs and results are back as they were.
- **AC-13** Given inputs, a per-field unit switch, and a one-off model switch in a calculator, when the brewer goes home
  and opens it again, then all three are unchanged; when the app restarts, then the inputs are restored, shown in the
  preferred units, with the brewer's default model.
- **AC-31** Given inputs in a calculator, when the app is ended in the background (on a phone build, by the operating
  system; in E2E, by reloading the page without warning) and opened again, then the same inputs are restored.
- **AC-32** Given stored calculator state that is corrupt or from an unknown version, when the app starts, then the
  affected calculator starts empty and works; given a stored input that the current limits reject, then the field shows
  its error and the value is unchanged.
- **AC-14** Given the core returns an error code the UI doesn't know, then the field shows the generic message and the
  screen keeps working.
- **AC-15** Given an error with a limit (e.g. SPEC-0001 AC-15), then the message shows the limit in the field's current unit.

**The result scale**
- **AC-35** Given a valid result in the reference calculator, then the primary result shows a scale with a number at each end
  and a marker at the position the core returned, and the secondary result shows no scale. Given a result defined without a
  scale, then only its value shows, with no empty space for a scale.
- **AC-36** Given a result, when the brewer changes an input or the model, then the marker follows the new value and the
  scale's ends and numbers stay the same.
- **AC-37** Given a result, when the brewer switches its unit, then the scale shows the ends and numbers defined for the new
  unit.
- **AC-38** Given a value beyond either end, then the marker is at that end, looks different from the marker for a value
  exactly at the end, and the result shows its true value with no warning caused by the scale.
- **AC-39** Given a model with a validated range on the result's own quantity, then the scale marks the part outside it as
  untested; given a value there, then the warning also shows in words. Given a warning about any other input, then
  the scale marks nothing for it.
- **AC-40** Given a missing or invalid input, then the scale shows its graduations and no marker, and the result area's height
  is the same as with a value (at the default text size, with no warning showing).
- **AC-41** Given a screen reader, then the scale isn't in the accessibility tree; using the keyboard, it takes no focus.
- **AC-42** At both test sizes, at 320 px wide, and at 200 % text size, the scale's numbers don't overlap or get cut off, and
  both end numbers show. At 360 × 640 portrait at the default text size, the whole scale is in the viewport when a
  calculator opens.

**Competing models**
- **AC-16** Given the reference calculator, then its result names the default model on the main screen, and no model
  control appears outside the formula detail.
- **AC-17** Given the formula detail, when the brewer chooses the other model, then the result updates at once, names the
  new model, and the formula detail shows that model's formula and source.
- **AC-18** Given a calculator with a single model, then its formula detail shows no model choice.
- **AC-33** Given the formula detail with another model chosen, when the brewer takes "use this model by default", then
  the result keeps that model after the app restarts and the detail says it is the brewer's default; when they take
  "Reset to recommended model", then the recommended model is used again, also after a restart. Given a stored default
  model that the app no longer offers, then the recommended model is used.

**Ergonomics**
- **AC-19** At both test sizes and both appearances, on the home, Units, About, and reference calculator screens (and each
  calculator screen as its spec is implemented), every interactive control's bounding target is at least 48 × 48 px and
  at least 8 px from its neighbors (an automated layout check).
- **AC-20** On the same screens, an automated check finds no text smaller than 14 px, no body or input text smaller than
  16 px, and a primary result of at least 32 px and at least twice the body size.
- **AC-21** On the same screens, an automated accessibility check reports no WCAG 2.2 AA violations, the primary result's
  contrast is at least 7 : 1, and all other text is at least 4.5 : 1.
- **AC-22** At 360 × 640 portrait, when a calculator opens, then the primary result is within the viewport without
  scrolling; at 320 px wide, no screen scrolls horizontally.
- **AC-23** With text size at 200 % (browser zoom in E2E; the operating system's text size in the native smoke test, AC-34), no
  text is cut off or overlapping, and no screen scrolls horizontally at the desktop test size.
- **AC-24** Using only the keyboard on desktop, the brewer can open a calculator, enter every input, switch a field's unit,
  open the formula detail, switch the model, and return home, with visible focus throughout.
- **AC-25** Given a screen reader, when a result updates, then the new value is announced and focus stays in the field
  being edited.
- **AC-26** Given a numeric field on a phone build, then it requests a decimal keyboard (and one with a minus sign where
  negatives are allowed); verified by the field's input attributes in a component test.
- **AC-27** Given the operating system's appearance changes between light and dark, then the app follows it without a
  restart.
- **AC-28** Given a phone in landscape at 640 × 360, then every screen is usable: all controls reachable and no
  horizontal scrolling.
- **AC-34** A native smoke test runs in CI on the Android emulator and the iOS simulator (the `mobile` workflow from
  PLAN-0002), on the reference calculator: the primary result is in view when it opens; with the operating system's text
  size at its largest setting up to 200 %, no text is cut off and nothing scrolls horizontally; and a numeric field opens a
  decimal keyboard (owner, Q5). The rest of the ergonomics checks run in the browser build.

**Offline and boundary**
- **AC-29** Given an E2E run with the network blocked, when the brewer opens every screen and uses the reference
  calculator, then no network request is made and every screen works.
- **AC-30** A test or lint confirms that the UI source performs no arithmetic on quantity values and calls no rounding or
  unit-conversion code. (The exact check is the implementation plan's choice; at minimum, results are rendered only from
  the core's formatted strings.)

## UX notes
- **Home.** A header with the app name and two buttons (Units, About); below it the four groups as headings, each with
  its calculators as large rows (name, one-line description). No splash screen and no onboarding: the first screen is
  already useful.
- **Calculator, phone.** The header has a back (home) control, the calculator's name, and Units. The primary result sits
  at the top in large type, with its unit, the model name under it (where there is a model), and any warning next to it;
  secondary results follow in smaller type, then the inputs, then Clear at the bottom, away from the result. Placing the
  results above the inputs keeps the primary result visible when the keyboard is open (R-26). The plan may choose another
  arrangement that meets R-26.
- **Result scale.** It sits under the primary result's value, above the model name. The track fills up to the marker, like
  liquid in a glass. Three to six numbers fit on a phone. The marker for a value beyond the end could be an arrowhead
  pointing off the scale. The plan chooses its shape.
- **Calculator, desktop.** Inputs on the left, results on the right, both visible together.
- **Formula detail.** A bottom sheet on phones and a side panel or dialog on desktop, opened by "How is this calculated?"
  under each result. Plain formula text (Unicode, not a picture), a "where" list of variables with units, then "Model",
  "Source", "Valid for", and "Other models" with a selectable list.
- **States.** Empty (names the missing inputs), error (next to the field), warning (next to the result), and result.
  There is no loading state the brewer should notice; the core is local and fast. If a result takes longer than about
  300 ms, the result area may show a quiet "calculating" state, never a spinner over the whole screen.
- The look (colors, type, components) comes from [ADR-0010](../adr/0010-ui-components-and-styling.md). This spec sets only the
  behavior and the measurable thresholds.

## Data & interoperability
- **Stored data (R-33):** each calculator's last inputs, as `{value, unit}` quantities, and the brewer's default model per
  result, beside SPEC-0001's unit preferences. Like those, it is a small versioned document local to the device (R-35).
  One-off unit and model switches are kept in memory only. Results are never stored; the core recomputes them.
- **From the core, for each result:** the value (as a `{value, unit}` quantity, [ADR-0003](../adr/0003-rust-core-conventions.md)
  Decision 1), its formatted display string, its warnings as codes with parameters (Decision 3), the model used, and
  formula metadata (formula text, variables and units, source citation, validated range). Errors come back as codes per
  input. A primary result also carries its scale (R-37), even while it has no value. The calculator list (names, groups,
  descriptions, inputs, results, models) also comes from the core or a generated registry, so the UI holds no domain rules.
  The command shapes are the implementation plan's choice.
- No import or export in M1.

## Open questions
All answered by the owner: Q1 to Q5 on 2026-12-15, and Q6 to Q8 (from the result scale amendment) on 2026-12-24.

- [x] **Q1: Model choice as a preference.** **Answer:** offer **"use this model by default"**, like SPEC-0001's unit
      action. A switch applies to the current calculation, and the action stores a default model per result (R-19, AC-33).
      This widens what M1 stores (R-33); SPEC-0001 R-22 and the M1 milestone are updated to match.
- [x] **Q2: Inputs across navigation.** **Answer:** **always restore** each calculator's last inputs, including after a
      restart (R-15, AC-31, AC-32). The drafter's refinements, for review: inputs come back in preferred units; one-off
      unit and model switches aren't restored (keeping SPEC-0001 AC-31); and restored inputs are re-validated (R-34).
      Stale inputs from an earlier batch are a risk on brew day; Clear (R-14) is the remedy.
- [x] **Q3: Ergonomics thresholds.** **Answer:** accepted as drafted: 48 px targets, 8 px spacing, 16 px body text (nothing
      below 14 px), a 32 px primary result, 4.5 : 1 text contrast and 7 : 1 for the primary result.
- [x] **Q4: Test sizes.** **Answer:** 360 × 640 (phone, plus 320 px reflow and landscape) and 1280 × 800 (desktop), as drafted.
- [x] **Q5: Native checks.** **Answer:** a **smoke subset in CI** on the Android emulator and iOS simulator (AC-34); the full
      checks run in the browser build.
- [x] **Q6: Values beyond the scale.** The approved design puts the marker at the end, where it looks the same as a value
      exactly at the end. **Answer:** give it a different look (R-39, AC-38), a small addition to the design.
- [x] **Q7: Target ranges.** The design system also has a target band and a beer-colored track. **Answer:** leave both
      to the recipe designer (Later). M1 has no style data, and a "typical" band would need a cited source per calculator.
- [x] **Q8: Results without a scale.** Some results may have no honest range: a volume conversion can be a yeast starter or a
      full batch. **Answer:** a calculator spec may leave the scale out if it says why (R-36).

## Changelog
- 2026-12-15: created (draft)
- 2026-12-15: recorded the owner's answers to Q1–Q5: a "use this model by default" action (R-19, AC-33); inputs restored
  after restarts (R-15, R-33 to R-35, AC-31, AC-32); thresholds and test sizes confirmed; a native smoke test in CI (AC-34)
- 2026-12-15: accepted by the owner
- 2026-12-24: amended: the result scale from
  [ADR-0010](../adr/0010-ui-components-and-styling.md) (R-36 to R-43, R-32 item 7, AC-35 to AC-42), with the reference calculator,
  non-text contrast, Later, and Not doing extended to match; raised Q6 to Q8
- 2026-12-24: recorded the owner's answers to Q6 to Q8, as recommended; corrected R-5's privacy statement to match R-33
- 2026-12-24: amendment accepted by the owner
- 2027-01-02: moved the iOS edge swipe from R-3 to Later, decided by the owner (PLAN-0004, open question 7)
- 2027-01-02: implemented, by PLAN-0004. One gap, accepted by the owner (its open question 8): the About screen doesn't list
  Android's own libraries yet (R-5). That comes before the first APK goes to anyone else
