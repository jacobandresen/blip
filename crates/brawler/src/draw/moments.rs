//! How each opens a round, wins it (DRAKE and LANCER) and takes losing it, keyed in the round (`keyed.rs`). The bows and
//! the other wins are recorded: `takes.rs`.

use super::keyed::{key, keyed, smooth, Key, KEYS};
use super::*;

/// The keys, their times in seconds: once through to the fourth, then there and back between that and the last, `beat` radians a
/// second (none: straight on). And whether the hands are open.
struct Show { keys: [Key; KEYS], beat: f32, open: bool }

type Hands = [[f32; 3]; 2];
type Feet = [[f32; 4]; 2];

const HANGING: Hands = [[3.0, -43.0, 17.0], [3.0, -43.0, -17.0]];
/// Standing easy, the hips `high`, the feet `wide` of them and the hips turned `face`.
const fn easy(high: f32, wide: f32, face: f32) -> Key {
    key(0.0, [0.0, high], [face, 0.0, 0.0], [[-wide, 0.0, 8.0, face + 15.0], [wide, 0.0, -8.0, 0.0]], HANGING)
}
/// `k`, at `at`, with the hands there, the trunk so and the eyes so far down.
const fn then(k: Key, at: f32, trunk: [f32; 3], nod: f32, hands: Hands) -> Key { Key { at, trunk, nod, hands, ..k } }

