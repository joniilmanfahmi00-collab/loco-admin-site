---
title: Rich text
description: Declare rich text fields, choose an HTML allowlist and toolbar, and render sanitized content safely.
---

Rich text fields give editors a formatting toolbar in the browser without trusting anything they submit. The editor produces HTML; the server sanitizes that HTML against an explicit allowlist before it can be stored. The content contract is enforced by the server, not by the toolbar.

## Declare a rich text field

```rust
use loco_admin::{FormField, RichTextPreset};
use loco_admin::resource::form::RichTextTool;

FormField::rich_text(posts::Column::Body, "Body")
    .required()
    .preset(RichTextPreset::Article)
    .toolbar(vec![
        RichTextTool::Bold,
        RichTextTool::Italic,
        RichTextTool::Heading2,
        RichTextTool::BulletList,
        RichTextTool::Link,
    ])
```

- The column must be a string/text column; the value is stored as sanitized HTML in that column. `Form::validate` panics at startup if the column type cannot hold it.
- `.preset(..)` selects the sanitizer allowlist. Default: `RichTextPreset::Default`.
- `.toolbar(..)` selects the visible authoring controls. Default: the 13 control set from `default_rich_text_toolbar()` (see below).
- Rich text fields accept the same `.required()`, `.hint(..)` and `.half()` builders as other fields.

## What is stored

The submitted HTML is sanitized on the persistence boundary for both resource forms and has-one forms. A submission that fails sanitization becomes a field error and nothing is written. One value may be at most **200 KiB**; larger input is rejected before parsing.

The stored value is plain HTML that has passed the active preset:

- only allowlisted elements survive;
- attributes are limited to `href` and `title` on links;
- link schemes are limited to `http`, `https` and `mailto`; links receive `rel="noopener noreferrer"`;
- comments, event-handler attributes, `style` attributes, scripts and styles are not allowed.

The editor never makes untrusted HTML safe on its own: request handlers and tests must assume any HTML submitted outside the editor is hostile. Calling `sanitize(html, preset)` directly is the supported way to apply the same policy in host code.

## Presets and allowed markup

| Preset | Elements |
| --- | --- |
| `RichTextPreset::Plain` | `p`, `br`, `strong`, `b`, `em`, `i`, `u`, `s`, `del`, `a` |
| `RichTextPreset::Default` | Everything in `Plain`, plus `h1`, `h2`, `h3`, `ul`, `ol`, `li`, `blockquote`, `hr` |
| `RichTextPreset::Article` | Everything in `Default`, plus `pre` and `code` |

Attributes on `a`: `href` and `title`. Unknown elements and disallowed URL schemes are dropped by the sanitizer. Images, media embeds and tables are not part of any preset in 0.2; use a file field for uploads and a custom page for anything richer.

:::note
The built-in record detail view re-sanitizes stored rich text with `RichTextPreset::Default`, whatever preset the field uses for writing. Fields that rely on `Article` code blocks lose `pre`/`code` in that read-only view. Re-sanitizing on read protects against content stored before a policy changed.
:::

The list table shows a plain-text version of a `TableColumn::rich_text` cell. Only the record detail view renders the sanitized HTML.

## Toolbar controls

`RichTextTool` is exported from `loco_admin::resource::form`. Every enum variant is available:

`Bold`, `Italic`, `Underline`, `Strike`, `Heading1`, `Heading2`, `Heading3`, `BulletList`, `OrderedList`, `Blockquote`, `HorizontalRule`, `Link`, `Undo`, `Redo`.

The default toolbar is:

`Bold`, `Italic`, `Underline`, `Strike`, `Heading1`, `Heading2`, `Heading3`, `BulletList`, `OrderedList`, `Blockquote`, `Link`, `Undo`, `Redo`.

`HorizontalRule` is available but opt-in. `.toolbar(..)` replaces the default list entirely. To add one control to the default set, start from `default_rich_text_toolbar()`:

```rust
use loco_admin::resource::form::{default_rich_text_toolbar, RichTextTool};

let mut toolbar = default_rich_text_toolbar();
toolbar.push(RichTextTool::HorizontalRule);

let field = FormField::rich_text(posts::Column::Body, "Body").toolbar(toolbar);
```

The toolbar is an authoring convenience, not a permission or safety boundary. Enabling a heading button while using `RichTextPreset::Plain` still stores no heading: the preset's allowlist is applied after submission.

## Editor behaviour

- The editor is a bundled Tiptap/ProseMirror build served by the panel at `{panel.path}/assets/rich-text.min.js`. Hosts do not need a Node.js toolchain at runtime or a CDN.
- The bundle loads only on form pages that declare a rich text field (including a has-one related form), not on lists or pages without one.
- Without JavaScript, the field is a normal labelled `<textarea>` with the same name and value; the form remains editable and submittable. Once the editor initialises, the textarea is hidden and stays in sync so the submitted field name does not change.
- The editor initialises after normal page loads and after HTMX swaps, and is cleaned up before an element is swapped out. A field does not accumulate duplicate editors after list or form updates.

## Rendering in your own templates

Sanitization is a server concern, so treat stored HTML as untrusted again whenever a new rendering path is added. In a `PageOps` handler, sanitize before passing the value to Tera, and only then mark that specific value as safe:

```rust
use loco_admin::{sanitize, AdminError, RichTextPreset};

let clean = sanitize(&stored_html, RichTextPreset::Default)
    .map_err(AdminError::internal)?;
data["body"] = serde_json::json!(clean.into_inner());
```

```html
{# `body` was produced by sanitize(..) in the handler. #}
<div class="rich-content">{{ body | safe }}</div>
```

Never apply `| safe` to raw database content or submitted input. `SanitizedHtml` is returned by `sanitize(..)` so the result is explicitly marked as cleaned; `into_inner()` and `as_str()` only return that sanitized markup.

## Related guides

- [Forms & fields](/guides/forms-and-fields/) — field builders, validation and layout.
- [File uploads](/guides/file-uploads/) — store files and images in their own columns.
- [Theming](/guides/theming/) — style custom content with the panel's tokens.
