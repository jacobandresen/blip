// A dressed figure (figure.mjs) made small enough for a game: shaded where light hardly reaches, thinned to a number of
// points, and packed as one mesh with one picture.
import { execFileSync } from 'node:child_process';
import { BONES, MOODS, cross, dot, eachTexel, long, sub, unit } from './figure.mjs';

/** How open to the sky every point of every layer is, 0 to 1, and whether it shows at all: seen from `views` sides, each a
 *  picture of depths; a point shows that is no more than `near` behind what is seen. */
export function openness(layers, views = 72, size = 300, set = 'fist', near = 0.35) {
  const all = layers.map((l) => l.sets[set]), lo = [1e9, 1e9, 1e9], hi = [-1e9, -1e9, -1e9];
  for (const pts of all) for (const p of pts) for (let k = 0; k < 3; k++) { lo[k] = Math.min(lo[k], p[k]); hi[k] = Math.max(hi[k], p[k]); }
  const mid = lo.map((v, k) => (v + hi[k]) / 2), scale = size / long(sub(hi, lo));
  const seen = all.map((pts) => new Float32Array(pts.length)), could = all.map((pts) => new Float32Array(pts.length)), shows = all.map((pts) => new Uint8Array(pts.length));
  for (let i = 0; i < views; i++) {
    const y = 1 - 1.8 * (i + 0.5) / views, a = i * 2.39996, r = Math.sqrt(1 - y * y), way = [r * Math.cos(a), y, r * Math.sin(a)];
    const right = unit(cross([0, 1, 0.01], way)), up = cross(way, right), depth = new Float32Array(size * size).fill(-1e9);
    const place = (p) => { const d = sub(p, mid); return [size / 2 + dot(d, right) * scale, size / 2 + dot(d, up) * scale, dot(d, way)]; };
    const at = all.map((pts) => pts.map(place));
    layers.forEach((l, n) => { if (l.thin) return; for (const [i, t] of l.tris.entries()) {
      if (l.holes?.[i]) continue;
      const [p, q, s] = t.map((v) => at[n][v]);
      eachTexel([p, q, s], size, size, 0.3, (x, y2, k1, k2, k3) => { const z = p[2] * k1 + q[2] * k2 + s[2] * k3, o = y2 * size + x; if (z > depth[o]) depth[o] = z; });
    } });
    layers.forEach((l, n) => l.ways[set].forEach((w, v) => {
      const lit = l.cards ? Math.abs(dot(w, way)) : dot(w, way), weight = Math.max(0, lit) * (1 + 0.6 * way[1]);
      if (weight <= 0) return;
      const [x, y2, z] = at[n][v], o = Math.min(size - 1, Math.max(0, Math.floor(y2))) * size + Math.min(size - 1, Math.max(0, Math.floor(x)));
      could[n][v] += weight;
      if (z > depth[o] - 1.1) seen[n][v] += weight;
      if (z > depth[o] - near) shows[n][v] = 1;
    }));
  }
  return { open: seen.map((s, n) => s.map((v, i) => v / (could[n][i] || 1))), shows };
}

/** A layer in two where `apart` says, along the edge of what is seen: a lip or an eyelid from its inside. (Thinned as one, the
 *  dark insides came out on the cheeks.) */
function parted(l, layers) {
  if (!l.apart) return [l];
  const here = l.tris.map((t) => t.every((v) => l.apart(l.sets.fist[v]))), spots = l.tris.flatMap((t, i) => (here[i] ? t.map((v) => l.sets.fist[v]) : []));
  // What is around it, seen from closer by.
  const box = [0, 1, 2].map((k) => { const at = spots.map((p) => p[k]); return [Math.min(...at) - 10, Math.max(...at) + 5]; }), near = (p) => p.every((v, k) => v > box[k][0] && v < box[k][1]);
  const cut = (o) => { const tris = o.tris.filter((t) => t.every((v) => near(o.sets.fist[v]))), used = [...new Set(tris.flat())], own = new Map(used.map((v, i) => [v, i])); return { own, sets: { fist: used.map((v) => o.sets.fist[v]) }, ways: { fist: used.map((v) => o.ways.fist[v]) }, tris: tris.map((t) => t.map((v) => own.get(v))) }; };
  const face = cut(l), seen = openness([face, ...layers.filter((o) => !o.cards && !o.thin && o.sets !== l.sets).map(cut).filter((o) => o.tris.length)], 48, 700, 'fist', 0.08).shows[0];
  const inside = l.tris.map((t, i) => here[i] && !t.some((v) => seen[face.own.get(v)]));
  return [false, true].map((side) => { const i = l.tris.map((_, k) => k).filter((k) => inside[k] === side); return { ...l, inside: side, tris: i.map((k) => l.tris[k]), uv: i.map((k) => l.uv[k]) }; });
}

