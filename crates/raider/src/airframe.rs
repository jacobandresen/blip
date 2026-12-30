//! The fighters as solids: each is built once from its shape (airframe_shape.rs), wears its skin (gfx.rs) laid over it
//! from above, and is turned, rolled and pitched afresh in every picture. One sun lights them all and stays where it
//! is, so a plane's light moves over it as it turns, and bare metal flashes when it rolls.

use super::*;
use blip::math::lerp;
use blip::vec3::{add, cross, dot, mul, norm, sub, V3};
use macroquad::models::{draw_mesh, Mesh, Vertex};

include!("airframe_shape.rs");

/// Toward the sun: against the way the shadows fall (PLANE_SHADOW_DX / DY), and high.
const SUN: V3 = [-0.34, -0.57, 0.75];
/// The ink round a plane, px.
const INK_W: f32 = 1.3;
/// The propeller's reach over the wing's half span (a P-51's 3.4 m over 11.3; a Zero's 2.9 over 12).
const PROP: f32 = 0.28;

/// How a plane sits in the air: the way its nose points on the screen, its roll (right wing down) and its pitch (nose
/// down), in radians.
#[derive(Clone, Copy)]
pub(super) struct Attitude { pub fwd: (f32, f32), pub roll: f32, pub pitch: f32 }

impl Attitude {
    /// An enemy's or a wreck's: heading 0 is down the screen and grows to the left of the pilot; so does its bank.
    pub fn heading(heading: f32, bank: f32, pitch: f32) -> Self {
        Self { fwd: (heading.sin(), heading.cos()), roll: -bank, pitch }
    }
    /// The player's side: nose up the screen, turned `turn` clockwise.
    pub fn up(turn: f32, roll: f32) -> Self { Self { fwd: (turn.sin(), -turn.cos()), roll, pitch: 0.0 } }

    /// The airframe's right, forward and up on the screen (x, y, and z toward the eye).
    fn axes(&self) -> [V3; 3] {
        let (f, u) = ([self.fwd.0, self.fwd.1, 0.0], [0.0, 0.0, 1.0]);
        let right = [-self.fwd.1, self.fwd.0, 0.0];
        let (sp, cp) = self.pitch.sin_cos();
        let (fwd, up) = (sub(mul(f, cp), mul(u, sp)), add(mul(u, cp), mul(f, sp)));
        let (sr, cr) = self.roll.sin_cos();
        [sub(mul(right, cr), mul(up, sr)), fwd, add(mul(up, cr), mul(right, sr))]
    }
}

/// One corner of a face: where it is (right, forward, up from the middle, design units), the way the surface looks
/// there, and its place on the skin.
#[derive(Clone, Copy)]
struct Corner { at: V3, out: V3, skin: (f32, f32) }

pub(super) struct Airframe {
    skin: Texture2D,
    corners: Vec<Corner>,
    faces: Vec<[usize; 4]>,
    /// Each wing's, tailplane's and fin's edge: the two sides of a strip from the body out.
    strips: Vec<Vec<(V3, V3)>>,
    /// The body's middle line and its half-width there.
    spine: Vec<(V3, f32)>,
    prop: f32,
    gleam: f32,
    /// Design units across, and a white spot of the skin.
    size: (f32, f32),
}

