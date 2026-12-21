# ADR 0021: Form sections and a two-column field grid

- **Status:** Accepted
- **Date:** 2026-12-19
- **Source:** `crates/loco-admin/src/resource/{form,mod,sea_orm_resource}.rs`, `src/routes.rs`, `assets/views/admin/resource_form.html`

## Context

The form builder rendered one flat, single-column list of fields. Longer
forms (orders with relations, users with profile details) had no way to
group related fields under a heading or to pair short fields side by
side, which the design direction's dense-but-readable layout calls for.
A repeater was also requested but needs a nested data model, indexed
input parsing, and per-item server validation - a larger architectural
decision than layout metadata.

## Decision

- `Form<C>` now owns ordered `FormSection<C>` values (`title`,
  `description`, `fields`). The existing builder stays source-compatible:
  `Form::new().field(..)` puts fields in an implicit untitled section,
  and `Form::section(title)` / `.section_description(..)` start and
  describe a new one. `Form::fields()` flattens the sections for
  validation and value merging, so the server-side behavior is
  unchanged.
- `FormField::half()` sets `FieldSpan::Half` (default `Full`). The
  resource form renders a two-column CSS grid: full fields span both
  columns, half fields pair up, and below 40rem everything stacks into
  one column. Fieldset/legend markup keeps the grouping semantic.
- `ResourceOps::form_sections()` exposes the layout as
  `FormSectionMeta` (default: one untitled section with every field), and
  the form route merges values/errors into each section's field views.
  Fields not claimed by a declared section are appended in a trailing
  untitled section, so no field can silently disappear.
- Repeaters are deliberately not implemented: they need a storage and
  validation design of their own and will be decided separately.

## Consequences

- The form template contract changed: `form.sections` replaces the flat
  `form.fields` (the has-one relation form keeps its flat list). Custom
  host templates extending the admin layout must adopt sections.
- New field kinds and layout options remain additive on the same
  builder.
