# Inventory: bt-schema (Database Schema + Migration Tool, 2015–2016)

**Sources:** `reference/bt-schema` (canonical, PostgreSQL), `reference/archive/bt-schema` (older MySQL copy)
**Era:** 2015-08-14 → 2016-06-30 (Postgres port), with file mtimes in Dec 2016

## Summary

This is **the most complete expression of the old product's domain**: 73 tables, each in its own `.sql` file.
It describes multi-user recipe design, brew logging, equipment, water, inventory, and purchasing.
The archive copy differs **only** by the MySQL→Postgres port (enum→CHECK, `UUID()`→`uuid_generate_v4()`,
and so on). It has no extra tables, columns, or data, so treat `reference/bt-schema` as canonical.

**There's no reference data to salvage.** The seed files contain only ~120 rows of lookup vocabulary
(see below). There are no BJCP styles, hop/malt/yeast catalogs, water profiles, or conversion factors.

## Tooling

- A Go CLI (`src/main.go`) with `create | install | update | destroy | version`. **Only `install` is implemented.**
  It reads `conf/tables.json` (73 entries with a `depends` list), creates tables in dependency order, then loads
  `data/*.sql` in the order set by `conf/data.json`.
- **Designed but not built:** per-table versioning through a `schema_version` table and `versions/<n>/<table>.sql`.
  The database as a whole had no version.
- `.deb` packaging via fpm (it has bugs). The committed Mach-O binary is `brewtheory-schema`.
- **Committed credentials** are in `conf/schema.json` and the archive's `config/schema.json`. Don't reuse them.
- `TODO.md`: every item is unchecked (create/delete DB commands, uuid extension, migrations, tests, deb).

## Conventions

The PK is `<table>_uuid varchar(36)`. Timestamps are integer epoch seconds. Enums are CHECK constraints or lookup tables.
There are no views, functions, triggers, or secondary indexes. **The design is EAV-centric:**
`attribute_kind` + `attribute_value` (typed slots `t/n/b/f_value`, optional unit, `range_type` min/max),
attached through ~12 `*_attribute_value_map` tables.

## Tables by domain

| Domain | Tables | Notes |
|---|---|---|
| **Users & auth** | `user`, `role`, `user_role`, `oauth_client`, `oauth_access_token` | Preferred measurement system; soft delete; an OAuth API was intended for the web frontend |
| **Units** | `measurement_system`, `unit_category`, `unit_kind`, `unit_conversion` | `factor varchar(255)` |
| **Styles** | `bjcp_style` (self-referencing parent), `bjcp_style_attribute_value_map`, `yeast_style` | **Bug:** `UNIQUE(category)`. There's no guideline-year column |
| **Hops** | `hop_profile`, `hop_type`, `hop_profile_type`, `hop_usage`, `hop_profile_usage`, `hop_profile_substitute`, `hop` (owned lot: crop year, distributor, form), `hop_form` | **Substitutes** are self-referencing many-to-many |
| **Fermentables** | `fermentable_profile`, `fermentable_type`, `vendor` (`maltster` flag) | |
| **Yeast** | `yeast_profile` (strain, lab, type, form, flocculation), `yeast` (owned: lot, best-by, **culture_count** generation), `yeast_lab/type/form/flocculation` | |
| **Ingredients** | `ingredient` (polymorphic with nullable FKs to fermentable/hop/yeast), `ingredient_type`, `ingredient_usage` (unused) | **Catalog profile vs. owned instance** split |
| **Recipes** | `recipe` (type, **lineage**, style, visibility), `grain_bill`, `mash_schedule`/`mash_step` (infusion/temperature/decoction), `boil_schedule`/`boil_step`, `fermentation_schedule`/`fermentation_step` (staged, with additions), `carbonation_profile` (**PK only**) | Recipe = targets |
| **Water** | `water_profile` (Ca, Mg, SO4, Na, Cl, alkalinity, HCO3, pH as real columns), `water_source`, `water_mix` (**missing a %**), `water_adjustment` (mineral additions) | Not linked to recipes |
| **Batches** | `batch`, `batch_equipment`, `measurement` (a value plus stage plus timestamp) | Batch = actuals; time-series log |
| **Equipment** | `equipment_profile`, `equipment_type`, `equipment_usage`, `equipment_profile_usage` | One item can serve several roles |
| **Inventory & purchasing** | `inventory`, `inventory_item` (no unit), `distributor` (with URL), `purchase_order` (dates, shipping, tax), `po_line_item` | |
| **System** | `schema_version` | |

