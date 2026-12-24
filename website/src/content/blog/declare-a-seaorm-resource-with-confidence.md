---
title: "Declare a SeaORM resource with confidence"
description: "Columns, forms and search are explicit allowlists. A tour of SeaOrmResource, TableColumn and FormField from first declaration to first record."
publishedAt: 2026-12-18
category: guides
author: Loco Admin Team
image: /blog/covers/declare-a-seaorm-resource-with-confidence.svg
imageAlt: "A neat blueprint of an admin list and form, built from labelled blocks for columns, fields and search."
---

A Loco Admin resource is a small Rust declaration. It names the SeaORM entity it manages and then lists exactly what the panel may show, search and write. Nothing is inferred from the database schema.

## Start with the list and the form

```rust
use loco_admin::{Form, FormField, SeaOrmResource, Table, TableColumn};
use crate::models::_entities::posts;

pub fn posts_resource() -> SeaOrmResource<posts::Entity> {
    SeaOrmResource::new("posts", "Posts", posts::Column::Id)
        .table(
            Table::new()
                .column(TableColumn::link(posts::Column::Title, "Title").sortable())
                .column(TableColumn::boolean(posts::Column::Published, "Published"))
                .column(TableColumn::datetime(posts::Column::CreatedAt, "Created")),
        )
        .search(vec![posts::Column::Title])
        .form(
            Form::new()
                .field(FormField::text(posts::Column::Title, "Title").required())
                .field(FormField::textarea(posts::Column::Body, "Body")),
        )
        .per_page(25)
}
```

`SeaOrmResource::new` takes the URL slug, display label and primary-key column. The slug is the segment under the panel (`/admin/posts`) and the resource name in audit events. It must be unique across resources and pages and cannot be `login`, `logout` or `assets`.

## Three explicit lists

- **Columns** in `.table(..)` render in the order declared. Choose a presentation with a typed constructor: text, badge, boolean, number, datetime, link or rich text. Only columns marked `.sortable()` accept a sort parameter.
- **Search** is off unless `.search(vec![..])` names columns. A query matches those columns only, is case-insensitive, and treats `%` and `_` as literal characters.
- **Fields** in `.form(..)` are the only values a create or update can write. Use `.required()`, `.hint(..)` and `.half()` to shape validation and layout, or sections to group a longer form.

`per_page` defaults to 25 and is clamped to 1–100. Out-of-range page numbers are clamped to the valid range. If a requested sort column is not allowlisted, the list falls back to the primary key.

## What happens after submit

Validation runs on the server for every field. A failed submission returns `422` with the form re-rendered, submitted values preserved and errors next to the matching controls. A successful create or update redirects with `303` and a flash code. Deletes are confirmed in the interface and require `Action::Delete` on the server.

The resource policy is an additional gate beneath panel access. By default `AllowAuthenticated` allows every action for a principal who already passed panel access; install your own `Policy` to narrow actions. Resource routes, custom pages and relation endpoints all pass through the same panel-level `PanelAccess` check first.

## Add the resource to a panel

```rust
.resource(posts_resource())
```

The resource mounts at `{panel.path}/{slug}` and gets its navigation entry only if you add a `NavItem`. For copy-ready steps with a complete panel, continue with the [Quickstart](/getting-started/quickstart/). The [Resources guide](/guides/resources/) covers routes, policies, bulk delete, export and HTMX behaviour.
