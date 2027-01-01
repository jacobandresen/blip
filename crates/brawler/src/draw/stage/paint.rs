//! A stage's still picture, painted once, point by point: what a point is made of, the light on it, and the air before
//! it. What moves is drawn over it.

use super::*;

/// A colour, 1 for white.
pub(super) type Paint = [f32; 3];

pub(super) fn mix(a: Paint, b: Paint, k: f32) -> Paint { let k = k.clamp(0.0, 1.0); std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k) }
pub(super) fn times(a: Paint, k: f32) -> Paint { a.map(|v| v * k) }

/// Where a shape is: the rectangle it lies in, and how much of a point it covers.
pub(super) struct Shape<'a> { at: (f32, f32, f32, f32), much: Box<dyn Fn(f32, f32) -> f32 + 'a> }

/// A shape from how far inside it a point is, its edge smooth.
fn solid<'a>(at: (f32, f32, f32, f32), inside: impl Fn(f32, f32) -> f32 + 'a) -> Shape<'a> {
    Shape { at, much: Box::new(move |x, y| (inside(x, y) * 1.6 + 0.5).clamp(0.0, 1.0)) }
}
/// As much of each point as `much` says.
pub(super) fn veil<'a>(x: f32, y: f32, w: f32, h: f32, much: impl Fn(f32, f32) -> f32 + 'a) -> Shape<'a> { Shape { at: (x, y, w, h), much: Box::new(much) } }
pub(super) fn rect<'a>(x: f32, y: f32, w: f32, h: f32) -> Shape<'a> {
    solid((x, y, w, h), move |px, py| (px - x).min(x + w - px).min(py - y).min(y + h - py))
}
/// All the way across, whichever way the eye goes, from the row `y` down `h`.
pub(super) fn wide<'a>(y: f32, h: f32) -> Shape<'a> { rect(-ASIDE - 10.0, y, W + 2.0 * ASIDE + 20.0, h) }
pub(super) fn oval<'a>(x: f32, y: f32, rx: f32, ry: f32) -> Shape<'a> {
    solid((x - rx, y - ry, rx * 2.0, ry * 2.0), move |px, py| (1.0 - ((px - x) / rx).hypot((py - y) / ry)) * rx.min(ry))
}
/// A bar from `a` to `b`, `r` thick each way.
pub(super) fn bar<'a>(a: V, b: V, r: f32) -> Shape<'a> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    solid((a.0.min(b.0) - r, a.1.min(b.1) - r, dx.abs() + 2.0 * r, dy.abs() + 2.0 * r), move |x, y| {
        let k = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
        r - (x - a.0 - dx * k).hypot(y - a.1 - dy * k)
    })
}
/// Between a top and a bottom edge, given at one place after another across: a hull, a roof, a car.
pub(super) fn hull(edge: &[(f32, f32, f32)]) -> Shape<'_> {
    let (x0, x1) = (edge[0].0, edge[edge.len() - 1].0);
    let (y0, y1) = edge.iter().fold((f32::MAX, f32::MIN), |(a, b), e| (a.min(e.1), b.max(e.2)));
    solid((x0, y0, x1 - x0, y1 - y0), move |x, y| { let (t, b) = between(edge, x); (x - x0).min(x1 - x).min((y - t).min(b - y) * 0.8) })
}
/// The top and the bottom of a `hull` at `x`.
pub(super) fn between(edge: &[(f32, f32, f32)], x: f32) -> (f32, f32) {
    let i = edge.windows(2).position(|w| x < w[1].0).unwrap_or(edge.len() - 2);
    let ((x0, t0, b0), (x1, t1, b1)) = (edge[i], edge[i + 1]);
    let k = ((x - x0) / (x1 - x0).max(1e-6)).clamp(0.0, 1.0);
    (t0 + (t1 - t0) * k, b0 + (b1 - b0) * k)
}
/// Hills through these points down to `foot`, their skyline `rough` by so much.
pub(super) fn ridge(points: &[(f32, f32)], foot: f32, rough: f32, salt: u32) -> Shape<'_> {
    let top = points.iter().fold(f32::MAX, |a, p| a.min(p.1)) - rough;
    solid((-ASIDE, top, W + 2.0 * ASIDE, foot - top), move |x, y| {
        let i = points.windows(2).position(|w| x < w[1].0).unwrap_or(points.len() - 2);
        let k = ((x - points[i].0) / (points[i + 1].0 - points[i].0)).clamp(0.0, 1.0);
        let k = k * k * (3.0 - 2.0 * k);
        y - points[i].1 - (points[i + 1].1 - points[i].1) * k - (fbm(x / 34.0, 0.5, salt) - 0.5) * 2.0 * rough
    })
}

