//! The aeroplanes as solids: each is built once from its shape, then turned, rolled and pitched afresh in every picture.
//! One sun lights them all and stays where it is, so a plane's light moves over it as it turns, and bare metal flashes
//! when it rolls.

use super::*;
use blip::lit::Light;
use blip::math::lerp;
use blip::vec3::{add, cross, dot, mul, norm, sub, V3};
use macroquad::math::vec4;
use macroquad::models::{draw_mesh, Mesh, Vertex};
use macroquad::texture::FilterMode;

/// Noon over the sea: the sun up on the left, against the way the shadows fall (PLANE_SHADOW_DX / DY), and the water's
/// blue thrown back from below.
const DAYLIGHT: Light = Light {
    way: (-0.36, 0.55, 0.75), key: (1.12, 1.05, 0.92), sky: (0.17, 0.22, 0.31), ground: (0.05, 0.09, 0.13),
    rim: (0.10, 0.14, 0.18), toward: (0.0, 0.0, 0.0, 0.0),
};
/// The ink round a plane, px.
const INK_W: f32 = 1.1;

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

/// A paint: red, green, blue, and how much it shines (0 cloth, 1 glass).
type Paint = [f32; 4];
const SILVER: Paint = [0.68, 0.71, 0.78, 0.75];
const GREEN: Paint = [0.53, 0.59, 0.42, 0.14];
const RED: Paint = [0.84, 0.17, 0.13, 0.66];
const CREAM: Paint = [0.97, 0.94, 0.86, 0.1];
const NAVY: Paint = [0.13, 0.20, 0.42, 0.1];
const COWL: Paint = [0.20, 0.21, 0.25, 0.6];
const GLASS: Paint = [0.22, 0.32, 0.42, 1.0];

/// A lifting surface either side of the middle: its leading and trailing edge at the root and at the tip, px back from
/// the nose, and how much of its outer end is rounded off.
#[derive(Clone, Copy)]
struct Surface { half: f32, root: (f32, f32), tip: (f32, f32), round: f32 }

impl Surface {
    /// Its leading and trailing edge `t` of the way out to the tip.
    fn edges(&self, t: f32) -> (f32, f32) {
        let (le, te) = (lerp(self.root.0, self.tip.0, t), lerp(self.root.1, self.tip.1, t));
        let u = ((t - 1.0 + self.round) / self.round).max(0.0);
        let (mid, half) = ((le + te) / 2.0, (te - le) / 2.0 * (1.0 - u * u).max(0.0).sqrt());
        (mid - half, mid + half)
    }
}

/// A wing's section from its leading edge back: how far, and how much of its full thickness.
const SECTION: [(f32, f32); 5] = [(0.0, 0.0), (0.08, 0.62), (0.32, 1.0), (0.70, 0.55), (1.0, 0.0)];
/// Its thickness above and below, in chords, and how it rises to the tip.
const THICK: (f32, f32) = (0.12, 0.05);
const RISE: f32 = 0.09;

/// An aeroplane from above in game pixels, nose up, y from the nose.
struct Shape {
    size: (f32, f32),
    /// The nose and the body behind it: how far back, and half as wide as it is there.
    nose: Vec<(f32, f32)>,
    body: Vec<(f32, f32)>,
    wing: Surface,
    tail: Surface,
    fin: f32,
    /// The canopy's middle, half its length and half its width.
    canopy: (f32, f32, f32),
    /// Where the engines hang on each wing, in half spans; with none there is one in the nose.
    engines: &'static [f32],
    paints: [Paint; 2],
    star: bool,
}

