# ADR 0031: Secure cookies and a same-origin guard for panel requests

- **Status:** Accepted
- **Date:** 2026-12-23
- **Source:** `crates/loco-admin/src/auth.rs`, `src/csrf.rs`, `src/panel.rs`,
  spike `tests/requests/admin_login.rs`, `tests/requests/admin_security.rs`

## Context

The panel's auth cookie was `HttpOnly; SameSite=Lax` but not `Secure`, so it
could travel over plain HTTP. State-changing panel routes were also only
protected if the host application installed Loco's forgery-protection
middleware; the panel itself did not check where a request came from, so a
host without that middleware was open to cross-site form posts - including
login and logout, which are state-changing too (Issue #4).

## Decision

- **`Secure` by default** on the login and logout cookies. The explicit
  opt-out is `PanelConfig::without_secure_cookies()`, documented for local
  HTTP development only (without it a browser drops the cookie over HTTP).
- **A same-origin guard inside the panel**, applied to every route group
  that can change state: dashboard, resources (forms, relations, uploads,
  export), pages, login and logout.
- The guard **reuses Loco's `is_cross_site` + `is_unsafe`** instead of
  defining a second notion of origin: `Sec-Fetch-Site` decides when the
  browser sends it (`same-origin` and `none` pass, `same-site` does not),
  otherwise `Origin` must match `Host`, and requests with neither header
  (curl, tests, server-to-server) pass because no browser page is involved.
- A **token-based scheme is deferred**: it needs a hidden field in every
  form and HTMX request. The issue accepts a strict origin check as the
  minimum, and this guard now holds even when the host has no forgery
  middleware.
- **Login throttling** remains the host's job and is documented in the
  README; the panel's own limiter only covers authenticated requests.

## Consequences

- Deployments served over plain HTTP must opt out of `Secure` or the auth
  cookie is silently dropped - a visible, documented trade-off.
- Sibling subdomains (`same-site` but not same-origin) are refused, which is
  stricter than `SameSite=Lax` and intentional for an admin surface.
- Non-browser clients that send no browser headers are unaffected.
