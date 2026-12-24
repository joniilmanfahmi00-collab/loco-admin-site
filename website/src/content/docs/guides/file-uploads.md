---
title: File uploads
description: Add upload fields, configure validation and storage, and understand download, cleanup and limits.
---

A file field stores one uploaded file in a text column and serves it back through an authenticated panel route. Uploads use the host application's existing Loco `Storage` service, so local storage, S3 or another configured driver needs no Loco Admin-specific backend.

## Declare a file field

```rust
use loco_admin::{FormField, UploadType};

FormField::file(posts::Column::Attachment, "Attachment")
    .accept(vec![UploadType::Png, UploadType::Pdf])
    .max_size(2 * 1024 * 1024)
    .hint("PNG or PDF, up to 2 MiB.")
```

- The target column must be a string/text column. It stores the generated file name, not a URL or a blob.
- `.accept(..)` is required and must be non-empty. Declarations are validated when the resource is built; a file field without an allowlist or on the wrong column type panics at startup.
- `.max_size(bytes)` sets the per-file limit. The default is **5 MiB** and values are clamped to the hard cap of **10 MiB**.
- The form renders a current-file link and a **Remove current file** checkbox (`{name}__clear`) when a value exists.

### Accepted types

| `UploadType` | Stored extension | MIME type | Served as |
| --- | --- | --- | --- |
| `UploadType::Png` | `.png` | `image/png` | Inline |
| `UploadType::Jpeg` | `.jpg` | `image/jpeg` | Inline |
| `UploadType::Webp` | `.webp` | `image/webp` | Inline |
| `UploadType::Pdf` | `.pdf` | `application/pdf` | Attachment |

`UploadType::IMAGES` is the array of the three image types. Type detection uses the file's **magic bytes**, not the client-supplied content type or extension. SVG, HTML and other formats are not accepted types. Unknown content is rejected as `unsupported file type`, even if it is named `.png`.

## Configure storage

Uploads are written through Loco's `Storage` service (`ctx.storage`). The default null driver stores nothing, so configure a driver before using file fields:

```yaml
storage:
  kind: Local
  path: "storage"
```

The exact driver configuration is Loco's. Loco Admin adds no storage abstraction of its own.

Files are stored under a namespace derived from the panel route and resource slug:

```text
admin-uploads/{panel path without surrounding slashes}/{resource slug}/{uuid}.{extension}
```

For a panel at `/admin` and a `posts` resource, that is `admin-uploads/admin/posts/{uuid}.{ext}`. The file name is generated from a UUID v4 and the validated type's canonical extension. The client's original file name is display metadata only and is not used in a path or stored in the record.

## Limits

| Limit | Value |
| --- | --- |
| Per-file size | Default 5 MiB; `.max_size(..)` up to a hard 10 MiB cap |
| Total upload bytes in one request | 20 MiB (`MAX_TOTAL_UPLOAD_BYTES`) |
| File parts in one request | 10 (`MAX_UPLOAD_FILES`) |
| Files per form field | 1 |
| Request body limit | 21 MiB for resources that declare file fields |

If a request exceeds a limit, the response is `422 Unprocessable Entity` with a validation message, not a server error. Resources without file fields keep the host/Axum default body limit.

## Validation and form behaviour

- Each file field's declared allowlist and size limit are checked on the server before anything is stored. Client-side `accept` and size hints are only hints.
- Plain text submitted under a file field's name is discarded. Only a validated upload, an omitted field (leave the current file unchanged) or the `{name}__clear` checkbox can change the value.
- An empty file input is treated as "no file submitted", not as a clear.
- New files are stored only when every uploaded file passes its own validation. If any uploaded file is rejected, no new files are stored.
- If the database write or another field's validation fails, every file stored by that submission is removed again. The page returns `422` with the other values preserved; the user must select the file again.
- On edit, leaving a file input empty keeps the old file. Submitting a new file replaces it, and ticking `{name}__clear` clears it.

## Downloads

Uploaded files are never served statically. The built-in form links to:

```text
GET {panel.path}/{resource.slug}/uploads/{file}
```

The download route requires the resource's `Action::View` policy, validates the generated file name strictly, and rebuilds the storage key on the server. A record id is not part of this route and `Policy` receives no record context, so downloads are governed at resource level, not per record. If different records' attachments need different audiences in 0.2, serve those downloads through host code that checks the record.

Responses include:

- `Content-Type` from the validated file type;
- `X-Content-Type-Options: nosniff`;
- `Cache-Control: private, max-age=3600`;
- `Content-Disposition: inline` for signature-verified images, and `attachment` for PDFs and other accepted types.

## Cleanup and storage lifecycle

The 0.2 release clean-up rules mean failed writes do not leave stray new files and successful changes do not keep unreferenced old files:

| Situation | What happens |
| --- | --- |
| Upload validation fails | Nothing is written to storage |
| Form validation or database write fails | New files from this submission are deleted |
| Update replaces or clears a file | The previous file is deleted after the database write succeeds |
| Record is deleted | Its file fields' files are deleted after the database write succeeds |
| Bulk delete commits | Files for all deleted records are deleted after the transaction commits |
| Storage delete fails | The failure is logged; the request still succeeds |

Cleanup runs *after* the database change on purpose: a failed write never loses an existing file. If deleting an old file fails, that file becomes an orphan; a record that loses a file field declaration, or files left by manual database edits, can also be orphaned. Hosts should run their own storage garbage collection for those cases and for backups.

:::caution
Loco Admin does not scan uploads for malware. If your deployment needs antivirus or content scanning, add it in a host-controlled upload/storage layer. Keep untrusted files off public buckets: downloads are authorized by the panel route.
:::

## Related guides

- [Forms & fields](/guides/forms-and-fields/) — the full field builder reference.
- [Resources](/guides/resources/) — resource policies that gate uploads and downloads.
- [Rich text](/guides/rich-text/) — sanitized HTML content; images are not embedded by the rich text editor.
