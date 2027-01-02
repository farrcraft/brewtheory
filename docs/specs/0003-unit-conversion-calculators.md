---
id: SPEC-0003
title: Unit conversion calculators
status: draft
created: 2027-01-02
updated: 2027-01-02
milestone: M1
depends_on: [SPEC-0001, SPEC-0002]
adrs: [ADR-0003, ADR-0006, ADR-0010]
superseded_by: null
---

# SPEC-0003: Unit conversion calculators

## Summary
The first calculators a brewer can use: type an amount in one unit and read it in the others. They cover volume, weight,
temperature, gravity (SG, °P, °Bx), and color (SRM, EBC, °L). The conversions themselves are
[SPEC-0001](0001-units-scales-and-preferences.md)'s, and the screens behave as
[SPEC-0002](0002-calculator-shell-and-brew-day-ergonomics.md) says. This spec defines only what those two leave to each
calculator: the fields, which result comes first, the scales, and the texts.

## Problem / motivation
- Recipes, maltsters' sheets, and instruments use different units. A brewer who reads "5 gal", "12 °P", or "EBC 20" and
  thinks in other units needs the answer at once, without a web search.
- It is the first group in the [M1 cut](../vision.md#m1-the-calculator-cut), because every other calculator builds on the
  same conversions. Until it ships, a release build's home screen has no calculators at all.
- A converter has one problem that other calculators don't. Its input and its result are the same quantity, so if both
  used the brewer's preferred unit, as SPEC-0001 says by default, the result would repeat the input. This spec settles what the
  result shows instead (R-4 to R-6).

## Goals
- A brewer types one number and sees it in every other unit that the field offers, with the most useful one large.
- Whatever unit the input is in, no result repeats it.
- The formula detail shows the factor or formula and its source for every conversion, exact ones included.

## Later
Each item is also in the [backlog](../roadmap/backlog.md#from-spec-0003).
- **Converting between size classes**, such as 1 lb to grams or 1 gal to fl oz. SPEC-0001 R-2 keeps batch and bottle
  volumes apart, and grain and hop weights (Q1).
- **Converters for pressure, carbonation, and temperature change.** SPEC-0001 supports their units, but the M1 cut doesn't
  list them. The calculators that use these quantities can already switch their units.

## Not doing
- **A swap button.** Switching the input's unit already turns the conversion around (R-5).
- **Typing into either side.** Every calculator has inputs and results (SPEC-0002 R-7). A result that is also a field would
  be an exception to learn, and it would be unclear which number the brewer entered.
- **A general converter** for lengths, areas, and other units that brewing calculations don't use.

## Users & scenarios
- **As an** all-grain hobbyist in the US, **I want** to read a European recipe's litres, kilograms, and EBC in my units,
  **so that** I can brew it with my equipment.
- **As a** technical tinkerer, **I want** to see the formula and source behind SG to °P, **so that** I can compare it with
  the tables I use.
- **As a** mead or wine maker, **I want** to turn a must's Brix into SG, **so that** I can follow a recipe written in either.
- **Scenario: a US recipe in a metric kitchen.** The brewer opens "Batch volume". The field is in L, so they switch it to gal
  and type 5. The large result reads 18.93 L. Next time, after a restart, the field shows the same volume as 18.93 L, and the
  result reads 5.00 gal.
- **Scenario: a honey must.** A mead maker whose gravity unit is °Bx opens "Gravity" and types 24. The result reads
  1.101 SG, with 24.0 °P below it. At the end of fermentation they switch the field to SG and type 0.996. The result reads
  −1.0 °Bx, with a warning that the value is outside the tested range. The formula detail explains why it is negative.

## Requirements

### The calculators
- **R-1** The app MUST offer the seven calculators in the [table](#calculators), in that order, in the **Unit conversion**
  group.
- **R-2** Each calculator MUST have exactly one input, with the label, help text, and quantity kind in the table. It is
  required and starts empty.
- **R-3** The input MUST start in the brewer's preferred unit for its kind, and the brewer can switch it (SPEC-0001 R-18).

### Which results show
- **R-4** The results MUST be the input's quantity in **every other unit of its kind**, one result for each unit. The
  input's own unit MUST NOT be among them. Each result is labeled with its unit's full name
  ([table](#results-and-scales)).
- **R-5** The **primary result** MUST be in the brewer's preferred unit for the kind, unless the input is in that unit. Then
  it is in the input unit's [counterpart](#counterparts). The other results are secondary, in SPEC-0001's order of units.
- **R-6** When the input's unit changes, by a switch or a changed preference, the results MUST follow R-4 and R-5 at once.
- **R-7** A result MUST NOT offer a unit switch, because its other units are already on the screen (Q2).
- **R-8** Before a value is entered, the results and the scale MUST already be those for the input's current unit, in their empty
  state (SPEC-0002 R-10, R-41).

### Formula detail
- **R-9** Every result's formula detail MUST show the conversion from the input's unit to the result's unit, as in
  [formulas](#formulas), with its source. This includes exact conversions, which today say only that they are exact.
- **R-10** An exact conversion MUST say that it is exact. It has no model name and no validated range. Gravity and color
  conversions show the model name, validated range, and notes that SPEC-0001 R-9 gives them.

### Warnings
- **R-11** The only warnings are SPEC-0001's (R-12), for gravity and °L. Both ends of a validated range count as inside it:
  1.000 SG, 0 °P, and 30 °P MUST NOT warn.
- **R-12** A color below 0.6 °L MUST carry a warning on its °L result, which states the validated range (0.6 °L or more).

## Domain rules & calculations
No new formulas. Conversions, tolerances, limits, and display precision are
[SPEC-0001's](0001-units-scales-and-preferences.md#domain-rules--calculations). No result has competing models (SPEC-0002
R-17).

### Calculators
| Name | Description | Input label | Help text | Quantity kind |
|---|---|---|---|---|
| Batch volume | Convert litres and US gallons. | Volume | None | Volume, large |
| Bottle and sample volume | Convert millilitres, litres, and US fluid ounces. | Volume | None | Volume, small |
| Grain and extract weight | Convert kilograms and pounds, for grain, extract, honey, or fruit. | Weight | None | Mass, large |
| Hop and sugar weight | Convert grams and ounces. | Weight | None | Mass, small |
| Temperature | Convert Celsius and Fahrenheit. | Temperature | A temperature, not a rise or a drop. | Temperature |
| Gravity | Convert specific gravity, Plato, and Brix. | Gravity | A hydrometer reading. Brix from a refractometer needs a correction first. | Gravity |
| Color | Convert SRM, EBC, and Lovibond. | Color | Beer is measured in SRM or EBC, and malt often in °L. | Color |

The first four names are those of the same quantities on the Units screen, so a brewer meets one name for each.

### Counterparts
Used when the input is in the preferred unit (R-5).

| Input in | Primary result in | Secondary results in |
|---|---|---|
| L (batch) | gal | |
| gal | L | |
| mL | fl oz | L |
| L (bottle and sample) | fl oz | mL |
| fl oz | mL | L |
| kg | lb | |
| lb | kg | |
| g | oz | |
| oz | g | |
| °C | °F | |
| °F | °C | |
| SG | °P | °Bx |
| °P | SG | °Bx |
| °Bx | SG | °P |
| SRM | EBC | °L |
| EBC | SRM | °L |
| °L | SRM | EBC |

When the input isn't in the preferred unit, the preferred unit comes first. With EBC preferred and a malt entered in °L, for
example, the primary result is in EBC and SRM is secondary.

### Results and scales
Each scale has 4, 6, or 8 steps, so that it can leave out numbers evenly on a small screen. The ends are display choices,
not limits (SPEC-0002 § Domain rules). Scales for one kind cover about the same range in each unit.

| Kind | Result label | Ends | Numbered every | Why these ends |
|---|---|---|---|---|
| Volume, large | Litres | 0–60 L | 10 | From a 1 gal (4 L) mead to a double batch of beer, with its kettle volume |
| | US gallons | 0–16 gal | 4 | |
| Volume, small | Millilitres | 0–2000 mL | 500 | Hydrometer samples, beer and wine bottles, growlers, and most yeast starters |
| | Litres | 0–2 L | 0.5 | |
| | US fluid ounces | 0–64 fl oz | 16 | |
| Mass, large | Kilograms | 0–12 kg | 2 | The grain for a strong beer, or the honey for a 5 gal sweet mead |
| | Pounds | 0–24 lb | 4 | |
| Mass, small | Grams | 0–200 g | 50 | One hop addition up to a batch's priming sugar |
| | Ounces | 0–8 oz | 2 | |
| Temperature | Degrees Celsius | −20–100 °C | 20 | From a freezer, through cold crash, fermentation, and mash, to boiling |
| | Degrees Fahrenheit | 0–240 °F | 40 | |
| Gravity | Specific gravity | 0.980–1.140 SG | 0.020 | From a bone-dry wine or mead to a very strong must. Both limits of the tested range show |
| | Degrees Plato | −5–35 °P | 5 | |
| | Degrees Brix | −5–35 °Bx | 5 | |
| Color | SRM | 0–40 SRM | 10 | From the palest to the darkest beers. Roasted malts are beyond the end |
| | EBC | 0–80 EBC | 20 | |
| | Degrees Lovibond | 0–30 °L | 5 | |

The gravity scales mark the parts outside 1.000–1.129 SG (0–30 °P) as untested (SPEC-0002 R-40). The °L scale marks the
part below 0.6 °L. An SRM or EBC result converted from °L marks the same small part, in its own unit.

### Formulas
The formula detail shows these, in the direction of the conversion on the screen. Sources are in
[SPEC-0001](0001-units-scales-and-preferences.md#sources), and exact factors come from NIST SP 811, Appendix B.

| Conversion | Formula | Kind |
|---|---|---|
| gal ↔ L | L = gal × 3.785411784 | exact |
| fl oz ↔ mL | mL = fl oz × 29.5735295625 | exact |
| fl oz ↔ L | L = fl oz × 0.0295735295625 | exact |
| mL ↔ L | L = mL ÷ 1000 | exact |
| lb ↔ kg | kg = lb × 0.45359237 | exact |
| oz ↔ g | g = oz × 28.349523125 | exact |
| °C ↔ °F | °F = °C × 9/5 + 32 | exact |
| SG → °P, °Bx | °P = −613.9427 + 1102.9079·SG − 622.5576·SG² + 133.5892·SG³ | model [S2] |
| °P, °Bx → SG | The SG at which the formula above gives this °P. It is solved numerically | model [S2] |
| °P ↔ °Bx | °Bx = °P | model [S4] |
| SRM ↔ EBC | EBC = SRM × 25 ÷ 12.7 | definition [S5, S6] |
| SRM ↔ °L | SRM = 1.3546 × °L − 0.76 | model [S7] |
| EBC ↔ °L | EBC = (1.3546 × °L − 0.76) × 25 ÷ 12.7 | model [S5–S7] |

The reverse of a linear formula is written out the other way: gal = L ÷ 3.785411784.

### Warnings and errors
There are no codes or messages beyond SPEC-0001's and SPEC-0002's. Errors are the physical limits in SPEC-0001's unit table.

## Acceptance criteria
AC-1 to AC-8 are golden tests of the calculators' results as displayed, in a US locale. The rest are core, component, and E2E
tests.

**Worked examples**
- **AC-1** Batch volume: given 5 gal, then the result is 18.93 L. Given 20 L, then 5.28 gal.
- **AC-2** Bottle and sample volume: given 12 fl oz with either system's defaults, then the primary result is 355 mL and the
  secondary 0.35 L. Given 750 mL, then 25.4 fl oz and 0.75 L.
- **AC-3** Grain and extract weight: given 10 lb, then 4.54 kg. Given 5 kg, then 11.02 lb.
- **AC-4** Hop and sugar weight: given 1 oz, then 28.3 g. Given 50 g, then 1.76 oz.
- **AC-5** Temperature: given 152 °F, then 66.7 °C. Given 20 °C, then 68.0 °F. Given −1 °C, then 30.2 °F.
- **AC-6** Gravity: with SG preferred, given 1.048 SG, then 11.9 °P, and 11.9 °Bx as secondary. Given 12 °P, then 1.048 SG and
  12.0 °Bx.
- **AC-7** Gravity, for a honey must: with °Bx preferred, given 24 °Bx, then 1.101 SG and 24.0 °P. Given 0.996 SG, then
  −1.0 °Bx and −1.0 °P, each with the warning about the tested range.
- **AC-8** Color: with SRM preferred, given 10 SRM, then 20 EBC and 7.9 °L. Given 10 °L, then 12.8 SRM and 25 EBC. With EBC
  preferred, given 10 °L, then the primary result is 25 EBC and the secondary 12.8 SRM.

**Results**
- **AC-9** Given a release build, then the home screen's Unit conversion group lists the seven calculators in the table's
  order, with their descriptions.
- **AC-10** For every calculator, every input unit, and every preferred unit of its kind, a table-driven test confirms that
  the results are all the kind's other units, once each, with the primary result that R-5 gives.
- **AC-11** Given 20 L in Batch volume, when the brewer switches the field to gal, then it shows 5.28 gal, the primary result
  becomes 20.00 L, and the scale becomes the one for litres.
- **AC-12** Given an empty calculator, then its results ask for the input by its label, and the primary result's scale shows with
  no marker. When the input's unit is switched, the results and the scale follow.
- **AC-13** Given a metric brewer who entered 5 gal, when the app restarts, then the field shows 18.93 L and the result 5.00 gal.
- **AC-14** Given a value in Gravity, when the brewer changes the preferred gravity unit on the Units screen and returns, then the
  field and the results follow R-3 to R-5 for the same gravity.
- **AC-15** No result in these calculators has a unit switch.

**Scales, details, and warnings**
- **AC-16** Every result unit has the scale in the table, with its ends, its numbers, and its untested parts.
- **AC-17** For every pair of units in a kind, the formula detail shows the formula in the direction on the screen and its source.
  An exact conversion says that it is exact.
- **AC-18** Given 1.000 SG, 0 °P, or 30 °P, then no result has a warning. Given 1.130 SG or 30.1 °P, then each has one.
- **AC-19** Given 0 SRM, then the °L result is 0.6 °L with a warning that states the range, and the EBC result has no warning.
- **AC-20** Given −1 L, −300 °C, 1.350 SG, or 0.3 °L, then the field shows the limit in its unit, and no result has a value.
- **AC-21** The seven screens pass SPEC-0002's ergonomics and offline checks (AC-19 to AC-23, AC-28, and AC-29 there), and the
  native smoke test (AC-34 there) opens at least one of them.

## UX notes
- Most conversions have one result, so the screen is a large number, its scale, and one field. Gravity, color, and bottle volume
  add one secondary result.
- Switching the field's unit converts the number in it (SPEC-0001 R-18). A brewer who types 5 before switching L to gal gets
  1.32, not 5, and has to type it again. That is the rule on every screen, so it isn't changed here.

## Data & interoperability
Each calculator's input is stored as SPEC-0002 R-33 says. Nothing else is stored, imported, or exported. The result labels and
formulas come from the core with the rest of each calculator's definition (SPEC-0002 R-31).

## Open questions
All answered by the owner on 2027-01-02, as recommended.

- [x] **Q1: Seven calculators, or five?** The M1 cut lists volume and mass once each. SPEC-0001 R-2 gives each of them two size
      classes, with their own units and preferences. **Recommended: seven.** It follows the accepted rules, each screen stays
      short, and each scale can suit its values. The cost is that no screen converts 1 lb to grams (Later). With one "Volume"
      and one "Weight", every unit would be on one screen. But that needs a change to SPEC-0001, no scale would suit both hops and
      grain, and fixed precision would show 1 mL as 0.00 gal.
      **Answer:** seven.
- [x] **Q2: Results that follow the input's unit.** R-4 to R-7 mean that the input's unit decides the results, and that a result has
      no unit switch. SPEC-0001 R-18 asks for a switch on every output, so this needs an exception there. **Recommended: as drafted.** The alternative is a fixed list, with every unit always shown. It needs no
      exception, but one result would always repeat the input, and for many brewers it would be the large one.
      **Answer:** as drafted. SPEC-0001 R-18 now has the exception.
- [x] **Q3: Scale ends.** Are the ends in the [table](#results-and-scales) right for how you brew? They are judgments, not
      sourced values. The ones to look at are batch volume (60 L / 16 gal) and color, where roasted malts are off the scale.
      **Answer:** as drafted.

## Changelog
- 2027-01-02: created (draft)
- 2027-01-02: recorded the owner's answers to Q1 to Q3, as recommended
