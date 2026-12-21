# ADR 0017: Chart and activity-feed widgets

- **Status:** Accepted
- **Date:** 2026-12-18
- **Source:** `crates/loco-admin/src/widget.rs`, spike `tests/requests/admin_dashboard.rs`

## Context

`docs/07-dashboard-widgets.md` §7.3 lists statistic cards, recent records,
an activity feed, and charts as the initial widget types; only the first
two existed. The design direction (Figma dashboard concept) shows a bar
chart. Charting must not pull in a heavy JavaScript charting runtime
(docs/07 §7.3), and widget queries must stay explicit and bounded
(docs/07 §7.4).

## Decision

Three new widgets join `StatisticCard` and `RecentRecords`, all rendering
server-side HTML+CSS (no chart library, no client state):

- `CategoryChart<E>` counts records per distinct value of one declared
  column and renders horizontal bars. Display labels can be mapped per
  raw value (`value_label("true", "Published")`); surplus categories fold
  into "Other".
- `RecordsOverTime<E>` counts records per UTC month over the last N
  months (default 6) from one declared timestamp column and renders
  vertical bars, the current month emphasized. Month arithmetic is done
  in UTC with a small civil-date conversion, so the crate needs no
  date-library dependency for bucketing.
- `ActivityFeed<E>` renders the newest records of any entity (typically
  the host's audit-log entity) as headline + meta items with relative
  timestamps ("5 min ago"). The framework keeps no audit schema of its
  own; the host declares which columns are the headline and meta, like
  every other widget declaration.

Aggregation is in-memory over one projected column, bounded by
`MAX_CHART_SCAN` (5,000 values, newest first for the time chart). When a
scan hits the cap, the widget renders a note saying so instead of
silently presenting partial data as complete. A records-over-time widget
pointed at a non-timestamp column fails into the standard widget error
placeholder (logged), it does not fabricate data.

## Consequences

- Dashboard data behavior stays inspectable: each chart is one bounded,
  single-column query. Hosts with very large tables should declare
  chart columns that are indexed, or build a custom widget over a
  pre-aggregated query - the trait still allows that.
- Relative timestamps and month labels are English month abbreviations,
  matching the admin templates' current single-language state.
