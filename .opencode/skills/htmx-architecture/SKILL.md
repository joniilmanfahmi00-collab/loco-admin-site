---
name: htmx-architecture
description: Design reliable HTMX and Alpine interactions for Loco Admin's server-rendered architecture, with careful fragment lifecycle, state ownership, and DOM hygiene.
---

# HTMX Architecture

## Use this skill when
Adding or reviewing HTMX requests, fragment rendering, partial updates, pagination, filtering, forms, dialogs, polling, or Alpine interactions.

## Architectural boundary
- Server owns persisted data, authorization, validation, and business rules.
- HTMX transports requests and swaps server-rendered HTML.
- Alpine owns only small, local, ephemeral UI state.
- Templates render presentation and should not contain business logic.
- Do not introduce SPA architecture as a shortcut.

## Design every interaction explicitly
Before implementation, define:
1. Trigger.
2. HTTP method and URL.
3. Request parameters.
4. Target element.
5. Swap strategy.
6. Response fragment contract.
7. Loading behavior.
8. Validation and error behavior.
9. History behavior.
10. Cleanup or lifecycle requirements.

## Swap and DOM hygiene
- Choose the narrowest target that correctly represents the update.
- Use `innerHTML`, `outerHTML`, `beforeend`, or other strategies only when their lifecycle semantics match the use case.
- Do not append repeated fragments when replacement is intended.
- Ensure repeated interactions do not accumulate duplicate rows, notifications, dialog contents, or event listeners.
- Avoid global initialization that runs again after every swap.
- Make initialization idempotent.
- Avoid retaining detached DOM elements in long-lived references.
- Keep Alpine component state local and scoped.
- Do not assume that removing a fragment automatically cleans up every custom listener or external resource.

## Lifecycle events
Use HTMX lifecycle events only when necessary. Prefer the framework's established lifecycle pattern if one exists. Any custom listener must:
- be registered once or be safely idempotent
- avoid capturing stale fragment state
- release resources when its owning element is removed
- be covered by a repeated-interaction test

## Performance
- Paginate large collections on the server.
- Avoid rendering unbounded HTML responses.
- Avoid unnecessary polling and repeated requests.
- Keep fragment payloads proportional to the update.
- Inspect database query behavior separately from DOM behavior.
- Do not add infrastructure such as WebSockets or Redis solely to solve a local fragment lifecycle issue.

## Failure handling
Handle validation errors, authorization failures, missing records, and unexpected errors distinctly. Keep user input when safe. Never expose internal exception traces in the UI.

## Verification scenarios
For each interaction, test:
- first use
- repeated use
- rapid repeated use
- empty result
- server validation failure
- permission denial
- navigation away and back
- narrow viewport if layout changes

## Review questions
- Is the server still authoritative?
- Is the target stable and appropriately narrow?
- Can this append duplicate content?
- Can a listener or Alpine instance outlive its element?
- Does repeated use increase DOM size unexpectedly?
- Is the response fragment contract clear?
- Is there a test for the failure path?
