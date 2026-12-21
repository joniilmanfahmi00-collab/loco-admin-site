# ADR 0020: Bundled IBM Plex Sans font, panel-served

- **Status:** Accepted
- **Date:** 2026-12-19
- **Source:** `crates/loco-admin/assets/fonts/ibm-plex-sans.woff2`, `src/{views,panel}.rs`, spike `tests/requests/admin_htmx.rs`

## Context

The approved typography direction is IBM Plex Sans
(`docs/design/design-tokens.md`), but the font was never bundled: the
stack fell back to whatever sans each machine happened to have, so the
admin looked different per device. ADR 0005 already decided the crate
ships prebuilt assets so hosts need no Node.js toolchain; ADR 0013
applied that to HTMX by serving it from the panel itself.

## Decision

- The crate vendors the IBM Plex Sans **variable** font (Google Fonts
  latin subset, one woff2 covering weights 400-700, 45,712 bytes,
  SHA-256 `E2291E842CF5AF167122A22881A740C7F2DDA7716F1E8CD76680264F4A859470`)
  under the SIL Open Font License 1.1 (`assets/fonts/LICENSE-IBM-Plex.txt`
  is shipped alongside).
- Each panel serves it at `{panel.path}/assets/fonts/ibm-plex-sans.woff2`
  with immutable caching, no authentication (public asset, like HTMX).
  Any other filename under that route is a 404.
- `styles.html` declares one `@font-face` (`font-weight: 400 700`,
  `font-display: swap`) pointing at the panel-relative URL, so every
  panel - including multi-panel hosts - loads its own copy, and the
  existing font stack picks it up unchanged.

## Consequences

- Panel typography is now identical on every machine, online or
  offline, with no CDN dependency (CSP `script-src`/`font-src 'self'`
  suffices).
- Updating the font means replacing the file and recording the new
  hash here. Non-latin subsets are not bundled; scripts outside the
  latin subset fall back to system fonts per-glyph.
