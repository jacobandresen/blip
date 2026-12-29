// Estimates how much fun each game is from its playtest bot, on six measures in order of importance (the reasons
// and sources are in crates/blip/src/bot/FUN.md):
//
//   1. skill  (weight 3): the bot's score against random play's (BLIP_BOT_FUZZ); 100 times or more is 1.
//   2. close  (weight 2): (near misses + 1) / (near misses + hits + 2), from hit boxes, in the run at a person's reaction time (see 6);
//      only games whose bot reports them.
//   3. busy   (weight 1): 1 - the share of time with nothing to do (crates/blip/src/bot/fun.rs).
//
//   4. variety (weight 1): how evenly the player spreads over the screen (fun_variety; Yannakakis & Hallam 2007).
//   5. calm (weight 1): in that same run, 1 - the share of lives lost soon after the last (clustered deaths; Pedersen et al. 2010):
//      (deaths - quick deaths + 1) / (deaths + 1).
//   6. difficulty (weight 1): deaths a minute in a run at a person's reaction time (BLIP_BOT_REACT=250; Isaksen et
//      al. 2015): 1 from one to three a minute, 0.5 at none (too easy), 0 at ten times three. Levels whose death rate
//      at that speed is twice the game's are listed as spikes.
//   Calm and difficulty count only for games where a life can be lost.
//
// fun = the weighted mean of the measures a game has, 0 to 1, per seed; a game's fun is the mean over seeds.
// Needs cargo; on Linux, xvfb-run or a desktop display. One game runs at a time.
//
//   node tools/fun_report.mjs [game ...] [--seeds 1,2,3,4,5,6] [--secs 60] [--root <checkout>] [--json <file>]
//                             [--near <dir>] [--against <json> [--tolerance 0.05]]
//   node tools/fun_report.mjs --changed <base>
//   node tools/fun_report.mjs --from <json> [--against <json>]   (score saved runs again, without playing)
//
// --changed prints, as JSON, the games whose code differs from the commit <base>: a game's own crate, or every game
// when shared code (crates/blip, crates/blip-ai, Cargo.*, the toolchain, this tool) changed.
// --root measures another checkout (built there). --near saves seed 1's near misses and hits with their hit boxes.
// --against compares with an earlier --json, seed by seed, and exits 1 when a game is less fun: when its fun score, or
// the raw signal under one of its measures, gets worse by more than a set amount and by more than twice the change's
// standard error (so chance alone rarely fails a run). The raw signals are checked as well as the score because a
// weighted score dilutes them: a bug that tripled a game's hits once cost its score only 0.04.
// CI runs it on each pull request's base and head (.github/workflows/fun.yml).

import { spawnSync } from 'node:child_process';
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { GAME_SLUGS } from '../test/lib/games.mjs';
import { buildGames, launch, resultOf } from '../test/lib/native-bot.mjs';
import { takeOption } from './lib/args.mjs';
import { testOnly } from './lib/changes.mjs';

const argv = process.argv.slice(2);
const opt = (name, fallback) => takeOption(argv, name, fallback);
const root = path.resolve(opt('--root', fileURLToPath(new URL('../', import.meta.url))));
const seeds = opt('--seeds', '1,2,3,4,5,6').split(',').map(Number);
const secs = opt('--secs', '60');
const json = opt('--json', null);
const near = opt('--near', null);
const against = opt('--against', null);
const tolerance = Number(opt('--tolerance', '0.05'));
const changedSince = opt('--changed', null);
if (changedSince) {
  // Docs, pictures and tests change no play.
  const files = spawnSync('git', ['diff', '--name-only', `${changedSince}...HEAD`], { encoding: 'utf8' }).stdout.split('\n')
    .filter((f) => f && !/\.(md|png|webp|svg)$/.test(f) && !testOnly(f));
  const shared = files.some((f) => /^(crates\/blip(-ai)?\/|Cargo\.|rust-toolchain|tools\/fun_report\.mjs|tools\/lib\/process\.mjs|test\/lib\/native-bot\.mjs|test\/lib\/games\.mjs)/.test(f));
  console.log(JSON.stringify(shared ? GAME_SLUGS : GAME_SLUGS.filter((g) => files.some((f) => f.startsWith(`crates/${g}/`)))));
  process.exit(0);
}
const from = opt('--from', null);
const saved = from ? JSON.parse(readFileSync(from, 'utf8')).report : null;
// A game new in a pull request has no crate in the base it is measured against: nothing to compare.
const games = (argv.length ? argv : saved ? Object.keys(saved) : GAME_SLUGS)
  .filter((g) => saved || existsSync(path.join(root, 'crates', g)));
