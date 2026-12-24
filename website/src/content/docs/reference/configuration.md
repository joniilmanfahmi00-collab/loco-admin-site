---
title: Configuration
description: Defaults, limits, routes and response codes for loco-admin 0.2.
---

This page collects the defaults that apply to a `loco-admin` 0.2 panel. Use it as a lookup; each section links to the guide that explains the behaviour.

## Compatibility

| Loco Admin | Loco.rs | SeaORM | Tera | Rust |
| --- | --- | --- | --- | --- |
| 0.2.x | 1.4 | 2.0 | 2.4 | 1.94+ |

## Panel configuration

`PanelConfig::new(name)` supplies these defaults. Chain the builder methods to change them.

| Setting | Default | Builder |
| --- | --- | --- |
| Display name | Required | `PanelConfig::new("Loco Admin")` |
| Route prefix | `/admin` | `.path("/admin")` |
| Navigation | Empty | `.add_nav(NavItem::new(label, href).icon(..))` |
| Theme tokens | Empty; built-in defaults apply | `.theme(key, value)` |
| Request timeout | 30 seconds | `.request_timeout(Duration::from_secs(15))` |
| Rate limit | 120 requests per 60 seconds | `.rate_limit(RateLimit::per_minute(240))` or `.without_rate_limit()` |
| Secure auth cookies | `true` | `.without_secure_cookies()` — local HTTP development only |

Panel configuration is immutable after `Panel::new(..)`; register hooks with the `Panel` builder:

| Method | Purpose |
| --- | --- |
| `.access(impl PanelAccess)` | Panel access policy; **missing policy denies everyone** |
| `.authenticator(impl AdminAuthenticator)` | Enables login and logout routes and the login redirect |
| `.resource(..)`, `.page(..)`, `.widget(..)` | Register panel content; widgets render in registration order |
| `.audit(impl Audit)` | Replace the audit hook; default is `NoopAudit` |

Slugs for resources and pages must be non-empty, unique across both lists, and must not be `login`, `logout` or `assets`. Mounting a panel with a violation panics at startup. See [Panels & navigation](/guides/panels-and-navigation/).

## Authentication and protection

| Behaviour | Default |
| --- | --- |
| Panel access without `.access(..)` | Deny every authenticated principal (`403`) |
| Anonymous browser request, authenticator installed | `303` to `{panel}/login?next=...` |
| Anonymous HTMX request | `401` |
| Cookie name | First Loco JWT cookie location, otherwise `auth_token` |
| Cookie flags | `Path=/`, `HttpOnly`, `SameSite=Lax`, `Secure` by default |
| Cookie lifetime | Session cookie; with **Remember me**, `Max-Age` = `auth.jwt.expiration` |
| Same-origin check on unsafe methods | Browser requests must be same-origin; `same-origin` and `none` pass |
| Rate limit | Fixed window, 120 requests / 60 seconds per `claims.pid` |
| Tracked principals | Up to 10,000 in memory; oldest evicted first, per application instance |
| Over-limit response | `429 Too Many Requests` with `Retry-After` in seconds |
| Login throttling | Not provided; host application or reverse proxy responsibility |

Rate limiting covers authenticated panel route groups. Login, logout and public assets are outside it. The same-origin check is independent of the host's CSRF middleware and returns `403` with the plain-text body `cross_site_request` when it rejects a request. Read [Login & panel access](/guides/authentication-and-access/) for the complete flow.

## Resource and form limits

| Limit | Value | Notes |
| --- | --- | --- |
| Rows per list page | 25 | `.per_page(n)` clamps to 1–100 |
| Search | Opt-in | Only columns passed to `.search(vec![..])` are matched |
| Sort | Opt-in | Only `.sortable()` columns; fallback is the primary key |
| Multi-select values | 50 | `MAX_MULTI_VALUES`; more is rejected |
| Repeater items | Default 20 | `.max_items(n)` clamps to 1–100 |
| Bulk delete batch | 50 | `MAX_BULK_DELETE`; one transaction |
| CSV export rows | 10,000 | `MAX_EXPORT_ROWS`; keyset batches of 500 on the primary key |

