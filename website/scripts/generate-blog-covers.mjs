#!/usr/bin/env node
// Generate the twelve editorial cover illustrations for the blog.
// Run from website/: `node scripts/generate-blog-covers.mjs`

import { mkdir, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const outDir = path.join(root, 'public', 'blog', 'covers');

const covers = [
	{ slug: 'loco-admin-0-2-0-secure-by-default', category: 'updates', title: 'Loco Admin 0.2.0: secure by default' },
	{ slug: 'same-origin-guard-inside-the-panel', category: 'security', title: 'A same-origin guard inside the panel' },
	{ slug: 'bulk-delete-that-never-half-succeeds', category: 'engineering', title: 'Bulk delete that never half-succeeds' },
	{ slug: 'loco-admin-0-1-0-first-release', category: 'updates', title: 'Loco Admin 0.1.0 is on crates.io' },
	{ slug: 'rich-text-without-trusting-the-editor', category: 'security', title: 'Rich text without trusting the editor' },
	{ slug: 'keyset-exports-and-the-cost-of-counting', category: 'engineering', title: 'Keyset exports and the cost of counting' },
	{ slug: 'declare-a-seaorm-resource-with-confidence', category: 'guides', title: 'Declare a SeaORM resource with confidence' },
	{ slug: 'uploads-clean-up-after-commit', category: 'engineering', title: 'Uploads that clean up after themselves' },
	{ slug: 'panel-access-belongs-in-the-database', category: 'security', title: 'Panel access belongs in the database, not the JWT' },
	{ slug: 'scaffold-a-resource-with-admin-generate', category: 'guides', title: 'Scaffold a resource with admin:generate' },
	{ slug: 'a-custom-admin-page-without-a-spa', category: 'guides', title: 'A custom admin page without a SPA' },
	{ slug: 'the-road-ahead-after-0-2', category: 'updates', title: 'The road ahead after 0.2' },
];

const categoryLabels = {
	engineering: 'ENGINEERING',
	guides: 'GUIDES',
	security: 'SECURITY',
	updates: 'UPDATES',
};

function motif(category) {
	switch (category) {
		case 'security':
			return `
    <circle cx="934" cy="337" r="170" fill="none" stroke="#1d392c" stroke-width="2" stroke-dasharray="4 13"/>
    <circle cx="934" cy="337" r="212" fill="none" stroke="#173025" stroke-width="1"/>
    <path d="M934 182 L1070 234 V352 C1070 429 1010 486 934 511 C858 486 798 429 798 352 V234 Z" fill="#10231a" stroke="#6fd3b0" stroke-width="5" stroke-linejoin="round"/>
    <path d="M934 252 L1025 288 V356 C1025 405 986 448 934 469 C882 448 843 405 843 356 V288 Z" fill="none" stroke="#2f5f4b" stroke-width="2"/>
    <path d="M884 342 L926 384 L991 303" fill="none" stroke="#d7f36a" stroke-width="17" stroke-linecap="round" stroke-linejoin="round"/>
    <circle cx="1109" cy="232" r="9" fill="#d7f36a"/>
    <circle cx="754" cy="447" r="5" fill="#6fd3b0"/>`;
		case 'engineering':
			return `
    <g transform="translate(750 156)">
      <rect width="392" height="354" rx="26" fill="#10231a" stroke="#2b4d3b" stroke-width="3"/>
      <path d="M0 58 H392" stroke="#2b4d3b" stroke-width="2"/>
      <circle cx="31" cy="29" r="6" fill="#d7f36a"/>
      <circle cx="53" cy="29" r="6" fill="#44634f"/>
      <circle cx="75" cy="29" r="6" fill="#44634f"/>
      <rect x="27" y="84" width="176" height="46" rx="12" fill="#163326"/>
      <rect x="45" y="98" width="88" height="8" rx="4" fill="#6fd3b0"/>
      <rect x="45" y="112" width="130" height="6" rx="3" fill="#2f5f4b"/>
      <g fill="none" stroke="#d7f36a" stroke-width="8" stroke-linecap="round" stroke-linejoin="round">
        <path d="M61 218 L29 250 L61 282"/>
        <path d="M127 218 L159 250 L127 282"/>
        <path d="M105 207 L84 294"/>
      </g>
      <rect x="205" y="211" width="150" height="15" rx="7.5" fill="#6fd3b0" opacity=".82"/>
      <rect x="205" y="244" width="112" height="15" rx="7.5" fill="#2f6b53"/>
      <rect x="205" y="277" width="134" height="15" rx="7.5" fill="#2f6b53"/>
      <circle cx="354" cy="300" r="4" fill="#d7f36a"/>
    </g>`;
		case 'guides':
			return `
    <g transform="translate(748 160)">
      <rect x="84" y="54" width="326" height="316" rx="26" fill="#0f2a20" stroke="#275242" stroke-width="2"/>
      <rect x="42" y="27" width="326" height="316" rx="26" fill="#112a20" stroke="#2b5b46" stroke-width="2"/>
      <rect x="0" y="0" width="326" height="316" rx="26" fill="#0f1d16" stroke="#2b4d3b" stroke-width="3"/>
      <rect x="108" y="56" width="30" height="30" rx="9" fill="#d7f36a"/>
      <text x="123" y="77" text-anchor="middle" font-family="ui-monospace, SFMono-Regular, Consolas, monospace" font-size="17" font-weight="700" fill="#172622">1</text>
      <rect x="153" y="60" width="139" height="12" rx="6" fill="#6fd3b0"/>
      <rect x="153" y="80" width="86" height="7" rx="3.5" fill="#2f5f4b"/>
      <path d="M30 128 H266" stroke="#234434" stroke-width="2"/>
      <rect x="30" y="153" width="232" height="11" rx="5.5" fill="#2a5542"/>
      <rect x="30" y="180" width="180" height="11" rx="5.5" fill="#2a5542"/>
      <rect x="30" y="207" width="212" height="11" rx="5.5" fill="#2a5542"/>
      <rect x="30" y="234" width="130" height="11" rx="5.5" fill="#2a5542"/>
      <path d="M232 264 H282 M264 246 L282 264 L264 282" fill="none" stroke="#d7f36a" stroke-width="7" stroke-linecap="round" stroke-linejoin="round"/>
      <circle cx="376" cy="90" r="43" fill="#167a5b"/>
      <path d="M358 90 H394 M379 73 L396 90 L379 107" fill="none" stroke="#d7f36a" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/>
    </g>`;
		default:
			return `
    <g transform="translate(784 148)">
      <rect x="35" y="18" width="302" height="332" rx="34" fill="#10231a" stroke="#2b4d3b" stroke-width="3"/>
      <circle cx="186" cy="152" r="88" fill="#12382a" stroke="#d7f36a" stroke-width="3"/>
      <path d="M186 96 V199 M137 150 L186 101 L235 150" fill="none" stroke="#d7f36a" stroke-width="14" stroke-linecap="round" stroke-linejoin="round"/>
      <rect x="113" y="273" width="146" height="13" rx="6.5" fill="#6fd3b0" opacity=".85"/>
      <rect x="145" y="300" width="82" height="8" rx="4" fill="#2f5f4b"/>
      <path d="M14 72 L27 86 M351 234 L364 248 M344 58 L356 71" stroke="#6fd3b0" stroke-width="3" stroke-linecap="round"/>
      <path d="M26 302 L19 316 L33 312 L39 325 L44 311 Z" fill="#d7f36a"/>
      <circle cx="20" cy="191" r="5" fill="#6fd3b0"/>
      <circle cx="347" cy="141" r="7" fill="#d7f36a"/>
    </g>`;
	}
}

function coverSvg(cover, position) {
	const number = String(position + 1).padStart(2, '0');
	return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 630" role="img" aria-label="${cover.title}">
  <title>${cover.title}</title>
  <defs>
    <pattern id="grid" width="40" height="40" patternUnits="userSpaceOnUse">
      <path d="M40 0H0V40" fill="none" stroke="#1b2f24" stroke-width="1"/>
    </pattern>
    <radialGradient id="glow" cx="79%" cy="28%" r="70%">
      <stop offset="0" stop-color="#167a5b" stop-opacity=".56"/>
      <stop offset=".62" stop-color="#167a5b" stop-opacity=".08"/>
      <stop offset="1" stop-color="#167a5b" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="warm" cx="14%" cy="92%" r="52%">
      <stop offset="0" stop-color="#d7f36a" stop-opacity=".14"/>
      <stop offset="1" stop-color="#d7f36a" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <rect width="1200" height="630" fill="#0b1510"/>
  <rect width="1200" height="630" fill="url(#glow)"/>
  <rect width="1200" height="630" fill="url(#warm)"/>
  <rect width="1200" height="630" fill="url(#grid)" opacity=".55"/>
  <g opacity=".72">
    <path d="M-20 574 C310 522 702 632 1220 552" fill="none" stroke="#1f3a2c" stroke-width="2"/>
    <path d="M-20 590 C310 538 702 648 1220 568" fill="none" stroke="#1f3a2c" stroke-width="2"/>
    <path d="M58 562 l-7 26 M128 550 l-7 26 M198 540 l-7 26 M268 533 l-7 26 M338 531 l-7 26 M408 533 l-7 26 M478 543 l-7 26 M548 557 l-7 26 M618 576 l-7 26 M688 594 l-7 26 M758 608 l-7 26 M828 615 l-7 26 M898 615 l-7 26 M968 608 l-7 26 M1038 593 l-7 26 M1108 578 l-7 26" stroke="#1f3a2c" stroke-width="2"/>
  </g>
  <text x="797" y="470" font-family="ui-sans-serif, system-ui, 'Segoe UI', sans-serif" font-size="310" font-weight="700" letter-spacing="-.06em" fill="#12261d">${number}</text>
  ${motif(cover.category)}
  <g transform="translate(68 58)">
    <rect width="46" height="46" rx="13" fill="#167a5b"/>
    <rect x="12" y="11" width="22" height="17" rx="5" fill="#eaf3ec"/>
    <rect x="16" y="15" width="8" height="5" rx="1.5" fill="#167a5b"/>
    <circle cx="17" cy="30" r="3.5" fill="#d7f36a"/>
    <circle cx="29" cy="30" r="3.5" fill="#d7f36a"/>
    <text x="63" y="21" font-family="'IBM Plex Sans', ui-sans-serif, system-ui, 'Segoe UI', sans-serif" font-size="20" font-weight="700" letter-spacing=".01em" fill="#eaf3ec">Loco Admin</text>
    <text x="63" y="41" font-family="ui-monospace, SFMono-Regular, Consolas, monospace" font-size="11" letter-spacing=".2em" fill="#93a99b">FIELD NOTES</text>
  </g>
  <text x="1132" y="92" text-anchor="end" font-family="ui-monospace, SFMono-Regular, Consolas, monospace" font-size="13" letter-spacing=".14em" fill="#93a99b">NO. ${number} / 12</text>
  <g transform="translate(70 520)">
    <rect width="${categoryLabels[cover.category].length * 10.5 + 42}" height="38" rx="19" fill="#10231a" stroke="#2b4d3b" stroke-width="1.5"/>
    <text x="20" y="25" font-family="ui-monospace, SFMono-Regular, Consolas, monospace" font-size="14" letter-spacing=".14em" fill="#d7f36a">${categoryLabels[cover.category]}</text>
  </g>
  <text x="1132" y="548" text-anchor="end" font-family="ui-monospace, SFMono-Regular, Consolas, monospace" font-size="13" letter-spacing=".16em" fill="#6f8878">LOCOADMIN / JOURNAL</text>
  <rect x="68" y="480" width="36" height="4" rx="2" fill="#d7f36a"/>
</svg>
`;
}

await mkdir(outDir, { recursive: true });
for (const [position, cover] of covers.entries()) {
	await writeFile(path.join(outDir, `${cover.slug}.svg`), coverSvg(cover, position), 'utf8');
}
console.log(`Wrote ${covers.length} blog covers to ${path.relative(root, outDir)}`);
