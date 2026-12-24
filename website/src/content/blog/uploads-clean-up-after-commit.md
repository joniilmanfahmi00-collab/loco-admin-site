---
title: "Uploads that clean up after themselves"
description: "A failed form should not leave a file behind. Version 0.2 removes uploads for failed submissions and deletes replaced or cleared files only after the write succeeds."
publishedAt: 2026-12-17
category: engineering
author: Loco Admin Team
image: /blog/covers/uploads-clean-up-after-commit.svg
imageAlt: "A paperclip and file travelling through a validation gate, with discarded files collected in a tidy bin."
---

File uploads have two sides of the same problem: making sure an unneeded file does not stay behind, and making sure a still-needed file is not removed too early. Version 0.2 tightens both in the built-in resource handlers.

## Validate first, store second

A file field declares accepted types with `.accept(..)` and a per-file limit with `.max_size(..)`:

```rust
use loco_admin::{FormField, UploadType};

FormField::file(posts::Column::Attachment, "Attachment")
    .accept(vec![UploadType::Png, UploadType::Pdf])
    .max_size(2 * 1024 * 1024)
```

Type detection reads magic bytes; client file names and MIME headers are never trusted. Accepted files are PNG, JPEG, WebP and PDF. The generated storage name is a UUID plus the canonical extension, under `admin-uploads/{panel}/{resource}/`.

All uploaded parts in a submission are validated before any of them is stored. The hard limits remain in force: 10 MiB per file, 20 MiB total uploads per request, ten file parts, and one file per field. `.max_size(..)` defaults to 5 MiB and cannot raise a field above the hard cap.

## Cleanup after a failed write

Here is the sequence in 0.2 for a resource create or update:

1. Validate the files and other form fields.
2. Store newly accepted files under generated names.
3. Write the record.
4. If any later validation or the database write fails, delete the files stored by this submission.
5. After a successful update, delete files that were replaced or cleared; after a delete, remove the record's files.

For bulk delete all file names are collected before the transaction, and the files are removed after the commit. Cleanup failures are logged; they never turn a successful write into an error response.

## Why ordering matters

Deleting the old file before the database write would create a broken reference if the write failed. Deleting it immediately after a successful write is safe, and it is what the built-in handlers do.

When a submission fails, the form restores the previous file name so the user still sees the record's current attachment. The newly uploaded file is gone and must be selected again; other entered values are preserved.

## What the host still owns

Uploads use Loco's configured `Storage` service. Loco Admin does not scan files for malware, and it cannot clean up files from records changed outside the panel or by a failed storage delete. Run storage garbage collection if your deployment needs it. Downloads stay behind the resource's `Action::View` policy and are served by the panel, not as public static files.

See [File uploads](/guides/file-uploads/) for download headers, every limit and the cleanup table, or [Auditing](/guides/auditing/) for how related mutations are recorded.
