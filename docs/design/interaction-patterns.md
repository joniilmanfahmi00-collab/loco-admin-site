# Interaction Patterns

## Navigation
Use ordinary links for navigation. Prefer server-rendered pages and meaningful URLs. Preserve browser back/forward behavior. Do not intercept all navigation merely to imitate an SPA.

## HTMX request pattern
For every HTMX interaction, document:
- Trigger and HTTP method.
- Request URL and expected parameters.
- Target element.
- Swap strategy.
- Expected response type (full page or fragment).
- Loading and failure behavior.
- History behavior, if relevant.

Use the narrowest reasonable target. Avoid swapping a large page region when only a small component needs updating.

## Fragment lifecycle and DOM hygiene
- Do not append repeated copies of the same fragment unless append is the intended behavior.
- Prefer `innerHTML`/`outerHTML` according to the target's lifecycle and semantics; do not choose a swap strategy by habit.
- Keep initialization idempotent.
- Avoid attaching global listeners on every fragment response.
- Use HTMX lifecycle events only where needed, and ensure cleanup is possible.
- Do not retain detached DOM nodes in long-lived JavaScript references.
- Keep Alpine state local to the component that owns it.
- Test repeated open/close, filter, pagination, and validation interactions for duplicate handlers and stale state.

## Alpine.js boundary
Appropriate uses:
- Dropdown open/closed state.
- Disclosure and simple tabs.
- Local dialog visibility.
- Small client-only toggles.

Avoid using Alpine as a second application state store for server-owned records, authorization, or complex workflows. If the interaction changes persisted data, send the mutation to the server and render the authoritative response.

## Forms and mutations
- Use normal form semantics and server-side validation.
- For HTMX forms, return a response that clearly represents success or validation failure.
- Keep errors associated with their fields.
- Disable or otherwise guard repeat submission while a request is pending.
- Use CSRF protection according to the application framework's established pattern.
- Do not expose internal exception details to end users.

## Loading and errors
- Loading indicators should be local to the interaction.
- Provide useful empty states.
- Distinguish validation errors, permission errors, missing records, and unexpected server errors.
- On failure, preserve user input when safe and explain the next step.

## Destructive actions
- State what will be deleted or changed.
- Require confirmation for high-impact or hard-to-reverse operations.
- Enforce permissions and invariants on the server regardless of UI state.