/** A layer in two where `front` says: a face has a place of its own on the picture, finer than the scalp behind it. */
function fronted(l) {
  if (!l.front || l.inside) return [l];
  return [false, true].map((side) => { const i = l.tris.map((_, k) => k).filter((k) => l.tris[k].every((v) => l.front(l.sets.fist[v])) === side); return { ...l, front: side, tris: i.map((k) => l.tris[k]), uv: i.map((k) => l.uv[k]) }; });
}

/** The triangles that can be seen, and two rings more: what is under the clothes is left out. Skin that only a top covers is
 *  kept for when that is torn off, a row of it lying over the rest so that no gap opens between them. */
function visible(layers) {
  const near = (l, on) => { let ring = on; for (let i = 0; i < 2; i++) { const next = ring.slice(); for (const t of l.tris) if (t.some((v) => ring[v])) for (const v of t) next[v] = 1; ring = next; } return ring; };
  // (Hair hides nothing: it is drawn over a scalp.)
  const without = (hidden) => { const [fist, open] = ['fist', 'open'].map((set) => openness(layers.map((l) => (hidden(l) ? { ...l, thin: true } : l)), 40, 300, set).shows); return fist.map((s, n) => s.map((v, i) => v | open[n][i])); }, shows = without((l) => l.cards);
  const under = layers.some((l) => l.when === 'whole') && without((l) => l.cards || l.when === 'whole');
  return layers.flatMap((l, n) => {
    if (l.when || l.cards) return [{ ...l, from: n }];
    const on = near(l, shows[n]), out = [{ ...l, from: n }], pick = (keep) => { const i = l.tris.map((t, k) => k).filter((k) => keep(l.tris[k])); return { tris: i.map((k) => l.tris[k]), uv: i.map((k) => l.uv[k]) }; };
    Object.assign(out[0], pick((t) => t.some((v) => on[v])));
    out.push(...parted(out.shift(), layers).flatMap(fronted));
    if (l.both) return out;
    if (under) { const all = near(l, under[n]); out.push({ ...l, from: n, when: 'torn', ...pick((t) => !t.every((v) => on[v]) && t.some((v) => all[v])) }); }
    return out;
  });
}

/** Layers as one list of corners: every point once per place on its picture. */
function joined(layers, open) {
  const verts = [], tris = [];
  layers.forEach((l, n) => {
    const known = new Map();
    l.tris.forEach((t, i) => tris.push({ layer: n, v: t.map((v, k) => {
      const uv = l.uv[i][k], key = `${v}/${uv[0].toFixed(5)}/${uv[1].toFixed(5)}`;
      if (!known.has(key)) { known.set(key, verts.length); verts.push({ layer: n, of: `${l.from} ${l.when} ${l.inside}`, inside: l.inside, hair: l.hair, front: l.front === true, own: v, uv, p: l.sets.fist[v], n: l.ways.fist[v], w: l.weights[v], open: Math.max(l.open ?? 0, open[n][v]) }); }
      return known.get(key);
    }) }));
  });
  return { verts, tris };
}

/** Fewer points: one after another is drawn into a neighbour where that changes the shape and its light least. `worth`
 *  says how much a point matters. (Edges and the seams of the picture only shrink along themselves.) */
