// A figure for a game out of MakeHuman's body and clothes: shaped, dressed, its limbs brought to the game's lengths, and
// everything it wears on one picture. Reads pictures with ImageMagick (`magick`).
import { execFileSync } from 'node:child_process';
import { fitted, jointsOf, readPart, shaped } from './makehuman.mjs';

const SIDE = ['clav', 'uarm', 'uarmB', 'farm', 'farmB', 'hand', 'thigh', 'thighB', 'shin', 'foot', 'toe'];
export const BONES = ['pelvis', 'belly', 'chest', 'neck', 'head', ...SIDE.map((b) => b + 'R'), ...SIDE.map((b) => b + 'L')];
const bone = Object.fromEntries(BONES.map((b, i) => [b, i]));

/** (The second half of an arm or a thigh is a bone of its own, which rolls further than the first.) */
const whole = (name) => name.replace(/B(?=[RL]?$)/, '');

/** Which of the game's bones one of MakeHuman's 163 belongs to. */
function boneOf(name) {
  const side = name.endsWith('.L') ? 'L' : 'R';
  const limb = [[/^(clavicle|shoulder)/, 'clav'], [/^upperarm01/, 'uarm'], [/^upperarm/, 'uarmB'], [/^lowerarm01/, 'farm'], [/^lowerarm/, 'farmB'],
    [/^(wrist|metacarpal|finger)/, 'hand'], [/^upperleg01/, 'thigh'], [/^upperleg/, 'thighB'],
    [/^lowerleg/, 'shin'], [/^foot/, 'foot'], [/^toe/, 'toe']].find(([re]) => re.test(name));
  if (limb) return bone[limb[1] + side];
  if (/^(root|pelvis|spine05)/.test(name)) return bone.pelvis;
  if (/^spine0[34]/.test(name)) return bone.belly;
  if (/^(spine0[12]|breast)/.test(name)) return bone.chest;
  return name.startsWith('neck') ? bone.neck : bone.head;
}
/** The joint each bone turns about, and the one it reaches to. */
const REACH = {
  pelvis: ['hips', 'spine04'], belly: ['spine04', 'spine02'], chest: ['spine02', 'neck01'], neck: ['neck01', 'head'], head: ['head', 'crown'],
  clav: ['clavicle', 'upperarm01'], uarm: ['upperarm01', 'lowerarm01'], farm: ['lowerarm01', 'wrist'], hand: ['wrist', 'finger3-1'],
  thigh: ['upperleg01', 'lowerleg01'], shin: ['lowerleg01', 'foot'], foot: ['foot', 'toe2-1'], toe: ['toe2-1', 'tip'],
};
const PARENT = { belly: 'pelvis', chest: 'belly', neck: 'chest', head: 'neck', clav: 'chest', uarm: 'clav', farm: 'uarm', hand: 'farm', thigh: 'pelvis', shin: 'thigh', foot: 'shin', toe: 'foot' };

const add = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const long = (a) => Math.hypot(...a);
const unit = (a) => { const d = long(a) || 1; return a.map((v) => v / d); };
/** `v` turned by `angle` about `axis` through `at`. */
function turned(v, at, axis, angle) {
  const p = sub(v, at), [c, s] = [Math.cos(angle), Math.sin(angle)], x = cross(axis, p), d = dot(axis, p) * (1 - c);
  return [0, 1, 2].map((k) => at[k] + p[k] * c + x[k] * s + axis[k] * d);
}

/** A picture as it is in memory: `px` red, green, blue and alpha, 0 to 255. */
export function picture(path, w, h = w) {
  const px = execFileSync('magick', [path, '-resize', `${w}x${h}!`, '-depth', '8', 'rgba:-'], { maxBuffer: 1 << 28 });
  return { w, h, px: new Uint8ClampedArray(px) };
}