const WEIGHTS = { skill: 3, close: 2, busy: 1, variety: 1, calm: 1, difficulty: 1 };
/** A person's reaction time for the difficulty run (ms), and the deaths a minute that are still fair at it. */
const REACT_MS = '250';
const FAIR_DEATHS_PM = 3;
/** Fewer than this is too easy: never dying is worth half. */
const EASY_DEATHS_PM = 1;
/** What a person's deaths a minute say of a game: 1 when it is neither too easy nor too hard (blip-spec's lib/measure.mjs has the same). */
const asks = (rate) => (rate < EASY_DEATHS_PM ? 0.5 + 0.5 * rate / EASY_DEATHS_PM
  : rate <= FAIR_DEATHS_PM ? 1 : clamp01(1 - Math.log10(rate / FAIR_DEATHS_PM)));

if (!saved && games.length && !buildGames(games, root)) process.exit(1);

/** One run's RESULT stats (numbers where they are numbers), or { error }. */
function run(game, env) {
  const { run: r, out } = launch(game, { BLIP_BOT_MAXT: secs, ...env }, 900, root);
  const stats = resultOf(out);
  if (!stats) return { error: `no RESULT (exit ${r.status})`, said: out.trim().slice(-1500) };
  return Object.fromEntries(Object.entries(stats).map(([k, v]) => [k, Number.isNaN(Number(v)) ? v : Number(v)]));
}

const clamp01 = (v) => Math.max(0, Math.min(1, v));
const mean = (xs) => xs.reduce((a, b) => a + b, 0) / Math.max(1, xs.length);
const sd = (xs) => xs.length < 2 ? 0 : Math.sqrt(xs.reduce((a, b) => a + (b - mean(xs)) ** 2, 0) / (xs.length - 1));
const round = (v, d = 2) => Math.round(v * 10 ** d) / 10 ** d;

/** One seed's measures: its bot run against random play over all seeds (random play is a baseline, not a pair).
 * `randomScore` is undefined when random play never got into the bot's game: no skill measure then. */
function measures(bot, randomScore, react, lives) {
  const m = {};
  if (randomScore !== undefined) m.skill = clamp01(Math.log10(((bot.score ?? 0) + 1) / (randomScore + 1)) / 2);
  // As a person meets them: the bot shoots or leaves most dangers before they come near (fourteen games, three seeds: 72
  // passes for the bot, 154 for the late player, and none at all for the bot in Meteors).
  const met = react && !react.error ? react : bot;
  // Counted passes, with one near miss and one hit added (Laplace's rule): a run has only a few passes, and one hit in
  // a run with none else scored close calls 0 and moved a seed's fun by 0.33. A run with no passes at all is 0.5: left
  // out, as it was, it made a Warlock run where nothing came near the most fun of all (0.99 for 0.90).
  const [near, hits] = [met.fun_near_pm ?? 0, met.fun_hits_pm ?? 0].map((pm) => pm * (met.t ?? Number(secs)) / 60);
  if (met.fun_near_pm !== undefined) m.close = (near + 1) / (near + hits + 2);
  m.busy = 1 - (bot.fun_dead ?? 0);
  if (bot.fun_variety !== undefined) m.variety = bot.fun_variety;
  if (lives) {
    // A person's too: the bot dies so seldom that this was 1 for every game.
    const deaths = met.deaths ?? 0;
    // An older build counts no quick deaths: no calm measure then, rather than a perfect one.
    if (deaths === 0 || met.fun_quick_deaths !== undefined) m.calm = (deaths - (met.fun_quick_deaths ?? 0) + 1) / (deaths + 1);
    if (met === react) m.difficulty = asks(deaths / Math.max(1, react.t ?? Number(secs)) * 60);
  }
  return m;
}

const fun = (m) => Object.entries(m).reduce((a, [k, v]) => a + WEIGHTS[k] * v, 0)
  / Object.keys(m).reduce((a, k) => a + WEIGHTS[k], 0);

