---
title: Introduction
description: What Loco Admin is, what it gives you, and how it fits into a Loco.rs application.
---

Loco Admin is a batteries-included administration framework for [Loco.rs](https://loco.rs) applications. You declare panels, resources, relations, pages and widgets in Rust; Loco Admin renders a secure, server-rendered admin interface using Tera, HTMX, Alpine.js and Tailwind CSS.

It is built for teams that want the speed of a ready-made admin panel without giving up Rust's type safety, Loco's application lifecycle, or explicit server-side authorization.

## What you get

- **Panels** — mount one or several independently branded admin areas at their own path, each with its own navigation, resources, widgets, policies and theme tokens.
- **SeaORM resources** — list, search, sort, paginate, inspect, create, edit, delete, bulk delete and export to CSV. Columns, form fields, searchable columns and sortable columns are explicit allowlists.
- **Forms and validation** — text, email, password, number, textarea, checkbox, date, datetime, time, color, hidden, JSON, select, radio, multi-select, rich text, file and repeater fields, validated on the server with errors kept next to their controls.
- **Relation managers** — belongs-to pickers, paginated has-many lists with optional attach/detach, inline has-one editing and many-to-many attach/detach.
- **Dashboard widgets and custom pages** — built-in statistic, recent-record, chart and activity widgets plus your own widgets and Tera-backed pages.
- **Authentication and access** — integrate the host's JWT authentication, install a deny-by-default `PanelAccess` policy, and optionally enable the built-in login and logout routes backed by your `AdminAuthenticator`.
- **Security defaults** — per-resource policies, same-origin guarding on state-changing requests, secure cookies, per-principal rate limits, request timeouts, safe error responses, HTML sanitization for rich text and magic-byte validation for uploads.
- **Auditing** — plug an `Audit` hook to observe every successful resource mutation.
- **CLI generator** — scaffold a resource or page module with a Loco task.
- **Theming and accessibility** — approved light and dark palettes, per-panel theme tokens, keyboard-friendly controls, skip links, labelled fields and reduced-motion support.

## How it fits into your application

Loco Admin is a library, not a separate service. Your Loco application keeps ownership of:

- the database connection and SeaORM entities;
- the JWT configuration and user model;
- the Tera view engine;
- Loco's storage service for uploads;
- the Axum route tree.

Loco Admin adds the panel routes, embedded templates, vendored browser assets, policies and handlers. All pages are rendered on the server. HTMX requests return server-rendered fragments, and Alpine.js handles small local interactions such as menus, dialogs and repeater rows.

```
Request
  → same-origin guard (state-changing requests)
  → PanelAuth: host JWT → per-principal rate limit → PanelAccess
  → request timeout
  → handler policy (resource Action or page can)
  → validation & database work
  → Tera full page or HTMX fragment response
```

## How this documentation is organised

- **[Installation](/getting-started/installation/)** — add the crate, register templates and mount your first panel.
- **[Quickstart](/getting-started/quickstart/)** — build a working `posts` admin from an existing SeaORM entity.
- **[Core concepts](/getting-started/concepts/)** — the building blocks and request lifecycle.
- **Guides** — task-focused pages for panels, access, resources, forms, relations, pages, widgets, rich text, uploads, auditing, the generator and theming.
- **[Configuration reference](/reference/configuration/)** — defaults, routes, limits and constants.
- **[Upgrading from 0.1](/reference/upgrading/)** — breaking changes in 0.2.

## Requirements

- Rust **1.94** or newer (the workspace `rust-version`).
- A [Loco.rs](https://loco.rs) **1.4** application with JWT authentication (`auth` feature) and a database.
- SeaORM **2.0** entities for the models you want to manage.
- Tera **2.4** through Loco's `TeraView`.
- A configured Loco `Storage` driver if you use file upload fields.

## Project status

Loco Admin is at **v0.2.0** on crates.io, published under the MIT license. The public API is still pre-1.0 and may change in minor releases; breaking changes are listed in the [changelog](https://github.com/loco-admin/loco-admin/blob/main/CHANGELOG.md) and the [upgrading guide](/reference/upgrading/).

The framework reference docs in the repository cover the design decisions in depth. For the generated API surface, see [docs.rs/loco-admin](https://docs.rs/loco-admin).