/// Two fists on the chest, one after the other, the head back.
const BEATS: Show = {
    let k = easy(54.0, 16.0, 28.0);
    Show { beat: 14.0, open: false, keys: [k, then(k, 0.24, [28.0, 0.0, -9.0], -14.0, [[12.0, -14.0, 38.0], [12.0, -14.0, -38.0]]),
        then(k, 0.42, [28.0, 4.0, -8.0], -14.0, [[20.0, -8.0, 26.0], [22.0, -8.0, -26.0]]),
        then(k, 0.55, [28.0, -5.0, -6.0], -10.0, [[14.0, -14.0, 4.0], [24.0, -7.0, -25.0]]),
        then(k, 0.68, [28.0, 5.0, -6.0], -10.0, [[24.0, -7.0, 25.0], [14.0, -14.0, -4.0]])] }
};
/// Hands behind the back; then the arm flung out: that one.
const POINTS: Show = {
    let k = easy(58.0, 6.0, 22.0);
    Show { beat: 5.0, open: false, keys: [then(k, 0.0, [22.0, 0.0, -2.0], -4.0, [[-10.0, -34.0, 5.0], [-10.0, -34.0, -5.0]]),
        then(k, 0.36, [24.0, 4.0, -5.0], -9.0, [[-10.0, -34.0, 5.0], [-8.0, -35.0, -9.0]]),
        then(k, 0.56, [16.0, -4.0, -2.0], -4.0, [[-2.0, -33.0, 18.0], [10.0, 4.0, -32.0]]),
        then(k, 0.74, [8.0, -14.0, 5.0], 2.0, [[0.0, -33.0, 21.0], [38.0, -4.0, -9.0]]),
        then(k, 0.9, [8.0, -12.0, 4.0], 2.0, [[0.0, -33.0, 21.0], [35.0, -5.0, -9.0]])] }
};
/// The wai: palms together, the head bowed to them.
const WAI: Show = {
    let (k, palms) = (easy(57.0, 7.0, 24.0), [[16.0, -8.0, 1.5], [16.0, -8.0, -1.5]]);
    Show { beat: 0.0, open: true, keys: [k, then(k, 0.34, [24.0, 0.0, -1.0], 2.0, palms), then(k, 0.62, [22.0, 0.0, 17.0], 34.0, [[17.0, -4.0, 1.5], [17.0, -4.0, -1.5]]),
        then(k, 0.95, [22.0, 0.0, 0.0], 4.0, palms), then(k, 1.4, [22.0, 0.0, 2.0], 5.0, palms)] }
};
/// The arena's greeting: an arm up to the crowd, the other fist beaten on the heart.
const HAILS: Show = {
    let k = easy(56.0, 13.0, 34.0);
    Show { beat: 9.0, open: false, keys: [k, then(k, 0.24, [34.0, 0.0, -2.0], -6.0, [[8.0, -36.0, 20.0], [14.0, -14.0, -38.0]]),
        then(k, 0.46, [34.0, 4.0, -6.0], -14.0, [[24.0, -9.0, 14.0], [10.0, 35.0, -18.0]]),
        then(k, 0.6, [34.0, -4.0, -5.0], -12.0, [[13.0, -13.0, -4.0], [10.0, 36.0, -16.0]]),
        then(k, 0.72, [34.0, 0.0, -5.0], -12.0, [[21.0, -11.0, 5.0], [10.0, 36.0, -16.0]])] }
};
/// The gloves tapped together, bouncing on the toes.
const TAPS: Show = {
    let k = easy(52.0, 13.0, 22.0);
    Show { beat: 13.0, open: false, keys: [k, then(k, 0.24, [22.0, 0.0, 8.0], 6.0, [[20.0, -18.0, 12.0], [20.0, -18.0, -12.0]]),
        then(k, 0.4, [22.0, 0.0, 10.0], 8.0, [[23.0, -12.0, 9.0], [23.0, -12.0, -9.0]]),
        then(k, 0.5, [22.0, 0.0, 11.0], 9.0, [[23.0, -11.0, 3.5], [23.0, -11.0, -3.5]]),
        Key { seat: [0.0, 55.0], ..then(k, 0.62, [22.0, 0.0, 9.0], 7.0, [[23.0, -12.0, 11.0], [23.0, -12.0, -11.0]]) }] }
};
/// Side on, a palm up held out at whoever it is, the fingers curling: come on.
const COME_ON: Show = {
    let k = easy(54.0, 16.0, 62.0);
    Show { beat: 12.0, open: true, keys: [then(k, 0.0, [62.0, 0.0, -2.0], 2.0, [[12.0, -18.0, 10.0], [16.0, -24.0, -12.0]]),
        then(k, 0.34, [62.0, 0.0, -4.0], 0.0, [[12.0, -18.0, 6.0], [18.0, -22.0, -14.0]]),
        then(k, 0.6, [64.0, 0.0, -4.0], -3.0, [[13.0, -17.0, 3.0], [14.0, -14.0, -26.0]]),
        then(k, 0.76, [66.0, 0.0, -3.0], -4.0, [[13.0, -17.0, 3.0], [10.0, -8.0, -35.0]]),
        then(k, 0.88, [66.0, 0.0, -3.0], -5.0, [[13.0, -17.0, 3.0], [11.0, 0.0, -28.0]])] }
};
/// Before the duel in the Colosseum: palms pressed hard together, the neck eased, the knuckles cracked.
const LOOSENS: Show = {
    let k = easy(57.0, 9.0, 40.0);
    Show { beat: 28.0, open: false, keys: [k, then(k, 0.24, [40.0, 0.0, -2.0], 6.0, [[17.0, -13.0, 1.5], [17.0, -13.0, -1.5]]),
        then(k, 0.62, [40.0, 0.0, 6.0], 38.0, [[15.0, -11.0, 1.5], [15.0, -11.0, -1.5]]),
        then(k, 0.95, [40.0, -4.0, 0.0], 8.0, [[16.0, -18.0, 3.0], [18.0, -17.0, -2.5]]),
        then(k, 1.07, [40.0, 9.0, 1.0], 8.0, [[15.0, -15.0, 4.0], [16.0, -19.0, -1.5]])] }
};

