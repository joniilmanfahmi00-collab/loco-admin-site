# Design Tokens

## Current visual reference

| Token | Value | Usage |
|---|---|---|
| Evergreen | `#167A5B` | Primary actions, active navigation, key emphasis |
| Soft lime | `#D7F36A` | Small accent, selected emphasis, limited highlights |
| App background | `#F3F7F4` | Main application canvas |
| Surface | `#FFFFFF` | Cards, menus, forms, dialogs |
| Primary text | `#172622` | Headings and body text |
| Muted text | `#5C6F64` | Supporting text, metadata |
| Border | `#DEE6DE` | Dividers, card outlines |
| Control border | `#808E81` | Interactive control boundaries (inputs, selects, search) |

## Contrast decision (2026-12-19)

Measured WCAG contrast against the surface colors:

| Pair | Ratio | Requirement |
|---|---|---|
| Muted text on app background | 4.96:1 | AA text (4.5:1) |
| Muted text on surface | 5.37:1 | AA text |
| Control border on surface | 3.44:1 | AA non-text (3:1, §1.4.11) |
| Control border on app background | 3.18:1 | AA non-text |
| Evergreen link on surface | 5.29:1 | AA text |
| White on evergreen (primary button) | 5.29:1 | AA text |

The original muted value `#63766B` measured 4.48:1 on the app
background (just below AA) and the original border `#DEE6DE` measured
1.27:1 against surfaces (below the 3:1 needed to identify controls).
Both were adjusted as recorded above: muted was darkened slightly, and
a dedicated `--border-control` token was introduced for interactive
boundaries while the softer border stays for decorative dividers. Dark
mode uses `--border-control: #557662` (3.29:1 on its surface).

Typography direction: IBM Plex Sans.

Corner-radius direction: generally 8–12px. Use smaller radii for compact controls and larger radii only for larger surfaces when consistent with the existing design.

## Important status note
These are the current visual references from the design direction. They are not evidence that Figma variables, Tailwind theme extensions, or a production token package have already been created.

## Token implementation guidance
Before adding tokens:
1. Inspect the existing Tailwind version and configuration approach.
2. Check whether CSS variables, Tailwind theme values, or an existing design-token layer already exists.
3. Prefer one canonical source of truth. Avoid duplicating the same values across CSS, templates, and JavaScript.
4. Use semantic names such as `--color-primary`, `--color-surface`, and `--color-text-muted` rather than names tied to a single screen.
5. Preserve contrast. Do not assume the accent color is suitable for small text on every background.
6. If dark mode is in scope, define semantic dark values intentionally. Do not mechanically invert the light palette.

## Suggested semantic mapping
The mapping below is a proposal to validate against the actual repository before implementation:

```css
:root {
  --color-primary: #167A5B;
  --color-accent: #D7F36A;
  --color-background: #F3F7F4;
  --color-surface: #FFFFFF;
  --color-text: #172622;
  --color-text-muted: #5C6F64;
  --color-border: #DEE6DE;
  --color-border-control: #808E81;
}
```
