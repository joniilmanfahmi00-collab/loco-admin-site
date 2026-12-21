# ADR 0011: Belongs-to relation manager (Priority 1)

- **Status:** Accepted (validated in the spike, 8 tests)
- **Date:** 2026-12-18
- **Source:** `crates/loco-admin/src/resource/relation.rs`, `src/routes.rs`, spike `tests/requests/admin_relation.rs`

## Context

The relation-manager specification prioritizes belongs-to (many-to-one)
first: a searchable select with async search, selected-record preview, clear
for nullable selections, and permission checking on selection. ADR 0010 had
deferred relation managers pending a configuration model; this ADR defines
and validates that model for P1.

## Decision

- `BelongsTo<E, R>` is declared with explicit columns only: foreign key on
  `E`, target primary key and label column on `R`, optional extra search
  columns. Nothing is introspected from the database.
- Relations are type-erased (`Arc<dyn RelationOps>`) and exposed through
  `ResourceOps`: static metadata (`relations()`), async `relation_options`
  (search, bounded to 10), `relation_preview`, and `can_select_relation`
  (policy-backed, `Action::View` on the related record).
- Three read-only GET endpoints per relation:
  `relation/{name}/search?q=`, `relation/{name}/select/{id}`,
  `relation/{name}/clear`. Each checks the select policy first
  (403 otherwise); unknown records answer 404; clearing a required relation
  answers 422.
- The form widget is pure HTMX: search input swaps option buttons; choosing
  an option swaps in a fragment containing the hidden foreign-key input, a
  chip preview, and a clear button (nullable relations only). The edit form
  pre-renders the preview of the current selection.
- Create/update treat the relation's foreign-key input as allowlisted form
  data (`try_set`), validate requiredness, and write typed NULL when a
  nullable selection is cleared.

## Consequences / limits

- Priority 2 (has-many), 3 (has-one), and 4 (many-to-many) remain open.
- Nullable clearing is implemented but only fully validated against a
  nullable FK fixture - the spike's generated FK column is NOT NULL.
- Search is a `contains` match on declared columns; full-text search is a
  later concern.
