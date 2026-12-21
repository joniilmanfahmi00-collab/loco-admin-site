# ADR 0008: Dashboard widgets, custom pages, theme tokens

- **Status:** Accepted (validated in Phase 3)
- **Date:** 2026-12-17
- **Source:** `crates/loco-admin/src/{widget,page,panel}.rs`, spike `tests/requests/admin_dashboard.rs`

## Context

`docs/07-dashboard-widgets.md` requires a dashboard composed of widgets with
isolated failures and bounded rendering, plus custom pages that reuse the
panel layout and authorization.

## Decision

- Widgets are type-erased (`Arc<dyn WidgetOps>`), registered on the `Panel`.
  Each widget declares title, width (`full`/`half`), and an optional timeout
  (default 10s).
- The dashboard handler renders each widget under `tokio::time::timeout`:
  a failing widget logs the error and renders an inline placeholder; a timed
  out widget does the same with a warning. One widget never takes the
  dashboard down.
- Widget HTML is trusted template output produced by framework/app code;
  widgets escape all database-derived text (`escape_html`).
- `RecentRecords` reuses the same explicit `Table<Column>` declaration as
  resources; `StatisticCard` counts one entity.
- Custom pages implement `PageOps` (`slug`, `label`, `can(principal)`,
  `render(app, view, panel)`); `TemplatePage` covers the static case. Page
  access is checked per request before rendering.
- Registration is validated at startup: empty or duplicate slugs across
  resources and pages panic immediately (fail early, per
  `docs/03-panel-system.md` §3.4).
- Theme tokens live in `PanelConfig::theme` and reach templates as
  `theme.<key>`; the layout consumes them as CSS variables.
- Navigation remains explicit configuration (`add_nav`).

## Consequences

- Widget error isolation is exercised by the dashboard test indirectly; a
  dedicated failing-widget test needs an injectable panel and stays open.
- Tera 2 validates template inheritance at load time, so any host template
  extending the admin layout requires `register_templates` in the same engine
  (documented by the fixed `tests/views/render.rs`).
