---
title: Resources
description: Declare SeaORM CRUD resources with explicit columns, search, pagination, policies, export and bulk delete.
---

A resource describes how one SeaORM entity is listed, searched, created, edited and deleted. The built-in `SeaOrmResource<E>` takes an explicit declaration: nothing is inferred from the database schema, and only declared columns and fields are ever read or written.

## Basic declaration

```rust
use loco_admin::{Form, FormField, SeaOrmResource, Table, TableColumn};
use crate::models::_entities::posts;

pub fn posts_resource() -> SeaOrmResource<posts::Entity> {
    SeaOrmResource::new("posts", "Posts", posts::Column::Id)
        .table(
            Table::new()
                .column(TableColumn::text(posts::Column::Id, "ID"))
                .column(TableColumn::link(posts::Column::Title, "Title").sortable())
                .column(TableColumn::boolean(posts::Column::Published, "Published"))
                .column(TableColumn::datetime(posts::Column::CreatedAt, "Created")),
        )
        .search(vec![posts::Column::Title])
        .per_page(25)
        .form(
            Form::new()
                .field(FormField::text(posts::Column::Title, "Title").required())
                .field(FormField::textarea(posts::Column::Body, "Body")),
        )
}
```

`SeaOrmResource::new(slug, label, primary_key)`:

- **`slug`** — URL segment under the panel (`/admin/{slug}`), and the resource name in audit events. Must be unique across resources and pages, and cannot be `login`, `logout` or `assets`.
- **`label`** — display label used in headings, buttons and tables.
- **`primary_key`** — the entity column used in URLs, lookups, ordering fallback and export keyset pagination (for example a `pid` column instead of a numeric `id`).

## Builder methods

| Method | Default | Description |
| --- | --- | --- |
| `.table(Table<E::Column>)` | Empty | Columns shown in list and detail views |
| `.form(Form<E::Column>)` | Empty | Fields shown on create/edit forms; validated at startup |
| `.search(Vec<E::Column>)` | Empty (search off) | Columns matched by the list search query |
| `.per_page(u64)` | `25` | Page size, clamped to `1..=100` |
| `.policy(impl Policy)` | `AllowAuthenticated` | Authorization policy for `Action` |
| `.belongs_to(BelongsTo)` | — | Belongs-to relation manager |
| `.has_many(HasMany)` | — | Has-many relation manager |
| `.has_one(HasOne)` | — | Has-one relation manager |
| `.belongs_to_many(BelongsToMany)` | — | Many-to-many relation manager |

## Table columns

Every `TableColumn` combines an entity column, a human label and a presentation kind. Columns render in declaration order.

| Constructor | Presentation |
| --- | --- |
| `TableColumn::text(col, label)` | Plain text |
| `TableColumn::badge(col, label)` | Inline badge |
| `TableColumn::boolean(col, label)` | Check / cross |
| `TableColumn::number(col, label)` | Right-aligned number |
| `TableColumn::datetime(col, label)` | Formatted `YYYY-MM-DD HH:MM` (UTC) |
| `TableColumn::link(col, label)` | Links the cell to the record's detail page |
| `TableColumn::rich_text(col, label)` | Plain text in lists; sanitized HTML on the detail page |

Add `.sortable()` to allow sorting the list by that column:

```rust
TableColumn::text(posts::Column::Title, "Title").sortable()
```

### Sorting

- Only columns declared with `.sortable()` are accepted by the list sort parameter.
- If the requested sort column is missing or not allowlisted, the list falls back to the resource's primary key.
- Sort direction `desc` sorts descending; any other value sorts ascending.

## Search

Search is enabled only when `.search(vec![...])` contains at least one column. The list query matches a case-insensitive substring against the declared columns only. Wildcard characters (`%` and `_`) in the query are escaped so they match literally.

Search stays off when no columns are declared, so no undeclared column is ever scanned.

## Pagination

Lists are paginated on the server. `per_page` is clamped to `1..=100` (default `25`). Out-of-range page numbers are clamped to the valid range; item and page counts are computed without duplicate count queries.

## Create, read, update and delete

