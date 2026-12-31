// Bodies dressed for Brawler: a person out of MakeHuman's assets, and the clothes, hair and skin that go on them. Places are in the
// game's pixels from between the hips of a figure at rest: x ahead, y up, z to its right.
import { readdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { BONES, add, ball, band, cross, dot, dress, dyed, hanging, hangs, long, makeBody, on, picture, readPart, shell, spike, strip, sub, unit } from './figure.mjs';
import { readBody } from './makehuman.mjs';

/** Joints of the game's skeleton, in its pixels (`parts.rs`): thigh, shin, upper arm, forearm, and the trunk up to the neck. */
const LENGTHS = { thigh: 30, shin: 29, uarm: 22, farm: 18.5, trunk: 37 };
export const noise = (...v) => { const s = Math.sin(v.reduce((n, x, i) => n + x * [12.9898, 78.233, 37.719][i], 0)) * 43758.5453; return s - Math.floor(s); };
/** The same without steps: patches about `size` pixels wide, 0 to 1. */
export const clouds = ([x, y, z], size, seed = 0) => {
  const p = [x, y, z].map((v) => v / size), low = p.map(Math.floor), f = p.map((v, k) => { const t = v - low[k]; return t * t * (3 - 2 * t); });
  let sum = 0;
  for (let i = 0; i < 8; i++) { const c = [i & 1, (i >> 1) & 1, i >> 2]; sum += noise(low[0] + c[0] + seed, low[1] + c[1], low[2] + c[2]) * c.reduce((k, b, j) => k * (b ? f[j] : 1 - f[j]), 1); }
  return sum;
};
/** 0 below `a`, 1 above `b`, smooth between. */
export const ramp = (v, a, b) => { const t = Math.max(0, Math.min(1, (v - a) / (b - a))); return t * t * (3 - 2 * t); };
/** What a table of [degrees, value] says for a way round. */
export const table = (rows, a) => {
  const d = rows[0][0] < 0 ? a * 180 / Math.PI : Math.abs(a) * 180 / Math.PI, i = Math.max(1, rows.findIndex(([at]) => at >= d)), [p, q] = [rows[i - 1], rows[i]];
  return p[1] + (q[1] - p[1]) * ramp(d, p[0], q[0]);
};
/** Both sides of a pair of targets. */
export const pair = (name, k) => ({ [name.replace('*', 'l')]: k, [name.replace('*', 'r')]: k });
/** What training puts on: arms and shoulders, chest and back, legs, in shares. */
export const trained = (arms, trunk, legs) => ({
  ...pair('armslegs/*-upperarm-muscle-incr', arms), ...pair('armslegs/*-upperarm-shoulder-muscle-incr', arms), ...pair('armslegs/*-lowerarm-muscle-incr', arms),
  'torso/torso-muscle-pectoral-incr': trunk, 'torso/torso-muscle-dorsi-incr': trunk, 'stomach/stomach-tone-incr': Math.min(1, trunk * 1.4),
  ...pair('armslegs/*-upperleg-muscle-incr', legs), ...pair('armslegs/*-lowerleg-muscle-incr', legs),
});

/** How far the nearest of `points` is from a place (up to a few pixels). */
function nearest(points) {
  const cells = new Map(), key = (p) => p.map((v) => Math.floor(v / 2)).join();
  for (const p of points) { const k = key(p); if (!cells.has(k)) cells.set(k, []); cells.get(k).push(p); }
  return (p) => {
    let best = 9;
    for (let i = 0; i < 27; i++) for (const q of cells.get(key([p[0] + (i % 3 - 1) * 2, p[1] + (Math.floor(i / 3) % 3 - 1) * 2, p[2] + (Math.floor(i / 9) - 1) * 2])) ?? []) best = Math.min(best, long(sub(p, q)));
    return best;
  };
}
/** Whether a place on a head is at the mouth or an eye. */
const features = ([x, y, z]) => (x > 3.5 && (Math.hypot(y + 1.3, z * 0.75) < 2.1 || Math.hypot(y - 3.1, Math.abs(z) - 1.9) < 1.5) ? 1 : 0);
/** What dresses people out of the assets: a function for somebody (`skin` from the system's skins, `mesh` the body's), with
 *  helpers that hang things on them. */
export function tailor(assets) {
  const system = join(assets, 'makehuman_system_assets_cc0'), body = readBody(join(assets, 'makehuman-master/makehuman/data'));
  const first = (dir) => join(dir, readdirSync(dir).find((n) => /\.(png|jpg)$/.test(n)));

  /** A part by its path under the system's assets, or under the assets themselves. */
  const part = (path) => readPart(join(path.includes('_cc0/') ? assets : system, path));
  /** Its cloth in another colour. */
  const recoloured = (own, colour, how = {}) => {
    const folder = dirname(own.picture), normal = readdirSync(folder).find((n) => /norm/i.test(n));
    return dyed(own.picture, colour, { normal: normal && join(folder, normal), weave: 0.6, folds: 1.1, ...how });
  };

  /** Somebody: `skin` from the system's skins, `mesh` the body's, and helpers that hang things on it. */
  function somebody({ skin, mesh = 'male_muscle_13290', eyes = 'brown', brows = 'eyebrow001', browed = 0.8, lashes, hair, paint = (c) => c, grown, make = {}, ...who }) {
    const made = makeBody(body, who, { lengths: LENGTHS, grow: who.grow ?? 7.2 });
    const at = Object.fromEntries(BONES.map((b, i) => [b, made.joints[i][0]])), end = Object.fromEntries(BONES.map((b, i) => [b, made.joints[i][1]]));
    const wear = (own, how) => dress(made, own, how), own = part('proxymeshes/' + mesh);
    own.picture = first(skin.includes('_cc0/') ? join(assets, skin) : join(system, 'skins', skin));
    /** How far down a limb a point is, 0 to 1 and on: (point, bone). */
    const down = (p, b) => { const d = sub(end[b], at[b]); return dot(sub(p, at[b]), d) / dot(d, d); };
    const me = { made, at, end, down, joints: made.joints, loose: [], layers: [], make: { worth: (v) => 1 + 7 * on(v.w, 'head') + 1.5 * on(v.w, 'hand') + (v.inside ? 0 : 60) * features(sub(v.p, at.head)), dense: (v) => 1 + 3.2 * on(v.w, 'head') * (v.p[0] > at.head[0] ? 1 : 0.35) + 0.4 * on(v.w, 'hand'), ...make } };
    /** Adds what is worn: a layer or several. */
    me.add = (...layers) => { me.layers.push(...layers.flat()); return layers[0]; };
    /** Clothes from a part, in `colour` if given. */
    me.wear = (path, { colour, dye, ...how } = {}) => { const p = part(path); return me.add(wear(p, { both: true, gloss: 0.03, ...(colour && { picture: recoloured(p, colour, dye), dyed: true }), ...how })); };
    /** Something that fits like a skin: the body's own shape where `keep` says, a little off it. */
    me.tight = (how) => me.add(wear({ ...own, picture: undefined }, { gloss: 0.1, over: 0.6, grown: () => 0.5, ...how }));
    /** A cuff round a limb at `t` of the way down it. */
    me.cuff = (b, t, how) => { const d = sub(end[b], at[b]); return me.add(band(me.skin, { at: add(at[b], d, t), up: d, near: 9, over: 1.6, sides: 18, ...how })); };
    // Hair on cards over a scalp of its colour.
    const locks = hair?.cut && wear(part('hair/' + hair.cut), { both: true, cards: true, gloss: 0.32, over: 0.6, keep: hair.keep, grown: hair.grown, moved: hair.moved && ((p) => hair.moved(p, at.head)),
      paint: ([r, g, b, a]) => { const k = (r * 0.3 + g * 0.59 + b * 0.11) / (hair.light ?? 60); return [...hair.colour.map((c) => Math.min(255, c * (0.35 + 0.65 * k))), Math.max(0, Math.min(1, (a - 0.3) * 3))]; } });
    const near = locks && nearest(locks.tris.flatMap((t, i) => t.filter((_, k) => locks.colour(locks.uv[i][k], [0, 0, 0], [0, 1, 0])[3] > 0.8)).map((v) => locks.sets.fist[v]));
    // The brows are on the skin too, and lips no redder than they are.
    const fringe = dress(made, part('eyebrows/' + brows), {}), brow = nearest(fringe.tris.flatMap((t, i) => t.filter((_, k) => fringe.colour(fringe.uv[i][k], [0, 0, 0], [0, 1, 0])[3] > 0.25)).map((v) => fringe.sets.fist[v]));
    // The line that lashes draw along the lid.
    const lash = lashes && dress(made, part('eyelashes/' + lashes), { both: true, thin: true, cards: true, over: 0.7, paint: (c) => [16, 12, 13, c[3]] }), lid = lash && nearest(lash.tris.flatMap((t, i) => t.filter((_, k) => lash.colour(lash.uv[i][k], [0, 0, 0], [0, 1, 0])[3] > 0.6)).map((v) => lash.sets.fist[v]));
    me.skin = me.add(dress(made, own, { gloss: 0.42, grown, apart: ([x, y]) => x > at.head[0] + 2 && y > at.head[1] - 4 && y < at.head[1] + 5.5, paint: (c, p, n) => {
      const red = Math.max(0, c[0] / (c[1] + 1) - 1.45) * (who.man ?? 1), out = paint([c[0] * (1 - 0.25 * Math.min(1, red)), c[1] * (1 + 0.12 * Math.min(1, red)), c[2], c[3]], p, n, me);
      if (hair && Math.abs(p[1] - at.head[1] - 4.3) < 2.5 && p[0] > at.head[0] + 3) { const k = browed * (1 - ramp(brow(p), 0.12, 0.5)); if (k > 0) return [...mixed(out, hair.colour.map((v) => v * 0.6), k), out[3]]; }
      if (lid && p[0] > at.head[0] + 3) { const k = 0.75 * (1 - ramp(lid(p), 0.05, 0.3)); if (k > 0) return [...mixed(out, [24, 16, 17], k), out[3]]; }
      if (hair?.hem ?? hair?.line) { const [x, y, z] = sub(p, at.head), k = y < -6 ? 0 : ramp(y - table(hair.hem ?? hair.line, Math.atan2(z, x + 0.2)) - (hair.line ? 0.5 * clouds(p, 0.5) : 0), -0.2, 0.9); return [...mixed(out, hair.colour.map((v) => v * 0.5), k * (hair.scalp ?? 1)), out[3]]; }
      if (!near || p[1] < at.head[1] - 2) return out;
      const k = Math.max(0, Math.min(1, ((hair.root ?? 1.3) - near(p)) / 0.6)) * (hair.scalp ?? 1);
      return [0, 1, 2].map((i) => out[i] * (1 - k) + hair.colour[i] * 0.55 * k).concat(out[3]);
    } }));
    // A face takes the light as a smooth head would, with a part of its own hollows: on so few points every lid and lip was a wedge
    // of shadow.
    const smooth = (layer, k) => { for (const [set, ways] of Object.entries(layer.ways)) ways.forEach((way, v) => {
      const [x, y, z] = sub(layer.sets[set][v], at.head), much = k(sub(layer.sets.fist[v], at.head)) * Math.min(1, on(layer.weights[v], 'head') * 1.2) * ramp(x, 0.5, 3);
      if (much > 0) ways[v] = unit(way.map((n, i) => n * (1 - much) + much * unit([(x + 0.5) / 52, (y - 3.5) / 81, z / 38])[i]));
    }); };
    smooth(me.skin, (p) => (features(p) ? 0.92 : (who.man ?? 1) ? 0.55 : 0.78));
    if (locks && !hair.shaved) me.add(locks);
    if (hair?.hem) me.add(mop(me, hair));
    me.add(dress(made, part('eyes/low-poly'), { picture: picture(join(system, 'eyes/materials', eyes + '_eye.png'), 128), gloss: 0.9, over: -0.4, paint: ([r, g, b, a]) => { const m = (r + g + b) / 3; return [m + (r - m) * 0.55, m + (g - m) * 0.8, m + (b - m) * 0.8, a].map((v, i) => (i < 3 ? v * 0.82 : v)); } }));
    if (lash) smooth(me.add(lash), () => 1);
    smooth(me.add(dress(made, part('eyebrows/' + brows), { both: true, thin: true, cards: true, over: 0.8, paint: hair && (([r, g, b, a]) => [...hair.colour.map((c) => c * 0.6), a]) })), () => 1);
    return me;
  }
  return somebody;
}

export const CASUAL = 'clothes/male_casualsuit04', BOOTS = 'suits02_cc0/clothes/rehmanpolanski_viking_boots', SUIT = 'suits01_cc0/clothes/toigo_male_double-breasted_suit';
/** Trousers: the piece of a part that is the lowest. */
export const trousers = (me, colour, { from = CASUAL, tuck = -Infinity, ...how } = {}) => me.wear(from, { colour, keep: (p, w, piece, low) => low === 0 && p[1] > tuck, grown: (p) => 1 + Math.max(0, -p[1] - 4) * 0.05, ...how });
export const tucked = { tuck: -45 };
export const boots = (me, colour, how = {}) => me.wear(BOOTS, { colour, gloss: 0.5, over: 1.2, dye: { weave: 0.8 }, ...how });
export const mixed = (a, b, k) => b.map((v, i) => a[i] * (1 - k) + v * k);
export const times = (c, k) => [c[0] * k, c[1] * k, c[2] * k, 1];
export const NONE = [0, 0, 0, 0];
/** Woven stuff and metal for what is made here: each a colour by its place on the piece. */
export const woven = (c, fine = 60) => ([u, v]) => times(c, 0.82 + 0.25 * Math.sin(u * fine + v * 3) ** 2);
export const leather = (c) => ([u, v]) => times(c, (v < 0.12 || v > 0.88 ? 0.7 : 0.92) + 0.18 * noise(Math.round(u * 50), Math.round(v * 9)));
export const metal = (c) => ([u, v]) => times(c, 0.75 + 0.4 * Math.sin(u * 25 + v * 4) ** 2);
/** A belt with its knot and two ends. */
export const tied = (me, layer, { at, colour, tall = 3.6, thick = 0.9, knot, long: far = 16, gloss = 0.12 }) => {
  me.add(band(layer, { at, tall, thick, over: 2.4, gloss, colour }), ball({ at: knot, size: [1.5, 1.7, 1.9], on: 'pelvis', over: 3, gloss, colour }));
  for (const [way, l] of [[[0.25, -1, 0.35], far], [[0.15, -1, -0.25], far - 2]]) me.add(strip(me, { from: 'pelvis', at: knot, way, long: l, wide: tall * 0.8, flat: [0.2, 0, 1], over: 2.6, gloss, colour }));
};
/** A band round the brow, knotted at the nape with two ends flying. */
export const headband = (me, colour, { tall = 2.7, ends = [17, 14], drop = 0 } = {}) => {
  const h = me.at.head, nape = [h[0] - 6.6, h[1] + 7.4 - drop, 0];
  me.add(band(me.skin, { at: [h[0] + 1, h[1] + 7.3 - drop, 0], up: [-0.2, 1, 0], tall, thick: 0.7, near: 14, over: 1.6, gloss: 0.1, colour }), ball({ at: nape, size: [1.1, 1.4, 1.3], on: 'head', gloss: 0.1, over: 1.6, colour }));
  ends.forEach((l, i) => me.add(strip(me, { from: 'head', at: nape, way: [-0.6, -1, i ? -0.35 : 0.3], long: l, wide: 2.2, end: 3, flat: [0, 1, 0.4], over: 1, gloss: 0.1, colour })));
};
/** How far out the skin of a head is from `from` along `way`. */
const skull = (me, mid) => {
  const skin = me.skin.sets.fist, near = me.skin.tris.filter((t) => t.some((v) => skin[v][1] > me.at.head[1] - 5 && long(sub(skin[v], mid)) < 14));
  return (from, way) => {
    let far = 0;
    for (const t of near) {
      const [a, b, c] = t.map((v) => sub(skin[v], from)), n = cross(sub(b, a), sub(c, a)), d = dot(n, way);
      if (Math.abs(d) < 1e-9) continue;
      const k = dot(n, a) / d, p = way.map((v) => v * k);
      if (k > far && k < 13 && [[a, b], [b, c], [c, a]].every(([p1, p2]) => dot(cross(sub(p2, p1), sub(p, p1)), n) >= -1e-6 * dot(n, n))) far = k;
    }
    return far;
  };
};
/** A face with a little make-up on: light under the eyes, colour on the lips and high on the cheeks. */
export const madeUp = ([r, g, b, a], p, me, lip = [196, 78, 80]) => {
  const [x, y, z] = sub(p, me.at.head), off = (cy, cz, h, w) => 1 - ramp(Math.hypot((y - cy) / h, (Math.abs(z) - cz) / w), 0.45, 1);
  if (x < 2 || y > 8) return [r, g, b, a];
  const [under, cheek] = [0.3 * off(2.4, 1.9, 1.7, 2.2), 0.16 * off(0.9, 3.4, 1.6, 2.0)], red = ramp(r / (g + 1), 1.5, 1.85) * (1 - ramp(Math.abs(y + 1.4), 1.2, 2.0)) * 0.55;
  const lit = [r + (236 - r) * under, g + (196 - g) * under, b + (170 - b) * under], warm = mixed(lit, [214, 112, 104], cheek);
  return [...mixed(warm, lip, red), a];
};
/** The colour of combed hair at a place across it (`u`, `strands` of them) and along it. */
const combed = (colour, strands, seed = 0) => ([u, v]) => times(colour, 0.62 + 0.5 * noise(Math.floor(u * strands), 3 + seed) + 0.28 * noise(Math.floor(u * strands * 0.3), 5 + seed) + 0.2 * Math.sin(v * 7 + 4 * noise(Math.floor(u * strands * 0.2), seed)) ** 2);
/** Single locks that lie on the head: each a way over it, in [degrees round (0 ahead, 90 its right), degrees up, how far off the
 *  skin], `wide` where it is widest, thin at its end. */
export const locks = (me, ways, { colour, gloss = 0.3 }) => {
  const mid = add(me.at.head, [-0.2, 4.6, 0]), reach = skull(me, mid), rows = 12, cols = 3;
  me.add(ways.map(([wide, ...marks], n) => {
    const spot = (t) => { const x = Math.min(t, 0.9999) * (marks.length - 1), i = Math.floor(x), k = x - i, [p, q, r, s] = [-1, 0, 1, 2].map((d) => marks[Math.min(marks.length - 1, Math.max(0, i + d))]);
      const [a, e, lift] = [0, 1, 2].map((j) => q[j] + 0.5 * k * (r[j] - p[j] + k * (2 * p[j] - 5 * q[j] + 4 * r[j] - s[j] + k * (3 * (q[j] - r[j]) + s[j] - p[j])))), [ar, er] = [a * Math.PI / 180, e * Math.PI / 180], way = [Math.cos(er) * Math.cos(ar), Math.sin(er), Math.cos(er) * Math.sin(ar)];
      return { way, at: add(mid, way, reach(mid, way) + lift) }; };
    const points = [], tris = [], uv = [];
    for (let r = 0; r <= rows; r++) {
      const t = r / rows, { way, at } = spot(t), across = unit(cross(sub(spot(Math.min(1, t + 0.03)).at, spot(Math.max(0, t - 0.03)).at), way)), w = wide * Math.min(1, 0.45 + 2.2 * t) * (1 - t ** 3);
      for (let c = 0; c <= cols; c++) { const s = c / cols - 0.5; points.push(add(add(at, across, s * w), way, -0.5 * Math.abs(s) * w * 0.5)); }
      if (r < rows) for (let c = 0; c < cols; c++) { const a = r * (cols + 1) + c, b = a + cols + 1; for (const q of [[a, a + 1, b + 1], [a, b + 1, b]]) { tris.push(q); uv.push(q.map((v) => [(v % (cols + 1)) / cols, Math.floor(v / (cols + 1)) / rows])); } }
    }
    return shell(points, tris, uv, { on: 'head', both: true, gloss, over: 1.1 + 0.05 * n, colour: combed(colour, wide * 7, n) });
  }));
};
/** Long hair tied at `at` that swings: it stands `out` from the head before it falls. In a plait, `turns` is how often it is crossed. */
export const tail = (me, { at, long: far, thick, out = 3, up = 1.2, turns = 0, colour, gloss = 0.34 }) => {
  const n = hanging(me, { from: 'head', at, way: [-0.12, -1, 0], long: far }), rows = turns ? turns * 3 : 16, sides = turns ? 8 : 14, points = [], weights = [], tris = [], uv = [];
  const line = (t) => add(at, [-out * (1 - Math.exp(-7 * t)) - 0.12 * far * t, up * Math.sin(Math.min(1, t * 5) * Math.PI) - far * Math.max(0, t - 0.03), 0]);
  for (let r = 0; r <= rows; r++) {
    const t = r / rows, along = unit(sub(line(t + 0.02), line(t))), a = unit(cross(along, [0, 0, 1])), r1 = thick * (0.38 + 0.62 * Math.sin(Math.min(1, t * 3.2) * Math.PI / 2)) * (1 - 0.75 * Math.max(0, t - 0.35) ** 1.4 / 0.55);
    for (let i = 0; i <= sides; i++) { const b = i / sides * 2 * Math.PI, lump = turns ? 0.78 + 0.34 * Math.abs(Math.sin(t * turns * Math.PI / 2 + (Math.sin(b) > 0 ? 0 : Math.PI / 2))) * (0.4 + 0.6 * Math.abs(Math.sin(b))) : 1 + 0.16 * Math.sin(b * 5 + t * 3) + 0.12 * (noise(i % sides, 9) - 0.5), ragged = r === rows ? (noise(i % sides, 4) - 0.3) * 2.6 : 0; points.push(add(add(add(line(t), a, Math.cos(b) * r1 * lump * 0.85), [0, 0, 1], Math.sin(b) * r1 * lump), along, ragged)); weights.push(hangs(n, 'head', t)); }
    if (r < rows) for (let i = 0; i < sides; i++) { const p = r * (sides + 1) + i, q = p + sides + 1; for (const s of [[p, p + 1, q + 1], [p, q + 1, q]]) { tris.push(s); uv.push(s.map((v) => [(v % (sides + 1)) / sides, Math.floor(v / (sides + 1)) / rows])); } }
  }
  const layer = shell(points, tris, uv, { on: 'head', both: true, gloss, over: 0.8, colour: turns ? ([u, v]) => { const side = Math.abs((u * 2) % 1 - 0.5) * 2, k = (v * turns / 2 + side * 0.45 + (u > 0.5 ? 0.5 : 0)) % 1; return times(colour, (0.55 + 0.6 * Math.sin(k * Math.PI)) * (0.9 + 0.2 * noise(Math.floor(k * 7), Math.floor(v * turns)))); } : combed(colour, 42) });
  return me.add({ ...layer, weights });
};
/** A head of hair cut to a line: `hem` is how high over the neck's joint it ends, `lift` how far it stands off the head, both
 *  a table by the way round in degrees (0 ahead, the back 180; from -180 where left and right differ), `locks` how many hang
 *  round it. */
export const mop = (me, { hem, lift, colour, locks = 22, points = 1.6, sweep = 0, ridge = 1, gloss = 0.3, over = 1 }) => {
  const h = me.at.head, mid = [h[0] - 0.2, h[1] + 4.6, 0], sides = locks * 4, rows = 11, reach = skull(me, mid);
  const grid = [], round = (i) => { const a = i / sides * 2 * Math.PI; return a > Math.PI ? a - 2 * Math.PI : a; };
  for (let i = 0; i < sides; i++) {
    const a = round(i), lock = Math.floor(i / 4), in4 = (i % 4) / 4, tip = Math.sin((in4 * 0.8 + 0.1 + 0.2 * noise(lock, 3)) * Math.PI) ** 1.2, own = noise(lock, 7), end = h[1] + table(hem, a) + points * (0.6 - tip * (0.7 + 0.8 * own));
    const path = [], arc = Math.PI / 2 * 7.4, down = Math.max(0, mid[1] - end), up = end > mid[1] ? Math.asin(Math.min(1, (end - mid[1]) / 7.4)) : 0, total = arc * (1 - up / (Math.PI / 2)) + down;
    for (let r = 0; r <= rows; r++) {
      const s = r / rows * total, turnBy = a + sweep * (r / rows) ** 2, low = s > arc, e = low ? 0 : Math.PI / 2 - s / 7.4, way = [Math.cos(e) * Math.cos(turnBy), Math.sin(e), Math.cos(e) * Math.sin(turnBy)], from = low ? [mid[0], mid[1] - (s - arc), 0] : mid;
      path.push({ from, way, d: reach(from, way) });
    }
    grid.push({ a, own, tip, path });
  }
  // (Smoothed round the head, so that it lies over the ears and not into every hollow.)
  const flat = grid.map((g, i) => g.path.map((_, r) => { let best = 0, sum = 0; for (let j = -3; j <= 3; j++) { const d = grid[(i + j + sides) % sides].path[r].d; best = Math.max(best, d); sum += d; } return 0.5 * best + 0.5 * sum / 7; }));
  const spots = [], tris = [], uv = [], n = rows + 1;
  grid.forEach((g, i) => g.path.forEach((p, r) => { const t = r / rows, out = flat[i][r] + table(lift, g.a) * (1.15 - 0.3 * t) * (0.85 + 0.2 * ridge * g.tip * t + 0.5 * ridge * (g.own - 0.3) * t) * Math.min(1, 0.55 + t * 2) * (r === rows ? 0.75 : 1); spots.push(add(p.from, p.way, out)); }));
  for (let i = 0; i < sides; i++) for (let r = 0; r < rows; r++) { const a = i * n + r, b = ((i + 1) % sides) * n + r; for (const q of [[a, a + 1, b + 1], [a, b + 1, b]]) { tris.push(q); uv.push(q.map((v) => [(v < i * n + n && v >= i * n ? i : i + 1) / sides, (v % n) / rows])); } }
  return shell(spots, tris, uv, { on: 'head', both: true, gloss, over, colour: ([u, v]) => { const x = u * locks, k = 0.7 * noise(Math.floor(u * locks * 7), 3) + 0.3 * noise(Math.floor(u * locks * 1.7), 5), dip = Math.abs((x % 1) - 0.5) * 2; return times(colour, (0.74 + 0.5 * k) * (1 - 0.3 * ridge * dip ** 4 * Math.min(1, v * 2)) * (1.15 - 0.3 * v)); } });
};
/** The front of the trunk: how far a point is from the middle line, or nothing behind. */
export const front = (p, n) => (p[0] > 1 && n[0] > -0.2 ? Math.abs(p[2]) : Infinity);
/** How far ahead or behind a point is of the seam down the outside of a leg. */
export const seam = (me, p) => {
  const [a, b, c] = ['thigh', 'shin', 'foot'].map((n) => me.at[n + (p[2] > 0 ? 'R' : 'L')]), [u, v] = p[1] > b[1] ? [a, b] : [b, c], k = Math.max(0, (u[1] - p[1]) / (u[1] - v[1]));
  return Math.abs(p[2]) > Math.abs(u[2] + (v[2] - u[2]) * k) ? Math.abs(p[0] - u[0] - (v[0] - u[0]) * k) : Infinity;
};
/** The front of the trunk again without its end, for cutting along: it runs on over the shoulder. */
export const across = (p) => Math.abs(p[2]) + 3 * Math.max(0, 1 - p[0]);
/** Cuts cloth off where the arm begins. */
export const armless = (w) => 8 * (0.4 - on(w, 'uarm', 'uarmB'));
/** The jacket of a karate suit, its sleeves torn off, or `sleeves` of the way down the forearm. */
export const karateJacket = (me, colour, { sleeves } = {}) => me.wear(sleeves ? 'clothes/male_casualsuit02' : CASUAL, {
  colour, over: 0.8, dye: { weave: sleeves ? 0 : 0.6 }, keep: (p, w, piece) => piece === 0 && (sleeves || on(w, 'uarm') < 0.6),
  grown: (p, w) => 0.7 + 0.9 * Math.max(0, 1 - Math.abs(p[1] - 13) / 13) * (1 - on(w, 'neck', 'clav')),
  cut: (p) => Math.min(across(p) - (p[1] - 14) * 0.34, sleeves ? (sleeves - me.down(p, 'farm' + (p[2] > 0 ? 'R' : 'L'))) * 18 : me.at.uarmR[2] - 1.4 + 1.8 * clouds(p, 0.9) - Math.abs(p[2])),
  // Crossed over the chest, the edges sewn thick, the armholes frayed.
  paint: ([r, g, b], p, n) => {
    const gap = (p[1] - 14) * 0.34, side = front(p, n), hem = Math.abs(p[2]) - (me.at.uarmR[2] - 1.4);
    const sewn = (d, wide) => 1 - 0.3 * Math.exp(-((d / wide) ** 2));
    let k = (side < gap + 3.1 ? 1.05 : 1) * sewn(side - gap - 3.1, 0.5);
    if (side < 50 && p[1] < 14) k *= sewn(p[2] - (14 - p[1]) * 0.28, 0.5);
    if (hem > -1.4 && !sleeves) k *= 0.84 + 0.26 * noise(Math.round(p[1] * 4), Math.round(p[0] * 4), 3);
    return times([r, g, b], k);
  },
});
/** What hangs of it below the belt. */
export const jacketTail = (me, colour) => trousers(me, colour, {
  dye: { weave: 0 }, over: 1.4, keep: (p, w, piece, low) => low === 0 && p[1] < 11 && p[1] > -12, cut: (p) => p[1] + 6.8 - 0.5 * clouds(p, 1), grown: (p) => 1.5 + Math.max(0, 8 - p[1]) * 0.13,
  paint: ([r, g, b], p) => times([r, g, b], p[1] < -5.6 || (p[0] > 0 && Math.abs(p[2] - 1.5 + p[1] * 0.1) < 0.3) ? 0.7 : 1),
});
/** Skin where hair grows on it: `k` 0 to 1. */
export const hairy = ([r, g, b, a], k, p, dark = [40, 28, 22]) => { const f = Math.min(1, k * (0.45 + 0.9 * clouds([p[0], p[1] * 0.5, p[2]], 0.5))); return [...mixed([r, g, b], dark, f), a]; };
/** A chin shaved this morning: the even shadow of what grows there, `k` 0 to 1. */
export const shaven = ([r, g, b, a], k, p, dark = [50, 43, 44]) => [...mixed([r, g, b], dark, k * (0.9 + 0.2 * clouds(p, 0.4))), a];
export const chestHair = (p, n) => { const s = front(p, n); return s > 9 ? 0 : 0.62 * Math.max(0, 1 - ((s / 8.5) ** 2 + ((p[1] - 24) / 8) ** 2)) + 0.4 * Math.max(0, 1 - s / 2.2) * (p[1] > 2 && p[1] < 20 ? 1 : 0); };
/** The lines between the muscles of chest and belly, `k` how deep. */
export const toned = ([r, g, b, a], p, k) => {
  if (p[0] < 1 || p[1] < 6 || p[1] > 29) return [r, g, b, a];
  const s = Math.abs(p[2]), y = p[1], line = (d, w) => Math.exp(-((d / w) ** 2));
  let d = 0.8 * line(s, 0.7) * ramp(y, 7, 10) * (1 - ramp(y, 25, 29)) + line(y - 18.4 - 0.05 * (s - 5) ** 2, 1) * ramp(s, 0.5, 2) * (1 - ramp(s, 9, 12));
  d += 0.8 * line(s - 5.2, 0.9) * ramp(y, 7, 9) * (1 - ramp(y, 16, 18));
  for (const row of [10, 13, 15.8]) d += 0.7 * line(y - row - 0.06 * s, 0.6) * (1 - ramp(s, 3.8, 5.2));
  for (const row of [13.5, 16, 18.5]) d += 0.5 * line(y - row + 0.5 * (s - 9), 0.6) * ramp(s, 6.5, 8) * (1 - ramp(s, 10.5, 12));
  const f = 1 - 0.26 * k * Math.min(1, d);
  return [r * f, g * f ** 1.2, b * f ** 1.15, a];
};
export const stubble = (p, me) => { const [x, y] = [p[0] - me.at.head[0], p[1] - me.at.head[1]]; return ramp(x, -1.5, 1.5) * ramp(y, -7, -4.5) * (1 - ramp(y - x * 0.12, 0.4, 2.2)); };
/** Gloves on the skin itself, fingertips bare: `from` how far down the forearm they begin, `to` how far down the hand they go. */
export const gloved = (c, p, me, colour, from = 0.82, to = 1.55) => {
  const s = p[2] > 0 ? 'R' : 'L', t = me.down(p, 'farm' + s);
  if (p[1] < -20 || t < from || Math.abs(p[2]) < me.at['farm' + s][2] * (s === 'R' ? 1 : -1) * 0.9 || me.down(p, 'hand' + s) > to) return c;
  const k = (0.82 + 0.3 * (c[0] + c[1] + c[2]) / 500) * (Math.abs(t - from - 0.03) < 0.02 ? 0.6 : 1);
  return times(colour, k);
};
