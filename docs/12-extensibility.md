# 12. Extensibility

## 12.1 Goal

Applications should be able to customize common behavior without forking the framework or replacing its frontend architecture.

## 12.2 Extension points

Potential extension points:
- Custom Field.
- Custom Column.
- Custom Filter.
- Custom Action.
- Custom Widget.
- Custom Page.
- Custom navigation item.
- Custom theme tokens/layout.
- Resource query customization.
- Form validation hooks.
- Lifecycle hooks.

## 12.3 Extension contract

Each extension point should define:
- Input/context available.
- Sync or async execution.
- Error behavior.
- Authorization responsibility.
- Rendering contract.
- Lifecycle and cleanup expectations.
- Stability/versioning policy.

Avoid a generic plugin system until concrete extension use cases exist. Trait-based extension points and ordinary Rust code may be sufficient initially.

## 12.4 Templates and custom HTML

Provide supported template overrides or custom templates, depending on the chosen template engine. Raw HTML must be clearly marked as trusted/unsafe and must never become the default for user-provided content.

## 12.5 Macros

Macros are optional ergonomics, not the foundation. Prefer explicit traits/builders first. If macros are added:
- Keep generated code inspectable.
- Provide useful compile-time diagnostics.
- Avoid hidden runtime reflection.
- Ensure users can use the framework without macros.

## 12.6 Compatibility

Document which public APIs are stable. Follow semantic versioning once a stable release is declared. Breaking changes to generated code, templates, and extension traits must be documented.
