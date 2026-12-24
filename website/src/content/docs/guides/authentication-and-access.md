---
title: Login & panel access
description: Host JWT authentication, the built-in login routes, deny-by-default panel access, CSRF protection, rate limits and cookies.
---

Loco Admin does not implement its own user system. It relies on the host application's JWT authentication and adds two layers on top:

1. an optional **authenticator** that enables a browser login/logout flow;
2. a required **panel access policy** that decides which authenticated principals may enter the panel.

Resource policies, page checks and relation policies then narrow what a principal can do inside the panel.

## Authentication flow

`PanelAuth` extracts and validates the host JWT, applies the per-principal rate limit, then calls the installed `PanelAccess` policy.

- **Anonymous browser request** (when the panel has an authenticator): `303` redirect to `{panel.path}/login?next={current-path}` for safe relative paths.
- **Anonymous request without an authenticator**: `401 Unauthorized`.
- **Anonymous HTMX request**: `401 Unauthorized` so the client can react.
- **Authenticated but denied by the access policy**: `403 Forbidden`.
- **Invalid or missing policy on a panel**: `403 Forbidden` (deny by default).

## Enabling login and logout

Implement `AdminAuthenticator` and register it with `Panel::authenticator`:

```rust
use async_trait::async_trait;
use loco_admin::{AdminAuthenticator, AdminResult};
use loco_rs::prelude::*;

pub struct UserAuthenticator;

#[async_trait]
impl AdminAuthenticator for UserAuthenticator {
    async fn authenticate(
        &self,
        db: &DatabaseConnection,
        email: &str,
        password: &str,
    ) -> AdminResult<Option<String>> {
        // Return the principal `pid` on success, `Ok(None)` on bad credentials.
        match users::Model::find_by_email(db, email).await {
            Ok(user) if user.verify_password(password) => Ok(Some(user.pid.to_string())),
            _ => Ok(None),
        }
    }
}
```

```rust
Panel::new(config)
    .access(AdminsOnly)
    .authenticator(UserAuthenticator)
```

This registers:

| Method | Route | Behaviour |
| --- | --- | --- |
| `GET` | `{panel.path}/login` | Renders the standalone login page |
| `POST` | `{panel.path}/login` | Verifies credentials, sets the auth cookie, redirects |
| `POST` | `{panel.path}/logout` | Clears the auth cookie and redirects to the login page |

### Login behaviour

- The login form posts `email`, `password` and an optional `remember` checkbox.
- On success, a JWT is generated from the host's `auth.jwt` configuration with the returned principal `pid` as subject, and written to an auth cookie.
- Without `remember`, the cookie is a session cookie. With `remember` checked, it expires after `auth.jwt.expiration` seconds (`Max-Age`).
- The redirect target is the `next` query parameter when it is a safe relative path (starts with `/`, not `//`, and contains no `&`, space, `%` or `#`); otherwise it redirects to the panel root.
- Invalid credentials re-render the form with `401 Unauthorized`, the error message and the submitted email preserved.

### JWT configuration and the auth cookie

The cookie name comes from the host's Loco JWT configuration:

- a single `Cookie` location uses its configured `name`;
- with a list of locations, the first `Cookie` entry is used;
- otherwise the cookie name falls back to `auth_token`.

```yaml
auth:
  jwt:
    secret: <your-secret>
    expiration: 604800
    location:
      from: Cookie
      name: auth_token
```

For the built-in login form to produce a browser session, Loco's JWT extractor must also be able to read the cookie. If your JWT location is `Bearer` only, the login form sets a cookie the app will not read as a token; either add the cookie location, use a location list (`Cookie` plus `Bearer`), or omit `Panel::authenticator` and let the host application own the login flow.

### Cookie flags

| Attribute | Value |
| --- | --- |
| `Path` | `/` |
| `HttpOnly` | Always set |
| `SameSite` | `Lax` |
| `Secure` | Set by default; opt out with `PanelConfig::without_secure_cookies()` for plain-HTTP local development only |
| `Max-Age` | Set on login with "Remember me"; cleared cookies use `Max-Age=0` |

:::caution
Browsers refuse to store `Secure` cookies on plain `http://` origins. If your local development runs over HTTP, `.without_secure_cookies()` is required for login to work — never disable it in production.
:::

### Login throttling

Brute-force protection and throttling of the login endpoint are the host application's or reverse proxy's responsibility. The panel's own rate limiter only covers authenticated panel requests.

## Panel access policy

```rust
#[async_trait]
pub trait PanelAccess: Send + Sync {
    async fn can_access(
        &self,
        db: &DatabaseConnection,
        principal: &UserClaims,
    ) -> bool;
}
```