/// The player's plane: a long nose, straight tapered wings and a bubble canopy, all bare metal.
fn mustang() -> Shape {
    Shape {
        size: (PLAYER_W as f32, PLAYER_H as f32),
        nose: vec![(0.0, 0.3), (0.8, 1.5), (2.4, 2.4), (5.0, 3.1)],
        body: vec![(5.0, 3.1), (11.0, 4.0), (20.0, 4.6), (30.0, 4.2), (44.0, 2.6), (57.0, 1.0)],
        wing: Surface { half: 32.3, root: (18.0, 34.0), tip: (21.5, 28.0), round: 0.10 },
        tail: Surface { half: 12.4, root: (46.5, 55.5), tip: (49.5, 54.0), round: 0.2 },
        fin: 10.0, canopy: (25.0, 5.4, 2.9), engines: &[], paints: [RED, SILVER], star: true,
    }
}

/// The enemy's fighter: a round engine and round wingtips.
fn fighter(paints: [Paint; 2]) -> Shape {
    Shape {
        size: (ENEMY_W as f32, ENEMY_H as f32),
        nose: vec![(0.0, 0.3), (0.5, 3.6), (2.2, 5.0), (8.5, 5.3)],
        body: vec![(8.5, 4.7), (14.0, 4.8), (22.0, 4.2), (36.0, 2.4), (49.0, 0.9)],
        wing: Surface { half: 30.5, root: (13.0, 27.5), tip: (17.5, 25.5), round: 0.38 },
        tail: Surface { half: 12.4, root: (39.0, 48.0), tip: (41.5, 47.0), round: 0.45 },
        fin: 9.5, canopy: (20.5, 5.6, 2.8), engines: &[], paints, star: false,
    }
}

/// The giant that ends level `tier` + 1: one shape, longer and wider each time, with two engines, then four, then six,
/// clear of the guns on its wings.
fn giant(tier: usize) -> Shape {
    let (w, h) = (BOSS_SIZES[tier].0 as f32, BOSS_SIZES[tier].1 as f32);
    let r = 2.6 + 0.032 * w;
    let along = |pts: &[(f32, f32)]| pts.iter().map(|&(y, k)| (y * h, k * r)).collect();
    Shape {
        size: (w, h),
        nose: along(&[(0.0, 0.3), (0.015, 0.62), (0.05, 0.86), (0.10, 0.98)]),
        body: along(&[(0.10, 0.98), (0.22, 1.0), (0.50, 0.98), (0.75, 0.66), (1.0, 0.2)]),
        wing: Surface { half: w / 2.0, root: (0.28 * h, 0.51 * h), tip: (0.355 * h, 0.44 * h), round: 0.2 },
        tail: Surface { half: 0.19 * w, root: (0.82 * h, 0.97 * h), tip: (0.87 * h, 0.95 * h), round: 0.3 },
        fin: 0.15 * h, canopy: (0.17 * h, 0.05 * h, 0.55 * r),
        engines: [&[0.34][..], &[0.21, 0.52], &[0.20, 0.47, 0.73]][tier / 3],
        paints: [GLASS, GREEN], star: false,
    }
}

/// One corner of a face: where it is (right, forward, up from the middle), the way the surface looks there, its paint and
/// its place on the plates (gfx.rs).
#[derive(Clone, Copy)]
struct Corner { at: V3, out: V3, paint: Paint, plate: (f32, f32) }

/// Where the plates begin that a sheet is skinned with: a wing's, a body's, or a plain white spot.
#[derive(Clone, Copy, PartialEq)]
enum Skin { Wing, Body, Plain }

pub(super) struct Airframe {
    plates: Texture2D,
    corners: Vec<Corner>,
    faces: Vec<[u16; 4]>,
    /// Each surface's outline: the two sides of a strip from the body out.
    strips: Vec<Vec<(V3, V3)>>,
    /// Each tube's middle line and its half-width there.
    spines: Vec<Vec<(V3, f32)>>,
    /// The propellers: their middles and how far a blade reaches.
    props: Vec<(V3, f32)>,
    /// Its shadow, softened, and how far that picture reaches from the middle.
    shadow: Texture2D,
    reach: f32,
    mid: f32,
}

