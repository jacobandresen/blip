// Who Brawler's fighters are: each one's body, face, clothes and hair (see make_brawler_figures.mjs). Places as in tailor.mjs.
import { add, ball, band, spike, strip, on, unit, sub, cross } from './figure.mjs';
import { CASUAL, SUIT, across, armless, boots, chestHair, clouds, front, gloved, hairy, headband, jacketTail, karateJacket, leather, metal, mixed, mop, pair, plait, ramp, seam, stubble, tailor, tied, times, toned, trained, trousers, tucked, woven } from './tailor.mjs';

/** Two faces taken from pictures of their time: Bruce Lee's in 1973 and Chuck Norris's in 1972. */
const LEE = {
  'head/head-oval': 0.3, 'head/head-scale-vert-incr': 0.15, 'head/head-fat-decr': 0.4, ...pair('cheek/*-cheek-bones-incr', 0.8), ...pair('cheek/*-cheek-volume-decr', 0.25),
  'chin/chin-bones-incr': 0.3, 'chin/chin-prominent-incr': 0.35, 'chin/chin-height-incr': 0.15, 'eyebrows/eyebrows-trans-down': 0.45, 'eyebrows/eyebrows-angle-down': 0.15,
  ...pair('eyes/*-eye-height2-decr', 0.35), ...pair('eyes/*-eye-corner2-up', 0.25), 'nose/nose-width3-incr': 0.25, 'nose/nose-point-width-incr': 0.2, 'nose/nose-hump-incr': 0.15, 'nose/nose-scale-vert-incr': 0.15,
  'mouth/mouth-lowerlip-volume-incr': 0.2, 'mouth/mouth-cupidsbow-incr': 0.4, 'mouth/mouth-scale-horiz-incr': 0.25,
};
const NORRIS = {
  'head/head-rectangular': 0.45, 'head/head-square': 0.15, 'chin/chin-width-incr': 0.35, 'chin/chin-height-incr': 0.35, 'chin/chin-bones-incr': 0.3, 'chin/chin-cleft-incr': 0.3, 'eyebrows/eyebrows-trans-down': 0.4, 'eyebrows/eyebrows-trans-forward': 0.15,
  ...pair('eyes/*-eye-height2-decr', 0.35), ...pair('eyes/*-eye-bag-incr', 0.2), 'nose/nose-scale-vert-incr': 0.3, 'nose/nose-width2-incr': 0.35, 'nose/nose-width3-incr': 0.3, 'nose/nose-point-width-incr': 0.4, 'nose/nose-hump-incr': 0.15,
  'mouth/mouth-upperlip-height-decr': 0.5, 'mouth/mouth-lowerlip-height-decr': 0.3, 'mouth/mouth-scale-horiz-incr': 0.2, 'mouth/mouth-laugh-lines-in': 0.4,
};

