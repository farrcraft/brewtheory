---
id: ADR-0002
title: Platform and core architecture, Tauri 2 native apps with a Rust core and a web-technology UI
status: accepted
date: 2026-12-14
deciders: [Joshua Farr]
supersedes: null
superseded_by: null
related: [ADR-0001]
---

# ADR-0002: Platform and core architecture, Tauri 2 native apps with a Rust core and a web-technology UI

## Context
The [vision](../vision.md) commits BrewTheory to being:
- a **personal tool first** (one brewer, their own devices),
- **local-first**: data lives on the device, and sync between the user's devices comes later,
- **fully offline** for core features (brew day often happens without connectivity),
- **calculators/tools as M1**, with the recipe designer, batches, and inventory after that.

This ADR decides **how BrewTheory is delivered to devices** and **what the shared core is written in**. The two are
entangled. It is judged on present-day merit only. Technology choices from earlier BrewTheory attempts carry no weight.

Out of scope here: the UI framework (ADR-0004), the local storage engine (pre-M2), and sync (later).

## Decision drivers
1. **D1 Offline:** every core feature works with no network, including cold start.
2. **D2 Reach:** runs on **phone and desktop**.
3. **D3 Core correctness:** brewing math and unit handling are the product's core value. The core language should make unit
   and type errors hard and property-based testing easy.
4. **D4 Local data durability:** user data persists reliably on the device, without being subject to browser eviction.
5. **D5 Native capabilities:** file system, BLE (hydrometers), background work, and OS integration are available when needed.
6. **D6 Sync-ready:** doesn't block adding cross-device sync later.
7. **D7 Simplicity of the runtime model:** as few boundaries and execution environments as possible.
8. **D8 Agent-friendly:** AI agents can write, build, and test it reliably.
9. **D9 UI ecosystem:** mature components for forms, tables, charts, and accessibility.

Time to first release is **not** a driver. Upfront build, signing, and distribution setup is acceptable.

## Options considered

### Finalists

#### Option B: Tauri 2 native apps (Rust core + web-technology UI)
Native apps for desktop (Windows/macOS/Linux) and mobile (iOS/Android). The Rust side holds the core and platform services.
The UI is built with web tech and rendered in the system webview, and the UI calls Rust through typed Tauri commands.
This is the architecture of popular Rust apps such as storytold/artcraft.
- **Pros:**
  - The core runs natively everywhere: no WASM, a single execution model for the core (D7).
  - Native storage (e.g. SQLite on the file system), so there are no browser-eviction concerns (D4).
  - Native plugins and APIs for file system, BLE, notifications, and so on (D5).
  - Rust's type system and `proptest` serve the math core well (D3).
  - The web UI ecosystem is still available (D9).
- **Cons:**
  - Every device needs an installed app. iOS requires Apple signing: free provisioning expires every 7 days, so in practice the
    paid Apple Developer Program plus TestFlight or ad-hoc installs.
  - Per-platform build pipelines (and macOS hardware for iOS builds).
  - Mobile support in Tauri is younger than desktop support.
  - Native builds and emulators slow the agent feedback loop compared with a pure web dev server. This is mitigated by running the
    UI in a browser dev server against mocked commands, and by testing the core with plain `cargo test`.

#### Option C: PWA first with a Rust core compiled to WASM, Tauri 2 later *(runner-up)*
The same Rust core is compiled to WebAssembly for an installable offline web app, with Tauri added as a native shell when needed.
- **Pros:** zero-install access from any browser; static hosting; fastest path to a first release.
- **Cons:**
  - Two runtime environments for the core (WASM now, native later) and a WASM bindings layer to maintain (D7).
  - Browser storage is subject to eviction, which is weakest on iOS (D4).
  - Web APIs fall short on some platforms, e.g. no Web Bluetooth on iOS (D5).
  - Its main advantage (time to first release) is not a driver for this project.

### Considered and rejected
- **Electron:** ruled out by the owner as legacy technology. Also desktop-only.
- **A: PWA with TypeScript throughout:** weaker guarantees for the math core (D3), browser-storage durability (D4), and limited native APIs (D5).
- **D: Dioxus (Rust UI + core):** one language end to end, but a far thinner UI ecosystem (D9) and less mature mobile and desktop
  renderers. It remains eligible in a different role: as the **UI framework inside Tauri** it is a candidate for ADR-0004.
- **E: Leptos:** a Rust web UI framework. Like Dioxus-web, it's a **UI-framework candidate for ADR-0004** and fits inside Tauri.
- **F: Native Rust GUI toolkits (Slint, egui, iced, GPUI):** mobile support is limited or immature (D2), and they have thinner widget ecosystems (D9).
- **G: Capacitor / Flutter / React Native:** no Rust core alignment (D3), and their desktop stories are weaker than Tauri's.

