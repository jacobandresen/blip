// Packs the recorded motion that Brawler's fighters strike with into crates/brawler/art/moves.bin, and writes who recorded it
// and which file is whose move into crates/brawler/CREDITS.md.
//
//   node tools/make_brawler_moves.mjs <recordings>
//
// <recordings> holds the BVH files that tools/lib/brawler_moves.mjs names, in two directories:
//   cmu/    from the CMU Graphics Lab Motion Capture Database (http://mocap.cs.cmu.edu, created with funding from NSF
//           EIA-0196217; free to use), as BVH by B. Hahne: https://github.com/una-dinosauria/cmu-mocap
//   accad/  "Male2" of the Open Motion Project by ACCAD/The Ohio State University (CC BY 3.0),
//           https://accad.osu.edu/research/motion-lab/mocap-system-and-data
//
// The file: how many takes there are; for each its striking limb (0 near hand, 1 far hand, 2 near foot, 3 far foot), the frame it
// lands on and how many frames there are, then the frames' points (crates/brawler/src/draw/takes.rs has their order), each
// coordinate through all frames in 1/16 pixels as how much its step differs from the one before; then for each fighter and each
// blow, and each of the other acts, how many ways there are and which takes they are.
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { add, facing, hips, recording, size, sub, unit } from './lib/mocap.mjs';
import { ACTS, AIR, MOVES, TITLES, WHO } from './lib/brawler_moves.mjs';

const RATE = 30;
/** From the hips to the neck of a figure, in the game's pixels. */
const TRUNK = 37;
/** How high the hips of one in the air are packed. */
const HIPS = 50;
const [from] = process.argv.slice(2);
if (!from) { console.error('usage: node tools/make_brawler_moves.mjs <recordings>'); process.exit(2); }

const read = {};
const flip = (v) => [v[0], v[1], -v[2]];

/** One take: turned so that the blow goes ahead, the left foot in front, 30 frames a second with one on the hit. */
function take(name, { file, at, limb, turn = 0, mirror }, before, after, air) {
  const r = read[file] ??= recording(join(from, file + '.bvh'));
  // Where the hand or the foot is farthest out about then, and that way is ahead.
  const out = (i) => { const b = r.bodies[i], s = b.sides[limb & 1]; return sub(limb < 2 ? s.wrist : s.toe, hips(b)); };
  const about = Array.from({ length: Math.round(0.12 * r.rate) + 1 }, (_, k) => at - Math.round(0.06 * r.rate) + k);
  at = about.reduce((a, b) => Math.hypot(out(b)[0], out(b)[2]) > Math.hypot(out(a)[0], out(a)[2]) ? b : a);
  const ahead = Math.atan2(out(at)[2], out(at)[0]) + turn * Math.PI / 180;
  const step = r.rate / RATE, first = -Math.floor(before * RATE), last = Math.floor(after * RATE);
  const clamp = (i) => Math.max(0, Math.min(r.bodies.length - 1, Math.round(i)));
  const start = r.bodies[clamp(at + first * step)];
  const centre = hips(r.bodies[at]);
  const turned = (b) => {
    // (In the air it is the hips that everything goes round.)
    const o = air ? hips(b) : [centre[0], 0, centre[2]], up = air ? HIPS - o[1] : 0;
    const lift = (v) => Array.isArray(v) ? (typeof v[0] === 'number' ? [v[0], v[1] + up, v[2]] : v.map(lift)) : Object.fromEntries(Object.entries(v).map(([k, w]) => [k, lift(w)]));
    return { ...lift(facing(b, ahead, o)), face: looks(b.turned, ahead) };
  };
  // (A punch is thrown in the stance it ends in, a kick out of the one it starts in.)
  const lead = turned(limb < 2 ? r.bodies[at] : start).sides;
  // (In the air the chest is turned to the viewer.)
  const [right, left] = turned(r.bodies[at]).sides;
  mirror ??= air ? right.shoulder[0] - left.shoulder[0] > 0 : lead[0].ankle[0] > lead[1].ankle[0];
  const frames = Array.from({ length: last - first + 1 }, (_, k) => turned(r.bodies[clamp(at + (first + k) * step)]));
  return { name, limb: mirror ? limb ^ 1 : limb, hit: -first, frames: points(r, frames, mirror) };
}

