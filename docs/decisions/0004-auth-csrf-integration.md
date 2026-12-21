# ADR 0004: Authentication and CSRF integration

- **Status:** Accepted (validated in Phase 0)
- **Date:** 2026-12-17
- **Source:** generated app config, `/api/auth` route tests, `tests/requests/security.rs`

## Context

Loco Admin must integrate with the host application's authentication instead of
introducing a parallel identity system (see `11-security.md` and
`03-panel-system.md`).

## Findings from the Phase 0 spike (Loco 1.4.0)

- The starter ships **JWT authentication** (`auth.jwt.secret`,
  `auth.jwt.expiration`) with a configurable token location: `Authorization:
  Bearer` by default, and optionally `Cookie` or `Query` (single or ordered list).
- Auth endpoints are mounted under `/api/auth`: `register`, `login`, `current`,
  `forgot`, `reset`, `magic-link` (+ `/{token}`), `verify/{token}`,
  `resend-verification-mail`.
- **CSRF/forgery protection** is an enabled middleware by default
  (`middlewares.forgery_protection.enable: true`) - the equivalent of Rails'
  `protect_from_forgery`, refusing cross-site form posts.
- The spike's 12 auth request tests pass (login, register, verify, reset,
  magic link, current user).

## Decision

- `loco-admin` consumes the host app's auth: panel access is derived from the
  authenticated principal the host provides, never from a second user store.
- The default integration target is the JWT mechanism shipped by Loco 1.4,
  with cookie-based delivery supported when the host configures it.
- CSRF protection stays enabled; admin forms must carry the host's CSRF token
  mechanism. HTMX does not remove CSRF risk.

## Open items

- Behavior-tested in the spike (`tests/requests/security.rs`):
  `Sec-Fetch-Site: cross-site` POST -> 403 `cross_site_request`; `same-origin`
  POST passes. In `header` mode requests without those headers (scripts,
  server-to-server) pass by design - deployments relying on browsers must
  keep the middleware enabled.
- Decide how the panel principal type is parameterized by the host app
  (Phase 1).
