# ADR 0029: Per-credential request rate limiting

- **Status:** Accepted
- **Date:** 2026-12-21
- **Source:** `crates/loco-admin/src/rate_limit.rs`, `src/panel.rs`, `src/routes.rs`, spike `tests/requests/admin_rate_limit.rs`

## Context

`docs/14-roadmap.md` Phase 4 lists rate/concurrency limits, and
`docs/11-security.md` §11.3 asks to protect login and sensitive or
high-cost operations. The panel already bounds request duration with a
timeout, but nothing bounded request frequency per client.

## Decision

- A fixed-window limiter (`RateLimiter`) bounds requests per client
  credential: the key is a hash of the request's `Authorization` header
  or, for browser sessions, its `Cookie` header. Raw tokens are never
  retained as keys.
- Default budget: **120 requests per minute**, configurable with
  `PanelConfig::rate_limit(RateLimit)` and disableable with
  `without_rate_limit()`. The limiter is created once per panel and
  shared by every route group, so dashboard, resource and page requests
  draw from the same budget.
- Over-budget requests answer **429** through the existing
  `AdminError::RateLimited` (JSON for API/HTMX clients, the styled HTML
  error page for browsers) with a `Retry-After` header.
- Applied to the authenticated route groups only (dashboard, resources,
  pages). Public assets and the login form are not limited: the login
  endpoint has no trusted client identity in the panel's request
  context, so brute-force protection stays a host/reverse-proxy concern
  (documented, not silently skipped).
- State is in-memory and bounded: expired windows are evicted and at
  most 10,000 credentials are tracked; a restarted process starts fresh.
- Concurrency is already bounded by the per-request timeout and the
  server's connection handling; no separate concurrency layer is added
  until a measured need exists.

## Consequences

- Multi-instance deployments limit per instance, not globally; a shared
  limit would need the host's cache/queue and is out of scope.
- Two principals sharing one browser cookie share a budget, which is
  acceptable for a request-frequency guard (it is not authorization).
- Tests cover the limiter window math, bounded state, and the end-to-end
  429 + `Retry-After` behavior in the spike.
