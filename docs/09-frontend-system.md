# 09. Frontend System: HAT Stack

## 9.1 Stack

- **HTMX**: server communication, partial page updates, forms, pagination, search, and filtering.
- **Alpine.js**: local UI state such as dropdowns, tabs, modal visibility, and toggles.
- **Tailwind CSS**: design tokens, layout, responsive styling, and component presentation.
- **Vite**: development and production asset build pipeline, subject to packaging decisions.

The initial product should not require React, Vue, or a client-side SPA runtime.

## 9.2 Responsibilities

Keep responsibilities distinct:
- Server: authoritative state, business logic, authorization, validation, and HTML generation.
- HTMX: request/response orchestration and DOM swaps.
- Alpine: local interaction state.
- Tailwind: presentation.

Do not use Alpine as a replacement for server-side authorization or business rules.

## 9.3 HTML response lifecycle

HTMX requests are processed by Loco like ordinary HTTP requests. The server renders a full page or fragment, sends it, and releases request-scoped rendering data when the response lifecycle ends.

HTML is not normally accumulated indefinitely in Loco's memory. Investigate retained caches, long-lived state, large query results, open connections, and unbounded concurrency before proposing an HTML garbage collector.

## 9.4 Full-page and fragment responses

A route should be able to return:
- Full page with layout.
- Partial fragment for a known target.
- Redirect or status response after mutations.

Do not trust an HTMX request header as proof of identity or permission. It is only a rendering hint.

## 9.5 Alpine lifecycle

Use Alpine for short-lived UI state. Components that create timers, observers, subscriptions, or custom event listeners must clean them up when destroyed.

Do not create global event listeners or polling loops every time a fragment is swapped without a teardown strategy.

## 9.6 HTMX lifecycle

- Keep targets stable and narrowly scoped.
- Avoid replacing large page regions for small updates.
- Avoid duplicate polling requests.
- Cancel or supersede stale requests where appropriate.
- Use polling intervals appropriate to the freshness requirement.
- Pause background polling when the page is hidden where practical.
- Prefer SSE for one-way server push when polling is wasteful.
- Use WebSockets only when bidirectional, low-latency communication is actually required.

## 9.7 Asset strategy

The project must decide whether assets are:
1. Bundled and served by the host application;
2. Distributed as prebuilt static assets by the crate; or
3. Copied into the application by a generator.

Do not require end users to install Node.js merely to run a production Loco Admin panel if prebuilt assets can be distributed reliably. Developers extending frontend assets may need the build toolchain.

## 9.8 Accessibility

- Semantic HTML first.
- Keyboard-accessible menus and dialogs.
- Visible focus indicators.
- Labels and error associations.
- Appropriate ARIA only where needed.
- Respect reduced-motion preferences.
- Ensure HTMX updates announce relevant status changes.

## 9.9 Acceptance criteria

- Core CRUD works without SPA hydration.
- HTMX fragments have a documented response contract.
- Alpine components clean up custom resources.
- No duplicate polling loops after repeated swaps.
- Static assets have a production distribution strategy.
- Keyboard and screen-reader basics are tested.
