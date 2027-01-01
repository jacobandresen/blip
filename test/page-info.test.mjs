// Each page tells search engines what it is (tools/make_page_info.mjs): its own title and description, a canonical
// address, structured data that parses, a heading, and a place in the sitemap.
import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { GAME_SLUGS } from './lib/games.mjs';
import { SITE, WEB_DIR } from '../tools/lib/page_info.mjs';

const page = (p) => readFileSync(path.join(WEB_DIR, p), 'utf8');
const meta = (html, name) => (html.match(new RegExp(`<meta (?:name|property)="${name}" content="([^"]*)"`)) || [])[1];

test('every game page has its own title, description, canonical address and structured data', () => {
  const titles = new Set(), descriptions = new Set();
  for (const slug of GAME_SLUGS) {
    const html = page(`${slug}/index.html`);
    const title = html.match(/<title>([^<]*)<\/title>/)[1];
    const description = meta(html, 'description');
    assert.ok(title.length <= 70 && !titles.has(title), `${slug}: a short title of its own: ${title}`);
    assert.ok(description && description.length >= 70 && description.length <= 160 && !descriptions.has(description),
      `${slug}: a description of its own, 70-160 characters`);
    titles.add(title); descriptions.add(description);
    assert.match(html, new RegExp(`<link rel="canonical" href="${SITE}${slug}/">`));
    assert.equal(meta(html, 'og:image'), `${SITE}${slug}/share.jpg`);
    assert.ok(existsSync(path.join(WEB_DIR, slug, 'share.jpg')), `${slug}: its share picture (tools/make_share_images.mjs)`);
    const data = [...html.matchAll(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/g)].map((m) => JSON.parse(m[1]));
    assert.deepEqual(data.map((d) => d['@type']), ['VideoGame', 'BreadcrumbList'], slug);
    assert.equal(data[0].offers.price, '0');
    assert.equal((html.match(/<h1>/g) || []).length, 1, `${slug}: one heading`);
    for (const other of GAME_SLUGS.filter((s) => s !== slug)) assert.ok(html.includes(`href="../${other}/"`), `${slug} links to ${other}`);
  }
});

