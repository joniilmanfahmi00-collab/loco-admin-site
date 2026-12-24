---
title: "Loco Admin 0.2.0: secure by default"
description: "Version 0.2.0 makes the safe path the default: panel access requires a policy, cookies are Secure, and state-changing requests must be same-origin."
publishedAt: 2026-12-23
category: updates
author: Loco Admin Team
image: /blog/covers/loco-admin-0-2-0-secure-by-default.svg
imageAlt: "An evergreen shield with a lime check mark in front of an abstract admin panel window."
kind: news
---

Loco Admin 0.2.0 is available on crates.io. This release is less about new surfaces and more about defaults: the things a host could previously forget to configure now fail closed.

## Three defaults changed

**Panel access.** A panel built with `Panel::new(..)` no longer lets any valid host JWT through. Install a `PanelAccess` policy with `.access(..)`; without one, authenticated principals receive `403`. `AllowAllPanelAccess` is the explicit opt-in for the old behaviour. Read [Login & panel access](/guides/authentication-and-access/) for the policy API and [Upgrading from 0.1](/reference/upgrading/) for the migration steps.

**Cookies.** Login and logout cookies are still `HttpOnly` and `SameSite=Lax`, and are now `Secure` by default. If you run plain HTTP locally, opt out with `PanelConfig::without_secure_cookies()`; keep the default everywhere else.

**Same-origin.** Every state-changing panel request now passes an internal same-origin check, independent of whether the host installed Loco's forgery middleware. Browsers identify the request with `Sec-Fetch-Site` or `Origin`; cross-site form posts are rejected with `403 cross_site_request`.

## Reliability fixes in the same release

The release is not only about security defaults. Bulk delete now runs in a single transaction and writes audit events only after the commit. Uploads of a failed submission are removed, and files for replaced, cleared or deleted records are deleted only after the database change succeeds.

List queries compute counts once, CSV export seeks through the table by primary key in keyset batches, and search is case-insensitive with `%` and `_` matched literally. Those changes are covered in more detail in our engineering notes on [atomic bulk delete](/blog/bulk-delete-that-never-half-succeeds/) and [upload cleanup](/blog/uploads-clean-up-after-commit/).

## Upgrade checklist

1. Update the dependency to `loco-admin = "0.2"` and run your test suite.
2. Add `.access(YourPolicy)` to every panel. A real database-backed policy is better than `AllowAllPanelAccess`.
3. Decide whether each deployment is HTTPS. Add `.without_secure_cookies()` only for local HTTP development.
4. Exercise login, forms, relation mutations and logout with a same-origin browser request.
5. Confirm that a cross-site `POST` receives `403`.

The [installation guide](/getting-started/installation/) starts from a fresh app, while the [configuration reference](/reference/configuration/) collects the defaults. If you find a regression, open an issue on [GitHub](https://github.com/loco-admin/loco-admin/issues).
