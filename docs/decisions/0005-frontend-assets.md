# ADR 0005: Frontend asset packaging

- **Status:** Accepted (validated in Phase 0)
- **Date:** 2026-12-17

## Context

Loco Admin ships HTMX, Alpine.js, and Tailwind CSS assets. The host application
must serve them, and end users must not be forced to install Node.js to run a
production panel (see `09-frontend-system.md` §9.7).

## Findings from the Phase 0 spike

- With `--assets serverside`, Loco serves `assets/static` at `/static` via
  middleware - verified by `tests/requests/security.rs::static_asset_is_served`.
- `loco-rs` 1.4 exposes an `embedded_assets` feature for embedding static
  assets into the binary; the generator supports `--embedded-assets`.

## Decision

1. Development: assets served from a workspace `assets/static` directory.
2. Distribution: the `loco-admin` crate ships **prebuilt** CSS/JS assets so
   end users need no Node.js toolchain at runtime.
3. Embedding into the host binary is a host-app option (Loco's
   `embedded_assets` feature), not something loco-admin requires.
4. Vite (or equivalent) is a contributor-only build dependency for developing
   the assets themselves; Tailwind is compiled at release time by maintainers.

## Consequences

- Release process must include the frontend build; the published crate carries
  its compiled assets.
- Hosts choose between serving from disk and embedding; both paths use Loco's
  static pipeline.
