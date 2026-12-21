# ADR 0022: Datetime, time, radio, color, hidden and JSON fields

- **Status:** Accepted
- **Date:** 2026-12-19
- **Source:** `crates/loco-admin/src/resource/{form,sea_orm_resource}.rs`, `src/routes.rs`, form templates

## Context

The form builder covered text kinds plus `date` and `select` (ADR 0018).
The audit listed the remaining candidates: datetime/time pickers, radio,
multi-select, hidden, rich text, JSON editor, color picker, and file
upload. Priorities differ: some are trivial and server-validated, some
need infrastructure or a security design.

## Decision

Added now (all server-validated through the existing column-type path):

- `datetime()` -> `<input type="datetime-local">`. `value_from_input`
  parses `YYYY-MM-DDTHH:MM[:SS]`, the stored `YYYY-MM-DD HH:MM[:SS]`
  display format, and bare dates (midnight) into `DateTime`,
  `Timestamp` (UTC) and `TimestampWithTimeZone` columns.
- `time()` -> `<input type="time">` for `Time` columns.
- `radio(options)` -> a `<fieldset>`/`<legend>` group; the submitted value
  goes through the same column-type validation as `select`.
- `color()` -> `<input type="color">` for string columns.
- `hidden()` -> a hidden input carrying the record's value; still
  validated server-side (never trusted because it is invisible).
- `json()` -> a monospace `<textarea>`; the submitted text must parse as
  JSON before it can reach a JSON column, otherwise it becomes a field
  error.
- Stored values are normalized for native date/time inputs in the form
  rendering path (`YYYY-MM-DD`, `YYYY-MM-DDTHH:MM`, `HH:MM`), because
  browsers silently reject other formats.

Deliberately deferred:

- **Multi-select**: `FormInput` is a single-value map, so repeated keys
  collapse. Honoring `select multiple` needs a multi-value form
  contract (and per-relation handling) - a separate decision.
- **Rich text**: needs a client editor asset plus a server-side HTML
  sanitizer allowlist; storing unsanitized HTML would be an XSS vector.
- **File upload**: still deferred per the security design (11-security.md).
- **Repeater**: needs a nested data model and per-item validation.

## Consequences

- Six new constructors on the same explicit builder; no new dependencies.
- JSON columns are editable through the panel without ever accepting
  malformed JSON into the database.
