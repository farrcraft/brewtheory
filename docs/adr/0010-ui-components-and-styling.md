---
id: ADR-0010
title: UI components and styling, native HTML elements with CSS Modules and design tokens
status: accepted
date: 2026-12-24
deciders: [Joshua Farr]
supersedes: null
superseded_by: null
related: [ADR-0002, ADR-0004, ADR-0005, ADR-0008, SPEC-0002]
---

# ADR-0010: UI components and styling, native HTML elements with CSS Modules and design tokens

## Context
[ADR-0004](0004-ui-framework.md) chose React and left components, styling, and the design direction to this ADR.
[M1](../roadmap/M1-calculators.md#key-adrs-needed) needs it before SPEC-0002's plan.

[SPEC-0002](../specs/0002-calculator-shell-and-brew-day-ergonomics.md) needs few controls: buttons, links, numeric text
fields, a unit choice, a formula detail (a bottom sheet or side panel), a model choice, and status messages. Its
thresholds are strict: 48 px targets, 16 px text, 7 : 1 contrast for the primary result, and WCAG 2.2 AA.

Before deciding, we built clickable mockups of the M1 screens and a rough recipe designer, and defined a design system from
them. The owner approved its look on 2026-12-24. The mockups showed which controls each milestone needs:
- **M1:** buttons, text fields, a short pick-one list, a two-way toggle, a sheet, and an undo message.
- **M2:** also a searchable ingredient picker, rows that can be reordered and removed, and style-range scales.

Three facts about the app limit the options:
- **The content security policy is `style-src 'self'`** (`tauri.conf.json`). It blocks `<style>` elements that scripts add.
- **Everything is local** (SPEC-0002 R-30): no remote fonts, icons, or styles.
- **The browser baseline is inconsistent.** The iOS deployment target is 15.0, but Vite's default build target, which we
  use, is Safari 16.4 and Chrome 111. We claim to support iOS versions that we don't build for.

## Decision drivers
- **D1 Accessibility:** keyboard, focus, and screen-reader behavior that is right by default (R-22).
- **D2 Phone use:** controls that suit wet hands and small screens, and a small bundle (ADR-0004 D3).
- **D3 Security policy:** works without loosening the policy.
- **D4 Agent-friendliness:** well-known idioms, and rules a check can enforce (ADR-0004 D1, ADR-0008 D3).
- **D5 Room to grow:** M2's recipe designer will need richer controls, such as a searchable ingredient picker.
- **D6 Few dependencies** to update, license, and audit.

## Options considered: components

### Option 1A: Native HTML elements in our own thin components
`<button>`, `<input>`, `<select>`, `<input type="radio">`, and `<dialog>`, wrapped in `src/components/`.
**Pros:** the browser supplies focus, keyboard, and semantics. Almost no code is added. **Cons:** the open list of a
`<select>` can't be fully styled. There is no native searchable picker with rich rows.
jsdom has no `showModal`, so dialog behavior has to be tested in Playwright.

### Option 1B: React Aria Components
**Pros:** the widest set of accessible behaviors, and its docs name the screen readers it is tested with, including
VoiceOver on iOS and TalkBack on Android. **Cons:** the largest bundle measured. Its number field parses and formats
numbers itself, which is the Rust core's job here.

### Option 1C: Base UI
**Pros:** a modern API, and the only candidate where we found documented support for a strict policy (`CSPProvider`).
**Cons:** the second-largest bundle measured.

### Option 1D: Radix Primitives
**Pros:** widely used, with much agent training data. **Cons:** 35 KiB for controls that the browser already has.

### Not considered further
Styled kits (MUI, Mantine): they bring their own look and more code, and we would override much of it to meet SPEC-0002.

### Measured
One screen with a text field, a unit choice, and a dialog holding a model choice, built with Vite 8.4.4 and React 19.3.1.
It was served with our policy and run in Playwright's Chromium and WebKit at 360 × 640 on 2026-12-23. Sizes are JavaScript,
gzip level 9.

| | Bundle | Added to plain React (65.8 KiB) | `<style>` elements blocked by our policy |
|---|---|---|---|
| **1A: native** | 66.1 KiB | **+0.3 KiB** | none |
| 1B: React Aria Components 1.23.0 | 124.4 KiB | +58.6 KiB | yes |
| 1B, dialog only | 91.0 KiB | +25.2 KiB | yes |
| 1C: Base UI 1.10.0 | 116.4 KiB | +50.6 KiB | yes |
| 1D: Radix 1.9.1 | 100.9 KiB | +35.1 KiB | yes |

In all five, the dialog took focus, closed on Escape, and returned focus to its button in both engines. The blocked styles
didn't stop the controls from working in this test, but each library would need a nonce or replacement CSS. **Not tested:**
real devices, the native webviews, and screen readers.

## Options considered: styling

### Option 2A: CSS Modules with design tokens
Plain CSS in a `.module.css` file beside each component. Tokens are CSS custom properties. **Pros:** built into Vite, so there
is no dependency; compiled to a static file, which the policy allows; standard CSS. **Cons:** we have to add a check that
components use the tokens. A misspelled class name isn't a type error.

### Option 2B: Tailwind CSS 4
**Pros:** much agent training data, fast to write, static output. **Cons:** a build dependency. Long class lists in the JSX
for states, dark appearance, and layouts. Arbitrary values (`text-[13px]`) bypass the tokens, so it needs a check too.
It requires Safari 16.4 and Chrome 111.

### Option 2C: vanilla-extract
**Pros:** typed tokens and class names, static output. **Cons:** a build plugin and more packages, and less agent training
data than the other two.

### Not considered further
CSS-in-JS at runtime (Emotion, styled-components): it adds `<style>` elements, which our policy blocks.

### Scoring

| Driver | **1A: native** | 1B: React Aria | 1C: Base UI | 1D: Radix |
|---|---|---|---|---|
| D1 Accessibility | ✅ for M1's controls | ✅ | ✅ | ✅ |
| D2 Phone use | ✅ | ⚠️ size | ⚠️ size | ⚠️ size |
| D3 Security policy | ✅ | ⚠️ | ⚠️ documented fix | ⚠️ |
| D4 Agent-friendliness | ✅ | ✅ | ⚠️ newer | ✅ |
| D5 Room to grow | ⚠️ | ✅ | ✅ | ✅ |
| D6 Few dependencies | ✅ | ⚠️ | ⚠️ | ⚠️ |

| Driver | **2A: CSS Modules** | 2B: Tailwind | 2C: vanilla-extract |
|---|---|---|---|
| D3 Security policy | ✅ | ✅ | ✅ |
| D4 Agent-friendliness | ✅ with a token check | ✅ with a token check | ⚠️ |
| D6 Few dependencies | ✅ | ⚠️ | ⚠️ |

2A and 2B are close. With a small set of shared components, most styling is written once, so Tailwind's speed matters less
and having no dependency tips it.

## Decision
We will take **Options 1A and 2A**: native HTML elements in our own components, styled with CSS Modules and design tokens.

### 1. Components
- Shared controls live in `src/components/` (ADR-0008) and wrap the native element. Features use them rather than styling a
  raw `<button>`, `<input>`, `<select>`, or `<dialog>` themselves.
- **Numeric fields are `<input type="text">`** with an `inputmode`, never `type="number"`. The core parses the text.
- **Sheets are one `<dialog>` component**, which CSS places as a bottom sheet on phones and a side panel on desktop. The
  formula detail and the unit choice both use it.
- **The unit and model choices are radio groups** with full-width rows. A `<select>` would need less code, but its open list
  can't be given 48 px rows with 8 px between them on every platform.
- ARIA is added only where no native element does the job, such as the live region that announces results.

### 2. When native isn't enough
A library is allowed for a control that has no adequate native element. The first is likely to be M2's ingredient picker. It
is adopted for that control only, loaded with the route that needs it, and works under the policy without `'unsafe-inline'`.
Choosing it takes a new ADR, starting from the measurements above.

### 3. Styling and tokens
- `src/styles/tokens.css` defines every color, type size, space, radius, and target size. It is the only file with raw color
  values. Components use the tokens by meaning (`--danger`), not by appearance (`--red`).
- Dark appearance redefines the color tokens under `prefers-color-scheme: dark`. Components don't have their own dark rules.
- Type sizes and spacing use `rem`, so they follow the text-size setting (R-28).
- A check in `just lint` rejects raw colors and `px` font sizes outside `tokens.css`.
- The security policy stays as it is.

### 4. One browser baseline: Safari 16.4 and Chrome 111
- It is Vite's current default. We set it explicitly in `vite.config.ts`, so a Vite update can't move it unnoticed.
- **The iOS deployment target goes from 15.0 to 16.4**, so the app only installs where it is built to work.
- Newer features need a fallback or have to wait. For example, `light-dark()` needs Safari 17.5.

### 5. Design direction: enamel plate and graduated scale
BrewTheory looks like instruments a brewer already trusts: an enamel plate, and the paper scale inside a hydrometer.
- **One plate per screen.** The primary result is white on a cobalt plate, with its unit, its model, and "How is this
  calculated?" on the plate (R-13, R-18).
- **Results sit on a scale.** A graduated track shows where a value falls, a target range, or a formula's untested region.
  This is new behavior: see the SPEC-0002 item under Consequences.
- **Color has jobs.** Cobalt marks what can be pressed or is selected. Amber is only the liquid in a scale. Warnings and
  errors always have an icon and text.
- **Type:** Barlow Condensed for numbers and headings, Barlow for sentences, with tabular figures. The primary result is
  96 px at the default text size, field values 28 px, body text 17 px, and the smallest text 15 px.
- **Space:** multiples of 4 px. Controls are at least 48 px high and 8 px from their neighbors, so a unit button stands
  apart from its field, and list rows are separate.
- **Icons:** a small set of our own inline SVG components. No icon font or package.
- **Motion:** 200 ms or less, only where something changed, and off under `prefers-reduced-motion`.

The palette. The lowest text ratio is 6.15 : 1 (4.5 required). The primary result and its unit are at least 9.85 : 1
(7 required). Control borders are at least 3.66 : 1 (3 required). Each was computed against every surface it is used on.

| Token | Use | Light | Dark |
|---|---|---|---|
| `ground` | Page | `#e9eef0` | `#0b131d` |
| `panel` | Cards, sheets, and fields | `#fbfcfc` | `#14202d` |
| `ink` | Text | `#101c2b` | `#edf2f5` |
| `ink-soft` | Help text and units | `#465564` | `#a9b7c3` |
| `rule` | Decorative lines only | `#cbd4da` | `#2a3948` |
| `edge` | Control borders | `#6d7c89` | `#748797` |
| `enamel` | Actions, selection, and focus | `#1d3f8a` | `#9db9ff` |
| `enamel-deep` | Hover and press | `#142f6b` | `#bfd1ff` |
| `enamel-soft` | Unit buttons and selected rows | `#dce5f6` | `#1f3157` |
| `on-enamel` | Text on `enamel` | `#ffffff` | `#0b1a3a` |
| `plate` | The primary result's plate | `#1d3f8a` | `#1b3a80` |
| `on-plate` | Text on the plate | `#ffffff` | `#ffffff` |
| `on-plate-soft` | Scale lines on the plate | `#cfdbf5` | `#cfdbf5` |
| `wort` | The liquid in a scale | `#eaa81f` | `#f2b838` |
| `caution` | Warning | `#8a4000` | `#ffb786` |
| `caution-soft` | Behind a warning | `#fde9d6` | `#3a2414` |
| `danger` | Error, and Remove | `#a51d2d` | `#ffa3a9` |
| `danger-soft` | Behind an error | `#fbe4e5` | `#421b22` |

Once the app has `tokens.css`, that file is the source of truth, and the design system page on claude.ai is a copy for
design work. Changing a token's value later doesn't need a new ADR, as long as SPEC-0002's checks pass.

### 6. Fonts are bundled
- Four WOFF2 files, Barlow 400 and 600 and Barlow Condensed 500 and 600, are committed with the app. They add about 87 KiB.
  Nothing is fetched (R-30), and the system font is the fallback.
- We chose bundled fonts over the system font because a condensed face lets a four-digit gravity be 96 px tall on a 360 px
  phone, and because the result then looks the same on every platform.
- They are under the SIL Open Font License 1.1. It permits bundling with an MIT app. It requires shipping the license text
  and doesn't allow selling the fonts on their own. The About screen lists it (R-5).

## Consequences
- **Positive:** almost no added JavaScript and no new runtime library. The security policy stays strict. The look can change in
  one file.
- **Negative / trade-offs accepted:**
  - We own a small component set, including the accessibility that native elements don't cover.
  - The unit list is ours, so phones don't show their own picker.
  - The fonts add about 87 KiB, more than the JavaScript any of the component libraries would.
  - iOS 15 devices that can't update to 16.4 are dropped.
  - M2 will probably add a library, and then two approaches live side by side.
- **SPEC-0002 needs an amendment before the scale is built.** The spec doesn't mention scales. Their limits are domain data,
  so they have to come from the core with each result (R-31). The owner has to accept that change. We found no other
  conflict with the spec.
- **For SPEC-0002's plan:**
  1. Create the tokens, the fonts, and the shared components, replacing the placeholder `index.css`. Bring the design
     system's usage rules into `docs/`, where agents can read them.
  2. Add the token check to `just lint`.
  3. Set the Vite build target, and the iOS deployment target in the Tauri config and the generated Xcode project.
  4. Add `@axe-core/playwright` as a dev dependency for AC-21 (MPL-2.0, which our license policy allows).
  5. Test dialog behavior in Playwright, because jsdom has no `showModal`.
  6. Check on the emulator and simulator that the Android back action closes the dialog, and that text follows the operating
     system's text size (AC-34). Neither is proven yet. Also check how much of the plate stays visible with the keyboard open
     (R-26): it is 254 px tall at 360 px wide.
  7. Decide what happens where the system webview can be older than the baseline: Android (the minimum SDK doesn't guarantee
     Chrome 111), macOS (Tauri's default minimum is 10.13), and Linux (WebKitGTK comes from the distribution).
- ADR-0004's **UI architecture** follow-up (routing, async state, forms) and the **mobile performance budget** stay open. The
  measurements above are input for the budget.

## References
- [ADR-0004](0004-ui-framework.md) § Follow-ups, [ADR-0008](0008-code-organization.md) Decision 2,
  [SPEC-0002](../specs/0002-calculator-shell-and-brew-day-ergonomics.md#ergonomics-criteria)
- [PLAN-0002 results](../plans/completed/0002-hello-calculator-spike.md#results): the app's own bundle baseline, 68.2 KiB
- Tailwind CSS, [Compatibility](https://tailwindcss.com/docs/compatibility)
- React Aria, [Quality](https://react-aria.adobe.com/quality)
- Base UI, [CSP Provider](https://base-ui.com/react/utils/csp-provider)
- [Barlow](https://github.com/jpt/barlow), SIL Open Font License 1.1
- MDN [browser-compat-data](https://github.com/mdn/browser-compat-data): `<dialog>` (Safari 15.4), `light-dark()` (Safari 17.5)

## Status history
- 2026-12-23: drafted
- 2026-12-24: design direction, unit choice, and fonts rewritten after the mockups and design system; proposed; the owner's
  merge accepts it
