// Recorded motion (BVH files) as bodies in the round: where every joint is, in the game's pixels, for a person with the legs of
// a Brawler fighter. x is ahead, y up from the floor, z to the person's right (the near side in the game).
import { readFileSync } from 'node:fs';

/** A fighter's leg from hip to ankle, in the game's pixels (THIGH and SHIN in takes.rs). */
export const LEG = 55;

export const add = (a, b, k = 1) => a.map((v, i) => v + b[i] * k);
export const sub = (a, b) => a.map((v, i) => v - b[i]);
export const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const size = (a) => Math.hypot(...a);
export const unit = (a) => { const l = size(a) || 1; return a.map((v) => v / l); };
export const mix = (a, b, k) => a.map((v, i) => v + (b[i] - v) * k);

const times = (a, b) => [0, 1, 2].flatMap((r) => [0, 1, 2].map((c) => a[r * 3] * b[c] + a[r * 3 + 1] * b[c + 3] + a[r * 3 + 2] * b[c + 6]));
const put = (m, v) => [0, 1, 2].map((r) => m[r * 3] * v[0] + m[r * 3 + 1] * v[1] + m[r * 3 + 2] * v[2]);
const about = {
  X: (s, c) => [1, 0, 0, 0, c, -s, 0, s, c],
  Y: (s, c) => [c, 0, s, 0, 1, 0, -s, 0, c],
  Z: (s, c) => [c, -s, 0, s, c, 0, 0, 0, 1],
};

/** The joints' places in every frame of a BVH file, by name, and the frames a second. */
function places(path) {
  const [head, motion] = readFileSync(path, 'latin1').split('MOTION');
  const joints = [], stack = [];
  let joint, slot = 0;
  for (const line of head.split('\n')) {
    const [word, ...rest] = line.trim().split(/\s+/);
    if (word === 'ROOT' || word === 'JOINT' || word === 'End') {
      const parent = stack.at(-1);
      joints.push(joint = { name: word === 'End' ? parent.name + 'End' : rest[0], parent, turns: [] });
    } else if (word === '{') stack.push(joint);
    else if (word === '}') stack.pop();
    else if (word === 'OFFSET') joint.at = rest.map(Number);
    else if (word === 'CHANNELS') { joint.slot = slot; joint.turns = rest.slice(1); slot += joint.turns.length; }
  }
  const lines = motion.trim().split('\n');
  const frames = lines.slice(2).filter((l) => l.trim()).map((line) => {
    const values = line.trim().split(/\s+/).map(Number), at = {}, turned = {};
    for (const { name, parent, turns, at: offset, slot: first } of joints) {
      let turn = [1, 0, 0, 0, 1, 0, 0, 0, 1];
      const place = [...offset];
      turns.forEach((t, i) => {
        const v = values[first + i];
        if (t.endsWith('position')) place['XYZ'.indexOf(t[0])] = v;
        else turn = times(turn, about[t[0]](Math.sin(v * Math.PI / 180), Math.cos(v * Math.PI / 180)));
      });
      at[name] = parent ? add(put(turned[parent.name], place), at[parent.name]) : place;
      turned[name] = parent ? times(turned[parent.name], turn) : turn;
    }
    return { at, turned };
  });
  return { rate: Math.round(1 / Number(lines[1].split(/[:\s]+/).filter(Boolean).at(-1))), frames };
}

/** A leg with a foot that its ankle can hold: the toes ahead of the shin, which is where the knee points. (The markers of a foot are lost for a
 *  moment now and then, and it turns right round.) */
function footed(leg) {
  const shin = unit(sub(leg.ankle, leg.knee)), out = sub(leg.knee, middle(leg.hip, leg.ankle)), ahead = add(out, shin, -dot(out, shin));
  if (size(ahead) < 3) return leg;
  const front = unit(ahead);
  const held = (p) => {
    const v = sub(p, leg.ankle), long = size(v), [along, over] = [dot(v, shin) / long, dot(v, front) / long];
    if (along > -0.4 && over > 0.15) return p;
    return add(leg.ankle, unit(add(add(v.map((c) => c / long), shin, Math.max(-0.4 - along, 0)), front, Math.max(0.15 - over, 0))), long);
  };
  return { ...leg, toe: held(leg.toe), tip: held(leg.tip) };
}

/** A recording as bodies: for each frame the joints that a fighter has, sized to their legs, the floor at 0. Sides are 0 for the right, 1 for the left. */
export function recording(path) {
  const { rate, frames } = places(path);
  const legOf = ({ at }) => size(sub(at.RightLeg, at.RightUpLeg)) + size(sub(at.RightFoot, at.RightLeg));
  const scale = LEG / legOf(frames[0]);
  // (The ground is where the feet are lowest most of the time: a hundredth of the frames may be below it.)
  const lows = frames.map(({ at }) => Math.min(at.RightToeBase[1], at.LeftToeBase[1])).sort((a, b) => a - b);
  const floor = lows[Math.floor(lows.length * 0.02)];
  const bodies = frames.map(({ at, turned }) => {
    const p = (name) => [at[name][0] * scale, (at[name][1] - floor) * scale, at[name][2] * scale];
    const sides = ['Right', 'Left'].map((s) => footed({
      shoulder: p(s + 'Arm'), elbow: p(s + 'ForeArm'), wrist: p(s + 'Hand'), hand: p(s + (at[s + 'HandEnd'] ? 'HandEnd' : 'FingerBase')),
      hip: p(s + 'UpLeg'), knee: p(s + 'Leg'), ankle: p(s + 'Foot'), toe: p(s + 'ToeBase'), tip: p(s + 'ToeBaseEnd'),
    }));
    const head = turned.Head;
    return { sides, waist: p('Spine'), neck: p('Neck'), head: p('Head'), crown: p('HeadEnd'), turned: head };
  });
  return { rate, bodies };
}

const middle = (a, b) => mix(a, b, 0.5);
/** Between the hips. */
export const hips = (b) => middle(b.sides[0].hip, b.sides[1].hip);

/** The recording turned so that `way` is ahead, and moved so that `from` is over the origin. */
export function facing(body, way, from) {
  const c = Math.cos(way), s = Math.sin(way);
  const p = (v) => { const x = v[0] - from[0], z = v[2] - from[2]; return [x * c + z * s, v[1], z * c - x * s]; };
  const deep = (o) => Array.isArray(o) ? (typeof o[0] === 'number' ? p(o) : o.map(deep)) : Object.fromEntries(Object.entries(o).filter(([k]) => k !== 'turned').map(([k, v]) => [k, deep(v)]));
  return deep(body);
}
