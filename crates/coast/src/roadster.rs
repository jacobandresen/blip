//! The player's roadster, from its own panels (coachwork.rs) as the traffic is, seen in true perspective from a chase camera: its
//! body on its springs (rolling away from a turn, diving under the brake, squatting on the gas, bouncing over crests), the whole car
//! tilted to the road's grade and turned to its heading, the wheels turning and the front pair steering, dents pressed into it as it is
//! knocked. In it the driver turns the wheel and reaches for the gear lever at each shift, and the passenger's hair is simulated strand by
//! strand in the wind (Hair).
//!
//! Units are the road's world units (a road half-width is 2000; the car is 500 wide, about 1.8 m, so a metre is about
//! 278). The car's own frame: x to the right, y up from the road, z forward from the tail.

use crate::car::{Mode, Player, GEARS};
use crate::coachwork::{self, matt, paint, Day, Finish, Lamps, Lens, Mesh, Pose, Skin, CHROME, SCREEN, SUN};
use crate::draw::warmth;
use crate::fleet::{self, End, Hull, CLEAR, DARK, RED};
use crate::road::{Road, HORIZON, ROAD_W, XS};
use crate::Game;

pub use blip::vec3::V3;
use blip::vec3::{add, dot, lerp, mul, norm, sub};

/// The chase camera looks level, so it shares the road's horizon. Its focal length and distance draw the tail's 500
/// units 160 px across (the road's own scale there: CAM_BACK = FOCAL * 500 / 160), and its height puts the road under
/// the tail where the road camera does (HORIZON + YS), which makes it the road camera's 1000 units. The angle it looks
/// down at the car is then atan(XS / FOCAL) whatever the distance: the road camera's own 100-degree lens would show
/// the car from 50 degrees above, all deck; 800 px gave 22 degrees and still too much; 1100 px gives 16, the car's
/// back and side as a chase camera sees them, the nose at 0.75 of the tail's scale.
pub use crate::coachwork::FOCAL;
pub const CAM_BACK: f32 = FOCAL * 500.0 / 160.0;
pub const CAM_UP: f32 = XS * CAM_BACK / FOCAL;


/// The body: half its width, the length, its middle, the axles and the wheels.
pub const W: f32 = 250.0;
pub const LEN: f32 = 1170.0;
const MID: f32 = 585.0;
const AXLES: [f32; 2] = [240.0, 915.0];
const WHEEL_R: f32 = 92.0;
const WHEEL_X: f32 = W - 38.0;
/// The cockpit, from its rear bulkhead to the dash.
const COCKPIT: (f32, f32) = (380.0, 730.0);
/// The tailpipe's and the tail lamps' middles.
const TAILPIPE: V3 = [-150.0, 72.0, -26.0];
const LAMP: V3 = [166.0, 160.0, -12.0];

/// A 1950s roadster's metallic paint, Tropical Turquoise; red leather, as in the period's British ones, piped in cream.
const PAINT: [u8; 3] = [52, 150, 160];
const LEATHER: Skin = matt([134, 38, 36]);
const CREAM: Skin = matt([246, 238, 214]);

/// The body: a rounded tail falling away to the bumper, the wings swelling over the wheels above the deck between them (an MG A's, a
/// Healey's), the open cockpit, the long bonnet sloping to the nose.
fn hull(dents: &[(V3, f32)]) -> Hull<'_> {
    Hull {
        w: W, long: LEN, axles: AXLES, arch: 118.0, sill: 58.0, crown: 9.0, cockpit: COCKPIT, dents,
        top: &[(0.0, 172.0), (18.0, 202.0), (60.0, 226.0), (140.0, 241.0), (380.0, 248.0), (730.0, 252.0), (800.0, 250.0), (1000.0, 238.0), (1120.0, 218.0), (LEN, 180.0)],
        wings: &[(180.0, 215.0, 30.0), (915.0, 185.0, 22.0)],
        tail: End { r: 110.0, by: 44.0, low: 104.0, bow: 24.0 }, nose: End { r: 170.0, by: 60.0, low: 62.0, bow: 34.0 },
    }
}

/// How the car sits this frame: the body on its springs, the whole car (its wheels too), and its two people, who lean back from the
/// hips when pressed into their seats.
struct Stand { body: Pose, car: Pose, lean: Pose, steer: f32, spin: f32 }

/// The hills are drawn steeper than any road; the car leans with them to 9 degrees at most. Past the camera's own 16 its
/// underside filled the picture on every climb.
const STEEPEST: f32 = 0.16;

impl Stand {
    fn of(g: &Game) -> Self {
        let c = &g.car;
        let mut yaw = c.yaw();
        let mut dx = 0.0;
        match c.mode {
            // A spin turns the car right round once and a half, slowing.
            Mode::Spin => { yaw = crate::car::spun(c.t) * if c.back_x < c.x { -1.0 } else { 1.0 }; }
            Mode::Bump => { dx = (c.t * 50.0).sin() * 16.0; }
            Mode::Drive => {}
        }
        let rough = if c.off > 0.0 { 5.0 } else { 1.5 };
        let buzz = (blip::math::hash((c.z / 40.0) as i32, 3, 11) - 0.5) * rough * c.pct().min(1.0) * 2.0;
        // The body on its springs; then the whole car tilted to the grade about the rear wheels' footprint, turned to its heading about
        // its middle.
        let whole = |p: Pose| p.turned(0, -STEEPEST * (grade(&g.road, c) / STEEPEST).tanh(), [0.0, 0.0, AXLES[0]]).turned(1, yaw, [0.0, 0.0, MID]).moved([dx, 0.0, 0.0]);
        let axis = [0.0, 90.0, MID];
        let body = whole(Pose::REST.turned(2, -c.roll.at, axis).turned(0, c.pitch.at * 0.035, axis).moved([0.0, c.bounce.at * 6.0 + buzz, 0.0]));
        Self { body, car: whole(Pose::REST), lean: Pose::REST.turned(0, -g.push * PRESS_RECLINE, [0.0, HIPS, SHOULDER.1]).within(&body), steer: c.wheel, spin: c.z / WHEEL_R }
    }
}

