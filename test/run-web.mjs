// The browser suites in two lanes at once. The tests that need a running game sample its frames (and aisle-perf
// times them), so they get a lane to themselves; the ones that only read the shell's layout share the other, two at a
// time (three starved the game lane on four cores), the longest first so none starts last (measured alone
// 2026-11-26: iphone14-room 105 s, cabinet 95 s, attract 52 s; the rest under 40 s).
// The two-device suite runs after them, alone: two game pages connecting under both lanes' load missed their
// handshake deadlines (measured 2026-12-04).
//
//   node test/run-web.mjs [suite ...]     (all of them, or those named: touch, home, net for the two-device suite, ...)

import { fileURLToPath } from 'node:url';
import { run } from './lib/run.mjs';

const LANES = [
  { name: 'game', concurrency: 1, files: ['touch', 'aisle-perf', 'controls'] },
  { name: 'layout', concurrency: 2, files: ['iphone14-room', 'cabinet', 'attract', 'home',
    'arcade-room', 'touch-controls', 'machine-identity', 'topbar-layout', 'kiosk-room', 'machine-launch', 'shell'] },
];
/** Every suite by name; 'net' is the two-device one. */
export const SUITES = [...LANES.flatMap((lane) => lane.files), 'net'];

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const named = process.argv.slice(2), wanted = named.length ? named : SUITES;
  for (const name of named) if (!SUITES.includes(name)) throw new Error(`no suite called ${name}: ${SUITES.join(' ')}`);
  const lanes = LANES.map((lane) => ({ ...lane, files: lane.files.filter((f) => wanted.includes(f)) })).filter((lane) => lane.files.length);
  const codes = await Promise.all(lanes.map((lane) => run(process.execPath,
    ['--test', `--test-concurrency=${lane.concurrency}`, ...lane.files.map((f) => `test/${f}.mjs`)], { heading: `${lane.name} lane` })));
  if (wanted.includes('net')) codes.push(await run(process.execPath, ['--test', '--test-timeout=120000', 'test/net-match.mjs'], { heading: 'two-device suite' }));
  // exitCode, not exit(): a piped stdout must drain the last lane's report first
  process.exitCode = codes.some((code) => code !== 0) ? 1 : 0;
}
