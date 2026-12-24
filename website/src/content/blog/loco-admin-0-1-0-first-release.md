---
title: "Loco Admin 0.1.0 is on crates.io"
description: "The first public release ships a panel shell, SeaORM resources, relation managers, dashboard widgets, rich text, uploads and a CLI generator."
publishedAt: 2026-12-21
category: updates
author: Loco Admin Team
image: /blog/covers/loco-admin-0-1-0-first-release.svg
imageAlt: "A small railway engine leaving a release box, surrounded by admin panel tiles."
kind: news
---

Loco Admin 0.1.0 is the first public release: a batteries-included administration framework for Loco.rs applications, built in Rust with SeaORM, Tera, HTMX, Alpine.js and Tailwind CSS.

It starts from a small idea. The administrative parts of an application should be declared in the same language and lifecycle as the rest of the app. No separate frontend project, no second authentication system, and no schema introspection that quietly exposes a column nobody meant to publish.

## What is in the first release

- **Panels** with a configurable path, navigation, theme tokens, request timeouts and per-principal rate limits.
- **SeaORM resources** declared with explicit table columns, forms, searchable columns, sorting, server-side validation, pagination, bulk delete and CSV export.
- **Relation managers** for belongs-to, has-many, has-one and belongs-to-many, including searchable pickers, attach controls and inline related-record editing.
- **Dashboard widgets** such as statistic cards, recent records, category charts, records over time and activity feeds.
- **Custom pages and widgets** through `PageOps`, `TemplatePage` and `WidgetOps`.
- **Rich text**, JSON, multi-select, repeater and file fields, with a server-side HTML sanitizer and signature-checked uploads.
- **An audit hook** that receives successful resource mutations, and a **CLI generator** task for resource and page starters.

All of this runs inside the host application's Loco router, JWT authentication, database connection, Tera engine and storage service. Loco Admin adds routes, templates, policies and handlers; it does not replace those systems.

## Install it

```sh
cargo add loco-admin
```

Then follow the [installation guide](/getting-started/installation/) to register the templates, choose a `PanelAccess` policy, add an authenticator and mount the panel. The [quickstart](/getting-started/quickstart/) builds a working posts panel with a resource and a dashboard widget.

## A young API with a documented path

0.1.0 is an early release and the public API is still pre-1.0. The [design records](https://github.com/loco-admin/loco-admin/tree/main/docs/decisions) explain the choices behind panels, resources, relation managers, uploads, rich text and the frontend. The [roadmap](https://github.com/loco-admin/loco-admin/blob/main/docs/14-roadmap.md) lists what is implemented and what remains.

Two days after this first release we published [0.2.0](/blog/loco-admin-0-2-0-secure-by-default/), which hardens panel access, cookies and request origins. If you are starting now, use 0.2.0 and the [upgrading guide](/reference/upgrading/) if you already tried 0.1.
