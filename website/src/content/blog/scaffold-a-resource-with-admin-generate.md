---
title: "Scaffold a resource with admin:generate"
description: "The Loco task prints a reviewable SeaOrmResource or TemplatePage. Use Loco 1.4's key:value arguments and wire the result in yourself."
publishedAt: 2026-12-15
category: guides
author: Loco Admin Team
image: /blog/covers/scaffold-a-resource-with-admin-generate.svg
imageAlt: "A terminal window producing a structured Rust resource module, with labelled blocks for columns and fields."
---

The CLI generator is intentionally small. It does not introspect your schema and it does not edit your panel. It prints starter Rust code for a resource or page, and you decide where it lives and how it is wired.

## Register the Loco task

Add the task next to your application's other tasks:

```rust
fn register_tasks(tasks: &mut Tasks) {
    tasks.register(loco_admin::gen::AdminGenerateTask);
}
```

The task name is `admin:generate`. Loco 1.4 reads task parameters as `key:value` tokens through `Vars::cli_arg`, so options are written `kind:resource`, not as GNU flags.

```sh
cargo loco task admin:generate kind:resource slug:posts \
  label:Posts model:posts columns:title:text,published:boolean \
  search:title out:src/admin/posts.rs
```

The backslash line continuations are only for readability; the command is one line in your shell. Add `force:true` if you want to overwrite an existing output file.

## What gets generated

`kind:resource` is the default. The task produces a `SeaOrmResource` function with:

- a `Table` built from the `columns` list;
- a `search` allowlist, defaulting to the generated text columns;
- a `Form` containing a field for every editable column kind.

Column kinds are `text`, `number`, `boolean`, `date`, `datetime`, `badge`, `link` and `rich_text`. Labels come from the column name: `created_at` becomes `Created At`. Badge and link columns are read-only, so they do not appear in the generated form.

The generator leaves `.sortable()`, validation, hints, sections, policies and relations for you to add. The output also assumes `crate::models::_entities::{model}` and the usual SeaORM `Column` variants, so read it before compiling.

## Mount it yourself

Add the module to your admin module and register the generated function:

```rust
.resource(posts_resource())
```

Nothing is mounted automatically, and no navigation entry is added. That keeps the output predictable: the task writes one source file (or stdout when `out:` is omitted) and nothing else.

## Generating a page

`kind:page` produces a `register(panel: Panel) -> Panel` helper around `TemplatePage`:

```sh
cargo loco task admin:generate kind:page slug:reports label:Reports out:src/admin/reports.rs
```

The helper points at `admin/reports.html`. Create that template under `assets/views/admin/`, extending `admin/layout.html`, then add a matching `NavItem`. The task does not create the template. See [Pages & widgets](/guides/pages-and-widgets/) for the template blocks and `PanelContext` data.

The rendering functions are also public Rust functions: `render_resource`, `render_page` and `write_output`. Use them if you want a generator inside your own tooling. The [CLI generator guide](/guides/cli-generator/) has the complete option table.
