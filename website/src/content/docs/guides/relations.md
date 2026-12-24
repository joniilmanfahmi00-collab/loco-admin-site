---
title: Relations
description: Add belongs-to, has-many, has-one and many-to-many relation managers to a SeaORM resource.
---

Relation managers connect a record to other records from the same panel. They are declared on `SeaOrmResource` next to the table and form. Every relation is explicit: you name the foreign keys, the related primary key, the label column and the columns shown in its section. Loco Admin does not infer relations from field names or inspect the database.

| Relation | Builder | Where it appears |
| --- | --- | --- |
| Belongs-to | `BelongsTo<Owner, Related>::new(..)` | Searchable picker on the owner's create/edit form |
| Has-many | `HasMany<Parent, Child>::new(..)` | Paginated related table on the parent's edit page |
| Has-one | `HasOne<Parent, Child>::new(..)` | Card and create/edit form for one related record |
| Many-to-many | `BelongsToMany<Parent, Related, Pivot>::new(..)` | Paginated related table with attach and detach |

All four are registered through builder methods on the owning resource:

```rust
use loco_admin::{BelongsTo, HasMany, HasOne, BelongsToMany};
```

```rust
SeaOrmResource::new("orders", "Orders", orders::Column::Id)
    // .table(..), .form(..), .search(..)
    .belongs_to(BelongsTo::<orders::Entity, customers::Entity>::new(/* .. */))
```

## Belongs-to

A belongs-to manager adds a searchable picker for the foreign key on the owning entity. The spike's `orders.customer` relation looks like this:

```rust
use loco_admin::{BelongsTo, Form, FormField, SeaOrmResource, Table, TableColumn};

fn orders_resource() -> SeaOrmResource<orders::Entity> {
    SeaOrmResource::new("orders", "Orders", orders::Column::Id)
        .form(
            Form::new()
                .field(FormField::number(orders::Column::Total, "Total"))
                .field(FormField::select(
                    orders::Column::Status,
                    "Status",
                    vec![("new", "New"), ("paid", "Paid"), ("shipped", "Shipped")],
                )),
        )
        .belongs_to(
            BelongsTo::<orders::Entity, customers::Entity>::new(
                "customer",                    // name: URL segment and template key
                "Customer",                    // label: shown in the form
                orders::Column::Customers,     // foreign key on the owning entity
                customers::Column::Id,         // primary key of the related entity
                customers::Column::Name,       // column shown as the option label
            )
            .search(vec![customers::Column::Name, customers::Column::Email]),
        )
}
```

The five constructor arguments are, in order: relation name, label, owning foreign-key column, related primary-key column and related label column. The picker searches at most **10 options** per request; `.search(..)` replaces the default search column (the label column).

| Builder | Effect |
| --- | --- |
| `.search(Vec<Column>)` | Columns matched by the picker's search text |
| `.nullable()` | Allow clearing the selection when the foreign key is nullable |
| `.policy(impl Policy)` | Policy consulted with `Action::View` for selecting and previewing records |

Selections are written through the normal form submission as an allowlisted foreign-key value. A required relation cannot be cleared. On an edit form, the current selection is previewed from the related record.

## Has-many

A has-many manager renders a searchable, paginated table of records whose foreign key points at the current record. It appears on the edit page of the parent resource, below the form.

```rust
use loco_admin::{HasMany, SeaOrmResource, Table, TableColumn};

fn customers_resource() -> SeaOrmResource<customers::Entity> {
    SeaOrmResource::new("customers", "Customers", customers::Column::Id)
        // .table(..), .form(..) and .search(..) for customers
        .has_many(
            HasMany::<customers::Entity, orders::Entity>::new(
                "orders",                    // name: URL segment and template key
                "Orders",                    // label: section heading
                orders::Column::Customers,   // foreign key on the child entity
                orders::Column::Id,          // primary key of the child entity
                orders::Column::Status,      // label column used in the attach picker
            )
            .columns(
                Table::new()
                    .column(TableColumn::text(orders::Column::Id, "ID"))
                    .column(TableColumn::text(orders::Column::Total, "Total"))
                    .column(TableColumn::badge(orders::Column::Status, "Status")),
            )
            .search(vec![orders::Column::Status])
            .record_path("/admin/orders")
            .allow_attach(),
        )
}
```

