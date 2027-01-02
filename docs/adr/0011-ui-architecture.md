---
id: ADR-0011
title: UI architecture, our own small router and plain React state
status: accepted
date: 2026-12-24
deciders: [Joshua Farr]
supersedes: null
superseded_by: null
related: [ADR-0002, ADR-0004, ADR-0008, ADR-0010, SPEC-0002, PLAN-0004]
---

# ADR-0011: UI architecture, our own small router and plain React state

## Context
[ADR-0004](0004-ui-framework.md) chose React and left the UI architecture open: routing, async state for commands, forms, and
local state, plus React conventions for agents. [ADR-0008](0008-code-organization.md) has since settled the folders, and
[ADR-0010](0010-ui-components-and-styling.md) the components and styling. [PLAN-0004](../plans/completed/0004-calculator-shell.md) builds
the first real screens, so the rest has to be decided now.

What M1 needs is small:
- **Four kinds of screen:** home, a calculator, Units, and About, with sheets on top of some of them.
- **Back works everywhere.** Android back and the home control lead from a calculator to home (SPEC-0002 R-3). Units returns to
  where the brewer was (R-4). ADR-0010 wants Android back to close an open sheet.
- **All data is local.** Commands answer from the Rust core on the same device. Nothing is fetched, retried, or shared
  with a server.
- **Some state outlives a screen.** Unit preferences affect every calculator. A calculator's inputs and one-off switches
  survive a visit to home or Units (R-15).

## Decision drivers
- **D1 Back is right** on every platform, sheets included.
- **D2 Agent-friendliness:** familiar patterns, with few ways to get them wrong (ADR-0004 D1).
- **D3 Small first load** on a phone (ADR-0004 D3).
- **D4 Few dependencies** to license, update, and audit (ADR-0005 Decision 6).
- **D5 Room to grow** to M2's recipes and batches.

## Options considered: navigation

- **1A: Our own router on the History API.** A typed list of screens and one module that reads and writes history.
  **Pros:** almost no code to ship; sheets and screens share one history model that we control. **Cons:** we own its edge cases
  and tests. It has no nested routes, loaders, or navigation blocking.
- **1B: React Router 8.** **Pros:** the most training data; everything M2 might want. **Cons:** the largest option in its
  data-router form, and most of it is for loading remote data. Sheets in history are still our own code. Agents mix up its
  several modes and major versions.
- **1C: TanStack Router.** **Pros:** the best typed routes and parameters. **Cons:** large for four screens, with less
  training data. Sheets are still ours.
- **1D: wouter.** **Pros:** tiny, with a familiar API. **Cons:** it saves only the path matching, which is the easy part. Its
  license, the Unlicense, isn't on our allowed list, so it needs an exception.
- **1E: No history, only React state.** **Pros:** the simplest code. **Cons:** Android back would leave the app from any screen
  unless we handle its event ourselves, and a reload loses the screen.

## Options considered: shared state and command calls

- **2A: React context, reducers, and hooks.** **Pros:** no dependency, and the most familiar to agents. **Cons:** every
  consumer of a context renders when it changes, so contexts must be split with care. We write the "latest answer wins" rule
  ourselves.
- **2B: TanStack Query for commands,** as ADR-0004 suggested. **Pros:** well known; handles pending, error, and
  out-of-order answers. **Cons:** its value is caching, retrying, and refetching remote data. Here a cached answer is a risk: after a
  preference change every cached calculator answer is wrong until something invalidates it. It doesn't hold the form's state.
- **2C: A store library (Zustand or Jotai).** **Pros:** small; components can subscribe to part of the state. **Cons:** solves a
  rendering problem we haven't measured, and adds a second way to share state.
- **2D: Keep the form's state in the Rust session.** **Pros:** one source of truth. **Cons:** typing would wait for a round trip, and the
  mock would have to act like a session, but it may only answer from fixtures.

## Measured
The same four-screen app, with three lazily loaded screens, built with Vite 8.4.4 and React 19.3.1 on 2026-12-24. Sizes are all
JavaScript, gzip level 9.

