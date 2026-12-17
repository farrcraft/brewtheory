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

## Development

Every task runs through [`just`](https://just.systems). Install these first:
- `just`: `winget install Casey.Just` (Windows), `brew install just` (macOS), or `cargo install --locked just`
- [rustup](https://rustup.rs); the pinned Rust toolchain comes from `rust-toolchain.toml`
- Node, at the version in `.node-version`
- pnpm through Corepack: `corepack enable pnpm` (on Windows without admin rights:
  `corepack enable pnpm --install-directory "$env:APPDATA\npm"`)
- `cargo install --locked cargo-deny@0.22.3`

Then:

```sh
just setup   # verify the tools above, install dependencies and the Playwright browsers (Chromium, WebKit)
just dev     # the UI in a browser against mock commands
just dev-app # the desktop app
just check   # everything a PR must pass
```

Run `just` to list every recipe.

## History

Earlier BrewTheory attempts (2015–2022) live in git history. The final state of the 2022 Go/Electron codebase is
preserved under the tag [`legacy-2022`](https://github.com/farrcraft/brewtheory/tree/legacy-2022) and remains
available under its original GPL-3.0 license.

## License

[MIT](LICENSE)
