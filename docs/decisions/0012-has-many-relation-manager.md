# ADR 0012: Has-many relation manager (Priority 2)

- **Status:** Accepted (validated in the spike, 6 tests)
- **Date:** 2026-12-18
- **Source:** `crates/loco-admin/src/resource/relation.rs`, `src/routes.rs`, spike `tests/requests/admin_has_many.rs`

## Context

Priority 2 of the relation-manager specification: on a parent record's page,
show its related records with pagination, search/filter, a way to open a
related record, and attaching an existing record when allowed.

## Decision

- `HasMany<E, R>` is declared with explicit columns: the foreign key on `R`
  referencing the parent, `R`'s primary key, a label column, the display
  columns (a `Table<R::Column>`), search columns, an optional related-resource
  path and an explicit `allow_attach` opt-in.
- Type-erased as `Arc<dyn HasManyOps>`; `HasManyOps::can_select` defaults to
  allowing any authenticated principal and is the policy hook for both the
  list and attach-search endpoints.
- The parent edit page pre-renders one section per has-many relation:
  a searchable, paginated related table plus an optional attach search box.
- Three endpoints, all under `/{id}/relation/{name}/...`:
  - `GET list?page=&q=` - paginated, filtered table fragment;
  - `GET attach-search?q=` - attach candidates (bounded to 10, excluding
    records already related to the parent);
  - `POST attach/{related_id}` - sets the foreign key, then answers the
    refreshed list fragment (HTMX swap). Requires the `Update` policy on the
    owning resource, i.e. it is a mutation, not a read.
- Row "Open" links appear only when `record_path` is configured - the admin
  never guesses other resources' routes.
- Pagination reuses the bounded list defaults (25 per page, capped at 100).

## Consequences / limits

- "Create related record" from the parent page is not implemented; it needs
  a registered target resource and prefill semantics. Deferred.
- Pagination links inside the related list do not carry the active search
  query (no URL-encoding helper in Tera yet); search resets on page change.
- Priorities 3 (has-one) and 4 (many-to-many) remain open.
