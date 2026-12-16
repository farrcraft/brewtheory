# Legacy Inventory

> Compiled 2026-12-14 from the current repo, `reference/`, and `reference/archive/`.
> The reference material is read-only and gitignored; this inventory is the durable record of it.

## TL;DR

- BrewTheory went through **four attempts** in **2015, 2016, 2019, and 2022**. Each stopped at the
  scaffolding stage. **No brewing domain logic or calculations were ever implemented.**
- The most valuable legacy artifacts are **ideas, not code**:
  1. the **database schema** (73 tables), which is the fullest picture of the intended domain → [bt-schema](bt-schema.md)
  2. the **feature backlog and navigation structure** from the 2016 frontend → [web-stack-2015](web-stack-2015.md)
  3. the **domain model sketch** (a partial Go mirror of the schema) → [bt-models](bt-models.md)
  4. **architecture lessons** from the desktop app (trust boundaries, error handling) → [desktop-2019-2022](desktop-2019-2022.md)
- **No reusable reference data** (styles, hops, malts, yeasts) and **no branding assets** exist.
  The icons are boilerplate defaults and the images are template placeholders.
- **Committed secrets** exist in the reference repos: an API HMAC key, DB passwords in the schema config, and a MySQL root
  password in the VM cookbook. They are probably stale, but treat them as compromised and never reuse them.

## Sources