### Finalist scoring

| Driver | **B: Tauri 2** | C: PWA + WASM → Tauri |
|---|---|---|
| D1 Offline | ✅ | ✅ |
| D2 Phone + desktop | ✅ (installed apps) | ✅ |
| D3 Core correctness | ✅ | ✅ |
| D4 Durability | ✅ native storage | ⚠️ browser storage until the Tauri shell exists |
| D5 Native capabilities | ✅ | ⚠️ limited on iOS until the Tauri shell exists |
| D6 Sync-ready | ✅ | ✅ |
| D7 Runtime simplicity | ✅ one native core | ⚠️ WASM + native, bindings layer |
| D8 Agent-friendly | ⚠️ native builds (mitigated) | ✅ / ⚠️ two toolchains |
| D9 UI ecosystem | ✅ | ✅ |

## Decision
**Option B.** BrewTheory ships as **Tauri 2 native apps** for desktop and mobile. The domain and calculation logic is
a **Rust core**, and the UI uses web technology (framework chosen in ADR-0004).

Architectural rules from day one:

1. **Core purity.** Domain and calculation logic lives in a dedicated crate with no I/O: no storage, network, clock, randomness,
   or Tauri dependency. Inputs come in and results go out. It is tested with `cargo test` and `proptest`, with no app build needed.
   (A side benefit: it could still target WASM later without changes. See the revisit triggers.)
2. **Thin, typed command layer.** The Tauri command layer is a thin adapter between the UI and the core. It contains no business
   logic. Command signatures generate TypeScript types (e.g. via tauri-specta or an equivalent; this is for the tooling ADR),
   so the UI and core can't drift apart.
3. **Platform services behind traits.** Persistence, import/export, and later sync and device I/O are Rust traits with
   Tauri-side implementations. They are mockable in tests.
4. **Browser-runnable UI for development.** The UI can run in a plain browser dev server against mocked commands, so agents can
   iterate on and test the UI (component and E2E tests) without native builds.
5. **No server required.** Every feature works on the device alone. Sync, when it comes, is additive.

**Revisit triggers:**
- **Zero-install web access becomes a goal** (e.g. sharing or community features). Because of rules 1 and 2, adding a web
  build (the core compiled to WASM behind the same command interface, as in Option C) is an *additional target*, not a rewrite.
- Tauri mobile proves too immature for core flows on iOS or Android.
- iOS distribution friction becomes unacceptable for personal use.

## Consequences
- **Positive:**
  - The core runs natively everywhere, with Rust's guarantees and property tests.
  - Native storage and APIs from day one.
  - One runtime model for the core.
  - The web UI ecosystem remains available.
  - A web target stays possible later.
- **Negative / accepted trade-offs:**
  - An installed app is required on every device.
  - iOS signing and distribution overhead (an Apple Developer Program membership, and Mac hardware for iOS builds).
  - Per-platform CI and builds.
  - Slower native build loops (mitigated by rule 4 and core-only tests).
  - Mobile Tauri is less battle-tested than desktop.
- **Follow-ups:**
  - **Spike (M0):** a "hello calculator" Tauri 2 app (Rust core crate + command layer + minimal web UI) built and run on desktop,
    Android, and iOS. Measure build and iteration times, confirm the typed-command TS generation, and confirm the browser-mock dev loop.
    Note any Tauri mobile rough edges.
  - **ADR-0003:** Rust core conventions: units and quantities representation, numeric precision, error model, crate layout.
  - **ADR-0004:** UI framework. Candidates include TS frameworks and Rust UI frameworks (Leptos, Dioxus).
  - **ADR (pre-M2):** local storage engine (e.g. SQLite via a Tauri plugin or directly from Rust). **ADR (later):** sync approach.
  - **ADR:** repo layout, tooling, CI (Cargo workspace + JS workspace; desktop and mobile build matrix; signing secrets handling).

## References
- [Vision](../vision.md) · [Inventory: answers to open questions](../inventory/README.md#open-questions-for-the-reinvisioning)
- Tauri 2 documentation (desktop and mobile targets, commands, plugins, distribution)
- storytold/artcraft, an example of a Tauri + Rust core + web UI app
- Ink & Switch, "Local-first software" (2019)
- Rust GUI landscape: areweguiyet.com; Dioxus, Leptos, Slint, egui, iced, GPUI project docs

## Status history
- 2026-12-14: proposed
- 2026-12-14: accepted
