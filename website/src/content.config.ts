import { defineCollection } from 'astro:content';
import { z } from 'astro/zod';
import { docsLoader } from '@astrojs/starlight/loaders';
import { docsSchema } from '@astrojs/starlight/schema';
import { glob } from 'astro/loaders';

const blog = defineCollection({
	loader: glob({ pattern: '**/*.md', base: './src/content/blog' }),
	schema: z.object({
		title: z.string().min(1).max(120),
		description: z.string().min(1).max(240),
		publishedAt: z.coerce.date(),
		updatedAt: z.coerce.date().optional(),
		category: z.enum(['engineering', 'guides', 'security', 'updates']),
		author: z.string().min(1).default('Loco Admin Team'),
		image: z.string().startsWith('/blog/covers/'),
		imageAlt: z.string().min(1),
		kind: z.enum(['blog', 'news']).default('blog'),
	}),
});

export const collections = {
	docs: defineCollection({ loader: docsLoader(), schema: docsSchema() }),
	blog,
};