/// DRAKE's: the sticks whirled and caught under the arm, then the thumb across the nose.
const THUMB: Show = {
    let (k, tucked) = (easy(54.0, 15.0, 45.0), [[9.0, -25.0, 4.0], [26.0, -10.0, -22.0]]);
    Show { beat: 10.0, open: false, keys: [then(k, 0.0, [45.0, 0.0, -2.0], 0.0, [[14.0, -16.0, 10.0], [14.0, -26.0, -14.0]]),
        then(k, 1.0, [48.0, 0.0, -4.0], -4.0, tucked), then(k, 1.5, [48.0, 0.0, -4.0], -4.0, tucked),
        then(k, 1.72, [40.0, 0.0, -6.0], -10.0, [[14.0, 9.0, -2.0], [12.0, -26.0, -16.0]]),
        then(k, 1.86, [40.0, 4.0, -6.0], -12.0, [[19.0, 8.0, 9.0], [12.0, -26.0, -16.0]])] }
};
/// Fist and palm, and the bow.
const SALUTES: Show = {
    let (k, joined) = (easy(57.0, 6.0, 26.0), [[18.0, -13.0, 1.5], [20.0, -12.0, -1.5]]);
    Show { beat: 0.0, open: false, keys: [k, then(k, 0.36, [26.0, 0.0, -1.0], 4.0, joined), Key { seat: [-9.0, 56.0], ..then(k, 0.85, [24.0, 0.0, 26.0], 32.0, joined) },
        then(k, 1.4, [24.0, 0.0, 2.0], 6.0, joined), then(k, 2.2, [24.0, 0.0, 0.0], 5.0, joined)] }
};
/// The knee up and the foot driven through the boards, the fists clenched low.
const STAMPS: Show = {
    let (k, low) = (easy(55.0, 15.0, 30.0), [[10.0, -32.0, 21.0], [12.0, -32.0, -20.0]]);
    let sunk = Key { seat: [2.0, 46.0], feet: [[-20.0, 0.0, 9.0, 40.0], [20.0, 0.0, -9.0, 0.0]], ..k };
    Show { beat: 3.0, open: false, keys: [k, Key { feet: [[-10.0, 0.0, 8.0, 40.0], [18.0, 28.0, -8.0, 0.0]], ..then(k, 0.2, [28.0, 0.0, -6.0], 4.0, [[14.0, -22.0, 20.0], [16.0, -22.0, -18.0]]) },
        then(sunk, 0.33, [26.0, 0.0, 16.0], 0.0, low), then(sunk, 0.7, [26.0, 0.0, 12.0], -4.0, low), then(sunk, 1.4, [26.0, 0.0, 9.0], -5.0, low)] }
};
/// LANCER's: tall, a fist on the hip, and a hand wagged at whoever it was: no, no.
const WAGS: Show = {
    let k = easy(56.0, 11.0, 34.0);
    Show { beat: 9.0, open: true, keys: [k, then(k, 0.35, [30.0, 0.0, -2.0], -2.0, [[-2.0, -34.0, 21.0], [16.0, -22.0, -16.0]]),
        then(k, 0.7, [24.0, 0.0, -3.0], -3.0, [[-2.0, -34.0, 21.0], [23.0, 2.0, -24.0]]),
        then(k, 0.9, [22.0, -2.0, -3.0], -3.0, [[-2.0, -34.0, 21.0], [18.0, 5.0, -29.0]]),
        then(k, 1.1, [26.0, 2.0, -3.0], -3.0, [[-2.0, -34.0, 21.0], [26.0, 5.0, -15.0]])] }
};
/// Over LANCER: a pinch of chest hair held up to the lips, and blown away.
const PLUCKS: Show = {
    let k = easy(55.0, 14.0, 36.0);
    Show { beat: 0.0, open: false, keys: [k, then(k, 0.26, [36.0, 0.0, 4.0], 20.0, [[24.0, -20.0, 6.0], [12.0, -28.0, -16.0]]),
        then(k, 0.52, [36.0, 0.0, -4.0], 0.0, [[21.0, 6.0, -4.0], [12.0, -28.0, -16.0]]), then(k, 0.8, [36.0, 0.0, 1.0], 2.0, [[23.0, 6.0, -5.0], [12.0, -28.0, -16.0]]),
        then(k, 1.3, [36.0, 0.0, -5.0], -8.0, [[25.0, 3.0, 2.0], [12.0, -28.0, -16.0]])] }
};
/// And the match won: down on a knee to him, fist in palm, the head bowed.
const HONOURS: Show = {
    let (k, joined) = (easy(55.0, 14.0, 30.0), [[17.0, -14.0, 1.5], [19.0, -13.0, -1.5]]);
    let down = Key { seat: [-7.0, 32.0], feet: KNEEL, ..k };
    Show { beat: 0.0, open: false, keys: [k, then(k, 0.4, [26.0, 0.0, 2.0], 14.0, [[12.0, -28.0, 12.0], [16.0, -26.0, -10.0]]),
        then(down, 1.05, [16.0, 0.0, 8.0], 16.0, [[13.0, -24.0, 6.0], [18.0, -22.0, -5.0]]),
        then(down, 1.45, [14.0, 0.0, 6.0], 12.0, joined), then(down, 2.1, [14.0, 0.0, 20.0], 40.0, joined)] }
};

