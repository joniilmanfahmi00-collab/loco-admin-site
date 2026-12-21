# ADR 0006: Panel mounting and view registration

- **Status:** Accepted (validated in Phase 1)
- **Date:** 2026-12-17
- **Source:** `crates/loco-admin/src/{panel,views,context}.rs`, spike tests

## Context

A Panel must mount into a Loco `AppRoutes` while sharing its configuration with
every handler, and its templates must join the host application's Tera
instance without taking ownership of the view engine.

## Decision

- `PanelConfig` is runtime data held in an `Arc`; `mount()` captures a clone
  per handler and builds a per-request `PanelContext` (panel + JWT principal).
  No global mutable state is involved.
- Routes are protected by Loco's `auth::JWT` extractor (401 for anonymous or
  invalid tokens) - the host app's authentication, no parallel identity store.
- Only the canonical prefix path (`/admin`) is registered: axum 0.8 panics on
  an "overlapping method route" when `/admin` and `/admin/` are both present.
- View integration is a composable helper: `loco_admin::views::register_templates(&mut Tera)`
  is called from the host's `TeraView::build_with_post_process` closure. The
  host keeps owning the engine (i18n functions, template dir), satisfying
  ADR 0003.
- Admin errors are a dedicated `AdminError` enum mapped to safe responses
  (401/403/404/409/422/429/500); internal causes are logged, never rendered.

## Consequences

- Multi-panel support later only needs distinct `Panel` values with distinct
  prefixes - no handler generics.
- Trailing-slash URLs 404; a redirect route can be added separately once
  axum's matching rules allow it.
- A principal type other than Loco's `UserClaims` requires generalizing
  `PanelContext` (deferred).
