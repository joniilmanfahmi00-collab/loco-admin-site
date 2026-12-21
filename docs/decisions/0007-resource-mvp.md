# ADR 0007: Resource MVP (SeaORM-backed, explicitly declared)

- **Status:** Accepted (validated in Phase 2)
- **Date:** 2026-12-17
- **Source:** `crates/loco-admin/src/resource/`, `src/routes.rs`, spike `tests/requests/admin_resource.rs`

## Context

Resources are the primary abstraction of Loco Admin (`docs/04-resource-system.md`).
Rust requires resolving generics, SeaORM ActiveModel behavior, and async trait
constraints up front; the docs explicitly defer finalizing this API.

## Decision

- `SeaOrmResource<E: EntityTrait>` implements a type-erased
  `async_trait` `ResourceOps` trait, so a panel routes to
  `Arc<dyn ResourceOps>` without handler generics.
- Columns and fields are declared with the entity's own `Column` enum -
  no schema introspection and no implicit exposure. The primary-key column
  used in URLs is explicit (`SeaOrmResource::new(.., pk_column)`).
- Writes go through `ActiveModelTrait::{default, try_set, insert, update}`.
  Only declared form fields are read from the request: mass assignment is
  impossible by construction. `try_set` turns type mismatches into field
  errors instead of panics.
- Required-field validation and type parsing run before any write; failures
  render the form again with per-field errors and HTTP 422, preserving safe
  input. Secrets (password fields) are never echoed back.
- Bounded pagination: default 25, hard server-side cap 100; the page number
  is clamped; totals come from the paginator.
- Authorization: `Policy` trait with an `AllowAuthenticated` default,
  checked per action (list/view/create/update/delete) before any database
  work. Record-level policies remain for Phase 4.
- HTMX: `HX-Request` selects a bare-fragment template instead of the layout;
  it is a rendering hint only, never an authorization input.

## Consequences

- Resources are limited to entity columns declared by the app; relations,
  search, and sorting stay Phase 5.
- Deleting is a POST to `{id}/delete` (no method override), matching HTMX
  forms.
- The generated `posts` columns are nullable; requiredness is enforced by the
  resource declaration, not the database schema.
