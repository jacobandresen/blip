// Who watches Brawler's fights: everyday people, of fewer points than the fighters (see make_brawler_figures.mjs). Places as in
// tailor.mjs. Cloth that is near white here takes the colour the stage gives it.
import { jacketTail, karateJacket, leather, tailor, tied, trousers } from './tailor.mjs';

const WHITE = [214, 212, 206], DARK = [30, 27, 28], BROWN = [70, 46, 32];
const MAKE = { budget: 1050, side: 256, worth: (v) => 1 + 3 * ((v.w.get(4) ?? 0) > 0.5) };

export function crowd(assets) {
  const tailored = tailor(assets), somebody = (who) => tailored({ muscle: 0.55, weight: 0.5, ideal: 0.6, make: MAKE, ...who });
  const man = (who) => somebody({ mesh: 'male_generic', caucasian: 1, ...who }), woman = (who) => somebody({ mesh: 'female_generic', skin: 'young_caucasian_female', man: 0, caucasian: 1, ...who });
  /** A top out of a set of clothes, plain, in a colour the game may change. */
  const top = (me, from, how) => me.wear(from, { colour: WHITE, dye: { weave: 0, folds: 1.4 }, keep: (p, w, piece, low) => low !== 0, grown: () => 0.7, ...how });
  const jeans = (me, colour = [52, 70, 104], how) => trousers(me, colour, { dyed: false, dye: { weave: 1, folds: 1.2 }, grown: () => 0.9, ...how });
  const shoes = (me, colour = BROWN, from = 'clothes/shoes01') => me.wear(from, { colour, dyed: false, gloss: 0.3, over: 0.6, dye: { weave: 0.7 } });
  const cap = (me, colour) => me.wear('hats01_cc0/clothes/toigo_maga_hat', { colour, dyed: false, over: 1, dye: { weave: 0 } });
  const student = (me) => {
    trousers(me, WHITE, { dye: { weave: 0 } });
    const jacket = karateJacket(me, WHITE, { sleeves: true });
    jacketTail(me, WHITE);
    tied(me, jacket, { at: [0, 8.6, 0], colour: leather(DARK), knot: [9.5, 8.2, 2.2] });
    return me;
  };
  return {
    /** Dungarees over a vest, and a flat cap. */
    docker() {
      const me = man({ skin: 'middleage_caucasian_male', old: 0.4, weight: 0.62, brows: 'eyebrow012', hair: { cut: 'short02', colour: [78, 62, 50] } });
      me.wear('clothes/male_worksuit01', { grown: () => 0.4 });
      me.wear('hats01_cc0/clothes/jujube_newsboy_cap', { over: 1 });
      shoes(me);
      return me;
    },
    /** A T-shirt and jeans. */
    mate() {
      const me = man({ skin: 'young_african_male', caucasian: 0, african: 1, hair: { cut: 'short01', colour: [20, 17, 17], light: 40, shaved: true } });
      top(me, 'clothes/male_casualsuit06');
      jeans(me);
      shoes(me, [200, 198, 192], 'clothes/shoes02');
      return me;
    },
    /** The same in a woman's cut, her hair tied up. */
    lass() {
      const me = woman({ skin: 'young_asian_female', caucasian: 0, asian: 1, hair: { cut: 'ponytail01', colour: [30, 24, 24], light: 80 } });
      top(me, 'clothes/female_casualsuit01', { grown: () => 1.5 });
      me.wear('clothes/female_casualsuit01', { keep: (p, w, piece, low) => low === 0, grown: () => 1.2 });
      shoes(me, [200, 198, 192], 'clothes/shoes02');
      return me;
    },
    /** A striped blouse and long hair. */
    neighbour() {
      const me = woman({ african: 0.4, caucasian: 0.6, skin: 'middleage_caucasian_female', old: 0.2, hair: { cut: 'long01', colour: [46, 30, 24], light: 80 } });
      top(me, 'clothes/female_elegantsuit01', { grown: () => 1.5, keep: (p, w, piece) => piece === 0 });
      me.wear('clothes/female_casualsuit01', { colour: [46, 44, 52], dyed: false, keep: (p, w, piece, low) => low === 0, grown: () => 1.2 });
      shoes(me, DARK);
      return me;
    },
    /** A long-sleeved jersey, jeans and a cap. */
    fan() {
      const me = man({ skin: 'young_caucasian_male2', caucasian: 0.7, asian: 0.3, hair: { cut: 'short02', colour: [40, 30, 26] } });
      top(me, 'clothes/male_casualsuit02');
      jeans(me, [44, 48, 60]);
      shoes(me, [200, 198, 192], 'clothes/shoes02');
      cap(me, [150, 30, 32]);
      return me;
    },
    /** A field jacket over work trousers, and a cap. */
    crew() {
      const olive = [88, 92, 62], me = man({ skin: 'middleage_caucasian_male', old: 0.2, hair: { cut: 'short03', colour: [90, 70, 48] } });
      me.wear('clothes/male_casualsuit05', { keep: (p, w, piece, low) => low !== 0, colour: olive, dyed: false, grown: () => 0.5 });
      jeans(me, [92, 88, 64], { from: 'clothes/male_casualsuit05' });
      shoes(me, DARK);
      cap(me, olive);
      return me;
    },
    /** Shaven, in a habit with a cord round it. */
    monk() {
      const me = man({ skin: 'middleage_asian_male', caucasian: 0, asian: 1, old: 0.25 });
      me.wear('suits02_cc0/clothes/donitz_monk_robe', { colour: WHITE, dye: { weave: 0.4 }, grown: () => 0.6 });
      return me;
    },
    /** The karate suit of a school. */
    student() { return student(man({ skin: 'young_asian_male', caucasian: 0, asian: 1, hair: { cut: 'short02', colour: [26, 22, 22] } })); },
  };
}