/** Every texel a triangle covers, with its three shares; `edge` texels past its sides too. */
export function eachTexel(tri, w, h, edge, visit) {
  const [[ax, ay], [bx, by], [cx, cy]] = tri;
  const area = (bx - ax) * (cy - ay) - (cx - ax) * (by - ay);
  if (Math.abs(area) < 1e-9) return;
  const size = [long([bx - ax, by - ay, 0]), long([cx - bx, cy - by, 0]), long([ax - cx, ay - cy, 0])];
  const slack = size.map((s) => edge * s / Math.abs(area));
  const range = (lo, hi, n) => [Math.max(0, Math.floor(lo - edge)), Math.min(n - 1, Math.ceil(hi + edge))];
  const [x0, x1] = range(Math.min(ax, bx, cx), Math.max(ax, bx, cx), w), [y0, y1] = range(Math.min(ay, by, cy), Math.max(ay, by, cy), h);
  for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) {
    const [px, py] = [x + 0.5, y + 0.5];
    const c = ((bx - ax) * (py - ay) - (by - ay) * (px - ax)) / area, a = ((cx - bx) * (py - by) - (cy - by) * (px - bx)) / area, b = 1 - a - c;
    if (c >= -slack[0] && a >= -slack[1] && b >= -slack[2]) visit(x, y, a, b, c);
  }
}

/** The faces a fighter makes, in MakeHuman's units of expression. */
const both = (name, k) => ({ [name.replace('*', 'left')]: k, [name.replace('*', 'right')]: k });
export const MOODS = {
  shout: { 'mouth-open': 0.75, 'mouth-upward-retraction': 0.5, ...both('eyebrows-*-down', 0.9), ...both('nose-*-elevation', 0.6), 'nose-compression': 0.5 },
  hurt: { 'mouth-open': 0.3, 'mouth-retraction': 0.7, 'mouth-depression-retraction': 0.6, ...both('eye-*-closure', 0.65), ...both('eyebrows-*-down', 1), 'nose-compression': 0.7 },
  happy: { 'mouth-corner-puller': 0.9, 'mouth-part-later': 0.2, ...both('eye-*-slit', 0.3) },
  blink: { ...both('eye-*-closure', 1) },
};

/** The way the palm of a hand faces. */
function palmOf(joints, side) {
  const at = (name) => joints[`${name}.${side}____head`], knuckle = at('finger3-1');
  const palm = unit(cross(sub(knuckle, at('wrist')), sub(at('finger5-1'), at('finger2-1'))));
  return dot(palm, sub(joints[`finger3-3.${side}____tail`], knuckle)) < 0 ? palm.map((v) => -v) : palm;
}

/** Fists: every finger rolled up toward the palm, by `curl` (1 a fist). */
function curled(body, points, joints, curl) {
  const out = points.map((p) => p);
  for (const side of ['L', 'R']) {
    const at = (name) => joints[`${name}.${side}____head`];
    const across = sub(at('finger5-1'), at('finger2-1'));
    const palm = palmOf(joints, side);
    const moves = {};
    for (let f = 1; f <= 5; f++) {
      const chain = [1, 2, 3].map((k) => at(`finger${f}-${k}`));
      const ahead = unit(sub(chain[1], chain[0]));
      const toward = f === 1 ? unit(add(palm, unit(across), 0.9)) : palm;
      const axis = unit(cross(ahead, toward));
      const angles = (f === 1 ? [0.55, 0.75, 0.9] : [1.35, 1.75, 1.0]).map((a) => a * curl);
      for (let k = 1; k <= 3; k++) {
        moves[`finger${f}-${k}.${side}`] = (v) => { for (let n = k; n >= 1; n--) v = turned(v, chain[n - 1], axis, angles[n - 1]); return v; };
      }
    }
    const sum = new Map();
    for (const [name, list] of Object.entries(body.weights)) if (name.endsWith('.' + side) && /^(finger|metacarpal|wrist)/.test(name)) {
      for (const [v, w] of list) {
        const s = sum.get(v) ?? [0, 0, 0, 0], p = moves[name] ? moves[name](points[v]) : points[v];
        sum.set(v, [s[0] + p[0] * w, s[1] + p[1] * w, s[2] + p[2] * w, s[3] + w]);
      }
    }
    for (const [v, [x, y, z, w]] of sum) out[v] = [0, 1, 2].map((k) => points[v][k] * (1 - w) + [x, y, z][k]);
  }
  return out;
}