function thinned({ verts, tris }, budget, worth) {
  const place = (v) => `${verts[v].of}:${verts[v].own}`, id = new Map(), group = verts.map((_, v) => { const k = place(v); if (!id.has(k)) id.set(k, id.size); return id.get(k); });
  const n = id.size, round = Array.from({ length: n }, () => new Set()), rep = new Array(n), quad = Array.from({ length: n }, () => new Float64Array(10));
  verts.forEach((_, v) => { rep[group[v]] ??= v; });
  const gone = new Uint8Array(n), dead = new Uint8Array(tris.length), corner = tris.map((t) => [...t.v]);
  const normal = (t) => { const [a, b, c] = t.map((v) => verts[v].p); return cross(sub(b, a), sub(c, a)); };
  corner.forEach((t, i) => {
    const nn = normal(t), area = long(nn), [a, b, c] = area ? nn.map((v) => v / area) : [0, 0, 0], d = -dot([a, b, c], verts[t[0]].p);
    for (const v of t) { const q = quad[group[v]]; round[group[v]].add(i); [a * a, a * b, a * c, a * d, b * b, b * c, b * d, c * c, c * d, d * d].forEach((k, j) => { q[j] += k * area; }); }
  });
  const error = (q, [x, y, z]) => q[0] * x * x + 2 * q[1] * x * y + 2 * q[2] * x * z + 2 * q[3] * x + q[4] * y * y + 2 * q[5] * y * z + 2 * q[6] * y + q[7] * z * z + 2 * q[8] * z + q[9];
  // What the corners of `from` become if it is drawn into `to`: null where a seam or an edge would tear.
  const wedges = (from, to) => {
    const map = new Map(), shared = [...round[from]].filter((i) => corner[i].some((v) => group[v] === to));
    if (!shared.length) return null;
    for (const i of shared) map.set(corner[i].find((v) => group[v] === from), corner[i].find((v) => group[v] === to));
    const edges = new Map();
    for (const i of round[from]) for (const v of corner[i]) if (group[v] !== from) edges.set(group[v], (edges.get(group[v]) ?? 0) + 1);
    if ([...edges.values()].some((c) => c === 1) && edges.get(to) !== 1) return null;
    for (const i of round[from]) if (!map.has(corner[i].find((v) => group[v] === from))) return null;
    return map;
  };
  const cost = (from, to) => {
    const map = wedges(from, to);
    if (!map) return null;
    for (const i of round[from]) {
      if (corner[i].some((v) => group[v] === to)) continue;
      const before = normal(corner[i]), after = normal(corner[i].map((v) => map.get(v) ?? v));
      if (dot(before, after) < 0.35 * long(before) * long(after)) return null;
    }
    const [a, b] = [verts[rep[from]], verts[rep[to]]], apart = long(sub(a.p, b.p));
    let bend = 0;
    for (const [bn, w] of a.w) bend += Math.abs(w - (b.w.get(bn) ?? 0));
    return { map, price: (Math.max(0, error(quad[from], b.p)) + apart * apart * (0.02 + 0.5 * (1 - dot(a.n, b.n)) + 0.25 * bend + 0.3 * Math.abs(a.open - b.open))) * worth(a) };
  };
  const best = (g) => {
    let out = null;
    for (const to of new Set([...round[g]].flatMap((i) => corner[i].map((v) => group[v])))) if (to !== g) { const c = cost(g, to); if (c && (!out || c.price < out.price)) out = { ...c, to }; }
    return out;
  };
  // (A heap of prices; one that is out of date is priced again when it comes up.)
  const heap = [], less = (a, b) => a.price < b.price;
  const push = (e) => { let i = heap.push(e) - 1; while (i && less(heap[i], heap[(i - 1) >> 1])) { const p = (i - 1) >> 1; [heap[i], heap[p]] = [heap[p], heap[i]]; i = p; } };
  const pop = () => {
    const top = heap[0], last = heap.pop();
    if (heap.length) { heap[0] = last; for (let i = 0; ;) { let m = i; for (const c of [2 * i + 1, 2 * i + 2]) if (c < heap.length && less(heap[c], heap[m])) m = c; if (m === i) break; [heap[i], heap[m]] = [heap[m], heap[i]]; i = m; } }
    return top;
  };
  const stamp = new Uint32Array(n);
  const offer = (g) => { const b = best(g); stamp[g]++; if (b) push({ ...b, g, stamp: stamp[g] }); };
  for (let g = 0; g < n; g++) offer(g);
  for (let left = n; left > budget && heap.length;) {
    const e = pop();
    if (gone[e.g] || gone[e.to] || e.stamp !== stamp[e.g]) continue;
    const now = cost(e.g, e.to);
    if (!now) { offer(e.g); continue; }
    const touched = new Set();
    for (const i of round[e.g]) {
      corner[i].forEach((v) => touched.add(group[v]));
      if (corner[i].some((v) => group[v] === e.to)) { dead[i] = 1; corner[i].forEach((v) => { if (group[v] !== e.g) round[group[v]].delete(i); }); } else { corner[i] = corner[i].map((v) => now.map.get(v) ?? v); round[e.to].add(i); }
    }
    quad[e.g].forEach((k, j) => { quad[e.to][j] += k; });
    gone[e.g] = 1; round[e.g].clear(); left--;
    for (const g of touched) if (!gone[g]) offer(g);
  }
  return tris.map((t, i) => ({ ...t, v: corner[i] })).filter((_, i) => !dead[i]);
}

