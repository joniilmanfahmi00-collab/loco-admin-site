# ADR 0018: Number/datetime/link columns, select/date fields, form ARIA wiring

- **Status:** Accepted
- **Date:** 2026-12-19
- **Source:** `crates/loco-admin/src/resource/{table,form,sea_orm_resource,mod}.rs`, form/table templates, spike `tests/requests/admin_field_types.rs`

## Context

The table builder spec (`docs/06-table-builder.md` §6.2) lists text,
badge, boolean, date/time, number, link, and custom columns; only the
first three existed. The form builder had no select or date inputs and
no help text, and — unlike the login form — resource form errors were
not programmatically associated with their controls, failing the
project's own accessibility checklist.

## Decision

- New `CellKind`s: `Number` (right-aligned, tabular numerals),
  `DateTime` (timestamps pre-formatted server-side as
  `YYYY-MM-DD HH:MM`), and `Link` (value links to the record's detail
  page). `ColumnView` now carries `kind` so headers and cells agree.
  Custom-rendered columns remain future work; they need a render API
  design, not another kind flag.
- `value_display` now formats SeaORM date/timestamp values instead of
  falling back to debug output, which also fixes date rendering in
  recent-records widgets, detail pages, and form pre-fills.
- New `FieldKind`s: `Select` (explicit value/label options via
  `FormField::select`; submitted values still go through the existing
  column-type validation, so a tampered option value cannot write an
  invalid type) and `Date` (`value_from_input` parses ISO dates into
  date columns, and into datetime columns as midnight).
- Every field can declare `.hint(...)`. Both form templates
  (`resource_form.html`, `fragments/related_one_form.html`) render the
  hint with an id and wire controls with `aria-describedby` (hint +
  error), `aria-invalid` on invalid controls, per-field error ids, and
  an error summary whose items link to their fields — the same pattern
  the login form already used.
- Field-to-view conversion is shared (`FormField::view`) so resource and
  has-one forms cannot drift apart.

## Consequences

- `ColumnView` and `FieldView` gained fields; external constructors of
  these structs must be updated (pre-1.0, acceptable).
- Date fields submit `YYYY-MM-DD`; datetime columns receive midnight.
  Hosts needing time-of-day inputs still declare a text/number field or
  a custom page — a dedicated datetime-local field kind can follow the
  same pattern.