### Attribute checklists (from SQL comments): a useful requirements source

- **Fermentable:** color (°L/SRM), yield, moisture, diastatic power, coarse/fine difference, protein, add-after-boil, recommend-mash, max % in batch
- **Hop:** alpha, beta, HSI, humulene, caryophyllene, cohumulone, myrcene
- **Yeast:** temperature min/max, attenuation
- **Equipment:** capacity, tun weight/specific heat, top-up, material, trub/chiller loss, evaporation, lauter deadspace, hop utilization
- **Mash step:** infusion amount, step temp, ramp time, end temp, strike temp
- **Recipe/batch:** target vs. actual brewhouse and mash efficiency, OG, FG, pre-boil and batch volume
- **Carbonation (planned):** force vs. priming, CO₂ volumes, priming sugar type and amount, sugar equivalence

## Seed data (`data/`, 20 files, ~120 rows of vocabulary)

| Table | Values |
|---|---|
| `hop_form` | pellet, plug, leaf, wet |
| `hop_type` | bittering, aroma, flavor |
| `hop_usage` | boil, dry hop, mash, first wort, flameout, whirlpool, stand, hopback |
| `fermentable_type` | grain, liquid extract, dry extract, sugar, adjunct |
| `yeast_type` / `form` / `flocculation` | ale, lager, wheat, wine, champagne, mead / liquid, dry, slant, culture / low–very high |
| `equipment_type` / `usage` | keg, kettle, bucket, plastic bottle, round/rect cooler, carboy, keggle, conical / boil, mash, fermentation, serving, lauter |
| `ingredient_type` | grain, hop, yeast, herb, spice, fruit, fining, mineral, chemical, fermentable, adjunct, flavor |
| `mash_step_type`, `recipe_type`, `water_source` | infusion/temperature/decoction; extract/partial/all-grain; tap/filtered/RO/spring/distilled |
| `unit_category` / `unit_kind` | 7 categories / 18 units. **Errors:** US volumes are labeled Imperial, and volume and weight both use "oz" |
| `attribute_kind` | abv, og, fg, sg, ppg, vol, wt, specific heat, deadspace, boiloff, lossage |

All of this is generic vocabulary written by the author, so there are no licensing concerns, and it has little value as data.
**Reference catalogs (styles, hops, malts, yeasts) must be sourced fresh**, and their licenses checked:
BJCP guidelines are copyrighted, and community BeerJSON/BeerXML datasets carry their own licenses.

## Features implied

Multi-user accounts with roles and an OAuth API. A recipe designer (extract/partial/all-grain): grain bill,
multi-step mash, timed boil additions, staged fermentation, carbonation, water chemistry with blending and mineral
additions. Style matching against ranges. Recipe forking and public/private sharing. Batch logging with measurements
and equipment. An equipment library for efficiency and loss math. A pantry with lots, crop year, best-by, and yeast
generation. Purchase-order tracking. Hop substitution. Yeast-to-style recommendations.

## Worth carrying forward

Recipe (targets) vs. batch (actuals). Recipe lineage. **Catalog profile vs. owned lot** feeding inventory.
Many-to-many equipment roles. Hop substitutes and the full hop-usage list. Water blending plus mineral additions.
Purchase tracking. The attribute checklists above.

## Weaknesses to avoid

- **EAV everywhere:** untyped attributes, min/max stored as two rows, hard-to-query targets, missing UNIQUE constraints
- `varchar(36)` UUIDs, epoch-integer timestamps, lookup tables for fixed enums, a polymorphic table with nullable FKs
- **Amounts without units** (inventory, PO lines, mash, boil, and fermentation steps) and no addition ordering in the boil
- Schema bugs (style UNIQUE, substitute UNIQUE, water_mix, an empty carbonation_profile, the commented-out lineage FK)
- No style-guide version (2008/2015/2021 can't coexist)
- A homemade salt column and committed default credentials
