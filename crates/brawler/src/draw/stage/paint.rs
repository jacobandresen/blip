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
    solid((0.0, top, W, foot - top), move |x, y| {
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
/// Smooth noise, 0 to 1, a lump to a unit.
pub(super) fn noise(x: f32, y: f32, salt: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (x - i, y - j);
    let (u, v) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v));
    let (a, b) = (dice(i, j, salt), dice(i + 1.0, j, salt));
    let (c, d) = (dice(i, j + 1.0, salt), dice(i + 1.0, j + 1.0, salt));
    let top = a + (b - a) * u;
    top + (c + (d - c) * u - top) * v
}
/// Noise in lumps within lumps, 0 to 1 about a half: cloud, stain, stone.
pub(super) fn fbm(x: f32, y: f32, salt: u32) -> f32 {
    (0..4).fold((0.0, 0.533, 1.0), |(sum, a, f), i| (sum + a * noise(x * f, y * f, salt + i), a * 0.5, f * 2.03)).0
}

/// A canvas to paint on: `x, y` its corner on the stage.
pub(super) struct Canvas { x: f32, y: f32, k: f32, w: usize, h: usize, px: Vec<[f32; 4]> }

impl Canvas {
    /// One for the rectangle, `k` points to a unit.
    pub(super) fn new(x: f32, y: f32, w: f32, h: f32, k: f32) -> Self {
        let (w, h) = ((w * k) as usize, (h * k) as usize);
        Self { x, y, k, w, h, px: vec![[0.0; 4]; w * h] }
    }
    fn each(&mut self, (x, y, w, h): (f32, f32, f32, f32), mut f: impl FnMut(f32, f32, &mut [f32; 4])) {
        let k = self.k;
        let span = |a: f32, b: f32, o: f32, n: usize| (((a - 1.0 - o) * k).max(0.0) as usize).min(n)..(((b + 1.0 - o) * k).max(0.0) as usize).min(n);
        for r in span(y, y + h, self.y, self.h) {
            let py = self.y + (r as f32 + 0.5) / k;
            for c in span(x, x + w, self.x, self.w) { f(self.x + (c as f32 + 0.5) / k, py, &mut self.px[r * self.w + c]); }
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
    /// Light spilt round a lamp, `r` far.
    pub(super) fn glow(&mut self, x: f32, y: f32, r: f32, col: Paint, much: f32) {
        self.each((x - r, y - r, r * 2.0, r * 2.0), |px, py, p| {
            let k = (1.0 - (px - x).hypot(py - y) / r).max(0.0);
            for i in 0..3 { p[i] += col[i] * k * k * much * (0.25 + p[i]) * p[3]; }
        });
    }
    pub(super) fn done(self) -> Still {
        let bytes: Vec<u8> = self.px.iter().enumerate().flat_map(|(i, p)| {
            // (A little noise, or a smooth sky shows its steps.)
            let grain = dice((i % self.w) as f32, (i / self.w) as f32, 7) - 0.5;
            [p[0] * 255.0 + grain, p[1] * 255.0 + grain, p[2] * 255.0 + grain, p[3] * 255.0].map(|v| v.round().clamp(0.0, 255.0) as u8)
        }).collect();
        let tex = macroquad::texture::Texture2D::from_rgba8(self.w as u16, self.h as u16, &bytes);
        tex.set_filter(macroquad::texture::FilterMode::Linear);
        Still { tex, at: (self.x, self.y, self.w as f32 / self.k, self.h as f32 / self.k) }
    }
}

/// A finished picture.
pub(super) struct Still { tex: macroquad::texture::Texture2D, at: (f32, f32, f32, f32) }

impl Still {
    /// Drawn with the middle of its foot at a point, turned round if `face` is negative.
    pub(super) fn stand(&self, blip: &Blip, x: f32, foot: f32, face: f32) {
        let (_, _, w, h) = self.at;
        blip.draw_texture_facing(&self.tex, x - w / 2.0, foot - h, w, h, BLIP_WHITE, face);
    }
    /// Drawn where it was painted, moved by `dx, dy`.
    pub(super) fn draw(&self, blip: &Blip, dx: f32, dy: f32) {
        let (x, y, w, h) = self.at;
        blip.draw_texture(&self.tex, x + dx, y + dy, w, h);
    }
}

/// What a stage is painted on: what is behind the furthest people, what is before them, the ground, and one thing that
/// moves.
pub(super) struct Set { pub(super) back: Canvas, pub(super) front: Canvas, pub(super) floor: Canvas, pub(super) prop: Canvas }

/// The sun or the moon.
pub(super) struct Sun { pub(super) at: V, pub(super) r: f32, pub(super) col: Paint, pub(super) glare: f32 }
/// How much of the sky is cloud, its colour in the light and in the shade.
pub(super) struct Clouds { pub(super) much: f32, pub(super) lit: Paint, pub(super) dark: Paint }

/// A sky from the top down to the `horizon`, and its last colour on down.
pub(super) fn sky(cv: &mut Canvas, horizon: f32, [top, mid, low]: [Paint; 3], sun: &Sun, clouds: &Clouds) {
    cv.lay(rect(-2.0, -14.0, W + 4.0, FLOOR_Y + 16.0), |x, y| {
        let k = ((y + 12.0) / (horizon + 12.0)).min(1.0);
        let mut c = if k < 0.6 { mix(top, mid, k / 0.6) } else { mix(mid, low, (k - 0.6) / 0.4) };
        let d = (x - sun.at.0).hypot(y - sun.at.1);
        let shine = (-d / (sun.r * 3.4)).exp() * sun.glare;
        c = std::array::from_fn(|i| c[i] + sun.col[i] * shine);
        c = mix(c, times(sun.col, 1.06), ((sun.r - d) * 0.9 + 0.5).clamp(0.0, 1.0));
        if y > horizon { return c; }
        // The clouds lie in a flat layer overhead, so they crowd together toward the horizon.
        let far = 60.0 / (horizon - y + 26.0);
        let at = |dx: f32, dy: f32| fbm((x + dx - 320.0) * far * 0.021 + 9.0, far * 5.2 + dy + 3.0, 21);
        let n = at(0.0, 0.0);
        let cover = ease(0.98 - clouds.much, 1.20 - clouds.much, n) * ease(horizon, horizon - 26.0, y);
        let to = ((sun.at.0 - x) / 90.0).clamp(-1.0, 1.0) * 16.0;
        let light = (0.55 + (n - at(to, 0.16)) * 3.6).clamp(0.0, 1.0);
        mix(c, std::array::from_fn(|i| mix(clouds.dark, clouds.lit, light)[i] + sun.col[i] * shine * 0.4), cover * 0.92)
    });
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
    let grain = 0.72 + 0.56 * fbm(x * 0.55, y * 0.55, salt + 5);
    let worn = 0.66 + 0.68 * fbm(x / 46.0, y / 30.0, salt + 9);
    let bevel = 1.0 + 0.20 * ease(0.30, 0.0, v) - 0.24 * ease(0.72, 1.0, v);
    mix(times(joint, worn), times(stone, tone * grain * worn * bevel), ease(gap * 0.5, gap * 1.7, edge))
}
/// Light across something round, `k` from one side (0) to the other (1), lit from the left.
pub(super) fn rolled(k: f32) -> f32 {
    let n = (2.0 * k - 1.0).clamp(-1.0, 1.0);
    0.34 + 0.80 * ((1.0 - n * n).sqrt() * 0.72 - n * 0.60).max(0.0)
}

/// How high the viewer's eye is.
pub(super) const EYE: f32 = 244.0;
/// Where the ground begins, behind the fight.
pub(super) const GROUND: f32 = 300.0;
/// The ground from `GROUND` down to the bottom of the screen, seen from chest height: `col` is asked for a place on it,
/// across and toward the viewer, in units as long as at the fighters' feet, and how big a unit is drawn there.
pub(super) fn ground(cv: &mut Canvas, col: impl Fn(f32, f32, f32) -> Paint) {
    cv.lay(rect(-2.0, GROUND, W + 4.0, 130.0), |x, y| {
        let s = (y - EYE) / (FLOOR_Y - EYE);
        let c = col(W / 2.0 + (x - W / 2.0) / s, 460.0 * (1.0 - 1.0 / s), s);
        // Darker close to the wall behind, and toward the viewer, where the words are written.
        let k = (y - GROUND) / 110.0;
        times(c, (0.72 + 0.28 * ease(0.0, 0.10, k)) * (1.0 - 0.52 * ease(0.30, 1.0, k)))
    });
}
/// Slabs on the ground, with light catching their edges.
pub(super) fn slabs(u: f32, v: f32, s: f32, (w, d): (f32, f32), stone: Paint, salt: u32) -> Paint {
    let (i, j, edge, _) = laid(u, v, w, d, 0.5);
    let grain = 0.80 + 0.40 * fbm(u * 0.30, v * 0.18, salt);
    let worn = 0.74 + 0.52 * fbm(u / 60.0, v / 60.0, salt + 5);
    let crack = ease(0.018, 0.0, (fbm(u / 44.0, v / 44.0, salt + 11) - 0.5).abs()) * f32::from(dice(i, j, salt + 3) > 0.62);
    let gap = 1.1 / s.max(0.3);
    times(stone, (0.86 + 0.24 * dice(i, j, salt)) * grain * worn * (0.50 + 0.50 * ease(gap * 0.4, gap * 1.8, edge)) * (1.0 - 0.35 * crack))
}
/// How wet the ground is there, 0 to 1: puddles, which show the sky.
pub(super) fn puddle(u: f32, v: f32, salt: u32) -> f32 { ease(0.57, 0.63, fbm(u / 96.0, v / 70.0, salt)) }