| | Bundle | Added to plain React (66.9 KiB) |
|---|---|---|
| **1A: our own router**, with sheets | 67.5 KiB | **+0.6 KiB** |
| 1B: React Router 8.5.5, data router | 96.6 KiB | +29.7 KiB |
| 1B: React Router 8.5.5, `<BrowserRouter>` | 79.6 KiB | +12.7 KiB |
| 1C: TanStack Router 1.172.1 | 91.7 KiB | +24.8 KiB |
| 1D: wouter 3.13.0 | 69.2 KiB | +2.3 KiB |
| 2B: TanStack Query 5.108.9 | 76.7 KiB | +9.8 KiB |
| 2C: Zustand 5.1.1 | 67.4 KiB | +0.5 KiB |
| 2C: Jotai 3.1.1 | 70.0 KiB | +3.1 KiB |

The 1A prototype also ran in Playwright's Chromium and WebKit under our security policy:
- **Back, Escape, Escape twice, and the Close button** each closed the sheet and left the calculator open, with one history
  entry removed.
- **Two quick clicks on Back** from Units went back once, to the calculator. A reload kept the screen, and Home then worked.
- **WebKit didn't return focus** to the button that opened the sheet, because it doesn't focus a button on click. Chromium did.
- **A lazy screen blanked the page for about 300 ms** on its first visit, because React delays replacing a Suspense fallback.
  With the screen change in a transition, the blank time was 0, and the screen showed within 23 ms in Chromium and 52 ms
  in WebKit.

**Not tested:** real devices and the native webviews. From the source of Tauri 2.13.1 and wry 0.58.2:
- **Android:** Tauri turns off wry's back handler. Its own `AppPlugin` goes back in the webview's history when it can, and
  otherwise lets the system leave the app. That needs no code from us, as long as nothing listens for its `back-button` event.
- **iOS:** the edge swipe is off by default in wry, and Tauri has no setting for it.
- **Paths:** Tauri serves `index.html` for a path it doesn't know, so a reload on `/units` works.

| Driver | **1A: own** | 1B: React Router | 1C: TanStack | 1D: wouter | 1E: no history |
|---|---|---|---|---|---|
| D1 Back is right | ✅ | ⚠️ sheets are ours | ⚠️ sheets are ours | ⚠️ sheets are ours | ❌ |
| D2 Agent-friendliness | ⚠️ ours to learn | ✅ | ⚠️ | ✅ | ✅ |
| D3 Small first load | ✅ | ⚠️ | ⚠️ | ✅ | ✅ |
| D4 Few dependencies | ✅ | ⚠️ | ⚠️ | ⚠️ license | ✅ |
| D5 Room to grow | ⚠️ | ✅ | ✅ | ⚠️ | ❌ |

| Driver | **2A: React** | 2B: Query | 2C: store | 2D: Rust session |
|---|---|---|---|---|
| D2 Agent-friendliness | ✅ | ✅ | ✅ | ⚠️ |
| D3 Small first load | ✅ | ⚠️ | ✅ | ✅ |
| D4 Few dependencies | ✅ | ⚠️ | ⚠️ | ✅ |
| D5 Room to grow | ⚠️ | ✅ | ✅ | ❌ |

## Decision
We will take **Options 1A and 2A**: our own small router on the History API, and plain React for state, command calls, and
forms. The app is too small to repay a library, and the hard part, sheets that close with back, would be ours either way.

### 1. Navigation
- `src/navigation/` is the only code that touches `window.history` or `location`. It exports a typed union of screens, a
  provider, and the actions below. Screens never build paths.
- **Paths:** `/`, `/calculators/<id>`, `/units`, and `/about`. An unknown path or calculator shows home.
- **Three actions:** open a screen, open a sheet, and go back. The first two add a history entry, which records its depth and
  the open sheet's name.
- **Every visible way back uses "go back",** including the home control on a calculator. It never adds an entry for home, so
  Android back on home leaves the app. If there is nothing to go back to, it replaces the entry with home.
- **Repeated presses count once** until the browser reports that it went back.

### 2. Sheets
- A sheet is open exactly when the current history entry names it. Its Close button and Escape go back, and the dialog then
  follows. No component keeps its own "is open" state.
- The sheet component remembers the control that opened it and returns focus to it, because WebKit doesn't.

### 3. Loading screens
- Home is in the first chunk. The calculator, Units, and About screens are loaded with `React.lazy`.
- **A screen change is a React transition,** so the old screen stays until the new one is ready. An update from
  `useSyncExternalStore` is never a transition, so the provider keeps the current screen in React state.
