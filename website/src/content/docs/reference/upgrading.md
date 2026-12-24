---
title: Upgrading from 0.1
description: What changes between loco-admin 0.1 and 0.2, and how to migrate panels safely.
---

Version 0.2 is a security-hardening release. Before the upgrade, every panel without a policy was reachable by any valid host JWT, auth cookies did not require HTTPS, and state-changing requests relied on the host application's own CSRF middleware. After the upgrade those defaults are reversed: panel access is denied by default, cookies are `Secure`, and the panel checks the request origin itself.

This guide covers the steps a host application must take. See the [changelog](https://github.com/loco-admin/loco-admin/blob/main/CHANGELOG.md) for the complete list of fixes.

## 1. Update the dependency

```toml
[dependencies]
loco-admin = "0.2"
```

The compatibility baseline is Loco.rs 1.4, SeaORM 2.0, Tera 2.4 and Rust 1.94 or newer.

## 2. Install a panel access policy

**This is the main breaking change.** A panel built with `Panel::new(..)` and no `.access(..)` now denies every authenticated principal. Anonymous users still go to login when an authenticator is installed; after a successful login they receive `403 Forbidden` if the policy denies them or is absent.

Install a real policy on every panel:

```rust
use async_trait::async_trait;
use loco_admin::PanelAccess;
use loco_rs::auth::jwt::UserClaims;
use loco_rs::prelude::*;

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

```rust
Panel::new(config)
    .access(AdminsOnly)
    .authenticator(UserAuthenticator)
```

The policy runs once on every panel route after JWT validation: dashboard, resources, pages, uploads, relations, exports and relation fragments. It receives the database connection, so look up the user's current role, tenant or account status on each request instead of trusting role claims in the token. Role changes apply on the next request without issuing a new token.

If you are migrating a prototype and need the previous "any valid JWT" behaviour temporarily, opt in explicitly:

```rust
Panel::new(config).access(loco_admin::AllowAllPanelAccess)
```

`AllowAllPanelAccess` bypasses the panel gate only; resource and page policies still apply. It is not recommended for production.

## 3. Handle the secure cookie default

Login and logout cookies stay `HttpOnly` and `SameSite=Lax`, and are now `Secure` by default. Browsers will not store or send a `Secure` cookie over plain `http://`, so a local deployment on HTTP must opt out explicitly:

```rust
PanelConfig::new("Loco Admin")
    .without_secure_cookies() // local HTTP development only
```

Keep the default for any deployment served over HTTPS. Do not ship `.without_secure_cookies()` in production. The opt-out is a `PanelConfig` field (`cookie_secure: false`); if you construct `PanelConfig` with a struct literal rather than the builder, add that field or switch to `PanelConfig::new(..)` and builders.

## 4. Expect the same-origin guard

Every state-changing panel request — resource forms and bulk delete, relation attach/detach and has-one saves, login and logout — now passes an origin check inside the panel, independent of whether your host registered Loco's forgery middleware.

| Request | Result |
| --- | --- |
| Browser sends `Sec-Fetch-Site: same-origin` or `none` | Allowed |
| Browser sends `Sec-Fetch-Site: same-site` or `cross-site` | `403 cross_site_request` |
| No `Sec-Fetch-Site`; `Origin` matches `Host` (including port) | Allowed |
| No `Sec-Fetch-Site`; `Origin` is `null` or does not match `Host` | `403 cross_site_request` |
| Neither `Sec-Fetch-Site` nor `Origin` (curl, tests, server-to-server) | Allowed |

Most same-origin forms and HTMX requests need no change. Things to check when upgrading:

- A reverse proxy must pass the original `Host` and `Origin` to the application so they match. If the proxy rewrites `Host`, same-origin form posts will be rejected.
- A sibling subdomain is `same-site` but not same-origin. Requests from one sibling to another are refused, unlike with `SameSite=Lax` alone. Keep admin forms on the same origin.
- Cross-site form posts, including ones targeting login or logout, must be replaced with a same-origin flow.
- Integration tests and scripts that send no browser headers continue to pass. Tests that send a mismatched `Origin` will now get `403`.

GET/HEAD/OPTIONS requests are not subject to the guard. The response body for a rejected unsafe request is the plain text `cross_site_request`.

## 5. Review other 0.2 changes

These are not configuration requirements, but may affect tests or assumptions:

- **Bulk delete is atomic.** The built-in `SeaOrmResource` deletes the batch in one database transaction; a failing id rolls the whole batch back. Audit events are written per id only after the commit, and uploads are removed after the commit. If you implement `ResourceOps` yourself, override `delete_many` to make your backend atomic; the trait default is a plain loop.
- **Upload cleanup.** Files stored for a submission that later fails validation or the database write are removed. Files of replaced, cleared or deleted records are removed after the successful write. Single and bulk deletes follow the same rule. Cleanup failures are logged and do not fail the request.
- **Audit coverage.** Attach, detach and has-one saves now emit audit `Update` events for the owning record. Bulk delete writes events after the commit.
- **Search.** Matching is case-insensitive on every supported database and `%`/`_` in the query are matched literally. If you depended on SQL wildcard behaviour in search, it is gone.
- **List and export queries.** List item/page counts use one query. CSV export seeks by primary key in batches of 500 with a 10,000-row cap; it returns the declared columns in primary-key order.
- **Panel access hook.** `Panel::access`, the `PanelAccess` trait and `AllowAllPanelAccess` are new public API; the `loco_admin::csrf` module is public.

## Verify the upgrade

Run the checks that match the behaviour you rely on:

1. With no `.access(..)`, an authenticated request to `/admin` returns `403`.
2. Your real policy admits an administrator and denies a non-administrator; changing the stored role takes effect on the next request.
3. Over plain HTTP in development, login succeeds only with `.without_secure_cookies()`; over HTTPS the default sets a `Secure` cookie.
4. A POST with `Origin: https://evil.example` (or `Sec-Fetch-Site: cross-site`) returns `403 cross_site_request`.
5. Same-origin login, resource create/edit/delete, relation attach/detach and has-one save all succeed.
6. Bulk delete of a batch containing an invalid id removes no records and emits no audit rows.
7. A failed form submission with an uploaded file leaves no new file in storage.

## Related reference

- [Login & panel access](/guides/authentication-and-access/) — policies, cookie flags, same-origin guard and rate limits.
- [Configuration](/reference/configuration/) — defaults and limits in 0.2.
- [Auditing](/guides/auditing/) — audit event coverage.
- [ADR 0030: Panel-level access policy](https://github.com/loco-admin/loco-admin/blob/main/docs/decisions/0030-panel-access-policy.md)
- [ADR 0031: Cookie and CSRF hardening](https://github.com/loco-admin/loco-admin/blob/main/docs/decisions/0031-cookie-and-csrf-hardening.md)
