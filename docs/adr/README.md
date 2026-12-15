# Architecture Decision Records

Process: [lifecycle.md § ADRs](../process/lifecycle.md#adrs-the-why) · Template: [adr.md](../templates/adr.md)

| ID | Title | Status | Date |
|---|---|---|---|
| [ADR-0001](0001-record-architecture-decisions.md) | Record architecture decisions and run a docs-as-code SDLC | accepted | 2026-12-14 |
| [ADR-0002](0002-platform-and-local-first-architecture.md) | Platform and core: Tauri 2 native apps, Rust core, web-technology UI | accepted | 2026-12-14 |
| [ADR-0003](0003-rust-core-conventions.md) | Rust core conventions: quantities and units, precision, errors, crate layout | accepted | 2026-12-14 |
| [ADR-0004](0004-ui-framework.md) | UI framework: React + TypeScript (Vite) inside Tauri | accepted | 2026-12-14 |
| [ADR-0005](0005-repo-layout-and-tooling.md) | Repository layout, toolchains, dependency policy, and CI | accepted | 2026-12-14 |

## Anticipated decisions (not yet written)

These come out of the [inventory's open questions](../inventory/README.md#open-questions-for-the-reinvisioning).
Roughly in dependency order:

1. ~~Target platform(s) and delivery model~~ → ADR-0002
2. ~~Core language and runtime~~ → ADR-0002 (Rust core); conventions in ADR-0003 (units, precision, errors, crate layout)
3. ~~UI framework~~ → ADR-0004
4. Storage and sync strategy
5. Domain model and interchange format (BeerJSON as canonical vs. import/export only)
6. ~~Units and quantities representation~~ → ADR-0003
7. Reference data sourcing and licensing
8. ~~Repository layout, build tooling, and dependency policy~~ → ADR-0005
9. Testing strategy (including property-based tests for calculations) and CI
10. Authentication and identity (if multi-user)