impl Airframe {
    pub fn build(f: &Fighter, skin: Texture2D) -> Self {
        let mut a = Self { skin, corners: vec![], faces: vec![], strips: vec![], spine: vec![], prop: f.wing.half_span * PROP,
            gleam: f.gleam, size: f.size };
        let mid = f.size.1 / 2.0;
        // The body: rings along it, a little deeper than it is wide.
        let ys = [0.0, 0.4, 1.2, f.nose_len, f.widest, lerp(f.widest, f.tail_y, 0.35), lerp(f.widest, f.tail_y, 0.7), f.tail_y];
        let rings = ys.map(|y| {
            let r = f.fuselage_half(y).max(0.1);
            a.spine.push(([0.0, mid - y, 0.0], r));
            (0..=12).map(|k| { let (s, c) = (k as f32 / 12.0 * std::f32::consts::TAU).sin_cos(); [r * c, mid - y, r * 1.2 * s] }).collect()
        });
        a.sheet(&rings, None, |p| [p[0], 0.0, p[2]]);
        // The canopy: a bubble half sunk in the body's back.
        let (cy, cl, cw) = f.canopy;
        let back = f.fuselage_half(cy) * 0.8;
        let bubble = [-1.0f32, -0.8, -0.35, 0.2, 0.7, 1.0].map(|u| {
            let r = cw * (1.0 - u * u).max(0.0).sqrt();
            (0..=6).map(|k| { let (s, c) = (k as f32 / 6.0 * std::f32::consts::PI).sin_cos(); [r * c, mid - cy - u * cl, back + r * 1.1 * s] }).collect()
        });
        a.sheet(&bubble, None, |p| [p[0], (p[1] - mid + cy) * 0.3, p[2] - back]);
        // The wings, low on the body and rising to their tips; the tailplane, level.
        a.surface(&f.wing, mid, f.body_half, -0.45 * f.body_half, 0.095);
        a.surface(&f.tailplane, mid, f.tail_half, 0.2 * f.body_half, 0.0);
        // The fin, both its sides, in the wings' plain colour.
        let (y0, y1) = (f.tailplane.root.0 - 1.2, f.tail_y);
        let edge = |h: f32| ([0.0, mid - y0 - h * 2.0, lerp(0.3, f.fin, h)], [0.0, mid - y1 + h * 0.3, lerp(0.1, f.fin, h)]);
        let (foot, top) = (edge(0.0), edge(1.0));
        let plain = (0.25 * f.wing.half_span, mid - lerp(f.wing.root.0, f.wing.root.1, 0.5));
        for side in [-1.0f32, 1.0] { a.sheet(&[vec![foot.0, foot.1], vec![top.0, top.1]], Some(plain), |_| [side, 0.0, 0.0]); }
        a.strips.push(vec![foot, top]);
        a
    }

    /// Lay a sheet of faces over `rows` of points, its corners looking the way that agrees with `out`; painted with the
    /// skin over it, or with one spot of it.
    fn sheet(&mut self, rows: &[Vec<V3>], spot: Option<(f32, f32)>, out: impl Fn(V3) -> V3) {
        let (n, m, first) = (rows.len(), rows[0].len(), self.corners.len());
        for i in 0..n {
            for j in 0..m {
                let at = rows[i][j];
                let (along, over) = (sub(rows[(i + 1).min(n - 1)][j], rows[i.saturating_sub(1)][j]), sub(rows[i][(j + 1).min(m - 1)], rows[i][j.saturating_sub(1)]));
                let look = norm(cross(along, over));
                let want = norm(out(at));
                // where the sheet closes to a point, the way it should look
                let look = if dot(look, look) < 0.5 { want } else if dot(look, want) < 0.0 { mul(look, -1.0) } else { look };
                let (x, y) = spot.unwrap_or((at[0], at[1]));
                self.corners.push(Corner { at, out: look, skin: (0.5 + x / self.size.0, 0.5 - y / self.size.1) });
            }
        }
        for i in 0..n - 1 {
            for j in 0..m - 1 {
                let k = first + i * m + j;
                self.faces.push([k, k + 1, k + m + 1, k + m]);
            }
        }
    }

    /// A wing or tailplane, both sides of the body: a wing's section, thickest a third of the way back.
    fn surface(&mut self, s: &Surface, mid: f32, body: f32, up: f32, rise: f32) {
        let ts = [0.0, 0.2, 0.4, 0.62, 0.8, 0.92, 1.0];
        for side in [-1.0f32, 1.0] {
            let at = |t: f32, back: f32, h: f32| {
                let (le, te) = s.edges(t);
                let x = t * s.half_span;
                [side * x, mid - lerp(le, te, back), up + x * rise + h * (te - le)]
            };
            for (top, k) in [(1.0f32, 0.085), (-1.0, 0.05)] {
                let rows = ts.map(|t| [(0.0, 0.0), (0.08, 0.6), (0.32, 1.0), (0.68, 0.6), (1.0, 0.0)].map(|(back, h)| at(t, back, h * k * top)).to_vec());
                self.sheet(&rows, None, |_| [0.0, 0.0, top]);
            }
            let root = body / s.half_span * 0.9;
            self.strips.push(ts.iter().map(|t| lerp(root, 1.0, *t)).map(|t| (at(t, 0.0, 0.0), at(t, 1.0, 0.0))).collect());
        }
    }

