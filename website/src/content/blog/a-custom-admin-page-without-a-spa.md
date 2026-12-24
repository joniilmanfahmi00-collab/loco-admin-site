---
title: "A custom admin page without a SPA"
description: "When CRUD is the wrong shape, use TemplatePage or PageOps to render a server-side Tera page inside the panel layout."
publishedAt: 2026-12-14
category: guides
author: Loco Admin Team
image: /blog/covers/a-custom-admin-page-without-a-spa.svg
imageAlt: "A stack of server-rendered Tera page blocks sliding into an admin layout frame, with no JavaScript bundle in sight."
---

Not every admin screen is a table. A report, an import summary or a settings overview may need a query and a page of its own. Loco Admin supports these as server-rendered pages mounted under the panel prefix.

## A template and a registration

`TemplatePage` is the short path. Give it a slug, a label and a template name registered on the host's Tera engine:

```rust
use loco_admin::{NavItem, Panel, PanelConfig, TemplatePage};

Panel::new(
    PanelConfig::new("Loco Admin")
        .add_nav(NavItem::new("Reports", "/admin/reports").icon("bar-chart")),
)
.page(TemplatePage::new("reports", "Reports", "admin/reports.html"))
```

The token after the template name is not a route to guess. The page lives at `/admin/reports`, and the template can extend `admin/layout.html` so it inherits navigation, theme and scripts:

```html
{% extends "admin/layout.html" %}
{% block title %}Reports - {{ panel.name }}{% endblock %}
{% block content %}
<h1>Content report</h1>
<p>Signed in as <span class="mono">{{ principal_pid }}</span>.</p>
{% endblock %}
```

## When the page needs data

Implement `PageOps` and perform the query in `render(&AppContext, &TeraView, &PanelContext)`. Add the resulting values to `panel.view_data()` and call `loco_admin::views::render_template`. Return `AdminError::Internal` for a database failure so the panel can render a safe error page.

`PageOps::can(&UserClaims)` runs before `render` and defaults to `true`. Panel access has already run. The check is synchronous and receives claims only, so use it for cheap claim checks and keep database-backed admission decisions in `PanelAccess`. Pages receive the panel's request timeout and rate limiter like every other route.

## What to remember

- Pages are GET-only and appear at `{panel.path}/{slug}`. There is no automatic link in the navigation; add a `NavItem` yourself.
- The slug shares a namespace with resources: it must be unique and cannot be `login`, `logout` or `assets`.
- `panel.view_data()` gives you the panel name and path, active navigation, theme tokens, principal id, logout URL and local asset URLs. Use `panel.principal()` if you need the claims in the handler.
- The panel timeout is 30 seconds by default. For a long-running report, return a bounded query rather than leaving the request open.

You do not need a client-side router for any of this. HTMX can enhance a page with fragments where it helps, but the page renders correctly as ordinary HTML first. The full `PageOps` example and `PanelContext` reference are in [Pages & widgets](/guides/pages-and-widgets/).