/** A body in the game's proportions. `lengths` gives thigh, shin, uarm, farm and the trunk in game pixels, `grow` how many
 *  game pixels a decimetre is. */
export function makeBody(body, who, { lengths, grow }) {
  const raw = shaped(body, who), mood = (more) => shaped(body, { ...who, more: { ...who.more, ...Object.fromEntries(Object.entries(more).map(([k, v]) => ['expression/units/caucasian/' + k, v])) } });
  const joints = jointsOf(body, raw);
  const at = (name, side) => {
    if (name === 'hips') return joints['upperleg01.L____head'].map((v, k) => (v + joints['upperleg01.R____head'][k]) / 2);
    if (name === 'crown') return joints['head____tail'];
    if (name === 'tip') return joints[`toe2-3.${side}____tail`];
    return joints[`${name}${side ? '.' + side : ''}____head`] ?? joints[`${name}____head`];
  };
  const from = {}, to = {}, end = {}, stretch = {};
  for (const b of BONES) if (whole(b) === b) {
    const side = /[a-z][RL]$/.test(b) ? b.at(-1) : '', kind = side ? b.slice(0, -1) : b;
    const [p, q] = REACH[kind].map((n) => at(n, side));
    from[b] = p;
    const reach = sub(q, p), want = ['pelvis', 'belly', 'chest'].includes(kind) ? lengths.trunk / (long(sub(at('neck01'), at('hips'))) * grow) : lengths[kind] ? lengths[kind] / (long(reach) * grow) : 1;
    // (Thicker or thinner, but as long as the skeleton has it.)
    const axis = unit(reach), thick = who.sizes?.[kind] ?? 1, far = lengths[kind] || kind === 'belly' || kind === 'chest' || kind === 'pelvis' ? want : want * thick;
    stretch[b] = (v) => { const d = dot(v, axis); return add(v.map((k) => k * thick), axis, (far - thick) * d).map((k) => k * grow); };
    const parent = PARENT[kind] && (bone[PARENT[kind] + side] !== undefined ? PARENT[kind] + side : PARENT[kind]);
    to[b] = parent ? add(to[parent], stretch[parent](sub(p, from[parent]))) : [0, 0, 0];
    end[b] = add(to[b], stretch[b](reach));
  }
  // (The game looks along x, up is y, and the right hand is toward the viewer.)
  const inGame = ([x, y, z]) => [z, y, -x];
  const share = body.points.map(() => new Map());
  for (const [name, list] of Object.entries(body.weights)) for (const [v, w] of list) share[v].set(boneOf(name), (share[v].get(boneOf(name)) ?? 0) + w);
  const moved = (p, w) => {
    let sum = [0, 0, 0], all = 0;
    for (const [b, k] of w) { const n = whole(BONES[b]); sum = add(sum, add(to[n], stretch[n](sub(p, from[n]))), k); all += k; }
    return inGame(sum.map((v) => v / (all || 1)));
  };
  const sets = { fist: curled(body, raw, joints, 1), open: curled(body, raw, joints, who.curl ?? 0.22) };
  for (const [name, more] of Object.entries(MOODS)) sets[name] = curled(body, mood(more), joints, 1);
  // Which way each bone's side faces: across the hinge of an elbow, out of the palm of a hand, to the right for the rest.
  const place = Object.fromEntries(BONES.map((b) => [b, [inGame(to[whole(b)]), inGame(end[whole(b)])]]));
  const side = (b) => {
    const s = b.at(-1), run = (n) => sub(place[n + s][1], place[n + s][0]);
    if (/^[uf]arm/.test(b)) return unit(cross(run('uarm'), run('farm')));
    if (/^hand/.test(b)) return inGame(palmOf(joints, s));
    return [0, 0, 1];
  };
  return { body, raw, sets, share, moved, joints: BONES.map((b) => [...place[b], side(b)]) };
}

