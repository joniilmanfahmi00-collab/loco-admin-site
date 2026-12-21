# ADR 0014: Has-one relation manager (Priority 3)

- **Status:** Accepted (validated in the spike, 4 tests)
- **Date:** 2026-12-18
- **Source:** `crates/loco-admin/src/resource/relation.rs`, `src/routes.rs`, spike `tests/requests/admin_has_one.rs`

## Context

Priority 3 of the relation-manager specification: on a parent record's page,
show its single related record as a card, with create and edit actions and an
empty state when the relation does not exist yet. Examples: User → Profile,
Company → Company Settings.

## Decision

- `HasOne<E, R>` is declared with explicit columns: the foreign key on `R`
  referencing the parent, `R`'s primary key, the card columns
  (a `Table<R::Column>`) and the create/edit fields (a `Form<R::Column>`).
- Type-erased as `Arc<dyn HasOneOps>`; `HasOneOps::can_select` defaults to any
  authenticated principal and is the policy hook for the card and form.
- One section per has-one relation on the parent edit page: a related-record
  card with an Edit action, or an empty state with a Create action.
- Three endpoints, all under `/{id}/relation/{name}/...`:
  - `GET card` - the card/empty-state fragment;
  - `GET form` - the create/edit form fragment (prefilled from the record);
  - `POST save` - creates the record when absent, updates it when present
    (the parent FK is always enforced), then answers the refreshed card.
    Invalid input answers `422` with the form, submitted values and errors.
- Form validation reuses the resource form machinery
  (`apply_form_fields`): only declared columns are accepted, required fields
  are checked server-side.
- The relationship is scoped by the parent foreign key: a related record can
  only be read or updated through the parent it belongs to.
- Uniqueness of the foreign key is the application's database concern (a
  unique index); the manager itself never creates a second record for one
  parent.

## Consequences / limits

- No delete action for the related record yet; detach/delete semantics need an
  explicit decision.
- The card shows at most one record; pre-existing duplicates are ordered by
  primary key and only the first is shown.
- Attach-to-existing is not offered (the related record is created/edited in
  place, not linked from elsewhere).
