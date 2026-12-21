# ADR 0010: Advanced capabilities increment and design tokens

- **Status:** Accepted (validated in Phase 5)
- **Date:** 2026-12-18
- **Source:** `crates/loco-admin/src/{resource,routes,views}.rs`, templates, spike `tests/requests/admin_advanced.rs`

## Context

Phase 5 of the roadmap lists advanced capabilities to prioritize by demand
(`docs/14-roadmap.md`). The core experience is validated (Phases 0-4), so the
first advanced increment was chosen for immediate usefulness and bounded risk.
A separate design direction ("Quiet Precision + Modern Editorial SaaS") asked
for Indigo/Graphite branding with design tokens as a core feature.

## Delivered

- **Cell kinds**: table columns render as text, badge, or boolean
  (`TableColumn::{text,badge,boolean}`) - presentation stays explicit.
- **Flash messages**: mutations redirect with `?flash=<code>`, mapped to a
  message server-side and rendered as a status banner.
- **Bulk delete**: one POST per selection through a single HTML form
  (`formaction` for per-row deletes); bounded to 50 ids, authorized by the
  `Delete` policy, audited per record.
- **CSV export**: streams the declared table columns, bounded to 10,000 rows,
  RFC-style quoting, `text/csv` + attachment headers.
- **Multiple panels**: `mount` composes; the spike serves `/admin` and
  `/staff` with independent branding, navigation, and pages.
- **Design tokens**: `PanelConfig::theme` maps arbitrary tokens into CSS
  variables (`--accent`, `--radius`, fonts...). Defaults follow the design
  direction: Indigo `#6366F1` accent, Slate/Graphite neutrals, light and dark
  (`prefers-color-scheme`), Geist font stack with system fallbacks, 8-12px
  radii, 150ms transitions, `prefers-reduced-motion` respected, subtle glass
  only on the sticky topbar.

## Deferred (with reasons)

- **Relation managers**: need a relation configuration model on resources.
- **File uploads**: blocked by the security contract required in
  `docs/05-form-builder.md` §5.6.
- **SSE/WebSocket**: needs the realtime design of
  `docs/10-runtime-and-performance.md` §10.5.
- **CLI generators**: `loco generate` already covers app-side scaffolding.
- **Tailwind pipeline**: ADR 0005 keeps frontend builds contributor-only; the
  MVP ships plain CSS driven by tokens.

## Consequences

- The UI is token-driven: rebranding a panel requires configuration, not
  template edits.
- Bulk operations remain a bounded loop over single-record deletes; a
  set-based query is a later optimization.
