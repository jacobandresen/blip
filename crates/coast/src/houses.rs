//! The houses beside the road, as solids: each stands level on its plot along the road, its front to it, and turns past
//! the driver as a real one does. A house is drawn a stretch at a time with the road's slices, from its far end to its
//! near one, so what stands before it and what passes it cover it rightly.
//!
//! Lengths are the road's world units (a metre is about 278, see roadster.rs).

use crate::props::Kind;
use crate::road::{Slice, DEPTH, HORIZON, ROAD_W, SEG, XS, YS};
use blip::color::from_rgb as rgb;
use blip::math::hash;
use blip::{blend, with_alpha, Blip, BlipColor, BLIP_INK, BLIP_WHITE};

/// How far the roof reaches over the walls, and how far below the eaves its edge hangs.
const OVER: f32 = 90.0;
const DROP: f32 = 50.0;
/// The garden's depth before the front, and its fence's height.
const GARDEN: f32 = 560.0;
const FENCE: f32 = 230.0;

/// A house's measures: how deep it goes back from the road, how long it is along it, the height of its eaves and its
/// ridge, and whether the ridge runs along the road (or the gable faces it).
#[derive(Clone, Copy)]
pub struct Plan { pub deep: f32, pub long: f32, eaves: f32, pub ridge: f32, along: bool }

/// A villa stands eaves to the road; a cottage, smaller, gable to it as often as not.
pub fn plan(kind: Kind, seg: usize) -> Option<Plan> {
    match kind {
        Kind::House => Some(Plan { deep: 2300.0, long: 2700.0, eaves: 1250.0, ridge: 2250.0, along: true }),
        Kind::Cottage => {
            let along = hash(seg as i32, 1, 733) < 0.45;
            Some(Plan { deep: if along { 1700.0 } else { 2200.0 }, long: if along { 2300.0 } else { 1700.0 }, eaves: 840.0, ridge: 1800.0, along })
        }
        _ => None,
    }
}

/// The most segments a house takes up along the road.
pub const LONGEST: usize = 14;

/// The segments a house takes up along the road.
pub fn segs(p: &Plan) -> usize { (p.long / SEG).ceil() as usize }

/// A house's paint: rendered white, falu red, ochre, sea blue, sage and pale yellow; tiles, slate.
const WALLS: [[u8; 3]; 6] = [[240, 234, 220], [172, 70, 56], [222, 180, 104], [126, 162, 192], [158, 178, 158], [236, 220, 170]];
const ROOFS: [[u8; 3]; 3] = [[180, 84, 62], [84, 88, 102], [150, 78, 64]];
const DOORS: [[u8; 3]; 4] = [[52, 92, 128], [70, 112, 84], [150, 56, 52], [96, 74, 58]];
const TRIM: [u8; 3] = [246, 244, 236];
const PLINTH: [u8; 3] = [150, 146, 140];

/// A house where it stands: a point `u` back from its front wall, `v` along the road from its near end and `h` up from
/// its floor lies on screen at `at(u, v, h)`.
/// `eye` is how far the camera is over the floor, `low` how far the ground lies under it at the near and the far end.
struct Site { x: f32, z: f32, across: (f32, f32), along: (f32, f32), front: f32, side: f32, eye: f32, low: [f32; 2] }

impl Site {
    /// The house at the near edge of `from`, its far end at that of `to`, its middle `x` road half-widths across.
    fn new(p: &Plan, from: &Slice, to: &Slice, x: f32) -> Self {
        let place = |s: &Slice| (DEPTH * XS / s.near.k, (s.near.x - XS) / s.near.k, (s.near.y - HORIZON) / (s.near.k * YS / XS));
        let ((z, cx, eye), (z1, cx1, eye1)) = (place(from), place(to));
        // Along the road from one end to the other, whatever the bend does between.
        let len = (z1 - z).hypot(cx1 - cx).max(1.0);
        let along = ((cx1 - cx) / len, (z1 - z) / len);
        let side = x.signum();
        // It stands level, its floor as high as the ground at its higher end.
        let floor = eye.min(eye1);
        Self { x: cx, z, across: (along.1, -along.0), along, front: x * ROAD_W - side * p.deep / 2.0, side, eye: floor, low: [eye - floor, eye1 - floor] }
    }

