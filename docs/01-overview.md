# 01. Overview

## 1.1 Vision

Loco Admin is a batteries-included administration framework designed specifically for applications built with Loco.rs.

A developer should be able to register a panel, declare resources and widgets, and receive a usable administration interface with routing, server-side rendering, forms, tables, authorization integration, and sensible defaults.

The goal is not to reproduce Laravel, Eloquent, Blade, or Filament APIs in Rust. The goal is to deliver a comparable level of developer convenience using Loco, SeaORM, Rust traits, types, and explicit configuration.

## 1.2 Positioning

**A framework-native administration framework for Loco.rs.**

- Backend: Rust and Loco.rs.
- Persistence integration: SeaORM as the first-class ORM integration.
- UI: server-rendered HTML.
- Interaction: HTMX and Alpine.js.
- Styling: Tailwind CSS.
- Asset development/build: Vite or an equivalent build pipeline, subject to the final packaging decision.

## 1.3 Goals

- Provide a consistent Panel, Resource, Page, and Widget model.
- Generate common administration workflows without repetitive boilerplate.
- Support explicit form and table schemas.
- Integrate with Loco routing, application state, authentication, and database access.
- Enforce authorization and validation on the server.
- Support progressive enhancement and accessible HTML.
- Keep runtime dependencies and client-side JavaScript modest.
- Offer extension points for application-specific behavior.
- Make resource consumption observable and bounded where possible.

## 1.4 Non-goals

The initial project is not intended to be:

- A generic admin framework for Axum, Actix Web, Rocket, or arbitrary Rust web frameworks.
- A replacement for Loco's application architecture.
- A database administration console that exposes arbitrary tables and columns automatically.
- A general-purpose SPA framework.
- A business workflow engine or replacement for domain services.
- A guarantee that every application can be administered with CRUD alone.
- A promise of zero allocations, zero-copy HTML rendering, or universally faster performance.

## 1.5 Core abstractions

| Abstraction | Responsibility |
|---|---|
| Panel | Owns configuration, route prefix, navigation, auth integration, and registered pages/resources |
| Resource | Describes management operations for a domain model |
| Page | Hosts custom workflows and non-CRUD screens |
| Widget | Renders a reusable dashboard or page component |
| Form | Defines editable input and validation behavior |
| Table | Defines record presentation and query controls |
| Action | Defines a user-triggered operation |
| Policy | Authorizes access to a resource or operation |

## 1.6 Guiding principles

### Explicit over implicit

Database schema introspection may help tooling, but it must not automatically expose every column or permit edits. Sensitive fields, computed fields, and domain invariants require deliberate configuration.

### Loco-native over cross-framework abstraction

Use Loco's application lifecycle and routing integration. Avoid designing a lowest-common-denominator abstraction for unrelated Rust web frameworks.

### Server-rendered by default

The server owns the authoritative HTML and business decisions. HTMX enhances navigation and partial updates. Alpine handles local interface state.

### Safe defaults

Every state-changing operation must be authorized, validated, and protected against CSRF where cookie-based authentication is used.

### Performance is a system property

Rust does not automatically make an application resource-efficient. Query shape, payload size, concurrency, caching, and client behavior all matter.

## 1.7 Terminology

- **Full-page request**: request that returns the complete page layout.
- **Fragment request**: request that returns a partial HTML fragment for an HTMX target.
- **Resource record**: a persisted model instance managed by a Resource.
- **Bulk action**: an action applied to a selected set of records.
- **Panel context**: the authenticated user, panel configuration, application state, and request-scoped services available during a panel request.
- **Runtime guard**: the set of limits and lifecycle controls that protect server and browser resources.
