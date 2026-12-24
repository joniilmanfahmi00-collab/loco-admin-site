---
title: Installation
description: Add loco-admin to a Loco.rs application, register templates and mount a panel.
---

This page takes an existing Loco.rs application from dependency to a mounted, protected admin panel. For a complete example with a resource, see the [Quickstart](/getting-started/quickstart/).

## Add the dependency

```sh
cargo add loco-admin
```

Or add it to `Cargo.toml`:

```toml
[dependencies]
loco-admin = "0.2"
```

Loco Admin uses your application's existing Loco, SeaORM, Axum, Tera and `async-trait` dependencies, so no extra framework versions are introduced.

## Compatibility

| Loco Admin | Loco.rs | SeaORM | Tera | Rust |
| --- | --- | --- | --- | --- |
| 0.2.x | 1.4 | 2.0 | 2.4 | 1.94+ |

## 1. Register the embedded templates

Loco Admin renders through your application's Tera view engine. Register the embedded admin templates from your view-engine initializer, inside `TeraView::build_with_post_process`:

```rust
use async_trait::async_trait;
use loco_rs::{
    app::{AppContext, Initializer},
    controller::views::engines,
    controller::AppRoutes,
    Result,
};
use axum::Router as AxumRouter;

pub struct AdminViews;

#[async_trait]
impl Initializer for AdminViews {
    fn name(&self) -> String {
        "admin-views".to_string()
    }

    async fn after_routes(
        &self,
        router: AxumRouter,
        _ctx: &AppContext,
    ) -> Result<AxumRouter> {
        let tera_engine = engines::TeraView::build_with_post_process(|tera| {
            loco_admin::views::register_templates(tera)?;
            Ok(())
        })?;
        Ok(router)
    }
}
```

If your application already builds a `TeraView` (for example to load your own `assets/views/**/*.html` templates), call `loco_admin::views::register_templates(tera)?` inside the existing post-process closure instead. Keep in mind that templates which extend `admin/layout.html` must be registered on the same `Tera` instance.

## 2. Configure JWT and storage

The built-in login form sets a JWT cookie, and `PanelAuth` reads the token through Loco's JWT extractor. To use the login form, configure Loco to read the token from a cookie, or include the cookie alongside other locations:

```yaml
auth:
  jwt:
    secret: <your-secret>
    expiration: 604800
    location:
      from: Cookie
      name: auth_token
```

`auth_token` is also the default cookie name when a cookie location is not configured, but the token still has to be extractable from the request, so a `Cookie` location is required for browser sessions created by the login form. If you keep the default `Authorization: Bearer` location only, API clients can authenticate with bearer tokens; browser sessions need at least a cookie fallback or a custom login flow.

If you use **file upload fields**, configure a Loco storage driver as well; Loco defaults to a null storage implementation.

```yaml
storage:
  kind: Local
  path: "storage"
```

## 3. Implement access and authentication

Panels **deny access by default**. Supplying a valid host JWT is not enough; install a `PanelAccess` policy on the panel.

```rust
use async_trait::async_trait;
use loco_admin::{AdminAuthenticator, AdminResult, PanelAccess};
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
        // Look the principal up in your own model; do not trust role claims.
        // Example: return users::Model::find_by_pid(db, &principal.pid)
        //     .await
        //     .map(|user| user.role.as_deref() == Some("admin"))
        //     .unwrap_or(false);
        let _ = (db, principal);
        false
    }
}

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
        // Example:
        // match users::Model::find_by_email(db, email).await {
        //     Ok(user) if user.verify_password(password) => Ok(Some(user.pid.to_string())),
        //     _ => Ok(None),
        // }
        let _ = (db, email, password);
        Ok(None)
    }
}
```

- `PanelAccess::can_access` receives the database connection, so you can query roles or tenant membership on every request. Role changes take effect on the next request.
- `AdminAuthenticator::authenticate` verifies email and password and returns the principal `pid` that becomes the JWT subject.
- `AllowAllPanelAccess` is an explicit opt-in that lets any authenticated principal in. It exists for local prototypes and migration; prefer a real policy in production.

## 4. Compose and mount the panel

Define a panel and mount it on your `AppRoutes`:

```rust
use loco_admin::{NavItem, Panel, PanelConfig};
use loco_rs::controller::AppRoutes;

pub fn admin_panel() -> Panel {
    Panel::new(
        PanelConfig::new("Loco Admin")
            .path("/admin")
            .add_nav(NavItem::new("Dashboard", "/admin").icon("layout-dashboard")),
    )
    .access(AdminsOnly)
    .authenticator(UserAuthenticator)
}
```

```rust
fn routes(_ctx: &AppContext) -> AppRoutes {
    let app_routes = AppRoutes::with_default_routes();
    loco_admin::panel::mount(app_routes, admin_panel())
}
```

`loco_admin::panel::mount` returns the `AppRoutes` with the panel routes attached. Chain calls if you run more than one panel:

```rust
let routes = AppRoutes::with_default_routes();
let routes = loco_admin::panel::mount(routes, admin_panel());
loco_admin::panel::mount(routes, staff_panel())
```

### Local development over plain HTTP

Auth cookies are marked `Secure` by default. Browsers drop `Secure` cookies on plain `http://` origins, so local development without HTTPS needs an explicit opt-out:

```rust
PanelConfig::new("Loco Admin")
    .without_secure_cookies() // local HTTP development only
```

Never disable secure cookies in production.

## 5. Optional: register the generator task

To generate starter resource and page modules from the command line, register the Loco task:

```rust
use loco_rs::{app::AppContext, task::Tasks};

fn register_tasks(tasks: &mut Tasks) {
    tasks.register(loco_admin::gen::AdminGenerateTask);
}
```

See [CLI generator](/guides/cli-generator/) for the available arguments.

## Verify the mount

Start your application and open `/admin`:

1. Anonymous browser requests are redirected to `/admin/login`.
2. After submitting valid credentials, the panel sets the auth cookie and redirects to `/admin` (or the safe relative `next` target).
3. If the account authenticates but your `PanelAccess` policy returns `false`, the panel answers `403 Forbidden`.
4. If no access policy is installed at all, the panel also answers `403 Forbidden` (deny by default).

:::caution
`mount` validates registrations at startup and panics on an empty slug, a duplicate resource/page slug, or a slug reserved by the panel (`login`, `logout`, `assets`). Failing fast at boot is intentional.
:::

## Next steps

- Follow the [Quickstart](/getting-started/quickstart/) to add a SeaORM resource and dashboard widgets.
- Read [Core concepts](/getting-started/concepts/) for the request lifecycle and policies.
- Read [Login & panel access](/guides/authentication-and-access/) for cookie, CSRF and rate-limit details.
