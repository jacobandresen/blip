// Bump the cache versions for what changed under web/ since main as published:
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
// (Not since the last commit: a file committed before its bump would never get one.)
const base = (() => { try { return git('merge-base', 'HEAD', 'origin/main').trim(); } catch { return 'HEAD'; } })();
const committed = (file) => { try { return execFileSync('git', ['show', `${base}:${file}`], { cwd: root, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }); } catch { return ''; } };

const changed = [git('diff', '--name-only', base, '--', 'web'), git('ls-files', '--others', '--exclude-standard', '--', 'web')].join('\n').split('\n')
  .filter((file) => file && !file.endsWith('/sw.js'));
if (!changed.length) { console.log('nothing under web/ has changed'); process.exit(0); }

// The pages and scripts that link assets; per-game pages are generated, so they are left to npm run build:web.
const linkers = readdirSync(web).filter((name) => /\.(html|js|css)$/.test(name)).map((name) => path.join('web', name));
const names = [...new Set(changed.map((file) => path.basename(file)))];

const published = linkers.map(committed).join('\n');

let bumped = 0;
const texts = new Map(linkers.map((file) => [file, readFileSync(path.join(root, file), 'utf8')]));
for (const name of names) {
  // Only this file's own name: a name inside a longer one is another file.
  const link = new RegExp(`((?<![\\w-])${name.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}\\?v=)(\\d+)`, 'g');
  const old = [...published.matchAll(link)].map((m) => Number(m[2]));
  // One past the highest published; a link main does not have yet, or bumped before, is left as it is.
  for (const [file, text] of texts) {
    texts.set(file, text.replace(link, (whole, prefix, version) => {
      if (!old.includes(Number(version))) return whole;
      bumped++;
      return prefix + (Math.max(...old) + 1);
    }));
  }
}
for (const [file, text] of texts) {
  const full = path.join(root, file);
  if (text !== readFileSync(full, 'utf8')) { writeFileSync(full, text); console.log(`bumped links in ${file}`); }
}

const { writeSw } = await import('./make_sw.mjs');
writeSw();
console.log(`${bumped} links bumped for ${names.length} changed files; run npm run build:web to copy game.html to the game pages`);