test('the arcade lists and links every game, and the sitemap has every page', () => {
  const html = page('index.html');
  const list = [...html.matchAll(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/g)].map((m) => JSON.parse(m[1]))
    .find((d) => d['@type'] === 'ItemList');
  assert.deepEqual(list.itemListElement.map((i) => i.url), GAME_SLUGS.map((s) => `${SITE}${s}/`));
  for (const slug of GAME_SLUGS) assert.ok(html.includes(`href="${slug}/"`), `the arcade links to ${slug}`);
  const sitemap = page('sitemap.xml');
  for (const url of [SITE, `${SITE}games/`, `${SITE}ai/`, `${SITE}martial-arts/`, ...GAME_SLUGS.flatMap((s) => [`${SITE}${s}/`, `${SITE}games/${s}/`])]) {
    assert.ok(sitemap.includes(`<loc>${url}</loc>`), url);
  }
  const guide = page('games/index.html');
  assert.match(guide, new RegExp(`<link rel="canonical" href="${SITE}games/">`));
  assert.ok(html.includes('id="docs-link" href="games/index.html"'), 'arcade links visibly to documentation overview');
  const assertLocalLinksResolve = (relFile) => {
    const doc = page(relFile);
    const baseDir = path.dirname(path.join(WEB_DIR, relFile));
    for (const [, raw] of doc.matchAll(/<(?:a|link|img)[^>]+(?:href|src)="([^"]+)"/g)) {
      if (raw.startsWith('http') || raw.startsWith('#') || raw.startsWith('data:') || raw.startsWith('mailto:')) continue;
      const clean = raw.split(/[?#]/)[0];
      assert.ok(!clean.endsWith('/'), `${relFile}: ${raw} should point to an actual file, not a directory`);
      assert.ok(existsSync(path.resolve(baseDir, clean)), `${relFile}: local target ${raw} does not exist`);
    }
  };
  assertLocalLinksResolve('games/index.html');
  for (const slug of GAME_SLUGS) {
    assert.ok(guide.includes(`href="../${slug}/index.html"`), `the games guide links to ${slug}`);
    const landing = page(`games/${slug}/index.html`);
    assertLocalLinksResolve(`games/${slug}/index.html`);
    assert.match(landing, new RegExp(`<link rel="canonical" href="${SITE}games/${slug}/">`));
    assert.ok(landing.includes(`href="../../${slug}/index.html"`), `${slug} landing links to playable cabinet`);
    assert.ok(/no commercial gain|never for profit/i.test(landing), `${slug} landing notes non-commercial tribute`);
    assert.ok(landing.includes('Where the Genre Came From'), `${slug} landing includes arcade origin story`);
    assert.ok(landing.includes('ENGINE &amp; ALGORITHMS') && landing.includes('PLAYTEST BOT &amp; FUN CI'), `${slug} landing details AI implementation`);
    assert.ok(landing.includes('PRO TIPS &amp; SCORING SECRETS') && landing.includes('data-copy='), `${slug} landing includes pro tips and share controls`);
    assert.ok(landing.includes(`../../${slug}/shot-1.png`) && landing.includes(`../../${slug}/shot-2.png`) && landing.includes(`../../${slug}/shot-3.png`),
      `${slug} landing renders 3+ gameplay gallery screenshots`);
    if (slug === 'brawler') {
      assert.ok(landing.includes('CMU Graphics Lab') && landing.includes('Subject 135') && landing.includes('One-Inch Punch'), 'brawler landing includes martial arts & mocap dossier');
    }
    const ld = [...landing.matchAll(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/g)].map((m) => JSON.parse(m[1]));
    assert.deepEqual(ld.map((d) => d['@type']), ['VideoGame', 'FAQPage', 'BreadcrumbList'], `${slug} landing JSON-LD`);
    assert.ok(Array.isArray(ld[0].screenshot) && ld[0].screenshot.length >= 4, `${slug} VideoGame JSON-LD lists 4 screenshots`);
  }
  const ai = page('ai/index.html');
  assertLocalLinksResolve('ai/index.html');
  assert.match(ai, new RegExp(`<link rel="canonical" href="${SITE}ai/">`));
  assert.ok(ai.includes('https://github.com/jacobandresen/blip-ai'), 'AI page links to blip-ai repo');
  assert.ok(ai.includes('ai_map_flood') && ai.includes('ai_floors') && ai.includes('ai_share') && ai.includes('ai_steer') && ai.includes('ai_learn'),
    'AI page includes concrete blip-ai walkthroughs');
  const martial = page('martial-arts/index.html');
  assertLocalLinksResolve('martial-arts/index.html');
  assert.match(martial, new RegExp(`<link rel="canonical" href="${SITE}martial-arts/">`));
  assert.ok(martial.includes('Shotokan Karate') && martial.includes('Jeet Kune Do') && martial.includes('Muay Thai') && martial.includes('Pankration'),
    'Martial arts page covers Brawler fighting styles with external references');
});

test('every public page passes strict SEO audit (unique titles, complete descriptions, robots, OG, H1, alt text)', () => {
  const pages = [
    ['index.html', SITE],
    ['games/index.html', `${SITE}games/`],
    ['ai/index.html', `${SITE}ai/`],
    ['martial-arts/index.html', `${SITE}martial-arts/`],
    ...GAME_SLUGS.flatMap((s) => [[`${s}/index.html`, `${SITE}${s}/`], [`games/${s}/index.html`, `${SITE}games/${s}/`]]),
  ];
  const titles = new Set(), descs = new Set();
  const sitemap = page('sitemap.xml');
  for (const [rel, canonical] of pages) {
    const doc = page(rel);
    const title = (doc.match(/<title>([^<]*)<\/title>/) || [])[1] || '';
    const desc = meta(doc, 'description') || '';
    assert.ok(title.length >= 20 && title.length <= 70 && !titles.has(title), `${rel}: unique title <= 70 chars (${title.length}): ${title}`);
    assert.ok(desc.length >= 110 && desc.length <= 160 && !descs.has(desc), `${rel}: unique description 110-160 chars (${desc.length}): ${desc}`);
    assert.match(desc, /[.!?]$/, `${rel}: description must end cleanly, not truncated: ${desc}`);
    titles.add(title); descs.add(desc);
    assert.equal(meta(doc, 'robots'), 'index,follow,max-image-preview:large', `${rel}: robots meta`);
    assert.ok(doc.includes(`<link rel="canonical" href="${canonical}">`), `${rel}: canonical`);
    assert.equal(meta(doc, 'og:url'), canonical, `${rel}: og:url matches canonical`);
    assert.ok(meta(doc, 'og:image') && meta(doc, 'og:image:alt') && meta(doc, 'twitter:image:alt'), `${rel}: OG & Twitter image + alt`);
    assert.equal((doc.match(/<h1[\s>]/g) || []).length, 1, `${rel}: exactly one h1`);
    assert.ok(sitemap.includes(`<loc>${canonical}</loc>`), `${rel}: present in sitemap.xml`);
    for (const m of doc.matchAll(/<img\b[^>]*>/g)) {
      if (m[0].includes('blip-logo-mark')) continue;
      assert.match(m[0], /\balt="[^"]+"/, `${rel}: img missing non-empty alt: ${m[0]}`);
    }
  }
});