The CSV export reads records in ascending primary-key order. It does not apply the list's current search or sort, and does not include a count query. CSV cells that could be interpreted as spreadsheet formulas are prefixed with `'`.

## Upload limits

| Limit | Value | Constant |
| --- | --- | --- |
| Per-file default | 5 MiB | `resource::form::DEFAULT_MAX_UPLOAD` |
| Per-file hard cap | 10 MiB | `upload::MAX_UPLOAD_BYTES` |
| Total upload bytes per request | 20 MiB | `upload::MAX_TOTAL_UPLOAD_BYTES` |
| File parts per request | 10 | `resource::MAX_UPLOAD_FILES` |
| Files per field | 1 | — |
| Body limit for resources with file fields | 21 MiB | Set automatically on those routes |

`.max_size(..)` is clamped to the 10 MiB hard cap. Other resources keep the host's normal Axum request-body limit. Accepted types are limited to PNG, JPEG, WebP and PDF and detected from magic bytes; see [File uploads](/guides/file-uploads/).

## Rich text and relation limits

| Limit | Value |
| --- | --- |
| Rich text value | 200 KiB before sanitization (`MAX_RICH_TEXT_BYTES`) |
| Relation search options | 10 per search (`MAX_OPTIONS`) |
| Related-list page size | 25; clamped to 1–100 |
| Relation attach search | At most 10 candidates per search |

See [Rich text](/guides/rich-text/) and [Relations](/guides/relations/).

## Dashboard limits

| Setting | Default | Range |
| --- | --- | --- |
| Per-widget timeout | 10 seconds | Override `WidgetOps::timeout` |
| `RecentRecords` limit | 5 | Clamped to 1–50 |
| `CategoryChart` categories | 8 | Clamped to 1–20 |
| `CategoryChart` scan | 5,000 values | `MAX_CHART_SCAN`; fixed |
| `RecordsOverTime` months | 6 | Clamped to 1–24 |
| `RecordsOverTime` scan | 5,000 newest records | `MAX_CHART_SCAN`; fixed |
| `ActivityFeed` limit | 8 | Clamped to 1–50 |

Every widget still runs inside the dashboard's 30-second request timeout. See [Pages & widgets](/guides/pages-and-widgets/).

## Theme defaults

`PanelConfig::theme` overrides six keys; the rest of the palette is fixed.

| Key | Default |
| --- | --- |
| `accent` | `#167A5B` |
| `accent_soft` | `#D7F36A` |
| `radius` | `12px` |
| `radius_sm` | `8px` |
| `font_sans` | IBM Plex Sans, then system sans-serif |
| `font_mono` | IBM Plex Mono, then system monospace |

The choice of Light, Dark or System is stored in the browser's `localStorage` under `loco-admin-theme`. See [Theming](/guides/theming/).

## Routes

With `PanelConfig::path("/admin")`, the panel contributes:

| Method | Path | Notes |
| --- | --- | --- |
| `GET` | `/admin` | Dashboard with registered widgets |
| `GET`, `POST` | `/admin/login` | Only when `.authenticator(..)` is installed |
| `POST` | `/admin/logout` | Only when `.authenticator(..)` is installed |
| `GET` | `/admin/{page.slug}` | Custom page |
| `GET` | `/admin/assets/htmx-2.0.4.min.js` | Public HTMX asset |
| `GET` | `/admin/assets/alpine-3.14.9.min.js` | Public Alpine.js asset |
| `GET` | `/admin/assets/rich-text.min.js` | Public editor bundle; cached for one hour |
| `GET` | `/admin/assets/fonts/ibm-plex-sans.woff2` | Public bundled font |
| `GET` | `/admin/assets/brand/mark-monogram-rail.png` | Public brand mark |
| `GET` | `/admin/assets/brand/mark-locomotive-tile.png` | Public brand tile |

Resource routes (`{resource}/`, `new`, `{id}`, `{id}/edit`, `{id}/delete`, `bulk-delete`, `export`, `uploads/{file}`) and relation endpoints are listed in [Resources](/guides/resources/) and [Relations](/guides/relations/). All resource and page URLs live below the panel path and use the panel's timeout and rate limit.

## Error responses

`AdminError` maps to a status and a stable machine-readable `error` code. API clients and HTMX requests receive JSON; browser requests that accept HTML receive the styled error page, except HTMX requests which keep the JSON shape.

| Error | Status | Code |
| --- | --- | --- |
| `Unauthorized` | 401 | `unauthorized` |
| `Forbidden` | 403 | `forbidden` |
| `NotFound` | 404 | `not_found` |
| `Conflict(message)` | 409 | `conflict` |
| `Validation(message)` | 422 | `validation_failed` |
| `RateLimited` | 429 | `rate_limited` |
| `Internal(cause)` | 500 | `internal_error` |

A request that exceeds the panel timeout returns `408 Request Timeout`. Internal error causes are logged server-side and never included in the response. Form validation failures return `422` with the form re-rendered; see [Forms & fields](/guides/forms-and-fields/).
