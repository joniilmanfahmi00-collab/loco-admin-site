# ADR 0024: File uploads

- **Status:** Accepted
- **Date:** 2026-12-20
- **Source:** `crates/loco-admin/src/upload.rs`, `src/routes.rs`, `src/resource/{form,mod,sea_orm_resource}.rs`, spike `tests/requests/admin_file_upload.rs`

## Context

`docs/05-form-builder.md` §5.6 requires eight policies before uploads can
ship, and `docs/11-security.md` lists unsafe uploads as a threat. The
panel's handlers only parsed urlencoded bodies, and no storage contract
existed.

## Decision (each §5.6 requirement)

- **Parsing**: one `AdminForm` extractor accepts urlencoded and
  multipart bodies. Text parts become `FormInput` pairs, file parts
  become `UploadedFile`s carried by the same `FormInput`. Handlers keep
  their shape; the axum `multipart` feature is enabled (multer was
  already in the dependency tree).
- **Size limits**: 5 MiB default per file (`.max_size(..)` configurable,
  clamped to a 10 MiB hard per-file cap), 20 MiB total per request, and
  a 21 MiB body limit applied only to resources that declare file
  fields. Text fields keep axum's default body limit elsewhere.
- **Allowed types and signatures**: nothing is accepted until the field
  declares `.accept(..)`. Validation detects the type from magic bytes
  (PNG, JPEG, WebP, PDF) - the client MIME type and file name are never
  trusted. SVG and HTML are not accepted types at all (XSS vectors).
- **Filename normalization**: the stored name is generated
  (`{UUID v4}.{canonical extension}`); the client name is metadata only
  and is never used in a path.
- **Storage backend**: the host's Loco `Storage` service
  (`ctx.storage`), under `admin-uploads/{panel}/{resource}/`. Hosts
  choose local/S3/Azure/GCP in their Loco configuration; the panel adds
  no storage abstraction of its own. The `storage` dependency default is
  Null, so hosts must configure a driver (documented in the spike).
- **Authorization**: uploads run under the resource's Create/Update
  policy (the normal form submission); downloads are a panel route
  (`{panel}/{resource}/uploads/{file}`) guarded by panel authentication
  and the resource's View policy. Files are never served statically.
  Record-level and tenant scoping stay in the host's policy, like every
  other resource route.
- **Serving headers**: `X-Content-Type-Options: nosniff`,
  `Cache-Control: private, max-age=3600`, `Content-Type` from the
  validated extension, `Content-Disposition: inline` only for signature-
  verified images, `attachment` for everything else (PDF included).
- **Malware scanning**: not included; documented as a host
  responsibility for deployments that need it (hookable later without
  changing the storage contract).
- **Cleanup**: files are validated first and stored only when the whole
  submission is valid, so there are no abandoned temporary uploads.
  Clearing a field removes the reference, and deleting a record leaves
  the stored file orphaned (documented; hosts run their own GC over the
  storage namespace).

## Additional rules

- Plain text submitted under a file field's name is discarded: only a
  verified upload (or the explicit `{name}__clear` checkbox) can set it.
- One file per field per submission; at most 10 file parts per request.
- Declarations are validated at startup: a file field without an accept
  list or on a non-string column panics immediately.

## Consequences

- `FormInput` now carries files, and `FieldView` gained `accept`/
  `max_size`; both are part of the pre-1.0 public surface.
- The stored value is just the generated file name, so hosts can serve
  or migrate files independently; the original file name is not kept in
  the MVP.
- Upload progress is not shown; the existing spinner/skeleton
  indicators cover the request.