impl Airframe {
    /// The player's plane, the enemy's fighter and ace, and the seven giants.
    pub fn fleet(plates: Texture2D) -> (Self, [Self; 2], [Self; 7]) {
        let build = |s: Shape| Self::build(&s, plates.clone());
        (build(mustang()), [build(fighter([COWL, GREEN])), build(fighter([COWL, RED]))], std::array::from_fn(|t| build(giant(t))))
    }

    fn build(s: &Shape, plates: Texture2D) -> Self {
        let mut a = Self { plates, corners: vec![], faces: vec![], strips: vec![], spines: vec![], props: vec![],
            shadow: Texture2D::empty(), reach: s.size.0.max(s.size.1) * 0.6, mid: s.size.1 / 2.0 };
        let [nose, paint] = s.paints;
        let r = s.body[1].1;
        let low = -0.4 * r;
        a.surface(&s.tail, r * 0.3, 0.2 * r, 0.0, paint);
        a.surface(&s.wing, r, low, RISE, paint);
        for side in [-1.0f32, 1.0] {
            // the mark: a red disc ringed in cream on each wing, or the one white star of the player's side
            let layers: &[(f32, Paint, bool)] = if s.star { &[(0.36, NAVY, false), (0.35, CREAM, true)] } else { &[(0.37, CREAM, false), (0.30, RED, false)] };
            if !s.star || side < 0.0 {
                for (k, &(share, paint, star)) in layers.iter().enumerate() {
                    a.mark(&s.wing, side * if s.engines.is_empty() { 0.64 } else { 0.88 }, low, share, 0.5 + 0.25 * k as f32, paint, star);
                }
            }
            for &f in s.engines {
                let (le, te) = s.wing.edges(f);
                let (long, wide) = ((te - le) * 1.15, r * 0.56);
                let pod: Vec<(f32, f32)> = [(0.0, 0.2), (0.02, 0.8), (0.10, 1.0), (0.30, 1.0)].iter().map(|&(y, k)| (le - 0.42 * long + y * long, k * wide)).collect();
                let back: Vec<(f32, f32)> = [(0.30, 0.94), (0.60, 0.86), (1.0, 0.15)].iter().map(|&(y, k)| (le - 0.42 * long + y * long, k * wide)).collect();
                let at = (side * f * s.wing.half, low + f * s.wing.half * RISE + 0.15 * wide);
                a.tube(at, &pod, COWL);
                a.tube(at, &back, paint);
                a.props.push(([at.0, a.mid - pod[0].0, at.1], 2.0 * wide));
            }
        }
        if s.engines.is_empty() { a.props.push(([0.0, a.mid - 1.4, 0.0], 0.28 * s.wing.half)); }
        a.tube((0.0, 0.0), &s.nose, nose);
        a.tube((0.0, 0.0), &s.body, paint);
        // The canopy: a bubble half sunk in the body's back.
        let (cy, cl, cw) = s.canopy;
        let (mid, back) = (a.mid, r * 0.85);
        let bubble = [-1.0f32, -0.85, -0.4, 0.2, 0.75, 1.0].map(|u| {
            let r = cw * (1.0 - u * u).max(0.0).sqrt();
            (0..=6).map(|k| { let (s, c) = (k as f32 / 6.0 * std::f32::consts::PI).sin_cos(); [r * c, mid - cy - u * cl, back + r * 1.1 * s] }).collect()
        });
        a.sheet(&bubble, GLASS, Skin::Plain, |p| [p[0], (p[1] - mid + cy) * 0.3, p[2] - back]);
        // The fin, both its sides, thickest in the middle.
        let (y0, y1) = (s.tail.root.0 - 0.06 * s.size.1, s.body[s.body.len() - 1].0);
        let row = |h: f32, side: f32| {
            let (z, half) = (lerp(0.1 * r, s.fin, h), lerp(0.9, 0.4, h) * r / 4.6);
            vec![[0.0, mid - y0 - h * 0.09 * s.size.1, z], [side * half, mid - lerp(y0, y1, 0.5), z], [0.0, mid - y1 + h * 0.01 * s.size.1, z]]
        };
        for side in [-1.0f32, 1.0] { a.sheet(&[row(0.0, side), row(1.0, side)], paint, Skin::Plain, |_| [side, 0.0, 0.2]); }
        a.strips.push([0.0, 1.0].map(|h| (row(h, 1.0)[0], row(h, 1.0)[2])).to_vec());
        a.shadow = a.silhouette();
        a
    }

