#!/usr/bin/env node
// Check internal links and fragments in the built static site.
// Run after `pnpm build` (the default Astro output directory is dist/).

import { readdir, readFile, stat } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const dist = path.join(root, 'dist');
const site = 'https://loco-admin.invalid';

async function walk(dir) {
	const entries = await readdir(dir, { withFileTypes: true });
	const files = [];
	for (const entry of entries) {
		const full = path.join(dir, entry.name);
		if (entry.isDirectory()) files.push(...(await walk(full)));
		else if (entry.isFile() && entry.name.endsWith('.html')) files.push(full);
	}
	return files;
}

async function isFile(file) {
	try {
		return (await stat(file)).isFile();
	} catch {
		return false;
	}
}

async function resolveTarget(urlPath) {
	let decoded;
	try {
		decoded = decodeURIComponent(urlPath);
	} catch {
		return null;
	}
	const relative = decoded.replace(/^\/+/, '');
	const base = path.resolve(dist, relative);
	if (base !== dist && !base.startsWith(dist + path.sep)) return null;
	const candidates = [base, `${base}.html`, path.join(base, 'index.html')];
	for (const candidate of candidates) {
		if (await isFile(candidate)) return candidate;
	}
	return null;
}

if (!(await isFile(path.join(dist, 'index.html')))) {
	console.error('dist/index.html not found. Run `pnpm build` before `pnpm check:links`.');
	process.exit(1);
}

const pages = await walk(dist);
const idCache = new Map();
const problems = [];
let checked = 0;

async function idsOf(file) {
	if (!idCache.has(file)) {
		const html = await readFile(file, 'utf8');
		const ids = new Set();
		for (const match of html.matchAll(/\bid\s*=\s*(?:"([^"]*)"|'([^']*)')/g)) {
			ids.add(match[1] ?? match[2]);
		}
		idCache.set(file, ids);
	}
	return idCache.get(file);
}

for (const page of pages) {
	const html = await readFile(page, 'utf8');
	const source = path.relative(dist, page).replaceAll(path.sep, '/');
	for (const match of html.matchAll(/\b(?:href|src)\s*=\s*"([^"]*)"/g)) {
		const raw = match[1].replaceAll('&amp;', '&');
		if (!raw) continue;
		// External URLs, mailto:, data:, javascript: and protocol-relative URLs.
		if (/^(?:mailto:|tel:|data:|javascript:)/i.test(raw) || raw.startsWith('//')) continue;
		if (!/^(?:\/|\.{1,2}\/|#)/.test(raw)) continue;

		let url;
		try {
			url = new URL(raw, `${site}/${source}`);
		} catch {
			problems.push(`${source}: invalid URL \`${raw}\``);
			continue;
		}
		if (url.origin !== site) continue;
		checked += 1;

		const target = await resolveTarget(url.pathname);
		if (!target) {
			problems.push(`${source}: \`${raw}\` does not resolve to a built page or file`);
			continue;
		}
		if (url.hash) {
			const id = decodeURIComponent(url.hash.slice(1));
			const ids = await idsOf(target);
			if (!ids.has(id)) {
				problems.push(`${source}: \`${raw}\` target has no element with id \`${id}\``);
			}
		}
	}
}

if (problems.length > 0) {
	console.error(`Found ${problems.length} broken internal reference(s) across ${pages.length} pages:`);
	for (const problem of problems) console.error(`  - ${problem}`);
	process.exit(1);
}

console.log(`Link check passed: ${checked} internal references across ${pages.length} HTML files.`);
