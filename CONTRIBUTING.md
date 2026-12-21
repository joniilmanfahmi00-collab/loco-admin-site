# Contributing to Loco Admin

Thanks for helping! Loco Admin is a Rust workspace for an admin-panel
framework on Loco.rs + SeaORM, with server-rendered HTMX/Alpine templates.

## Before you start

1. Read `AGENTS.md` (repository rules) and the relevant documents in
   `docs/` - especially `docs/decisions/` for settled architecture.
2. Check existing issues/PRs before opening a new one.
3. For behavior changes, open an issue first and agree on the shape; for
   architectural decisions, propose an ADR (`docs/decisions/`) - the
   current pattern is one ADR per accepted decision.

## Project layout

- `crates/loco-admin/` - the framework crate (library, templates, assets).
- `spike/loco-admin-spike/` - a real Loco application exercising the
  framework end to end (integration tests live here).
- `docs/` - design specifications, ADRs and roadmap.
- `docs/design/` - approved UI/UX direction and brand assets.

## Development setup

Requirements: Rust (stable toolchain, edition 2021), and a SQLite-capable
Loco app for the spike.

```sh
# Unit tests, lints and formatting for the framework crate
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test

# Integration tests (spike app)
cd spike/loco-admin-spike
cargo test --test mod
cargo run --bin loco_admin_spike-cli -- start   # dev server on :5150
```

The rich text editor bundle is prebuilt; only when changing its source:

```sh
cd crates/loco-admin/assets/rich-text
npm install
npm run build
```

## Conventions

- **Architecture**: keep the panel server-rendered. HTMX for server-backed
  interactions, Alpine only for local ephemeral state, no SPA framework.
- **Security**: authorization and validation stay on the server; never
  trust client hints (`HX-Request`, MIME types, file names, hidden fields).
- **Rust style**: follow the surrounding code; run `cargo fmt` and keep
  `cargo clippy -- -D warnings` clean. Public items get doc comments; new
  helpers only when an existing one cannot be reused.
- **Templates**: escape by default; raw HTML only for explicitly sanitized
  content.
- **Commits**: small, focused changes with a clear message. Do not commit
  generated build output (`target/`, `node_modules/`).
- **Tests**: every behavior change needs tests - including edge cases
  (validation failures, authorization denials, repeated HTMX swaps). Do
  not claim a check ran if it did not.

## Pull requests

A PR is ready when:

- `cargo test` passes in the workspace and `cargo test --test mod` passes in
  the spike;
- `cargo fmt --all -- --check` and `cargo clippy --all-targets -- -D warnings`
  are clean;
- documentation and ADRs are updated when behavior or decisions changed;
- the PR description lists what changed and which checks were actually run
  (and what could not be run).

## Code of Conduct

By participating you agree to follow `CODE_OF_CONDUCT.md`. Be kind,
assume good faith, and keep reviews about the code.
