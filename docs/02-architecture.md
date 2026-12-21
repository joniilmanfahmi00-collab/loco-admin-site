# 02. Architecture

## 2.1 High-level architecture

```text
Browser
  HTML + Tailwind CSS
  HTMX requests and swaps
  Alpine.js local state
        |
        | HTTP request / HTML response
        v
Loco application
  Loco Admin route integration
        |
        v
Loco Admin runtime
  Panel resolver
  Authentication integration
  Authorization / policy checks
  Resource, Page, Widget engines
  Form and Table engines
  Action dispatcher
  Template renderer
        |
        v
Application services + SeaORM
        |
        v
Database
```

The server renders HTML for both full-page and fragment requests. The browser does not need to maintain a second application data model for ordinary CRUD screens.

## 2.2 Proposed crate boundaries

The final crate layout must be validated against actual implementation needs. Avoid splitting crates prematurely.

```text
crates/
  loco-admin/             # Public facade and Loco integration
  loco-admin-core/        # Shared types, contracts, configuration
  loco-admin-macros/      # Optional derive/attribute macros
  loco-admin-cli/         # Optional generators and development tooling

frontend/
  src/
    css/
    js/
  templates/
    layouts/
    components/
    dashboard/
    resources/
    pages/

examples/
  basic/
```

### Crate responsibilities

**loco-admin**
- Public developer-facing API.
- Loco route and application integration.
- Runtime wiring and default implementations.

**loco-admin-core**
- Panel, Resource, Page, Widget, Form, Table, Action, and Policy contracts.
- Shared errors and configuration types.
- Avoid depending on application-specific models.

**loco-admin-macros**
- Optional ergonomic macros.
- Must not be required for basic usage.
- Generated code should remain understandable and debuggable.

**loco-admin-cli**
- Optional project scaffolding and resource/page generators.
- Generated output must be ordinary source code users can edit.

## 2.3 Request lifecycle

1. Receive request through Loco's router.
2. Resolve the target Panel and route.
3. Establish request context and authenticated identity.
4. Enforce panel access policy.
5. Resolve the requested Resource, Page, Widget, or Action.
6. Enforce operation-level authorization.
7. Parse and validate request input.
8. Execute application/domain operation and database work.
9. Render a full page or HTML fragment.
10. Return response with appropriate status, headers, and cache policy.
11. Drop request-scoped state and release resources when no longer referenced.

The exact integration points depend on the selected Loco version and must be confirmed in a technical spike.

## 2.4 Request context

A request context may expose:
- Authenticated principal.
- Panel configuration.
- Application state/services.
- Request metadata.
- CSRF validation context.
- Locale and timezone.
- Correlation/request ID.

Do not store request-specific user data in global mutable state. Avoid retaining database connections, large query results, or rendered response buffers beyond request lifetime.

## 2.5 Rendering architecture

Rendering should be split into:
- Layout rendering.
- Navigation rendering.
- Page/resource rendering.
- Reusable component rendering.
- Fragment rendering for HTMX.

Templates should be compiled or loaded according to the selected template engine's supported model. Do not introduce an unbounded in-memory template cache.

## 2.6 Data access

SeaORM is the first-class integration, but application-specific business rules should remain in application services or domain methods. The admin layer must not become a second business-logic implementation.

A Resource may provide default query behavior and allow controlled customization for:
- Scoping records to a tenant or owner.
- Eager loading required relations.
- Applying filters and search.
- Ordering and pagination.
- Applying soft-delete visibility rules.

## 2.7 Error handling

Use structured internal errors and map them to safe user-facing responses:
- 400: malformed request.
- 401/redirect: unauthenticated, according to auth integration.
- 403: forbidden.
- 404: unknown panel/resource/record or intentionally concealed resource.
- 409: conflict or stale update.
- 422: validation failure.
- 429: rate/concurrency limit.
- 500: unexpected server error.

Never expose SQL, stack traces, secrets, or internal paths in production responses.

## 2.8 Architecture decision records

Create an ADR for each consequential choice:
- Loco version and supported version policy.
- SeaORM version and integration contract.
- Template engine.
- Async/runtime assumptions.
- Frontend asset distribution.
- Authentication/session integration.
- CSRF strategy.
- Cache strategy.
- Multi-tenancy strategy, if supported.
- Plugin/extension model.