/** Anything else (`ACTS`): turned so that they face ahead as it starts and as it ends, their hips over the origin at the start. */
function act(name, { file, from: first, to, at = first, lying, stood, goes, quick = 1, toward = 0, flat, mirror }) {
  const r = read[file] ??= recording(join(from, file + '.bvh'));
  const seat = hips(r.bodies[first]), step = r.rate / RATE * quick, long = Math.floor((to - first) / step);
  const front = (b) => { const [right, left] = b.sides; return Math.atan2(left.hip[0] - right.hip[0], right.hip[2] - left.hip[2]); };
  const [back, fore] = (mirror ? [1, 0] : [0, 1]).map((n) => r.bodies[first].sides[n].ankle);
  const gone = sub(hips(r.bodies[to]), seat), far = Math.abs(goes ?? 1);
  const start = goes ? Math.atan2(gone[2] * goes, gone[0] * goes) : stood ? Math.atan2(fore[2] - back[2], fore[0] - back[0]) : lying ? Math.atan2(seat[2] - r.bodies[first].neck[2], seat[0] - r.bodies[first].neck[0]) : front(r.bodies[first]);
  const round = lying ? Math.atan2(Math.sin(front(r.bodies[to]) - start), Math.cos(front(r.bodies[to]) - start)) : 0;
  const frames = Array.from({ length: long + 1 }, (_, k) => {
    const o = r.bodies[Math.round(first + k * step)], ahead = start - toward * (mirror ? -1 : 1) * Math.PI / 180 + round * (0.5 - 0.5 * Math.cos(Math.PI * k / long));
    return { ...facing(o, ahead, [seat[0], 0, seat[2]]), face: looks(o.turned, ahead) };
  });
  // (A longer step: the hips go farther, and the feet from them; knees are left to the game.)
  // (Some were recorded with the toes hanging: `flat` stands them on their soles.)
  const low = Math.min(...frames.flatMap((b) => b.sides.map((s) => s.ankle[1]))) - 4.5;
  const sole = (points, foot) => {
    const [x, , z] = points[foot], along = [1, 2].map((n) => points[foot + n]), way = Math.hypot(along[1][0] - x, along[1][2] - z) || 1;
    [10, 14].forEach((long, n) => { points[foot + 1 + n] = [x + (along[1][0] - x) / way * long, points[foot][1] - 3.6, z + (along[1][2] - z) / way * long]; });
  };
  const packed = points(r, frames, mirror).map((points) => {
    if (flat) { points.forEach((p, i) => { if (i !== 4 && i !== 5) p[1] -= low; }); sole(points, 13); sole(points, 17); }
    const hip = (points[0][0] + points[1][0]) / 2;
    const from = (i) => i === 4 || i === 5 ? 0 : i >= 17 ? points[17][0] : i >= 13 && i < 16 ? points[13][0] : hip;
    return points.map(([x, y, z], i) => [x + from(i) * (far - 1), y, z]);
  });
  if ((stood || goes) && packed[0][4][0] < 0) throw new Error(`${name} looks back: the other foot is in front`);
  return { name, limb: 0, hit: Math.round((at - first) / step), frames: packed };
}

/** Bodies as the game's points, near side first. */
function points(r, bodies, mirror) {
  const long = Math.max(...r.bodies.map((b) => size(sub(b.neck, hips(b)))));
  return bodies.map((b) => {
    const [near, far] = mirror ? [b.sides[1], b.sides[0]] : b.sides;
    // (Everything over the neck moves with it to where a figure of `TRUNK` has its own.)
    const seat = hips(b), rise = add(seat, sub(b.neck, seat), TRUNK / long), over = sub(rise, b.neck);
    const arm = (s) => [s.shoulder, s.elbow, s.wrist].map((p) => add(p, over));
    const points = [near.hip, far.hip, b.waist, rise, b.face, unit(sub(b.crown, b.head)).map((v) => v * 60), ...arm(near), ...arm(far), near.knee, near.ankle, near.toe, near.tip, far.knee, far.ankle, far.toe, far.tip];
    return mirror ? points.map(flip) : points;
  });
}
/** Which way a face looks (ahead of the head's own axes, along z), turned as the body is; 60 long, to be packed as places are. */
function looks(m, way) {
  const [x, y, z] = [m[2], m[5], m[8]], c = Math.cos(way), s = Math.sin(way);
  return [x * c + z * s, y, z * c - x * s].map((v) => v * 60);
}