/** The weights of a part's points, from what they hang on: the three bones that count most. */
function weightsOf(part, share) {
  return part.hang.map(({ on, share: s }) => {
    const sum = new Map();
    on.forEach((v, i) => { for (const [b, w] of share[v]) sum.set(b, (sum.get(b) ?? 0) + w * s[i]); });
    const best = [...sum].filter(([, w]) => w > 0.01).sort((a, b) => b[1] - a[1]).slice(0, 3), all = best.reduce((n, [, w]) => n + w, 0) || 1;
    return new Map(best.map(([b, w]) => [b, w / all]));
  });
}

/** The way each point faces, from the triangles round it. */
function facing(points, tris) {
  const out = points.map(() => [0, 0, 0]);
  for (const t of tris) { const [a, b, c] = t.map((v) => points[v]), n = cross(sub(b, a), sub(c, a)); for (const v of t) out[v] = add(out[v], n); }
  return out.map(unit);
}

/** The separate pieces of a part (a shirt, trousers), from the highest down: which one each point is in. */
function piecesOf(part) {
  const root = part.points.map((_, i) => i);
  const find = (i) => { while (root[i] !== i) i = root[i] = root[root[i]]; return i; };
  for (const f of part.faces) for (const [v] of f) root[find(v)] = find(f[0][0]);
  const mean = new Map();
  part.points.forEach(([, y], i) => { const m = mean.get(find(i)) ?? [0, 0]; mean.set(find(i), [m[0] + y, m[1] + 1]); });
  const order = [...mean].filter(([, m]) => m[1] > 8).sort((a, b) => b[1][0] / b[1][1] - a[1][0] / a[1][1]).map(([r]) => r);
  return part.points.map((_, i) => order.indexOf(find(i)));
}

/** A texel of a picture at a place, between its four nearest. */
export function look({ w, h, px }, [u, v]) {
  const x = Math.min(Math.max(u, 0), 1) * w - 0.5, y = (1 - Math.min(Math.max(v, 0), 1)) * h - 0.5;
  const x0 = Math.floor(x), y0 = Math.floor(y), out = [0, 0, 0, 0];
  for (const [i, j, k] of [[0, 0, (1 - x + x0) * (1 - y + y0)], [1, 0, (x - x0) * (1 - y + y0)], [0, 1, (1 - x + x0) * (y - y0)], [1, 1, (x - x0) * (y - y0)]]) {
    const at = (Math.min(Math.max(y0 + j, 0), h - 1) * w + Math.min(Math.max(x0 + i, 0), w - 1)) * 4;
    for (let c = 0; c < 4; c++) out[c] += px[at + c] * k;
  }
  out[3] /= 255;
  return out;
}

/** A part worn by a made body. `keep` chooses points by place, weights and piece (counted from the highest, then from the
 *  lowest), `grown` moves them outward by game pixels, `moved` anywhere, `cut` cuts it off where it goes below nothing, `paint` gives the colour from the part's own, the
 *  place in the game's rest pose and the way it faces. */
export function dress(made, part, { keep = () => true, grown, moved, cut, paint = (c) => c, picture: own, ...rest } = {}) {
  const weights = weightsOf(part, made.share), piece = piecesOf(part), lowest = Math.max(...piece);
  const sets = Object.fromEntries(Object.entries(made.sets).map(([name, raw]) => [name, fitted(part, raw).map((p, i) => made.moved(p, weights[i]))]));
  const tris = [], uv = [];
  for (const f of part.faces) {
    if (!f.every(([v]) => keep(sets.fist[v], weights[v], piece[v], lowest - piece[v]))) continue;
    for (let i = 1; i + 1 < f.length; i++) { const t = [f[0], f[i], f[i + 1]]; tris.push(t.map(([v]) => v)); uv.push(t.map(([, u]) => part.places[u])); }
  }
  if (grown) for (const [name, points] of Object.entries(sets)) {
    const n = facing(points, tris);
    sets[name] = points.map((p, i) => add(p, n[i], grown(p, weights[i], n[i])));
  }
  if (moved) for (const [name, points] of Object.entries(sets)) sets[name] = points.map(moved);
  const ways = Object.fromEntries(Object.entries(sets).map(([name, points]) => [name, facing(points, tris)]));
  if (cut) scissors({ sets, ways, weights, tris, uv }, cut);
  const px = own ?? (part.picture && picture(part.picture, 1024));
  return { sets, ways, weights, tris, uv, colour: (u, p, n) => paint(px ? look(px, u) : [255, 255, 255, 1], p, n), ...rest };
}

