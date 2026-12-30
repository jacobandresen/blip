// Bodies, clothes, hair and skins from MakeHuman (makehumancommunity.org), all of it public domain (CC0): read, made
// to a shape and dressed. A "part" is a mesh that follows the base body: every point of it hangs on three of the body's.
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';

/** A Wavefront mesh: points, texture places, and faces of [point, place] corners. */
export function readObj(path) {
  const points = [], places = [], faces = [];
  for (const line of readFileSync(path, 'utf8').split('\n')) {
    const [kind, ...rest] = line.trim().split(/\s+/);
    if (kind === 'v') points.push(rest.slice(0, 3).map(Number));
    else if (kind === 'vt') places.push(rest.slice(0, 2).map(Number));
    else if (kind === 'f') faces.push(rest.map((c) => { const [v, t] = c.split('/'); return [v - 1, t ? t - 1 : 0]; }));
  }
  return { points, places, faces };
}

/** How a part hangs on the body: for every point three of the body's, their shares, and how far off it stands. */
function readFit(path) {
  const fit = { hang: [], scale: {}, hides: new Set() };
  let into = null;
  for (const line of readFileSync(path, 'utf8').split('\n')) {
    const words = line.trim().split(/\s+/);
    if (!words[0] || words[0].startsWith('#')) continue;
    if (words[0] === 'verts') { into = 'verts'; continue; }
    if (words[0] === 'delete_verts') { into = 'hides'; continue; }
    if (/^[xyz]_scale$/.test(words[0])) { fit.scale[words[0][0]] = words.slice(1).map(Number); continue; }
    if (words[0] === 'obj_file') { fit.obj = words[1]; continue; }
    if (words[0] === 'material') { fit.material = words[1]; continue; }
    if (into === 'verts' && /^\d/.test(words[0])) {
      const n = words.map(Number);
      fit.hang.push(n.length < 9 ? { on: [n[0], n[0], n[0]], share: [1, 0, 0], off: [0, 0, 0] } : { on: n.slice(0, 3), share: n.slice(3, 6), off: n.slice(6, 9) });
    } else if (into === 'hides') {
      for (let i = 0; i < words.length; i++) {
        if (words[i + 1] === '-') { for (let v = +words[i]; v <= +words[i + 2]; v++) fit.hides.add(v); i += 2; } else fit.hides.add(+words[i]);
      }
    }
  }
  return fit;
}

/** A part from its folder. */
export function readPart(folder) {
  const names = readdirSync(folder);
  const fit = readFit(join(folder, names.find((n) => /\.(mhclo|proxy)$/.test(n))));
  const material = names.find((n) => n.endsWith('.mhmat'));
  const picture = material && readFileSync(join(folder, material), 'utf8').match(/^diffuseTexture\s+(\S+)/m)?.[1];
  return { ...fit, ...readObj(join(folder, fit.obj)), picture: picture && join(folder, picture) };
}

/** Where the points of a part are on this body. */
export function fitted(part, body) {
  const at = (axis, k) => { const s = part.scale[axis]; return s ? Math.abs(body[s[0]][k] - body[s[1]][k]) / s[2] : 1; };
  const scale = [at('x', 0), at('y', 1), at('z', 2)];
  return part.hang.map(({ on, share, off }) => [0, 1, 2].map((k) => off[k] * scale[k] + on.reduce((sum, v, i) => sum + share[i] * body[v][k], 0)));
}

/** The base body, its skeleton and which bones move which of its points. */
export function readBody(data) {
  const base = readObj(join(data, '3dobjs/base.obj'));
  const rig = JSON.parse(readFileSync(join(data, 'rigs/default.mhskel'), 'utf8'));
  const { weights } = JSON.parse(readFileSync(join(data, 'rigs/default_weights.mhw'), 'utf8'));
  return { ...base, rig, weights, data };
}

const targets = new Map();
function readTarget(path) {
  if (!targets.has(path)) {
    targets.set(path, readFileSync(path, 'utf8').split('\n').filter((l) => /^\d/.test(l)).map((l) => l.trim().split(/\s+/).map(Number)));
  }
  return targets.get(path);
}

/** The body as somebody: `man` 0 to 1, `african`/`asian`/`caucasian` in shares, `old` 0 to 1, `muscle`, `weight`,
 *  `ideal` and `tall` 0 to 1 about a half, and `more`, single features by their file. */
export function shaped(body, who) {
  const points = body.points.map((p) => [...p]);
  const add = (file, much) => {
    if (Math.abs(much) < 1e-3) return;
    for (const [v, x, y, z] of readTarget(join(body.data, 'targets', file + '.target'))) { points[v][0] += x * much; points[v][1] += y * much; points[v][2] += z * much; }
  };
  const three = (v, name) => [['min' + name, Math.max(0, 1 - 2 * v)], ['average' + name, 1 - Math.abs(2 * v - 1)], ['max' + name, Math.max(0, 2 * v - 1)]];
  const { man = 1, old = 0, muscle = 0.5, weight = 0.5, ideal = 0.5, tall = 0.5 } = who;
  const [lean, high] = [Math.abs(2 * ideal - 1), Math.abs(2 * tall - 1)];
  for (const [sex, s] of [['male', man], ['female', 1 - man]]) {
    for (const [age, a] of [['young', 1 - old], ['old', old]]) {
      for (const race of ['african', 'asian', 'caucasian']) add(`macrodetails/${race}-${sex}-${age}`, s * a * (who[race] ?? 0));
      for (const [m, mk] of three(muscle, 'muscle')) for (const [w, wk] of three(weight, 'weight')) {
        const k = s * a * mk * wk;
        add(`macrodetails/universal-${sex}-${age}-${m}-${w}`, k);
        add(`macrodetails/proportions/${sex}-${age}-${m}-${w}-${ideal > 0.5 ? 'ideal' : 'uncommon'}proportions`, k * lean);
        add(`macrodetails/height/${sex}-${age}-${m}-${w}-${tall > 0.5 ? 'max' : 'min'}height`, k * high);
      }
    }
  }
  for (const [file, much] of Object.entries(who.more ?? {})) add(file, much);
  return points;
}

/** Where the skeleton's joints are in it. */
export function jointsOf(body, points) {
  return Object.fromEntries(Object.entries(body.rig.joints).map(([name, on]) => [name, [0, 1, 2].map((k) => on.reduce((s, v) => s + points[v][k], 0) / on.length)]));
}
