# 03. Panel System

## 3.1 Purpose

A Panel is the top-level container for an administration area. It owns route prefix, branding, authentication integration, navigation, registered Resources, Pages, Widgets, and panel-level policies.

A single Loco application may eventually register multiple panels, such as `/admin`, `/staff`, or `/support`. Multi-panel support should be designed without making the first release unnecessarily complex.

## 3.2 Proposed configuration

Illustrative API only:

```rust
pub struct MainPanel;

impl PanelDefinition for MainPanel {
    fn config() -> PanelConfig {
        PanelConfig::new("Main administration")
            .path("/admin")
            .auth(AdminAuth::application_default())
    }

    fn resources() -> Vec<ResourceRegistration> {
        vec![
            UserResource::registration(),
            ArticleResource::registration(),
        ]
    }

    fn pages() -> Vec<PageRegistration> {
        vec![ReportsPage::registration()]
    }
}
```

Do not finalize this API until Loco route registration, state access, and trait object constraints have been prototyped.

## 3.3 Panel responsibilities

- Route prefix and route naming.
- Authentication integration.
- Panel access authorization.
- Branding and theme configuration.
- Resource/Page/Widget registration.
- Navigation composition.
- Default dashboard.
- Panel-specific middleware or request guards, where supported by Loco.

## 3.4 Registration

Registration should be explicit and deterministic. Avoid runtime filesystem scanning or implicit discovery in the first release.

A panel should fail early during application startup for:
- Duplicate route names.
- Duplicate resource slugs.
- Invalid navigation references.
- Conflicting registrations.
- Unsupported configuration combinations.

## 3.5 Authentication integration

Loco Admin should integrate with the host application's chosen authentication model rather than silently introducing a separate user store.

The integration contract must answer:
- How is the current principal obtained?
- How are sessions validated?
- How are logout and session expiry handled?
- How are roles/permissions resolved?
- How does an application customize login pages?
- Can a panel use a different guard or principal type?

## 3.6 Acceptance criteria

- A Loco app can register one Panel.
- Panel routes are mounted under a configured prefix.
- Unauthenticated requests follow the configured auth behavior.
- Authenticated users without panel access receive a forbidden response.
- Resources and Pages appear in navigation according to visibility rules.
- Duplicate registrations are detected at startup.
- A second Panel can be added without route collisions, once multi-panel support is implemented.
