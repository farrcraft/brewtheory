---
id: SPEC-0001
title: Units, scales, and unit preferences
status: implemented
created: 2026-12-15
updated: 2027-01-02
milestone: M1
depends_on: []
adrs: [ADR-0002, ADR-0003]
superseded_by: null
---

# SPEC-0001: Units, scales, and unit preferences

## Summary
Every number BrewTheory shows or accepts has a unit. This spec defines the units and brewing scales that M1 supports,
how values convert between them, how they are displayed, and how the brewer picks the units they see. Every M1
calculator ([SPEC-0002](../roadmap/M1-calculators.md#specs) to SPEC-0006) builds on it, so a brewer who works in
gallons and °F, or in litres and °C, or in °Plato and EBC, gets the same numbers on every screen.

## Problem / motivation
- Brewers mix unit systems all the time: a US brewer may read gravity in °Plato from a European recipe, and a winemaker
  reads Brix. Converting by hand, or with a dozen web calculators that disagree, is a common source of brew-day mistakes.
- Vision principle 7: **metric and US units are equals.** The user sets a default and can override the unit of any
  individual value, and every common gravity and color scale works as both an input and an output.
- The legacy attempts stored units as loose attributes (EAV) and never built conversions
  ([inventory lesson 3](../inventory/README.md#cross-cutting-lessons)). [ADR-0003](../adr/0003-rust-core-conventions.md)
  already decides *how* (typed quantities in Rust, conversion and formatting in the core). This spec decides *what*: which
  units, how accurate, how displayed, and what the brewer controls.

## Goals
- One set of supported units and scales for every quantity that M1 calculators use.
- Conversions that are exact where units are defined exactly, and accurate to a stated tolerance where they are empirical.
- Consistent display: the same value is shown with the same unit, precision, and label everywhere.
- A brewer can choose metric or US as their default, override the unit for each kind of quantity, and switch the unit of
  any single value, and their choices survive restarts.

**Scope boundaries.** Units that only one calculator uses, such as pitch-rate units (million cells per mL per °P) or
bottle counts, are defined in that calculator's spec, following the rules here. Converting a *refractometer's* Brix
reading (wort correction factor, alcohol correction) is a calculation in SPEC-0004; this spec covers Brix only as a
dissolved-sugar scale.

## Later
Each item is also in the [backlog](../roadmap/backlog.md#from-spec-0001).
- **Imperial (UK) units** (imperial gallon, pint, fluid ounce), as extra units or a third unit system (owner, Q3).
- **Kitchen units** (tsp, tbsp, cup), mainly for priming sugar. A cup of sugar depends on the sugar's bulk density, so
  this belongs with SPEC-0005's priming calculator (owner, Q3).
- **Compound display**, such as "2 lb 3 oz" or "1 gal 2 qt". M1 shows one unit per value.
- **User-adjustable display precision.** M1 uses fixed per-unit precision.
- **Translated unit labels**, with the rest of localization. M1 is English only; only the decimal separator follows the
  device locale (R-23).

## Not doing
- **Gravity points (GU) as a display unit.** They are SG in another notation (1.050 is 50 points), so a separate unit adds
  a choice without adding information. The core may still use them internally.

## Users & scenarios
- **As an** all-grain hobbyist in the US, **I want** every calculator to start in gallons, pounds, ounces, °F, and SG,
  **so that** I can type readings straight from my equipment.
- **As a** technical tinkerer, **I want** gravity in °Plato and color in EBC while everything else stays US,
  **so that** the numbers match the papers and the European recipes I read.
- **As a** newer brewer, **I want** the app to pick sensible units for my region the first time I open it,
  **so that** I don't have to configure anything before I get an answer.
- **As a** mead or wine maker, **I want** Brix as my gravity scale, **so that** the numbers match my must readings.
- **Scenario: one-off unit switch.** A metric brewer follows a US recipe that says "5 gal". In the batch volume field they
  switch the unit to gal and type 5. The field reads "5 gal", the result is right, and their default (L) is unchanged for
  other fields. Switching the field back to L shows 18.93 L.

## Requirements

### Supported quantities and units
- **R-1** The system MUST support the quantity kinds and units in the [unit table](#supported-units), as both inputs and
  outputs.
- **R-2** Volume and mass MUST each have two *size classes*: **large** (batch, kettle, and fermenter volumes; grain and
  extract masses) and **small** (bottle and sample volumes; hop and priming-sugar masses). A calculator's spec assigns each
  of its fields a quantity kind and, for volume and mass, a size class.
- **R-3** Unit labels MUST be unambiguous: "fl oz" is volume and "oz" is mass; "gal" is always the US gallon.
- **R-4** Absolute temperatures and temperature differences MUST be distinct quantity kinds. A difference converts without
  an offset (a rise of 5 °C is a rise of 9 °F). M1 calculators that take a temperature change use the difference kind.
- **R-5** Pressures in M1 MUST be **gauge** pressures (relative to the surrounding atmosphere), because that is what a
  regulator shows, and their labels MUST say so where a calculator could be ambiguous. Absolute pressure, if a calculation
  needs it, is internal.

### Conversion
- **R-6** Conversions between units of the same kind MUST follow the [domain rules](#domain-rules--calculations): exact
  factors for defined units, and the stated reference and tolerance for empirical scales.
- **R-7** Converting a value from one unit to another and back MUST return the original value within 1 part in 10⁹ for
  linear units, and within the tolerance in the domain rules for non-linear scales. Repeated switching MUST NOT drift.
- **R-8** Values MUST be kept at full precision internally. Rounding happens only for display ([ADR-0003](../adr/0003-rust-core-conventions.md)
  Decision 2), so switching a field's unit never compounds rounding.
- **R-9** Each non-linear conversion (gravity and color scales, CO₂ units) MUST expose its source and validity range, so
  [SPEC-0002](../roadmap/M1-calculators.md#specs)'s formula detail can show them.

### Validation
- **R-10** An input that isn't a finite number MUST be rejected with an error that names the field, and no result is shown
  for it.
- **R-11** An input outside the physical limits in the [unit table](#supported-units) (for example, a negative volume or a
  temperature below absolute zero) MUST be rejected with an error that states the limit in the field's current unit.
- **R-12** A value inside physical limits but outside a conversion's validated range MUST convert, and the result MUST carry
  a warning that states the validated range (ADR-0003 Decision 3, "warnings are not errors").

### Display
- **R-13** Every displayed value MUST be rounded to its unit's display precision (see the [unit table](#supported-units)),
  to the nearest value, with trailing zeros kept (1.050, not 1.05) and no "-0".
- **R-14** Every displayed value MUST show its unit label, except where the field's label already includes it.
- **R-15** The same value in the same unit MUST be formatted identically on every screen. Formatting is owned by the core
  ([ADR-0003](../adr/0003-rust-core-conventions.md) Decision 1); the UI never rounds or converts.
- **R-23** Displayed numbers MUST use the **device locale's decimal separator** ("1.050" in the US, "1,050" in Germany), with
  no thousands grouping. Input MUST accept both "." and "," as the decimal separator in every locale; because there is no
  grouping, "1,050" always means 1.050 (owner, Q5).

### Preferences
- **R-16** The user MUST be able to choose a **default unit system**: Metric or US. The system sets the unit for every
  quantity kind and size class, per the [default units](#default-units) table.
- **R-17** The user MUST be able to **override the unit for any quantity kind** (and size class), e.g. US system but gravity
  in °P and color in EBC. An override survives a change of default system. The user can clear one override, or reset all
  of them.
- **R-18** On any input or output field, the user MUST be able to **switch that field's unit** for the current calculation.
  Switching converts the displayed value (the physical quantity stays the same); it doesn't reinterpret the number.
  A per-field switch lasts for the current calculation, isn't saved, and doesn't change the user's preferences. Next to a
  switched field, the user MUST be offered a one-step action to make that unit the default for its quantity kind (R-17)
  (owner, Q4). Exception: a unit converter's results have no switch, because they already show every other unit
  ([SPEC-0003](0003-unit-conversion-calculators.md) R-7).
- **R-19** When the user changes a preference, every open calculator MUST redisplay its inputs and results in the new units
  without losing or changing the underlying values.
- **R-20** On first launch, the default system SHOULD follow the device's region: **US** for the United States (and its
  territories), **Metric** everywhere else. If the region can't be read, the default is Metric.
- **R-21** Preferences MUST persist on the device across restarts, with no network and no account. If stored preferences
  are missing, unreadable, or from an unknown version, the app MUST start with defaults (R-20), keep working, and not crash.
- **R-22** Unit preferences, and the calculator state that [SPEC-0002](0002-calculator-shell-and-brew-day-ergonomics.md)
  R-33 lists (each calculator's last inputs and the brewer's default models), MUST be the only data M1 stores. Nothing is
  sent off the device (vision principle 5).

## Domain rules & calculations

### Supported units
Unit codes follow [BeerJSON 1.0](https://github.com/beerjson/beerjson) unit identifiers where BeerJSON has one
(see [Data & interoperability](#data--interoperability)). "Precision" is decimal places shown (R-13).

| Kind | Units (precision) | Physical limits (input) |
|---|---|---|
| Volume, large | L (2), gal (2) | ≥ 0 |
| Volume, small | mL (0), L (2), fl oz (1) | ≥ 0 |
| Mass, large | kg (2), lb (2) | ≥ 0 |
| Mass, small | g (1), oz (2) | ≥ 0 |
| Temperature | °C (1), °F (1) | ≥ absolute zero (−273.15 °C) |
| Temperature difference | °C (1), °F (1) | any finite value |
| Time | min (0), h (2), days (1) | ≥ 0 |
| Volume rate (boil-off) | L/h (2), gal/h (2) | ≥ 0 |
| Pressure (gauge) | kPa (0), bar (2), psi (1) | ≥ 0 in M1 |
| Gravity | SG (3), °P (1), °Bx (1) | 0.950–1.300 SG, or the equivalent |
| Color | SRM (1), EBC (0), °L (1) | ≥ 0 SRM; °L ≥ 0.6 (see color rules) |
| Carbonation | vol (2), g/L (1) | ≥ 0 |
| Percentage (ABV, attenuation, …) | % (1) | 0–100, unless a calculator's spec says otherwise |

The precisions and the gravity limits were confirmed by the owner (Q1). The gravity limits are deliberately wide, so that
dry wines and very strong meads and dessert-wine musts are accepted (with a warning outside 0–30 °P).

### Default units

| Kind | Metric | US |
|---|---|---|
| Volume, large | L | gal |
| Volume, small | mL | fl oz |
| Mass, large | kg | lb |
| Mass, small | g | oz |
| Temperature, temperature difference | °C | °F |
| Volume rate | L/h | gal/h |
| Pressure | bar | psi |
| Gravity | SG | SG |
| Color | EBC | SRM |
| Carbonation | vol | vol |
| Time, percentage | same in both | |

Gravity and carbonation don't follow the unit system: SG and volumes of CO₂ are the common scales in both. Brewers who
prefer °P, °Bx, or g/L override them (R-17). These defaults were confirmed by the owner (Q2).

### Linear conversions (exact by definition)
Sources: the 1959 international yard and pound agreement and the US customary definitions, as tabulated in
NIST Special Publication 811 (Guide for the Use of the SI), Appendix B.

| Conversion | Exact factor |
|---|---|
| US gallon | 3.785411784 L (231 in³) |
| US fluid ounce | 1/128 US gal = 29.5735295625 mL |
| pound (avoirdupois) | 0.45359237 kg |
| ounce (avoirdupois) | 1/16 lb = 28.349523125 g |
| psi | 6.894757293168… kPa (1 lbf/in², from the exact pound and inch definitions and standard gravity 9.80665 m/s²) |
| bar | 100 kPa |
| °F ↔ °C | °F = °C × 9/5 + 32 (absolute); Δ°F = Δ°C × 9/5 (difference) |

### Gravity: SG, °Plato, °Brix
- **Reference table:** °Plato is percent extract by mass (g of sucrose-equivalent extract per 100 g of solution), defined
  by the **ASBC tables**: American Society of Brewing Chemists, *Tables Related to Determinations on Wort, Beer, and
  Brewing Sugars and Syrups*, Table 1 "Extract in wort and beer" (St. Paul, MN, 2004). They are the ASBC's version of
  Domke, Harting & Plato, *Die Dichte, Ausdehnung und Kapillarität von Lösungen reinen Rohrzuckers in Wasser*,
  Wissenschaftliche Abhandlungen der Kaiserlichen Normal-Aichungs-Kommission (1900) [S1, S2].
- **SG basis:** "SG" in these conversions is **apparent specific gravity at 20 °C/20 °C** (weighed in air), the basis of
  both the ASBC and NBS tables [S1, S3]. Correcting a hydrometer read at another temperature is SPEC-0004's calculation.
- **Golden-test table:** the ASBC tables are copyrighted, so the golden tests use the public-domain **NBS sucrose table**,
  Bates et al., NBS Circular C440 (1942), Table 114, "Brix, apparent density, apparent specific gravity, and grams of
  sucrose per 100 ml of sugar solutions", apparent specific gravity 20°/20 °C [S3]. It comes from the same lineage of
  sucrose density measurements, and the Brix and Plato values for one SG differ by less than ±0.0005, and by at most
  about 0.002 near 0 [S4], far inside the tolerance below.
- **Behavior:** SG ↔ °P conversion MUST agree with the golden-test table to within **±0.05 °P** from 0 to 30 °P
  (SG 1.00000 to 1.12913 in Table 114), and round trips MUST agree within 1 × 10⁻⁶ SG (R-7). Which fit or interpolation
  achieves this is an implementation choice, and it MUST have a citable source
  ([ADR-0003](../adr/0003-rust-core-conventions.md) Decision 4). Checked against Table 114 (2026-12-15):
  - Buhl's third-order fit to the ASBC tables, °P = −613.9427 + 1102.9079·SG − 622.5576·SG² + 133.5892·SG³ [S2, eq. 41],
    is within 0.026 °P from 0 to 30 °Bx, although it was fitted only up to SG 1.083 (about 20 °P).
  - The widely copied cubic °P = −616.868 + 1111.14·SG − 630.272·SG² + 135.997·SG³ is within 0.025 °P, but no primary
    source for it was found, so it isn't eligible.
  - Other cited candidates: Cutaia, Reid & Speers (2009), an eighth-order fit with RMSE under 3.6 × 10⁻⁴ °P against the
    ASBC tables [S2]; and interpolation of Table 114 itself.
- **Validity:** outside 0–30 °P (SG below about 1.000 or above about 1.129) the conversion still runs, with a warning (R-12).
  Below SG 1.000, as in a finished beer or wine, °P is negative; that is "apparent extract" and is shown with the warning.
- **Brix:** °Brix measures dissolved sucrose by mass, as °P does. For density-based (hydrometer) values, M1 treats
  **°Bx as numerically equal to °P**: "Plato and Brix are, for all but the most exacting applications, the same" [S4], and
  the difference is below the precision of brewing instruments and below M1's 0.1 °Bx display precision. A
  refractometer's Brix reading is *not* this: converting it needs SPEC-0004's correction.

### Color: SRM, EBC, °Lovibond
- **Definitions:** both scales measure absorbance at 430 nm of a turbidity-free sample. **SRM** is 10 × A₄₃₀ in a ½-inch
  (12.7 mm) cell, which is 12.7 × A₄₃₀ in a 1 cm cell: ASBC Methods of Analysis, Beer-10, Part A "Spectrophotometric Color
  Method" [S5]. **EBC** is 25 × A₄₃₀ in a 1 cm cell: Analytica-EBC method 9.6 "Colour of Beer: Spectrophotometric Method"
  (with 8.5 for wort) and MEBAK method B-400.03.110 [S6].
- **SRM ↔ EBC:** **EBC = SRM × 25 / 12.7** (≈ 1.9685), the factor that follows exactly from the two definitions (owner,
  Q7). Brewing references often round it to 1.97; the difference is 0.08 %, under 0.1 EBC below 125 EBC, and the formula
  detail SHOULD mention the rounded value.
- **SRM ↔ °L:** SRM = 1.3546 × °L − 0.76, and its inverse °L = (SRM + 0.76) / 1.3546. It is the relationship used across
  brewing software. The only stated origin is Wikipedia's "Standard Reference Method" article: a "comparison of EBC and
  Lovibond data published by modern maltsters", with no citation [S7]. No primary source was found. It matches the
  maltster convention °L = 0.375 × EBC + 0.56 once SRM = EBC / 1.97 is substituted (1 / 1.3546 / 1.97 ≈ 0.3747 and
  0.76 / 1.3546 ≈ 0.561), so it is a consistent convention rather than one author's fit. M1 keeps it, cited to [S7] as a secondary source (owner, Q8),
  and the formula detail MUST say that the primary source is unknown and that the fit worsens for dark colors.
- **Validity:** the °L relationship gives a negative SRM below about 0.56 °L, so °L inputs below 0.6 are rejected (R-11).
  It fits pale colors best ("10 °L ~ 12.7 SRM") and worsens for darker beers and worts [S7]. °Lovibond is a malt color
  scale; showing a *beer's* color in °L is an approximation and SHOULD carry a note in the formula detail.

### Carbonation: volumes and g/L
- **Definition:** one **volume** of CO₂ is the volume the dissolved gas would occupy at **0 °C and 101.325 kPa** (STP),
  per volume of beer [S8].
- **Factor:** g/L = vol × ρ(CO₂ at STP). The measured (real-gas) density of CO₂ at 273.15 K and 1 atm is
  **1.9768 kg/m³** (NIST Chemistry WebBook, SRD 69, from the Span & Wagner equation of state, uncertainty 0.03–0.05 %)
  [S9], so **g/L = vol × 1.9768** (owner, Q9). The other common factor, **1.96**, is the ideal-gas value
  (44.0095 g/mol ÷ 22.414 L/mol = 1.9635), used for example by UF/IFAS [S8]; "about 2" is a rule of thumb. They differ by
  0.9 %, and the formula detail SHOULD say that many guides use 1.96.

### Sources
- **[S1]** American Society of Brewing Chemists. *Tables Related to Determinations on Wort, Beer, and Brewing Sugars and
  Syrups*, Table 1 "Extract in wort and beer". St. Paul, MN: ASBC, 2004.
- **[S2]** Buhl, J. "Physical Equations Relating Extract and Relative Density." *Journal of the American Society of Brewing
  Chemists* (2023), [doi:10.1080/03610470.2023.2267947](https://doi.org/10.1080/03610470.2023.2267947); pre-print v1.7
  (2024-01-05) at [osf.io/9wfym](https://osf.io/9wfym/). Reviews the published fits (Robbins 1975, Siebert 1980,
  Lincoln 1987, Cutaia et al. 2009) and cites Domke, Harting & Plato (1900).
- **[S3]** Bates, F. J., and associates. *Polarimetry, Saccharimetry and the Sugars*. NBS Circular C440, 1942, Table 114,
  pp. 632–643 ([archive.org](https://archive.org/details/circularofbureau440bate/page/632)).
- **[S4]** Wikipedia, "Brix" (revision 1366665179, 2026-07-29), section "Specific gravity"
  ([link](https://en.wikipedia.org/w/index.php?title=Brix&oldid=1366665179)). Secondary.
- **[S5]** ASBC Methods of Analysis, Beer-10 "Color", Part A "Spectrophotometric Color Method"
  ([doi:10.1094/ASBCMethod-Beer10](https://doi.org/10.1094/ASBCMethod-Beer10)).
- **[S6]** Analytica-EBC, method 9.6 "Colour of Beer: Spectrophotometric Method (IM)" and 8.5 (wort); MEBAK
  B-400.03.110 "Color of Wort and Beer – Spectrophotometric Method" (2023).
- **[S7]** Wikipedia, "Standard Reference Method" (revision 1352701504, 2026-05-05)
  ([link](https://en.wikipedia.org/w/index.php?title=Standard_Reference_Method&oldid=1352701504)). Secondary; the
  1.3546 relationship is uncited there.
- **[S8]** "A Guide to Carbonating Beverages at Small Scale" (FSHN20-34/FS379), UF/IFAS Extension
  ([ask.ifas.ufl.edu/publication/FS379](https://ask.ifas.ufl.edu/publication/FS379)). Secondary; its STP definition and
  1.96 g/L factor were read from search excerpts, and the page couldn't be fetched in full.
- **[S9]** NIST Chemistry WebBook, SRD 69, "Thermophysical Properties of Fluid Systems": carbon dioxide, isothermal
  properties at 273.15 K
  ([query](https://webbook.nist.gov/cgi/fluid.cgi?Action=Load&ID=C124389&Type=IsoTherm&Digits=5&PLow=1&PHigh=1&PInc=1&T=273.15&RefState=DEF&TUnit=K&PUnit=atm&DUnit=kg%2Fm3&HUnit=kJ%2Fmol&WUnit=m%2Fs&VisUnit=uPa*s&STUnit=N%2Fm)).

## Acceptance criteria
Linear and empirical conversions are verified by core unit tests (golden and property tests); preference behavior by UI
and E2E tests against the mock command layer.

**Conversions**
- **AC-1** Given 5 gal, when converted to L, then the result is 18.92705892 L (± 10⁻⁹ relative), displayed as "18.93 L".
- **AC-2** Given 1 lb, when converted to g, then the result is 453.59237 g (± 10⁻⁹ relative); given 1 oz, 28.349523125 g.
- **AC-3** Given 12 fl oz, when converted to mL, then the result is 354.88 mL (± 0.01), displayed as "355 mL".
- **AC-4** Given 30 psi, when converted to kPa and bar, then the results are 206.84 kPa and 2.07 bar (± 0.01).
- **AC-5** Given 152 °F, when converted to °C, then the result is 66.7 °C (66.666… ± 10⁻⁹); given −40 °C, −40 °F.
- **AC-6** Given a temperature *difference* of 5 °C, when converted to °F, then the result is a difference of 9 °F
  (no 32° offset).
- **AC-7** For every linear unit pair in the unit table, a property test confirms that converting any value in the
  physical range there and back returns it within 1 part in 10⁹.
- **AC-8** For each point of NBS C440 Table 114 from 0 to 30 °Bx [S3] (golden test, with the table cited), SG → °P agrees
  within ±0.05 °P.
- **AC-9** A property test confirms that SG → °P → SG round trips within 1 × 10⁻⁶ SG for every SG from 0.950 to 1.300.
- **AC-10** Given 12.0 °P, when converted to °Bx, then the result is 12.0 °Bx; and SG → °Bx equals SG → °P.
- **AC-11** Given 10 SRM, when converted to EBC, then the result is 19.68503937 EBC (250 / 12.7, ± 10⁻⁹ relative),
  displayed "20 EBC"; and EBC → SRM is the exact inverse.
- **AC-12** Given 10 °L, when converted to SRM, then the result is 12.786 SRM (± 0.001); and the inverse round trips
  within 10⁻⁹.
- **AC-13** Given 2.5 vol of CO₂, when converted to g/L, then the result is 4.942 g/L (± 10⁻⁹ relative), displayed
  "4.9 g/L".

**Validation and warnings**
- **AC-14** Given a non-numeric or non-finite input (empty, "abc", "NaN", "Infinity"), then the field shows an error naming
  it, and no result depends on it.
- **AC-15** Given −1 L, or −300 °C, or 1.350 SG, or 0.3 °L, then the input is rejected with an error that states the limit
  in the field's current unit (e.g. "must be at least −459.7 °F" when the field is in °F).
- **AC-16** Given 1.140 SG (outside 0–30 °P), when converted to °P, then a result is returned with a warning that states the
  validated range; given 0.996 SG, the result is a negative °P with the same kind of warning.
- **AC-17** Given any non-linear conversion, its metadata includes a source citation and a validity range (R-9).

**Display**
- **AC-18** Given 1.05 SG, then it is displayed "1.050"; given −0.04 °C, then "0.0 °C" (not "-0.0 °C").
- **AC-19** Given the same value and unit on two different calculator screens, then both show the identical string.
- **AC-20** Every unit in the unit table has the display precision listed there (a table-driven test).
- **AC-29** Given the device locale is German, then 1.05 SG is displayed "1,050" and 18.927 L "18,93 L"; given a US locale,
  "1.050" and "18.93 L". In either locale, a value of 1000 L or more isn't grouped ("1000.00 L" or "1000,00 L", never "1,000.00 L").
- **AC-30** In either locale, the inputs "1.050" and "1,050" in an SG field are both read as 1.050 SG.

**Preferences**
- **AC-21** Given the default system is US, then each quantity kind starts in its US default unit; when the user switches to
  Metric, each kind shows its Metric default.
- **AC-22** Given the system is US and the user overrides gravity to °P and color to EBC, when the user switches the system
  to Metric and back to US, then the overrides are still in effect; when the user resets overrides, then gravity and color
  return to the system defaults.
- **AC-23** Given a batch volume of 18.93 L in a field, when the user switches the field to gal, then it shows 5.00 gal; when
  they switch it back to L, then it shows 18.93 L; and the user's volume preference is unchanged.
- **AC-24** Given a calculator with inputs and results showing, when the user changes a unit preference, then the inputs and
  results redisplay in the new units and the underlying values are unchanged (results equal to their converted values).
- **AC-25** Given a first launch with the device region set to the United States, then the default system is US; with the
  region set to Germany, or unreadable, then it is Metric.
- **AC-26** Given the user changed the system and set overrides, when the app restarts with no network, then the same
  preferences are in effect.
- **AC-27** Given the stored preferences are corrupt or from an unknown version, when the app starts, then it starts with
  defaults and works normally.
- **AC-28** Given an E2E run with the network blocked, then changing and reloading preferences makes no network request.
- **AC-31** Given a volume field switched from L to gal, when the user takes the "use gal by default" action, then the
  volume preference becomes gal and every volume field of that size class shows gal; given a field switched without taking
  the action, when the app restarts, then the field is back in the preferred unit.

## UX notes
- **Units settings.** One screen, reachable from anywhere in the app (where it lives is [SPEC-0002](../roadmap/M1-calculators.md#specs)'s
  call): a Metric / US toggle at the top, then one row per quantity kind and size class showing its current unit, with
  overridden rows marked, and a "Reset to Metric/US defaults" action. Plain-language row labels ("Batch volume", "Hop and
  sugar weight") help the newer brewer.
- **Per-field unit switch.** The unit label on every input and output is tappable and opens a short list of that kind's
  units. It must meet SPEC-0002's touch-target criteria.
- Errors and warnings appear next to the field they belong to; how they look is SPEC-0002's call.

## Data & interoperability
- Values cross the Rust–UI boundary as `{ "value": number, "unit": "<code>" }`
  ([ADR-0003](../adr/0003-rust-core-conventions.md) Decision 1). Unit codes reuse BeerJSON 1.0 identifiers where they exist
  (`l`, `ml`, `gal`, `floz`, `kg`, `g`, `lb`, `oz`, `C`, `F`, `sg`, `plato`, `brix`, `SRM`, `EBC`, `Lovi`, `vols`, `g/l`,
  `kPa`, `psi`, `bar`, `min`, `hr`, `day`). The exact list is checked against the BeerJSON schema in the implementation plan.
- The stored preferences are a small versioned document local to the device. M1 doesn't export them, but nothing here
  prevents including them in a later export (vision principle 4).

## Open questions
Q1 to Q5 were answered by the owner on 2026-12-15.

- [x] **Q1: Display precision and gravity limits.** **Answer:** the precisions in the [unit table](#supported-units) as
      proposed; the hard gravity range is **0.950–1.300 SG** (wider than the proposed 0.980–1.200).
- [x] **Q2: Default units.** **Answer:** as proposed. Metric uses SG, volumes of CO₂, bar, and EBC; US uses SG, volumes,
      psi, and SRM ([default units](#default-units)).
- [x] **Q3: Imperial and kitchen units.** **Answer:** both are [Later](#later), not M1.
- [x] **Q4: Per-field switches.** **Answer:** a switch lasts for the current calculation and isn't saved, with a one-step
      "use this unit by default" action (R-18, AC-31).
- [x] **Q5: Decimal separator.** **Answer:** follow the device locale for display. Input accepts both "." and ","; no
      thousands grouping (R-23, AC-29, AC-30). The input rule is the drafter's refinement of that answer, for review.
- [x] **Q6: Sources to verify.** Checked by an Analyst on 2026-12-15; see [Sources](#sources). Confirmed: the reference
      table (ASBC 2004, from Plato 1900) and the SG basis (apparent, 20 °C/20 °C); the ±0.05 °P tolerance is achievable
      with a cited fit (Buhl's cubic is within 0.026 °P of NBS Table 114 over 0–30 °P); °Bx and °P differ by under
      0.002, so treating them as equal stands; the color methods (ASBC Beer-10 A, Analytica-EBC 9.6, MEBAK B-400.03.110);
      and the CO₂ reference conditions (0 °C, 101.325 kPa). Changed: the uncited cubic is no longer offered, and the golden
      tests use the public-domain NBS table (AC-8). Three findings need the owner: Q7 to Q9.
- [x] **Q7: SRM ↔ EBC factor.** **Answer:** 25 / 12.7 (≈ 1.9685), from the method definitions, not the rounded 1.97.
- [x] **Q8: SRM ↔ °L source.** **Answer:** keep °L, citing Wikipedia [S7] as a secondary source; the formula detail says the
      primary source is unknown and the fit worsens for dark colors.
- [x] **Q9: CO₂ factor.** **Answer:** 1.9768 g/L per volume (NIST real-gas density at 0 °C and 101.325 kPa), not the
      ideal-gas 1.96; the formula detail notes the difference.

## Changelog
- 2026-12-15: created (draft)
- 2026-12-15: recorded the owner's answers to Q1–Q5 (wider gravity range, locale decimal separator, the "use by default"
  action; R-23, AC-29 to AC-31); restructured to the template's Later / Not doing sections
- 2026-12-15: R-22 widened to include SPEC-0002's calculator state (last inputs, default models), after the owner's
  answers to SPEC-0002 Q1 and Q2; removed the matching Not doing item
- 2026-12-15: Q6 source check (Analyst): added the [Sources](#sources) list; pinned the Plato reference table, the SG basis,
  and the color methods; golden tests use NBS C440 Table 114 (AC-8); removed the uncited cubic; raised Q7 to Q9
  (SRM ↔ EBC factor, SRM ↔ °L source, CO₂ factor) and made AC-11 and AC-13 follow their answers
- 2026-12-15: recorded the owner's answers to Q7 to Q9 (EBC = SRM × 25 / 12.7; °L kept with a secondary citation; CO₂
  factor 1.9768); AC-11 and AC-13 updated
- 2026-12-15: accepted by the owner
- 2026-12-20: clarifications from PLAN-0003 T1 (no requirement changes). Every code in § Data & interoperability is a
  BeerJSON 1.0 identifier (`measureable_units.json`, beerjson/beerjson commit 55f9f6c18b), except the volume rates:
  BeerJSON has no rate type, so they are `l/hr` and `gal/hr`, composed like BeerJSON's `g/l`. § Default units doesn't name
  the time unit; the core uses **minutes** in both systems, pending the owner's review.
- 2026-12-24: corrected AC-31, approved by the owner with PLAN-0004 (its open question 1): a one-off unit switch lasts until
  the app restarts, not until the calculator is reopened. This matches SPEC-0002 R-15 and AC-13.
- 2027-01-02: implemented, by PLAN-0003 and PLAN-0004
- 2027-01-02: R-18: a unit converter's results have no unit switch, approved by the owner (SPEC-0003 Q2)