/// Down to this, and breathing there, `beat` as fast.
const fn lost(seat: [f32; 2], trunk: [f32; 3], nod: f32, feet: Feet, hands: Hands, beat: f32, open: bool) -> Show {
    let [face, wound, lean] = trunk;
    let giving = Key { feet, seat: [seat[0] * 0.5, 46.0 + 0.1 * (seat[1] - 30.0)], ..easy(50.0, 0.0, 0.0) };
    let down = Key { seat, feet, ..giving };
    Show { beat, open, keys: [then(giving, 0.0, [face, wound, 6.0], 10.0, [[16.0, -30.0, 15.0], [20.0, -28.0, -14.0]]),
        then(giving, 0.26, [face, wound, 4.0 + lean * 0.4], 16.0, [[8.0, -36.0, 20.0], [16.0, -32.0, -18.0]]),
        then(down, 0.62, [face, wound, lean * 0.7], nod * 0.6, hands), then(down, 1.05, trunk, nod, hands),
        then(down, 1.6, [face, wound, lean - 4.0], nod - 5.0, hands)] }
}
/// On the near knee.
const KNEEL: Feet = [[-33.0, 0.0, 9.0, 8.0], [20.0, 0.0, -9.0, 0.0]];
/// In roster order.
const LOST: [Show; ROSTER] = [
    // RYUKA: a fist to the boards at his side, the head bowed.
    lost([-10.0, 30.0], [10.0, 0.0, 55.0], 48.0, KNEEL, [[1.0, -44.0, 11.0], [6.0, -22.0, -8.0]], 2.4, false),
    // BRUTUS: the head hanging, one arm over his knee, the other dropped.
    lost([-12.0, 29.0], [14.0, 0.0, 34.0], 46.0, [[-34.0, 0.0, 12.0, 12.0], [22.0, 0.0, -12.0, 0.0]], [[4.0, -43.0, 15.0], [14.0, -28.0, -8.0]], 2.0, true),
    // KESTREL: an arm across the ribs, the other hand to the boards.
    lost([-8.0, 31.0], [22.0, 8.0, 55.0], 8.0, KNEEL, [[9.0, -20.0, -5.0], [13.0, -45.0, -11.0]], 3.4, true),
    // JADE: kneeling upright, the hands folded on her knee, the eyes down.
    lost([-6.0, 33.0], [12.0, 0.0, 6.0], 40.0, KNEEL, [[17.0, -34.0, 3.0], [19.0, -33.0, -2.0]], 1.8, true),
    // REGENT: a hand still held out for what he has lost.
    lost([-8.0, 32.0], [6.0, 0.0, 22.0], -6.0, KNEEL, [[12.0, -17.0, 5.0], [34.0, -7.0, -10.0]], 2.6, true),
    // KITE: beating the boards.
    {
        let Show { keys: [a, b, c, d, e], .. } = lost([-9.0, 31.0], [8.0, 0.0, 55.0], 44.0, KNEEL, [[2.0, -44.0, 11.0], [22.0, -20.0, -13.0]], 0.0, false);
        Show { beat: 8.0, open: false, keys: [a, b, c, d, Key { trunk: d.trunk, hands: [[2.0, -44.0, 11.0], [20.0, -45.0, -12.0]], ..e }] }
    },
    // AURELIA: leaning on her front knee with both hands.
    lost([-8.0, 33.0], [10.0, 0.0, 34.0], 30.0, [[-33.0, 0.0, 10.0, 8.0], [24.0, 0.0, -10.0, 0.0]], [[9.0, -30.0, 2.0], [11.0, -29.0, -6.0]], 2.2, true),
    // MACK: the gloves hung between his knees, spent.
    lost([-10.0, 29.0], [10.0, 0.0, 42.0], 50.0, KNEEL, [[5.0, -43.0, 8.0], [9.0, -43.0, -3.0]], 3.0, false),
    // DRAKE: on one knee, looking up, a hand on the other.
    lost([-7.0, 32.0], [20.0, 0.0, 3.0], -10.0, KNEEL, [[7.0, -37.0, 15.0], [22.0, -36.0, -8.0]], 2.8, false),
    // LANCER: on his feet, bent over, both hands on his knees.
    lost([-12.0, 50.0], [14.0, 0.0, 52.0], 16.0, [[-10.0, 0.0, 10.0, 14.0], [14.0, 0.0, -10.0, 0.0]], [[-9.0, -42.0, 12.0], [4.0, -42.0, -10.0]], 2.8, true),
];