    /// Lay a sheet of faces over `rows` of points, its corners looking the way that agrees with `out`.
    fn sheet(&mut self, rows: &[Vec<V3>], paint: Paint, skin: Skin, out: impl Fn(V3) -> V3) {
        let (n, m, first) = (rows.len(), rows[0].len(), self.corners.len());
        for i in 0..n {
            for j in 0..m {
                let at = rows[i][j];
                let (along, over) = (sub(rows[(i + 1).min(n - 1)][j], rows[i.saturating_sub(1)][j]), sub(rows[i][(j + 1).min(m - 1)], rows[i][j.saturating_sub(1)]));
                let (look, want) = (norm(cross(along, over)), norm(out(at)));
                // where the sheet closes to a point, the way it should look
                let look = if dot(look, look) < 0.5 { want } else if dot(look, want) < 0.0 { mul(look, -1.0) } else { look };
                let (u, v) = (i as f32 / (n - 1) as f32, 0.5 * j as f32 / (m - 1) as f32);
                self.corners.push(Corner { at, out: look, paint, plate: match skin { Skin::Wing => (u, v), Skin::Body => (u, 0.5 + v), Skin::Plain => (0.5, 0.2) } });
            }
        }
        for i in 0..n - 1 {
            for j in 0..m - 1 {
                let k = (first + i * m + j) as u16;
                self.faces.push([k, k + 1, k + 1 + m as u16, k + m as u16]);
            }
        }
    }

    /// A body or an engine's pod along `stations` (how far back, half as wide), its middle line `at` right and up.
    fn tube(&mut self, at: (f32, f32), stations: &[(f32, f32)], paint: Paint) {
        const ROUND: usize = 14;
        let mid = self.mid;
        let rings: Vec<Vec<V3>> = stations.iter().map(|&(y, r)| (0..=ROUND).map(|k| {
            let (s, c) = (k as f32 / ROUND as f32 * std::f32::consts::TAU).sin_cos();
            [at.0 + r * c, mid - y, at.1 + r * 1.15 * s]
        }).collect()).collect();
        self.sheet(&rings, paint, Skin::Body, |p| [p[0] - at.0, 0.0, p[2] - at.1]);
        self.spines.push(stations.iter().map(|&(y, r)| ([at.0, mid - y, at.1], r)).collect());
    }

    /// A wing or tailplane, both sides of a body `body` wide, at height `up` and rising to its tips; darker where it meets
    /// the body.
    fn surface(&mut self, s: &Surface, body: f32, up: f32, rise: f32, paint: Paint) {
        let (mid, from) = (self.mid, self.corners.len());
        let ts = [0.0, 0.14, 0.30, 0.48, 0.66, 0.79, 0.88, 0.94, 0.98, 1.0];
        for side in [-1.0f32, 1.0] {
            let at = |t: f32, back: f32, h: f32| {
                let (le, te) = s.edges(t);
                [side * t * s.half, mid - lerp(le, te, back), up + t * s.half * rise + h * (te - le)]
            };
            for (top, k) in [(-1.0f32, THICK.1), (1.0, THICK.0)] {
                let rows = ts.map(|t| SECTION.map(|(back, h)| at(t, back, h * k * top)).to_vec());
                self.sheet(&rows, paint, Skin::Wing, |_| [0.0, 0.0, top]);
            }
            let root = body / s.half * 0.9;
            self.strips.push(ts.iter().map(|&t| lerp(root, 1.0, t)).map(|t| (at(t, 0.0, 0.0), at(t, 1.0, 0.0))).collect());
        }
        for c in &mut self.corners[from..] {
            let shade = lerp(0.8, 1.0, ((c.at[0].abs() - body) / (0.16 * s.half)).clamp(0.0, 1.0));
            for v in &mut c.paint[..3] { *v *= shade; }
        }
    }

