import { getCollection, type CollectionEntry } from 'astro:content';
import {
	BLOG_CATEGORIES,
	BLOG_PAGE_SIZE,
	findBlogCategory,
	type BlogCategory,
} from '../data/blog';

export type BlogPost = CollectionEntry<'blog'>;

const WORDS_PER_MINUTE = 200;
const readingTimes = new WeakMap<object, number>();
const wordCounts = new WeakMap<object, number>();

export async function getAllPosts(): Promise<BlogPost[]> {
	const posts = await getCollection('blog');
	return [...posts].sort(
		(a, b) =>
			b.data.publishedAt.getTime() - a.data.publishedAt.getTime() ||
			a.data.title.localeCompare(b.data.title),
	);
}

export function getPostSlug(post: BlogPost): string {
	return post.id.replace(/\.(md|mdx)$/i, '');
}

export function getPostPath(post: BlogPost): string {
	return `/blog/${getPostSlug(post)}/`;
}

export function getCategoryPath(slug: string): string {
	return `/blog/category/${slug}/`;
}

export function getBlogPagePath(page: number): string {
	return page <= 1 ? '/blog/' : `/blog/page/${page}/`;
}

export function getCategoryPagePath(slug: string, page: number): string {
	return page <= 1 ? getCategoryPath(slug) : `/blog/category/${slug}/page/${page}/`;
}

export function getCategoryForPost(post: BlogPost): BlogCategory {
	const category = findBlogCategory(post.data.category);
	if (!category) throw new Error(`Unknown blog category: ${post.data.category}`);
	return category;
}

export function getCategoryPosts(posts: BlogPost[], slug: string): BlogPost[] {
	return posts.filter((post) => post.data.category === slug);
}

export function getCategoryCounts(posts: BlogPost[]): Record<string, number> {
	const counts: Record<string, number> = {};
	for (const category of BLOG_CATEGORIES) counts[category.slug] = 0;
	for (const post of posts) {
		if (post.data.category in counts) counts[post.data.category] += 1;
	}
	return counts;
}

export function getReadingStats(markdown: string): { words: number; minutes: number } {
	const text = markdown
		.replace(/```[\s\S]*?```/g, ' ')
		.replace(/`[^`]*`/g, ' ')
		.replace(/!\[[^\]]*\]\([^)]*\)/g, ' ')
		.replace(/\[([^\]]+)\]\([^)]*\)/g, '$1')
		.replace(/<[^>]+>/g, ' ')
		.replace(/https?:\/\/\S+/g, ' ');
	const words = text.match(/[A-Za-z0-9][A-Za-z0-9'’-]*/g)?.length ?? 0;
	return { words, minutes: Math.max(1, Math.ceil(words / WORDS_PER_MINUTE)) };
}

export function getWordCount(post: BlogPost): number {
	let count = wordCounts.get(post);
	if (count === undefined) {
		count = getReadingStats(post.body ?? '').words;
		wordCounts.set(post, count);
	}
	return count;
}

export function getReadingTime(post: BlogPost): number {
	let minutes = readingTimes.get(post);
	if (minutes === undefined) {
		minutes = getReadingStats(post.body ?? '').minutes;
		readingTimes.set(post, minutes);
	}
	return minutes;
}

export function formatDate(date: Date): string {
	return new Intl.DateTimeFormat('en-US', {
		month: 'short',
		day: 'numeric',
		year: 'numeric',
		timeZone: 'UTC',
	}).format(date);
}

export function getTotalPages(itemCount: number, pageSize = BLOG_PAGE_SIZE): number {
	return Math.max(1, Math.ceil(itemCount / pageSize));
}

export function getPageSlice<T>(items: T[], page: number, pageSize = BLOG_PAGE_SIZE): T[] {
	return items.slice((page - 1) * pageSize, page * pageSize);
}

export function getRelatedPosts(post: BlogPost, posts: BlogPost[], limit = 3): BlogPost[] {
	const others = posts.filter((candidate) => candidate.id !== post.id);
	const sameCategory = others.filter(
		(candidate) => candidate.data.category === post.data.category,
	);
	const rest = others.filter((candidate) => candidate.data.category !== post.data.category);
	return [...sameCategory, ...rest].slice(0, limit);
}