| Builder | Effect |
| --- | --- |
| `.columns(Table<Child::Column>)` | Columns shown in the related table |
| `.search(Vec<Child::Column>)` | Columns matched by the related-table search |
| `.record_path("/admin/orders")` | Adds **Open** links to `{record_path}/{id}` |
| `.allow_attach()` | Offers search-and-attach controls for existing records |

Attaching sets the child's foreign key to the current parent; it does not create a child record. Only declared columns are shown and searchable. Without `.allow_attach()`, the list stays read-only.

`record_path` only builds links — it does not register the related resource. Make sure that resource is mounted on the panel if the links should resolve.

## Has-one

A has-one manager renders one related record as a card, with an inline **Create** or **Edit** form. The card and the form use separate declarations: `.columns(..)` for display and `.form(..)` for editing.

```rust
use loco_admin::{Form, FormField, HasOne, SeaOrmResource, Table, TableColumn};

fn users_resource() -> SeaOrmResource<users::Entity> {
    SeaOrmResource::new("users", "Users", users::Column::Id)
        // .table(..), .form(..) and .search(..) for users
        .has_one(
            HasOne::<users::Entity, user_profiles::Entity>::new(
                "profile",                       // name: URL segment and template key
                "Profile",                       // label: section heading
                user_profiles::Column::Users,    // foreign key on the related entity
                user_profiles::Column::Id,       // primary key of the related entity
            )
            .columns(
                Table::new()
                    .column(TableColumn::text(user_profiles::Column::Bio, "Bio"))
                    .column(TableColumn::text(user_profiles::Column::Phone, "Phone")),
            )
            .form(
                Form::new()
                    .field(FormField::textarea(user_profiles::Column::Bio, "Bio").required())
                    .field(FormField::text(user_profiles::Column::Phone, "Phone")),
            ),
        )
}
```

| Builder | Effect |
| --- | --- |
| `.columns(Table<Child::Column>)` | Fields shown on the related-record card |
| `.form(Form<Child::Column>)` | Fields in the create/edit form; validated at startup |
| `.record_path("/admin/profiles")` | Adds an **Open** link to `{record_path}/{id}` |
| `.policy(impl Policy)` | Policy consulted with `Action::View` for the card and form |

Saving creates the related record when none exists and updates it when one does. The parent foreign key is always set on create and the update is scoped to the current parent, so a record cannot be edited through the wrong parent. A failed validation returns the form with field errors. There is no delete action for a has-one record; enforce one-related-record-per-parent with a unique index in the database.

## Many-to-many

A many-to-many manager reads related records through an explicit pivot entity. Provide the pivot columns for both sides and the related entity's primary key and label column:

```rust
use loco_admin::{BelongsToMany, SeaOrmResource, Table, TableColumn};

fn posts_resource() -> SeaOrmResource<posts::Entity> {
    SeaOrmResource::new("posts", "Posts", posts::Column::Id)
        // .table(..), .form(..) and .search(..) for posts
        .belongs_to_many(
            BelongsToMany::<posts::Entity, tags::Entity, post_tags::Entity>::new(
                "tags",                       // name: URL segment and template key
                "Tags",                       // label: section heading
                post_tags::Column::PostId,    // pivot column referencing the parent
                post_tags::Column::TagId,     // pivot column referencing the related record
                tags::Column::Id,             // primary key of the related entity
                tags::Column::Name,           // label column in the attach picker
            )
            .columns(
                Table::new()
                    .column(TableColumn::badge(tags::Column::Id, "ID"))
                    .column(TableColumn::text(tags::Column::Name, "Name")),
            )
            .search(vec![tags::Column::Name])
            .record_path("/admin/tags")
            .allow_attach(),
        )
}
```

