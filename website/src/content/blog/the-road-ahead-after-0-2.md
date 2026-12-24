---
title: "The road ahead after 0.2"
description: "The roadmap is a proposed sequence, not a promise of dates. What is done, what remains, and how we want to choose the next piece of Loco Admin."
publishedAt: 2026-12-12
category: updates
author: Loco Admin Team
image: /blog/covers/the-road-ahead-after-0-2.svg
imageAlt: "A winding railway line crossing a green landscape, with signposts for resources, security and dashboard work."
kind: news
---

With 0.2.0 published, it is a good moment to restate what the roadmap is and what it is not. It is a proposed sequence, not a promise of delivery dates. The checklist in the repository is updated when behaviour is implemented and verified, not when it is sketched.

## Where the project stands

The core is in place: panels, explicit SeaORM resources, relation managers, custom pages, dashboard widgets, server-side policies, audit hooks, uploads, rich text and the generator. The 0.2 release focused on making the default posture trustworthy: panel access is denied without a policy, cookies are `Secure` by default, and state-changing requests pass a same-origin guard.

That does not mean the design is finished. A few items on the roadmap are explicitly still open:

- **Notifications.** Global toasts exist, but there is no notification centre with read state and delivery preferences.
- **Realtime.** SSE and WebSocket integrations remain candidate features; simple admin workflows are deliberately server-rendered without them today.
- **Cache bounds.** No cache layer is used yet. If one is introduced, its bounds need a concrete requirement first.
- **Custom-rendered columns.** The typed column kinds cover a lot, but arbitrary column rendering is still pending.
- **Operational visibility.** Tracing is in place; metrics and deeper observability hooks are not complete.

## What we are watching closely

Two themes came up repeatedly during the 0.2 work. The first is **consistent policy surfaces**: panel policy, resource action policy and relation selection hooks should be easy to reason about together. The second is **bounded work everywhere**: list counts, exports, uploads and widget queries should have clear caps and predictable costs.

Those are design constraints for whatever comes next, not a hidden feature list. Issues and concrete use cases from host applications should drive priority. The [roadmap](https://github.com/loco-admin/loco-admin/blob/main/docs/14-roadmap.md) is the best place to check current status, and the [design records](https://github.com/loco-admin/loco-admin/tree/main/docs/decisions) explain why earlier decisions were made.

## Get involved

Try 0.2.0 in a small host application. If the defaults surprise you, the [upgrading guide](/reference/upgrading/) and the [0.2.0 release notes](/blog/loco-admin-0-2-0-secure-by-default/) are the fastest orientation. Reports and reproducible examples on [GitHub](https://github.com/loco-admin/loco-admin/issues) are more useful than a long wish list: they show the workflow, the constraints and the result the panel should make possible.

The next release will be shaped by that evidence.