/** Cuts a layer along the line where `cut` (place, weights, way it faces) goes below nothing. */
function scissors({ sets, ways, weights, tris, uv }, cut) {
  const left = sets.fist.map((p, v) => cut(p, weights[v], ways.fist[v])), known = new Map(), old = tris.splice(0), places = uv.splice(0), mix = (a, b, k) => a.map((v, i) => v + (b[i] - v) * k);
  const between = (a, b, k) => {
    const key = `${Math.min(a, b)}/${Math.max(a, b)}`;
    if (!known.has(key)) {
      known.set(key, weights.length);
      for (const s of Object.values(sets)) s.push(mix(s[a], s[b], k));
      for (const s of Object.values(ways)) s.push(unit(mix(s[a], s[b], k)));
      weights.push(new Map([...new Set([...weights[a].keys(), ...weights[b].keys()])].map((n) => [n, (weights[a].get(n) ?? 0) * (1 - k) + (weights[b].get(n) ?? 0) * k])));
    }
    return known.get(key);
  };
  old.forEach((t, i) => {
    const stay = [];
    for (let j = 0; j < 3; j++) {
      const [a, b] = [t[j], t[(j + 1) % 3]], [ua, ub] = [places[i][j], places[i][(j + 1) % 3]];
      if (left[a] >= 0) stay.push([a, ua]);
      if (left[a] >= 0 !== left[b] >= 0) { const k = left[a] / (left[a] - left[b]); stay.push([between(a, b, k), mix(ua, ub, k)]); }
    }
    for (let j = 1; j + 1 < stay.length; j++) { tris.push([stay[0], stay[j], stay[j + 1]].map((s) => s[0])); uv.push([stay[0], stay[j], stay[j + 1]].map((s) => s[1])); }
  });
}

/** Cloth of another colour: the picture's weave, seams and folds (its light and dark about their surroundings, and the way
 *  its normal map leans) on `colour`. */
export function dyed(path, colour, { normal, weave = 1, folds = 1, size = 1024 } = {}) {
  const own = picture(path, size), soft = blurred(own, size / 24), bumps = normal && blurred(picture(normal, size), size / 400);
  for (let i = 0; i < own.px.length; i += 4) {
    const lum = (p) => p[i] * 0.3 + p[i + 1] * 0.59 + p[i + 2] * 0.11 + 12;
    let k = 1 + (lum(own.px) / lum(soft.px) - 1) * weave;
    if (bumps) k *= 1 + ((bumps.px[i + 1] - 128) / 128 * 0.9 + (bumps.px[i + 2] - 250) / 128 * 0.5) * folds;
    for (let c = 0; c < 3; c++) own.px[i + c] = colour[c] * Math.max(k, 0.2);
    own.px[i + 3] = 255;
  }
  return own;
}
function blurred({ w, h, px }, by) {
  const out = execFileSync('magick', ['-size', `${w}x${h}`, '-depth', '8', 'rgba:-', '-alpha', 'off', '-blur', `0x${by}`, '-alpha', 'on', 'rgba:-'], { input: Buffer.from(px), maxBuffer: 1 << 28 });
  return { w, h, px: new Uint8ClampedArray(out) };
}

