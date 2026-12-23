# Changelog

All notable changes to the `loco-admin` crate are recorded here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and the project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.2.0] - 2026-12-23

### Fixed

- `bulk_delete` now deletes the whole batch in one database transaction and
  writes audit events only after the commit: a failing record rolls the batch
  back instead of leaving a partial delete.
- Attach, detach and has-one saves are now audited like the other mutations.
- Uploaded files are cleaned up: files stored for a submission that later
  fails validation or the database write are removed again, and the files of
  replaced, cleared or deleted records are removed only after the database
  write succeeded.
- Resource lists compute the item and page counts with one query instead of
  two.
- CSV export seeks through the table in keyset batches on the primary key:
  no COUNT per page and no growing OFFSET, while keeping the row cap and the
  same column formatting.
- Search is case-insensitive on every supported database and `%`/`_` in the
  query are escaped so they match literally.

### Security

- **Breaking:** a host-supplied `PanelAccess` policy is now enforced on
  every panel route and **denies by default**. A valid host JWT alone no
  longer grants access; install a policy with `Panel::access(..)`
  (`AllowAllPanelAccess` restores the previous behaviour explicitly).
  Roles are read from the database per request, never from JWT claims.
  See ADR 0030.
- Browser signups default to the `member` role; terminal `user:create`
  accounts are stored as `admin` in the spike application.
- The spike's users model refuses to demote or delete the last
  administrator (a race-free check needs a row lock in production).
- The panel auth cookies are now `Secure` by default (login and logout).
  Plain-HTTP deployments must opt out with
  `PanelConfig::without_secure_cookies()` or browsers will drop the cookie.
- Every state-changing panel request (forms, relations, uploads, HTMX
  fragments, login and logout) is now checked for a same origin inside the
  panel, independent of the host's forgery middleware. See ADR 0031.
- The README now states that login throttling and brute-force protection
  of the login endpoint are the host application's responsibility.

## [0.1.0] - 2026-12-21

First public release: panel shell, SeaORM resources, relation managers,
dashboard widgets, rich text editor with server-side sanitization, file
uploads, repeaters, CLI generator task and per-credential rate limiting.
