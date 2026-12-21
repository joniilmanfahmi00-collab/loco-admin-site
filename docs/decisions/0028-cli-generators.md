# ADR 0028: CLI generators as a Loco task

- **Status:** Accepted
- **Date:** 2026-12-21
- **Source:** `crates/loco-admin/src/gen.rs`, spike `tests/tasks/admin_generate.rs`

## Context

The roadmap lists CLI generators as a Phase 5 capability. Loco's own
`cargo loco generate` dispatches to the fixed `loco-gen` crate
(`Component` enum), which an application or third-party crate cannot
extend - a host cannot register a new `cargo loco generate` component.

## Decision

- Generators ship as a **Loco task** (`AdminGenerateTask`, task name
  `admin:generate`) that hosts register in `App::register_tasks` like
  any other task. This is Loco's supported extension point and keeps
  the toolchain Loco-first (no second CLI binary, no new argument
  parser).
- The rendering logic is a plain, testable library API in
  `loco_admin::gen`: `ResourceSpec` + `render_resource`, `render_page`,
  and `write_output` (refuses to overwrite unless forced).
- Usage:
  `cargo loco task admin:generate -- --kind resource --slug posts --label Posts --model posts --columns title:text,published:boolean`
  renders a ready-to-mount `SeaOrmResource` module;
  `--kind page --slug reports --label Reports` renders a page
  registration. Columns are `name:kind` pairs where kind is one of
  `text`, `number`, `boolean`, `date`, `datetime`, `badge`, `link`,
  `rich_text`.
- Output goes to stdout by default (the developer decides where it
  belongs); `--out <path>` writes the file, creating parent directories,
  and `--force` allows overwriting.
- Search columns default to every text column and can be overridden with
  `--search`.

## Consequences

- No new dependencies: the task uses `loco_rs::task::{Task, Vars}`,
  already part of the Loco stack.
- Relational fields, multi-select options, files and repeaters are not
  generated automatically - they need per-application detail and stay a
  manual (documented) step.
- The generator renders a module, not a full migration/entity: Loco's
  own generators keep owning the model/migration layer.