/** The pieces of the picture laid out on one square: each island of the mesh gets a rectangle as big as it is seen. */
function laidOut(verts, tris, side, dense) {
  const root = verts.map((_, i) => i), find = (i) => { while (root[i] !== i) i = root[i] = root[root[i]]; return i; };
  for (const t of tris) for (const v of t.v) root[find(v)] = find(t.v[0]);
  const islands = new Map();
  for (const t of tris) {
    const r = find(t.v[0]), is = islands.get(r) ?? { tris: [], area: 0, flat: 0, lo: [1e9, 1e9], hi: [-1e9, -1e9] }, c = t.v.map((v) => verts[v]);
    const d = c.reduce((s, v) => s + dense(v), 0) / 3;
    is.tris.push(t); is.area += long(cross(sub(c[1].p, c[0].p), sub(c[2].p, c[0].p))) * d * d;
    is.flat += Math.abs((c[1].uv[0] - c[0].uv[0]) * (c[2].uv[1] - c[0].uv[1]) - (c[2].uv[0] - c[0].uv[0]) * (c[1].uv[1] - c[0].uv[1]));
    for (const v of c) for (let k = 0; k < 2; k++) { is.lo[k] = Math.min(is.lo[k], v.uv[k]); is.hi[k] = Math.max(is.hi[k], v.uv[k]); }
    islands.set(r, is);
  }
  const list = [...islands.values()].map((is) => ({ ...is, per: Math.sqrt(is.area / (is.flat || 1e-9)) }));
  const fit = (scale) => {
    const boxes = list.map((is) => ({ is, w: Math.ceil((is.hi[0] - is.lo[0]) * is.per * scale) + 3, h: Math.ceil((is.hi[1] - is.lo[1]) * is.per * scale) + 3 })).sort((a, b) => b.h - a.h);
    let sky = [[0, side, 0]];                                      // The skyline: from, to, height.
    for (const b of boxes) {
      let spot = null;
      for (const [x] of sky) {
        if (x + b.w > side) continue;
        const y = Math.max(...sky.filter(([p, q]) => q > x && p < x + b.w).map(([, , h]) => h));
        if (y + b.h <= side && (!spot || y < spot.y)) spot = { x, y };
      }
      if (!spot) return null;
      Object.assign(b, spot);
      const [l, r, top] = [spot.x, spot.x + b.w, spot.y + b.h];
      sky = sky.flatMap(([p, q, h]) => q <= l || p >= r ? [[p, q, h]] : [[p, l, h], [r, q, h]].filter(([a, c]) => c > a)).concat([[l, r, top]]).sort((a, c) => a[0] - c[0]);
    }
    return boxes;
  };
  let [lo, hi] = [0.01, 40];
  for (let i = 0; i < 24; i++) { const m = (lo + hi) / 2; if (fit(m)) lo = m; else hi = m; }
  const at = new Array(verts.length);
  for (const { is, x, y } of fit(lo)) for (const t of is.tris) for (const v of t.v) at[v] = [0, 1].map((k) => [x, y][k] + 1.5 + (verts[v].uv[k] - is.lo[k]) * is.per * lo);
  return { at };
}

