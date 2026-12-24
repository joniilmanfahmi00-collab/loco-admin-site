---
title: Core concepts
description: Panels, resources, pages, widgets, policies and the request lifecycle in Loco Admin.
---

Loco Admin has a small vocabulary. Once these building blocks are clear, the rest of the documentation is mostly configuration.

## Panel

A **panel** is an independently configured administration area mounted at a path prefix. It owns:

- a `PanelConfig` — name, path, navigation, theme tokens, request timeout, rate limit and cookie policy;
- a list of **resources** and **pages** (their slugs must be unique across both);
- a list of dashboard **widgets** rendered in registration order;
- an optional **panel access** policy (`PanelAccess`);
- an optional **authenticator** (`AdminAuthenticator`) that enables the login and logout routes;
- an **audit** hook (`Audit`).

Panels are created with `Panel::new(PanelConfig::new(name))` and configured with chained builder methods such as `.access(..)`, `.resource(..)`, `.page(..)`, `.widget(..)`, `.authenticator(..)` and `.audit(..)`.

Mount a panel with `loco_admin::panel::mount(routes, panel)`. You can mount multiple panels with different prefixes, themes, policies and resources.

## Resource

A **resource** is a CRUD declaration for a SeaORM entity. The built-in `SeaOrmResource<E>` handles:

- manual lists with bounded pagination;
- explicit table **columns** with presentation kinds and optional sorting;
- explicit **form** fields with server-side validation;
- search over declared columns;
- create, read, update, delete, bulk delete and CSV export;
- relation managers (`belongs_to`, `has_many`, `has_one`, `belongs_to_many`).

Resources are governed by a `Policy` per action (`List`, `View`, `Create`, `Update`, `Delete`). The default policy is `AllowAuthenticated`.

## Table and form declarations

A `Table<C>` lists the columns rendered in list views. Each `TableColumn<C>` combines an entity column, a human label, a presentation kind (`text`, `badge`, `boolean`, `number`, `datetime`, `link`, `rich_text`) and whether the column is sortable.

A `Form<C>` groups `FormField<C>` declarations into optional titled sections. A field combines an entity column, a label, an input kind (text, select, rich text, file, repeater, …), validation flags and optional help text. Form declarations are validated at startup; invalid combinations panic immediately rather than failing at request time.

Both layers are explicit allowlists: only declared columns are rendered, searched or sorted, and only declared fields can be written.

## Relation managers

Relations are declared on a resource and rendered on the owning record's page:

| Relation | Builder | UI |
| --- | --- | --- |
| Belongs-to | `BelongsTo::new(..)` | Searchable picker on the record form |
| Has-many | `HasMany::new(..)` | Paginated related table with optional attach/detach |
| Has-one | `HasOne::new(..)` | Inline card and edit form for one related record |
| Many-to-many | `BelongsToMany::new(..)` | Paginated related table with attach/detach through a pivot entity |

Each relation has its own `can_select` policy hook. See [Relations](/guides/relations/).

## Pages and widgets

A **page** is a custom admin screen mounted at `{panel}/{slug}`. Implement `PageOps` or use `TemplatePage` to render a Tera template. Pages have a `can(&UserClaims)` check (default `true`) and are not added to navigation automatically.

A **widget** is a dashboard card. Implement `WidgetOps` or use a built-in widget such as `StatisticCard`, `RecentRecords`, `CategoryChart`, `RecordsOverTime` or `ActivityFeed`. The dashboard renders each widget in order under its own timeout; a failing or slow widget shows an inline error instead of failing the whole dashboard.

## Policies and authentication

Authentication answers "who is this principal?". Loco Admin relies on the host application's JWT authentication and exposes two authorization layers:

1. **Panel access** (`PanelAccess`) runs on every panel route after authentication. A panel with no policy denies everyone. It may query the database (`can_access(db, principal)`), so roles are read fresh on each request.
2. **Resource and page policies** narrow what a principal may do inside the panel. Resources check a `Policy` per `Action`; pages call `can(principal)`; relations have their own selection policies.

All checks run on the server before a handler touches the database. Hiding a button in a template is never treated as authorization.

## Audit

An `Audit` implementation receives an `AuditEvent` for each successful resource mutation (create, update, delete, bulk delete per record, relation attach/detach and has-one save). Events carry the actor pid, action, resource slug, optional record id and outcome — never submitted values. The default `NoopAudit` records nothing.

## Request lifecycle

A typical panel request passes through these layers:

1. **Same-origin guard** — state-changing requests (`POST`, `PUT`, `PATCH`, `DELETE`) must be same-origin. Browsers sending `Sec-Fetch-Site` must report `same-origin` or `none`; otherwise `Origin` must match `Host`. Requests with neither header pass.
2. **`PanelAuth`** — extracts and validates the host JWT, checks the per-principal rate limiter, then calls `PanelAccess::can_access`. Anonymous browser requests redirect to `{panel}/login` (when login is enabled); anonymous HTMX requests receive `401`. Denied principals receive `403`.
3. **Request timeout** — every admin route is wrapped in a timeout (`30s` by default, configurable on the panel).
4. **Handler** — the resource action or page policy is checked, input is validated, and the database is queried.
5. **Response** — server-rendered Tera HTML, an HTMX fragment, a `303` redirect after mutations, or a structured error.

## Errors

Handlers return `AdminResult<T>` using `AdminError`:

| Variant | Status | Code |
| --- | --- | --- |
| `Unauthorized` | 401 | `unauthorized` |
| `Forbidden` | 403 | `forbidden` |
| `NotFound` | 404 | `not_found` |
| `Conflict(message)` | 409 | `conflict` |
| `Validation(message)` | 422 | `validation_failed` |
| `RateLimited` | 429 | `rate_limited` |
| `Internal(cause)` | 500 | `internal_error` |

API and HTMX requests receive `{ "error": code, "message": message }`. Browser requests that accept `text/html` receive a styled HTML error page (except HTMX requests, which keep the JSON shape). Internal causes are logged server-side and never sent to the client.

## Context and templates

Handlers and custom pages render through the host's Tera engine using `loco_admin::views::render_template(view, template, data)`. `PanelContext` gives you `view_data()` containing:

- `panel`: name, path, navigation items with active state, and icons;
- `theme`: per-panel theme tokens;
- `principal_pid`: the signed-in principal;
- `logout_url`: when login is enabled;
- `assets`: panel-served URLs for HTMX, Alpine.js, the rich text bundle, font and brand images.

## Design principles

- **Loco-first** — integrate with Loco's router, auth, config, storage and view engine instead of duplicating them.
- **Explicit over inferred** — no schema introspection, no mass assignment, allowlists for columns, fields, search and sort.
- **Server-rendered and progressively enhanced** — full pages work without a SPA; HTMX handles partial updates; Alpine handles local interactions.
- **Secure by default** — deny-by-default panel access, server-side validation, sanitized rich text, verified uploads and bounded queries.
- **Bounded work** — pagination, export caps, bulk delete caps, chart scan caps, request timeouts, widget timeouts and rate limits.
