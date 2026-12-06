// Bump the cache versions for what changed under web/ since the last commit:
// the `?v=` of every changed file where a page or script links it, and the
// service worker's CACHE once. Running it again bumps nothing new.
//
//   node tools/bump_web_versions.mjs
//
// Needs git. Per-game pages are copied from web/game.html, so run
// `npm run build:web` afterwards to carry game.html's versions to them.

import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const web = path.join(root, 'web');
const git = (...args) => execFileSync('git', args, { cwd: root, encoding: 'utf8' });
const committed = (file) => { try { return git('show', `HEAD:${file}`); } catch { return ''; } };

const changed = git('status', '--porcelain', '--', 'web').split('\n').filter(Boolean)
  .map((line) => line.slice(3).split(' -> ').pop())
  .filter((file) => !file.endsWith('/sw.js'));
if (!changed.length) { console.log('nothing under web/ has changed'); process.exit(0); }

// The pages and scripts that link assets; per-game pages are generated, so they are left to npm run build:web.
const linkers = readdirSync(web).filter((name) => /\.(html|js|css)$/.test(name)).map((name) => path.join('web', name));
const names = [...new Set(changed.map((file) => path.basename(file)))];

let bumped = 0;
for (const file of linkers) {
  const full = path.join(root, file);
  const before = committed(file), now = readFileSync(full, 'utf8');
  let text = now;
  for (const name of names) {
    // Only this file's own name: icon-192.png must not bump guide-icon-192.png.
    const pattern = new RegExp(`((?<![\\w-])${name.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}\\?v=)(\\d+)`, 'g');
    text = text.replace(pattern, (whole, prefix, version) => {
      // Bump a link only while it still carries its committed version.
      const old = before.match(new RegExp(`${prefix.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}(\\d+)`));
      if (old && old[1] !== version) return whole;
      bumped++;
      return prefix + (Number(version) + 1);
    });
  }
  if (text !== now) { writeFileSync(full, text); console.log(`bumped links in ${file}`); }
}

const sw = path.join(web, 'sw.js'), swText = readFileSync(sw, 'utf8');
const cache = /var CACHE = "blip-v(\d+)";/;
const found = swText.match(cache);
if (!found) throw new Error(`web/sw.js has no line like ${cache}: bump its cache by hand`);
const [, current] = found, [, last] = committed('web/sw.js').match(cache) || [, current];
if (current === last) {
  writeFileSync(sw, swText.replace(cache, `var CACHE = "blip-v${Number(current) + 1}";`));
  console.log(`service worker cache blip-v${Number(current) + 1}`);
}
console.log(`${bumped} links bumped for ${names.length} changed files; run npm run build:web to copy game.html to the game pages`);