    /// Its shadow, `alpha` dark, its middle at (`x`, `y`), `k` px to a design unit.
    pub fn shadow(&self, x: f32, y: f32, k: f32, att: Attitude, alpha: f32) {
        let axes = att.axes();
        let mut mesh = Ink { v: vec![], i: vec![], white: self.white(), col: with_alpha(BLIP_INK, alpha) };
        self.outline(&mut mesh, |p| place(&axes, p, x, y, k), k, 0.0);
        draw_mesh(&Mesh { vertices: mesh.v, indices: mesh.i, texture: Some(self.skin.clone()) });
    }

    /// The plane, its middle at (`x`, `y`), `k` px to a design unit, its light times `tint`.
    pub fn draw(&self, x: f32, y: f32, k: f32, att: Attitude, tint: BlipColor) {
        let axes = att.axes();
        let white = self.white();
        let mut mesh = Ink { v: Vec::with_capacity(900), i: Vec::with_capacity(1800), white, col: with_alpha(BLIP_INK, tint.a) };
        self.outline(&mut mesh, |p| place(&axes, p, x, y, k), k, INK_W);
        // The corners as they stand now: on the screen, lit, and how brightly the sun glances off them.
        let glance = norm([SUN[0], SUN[1], SUN[2] + 1.0]);
        let now: Vec<(V3, V3, f32, f32)> = self.corners.iter().map(|c| {
            let out = turn(&axes, c.out);
            let lit = 0.46 + 0.7 * dot(out, SUN).max(0.0);
            (place(&axes, c.at, x, y, k), out, lit.min(1.0), dot(out, glance).max(0.0).powi(36) * self.gleam)
        }).collect();
        // Only the faces toward the eye, the nearest last.
        let mut order: Vec<(f32, &[usize; 4])> = self.faces.iter()
            .filter(|f| f.iter().map(|&i| now[i].1[2]).sum::<f32>() > 0.0)
            .map(|f| (f.iter().map(|&i| now[i].0[2]).sum::<f32>(), f)).collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, f) in order {
            let from = mesh.v.len() as u16;
            for &i in f {
                let ((p, _, lit, _), (u, v)) = (now[i], self.corners[i].skin);
                mesh.v.push(Vertex::new(p[0], p[1], 0.0, u, v, BlipColor::new(tint.r * lit, tint.g * lit, tint.b * lit, tint.a)));
            }
            mesh.quad(from);
            if f.iter().any(|&i| now[i].3 > 0.05) {
                let from = mesh.v.len() as u16;
                for &i in f { mesh.v.push(Vertex::new(now[i].0[0], now[i].0[1], 0.0, white.0, white.1, with_alpha(BLIP_WHITE, now[i].3 * tint.a))); }
                mesh.quad(from);
            }
        }
        // The propeller at speed: a faint disc across the nose, a blade's glint sweeping round it. Seen from straight
        // above it would be a line: a plane in level flight carries its nose a little high.
        let hub = [0.0, self.size.1 / 2.0 - 0.6, 0.0];
        let rim = |a: f32, r: f32| { let (s, c) = a.sin_cos(); place(&axes, add(hub, [c * r, s * r * 0.16, s * r]), x, y, k) };
        let from = mesh.v.len() as u16;
        mesh.dot(rim(0.0, 0.0), with_alpha(BLIP_WHITE, 0.10 * tint.a));
        for n in 0..=14 { mesh.dot(rim(n as f32 / 14.0 * std::f32::consts::TAU, self.prop), with_alpha(BLIP_WHITE, 0.34 * tint.a)); }
        for n in 1..15 { mesh.i.extend([from, from + n, from + n + 1]); }
        let blade = blip::now() * 31.0 + x * 0.1;
        for a in [blade, blade + std::f32::consts::PI] {
            mesh.line(rim(0.0, 0.0), rim(a, self.prop), 0.6, with_alpha(BLIP_WHITE, 0.45 * tint.a));
        }
        draw_mesh(&Mesh { vertices: mesh.v, indices: mesh.i, texture: Some(self.skin.clone()) });
    }

    fn white(&self) -> (f32, f32) { (1.0 / self.size.0, 1.0 - 1.0 / self.size.1) }

    /// The plane's outline filled, `wide` px beyond it all round: each surface from its strip, the body along its line.
    fn outline(&self, mesh: &mut Ink, at: impl Fn(V3) -> V3, k: f32, wide: f32) {
        let col = mesh.col;
        for s in &self.strips {
            let pts: Vec<(V3, V3)> = s.iter().map(|&(a, b)| (at(a), at(b))).collect();
            for w in pts.windows(2) { mesh.patch([w[0].0, w[0].1, w[1].1, w[1].0], col); }
            if wide > 0.0 {
                let round: Vec<V3> = pts.iter().map(|p| p.0).chain(pts.iter().rev().map(|p| p.1)).collect();
                for w in round.windows(2) { mesh.line(w[0], w[1], wide, col); }
            }
        }
        let line: Vec<(V3, f32)> = self.spine.iter().map(|&(p, r)| (at(p), r * k + wide)).collect();
        for w in line.windows(2) {
            let ((a, ra), (b, rb)) = (w[0], w[1]);
            let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(0.01);
            let (nx, ny) = ((a[1] - b[1]) / l, (b[0] - a[0]) / l);
            mesh.patch([[a[0] + nx * ra, a[1] + ny * ra, 0.0], [a[0] - nx * ra, a[1] - ny * ra, 0.0], [b[0] - nx * rb, b[1] - ny * rb, 0.0], [b[0] + nx * rb, b[1] + ny * rb, 0.0]], col);
        }
    }
}

