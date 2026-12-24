---
title: Forms & fields
description: Declare resource forms with sections, field types, validation, hints and layout spans.
---

Forms are declared explicitly with `Form::new()` and `FormField` builders. Only declared fields are written, every value is validated on the server, and failed submissions keep the user's input with field-level error messages.

## Form structure

```rust
use loco_admin::{Form, FormField};
use crate::models::_entities::posts;

Form::<posts::Column>::new()
    .section("Content")
    .section_description("Shown on the public article page.")
    .field(FormField::text(posts::Column::Title, "Title").required().half())
    .field(FormField::text(posts::Column::Slug, "Slug").required().half())
    .field(FormField::textarea(posts::Column::Body, "Body").hint("Plain text body."))
    .section("Publishing")
    .field(FormField::checkbox(posts::Column::Published, "Published"))
    .field(
        FormField::datetime(posts::Column::PublishedAt, "Publish at")
            .hint("UTC, format YYYY-MM-DDTHH:MM."),
    )
```

- `Form::new().field(..)` places fields in an implicit untitled first section, so simple forms stay short.
- `.section(title)` starts a new titled section; following fields belong to it.
- `.section_description(text)` attaches supporting text to the current (last) section.
- Fields render in declaration order.
- `Form::validate` runs when the resource is built and panics at startup on invalid combinations.

## Field builder methods

All fields support:

| Method | Effect |
| --- | --- |
| `.required()` | Rejects an empty value server-side with a field error |
| `.hint(text)` | Help text under the control, associated via `aria-describedby` |
| `.half()` | Occupies half of the form grid on wide screens; always full width on narrow screens |

Field-specific builders:

| Method | Applies to | Notes |
| --- | --- | --- |
| `.accept(Vec<UploadType>)` | `file` | Required, non-empty allowlist |
| `.max_size(bytes)` | `file` | Default 5 MiB, clamped to the 10 MiB hard cap |
| `.fields(Vec<RepeaterField>)` | `repeater` | Required, non-empty, unique non-empty names |
| `.max_items(n)` | `repeater` | Clamped to `1..=100`, default `20` |
| `.toolbar(Vec<RichTextTool>)` | `rich_text` | Controls shown in the editor toolbar |
| `.preset(RichTextPreset)` | `rich_text` | Sanitizer allowlist; default `Default` |

## Field types

### Text and numeric inputs

| Constructor | Input | Typical column |
| --- | --- | --- |
| `FormField::text(col, label)` | Single-line text | String/Text |
| `FormField::email(col, label)` | Email input | String/Text |
| `FormField::password(col, label)` | Password input (masked visually) | String/Text |
| `FormField::number(col, label)` | Numeric input | Numeric |
| `FormField::textarea(col, label)` | Multi-line text | Text |
| `FormField::checkbox(col, label)` | Boolean checkbox | Boolean |
| `FormField::date(col, label)` | Date (`YYYY-MM-DD`) | Date |
| `FormField::datetime(col, label)` | Date and time (`YYYY-MM-DDTHH:MM`) | Timestamp / datetime |
| `FormField::time(col, label)` | Time of day (`HH:MM`) | Time |
| `FormField::color(col, label)` | Colour picker (`#RRGGBB`) | String/Text |
| `FormField::hidden(col, label)` | Hidden input carrying the current value | Any |
| `FormField::json(col, label)` | Monospace JSON editor | JSON |

:::caution
The `password` field only masks typing in the browser. The submitted value is validated and stored verbatim in the target column; hashing credentials is the host application's responsibility. Do not expose user credentials through a resource unless your host model hashes the value before persistence.
:::

`hidden` fields are not rendered visibly but are still validated server-side like any other field. They are not a security boundary.

`json` fields parse the submitted text and reject invalid JSON with a field error before it reaches the database.

### Select, radio and multi-select

These fields take explicit `(value, label)` choices:

```rust
FormField::select(
    posts::Column::Status,
    "Status",
    vec![("draft", "Draft"), ("review", "In review"), ("published", "Published")],
)
.required()
.hint("Lifecycle stage.")
```

```rust
FormField::radio(
    orders::Column::Priority,
    "Priority",
    vec![("normal", "Normal"), ("high", "High")],
)
```