/// A number from 0 to 1 for a cell, the same every time.
pub(super) fn dice(x: f32, y: f32, salt: u32) -> f32 {
    let mut h = (x as i32 as u32).wrapping_mul(0x9E37_79B1) ^ (y as i32 as u32).wrapping_mul(0x85EB_CA77) ^ salt.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) & 0xffff) as f32 / 65535.0
}
/// `dice` for 256 cells each way, for the noise to look up: most of a stage's painting is noise, and so it takes half as long.
static LUMPS: std::sync::LazyLock<Vec<u8>> = std::sync::LazyLock::new(|| (0..1 << 16).map(|i| (dice((i & 255) as f32, (i >> 8) as f32, 0) * 255.0) as u8).collect());
fn smooth(lumps: &[u8], x: f32, y: f32, salt: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (x - i, y - j);
    let (u, v) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v));
    let (i, j) = ((i as i32 as u32).wrapping_add(salt * 89), (j as i32 as u32).wrapping_add(salt * 151));
    let at = |i: u32, j: u32| f32::from(lumps[((i & 255) | (j & 255) << 8) as usize]);
    let (a, b, c, d) = (at(i, j), at(i.wrapping_add(1), j), at(i, j.wrapping_add(1)), at(i.wrapping_add(1), j.wrapping_add(1)));
    let top = a + (b - a) * u;
    (top + (c + (d - c) * u - top) * v) * (1.0 / 255.0)
}
/// Smooth noise, 0 to 1, a lump to a unit.
pub(super) fn noise(x: f32, y: f32, salt: u32) -> f32 { smooth(&LUMPS, x, y, salt) }
/// Noise in lumps within lumps, 0 to 1 about a half: cloud, stain, stone.
pub(super) fn fbm(x: f32, y: f32, salt: u32) -> f32 { coarse(4, x, y, salt) }
/// The largest `n` of its four sizes of lump, where the rest would be finer than the picture or too faint to see.
pub(super) fn coarse(n: u32, x: f32, y: f32, salt: u32) -> f32 {
    let lumps = LUMPS.as_slice();
    let (sum, rest, _) = (0..n).fold((0.0, 0.533, 1.0), |(sum, a, f), i| (sum + a * smooth(lumps, x * f, y * f, salt + i), a * 0.5, f * 2.03));
    sum + rest - 0.0333
}

/// A canvas to paint on: `x, y` its corner on the stage. `px` is the strip of it that is wet, from the row `top` down, and `dry` what is
/// above that.
pub(super) struct Canvas { x: f32, y: f32, k: f32, w: usize, h: usize, top: usize, px: Vec<[f32; 4]>, dry: Vec<u8> }