/** A figure ({ layers, loose, joints }) as a mesh of about `budget` points and a picture `side` texels square: { mesh, px, verts, tris }. */
export function baked({ layers: worn, ...figure }, { budget = 2600, side = 512, worth = () => 1, dense = () => 1, shade = 0.62 }) {
  // What is cut away of a cloth is not there: a jacket's opening, a torn edge.
  const clear = (l, t, i, ...w) => { const mix = (list) => list[0].map((_, j) => list.reduce((s, v, k) => s + v[j] * w[k], 0)); return l.colour(mix(l.uv[i]), mix(t.map((v) => l.sets.fist[v])), mix(t.map((v) => l.ways.fist[v])))[3] < 0.05; };
  const whole = worn.map((l) => { const i = l.tris.map((_, k) => k).filter((k) => ![[1, 0, 0], [0, 1, 0], [0, 0, 1], [0.34, 0.33, 0.33]].every((w) => clear(l, l.tris[k], k, ...w))), tris = i.map((k) => l.tris[k]), uv = i.map((k) => l.uv[k]); return { ...l, tris, uv, holes: tris.map((t, k) => clear({ ...l, uv }, t, k, 0.34, 0.33, 0.33)) }; });
  // (A hand is shaded for both a fist and an open hand.)
  const light = (worn) => {
    const spread = openness(worn, 40, 300, 'open').open;
    return openness(worn).open.map((o, n) => o.map((v, i) => { const k = [...worn[n].weights[i]].reduce((s, [b, w]) => s + (BONES[b]?.startsWith('hand') ? w : 0), 0); return v + (Math.max(v, 0.85 * spread[n][i]) - v) * Math.min(1, k); }));
  };
  // (What a top that can be torn off covers is lit as it is without it: shaded under it, a bare chest came out brown.)
  const seen = light(whole), bare = whole.some((l) => l.when === 'whole') ? light(whole.map((l) => (l.when === 'whole' ? { ...l, thin: true } : l))) : seen;
  const layers = visible(whole), { verts, tris: all } = joined(layers, layers.map((l) => (l.when === 'whole' ? seen : bare)[l.from])), tris = thinned({ verts, tris: all }, budget, worth);
  const { at } = laidOut(verts, tris, side, dense), px = new Float32Array(side * side * 5);
  for (const t of tris) {
    const c = t.v.map((v) => verts[v]), l = layers[t.layer], mix = (key, w) => c[0][key].map((_, j) => c[0][key][j] * w[0] + c[1][key][j] * w[1] + c[2][key][j] * w[2]);
    eachTexel(t.v.map((v) => at[v]), side, side, 1.2, (x, y, ...w) => {
      const o = (y * side + x) * 5, inside = w.every((v) => v >= -1e-3);
      if (px[o + 4] === 2 || (px[o + 4] === 1 && !inside)) return;
      const [r, g, b, a] = l.colour(mix('uv', w), mix('p', w), mix('n', w)), open = c[0].open * w[0] + c[1].open * w[1] + c[2].open * w[2];
      // (A face is shaded half as deep: dark hollows are what makes one look like a mask.)
      const face = c.reduce((s, v, i) => s + (v.w.get(BONES.indexOf('head')) ?? 0) * w[i], 0), k = 1 - shade * (1 - 0.55 * face) * (1 - Math.min(1, Math.max(0, open) * 1.15));
      px.set([r * k, g * k, b * (k * 0.94 + 0.06), a, inside ? 2 : 1], o);
    });
  }
  // The gaps take the colour beside them, so that nothing foreign bleeds in where the picture is scaled.
  for (let ring = 0; ring < 14; ring++) {
    const was = px.slice();
    for (let y = 1; y < side - 1; y++) for (let x = 1; x < side - 1; x++) {
      const o = (y * side + x) * 5;
      if (was[o + 4]) continue;
      for (const q of [o - 5, o + 5, o - side * 5, o + side * 5]) if (was[q + 4]) { px.set([was[q], was[q + 1], was[q + 2], was[q + 3], 1], o); break; }
    }
  }
  return { mesh: written({ ...figure, layers }, verts, tris, at, side), px: Uint8ClampedArray.from({ length: side * side * 4 }, (_, i) => px[(i >> 2) * 5 + (i & 3)] * ((i & 3) === 3 ? 255 : 1)), side, points: new Set(tris.flatMap((t) => t.v)).size, tris: tris.length };
}

