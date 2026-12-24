---
title: "Rich text without trusting the editor"
description: "The browser editor is a convenience; the content contract is a server-side allowlist. How rich text fields sanitize HTML before storage and display."
publishedAt: 2026-12-20
category: security
author: Loco Admin Team
image: /blog/covers/rich-text-without-trusting-the-editor.svg
imageAlt: "A bright document outline passing through a funnel of allowed HTML tags, with disallowed blocks stopped at the gate."
---

A rich text editor makes writing pleasant. It does not make submitted HTML safe. Anyone can send a `POST` request without ever loading the toolbar, so Loco Admin treats the editor as authoring UI and enforces a separate content contract on the server.

## The contract is an allowlist

`FormField::rich_text(column, "Body")` targets a string column and stores sanitized HTML. Before any write, the submitted value passes through an allowlist sanitizer with the field's chosen preset:

| Preset | Elements allowed |
| --- | --- |
| `Plain` | Paragraphs, line breaks, emphasis and links |
| `Default` | Everything in `Plain` plus headings, lists, blockquote and horizontal rules |
| `Article` | Everything in `Default` plus `pre` and `code` |

Links may use `http`, `https` or `mailto`; other schemes are removed. Attributes are limited to `href` and `title` on links, comments are stripped, and scripts and styles are not allowed. Event-handler attributes never survive because they are not on the list.

```rust
use loco_admin::{FormField, RichTextPreset};

FormField::rich_text(posts::Column::Body, "Body")
    .required()
    .preset(RichTextPreset::Article)
```

The submitted value is capped at 200 KiB before parsing. A value that trips the sanitizer or the cap becomes a field error; nothing is written.

## Authoring controls are not permissions

You can pass a list of toolbar tools with `.toolbar(..)` and pick a preset with `.preset(..)`. They are independent. A heading button does not let a writer store a heading under the `Plain` preset, because the sanitizer runs after the editor's HTML arrives. The [rich text guide](/guides/rich-text/) lists every toolbar tool and preset.

The editor is a bundled Tiptap/ProseMirror build, loaded only on forms that declare a rich text field. Without JavaScript the field is a labelled textarea with the same name. After a page load or HTMX swap the adapter owns one editor per field and cleans it up before the old markup is removed.

## Sanitize again on output

Content can outlive a policy. A record stored under an older, wider allowlist should still be safe to display after the preset changes. That is why the built-in record detail view re-sanitizes stored HTML with `RichTextPreset::Default` before rendering it as HTML. Resource list cells show a plain-text version.

When rendering rich content in your own template, use `loco_admin::sanitize(value, preset)`. It returns `SanitizedHtml` rather than a raw string, so applying the template's `safe` filter is a deliberate decision. Never mark submitted or stored HTML as safe without passing it through the sanitizer first.

## What is deliberately missing

Images, video embeds and tables are not part of the 0.2 presets. Adding one is a content-contract change: it needs an allowlist update and regression tests for the new surface. Use a file field for uploads and a custom page for layouts that need more than sanitized editorial HTML.

Read the full field reference in [Rich text](/guides/rich-text/) or see how uploads are validated in [File uploads](/guides/file-uploads/).
