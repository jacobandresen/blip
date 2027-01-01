// Bodies dressed for Brawler: a person out of MakeHuman's assets, and the clothes, hair and skin that go on them. Places are in the
// game's pixels from between the hips of a figure at rest: x ahead, y up, z to its right.
import { readdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { BONES, add, ball, band, cross, dot, dress, dyed, eachTexel, hanging, hangs, long, makeBody, on, picture, readPart, shell, spike, strip, sub, unit } from './figure.mjs';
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
/** How clear or full a part on cards (brows, lashes) is at a place on the skin under it: what its picture says all round there. */
function strewn(layer) {
  const cells = new Map(), size = 0.22, key = (p) => p.map((v) => Math.floor(v / size)).join();
  layer.tris.forEach((t, i) => {
    const at = t.map((v) => layer.sets.fist[v]), n = Math.min(40, Math.ceil(Math.max(long(sub(at[1], at[0])), long(sub(at[2], at[0])), long(sub(at[2], at[1]))) / 0.08));
    for (let j = 0; j <= n; j++) for (let k = 0; j + k <= n; k++) {
      const w = [j / n, k / n, 1 - (j + k) / n], mix = (list) => list[0].map((_, c) => list.reduce((s, v, m) => s + v[c] * w[m], 0)), p = mix(at), c = key(p);
      if (!cells.has(c)) cells.set(c, []);
      cells.get(c).push([p, layer.colour(mix(layer.uv[i]), p, [0, 1, 0])[3]]);
    }
  });
  return (p) => {
    let sum = 0, all = 1e-3;
    for (let i = 0; i < 27; i++) for (const [q, a] of cells.get(key(add(p, [i % 3 - 1, Math.floor(i / 3) % 3 - 1, Math.floor(i / 9) - 1], size))) ?? []) { const k = Math.max(0, 1 - long(sub(p, q)) / size) ** 2; sum += a * k; all += k; }
    return sum / all;
  };
}

/** The hollows of a face worked into its picture: the game lights a smoother head than it is (`smooth` for `fine` ways), so what a
 *  lid, a lip or a nostril would keep of a light from above and ahead is painted on, `much` of it. */
function relief(layer, { px, w, h }, fine, much) {
  const way = unit([0.62, 0.78, 0]), own = layer.ways.fist, less = fine.map((n, v) => dot(n, way) - dot(own[v], way));
  const done = new Uint8Array(w * h);
  layer.tris.forEach((t, i) => {
    if (t.every((v) => Math.abs(less[v]) < 0.01)) return;
    eachTexel(layer.uv[i].map(([u, v]) => [u * w, (1 - v) * h]), w, h, 0, (x, y, ...k) => {
      if (done[y * w + x]++) return;
      const o = (y * w + x) * 4, cap = Math.max(1, 248 / Math.max(px[o], 1)), f = 1 + much * Math.max(-0.9, Math.min(0.5, t.reduce((s, v, n) => s + less[v] * k[n], 0)));
      for (let c = 0; c < 3; c++) px[o + c] *= f > 1 ? Math.min(f, cap) : f ** [0.85, 1.05, 1.1][c];
    });
  });
}

/** How shiny hair is to the game: not at all (its light is painted, and what shines a little more is lit as skin). */
const HAIR = 0.1;
/** The light along combed hair, in the hair's own colour: a ring round the crown where it turns from the light above to the eye, broken up
 *  by the strands (`way` it faces, `strand` 0 to 1). */
const sheen = (c, [, y], strand) => { const ring = (0.35 + strand) * Math.exp(-(((y - 0.62) / 0.2) ** 2)), k = 0.92 * (1 + 0.75 * ring + 0.25 * Math.max(0, y)); return [11, 12, 14].map((sky, i) => c[i] * k + sky * ring); };

/** What blood and weather do to a face: red in the cheeks, the nose and the ears, paler on the brow, darker under the eyes, and no
 *  two places quite alike. */
const flushed = ([r, g, b, a], [x, y, z], k, p) => {
  if (y < -7) return [r, g, b, a];
  const spot = (cy, cz, high, wide) => 1 - ramp(Math.hypot((y - cy) / high, (Math.abs(z) - cz) / wide), 0.3, 1), ahead = ramp(x, 2, 5);
  const red = k * (ahead * (0.75 * spot(0.6, 3.6, 2.4, 2.4) + 0.35 * spot(0.8, 0, 1.6, 1.4) + 0.35 * spot(-4.4, 0, 1.4, 2)) + 0.8 * ramp(Math.abs(z), 5.4, 6.2) * (1 - ramp(Math.abs(y - 2), 2, 4))) + 0.5 * k * (clouds(p, 1.3, 5) - 0.5);
  const pale = 0.05 * ahead * spot(6.6, 0, 2.4, 4.5) + 0.16 * ahead * spot(-1.75, 0, 0.55, 1.3) - 0.13 * ahead * spot(2.0, 1.9, 0.8, 1.5) + 0.07 * (clouds(p, 0.32, 2) - 0.5);
  return [r * (1 + pale + 0.05 * red), g * (1 + pale - 0.13 * red), b * (1 + pale - 0.11 * red), a];
};

/** An eye as a place on its ball shows it, `way` from its middle: the white, never white, pinker into the corners and in the shadow of
 *  the lid; the iris with its dark edge and its rays; the pupil; and a window's light on it. */
const eyeball = (iris) => (way) => {
  const off = Math.acos(Math.min(1, Math.max(-1, way[0]))), round = Math.atan2(way[1], way[2]), lid = 1 - 0.55 * ramp(way[1], 0.02, 0.42), corner = ramp(Math.abs(way[2]), 0.35, 0.8);
  const white = [222 - 26 * corner, 212 - 62 * corner, 204 - 62 * corner];
  if (Math.hypot(way[1] - 0.24, way[2] + 0.14) < 0.085) return [246, 246, 244, 1];
  const rays = 0.8 + 0.45 * noise(Math.floor(round * 14)) * ramp(off, 0.18, 0.34) + 0.35 * ramp(-way[1], -0.1, 0.4), edge = ramp(off, 0.40, 0.50);
  const inner = iris.map((c) => c * rays * (1 - 0.72 * edge)), pupil = 1 - ramp(off, 0.17, 0.22), outer = ramp(off, 0.50, 0.57);
  return [0, 1, 2].map((i) => ((inner[i] * (1 - pupil) + 9 * pupil) * (1 - outer) + white[i] * outer) * lid).concat(1);
};
/** No face is the same on both sides: a little of MakeHuman's uneven brows, cheeks, eyes, jaws, mouths and noses, by `seed`. */
const uneven = (seed) => Object.fromEntries(['brown-1', 'cheek-1', 'eye-2', 'eye-4', 'jaw-1', 'mouth-1', 'nose-1', 'nose-3'].map((part, k) => [`asym/asym-${part}-${noise(k, seed) < 0.5 ? 'l' : 'r'}`, 0.12 + 0.2 * noise(k, seed + 7)]));
const IRIS = { brown: [84, 50, 28], grey: [98, 104, 106], blue: [70, 92, 112], green: [84, 94, 58], brownlight: [116, 76, 42], lightblue: [92, 114, 130], ice: [116, 130, 138] };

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
  function somebody({ skin, mesh = 'male_muscle_13290', eyes = 'brown', brows = 'eyebrow001', browed = 0.8, lashes, flush = 0.35, hair, paint = (c) => c, grown, make = {}, ...who }) {
    const made = makeBody(body, { ...who, more: { ...uneven(skin.length + 10 * (who.weight ?? 0.5) + (who.muscle ?? 1)), ...who.more } }, { lengths: LENGTHS, grow: who.grow ?? 7.2 });
    const at = Object.fromEntries(BONES.map((b, i) => [b, made.joints[i][0]])), end = Object.fromEntries(BONES.map((b, i) => [b, made.joints[i][1]]));
    const wear = (own, how) => dress(made, own, how), own = part('proxymeshes/' + mesh);
    const bare = picture(first(skin.includes('_cc0/') ? join(assets, skin) : join(system, 'skins', skin)), 2048);
    bare.px = bare.px.slice();
    /** How far down a limb a point is, 0 to 1 and on: (point, bone). */
    const down = (p, b) => { const d = sub(end[b], at[b]); return dot(sub(p, at[b]), d) / dot(d, d); };
    const me = { made, at, end, down, joints: made.joints, loose: [], layers: [], make: { worth: (v) => 1 + 7 * on(v.w, 'head') + 1.5 * on(v.w, 'hand') + (v.hair ? 8 : 0) + (v.inside ? 12 : 60) * features(sub(v.p, at.head)), dense: (v) => 1 + (v.front ? 5.8 : 1.2) * on(v.w, 'head') + 0.4 * on(v.w, 'hand'), budget: 2800, side: 576, ...make } };
    /** Adds what is worn: a layer or several. */
    me.add = (...layers) => { me.layers.push(...layers.flat()); return layers[0]; };
    /** Clothes from a part, in `colour` if given. */
    me.wear = (path, { colour, dye, ...how } = {}) => { const p = part(path); return me.add(wear(p, { both: true, gloss: 0.03, ...(colour && { picture: recoloured(p, colour, dye), dyed: true }), ...how })); };
    /** Something that fits like a skin: the body's own shape where `keep` says, a little off it. */
    me.tight = (how) => me.add(wear({ ...own, picture: undefined }, { gloss: 0.1, over: 0.6, grown: () => 0.5, ...how }));
    /** A cuff round a limb at `t` of the way down it. */
    me.cuff = (b, t, how) => { const d = sub(end[b], at[b]); return me.add(band(me.skin, { at: add(at[b], d, t), up: d, near: 9, over: 1.6, sides: 18, ...how })); };
    // Hair on cards over a scalp of its colour.
    const locks = hair?.cut && wear(part('hair/' + hair.cut), { both: true, cards: true, hair: true, gloss: HAIR, over: 0.6, keep: hair.keep, grown: hair.grown, moved: hair.moved && ((p) => hair.moved(p, at.head)),
      paint: ([r, g, b, a], p, n) => { const k = (r * 0.3 + g * 0.59 + b * 0.11) / (hair.light ?? 60); return [...sheen(hair.colour.map((c) => c * (0.3 + 0.7 * k)), n, Math.min(0.5, k * 0.35) - 0.2), Math.max(0, Math.min(1, (a - 0.3) * 3))]; } });
    const near = locks && nearest(locks.tris.flatMap((t, i) => t.filter((_, k) => locks.colour(locks.uv[i][k], [0, 0, 0], [0, 1, 0])[3] > 0.8)).map((v) => locks.sets.fist[v]));
    // The brows are on the skin too, and lips no redder than they are.
    const brow = hair && strewn(dress(made, part('eyebrows/' + brows), {}));
    // The line that lashes draw along the lid.
    const lash = lashes && dress(made, part('eyelashes/' + lashes), { both: true, thin: true, cards: true, over: 0.7, paint: (c) => [16, 12, 13, c[3]] }), lid = lash && strewn(lash);
    me.skin = me.add(dress(made, own, { gloss: 0.42, grown, picture: bare, front: ([x, y]) => x > at.head[0] + 1.5 && y > at.head[1] - 5.5 && y < at.head[1] + 9.5, apart: ([x, y]) => x > at.head[0] + 2 && y > at.head[1] - 4 && y < at.head[1] + 5.5, paint: (c, p, n) => {
      const red = 1.6 * Math.max(0, c[0] / (c[1] + 1) - 1.42) * (who.man ?? 1), out = paint(flushed([c[0] * (1 - 0.25 * Math.min(1, red)), c[1] * (1 + 0.12 * Math.min(1, red)), c[2], c[3]], sub(p, at.head), flush, p), p, n, me);
      if (hair && Math.abs(p[1] - at.head[1] - 4.3) < 2.5 && p[0] > at.head[0] + 3) { const k = browed * ramp(brow(p), 0.05, 0.42); if (k > 0) return [...mixed(out, hair.colour.map((v) => v * 0.48), k), out[3]]; }
      if (lid && p[0] > at.head[0] + 3) { const k = 0.8 * lid(p); if (k > 0) return [...mixed(out, [24, 16, 17], k), out[3]]; }
      if (hair?.hem ?? hair?.line) { const [x, y, z] = sub(p, at.head), k = y < -6 ? 0 : ramp(y - table(hair.hem ?? hair.line, Math.atan2(z, x + 0.2)) - (hair.line ? 0.5 * clouds(p, 0.5) + 0.8 * noise(Math.floor(Math.atan2(z, x + 0.2) * 34), 3) - 0.3 : 0), -0.3, 0.7); return [...mixed(out, hair.colour.map((v) => v * 0.6), k * (hair.scalp ?? 1)), out[3]]; }
      if (!near || p[1] < at.head[1] - 2) return out;
      const k = Math.max(0, Math.min(1, ((hair.root ?? 1.3) - near(p)) / 0.6)) * (hair.scalp ?? 1);
      return [0, 1, 2].map((i) => out[i] * (1 - k) + hair.colour[i] * 0.55 * k).concat(out[3]);
    } }));
    // A face takes the light as a smooth head would, with a part of its own hollows: on so few points every lid and lip was a wedge
    // of shadow.
    const smooth = (layer, k, from = 0.5) => { for (const [set, ways] of Object.entries(layer.ways)) ways.forEach((way, v) => {
      const [x, y, z] = sub(layer.sets[set][v], at.head), much = k(sub(layer.sets.fist[v], at.head)) * Math.min(1, on(layer.weights[v], 'head') * 1.2) * ramp(x, from, from + 2.5);
      if (much > 0) ways[v] = unit(way.map((n, i) => n * (1 - much) + much * unit([(x + 0.5) / 52, (y - 3.5) / 81, z / 38])[i]));
    }); };
    // (Hair too, or every lock of it caught the light on its own, like scales.)
    me.rounded = (layer) => { smooth(layer, ([x, y]) => 0.75 * ramp(y, -3, 1) * ramp(x, -10, -7), -99); return layer; };
    const fine = me.skin.ways.fist.slice();
    smooth(me.skin, (p) => (features(p) ? 0.92 : (who.man ?? 1) ? 0.55 : 0.78));
    relief(me.skin, bare, fine, 0.3 + 0.3 * (who.man ?? 1));
    if (locks && !hair.shaved) me.add(me.rounded(locks));
    if (hair?.hem) me.add(mop(me, hair));
    const balls = me.add(dress(made, part('eyes/low-poly'), { picture: { w: 1, h: 1, px: [0, 0, 0, 255] }, gloss: 0.9, over: -0.4, open: 0.8, paint: (c, p) => seen(unit(sub(p, mids[p[2] > 0 ? 1 : 0]))) })), seen = eyeball(IRIS[eyes]);
    const mids = [-1, 1].map((s) => { const of = balls.sets.fist.filter((p) => p[2] * s > 0); return [0, 1, 2].map((k) => (Math.min(...of.map((p) => p[k])) + Math.max(...of.map((p) => p[k]))) / 2); });
    if (lash) smooth(me.add(lash), () => 1);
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
/** Hair ends strand by strand: how much of one (`own`, 0 to 1) is left at `v` of the way along, from `ends` on. */
const frayed = (v, own, ends) => 1 - ramp(v, ends + (1 - ends) * own * 0.8, ends + (1 - ends) * (0.35 + own * 0.8));
/** The colour of combed hair at a place across it (`u`, `strands` of them) and along it. */
const combed = (colour, strands, seed = 0, ends = 0.85) => ([u, v], p, n) => {
  const own = noise(Math.floor(u * strands), 3 + seed), k = 0.55 + 0.5 * own + 0.28 * noise(Math.floor(u * strands * 0.3), 5 + seed) + 0.2 * Math.sin(v * 7 + 4 * noise(Math.floor(u * strands * 0.2), seed)) ** 2;
  return [...sheen(colour.map((c) => c * k), n, own), frayed(v, noise(Math.floor(u * strands), 13 + seed), ends)];
};
/** Single locks that lie on the head: each a way over it, in [degrees round (0 ahead, 90 its right), degrees up, how far off the
 *  skin], `wide` where it is widest, thin at its end. */
export const locks = (me, ways, { colour }) => {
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
    return me.rounded(shell(points, tris, uv, { on: 'head', both: true, hair: true, gloss: HAIR, over: 1.1 + 0.05 * n, colour: combed(colour, wide * 7, n, 0.72) }));
  }));
};
/** Long hair tied at `at` that swings: it stands `out` from the head before it falls. In a plait, `turns` is how often it is crossed. */
export const tail = (me, { at, long: far, thick, out = 3, up = 1.2, turns = 0, colour }) => {
  const n = hanging(me, { from: 'head', at, way: [-0.12, -1, 0], long: far }), rows = turns ? turns * 3 : 16, sides = turns ? 8 : 14, points = [], weights = [], tris = [], uv = [];
  const line = (t) => add(at, [-out * (1 - Math.exp(-7 * t)) - 0.12 * far * t, up * Math.sin(Math.min(1, t * 5) * Math.PI) - far * Math.max(0, t - 0.03), 0]);
  for (let r = 0; r <= rows; r++) {
    const t = r / rows, along = unit(sub(line(t + 0.02), line(t))), a = unit(cross(along, [0, 0, 1])), r1 = thick * (0.38 + 0.62 * Math.sin(Math.min(1, t * 3.2) * Math.PI / 2)) * (1 - 0.75 * Math.max(0, t - 0.35) ** 1.4 / 0.55);
    for (let i = 0; i <= sides; i++) { const b = i / sides * 2 * Math.PI, lump = turns ? 0.78 + 0.34 * Math.abs(Math.sin(t * turns * Math.PI / 2 + (Math.sin(b) > 0 ? 0 : Math.PI / 2))) * (0.4 + 0.6 * Math.abs(Math.sin(b))) : 1 + 0.16 * Math.sin(b * 5 + t * 3) + 0.12 * (noise(i % sides, 9) - 0.5), ragged = r === rows ? (noise(i % sides, 4) - 0.3) * 2.6 : 0; points.push(add(add(add(line(t), a, Math.cos(b) * r1 * lump * 0.85), [0, 0, 1], Math.sin(b) * r1 * lump), along, ragged)); weights.push(hangs(n, 'head', t)); }
    if (r < rows) for (let i = 0; i < sides; i++) { const p = r * (sides + 1) + i, q = p + sides + 1; for (const s of [[p, p + 1, q + 1], [p, q + 1, q]]) { tris.push(s); uv.push(s.map((v) => [(v % (sides + 1)) / sides, Math.floor(v / (sides + 1)) / rows])); } }
  }
  const layer = shell(points, tris, uv, { on: 'head', both: true, hair: true, gloss: HAIR, over: 0.8, colour: turns ? ([u, v], p, n) => { const side = Math.abs((u * 2) % 1 - 0.5) * 2, k = (v * turns / 2 + side * 0.45 + (u > 0.5 ? 0.5 : 0)) % 1; const own = noise(Math.floor(k * 9), Math.floor(v * turns)); return [...sheen(colour.map((c) => c * (0.5 + 0.6 * Math.sin(k * Math.PI)) * (0.85 + 0.3 * own)), n, own), 1]; } : combed(colour, 42) });
  return me.add({ ...layer, weights });
};
/** A head of hair cut to a line: `hem` is how high over the neck's joint it ends, `lift` how far it stands off the head, both
 *  a table by the way round in degrees (0 ahead, the back 180; from -180 where left and right differ), `locks` how many hang
 *  round it. */