/// The road's grade under the car, as an angle: the rise between the axles over their distance.
fn grade(road: &Road, c: &Player) -> f32 {
    // The road's heights are world units like its lengths; the car spans its axles' 675 units, 0.0035 segments.
    let rise = road.height(c.z + crate::road::SEG * 0.6) - road.height(c.z - crate::road::SEG * 0.6);
    (rise / (crate::road::SEG * 1.2)).atan()
}


/// The chase camera's lens, the car's line at screen `cx`.
pub fn lens(cx: f32) -> Lens { Lens { ahead: (cx, HORIZON), back: CAM_BACK, aside: 0.0, up: CAM_UP } }

/// A point of the car on screen, and pixels to a unit there.
fn spot(p: V3, cx: f32) -> (f32, f32, f32) { let (x, y, zc) = lens(cx).at(p); (x, y, FOCAL / zc) }

/// The body with what is fixed to it, dented and broken as far as the `damage` goes.
fn body(damage: f32) -> Mesh {
    let hash = |k: usize, s: i32| blip::math::hash(k as i32, s, 613);
    // Knocks on the tail and the rear wings, where they are seen, and along the flanks.
    let dents: Vec<(V3, f32)> = (0..(damage * 10.0) as usize).map(|k| {
        let side = if hash(k, 3) < 0.5 { -1.0 } else { 1.0 };
        let c = match k % 3 {
            0 => [side * (120.0 + 80.0 * hash(k, 6)), 130.0 + 60.0 * hash(k, 7), 0.0],
            1 => [side * (170.0 + 50.0 * hash(k, 6)), 262.0, 60.0 + 230.0 * hash(k, 4)],
            _ => [side * W, 130.0 + 80.0 * hash(k, 5), 120.0 + 900.0 * hash(k, 4)],
        };
        (c, 46.0 + 34.0 * hash(k, 1))
    }).collect();
    let hull = hull(&dents);
    let mut m = hull.mesh(paint(PAINT), true);
    let gap = fleet::shut(PAINT);
    // A line on the deck, or a flat bar.
    let seam = |m: &mut Mesh, a: (f32, f32), b: (f32, f32), wide: (f32, f32), skin: Skin| {
        for k in 0..6 {
            let on = |k: i32, w: f32| hull.deck(a.0 + (b.0 - a.0) * k as f32 / 6.0 + wide.0 * w, a.1 + (b.1 - a.1) * k as f32 / 6.0 + wide.1 * w);
            m.flat(&[on(k, 0.0), on(k + 1, 0.0), on(k + 1, 1.0), on(k, 1.0)], [0.0, 1.0, -0.05], skin, 12.0);
        }
    };
    // The boot lid, its hinges and its handle; the bonnet.
    for s in [-1.0f32, 1.0] {
        seam(&mut m, (s * 104.0, 40.0), (s * 98.0, 316.0), (7.0, 0.0), gap);
        seam(&mut m, (s * 98.0, 800.0), (s * 88.0, 1090.0), (7.0, 0.0), gap);
        let [x, y, z] = hull.deck(s * 70.0, 300.0);
        m.block([x - 8.0, y - 2.0, z], [x + 8.0, y + 5.0, z + 34.0], CHROME);
    }
    for z in [316.0, 800.0] { seam(&mut m, (-98.0, z), (98.0, z), (0.0, 11.0), gap); }
    let h = hull.deck(0.0, 60.0);
    m.tube(&[add(h, [-24.0, 0.0, -4.0]), add(h, [-18.0, 9.0, -4.0]), add(h, [18.0, 9.0, -4.0]), add(h, [24.0, 0.0, -4.0])], (4.0, 4.0), 6, CHROME);
    // The flanks: a chrome spear between the arches, the doors and their handles.
    hull.strip(&mut m, (362.0, 792.0), (166.0, 174.0), CHROME);
    for z in [420.0, 712.0] { hull.strip(&mut m, (z, z + 6.0), (70.0, 232.0), gap); }
    hull.strip(&mut m, (440.0, 474.0), (206.0, 213.0), CHROME);
    // The tail: its lamps (the right one dead once the car is a third wrecked), small ones to turn by, the plate, the exhaust.
    for s in [-1.0f32, 1.0] {
        m.lamp([s * LAMP[0], LAMP[1], LAMP[2]], [s * 0.2, 0.0, -1.0], 20.0, 12, if s > 0.0 && damage > 0.35 { matt([70, 26, 30]) } else { RED });
        m.lamp([s * 178.0, 120.0, -8.0], [s * 0.2, 0.0, -1.0], 9.0, 8, fleet::amber(if s < 0.0 { Finish::Left } else { Finish::Right }));
        m.lamp([s * 146.0, 152.0, LEN + 12.0], [s * 0.1, 0.0, 1.0], 29.0, 14, CLEAR);
    }
    fleet::plate(&mut m, 142.0, -28.0, -1.0);
    m.turned(TAILPIPE, [0.0, 0.0, -1.0], 12, &[(-90.0, 13.0), (0.0, 14.0), (0.0, 10.0), (-14.0, 0.0)], 0.0, |i| if i == 2 { DARK } else { CHROME });
    // The nose, seen when a crash spins the car round.
    fleet::grille(&mut m, 134.0, LEN + 32.0, 96.0, 36.0, 7);
    fleet::bumper(&mut m, 236.0, 88.0, LEN + 26.0, 1.0, true, CHROME);
    cockpit(&mut m, &hull);
    m
}

