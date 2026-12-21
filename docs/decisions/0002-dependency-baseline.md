# ADR 0002: Dependency baseline

- **Status:** Accepted (validated in Phase 0)
- **Date:** 2026-12-17
- **Source:** `Cargo.lock` of the Phase 0 spike (`spike/loco-admin-spike`)

## Context

Loco Admin must share the exact dependency graph of the host Loco application.
Pinning versions independently of `loco-rs` risks duplicate crate versions
(e.g. two `sea-orm` versions) and type mismatches at integration boundaries.

## Decision

The Phase 0 spike resolved the following baseline (Loco 1.4.0, default features,
SQLite backend):

| Crate | Version |
|---|---|
| `loco-rs` | 1.4.0 |
| `sea-orm` | 2.0.4 |
| `sea-orm-migration` | 2.0.4 |
| `tera` | 2.4.0 |
| `axum` | 0.8.9 |
| `tokio` | 1.54.2 |

Policies:

- `loco-admin` depends on `loco-rs` and reuses the `sea-orm` version resolved by
  Loco's dependency graph; it never pins an incompatible `sea-orm` line.
- `axum` types are only used through Loco's public re-exports where possible.
- The baseline table is re-verified (from `Cargo.lock`) whenever the Loco
  requirement is widened.

## Consequences

- Upgrading Loco may move SeaORM/Tera/Axum transitively; the Phase 0 checks
  must be re-run on such upgrades.
- No independent ORM or web-framework version policy exists in this project.