impl Canvas {
    /// One for the rectangle, `k` points to a unit.
    pub(super) fn new(x: f32, y: f32, w: f32, h: f32, k: f32) -> Self {
        let (w, h) = (((w * k) as usize).max(1), ((h * k) as usize).max(1));
        Self { x, y, k, w, h, top: 0, px: Vec::new(), dry: Vec::with_capacity(w * h * 4) }
    }
    /// Begin the `i`th of `n` strips: all that is painted falls on that alone, until it is `dried`.
    pub(super) fn strip(&mut self, i: usize, n: usize) {
        self.top = self.h * i / n;
        self.px.clear();
        self.px.resize((self.h * (i + 1) / n - self.top) * self.w, [0.0; 4]);
    }
    fn each(&mut self, (x, y, w, h): (f32, f32, f32, f32), mut f: impl FnMut(f32, f32, &mut [f32; 4])) {
        let k = self.k;
        let span = |a: f32, b: f32, o: f32, n: usize| (((a - 1.0 - o) * k).max(0.0) as usize).min(n)..(((b + 1.0 - o) * k).max(0.0) as usize).min(n);
        let rows = span(y, y + h, self.y, self.h);
        for r in rows.start.max(self.top)..rows.end.min(self.top + self.px.len() / self.w) {
            let py = self.y + (r as f32 + 0.5) / k;
            for c in span(x, x + w, self.x, self.w) { f(self.x + (c as f32 + 0.5) / k, py, &mut self.px[(r - self.top) * self.w + c]); }
        }
    }
    /// Paint a shape, each point its own colour.
    pub(super) fn lay(&mut self, shape: Shape, col: impl Fn(f32, f32) -> Paint) {
        self.each(shape.at, |x, y, p| {
            let a = (shape.much)(x, y);
            if a <= 0.0 { return; }
            let c = col(x, y);
            for i in 0..3 { p[i] += (c[i] - p[i]) * a; }
            p[3] += (1.0 - p[3]) * a;
        });
    }
    /// Take a shape out of what is painted.
    pub(super) fn cut(&mut self, shape: Shape) { self.each(shape.at, |x, y, p| { let a = (shape.much)(x, y); *p = p.map(|v| v * (1.0 - a)); }); }
    /// Light spilt round a lamp, `r` far.
    pub(super) fn glow(&mut self, x: f32, y: f32, r: f32, col: Paint, much: f32) {
        self.each((x - r, y - r, r * 2.0, r * 2.0), |px, py, p| {
            let k = (1.0 - (px - x).hypot(py - y) / r).max(0.0);
            for i in 0..3 { p[i] += col[i] * k * k * much * (0.25 + p[i]) * p[3]; }
        });
    }
    pub(super) fn dried(&mut self) {
        let (w, top) = (self.w, self.top);
        self.dry.extend(self.px.iter().enumerate().flat_map(|(i, p)| {
            // (A little noise, or a smooth sky shows its steps.)
            let grain = dice((i % w) as f32, (top + i / w) as f32, 7) - 0.5;
            [p[0] * 255.0 + grain, p[1] * 255.0 + grain, p[2] * 255.0 + grain, p[3] * 255.0].map(|v| v.round().clamp(0.0, 255.0) as u8)
        }));
    }
    /// The finished picture, once every strip has dried.
    pub(super) fn done(&mut self) -> Still {
        let bytes = std::mem::take(&mut self.dry);
        let tex = macroquad::texture::Texture2D::from_rgba8(self.w as u16, self.h as u16, &bytes);
        tex.set_filter(macroquad::texture::FilterMode::Linear);
        Still { tex, at: (self.x, self.y, self.w as f32 / self.k, self.h as f32 / self.k) }
    }
}

/// A small picture painted in one go.
pub(super) fn painted(mut cv: Canvas, paint: impl FnOnce(&mut Canvas)) -> Still {
    cv.strip(0, 1);
    paint(&mut cv);
    cv.dried();
    cv.done()
}

/// A finished picture.
pub(super) struct Still { pub(super) tex: macroquad::texture::Texture2D, pub(super) at: (f32, f32, f32, f32) }

impl Still {
    /// Drawn where it was painted, moved by `dx, dy`.
    pub(super) fn draw(&self, blip: &Blip, dx: f32, dy: f32) {
        let (x, y, w, h) = self.at;
        blip.draw_texture(&self.tex, x + dx, y + dy, w, h);
    }
}

/// How far aside the eye can go: so much more of what is at the horizon is painted at either end.
pub(super) const ASIDE: f32 = 92.0;

/// What a stage is painted on: one card behind the other, each with how far off it stands (`size`, as in `View::rect`), in the order they
/// are asked for.
pub(super) struct Set { cards: Vec<(f32, Canvas)>, at: usize, strip: usize, strips: usize, fine: f32 }

