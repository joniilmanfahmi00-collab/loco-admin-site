---
title: "A same-origin guard inside the panel"
description: "SameSite=Lax still sends cookies on top-level cross-site form posts. Version 0.2 adds a same-origin check that runs even without host middleware."
publishedAt: 2026-12-22
category: security
author: Loco Admin Team
image: /blog/covers/same-origin-guard-inside-the-panel.svg
imageAlt: "Two browser windows facing each other across a blocked arrow, with a locked admin panel between them."
---

`SameSite=Lax` is a useful default, but it is not a complete CSRF policy for an administration panel. A top-level cross-site `POST` can still carry a `Lax` cookie. If the panel trusted that cookie alone, another site could submit a form while an administrator was signed in.

Version 0.2 narrows that gap with a same-origin guard inside the panel itself. It runs on every state-changing route, whether or not the host application installed Loco's forgery middleware.

## What the guard checks

The rule follows the browser's own request metadata rather than inventing a second definition of origin:

| Browser sends | Result |
| --- | --- |
| `Sec-Fetch-Site: same-origin` or `none` | Allowed |
| `Sec-Fetch-Site: same-site` or `cross-site` | `403 cross_site_request` |
| No `Sec-Fetch-Site`, and `Origin` matches `Host` (including port) | Allowed |
| No `Sec-Fetch-Site`, and `Origin` is present but `null` or different | `403 cross_site_request` |
| Neither `Sec-Fetch-Site` nor `Origin` | Allowed: a non-browser client is making the request |

Requests with neither header — curl, integration tests and server-to-server calls — are not browser-driven and pass. The check covers resource forms, bulk delete, relation attach and detach, has-one saves, login and logout. Safe methods such as `GET` are not checked.

## Why not stop at SameSite?

`SameSite=Lax` cookies are still sent on top-level cross-site `POST`s. It also treats sibling subdomains as same-site. For an admin surface, that is too broad: an unrelated application on another subdomain should not be able to submit a panel form.

The guard is deliberately stricter. `same-site` is not enough; the request must be `same-origin`. That makes the check independent of the host application's middleware configuration and keeps the admin surface safe by default.

## Deploying behind a proxy

A reverse proxy must pass the original `Host` and `Origin` headers to the application. If it rewrites `Host`, ordinary same-origin form posts will be rejected because the two no longer match. Check login and a typical resource update after placing a proxy in front of a panel.

There is no hidden token field in 0.2. The guard is an origin check, not a replacement for the host's authentication or authorization. Authentication still happens before every handler, and the [PanelAccess policy](/guides/authentication-and-access/) decides whether a principal may enter the panel at all.

## Verifying it

Send a state-changing request with a deliberately foreign origin header and expect `403` with the plain-text body `cross_site_request`. Then repeat it from the panel's own origin and confirm the normal redirect or fragment response. The [upgrading guide](/reference/upgrading/) includes both checks in its verification list.