/// The cockpit: its dash and dials, the two seats, the padded edge round it, the windscreen in its frame, the mirrors.
fn cockpit(m: &mut Mesh, hull: &Hull) {
    let (c0, c1) = COCKPIT;
    let inner = matt([84, 30, 30]);
    for s in [-1.0f32, 1.0] { m.flat(&[[s * 206.0, 128.0, c0], [s * 206.0, 128.0, c1], [s * 206.0, 252.0, c1], [s * 206.0, 252.0, c0]], [-s, 0.0, 0.0], inner, 0.0); }
    m.flat(&[[-206.0, 128.0, c0], [206.0, 128.0, c0], [206.0, 246.0, c0], [-206.0, 246.0, c0]], [0.0, 0.0, 1.0], inner, 0.0);
    m.block([-26.0, 128.0, c0], [26.0, 186.0, c1], matt([52, 46, 50]));
    m.block([-206.0, 176.0, c1 - 14.0], [206.0, 250.0, c1 + 20.0], paint(PAINT));
    for (x, r) in [(DRIVER_X - 24.0, 17.0), (DRIVER_X + 24.0, 17.0), (-20.0, 12.0), (16.0, 12.0)] {
        m.turned([x, 220.0, c1 - 14.0], [0.0, 0.0, -1.0], 14, &[(0.0, r * 1.2), (4.0, r * 1.15), (3.0, r), (2.0, 0.0)], 2.0, |i| if i < 2 { CHROME } else { matt([30, 30, 36]) });
        m.flat(&[[x - 1.0, 219.0, c1 - 18.0], [x + 1.0, 221.0, c1 - 18.0], [x + r * 0.6, 220.0 + r * 0.5, c1 - 18.0], [x + r * 0.6 - 2.0, 219.0 + r * 0.5, c1 - 18.0]], [0.0, 0.0, -1.0], CREAM, 8.0);
    }
    for x in [DRIVER_X, PASSENGER_X] {
        // Pleated, piped along the top.
        let back = [([x, 130.0, 470.0], 80.0, 24.0), ([x, 190.0, 452.0], 84.0, 27.0), ([x, 236.0, 438.0], 83.0, 26.0), ([x, 258.0, 431.0], 78.0, 21.0), ([x, 265.0, 429.0], 74.0, 17.0), ([x, 270.0, 428.0], 64.0, 9.0), ([x, 271.0, 428.0], 0.0, 0.0)];
        m.loft(&back, 20, 0.0, |i, j| Some(if i == 3 { CREAM } else if i < 3 && j % 2 == 0 { matt([110, 30, 30]) } else { LEATHER }));
        m.block([x - 78.0, 128.0, 470.0], [x + 78.0, 172.0, 610.0], LEATHER);
    }
    let edge = |z: f32| add(hull.deck(W - 36.0, z), [0.0, 1.0, 0.0]);
    let side: Vec<V3> = [736.0, 660.0, 580.0, 500.0, 430.0, 398.0].map(edge).to_vec();
    let rear = [(200.0, 378.0), (176.0, 368.0), (100.0, 364.0), (0.0, 363.0)].map(|(x, z)| add(hull.deck(x, z), [0.0, 2.0, 0.0]));
    let half: Vec<V3> = side.into_iter().chain(rear).collect();
    let round: Vec<V3> = half.iter().map(|p| [-p[0], p[1], p[2]]).chain(half.iter().rev().skip(1).copied()).collect();
    m.tube(&round, (9.0, 7.0), 8, LEATHER);
    // The windscreen, bowed forward, seen through from either side.
    let pane: Vec<Vec<V3>> = (0..=8).map(|i| { let u = i as f32 / 4.0 - 1.0; let bow = 22.0 * (1.0 - u * u); vec![[u * 212.0, 256.0, 742.0 + bow], [u * 190.0, 408.0, 674.0 + bow]] }).collect();
    for s in [-1.0f32, 1.0] { m.skin(&pane, false, |_, p| [p[0], p[1], p[2] + s * 80.0], 0.0, |_, _| Some(SCREEN)); }
    let frame: Vec<V3> = [pane[0][0]].into_iter().chain(pane.iter().map(|p| p[1])).chain([pane[8][0]]).collect();
    m.tube(&frame, (5.0, 5.0), 8, CHROME);
    m.tube(&pane.iter().map(|p| p[0]).collect::<Vec<_>>(), (6.0, 5.0), 6, CHROME);
    m.block([-36.0, 373.0, 669.0], [36.0, 395.0, 680.0], DARK);
    m.flat(&[[-30.0, 377.0, 668.0], [30.0, 377.0, 668.0], [30.0, 391.0, 668.0], [-30.0, 391.0, 668.0]], [0.0, 0.0, -1.0], Skin { col: [150, 170, 190], finish: Finish::Chrome }, 6.0);
    fleet::mirrors(m, 236.0, 284.0, 742.0);
}

/// The car's parts, the body as wrecked as it was `at` (tenths); only the arms and the hair are made anew every frame.
struct Parts { at: usize, body: Mesh, arms: Mesh, hair: Mesh, bumper: Mesh, wheel: Mesh, steering: Mesh, driver: [Mesh; 2], passenger: [Mesh; 2] }

impl Parts {
    fn new(at: usize) -> Self {
        let mut bumper = Mesh::default();
        fleet::bumper(&mut bumper, 238.0, 106.0, -20.0, -1.0, true, CHROME);
        // The steering wheel round its own hub, square to z: a thin rim on three spokes.
        let mut steering = Mesh::default();
        let rim: Vec<Vec<V3>> = (0..=24).map(|k| { let (s, c) = (k as f32 / 24.0 * std::f32::consts::TAU).sin_cos(); (0..6).map(|j| { let (t, u) = (j as f32 / 6.0 * std::f32::consts::TAU).sin_cos(); [c * (WHEEL_RIM + 6.0 * u), s * (WHEEL_RIM + 6.0 * u), 6.0 * t] }).collect() }).collect();
        steering.skin(&rim, true, |i, _| { let (s, c) = (i as f32 / 24.0 * std::f32::consts::TAU).sin_cos(); [c * WHEEL_RIM, s * WHEEL_RIM, 0.0] }, 0.0, |_, _| Some(matt([46, 34, 34])));
        for a in [0.0f32, std::f32::consts::PI, -std::f32::consts::FRAC_PI_2] { steering.tube(&[[0.0; 3], [a.cos() * WHEEL_RIM, a.sin() * WHEEL_RIM, 0.0]], (5.0, 3.0), 4, CHROME); }
        steering.turned([0.0; 3], [0.0, 0.0, -1.0], 10, &[(0.0, 15.0), (6.0, 12.0), (8.0, 0.0)], 0.0, |_| CHROME);
        Self {
            at, body: body(at as f32 / 10.0), arms: Mesh::default(), hair: Mesh::default(), bumper, steering, wheel: fleet::wheel(WHEEL_R, 68.0, paint([232, 226, 206]), true, true),
            driver: [trunk(matt([238, 236, 228]), false), head(matt([66, 44, 36]), false)], passenger: [trunk(matt([238, 122, 102]), true), head(HAIR, true)],
        }
    }
}