| Source | Era | Lang / stack | State | Details |
|---|---|---|---|---|
| `reference/archive/bt-api`, `bt-cli`, `bt-frontend.old` | 2015 | Go (goji), MySQL | Initial stubs | [web-stack-2015](web-stack-2015.md) |
| `reference/archive/bt-schema` → `reference/bt-schema` | 2015–16 | SQL (MySQL → **Postgres**), Go tool | **Full schema**, install-only tool, vocabulary seed data | [bt-schema](bt-schema.md) |
| `reference/bt-web-api` | 2016 | Go, gorilla/mux, JWT, scrypt | Service skeleton, auth only, no persistence | [web-stack-2015](web-stack-2015.md) |
| `reference/bt-cli` | 2016 | Go | Stub (doesn't compile) | [web-stack-2015](web-stack-2015.md) |
| `reference/archive/brewtheory-frontend` | 2016 | React 15, MobX 2, Webpack 2 | Shell plus **feature TODO list** | [web-stack-2015](web-stack-2015.md) |
| `reference/bt-vm` | 2015/19 | Vagrant + Chef | Abandoned | [web-stack-2015](web-stack-2015.md) |
| `reference/bt-web-frontend` | n/a | n/a | Empty | n/a |
| `reference/bt-models` | 2019 (committed 2022) | Go structs | Half the files empty; doesn't compile | [bt-models](bt-models.md) |
| `reference/bt-electron-frontend`, `bt-electron-backend` | 2019 | Electron 6 / Go | Folder skeletons, 0-byte files | [desktop-2019-2022](desktop-2019-2022.md) |
| `reference/BrewTheory` | 2022 | Electron 20 / Go | Early snapshot of the repo root | [desktop-2019-2022](desktop-2019-2022.md) |
| **Repo root** | 2022 | Electron 20, React 18, MUI 5, TS / Go 1.19 sidecar | Secure-RPC scaffold, placeholder screens | [desktop-2019-2022](desktop-2019-2022.md) |
| `docs/legacy/` | 2022 | n/a | Design docs for the 2022 app | [desktop-2019-2022](desktop-2019-2022.md#legacy-design-docs-docslegacy) |

## Consolidated feature catalog

This is the union of everything implemented, modeled, or planned across all attempts. It's the
**starting backlog for specs**, not a commitment. *Source key:* **S** = schema, **M** = models,
**F** = 2016 frontend TODO/nav, **D** = 2022 desktop screens.

### Recipes
- Recipe designer: extract / partial mash / all grain (S, M, F, D)
- Grain bill; hop additions by usage (boil, FWH, flameout, whirlpool/stand, hopback, dry hop, mash) (S)
- Multi-step mash schedule: infusion / temperature / decoction, strike temperature, ramps (S, M)
- Boil schedule with timed additions (S, M)
- Staged fermentation schedule with additions (S)
- Carbonation plan: forced vs. priming, CO₂ volumes, priming sugar (S, F)
- Water chemistry: source profiles, blending, mineral additions (S, M, F)
- Style matching against style-guide ranges (S, M)
- Recipe lineage / forking; public vs. private visibility (S, M)
- Recipe view and user recipe list (F)

### Brewing & batches (planned vs. actual)
- Batch = one brew of a recipe; record actuals (efficiency, OG/FG, volumes) (S, M)
- Equipment used per batch, by role (S, M)
- Time-series measurements tagged by stage (gravity, temperature, …) (S, M)
- Brew-day timer / guided brew day (F)

### Brewhouse / equipment
- Equipment profiles with multiple roles (mash tun, kettle, fermenter, keg, …) and loss/efficiency
  parameters (S, M, F, D)

### Ingredients & reference database
- Catalogs: styles, fermentables, hops, yeasts, companies (maltsters, labs, distributors) (S, M, F)
- User-defined custom ingredients (S, M)
- Hop substitutions; yeast-to-style recommendations (S, M)

### Inventory & purchasing
- Pantry of owned lots: crop year, lot number, best-by, yeast generation (S)
- Purchase orders: distributor, line items, shipping, tax, fulfilment dates (S)

### Tools / calculators (F, D: "Tools" was the planned MVP area)
Unit conversion · hydrometer temperature correction · refractometer conversion · ABV · gravity adjustment ·
dilution · boil-off · pitch rate · yeast starter · attenuation · carbonation · priming sugar · bottle estimator ·
water profile

### Accounts & community
- Users, roles, metric/US preference (S, M)
- Community area, search, user profile and dashboard (F)
- Public API for third-party clients (OAuth) (S)

## Cross-cutting lessons

1. **Scope killed every attempt.** Each restart began with infrastructure (deploy tooling, custom RPC security,
   migration tools) and ran out of momentum before any brewing feature existed. The 2022 note said
   **"MVP = one simple utility tool"**, and that advice was never followed. → The roadmap should deliver user-visible
   brewing value in the first milestone.
2. **Don't hand-roll infrastructure** (RPC crypto, migration runners, packaging scripts). Use mature frameworks.
3. **Avoid EAV.** Use typed domain fields with a first-class *quantity with unit* type, and handle unit and scale
   conversions (°F/°C, SG/°P/Brix, SRM/EBC/°L) in code.
4. **Interoperability was never considered.** **BeerJSON 1.0** (and BeerXML import) should shape the domain model.
5. **Calculations are the core IP, and none were ever built.** They need a dedicated, heavily tested, pure library
   (IBU models, color, gravity/ABV, efficiency, water chemistry, carbonation).
6. **Keep the good ideas:** recipe vs. batch, lineage/forking, catalog vs. owned lot, multi-role equipment,
   per-stage measurements, thin transport over a testable domain layer, coded errors, strict dependency hygiene,
   tight client trust boundaries.
7. **Secrets hygiene:** the old repos committed keys and passwords. The new project needs secret scanning from day one.

## Open questions for the reinvisioning

These are inputs to the vision and the first ADRs.

1. **Platform:** web app, desktop app, mobile, or local-first with sync? (The project moved from web in 2015–16 to desktop in 2019–22.)
2. **Audience:** a personal tool, or a multi-user community with shared recipes?
3. **Online vs. offline:** is a brew day in a garage without Wi-Fi a requirement?
4. **Stack:** language(s) for core calculations, shared between clients? (e.g. a TS/Rust core)
5. **Storage:** local DB (SQLite), server DB (Postgres), or both with sync?
6. **Interchange:** adopt BeerJSON as the canonical model, or only for import/export?
7. **Reference data:** where do the style, hop, malt, and yeast catalogs come from, and under what license?
8. **Device integrations** (Tilt, iSpindel, BLE hydrometers, controllers): in scope, and when?
9. **First milestone:** calculators (low risk, quick value) vs. the recipe designer (the core value)?

### Answers

1–3 and 9 were answered on 2026-12-14, and 4–8 on 2026-12-15.
Every question is now answered or deliberately deferred to a named ADR or spec. All answers are the owner's.

| # | Question | Answer | Deferred | Recorded in |
|---|---|---|---|---|
| 1 | Platform | **Local-first with sync** across the user's devices | Sync approach: its own ADR, "Later" horizon | [vision](../vision.md); [ADR-0002](../adr/0002-platform-and-local-first-architecture.md) (accepted) |
| 2 | Audience | **Personal tool first**; community/sharing deferred | n/a | [vision](../vision.md) |
| 3 | Offline | **Required**: core features must work with no connection | n/a | [vision](../vision.md) |
| 4 | Stack | **Rust core** (layered `bt-*` crates) shared by every client through Tauri 2 commands, with generated TS bindings; React + TypeScript UI | n/a | [ADR-0002](../adr/0002-platform-and-local-first-architecture.md), [ADR-0003](../adr/0003-rust-core-conventions.md), [ADR-0004](../adr/0004-ui-framework.md), [ADR-0005](../adr/0005-repo-layout-and-tooling.md) (accepted) |
| 5 | Storage | **Local on the device only; no server DB.** Sync is additive and comes later. M1 keeps only preferences, which its plan handles. | Storage engine ADR (SQLite via a Tauri plugin vs. directly from Rust, schema, migrations): **before M2** | [ADR-0002](../adr/0002-platform-and-local-first-architecture.md), [vision § Sync](../vision.md#sync) |
| 6 | Interchange | **BeerJSON is interchange only**: we own a typed domain model, aligned with BeerJSON, and map to and from BeerJSON 1.0 (and BeerXML import) at the edges. **The domain model supports mead, cider, and wine**, not just beer. | Domain-model and interchange ADR, which records this decision and works out the model's shape, lossy export of non-beer recipes, and BeerXML import: **before M2** | [vision](../vision.md#open-questions); [ADR index](../adr/README.md#anticipated-decisions-not-yet-written) |
| 7 | Reference data | **Licensing rules:** bundled data must be licensed for redistribution in an MIT app, or be facts we compile ourselves with cited sources. User-defined ingredients are first-class, so the app never depends on a complete catalog. M1 calculators take values as inputs or cited constants, with no catalog. | Reference data ADR choosing the sources, **before the milestone that ships catalogs**. Options include: BJCP numeric ranges, community datasets, manufacturer data, our own curated set, and **user-supplied data imported at runtime** (which sidesteps redistribution licenses) | [ADR index](../adr/README.md#anticipated-decisions-not-yet-written) |
| 8 | Device integrations | **Out of scope until after batches and brew-day logging exist** ("Someday / maybe"). The architecture must not block them, and ADR-0002 already guarantees that (native BLE, device I/O behind a trait). | Which devices and how: a spec and an ADR when the roadmap reaches them | [vision](../vision.md#scope-by-horizon), [ADR-0002](../adr/0002-platform-and-local-first-architecture.md) |
| 9 | First milestone | **Calculators/tools** | n/a | [vision](../vision.md), [roadmap](../roadmap/README.md) |