    fn at(&self, u: f32, v: f32, h: f32) -> (f32, f32) {
        let k = self.scale(u, v);
        let x = self.x + self.across.0 * (self.front + self.side * u) + self.along.0 * v;
        (XS + x * k, HORIZON + (self.eye - h) * k * YS / XS)
    }

    /// Pixels to a unit there.
    fn scale(&self, u: f32, v: f32) -> f32 {
        DEPTH * XS / (self.z + self.across.1 * (self.front + self.side * u) + self.along.1 * v).max(SEG * 0.4)
    }

    /// The ground's height `t` (0 near, 1 far) of the way along the house, at or under the floor.
    fn ground(&self, t: f32) -> f32 { -self.low[0] - (self.low[1] - self.low[0]) * t }
}

/// Draw what slice `n` of `slices` holds of the house built from segment `first`. `light` is how lit its windows are, 0
/// by day to 1 at dusk.
#[allow(clippy::too_many_arguments)]
pub fn draw(blip: &Blip, slices: &[Slice], n: usize, first: usize, kind: Kind, x: f32, haze: BlipColor, fog: f32, light: f32) {
    let Some(p) = plan(kind, first) else { return };
    let sl = &slices[n];
    let (Some(near), Some(far)) = (first.checked_sub(slices[0].i), first.checked_sub(slices[0].i).and_then(|k| slices.get(k + segs(&p)))) else { return };
    let from = &slices[near];
    let site = Site::new(&p, from, far, x);
    // Far off a house is small and drawn whole, with its near end's slice.
    let size = p.long * from.near.k;
    let whole = size < 26.0;
    if whole && sl.i != first || size < 1.5 { return; }
    let h = Hand { blip, site: &site, p: &p, haze, fog, light, seed: first as i32, size };
    let end = site.at(0.0, 0.0, 0.0).0;
    if end < -400.0 && site.at(0.0, p.long, 0.0).0 < -40.0 { return; }
    if whole { h.stretch(0.0, p.long); h.near_end(); return; }
    let v = (sl.i - first) as f32 * SEG;
    h.stretch(v, (v + SEG).min(p.long));
    if sl.i == first { h.near_end(); }
}

/// One house being drawn.
struct Hand<'a> { blip: &'a Blip, site: &'a Site, p: &'a Plan, haze: BlipColor, fog: f32, light: f32, seed: i32, size: f32 }

