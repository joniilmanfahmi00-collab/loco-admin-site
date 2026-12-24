---
title: Panels & navigation
description: Configure panels, navigation items, timeouts, rate limits and multiple admin areas.
---

A panel is an independent admin area with its own route prefix, branding, navigation, resources, pages, widgets and policies. You build a `Panel` and mount it on your Loco `AppRoutes`.

## PanelConfig

`PanelConfig::new(name)` creates a configuration with these defaults:

| Option | Default | Builder |
| --- | --- | --- |
| `name` | Required display name | `PanelConfig::new("Loco Admin")` |
| `path` | `/admin` | `.path("/admin")` |
| `nav` | Empty | `.add_nav(NavItem::new(label, href))` |
| `theme` | Empty | `.theme("accent", "#167A5B")` |
| `request_timeout` | 30 seconds | `.request_timeout(Duration::from_secs(15))` |
| `rate_limit` | 120 requests / 60 seconds | `.rate_limit(RateLimit::per_minute(60))` or `.without_rate_limit()` |
| `cookie_secure` | `true` | `.without_secure_cookies()` (local HTTP development only) |

```rust
use std::time::Duration;
use loco_admin::{NavItem, PanelConfig, RateLimit};

let config = PanelConfig::new("Loco Admin")
    .path("/admin")
    .request_timeout(Duration::from_secs(15))
    .rate_limit(RateLimit::per_minute(240))
    .add_nav(NavItem::new("Dashboard", "/admin").icon("layout-dashboard"))
    .add_nav(NavItem::new("Posts", "/admin/posts").icon("file-text"));
```

## Panel builder

`Panel::new(config)` accepts registrations with chained methods. Later calls replace earlier ones for single-value hooks.

| Method | Purpose |
| --- | --- |
| `.access(policy)` | Installs the `PanelAccess` policy. **A panel without one denies everyone.** |
| `.authenticator(auth)` | Enables `{panel}/login` and `{panel}/logout` backed by your `AdminAuthenticator`. |
| `.resource(resource)` | Adds a resource (for example `SeaOrmResource<E>`). |
| `.page(page)` | Adds a custom page (`PageOps` or `TemplatePage`). |
| `.widget(widget)` | Adds a dashboard widget; widgets render in registration order. |
| `.audit(audit)` | Replaces the audit hook (default `NoopAudit`). |

```rust
use loco_admin::{Panel, PanelConfig, StatisticCard};

pub fn admin_panel() -> Panel {
    Panel::new(
        PanelConfig::new("Loco Admin")
            .path("/admin")
            .add_nav(NavItem::new("Dashboard", "/admin").icon("layout-dashboard"))
            .add_nav(NavItem::new("Posts", "/admin/posts").icon("file-text")),
    )
    .access(AdminsOnly)
    .authenticator(UserAuthenticator)
    .widget(StatisticCard::<posts::Entity>::new("Posts"))
    .resource(posts_resource())
}
```

## Navigation

Navigation is explicit configuration — resources and pages are never added automatically. Add an item with `NavItem::new(label, href)` and an optional Lucide icon name:

```rust
NavItem::new("Orders", "/admin/orders").icon("shopping-bag")
```

Supported icon identifiers:

`layout-dashboard`, `layout-grid`, `home`, `file-text`, `shopping-bag`, `shopping-cart`, `package`, `users`, `user`, `bar-chart` (alias `chart`), `activity`, `settings`, `database`, `folder`, `shield`, `calendar`, `tag`, `mail`.

Any unknown or missing icon renders a generic document icon, so items stay aligned.

### Active state

The layout marks a navigation item as active (`aria-current="page"`) when:

- the current path equals the item's `href`, or
- the current path is nested below a **non-dashboard** item (`/admin/posts/1/edit` activates `/admin/posts`).

The dashboard item (whose `href` equals the panel path) is active only on the exact panel root, never on nested pages.

## Mounting

Mount one or more panels from `App::routes`:

```rust
use loco_rs::controller::AppRoutes;

fn routes(_ctx: &AppContext) -> AppRoutes {
    let routes = AppRoutes::with_default_routes()
        .add_route(controllers::auth::routes());

    let routes = loco_admin::panel::mount(routes, crate::admin::admin_panel());
    loco_admin::panel::mount(routes, crate::admin::staff_panel())
}
```

Each call returns the updated `AppRoutes`; chain calls to mount multiple panels.

### Multiple panels

Every panel is fully independent. A second panel with its own prefix, resources, branding, theme and policy looks like this:

```rust
pub fn staff_panel() -> Panel {
    Panel::new(
        PanelConfig::new("Staff Area")
            .path("/staff")
            .theme("accent", "#7C3AED")
            .add_nav(NavItem::new("Dashboard", "/staff").icon("layout-dashboard")),
    )
    .access(StaffAccess)
    .page(StaffReportsPage)
}
```

A panel with an authenticator gets its own login and logout routes at `{panel.path}/login` and `{panel.path}/logout`.

## Startup validation

`mount` validates registrations before adding routes and panics on invalid configuration:

- resource or page slugs must not be empty;
- slugs must be unique across all resources and pages of the panel;
- the slugs `login`, `logout` and `assets` are reserved by the panel.

This fails fast at startup instead of producing ambiguous routes at request time.

## Request timeout

Every admin route (dashboard, resources, pages) is wrapped in a timeout using `PanelConfig::request_timeout` (30 seconds by default). When the timeout elapses, the route answers `408 Request Timeout`. Widgets also have their own per-widget timeouts, so a slow widget shows an inline message instead of consuming the whole dashboard budget.

## Shared templates and assets

Panels render through the host application's Tera view engine. Call `loco_admin::views::register_templates(tera)?` during view-engine setup. The panel serves its own browser assets under `{panel.path}/assets/`:

- HTMX and Alpine.js (vendored, versioned, immutable cached);
- the rich text editor bundle (loaded only by forms that declare a rich text field);
- the bundled IBM Plex Sans font;
- brand images (`mark-monogram-rail.png`, `mark-locomotive-tile.png`).

Because the assets live under the panel prefix, hosts do not need to configure static file serving for them.

## Related guides

- [Login & panel access](/guides/authentication-and-access/) — authenticators, access policies, CSRF and rate limits.
- [Theming](/guides/theming/) — tokens, palettes and colour modes.
- [Pages & widgets](/guides/pages-and-widgets/) — compose the dashboard and custom screens.
