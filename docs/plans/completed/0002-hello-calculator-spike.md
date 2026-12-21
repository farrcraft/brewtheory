---
id: PLAN-0002
title: Hello calculator spike (uom core, mobile projects and CI, WebKit E2E, citation check, measurements)
status: done
created: 2026-12-15
updated: 2026-12-20
spec: null               # infrastructure plan; implements the Spike 1 follow-ups of ADR-0002 to ADR-0005 (no product spec)
milestone: M1
adrs: [ADR-0002, ADR-0003, ADR-0004, ADR-0005]
---

# PLAN-0002: Hello calculator spike

## Scope
This is **Spike 1** from [ADR-0002](../../adr/0002-platform-and-local-first-architecture.md), with the follow-ups that
[ADR-0003](../../adr/0003-rust-core-conventions.md), [ADR-0004](../../adr/0004-ui-framework.md), and
[PLAN-0001](0001-repo-skeleton.md#retro-on-completion) attached to it. [M1](../../roadmap/M1-calculators.md#specs)
makes it the milestone's first plan: it runs alongside spec drafting and **must finish before the first spec's
implementation plan is approved**, because it can trigger ADR-0003's `uom` fallback.

It delivers one thin vertical slice, the **hello calculator**: a gravity reading in SG, converted to °Plato in the Rust
core, sent through a typed Tauri command to a minimal React screen, and running on desktop, Android, and iOS. Around
that slice it builds the infrastructure the four calculator specs need: mobile projects and CI, WebKit E2E, and the
formula-citation check. It also takes the measurements that the mobile performance-budget ADR needs.

This is infrastructure, so it has no product spec. Its verification targets are the plan criteria (**PC-n**) below.

**Relationship to SPEC-0001 and SPEC-0002.** The slice touches rules that the accepted
[SPEC-0001](../../specs/0001-units-scales-and-preferences.md) defines: the gravity limits, the SG → °P conversion and its
source, and the `{value, unit}` boundary shape. Where it does, it **follows** SPEC-0001, so the code can be kept. But it
**claims no SPEC-0001 or SPEC-0002 acceptance criteria**. Their implementation plans own those ACs, and they may reshape
or replace anything built here. In particular, this plan does **not** build:
- the °P → SG inverse, °Brix, color, carbonation, or any other unit beyond those listed in T1;
- locale-aware formatting (SPEC-0001 R-23), unit preferences, or persistence;
- the calculator shell, the home screen, or any SPEC-0002 ergonomics. The spike screen is throwaway, and SPEC-0002's
  plan replaces it;
- the native UI smoke test of SPEC-0002 AC-34. This plan gives that test its `mobile` workflow and a launch smoke, and
  T7 records how AC-34 could be driven.

**Time-box: seven task sessions.** M1 lists infrastructure creep as a risk. If a task overruns by more than one extra
session, stop, record what's blocking in the Changelog, and ask the owner whether to cut scope. Per the
[M1 risks](../../roadmap/M1-calculators.md#notes--risks), if Tauri mobile is blocked, the desktop path still ships and the
gap is recorded, not worked around.

### Plan criteria
- **PC-1 `uom` in the core.** *(The owner took the fallback after T1 (2026-12-16): the kinds below are hand-written
  newtypes, and `uom` is gone. See the [verdict](#uom-verdict-t1).)* `bt-units` defines `uom`-backed short aliases for every physical kind M1 uses (mass,
  volume, absolute temperature, temperature interval, time, pressure, volume rate) and a hand-written `Gravity` newtype
  with validating constructors. `°F ↔ °C` (absolute and interval) goes through `uom`.
- **PC-2 A verdict on `uom`.** Compile times with and without `uom`, and how readable compiler errors are on seeded
  mistakes, are measured against the [thresholds](#uom-fallback-thresholds) below. A recommendation is recorded:
  keep `uom`, or take ADR-0003's option-1B fallback. The owner decides.
- **PC-3 A cited calculation with a warning.** `bt-calc` has `Calculated<T>` and coded warnings (ADR-0003 Decision 3)
  and the hello calculation SG → °P. That calculation cites its source and states its validity range. It agrees with
  NBS C440 Table 114 within ±0.05 °P from 0 to 30 °P, returns a value with a warning outside that range, and is
  rejected with a coded error outside 0.950–1.300 SG. Golden tests and property tests cover it.
- **PC-4 The boundary works end to end.** The command takes and returns quantities shaped `{ value, unit }`. Warnings
  and errors cross as `{ code, params }` (ADR-0003 Decision 3). The TS bindings are generated, the mock client serves
  the command from fixtures (with no conversion code in TS), and the screen shows the core's formatted result. All of
  this works in the browser with mocks and in the desktop app with real Rust.
- **PC-5 The citation check.** A CI check (part of `just lint`) fails when a formula function or named numeric
  constant in the core lacks a source or a validity range. A deliberate violation shows it failing, then it is reverted.
  This meets the [M1 exit criterion](../../roadmap/M1-calculators.md#exit-criteria) on citations.
- **PC-6 WebKit E2E.** `just e2e` runs every Playwright test on Chromium and WebKit, locally and in CI, and the hello
  calculator test passes on both. WebKit stands in for WKWebView on macOS and iOS.
- **PC-7 Mobile projects.** Tauri's Android and iOS projects are generated and committed under `src-tauri/gen/`. The
  Rust mobile targets are pinned in `rust-toolchain.toml`. `just build-android` and `just build-ios` replace the stubs;
  `build-ios` runs on macOS only and says so elsewhere.
- **PC-8 The `mobile` workflow.** `.github/workflows/mobile.yml` (ADR-0005 Decision 7) runs on pushes to `main`, nightly,
  and by manual dispatch. It builds an unsigned Android APK and an iOS simulator app, installs each on an emulator or
  simulator, launches it, checks it's still running after the UI loads, and uploads a screenshot and the build
  artifacts. A run on the plan's branch is green. It is not a required check.
- **PC-9 Measurements.** The [Results](#results) section records:
  - JS bundle size (initial chunk, raw and gzip);
  - desktop installer, APK, and iOS app sizes;
  - cold start to first interactive screen on the Android emulator and the iOS simulator (CI and the owner's Mac). There
    is no physical Android device ([open question 1](#open-questions)), so these are emulator and simulator numbers only;
  - build and iteration times: incremental core rebuild, desktop dev start, Android and iOS builds;
  - the `uom` numbers from PC-2.
- **PC-10 Findings.** Results also records Tauri mobile rough edges, whether the browser-mock loop held up, and how
  SPEC-0002 AC-34 could be automated. The follow-ups (the performance-budget ADR, any `uom` swap) go in the retro and,
  where they are deferred, the backlog.

### `uom` fallback thresholds
Confirmed by the owner (2026-12-16, [open question 4](#open-questions)). Measured on the Windows dev box and on CI ubuntu, against a baseline of the same
code with plain `f64` aliases. Any one of these recommends the fallback:
- `uom` adds more than **30 s** to a clean `cargo build -p bt-calc`;
- an incremental `cargo check -p bt-calc` after a one-line edit in `bt-units` takes more than **5 s**;
- of **five seeded mistakes** (add a mass to a volume, pass a temperature where an interval is expected, pass a
  `Volume` where a `Mass` is expected, return the wrong alias, call a missing unit), more than one produces an error that
  doesn't name the quantity kinds involved within its first 10 lines.

## Approach
- **The slice.** In `bt-units`:
  - quantity aliases;
  - a `Gravity` newtype (canonical SG; `from_sg` rejects non-finite values and anything outside 0.950–1.300 SG);
  - BeerJSON unit codes for the units in this slice: `sg`, `plato`, `C`, `F`;
  - a minimal formatter that applies SPEC-0001's per-unit precision ("1.050", "12.4 °P"), with no locale yet.

  In `bt-calc`, `gravity_to_plato(Gravity) -> Calculated<Plato>`, using **Buhl's third-order fit** [S2, eq. 41]. It is
  the one cited fit that SPEC-0001's
  [Q6 check](../../specs/0001-units-scales-and-preferences.md#gravity-sg-plato-brix) found within tolerance, at 0.026 °P
  from Table 114. SG → °P is chosen because it has every property the spike needs to prove: it's non-linear, cited,
  range-limited, and warns.
- **Warnings across layers.** ADR-0003 puts `Calculated<T>` and warnings in `bt-calc`, but SPEC-0001 R-12 says a
  conversion outside its validated range also warns, and conversions live in `bt-units`. The plan keeps ADR-0003's
  layout: `bt-units` conversions return their value together with a plain *range check* (validated range and whether
  the input is inside it), and `bt-calc` turns that into a `CalcWarning`. That is an implementation detail inside the
  ADR, not a new decision, and the owner confirmed it ([open question 3](#open-questions)). If T1 or T2 finds it can't
  stay that way, they stop and raise it.
- **The command.** `convert_gravity(input: QuantityDto, to: GravityUnitDto) -> Result<GravityResultDto, ErrorDto>`, in
  the app crate. `QuantityDto` is `{ value, unit }`. The result carries the value, the core's display string, warnings
  as `{ code, params }`, and the model's source id. DTOs live in the app crate and map from core types (ADR-0003
  Decision 5). The **mock** answers from a fixture table keyed by input. Inputs it has no fixture for return a
  `mock.no_fixture` error, so the UI can never compute anything itself.
- **The citation check** is a new `cargo xtask check-citations`, run by `just lint`. It parses `bt-*` sources with `syn`
  (xtask only, so the core gets no new dependencies). Every public function in `bt-calc`, every `f64` const or static in
  any `bt-*` crate, and every public conversion function in `bt-units` must have a doc comment with a `# Source` heading
  and a `# Validity` heading. Exact definitional constants write "Exact by definition" under `# Validity`. T2 fixes the
  precise rule set and documents it in the xtask's module docs and `CLAUDE.md`.
- **Mobile.** Generated with `tauri android init` and `tauri ios init` per ADR-0005 Decision 2. `ios init` and iOS builds
  need macOS. The Windows dev box does the Android work (T4); T5 runs on the **owner's M1 Mac** (Apple silicon), in an agent
  session there ([open question 2](#open-questions)). CI's macOS runners then build iOS in the `mobile` workflow. The launch smoke stays at "installs, launches, keeps running, screenshot". The
  UI-level checks are SPEC-0002's.
- **Measurements** use repeatable commands, which are written into Results so that the performance-budget ADR's CI check
  can reuse them. Cold start uses `adb shell am start -W` (Android) and a WebView "interactive" timestamp sent from the UI
  through a debug-only log line (both platforms). Emulator and simulator numbers are recorded as such; they show
  relative changes, not real phone speed.

## Affected areas
| Path | Change |
|---|---|
| `crates/bt-units/` | Quantity aliases, `Gravity`, `Plato` (T2), unit codes, range checks, minimal formatter, tests; `uom` and `thiserror` dependencies; `approx` and `proptest` as dev-dependencies |
| `crates/bt-calc/` | `Calculated<T>`, `CalcWarning`, error enum, `gravity_to_plato`, golden and property tests |
| `Cargo.toml`, `Cargo.lock` | Workspace dependencies: `uom`, `thiserror`, `approx`, `proptest`, `syn` (xtask) |
| `xtask/` | `check-citations` |
| `apps/brewtheory/src-tauri/src/` | `convert_gravity` command and DTOs; `build.rs` and capability grant |
| `apps/brewtheory/src/` | Regenerated bindings; mock fixtures; the spike screen; component tests |
| `apps/brewtheory/e2e/`, `playwright.config.ts` | Hello-calculator E2E; WebKit project |
| `apps/brewtheory/src-tauri/gen/` | Generated Android and iOS projects (committed) |
| `apps/brewtheory/src-tauri/tauri.conf.json` | Mobile bundle settings (identifier, Android min SDK) as needed |
| `rust-toolchain.toml` | Android and iOS targets |
| `justfile`, `tools/repo-tools/src/doctor.ts` | `build-android`, `build-ios`, WebKit in `setup`; an optional mobile toolchain check (Android SDK, NDK, JDK) |
| `.github/workflows/ci.yml` | WebKit browser for `just e2e` |
| `.github/workflows/mobile.yml` | New |
| `renovate.json` | Any new pinned tool versions (e.g. NDK, emulator image) |
| `CLAUDE.md`, `README.md` | Mobile recipes, the citation rule, Android setup prerequisites |
| `docs/plans/`, `docs/roadmap/` | This plan's checklist, Results, retro; M1 status notes |

## Tasks

### T1: `bt-units` on `uom`, and the `uom` verdict
- **Criteria:** PC-1, PC-2
- **Depends on:** none · **Parallel:** yes, with T4 (no shared files) · **Actor:** agent · **PR:** yes
- **Work:**
  - Before adding `uom`, record the baseline: clean build and incremental check times of `bt-units` and `bt-calc`, with
    `f64` aliases for the same kinds (kept on a scratch branch; not merged).
  - Add `uom` (f64, SI, only the quantity features needed) and `thiserror`. Write the `units` aliases for mass, volume,
    temperature, temperature interval, time, pressure, and volume rate, with `°F ↔ °C` absolute and interval conversions.
  - Add `Gravity` with `from_sg` validation (SPEC-0001 limits) and the typed error enum. Add unit codes `sg`, `plato`,
    `C`, `F`, the range-check type, and the minimal per-unit formatter.
  - Tests: temperature golden values (152 °F = 66.666… °C; −40 °C = −40 °F; a 5 °C interval = 9 °F); a property test
    that `°F ↔ °C` round trips within 10⁻⁹ relative; rejection tests for non-finite and out-of-range SG.
  - Measure against the [thresholds](#uom-fallback-thresholds) (timings with `cargo build --timings`; the seeded
    mistakes in a scratch file, with the first 10 lines of each error kept). Record the numbers and a recommendation in
    [Results](#results).
- **Verification:** `just check` green. The Results table holds both baselines and the five error excerpts. If the
  recommendation is fallback, stop and ask the owner before T2.
- [x] done (PR: #18; recommends the fallback, so T2 waits for the owner)

### T2: `bt-calc` hello calculation and the citation check
- **Criteria:** PC-3, PC-5
- **Depends on:** T1 · **Parallel:** yes, with T4 · **Actor:** agent · **PR:** yes
- **Work:**
  - `Calculated<T> { value, warnings }`, `CalcWarning` (with stable codes, e.g. `calc.outside_validated_range`), and the
    `bt-calc` error enum with codes.
  - `gravity_to_plato`, with Buhl's cubic, its source [S2, eq. 41] and validity range in the doc comment, and its
    coefficients as cited constants.
  - Golden tests against NBS C440 Table 114 points from 0 to 30 °Bx (table cited in the test module, ±0.05 °P). A
    property test that °P increases with SG over 0.950–1.300. Warning tests at SG 1.140 and 0.990.
  - `cargo xtask check-citations`, added to `just lint`. Its rules are documented in the module docs and in a `CLAUDE.md`
    hard-rule line.
- **Verification:** `just check` green. PC-5 shown: removing the `# Source` heading from `gravity_to_plato` fails the
  check with a message naming the item; reverted. Output recorded in the PR description.
- [x] done (PR: #19)

### T3: The command, bindings, mock, spike screen, and WebKit E2E
- **Criteria:** PC-4, PC-6
- **Depends on:** T2 · **Parallel:** no · **Actor:** agent · **PR:** yes
- **Work:**
  - `convert_gravity` and its DTOs in the app crate, registered in `specta_builder`, `build.rs`, and the capability.
    Map core errors and warnings to `{ code, params }`; any internal failure becomes a generic code (ADR-0003).
  - Regenerate the bindings (`just bindings`). Add the mock fixtures: a normal value, a value with a warning, an
    out-of-range value, and `mock.no_fixture`.
  - The spike screen: one SG field, a convert action, and the result rendered from the core's display string, with
    warning and error codes shown as their code text. No styling work; SPEC-0002 replaces it.
  - Vitest: the screen renders each fixture case. Playwright: the hello-calculator flow, offline after load (as
    PLAN-0001 T6 set up).
  - Add a WebKit project to `playwright.config.ts`; install WebKit in `just setup` and in `ci.yml` (with
    `--with-deps` on Linux). Fix anything WebKit-specific that it finds.
- **Verification:** `just check` and `just e2e` green on Chromium and WebKit, locally and in CI. `just dev-app` shows a
  real conversion from Rust (checked as in PLAN-0001 T6, by reading the live DOM over the WebView2 debug port).
- [x] done (PR: #20)

### T4: Android project and local build
- **Criteria:** PC-7 (Android)
- **Depends on:** none · **Parallel:** yes, with T1 and T2 · **Actor:** agent · **PR:** yes
- **Work:**
  - Add the Android Rust targets to `rust-toolchain.toml`, then run `pnpm tauri android init` and commit `gen/android`
    (wrapper jar included). Check the generated files' licenses and the Gradle wrapper checksum.
  - Pin the JDK, NDK, and compile SDK versions the build uses. Android Gradle needs a JDK the plugin supports, and the dev
    box's default is JDK 25, so document `JAVA_HOME` and `ANDROID_HOME`/`NDK_HOME` in the README and teach the setup
    doctor an optional `--mobile` check.
  - Replace the `build-android` stub with an unsigned debug APK build (`tauri android build --debug --apk`, or
    `--target` as needed).
  - Check the capability and CSP still hold on Android, and that the app runs on the local emulator.
- **Verification:** `just build-android` produces an APK on the dev box. It installs and launches on the emulator,
  showing the app (a screenshot in the PR). `just check` green. The desktop `build` workflow is still green.
- [x] done (PR: #21)

### T5: iOS project, on the Mac
- **Criteria:** PC-7 (iOS)
- **Depends on:** T4 (toolchain file and recipe pattern) · **Parallel:** no · **Actor:** agent, in a session on the
  owner's M1 Mac ([open question 2](#open-questions)) · **PR:** yes
- **Work:**
  - Set up the Mac per the README (Xcode and its command-line tools, CocoaPods if Tauri needs it, `just setup`), and note
    any missing steps in the README. The Mac also confirms `just check` passes on macOS (ADR-0005 D2).
  - Add the iOS Rust targets to `rust-toolchain.toml` (`aarch64-apple-ios`, `aarch64-apple-ios-sim`, and
    `x86_64-apple-ios` for Intel simulators on CI runners, if needed).
  - Run `pnpm tauri ios init`, then review and commit `gen/apple`.
  - Replace the `build-ios` stub with an unsigned simulator build (`tauri ios build` for the simulator target, no
    signing). On non-macOS it prints that iOS builds need macOS and exits non-zero.
- **Verification:** `just build-ios` builds the simulator app on the Mac. It installs and launches in the simulator,
  showing the app (a screenshot in the PR). `just check` green on macOS and Windows.
- [x] done (PR: #24)

### T6: The `mobile` workflow
- **Criteria:** PC-8
- **Depends on:** T3, T4, T5 · **Parallel:** no · **Actor:** agent · **PR:** yes
- **Work:**
  - `mobile.yml`: triggers on push to `main`, a nightly schedule, and `workflow_dispatch`. Least-privilege permissions
    and SHA-pinned actions, following `build.yml`. Concurrency per ref.
  - **Android job** (ubuntu, KVM-accelerated emulator): build the APK, boot an emulator at a pinned API level, install,
    launch, wait for the UI, assert the process is still running, and capture a screenshot and logcat.
  - **iOS job** (macos): build for the simulator, boot a pinned simulator device, install, launch, wait, assert it is
    still running, and capture a screenshot and the system log.
  - Upload the APK, the simulator app, the screenshots, and the logs as artifacts. Add Renovate markers for the pinned
    tool versions.
  - Not a required check: it doesn't run on PRs (ADR-0005 Decision 7). For this PR only, also trigger it once on the
    branch.
- **Verification:** actionlint clean; a green run on the branch (link in the PR); a deliberate crash on launch (e.g. a
  panic in `run` behind a temporary env check) shown failing the smoke, then reverted.
- [x] done (PR: #25)

### T7: Measurements, findings, and close-out
- **Criteria:** PC-9, PC-10
- **Depends on:** T6 · **Parallel:** no · **Actor:** agent; iOS simulator measurements in a session on the owner's Mac ·
  **PR:** yes (docs, plus any measurement scripts)
- **Work:**
  - Take every PC-9 measurement with the commands written into [Results](#results). Measure three times each and
    record the median, with the machine, OS, and tool versions.
  - Record Tauri mobile rough edges, the browser-mock loop's state, and how SPEC-0002 AC-34 can be automated (e.g.
    WebDriver through Appium for the WebView, or the platform UI test frameworks), with a recommendation.
  - Write the retro. Add the follow-ups: the mobile performance-budget ADR (M1 key ADR), a short ADR superseding ADR-0003
    Decision 1 if the owner wants the `uom` fallback recorded there, and anything deferred (backlog). Close the plan (`done`, moved to `completed/`), and update M1's
    notes and the plans index.
- **Verification:** `just check` green. Every PC-9 row in Results has a value or a recorded reason why not.
- [x] done (PR: #28)

## Test strategy
| Criterion | Verification |
|---|---|
| PC-1 | Unit and property tests in `bt-units` (T1); `cargo xtask check-arch` still passes with `uom` on the allowlist |
| PC-2 | Timings and error excerpts in Results; owner decision recorded in the Changelog (T1) |
| PC-3 | Golden tests against NBS C440 Table 114; property test for monotonicity; warning and rejection tests (T2) |
| PC-4 | DTO mapping unit tests in the app crate; the bindings drift test; Vitest on fixtures; Playwright; a manual desktop run (T3) |
| PC-5 | A deliberate missing citation fails `just lint`, then is reverted (T2) |
| PC-6 | `just e2e` with Chromium and WebKit, locally and in the `ci` workflow (T3) |
| PC-7 | `just build-android` locally (T4); a CI simulator build (T5) |
| PC-8 | A green `mobile` run on the branch, and a deliberate launch crash failing it (T6) |
| PC-9, PC-10 | The Results section, reviewed by the owner (T7) |

## Risks & mitigations
- **Tauri mobile rough edges** (the Gradle/AGP and JDK versions, NDK linking on Windows, Xcode versions on runners).
  Pin every version that the build reads. Record each workaround in the Changelog. If a platform stays blocked for more
  than one extra session, stop and ask (the time-box); desktop still ships.
- **iOS work is split across machines.** iOS runs only on the owner's M1 Mac and on CI's macOS runners, so agents on
  the Windows dev box can't check it. T5 and the iOS part of T7 run in sessions on the Mac; `mobile.yml` guards iOS
  from then on. M1 only needs the simulator build.
- **No physical Android device.** Emulator start times don't show real-phone speed. The performance-budget ADR must
  say its Android numbers are emulator-relative, and it may set a budget that a later device measurement revisits.
- **Emulator flakiness in CI** (boot timeouts, KVM availability). Use a pinned system image with KVM on ubuntu runners,
  a boot timeout with one retry, and keep the workflow out of the required checks.
- **`uom` disappoints.** That's what PC-2 is for. The fallback is pre-decided in ADR-0003 (option 1B behind the same
  aliases), and T1 stops for the owner before T2 builds on it.
- **The citation check becomes busywork or is too loose.** Keep the rule small (two doc headings on a defined set of
  items) and let the formula specs extend it. Reviewers still check that the cited source says what the code does.
- **Toolchain download cost.** Pinning seven mobile targets in `rust-toolchain.toml` makes every CI job download them.
  Measure the effect in T4 and T5. If it's significant, propose installing mobile targets only in mobile jobs; that
  departs from ADR-0005 Decision 3, so it is raised with the owner, not done quietly.
- **Spike code mistaken for spec work.** The code follows SPEC-0001 but claims none of its ACs. The SPEC-0001 plan
  starts by reviewing it and may replace it.

## Rollback
Each task is its own PR and can be reverted alone. The core changes (T1, T2) are additive. Removing `gen/` and
`mobile.yml` returns the repo to desktop-only, as it was after PLAN-0001. If the owner chooses the `uom` fallback,
only the alias definitions in `bt-units` change.

## Results
Filled in by T1 (`uom`) and T7 (everything else).

| Measurement | Command | Value | Notes |
|---|---|---|---|
| `uom` clean build, `bt-calc` (with / without) | [timing script](#how-t1-measured) | Windows: 18.10 s / 5.72 s (+12.4 s). CI ubuntu: 7.85 s / 2.01 s (+5.8 s) | Threshold: +30 s. **Pass** |
| `uom` incremental check after a `bt-units` edit (with / without) | [timing script](#how-t1-measured) | Windows: 0.66 s / 0.58 s. CI ubuntu: 0.15 s / 0.14 s | Threshold: 5 s. **Pass** |
| `uom` seeded-mistake error readability (n of 5 pass) | [seeded mistakes](#seeded-mistakes) | 1 of 5 strictly; 3 of 5 leniently | Threshold: at most one may fail. **Fail** |
| JS initial chunk (raw / gzip) | `pnpm --filter brewtheory build`, then `node tools/repo-tools/src/measure.ts bundle` | 219.7 KiB / 68.2 KiB | One JS file (224,637 B) and one CSS file (364 B); gzip level 9. Vite prints 70.5 kB gzip at its default level |
| Desktop installer size (per OS) | `just build-desktop` (release, unsigned), in the `build` workflow ([50704370376](https://github.com/farrcraft/brewtheory/actions/runs/50704370376)) | Windows: MSI 2.05 MiB, NSIS 1.40 MiB. macOS: DMG 1.81 MiB (arm64). Linux: deb 1.94 MiB, rpm 1.95 MiB, AppImage 81.7 MiB | The AppImage bundles WebKitGTK; the others use the system WebView |
| Android APK size | Release: `node tools/repo-tools/src/android.ts build --apk` (and `--split-per-abi`), unsigned, on the dev box. Debug: `just build-android` | Release, unsigned: universal 18.0 MiB; per ABI arm64-v8a 5.72 MiB, armeabi-v7a 4.46 MiB, x86 6.17 MiB, x86_64 6.22 MiB | Debug: universal 535 MiB (dev box), x86_64 136 MiB (CI). Debug builds keep the Rust debug symbols |
| iOS simulator app size | `just build-ios` (debug); `node tools/repo-tools/src/ios.ts build --target aarch64-sim --no-sign` (release); in CI ([50704367608](https://github.com/farrcraft/brewtheory/actions/runs/50704367608)) | Release 3.2 MiB; debug 84 MiB | `du -sk` of `BrewTheory.app`. A device build needs signing ([M1 open question 2](../../roadmap/M1-calculators.md#open-questions)) |
| Cold start, Android emulator | `node tools/repo-tools/src/measure.ts android-start [--clear]`, after the app is installed | Dev box: interactive 3.17 s (first frame 1.69 s); first launch 3.94 s (2.23 s). CI: interactive 2.09 s (1.38 s); first launch 3.92 s (2.12 s); first launch on a just-booted emulator 4.90 s (2.44 s) | Debug build. "First frame" is `am start -W`'s TotalTime; "interactive" ends at the `ui-ready` line. "First launch" clears the app's data first |
| Cold start, iOS simulator (owner's Mac / CI) | `node tools/repo-tools/src/measure.ts ios-start --device "iPhone 17" [--app <path> --clear]` | Owner's Mac: not taken (owner, 2026-12-20: CI's macOS runner stands in). CI: interactive 2.27 s; first launch (reinstalled) 3.19 s; first launch on a just-booted simulator 13.7 s | Debug build. One CI cold-start run took 46.4 s (runs: 2.27, 2.09, 46.38 s): the median hides it, but a budget check must expect simulator outliers |
| Cold start, physical Android device | | n/a | No device available ([open question 1](#open-questions)) |
| Incremental core rebuild + test | Append a comment line to `crates/bt-units/src/format.rs`, then `cargo test -p bt-units -p bt-calc --locked` | 1.96 s | Dev box |
| Desktop dev start (`just dev-app`) | `node tools/repo-tools/src/measure.ts dev-start` (to the `ui-ready` line) | 7.79 s with nothing to rebuild; 16.66 s after a one-line `bt-units` edit | Dev box. Warm runs: 29.92 s (the session's first start), 7.79 s, 7.67 s |
| Android build (clean / incremental) | `just build-android` (debug, all four ABIs) on the dev box; "clean" removes the Android target directories and Gradle's build outputs, not its download cache. Incremental: after a one-line `bt-units` edit | Dev box: 5 min 29 s / 1 min 12 s. CI (x86_64 only, `rust-cache` warm): 1 min 15 s to 3 min 43 s | Dev box runs: 350, 242, 329 s / 131, 72, 54 s; a no-op build took 89 s, mostly Gradle. CI: the `just build-android` step in runs 50691498496 and 50704367608 |
| iOS simulator build (CI) | The `just build-ios` step of the `mobile` workflow | Debug: 2 min 10 s to 3 min 10 s. Release: 3 min 36 s | Runs 50691498496 (180 s), 50703605192 (190 s), 50704367608 (130 s; release 216 s). On the owner's Mac (T5): 71 s first, 27 s incremental |

**Machines and versions.** Dev box: Windows 11 Pro, AMD Ryzen 7 5800X (8 cores, 16 threads), 64 GB, NVMe SSD; Rust
1.99.1, Node 24.19.0, pnpm 12.29.0, Tauri CLI 2.13.1; Android emulator Pixel 9, API 35 (Android 15), x86_64. CI:
GitHub's `ubuntu-26.04` image (4 vCPU; the emulator at API 35 `google_apis` x86_64 with SwiftShader), `windows-latest`,
and `macos-26-arm64` with Xcode 26.6 (17F113) and an iPhone 17 simulator. Timings are medians of three runs, except where a row gives single CI runs or a range.
The cold starts use debug builds, because only those print the `ui-ready` line, so they include debug overhead; they
show relative changes, not phone speed.

**How "interactive" is measured.** A debug build prints `brewtheory: ui-ready` when the UI calls `app_info`, which it
does as soon as it mounts (T6). Android forwards stdout to logcat, and iOS to the unified log. On Android, `measure.ts`
times from the activity manager's `START` line to that line, both in logcat's clock. On iOS, it times from just before
`simctl launch` to the line's timestamp in `log show`. A CI check can reuse the same script.

### `uom` verdict (T1)
**Recommendation: take ADR-0003's option-1B fallback. Owner decision (2026-12-16): fallback taken.** T1 rewrote
`quantity.rs` with newtypes in the same PR (#18) and removed `uom` from the workspace and from the core allowlist in
`cargo xtask check-arch`. With the newtypes, all [five seeded mistakes](#seeded-mistakes) name both types.

- **Compile time is fine.** `uom` costs 6–12 s once, on a clean build, and nothing measurable incrementally.
- **Error readability fails the threshold.** Three of the five seeded mistakes, including the two most common ones
  (adding unlike quantities, passing the wrong kind), report typenum dimension exponents
  (`expected Z0, found PInt<UInt<UInt<UTerm, B1>, B1>>`) and never say "mass" or "volume". Rust prints the expanded
  `Quantity<…>` type, not the alias, so the aliases don't help. This hurts agents most, which is the driver (ADR-0003
  D4) the threshold guards.
- **Correctness needs a workaround (not a threshold, but it weighs on the verdict).** `uom` 0.38 rounds its US
  customary factors to seven significant digits: `volume::gallon` is 3.785412 L, and the pound, ounce, fluid ounce,
  and psi are rounded too. That fails SPEC-0001 R-6, AC-1, and AC-2, which need exact factors within 10⁻⁹. It also has
  no L/h or gal/h, which the boil-off rate needs. T1 works around both with exact units defined through `uom`'s
  `unit!` macro (`quantity::exact`). That macro only works with a crate-level `#[macro_use] extern crate uom` and
  absolute paths, and every caller must remember not to use `uom`'s own US units: one more rule to enforce.
- **What a fallback changes.** Only `crates/bt-units/src/quantity.rs`: hand-written newtypes (`Mass`, `Volume`,
  `Temperature`, `TemperatureDelta`, …) in SI base units, with the arithmetic M1 needs. The exact factors, unit codes,
  `Gravity`, range checks, formatter, errors, and their tests carry over. Newtype mismatches read "expected `Mass`,
  found `Volume`". The cost is hand-written arithmetic for each derived quantity, which ADR-0003 accepted for this
  case. A variant is newtypes that wrap `uom` privately; it keeps `uom`'s derived arithmetic internally but still
  needs every operator written out, so it saves little.
- **If `uom` is kept instead,** T2 proceeds on this PR's code as is, and `quantity::exact` becomes a rule for the
  SPEC-0001 plan (and a candidate for `cargo xtask check-arch` or `disallowed_types`).

#### How T1 measured
Wall-clock medians of three runs, from a script (not `cargo build --timings`, which reports per-crate times but not a
comparable total). Each run builds `bt-calc` from an empty target directory with `cargo build -p bt-calc`. For the
incremental number, it edits a doc comment in `bt-units/src/format.rs`, then times `cargo check -p bt-calc`. The
baseline is this PR's code with `quantity.rs` swapped for plain `f64` aliases (the same functions, no `uom`), on the
scratch branch `plan-0002/t1-baseline` (not merged; deleted after T1). CI ran a temporary workflow on the T1 branch
(4 vCPU `ubuntu-latest`, run 49863205822), removed before merge. Windows: the dev box, Rust 1.99.1.

#### Seeded mistakes
A scratch crate using the `bt-units` aliases as `bt-calc` code would, one mistake per feature flag, `cargo check` on
Windows. The first lines of each error (paths shortened):

1. **Add a mass to a volume. Fail.**
   ```text
   error[E0308]: mismatched types
     |     let total = grain + water;
     |                         ^^^^^ expected `Z0`, found `PInt<UInt<UInt<UTerm, B1>, B1>>`
     = note: expected struct `Quantity<dyn Di... = Z0>, dyn uo...econd>, _>` (`Z0`)
                found struct `Quantity<dyn Di... = Z0>, dyn uo...econd>, _>` (`PInt<UInt<UInt<UTerm, B1>, B1>>`)
     = note: the full name for the type has been written to '….long-type-….txt'
   ```
2. **Pass a temperature where an interval is expected. Fail strictly; it names `TemperatureKind` but neither type.**
   ```text
   error[E0308]: mismatched types
     |     heat_by(strike);
     |     ------- ^^^^^^ expected trait `Kind`, found trait `TemperatureKind`
     = note: expected struct `Quantity<(dyn D...tatic), _, _>`
                found struct `Quantity<(dyn D...tatic), _, _>`
   ```
3. **Pass a volume where a mass is expected. Fail.**
   ```text
   error[E0308]: mismatched types
     |     grain_bill(water);
     |     ---------- ^^^^^ expected `Z0`, found `PInt<UInt<UInt<UTerm, B1>, B1>>`
     = note: expected struct `Quantity<(dyn D...tatic), (dyn u...tatic), _>`
                found struct `Quantity<dyn Di... = Z0>, dyn uo...econd>, _>`
   ```
4. **Return the wrong alias. Fail strictly; only the echoed source line shows `Mass` and `Volume`.**
   ```text
   error[E0308]: mismatched types
   33 | fn m4() -> Mass {
      |            ---- expected `Quantity<_, _, f64>` because of return type
   34 |     Volume::new::<liter>(20.0)
      |     ^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Z0`, found `PInt<UInt<UInt<UTerm, B1>, B1>>`
   ```
5. **Call a missing unit. Pass.**
   ```text
   error[E0425]: cannot find type `us_galon` in module `exact::volume`
      |     Volume::new::<exact::volume::us_galon>(5.0)
      |                                  ^^^^^^^^
      = similarly named struct `us_gallon` defined here
   ```

**After the fallback: 5 of 5 pass.** The same mistakes against the newtypes:

| # | First error line |
|---|---|
| 1 | ``grain + water`` → expected `Mass`, found `Volume` (and "expected because this is `Mass`") |
| 2 | ``heat_by(strike)`` → expected `TemperatureDelta`, found `Temperature` |
| 3 | ``grain_bill(water)`` → expected `Mass`, found `Volume` |
| 4 | wrong return → expected `Mass` because of return type … expected `Mass`, found `Volume` |
| 5 | ``Volume::from_us_galons`` → no associated function `from_us_galons` found for struct `Volume`, then lists `Volume::from_liters`, `from_us_gallons`, … |

**Build cost after the fallback:** the newtypes add no dependencies, so a clean build costs what the `f64` baseline
does. Re-timing on the dev box (2026-12-16) was too noisy to show more: run together, the baseline ranged 4.3–13.7 s,
and the newtypes measured 13.05 s (median of five, 12.1–13.6 s), with an incremental check of 1.2 s.

### Findings (T7, PC-10)

#### Tauri mobile rough edges
None blocked the spike, and none needed a hand edit of the generated projects beyond T4's test-dependency removal. They
are listed so the specs' plans and the release ADR don't rediscover them.

| Where | Rough edge | State |
|---|---|---|
| Android, Windows | Kotlin's incremental compiler fails to close its caches when the Cargo registry and the repo are on different drives ("different roots"), prints a stack trace, then compiles non-incrementally (T4) | Harmless; the build succeeds |
| Android | The template's Gradle options (`android.builtInKotlin=false`, `android.newDsl=false`, `android.proguard.failOnMissingFiles=false`) are deprecated in AGP 9; Tauri keeps them until Tauri 3 (T4) | Left as generated |
| Android | The template sets Java 8 source and target, which JDK 25's `javac` calls obsolete; the Gradle daemon pin to JDK 17 avoids it (T4) | Pinned |
| Android | The manifest asks for `INTERNET`, which only `tauri android dev` needs. An offline app shouldn't ship it (T4) | For the release ADR |
| Android | `just deps` doesn't check Gradle dependencies' licenses; T4 checked them by hand | [Backlog](../../roadmap/backlog.md#from-plan-0002) |
| Android CI | Gradle downloads its plugins from Maven Central on every run. The first `mobile` run on `main` ([50703605192](https://github.com/farrcraft/brewtheory/actions/runs/50703605192)) failed when Maven Central answered `429 Too Many Requests`. `setup-java`'s Gradle cache only saves after a successful run | [Backlog](../../roadmap/backlog.md#from-plan-0002); the workflow isn't a required check |
| Android | Debug APKs are huge (561 MB universal, 152 MB x86_64 in T4), almost all debug symbols; see the release sizes in [Results](#results) | Expected |
| iOS | The template's `Podfile` names a `brewtheory_macOS` target that doesn't exist; nothing runs CocoaPods (T5) | Left as generated |
| iOS | Tauri's iOS entry point forwards stdout to the unified log, not to `simctl launch --stdout` (T6) | The smoke and `measure.ts` read the unified log |
| iOS | The first launch on a just-booted simulator shows a blank page for several seconds before WebKit lays out the UI (T5); see the cold-start rows | Measured separately |
| iOS | The WebKit inspector wraps every command in its `Target` domain, so CDP tools such as Playwright can't attach to WKWebView (T5) | Shapes the AC-34 recommendation below |
| Bindings | tauri-specta types every `f64` as `number \| null` and splits structs with an `Option` field into `_Serialize` and `_Deserialize` types (T3) | For SPEC-0001's plan |
| Toolchain | The four Android and two iOS Rust targets in `rust-toolchain.toml` raised "Install the pinned Rust toolchain" from about 9 s to 16–21 s in every CI job that runs it (ci runs [49960143118](https://github.com/farrcraft/brewtheory/actions/runs/49960143118) before T4, [50703745249](https://github.com/farrcraft/brewtheory/actions/runs/50703745249) after T5) | About 10 s a job: not worth departing from ADR-0005 Decision 3 |

#### The browser-mock loop
It held up. The spike screen was built in `just dev` and tested by Vitest and Playwright against the mock (T3), and the
native checks in T3 to T5 (desktop, Android emulator, iOS simulator) found no UI difference from the browser build. The `mock_fixtures` test, which runs each fixture through the real
command, kept the mock honest: the fixtures can't drift from Rust, and the mock can't compute anything.

One limit will matter soon. The mock answers only inputs it has a fixture for, and anything else is `mock.no_fixture`.
That suits a convert button and a fixed E2E script, but SPEC-0002 updates results live as the brewer types, so in
`just dev` every keystroke between fixture values ("1", "1.", "1.0") shows the error. SPEC-0002's plan should choose
how the mock covers live input. Options: more fixtures plus a "no result yet" state for `mock.no_fixture`, or serving
the real core to the browser build (for example compiled to WebAssembly), which keeps the math in Rust but adds a
build target and is an architectural decision (an ADR).

#### Automating SPEC-0002 AC-34
AC-34 needs, on both the Android emulator and the iOS simulator: the primary result in view when the reference
calculator opens; no clipped text and no horizontal scroll with the operating system's text size at its largest
setting up to 200 %; and a decimal keyboard for a numeric field. The text-size setting is a command on both platforms
(`adb shell settings put system font_scale 2.0`; `xcrun simctl ui <device> content_size accessibility-extra-extra-extra-large`).
The checks themselves need the DOM (an element's bounds, `scrollWidth` against `clientWidth`, `inputmode`) and the native
keyboard.

| Option | Android | iOS | Assessment |
|---|---|---|---|
| **Appium** (UiAutomator2 and XCUITest drivers, a WebdriverIO client), switching between the native and `WEBVIEW` contexts | Chromedriver attaches to the WebView, which Tauri makes debuggable in debug builds | Appium's remote debugger speaks the WebKit inspector's `Target`-wrapped protocol, so it reaches WKWebView in a debug simulator build | One test, both platforms. DOM checks in the web context, the keyboard in the native one. Costs: the Appium server and drivers (Apache-2.0) in CI, and building WebDriverAgent on the macOS runner (minutes) |
| **Platform UI test frameworks** (Espresso Web or UiAutomator; XCUITest) | Espresso Web reaches the DOM; UiAutomator sees only the accessibility tree | XCUITest sees WKWebView's accessibility tree and the keyboard, not the DOM | Two test suites in two languages, in the generated projects that `tauri … init` owns. No DOM on iOS, so "nothing scrolls horizontally" can only be inferred |
| **Extend `mobile-smoke.ts`** (CDP over the Android WebView's DevTools socket; a `Target`-domain shim over `ios_webkit_debug_proxy` on iOS, as T5 did by hand) | Works, as T4 showed | Works, as T5 showed, but the shim is ours to maintain | No new dependencies, but two hand-rolled protocol clients and no native keyboard check on iOS |

**Recommendation: Appium**, for SPEC-0002's plan to confirm. It is the only option that runs one test on both
platforms and reaches both the DOM and the native keyboard. Its cost is CI time in a workflow that already isn't
required. Adding it is a tooling choice the plan should record (in its approach, or an ADR if the owner wants one). Run
it in the `mobile` workflow after the launch smoke, against the same debug builds.

## Open questions
1. [x] **A physical phone for measurements.** Emulator and simulator start times don't reflect real devices. Is a
   physical Android phone available for T7's cold-start measurement?
   **Answer (owner, 2026-12-15):** no Android device. T7 records emulator and simulator numbers only, and the
   performance-budget ADR says so.
2. [x] **A Mac.** Does the owner have a Mac for running `tauri ios init` and the iOS build locally?
   **Answer (owner, 2026-12-15):** yes, an M1 Mac (Apple silicon). T5 and T7's iOS measurements run in agent sessions on it.
3. [x] **Where conversion warnings live.** The plan keeps ADR-0003's layout ([Approach](#approach)): `bt-units` returns
   range checks and `bt-calc` turns them into warnings. The alternative, one warning type in `bt-units` used by both
   crates, would change ADR-0003's crate contents table and need a superseding ADR.
   **Answer (owner, 2026-12-16):** keep ADR-0003's layout.
4. [x] **The `uom` thresholds** ([above](#uom-fallback-thresholds)).
   **Answer (owner, 2026-12-16):** the thresholds are fine as written.

## Changelog
- 2026-12-15: drafted
- 2026-12-15: recorded the owner's answers to open questions 1 and 2 (no Android device; an M1 Mac). T5 now runs on the
  Mac instead of generating the iOS project in CI; T7 measures emulators and simulators only.
- 2026-12-16: recorded the owner's answers to open questions 3 and 4 (warnings keep ADR-0003's layout; the `uom`
  thresholds stand). No open questions remain.
- 2026-12-16: approved by owner
- 2026-12-16: T1 implemented. How it differs from the task text:
  - **Exact US customary units.** `uom` rounds them (see the [verdict](#uom-verdict-t1)), so `quantity::exact` defines
    exact gallon, fluid ounce, pound, ounce, and psi units, plus L/h and gal/h, with `uom`'s `unit!` macro. Their factors
    are cited constants in `quantity::exact_factors`. Tests cover SPEC-0001 AC-1, AC-2, and AC-4 values, as a check
    that the aliases carry real units (the ACs themselves stay with SPEC-0001's plan).
  - **Timings came from a script, not `cargo build --timings`** ([how T1 measured](#how-t1-measured)).
  - **Recommendation: the option-1B fallback.** T2 waits for the owner's decision.
- 2026-12-16: **the owner took the `uom` fallback** (ADR-0003 Decision 1, option 1B, pre-decided there; no new ADR).
  In the T1 PR:
  - `quantity.rs` rewritten: `Mass`, `Volume`, `TemperatureDelta`, `Time`, `Pressure`, and `VolumeRate` come from one
    `linear_quantity!` macro (same-kind arithmetic, `f64` scaling and ratios). `Temperature` is hand-written, so two
    temperatures subtract to a delta and never add. The only cross-kind operators are rate × time and volume ÷ time.
    Each type has a named constructor and read-out per SPEC-0001 unit, and the exact factors are cited constants in
    `quantity::factors`.
  - `uom` removed from the workspace, `bt-units`, and the core allowlist in `xtask/src/arch.rs`, so adding it back
    is a visible, reviewed change.
  - PC-1 and the plan's other `uom` wording describe the plan as approved. The [verdict](#uom-verdict-t1) records what
    replaced it. ADR-0003 is unchanged: its Decision 1 names this fallback. The owner may still want a short
    superseding ADR, so a reader of ADR-0003 doesn't take `uom` as current (T7 lists it as a follow-up).
- 2026-12-16: T2 implemented. How it differs from the task text:
  - **`gravity_to_plato` returns `Result<Calculated<Plato>, CalcError>`**, not `Calculated<Plato>` as the Approach
    sketched, because ADR-0003 Decision 4 gives every public calculation that shape. The error fires only if the
    result isn't finite, which a valid `Gravity` never produces (a property test covers the whole accepted range).
    Out-of-limit gravities are rejected earlier, by `Gravity::from_sg`, and `CalcError` keeps their `units.*` code.
  - **`bt-units` gained a `Plato` newtype** (finite-only; °P input limits come with SPEC-0001's inverse), so the result
    is typed rather than a bare `f64`.
  - **The validated range is checked on the input SG, 1.00000–1.12913** (Table 114 at 0 and 30 °Bx), not on the
    output °P. Buhl's cubic gives −0.003 °P at SG 1.000, so an output check would warn on plain water.
  - **The citation rule set** (fixed here, as the Approach asked): public functions returning `Calculated` in any core
    crate; every `f64`/`f32` `const` or `static` in core crates, at any level; and every public free function in
    `bt-units` except a listed exemption set (`version`, `format::precision`, `format::format`, each with a reason;
    a stale entry is an error). Methods aren't checked: per-unit methods multiply by cited factor constants. The rules
    are in `xtask/src/citations.rs` and summarized in `CLAUDE.md`.
- 2026-12-16: T3 implemented. How it differs from the task text, and what later tasks inherit:
  - **The command's shapes.** `convert_gravity(input: QuantityDto, to: GravityUnitDto)`. `QuantityDto.unit` is a
    string, not an enum: it is the boundary shape for every quantity kind, and the core owns the code table, so an
    unknown code comes back as `units.unknown_unit`. `GravityUnitDto` is a `"sg" | "plato"` enum, with a test that its
    codes match `Unit::code`. Only SG input converts; any other known unit is `app.unsupported_unit` until SPEC-0001's
    plan adds the inverse. Params are a map of numbers and strings, and a missing limit is left out.
  - **The source id** (`buhl-2023-eq41`) lives in the app crate for now. SPEC-0001's plan should decide whether the
    core owns model ids, since R-9 and SPEC-0002's formula detail need them.
  - **Errors in TypeScript.** tauri-specta's binding throws the `ErrorDto` instead of returning a `Result`, so the
    Tauri client catches it and turns anything that isn't an `ErrorDto` (a rejected invocation, malformed arguments)
    into `app.internal`. `convertGravity` never rejects. Internal details go to stderr until there's a logging adapter.
  - **The mock can't drift.** Its fixtures are JSON (`src/commands/fixtures/convert-gravity.json`), and the app
    crate's `mock_fixtures` test runs each through the real command and requires the same answer. Arguments with no
    fixture get `mock.no_fixture`.
  - **tauri-specta rough edges (for T7's findings):** every `f64` is typed `number | null` in TypeScript (NaN
    serializes as `null`), and a struct with an `Option` field is split into `_Serialize` and `_Deserialize` types
    even when it only derives `Serialize` (specta-serde's phase split). The client aliases
    `GravityResultDto_Serialize` as `GravityResult`. SPEC-0001's plan should decide whether to live with both.
  - **Desktop check:** `pnpm tauri dev` with WebView2's debug port, driven over CDP: no mock banner; 1.05 → 12.4 °P,
    1.14 → 32.2 °P with `calc.outside_validated_range`, 1.4 → `units.out_of_range`, and 1.06 → 14.7 °P (a value the
    mock has no fixture for, so it came from Rust).
- 2026-12-16: T4 implemented. How it differs from the task text, and what later tasks inherit:
  - **What `tauri android init` generated** (Tauri CLI 2.13.1): AGP 9.5.2, Kotlin 2.2.10, compile and target SDK 37,
    min SDK 24. Its Gradle wrapper jar was the genuine Gradle 9.6.1 wrapper (checksum matched Gradle's published list)
    under a 9.9.2 distribution URL. T4 regenerated the wrapper at 9.9.2: the jar now matches 9.9.2's published
    checksum, and `gradle-wrapper.properties` pins `distributionSha256Sum`.
  - **Pins live in the Gradle project, one copy each.** The NDK is `ndkVersion = "28.2.13676358"` in
    `app/build.gradle.kts` (r28 aligns native libraries for 16 KB pages by default); the compile SDK is `compileSdk`
    there. The JDK is pinned with Gradle's daemon JVM criteria (`gradle/gradle-daemon-jvm.properties`,
    `toolchainVersion=17`) instead of a documented `JAVA_HOME`: Gradle finds an installed JDK 17 itself, so the dev
    box's default JDK 25 can stay on `JAVA_HOME` (checked: the daemon ran on 17 with `JAVA_HOME` on 25). The setup
    doctor and the build wrapper read these pins from the files. Renovate tracks AGP, Kotlin, AndroidX, and the
    wrapper (an `android` group); it doesn't track the NDK or JDK pins.
  - **`NDK_HOME` isn't a setup step.** `just build-android` runs `tools/repo-tools/src/android.ts`, which checks the
    toolchain (the same checks as `doctor.ts --mobile`), then runs `tauri android build --debug --apk` with `NDK_HOME`
    set to the pinned NDK inside the SDK. Extra arguments pass through (`just build-android --target x86_64`). The
    SDK comes from `ANDROID_HOME` or Android Studio's default location.
  - **Removed the template's unused test dependencies** (`junit` 4.13.2, which is EPL-1.0, and the AndroidX test
    libraries). There are no Android tests; SPEC-0002 AC-34 can add what it needs. Nothing else in `gen/android` was
    hand-edited.
  - **Licenses.** The generated project is Tauri's template (MIT or Apache-2.0) and Gradle's wrapper (Apache-2.0).
    Every app runtime dependency (`armReleaseRuntimeClasspath`: AndroidX, Material, Jackson, Kotlin and kotlinx,
    JetBrains annotations, Error Prone annotations, Guava listenablefuture, JSpecify) is Apache-2.0. **`just deps`
    doesn't check Gradle dependencies.** That was checked by hand here; T7 lists an automated check as a follow-up.
  - **Android on the dev box** (Windows 11, NDK r28, JDK 17 daemon, Pixel 9 API 35 x86_64 emulator):
    - the first build, all four ABIs, took 9 min 29 s (including Gradle's downloads);
    - with the Rust libraries already built, `just build-android` took 1 min 32 s, and an x86_64-only build after a JDK switch
      took 1 min 51 s;
    - the universal debug APK is 561 MB and the x86_64-only one 152 MB, almost all of it debug symbols. T7 measures
      release sizes.
    - Downloading the four Android Rust targets took about 18 s locally, a cost every CI job now pays (the plan's
      toolchain-download risk). T5 adds the iOS targets, and T7 measures the total.
  - **On the emulator:** it installed and launched (`am start -W`: cold start in 1.3 to 1.8 s). The version comes back
    from `app_info`, and with no mock banner, 1.06 SG → 14.7 °P (no fixture, so it came from Rust) and 1.14 SG →
    32.2 °P with `calc.outside_validated_range`. The capability needs no change: it grants the `main` window, which is
    also the window's label on Android. The CSP holds: the WebView (origin `http://tauri.localhost`) reaches IPC at
    `http://ipc.localhost`, and an injected inline script was blocked (checked over the WebView's DevTools socket).
  - **Rough edges (for T7's findings):**
    - On Windows, when the Cargo registry and the repo are on different drives, Kotlin's incremental compiler fails
      to close its caches for Tauri's Android library ("different roots"). It prints a stack trace and falls back to
      a non-incremental compile. The build still succeeds.
    - Under JDK 25, `javac` warns that Java 8 source and target (the template's setting) are obsolete. The daemon pin
      avoids that.
    - AGP 9 warns that the template's `android.builtInKotlin=false`, `android.newDsl=false`, and
      `android.proguard.failOnMissingFiles=false` options are deprecated. Tauri's template sets them on purpose until
      Tauri 3, so they stay.
    - The template's manifest asks for the `INTERNET` permission, which `tauri android dev` needs for its dev server.
      An offline app doesn't need it in a release build. T7 records it for the release ADR.
- 2026-12-16: T5 implemented on the owner's M1 Mac (macOS 26.6, Xcode 27.2, iOS 27.2 simulator). How it differs from
  the task text, and what later tasks inherit:
  - **Two iOS targets, not three.** `rust-toolchain.toml` adds `aarch64-apple-ios` and `aarch64-apple-ios-sim`. The
    plan's optional `x86_64-apple-ios` is left out: the Mac and GitHub's `macos-latest` runners are Apple silicon, and
    `just build-ios` builds `aarch64-sim` only. T6 adds it if it needs an Intel runner. The two targets took about 6 s
    to download on the Mac.
  - **What `tauri ios init` generated** (Tauri CLI 2.13.1): an XcodeGen project (`project.yml` and the generated
    `brewtheory.xcodeproj`), deployment target iOS 15.0, bundle id `com.farrcraft.brewtheory`, arm64 only, and the app
    icons from `icons/`. Its `.gitignore` covers `build/`, `Externals/` (the Rust static libraries), and `xcuserdata/`.
    Nothing in `gen/apple` was hand-edited. The template's `Podfile` names a `brewtheory_macOS` target that doesn't
    exist; nothing runs CocoaPods, so it stays as generated. Licenses: Tauri's template (MIT or Apache-2.0), with no
    third-party iOS dependencies.
  - **Setup.** Tauri's CLI installs XcodeGen and libimobiledevice with Homebrew on first use, so the README lists
    Homebrew, not those tools, and CocoaPods isn't needed. `doctor.ts --mobile` checks Xcode, a simulator runtime,
    and XcodeGen on macOS (`tools/repo-tools/src/ios.ts`). The README had no macOS gaps beyond that: `just setup` and
    `just check` passed on the Mac as written (with `just`, rustup, and Node 24.19.0 through fnm installed first).
  - **`just build-ios`** runs `ios.ts`, which fails off macOS with a message, checks the toolchain, then runs
    `tauri ios build --debug --target aarch64-sim --no-sign` (extra arguments pass through). The result is
    `gen/apple/build/arm64-sim/BrewTheory.app`. A debug build keeps the WebView inspectable, which the checks below
    and T6 use. The build rewrites `Info.plist` with the same values, so it leaves the tree clean.
  - **Build times on the Mac:** first build 71 s, incremental 27 s, a fresh clone of the branch 81 s (Cargo registry
    already cached). The debug simulator app is 84 MB. T7 measures release sizes and CI times.
  - **In the simulator** (iPhone 17, iOS 27.2): it installed, launched, and kept running. Driven over the WebKit
    inspector (`ios_webkit_debug_proxy` on the simulator's `webinspectord_sim` socket): origin `tauri://localhost`,
    no mock banner, the version from `app_info`, 1.06 SG → 14.7 °P (no fixture, so from Rust), 1.14 SG → 32.2 °P with
    `calc.outside_validated_range`, and 1.4 SG → `units.out_of_range`. An injected inline script was blocked, so the
    CSP holds; the capability needed no change.
  - **Rough edges (for T7's findings):**
    - The first launch on a just-booted simulator showed a blank page for about 9 s (WebKit's `firstVisualLayout`)
      before the UI appeared. T7's cold-start measurement should boot and warm the simulator first, and record both.
    - The iOS inspector wraps every command in its `Target` domain (`Target.sendMessageToTarget`), unlike Android's
      DevTools socket, so CDP tools such as Playwright can't attach directly. That matters for SPEC-0002 AC-34.
    - `xcodebuild` warns that it picked the first of several matching destinations. It is harmless here; T6 may pass an
      explicit simulator destination.
  - **Not verified on Windows in this session.** The changes that reach Windows are the `build-ios` recipe and
    `ios.ts`, whose tests are platform-independent. The owner's Windows check, or CI, covers the rest.
- 2026-12-20: T6 implemented. How it differs from the task text, and what T7 inherits:
  - **The smoke is a script, not workflow steps:** `tools/repo-tools/src/mobile-smoke.ts` (`android` and `ios`
    subcommands, with unit tests for its parsing). It installs, launches, waits up to 180 s for the UI, checks the app
    is still running 10 s later, and always saves a screenshot and logs. The README shows how to run it locally on an
    emulator or simulator.
  - **What "the UI loaded" means.** The UI has called `app_info` and Rust has answered. On Android the smoke polls
    `uiautomator dump`, which includes the WebView's accessibility tree, for the "Version …" line. On iOS no command-line
    tool can see into WKWebView, so a debug build of the app prints `brewtheory: ui-ready` to stdout when it serves
    `app_info` (`UI_READY_MARKER` in `commands.rs`; release builds don't). Tauri's iOS entry point forwards stdout to
    the unified log (not to `simctl launch --stdout`, which the first run tried), so the smoke polls `log show` from the
    launch time. T7 can reuse the line as the iOS "interactive" timestamp.
  - **Android** (ubuntu, KVM): JDK 17 through `setup-java`, the NDK version read from `build.gradle.kts` and installed
    with `sdkmanager`, `just build-android --target x86_64`, then `ReactiveCircus/android-emulator-runner` at API 35
    (`google_apis`, x86_64). A failed smoke is retried once on a fresh emulator (the plan's boot-flakiness mitigation),
    so a real crash fails twice.
  - **iOS** (`macos-latest`, Xcode 26.6 on the first run): `just build-ios`, then the smoke on a simulator named by
    `IOS_SIMULATOR` (`iPhone 17`), on the newest iOS runtime that has one. If GitHub's image drops that device, the
    smoke fails and lists the ones it has. The workflow also prints Xcode's version and the simulators.
  - **Not tracked by Renovate:** the emulator API level and the simulator name (the custom regex manager needs an
    `x.y.z` version). The actions are SHA-pinned and tracked as usual.
  - **Branch runs:** a workflow can be dispatched by hand only once it's on `main`, so a temporary commit added the
    task branch to the `push` trigger, and it was removed before merge. First run: Android green; iOS timed out on the
    stdout file while its screenshot showed the loaded UI, which found the log forwarding. Second run
    ([50691498496](https://github.com/farrcraft/brewtheory/actions/runs/50691498496)): green, Android 4 min 44 s and
    iOS 10 min 22 s. A temporary `panic!` at the top of `run`
    failed the smoke on both platforms ([50692677886](https://github.com/farrcraft/brewtheory/actions/runs/50692677886):
    Android on both attempts, iOS once), then was reverted. A crash on launch shows up as the UI never appearing, so it
    fails only after the 180 s wait (twice on Android, with the retry).
- 2026-12-20: T7 implemented. How it differs from the task text:
  - **`tools/repo-tools/src/measure.ts`** takes the bundle and cold-start measurements (`bundle`, `android-start`,
    `ios-start`, `dev-start`), with unit tests for its parsing. It reuses T6's `ui-ready` line as the "interactive"
    timestamp on Android too, where stdout reaches logcat; the Approach's separate WebView log line wasn't needed.
  - **CI numbers came from a temporary commit** that added measurement steps to `mobile.yml` and an installer listing
    to `build.yml`, dispatched once on the branch ([50704367608](https://github.com/farrcraft/brewtheory/actions/runs/50704367608),
    [50704370376](https://github.com/farrcraft/brewtheory/actions/runs/50704370376)) and reverted before merge.
  - **Release sizes** were measured alongside the debug ones, as T4 and T5 asked.
  - **No Mac session.** The owner chose CI's macOS-runner numbers for the iOS simulator cold start (2026-12-20), and
    asked for the ADR superseding ADR-0003 Decision 1 to be listed as a follow-up.
- 2026-12-20: done; moved to `completed/`

## Retro (on completion)
**What differed from the plan:**
- **No `uom`.** T1 measured it against the thresholds and it failed on error readability. The owner took ADR-0003's
  newtype fallback (option 1B), so PC-1 was met with hand-written quantity types instead (the [verdict](#uom-verdict-t1)).
- **`gravity_to_plato` returns `Result<Calculated<Plato>, CalcError>`,** the shape ADR-0003 Decision 4 gives every public
  calculation, and `bt-units` gained a `Plato` newtype (T2).
- **The launch smoke and the measurements are scripts** (`mobile-smoke.ts`, `measure.ts`), not workflow steps, so they
  run the same way locally and in CI. On iOS, "the UI loaded" comes from a debug-only stdout line in the unified log,
  because no command-line tool can see into WKWebView (T6).
- **The CI measurements came from temporary workflow steps on the T7 branch,** removed before merge, like T6's branch
  runs. The desktop installer sizes for macOS and Linux come from there too: the `build` workflow doesn't keep its
  bundles.
- **The iOS cold start wasn't measured on the owner's Mac.** The owner chose CI's macOS-runner numbers instead
  (2026-12-20), so no Mac session was needed for T7.

**Follow-ups:**
- **The mobile performance-budget ADR** (an [M1 key ADR](../../roadmap/M1-calculators.md#key-adrs-needed)). The baselines
  are in [Results](#results), and `measure.ts` gives its CI check repeatable bundle and cold-start commands. It must say
  that the Android numbers are emulator-relative ([open question 1](#open-questions)), and allow for simulator outliers
  (one CI run took 46 s against a 2.3 s median).
- **A short ADR that supersedes ADR-0003 Decision 1,** recording the newtype fallback so ADR-0003 doesn't read as if
  `uom` is current (the owner asked for it, 2026-12-20). In the [backlog](../../roadmap/backlog.md#from-plan-0002).
- **The release ADR** should take: dropping Android's `INTERNET` permission from release builds; the release sizes in
  Results (the Linux AppImage is 82 MiB because it bundles WebKitGTK); and signing, which no build here has.
- **SPEC-0001's plan:** whether the core owns model source ids, and whether to live with tauri-specta's
  `number | null` and `_Serialize`/`_Deserialize` types (T3).
- **SPEC-0002's plan:** how the mock covers live input ([the browser-mock loop](#the-browser-mock-loop)), and the
  tool for AC-34 (Appium recommended, [above](#automating-spec-0002-ac-34)).
- **Gradle in CI and in `just deps`:** a license check for Gradle dependencies, and protection from Maven Central's
  rate limits. Both are in the [backlog](../../roadmap/backlog.md#from-plan-0002).
