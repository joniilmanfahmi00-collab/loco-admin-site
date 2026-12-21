# ADR 0027: Confirmation dialog, global toasts, account menu

- **Status:** Accepted
- **Date:** 2026-12-21
- **Source:** `crates/loco-admin/assets/views/admin/{layout,styles}.html`

## Context

Destructive actions used `window.confirm`, flash messages lived only in
the resource table fragment, and the signed-in principal was a static
chip with a separate logout button. The design specs ask for an
accessible dialog, global notifications, and a proper account area.

## Decision

- **Confirmation dialog**: one native `<dialog>` in the layout
  (`aria-labelledby` + `aria-describedby`, `method="dialog"` buttons).
  It is shared by two paths: `data-confirm` (plain forms and links -
  after approval the original trigger is re-run through
  `form.requestSubmit(trigger)`, preserving `formaction`) and HTMX's
  `hx-confirm` (intercepted via the `htmx:confirm` event, then
  `issueRequest(true)`). Native dialogs provide focus management and
  Escape handling; a `window.confirm` fallback covers very old browsers.
- **Global toasts**: one `aria-live="polite"` region in the layout.
  Full-page flash messages render there server-side (working without
  JavaScript); inline flash in HTMX fragments is promoted into the
  region once by a delegated `htmx:afterSwap` handler and removed from
  the fragment. `window.adminToast(message, level)` and the
  `HX-Trigger: {"adminToast": {...}}` event hook are the extension
  points. Stacking is capped at four, identical visible messages are
  de-duplicated, and toasts auto-dismiss after five seconds with a
  manual dismiss button, so repeated swaps cannot accumulate duplicates.
- **Account menu**: the sidebar principal is an Alpine disclosure
  (`aria-haspopup="menu"`, `aria-expanded`, Escape and click-outside to
  close) containing the principal and the sign-out form; the separate
  logout button is removed.

## Consequences

- No new dependencies: the dialog is native HTML, toasts are plain DOM,
  and the menu uses the already vendored Alpine.
- All confirmations share one component, so future destructive controls
  only need a `data-confirm` attribute (or `hx-confirm` for HTMX).
- Server code can raise toasts from any HTMX response via `HX-Trigger`
  without changing fragment markup.
