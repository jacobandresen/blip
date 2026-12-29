// Blip's games as blip-spec's players play them: the real game, natively, without a window (crates/blip/src/play.rs).
//
//   node <blip-spec>/tools/spec.mjs fun --games tools/players.mjs [game ...]
//
// Needs cargo, and Linux.

import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { GAMES } from '../test/lib/games.mjs';

const ROOT = fileURLToPath(new URL('..', import.meta.url));

/** How to start the game `name` (see blip-spec's lib/pipe.mjs): its ignored test `plays` serves the players. */
export default function start(name) {
  const args = ['test', '--profile', 'fast', '--quiet', '-p', name, '--no-run', '--message-format=json'];
  const { stdout, status } = spawnSync('cargo', args, { cwd: ROOT, encoding: 'utf8', maxBuffer: 2 ** 26, stdio: ['ignore', 'pipe', 'inherit'] });
  if (status) throw new Error(`${name} does not build`);
  const { executable } = stdout.trim().split('\n').map((line) => JSON.parse(line)).findLast((m) => m.executable);
  const { buttons } = GAMES.find((game) => game.slug === name);
  return { command: [executable, 'spec::plays', '--ignored', '--nocapture', '--test-threads=1'], step: 0.25, buttons: buttons?.length };
}
