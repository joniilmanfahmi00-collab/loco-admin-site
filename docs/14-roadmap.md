# 14. Roadmap

This roadmap is a proposed sequence, not a promise of delivery dates.

Status legend: `[x]` implemented and verified, `[ ]` not implemented yet.
Last reviewed: 2026-12-21 (see `docs/decisions/` for the supporting ADRs).

## Phase 0: Technical validation

- [x] Select supported Loco and SeaORM versions.
- [x] Verify route registration and application-state access.
- [x] Select template engine and response abstraction.
- [x] Verify authentication and CSRF integration.
- [x] Decide how frontend assets are packaged.
- [x] Build a minimal Loco application spike.
- [x] Record decisions as ADRs.

**Exit criteria:** a minimal route can render a full HTML page and an HTMX fragment using the selected integration path. `[x]`

## Phase 1: Core foundation

- [x] Public facade crate.
- [x] Panel configuration and registration.
- [x] Request context.
- [x] Template/layout rendering.
- [x] Navigation.
- [x] Basic authentication integration.
- [x] Error handling.

**Exit criteria:** one protected Panel can be mounted in a Loco application. `[x]`

## Phase 2: Resource MVP

- [x] Explicit Resource registration.
- [x] Index/list page.
- [x] Bounded pagination.
- [x] Explicit columns.
- [x] Create/edit forms.
- [x] Server-side validation.
- [x] View/update/delete authorization.
- [x] HTMX fragment behavior.

**Exit criteria:** a sample SeaORM model can be managed without handwritten CRUD routes. `[x]`

## Phase 3: Dashboard and customization

- [x] Dashboard.
- [x] Statistic and recent-record widgets.
- [x] Custom Pages.
- [x] Custom navigation.
- [x] Theme tokens and layout customization.

**Exit criteria:** a sample app can build a useful dashboard and a non-CRUD administration Page. `[x]`

## Phase 4: Security and operational maturity

- [x] CSRF integration. (host middleware, ADR 0004)
- [x] Audit hooks.
- [x] Rate/concurrency limits. (per-credential rate limit, ADR 0029; concurrency bounded by the request timeout)
- [x] Query and request timeouts.
- [ ] Cache bounds. (no cache layer is used yet)
- [x] Security tests.
- [x] Observability hooks. (tracing/logging with request ids; metrics pending)

**Exit criteria:** documented threat cases pass and resource limits behave predictably. `[x]` for the implemented controls.

## Phase 5: Advanced capabilities

Prioritize based on actual demand:

- [x] Relation managers.
- [x] Bulk actions.
- [x] Export.
- [ ] Notifications. (global toasts exist, ADR 0027; a notification centre does not)
- [x] File uploads. (ADR 0024)
- [x] Multiple panels.
- [ ] SSE/WebSocket integrations.
- [x] CLI generators. (ADR 0028)
- [x] Additional field/column types. (rich text, JSON, multi-select, file, repeater, datetime, radio, color, hidden; custom-rendered columns pending)

Do not implement all advanced capabilities before validating the core Resource and Panel experience.

## Initial MVP scope

Recommended MVP:

- [x] One Panel. (the spike runs two)
- [x] One authentication integration path.
- [x] Resource list/create/edit/view/delete.
- [x] Explicit fields and columns.
- [x] Pagination, basic search, sorting.
- [x] Server-side policies.
- [x] Dashboard with basic widgets.
- [x] Custom Page.
- [x] HTMX + Alpine frontend. (styling is vanilla CSS with design tokens, not Tailwind)
- [x] Basic audit hooks and operational limits.

Defer:

- General plugin marketplace.
- Arbitrary ORM support.
- Multi-framework support.
- Complex visual form designer.
- Full realtime abstraction.
- File upload until security design is complete. (done: ADR 0024)

## Definition of done

A feature is not complete merely because it renders:

- It has documented behavior.
- It has server-side authorization.
- It validates untrusted input.
- It has tests.
- It has bounded query/resource behavior.
- It has accessible loading, empty, success, and error states.
- It has examples where appropriate.
