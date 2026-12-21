# ADR 0026: Rich text editor and HTML sanitization

- **Status:** Accepted
- **Date:** 2026-12-21
- **Source:** `docs/16-rich-editor-architecture.md`, `crates/loco-admin/src/rich_text.rs`, `src/resource/{form,sea_orm_resource}.rs`, `src/routes.rs`, `assets/rich-text/`, spike `tests/requests/admin_rich_text.rs`

## Context

`docs/16-rich-editor-architecture.md` specifies a rich text editor as a
Form Builder component: a frontend editor for the writing experience and
a server-side allowlist sanitizer as the content contract. The earlier
audit had deferred rich text because storing unsanitized HTML is an XSS
vector.

## Decision

Implement phases 1-3 of `docs/16` with these concrete choices:

- **Field API**: `FormField::rich_text(column, label)` on string/text
  columns (validated at startup), with `.toolbar(Vec<RichTextTool>)`
  (defaults to the P0 set of docs/16 §3.2) and
  `.preset(RichTextPreset)` for the sanitizer policy.
- **Frontend**: Tiptap/ProseMirror bundled with esbuild from
  `assets/rich-text/` (contributor-only build, `npm run build`) into a
  prebuilt `assets/js/rich-text.min.js` committed to the crate and served
  by the panel - the same packaging policy as HTMX/Alpine (ADR 0005,
  0013). No SPA framework is introduced.
- **No-JS fallback**: the named control is a `<textarea>` that the adapter
  hides once the editor initializes (instead of an extra hidden input),
  so the form remains editable and submittable without JavaScript.
- **Lifecycle**: one editor per element tracked in a `WeakMap`,
  initialized on `DOMContentLoaded` and `htmx:afterSwap`, destroyed on
  `htmx:beforeCleanupElement`. Alpine is loaded but is not the editor's
  state owner: the editor engine owns document state (docs/16 §11 warns
  against competing state systems).
- **Sanitizer**: Ammonia with explicit allowlists per preset
  (`Plain`, `Default`, `Article`), attributes limited to
  `a[href,title]`, URL schemes `http`/`https`/`mailto`, comments stripped,
  script/style content removed, `link_rel(noopener noreferrer)`, and a
  200 KiB input cap before parsing. The result is wrapped in
  `SanitizedHtml`, constructible only through `sanitize`.
- **Persistence boundary**: `apply_form_fields` sanitizes every rich text
  submission before writing, so no write path (form, has-one form, or
  future import) can store unsanitized markup. Sanitizer failures become
  field errors.
- **Rendering policy**: table cells show the stripped text; the detail
  page re-sanitizes stored HTML and renders it raw (stored content may
  predate the current policy). The editor bundle loads only on form pages
  that declare a rich text field.
- **Styling** stays vanilla CSS, not Tailwind: the repository's approved
  implementation is `styles.html`, so the editor surface follows the
  existing design tokens.

## Consequences

- Rich text content is plain sanitized HTML in a string/text column; no
  new database types are needed.
- Adding new allowed elements is a content-contract change: it updates
  the preset allowlist and its XSS regression tests together.
- Image/video embeds (docs/16 §13) remain deferred until their upload and
  provider contracts exist.
- `npm` is only needed by contributors rebuilding the editor bundle;
  runtime requires no Node.js.