    /// A round mark or a star painted on a wing's upper side at `t` of its half span, `share` of the chord across there,
    /// `lift` px clear of the skin.
    #[allow(clippy::too_many_arguments)]
    fn mark(&mut self, s: &Surface, t: f32, up: f32, share: f32, lift: f32, paint: Paint, star: bool) {
        let (le, te) = s.edges(t.abs());
        let (r, x0, y0) = (share * (te - le), t * s.half, lerp(le, te, 0.5));
        let on = |x: f32, y: f32| {
            let (le, te) = s.edges((x / s.half).abs());
            let back = ((y - le) / (te - le)).clamp(0.0, 1.0);
            let k = SECTION.windows(2).find(|w| back <= w[1].0).map_or(0.0, |w| lerp(w[0].1, w[1].1, (back - w[0].0) / (w[1].0 - w[0].0)));
            [x, self.mid - y, up + x.abs() * RISE + k * THICK.0 * (te - le) + lift]
        };
        const N: usize = 20;
        let rim: Vec<V3> = (0..=N).map(|k| {
            let r = if star && k % 4 != 0 { r * [1.0, 0.56, 0.40, 0.56][k % 4] } else { r };
            let (s, c) = (k as f32 / N as f32 * std::f32::consts::TAU).sin_cos();
            on(x0 + r * s, y0 - r * c)
        }).collect();
        self.sheet(&[vec![on(x0, y0); N + 1], rim], paint, Skin::Plain, |_| [0.0, 0.0, 1.0]);
    }

