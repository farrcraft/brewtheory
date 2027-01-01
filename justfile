# BrewTheory task runner: the single entry point for humans, agents, and CI (ADR-0005 Decision 4).
# `just check` defines green for every PR. Run `just` to list the recipes.
#
# Install just: `winget install Casey.Just` (Windows), `brew install just` (macOS), or `cargo install --locked just`.
# Each recipe line runs on its own, so recipes stay portable between PowerShell (Windows) and sh (macOS, Linux).

set windows-shell := ["powershell.exe", "-NoLogo", "-NoProfile", "-NonInteractive", "-Command"]

app := "brewtheory"

# List the recipes
default:
    @just --list --unsorted

# Verify toolchains, then install the pinned Rust toolchain, JS dependencies, and the Playwright browsers
setup:
    node tools/repo-tools/src/doctor.ts
    rustup toolchain install
    pnpm install --frozen-lockfile
    pnpm --filter {{ app }} exec playwright install chromium webkit

# Run the UI in the browser against mock commands (fast loop, no native build)
dev:
    pnpm --filter {{ app }} dev:mock

# Run the full Tauri desktop app
dev-app:
    pnpm --filter {{ app }} tauri dev

# Format everything (rustfmt + Prettier)
fmt:
    cargo fmt --all
    pnpm exec prettier --write .

# Check formatting without changing any files
fmt-check:
    cargo fmt --all -- --check
    pnpm exec prettier --check .

# clippy (-D warnings), crate layering and manifest checks, formula citations, file lengths and feature imports, tsc, ESLint, design tokens
lint:
    cargo clippy --workspace --all-targets --locked -- -D warnings
    cargo xtask check-arch
    cargo xtask check-citations
    cargo xtask check-structure
    pnpm -r typecheck
    pnpm exec eslint --max-warnings 0 .
    node tools/repo-tools/src/css-tokens.ts

# cargo test (including proptest), Vitest, and the repo tools' tests
test:
    cargo test --workspace --locked
    pnpm -r test

# Playwright against the browser build with mock commands, on Chromium and WebKit
e2e:
    pnpm --filter {{ app }} e2e

# Regenerate the TS bindings from Rust
bindings:
    cargo run --quiet --locked -p {{ app }} --example export_bindings

# Fail if the committed TS bindings differ from what Rust generates (CI also diffs after `just bindings`)
bindings-check:
    cargo test --locked -p {{ app }} --test bindings

# Regenerate the mock client's fixtures from the real commands (the `mock_fixtures` test in `just test` fails if they are stale)
fixtures:
    cargo run --quiet --locked -p {{ app }} --example export_fixtures

# cargo-deny (licenses, advisories, sources, bans), core-purity bans, JS audit, JS licenses, a license text for everything that ships
deps:
    cargo deny check
    cargo xtask deny-core
    pnpm audit
    node tools/repo-tools/src/js-licenses.ts
    node tools/repo-tools/src/third-party.ts

# Front matter, statuses, indexes, and links in docs/
docs-lint:
    node tools/repo-tools/src/docs-lint.ts

# Everything a PR must pass
check: fmt-check lint test bindings-check deps docs-lint

# Build the desktop app (unsigned)
build-desktop:
    pnpm --filter {{ app }} tauri build

# Build an unsigned debug APK for every ABI (`just build-android --target x86_64` builds the emulator's ABI only)
build-android *args:
    node tools/repo-tools/src/android.ts build --debug --apk {{ args }}

# Build an unsigned iOS simulator app for Apple silicon (macOS only; elsewhere it says so and fails)
build-ios *args:
    node tools/repo-tools/src/ios.ts build --debug --target aarch64-sim --no-sign {{ args }}