impl Hand<'_> {
    fn pick(&self, salt: i32) -> f32 { hash(self.seed, salt, 733) }
    fn ground(&self, v: f32) -> f32 { self.site.ground(v / self.p.long) }
    fn col(&self, c: [u8; 3], k: f32) -> BlipColor {
        let c = rgb(c);
        let lit = if k > 1.0 { blend(c, BLIP_WHITE, (k - 1.0) * 1.5) } else { blend(BLIP_INK, c, k) };
        blend(lit, self.haze, self.fog)
    }
    fn wall(&self) -> [u8; 3] { WALLS[(self.pick(2) * WALLS.len() as f32) as usize % WALLS.len()] }
    fn roof(&self) -> [u8; 3] { ROOFS[(self.pick(3) * ROOFS.len() as f32) as usize % ROOFS.len()] }
    /// How the light falls (the sun stands ahead and to the right): on the front, which faces the road; on the end toward the
    /// driver; on the roof's slope to the road and the one toward the driver.
    fn lit(&self) -> [f32; 4] { if self.site.side > 0.0 { [0.8, 0.9, 0.94, 1.0] } else { [1.06, 0.88, 1.12, 1.0] } }

    fn quad(&self, pts: [(f32, f32, f32); 4], col: BlipColor) {
        let q = pts.map(|(u, v, h)| self.site.at(u, v, h));
        self.blip.fill_quad(q[0], q[1], q[2], q[3], col);
    }
    fn line(&self, a: (f32, f32, f32), b: (f32, f32, f32), w: f32, col: BlipColor) {
        let (p, q) = (self.site.at(a.0, a.1, a.2), self.site.at(b.0, b.1, b.2));
        self.blip.draw_line_ex(p.0, p.1, q.0, q.1, (w * self.site.scale(a.0, a.1).min(self.site.scale(b.0, b.1))).max(0.7), col);
    }
    /// The top of the front wall at `v`: the eaves, or the gable rising to the ridge.
    fn top(&self, v: f32) -> f32 {
        let p = self.p;
        if p.along { p.eaves } else { p.eaves + (p.ridge - p.eaves) * (1.0 - (2.0 * v / p.long - 1.0).abs()) }
    }

    /// The front wall, the roof's slope over it and the garden before it, from `v0` to `v1` along the road.
    fn stretch(&self, v0: f32, v1: f32) {
        let p = self.p;
        let [front, _, slope, _] = self.lit();
        let (wall, roof) = (self.wall(), self.roof());
        let mid = p.long / 2.0;
        let ink = self.col([34, 32, 46], 1.0);
        let door = self.door();
        let close = self.size > 34.0;
        // Its shade, laid toward the road by a sun ahead and to the right.
        if self.site.side > 0.0 {
            let (a, b) = (self.ground(v0), self.ground(v1));
            let reach = -self.top((v0 + v1) / 2.0) * 1.2;
            self.quad([(reach, v0, a), (reach, v1, b), (0.0, v1, b), (0.0, v0, a)], with_alpha(BLIP_INK, 0.16 * (1.0 - self.fog)));
        }
        // The path from the door to the road.
        if close && v0 <= door.0 && door.0 < v1 {
            self.quad([(-GARDEN - 400.0, door.0, self.ground(door.0)), (0.0, door.0, self.ground(door.0)), (0.0, door.1, self.ground(door.1)), (-GARDEN - 400.0, door.1, self.ground(door.1))], self.col([196, 186, 166], 0.96));
        }
        // The wall, in two where a gable's peak lies between.
        let cuts = if !p.along && v0 < mid && mid < v1 { [v0, mid, v1] } else { [v0, v1, v1] };
        for w in cuts.windows(2).filter(|w| w[1] > w[0]) {
            let (a, b) = (w[0], w[1]);
            self.quad([(0.0, a, self.ground(a)), (0.0, b, self.ground(b)), (0.0, b, self.top(b)), (0.0, a, self.top(a))], self.col(wall, front));
            self.quad([(0.0, a, self.ground(a)), (0.0, b, self.ground(b)), (0.0, b, 110.0), (0.0, a, 110.0)], self.col(PLINTH, front * 0.9));
            if self.size > 110.0 { self.boards(a, b, wall, front); }
            // The shade under the eaves or along the rake.
            self.quad([(0.0, a, self.top(a) - 170.0), (0.0, b, self.top(b) - 170.0), (0.0, b, self.top(b)), (0.0, a, self.top(a))], self.col(wall, front * 0.74));
            if p.along { continue; }
            self.quad([(-OVER, a, self.top(a) - DROP), (-OVER, b, self.top(b) - DROP), (-OVER, b, self.top(b) + 60.0), (-OVER, a, self.top(a) + 60.0)], self.col(TRIM, front));
            self.line((-OVER, a, self.top(a) + 60.0), (-OVER, b, self.top(b) + 60.0), 26.0, ink);
        }
        if close { self.openings(v0, v1, front); }
        if p.along {
            // The slope, its tiles in courses, the gutter along its edge.
            let (a, b) = (if v0 <= 0.0 { -OVER } else { v0 }, if v1 >= p.long { p.long + OVER } else { v1 });
            let up = |t: f32| (-OVER + (p.deep / 2.0 + OVER) * t, p.eaves - DROP + (p.ridge - p.eaves + DROP) * t);
            for k in 0..3 {
                let ((u0, h0), (u1, h1)) = (up(k as f32 / 3.0), up((k + 1) as f32 / 3.0));
                self.quad([(u0, a, h0), (u0, b, h0), (u1, b, h1), (u1, a, h1)], self.col(roof, slope * (0.92 + 0.05 * k as f32)));
            }
            if self.size > 90.0 {
                for k in 1..9 { let (u, h) = up(k as f32 / 9.0); self.line((u, a, h), (u, b, h), 14.0, self.col(roof, slope * 0.8)); }
            }
            self.line((-OVER, a, p.eaves - DROP), (-OVER, b, p.eaves - DROP), 34.0, self.col(TRIM, front * 0.8));
            self.line((p.deep / 2.0, a, p.ridge), (p.deep / 2.0, b, p.ridge), 30.0, ink);
            let far = p.long - 340.0;
            if v0 <= far && far < v1 && self.pick(6) < 0.7 { self.chimney(p.deep / 2.0, far); }
        }
        if close { self.garden(v0, v1, door); }
    }

    /// Weatherboards on a painted house; rendered ones are smooth.
    fn boards(&self, a: f32, b: f32, wall: [u8; 3], k: f32) {
        if wall == WALLS[0] { return; }
        let mut h = 200.0;
        while h < self.top(a).min(self.top(b)) - 170.0 {
            self.line((0.0, a, h), (0.0, b, h), 10.0, self.col(wall, k * 0.88));
            h += 90.0;
        }
    }

    /// The door's near and far side along the front.
    fn door(&self) -> (f32, f32) {
        let at = self.p.long * if self.p.along { 0.5 } else { 0.3 };
        (at - 140.0, at + 140.0)
    }

    /// The door and the windows whose near side lies between `v0` and `v1`: frames, glass bright with the sky above, a sill.
    fn openings(&self, v0: f32, v1: f32, k: f32) {
        let p = self.p;
        let here = |v: f32| v0 <= v && v < v1;
        let d = self.door();
        if here(d.0) {
            let paint = DOORS[(self.pick(4) * DOORS.len() as f32) as usize % DOORS.len()];
            self.quad([(0.0, d.0 - 45.0, 60.0), (0.0, d.1 + 45.0, 60.0), (0.0, d.1 + 45.0, 660.0), (0.0, d.0 - 45.0, 660.0)], self.col(TRIM, k));
            self.quad([(0.0, d.0, 60.0), (0.0, d.1, 60.0), (0.0, d.1, 615.0), (0.0, d.0, 615.0)], self.col(paint, k));
            self.quad([(0.0, d.0 + 60.0, 380.0), (0.0, d.1 - 60.0, 380.0), (0.0, d.1 - 60.0, 560.0), (0.0, d.0 + 60.0, 560.0)], self.glass(9));
            self.quad([(-190.0, d.0 - 40.0, 0.0), (-190.0, d.1 + 40.0, 0.0), (0.0, d.1 + 40.0, 60.0), (0.0, d.0 - 40.0, 60.0)], self.col(PLINTH, 1.0));
        }
        let spots: &[f32] = if p.along { &[0.12, 0.3, 0.7, 0.88] } else { &[0.7] };
        for (n, &at) in spots.iter().enumerate() {
            let v = p.long * at;
            if here(v - 150.0) { self.window(n as i32, |a, h| (0.0, v + a, h), 330.0, k, true); }
        }
        if !p.along && here(p.long / 2.0 - 150.0) { self.window(7, |a, h| (0.0, p.long / 2.0 + a, h), p.eaves + 60.0, k, false); }
    }

    fn glass(&self, n: i32) -> BlipColor {
        let day = [92, 118, 146];
        let on = self.light * if self.pick(20 + n) < 0.7 { 1.0 } else { 0.0 };
        blend(blend(rgb(day), rgb([255, 212, 128]), on), self.haze, self.fog)
    }

    /// A window 300 wide and 380 high from `h` up, in the wall `on(across, up)` lies in.
    fn window(&self, n: i32, on: impl Fn(f32, f32) -> (f32, f32, f32), h: f32, k: f32, sill: bool) {
        let pane = |a0: f32, a1: f32, h0: f32, h1: f32, c: BlipColor| self.quad([on(a0, h0), on(a1, h0), on(a1, h1), on(a0, h1)], c);
        let top = h + 380.0;
        pane(-190.0, 190.0, h - 40.0, top + 40.0, self.col(TRIM, k));
        pane(-150.0, 150.0, h, top, self.glass(n));
        // The sky in the upper panes, the glazing bars.
        pane(-150.0, 150.0, h + 230.0, top, blend(self.glass(n), self.haze, 0.45));
        if self.size > 100.0 {
            self.line(on(0.0, h), on(0.0, top), 26.0, self.col(TRIM, k));
            self.line(on(-150.0, h + 215.0), on(150.0, h + 215.0), 26.0, self.col(TRIM, k));
        }
        if sill { pane(-215.0, 215.0, h - 80.0, h - 36.0, self.col(TRIM, k * 0.82)); }
    }

    /// A brick stack 260 square through the roof at (`u`, `v`), with its pot.
    fn chimney(&self, u: f32, v: f32) {
        let (h0, h1, r) = (self.p.ridge - 260.0, self.p.ridge + 430.0, 130.0);
        let brick = [158, 92, 74];
        let k = self.lit();
        self.quad([(u - r, v - r, h0), (u - r, v + r, h0), (u - r, v + r, h1), (u - r, v - r, h1)], self.col(brick, k[0]));
        self.quad([(u - r, v - r, h0), (u + r, v - r, h0), (u + r, v - r, h1), (u - r, v - r, h1)], self.col(brick, k[1]));
        self.quad([(u - r - 25.0, v - r, h1 - 70.0), (u + r + 25.0, v - r, h1 - 70.0), (u + r + 25.0, v - r, h1), (u - r - 25.0, v - r, h1)], self.col(PLINTH, 0.9));
        self.quad([(u - 50.0, v, h1), (u + 50.0, v, h1), (u + 40.0, v, h1 + 130.0), (u - 40.0, v, h1 + 130.0)], self.col([184, 110, 84], 0.95));
    }

    /// The end toward the driver: its wall, with the gable over it or the roof sloping up from it.
    fn near_end(&self) {
        let (p, s) = (self.p, self.site);
        let [_, end, _, slope] = self.lit();
        let (wall, roof) = (self.wall(), self.roof());
        let ink = self.col([34, 32, 46], 1.0);
        let g = self.ground(0.0);
        let mid = p.deep / 2.0;
        self.quad([(0.0, 0.0, g), (p.deep, 0.0, g), (p.deep, 0.0, p.eaves), (0.0, 0.0, p.eaves)], self.col(wall, end));
        if p.along {
            let t = [(0.0, 0.0, p.eaves), (p.deep, 0.0, p.eaves), (mid, 0.0, p.ridge)].map(|(u, v, h)| s.at(u, v, h));
            self.blip.fill_triangle(t[0], t[1], t[2], self.col(wall, end));
        }
        self.quad([(0.0, 0.0, g), (p.deep, 0.0, g), (p.deep, 0.0, 110.0), (0.0, 0.0, 110.0)], self.col(PLINTH, end * 0.9));
        if self.size > 110.0 && wall != WALLS[0] {
            let mut h = 200.0;
            while h < if p.along { p.ridge - 200.0 } else { p.eaves - 60.0 } {
                let inset = if h > p.eaves { mid * (h - p.eaves) / (p.ridge - p.eaves) } else { 0.0 };
                self.line((inset, 0.0, h), (p.deep - inset, 0.0, h), 10.0, self.col(wall, end * 0.9));
                h += 90.0;
            }
        }
        if self.size > 34.0 {
            for (n, u) in [0.28, 0.72].into_iter().enumerate() { self.window(11 + n as i32, |a, h| (p.deep * u + a, 0.0, h), 330.0, end, true); }
            if p.along { self.window(14, |a, h| (mid + a, 0.0, h), p.eaves + 80.0, end, true); }
        }
        // The corners, where the two walls meet.
        for u in [0.0, p.deep] { self.line((u, 0.0, g), (u, 0.0, p.eaves), 40.0, self.col(TRIM, end * if u == 0.0 { 1.0 } else { 0.85 })); }
        if p.along {
            if self.pick(5) < 0.8 { self.chimney(mid, 300.0); }
            // The barge boards up the gable, the roof's edge over them.
            for out in [-OVER, p.deep + OVER] {
                self.quad([(out, -OVER, p.eaves - DROP - 90.0), (mid, -OVER, p.ridge - 90.0), (mid, -OVER, p.ridge), (out, -OVER, p.eaves - DROP)], self.col(TRIM, end * 0.92));
                self.line((out, -OVER, p.eaves - DROP), (mid, -OVER, p.ridge), 40.0, self.col(roof, 0.6));
            }
            return;
        }
        if self.pick(5) < 0.8 { self.chimney(p.deep * 0.66, p.long / 2.0); }
        let up = |t: f32| (-OVER + (p.long / 2.0 + OVER) * t, p.eaves - DROP + (p.ridge - p.eaves + DROP) * t);
        let (a, b) = (-OVER, p.deep + OVER);
        for k in 0..3 {
            let ((v0, h0), (v1, h1)) = (up(k as f32 / 3.0), up((k + 1) as f32 / 3.0));
            self.quad([(a, v0, h0), (b, v0, h0), (b, v1, h1), (a, v1, h1)], self.col(roof, slope * (0.92 + 0.04 * k as f32)));
        }
        if self.size > 90.0 { for k in 1..9 { let (v, h) = up(k as f32 / 9.0); self.line((a, v, h), (b, v, h), 14.0, self.col(roof, slope * 0.8)); } }
        self.line((a, -OVER, p.eaves - DROP), (b, -OVER, p.eaves - DROP), 34.0, self.col(TRIM, end * 0.8));
        self.line((a, p.long / 2.0, p.ridge), (b, p.long / 2.0, p.ridge), 30.0, ink);
        self.line((a, -OVER, p.eaves - DROP), (a, p.long / 2.0, p.ridge), 26.0, ink);
    }

    /// The garden's fence along the road, open at the path, and shrubs against the wall.
    fn garden(&self, v0: f32, v1: f32, door: (f32, f32)) {
        let clear = |a: f32, b: f32| b < door.0 - 60.0 || a > door.1 + 60.0;
        if self.pick(8) < 0.6 && clear(v0, v1) {
            let tall = 170.0 + 90.0 * hash(self.seed, (v0 / SEG) as i32, 739);
            let (a, b) = (self.ground(v0), self.ground(v1));
            self.quad([(-170.0, v0, a), (-170.0, v1, b), (-150.0, v1, b + tall), (-150.0, v0, a + tall)], self.col([86, 132, 70], 0.86));
            self.quad([(-150.0, v0, a + tall), (-150.0, v1, b + tall), (0.0, v1, b + tall + 40.0), (0.0, v0, a + tall + 40.0)], self.col([112, 158, 84], 1.0));
        }
        if self.pick(7) > 0.65 || !clear(v0, v1) { return; }
        let paint = self.col(TRIM, self.lit()[0]);
        for r in [0.4, 0.85] {
            self.line((-GARDEN, v0, self.ground(v0) + FENCE * r), (-GARDEN, v1, self.ground(v1) + FENCE * r), 34.0, paint);
        }
        for k in 0..if self.size > 130.0 { 2 } else { 1 } {
            let v = v0 + k as f32 * SEG / 2.0;
            self.line((-GARDEN, v, self.ground(v)), (-GARDEN, v, self.ground(v) + FENCE), 40.0, paint);
        }
    }
}
