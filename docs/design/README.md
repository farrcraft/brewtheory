# Design System

How BrewTheory looks and talks, and which design token to use when.
[ADR-0010](../adr/0010-ui-components-and-styling.md) records the decision and the reasons. The values live in
[`tokens.css`](../../apps/brewtheory/src/styles/tokens.css), which is the source of truth. The design system page on
claude.ai is a copy for design work.

BrewTheory looks like the instruments a brewer already trusts: a cobalt enamel plate with white lettering, and the
graduated paper scale inside a hydrometer. It is read at arm's length, in a garage, with wet hands. So the number is
enormous, everything around it is quiet, and nothing is there only for decoration.

## Rules for writing CSS
- **Colors and type sizes come from tokens.** `just lint` rejects raw colors, and font sizes in `px` or another absolute
  unit, in every stylesheet except `tokens.css`. The check doesn't read colors in TypeScript or SVG attributes, so
  reviewers do.
- **Use a token for its meaning,** as listed below, not because its color happens to fit.
- **Components have no dark rules of their own.** `tokens.css` redefines the colors for dark appearance.
- **Transitions use the motion tokens,** which become 0 ms when the system asks for reduced motion.
- **Let boxes grow with their text:** `min-height`, never a fixed `height`, on anything that holds text. Android's text-size setting
  enlarges fonts but not `rem` lengths ([measured in PLAN-0004](../plans/completed/0004-calculator-shell.md#text-size)).
- **Cap a size with `--text-scale`.** On Android, divide every length that isn't in `rem` by it, as in
  `min(var(--size-reading), 26vw / var(--text-scale))`. The webview enlarges the result afterwards, so `min()` alone caps nothing. It is
  1 everywhere else. [`display.ts`](../../apps/brewtheory/src/display.ts) sets it.
- **The `body` is the screen area, and it scrolls,** not the page. It ends above the on-screen keyboard and keeps out of the safe
  areas, so `position: sticky` works while the brewer types. Only something fixed to the edge of the display, such as a sheet, has
  to allow for `env(safe-area-inset-*)` itself. On Android WebViews older than 139 the page isn't told about either, so
  `MainActivity.kt` keeps the webview clear of them.
- **Something sticky must leave room for the rest,** also with large text in landscape. The plate sticks only while it takes at most half of
  the screen area ([`Plate.tsx`](../../apps/brewtheory/src/features/calculator/Plate.tsx)).
- **Layouts follow the size of the `body`, not the window's:** `@container (width >= 40rem)`, not `@media`. Only the `body` gets smaller when
  the keyboard opens, so `@container (height < 39rem)` is how the plate knows to shrink. That is where a full plate would no longer leave half of the screen area.
- **Avoid the `font` shorthand** with values. It resets the tabular figures that `base.css` sets, and digits then jump while the
  brewer types. Set the family, size, weight, and line height separately. `font: inherit` is fine.
- **Styles for one component** go in a `.module.css` file beside it. `base.css` holds only defaults for plain elements.
- **A new or changed color** needs its pairs in `tokens.test.ts`, which checks contrast in both appearances.

## Principles
1. **One plate per screen.** It holds the number the brewer came for. Two plates mean the screen has two jobs.
2. **A result sits on a scale** where an honest range exists, so the brewer sees whether it is high, low, or untested. If
   there is no honest range, show the number alone.
3. **Amber is beer.** `--wort` is the liquid in a scale, and never a button, a highlight, or a warning.
4. **Cobalt acts.** Something in `--enamel` can be pressed, is selected, or marks a target.
5. **Doubt is visible.** A warning sits directly under the result it qualifies, never in a tooltip.
6. **Show the working.** The formula, its limits, and its source are one tap from every result.

## Color

| Token | Use |
|---|---|
| `--ground` | The page. Panels sit on it |
| `--panel` | Cards, sheets, and fields. At rest, a panel has no border and no shadow |
| `--ink` | Text and numbers on `--ground` and `--panel` |
| `--ink-soft` | Help text and units. Never a result |
| `--rule` | Decorative lines between rows. Too faint for the edge of a control |
| `--edge` | Borders of fields and secondary buttons |
| `--enamel` | Primary buttons, links, selection, and the focus ring |
| `--enamel-deep` | Hover and press on an `--enamel` fill |
| `--enamel-soft` | Unit buttons, selected rows, and hover. Takes `--ink` or `--enamel` text |
| `--on-enamel` | Text and icons on an `--enamel` fill |
| `--plate` | The plate behind the primary result. It stays cobalt in dark appearance, because it is an object |
| `--on-plate` | The result and other text on the plate, and its focus ring |
| `--on-plate-soft` | Units, scale lines, and the rim on the plate |
| `--wort` | The liquid in a scale, up to its value |
| `--caution`, `--caution-soft` | A warning's icon and text, and the surface behind it. The result stands but is less certain |
| `--danger`, `--danger-soft` | An error's icon, text, and field border, and the surface behind it. Also Remove |
| `--scrim` | Behind an open sheet |
| `--shadow-lift` | Sheets and the undo message. Nothing at rest has a shadow |

Warnings and errors always have an icon and a sentence, so color is never the only sign. The colors of beer (SRM) aren't
tokens yet: they are data, and need a cited source first.

## Type
Barlow Condensed (`--font-reading`) is for numbers, units, and headings. Barlow (`--font-text`) is for everything read as a
sentence.

| Style | Family | Size | Line height | Weight | Use |
|---|---|---|---|---|---|
| Reading | `--font-reading` | `--size-reading` | `--line-reading` | `--weight-strong` | The primary result, once per screen |
| Second reading | `--font-reading` | `--size-reading-2` | `--line-single` | `--weight-strong` | Secondary results |
| Numeral | `--font-reading` | `--size-numeral` | `--line-heading` | `--weight-medium` | What the brewer typed |
| Scale number | `--font-reading` | `--size-small` | `--line-single` | `--weight-medium` | Numbers under a scale |
| Title | `--font-reading` | `--size-title` | `--line-heading` | `--weight-strong` | The screen's name |
| Heading | `--font-reading` | `--size-heading` | `--line-heading` | `--weight-strong` | Sections and sheets |
| Body | `--font-text` | `--size-body` | `--line-body` | `--weight-regular` | Everything else |
| Label | `--font-text` | `--size-body` | `--line-label` | `--weight-strong` | Field labels, buttons, and row names |
| Small | `--font-text` | `--size-small` | `--line-body` | `--weight-regular` | Help text and sources. Nothing is smaller |

Only these weights are bundled: Barlow 400 and 600, and Barlow Condensed 500 and 600. Another weight or an italic would be
faked by the browser. New font files need their version and license in
[`third-party.json`](../../tools/repo-tools/third-party.json), which the About screen lists. Set a unit smaller and lighter than its value. Don't set labels in capitals.

## Space, size, and shape

| Token | Use |
|---|---|
| `--space-1` | Between a label and its field |
| `--space-2` | The smallest gap between two controls |
| `--space-3` | Inside messages and rows |
| `--space-4` | The margin on a phone, and panel padding |
| `--space-6` | Between fields, and between sections on a phone |
| `--space-8`, `--space-12` | Between panels, and between columns, on desktop |
| `--target` | The least height and width of anything that can be pressed |
| `--field` | The height of a field and its unit button |
| `--radius-control`, `--radius-panel`, `--radius-plate`, `--radius-sheet` | Corners, which grow with the object |

On a phone the plate stays at the top while the inputs scroll under it. Its warnings scroll away with them, so the plate itself
has a warning icon. While the keyboard is open, "How is this calculated?" on the plate is only the "more" icon, beside the number. From 40 rem wide, on desktop and on a phone in landscape, the inputs are on the left and the results on the
right.

## The scale
The primary result's scale is drawn by [`Scale.tsx`](../../apps/brewtheory/src/features/calculator/Scale.tsx), from positions and
numbers that the core returns. The UI never works out a position.

| Part | Look |
|---|---|
| Liquid | `--wort`, from the low end up to the marker |
| Graduations and numbers | `--on-plate-soft`, under the track |
| Marker | An `--on-plate` needle with a gap of `--plate` around it, because white on the liquid is hard to see |
| Marker beyond an end | An arrowhead at that end, pointing off the scale |
| Untested region | Diagonal lines that cover the track and the liquid |

Without a value, only the marker and the liquid go. Numbers that would touch are left out at an even interval, and both ends always
show. Screen readers skip the scale, so whatever it shows has to be said in words too.

## Components
The shared controls are in [`src/components/`](../../apps/brewtheory/src/components/index.ts). Use them instead of styling a
native control in a feature ([ADR-0010](../adr/0010-ui-components-and-styling.md) Decision 1). To see them all on one page,
run `pnpm --filter brewtheory gallery` and open <http://localhost:4174>.

| Component | Use |
|---|---|
| `Button` | An action in words. `primary` is the one a screen or sheet is for, and `plate` is for the plate |
| `IconButton` | Back and Close, whose icon stands alone |
| `NumberField` | A number with its label, unit, help, and error. It takes the core's error and finds the text itself |
| `UnitButton` | A unit that can be switched. It opens a sheet. `onPlate` is for the plate |
| `NavRow` | A row that opens a screen, such as a calculator on home, or a sheet, such as a license on About |
| `RadioRows` | Picking one of a few, such as a unit or a model. The arrow keys choose too, so a choice never closes the sheet |
| `Choice` | `RadioRows` in a sheet or on a screen, with a line that says what the choice amounts to, and actions such as making it the default |
| `Sheet` | A formula detail or a choice. Its owner decides whether it is open |
| `Message` | A warning or an error, with its icon |

**Clear** is the last thing under the inputs, apart from the last field. The undo message appears under it and is scrolled into view. It has no
timer: it stays until the next edit. Only the calculator needs one so far, so it isn't a shared component
([`ClearInputs.tsx`](../../apps/brewtheory/src/features/calculator/ClearInputs.tsx)).

Every screen starts with [`ScreenHeader`](../../apps/brewtheory/src/navigation/ScreenHeader.tsx), whose buttons wrap under the title when
the text is large, and every sheet opens through
`useSheet`, so that back works the same everywhere ([ADR-0011](../adr/0011-ui-architecture.md)).

**Every screen and state is checked** in [`e2e/screens.spec.ts`](../../apps/brewtheory/e2e/screens.spec.ts) with `expectErgonomic`: the
sizes and spacing of controls, text sizes, contrast, the primary result (which it finds by `data-primary-result`), WCAG 2.2 AA,
cut-off or overlapping text, sideways scrolling, and controls that can't be reached. It covers each test size, both appearances, and 200 %
text. Add a new one there, and a new screen in [`e2e/offline.spec.ts`](../../apps/brewtheory/e2e/offline.spec.ts) too.

## Motion and focus
- A scale's marker and liquid move together, in `--motion-reading`. Hover and press change color in `--motion-press`. Nothing
  else moves.
- The focus ring is 3 px of `--enamel`, 2 px outside the control. `base.css` sets it. On the plate it is `--on-plate`.

## Icons
A small set of our own on a 24 px grid: 2 px lines, round ends, no fills, and the color of the text around them. An icon
accompanies words. Only back, close, more, and the message icons stand alone, and those have an accessible name.

## Voice
BrewTheory talks like a good brewing partner reading a gauge aloud: the number, the unit, then anything you should know. Use
sentence case, with no exclamation marks and no emoji. Use the brewer's word before the lab's. The texts for the core's
errors, warnings, and notes are in [`src/messages/`](../../apps/brewtheory/src/messages/index.ts).

| Instead of | Write |
|---|---|
| Invalid input | Enter a number, like 7.6 |
| Warning: out of range! | Original reading is outside 8 to 22 °Bx, the range this model was tested on. |
| No data | Enter final reading |
| Are you sure you want to clear? | Inputs cleared. Undo |
| Success! Preferences saved | °C is now your unit for temperature |
