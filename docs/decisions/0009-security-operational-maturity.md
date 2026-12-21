# ADR 0009: Security and operational maturity

- **Status:** Accepted (validated in Phase 4)
- **Date:** 2026-12-17
- **Source:** `crates/loco-admin/src/{audit.rs,panel.rs,routes.rs}`, spike `tests/requests/admin_{security,audit}.rs`

## Context

Phase 4 of the roadmap: CSRF integration, audit hooks, rate/concurrency
limits, query and request timeouts, cache bounds, security tests, and
observability hooks - with the exit criterion "documented threat cases pass
and resource limits behave predictably".

## Decision

- **Audit hooks**: async `Audit` trait, `NoopAudit` default, installed per
  panel (`Panel::audit`). Events carry actor, action, resource slug, record id
  and outcome - never submitted values or secrets. Audit failures are logged
  by the implementation and never fail the request. The spike persists rows
  into `audit_logs` and the test asserts one row per mutation.
- **Request timeout**: `PanelConfig::request_timeout` (default 30s) applied
  to every admin route group via `tower_http::timeout::TimeoutLayer`
  (`Routes::layer`), answering 408. The spike proves it with an 8s page under
  a 5s budget.
- **CSRF**: the host app's `forgery_protection` middleware stays enabled and
  covers all admin mutations; a cross-site POST to `/admin/posts` is refused
  with 403 before any handler runs. Token mode remains a host-level option
  (`mode: token`, `auth_session` feature) - not re-implemented here.
- **Security tests** (spike): XSS payloads render escaped, never raw;
  forged ids yield 422 (unparseable) or 404 (unknown, concealed);
  undeclared form fields are ignored (mass assignment impossible).
- **Cache bounds**: the MVP adds no admin-level cache; the host's
  `ctx.cache` is already bounded by Loco configuration. Any future admin
  cache must follow `docs/10-runtime-and-performance.md` §10.3.
- **Rate limiting**: deferred. It requires shared state or backpressure
  design beyond the MVP; the integration point is Loco middleware. Payload,
  pagination, bulk, widget and request limits already bound work.
- **Observability**: structured `tracing` events on widget failure/timeout,
  audit persistence failure, and internal admin errors; metrics integration
  is a host concern.

## Consequences

- Audit rows are per-mutation and best-effort; a transactional audit is an
  application design choice.
- Request timeouts cancel the handler future; a mutation interrupted by a
  timeout may still have committed server-side - the documented posture is
  to keep mutations fast and idempotent-friendly.
- Rate limiting and metrics remain open Phase 4 gaps for a production release.
