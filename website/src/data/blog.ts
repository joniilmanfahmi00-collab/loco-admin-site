export type BlogCategorySlug = 'engineering' | 'guides' | 'security' | 'updates';

export interface BlogCategory {
	slug: BlogCategorySlug;
	label: string;
	description: string;
}

export const BLOG_NAME = 'Loco Admin Blog';
export const BLOG_DESCRIPTION =
	'Release notes, engineering deep dives and practical guides for building administration panels with Loco Admin, Loco.rs and SeaORM.';
export const BLOG_PAGE_SIZE = 9;

export const BLOG_CATEGORIES: readonly BlogCategory[] = [
	{
		slug: 'engineering',
		label: 'Engineering',
		description:
			'How Loco Admin is built: query budgets, transactions, uploads and server-rendered interactions.',
	},
	{
		slug: 'guides',
		label: 'Guides',
		description:
			'Practical, copy-ready walkthroughs for modelling resources, pages and admin workflows.',
	},
	{
		slug: 'security',
		label: 'Security',
		description: 'The defaults, policies and sanitizers that keep an administration panel trustworthy.',
	},
	{
		slug: 'updates',
		label: 'Updates',
		description: 'Release notes and project news from the Loco Admin team.',
	},
];

export function findBlogCategory(slug: string): BlogCategory | undefined {
	return BLOG_CATEGORIES.find((category) => category.slug === slug);
}
