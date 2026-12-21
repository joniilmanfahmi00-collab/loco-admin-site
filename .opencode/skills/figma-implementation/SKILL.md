---
name: figma-implementation
description: Translate approved Loco Admin Figma screens into maintainable server-rendered UI while preserving layout, hierarchy, spacing, typography, and interaction intent.
---

# Figma Implementation

## Use this skill when
Implementing a screen or component from an approved Figma frame, screenshot export, or design specification.

## Source-of-truth order
1. Current repository architecture and behavior.
2. Approved Figma frame and its latest exported screenshot.
3. `docs/design/` specifications.
4. Existing shared components.
5. Explicitly documented implementation decisions.

If a screenshot conflicts with written behavior or accessibility, preserve the intended visual hierarchy while implementing accessible behavior. Call out material conflicts.

## Before coding
- Identify the exact frame and expected route.
- Inspect existing page/template structure and shared components.
- Determine which parts are server-rendered and which local interactions are needed.
- Inspect available fonts, icons, assets, and tokens before adding dependencies.
- Record the target viewport dimensions for visual comparison.

## Translate design into implementation
Map the frame into:
- page shell and navigation
- page heading and supporting context
- primary and secondary actions
- content regions and responsive grid
- reusable components
- data and interaction states

Match relative hierarchy, alignment, spacing rhythm, typography scale, surface treatment, and density. Avoid pixel-perfect hacks that break responsive behavior or semantic structure.

## Interaction mapping
For each visible control, identify whether it is:
- navigation (ordinary link)
- server action (form or HTMX request)
- local-only interaction (small Alpine state)
- decorative/non-interactive

Never make a decorative element look actionable. Never implement a control as a dead visual.

## Visual QA loop
1. Capture the implementation at the same viewport as the design export.
2. Compare page structure, alignment, spacing, typography, colors, and component sizes.
3. Identify the largest user-visible deviations.
4. Fix those deviations in order of impact.
5. Capture again and report remaining differences.

Do not claim screenshot comparison was performed unless actual screenshots were captured and inspected.

## Deliverable
Summarize:
- frame implemented
- components reused or added
- interaction behavior
- responsive behavior
- tests and visual checks performed
- deviations or missing design assets
