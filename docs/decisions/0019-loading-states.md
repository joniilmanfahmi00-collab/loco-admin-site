# ADR 0019: Loading states for HTMX interactions

- **Status:** Accepted
- **Date:** 2026-12-19
- **Source:** `assets/views/admin/fragments/{resource_table,related_list,related_attach_search,related_one_form}.html`, `assets/views/admin/{resource_form,fragments/related_section}.html`, spike `tests/requests/admin_loading.rs`

## Context

The motion guidelines (`docs/design/motion-and-effects.md` §5) ask for
skeleton loading on content regions, spinners for small async controls,
no flicker for very short operations, and a static fallback under
reduced motion. Until now no HTMX control in the panel showed any
loading feedback, even though pagination, search, and sorting swap whole
tables.

Use cases in scope are the ones that exist: resource-list pagination /
search / sort / refresh, related-list pagination and search, attach and
detach, relation search, and has-one saves. File upload does not exist
yet, so no upload progress UI was built; the spinner component added
here is the one an upload control will reuse.

## Decision

- Resource and related tables get a **skeleton overlay**: skeleton
  toolbar/rows absolutely covering the swapped region, wired with
  `hx-indicator` from every control that swaps it (search input, sort
  links, refresh, pagination, detach, attach). The overlay fades in only
  after a 180 ms delay, so sub-180 ms responses never flicker, and it
  captures pointer events while visible so racing clicks cannot queue
  contradictory swaps.
- Relation and attach searches get a small **spinner** indicator next
  to the input (with an sr-only "Searching..." status). The has-one
  save form uses `hx-disabled-elt` so its submit button cannot be
  double-submitted while the request runs.
- Shimmer runs on transform-free background-position at the documented
  1.5 s; the global `prefers-reduced-motion` rule already disables all
  animations/transitions, leaving a static skeleton.
- Skeletons sit inside the swapped fragment itself, so every swap
  renders a fresh, correctly-id'd indicator; HTMX's class toggling and
  the existing stable-id focus restoration keep working.

## Consequences

- Dashboard widgets are still rendered synchronously server-side, so
  they deliberately show no skeleton: deferred per-widget loading would
  need new fragment endpoints and is a separate decision if real widget
  latency ever justifies it.
- There is still no global toast/flash transport; flash messages keep
  rendering inside the list fragment with `role="status"`, which
  assistive technologies announce on swap.