impl Set {
    pub(super) fn new(fine: f32, strips: usize) -> Self { Self { cards: Vec::new(), at: 0, strip: 0, strips: strips.max(1), fine } }
    /// A card as wide as can be seen of it, from the row `y` down `h`. (What is far off is a little out of focus: half as many points each
    /// way.)
    pub(super) fn card(&mut self, size: f32, y: f32, h: f32) -> &mut Canvas {
        let aside = ASIDE * (1.0 - size).max(0.0) + 6.0;
        let fine = if size < 0.15 { self.fine.min(1.0) } else { self.fine };
        self.on(size, (-aside, y, W + 2.0 * aside, h), fine)
    }
    /// The ground from the row `top` down.
    pub(super) fn floor(&mut self, top: f32) -> &mut Canvas {
        let fine = self.fine;
        self.on(1.0, (-84.0, top, W + 168.0, GROUND_END - top), fine)
    }
    /// The side of something that goes far away (`Scene::wall`): less fine, for most of it is seen small.
    pub(super) fn along(&mut self, far: f32, top: f32, deep: f32, h: f32) -> &mut Canvas { let fine = self.fine.min(1.0); self.on(0.0, (far, top, deep, h), fine) }
    /// A small picture round a point of its own, which moves.
    pub(super) fn thing(&mut self, x: f32, y: f32, w: f32, h: f32) -> &mut Canvas { let fine = self.fine; self.on(0.0, (x, y, w, h), fine) }
    fn on(&mut self, size: f32, (x, y, w, h): (f32, f32, f32, f32), k: f32) -> &mut Canvas {
        if self.at == self.cards.len() {
            let mut c = Canvas::new(x, y, w, h, k);
            c.strip(self.strip, self.strips);
            self.cards.push((size, c));
        }
        self.at += 1;
        &mut self.cards[self.at - 1].1
    }
    /// Paint the next strip of every card; the finished pictures, after the last.
    pub(super) fn strip(&mut self, paint: impl FnOnce(&mut Self)) -> Option<Vec<(f32, Still)>> {
        for (_, c) in &mut self.cards { c.strip(self.strip, self.strips); }
        self.at = 0;
        paint(self);
        for (_, c) in &mut self.cards { c.dried(); }
        self.strip += 1;
        (self.strip == self.strips).then(|| self.cards.iter_mut().map(|(size, c)| (*size, c.done())).collect())
    }
}

/// The sun or the moon.
pub(super) struct Sun { pub(super) at: V, pub(super) r: f32, pub(super) col: Paint, pub(super) glare: f32 }
/// How much of the sky is cloud, its colour in the light and in the shade, and how fast it goes over (to the left if below 0).
pub(super) struct Clouds { pub(super) much: f32, pub(super) lit: Paint, pub(super) dark: Paint, pub(super) wind: f32 }
/// A sky: where it ends, its colours from the top down, and what is in it. (The clouds are drawn over the painted one: `air.rs`.)
pub(super) struct Sky { pub(super) horizon: f32, pub(super) cols: [Paint; 3], pub(super) sun: Sun, pub(super) clouds: Clouds }

impl Sky {
    /// Painted from the top down to the horizon, and its last colour on down.
    pub(super) fn paint(&self, s: &mut Set) {
        let (sun, [top, mid, low]) = (&self.sun, self.cols);
        s.card(0.0, -44.0, 350.0).lay(wide(-46.0, 354.0), |x, y| {
            let k = ((y + 12.0) / (self.horizon + 12.0)).clamp(0.0, 1.0);
            let mut c = if k < 0.6 { mix(top, mid, k / 0.6) } else { mix(mid, low, (k - 0.6) / 0.4) };
            let d = (x - sun.at.0).hypot(y - sun.at.1);
            let shine = (-d / (sun.r * 3.4)).exp() * sun.glare;
            c = std::array::from_fn(|i| c[i] + sun.col[i] * shine);
            mix(c, times(sun.col, 1.06), ((sun.r - d) * 0.9 + 0.5).clamp(0.0, 1.0))
        });
    }
}