/** A band round a worn layer, such as a belt: where the plane through `at` across `up` cuts it, `tall` and `thick`. */
export function band(layer, { at, up = [0, 1, 0], tall, thick = 0.8, sides = 28, near = 15.5, ...rest }) {
  up = unit(up);
  const right = unit(cross(up, [0, 0, 1].map((v, k) => v + (k === 0 ? 1e-3 : 0)))), ahead = cross(right, up);
  const build = (points) => {
    const cut = [];
    for (const t of layer.tris) for (let i = 0; i < 3; i++) {
      const [v, q] = [t[i], t[(i + 1) % 3]], [a, b] = [points[v], points[q]], [da, db] = [dot(sub(a, at), up), dot(sub(b, at), up)];
      if (da * db < 0) { const k = da / (da - db), p = add(a, sub(b, a), k); if (long(sub(p, at)) < near) cut.push({ p, v, r: sub(p, at) }); }
    }
    const points2 = [], normals = [], from = [], to = (a) => add(right.map((v) => v * Math.cos(a)), ahead, Math.sin(a));
    // (How far the cut reaches each way, and from that where a cord drawn tight round it would lie.)
    const reach = Array.from({ length: 96 }, (_, i) => { const way = to(i / 48 * Math.PI); return Math.max(...cut.map((c) => dot(c.r, way))); });
    const tight = (a) => Math.min(...reach.map((h, i) => { const c = Math.cos(i / 48 * Math.PI - a); return c > 0.05 ? h / c : Infinity; }));
    for (const [dy, out] of [[-0.5, 0], [-0.42, 1], [0.42, 1], [0.5, 0]]) for (let i = 0; i <= sides; i++) {
      const a = i / sides * 2 * Math.PI, way = to(a), far = tight(a), spot = add(at, way, far);
      const { v } = cut.reduce((best, c) => { const d = long(sub(c.p, spot)); return d < best.d ? { d, v: c.v } : best; }, { d: Infinity });
      points2.push(add(add(at, way, far + 0.15 + out * thick), up, dy * tall)); normals.push(unit(add(way, up, dy * 0.7))); from.push(v);
    }
    return { points2, normals, from };
  };
  const made = Object.fromEntries(Object.entries(layer.sets).map(([n, p]) => [n, build(p)]));
  const tris = [], uv = [], n = sides + 1;
  for (let r = 0; r < 3; r++) for (let i = 0; i < sides; i++) {
    const [a, b, c, d] = [r * n + i, r * n + i + 1, (r + 1) * n + i + 1, (r + 1) * n + i], at2 = (v) => [(v % n) / sides, Math.floor(v / n) / 3];
    for (const t of [[a, b, c], [a, c, d]]) { tris.push(t); uv.push(t.map(at2)); }
  }
  const map = (key) => Object.fromEntries(Object.entries(made).map(([name, m]) => [name, m[key]]));
  return { sets: map('points2'), ways: map('normals'), weights: made.fist.from.map((v) => layer.weights[v]), tris, uv, both: true, ...rest };
}

/** Points that no hand or face moves. */
const steady = (points, ways) => { const all = (v) => Object.fromEntries(['fist', 'open', ...Object.keys(MOODS)].map((k) => [k, v])); return { sets: all(points), ways: all(ways) }; };

/** Something that hangs loose from a bone: two bones of its own, one after the other, `long` in all, the way it hangs. What
 *  lies on another bone, as a skirt on a thigh, goes `along` with that. */
