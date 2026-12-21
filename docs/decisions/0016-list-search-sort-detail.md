# ADR 0016: Resource list search/sort and record detail page

- **Status:** Accepted
- **Date:** 2026-12-18
- **Source:** `crates/loco-admin/src/resource/{mod,table,sea_orm_resource}.rs`, `src/routes.rs`, spike `tests/requests/admin_search_sort.rs`

## Context

The roadmap MVP (`docs/14-roadmap.md`) and the table builder spec
(`docs/06-table-builder.md`) call for basic search, sorting, and a record
view. The resource list only paginated in primary-key order, and opening a
record always landed on the edit form - including for principals whose
policy only grants View.

## Decision

- Search is explicit per resource: `SeaOrmResource::search([columns])`
  declares the only columns a substring (`contains`) search may touch.
  With no columns declared, no search box is rendered and no search
  filtering happens.
- Sorting is an allowlist on the column declaration:
  `TableColumn::sortable()`. The browser sends `?sort=<column
  key>&dir=asc|desc`; `SeaOrmResource::list` honors the key only when it
  names a declared sortable column and otherwise falls back to
  primary-key order (primary key is always the tiebreaker). Browser input
  never reaches SQL directly.
- `ResourceOps::list` now takes a `ListQuery` (page, per-page, search,
  sort key, descending) so the contract can grow without new positional
  parameters. `ResourceOps::searchable()` reports whether the search UI
  should render.
- List controls live in the URL. The search form is a plain GET form
  (works without JavaScript) enhanced by HTMX (`hx-push-url`), sortable
  headers are links with `aria-sort` on the active column, and pagination
  preserves `q`/`sort`/`dir`. The search input keeps a stable
  `id="resource-search"` so HTMX restores focus after swaps.
- Tera 2 ships no `urlencode` filter, so `register_templates` registers
  one (RFC 3986 percent-encoding) for building those URLs.
- `GET {panel}/{resource}/{id}` renders a read-only detail page
  (`admin/record_detail.html`) gated by `Action::View`, with Edit/Delete
  actions rendered only when the policy grants Update/Delete. List rows
  link to it with a View action.

## Consequences

- `ResourceOps::list` and `ColumnView` changed shape; external
  `ResourceOps` implementations must adopt `ListQuery` and the
  `sortable` field. This is acceptable pre-1.0 and keeps every query
  control behind an explicit declaration.
- CSV export deliberately ignores search/sort: it exports the full
  (bounded) resource as before.
- Filters beyond free-text search (typed field filters) remain future
  work and will follow the same explicit-declaration pattern.