thread_local! { static PARTS: std::cell::RefCell<Option<Parts>> = const { std::cell::RefCell::new(None) }; }

/// Draw the roadster at screen x `cx` (the car's line) with the two in it.
pub fn draw(g: &Game, cx: f32, day: &Day, hair: &Hair) {
    let c = &g.car;
    let stand = Stand::of(g);
    let lens = lens(cx);
    // Turning into the bends, and thrown out of them.
    let sway = |x: f32| Pose::REST.turned(2, -c.felt * 10.0 / (HEAD.0 - HIPS), [x, HIPS, SHOULDER.1]);
    let (him, her) = (sway(DRIVER_X), sway(PASSENGER_X));
    let turn = -(c.wheel * RATIO).clamp(-2.4, 2.4);
    let grip = Pose::REST.turned(2, turn, [0.0; 3]).turned(0, -WHEEL_TILT, [0.0; 3]).moved(WHEEL_HUB);
    let mut moving = Mesh::default();
    arms(&mut moving, g, hair, [&him, &her].map(|p| p.within(&stand.lean)), &stand.body, &grip);
    let mut locks = Mesh::default();
    hair.ribbons(&mut locks, stand.lean.home(lens.eye()));
    // The rear bumper hangs from its right mount once the car is badly knocked about.
    let sag = Pose::REST.turned(2, ((c.damage - 0.55) / 0.2).clamp(0.0, 1.0) * 0.06, [W, 106.0, 0.0]).within(&stand.body);
    let wheel = |k: usize| { let at = [if k.is_multiple_of(2) { -WHEEL_X } else { WHEEL_X }, WHEEL_R, AXLES[k / 2]]; fleet::rolled(at, stand.spin).turned(1, if k > 1 { stand.steer } else { 0.0 }, at).within(&stand.car) };
    let seated = |p: &Pose, x: f32| Pose::REST.moved([x, 0.0, 0.0]).within(p).within(&stand.lean);
    // He looks where he steers.
    let look = Pose::REST.turned(1, c.wheel * 0.9, [0.0; 3]).moved([DRIVER_X, HEAD.0, HEAD.1]).within(&him).within(&stand.lean);
    let hers = Pose::REST.moved([PASSENGER_X, HEAD.0, HEAD.1]).within(&her).within(&stand.lean);
    let dusk = (warmth(g) * 5.0).min(0.6);
    let lamps = Lamps { tail: if c.braking && c.speed > 1.0 { 1.4 } else { dusk }, head: dusk * 2.0, ..Default::default() };
    PARTS.with_borrow_mut(|parts| {
        let at = (c.damage * 10.0) as usize;
        let p = parts.get_or_insert_with(|| Parts::new(at));
        if p.at != at { p.at = at; p.body.remake(body(at as f32 / 10.0)); }
        p.arms.remake(moving);
        p.hair.remake(locks);
        let [a, b, d, e] = [0, 1, 2, 3].map(wheel);
        coachwork::draw(&[
            (&p.wheel, a), (&p.wheel, b), (&p.wheel, d), (&p.wheel, e), (&p.body, stand.body), (&p.bumper, sag), (&p.steering, grip.within(&stand.body)),
            (&p.driver[0], seated(&him, DRIVER_X)), (&p.driver[1], look), (&p.passenger[0], seated(&her, PASSENGER_X)), (&p.passenger[1], hers), (&p.arms, stand.body), (&p.hair, stand.lean),
        ], &lens, c.x * ROAD_W, day, lamps, (g.dirt, g.dirt_col), 1.1);
    });
}

/// How it stands on the road, for its shadow.
pub fn footing(g: &Game) -> Pose { Stand::of(g).car }

/// Where the tailpipe's end is on screen, and pixels per unit there, for the nitrous flame.
pub fn exhaust(g: &Game, cx: f32) -> (f32, f32, f32) { spot(Stand::of(g).body.point(TAILPIPE), cx) }

/// The tail lamps on screen, and pixels per unit there.
pub fn tail_lamps(g: &Game, cx: f32) -> [(f32, f32, f32); 2] {
    let body = Stand::of(g).body;
    [-1.0f32, 1.0].map(|s| spot(body.point([s * LAMP[0], LAMP[1], LAMP[2] - 10.0]), cx))
}

/// Where the bonnet's front is on screen, for the steam of a damaged car.
pub fn bonnet(g: &Game, cx: f32) -> (f32, f32) { let (x, y, _) = spot(Stand::of(g).body.point([0.0, 238.0, 1000.0]), cx); (x, y) }

/// A place `off` a rear wheel (`side` -1 the left): across, up and back from where it meets the road; and pixels per unit there.
pub fn behind(g: &Game, cx: f32, side: f32, off: V3) -> (f32, f32, f32) {
    let p = Stand::of(g).car.point([side * WHEEL_X, 0.0, AXLES[0]]);
    spot([p[0] + off[0], p[1] + off[1], p[2] - off[2]], cx)
}

/// Where the rear wheels meet the road on screen, for the smoke and dust.
pub fn rear_wheels(g: &Game, cx: f32) -> [(f32, f32); 2] {
    let car = Stand::of(g).car;
    [-1.0f32, 1.0].map(|s| { let (x, y, _) = spot(car.point([s * WHEEL_X, 0.0, AXLES[0]]), cx); (x, y) })
}

// ---- the two in the car -----------------------------------------------------------------------------------------

