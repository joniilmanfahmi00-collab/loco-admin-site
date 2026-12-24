---
title: Pages & widgets
description: Add Tera-backed custom pages, implement PageOps, and build a dashboard with built-in or custom widgets.
---

Resources cover CRUD. When a workflow does not fit a table-and-form shape, add a **custom page**; when you want an overview on the panel root, register **dashboard widgets**. Both use `Panel` builder methods.

## Custom pages

Every page has a URL slug and a label. A page is mounted at `{panel.path}/{slug}` and is served only for `GET` requests. Loco Admin renders it inside the panel layout, so it gets the same navigation, theme and assets as the rest of the panel.

Pages are not added to navigation automatically. Add a matching `NavItem` with the page URL when it should appear in the sidebar.

### TemplatePage

`TemplatePage` renders a host-registered Tera template with the panel's view data. Register the page on the panel and add its navigation entry:

```rust
use loco_admin::{NavItem, Panel, PanelConfig, TemplatePage};

pub fn admin_panel() -> Panel {
    Panel::new(
        PanelConfig::new("Loco Admin")
            .add_nav(NavItem::new("Dashboard", "/admin").icon("layout-dashboard"))
            .add_nav(NavItem::new("Reports", "/admin/reports").icon("bar-chart")),
    )
    // .access(..), .resource(..), .widget(..)
    .page(TemplatePage::new(
        "reports",             // URL slug: /admin/reports
        "Reports",             // label
        "admin/reports.html",  // template registered on the host's Tera
    ))
}
```

The template lives in your application (for example `assets/views/admin/reports.html`) and must be registered on the same `Tera` instance as the Loco Admin templates. Extend `admin/layout.html` so it inherits navigation, theme styles and scripts:

```html
{% extends "admin/layout.html" %}

{% block title %}Reports - {{ panel.name }}{% endblock %}

{% block content %}
<div class="page-head">
  <div>
    <h1>Reports</h1>
    <p class="subtitle">Content overview</p>
  </div>
</div>
<p>Signed in as <span class="mono">{{ principal_pid }}</span>.</p>
{% endblock %}
```

`TemplatePage` is for pages whose data is static or already available in the panel context. For a page that queries the database or accepts a parameter, implement `PageOps`.

### PageOps

`PageOps` gives the page full control over its response: it receives the Loco `AppContext`, the host's `TeraView` and a per-request `PanelContext`.

```rust
use async_trait::async_trait;
use loco_admin::{AdminError, AdminResult, PageOps, PanelContext};
use loco_rs::{
    app::AppContext,
    controller::views::engines::TeraView,
    prelude::*,
};
use sea_orm::{EntityTrait, PaginatorTrait};

pub struct ReportsPage;

#[async_trait]
impl PageOps for ReportsPage {
    fn slug(&self) -> &str {
        "reports"
    }

    fn label(&self) -> &str {
        "Reports"
    }

    fn can(&self, principal: &loco_rs::auth::jwt::UserClaims) -> bool {
        // Default is `true`. Panel access has already run before this check.
        principal.pid != "readonly-user"
    }

    async fn render(
        &self,
        app: &AppContext,
        view: &TeraView,
        panel: &PanelContext,
    ) -> AdminResult<Response> {
        let total = posts::Entity::find()
            .count(&app.db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;

        let mut data = panel.view_data();
        data["report"] = serde_json::json!({ "total": total });
        loco_admin::views::render_template(view, "admin/reports.html", data)
    }
}
```

Register it with `.page(ReportsPage)`. `render_template(view, template, data)` is the same helper the built-in handlers use; it maps a Tera failure to `AdminError::Internal` and returns an axum `Response`.

| `PanelContext` method | Purpose |
| --- | --- |
| `panel()` | The panel configuration (name, path, navigation, theme, limits) |
| `principal()` | The authenticated `UserClaims` |
| `principal_pid()` | The principal's `pid` as a string |
| `view_data()` | JSON value for Tera: panel, navigation, theme, principal id, logout URL and asset URLs |

`view_data()` exposes the principal id, not the raw claims. Read `panel.principal()` when a handler needs claims. It contains:

- `panel` — `name`, `path`, and `nav` entries with `label`, `href`, `icon`, `icon_svg` and `active`;
- `theme` — the tokens set with `PanelConfig::theme`;
- `principal_pid`;
- `logout_url` — present when the panel has an authenticator;
- `assets` — `htmx_url`, `alpine_url` and `rich_text_url`.

The active navigation flag follows the same rules as resources: the exact path, or a nested path below a non-dashboard item. Because the page template extends the panel layout, the sidebar marks the matching item with `aria-current="page"`.

### Page authorization and validation

- `PageOps::can(&UserClaims)` runs on every page request and defaults to `true`. It is synchronous and only receives the JWT claims; keep it cheap and do not use JWT role claims for access that can change. Use the panel's async `PanelAccess` for database-backed role checks.
- Page slugs follow the same rules as resource slugs: non-empty, unique across all resources and pages, and not one of `login`, `logout` or `assets`. Violations panic at startup when the panel is mounted.
- `render` is wrapped in the panel's request timeout (30 seconds by default). Return `AdminError` values for clean status codes instead of panicking.
- Browser error responses use the panel's HTML error page; HTMX requests keep the JSON error shape.

See [Theming](/guides/theming/) and [Login & panel access](/guides/authentication-and-access/) for the shared context and guards.

## Dashboard widgets

The panel root renders every widget registered with `.widget(..)`, in registration order. A panel with no widgets shows an empty dashboard state. Built-in widgets are typed by the SeaORM entity whose data they read.

