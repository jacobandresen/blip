// The browser suites, one lane after the other, the longest suite first so none starts last. The ones that only read the
// shell's layout go three at a time; the tests that need a running game two at a time. On four cores, side by side the two
// lanes took 558 s and starved the games; in turn 278 s and 215 s (measured 2026-12-31).
// The two-device suite runs last, alone: two game pages connecting under load missed their handshake deadlines.
//
//   node test/run-web.mjs [suite ...]     (all of them, or those named: touch, home, net for the two-device suite, ...)

import { fileURLToPath } from 'node:url';
import { run } from './lib/run.mjs';

const LANES = [
  { name: 'layout', concurrency: 3, files: ['cabinet', 'iphone14-room', 'attract', 'machine-identity', 'shell', 'machine-launch',
    'kiosk-room', 'home', 'touch-controls', 'arcade-room', 'topbar-layout'] },
  { name: 'game', concurrency: 2, files: ['phone', 'touch', 'aisle-perf', 'controls'] },
];
/** Every suite by name; 'net' is the two-device one. */
export const SUITES = [...LANES.flatMap((lane) => lane.files), 'net'];

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const named = process.argv.slice(2), wanted = named.length ? named : SUITES;
  for (const name of named) if (!SUITES.includes(name)) throw new Error(`no suite called ${name}: ${SUITES.join(' ')}`);
  const lanes = LANES.map((lane) => ({ ...lane, files: lane.files.filter((f) => wanted.includes(f)) })).filter((lane) => lane.files.length);
  const codes = [];
  for (const lane of lanes) codes.push(await run(process.execPath,
    ['--test', `--test-concurrency=${lane.concurrency}`, ...lane.files.map((f) => `test/${f}.mjs`)], { heading: `${lane.name} lane` }));
  if (wanted.includes('net')) codes.push(await run(process.execPath, ['--test', '--test-timeout=120000', 'test/net-match.mjs'], { heading: 'two-device suite' }));
  // exitCode, not exit(): a piped stdout must drain the last lane's report first
  process.exitCode = codes.some((code) => code !== 0) ? 1 : 0;
}
