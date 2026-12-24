// @ts-check
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import tailwindcss from '@tailwindcss/vite';

// SITE_URL overrides the production origin used for absolute canonical,
// Open Graph, JSON-LD and sitemap URLs. The default matches the Worker domain;
// Wrangler's runtime vars are not available during the Astro build.
const site = process.env.SITE_URL ?? 'https://locoadmin.rustedlabs.biz.id';

// Astro 7 builds through Vite 8 (Rolldown). Tailwind CSS is compiled as a
// Vite plugin for both the landing page and the Starlight docs theme.
export default defineConfig({
	site,
	vite: {
		plugins: [tailwindcss()],
	},
	integrations: [
		starlight({
			title: 'Loco Admin',
			description:
				'A batteries-included administration framework for Loco.rs applications. Server-rendered HTML with HTMX, Alpine.js and Tailwind CSS.',
			logo: {
				src: './src/assets/brand/logo.webp',
				alt: 'Loco Admin',
			},
			favicon: '/favicon.png',
			customCss: ['./src/styles/custom.css'],
			social: [
				{
					icon: 'github',
					label: 'GitHub',
					href: 'https://github.com/loco-admin/loco-admin',
				},
			],
			editLink: {
				baseUrl: 'https://github.com/loco-admin/loco-admin/edit/main/website/',
			},
			head: [
				{
					tag: 'link',
					attrs: {
						rel: 'preload',
						href: '/fonts/ibm-plex-sans.woff2',
						as: 'font',
						type: 'font/woff2',
						crossorigin: 'anonymous',
					},
				},
				{ tag: 'meta', attrs: { name: 'theme-color', content: '#167A5B' } },
			],
			sidebar: [
				{
					label: 'Start here',
					items: [
						{ label: 'Introduction', slug: 'getting-started/introduction' },
						{ label: 'Installation', slug: 'getting-started/installation' },
						{ label: 'Quickstart', slug: 'getting-started/quickstart' },
						{ label: 'Core concepts', slug: 'getting-started/concepts' },
					],
				},
				{
					label: 'Guides',
					items: [
						{ label: 'Panels & navigation', slug: 'guides/panels-and-navigation' },
						{ label: 'Login & panel access', slug: 'guides/authentication-and-access' },
						{ label: 'Resources', slug: 'guides/resources' },
						{ label: 'Forms & fields', slug: 'guides/forms-and-fields' },
						{ label: 'Relations', slug: 'guides/relations' },
						{ label: 'Pages & widgets', slug: 'guides/pages-and-widgets' },
						{ label: 'Rich text', slug: 'guides/rich-text' },
						{ label: 'File uploads', slug: 'guides/file-uploads' },
						{ label: 'Auditing', slug: 'guides/auditing' },
						{ label: 'CLI generator', slug: 'guides/cli-generator' },
						{ label: 'Theming', slug: 'guides/theming' },
					],
				},
				{
					label: 'Reference',
					items: [
						{ label: 'Configuration', slug: 'reference/configuration' },
						{ label: 'Upgrading from 0.1', slug: 'reference/upgrading' },
						{
							label: 'API reference',
							link: 'https://docs.rs/loco-admin',
							attrs: { target: '_blank' },
						},
						{
							label: 'Changelog',
							link: 'https://github.com/loco-admin/loco-admin/blob/main/CHANGELOG.md',
							attrs: { target: '_blank' },
						},
						{
							label: 'Roadmap',
							link: 'https://github.com/loco-admin/loco-admin/blob/main/docs/14-roadmap.md',
							attrs: { target: '_blank' },
						},
					],
				},
				{ label: 'Blog', link: '/blog/' },
			],
		}),
	],
});
