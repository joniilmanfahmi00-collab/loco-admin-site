---
title: Theming
description: Override per-panel colour, radius and font tokens, and see how the built-in light and dark themes work.
---

Loco Admin panels share one set of design tokens and one built-in layout. `PanelConfig::theme` exposes six configurable values per panel; the rest of the semantic palette is fixed by the design system. This keeps multiple panels visually consistent while letting each have its own accent and typography.

## Override tokens

Call `.theme(key, value)` on `PanelConfig`:

```rust
use loco_admin::PanelConfig;

let config = PanelConfig::new("Staff Area")
    .path("/staff")
    .theme("accent", "#7C3AED")
    .theme("accent_soft", "#FDE68A")
    .theme("radius", "10px");
```

The values are available to templates as `{{ theme.accent }}` and friends, and the built-in stylesheet uses the keys below. A later `.theme(..)` call for the same key replaces the earlier value.

| Key | Default | Effect |
| --- | --- | --- |
| `accent` | `#167A5B` | Primary actions, active navigation, links, focus rings |
| `accent_soft` | `#D7F36A` | Soft accent highlights and selected emphasis |
| `radius` | `12px` | Cards, dialogs and larger surfaces |
| `radius_sm` | `8px` | Controls and compact elements |
| `font_sans` | `IBM Plex Sans, ui-sans-serif, system-ui, -apple-system, Segoe UI, sans-serif` | Body and UI text |
| `font_mono` | `IBM Plex Mono, ui-monospace, SFMono-Regular, Menlo, Consolas, monospace` | Code, identifiers and uppercase metadata |

The bundled IBM Plex Sans variable font (weights 400–700) is served by every panel at `{panel.path}/assets/fonts/ibm-plex-sans.woff2`, so the default `font_sans` works without a CDN. IBM Plex Mono is not bundled; the default monospace stack resolves to a system font unless you provide one. If you point `font_sans` or `font_mono` at another family, load that font in your host or template and respect its licence.

Theme values are configuration, not user input. Do not build them from request data: they are inserted into the panel's stylesheet.

## Fixed palette and semantic tokens

The rest of the palette comes from the repository's [design tokens](https://github.com/loco-admin/loco-admin/blob/main/docs/design/design-tokens.md) and is not overridable through `PanelConfig::theme` in 0.2:

- backgrounds, surfaces, text, muted text and borders;
- success, warning, danger and info;
- the built-in dark palette.

Built-in pages and custom templates can use the CSS variables the stylesheet exposes: `--color-primary`, `--color-primary-hover`, `--color-primary-text`, `--color-accent`, `--bg`, `--surface`, `--surface-2`, `--border`, `--border-control`, `--text`, `--muted`, `--success`, `--warning`, `--danger`, `--info`, plus `--radius`, `--radius-sm`, `--font-sans` and `--font-mono`.

For example, a custom page template can reuse them without introducing another palette:

```html
<div class="report-card">
  <h2>Content report</h2>
  <p>Total posts: {{ report.total }}</p>
</div>

<style>
  .report-card {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 1.25rem;
  }
</style>
```

The approved design direction uses restrained 8–12px corner radii, subtle borders and shadows, evergreen primary actions and a limited soft-lime accent. When overriding an accent, check contrast in both light and dark mode: dark mode derives primary-coloured text by mixing the accent with white, and semantic colours have separate dark values. The token contrast decisions are recorded in [design-tokens.md](https://github.com/loco-admin/loco-admin/blob/main/docs/design/design-tokens.md).

## Light, dark and system themes

Every panel includes a colour-theme control in the sidebar footer with **Light**, **Dark** and **System** options:

- **System** is the default and follows `prefers-color-scheme` on the device.
- The chosen value is stored in the browser under the `loco-admin-theme` `localStorage` key, so it is per browser, not a user-profile setting.
- A small inline script in the document head applies the stored value before the body renders, avoiding a flash of the wrong theme. If scripting is unavailable, System still applies through the media-query fallback and the toggle stays hidden.
- The toggle buttons expose their state with `aria-pressed`; keyboard activation works like any button.

The dark theme is a separately defined palette, not a mechanical colour inversion. It keeps the same `accent` token but lightens primary-coloured text and changes the neutral surfaces, borders and semantic colours. Overriding `accent` affects both palettes, so verify the result in Light and Dark as well as with System.

## What theming does not change

`PanelConfig::theme` does not replace the built-in brand images, login page copy or layout structure. The panel name comes from `PanelConfig::name`; the monogram and locomotive tile are bundled assets served under `{panel.path}/assets/brand/`. For custom screens, use `PageOps` and the shared layout, as described in [Pages & widgets](/guides/pages-and-widgets/).

## Related guides

- [Panels & navigation](/guides/panels-and-navigation/) — panel configuration and multiple themed panels.
- [Pages & widgets](/guides/pages-and-widgets/) — custom templates that receive `theme` and `panel` data.
- [Rich text](/guides/rich-text/) — content styling follows the same tokens.
