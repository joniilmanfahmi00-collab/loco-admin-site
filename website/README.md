# Loco Admin website

The landing page, documentation and blog for [Loco Admin](../../README.md), built with [Astro](https://astro.build) and [Starlight](https://starlight.astro.build). It is a static site: `pnpm build` emits plain HTML, CSS, JavaScript and Pagefind search files to `dist/`.

## Requirements

- Node.js **22.23.4** or newer (the engine requirement of the pinned Astro 7 release).
- pnpm, matching `pnpm-lock.yaml`.
- `SITE_URL` (optional) overrides the production origin used for absolute canonical, Open Graph, JSON-LD and sitemap URLs, e.g. `SITE_URL=https://staging.example.org pnpm build`. It defaults to `https://locoadmin.rustedlabs.biz.id`.

## Commands

Run these from `website/`:

| Command | Purpose |
| --- | --- |
| `pnpm install` | Install dependencies from the lockfile |
| `pnpm dev` | Start the local dev server at `http://localhost:4321` |
| `pnpm build` | Build the production site to `dist/` |
| `pnpm preview` | Serve the built site locally |
| `pnpm preview:worker` | Build and preview the Cloudflare Worker's static assets with Wrangler |
| `pnpm deploy` | Build and deploy the `dist/` assets with Wrangler |
| `pnpm covers` | Regenerate the twelve SVG blog cover illustrations from `scripts/generate-blog-covers.mjs` |
| `pnpm check` | Run `astro check` over the Astro files |
| `pnpm check:links` | Check internal links and heading fragments in `dist/`; run after `pnpm build` |

The `dist/`, `.astro/` and `node_modules/` directories are generated and ignored by Git.

## Where things live

| Path | Contents |
| --- | --- |
| `src/pages/index.astro` | Marketing landing page |
| `src/pages/blog/` | Blog index, `/blog/page/[page]/`, `/blog/category/[category]/`, and `/blog/[slug]/` |
| `src/components/` | Landing-page header, footer, icons and illustration; `components/blog/` holds archive, cards, breadcrumbs, pagination and Pagefind search UI |
| `src/layouts/LandingLayout.astro`, `src/layouts/BlogLayout.astro` | HTML shells for the landing page and blog |
| `src/content/docs/getting-started/` | Introduction, installation, quickstart and core concepts |
| `src/content/docs/guides/` | Task-focused guides: panels, access, resources, forms, relations, pages and widgets, rich text, uploads, auditing, generator and theming |
| `src/content/docs/reference/` | Configuration reference and the 0.1 → 0.2 upgrading guide |
| `src/content/blog/` | Blog posts as Markdown: 12 articles across Engineering, Guides, Security and Updates |
| `src/lib/blog.ts`, `src/data/blog.ts`, `src/lib/seo.ts` | Blog queries, reading time, categories, pagination helpers and JSON-LD builders |
| `src/styles/tokens.css` | Shared palette and typography tokens for the landing page and docs |
| `src/styles/global.css`, `src/styles/custom.css` | Shared Tailwind styles (including the Typography plugin blog prose) and Starlight theme overrides |
| `astro.config.mjs` | Starlight configuration, sidebar and external links |
| `wrangler.jsonc` | Cloudflare Workers Static Assets configuration: deploy `./dist` and serve `404.html` |
| `pnpm-workspace.yaml` | Allows the `esbuild` and `workerd` install scripts required by Wrangler |
| `public/` | Favicon, the bundled IBM Plex Sans font, and blog covers under `public/blog/covers/` |
| `scripts/check-links.mjs`, `scripts/generate-blog-covers.mjs` | Internal-link checker and blog cover generator |

## Writing documentation

- Every page is Markdown under `src/content/docs/` and needs `title` and `description` frontmatter. The file path becomes its URL: `guides/resources.md` → `/guides/resources/`.
- The sidebar is explicit in `astro.config.mjs`. Adding a page does not add it to navigation. A sidebar entry that points at a missing slug fails the build, so add the page when you add the entry (or remove the entry until the page exists).
- Use root-relative links with a trailing slash, for example `/guides/relations/#authorization`. `pnpm check:links` verifies both the page and the fragment after a build.
- Keep guidance grounded in the crate, tests and ADRs in [`../docs`](../docs), starting with [`../docs/decisions`](../docs/decisions). When the source proves a limitation, say so instead of documenting the intended-but-unimplemented behaviour.
- Code samples use the public crate exports. Note that `RichTextTool` and `default_rich_text_toolbar` live in `loco_admin::resource::form`.
- Update all pages affected by a behaviour change — for example a limit also stated in [Configuration](src/content/docs/reference/configuration.md) or a policy paragraph in [Resources](src/content/docs/guides/resources.md).

The palette follows [the repository's design tokens](../docs/design/design-tokens.md); change shared values in `src/styles/tokens.css` and the Starlight mapping in `src/styles/custom.css` rather than duplicating colours in pages.

## Writing blog posts

Add a Markdown file under `src/content/blog/`. Its filename (without `.md`) is the URL slug: `uploads-clean-up-after-commit.md` is served at `/blog/uploads-clean-up-after-commit/`. Frontmatter is validated by `src/content.config.ts`:

```yaml
---
title: "A clear headline"
description: "A one or two sentence summary for cards and search engines."
publishedAt: 2026-12-24
category: engineering # engineering | guides | security | updates
author: Loco Admin Team
image: /blog/covers/a-clear-headline.svg
imageAlt: "What the cover illustration shows."
kind: blog # blog | news — news posts also emit NewsArticle JSON-LD
---
```

- Posts are ordered by `publishedAt` (newest first) and paginated at 9 per page. Category archives paginate by the same rule.
- Reading time and word count are derived from the Markdown body at build time (200 words per minute). You do not set them in frontmatter.
- `category` drives the filter chips and category archives. Add or rename categories in `src/data/blog.ts` and the schema in `src/content.config.ts` together.
- Cover images live in `public/blog/covers/` and are regenerated by `pnpm covers`. The generator keeps its own slug/category list in `scripts/generate-blog-covers.mjs`, so add new posts there before running it (or add your own 1200×630 SVG or image to `public/blog/covers/`).
- Use root-relative links with a trailing slash in article bodies. `pnpm check:links` covers them too.
- Use fenced code blocks with a language for highlighted examples. Article prose uses the `@tailwindcss/typography` plugin (`prose` + `.blog-prose` token overrides in `global.css`).

### Search and structured data

Each article wraps its title, metadata and body in `data-pagefind-body` with a `content:blog` filter; the category is a `data-pagefind-filter="category"` value. This keeps the custom blog search on `/blog/` to blog posts (docs use their own Starlight search) while still letting Starlight's search modal find blog articles. Pagefind search is client-side and only works after a production build: run `pnpm build && pnpm preview`, not `pnpm dev`, when testing it.

JSON-LD is emitted from `src/lib/seo.ts`: the blog index carries `Blog` + `BreadcrumbList`; category and paginated archives carry `CollectionPage` + `BreadcrumbList`; every article carries `BlogPosting` + `BreadcrumbList`, and `kind: news` articles also carry `NewsArticle`. Set `SITE_URL` at build time so every `@id`, URL and image in those blocks is absolute.

## Deploying to Cloudflare Workers

The site is fully pre-rendered, so it deploys as Workers Static Assets without an Astro adapter. `wrangler.jsonc` names the Worker `loco-admin-site`, points `assets.directory` at `./dist`, and uses `404-page` for missing routes.

Set these project values in Cloudflare Workers Builds:

| Setting | Value |
| --- | --- |
| Root directory | `website` |
| Build command | `pnpm run build` (or keep `pnpm exec astro build`) |
| Deploy command | `npx wrangler deploy` |
| Build environment variable | Optional `SITE_URL` override; defaults to `https://locoadmin.rustedlabs.biz.id` |

Wrangler is pinned in `devDependencies` so the deploy does not rely on an unpinned `npx` download. Do not remove the `packages` field from `pnpm-workspace.yaml`: Wrangler's automatic setup can create an approvals-only file, which pnpm 9.10 rejects with `packages field missing or empty`. Keeping the valid workspace file and `wrangler.jsonc` prevents that auto-setup path. `assets.not_found_handling: "404-page"` maps missing URLs to Astro's generated `404.html`.

`wrangler.jsonc` also carries `vars.SITE_URL`. Wrangler runtime `vars` are not visible to `astro build`, so `astro.config.mjs` uses the same origin as its build-time fallback. Set the dashboard build variable only when you want another origin. Local dry run: `pnpm exec wrangler deploy --dry-run` (requires a prior `pnpm build`).
