---
title: CLI generator
description: Scaffold Loco Admin resource and page modules from a Loco task, then wire the output into your panel.
---

The generator is a Loco task, not a replacement for Loco's own `cargo loco generate` commands. It prints starter Rust code for a `SeaOrmResource` or a `TemplatePage` registration. You review the output, save it in your application and mount it yourself; nothing is introspected, executed or registered automatically.

## Register the task

Add the task next to your application's other tasks in `App::register_tasks`:

```rust
fn register_tasks(tasks: &mut Tasks) {
    tasks.register(loco_admin::gen::AdminGenerateTask);
}
```

The task name is `admin:generate`.

## Run the task

Loco 1.4 reads task parameters as `key:value` tokens through `Vars::cli_arg`. Pass each option as one token, for example `kind:resource` and `slug:posts` — not GNU-style `--kind resource` flags:

```sh
cargo loco task admin:generate kind:resource slug:posts label:Posts model:posts pk:id columns:title:text,body:rich_text,published:boolean,created_at:datetime search:title panel:/admin
```

Add `out:` to write a file instead of printing to stdout:

```sh
cargo loco task admin:generate kind:resource slug:posts label:Posts model:posts pk:id columns:title:text,body:rich_text,published:boolean,created_at:datetime search:title out:src/admin/posts.rs
```

The output assumes a `crate::models::_entities::{model}` module and SeaORM-style `Column` variants derived from the column names. Review the generated Rust and adjust imports and choices before using it.

## Resource options

| Token | Required | Default | Meaning |
| --- | --- | --- | --- |
| `kind` | No | `resource` | `resource` or `page` |
| `slug` | Yes | — | URL slug and generated function prefix |
| `label` | No | Humanized slug | Display label (`Posts`) |
| `model` | No | `slug` | Entity module name (`posts`) |
| `pk` | No | `id` | Primary-key column, snake_case |
| `columns` | No | Empty | Comma-separated `name:kind` declarations |
| `search` | No | All `text` columns | Comma-separated column names |
| `panel` | No | `/admin` | Only used in the mounting hint comment |
| `out` | No | stdout | Output file path; parent directories are created |
| `force` | No | Off | Allow replacing an existing `out` file |

`columns` kinds map to a table column and, where editable, a form field:

| Kind | `TableColumn` | Form field |
| --- | --- | --- |
| `text` | `text` | `text` |
| `number` | `number` | `number` |
| `boolean` | `boolean` | `checkbox` |
| `date` | `datetime` | `date` |
| `datetime` | `datetime` | `datetime` |
| `badge` | `badge` | — (read-only) |
| `link` | `link` | — (read-only) |
| `rich_text` | `rich_text` | `rich_text` |

Labels are derived from the names: `created_at` becomes `Created At`. The generator does not add `.sortable()`, validation, hints, sections, policies or relations. The generated function looks like this, ready to be extended by hand:

```rust
pub fn posts_resource() -> SeaOrmResource<posts::Entity> {
    SeaOrmResource::new("posts", "Posts", posts::Column::Id)
        .table(
            Table::new()
                .column(TableColumn::text(posts::Column::Title, "Title"))
                .column(TableColumn::rich_text(posts::Column::Body, "Body"))
                .column(TableColumn::boolean(posts::Column::Published, "Published"))
                .column(TableColumn::datetime(posts::Column::CreatedAt, "Created At")),
        )
        .search(vec![posts::Column::Title])
        .form(
            Form::new()
                .field(FormField::text(posts::Column::Title, "Title"))
                .field(FormField::rich_text(posts::Column::Body, "Body"))
                .field(FormField::checkbox(posts::Column::Published, "Published"))
                .field(FormField::datetime(posts::Column::CreatedAt, "Created At")),
        )
}
```

Then add the module and register the resource:

```rust
.resource(posts::posts_resource())
```

If `.search(..)` is omitted from the arguments, only generated `text` columns are searched; `rich_text` is not included automatically. An explicit `search:` overrides that list.

## Page options

Use `kind:page` to render a registration function and a pointer to its template:

```sh
cargo loco task admin:generate kind:page slug:reports label:Reports out:src/admin/reports.rs
```

```rust
use loco_admin::{Panel, TemplatePage};

pub fn register(panel: Panel) -> Panel {
    panel.page(TemplatePage::new("reports", "Reports", "admin/reports.html"))
}
```

The generated function returns the panel with the page registered, so apply it before mounting:

```rust
let panel = reports::register(admin_panel());
loco_admin::panel::mount(app_routes, panel)
```

The task does **not** create the template. Add `assets/views/admin/reports.html` extending `admin/layout.html`; see [Pages & widgets](/guides/pages-and-widgets/) for the template blocks and view data. Add a matching `NavItem` yourself; generated pages are not added to navigation.

## Safe output handling

- Without `out`, the generated source is printed to stdout so it can be reviewed or redirected. With `out`, missing parent directories are created.
- `out` refuses to overwrite an existing file unless a `force` argument is present (for example `force:true`).
- The task only writes the generated source file. It never edits `Cargo.toml`, migrations, panel composition or templates.

The rendering functions behind the task are public if you want to call the generator from your own tooling: `loco_admin::render_resource`, `loco_admin::render_page` and `loco_admin::write_output`, with the `ResourceSpec`, `GenColumn` and `GenKind` types.

## Related guides

- [Resources](/guides/resources/) — what to add to the generated resource.
- [Forms & fields](/guides/forms-and-fields/) — validation and field builders.
- [Pages & widgets](/guides/pages-and-widgets/) — the template a generated page expects.
