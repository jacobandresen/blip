// Which tests a change asks for (tools/test_changed.mjs).

import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { changedSpecs, testOnly } from '../tools/lib/changes.mjs';
import { plan } from '../tools/test_changed.mjs';
import { GAME_SLUGS } from './lib/games.mjs';
import { SUITES } from './run-web.mjs';

const sorted = (set) => [...set].sort();

test('a change runs the tests it can break, and a file nobody has placed runs every browser suite', () => {
  assert.deepEqual(Object.values(plan(['README.md', 'web/sw.js'])).map((s) => s.size), [0, 0, 0, 0]);
  const game = plan(['crates/bouncer/src/main.rs', 'web/bouncer/index.wasm']);
  assert.deepEqual([sorted(game.rust), sorted(game.games), sorted(game.web)], [['bouncer'], ['bouncer'], []]);
  assert.deepEqual(sorted(plan(['crates/rally/src/main.rs']).web), ['net'], 'a two-device game pairs');
  assert.equal(plan(['crates/blip/src/ctx.rs']).games.size, GAME_SLUGS.length, 'shared code plays every game');
  assert.ok(!plan(['web/home.css']).web.has('net'));
  for (const file of ['web/blip.css', 'web/something_new.js']) assert.deepEqual(sorted(plan([file]).web), sorted(SUITES), file);
});

test('a file that is only in tests runs only tests', () => {
  const own = plan(['crates/kubo/src/spec.rs', 'crates/orbit/src/tests.rs', 'crates/brawler/src/tests/tips.rs']);
  assert.deepEqual([sorted(own.rust), own.games.size, own.web.size], [['brawler', 'kubo', 'orbit'], 0, 0]);
  assert.deepEqual([sorted(plan(['crates/blip/src/testing.rs']).rust), plan(['crates/blip/src/testing.rs']).games.size], [['*'], 0]);
  assert.ok(testOnly('crates/blip/src/play.rs') && !testOnly('crates/blip/src/session.rs') && !testOnly('crates/orbit/src/main.rs'));
});

test('a bot is played, and nobody is paired for it', () => {
  const bot = plan(['crates/rally/src/bot.rs']);
  assert.deepEqual([sorted(bot.games), bot.web.size], [['rally'], 0]);
});

test('the rule runner plays only rules, and another release only those of the games it changed', () => {
  const runner = 'crates/blip/src/spec.rs';
  assert.deepEqual([sorted(plan([runner]).rules), sorted(plan([runner]).rust), plan([runner]).games.size], [[...GAME_SLUGS].sort(), ['blip'], 0]);
  assert.deepEqual(sorted(plan([runner], ['kubo']).rules), ['kubo']);
  assert.deepEqual(plan([runner, 'crates/kubo/src/main.rs'], ['kubo']).rules.size, 0, 'its own tests hold its rules');
});

test('a spec changes with its own file, or with a shared one it names', () => {
  const dir = mkdtempSync(path.join(tmpdir(), 'specs-'));
  const release = (name, files) => {
    for (const [file, text] of Object.entries(files)) {
      mkdirSync(path.dirname(path.join(dir, name, file)), { recursive: true });
      writeFileSync(path.join(dir, name, file), text);
    }
    return path.join(dir, name);
  };
  const files = { 'games/a/rules.md': '- shares: the end\n### A', 'games/b/rules.md': '### B', 'games/b/levels.md': '### B1', 'games/c/rules.md': '### C', 'shared/the-end.md': '### End' };
  try {
    const was = release('was', files), now = release('now', { ...files, 'games/b/levels.md': '### B2', 'shared/the-end.md': '### End2' });
    assert.deepEqual(changedSpecs(was, now).sort(), ['a', 'b']);
    assert.deepEqual(changedSpecs(was, was), []);
  } finally { rmSync(dir, { recursive: true }); }
});