export const hanging = (figure, { from, along = from, at, way, long: far }) => {
  const n = BONES.length + figure.loose.length, half = unit(way).map((v) => v * far / 2);
  figure.loose.push({ parent: bone[from] + 256 * bone[along], at, end: add(at, half) }, { parent: n + 256 * bone[along], at: add(at, half), end: add(at, half, 2) });
  return n;
};
/** The share of its bones at `t`, 0 where it is fastened to 1 at its end. */
export function hangs(n, parent, t) {
  const k = Math.max(0, Math.min(1, t)), held = Math.max(0, 1 - k * 6), far = Math.max(0, Math.min(1, (k - 0.35) / 0.35));
  return new Map([[bone[parent] ?? parent, held], [n, (1 - held) * (1 - far)], [n + 1, (1 - held) * far]].filter(([, w]) => w > 0));
}
/** A strip of cloth that hangs so, `wide` where it starts and `end` where it stops, lying across `flat`. */
export function strip(figure, { from, along, at, way, long: far, wide, end = wide, flat = [1, 0, 0], thick = 0.25, wave = 0.5, rows = 9, cols = 2, ...rest }) {
  const loose = hanging(figure, { from, along, at, way, long: far }), down = unit(way), over = unit(cross(down, flat)), across = unit(cross(over, down));
  const points = [], ways = [], weights = [], tris = [], uv = [];
  for (let r = 0; r <= rows; r++) for (let c = 0; c <= cols; c++) {
    const s = 2 * c / cols - 1;
    const t = r / rows, w = (wide + (end - wide) * t) / 2;
    points.push(add(add(add(at, down, far * t), across, s * w), over, thick * (1 - s * s) + wave * Math.sin(t * 7 + s * cols * 0.8) * t));
    ways.push(unit(add(add(over, across, s * 0.6 - wave * 0.5 * cols / wide * Math.cos(t * 7 + s * cols * 0.8) * t), down, 0.4 * wave * Math.cos(t * 7 + s * cols * 0.8) * t))); weights.push(hangs(loose, from, t));
    const n = cols + 1, a = r * n + c;
    if (r < rows && c < cols) for (const q of [[a, a + 1, a + n + 1], [a, a + n + 1, a + n]]) { tris.push(q); uv.push(q.map((v) => [(v % n) / cols, Math.floor(v / n) / rows])); }
  }
  return { ...steady(points, ways), weights, tris, uv, both: true, ...rest };
}

/** A ball on one bone, `size` its three half axes: a bun of hair, a stud. */
export function ball({ at, size, on: name, rows = 7, sides = 10, turn = (v) => v, ...rest }) {
  const points = [], normals = [], tris = [], uv = [];
  for (let r = 0; r <= rows; r++) for (let i = 0; i <= sides; i++) {
    const a = r / rows * Math.PI, b = i / sides * 2 * Math.PI, n = [Math.sin(a) * Math.cos(b), Math.cos(a), Math.sin(a) * Math.sin(b)];
    points.push(add(at, turn(n.map((v, k) => v * size[k])))); normals.push(unit(turn(n.map((v, k) => v / size[k]))));
    if (r < rows && i < sides) {
      const [p, q] = [r * (sides + 1) + i, (r + 1) * (sides + 1) + i];
      for (const t of [[p, p + 1, q + 1], [p, q + 1, q]]) { tris.push(t); uv.push(t.map((v) => [(v % (sides + 1)) / sides, Math.floor(v / (sides + 1)) / rows])); }
    }
  }
  return { ...steady(points, normals), weights: points.map(() => new Map([[bone[name], 1]])), tris, uv, both: true, ...rest };
}

/** Any surface on one bone, from its points and triangles. */
export function shell(points, tris, uv, { on: name, ...rest }) {
  return { ...steady(points, facing(points, tris)), weights: points.map(() => new Map([[bone[name], 1]])), tris, uv, ...rest };
}

/** A spike standing on a place, along `way`. */
export function spike({ at, way, long: far, wide, on: name, ...rest }) {
  const tip = add(at, way, far), a = unit(cross(way, [0.3, 1, 0.2])), b = cross(way, a), points = [tip], ways = [way], tris = [], uv = [], n = 6;
  for (let i = 0; i < n; i++) { const w = add(a.map((v) => v * Math.cos(i * 1.0472)), b, Math.sin(i * 1.0472)); points.push(add(at, w, wide / 2)); ways.push(unit(add(w, way, 0.3))); }
  for (let i = 0; i < n; i++) { const t = [0, 1 + i, 1 + (i + 1) % n]; tris.push(t); uv.push([[0.5, 1], [i / n, 0], [(i + 1) / n, 0]]); }
  return { ...steady(points, ways), weights: points.map(() => new Map([[bone[name], 1]])), tris, uv, both: true, ...rest };
}

/** How much a bone has of a point, both sides together where the name has none. */
export const on = (w, ...names) => names.reduce((sum, n) => sum + (bone[n] !== undefined ? w.get(bone[n]) ?? 0 : (w.get(bone[n + 'R']) ?? 0) + (w.get(bone[n + 'L']) ?? 0)), 0);
export { readPart, add, sub, dot, cross, unit, long };