```rust
use loco_admin::{
    ActivityFeed, CategoryChart, Panel, PanelConfig, RecentRecords, RecordsOverTime,
    StatisticCard, Table, TableColumn,
};

let panel = Panel::new(PanelConfig::new("Loco Admin"))
    .widget(StatisticCard::<posts::Entity>::new("Posts"))
    .widget(
        RecentRecords::<posts::Entity>::new("Recent posts", posts::Column::Id).columns(
            Table::new()
                .column(TableColumn::badge(posts::Column::Id, "ID"))
                .column(TableColumn::text(posts::Column::Title, "Title")),
        ),
    )
    .widget(
        CategoryChart::<posts::Entity>::new("Posts by status", posts::Column::Published)
            .value_label("true", "Published")
            .value_label("false", "Draft"),
    )
    .widget(
        RecordsOverTime::<posts::Entity>::new("Posts per month", posts::Column::CreatedAt)
            .months(12),
    )
    .widget(
        ActivityFeed::<audit_logs::Entity>::new("Recent activity", audit_logs::Column::CreatedAt)
            .headline(audit_logs::Column::Action)
            .meta(vec![
                audit_logs::Column::Resource,
                audit_logs::Column::Outcome,
            ]),
    );
```

### Built-in widgets

| Widget | Constructor | Behaviour and builders |
| --- | --- | --- |
| `StatisticCard<E>` | `new(title)` | Counts all records of `E`. Half width by default. `.width(WidgetWidth::Full)` overrides. |
| `RecentRecords<E>` | `new(title, order_by)` | Newest records ordered by `order_by`. `.columns(Table<E::Column>)`, `.limit(n)` (default 5, clamped to 1–50), `.width(..)`. Full width by default. |
| `CategoryChart<E>` | `new(title, column)` | Counts values of one column, sorted by count, with the tail folded into **Other**. `.limit(n)` (default 8, clamped to 1–20), `.value_label(raw, label)`, `.width(..)`. Half width by default. |
| `RecordsOverTime<E>` | `new(title, date_column)` | Monthly counts for the last N UTC months, including the current month. `.months(n)` (default 6, clamped to 1–24), `.width(..)`. Full width by default. |
| `ActivityFeed<E>` | `new(title, order_by)` | Newest records as a headline and metadata list. `.headline(column)`, `.meta(vec![..])`, `.limit(n)` (default 8, clamped to 1–50), `.width(..)`. Full width by default. |

`WidgetWidth` has two values, `WidgetWidth::Half` and `WidgetWidth::Full`. Widths apply on wide screens and collapse on narrow ones.

Details that affect correctness and cost:

- **Charts are capped.** `CategoryChart` reads at most 5,000 values of the declared column and `RecordsOverTime` reads the newest 5,000 records by the date column. When the cap is reached they render a note saying so. `CategoryChart` shows empty values as `(not set)` and adds **Other** for categories beyond `.limit(..)`.
- **`RecordsOverTime` needs a timestamp column.** It buckets in application memory using UTC; a non-timestamp column produces an inline widget error instead of a chart. `ActivityFeed` uses the ordering column for relative times and falls back to its display value if it is not a timestamp.
- **Recent and activity feeds are bounded by `.limit(..)`** and show an empty message when there are no records.
- **Widget queries are simple by design.** Built-in charts count in memory from one projected column. If you need filtering or a different aggregation, write a custom widget.

### Custom widgets

Implement `WidgetOps` for anything the built-ins do not cover:

```rust
use async_trait::async_trait;
use loco_admin::{AdminError, AdminResult, WidgetOps, WidgetWidth};
use loco_rs::prelude::*;
use sea_orm::{EntityTrait, QueryFilter};

/// Minimal HTML escaping for values interpolated into widget markup.
fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub struct AnnouncementWidget;

#[async_trait]
impl WidgetOps for AnnouncementWidget {
    fn title(&self) -> &str {
        "Announcement"
    }

    fn width(&self) -> WidgetWidth {
        WidgetWidth::Full
    }

    async fn render(&self, db: &DatabaseConnection) -> AdminResult<String> {
        let setting = settings::Entity::find()
            .filter(settings::Column::Key.eq("announcement"))
            .one(db)
            .await
            .map_err(|err| AdminError::internal(err.to_string()))?;

        Ok(match setting.and_then(|row| row.value) {
            Some(text) => {
                format!("<p class=\"announcement\">{}</p>", escape_html(text.trim()))
            }
            None => "<p class=\"muted\">No announcement set.</p>".to_string(),
        })
    }
}
```

The trait has four methods:

| Method | Default | Notes |
| --- | --- | --- |
| `title(&self) -> &str` | Required | Rendered as the card heading |
| `width(&self) -> WidgetWidth` | `Full` | Requested width |
| `timeout(&self) -> Duration` | 10 seconds | Per-widget time budget |
| `async fn render(&self, db)` | Required | Returns trusted HTML for the widget body |

:::caution
`render` returns HTML that the dashboard template marks as safe. Escape every database- or user-derived value with an HTML escaper before interpolating it. Returning unescaped input is a stored XSS vector.
:::

Widget rendering is isolated. The dashboard waits for each widget up to its own timeout; an error or timeout becomes an inline `role="alert"` message and the rest of the widgets still render. Failures are logged with `tracing`. Every widget still shares the dashboard's overall request timeout (30 seconds by default), so plan the combined budget if you register several slow widgets.

## Related guides

- [Panels & navigation](/guides/panels-and-navigation/) — registering pages, navigation and mount-time validation.
- [Theming](/guides/theming/) — theme tokens available to your templates.
- [Login & panel access](/guides/authentication-and-access/) — the policies that run before pages and widgets.