/// The driver's seat and the passenger's, across.
const DRIVER_X: f32 = -122.0;
const PASSENGER_X: f32 = 122.0;
/// Where they sit: shoulders and head centre (y) and depth (z), the head's radius.
const SHOULDER: (f32, f32) = (282.0, 492.0);
const HEAD: (f32, f32) = (350.0, 500.0);
const HEAD_R: f32 = 31.0;
/// The seat's hips: the two lean back from here when pressed into their seats.
const HIPS: f32 = 200.0;
/// How far back the two lean at the nitrous's full push, an angle: the head goes back about 90 and sinks 25 (at two thirds of it it
/// barely showed from behind).
const PRESS_RECLINE: f32 = 0.62;
/// The steering wheel: its hub and radius, its tilt back toward the driver, its turn per unit of stick.
const WHEEL_HUB: V3 = [DRIVER_X, 246.0, 650.0];
const WHEEL_RIM: f32 = 62.0;
const WHEEL_TILT: f32 = 0.45;
/// The steering's ratio: the wheel turns this many times the front wheels.
const RATIO: f32 = 5.0;
/// The gear lever's foot on the console, and its gate: across for each pair of gears, forward or back.
const LEVER: V3 = [-6.0, 196.0, 610.0];
const SKIN: Skin = matt([222, 164, 126]);
const HAIR: Skin = matt([128, 62, 30]);

/// A trunk from the seat to the neck, its middle at x 0: the shirt with its collar, or (`bare`) a top cut below the shoulders.
fn trunk(shirt: Skin, bare: bool) -> Mesh {
    let mut m = Mesh::default();
    let slim = if bare { 0.88 } else { 1.0 };
    let z = SHOULDER.1;
    let path = [(150.0, 6.0, 50.0, 36.0), (196.0, 4.0, 45.0, 31.0), (232.0, 0.0, 53.0, 35.0), (260.0, -2.0, 59.0, 35.0), (276.0, -1.0, 59.0, 30.0), (287.0, 0.0, 50.0, 25.0), (295.0, 2.0, 34.0, 20.0), (302.0, 3.0, 19.0, 17.0)];
    m.loft(&path.map(|(y, dz, rx, rz)| ([0.0, y, z + dz], rx * slim, rz * slim)), 20, 0.0, |i, _| Some(if bare && i > 5 { SKIN } else { shirt }));
    m.loft(&[([0.0, 296.0, z + 3.0], 15.5 * slim, 16.0), ([0.0, 322.0, z + 7.0], 14.0 * slim, 15.0)], 12, 0.0, |_, _| Some(SKIN));
    if !bare { m.loft(&[([0.0, 295.0, z + 2.0], 24.0, 21.0), ([0.0, 307.0, z + 1.0], 20.0, 19.0), ([0.0, 306.0, z + 1.0], 17.0, 17.0)], 14, 1.0, |_, _| Some(shirt)); }
    m
}

/// A head round its own middle, looking ahead: the skull and jaw, the hair over it, ears, nose, mouth and dark glasses. `long`: hair that goes
/// on in `Hair`, under a yellow headscarf.
fn head(hair: Skin, long: bool) -> Mesh {
    const ROWS: usize = 10;
    const SIDES: usize = 16;
    let mut m = Mesh::default();
    let skull = |grow: f32| (0..=ROWS).map(|k| {
        let (s, c) = (k as f32 / ROWS as f32 * std::f32::consts::PI).sin_cos();
        let s = s.max(0.0).powf(0.85);
        let jaw = 1.0 - 0.26 * c.max(0.0);
        ([0.0, -c * 35.0 * grow, 4.0 * c.max(0.0)], s * 25.5 * grow * jaw, s * 30.0 * grow * jaw)
    }).collect::<Vec<_>>();
    m.loft(&skull(1.0), SIDES, 0.0, |_, _| Some(SKIN));
    m.loft(&skull(1.09), SIDES, 0.0, |i, j| {
        let up = -((i as f32 + 0.5) / ROWS as f32 * std::f32::consts::PI).cos();
        let ahead = ((j as f32 + 0.5) / SIDES as f32 * std::f32::consts::TAU).sin();
        (up > 0.62 || up > if long { -0.7 } else { -0.45 } && ahead < 0.25 - 0.3 * (0.3 - up).max(0.0)).then_some(hair)
    });
    for s in [-1.0f32, 1.0] {
        m.egg([s * 27.0, 0.0, 2.0], [4.0, 9.0, 6.0], (4, 8), SKIN);
        m.turned([s * 11.0, 5.0, 24.0], [s * 0.15, 0.0, 1.0], 12, &[(0.0, 10.5), (3.0, 10.0), (4.0, 0.0)], 0.0, |_| paint([22, 22, 28]));
        m.tube(&[[s * 20.0, 8.0, 24.0], [s * 28.0, 7.0, 4.0]], (1.5, 2.0), 4, paint([22, 22, 28]));
    }
    m.egg([0.0, -4.0, 28.0], [4.0, 8.0, 6.0], (4, 8), SKIN);
    m.flat(&[[-8.0, -18.0, 28.0], [8.0, -18.0, 28.0], [6.0, -22.0, 27.0], [-6.0, -22.0, 27.0]], [0.0, 0.0, 1.0], matt(if long { [190, 52, 56] } else { [168, 92, 80] }), 8.0);
    if !long {
        // Short, falling from the crown, a little ruffled.
        for k in 0..64 {
            let r = |s: i32| blip::math::hash(k, s, 331);
            let (a, from) = ((r(1) * 2.0 - 1.0) * 2.1, 0.15 + 1.25 * r(2));
            let at = |t: f32, out: f32| { let (s, c) = (from + t).sin_cos(); let (sa, ca) = (a + (r(4) - 0.5) * 0.5 * t).sin_cos(); mul([s * sa * 28.0, c * 38.0, -s * ca * 33.0], out) };
            let lock = [at(0.0, 0.99), at(0.22, 1.05), at(0.44, 1.07), at(0.62, 1.06 + 0.08 * r(3))];
            let eye = [0.0, 900.0, -3500.0];
            m.ribbon(&lock, 6.0 + 3.0 * r(5), eye, 2.0, |j| strand(&lock, j, eye, hair.col.map(|c| (f32::from(c) * (0.8 + 0.5 * r(6))) as u8)));
        }
    }
    if long {
        // The scarf's band over the crown, from ear to ear.
        let band: Vec<Vec<V3>> = (0..=14).map(|i| { let a = (i as f32 / 14.0 * 2.0 - 1.0) * 1.75; [0.14f32, 0.0, -0.32].map(|b| [a.sin() * 29.5, a.cos() * 40.0 * (1.0 - 0.10 * b.abs()), 2.0 + b * 40.0]).to_vec() }).collect();
        m.skin(&band, false, |_, _| [0.0; 3], 3.0, |_, _| Some(SCARF));
    }
    m
}
const SCARF: Skin = matt([252, 208, 64]);