export const mop = (me, { hem, lift, colour, locks = 22, points = 1.6, sweep = 0, ridge = 1, over = 1 }) => {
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
  // (All of it starts from one place at the crown.)
  for (let i = 0; i < sides; i++) for (let r = 0; r < rows; r++) { const a = i * n + r, b = ((i + 1) % sides) * n + r; for (const q of r ? [[a, a + 1, b + 1], [a, b + 1, b]] : [[a, a + 1, b + 1]]) { tris.push(q.map((v) => (v % n ? v : 0))); uv.push(q.map((v) => [(v < i * n + n && v >= i * n ? i : i + 1) / sides, (v % n) / rows])); } }
  return shell(spots, tris, uv, { on: 'head', both: true, hair: true, gloss: HAIR, over, colour: ([u, v], p, way) => {
    const x = u * locks, own = noise(Math.floor(u * locks * 9), 3), k = 0.65 * own + 0.35 * noise(Math.floor(u * locks * 2.3), 5), dip = Math.abs((x % 1) - 0.5) * 2;
    return [...sheen(colour.map((c) => c * (0.62 + 0.62 * k) * (1 - 0.3 * ridge * dip ** 4 * Math.min(1, v * 2)) * (1.12 - 0.24 * v)), way, own), frayed(v, noise(Math.floor(u * locks * 9), 11), 0.8)];
  } });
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
