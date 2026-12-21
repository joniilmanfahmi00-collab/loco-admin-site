# ADR 0023: Multi-value form input and multi-select fields

- **Status:** Accepted
- **Date:** 2026-12-20
- **Source:** `crates/loco-admin/src/resource/{mod,form,sea_orm_resource}.rs`, `src/routes.rs`, form templates, spike `tests/requests/admin_multi_select.rs`

## Context

`<select multiple>` (and any repeated input name) submits several values
under the same key. The panel parsed forms as
`Form<FormInput>` where `FormInput = HashMap<String, String>`, so repeated
keys collapsed to the last value and a multi-select would silently lose
choices. axum itself already supports the pair shape (`bulk-delete` used
`Form<Vec<(String, String)>>`), so the limitation was the panel contract.

A second question is storage: a scalar column holds one value, so
multi-value input only makes sense for a JSON column holding an array,
or for a many-to-many relation that already has its own manager.

## Decision

- **Option 1 accepted:** `FormInput` is a newtype over ordered
  `Vec<(String, String)>` pairs.
  - `get(name)` keeps the historic last-wins behavior for single fields;
  - `get_all(name)` returns every value in submission order;
  - `repeated_keys()` lists keys submitted more than once;
  - `contains_key` is preserved;
  - handlers extract `Form<Vec<(String, String)>>` and convert.
- **Repeated keys on single-value fields are rejected, not last-wins.**
  `apply_form_fields` and `apply_relations` detect more than one value for a
  non-multi field and produce a per-field validation error (HTTP 422 with
  the form re-rendered and values kept), writing nothing for that field.
- **Duplicates in a multi field are de-duplicated, first occurrence kept.**
  The stored JSON array therefore contains each value once, in submission
  order.
- **`FieldKind::MultiSelect`** (`FormField::multi_select(options)`) renders
  as a checkbox list (chosen over native `<select multiple>`: keyboard
  friendly, no Ctrl+click, usable at narrow widths). The options are the
  same explicit (value, label) contract as selects.
- **Only JSON columns** (`Json`/`JsonBinary`) may be targeted. Mismatched
  declarations panic at startup when the form is declared (the repository's
  fail-early convention), instead of failing per request.
- **Backend validation is authoritative**: the raw value count is capped at
  `MAX_MULTI_VALUES` (50) before de-duplication, every value must be in the
  declared option allowlist, a required field with no selection is a field
  error, and an empty selection on a nullable field clears the column
  (JSON NULL). Nothing relies on frontend behavior.
- **Echo-back is additive**: `RecordView.form_multi_values` and
  `FieldView.values` carry the saved selections, while `form_values`
  keeps its existing contract (the ADR's preferred option).
- **Relation-managed fields are unchanged**: many-to-many keeps its relation
  manager; FK fields keep their single-value widgets and also reject
  repeated keys.
- HTMX re-rendering was verified for repeated rejected submissions: the
  has-one form is swapped with `outerHTML` on a stable id, so exactly one
  form exists after each round trip.

## Consequences

- Breaking contract change for `ResourceOps` implementations that
  construct or inspect `FormInput` (pre-1.0, the same policy as ADR 0016);
  the trait method signatures keep taking `&FormInput`.
- `RecordView` gained a field, so external struct-literal construction
  breaks (the framework constructs it).
- One input type serves all handlers, so future repeated-key needs share
  the same foundation.
- Rich text, file upload and repeaters remain deferred for their own
  reasons (sanitizer/editor asset, upload security design, nested data
  model).