- Considered on every panel route (dashboard, resources, pages, uploads, relations, export) after authentication.
- Receives the database connection, so policies can look up the user's current role or tenant membership.
- Read roles from the database on each request rather than trusting role claims in the JWT, so changes take effect on the next request.
- **Deny by default:** a panel with no access policy denies every principal. `AllowAllPanelAccess` explicitly restores "any authenticated principal" behaviour (not recommended for production).

```rust
pub struct AdminsOnly;

#[async_trait]
impl PanelAccess for AdminsOnly {
    async fn can_access(
        &self,
        db: &DatabaseConnection,
        principal: &UserClaims,
    ) -> bool {
        users::Model::find_by_pid(db, &principal.pid)
            .await
            .map(|user| user.role.as_deref() == Some("admin"))
            .unwrap_or(false)
    }
}
```

An authenticated principal that fails the panel access check receives `403 Forbidden`; the login flow itself succeeded, so the user visibly lacks panel access.

## Resource and page policies

Panel access is the outer gate; resource policies apply on top.

```rust
use loco_admin::{Action, Policy};
use loco_rs::auth::jwt::UserClaims;

pub struct ReadOnlyForMembers;

impl Policy for ReadOnlyForMembers {
    fn can(&self, principal: &UserClaims, action: Action) -> bool {
        match action {
            Action::List | Action::View => true,
            Action::Create | Action::Update | Action::Delete => is_editor(principal),
        }
    }
}
```

```rust
SeaOrmResource::new("posts", "Posts", posts::Column::Id)
    .policy(ReadOnlyForMembers)
```

`Action` has five variants: `List`, `View`, `Create`, `Update`, `Delete`. The default policy is `AllowAuthenticated` (all actions allowed for any authenticated principal that passed panel access). Each action is checked on the server before the handler runs:

- `List` — list view, search, CSV export;
- `View` — record detail, edit form, upload downloads;
- `Create` — new form and create submission;
- `Update` — edit submission, relation mutations;
- `Delete` — single delete and bulk delete.

Custom pages implement `PageOps::can(&self, principal) -> bool` (default `true`). Relation managers have their own selection policy hooks; see [Relations](/guides/relations/).

## CSRF and same-origin protection

Every state-changing panel route is protected by an internal same-origin guard, independent of the host's forgery middleware:

- Safe methods (`GET`, `HEAD`, `OPTIONS`) are never checked.
- Unsafe methods (`POST`, `PUT`, `PATCH`, `DELETE`, …) must be same-origin:
  - when `Sec-Fetch-Site` is sent, `same-origin` and `none` pass; `same-site` and `cross-site` fail;
  - otherwise `Origin` must match `Host` (including port); a `null` origin fails;
  - requests with neither header (curl, tests, server-to-server) pass because no browser page is involved.
- Rejected requests receive `403` with the plain-text body `cross_site_request`.

The guard covers the dashboard, resources (forms, relation mutations, bulk delete), pages, login and logout. Because `SameSite=Lax` cookies are still sent on top-level cross-site form posts, this guard is what actually blocks those CSRF attempts. The guard is intentionally stricter than `SameSite`: sibling subdomains are `same-site` but not same-origin and are refused.

## Rate limiting

Each authenticated principal has a fixed-window request budget keyed by `claims.pid`:

- Default: **120 requests per 60 seconds**.
- Configurable per panel: `.rate_limit(RateLimit::per_minute(240))` or `.rate_limit(RateLimit::new(count, window))`.
- Disable with `.without_rate_limit()`.
- Over-budget requests receive `429 Too Many Requests` with a `Retry-After` header (seconds).
- State is in memory and bounded: expired windows are evicted, and excess tracked principals are evicted oldest-first. Limits apply per application instance, not globally across instances.
- Login, logout and public panel assets are not part of the authenticated rate-limited groups.

```rust
use loco_admin::RateLimit;
use std::time::Duration;

PanelConfig::new("Loco Admin")
    .rate_limit(RateLimit::new(300, Duration::from_secs(60)))
```

## Errors and status codes

| Situation | Status | Body |
| --- | --- | --- |
| Missing or invalid JWT (HTMX or no login route) | `401` | JSON error `unauthorized` (or HTML page for browsers) |
| Anonymous browser with login enabled | `303` | Redirect to login page |
| Access policy denies or is missing | `403` | JSON error `forbidden` / styled HTML error page |
| Resource or page policy denies | `403` | JSON error `forbidden` / styled HTML error page |
| Rate limit exceeded | `429` | JSON error `rate_limited`, `Retry-After` header |
| Cross-site unsafe request | `403` | Text `cross_site_request` |
| Request timeout | `408` | Timeout response |
