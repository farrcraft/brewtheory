# BrewTheory

A brewer's personal workbench for designing recipes, running brew day, and tracking every batch.
It works anywhere, even offline in the garage.

## Status

BrewTheory is being **rebuilt from the ground up**. There is no usable app yet. The current milestone is
**M0: Discovery & Foundations**, which covers the product vision, architecture decisions, and the repository skeleton.
See the [roadmap](docs/roadmap/README.md).

**Planned stack:**
- [Tauri 2](https://tauri.app) native apps for desktop and mobile, local-first and fully offline
- A Rust core for brewing calculations and units
- A React + TypeScript UI

## Documentation

Everything lives in [`docs/`](docs/README.md):
- [Vision](docs/vision.md)
- [Development process](docs/process/README.md)
- [Architecture decisions](docs/adr/README.md)
- [Specs](docs/specs/README.md)
- [Implementation plans](docs/plans/README.md)
- [Legacy inventory](docs/inventory/README.md)

Contributors using AI agents: start with [`CLAUDE.md`](CLAUDE.md).

## History

Earlier BrewTheory attempts (2015–2022) live in git history. The final state of the 2022 Go/Electron codebase is
preserved under the tag [`legacy-2022`](https://github.com/farrcraft/brewtheory/tree/legacy-2022) and remains
available under its original GPL-3.0 license.

## License

[MIT](LICENSE)
