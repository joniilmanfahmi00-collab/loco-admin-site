# Loco Admin Design Reference

This directory is the implementation-facing design reference for Loco Admin.

## Current status
The approved visual direction and the core screen inventory are documented here. The Figma file contains editable screen designs, but the native design-token library and reusable Figma component library have not yet been completed. Do not claim otherwise.

Figma source:
https://www.figma.com/design/sN21zo28qYuyte3yzO6uFJ

Current core screen exports to add under `screens/`:
1. `resource-index.png`
2. `resource-create.png`
3. `record-detail.png`
4. `users-roles.png`
5. `activity-log.png`
6. `settings.png`
7. `custom-pages.png`
8. `widget-manager.png`

Export each frame at 2x PNG for visual comparison. Keep the original Figma file as the editable source. If exports are updated, record the export date and Figma version in `screens/README.md`.

## Documents
- `design-principles.md`: visual principles and hierarchy.
- `design-tokens.md`: current palette and tokenization guidance.
- `component-specifications.md`: expected behavior and anatomy of shared UI components.
- `interaction-patterns.md`: navigation, forms, HTMX, Alpine, feedback, and destructive actions.
- `accessibility.md`: accessibility acceptance criteria.
- `responsive-behavior.md`: layout behavior across viewport sizes.
- `screens/README.md`: screen inventory and export instructions.

## Implementation rule
Treat the Figma screens as visual references, not permission to copy every pixel blindly. Preserve their hierarchy and visual identity while following semantic HTML, accessibility, responsive behavior, and the actual application architecture.