/// Pieces laid in rows, `w` by `h`, each row set `off` along from the last: which piece a point is in, how far it is
/// from the joint round it, and how far down the piece.
pub(super) fn laid(x: f32, y: f32, w: f32, h: f32, off: f32) -> (f32, f32, f32, f32) {
    let row = (y / h).floor();
    let along = x / w + row * off;
    let (u, v) = (along - along.floor(), y / h - row);
    (along.floor(), row, (u.min(1.0 - u) * w).min(v.min(1.0 - v) * h), v)
}
/// Brick or cut stone in the light from above, stained, with `joint` between.
pub(super) fn masonry(x: f32, y: f32, (w, h): (f32, f32), stone: Paint, joint: Paint, salt: u32) -> Paint {
    let (i, j, edge, v) = laid(x, y, w, h, 0.5);
    let gap = h * 0.055;
    let tone = 0.80 + 0.30 * dice(i, j, salt);
    let grain = 0.72 + 0.56 * coarse(2, x * 0.55, y * 0.55, salt + 5);
    let worn = 0.66 + 0.68 * coarse(2, x / 46.0, y / 30.0, salt + 9);
    let bevel = 1.0 + 0.20 * ease(0.30, 0.0, v) - 0.24 * ease(0.72, 1.0, v);
    mix(times(joint, worn), times(stone, tone * grain * worn * bevel), ease(gap * 0.5, gap * 1.7, edge))
}
/// Light across something round, `k` from one side (0) to the other (1), lit from the left.
pub(super) fn rolled(k: f32) -> f32 {
    let n = (2.0 * k - 1.0).clamp(-1.0, 1.0);
    0.34 + 0.80 * ((1.0 - n * n).sqrt() * 0.72 - n * 0.60).max(0.0)
}

/// Where the ground begins behind the fight, on a stage with a wall there, and where the picture of it ends.
pub(super) const GROUND: f32 = 300.0;
const GROUND_END: f32 = 418.0;
/// How far the eye is from the fight, in units as long as at the fighters' feet.
pub(super) const AWAY: f32 = 460.0;
/// How big things are where the ground is at the row `y`.
pub(super) fn size_at(y: f32) -> f32 { (y - EYE) / (FLOOR_Y - EYE) }
/// The ground from the row `top` down to the bottom of the screen, seen from chest height: `col` is asked for a place on it,
/// across and toward the viewer, in units as long as at the fighters' feet, and how big a unit is drawn there.
pub(super) fn ground(cv: &mut Canvas, top: f32, col: impl Fn(f32, f32, f32) -> Paint) {
    cv.lay(wide(top, GROUND_END - top), |x, y| {
        let s = size_at(y);
        let c = col(W / 2.0 + (x - W / 2.0) / s, AWAY * (1.0 - 1.0 / s), s);
        // Darker close to the wall behind, and toward the viewer, where the words are written.
        let (k, wall) = ((y - GROUND) / 110.0, if top < GROUND { 1.0 } else { 0.72 + 0.28 * ease(0.0, 0.10, (y - GROUND) / 110.0) });
        times(c, wall * (1.0 - 0.52 * ease(0.30, 1.0, k)))
    });
}
/// Slabs on the ground, with light catching their edges.
pub(super) fn slabs(u: f32, v: f32, s: f32, (w, d): (f32, f32), stone: Paint, salt: u32) -> Paint {
    let (i, j, edge, _) = laid(u, v, w, d, 0.5);
    let grain = 0.80 + 0.40 * coarse(3, u * 0.30, v * 0.18, salt);
    let worn = 0.74 + 0.52 * coarse(2, u / 60.0, v / 60.0, salt + 5);
    let crack = if dice(i, j, salt + 3) > 0.62 { ease(0.018, 0.0, (fbm(u / 44.0, v / 44.0, salt + 11) - 0.5).abs()) } else { 0.0 };
    let gap = 1.1 / s.max(0.3);
    times(stone, (0.86 + 0.24 * dice(i, j, salt)) * grain * worn * (0.50 + 0.50 * ease(gap * 0.4, gap * 1.8, edge)) * (1.0 - 0.35 * crack))
}
/// How wet the ground is there, 0 to 1: puddles, which show the sky.
pub(super) fn puddle(u: f32, v: f32, salt: u32) -> f32 { ease(0.57, 0.63, coarse(3, u / 96.0, v / 70.0, salt)) }