/// The lever's knob for gear `g` in the H gate (1 forward left, 2 back left, … 5 forward right), or in neutral.
fn knob(g: Option<usize>) -> V3 {
    let (col, fwd) = match g { Some(g) => ((g / 2) as f32 - 1.0, if g % 2 == 0 { 1.0 } else { -1.0 }), None => (0.0, 0.0) };
    add(LEVER, [col * 16.0, 66.0, fwd * 22.0])
}

/// The knob along a shift: out of the old gear to neutral, across the gate, into the new one.
fn knob_at(from: usize, to: usize, u: f32) -> V3 {
    let (a, b) = (knob(Some(from)), knob(Some(to)));
    let n = |p: V3| [p[0], p[1], LEVER[2]];
    let lerp = |p: V3, q: V3, t: f32| add(p, mul(sub(q, p), t.clamp(0.0, 1.0)));
    if u < 1.0 / 3.0 { lerp(a, n(a), u * 3.0) } else if u < 2.0 / 3.0 { lerp(n(a), n(b), u * 3.0 - 1.0) } else { lerp(n(b), b, u * 3.0 - 2.0) }
}

/// The driver's right hand: 0 on the wheel, 1 on the lever, from the shift's start.
fn reach(since: f32) -> f32 {
    if since < 0.07 { since / 0.07 } else if since < 0.3 { 1.0 } else if since < 0.42 { 1.0 - (since - 0.3) / 0.12 } else { 0.0 }
}


/// An arm, shoulder to elbow to hand, its sleeve rolled up over the elbow or none.
fn arm(m: &mut Mesh, [s, e, h]: [V3; 3], sleeve: Option<Skin>) {
    let path = [(s, 18.0), (lerp(s, e, 0.45), 15.5), (lerp(s, e, 0.85), 13.5), (lerp(lerp(s, e, 0.96), h, 0.06), 12.5), (lerp(e, h, 0.3), 11.5), (lerp(e, h, 0.7), 8.5), (h, 7.0)];
    let k = if sleeve.is_some() { 1.0 } else { 0.82 };
    m.egg(s, [19.0 * k, 18.0 * k, 19.0 * k], (4, 8), sleeve.unwrap_or(SKIN));
    m.loft(&path.map(|(p, r)| (p, r * k, r * k)), 8, 0.0, |i, _| Some(sleeve.filter(|_| i < 2).unwrap_or(SKIN)));
    m.egg(h, [9.5, 8.0, 11.0], (4, 6), SKIN);
}

/// The gear lever and the four arms, in the body's frame: his at ten to two, the right hand going to the lever for a shift; hers
/// at rest, the outer one over the door. `seats` is how each of the two sits, in the picture's frame as `body`; `grip` the steering wheel in the car.
fn arms(m: &mut Mesh, g: &Game, hair: &Hair, seats: [Pose; 2], body: &Pose, grip: &Pose) {
    let c = &g.car;
    let since = c.since_shift;
    let u = ((since - 0.05) / 0.15).clamp(0.0, 1.0);
    let k = if since < 0.2 + 0.05 { knob_at(c.from_gear, c.gear, u) } else { knob(Some(c.gear.min(GEARS.len() - 1))) };
    m.tube(&[LEVER, k], (3.5, 3.5), 6, CHROME);
    m.egg(k, [10.0; 3], (6, 10), paint([30, 28, 36]));
    let [him, her] = seats;
    let (him, her) = (|q: V3| body.home(him.point(q)), |q: V3| body.home(her.point(q)));
    let rim = |a: f32| grip.point([a.cos() * WHEEL_RIM, a.sin() * WHEEL_RIM, -4.0]);
    let right = lerp(rim(std::f32::consts::PI * 0.2), add(k, [0.0, 8.0, -4.0]), reach(since));
    for (s, hand) in [(-1.0f32, rim(std::f32::consts::PI * 0.8)), (1.0, right)] {
        let shoulder = him([DRIVER_X + s * 52.0, SHOULDER.0 - 8.0, SHOULDER.1]);
        arm(m, [shoulder, add(lerp(shoulder, hand, 0.5), [s * 34.0, -30.0, 0.0]), hand], Some(matt([238, 236, 228])));
    }
    // Hers: the inner hand in her lap, the outer resting on the door or, now and then on a fast straight, held out in the wind,
    // riding it up and down; both flung up in a fright.
    let t = blip::now();
    let fr = fright(g);
    let lap = [[PASSENGER_X - 60.0, SHOULDER.0 - 76.0, SHOULDER.1 + 20.0], [PASSENGER_X - 14.0, SHOULDER.0 - 92.0, SHOULDER.1 + 84.0]];
    let up = |s: f32, wave: f32| [[PASSENGER_X + s * 84.0, HEAD.0 + 4.0, HEAD.1], [PASSENGER_X + s * 68.0 + wave, HEAD.0 + 88.0, HEAD.1 + 10.0]];
    let thrown = up(-1.0, (t * 19.0 + 1.3).sin() * 18.0);
    arm(m, [her([PASSENGER_X - 44.0, SHOULDER.0 - 6.0, SHOULDER.1]), her(lerp(lap[0], thrown[0], fr)), her(lerp(lap[1], thrown[1], fr))], None);
    let cycle = (t / 18.0).fract() * 18.0;
    let out = (((cycle - 9.0) / 0.8).min((17.0 - cycle) / 0.8)).clamp(0.0, 1.0) * ((hair.wind - 0.45) / 0.25).clamp(0.0, 1.0) * (1.0 - (c.lean.abs() / 0.4).min(1.0));
    let sill = 262.0;
    let wave = (t * 1.7).sin() * 22.0 + (t * 4.3).sin() * 6.0;
    let elbow = lerp([W - 20.0, sill + 12.0, 474.0], [W + 24.0, sill + 26.0, 462.0], out);
    let hand = lerp([W - 28.0, sill + 10.0, 590.0], [W + 95.0, sill + 55.0 + wave, 450.0], out);
    let thrown = up(1.0, (t * 22.0).sin() * 18.0);
    arm(m, [her([PASSENGER_X + 44.0, SHOULDER.0 - 6.0, SHOULDER.1]), lerp(elbow, her(thrown[0]), fr), lerp(hand, her(thrown[1]), fr)], None);
}

