# ADR 0001: Loco version policy

- **Status:** Accepted (validated in Phase 0)
- **Date:** 2026-12-17

## Context

Loco Admin is built on Loco.rs and must integrate with its router, application
state, authentication, and database layers. Loco is a fast-moving framework;
its crate versions and MSRV change over time. We must pin a supported version
range instead of tracking "latest" implicitly.

## Decision

- Target **`loco-rs` 1.4.x** as the first supported line (latest stable at the
  time of Phase 0 validation: 1.4.0, published 2026-11-30).
- **Minimum supported Rust version (MSRV): 1.94**, inherited from `loco-rs`
  1.4.0. Validation was performed with Rust 1.99.1 (edition 2024).
- The `loco-admin` crate declares `loco-rs` with a caret requirement
  (`1.4`) and tests against the latest 1.4 patch release.
- Supporting a new minor Loco version requires re-running the Phase 0 spike
  checks (route registration, app state access, auth/CSRF hooks, view engine)
  before widening the requirement.

## Consequences

- Users on Loco < 1.4 or Rust < 1.94 are unsupported.
- Loco 2.x will be treated as a new integration target, not assumed compatible.
- The exact `sea-orm` version is not chosen independently: it follows the
  version pinned by `loco-rs`'s own dependency graph (to be recorded in a
  follow-up ADR from the spike's `Cargo.lock`).
