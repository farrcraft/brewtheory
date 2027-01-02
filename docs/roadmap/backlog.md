# Backlog

Good ideas that were deliberately deferred, so they aren't lost. Each item links to the spec or milestone section
that deferred it. Process: [lifecycle.md § Backlog](../process/lifecycle.md#backlog).

- **Adding:** when a spec or milestone puts something under **Later**, add a row here in the same PR, under a heading
  for that source.
- **Using:** milestone planning draws from here. When an item is taken into a milestone or spec, delete its row
  (the new artifact records it from then on). When an item is ruled out, move it to that artifact's **Not doing**
  with the reason, and delete its row.
- **Not here:** things BrewTheory won't do. Those live in the **Not doing** section of the artifact that decided it,
  and the vision's [non-goals](../vision.md#non-goals-for-now).

Feature-level direction (recipe designer, batches, inventory, water chemistry, sync, community) is set by the vision's
[scope by horizon](../vision.md#scope-by-horizon) and drawn from the inventory's
[feature catalog](../inventory/README.md#consolidated-feature-catalog). This file holds the finer-grained items.

## From M1

Source: [M1 § Later](M1-calculators.md#later).

| Idea | Notes |
|---|---|
| Recipes, equipment profiles, and batches | Calculators could prefill inputs (boil-off rate, batch volume) from a saved profile |
| Reference catalogs (yeast strains, sugars, styles) | Sourcing needs the reference-data ADR ([inventory Q7](../inventory/README.md#answers)) |
| Recipe-level calculations: IBU, recipe color, mash and strike temperature, efficiency, water chemistry | Belong with the recipe designer |
| Saving calculator results; history | M1 restores each calculator's last inputs ([SPEC-0002](../specs/0002-calculator-shell-and-brew-day-ergonomics.md) R-15) |
| Export and import; sync between the user's devices | Sync is in the vision's "Later" horizon |
| Localization beyond English | Errors already cross the boundary as codes ([ADR-0003](../adr/0003-rust-core-conventions.md) Decision 3) |
| App-store listings | Unless the release ADR puts them in M1 |

## From PLAN-0002

Source: [PLAN-0002 § Retro](../plans/completed/0002-hello-calculator-spike.md#retro-on-completion).

| Idea | Notes |
|---|---|
| A license check for Gradle dependencies in `just deps` | PLAN-0002 T4 checked the Android dependencies by hand |
| Protect the `mobile` workflow's Gradle downloads from Maven Central rate limits | Its first run on `main` failed on `429 Too Many Requests`; e.g. cache Gradle's dependencies even when a run fails |

## From SPEC-0001

Source: [SPEC-0001 § Later](../specs/0001-units-scales-and-preferences.md#later).

| Idea | Notes |
|---|---|
| Imperial (UK) units: imperial gallon, pint, fluid ounce | As extra units, or a third unit system |
| Kitchen units (tsp, tbsp, cup) for priming sugar | Needs the sugar's bulk density; belongs with the priming calculator (SPEC-0005) |
| Compound display ("2 lb 3 oz", "1 gal 2 qt") | |
| User-adjustable display precision | |
| Translated unit labels | With the rest of localization (see [From M1](#from-m1)) |

## From SPEC-0002

Source: [SPEC-0002 § Later](../specs/0002-calculator-shell-and-brew-day-ergonomics.md#later).

| Idea | Notes |
|---|---|
| Search, favorites, and recently used calculators | Favorites and recents are stored data (SPEC-0001 R-22) |
| Reopen the last-used calculator on launch | M1 always opens to the home screen |
| Copy or share a result | |
| Keep the screen awake while a calculator is open | |
| Manual light/dark theme switch | M1 follows the operating system; a switch is a stored preference |
| Brew-day "big number" mode: only the primary result, very large | |
| Target ranges on a result scale, and a scale colored like the beer | Need style data; belong with the recipe designer |
| The edge swipe on iOS, as a second way back | Needs `unsafe` code and `objc2`, and a check by hand ([PLAN-0004](../plans/completed/0004-calculator-shell.md#edge-swipe)) |

## From SPEC-0003

Source: [SPEC-0003 § Later](../specs/0003-unit-conversion-calculators.md#later).

| Idea | Notes |
|---|---|
| Converting between size classes, such as 1 lb to grams or 1 gal to fl oz | SPEC-0001 R-2 keeps batch and bottle volumes apart, and grain and hop weights |
| Converters for pressure, carbonation, and temperature change | SPEC-0001 supports their units; the M1 cut doesn't list them |

## From PLAN-0004

Source: [PLAN-0004 § Retro](../plans/completed/0004-calculator-shell.md#retro-on-completion).

| Idea | Notes |
|---|---|
| List the libraries that Gradle adds to the APK on the About screen | **Required before the first APK goes to anyone else** (SPEC-0002 R-5). A step in the Android build, as part of the release work |
