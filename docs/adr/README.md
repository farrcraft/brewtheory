# Architecture Decision Records

Process: [lifecycle.md § ADRs](../process/lifecycle.md#adrs-the-why) · Template: [adr.md](../templates/adr.md)

| ID | Title | Status | Date |
|---|---|---|---|
| [ADR-0001](0001-record-architecture-decisions.md) | Record architecture decisions and run a docs-as-code SDLC | accepted | 2026-12-14 |
| [ADR-0002](0002-platform-and-local-first-architecture.md) | Platform and core: Tauri 2 native apps, Rust core, web-technology UI | accepted | 2026-12-14 |
| [ADR-0003](0003-rust-core-conventions.md) | Rust core conventions: quantities and units, precision, errors, crate layout (Decision 1 superseded by ADR-0006) | accepted | 2026-12-14 |
| [ADR-0004](0004-ui-framework.md) | UI framework: React + TypeScript (Vite) inside Tauri | accepted | 2026-12-14 |
| [ADR-0005](0005-repo-layout-and-tooling.md) | Repository layout, toolchains, dependency policy, and CI (Decision 7 superseded by ADR-0007) | accepted | 2026-12-14 |
| [ADR-0006](0006-quantity-newtypes.md) | Quantity representation with hand-written newtypes (supersedes ADR-0003 Decision 1) | accepted | 2026-12-20 |
| [ADR-0007](0007-change-scoped-ci.md) | Change-scoped CI checks (supersedes ADR-0005 Decision 7) | accepted | 2026-12-21 |
| [ADR-0008](0008-code-organization.md) | Code organization by feature, with automated size and import checks | accepted | 2026-12-22 |
| [ADR-0009](0009-macos-build-not-required.md) | The macOS desktop build is not a required check (amends ADR-0007) | accepted | 2026-12-22 |
| [ADR-0010](0010-ui-components-and-styling.md) | UI components and styling: native HTML elements, CSS Modules, and design tokens | accepted | 2026-12-24 |
| [ADR-0011](0011-ui-architecture.md) | UI architecture: our own small router and plain React state | accepted | 2026-12-24 |

## Anticipated decisions (not yet written)

These come out of the [inventory's open questions](../inventory/README.md#open-questions-for-the-reinvisioning).
Roughly in dependency order:

1. ~~Target platform(s) and delivery model~~ → ADR-0002
2. ~~Core language and runtime~~ → ADR-0002 (Rust core); conventions in ADR-0003 (units, precision, errors, crate layout)
3. ~~UI framework~~ → ADR-0004
4. Storage engine, **before M2**: local on the device only, no server DB (inventory Q5). Sync gets its own ADR later.
5. Domain model and interchange format, **before M2**. The owner decided on 2026-12-15 that BeerJSON is **interchange only**
   (we own the model) and that the model **covers mead, cider, and wine**. The ADR records this and works out the details
   (inventory Q6).
6. ~~Units and quantities representation~~ → ADR-0003; Decision 1 superseded by ADR-0006
7. Reference data sourcing, **before the milestone that ships catalogs**. Licensing rules are already set (inventory Q7):
   data must be redistributable in an MIT app, or be facts we compile ourselves with cited sources. Options include
   user-supplied data imported at runtime.
8. ~~Repository layout, build tooling, and dependency policy~~ → ADR-0005
9. Testing strategy (including property-based tests for calculations) and CI
10. Authentication and identity (if multi-user)