fn show_of(f: &Fighter) -> Option<&'static Show> {
    Some(match f.act {
        Act::Defeat => &LOST[f.who],
        Act::Bow => match (intro_now(f), f.arch().build) {
            (Intro::WarmUp, _) => &LOOSENS,
            (_, Build::Bare) => &BEATS,
            (_, Build::Uniform) => &POINTS,
            (_, Build::Commando) => &WAI,
            (_, Build::Gladiator) => &HAILS,
            (_, Build::Ganger) => &TAPS,
            _ => &COME_ON,
        },
        Act::Victory if over_lancer(f) => if plucking(f) { &PLUCKS } else { &HONOURS },
        Act::Victory if f.arch().build == Build::Duelist => &WAGS,
        Act::Victory if formless(f.who) => [&THUMB, &SALUTES, &COME_ON, &STAMPS][f.stumble_roll as usize % 4],
        _ => return None,
    })
}

/// `f` at one of these, out of the `guard` or back to it; and whether the hands are open.
pub(super) fn moment(f: &Fighter, guard: &Body) -> Option<(Body, bool)> {
    let Show { keys, beat, open } = show_of(f)?;
    let (from, to) = (keys[3].at, keys[4].at);
    let k = if f.t < from || *beat == 0.0 { f.t } else { from + (to - from) * 0.5 * (1.0 - ((f.t - from) * beat).cos()) };
    let mut b = keyed(keys, k);
    // DRAKE's sticks (`draw_sticks`), whirled in a figure of eight in front of the shoulder.
    if twirls(f) {
        let a = f.t * 24.0;
        let on = smooth((f.t - 0.1) / 0.1) * (1.0 - smooth((f.t - if f.act == Act::Bow { 0.55 } else { 0.85 }) / 0.12));
        let way = b.chest();
        let hand = b.neck() + way * (22.0 + 6.0 * a.cos()) + macroquad::math::vec3(0.0, -13.0 + 5.0 * (2.0 * a).sin(), 0.0);
        let hand = b.arm(0)[2].lerp(hand, on);
        b.hand_to(0, hand, way * 2.0);
    }
    let on = if f.act == Act::Bow { 1.0 - smooth((f.t - 1.25) / 0.32) } else { smooth(f.t / 0.3) };
    Some((guard.eased(&b, on), *open))
}