const report = {};
const unplayed = [];
for (const game of games) {
  const playedSeeds = saved ? saved[game].runs.map((r) => r.seed) : seeds;
  const bots = saved ? saved[game].runs.map((r) => r.bot)
    : seeds.map((s, i) => run(game, { BLIP_BOT_SEED: String(s), ...(near && i === 0 ? { BLIP_BOT_NEAR: mkdir(path.join(near, game)) } : {}) }));
  const randoms = saved ? saved[game].runs.map((r) => r.random).filter(Boolean)
    : seeds.map((s) => run(game, { BLIP_BOT_SEED: String(s), BLIP_BOT_FUZZ: String(s) }));
  const reacts = saved ? saved[game].runs.map((r) => r.react)
    : seeds.map((s) => run(game, { BLIP_BOT_SEED: String(s), BLIP_BOT_REACT: REACT_MS }));
  // Random keys can choose another game at the title (Brawler's training): with a level in the bots' runs and none in
  // random play's, their scores are of two different games.
  const played = (runs) => runs.some((r) => r.level !== undefined);
  const strayed = played(bots) && !played(randoms);
  const randomScore = strayed ? undefined : mean(randoms.filter((r) => !r.error).map((r) => r.score ?? 0));
  if (strayed) console.error(`${game}: random play never started the game the bots play, so skill is not measured`);
  const lives = [...bots, ...randoms, ...reacts].some((r) => r && (r.deaths ?? 0) > 0);
  const perSeed = bots.map((b, i) => (b.error ? null : { seed: playedSeeds[i], m: measures(b, randomScore, reacts[i], lives) }));
  const ok = perSeed.filter(Boolean);
  const funs = ok.map((p) => fun(p.m));
  const avg = (k) => { const v = ok.map((p) => p.m[k]).filter((x) => x !== undefined); return v.length ? round(mean(v), 2) : undefined; };
  report[game] = {
    fun: round(mean(funs)), sd: round(sd(funs)),
    skill: avg('skill'), close: avg('close'), busy: avg('busy'),
    variety: avg('variety'), calm: avg('calm'), difficulty: avg('difficulty'), spikes: spikes(reacts.filter((r) => r && !r.error)),
    seeds: Object.fromEntries(ok.map((p, i) => [p.seed, round(funs[i])])),
    errors: bots.length - ok.length + randoms.filter((r) => r.error).length,
    runs: bots.map((bot, i) => {
      const k = ok.findIndex((p) => p.seed === playedSeeds[i]);
      return { seed: playedSeeds[i], fun: k < 0 ? undefined : round(funs[k]), measures: k < 0 ? undefined : ok[k].m, bot, random: randoms[i], react: reacts[i] };
    }),
  };
  console.error(game, report[game].fun, '±', report[game].sd);
  // A run that never reached its RESULT measures nothing: it must not pass for a game that is as much fun as before.
  const lost = saved ? null : [...bots, ...randoms, ...reacts].find((r) => r.error);
  if (lost) { unplayed.push(game); console.error(`${game}: ${lost.error}\n${lost.said}`); }
}

/** Levels whose deaths a minute, pooled over the reaction-time runs, are twice the game's (at least 3 deaths). */
function spikes(runs) {
  const per = {};
  for (const r of runs) {
    const starts = Object.keys(r).filter((k) => /^t_level\d+$/.test(k)).map((k) => [Number(k.slice(7)), r[k]]).sort((a, b) => a[1] - b[1]);
    starts.forEach(([lv, t0], i) => {
      const p = (per[lv] ??= { secs: 0, deaths: 0 });
      p.secs += (i + 1 < starts.length ? starts[i + 1][1] : r.t ?? Number(secs)) - t0;
      p.deaths += r[`fun_deaths_l${lv}`] ?? 0;
    });
  }
  const all = Object.values(per).reduce((a, p) => ({ secs: a.secs + p.secs, deaths: a.deaths + p.deaths }), { secs: 0, deaths: 0 });
  const rate = all.deaths / Math.max(1, all.secs);
  return Object.entries(per).filter(([, p]) => p.deaths >= 3 && p.deaths / Math.max(1, p.secs) > 2 * rate)
    .map(([lv, p]) => `L${lv} ${round(p.deaths / p.secs * 60)}/min`);
}

function mkdir(dir) { mkdirSync(dir, { recursive: true }); return dir; }