```rust
FormField::multi_select(
    posts::Column::Labels,
    "Labels",
    vec![("featured", "Featured"), ("urgent", "Urgent"), ("archived", "Archived")],
)
.hint("Stored as a JSON array of strings.")
```

- `select(col, label, options)` — an empty submitted value means "no selection" unless the field is `.required()`. Submitted values are still validated against the column type.
- `radio(col, label, options)` — a radio group with the same values.
- `multi_select(col, label, options)` — checkbox list stored as a JSON array of strings. **Must target a JSON column** (`Json` / `JsonBinary`); every submitted value must be one of the declared options.

### Repeater

Repeater fields store a repeatable group of subfields as a JSON array of objects on a JSON column.

```rust
FormField::repeater(posts::Column::LineItems, "Line items")
    .fields(vec![
        RepeaterField::text("label", "Label").required(),
        RepeaterField::number("qty", "Quantity"),
        RepeaterField::select("unit", "Unit", vec![("kg", "kg"), ("pcs", "pcs")]),
    ])
    .max_items(5)
    .hint("Repeatable rows, stored as JSON.")
```

Subfield constructors: `RepeaterField::text`, `email`, `number`, `textarea`, `date`, `checkbox`, `select(name, label, options)`. Each also supports `.required()`.

Rules:

- The field must target a JSON column and declare at least one subfield.
- Subfield names must be non-empty and unique within the repeater.
- Supported subfield kinds are text, email, number, textarea, date, checkbox and select; select subfields require options.
- On submit, rows whose values are all empty are dropped; remaining rows are validated per cell (required, number, date, email, allowlisted select) and errors are reported per subfield.
- More than `max_items` items is rejected. Nothing is written when any row has an error.
- Stored values are strings inside a JSON array of objects.

The repeater UI uses Alpine.js rows with add/remove controls; the row management script is embedded in the panel layout.

### File

```rust
use loco_admin::{FormField, UploadType};

FormField::file(posts::Column::Attachment, "Attachment")
    .accept(vec![UploadType::Png, UploadType::Pdf])
    .max_size(2 * 1024 * 1024)
    .hint("PNG or PDF, up to 2 MiB.")
```

- `.accept(..)` is mandatory; nothing is accepted by default.
- The target column must be a string/text column because it stores the generated file name.
- See [File uploads](/guides/file-uploads/) for detection, storage, cleanup and serving details.

### Rich text

```rust
use loco_admin::RichTextPreset;
use loco_admin::resource::form::RichTextTool;

FormField::rich_text(posts::Column::Body, "Body")
    .preset(RichTextPreset::Article)
    .toolbar(vec![
        RichTextTool::Bold,
        RichTextTool::Italic,
        RichTextTool::Heading2,
        RichTextTool::BulletList,
        RichTextTool::Link,
    ])
```

- Must target a string/text column; stores sanitized HTML.
- Default preset is `RichTextPreset::Default`; the default toolbar is `default_rich_text_toolbar()`.
- The toolbar controls authoring only; the server sanitizer is always enforced. See [Rich text](/guides/rich-text/).

## Validation and error handling

- Validation runs on the server for every submission. The browser's HTML validation attributes are convenience, not the enforcement layer.
- On failure, the response is `422 Unprocessable Entity` with the form re-rendered, submitted values preserved, and messages attached to the relevant controls.
- A single field submitted multiple times where one value is expected is rejected.
- Files are validated and stored only when the submission is otherwise valid; failed submissions remove any stored files and require re-selecting a file on resubmission. Existing files on edit are kept unless replaced or explicitly cleared.
- Empty optional fields do not overwrite existing values for file fields; HTML-only fields like checkboxes submit their own convention as usual.

## Startup validation rules

`Form::validate` runs when `SeaOrmResource::form` is called and panics immediately on:

- a `multi_select` field on a non-JSON column;
- a `file` field without `.accept(..)` or on a non-string column;
- a `rich_text` field on a non-string column;
- a `repeater` field on a non-JSON column, without `.fields(..)`, with empty/duplicate subfield names, with unsupported subfield kinds, or with a select subfield that has no options.

Fail early at startup is deliberate: misconfigured declarations should not surface as runtime failures.
