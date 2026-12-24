import { BLOG_DESCRIPTION, BLOG_NAME } from '../data/blog';
import {
	getCategoryForPost,
	getPostPath,
	getReadingTime,
	getWordCount,
	type BlogPost,
} from './blog';

export interface BreadcrumbItem {
	label: string;
	href: string;
}

export type JsonLd = Record<string, unknown>;

export function absoluteUrl(path: string, site?: URL): string {
	return site ? new URL(path, site).href : path;
}

export function serializeJsonLd(value: unknown): string {
	return JSON.stringify(value).replace(/</g, '\\u003c');
}

export function publisher(site?: URL): JsonLd {
	return {
		'@type': 'Organization',
		name: 'Loco Admin',
		url: absoluteUrl('/', site),
		logo: {
			'@type': 'ImageObject',
			url: absoluteUrl('/favicon.png', site),
		},
	};
}

export function breadcrumbSchema(items: BreadcrumbItem[], site?: URL): JsonLd {
	return {
		'@context': 'https://schema.org',
		'@type': 'BreadcrumbList',
		itemListElement: items.map((item, index) => ({
			'@type': 'ListItem',
			position: index + 1,
			name: item.label,
			item: absoluteUrl(item.href, site),
		})),
	};
}

export function blogSchema(posts: BlogPost[], site?: URL): JsonLd {
	return {
		'@context': 'https://schema.org',
		'@type': 'Blog',
		'@id': absoluteUrl('/blog/#blog', site),
		name: BLOG_NAME,
		description: BLOG_DESCRIPTION,
		url: absoluteUrl('/blog/', site),
		inLanguage: 'en',
		publisher: publisher(site),
		blogPost: posts.map((post) => ({
			'@type': 'BlogPosting',
			headline: post.data.title,
			url: absoluteUrl(getPostPath(post), site),
			datePublished: post.data.publishedAt.toISOString(),
			author: {
				'@type': 'Organization',
				name: post.data.author,
			},
		})),
	};
}

export function collectionPageSchema(
	posts: BlogPost[],
	options: { name: string; description: string; url: string },
	site?: URL,
): JsonLd {
	return {
		'@context': 'https://schema.org',
		'@type': 'CollectionPage',
		name: options.name,
		description: options.description,
		url: absoluteUrl(options.url, site),
		inLanguage: 'en',
		isPartOf: { '@id': absoluteUrl('/blog/#blog', site) },
		mainEntity: {
			'@type': 'ItemList',
			numberOfItems: posts.length,
			itemListElement: posts.map((post, index) => ({
				'@type': 'ListItem',
				position: index + 1,
				url: absoluteUrl(getPostPath(post), site),
				name: post.data.title,
			})),
		},
	};
}

function articleBase(post: BlogPost, site?: URL): JsonLd {
	const category = getCategoryForPost(post);
	const url = absoluteUrl(getPostPath(post), site);
	return {
		'@context': 'https://schema.org',
		headline: post.data.title,
		description: post.data.description,
		image: [absoluteUrl(post.data.image, site)],
		datePublished: post.data.publishedAt.toISOString(),
		dateModified: (post.data.updatedAt ?? post.data.publishedAt).toISOString(),
		author: {
			'@type': 'Organization',
			name: post.data.author,
		},
		publisher: publisher(site),
		mainEntityOfPage: {
			'@type': 'WebPage',
			'@id': url,
		},
		url,
		articleSection: category.label,
		timeRequired: `PT${getReadingTime(post)}M`,
		wordCount: getWordCount(post),
		inLanguage: 'en',
		isPartOf: { '@id': absoluteUrl('/blog/#blog', site) },
	};
}

export function blogPostingSchema(post: BlogPost, site?: URL): JsonLd {
	return { '@type': 'BlogPosting', ...articleBase(post, site) };
}

export function newsArticleSchema(post: BlogPost, site?: URL): JsonLd {
	return { '@type': 'NewsArticle', ...articleBase(post, site) };
}