/// A direction of the airframe as it looks on the screen.
fn turn(axes: &[V3; 3], p: V3) -> V3 { add(add(mul(axes[0], p[0]), mul(axes[1], p[1])), mul(axes[2], p[2])) }

/// A point of the airframe on the screen, its middle at (`x`, `y`), `k` px to a unit.
fn place(axes: &[V3; 3], p: V3, x: f32, y: f32, k: f32) -> V3 { add(mul(turn(axes, p), k), [x, y, 0.0]) }

/// A plane's picture as it is put together: plain patches take the skin's white spot.
struct Ink { v: Vec<Vertex>, i: Vec<u16>, white: (f32, f32), col: BlipColor }

impl Ink {
    fn dot(&mut self, p: V3, col: BlipColor) { self.v.push(Vertex::new(p[0], p[1], 0.0, self.white.0, self.white.1, col)); }
    fn quad(&mut self, from: u16) { self.i.extend([0, 1, 2, 0, 2, 3].map(|k| from + k)); }
    fn patch(&mut self, pts: [V3; 4], col: BlipColor) {
        let from = self.v.len() as u16;
        for p in pts { self.dot(p, col); }
        self.quad(from);
    }
    /// A line reaching `half` px to each side and past its ends.
    fn line(&mut self, a: V3, b: V3, half: f32, col: BlipColor) {
        let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(0.01);
        let (dx, dy) = ((b[0] - a[0]) / l * half, (b[1] - a[1]) / l * half);
        self.patch([[a[0] - dx - dy, a[1] - dy + dx, 0.0], [a[0] - dx + dy, a[1] - dy - dx, 0.0], [b[0] + dx + dy, b[1] + dy - dx, 0.0], [b[0] + dx - dy, b[1] + dy + dx, 0.0]], col);
    }
}