/** Seed-by-seed change from `was` to `now` (runs paired by seed), of `value(run, other)`: its mean and standard error. */
function change(was, now, value) {
  const d = now.runs.map((r) => [r, was.runs.find((w) => w.seed === r.seed)])
    .filter(([r, w]) => w && !r.bot.error && !w.bot.error)
    .map(([r, w]) => value(r, w) - value(w, r)).filter((x) => Number.isFinite(x));
  return d.length >= 2 ? { mean: mean(d), se: sd(d) / Math.sqrt(d.length) } : undefined;
}

/** A run's fun on only the measures the run it is compared with also has: a measure one side cannot take (a game
 * that gains a hit-box hook) must not count as a change in fun. */
function sharedFun(run, other) {
  if (!run.measures || !other.measures) return run.fun;
  return fun(Object.fromEntries(Object.entries(run.measures).filter(([k]) => k in other.measures)));
}

/** What gets worse, by how much counts, and how a run gives it; `worse` is the sign of a loss. */
const CHECKS = [
  { name: 'fun', limit: tolerance, worse: -1, value: sharedFun },
  { name: 'score (log ratio)', limit: Math.log10(1 / 0.9), worse: -1, value: (r) => Math.log10((r.bot.score ?? 0) + 1) },
  { name: 'hits a minute', limit: 1, worse: 1, value: (r) => r.bot.fun_hits_pm },
  { name: 'dead time', limit: 0.05, worse: 1, value: (r) => r.bot.fun_dead },
  { name: 'variety', limit: 0.05, worse: -1, value: (r) => r.bot.fun_variety },
  { name: 'deaths a minute at human speed', limit: 0.5, worse: 1, value: (r) => r.react && !r.react.error ? (r.react.deaths ?? 0) / Math.max(1, r.react.t ?? 60) * 60 : NaN },
];

const before = against ? JSON.parse(readFileSync(against, 'utf8')).report : null;
const falls = [];
const lines = [`| game | fun |${before ? ' before | change |' : ''} skill | close | busy | variety | calm | difficulty | spikes |`, `|---|---|${before ? '---|---|' : ''}---|---|---|---|---|---|---|`];
for (const [game, r] of Object.entries(report)) {
  const c = before?.[game] ? change(before[game], r, sharedFun) : undefined;
  if (before?.[game]) {
    for (const k of CHECKS) {
      const ch = change(before[game], r, k.value);
      if (ch && ch.mean * k.worse > k.limit && ch.mean * k.worse > 2 * ch.se) {
        falls.push(`${game}: ${k.name} ${ch.mean > 0 ? '+' : ''}${round(ch.mean, 2)} ± ${round(ch.se, 2)}`);
      }
    }
  }
  const shown = c ? ` ${before[game].fun} | ${c.mean >= 0 ? '+' : ''}${round(c.mean)} ± ${round(c.se)} |` : before ? ' | |' : '';
  const [skill, close, busy, variety, calm, difficulty] = Object.keys(WEIGHTS).map((k) => r[k]?.toFixed(2) ?? '');
  lines.push(`| ${game} | ${r.fun.toFixed(2)} ± ${r.sd.toFixed(2)} |${shown} ${skill} | ${close} | ${busy} | ${variety} | ${calm} | ${difficulty} | ${(r.spikes ?? []).join(', ')} |`);
}
const table = lines.join('\n');
console.log(table);
if (json) writeFileSync(json, JSON.stringify({ secs, seeds, report }, null, 1));
if (process.env.GITHUB_STEP_SUMMARY) {
  const doc = `${process.env.GITHUB_SERVER_URL ?? 'https://github.com'}/${process.env.GITHUB_REPOSITORY}/blob/${process.env.GITHUB_SHA ?? 'main'}/crates/blip/src/bot/FUN.md`;
  appendFileSync(process.env.GITHUB_STEP_SUMMARY, `### Fun estimate (${seeds.length} seeds, ${secs} s each)\n\n${table}\n\nThe measures and their research, with links: [FUN.md](${doc}#references)\n\n`
    + (falls.length ? `**Less fun:** ${falls.join('; ')}\n` : ''));
}
if (unplayed.length) { console.error(`No result from a run of ${unplayed.join(', ')}`); process.exitCode = 1; }
if (falls.length) {
  console.error(`Less fun than before: ${falls.join('; ')} (worse by more than its limit and twice its standard error)`);
  process.exit(1);
}