| Builder | Effect |
| --- | --- |
| `.columns(Table<Related::Column>)` | Columns shown in the related table |
| `.search(Vec<Related::Column>)` | Columns matched by the related-table search |
| `.record_path("/admin/tags")` | Adds **Open** links to `{record_path}/{id}` |
| `.allow_attach()` | Offers attach and detach controls |
| `.policy(impl Policy)` | Policy consulted with `Action::View` for relationship reads |

Attaching inserts a pivot row linking the current record to an existing related record; an existing link is not inserted twice. Detaching removes only that pivot row. Neither action deletes the related record. Add a unique constraint on the pivot pair: the admin's idempotent attach is not a substitute for that database guarantee. Extra columns on the pivot table are not editable.

## Authorization

Panel access runs before any relation endpoint. Relation selections have an additional policy hook, `can_select(&UserClaims)`, which defaults to allowing any authenticated principal.

- **Belongs-to, has-one and many-to-many** expose `.policy(impl Policy)`. The policy is called with `Action::View` when the picker searches or previews records, when a has-one card or form is loaded, and when a related list is requested.
- **Has-many** has no builder-level `.policy(..)` method in 0.2; its `can_select` default allows any authenticated principal. Its read endpoints (related list and attach search) therefore check panel access but do not consult the owning resource's `List` or `View` policy. Attach still requires `Action::Update`.
- **Mutations** check the owning resource's `Action::Update`: this covers has-many and many-to-many attach, many-to-many detach, and has-one save.

Read [Login & panel access](/guides/authentication-and-access/) for panel, page and resource policies.

## Routes used by relation managers

Relation routes are HTMX fragment endpoints under the resource's URL. They are an implementation detail of the built-in templates, but useful when debugging or writing tests. With a panel at `/admin` and a `posts` resource:

| Method | Path | Purpose |
| --- | --- | --- |
| `GET` | `/admin/posts/relation/{name}/search?q=` | Search belongs-to options (at most 10) |
| `GET` | `/admin/posts/relation/{name}/select/{id}` | Selected-record preview fragment |
| `GET` | `/admin/posts/relation/{name}/clear` | Clear a nullable belongs-to selection |
| `GET` | `/admin/posts/{id}/relation/{name}/list?page=&q=` | Paginated related list |
| `GET` | `/admin/posts/{id}/relation/{name}/attach-search?q=` | Attach candidates |
| `POST` | `/admin/posts/{id}/relation/{name}/attach/{related_id}` | Attach (has-many or many-to-many) |
| `POST` | `/admin/posts/{id}/relation/{name}/detach/{related_id}` | Detach (many-to-many) |
| `GET` | `/admin/posts/{id}/relation/{name}/card` | Has-one card |
| `GET` | `/admin/posts/{id}/relation/{name}/form` | Has-one form |
| `POST` | `/admin/posts/{id}/relation/{name}/save` | Create or update the has-one record |

Attach, detach and has-one saves do not redirect: they answer with the refreshed fragment, which the built-in HTMX markup swaps in place. All requests pass through the panel's authentication, access check, timeout and rate limiter like any other panel route.

## Things to keep in mind

- Relation lists reuse the bounded list conventions: 25 rows per page by default, capped at 100.
- `record_path` never registers routes or infers them; configure links explicitly.
- Has-many cannot create a related record from the parent page, and has-one has no delete action.
- Extra columns on a pivot entity are not editable in 0.2.
- Audit events for attach, detach and has-one saves are `update` events for the owning resource and record. See [Auditing](/guides/auditing/).

## Next steps

- [Resources](/guides/resources/) — columns, search, policies and exports.
- [Forms & fields](/guides/forms-and-fields/) — the fields used on related-record forms.
- [Auditing](/guides/auditing/) — record relation mutations.
