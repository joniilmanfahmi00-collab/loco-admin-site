---
name: loco-ui-engineering
description: Design and implement consistent, accessible, production-quality Loco Admin interfaces using the approved visual direction and repository conventions.
---

# Loco UI Engineering

## Use this skill when
Creating or modifying Loco Admin pages, shared components, forms, tables, navigation, dialogs, status indicators, or visual styling.

## First inspect
1. Read `AGENTS.md` and `docs/design/README.md`.
2. Read the relevant design specifications in `docs/design/`.
3. Inspect the existing templates, styles, component helpers, and tests.
4. Identify the installed Tailwind version and the project's actual asset/build pipeline.
5. Check whether an equivalent component already exists.

## Visual contract
- Follow the evergreen/lime visual direction in `docs/design/design-tokens.md`.
- IBM Plex Sans is the current typography direction; verify whether the font is already bundled or loaded before adding a dependency.
- Favor clean surfaces, clear borders, restrained shadows, and consistent 8–12px radii.
- Keep visual hierarchy stronger than decoration.
- Do not add gratuitous glassmorphism, gradients, blur, animated backgrounds, or ornamental motion.
- Do not invent a new color palette or icon family without explaining why.

## Component contract
- Prefer semantic HTML and reusable patterns.
- Keep buttons, links, inputs, tables, alerts, and dialogs consistent.
- Labels must remain visible and programmatically associated with form controls.
- Icons supplement text labels; they do not replace unfamiliar actions.
- Status indicators need text or accessible labels, not color alone.
- Preserve useful density without making controls cramped.

## Architecture contract
- Server-rendered HTML remains the source of truth.
- HTMX handles server-backed interactions.
- Alpine.js is limited to local ephemeral UI state.
- Keep authorization, validation, and business rules on the server.
- Do not introduce a SPA framework or duplicate client-side application state.

## Implementation process
1. Describe the relevant existing pattern and planned change.
2. Implement the smallest cohesive change.
3. Cover loading, empty, success, validation, permission, and failure states as relevant.
4. Verify keyboard and narrow viewport behavior.
5. Run relevant tests and checks.
6. Report what was actually verified and what remains uncertain.

## Do not
- Create a parallel component when an existing shared component should be extended.
- hardcode one-off styling values when a semantic token already exists.
- claim Figma variables or reusable component libraries exist unless they are present and verified.
- declare a visual match without comparing actual screenshots.