- After a screen change, focus moves to the new screen's heading, and the document title changes with it.
- An error boundary around the screen shows a message and a way home, so a failed screen never leaves the app blank.

### 4. State
Keep state in the lowest place that works:

| State | Lives in |
|---|---|
| One control's or screen's temporary state | `useState` in that component |
| Unit preferences, and each calculator's inputs and one-off switches | `src/session/`: providers above the screens, one context for each concern |
| Which screen and sheet are open | `src/navigation/` |
| Anything saved to disk | The Rust core, through commands. The UI never uses browser storage; only the mock client may |

`src/session/` is a shared module like `components/` (ADR-0008), so the calculator and units features can both use it without
importing each other.

### 5. Command calls
- Components call commands through `useCommands()`, from an event handler where there is an event. An effect calls one only to
  load what a screen needs to show.
- **Only the answer to the latest request is used.** One shared hook does this for requests that follow typing. No component
  writes its own.
- **Answers aren't cached** between screens. The core is asked again.
- A pending, failed, or successful call is one discriminated union, as `CommandResult` is today, not several booleans.

### 6. Forms
- Fields are controlled inputs, and their raw text lives in state. **An answer never rewrites the text of a field being
  typed in,** because that moves the cursor and fights the brewer.
- No form or validation library: the core validates (ADR-0003).

### 7. React conventions
- **Don't use an effect to compute state from props or state.** Compute it while rendering. Effects are for things outside
  React: history, focus, dialogs, timers, and loading.
- **Every effect cleans up,** and works when StrictMode runs it twice.
- **Don't add `useMemo`, `useCallback`, or `memo` without a measured reason** or a dependency that needs a stable identity.
- **Reset a component by changing its `key`,** not with an effect. Each calculator is keyed by its id.
- **Use a reducer** when one event changes several values together.
- **Don't silence the React hooks lint rules.** An exception needs a reason in the comment.

### Revisit when
- M2 needs nested screens, several parameters in a path, or a warning before leaving unsaved work: look at 1B and 1C again.
- Profiling shows that context updates make typing slow on a phone: Zustand (2C) is the first candidate.
- The app gets remote data, such as sync: look at 2B again.

## Consequences
- **Positive:** back behaves the same for screens and sheets. There is no new dependency, and almost no added JavaScript.
  Replacing the router later touches one module, because screens use only its actions.
- **Negative / trade-offs accepted:**
  - We own the router and its tests, and agents have to learn it from the code.
  - Native behavior is read from source, not proven. PLAN-0004/T3 tests it before T9 builds on it.
  - The conventions in sections 5 to 7 mostly depend on review. The hooks lint catches only some of them.
- **For PLAN-0004:**
  1. T3 checks Android back, and whether the iOS edge swipe can be turned on. SPEC-0002 R-3 names the swipe as an extra.
     Turning it on needs a native call in the app crate, where `unsafe` code is denied by default. If it isn't worth that, the
     owner decides what happens to R-3.
  2. T8 builds the sheet with its open state and close request passed in, and with focus return. T9 connects it to history.
  3. T9 adds a lint rule that rejects `history`, `location`, and browser storage outside the modules allowed to use them.
- ADR-0004's UI architecture follow-up is closed. Its **testing strategy** and **performance budget** follow-ups stay open.

## References
- [ADR-0004](0004-ui-framework.md) § Follow-ups, [ADR-0008](0008-code-organization.md) Decisions 2 and 4,
  [ADR-0010](0010-ui-components-and-styling.md) Decision 1
- [SPEC-0002](../specs/0002-calculator-shell-and-brew-day-ergonomics.md) R-3, R-4, R-11, and R-15
- Tauri 2.13.1: `mobile/android/src/main/java/app/tauri/AppPlugin.kt`, `src/manager/mod.rs` (`get_asset`)
- wry 0.58.2: `src/android/kotlin/WryActivity.kt`, `src/lib.rs` (`back_forward_navigation_gestures`)
- React, [You Might Not Need an Effect](https://react.dev/learn/you-might-not-need-an-effect)

## Status history
- 2026-12-24: proposed; the owner's merge accepts it
