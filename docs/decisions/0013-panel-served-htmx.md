# ADR 0013: Panel-served vendored HTMX asset

- **Status:** Accepted
- **Date:** 2026-12-18
- **Source:** `crates/loco-admin/src/{views,panel,context}.rs`, `crates/loco-admin/assets/js/htmx.min.js`, spike `tests/requests/admin_htmx.rs`

## Context

Admin templates use HTMX attributes throughout (relation search, related-record
pagination, table refresh, in-place has-one editing), but no page ever loaded
the HTMX library: the crate embedded its templates and inline CSS, while the
asset strategy of ADR 0005 (prebuilt assets served through the host's static
pipeline) was never carried out for the panel's own pages. Every `hx-*`
interaction was therefore inert in a real browser.

## Decision

- The crate vendors one pinned HTMX build (`assets/js/htmx.min.js`, htmx.org
  2.0.4, BSD Zero Clause License, SHA-256
  `E209DDA5C8235479F3166DEFC7750E1DBCD5A5C1808B7792FC2E6733768FB447`) and
  embeds it with `include_str!`, like its templates.
- `Panel::mount` serves it from the panel itself at
  `{panel.path}/assets/htmx-2.0.4.min.js` with
  `Cache-Control: public, max-age=31536000, immutable`. The file is public
  library content, so the route requires no authentication.
- The slug `assets` is reserved at panel validation time (like `login` and
  `logout`) so a resource or page can never shadow the asset route.
- The admin layout loads the script with `defer`; `PanelContext::view_data`
  supplies the URL as `assets.htmx_url` so custom pages extending the layout
  inherit it. The login page does not load HTMX (it has no HTMX interactions).
- Alpine.js is deliberately not loaded yet: no template uses an Alpine
  directive today. It will be vendored the same way when the first consumer
  (confirmation dialog, account menu) lands, instead of shipping dead weight.

## Consequences

- Host applications need no Node.js toolchain and no static-file setup for
  the panel's HTMX interactions to work; the panel is self-contained.
- Updating HTMX means replacing the vendored file, bumping
  `HTMX_ASSET_PATH` in `views.rs`, and recording the new hash here.
- Hosts with a strict Content-Security-Policy need `script-src 'self'`
  (same-origin), which this design satisfies; the panel does not depend on
  any CDN at runtime.
- ADR 0005 still governs host-application assets; this ADR covers only the
  panel's own runtime library.