/// How far the passenger has her arms up in a fright, 0 to 1: up fast, held, down again.
fn fright(g: &Game) -> f32 {
    let p = g.panic;
    if p <= 0.0 { return 0.0; }
    let gone = crate::PANIC_SECS - p;
    (gone / 0.12).min(p / 0.3).min(1.0)
}


// ---- the passenger's hair ------------------------------------------------------------------------------------------

/// The light on a strand of hair at its joint `j`, by its direction and not a surface's, which gives hair its sheen (Kajiya and Kay, 1989).
fn strand(p: &[V3], j: usize, eye: V3, col: [u8; 3]) -> Skin {
    let light = norm(SUN);
    let k = j.min(p.len() - 2);
    let along = norm(sub(p[k + 1], p[k]));
    let sin = |v: V3| (1.0 - dot(along, v).powi(2)).max(0.0).sqrt();
    let shine = sin(norm(add(light, norm(sub(eye, p[k]))))).powi(40);
    // (Darker near the roots, where the hair over it shades it.)
    let lit = (0.42 + 0.50 * sin(light)) * (0.72 + 0.28 * (j as f32 / 3.0).min(1.0));
    Skin { col: std::array::from_fn(|i| (f32::from(col[i]) * lit + [62.0, 46.0, 30.0][i] * shine).min(255.0) as u8), finish: Finish::Ink }
}

/// Long hair, strand by strand: each lock a chain of particles from its root on the scalp, moved by gravity, the air
/// (sheltered by the windscreen, curling over it and gusting) and the car's own turning, braking and speeding up, and
/// kept its length by follow-the-leader constraints with their damping (Müller, Kim and Chentanez, "Fast Simulation of
/// Inextensible Hair and Fur", 2012); it rests on the head and the shoulders. The two tails of her
/// headscarf are simulated the same way, wider and catching more of the wind.
pub struct Hair {
    strands: Vec<Strand>,
    /// The wind at her seat, 0 still to 1 at top speed (for the driver's hair too).
    pub wind: f32,
    t: f32,
    acc: f32,
    head: V3,
    ready: bool,
}

struct Strand { root: V3, p: Vec<V3>, v: Vec<V3>, seg: f32, drag: f32, col: [u8; 3], width: f32, scarf: bool, lock: usize }

const STRANDS: usize = 44;
const LINKS: usize = 9;
/// The locks the strands gather in.
const LOCKS: usize = 11;
/// Gravity, and a metre, in units.
const GRAVITY: f32 = 9.8 * 278.0;
const METRE: f32 = 278.0;
const HAIR_STEP: f32 = 1.0 / 240.0;

impl Default for Hair { fn default() -> Self { Self::new() } }

impl Hair {
    pub fn new() -> Self {
        let head = [PASSENGER_X, HEAD.0, HEAD.1];
        let mut strands = Vec::new();
        for i in 0..STRANDS {
            // Roots over the back of the scalp, under the scarf's band, around from one ear to the other.
            let r = |s: u32| blip::math::hash(i as i32, s as i32, 917);
            let az = (r(1) * 2.0 - 1.0) * 1.9;
            let el = -0.45 + r(2) * 1.05;
            let dir = [az.sin() * el.cos(), el.sin(), -az.cos() * el.cos()];
            let root = mul(dir, HEAD_R * 0.96);
            let base: [u8; 3] = [176, 92, 44];
            let tone = 0.86 + r(3) * 0.26;
            let col = base.map(|c| (c as f32 * tone).min(255.0) as u8);
            let len = (0.4 + r(4) * 0.16) * METRE;
            strands.push(Strand { root, p: vec![[0.0; 3]; LINKS], v: vec![[0.0; 3]; LINKS], seg: len / (LINKS - 1) as f32, drag: 5.5 + r(5) * 2.0, col, width: 1.0 + r(6) * 0.5, scarf: false, lock: 0 });
        }
        // Each belongs to the lock whose guide (one of the first LOCKS) is rooted nearest.
        let guides: Vec<V3> = strands[..LOCKS].iter().map(|s: &Strand| s.root).collect();
        for s in &mut strands {
            let off = |k: usize| { let d = sub(s.root, guides[k]); dot(d, d) };
            s.lock = (0..LOCKS).min_by(|&a, &b| off(a).total_cmp(&off(b))).unwrap_or(0);
        }
        for k in 0..2 {
            let root = [HEAD_R * 0.75, HEAD_R * 0.45, -HEAD_R * 0.55 + k as f32 * 6.0];
            strands.push(Strand { root, p: vec![[0.0; 3]; 7], v: vec![[0.0; 3]; 7], seg: 15.0 - k as f32 * 2.0, drag: 11.0, col: if k == 0 { [252, 214, 70] } else { [240, 188, 50] }, width: 3.2, scarf: true, lock: 0 });
        }
        let mut h = Self { strands, wind: 0.0, t: 0.0, acc: 0.0, head, ready: false };
        h.rest();
        h
    }

    /// Every strand lying over the head from its root, then hanging down.
    fn rest(&mut self) {
        let head = self.head;
        for s in &mut self.strands {
            s.p[0] = add(head, s.root);
            for j in 1..s.p.len() {
                let from = s.p[j - 1];
                let mut q = add(from, [0.0, -s.seg, -0.5]);
                for _ in 0..4 {
                    let out = sub(q, head);
                    if dot(out, out).sqrt() < HEAD_R + 2.0 { q = add(head, mul(norm(out), HEAD_R + 2.0)); }
                    q = add(from, mul(norm(sub(q, from)), s.seg));
                }
                s.p[j] = q;
            }
            s.v.fill([0.0; 3]);
        }
        self.ready = true;
    }

