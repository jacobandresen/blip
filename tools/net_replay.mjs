// Proves each game's play depends only on the inputs a two-device match carries (crates/blip/src/net.rs).
//
//   node tools/net_replay.mjs [game ...] [--seconds 40] [--seeds 1,2] [--fuzz]
//
// For each game and seed, one game at a time: a bot run is recorded through the match layer (BLIP_NET_RECORD), then
// played back with the bot's own keys ignored (BLIP_NET_REPLAY). The replay must end with the same RESULT and every
// checksum equal. Then two seconds of inputs in the middle of the recording are changed, and the replay must notice
// (a checksum differs or the result does). --fuzz records random key mashing as well, which also wanders the menus.
// Needs cargo; on Linux, xvfb-run or a desktop display.

import { mkdtempSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { GAME_SLUGS } from '../test/lib/games.mjs';
import { buildGames, playBot } from '../test/lib/native-bot.mjs';

const args = process.argv.slice(2);
const option = (name, fallback) => {
  const i = args.indexOf(name);
  if (i < 0) return fallback;
  const [value] = args.splice(i, 2).slice(1);
  return value;
};
const seconds = Number(option('--seconds', 40));
const seeds = option('--seeds', '1,2').split(',').map(Number);
const fuzzAt = args.indexOf('--fuzz');
const fuzz = fuzzAt >= 0 && args.splice(fuzzAt, 1);
const games = args.length ? args : GAME_SLUGS;
for (const game of games) if (!GAME_SLUGS.includes(game)) throw new Error(`no game called ${game}`);
if (!buildGames(games)) process.exit(1);

const dir = mkdtempSync(path.join(tmpdir(), 'blip-net-'));
/** The RESULT without the fun measures, which read the bot's own keys rather than the game. */
const outcome = (r) => Object.entries(r).filter(([k]) => !k.startsWith('fun_')).map(([k, v]) => `${k}=${v}`).join(' ');

/** Change player one's keys from the middle to the end, so play must differ from there (one tick, or two seconds,
 * can fall in a pause that reads no keys: Brawler seed 2's two seconds from the middle were a break between bouts). */
function tamper(text) {
  const lines = text.split('\n');
  const ticks = lines.map((l, i) => [l, i]).filter(([l]) => l.startsWith('t '));
  const from = Math.floor(ticks.length / 2);
  for (const [line, i] of ticks.slice(from)) {
    const w = line.split(' ');
    w[2] = String(Number(w[2]) ^ 0xffff);
    w[3] = String(Number(w[3]) ^ 0xffff);
    lines[i] = w.join(' ');
  }
  return { text: lines.join('\n'), tick: ticks[from]?.[0].split(' ')[1] };
}

let failed = 0;
const runs = [...seeds.map((seed) => ({ seed })), ...(fuzz ? [{ seed: seeds[0], fuzz: '7' }] : [])];
for (const game of games) {
  for (const { seed, fuzz } of runs) {
    const name = `${game} seed ${seed}${fuzz ? ' fuzz' : ''}`;
    const file = path.join(dir, `${game}-${seed}.rec`);
    const env = { BLIP_BOT_MAXT: String(seconds), BLIP_BOT_SEED: String(seed), ...(fuzz ? { BLIP_BOT_FUZZ: fuzz } : {}) };
    const timeout = seconds * 4 + 60;
    const recorded = playBot(game, { ...env, BLIP_NET_RECORD: file }, timeout);
    const replayed = recorded.error ? recorded : playBot(game, { ...env, BLIP_NET_REPLAY: file }, timeout);
    let verdict;
    if (recorded.error) verdict = `FAIL recording: ${recorded.error}`;
    else if (replayed.error) verdict = `FAIL replay: ${replayed.error}`;
    else if (outcome(recorded) !== outcome(replayed)) verdict = `FAIL replay ended differently:\n  ${outcome(recorded)}\n  ${outcome(replayed)}`;
    else {
      const changed = tamper(readFileSync(file, 'utf8'));
      writeFileSync(file, changed.text);
      const caught = playBot(game, { ...env, BLIP_NET_REPLAY: file }, timeout);
      const noticed = caught.error?.startsWith('NET DESYNC') || outcome(caught) !== outcome(recorded);
      verdict = noticed ? `ok (${outcome(recorded)})` : `FAIL a changed input at tick ${changed.tick} went unnoticed`;
    }
    if (verdict.startsWith('FAIL')) failed++;
    console.log(`${name.padEnd(22)} ${verdict}`);
  }
}
rmSync(dir, { recursive: true, force: true });
if (failed) { console.log(`${failed} failed`); process.exit(1); }
