---
title: "Panel access belongs in the database, not the JWT"
description: "Authentication is not authorization. How PanelAccess makes the host answer one question on every request, with the database connection in hand."
publishedAt: 2026-12-16
category: security
author: Loco Admin Team
image: /blog/covers/panel-access-belongs-in-the-database.svg
imageAlt: "A JWT card being checked against a database row inside a locked panel door."
---

A valid host JWT proves who the caller is. It does not prove they should be allowed into an administration panel. Version 0.2 adds a second, explicit question for every panel route: does this principal have access, according to the host application?

## A policy that can query

The extension point is an async trait that receives the database connection and the authenticated claims:

```rust
use async_trait::async_trait;
use loco_admin::PanelAccess;
use loco_rs::auth::jwt::UserClaims;
use loco_rs::prelude::*;

pub struct AdminsOnly;

#[async_trait]
impl PanelAccess for AdminsOnly {
    async fn can_access(&self, db: &DatabaseConnection, principal: &UserClaims) -> bool {
        users::Model::find_by_pid(db, &principal.pid)
            .await
            .map(|user| user.role.as_deref() == Some("admin"))
            .unwrap_or(false)
    }
}
```

Install it with `.access(AdminsOnly)` on the panel. The check runs after JWT validation and before every panel handler: dashboard, resources, pages, uploads, relation fragments, exports and login-protected assets. A missing policy denies every authenticated principal; an explicit failure returns `403`.

## Roles read fresh on each request

The JWT decoder validates the token. It should not be the place where a role that can change at any time is frozen. `PanelAccess` receives `&DatabaseConnection`, so the example looks up the user's current role on every request. Demoting someone, suspending an account or removing a tenant membership takes effect on their next request without issuing a new token.

`AllowAllPanelAccess` is exported for prototypes and migration from 0.1. It restores “any valid host token enters this panel” explicitly. It is not a production default, and the [upgrading guide](/reference/upgrading/) recommends replacing it with a real policy.

## Panel access sits above resource policies

There are three layers to keep separate:

1. **Authentication** is the host's JWT integration. It identifies the principal.
2. **Panel access** is one async `PanelAccess` check for the whole panel.
3. **Resource and page policies** narrow what a principal may do inside a panel they can already enter. Resources check `Action` values such as `List` or `Delete`; pages implement `can(&UserClaims)`.

A login can succeed and the panel still answer `403`. That is intended: authentication told you who the user is; the policy told you they do not belong here. For principals who do enter, the other policies still apply in the handler.

## Designing the policy

Keep the query small and indexed by the claim you use (usually `principal.pid`). Return `false` on lookup errors instead of `true`. If several panels serve different audiences, give each panel its own policy value. Do not trust a role field copied into a JWT by an old login if roles can change.

The [Login & panel access guide](/guides/authentication-and-access/) covers the full authentication flow, cookie flags and rate limits. The [0.2.0 announcement](/blog/loco-admin-0-2-0-secure-by-default/) summarises why this default changed.