    /// Run the hair on by `dt` seconds of the drive.
    pub fn update(&mut self, g: &Game, dt: f32) {
        let c = &g.car;
        let driving = !matches!(g.state, crate::State::Radio | crate::State::Results);
        let speed = if driving { c.pct() * crate::car::TOP_KMH / 3.6 } else { 0.0 };
        self.wind = (speed / (crate::car::TOP_KMH / 3.6)).clamp(0.0, 1.0);
        // The head sways with the turns as drawn.
        self.head = [PASSENGER_X + c.felt * 10.0, HEAD.0, HEAD.1];
        // What the car does to everything in it: thrown out of a turn, forward under the brake, back on the gas.
        let inertia = [c.felt * GRAVITY * 0.8, 0.0, c.pitch.at * GRAVITY * 0.7];
        self.acc += dt.min(0.1);
        while self.acc >= HAIR_STEP {
            self.acc -= HAIR_STEP;
            self.t += HAIR_STEP;
            self.step(speed * METRE, inertia);
        }
    }

    #[allow(clippy::needless_range_loop)]
    fn step(&mut self, air: f32, inertia: V3) {
        let dt = HAIR_STEP;
        let t = self.t;
        let head = self.head;
        let over = head[1] + HEAD_R + 4.0 + 40.0 * self.wind;
        for (si, s) in self.strands.iter_mut().enumerate() {
            let n = s.p.len();
            s.p[0] = add(head, s.root);
            let mut pred = s.p.clone();
            for j in 1..n {
                let p = s.p[j];
                // The air over an open car: the windscreen shelters the cockpit, the stream comes over its top and
                // curls back down and forward round the heads; gusts and eddies grow with the speed.
                let shelter = 0.17;
                let eddy = |a: f32, b: f32| (t * a + p[1] * 0.031 + p[2] * 0.027 + s.lock as f32 * 0.7 + si as f32 * 0.02 + b).sin();
                let gust = 0.55 + 0.25 * (t * 1.3).sin() + 0.2 * (t * 3.1 + 1.0).sin();
                // Behind the screen the stream rolls over and lifts: up and out as much as back.
                let wind = mul([
                    0.5 * eddy(7.0 + 9.0 * shelter, 0.0) + 0.2,
                    0.12 + 0.34 * eddy(11.0, 2.0),
                    -0.8 + 0.5 * eddy(5.0, 4.0),
                ], air * shelter * gust);
                let drag = if s.scarf { s.drag * 1.3 } else { s.drag };
                let a = add(add([0.0, -GRAVITY, 0.0], inertia), mul(sub(wind, s.v[j]), drag));
                s.v[j] = add(s.v[j], mul(a, dt));
                pred[j] = add(p, mul(s.v[j], dt));
            }
            // Follow the leader: each particle put back its link's length from the one before; then out of the head
            // and above the shoulders.
            let mut fix = vec![[0.0f32; 3]; n];
            pred[0] = s.p[0];
            for j in 1..n {
                let d = norm(sub(pred[j], pred[j - 1]));
                let mut q = add(pred[j - 1], mul(d, s.seg));
                let from_head = sub(q, head);
                let r = dot(from_head, from_head).sqrt();
                if r < HEAD_R + 2.0 { q = add(head, mul(norm(from_head), HEAD_R + 2.0)); }
                // (What lies on a shoulder slides off it down her back.)
                if q[1] < SHOULDER.0 + 14.0 && q[2] > head[2] - 40.0 { q[1] = SHOULDER.0 + 14.0; q[2] -= 0.6; }
                // (Nothing holds a lock up but the wind.)
                q[1] = q[1].clamp(235.0, over);
                fix[j] = sub(q, pred[j]);
                pred[j] = q;
            }
            for j in 1..n {
                let next = if j + 1 < n { fix[j + 1] } else { [0.0; 3] };
                s.v[j] = add(mul(sub(pred[j], s.p[j]), 1.0 / dt), mul(next, -0.9 / dt));
                s.p[j] = pred[j];
            }
        }
    }

    /// The hair as ribbons facing the `eye` (a place of the frame it blows in): broad dark locks for its body, over them the strands,
    /// each lit by its direction (Kajiya-Kay); the two tails of the headscarf.
    fn ribbons(&self, m: &mut Mesh, eye: V3) {
        for (i, s) in self.strands.iter().enumerate() {
            if s.scarf { m.ribbon(&s.p, 15.0, eye, 6.0, |_| SCARF); continue; }
            if i < LOCKS {
                m.ribbon(&s.p, 24.0, eye, -14.0, |_| Skin { col: [34, 18, 20], finish: Finish::Ink });
                m.ribbon(&s.p, 19.0, eye, -6.0, |j| strand(&s.p, j, eye, [112, 54, 28]));
            }
            // Each strand twice, clinging to its lock's guide the more toward the tip, as wind-blown hair does.
            let guide = &self.strands[s.lock];
            for (cling, wide) in [(0.8, 4.6), (0.35, 3.0)] {
                let p: Vec<V3> = s.p.iter().zip(&guide.p).enumerate().map(|(j, (&p, &q))| lerp(p, q, cling * j as f32 / (LINKS - 1) as f32)).collect();
                m.ribbon(&p, wide * s.width, eye, 4.0 * cling, |j| strand(&p, j, eye, s.col));
            }
        }
    }

    /// Settled for a still picture: a few seconds of the present wind run at once.
    pub fn settle(&mut self, g: &Game) {
        if !self.ready { self.rest(); }
        for _ in 0..240 { self.update(g, 1.0 / 60.0); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_panel_of_the_roadster_faces_outward_however_dented() {
        for at in [0, 4, 9] {
            let p = Parts::new(at);
            for m in [&p.body, &p.bumper, &p.wheel, &p.steering, &p.driver[0], &p.driver[1], &p.passenger[0], &p.passenger[1]] {
                assert!(m.solid.iter().chain(&m.glass).flatten().all(|c| (blip::vec3::len(c.n) - 1.0).abs() < 0.01), "damage {at}");
            }
            // The backs of their heads are turned to the camera: hair.
            for head in [&p.driver[1], &p.passenger[1]] {
                assert!(head.solid.iter().flatten().filter(|c| c.p[2] < -28.0 && c.skin != SKIN).all(|c| c.n[2] < 0.3));
            }
            assert!(p.body.solid.len() < 4200, "{}", p.body.solid.len());
        }
    }
}
