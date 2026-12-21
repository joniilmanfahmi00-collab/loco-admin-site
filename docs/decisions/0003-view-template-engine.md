# ADR 0003: View and template engine

- **Status:** Accepted (validated in Phase 0)
- **Date:** 2026-12-17
- **Source:** generated app (`src/initializers/view_engine.rs`, `src/controllers/page.rs`)

## Context

Loco renders server-side views through a `ViewEngine` extractor backed by a
`ViewRenderer` trait. The generated starter uses Tera and demonstrates:

```rust
async fn index(ViewEngine(v): ViewEngine<TeraView>) -> Result<Response> {
    format::render().view(&v, "home/hello.html", data!({}))
}
```

Templates live in `assets/views/`, and a `t()` i18n function can be registered
through `fluent-templates` (FTL resources in `assets/i18n/`).

## Decision

- Use Loco's view integration: handlers depend on the `ViewEngine` extractor
  and the `ViewRenderer` trait, not on Tera types directly where avoidable.
- Default template engine for Loco Admin: **Tera** (2.4.0 as resolved by Loco
  1.4.0), with HTML templates under a project-owned views directory.
- i18n via `fluent-templates` stays optional; Loco Admin must not require FTL
  resources to function.
- Full pages and HTMX fragments are distinct templates; a fragment template
  renders a partial (no `<html>` wrapper). The `HX-Request` header is treated
  as a rendering hint only, never as an authorization signal.

## Consequences

- Swapping engines later is possible without touching call sites that use
  `ViewRenderer`.
- Fragment/full-page templates must be tested for data equivalence
  (see `06-table-builder.md` acceptance criteria).
