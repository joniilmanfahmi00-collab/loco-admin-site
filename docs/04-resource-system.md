# 04. Resource System

## 4.1 Purpose

A Resource describes how an application domain model is administered. It is the primary abstraction for conventional record management.

Resources should reduce repetitive code while preserving explicit control over fields, queries, authorization, and domain behavior.

## 4.2 Proposed definition

Illustrative API only:

```rust
pub struct UserResource;

impl ResourceDefinition for UserResource {
    type Model = users::Model;

    fn config() -> ResourceConfig {
        ResourceConfig::new("Users")
            .slug("users")
            .navigation_group("Management")
            .navigation_icon("users")
    }

    fn table() -> Table {
        Table::new()
            .column(Column::text("name"))
            .column(Column::text("email"))
            .column(Column::badge("status"))
    }

    fn form() -> Form {
        Form::new()
            .field(Field::text("name").required())
            .field(Field::email("email").required())
    }
}
```

This is conceptual. A production API must resolve Rust's static typing, SeaORM ActiveModel behavior, async query customization, and error conversion.

## 4.3 Explicit exposure

Never automatically expose all model fields. A Resource must explicitly declare:
- List columns.
- View fields.
- Create fields.
- Edit fields.
- Searchable fields.
- Sortable fields.
- Filterable fields.
- Relationship managers.
- Actions.

Sensitive fields such as password hashes, tokens, internal flags, and private metadata must not be exposed by default.

## 4.4 CRUD behavior

Default operations:
- Index/list.
- View/show.
- Create.
- Edit/update.
- Delete, if explicitly enabled.

Bulk delete and destructive bulk actions must be opt-in and separately authorized.

## 4.5 Query customization

A Resource may customize:
- Base query.
- Tenant/owner scope.
- Soft-delete scope.
- Search behavior.
- Filters.
- Sort allowlist.
- Eager-loaded relations.
- Pagination limits.

Never concatenate untrusted input into SQL or dynamic column names. Map user-selected sort/filter keys to an explicit allowlist.

## 4.6 Domain logic

The Resource layer should orchestrate UI-level behavior, not duplicate domain rules. For important workflows, call application services or domain methods. Do not bypass invariants merely because an operation originates in an admin panel.

## 4.7 Relation managers

Relation managers may support common relationships, but relationship operations must be explicitly configured and authorized. Initial support can prioritize common SeaORM relation patterns and expand based on real use cases.

## 4.8 Acceptance criteria

- A Resource can be registered in a Panel.
- List pages use bounded pagination.
- Fields are explicitly exposed.
- Create/update inputs are validated server-side.
- Query customization supports safe scoping and allowlisted sorting/filtering.
- Record-level authorization is checked for view, edit, and delete.
- Database errors are mapped to safe responses.
- Domain services can be invoked without coupling business logic to templates.
