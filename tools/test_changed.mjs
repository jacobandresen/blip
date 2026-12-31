// Runs the tests that the changes since origin/main (committed or not) can break, and says why each one runs.
// The whole set (npm run test:all) still belongs before a push.
//
//   node tools/test_changed.mjs [--list] [--since <commit>]     (npm run test:changed)
//
// --list only prints the plan. Needs cargo and Chromium; on Linux, xvfb-run or a desktop display for the bots.

import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { GAMES, GAME_SLUGS } from '../test/lib/games.mjs';
import { run } from '../test/lib/run.mjs';
import { SUITES } from '../test/run-web.mjs';
import { takeFlag, takeOption } from './lib/args.mjs';
import { changedBetween, specVersion, testOnly } from './lib/changes.mjs';

const ARCADE = ['iphone14-room', 'cabinet', 'attract', 'arcade-room', 'kiosk-room', 'machine-identity', 'machine-launch', 'aisle-perf', 'topbar-layout'];
const GAME_PAGE = ['touch', 'phone', 'controls', 'touch-controls', 'cabinet', 'home', 'machine-identity', 'machine-launch', 'topbar-layout', 'shell', 'kiosk-room'];
/** Which browser suites a file under web/ can break; one not named here can break them all. 'net' is the two-device suite. */
const BROWSER = [
  [/^web\/(index\.html|arcade\.(css|js)|aisle\.js|room\.js|marquee\.svg)$/, ARCADE],
  [/^web\/home\./, ['home', 'kiosk-room', 'topbar-layout']],
  [/^web\/(friend\.js|lobby\.html)$/, ['net', 'shell', 'topbar-layout']],
  [/^web\/(game\.(html|js)|controller\.js)$/, [...GAME_PAGE, 'net']],
  [/^web\/machine-deck\.html$/, ARCADE],
  [/^web\/[^/]+\/attract\.webp$/, ['attract']],
  [/^web\/(wifi\.html|sitemap\.xml|.*\.(png|jpg|ico|json))$/, []],
];

/** The rule runner: with nothing but another release of blip-spec named in it, only the games whose spec changed are played. */
const RUNNER = 'crates/blip/src/spec.rs';

/**
 * The tests that `files` (paths from the root) can break, as sets of names: the crates whose tests run (`rust`; '*' is every
 * one), the games whose rules alone are played (`rules`), the browser suites (`web`) and the games the bots play (`games`).
 * `respecced`: the games whose spec changed, when that is all that changed in the runner.
 */
export function plan(files, respecced = null) {
  const rust = new Set(), rules = new Set(), web = new Set(), games = new Set(), pair = new Set();
  for (const file of files) {
    const crate = /^crates\/([^/]+)\//.exec(file)?.[1];
    if (file === RUNNER) { rust.add('blip'); (respecced ?? GAME_SLUGS).forEach((g) => rules.add(g)); }
    else if (testOnly(file)) rust.add(crate === 'blip' ? '*' : crate);
    else if (GAME_SLUGS.includes(crate)) {
      rust.add(crate);
      games.add(crate);
      // The bot is not in a match of two people.
      if (!file.endsWith('/bot.rs')) pair.add(crate);
    }
    else if (crate || /^(Cargo\.|rust-toolchain)/.test(file)) { rust.add('*'); GAME_SLUGS.forEach((g) => { games.add(g); pair.add(g); }); }
    else if (/^test\/lib\//.test(file)) SUITES.forEach((s) => web.add(s));
    else if (/^test\/net-match\.mjs$/.test(file)) web.add('net');
    else if (/^test\/[^/]+\.mjs$/.test(file)) { const suite = path.basename(file, '.mjs'); if (SUITES.includes(suite)) web.add(suite); }
    // The built game follows from its crate, its page from game.html, and sw.js from everything.
    else if (/^web\//.test(file) && !/^web\/(sw\.js|[^/]+\/(index\.(html|wasm)|music\/.*))$/.test(file)) {
      (BROWSER.find(([pattern]) => pattern.test(file))?.[1] ?? SUITES).forEach((s) => web.add(s));
    }
  }
  if (GAMES.some((g) => g.net && pair.has(g.slug))) web.add('net');
  // All of a crate's tests hold its rules too.
  for (const g of rules) if (rust.has('*') || rust.has(g)) rules.delete(g);
  return { rust, rules, web, games };
}

const ROOT = fileURLToPath(new URL('../', import.meta.url));
const git = (...args) => execFileSync('git', args, { cwd: ROOT, encoding: 'utf8', maxBuffer: 1 << 28, stdio: ['ignore', 'pipe', 'ignore'] });

/** The files that differ from `since`, leaving out those where only a link's ?v= moved. */
function changedFiles(since) {
  const files = [git('diff', '--name-only', since), git('ls-files', '--others', '--exclude-standard')].join('\n').split('\n').filter(Boolean);
  const bare = (text) => text.replace(/\?v=\d+/g, '');
  return files.filter((file) => {
    if (!/^web\/.*\.(html|js|css)$/.test(file)) return true;
    try { return bare(git('show', `${since}:${file}`)) !== bare(readFileSync(path.join(ROOT, file), 'utf8')); } catch { return true; }
  });
}

/** The games whose spec changed since, when another release is all that is new in the rule runner; or null. */
function respecced(since) {
  try {
    const was = git('show', `${since}:${RUNNER}`), now = readFileSync(path.join(ROOT, RUNNER), 'utf8'), [from, to] = [was, now].map(specVersion);
    return from !== to && was.replace(from, to) === now ? changedBetween(ROOT, from, to) : null;
  } catch { return null; }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const args = process.argv.slice(2), list = takeFlag(args, '--list');
  const since = takeOption(args, '--since', null) ?? git('merge-base', 'HEAD', 'origin/main').trim();
  const { rust, rules, web, games } = plan(changedFiles(since), respecced(since));
  const node = process.execPath, steps = [['npm', ['test']]];
  if (rust.size) steps.push(['cargo', ['test', '--profile', 'fast', ...(rust.has('*') ? ['--workspace'] : [...rust].flatMap((c) => ['-p', c]))]]);
  if (rules.size) steps.push(['cargo', ['test', '--profile', 'fast', ...[...rules].flatMap((c) => ['-p', c]), 'keeps_the_rules']]);
  if (web.size) steps.push([node, ['test/run-web.mjs', ...web]]);
  if (games.size) steps.push([node, ['--test', '--test-concurrency=1', 'test/playthroughs.mjs'], { BLIP_PLAYTHROUGH_GAME: [...games].join() }]);
  const failed = [];
  for (const [command, commandArgs, env = {}] of steps) {
    const line = [...Object.entries(env).map(([k, v]) => `${k}=${v}`), path.basename(command), ...commandArgs].join(' ');
    console.log(`${list ? '' : '\n'}${line}`);
    if (!list && await run(command, commandArgs, { env: { ...process.env, ...env } })) failed.push(line);
  }
  if (!list) console.log(failed.length ? `\nFailed:\n${failed.join('\n')}` : '\nEverything the changes can break passes.');
  process.exitCode = failed.length ? 1 : 0;
}
