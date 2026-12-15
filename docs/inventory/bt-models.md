# Inventory: bt-models (Go domain model, ~2019)

**Source:** `reference/bt-models` · **Era:** written Aug–Sep 2019, committed once on 2022-05-12 ("initial mappings") · **Language:** Go 1.12

## Summary

This is a shared Go struct library meant to model the SQL schema (see [bt-schema](bt-schema.md))
and its JSON serialization for both `bt-web-api` and `bt-electron-backend`.
**It is incomplete and does not compile.**

- 60 `.go` files but only 335 lines. **28 files are 0 bytes**: all of `fermentation/`, `hop/`,
  `inventory/`, `mash/`, `water/`, and `yeast/`.
- `core` and `fermentable` import each other (an import cycle), and several referenced types are undefined
  (`boil.Recipe`, `core.Hop`, `core.Yeast`, `core.Distributor`, `equipment.User`, `batch.Batch`).
- **No calculations at all.** There is no IBU, SRM, ABV, OG/FG, efficiency, strike water, water chemistry, carbonation,
  or unit-conversion code.
- "Mappings" means ORM-style struct↔table/JSON mappings, not BeerXML/BeerJSON. The snake_case,
  value-with-unit, and min/max range ideas are *closer to BeerJSON*, but the field names match neither standard.
  The attribute lists in the comments closely mirror BeerXML's `EQUIPMENT` and `FERMENTABLE` fields.

## Packages

| Package | Contents |
|---|---|
| `attribute/` | **EAV core.** `Kind` (abbr, description, `ValueType`: string/int/bool/float). `Value` has 4 typed slots (`t_value`, `n_value`, `b_value`, `f_value`), a `UnitKind`, and a `RangeType` (min/max) |
| `unit/` | `Category` (temperature, weight, volume, time, SG, pressure). `Kind` (abbr, name, category, measurement system, state liquid/solid). `Conversion` (source→target, `Factor` stored as a **string**) |
| `measurement/` | `System` (imperial/metric). `Type`: the process stage a reading belongs to (mash/boil/fermentation) |
| `core/` | `User` (email, names, soft delete, preferred measurement system, password and salt **with no `json:"-"`**). `Recipe` (user, name, type, **`LineageRecipe`** parent, BJCP style, visibility public/private). `Batch` (recipe, date brewed, name). `Ingredient` (type, user-owned, distributor, nullable fermentable/hop/yeast profile). `Vendor` (name, `Maltster` flag). `Inventory` (stub). `Measurement` (a time-series reading on a batch, tagged by stage) |
| `batch/` | Batch↔equipment profile↔usage role mapping. Batch attributes (brewhouse/mash efficiency, actual OG/FG) |
| `bjcp/` | `Style` with a self-referencing `Parent` (category hierarchy). Range attributes |
| `boil/` | `Schedule` (recipe, duration). `Step` (time, ingredient, amount **without a unit**) |
| `equipment/` | `Profile`. `Type` (keg, kettle, bucket, bottle, round/rect cooler, carboy, keggle, conical). `Usage` (boil/mash/fermentation/serving/lauter), with a many-to-many relation between them. Attribute checklist: capacity, tun weight/specific heat, top-up, material, trub/chiller loss, evaporation, boil time, lauter deadspace, hop utilization |
| `fermentable/` | `Profile` (origin, type, vendor). Types: grain/sugar/liquid extract/dry extract/adjunct. Attributes: color, yield (DBFG/as-is), moisture, diastatic power, coarse/fine diff, protein, add-after-boil, recommend-mash, max-in-batch % |
| `ingredient/` | Types: grain, hop, yeast, herb, spice, fruit, fining, mineral, chemical, fermentable, adjunct, flavor. Usage: boil/mash/primary/secondary/bottling (unused) |
| `recipe/` | Types: extract, partial mash, all grain |
| *Empty stubs* | The file names show intent. `hop/`: form, profile type (bittering/aroma/dual), usage, **substitutes**. `yeast/`: type, form, **lab**, flocculation, style, source. `mash/`: schedule, steps, step types (infusion/temperature/decoction). `fermentation/`: schedule, steps. `water/`: profile, source, **mix**, **adjustment**. `inventory/item` |

## Entity sketch

```
User 1─* Recipe ─0..1→ Recipe (lineage/fork)      Recipe → recipe.Type, bjcp.Style ─→ Style(parent)
User 1─* equipment.Profile *─* equipment.Usage
Recipe 1─* Batch ─* (equipment.Profile, Usage)    Batch 1─* Measurement → attribute.Value + stage
Recipe 1─1 boil.Schedule 1─* boil.Step → Ingredient (+amount)
Ingredient → type, User, Distributor, {FermentableProfile | Hop | Yeast}
{Batch, Style, EquipmentProfile, FermentableProfile, …} *─* attribute.Value
attribute.Value → attribute.Kind, unit.Kind → unit.Category, measurement.System
```

## Gaps

- **No recipe ingredient bill.** Ingredients reach a recipe only through boil steps, so mash grist,
  dry hops, whirlpool, and packaging additions have nowhere to go.
- **No recipe targets:** batch size, boil size, efficiency, OG/FG/IBU/SRM/ABV, notes, carbonation, version.
- **Hops, yeast, mash, fermentation, water, and inventory are entirely unwritten.**
- **No packaging/carbonation, brew-day timeline, inventory quantities/lots/costs/deduction, or calculation engine.**

## Worth carrying forward

1. **Recipe (plan) vs. Batch (an execution with actuals) split**, with equipment roles mapped per batch.
2. **Recipe lineage and forking** (`LineageRecipe`) and **public/private visibility**.
3. **Time-stamped batch measurements tagged by process stage.** This fits hydrometer and Tilt/iSpindel logging.
4. **Every value carries its unit; min/max ranges for style guidelines;** the display-system preference is stored per user.
5. **Equipment as reusable profiles with multiple usages.** The attribute checklists make good field specs.
6. **BJCP style hierarchy, vendors/maltsters, user-owned custom ingredients, hop substitutes, water mixing/adjustment.**

## Weaknesses to avoid

- **EAV attribute values** lose type safety and hide the real schema. Use typed fields with `{value, unit}`
  quantity types, plus an optional extension bag for user extras.
- **UUID lookup tables for small fixed enums.** Use code-level enums instead.
- **Multiplicative-only conversion factors stored as strings.** They can't express °F↔°C or SG↔°Plato/Brix.
  Do conversions in code.
- **Bidirectional back-pointers**, which caused cyclic JSON and import cycles. Aggregates should own their children.
- **Credentials on the domain `User`**; int64 unix timestamps.
- **Divergence from BeerJSON.** Adopting **BeerJSON 1.0** as the interchange format (and possibly
  the canonical shape) would ease interoperability with other brewing tools.
