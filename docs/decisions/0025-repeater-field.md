# ADR 0025: Repeater form field

- **Status:** Accepted
- **Date:** 2026-12-20
- **Source:** `crates/loco-admin/src/resource/{form,mod,sea_orm_resource}.rs`, `src/routes.rs`, `assets/views/admin/{resource_form,repeater}.html`

## Context

ADR 0021 deferred repeaters because they need a storage and validation
design of their own. A repeater edits a repeatable group of subfields
(e.g. line items) and is a classic admin need.

## Decision

- **Storage**: JSON columns only (`FormField::repeater(column, label)`),
  stored as a JSON array of objects with string values; mismatched
  declarations panic at startup.
- **Item keys**: each item is submitted as `{field}[{key}][{subfield}]`
  with a unique string key (UUID) per item, so removing a row never
  shifts another row's names. `FormInput::repeater_rows` groups them in
  submission order.
- **Subfields**: `RepeaterField` supports text, email, number, textarea,
  date, checkbox and select (no relations, files or nested repeaters).
  Names must be unique; select subfields need options.
- **Validation** (server-side, per cell): required, numeric, date,
  email and option allowlist checks; rows whose values are all empty
  are dropped; `max_items` is capped; errors are reported as
  `{field}[{key}][{subfield}]` and nothing is written when any row is
  invalid.
- **Echo-back**: submitted rows keep their keys; stored JSON pre-fills
  use `stored-{index}` keys; per-cell errors render under their inputs.
- **Client**: Alpine.js (vendored, served by the panel) owns only the
  local add/remove interaction; server-rendered rows remain usable
  without JavaScript (adding rows requires Alpine).

## Consequences

- `FieldView` gained `subfields`, `rows` and `max_items`; `FormValues`
  gained the ordered submitted pairs needed to rebuild rows.
- The browser interaction still needs end-to-end QA in the spike, and
  nested repeaters/typed JSON values remain future work.