- **Create and update** run every submitted field through server-side validation before touching the database.
- **Invalid submissions** re-render the form with `422 Unprocessable Entity`, keep submitted values, and place field errors next to their controls.
- **Successful mutations** redirect with `303 See Other` to the list with a flash code: `?flash=created`, `?flash=updated`, `?flash=deleted` or `?flash=bulk_deleted`.
- **Delete** removes the record and cleans up its uploaded files after the database write succeeds.
- **Detail view** renders the record's declared table columns read-only. Rich text cells are re-sanitized with the `Default` preset before being displayed as HTML.

## Bulk delete

The list page supports deleting selected records via `POST {panel}/{slug}/bulk-delete` with repeated `ids` values.

- Requires `Action::Delete`.
- At most **50 records** per request; empty selection or a larger batch is rejected with `422`.
- Runs inside one database transaction: if any record fails to delete (including an invalid id), the whole batch rolls back.
- Audit events are written per id only after the commit; uploaded files are removed after the commit too.

## CSV export

`GET {panel}/{slug}/export` requires `Action::List` and returns `text/csv; charset=utf-8` as an attachment named `{slug}.csv`.

- Exports the resource's declared table columns (labels as headers) for up to **10,000 rows**.
- Uses keyset pagination on the primary key in batches of 500, so cost does not grow with offsets.
- Reads rows in ascending primary-key order; it does not apply the list's current search or sort.
- Cells are quoted when needed, quotes are doubled, and values that could be interpreted as spreadsheet formulas (starting with `=`, `+`, `-`, `@`, tab or carriage return and not being a plain finite number) are prefixed with `'`.

## Policies

The default policy is `AllowAuthenticated`, which allows every action for any authenticated principal. Install a custom policy to narrow access:

```rust
use loco_admin::{Action, AllowAuthenticated, Policy};
use loco_rs::auth::jwt::UserClaims;

pub struct EditorPolicy;

impl Policy for EditorPolicy {
    fn can(&self, principal: &UserClaims, action: Action) -> bool {
        match action {
            Action::List | Action::View => true,
            Action::Create | Action::Update | Action::Delete => {
                // Your own role/claims check.
                principal.pid != "readonly-user"
            }
        }
    }
}
```

```rust
SeaOrmResource::new("posts", "Posts", posts::Column::Id)
    .policy(EditorPolicy)
```

Resource handlers check the policy on the server before running: list/search/export (`List`), detail/edit form/download (`View`), new/create (`Create`), update/relation mutations (`Update`), delete/bulk delete (`Delete`). Read-only relation fragments use the relation's own selection hook; see [Relations](/guides/relations/#authorization) for exactly which hooks each relation type exposes.

## Routes

With a panel at `/admin` and slug `posts`:

| Method | Path | Handler |
| --- | --- | --- |
| `GET` | `/admin/posts` | List, search, sort, pagination (full page or table fragment for HTMX) |
| `POST` | `/admin/posts` | Create |
| `GET` | `/admin/posts/new` | Create form |
| `GET` | `/admin/posts/export` | CSV export |
| `POST` | `/admin/posts/bulk-delete` | Bulk delete |
| `GET` | `/admin/posts/{id}` | Record detail |
| `POST` | `/admin/posts/{id}` | Update |
| `GET` | `/admin/posts/{id}/edit` | Edit form |
| `POST` | `/admin/posts/{id}/delete` | Delete |
| `GET` | `/admin/posts/{id}/uploads/{file}` | Download an uploaded file (`View` required) |

Relation endpoints also live under this prefix; see [Relations](/guides/relations/).

## HTMX behaviour

List search, sorting, pagination and related tables request the same routes with the `HX-Request` header and receive table/related fragments (the server checks the header only as a rendering hint — never for authorization). Full-page requests render the complete layout. Loading states use skeleton overlays and spinners with reduced-motion fallbacks.

## Next steps

- [Forms & fields](/guides/forms-and-fields/) — every field type and validation rule.
- [Relations](/guides/relations/) — belongs-to, has-many, has-one and many-to-many.
- [File uploads](/guides/file-uploads/) — attach files to resource records.
- [Auditing](/guides/auditing/) — record every successful mutation.