/** The mesh as bytes, little-endian, one kind after another so that it packs well. Counts: points, of them hands, then
 *  faces, bones, and triangles in four groups (seen from one side, from both, and those of a top that can be torn off and
 *  of what is under it). Bones: what those after the body's own hang from (and 256 times what they lie along), where they turn and end, and which
 *  way their side faces. Points:
 *  place at 1/256 pixel, the way they face, three bones and two shares, gloss (128 more: dyed cloth), how far
 *  over the others its layer lies at 1/32 pixel, and place on the picture; the hands' again when open, and how far each mood moves the face, at 1/32 pixel. Then the triangles. */
function written({ layers, loose, joints }, verts, tris, at, side) {
  const base = (v) => layers[verts[v].layer], of = (v, set, key = 'sets') => base(v)[key][set][verts[v].own], moods = Object.keys(MOODS);
  const kind = (v) => ([...verts[v].w].some(([b, w]) => w > 0.02 && BONES[b]?.startsWith('hand')) ? 0 : moods.some((m) => long(sub(of(v, m), of(v, 'fist'))) > 0.04) ? 1 : 2);
  const used = [...new Set(tris.flatMap((t) => t.v))].map((v) => [kind(v), v]).sort((a, b) => a[0] - b[0] || a[1] - b[1]).map(([, v]) => v);
  const order = new Map(used.map((v, i) => [v, i])), hands = used.filter((v) => kind(v) === 0), faces = used.filter((v) => kind(v) === 1), bytes = [];
  const i16 = (v) => { const k = Math.max(-32768, Math.min(65535, Math.round(v))) & 65535; bytes.push(k & 255, k >> 8); }, i8 = (v) => bytes.push(Math.max(-127, Math.min(127, Math.round(v))) & 255);
  const group = (t) => { const l = layers[t.layer]; return l.when === 'whole' ? 2 : l.when === 'torn' ? 3 : l.both ? 1 : 0; }, groups = [0, 1, 2, 3].map((g) => tris.filter((t) => group(t) === g));
  const bones = [...joints.map(([p, q, side]) => ({ parent: 0, at: p, end: q, side })), ...loose];
  for (const n of [used.length, hands.length, faces.length, bones.length, ...groups.map((g) => g.length)]) i16(n);
  for (const b of bones) { i16(b.parent); for (const v of [...b.at, ...b.end, ...(b.side ?? [0, 0, 1])]) i16(v * 256); }
  for (let k = 0; k < 3; k++) for (const v of used) i16(of(v, 'fist')[k] * 256);
  for (let k = 0; k < 3; k++) for (const v of used) i8(of(v, 'fist', 'ways')[k] * 127);
  const three = used.map((v) => { const w = [...verts[v].w].sort((a, b) => b[1] - a[1]); return [0, 1, 2].map((i) => w[i] ?? [w[0][0], 0]); });
  for (let k = 0; k < 3; k++) for (const w of three) bytes.push(w[k][0]);
  for (let k = 1; k < 3; k++) for (const w of three) bytes.push(Math.round(w[k][1] * 255));
  for (const v of used) bytes.push(Math.round((base(v).gloss ?? 0) * 127) + (base(v).dyed ? 128 : 0));
  for (const v of used) i8((base(v).over ?? 0) * 32);
  for (let k = 0; k < 2; k++) for (const v of used) i16(at[v][k] / side * 65535);
  for (let k = 0; k < 3; k++) for (const v of hands) i16(of(v, 'open')[k] * 256);
  for (let k = 0; k < 3; k++) for (const v of hands) i8(of(v, 'open', 'ways')[k] * 127);
  for (const m of moods) for (let k = 0; k < 3; k++) for (const v of faces) i8((of(v, m)[k] - of(v, 'fist')[k]) * 32);
  for (const g of groups) for (const t of g) for (const v of t.v) i16(order.get(v));
  return Buffer.from(bytes);
}
/** A picture written small: `colours` at most. */
export function savePng(path, px, side, colours = 160) {
  execFileSync('magick', ['-size', `${side}x${side}`, '-depth', '8', 'rgba:-', '-dither', 'None', '-colors', String(colours), '-define', 'png:compression-level=9', '-strip', `PNG8:${path}`], { input: Buffer.from(px) });
}