    /// Its outline from above as a soft picture, nose up.
    fn silhouette(&self) -> Texture2D {
        const N: usize = 64;
        let quads: Vec<[V3; 4]> = self.strips.iter().flat_map(|s| s.windows(2).map(|w| [w[0].0, w[0].1, w[1].1, w[1].0])).collect();
        let covers = |x: f32, y: f32| {
            let within = |q: &[V3; 4]| {
                let side = |a: V3, b: V3| (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]);
                let s = [side(q[0], q[1]), side(q[1], q[2]), side(q[2], q[3]), side(q[3], q[0])];
                s.iter().all(|v| *v >= 0.0) || s.iter().all(|v| *v <= 0.0)
            };
            quads.iter().any(within) || self.spines.iter().any(|s| s.windows(2).any(|w| {
                let ((a, ra), (b, rb)) = (w[0], w[1]);
                y <= a[1] && y >= b[1] && (x - a[0]).abs() <= lerp(ra, rb, (a[1] - y) / (a[1] - b[1]).max(0.01))
            }))
        };
        let at = |i: usize| ((i as f32 + 0.5) / N as f32 * 2.0 - 1.0) * self.reach;
        let mut dark: Vec<f32> = (0..N * N).map(|i| if covers(at(i % N), -at(i / N)) { 1.0 } else { 0.0 }).collect();
        for _ in 0..2 {
            for step in [1, N] {
                dark = (0..N * N).map(|i| if i < step || i + step >= N * N { 0.0 } else { (dark[i - step] + 2.0 * dark[i] + dark[i + step]) / 4.0 }).collect();
            }
        }
        let shadow = Texture2D::from_rgba8(N as u16, N as u16, &dark.iter().flat_map(|a| [255, 255, 255, (a * 255.0) as u8]).collect::<Vec<u8>>());
        shadow.set_filter(FilterMode::Linear);
        shadow
    }

    /// Its shadow, `alpha` dark, its middle at (`x`, `y`), `k` times its size.
    pub fn shadow(&self, x: f32, y: f32, k: f32, att: Attitude, alpha: f32) {
        let (w, h) = (2.0 * self.reach * k * att.roll.cos().abs().max(0.12), 2.0 * self.reach * k * att.pitch.cos().abs().max(0.12));
        draw_texture_ex(&self.shadow, x - w / 2.0, y - h / 2.0, with_alpha(BLIP_INK, alpha),
            DrawTextureParams { dest_size: Some(vec2(w, h)), rotation: att.fwd.0.atan2(-att.fwd.1), ..Default::default() });
    }

    /// The plane, its middle at (`x`, `y`), `k` times its size, its light times `tint`.
    pub fn draw(&self, blip: &Blip, x: f32, y: f32, k: f32, att: Attitude, tint: BlipColor) {
        let axes = att.axes();
        let mut mesh = Ink { v: Vec::with_capacity(self.corners.len() + 300), i: Vec::with_capacity(self.faces.len() * 4), deep: -60.0, col: with_alpha(BlipColor::new(0.006, 0.006, 0.02, 1.0), tint.a) };
        self.outline(&mut mesh, |p| place(&axes, p, x, y, k), k);
        let from = mesh.v.len() as u16;
        for c in &self.corners {
            let (p, out) = (place(&axes, c.at, x, y, k), turn(&axes, c.out));
            // (The light is reckoned in its own scale: a paint's colour is squared.)
            let [r, g, b, shine] = c.paint;
            // Bright metal mirrors the sky: light where it leans to the sun's side, the sea's dark on the other.
            let sky = if shine > 0.6 && shine < 1.0 { 0.86 + 0.34 * (0.35 - out[0] - 0.5 * out[1]).clamp(-1.0, 1.0) } else { 1.0 };
            let lit = |v: f32, tint: f32| (v * tint * sky).powi(2).min(1.0);
            let mut v = Vertex::new(p[0], p[1], p[2], c.plate.0, c.plate.1, BlipColor::new(lit(r, tint.r), lit(g, tint.g), lit(b, tint.b), tint.a));
            v.normal = vec4(out[0], -out[1], out[2], shine);
            mesh.v.push(v);
        }
        for f in &self.faces {
            if f.iter().map(|&c| mesh.v[(from + c) as usize].normal.z).sum::<f32>() > 0.0 { mesh.i.extend([0, 1, 2, 0, 2, 3].map(|n| from + f[n])); }
        }
        blip.draw_solid(&self.plates, mesh.v, &mesh.i, &DAYLIGHT);
        // The propellers at speed: a faint disc across each nose, the sun glancing off two sides of it and a blade
        // sweeping round. Seen from straight above it would be a line: a plane in level flight carries its nose a little high.
        let mut mesh = Ink { v: vec![], i: vec![], deep: 0.0, col: BLIP_WHITE };
        for &(hub, long) in &self.props {
            let rim = |a: f32, r: f32| { let (s, c) = a.sin_cos(); place(&axes, add(hub, [c * r, s * r * 0.17, s * r]), x, y, k) };
            let from = mesh.v.len() as u16;
            mesh.dot(rim(0.0, 0.0), with_alpha(BLIP_WHITE, 0.10 * tint.a));
            for n in 0..=16 {
                let a = n as f32 / 16.0 * std::f32::consts::TAU;
                mesh.dot(rim(a, long), with_alpha(BLIP_WHITE, (0.16 + 0.34 * (a - 0.5).cos().powi(6)) * tint.a));
            }
            for n in 1..17 { mesh.i.extend([from, from + n, from + n + 1]); }
            let blade = blip::now() * 31.0 + hub[0];
            for a in [blade, blade + std::f32::consts::PI] { mesh.line(rim(0.0, 0.0), rim(a, long), 0.6, with_alpha(BLIP_WHITE, 0.4 * tint.a)); }
        }
        draw_mesh(&Mesh { vertices: mesh.v, indices: mesh.i, texture: None });
    }

    /// The plane's outline filled, INK_W px beyond it all round: each surface from its strip, each tube along its line.
    fn outline(&self, mesh: &mut Ink, at: impl Fn(V3) -> V3, k: f32) {
        let col = mesh.col;
        for s in &self.strips {
            let pts: Vec<(V3, V3)> = s.iter().map(|&(a, b)| (at(a), at(b))).collect();
            for w in pts.windows(2) { mesh.patch([w[0].0, w[0].1, w[1].1, w[1].0], col); }
            let round: Vec<V3> = pts.iter().map(|p| p.0).chain(pts.iter().rev().map(|p| p.1)).collect();
            for w in round.windows(2) { mesh.line(w[0], w[1], INK_W, col); }
        }
        for s in &self.spines {
            let line: Vec<(V3, f32)> = s.iter().map(|&(p, r)| (at(p), r * k + INK_W)).collect();
            for w in line.windows(2) {
                let ((a, ra), (b, rb)) = (w[0], w[1]);
                let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(0.01);
                let (nx, ny) = ((a[1] - b[1]) / l, (b[0] - a[0]) / l);
                mesh.patch([[a[0] + nx * ra, a[1] + ny * ra, 0.0], [a[0] - nx * ra, a[1] - ny * ra, 0.0], [b[0] - nx * rb, b[1] - ny * rb, 0.0], [b[0] + nx * rb, b[1] + ny * rb, 0.0]], col);
            }
        }
    }
}

