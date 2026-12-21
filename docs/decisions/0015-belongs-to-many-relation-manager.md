# ADR 0015: Belongs-to-many relation manager (Priority 4)

- **Status:** Accepted (validated in the spike, 6 tests)
- **Date:** 2026-12-18
- **Source:** `crates/loco-admin/src/resource/relation.rs`, `src/routes.rs`, spike `tests/requests/admin_many_to_many.rs`

## Context

Priority 4 of the relation-manager specification: a parent has many related
records and each related record can belong to many parents, linked through a
pivot table. Example: Post ↔ Tag through `post_tags`.

## Decision

- `BelongsToMany<E, R, P>` is declared with the pivot entity `P` typed
  explicitly: the pivot column referencing the parent, the pivot column
  referencing the related record, `R`'s primary key, a label column, the
  display columns (a `Table<R::Column>`), search columns, an optional related
  resource path and an explicit `allow_attach` opt-in.
- Type-erased as `Arc<dyn BelongsToManyOps>`; `can_select` defaults to any
  authenticated principal and is the policy hook for the list, attach-search,
  attach and detach endpoints.
- The related list is filtered through a subquery on the pivot table
  (`target_pk IN (SELECT related_fk FROM pivot WHERE parent_fk = ?)`), so
  pagination, counting and search stay bounded and index-friendly without
  joining through SeaORM's `Related` metadata.
- Endpoints under `/{id}/relation/{name}/...` reuse the has-many contract:
  - `GET list?page=&q=` - paginated, filtered related table;
  - `GET attach-search?q=` - candidates not yet linked (bounded to 10);
  - `POST attach/{related_id}` - idempotently inserts a pivot row;
  - `POST detach/{related_id}` - deletes the pivot row.
  Attach and detach require the `Update` policy on the owning resource, i.e.
  they are mutations, not reads.
- Attach is idempotent: an already-linked record is not inserted twice, and
  the UI answers the refreshed list either way.
- The related table renders a Detach action per row (with a confirmation
  prompt) when the relation is many-to-many, and an empty state when there
  are no related records.
- The parent edit page pre-renders one section per many-to-many relation,
  reusing the has-many section template.

## Consequences / limits

- Pivot rows carry only the two foreign keys; editing extra pivot columns
  (through a pivot model form) is not implemented.
- Detach is per record; bulk detach is not implemented.
- A unique constraint on the pivot pair is the application's database
  concern; attach is idempotent in the admin, but the index is the real guard.
- Pagination links inside the related list do not carry the active search
  query (same limitation as ADR 0012).