export function wardrobe(assets) {
  const somebody = tailor(assets);
  return {
    // After Ryu as the 2026 film has him: coarse cream cotton with the sleeves torn off, red gloves and headband.
    ryuka() {
      const cream = [205, 193, 168], red = [150, 24, 22], black = leather([34, 31, 32]);
      const me = somebody({
        skin: 'young_asian_male', caucasian: 0.3, asian: 0.7, muscle: 1, weight: 0.45, ideal: 1, curl: 0.08, hair: { cut: 'short04', colour: [26, 22, 22], light: 48 },
        sizes: { uarm: 1.22, farm: 1.16, hand: 1.12, clav: 1.18, neck: 1.18, chest: 1.12, belly: 1.06, pelvis: 1.02, thigh: 1.06, head: 1.05 },
        more: { ...trained(0.9, 0.7, 0.4), 'chin/chin-width-incr': 0.45, 'chin/chin-prominent-incr': 0.35, 'torso/torso-vshape-incr': 0.4 },
        grown: (p, w) => on(w, 'hand') * 0.5, paint: (c, p, n, it) => gloved(toned(c, p, 0.6), p, it, red),
      });
      trousers(me, cream, { dye: { weave: 0 } });
      const vest = karateJacket(me, cream);
      jacketTail(me, cream);
      tied(me, vest, { at: [0, 8.6, 0], colour: black, knot: [10.5, 8.2, 2.2] });
      headband(me, woven(red));
      return me;
    },

    // A wrestler off the docks, as broad as two: beard, a strip of hair, chest hair, a champion's belt.
    brutus() {
      const me = somebody({
        skin: 'middleage_caucasian_male', caucasian: 1, muscle: 1, weight: 0.82, ideal: 0.9, old: 0.15, eyes: 'grey', brows: 'eyebrow012',
        hair: { cut: 'short04', colour: [34, 25, 21], light: 48, shaved: true, scalp: 0.28 },
        sizes: { uarm: 1.52, farm: 1.42, hand: 1.28, clav: 1.42, neck: 1.5, chest: 1.38, belly: 1.34, pelvis: 1.2, thigh: 1.28, shin: 1.24, foot: 1.12, toe: 1.1, head: 1.08 },
        more: { ...trained(1, 0.9, 0.8), 'chin/chin-width-incr': 0.9, 'nose/nose-width2-incr': 0.6, 'nose/nose-hump-incr': 0.4, 'forehead/forehead-nubian-incr': 0.3, 'head/head-square': 0.5 },
        paint: ([r, g, b, a], p, n, it) => hairy([...mixed([r * 0.88, g * 0.82, b * 0.78], [104, 84, 74], 0.6 * ramp(p[1], it.at.head[1] + 5, it.at.head[1] + 10)), a], Math.max(chestHair(p, n) * 1.2, 0.22 * stubble(p, it)), p),
      });
      trousers(me, [46, 34, 46], { grown: (p) => 0.9, ...tucked });
      boots(me, [74, 48, 30]);
      me.add(band(me.skin, { at: [0, 4.5, 0], tall: 6.5, thick: 1.2, over: 2.6, gloss: 0.3, sides: 40, colour: ([u, v]) => { const plate = Math.min(u, 1 - u) < 0.09; return plate ? metal([206, 160, 62])([u, v]) : leather([48, 30, 20])([u, v]); } }));
      for (const s of ['R', 'L']) me.cuff('farm' + s, 0.68, { tall: 8.5, thick: 0.9, gloss: 0.62, colour: ([u, v]) => (v < 0.14 || v > 0.86 ? leather([60, 38, 24])([u, v]) : metal([184, 138, 54])([u, v])) });
      me.wear('bodyparts05_cc0/clothes/grinsegold_beard_sigmund_wip', { cards: true, gloss: 0.25, over: 1, grown: () => 0.5, paint: ([r, g, b, a], p) => [...times([34, 25, 20], 0.5 + 1.1 * clouds([p[0], p[1] * 0.25, p[2]], 0.35)).slice(0, 3), a] });
      return me;
    },

    // A stunt pilot: a petrol blue suit piped in yellow, blond hair tied back.
    kestrel() {
      const blue = [44, 112, 146], yellow = [196, 160, 40];
      const me = somebody({
        mesh: 'female_muscle_13442', skin: 'young_caucasian_female', man: 0, caucasian: 1, muscle: 0.85, weight: 0.42, ideal: 0.9, eyes: 'blue', brows: 'eyebrow007',
        hair: { cut: 'ponytail01', colour: [168, 124, 66], light: 90 },
        sizes: { uarm: 1.05, farm: 1.04, clav: 1.06, chest: 1.04, thigh: 1.06, shin: 1.05, head: 1.03 },
        more: { ...trained(0.4, 0.3, 0.4), 'nose/nose-scale-vert-decr': 0.2, 'cheek/l-cheek-bones-incr': 0.5, 'cheek/r-cheek-bones-incr': 0.5 },
      });
      const high = me.at.neck[1] + 2.6, arm = (p) => Math.abs(p[2]) > Math.abs(me.at.uarmR[2]) + 1, side = (p) => (p[2] > 0 ? 'R' : 'L');
      me.tight({ dyed: true, gloss: 0.18, grown: (p, w) => 0.7 + 0.35 * on(w, 'thigh', 'thighB', 'uarm', 'uarmB'), keep: (p, w) => on(w, 'head') < 0.95 && on(w, 'hand') < 0.6 && p[1] > -54, cut: (p) => high - p[1], paint: (c, p, n) => {
        const t = front(p, n);
        let k = 0.84 + 0.3 * clouds(p, 3);
        if (!arm(p) && t < 0.35 && p[1] > 0) return times([190, 190, 196], k);
        if (p[1] > high - 0.8 || (!arm(p) && t > 5.2 && t < 6.3 && p[1] > 8 && p[1] < 32) || (p[1] < 0 && seam(me, p) < 0.8)) return times(yellow, k);
        if (!arm(p) && Math.abs(t - 5.75) < 0.95 && p[1] > 8 && p[1] < 32) k *= 0.6;
        if ((p[1] < -24 && p[1] > -35 && n[0] > 0.3) || (arm(p) && me.down(p, 'uarm' + side(p)) > 0.85 && me.down(p, 'uarm' + side(p)) < 1.1 && n[0] < 0)) k *= 0.72 + 0.2 * (Math.round(p[1] * 1.3) % 2 ? 1 : 0);
        return times(blue, k);
      } });
      me.tight({ gloss: 0.42 * 1.25, over: 1.2, grown: () => 0.9, keep: (p, w) => p[1] > -20 && (on(w, 'hand') > 0.5 || me.down(p, 'farm' + side(p)) > 0.5) && arm(p), cut: (p) => me.down(p, 'farm' + side(p)) - 0.66, paint: (c, p) => times(yellow, (me.down(p, 'farm' + side(p)) < 0.7 ? 0.6 : 0.8) + 0.3 * clouds(p, 1.5)) });
      boots(me, [176, 142, 40]);
      me.add(band(me.layers.at(-3), { at: [0, 9, 0], tall: 3, thick: 0.6, over: 2, gloss: 0.5, colour: ([u, v]) => (Math.min(u, 1 - u) < 0.05 ? metal([180, 180, 186]) : leather([42, 40, 44]))([u, v]) }));
      return me;
    },

    // After Chun-Li as the 2026 film has them: the high-collared blue dress with studded edges, a pale sash, dark tights,
    // spiked cuffs, white boots, and the hair in two buns.
    jade() {
      const blue = [28, 52, 138], gold = [206, 164, 74], cream = [212, 200, 176], hairs = [20, 17, 20];
      const me = somebody({
        mesh: 'female_muscle_13442', skin: 'young_asian_female', man: 0, asian: 1, muscle: 0.6, weight: 0.36, ideal: 1, brows: 'eyebrow010',
        hair: { cut: 'ponytail01', colour: hairs, light: 90, keep: (p, w, piece) => piece >= 0 && piece < 10 },
        sizes: { uarm: 0.94, farm: 0.94, clav: 0.97, chest: 0.98, belly: 0.94, thigh: 1.03, shin: 0.98 },
        more: { ...trained(0.2, 0.1, 0.45), 'head/head-oval': 0.5, 'chin/chin-width-decr': 0.45, 'chin/chin-triangle': 0.2, 'eyebrows/eyebrows-trans-up': 0.35, ...pair('eyes/*-eye-scale-incr', 0.35), ...pair('cheek/*-cheek-bones-incr', 0.35),
          'nose/nose-scale-horiz-decr': 0.3, 'mouth/mouth-upperlip-volume-incr': 0.4, 'mouth/mouth-lowerlip-volume-incr': 0.35, 'mouth/mouth-angles-up': 0.2 },
        // Sheer dark tights.
        paint: (c, p, n) => (p[1] > 4 || Math.abs(p[2]) > 16 && p[1] > -14 ? c : [...mixed(c, [22, 20, 34], 0.80 - 0.18 * Math.max(0, n[2])).slice(0, 3), 1]),
      });
      const collar = me.at.neck[1] + 4.2, hole = (p) => me.at.uarmR[2] - 1.4 - (p[1] - 27) * (p[1] > 27 ? 0.62 : 1.5) - Math.abs(p[2]);
      const top = me.wear('clothes/female_casualsuit02', { colour: blue, dye: { weave: 0, folds: 0.7 }, gloss: 0.2, over: 0.8, keep: (p, w, piece) => piece === 0, cut: (p, w) => Math.min(hole(p), armless(w)), grown: () => 0.5, paint: ([r, g, b], p) => {
        return hole(p) < 1 && p[1] > 24 ? times(gold, Math.round(p[1] * 1.1) % 2 ? 0.6 : 1.1) : times([r, g, b], 1);
      } });
      me.tight({ dyed: true, gloss: 0.2, over: 1, grown: () => 0.7, keep: (p, w) => on(w, 'neck', 'head', 'chest', 'clav') > 0.5 && p[1] > me.at.neck[1] - 5 && p[1] < collar + 3, cut: (p) => Math.min(collar - p[1], hole(p)), paint: (c, p) => times(p[1] > collar - 0.7 || hole(p) < 1 ? gold : blue, 1) });
      const hem = ([u, v]) => (u < 0.1 || u > 0.9 || v > 0.95 ? times(gold, Math.round(v * 40) % 2 ? 1.05 : 0.6) : times(blue, 0.86 + 0.2 * Math.sin(u * 9 + v * 4) ** 2));
      me.wear('clothes/female_casualsuit02', { colour: blue, dye: { weave: 0.15, folds: 0.6 }, gloss: 0.2, over: 0.9, keep: (p, w, piece, low) => low === 0 && p[1] > -12, cut: (p) => p[1] + 1 + Math.max(0, 6 - Math.abs(p[2]) * 0.7) * 1.2, grown: () => 0.7 });
      for (const [x, way] of [[6.4, 0.12], [-7.2, -0.12]]) me.add(strip(me, { from: 'pelvis', at: [x, 5, 0], way: [way, -1, 0], long: 38, wide: 12, end: 14.5, flat: [0, 0, 1], thick: x > 0 ? 1.6 : 2, wave: 0.6, cols: 6, rows: 12, dyed: true, over: 1.6, gloss: 0.2, colour: hem }));
      const satin = ([u, v]) => times(cream, 0.72 + 0.34 * Math.sin(v * 13 + u * 5) ** 2);
      me.add(band(top, { at: [0, 9, 0], tall: 6, thick: 1, over: 2.4, gloss: 0.2, colour: satin }), ball({ at: [6.5, 8.2, 6.4], size: [1.8, 2, 1.8], on: 'pelvis', over: 3, gloss: 0.2, colour: satin }));
      for (const [way, l] of [[[0.1, -1, 0.3], 30], [[-0.15, -1, 0.15], 25]]) me.add(strip(me, { from: 'pelvis', at: [6.5, 8, 6.8], way, long: l, wide: 3.6, end: 4.6, flat: [1, 0, 0.3], over: 3, gloss: 0.2, colour: satin }));
      boots(me, [214, 210, 202]);
      for (const s of ['R', 'L']) {
        me.cuff('farm' + s, 0.88, { tall: 4.4, thick: 1.1, gloss: 0.6, colour: ([u, v]) => (v < 0.2 || v > 0.8 ? metal(gold) : leather([36, 34, 42]))([u, v]) });
        const axis = unit(sub(me.end['farm' + s], me.at['farm' + s])), mid = add(me.at['farm' + s], sub(me.end['farm' + s], me.at['farm' + s]), 0.88), a = unit(cross(axis, [0, 0, 1])), b = cross(axis, a);
        for (let i = 0; i < 6; i++) { const w = add(a.map((v) => v * Math.cos(i * 1.047)), b, Math.sin(i * 1.047)); me.add(spike({ at: add(mid, w, 3.4), way: w, long: 2.6, wide: 0.9, on: 'farmB' + s, over: 2, gloss: 0.8, colour: metal([214, 210, 204]) })); }
      }
      const h = me.at.head;
      for (const s of [1, -1]) {
        const at = [h[0] - 1.8, h[1] + 9.6, s * 5.2];
        me.add(ball({ at, size: [2.6, 2.5, 2.3], on: 'head', rows: 9, sides: 14, gloss: 0.25, over: 1, colour: ([u, v]) => times(hairs, 0.5 + 1.3 * Math.abs(Math.sin(u * 19 + v * 9)) ** 2) }),
          ball({ at: add(at, [0.2, -1.6, -s * 0.9]), size: [2.4, 0.8, 2.2], on: 'head', gloss: 0.2, over: 1, colour: woven(cream) }));
        for (const l of [15, 12]) me.add(strip(me, { from: 'head', at: add(at, [-1.2, -1.8, s * 1.4]), way: [l > 13 ? -0.5 : -0.15, -1, s * 0.15], long: l, wide: 1.5, end: 2, flat: [1, 0, 0], over: 1.2, gloss: 0.2, colour: woven(cream) }));
      }
      return me;
    },

    // A marshal of nowhere: a dark red uniform buttoned to the chin, silver boards, cap, cape and riding boots.
    regent() {
      const red = [112, 20, 24], silver = [150, 152, 164], night = [30, 24, 34];
      const me = somebody({
        skin: 'middleage_caucasian_male', caucasian: 1, muscle: 0.9, weight: 0.5, ideal: 0.9, old: 0.25, eyes: 'ice', brows: 'eyebrow008', hair: { cut: 'short04', colour: [22, 19, 23], light: 48 },
        sizes: { uarm: 1.22, farm: 1.16, hand: 1.14, clav: 1.26, neck: 1.18, chest: 1.18, belly: 1.08, pelvis: 1.06, thigh: 1.12, shin: 1.08, head: 1.05 },
        more: { ...trained(0.6, 0.6, 0.3), 'chin/chin-height-incr': 0.6, 'chin/chin-prominent-incr': 0.6, 'cheek/l-cheek-inner-decr': 0.8, 'cheek/r-cheek-inner-decr': 0.8, 'nose/nose-hump-incr': 0.7, 'nose/nose-scale-vert-incr': 0.4, 'head/head-rectangular': 0.5 },
        grown: (p, w) => on(w, 'hand') * 0.5, paint: (c, p, n, it) => gloved(hairy(c, 0.25 * stubble(p, it), p), p, { ...it, down: (q, b) => (b.startsWith('hand') ? 0 : it.down(q, b)) }, [34, 30, 36], 0.7),
      });
      trousers(me, red, { from: SUIT, grown: () => 0.9, tuck: -31, paint: ([r, g, b], p, n) => (seam(me, p) < 1 ? times(silver, 0.8) : times([r, g, b], 1)) });
      boots(me, [38, 34, 38], { gloss: 0.62, grown: () => 0.4 });
      me.tight({ gloss: 0.62, over: 1.1, grown: () => 1.4, keep: (p) => p[1] < -29 && p[1] > -48, paint: (c, p) => times([36, 32, 36], p[1] > -31 ? 0.6 : 0.95) });
      const coat = me.wear(SUIT, { colour: red, over: 1.2, keep: (p, w, piece) => piece === 3 && on(w, 'hand') < 0.5, grown: (p) => 0.6 + Math.max(0, 6 - p[1]) * 0.08, paint: ([r, g, b], p, n) => {
        const s = front(p, n), button = [30, 25.5, 21, 16.5].some((y) => Math.hypot(p[1] - y, s - 3.6) < 0.75);
        if (button) return times([196, 176, 116], 1);
        if (s < 50 && Math.abs(p[2] - 5.2) < 0.25 && p[1] > 10) return times([r, g, b], 0.6);
        return times([r, g, b], 1);
      } });
      // The front of the coat, closed to the chin.
      const high = me.at.neck[1] + 3.2;
      me.tight({ dyed: true, gloss: 0.03, over: 1.5, grown: (p) => 1.7, keep: (p, w) => on(w, 'uarm', 'uarmB') < 0.3 && p[1] > 8 && p[1] < me.at.neck[1] + 7, cut: (p) => Math.min(high - p[1], 6.5 + Math.max(0, p[1] - 30) * 1.6 - across(p)), paint: (c, p, n) => {
        const s = front(p, n), y = p[1];
        if ([30, 25, 20, 15].some((q) => Math.hypot(y - q, s - 3.8) < 0.8)) return times([206, 184, 120], 1);
        return times(y > high - 0.8 ? silver : red, 0.86 + 0.26 * clouds(p, 2));
      } });
      me.add(band(coat, { at: [0, 9, 0], tall: 4.4, thick: 0.9, over: 3, gloss: 0.5, sides: 40, colour: ([u, v]) => (Math.min(u, 1 - u) < 0.06 ? metal([200, 200, 208]) : leather([32, 28, 30]))([u, v]) }));
      for (const s of [1, -1]) me.add(ball({ at: [me.at.uarmR[0], me.at.uarmR[1] + 5.2, s * (me.at.uarmR[2] - 1.5)], size: [4.6, 1.3, 5.2], on: s > 0 ? 'clavR' : 'clavL', over: 2, gloss: 0.6, colour: metal(silver) }));
      const h = me.at.head;
      me.add(band(me.skin, { at: [h[0] + 0.8, h[1] + 7.6, 0], up: [-0.12, 1, 0], tall: 3.2, thick: 1.1, near: 14, over: 1.8, gloss: 0.1, colour: ([u, v]) => (Math.min(u, 1 - u) < 0.05 ? metal([206, 184, 120]) : woven([70, 12, 16]))([u, v]) }),
        ball({ at: [h[0] - 0.4, h[1] + 11, 0], size: [9.6, 2.6, 8.8], on: 'head', rows: 8, sides: 18, turn: (v) => [v[0], v[1] + v[0] * 0.18, v[2]], over: 2, gloss: 0.06, colour: woven(red, 9) }),
        ball({ at: [h[0] + 7.8, h[1] + 6.7, 0], size: [4.0, 0.7, 6.0], on: 'head', rows: 6, sides: 16, turn: (v) => [v[0], v[1] - v[0] * 0.35, v[2]], over: 2.2, gloss: 0.75, colour: () => [22, 20, 24, 1] }));
      me.add(strip(me, { from: 'chest', at: [-6.2, 32, 0], way: [-0.12, -1, 0], long: 84, wide: 33, end: 44, flat: [0, 0, 1], thick: 3.4, wave: 1.2, cols: 10, rows: 14, over: 0, gloss: 0.03, colour: ([u, v]) => times(mixed(night, red, 0.25), 0.7 + 0.5 * Math.sin(u * 26) ** 2) }));
      return me;
    },

    // After Cammy: a green sleeveless suit, red beret and gauntlets, two long blond plaits, paint on the legs, heavy boots.
    kite() {
      const green = [30, 74, 54], red = [148, 26, 34], blond = [186, 146, 82];
      const me = somebody({
        mesh: 'female_muscle_13442', skin: 'young_caucasian_female2', man: 0, caucasian: 1, muscle: 0.9, weight: 0.42, ideal: 0.95, eyes: 'lightblue', brows: 'eyebrow011',
        hair: { cut: 'ponytail01', colour: blond, light: 90, keep: (p, w, piece) => piece >= 0 && piece < 10 },
        sizes: { uarm: 1.1, farm: 1.06, clav: 1.06, chest: 1.04, thigh: 1.12, shin: 1.08, head: 1.03 },
        more: { ...trained(0.6, 0.4, 0.8), 'nose/nose-point-up': 0.3, 'chin/chin-width-decr': 0.2 },
        // Camouflage paint on the thighs.
        paint: (c, p) => (p[1] < -8 && Math.abs(p[2]) < 20 ? [...mixed(c, [52, 70, 40], 0.7 * ramp(clouds([p[0], p[1] * 0.7, p[2]], 4.2, 7), 0.56, 0.62) * ramp(-p[1], 8, 12) * (1 - ramp(-p[1], 26, 31))), 1] : c),
      });
      const high = me.at.neck[1] + 3.6, hole = me.at.uarmR[2] - 0.6;
      const suit = me.tight({ dyed: true, gloss: 0.14, over: 1.2, grown: () => 0.8, keep: (p, w) => on(w, 'head') < 0.95 && on(w, 'uarmB', 'farm', 'farmB', 'hand') < 0.3 && p[1] > -15, cut: (p, w) => Math.min(high - p[1], hole + Math.max(0, 23 - p[1]) * 1.5 - Math.abs(p[2]), p[1] + 9.5, armless(w)), paint: (c, p, n) => {
        const seam = Math.abs(front(p, n) - 4.6 - Math.abs(p[1] - 12) * 0.10) < 0.2 || p[1] > high - 0.6 || p[1] < -8.9 || Math.abs(p[2]) > hole - 0.6 && p[1] > 22;
        return times(green, (seam ? 0.62 : 1) * (0.86 + 0.28 * clouds(p, 3)));
      } });
      const side = (p) => (p[2] > 0 ? 'R' : 'L');
      me.tight({ gloss: 0.55, over: 1.2, grown: () => 0.8, keep: (p, w) => p[1] > -20 && Math.abs(p[2]) > me.at.farmR[2] - 3 && me.down(p, 'farm' + side(p)) > 0, cut: (p) => me.down(p, 'farm' + side(p)) - 0.2, paint: (c, p) => {
        const t = me.down(p, 'farm' + side(p));
        return times(red, t < 0.26 || Math.abs((t * 9) % 1 - 0.5) < 0.09 ? 0.6 : 0.98);
      } });
      boots(me, [38, 36, 34], { grown: () => 0.3 });
      for (const s of ['R', 'L']) me.cuff('shin' + s, 0.42, { tall: 3, thick: 1, near: 8, gloss: 0.03, colour: woven(red) });
      me.add(band(suit, { at: [0, 8, 0], tall: 3, thick: 0.7, over: 2, gloss: 0.3, colour: ([u, v]) => (Math.min(u, 1 - u) < 0.05 ? metal([150, 150, 150]) : leather([58, 52, 40]))([u, v]) }));
      const h = me.at.head;
      me.add(band(me.skin, { at: [h[0] + 0.6, h[1] + 8.4, 0], up: [-0.2, 1, 0], tall: 1.7, thick: 1, near: 14, over: 1.8, gloss: 0.3, colour: leather([40, 22, 24]) }),
        ball({ at: [h[0] - 0.8, h[1] + 10.8, 1.4], size: [8.6, 2.9, 8.4], on: 'head', rows: 8, sides: 18, turn: (v) => [v[0], v[1] + v[0] * 0.24 - Math.max(0, v[2]) * 0.22, v[2]], over: 2, gloss: 0.05, colour: woven(red, 7) }),
        ball({ at: [h[0] + 6.6, h[1] + 10.6, 3.6], size: [0.6, 1.3, 1.2], on: 'head', over: 3, gloss: 0.8, colour: metal([206, 184, 120]) }));
      for (const s of [1, -1]) plait(me, { at: [h[0] - 5.4, h[1] + 2.4, s * 3.6], way: [-0.45, -1, s * 0.12], long: 42, thick: 1.9, colour: blond, tie: green });
      return me;
    },

    // A champion of the arena: red hair, a bronze cuirass and greaves, a skirt of leather straps.
    aurelia() {
      const bronze = [150, 100, 48], brass = [196, 146, 70], hide = [88, 50, 28];
      const me = somebody({
        mesh: 'female_muscle_13442', skin: 'middleage_caucasian_female', man: 0.12, caucasian: 1, muscle: 1, weight: 0.6, ideal: 0.8, eyes: 'green', brows: 'eyebrow003',
        hair: { cut: 'ponytail01', colour: [122, 44, 24], light: 90 },
        sizes: { uarm: 1.36, farm: 1.3, hand: 1.16, clav: 1.28, neck: 1.24, chest: 1.2, belly: 1.16, pelvis: 1.1, thigh: 1.26, shin: 1.2, foot: 1.06, head: 1.05 },
        more: { ...trained(1, 0.5, 1), 'chin/chin-width-incr': 0.4, 'chin/chin-prominent-incr': 0.3 },
        paint: ([r, g, b, a], p) => toned([r * 0.88, g * 0.72, b * 0.58, a], p, 0.5),
      });
      const hole = me.at.uarmR[2] - 3.2, side = (p) => (p[2] > 0 ? 'R' : 'L'), high = (p) => me.at.neck[1] - 3 - ramp(p[0], -2, 3) * (3.5 + Math.max(0, 5 - Math.abs(p[2])) * 0.6);
      const plate = me.tight({ gloss: 0.72, over: 0.8, grown: () => 1.1, keep: (p, w) => on(w, 'uarmB', 'farm', 'farmB', 'hand') < 0.1 && p[1] > 0 && p[1] < me.at.neck[1] + 4, cut: (p, w) => { const s = Math.abs(p[2]); return Math.min(armless(w), p[1] - 4, hole + Math.max(0, 24 - p[1]) * 0.9 - s, Math.max(high(p) - p[1], s - 5)); }, paint: (c, p, n) => {
        const s = Math.abs(p[2]), top = high(p);
        if (p[1] > top) return times(hide, 0.9);
        const f = front(p, n), rim = p[1] < 5 || p[1] > top - 0.9 || s > hole + Math.max(0, 24 - p[1]) * 0.9 - 0.9, rib = Math.abs(f - 3.2 - Math.abs(p[1] - 15) * 0.12) < 0.3 && p[1] < 21;
        const curl = f < 7 && p[1] > 20 && p[1] < 30 && Math.abs(Math.hypot(f - 3.6, p[1] - 25) - 2.4) < 0.35;
        return times(rim || curl ? brass : bronze, (rib ? 0.55 : 0.8) + 0.3 * clouds(p, 1.6));
      } });
      me.tight({ gloss: 0.05, over: 0.4, grown: () => 0.6, keep: (p, w) => on(w, 'pelvis', 'thigh') > 0.3 && p[1] < 8 && p[1] > -13, cut: (p) => p[1] + 8, paint: () => times([92, 60, 40], 0.9) });
      me.add(band(plate, { at: [0, 5.4, 0], tall: 4, thick: 0.9, over: 2.6, gloss: 0.6, sides: 40, colour: ([u, v]) => (v < 0.2 || v > 0.8 || Math.round(u * 26) % 2 ? metal(brass) : leather(hide))([u, v]) }));
      for (let i = 0; i < 14; i++) {
        const a = i / 14 * 2 * Math.PI, x = Math.cos(a), z = Math.sin(a);
        me.add(strip(me, { from: 'pelvis', along: Math.abs(z) < 0.3 ? 'pelvis' : z > 0 ? 'thighR' : 'thighL', at: [x * 9 - 0.6, 4.4, z * 12], way: [x * 0.25, -1, z * 0.42], long: 21, wide: 4.6, flat: [-z, 0, x], thick: 0.5, wave: 0.2, rows: 6, over: 5, gloss: 0.3, colour: ([u, v]) => (v > 0.86 || (Math.abs(u - 0.5) < 0.16 && Math.round(v * 9) % 3 === 0) ? metal(brass)([u, v]) : leather(hide)([v, u])) }));
      }
      me.tight({ gloss: 0.72, over: 1.4, grown: () => 1, keep: (p) => p[1] < -23 && p[1] > -57, cut: (p, w, n) => Math.min(-28.5 - p[1] + Math.max(0, n[0]) * 3, p[1] + 54, (n[0] + 0.35) * 5), paint: (c, p, n) => (times(p[1] > -29 || p[1] < -52.5 || n[0] < -0.22 ? brass : bronze, 0.8 + 0.3 * clouds(p, 1.6))) });
      boots(me, hide, { gloss: 0.3, keep: (p) => p[1] < -49 });
      me.tight({ gloss: 0.72, over: 1.4, grown: () => 0.9, keep: (p, w) => p[1] > -20 && Math.abs(p[2]) > me.at.farmR[2] - 2, cut: (p) => { const t = me.down(p, 'farm' + side(p)); return Math.min(t - 0.18, 0.94 - t); }, paint: (c, p) => { const t = me.down(p, 'farm' + side(p)); return times(t < 0.26 || t > 0.86 || Math.abs(t - 0.55) < 0.03 ? brass : bronze, 0.95); } });
      const h = me.at.head;
      me.add(band(me.skin, { at: [h[0] + 1, h[1] + 7.4, 0], up: [-0.2, 1, 0], tall: 1.6, thick: 0.8, near: 14, over: 1.8, gloss: 0.75, colour: metal(brass) }));
      return me;
    },

    // A boxer from the block: black vest, dark jeans, red bandana, wraps and high-tops.
    mack() {
      const red = [150, 26, 30];
      const me = somebody({
        skin: 'young_african_male', african: 1, muscle: 1, weight: 0.55, ideal: 0.9, brows: 'eyebrow004', hair: { cut: 'short01', colour: [18, 15, 15], light: 40, shaved: true },
        sizes: { uarm: 1.32, farm: 1.24, hand: 1.2, clav: 1.24, neck: 1.28, chest: 1.18, belly: 1.08, thigh: 1.1, shin: 1.06, head: 1.05 },
        more: { ...trained(1, 0.8, 0.4), 'chin/chin-width-incr': 0.6, 'nose/nose-width3-incr': 0.3 },
        grown: (p, w) => on(w, 'hand') * 0.6,
        paint: (c, p, n, it) => { const out = gloved(c, p, it, red, 0.62), t = it.down(p, 'farm' + (p[2] > 0 ? 'R' : 'L')); return out === c ? (stubble(p, it) ? hairy(c, 0.35 * stubble(p, it), p, [16, 12, 12]) : c) : times(out, Math.abs((t * 14) % 1 - 0.5) < 0.12 ? 0.7 : 1); },
      });
      const edge = (p) => { const s = Math.abs(p[2]); return Math.min(me.at.uarmR[2] - 3.4 + Math.max(0, 22 - p[1]) * 1.5 - s, me.at.neck[1] - 4 - 4 * ramp(p[0], -1, 3) - p[1] + Math.max(0, s - 5.2) * 3); };
      const vest = me.wear(CASUAL, { colour: [40, 39, 44], dye: { weave: 0 }, over: 0.8, keep: (p, w, piece) => piece === 0 && on(w, 'uarm') < 0.95, grown: () => 0.5, cut: (p, w) => Math.min(edge(p), armless(w)), paint: ([r, g, b], p) => times([r, g, b], edge(p) < 0.7 ? 0.62 : 1) });
      trousers(me, [44, 50, 66], { grown: (p) => 0.9 + Math.max(0, -p[1] - 4) * 0.025, dye: { weave: 0.9 } });
      me.add(band(vest, { at: [0, 7, 0], tall: 3, thick: 0.7, over: 2.2, gloss: 0.4, colour: ([u, v]) => (Math.min(u, 1 - u) < 0.05 ? metal([196, 176, 116]) : leather([40, 28, 22]))([u, v]) }));
      me.wear('clothes/shoes05', { colour: red, gloss: 0.3, over: 1, dye: { weave: 0.9 }, grown: () => 0.3 });
      headband(me, ([u, v]) => (Math.hypot((u * 22) % 1 - 0.5, ((v * 2) % 1 - 0.5) * 0.8) < 0.15 ? [206, 196, 186, 1] : woven(red)([u, v])), { tall: 3.4, ends: [10, 8] });
      return me;
    },

    // The master: a yellow track suit with a black stripe, torn off when hard pressed, with claw marks across the chest.
    drake() {
      const yellow = [214, 164, 30], black = [26, 24, 27], hairs = [27, 22, 22];
      const claws = (p, n) => p[1] > 16 && p[1] < 28 && front(p, n) < 7 && [0, 1, 2].some((i) => Math.abs((p[2] + 1) * 0.75 + (p[1] - 21.5) - (i - 1) * 3.1) < 0.26);
      const me = somebody({
        skin: 'young_asian_male', asian: 1, muscle: 0.98, weight: 0.06, ideal: 1, curl: 0.08, brows: 'eyebrow008', hair: { colour: hairs, locks: 26, points: 1.5, hem: [[0, 5.9], [35, 5.5], [55, 4.7], [66, 2.6], [75, -0.8], [84, 1.6], [98, 2.6], [116, 0.4], [135, -3], [180, -4.4]], lift: [[0, 1.5], [60, 1.1], [100, 0.9], [180, 1.4]] },
        sizes: { uarm: 0.98, farm: 1.06, hand: 1.06, belly: 0.95, thigh: 0.96, head: 1.06 },
        // Lean and wiry: broad under the arms, narrow at the waist, nothing that is not sinew.
        more: { ...trained(0.3, 0.55, 0), 'torso/torso-vshape-incr': 0.8, 'stomach/stomach-tone-incr': 1, ...LEE },
        paint: ([r, g, b, a], p, n) => (claws(p, n) ? [...mixed([r, g, b], [120, 18, 16], 0.8), 1] : toned([r * 0.97, g * 0.86, b * 0.72, a], p, 1)),
      });
      const LONG = 'clothes/male_casualsuit02', high = me.at.neck[1] + 2, k = ([r, g, b]) => (r * 0.3 + g * 0.59 + b * 0.11) / 163;
      trousers(me, yellow, { from: LONG, dye: { weave: 0.3 }, grown: () => 0.7, paint: (c, p, n) => times(seam(me, p) < 1.7 ? black : yellow, k(c)) });
      me.wear(LONG, { colour: yellow, when: 'whole', over: 0.8, dye: { weave: 0 }, keep: (p, w, piece) => piece === 0, grown: () => 0.5, cut: (p) => high - p[1], paint: (c, p, n) => {
        const s = front(p, n), arm = Math.abs(p[2]) > me.at.uarmR[2] - 2;
        if (s < 0.4 || p[1] > high - 2.6 || (arm && Math.abs(n[0] + 0.05) < 0.24) || (!arm && Math.abs(n[0]) < 0.24)) return times(black, k(c) * 1.1);
        return times(yellow, k(c));
      } });
      me.add(band(me.skin, { at: [0, 5.2, 0], tall: 2.4, thick: 2, over: 1.4, when: 'torn', gloss: 0.05, colour: woven(black) }));
      me.wear('clothes/shoes05', { colour: yellow, gloss: 0.3, over: 1, dye: { weave: 0.9 }, paint: ([r, g, b], p, n) => times(Math.abs(n[0]) < 0.2 ? black : [r, g, b], 1) });
      return me;
    },

    // The American champion, after Chuck Norris in Way of the Dragon: a thick auburn mop, a square and hairy trunk, plain
    // white cotton trousers and white shoes.
    lancer() {
      const white = [206, 201, 188], hairs = [112, 71, 46];
      const pelt = (p, n) => 0.75 * clouds(p, 2.4, 9) * Math.max(chestHair(p, n), 1.5 * ramp(p[1], 14, 22) * (1 - ramp(p[1], 29, 33)) * (1 - ramp(front(p, n), 8, 13)), 0.5 * ramp(p[1], 2, 6) * (1 - ramp(p[1], 14, 20)) * (1 - ramp(front(p, n), 2, 7)), 0.5 * ramp(Math.abs(p[2]), 11, 15) * ramp(p[1], 2, 8));
      const me = somebody({
        skin: 'young_caucasian_male', caucasian: 1, muscle: 0.8, weight: 0.6, ideal: 0.95, old: 0.12, curl: 0.08, eyes: 'blue', brows: 'eyebrow012', hair: { colour: hairs, locks: 30, points: 1, sweep: 0.35, ridge: 0.6, hem: [[-180, -4.4], [-120, -3.4], [-82, -2], [-66, -0.6], [-54, 4], [-36, 6.6], [0, 5.8], [30, 4.8], [52, 4], [64, -0.4], [82, -2], [120, -3.4], [180, -4.4]], lift: [[0, 1.1], [60, 0.9], [100, 0.8], [180, 1.1]] },
        sizes: { uarm: 1.12, farm: 1.12, hand: 1.1, clav: 1.12, neck: 1.14, chest: 1.12, belly: 1.12, pelvis: 1.04, thigh: 1.04, head: 1.05 },
        more: { ...trained(0.45, 0.45, 0.3), ...NORRIS },
        paint: ([r, g, b, a], p, n) => hairy(toned([r * 0.97, g * 0.9, b * 0.84, a], p, 0.3), pelt(p, n), p, [84, 48, 28]),
      });
      trousers(me, white, { dye: { weave: 0 }, grown: (p) => 1.1 + Math.max(0, -p[1] - 4) * 0.045 });
      me.add(band(me.skin, { at: [0, 5, 0], tall: 2.6, thick: 2.1, over: 1.4, gloss: 0.03, colour: ([u, v]) => times(white, 0.78 + 0.2 * Math.sin(u * 160) ** 2) }));
      me.wear('clothes/shoes05', { colour: [200, 198, 192], gloss: 0.15, over: 0.6, dye: { weave: 0.5 } });
      return me;
    },
  };
}