// (What two of them share is packed once, as long as the longer of the two needs it.)
const wanted = new Map();
const keyOf = (t, air) => JSON.stringify(t) + (air ? ' air' : '');
/** The ways of a blow or an act: one, a list of them or none. */
const ways = (blows, move) => [blows[move] ?? []].flat();
for (const [who, blows] of Object.entries(WHO)) {
  for (const [move, [before, after]] of Object.entries(MOVES)) {
    const air = AIR.includes(move);
    for (const t of ways(blows, move)) {
      const key = keyOf(t, air), old = wanted.get(key) ?? { name: `${who}'s ${move}`, t, before, after, air };
      wanted.set(key, { ...old, before: Math.max(before, old.before), after: Math.max(after, old.after) });
    }
  }
  for (const move of ACTS) for (const t of ways(blows, move)) wanted.set(keyOf(t), { name: `${who}'s ${move}`, t });
}
const takes = [...wanted.values()].map(({ name, t, before, after, air }) => t.from === undefined ? take(name, t, t.before ?? before, t.after ?? after, air) : act(name, t));
const bytes = [];
/** A whole number in as few bytes as it needs, small ones first whatever their sign. */
const number = (v) => { let n = v < 0 ? -2 * v - 1 : 2 * v; for (; n > 127; n >>= 7) bytes.push((n & 127) | 128); bytes.push(n); };
number(takes.length);
for (const t of takes) {
  for (const n of [t.limb, t.hit, t.frames.length]) number(n);
  for (let p = 0; p < t.frames[0].length; p++) {
    for (let c = 0; c < 3; c++) {
      let was = 0, step = 0;
      for (const f of t.frames) { const now = Math.round(f[p][c] * 16); number(now - was - step); step = now - was; was = now; }
    }
  }
}
const keys = [...wanted.keys()];
for (const blows of Object.values(WHO)) for (const move of [...Object.keys(MOVES), ...ACTS]) {
  const which = ways(blows, move).map((t) => keys.indexOf(keyOf(t, AIR.includes(move))));
  for (const n of [which.length, ...which]) number(n);
}
writeFileSync(new URL('../crates/brawler/art/moves.bin', import.meta.url), Buffer.from(bytes));
console.log(`${takes.length} takes, ${takes.reduce((n, t) => n + t.frames.length, 0)} frames, ${bytes.length} bytes`);

/** The recordings of one collection: the file, what it is and who moves by it. */
function credits(from, title) {
  const files = {};
  for (const [who, moves] of Object.entries(WHO)) for (const t of Object.values(moves).flat()) if (t.file.startsWith(from)) (files[t.file.slice(from.length)] ??= new Set()).add(who === 'crowd' ? 'the bystanders' : who.toUpperCase());
  const everybody = Object.keys(WHO).length - 1;
  return Object.keys(files).sort((a, b) => a.localeCompare(b, 'en', { numeric: true }))
    .map((f) => `| \`${f}\` | ${title(f)} | ${files[f].size === everybody ? 'every fighter' : [...files[f]].join(', ')} |`).join('\n');
}
const words = (name) => name.replace(/^Male2_([A-Z]\d+_)?/, '').replace(/T2$/, ' (second take)').replace(/^(Extended|Form)_/, 'martial arts, $1 ').replace(/([a-z])([A-Z\d])/g, '$1 $2').toLowerCase();
writeFileSync(new URL('../crates/brawler/CREDITS.md', import.meta.url), `# Brawler's credits

Written by \`tools/make_brawler_moves.mjs\`; do not edit it by hand.

Thanks to the martial artists, boxers and acrobats who were recorded, and to those who gave the recordings away. Every blow, kick,
block, bow, walk and fall in Brawler is a piece of one of these files, turned, fitted to the fighter's body and packed into
\`art/moves.bin\`.

## Carnegie Mellon University

The data used in this project was obtained from [mocap.cs.cmu.edu](http://mocap.cs.cmu.edu), the CMU Graphics Lab Motion Capture
Database. The database was created with funding from NSF EIA-0196217. The files are the BVH conversion by B. Hahne
([cgspeed](https://sites.google.com/a/cgspeed.com/cgspeed/motion-capture)), as kept in
[una-dinosauria/cmu-mocap](https://github.com/una-dinosauria/cmu-mocap). Subject 135 is the karateka.

| File | What it is | Who moves by it |
|---|---|---|
${credits('cmu/', (f) => TITLES[f] ?? (() => { throw new Error(`no title for ${f}`); })())}

## The Ohio State University

"Male2", martial arts, of the [Open Motion Project](https://accad.osu.edu/research/motion-lab/mocap-system-and-data) by ACCAD, the Advanced
Computing Center for the Arts and Design, The Ohio State University, under [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/).
Changed here: cut, mirrored, turned and fitted to other bodies.

| File | What it is | Who moves by it |
|---|---|---|
${credits('accad/', words)}

## Bodies and clothes

[MakeHuman](http://www.makehumancommunity.org)'s public domain (CC0) assets, by the MakeHuman community.
`);