/// A direction of the airframe as it looks on the screen.
fn turn(axes: &[V3; 3], p: V3) -> V3 { add(add(mul(axes[0], p[0]), mul(axes[1], p[1])), mul(axes[2], p[2])) }

/// A point of the airframe on the screen, its middle at (`x`, `y`), `k` times its size.
fn place(axes: &[V3; 3], p: V3, x: f32, y: f32, k: f32) -> V3 { add(mul(turn(axes, p), k), [x, y, 0.0]) }

/// Plain patches as they are put together, all `deep` px near.
struct Ink { v: Vec<Vertex>, i: Vec<u16>, deep: f32, col: BlipColor }

impl Ink {
    fn dot(&mut self, p: V3, col: BlipColor) {
        let mut v = Vertex::new(p[0], p[1], self.deep, 0.5, 0.2, col);
        v.normal = vec4(0.0, 0.0, 1.0, 0.0);
        self.v.push(v);
    }
    fn patch(&mut self, pts: [V3; 4], col: BlipColor) {
        let from = self.v.len() as u16;
        for p in pts { self.dot(p, col); }
        self.i.extend([0, 1, 2, 0, 2, 3].map(|k| from + k));
    }
    /// A line reaching `half` px to each side and past its ends.
    fn line(&mut self, a: V3, b: V3, half: f32, col: BlipColor) {
        let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(0.01);
        let (dx, dy) = ((b[0] - a[0]) / l * half, (b[1] - a[1]) / l * half);
        self.patch([[a[0] - dx - dy, a[1] - dy + dx, 0.0], [a[0] - dx + dy, a[1] - dy - dx, 0.0], [b[0] + dx + dy, b[1] + dy - dx, 0.0], [b[0] + dx - dy, b[1] + dy + dx, 0.0]], col);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_gun_of_a_giant_stands_on_its_wing_or_body() {
        for tier in 0..BOSS_SIZES.len() {
            let s = giant(tier);
            for &(across, back) in BOSS_GUNS[tier].iter().chain(BOSS_LASERS[tier]) {
                let (x, y) = (across.abs(), back * s.size.1);
                let (le, te) = s.wing.edges(x);
                assert!((le..te).contains(&y) || x * s.wing.half < s.body[1].1, "level {}: a gun hangs in the air at {across}, {back}", tier + 1);
            }
        }
    }
}
