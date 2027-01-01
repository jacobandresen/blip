//! What every car is made of and seen by: a mesh of panels, each with its finish (paint, chrome, glass, rubber, a lamp),
//! and a shader that lights them point by point and mirrors in them the sky, the scenery going by and the road.
//!
//! A car's own frame, in the road's world units (a metre is about 278): x to the right, y up from the road, z forward from
//! the end nearest the camera.

use crate::road::{XS, YS};
use blip::macroquad::miniquad::{BlendFactor, BlendState, BlendValue, BufferId, BufferLayout, BufferSource, BufferType, BufferUsage, Comparison, CullFace, Equation, FrontFaceOrder,
    PassAction, Pipeline, PipelineParams, RenderingBackend, ShaderMeta, ShaderSource, UniformBlockLayout, UniformDesc, UniformType, UniformsSource, VertexAttribute, VertexFormat};
use blip::macroquad::window::get_internal_gl;
use std::cell::{Cell, OnceCell};
use blip::look::INK;
use blip::vec3::{add, cross, dot, mul, norm, sub, V3};

/// How a panel takes the light. The lamps are lit by what the car does (`Lamps`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Finish { Matt, Paint, Chrome, Glass, Tail, Left, Right, Head, Ink }

/// A panel's colour and finish.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Skin { pub col: [u8; 3], pub finish: Finish }

pub const fn matt(col: [u8; 3]) -> Skin { Skin { col, finish: Finish::Matt } }
pub const fn paint(col: [u8; 3]) -> Skin { Skin { col, finish: Finish::Paint } }
pub const CHROME: Skin = Skin { col: [214, 218, 226], finish: Finish::Chrome };
pub const GLASS: Skin = Skin { col: [26, 34, 38], finish: Finish::Glass };
/// An open car's windscreen: clearer than the windows of a closed one, dark inside.
pub const SCREEN: Skin = Skin { col: [150, 176, 180], finish: Finish::Glass };

/// A corner of a panel: its place, the way the surface faces there, its skin and how far it stands over the panel under it.
#[derive(Clone, Copy, Debug)]
pub struct Corner { pub p: V3, pub n: V3, pub skin: Skin, pub over: f32 }

/// A car's panels, four corners each; the glass apart, as it is drawn last.
#[derive(Clone, Default)]
pub struct Mesh { pub solid: Vec<[Corner; 4]>, pub glass: Vec<[Corner; 4]>, held: Cell<Option<Held>> }

/// The panels as the graphics card holds them, sent once (a near car's 3000 worked out anew every frame took a processor four times slower
/// than a desktop's from 43 frames a second to 30): where, room for how many, and whether they are the mesh's present ones.
#[derive(Clone, Copy)]
struct Held { points: BufferId, room: usize, fresh: bool }

/// A corner there: its place and how far it stands over the panel under it, the way it faces and its finish, its colour.
#[repr(C)]
struct Point { at: [f32; 4], facing: [f32; 4], col: [u8; 4] }

impl Mesh {
    /// Other panels in place of these.
    pub fn remake(&mut self, with: Self) {
        (self.solid, self.glass) = (with.solid, with.glass);
        if let Some(h) = self.held.get_mut() { h.fresh = false; }
    }

    fn held(&self, ctx: &mut dyn RenderingBackend) -> BufferId {
        let panels = self.solid.len() + self.glass.len();
        let old = self.held.get();
        if let Some(h) = old.filter(|h| h.fresh) { return h.points; }
        let points: Vec<Point> = self.solid.iter().chain(&self.glass).flat_map(|q| {
            // Wound one way as seen from the side it faces: its back is not drawn.
            let back = dot(cross(sub(q[2].p, q[0].p), sub(q[3].p, q[1].p)), add(q[0].n, q[2].n)) < 0.0;
            (if back { [0, 3, 2, 1] } else { [0, 1, 2, 3] }).map(|k| {
                let Corner { p, n, skin, over } = q[k];
                let seen = if skin.finish != Finish::Glass { 255 } else if skin == SCREEN { 26 } else { 107 };
                Point { at: [p[0], p[1], p[2], over], facing: [n[0], n[1], n[2], f32::from(skin.finish as u8)], col: [skin.col[0], skin.col[1], skin.col[2], seen] }
            })
        }).collect();
        let held = match old.filter(|h| h.room >= panels) {
            Some(h) => h,
            None => {
                if let Some(h) = old { ctx.delete_buffer(h.points); }
                // (One that is remade may grow a little.)
                let room = if old.is_some() { panels * 5 / 4 } else { panels };
                Held { points: ctx.new_buffer(BufferType::VertexBuffer, if old.is_some() { BufferUsage::Dynamic } else { BufferUsage::Immutable }, BufferSource::empty::<Point>(room * 4)), room, fresh: true }
            }
        };
        ctx.buffer_update(held.points, BufferSource::slice(&points));
        self.held.set(Some(Held { fresh: true, ..held }));
        held.points
    }

    pub fn panel(&mut self, q: [Corner; 4]) { if q[0].skin.finish == Finish::Glass { self.glass.push(q) } else { self.solid.push(q) } }

    /// A flat polygon, its corners in order round it, facing `n`.
    pub fn flat(&mut self, pts: &[V3], n: V3, skin: Skin, over: f32) {
        let n = norm(n);
        let c = |p: V3| Corner { p, n, skin, over };
        for k in (1..pts.len().saturating_sub(1)).step_by(2) { self.panel([c(pts[0]), c(pts[k]), c(pts[k + 1]), c(pts[(k + 2).min(pts.len() - 1)])]); }
    }

    /// A curved skin through a grid of points (rows of one length; `round`: each row's end meets its start), facing away from
    /// `inside(row, point)`, each panel in the skin `of(row, column)` gives (none: a hole).
    pub fn skin(&mut self, grid: &[Vec<V3>], round: bool, inside: impl Fn(usize, V3) -> V3, over: f32, of: impl Fn(usize, usize) -> Option<Skin>) {
        let (rows, cols) = (grid.len(), grid[0].len());
        let step = |j: usize, d: isize| if round { (j as isize + d).rem_euclid(cols as isize) as usize } else { (j as isize + d).clamp(0, cols as isize - 1) as usize };
        let mut normals: Vec<Vec<V3>> = (0..rows).map(|i| (0..cols).map(|j| {
            // The slopes to the neighbours each way; at a point several share (a pole), those of the row beside it.
            let at = |i: usize| sub(grid[i][step(j, 1)], grid[i][step(j, -1)]);
            let across = at(i);
            let across = if dot(across, across) < 1.0 { at(if i == 0 { 1 } else { i - 1 }) } else { across };
            norm(cross(sub(grid[(i + 1).min(rows - 1)][j], grid[i.saturating_sub(1)][j]), across))
        }).collect()).collect();
        // The whole grid winds one way: outward is the side most of it agrees on.
        let out: f32 = (0..rows).flat_map(|i| (0..cols).map(move |j| (i, j))).map(|(i, j)| dot(normals[i][j], norm(sub(grid[i][j], inside(i, grid[i][j]))))).sum();
        if out < 0.0 { for n in normals.iter_mut().flatten() { *n = mul(*n, -1.0); } }
        for i in 0..rows - 1 {
            for j in 0..if round { cols } else { cols - 1 } {
                let Some(skin) = of(i, j) else { continue };
                let k = step(j, 1);
                self.panel([(i, j), (i + 1, j), (i + 1, k), (i, k)].map(|(i, j)| Corner { p: grid[i][j], n: normals[i][j], skin, over }));
            }
        }
    }

    /// A box between two corners.
    pub fn block(&mut self, a: V3, b: V3, skin: Skin) {
        for axis in 0..3 {
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            for (side, at) in [(-1.0, a), (1.0, b)] {
                let mut n = [0.0; 3];
                n[axis] = side;
                let corner = |s: f32, t: f32| { let mut p = at; p[u] = a[u] + (b[u] - a[u]) * s; p[v] = a[v] + (b[v] - a[v]) * t; p };
                self.flat(&[corner(0.0, 0.0), corner(1.0, 0.0), corner(1.0, 1.0), corner(0.0, 1.0)], n, skin, 0.0);
            }
        }
    }

    /// A shape turned about the axis through `c` along `way`: `profile` is (how far along, radius), a skin for each stretch of it.
    pub fn turned(&mut self, c: V3, way: V3, sides: usize, profile: &[(f32, f32)], over: f32, of: impl Fn(usize) -> Skin) {
        let w = norm(way);
        let u = norm(cross(w, if w[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }));
        let v = cross(w, u);
        let grid: Vec<Vec<V3>> = profile.iter().map(|&(d, r)| (0..sides).map(|k| {
            let (s, co) = (k as f32 / sides as f32 * std::f32::consts::TAU).sin_cos();
            add(add(c, mul(w, d)), add(mul(u, co * r), mul(v, s * r)))
        }).collect()).collect();
        let back = profile.iter().map(|p| p.0).fold(f32::MAX, f32::min) - 4.0;
        self.skin(&grid, true, |_, _| add(c, mul(w, back)), over, |i, _| Some(of(i)));
    }

    /// A body through ellipses along `path`: each its middle and how far it reaches across and, square to that, up.
    pub fn loft(&mut self, path: &[(V3, f32, f32)], sides: usize, over: f32, of: impl Fn(usize, usize) -> Option<Skin>) {
        let up = if norm(sub(path[path.len() - 1].0, path[0].0))[1].abs() > 0.9 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
        let grid: Vec<Vec<V3>> = path.iter().enumerate().map(|(i, &(p, rx, ry))| {
            let along = norm(sub(path[(i + 1).min(path.len() - 1)].0, path[i.saturating_sub(1)].0));
            let side = norm(cross(up, along));
            let rise = cross(along, side);
            (0..sides).map(|k| {
                let (s, c) = (k as f32 / sides as f32 * std::f32::consts::TAU).sin_cos();
                add(p, add(mul(side, c * rx), mul(rise, s * ry)))
            }).collect()
        }).collect();
        self.skin(&grid, true, |i, _| path[i].0, over, of);
    }

    /// A bar bent along `path`, `rx` thick across it and `ry` up and down.
    pub fn tube(&mut self, path: &[V3], (rx, ry): (f32, f32), sides: usize, skin: Skin) {
        self.loft(&path.iter().map(|&p| (p, rx, ry)).collect::<Vec<_>>(), sides, 0.0, |_, _| Some(skin));
    }

    /// An egg round `c`, `r` its half sizes.
    pub fn egg(&mut self, c: V3, r: V3, (rows, sides): (usize, usize), skin: Skin) {
        let path: Vec<_> = (0..=rows).map(|k| { let (s, co) = (k as f32 / rows as f32 * std::f32::consts::PI).sin_cos(); (add(c, [0.0, -co * r[1], 0.0]), s * r[0], s * r[2]) }).collect();
        self.loft(&path, sides, 0.0, |_, _| Some(skin));
    }

    /// A ribbon along `p`, tapering to a third, that turns its face to the `eye`: a lock of hair, a scarf.
    pub fn ribbon(&mut self, p: &[V3], wide: f32, eye: V3, over: f32, of: impl Fn(usize) -> Skin) {
        let n = p.len() - 1;
        let edge = |j: usize| {
            let to = norm(sub(eye, p[j]));
            let half = wide * (0.5 - 0.33 * (j as f32 / n as f32).powi(2));
            (mul(norm(cross(sub(p[(j + 1).min(n)], p[j.saturating_sub(1)]), to)), half), to)
        };
        for j in 0..n {
            let ((a, na), (b, nb)) = (edge(j), edge(j + 1));
            let c = |p: V3, n: V3, j: usize| Corner { p, n, skin: of(j), over };
            self.panel([c(sub(p[j], a), na, j), c(add(p[j], a), na, j), c(add(p[j + 1], b), nb, j + 1), c(sub(p[j + 1], b), nb, j + 1)]);
        }
    }

    /// Another mesh's panels as well, `dz` farther forward.
    pub fn join(&mut self, other: Self, dz: f32) {
        let moved = |mut q: [Corner; 4]| -> [Corner; 4] { for c in &mut q { c.p[2] += dz; } q };
        self.solid.extend(other.solid.into_iter().map(moved));
        self.glass.extend(other.glass.into_iter().map(moved));
    }

    /// A round lamp of radius `r` facing `way`: its bulging glass in a chrome rim.
    pub fn lamp(&mut self, c: V3, way: V3, r: f32, sides: usize, glass: Skin) {
        self.turned(c, way, sides, &[(-10.0, r * 1.24), (3.0, r * 1.2), (6.0, r * 1.08), (2.0, r)], 0.0, |_| CHROME);
        self.turned(c, way, sides, &[(2.0, r), (6.0, r * 0.82), (9.0, r * 0.5), (10.5, 0.0)], 1.0, |_| glass);
    }
}

/// The curve through `pts` (Catmull-Rom), `n` steps between each two.
pub fn curve(pts: &[(f32, f32)], n: usize) -> Vec<(f32, f32)> {
    let at = |i: isize| pts[i.clamp(0, pts.len() as isize - 1) as usize];
    let mut out: Vec<(f32, f32)> = (0..(pts.len() - 1) * n).map(|k| {
        let (i, t) = ((k / n) as isize, (k % n) as f32 / n as f32);
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        let f = |a: f32, b: f32, c: f32, d: f32| b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)));
        (f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1))
    }).collect();
    out.push(pts[pts.len() - 1]);
    out
}

/// The lens every car is seen through, and how far down it looks at one beside the roadster: see roadster.rs.
pub const FOCAL: f32 = 1100.0;

/// How a car is seen: the picture's point straight ahead of the eye, how far off the car's near end is, how far to the
/// right of the eye the car stands and how far under it the road.
#[derive(Clone, Copy)]
pub struct Lens { pub ahead: (f32, f32), pub back: f32, pub aside: f32, pub up: f32 }

impl Lens {
    /// A point of the car's frame on the picture, with its distance.
    pub fn at(&self, p: V3) -> (f32, f32, f32) {
        let zc = (p[2] + self.back).max(10.0);
        (self.ahead.0 + FOCAL * (self.aside + p[0]) / zc, self.ahead.1 + FOCAL * (YS / XS) * (self.up - p[1]) / zc, zc)
    }
    /// Where the eye is, in the car's frame.
    pub fn eye(&self) -> V3 { [-self.aside, self.up, -self.back] }
}

/// The light of the day a car is lit by and mirrors (0 to 255): the sun, the sky overhead and at the horizon, the road, the
/// land beside it; how far the car has come (the scenery it mirrors goes by with it), the haze between it and the eye.
#[derive(Clone, Copy)]
pub struct Day { pub sun: V3, pub sky: V3, pub horizon: V3, pub road: V3, pub land: V3, pub travel: f32, pub haze: [f32; 4] }

/// How brightly a car's lamps shine: the tail's, the left and right indicators, the head's.
#[derive(Clone, Copy, Default)]
pub struct Lamps { pub tail: f32, pub left: f32, pub right: f32, pub head: f32 }

/// The sun, high, to the right and a little behind (the scenery's shadows fall left and away, draw.rs).
pub const SUN: V3 = [0.42, 0.86, -0.2];

/// What a shader is told of a car and of a part of it, four numbers at a time and all in one go (`told` lays it out): the canvas's two rows, the
/// part's three, the haze, the lamps, the dust, the eye and the car's place across, the picture's middle and lens, the light.
const TOLD: &str = r"
uniform vec4 Told[16];
#define Haze Told[5]
#define Lamps Told[6]
#define Dust Told[7]
#define Eye Told[8]
#define Ahead Told[9].xy
#define Focal Told[9].zw
#define Way Told[10].xyz
#define Slot Told[10].w
#define Sun Told[11].xyz
#define Line Told[11].w
#define Sky Told[12].xyz
#define Travel Told[12].w
#define Horizon Told[13].xyz
#define Road Told[14].xyz
#define Land Told[15].xyz
";

const VERTEX: &str = r"
attribute vec4 at;
attribute vec4 facing;
attribute vec4 col;
varying highp vec2 spot;
varying highp vec2 place;
varying lowp vec4 tint;
varying mediump vec4 way;
varying mediump float laid;
void main() {
    vec4 h = vec4(at.xyz, 1.0);
    vec3 p = vec3(dot(Told[2], h), dot(Told[3], h), dot(Told[4], h));
    vec3 n = vec3(dot(Told[2].xyz, facing.xyz), dot(Told[3].xyz, facing.xyz), dot(Told[4].xyz, facing.xyz));
    spot = Ahead + Focal * vec2(Eye.x + p.x, Eye.y - p.y) / max(p.z + Eye.z, 10.0);
    place = vec2(p.y, Eye.w + p.x);
    laid = at.w;
    float near = 1.0 - clamp((p.z + 500.0 - at.w) / DEEP, 0.0, 1.0);
    // Dust caked on, thickest low down; none on glass or hair.
    float dirt = facing.w == 3.0 || facing.w == 8.0 ? 0.0 : Dust.w * (0.2 + 0.5 * clamp(1.0 - (p.y - 40.0) / 220.0, 0.0, 1.0));
    tint = vec4(mix(col.rgb / 255.0, Dust.rgb * 0.9, dirt), col.a / 255.0);
    way = vec4(n, facing.w + dirt * 0.9);
    bool gone = false;
    if (Line > 0.0) {
        // The line round it all: the same shape a little larger, behind everything of the car's.
        spot += Line * vec2(n.x, -n.y) / max(length(n.xy), 0.3);
        near = 0.0;
        tint = vec4(INK, 1.0);
        way.w = 8.0;
        gone = at.w != 0.0 || facing.w == 8.0;
    }
    vec4 s = vec4(spot, 0.0, 1.0);
    gl_Position = gone ? vec4(2.0, 2.0, 2.0, 1.0) : vec4(dot(Told[0], s), dot(Told[1], s), 1.0 - 2.0 * (Slot + 0.01 + 0.98 * near) / CARS, 1.0);
}
";

// Light adds up in its own scale, so colours are squared, lit and rooted. `place` is the point's height over the road and
// its distance from the road's middle; `way.w` the finish, its fraction how dirty it is.
const FRAGMENT: &str = r"
varying highp vec2 spot;
varying highp vec2 place;
varying lowp vec4 tint;
varying mediump vec4 way;
varying mediump float laid;

float dice(vec2 p) { return fract(sin(dot(p, vec2(12.71, 31.17))) * 4375.85); }
float cloud(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(dice(i), dice(i + vec2(1.0, 0.0)), f.x), mix(dice(i + vec2(0.0, 1.0)), dice(i + vec2(1.0, 1.0)), f.x), f.y);
}
// What lies the way r from the car: the sky and its clouds, trees and houses going by at the sides, the road and the land.
vec3 around(vec3 r, float soft) {
    vec3 sky = mix(Horizon, Sky, pow(clamp(r.y * 1.15, 0.0, 1.0), 0.6));
    vec2 q = r.xz / (max(r.y, 0.0) + 0.22);
    float puff = cloud(q * 1.6 + 3.1) * 0.62 + cloud(q * 3.7) * 0.38;
    sky = mix(sky, vec3(1.0, 0.99, 0.96), smoothstep(0.50, 0.78, puff) * 0.75 * smoothstep(0.03, 0.25, r.y));
    float side = abs(r.x);
    float by = r.z / max(side, 0.25) * 2.2 + Travel * 0.0009 + sign(r.x) * 17.0;
    float tall = (cloud(vec2(by, 1.5)) * 0.65 + cloud(vec2(by * 3.1, 7.5)) * 0.35) * 0.46 * smoothstep(0.1, 0.7, side) + 0.035;
    vec3 trees = Land * (0.22 + 0.34 * cloud(vec2(by * 5.0, r.y * 14.0)));
    sky = mix(trees, sky, smoothstep(tall - 0.02 - soft, tall + 0.02 + soft, r.y));
    float t = place.x / max(-r.y, 0.03);
    float x = place.y + r.x * t;
    vec3 floor_ = mix(Road * (0.62 + 0.2 * smoothstep(0.0, 900.0, t)), Land * 0.55, smoothstep(1950.0, 2250.0 + 900.0 * soft, abs(x)));
    return mix(floor_, sky, smoothstep(-0.02 - soft, 0.012 + soft, r.y));
}
void main() {
    float kind = floor(way.w + 0.001);
    float dirt = fract(way.w + 0.001);
    vec3 n = normalize(way.xyz);
    vec3 v = -normalize(vec3((spot - Ahead) / Focal * vec2(1.0, -1.0), 1.0));
    // (Rounding takes it past 1, where pow(1 - nv) is no number and the spot black.)
    float nv = min(dot(n, v), 1.0);
    // (A line laid on a panel seen edge on is thinner than a texel and would break up into dots.)
    if (laid > 0.0 && nv < 0.16) discard;
    if (nv < 0.0) { n = normalize(n - 1.02 * nv * v); nv = 0.02; }
    vec3 own = tint.rgb * tint.rgb;
    float turn = max(dot(n, Way), 0.0);
    // Near the road less sky reaches it, under it next to none.
    float open = 0.35 + 0.65 * smoothstep(10.0, 190.0, place.x + 90.0 * n.y);
    vec3 light = Sun * turn * 1.12 + mix(Road * 0.30, mix(Horizon, Sky, 0.55) * 0.62, 0.5 + 0.5 * n.y) * open;
    vec3 c = own * light;
    float a = tint.a;
    vec3 r = reflect(-v, n);
    float glance = max(dot(r, Way), 0.0);
    float skim = pow(1.0 - nv, 5.0);
    if (kind < 0.5) {
        c += Sun * pow(glance, 14.0) * 0.05;
    } else if (kind < 1.5) {
        // Paint: its flakes spread the sun wide, the clear coat over them mirrors the world, more the flatter it is seen.
        float coat = (0.05 + 0.80 * skim) * (1.0 - dirt);
        c += own * Sun * pow(glance, 5.0) * 0.55 * (1.0 - dirt);
        c = c * (1.0 - coat) + around(r, 0.03) * coat * (0.55 + 0.45 * open);
        c += Sun * (pow(glance, 420.0) * 3.2 + pow(glance, 46.0) * 0.16) * (1.0 - dirt);
    } else if (kind < 2.5) {
        vec3 seen = around(r, 0.012);
        c = mix(seen * seen * 0.35 + seen * 0.72, own * light, dirt * 0.8) * (0.55 + 0.45 * open) + Sun * (pow(glance, 260.0) * 3.0 + pow(glance, 30.0) * 0.12) * (1.0 - dirt);
    } else if (kind < 3.5) {
        float coat = 0.07 + 0.85 * skim;
        vec3 seen = around(r, 0.01) * coat + Sun * pow(glance, 500.0) * 3.0;
        a = a + coat * (1.0 - a);
        c = (own * light * tint.a + seen) / max(a, 0.05);
    } else if (kind > 7.5) {
        gl_FragColor = vec4(mix(tint.rgb, Haze.rgb, Haze.a), a);
        return;
    } else {
        // A lamp: its ribbed glass by day, and its own light.
        float lit = kind < 4.5 ? Lamps.x : kind < 5.5 ? Lamps.y : kind < 6.5 ? Lamps.z : Lamps.w;
        float rib = 0.86 + 0.14 * sin(spot.x * 2.6);
        float coat = 0.07 + 0.6 * skim;
        c = own * light * 0.8 * rib * (1.0 - coat) + around(r, 0.02) * coat + Sun * pow(glance, 300.0) * 1.5;
        c += (own * 2.4 + vec3(0.10)) * lit * (0.55 + 0.45 * nv);
    }
    c = c * (1.0 + 0.10 * c) / (0.92 + 0.34 * c);
    c = mix(sqrt(clamp(c, 0.0, 1.0)), Haze.rgb, Haze.a);
    gl_FragColor = vec4(c, a);
}
";

/// How many cars a picture has room for before each other in its depth, and how deep each is, in units.
const CARS: u32 = 24;
const DEEP: f32 = 2600.0;

/// The pipeline, and the order in which panels' corners make triangles (the same for all: a mesh has at most MOST).
struct Works { pipeline: Pipeline, triangles: BufferId }
const MOST: u16 = 16_000;

thread_local! {
    static WORKS: OnceCell<Option<Works>> = const { OnceCell::new() };
    static DRAWN: Cell<u32> = const { Cell::new(0) };
}

/// A new picture: none of its depth is taken.
pub fn cleared() { DRAWN.set(0); }

fn works(ctx: &mut dyn RenderingBackend) -> Option<Works> {
    let head = format!("#version 100\nprecision highp float;\n#define DEEP {DEEP:.1}\n#define CARS {CARS}.0\n#define INK vec3({:.3}, {:.3}, {:.3})\n{TOLD}", f32::from(INK[0]) / 255.0, f32::from(INK[1]) / 255.0, f32::from(INK[2]) / 255.0);
    let (vertex, fragment) = (format!("{head}{VERTEX}"), format!("{head}{FRAGMENT}"));
    let shader = ctx.new_shader(ShaderSource::Glsl { vertex: &vertex, fragment: &fragment },
        ShaderMeta { images: Vec::new(), uniforms: UniformBlockLayout { uniforms: vec![UniformDesc::new("Told", UniformType::Float4).array(16)] } }).ok()?;
    let over = BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::OneMinusValue(BlendValue::SourceAlpha));
    let pipeline = ctx.new_pipeline(&[BufferLayout::default()],
        &[VertexAttribute::new("at", VertexFormat::Float4), VertexAttribute::new("facing", VertexFormat::Float4), VertexAttribute::new("col", VertexFormat::Byte4)], shader,
        PipelineParams { color_blend: Some(over), depth_test: Comparison::LessOrEqual, depth_write: true, cull_face: CullFace::Back, front_face_order: FrontFaceOrder::Clockwise, ..Default::default() });
    let order: Vec<u16> = (0..MOST).flat_map(|k| [0, 1, 2, 0, 2, 3].map(|c| k * 4 + c)).collect();
    Some(Works { pipeline, triangles: ctx.new_buffer(BufferType::IndexBuffer, BufferUsage::Immutable, BufferSource::slice(&order)) })
}

/// How a mesh stands in the car's own frame: where its axes point and where its middle is.
#[derive(Clone, Copy)]
pub struct Pose { pub axes: [V3; 3], pub at: V3 }

impl Pose {
    pub const REST: Self = Self { axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], at: [0.0; 3] };
    /// Then turned by `a` about the axis `k` through `c`: 0 tips it forward, 1 heads it to the right, 2 leans it to the left.
    pub fn turned(self, k: usize, a: f32, c: V3) -> Self {
        let (s, co) = a.sin_cos();
        let (i, j) = ((k + 1) % 3, (k + 2) % 3);
        let spin = |mut v: V3| { (v[i], v[j]) = (v[i] * co - v[j] * s, v[i] * s + v[j] * co); v };
        Self { axes: self.axes.map(spin), at: add(c, spin(sub(self.at, c))) }
    }
    pub fn moved(self, d: V3) -> Self { Self { at: add(self.at, d), ..self } }
    /// Standing so in something that itself stands as `outer` does.
    pub fn within(&self, outer: &Self) -> Self { Self { axes: self.axes.map(|a| outer.turn(a)), at: outer.point(self.at) } }
    pub fn turn(&self, n: V3) -> V3 { std::array::from_fn(|k| self.axes[0][k] * n[0] + self.axes[1][k] * n[1] + self.axes[2][k] * n[2]) }
    pub fn point(&self, p: V3) -> V3 { add(self.at, self.turn(p)) }
    /// A place of the car's frame as the mesh has it.
    pub fn home(&self, p: V3) -> V3 { let d = sub(p, self.at); self.axes.map(|a| dot(a, d)) }
}

/// Draw `meshes` as one car seen through `lens`, each posed in its own way, its middle `x` units from the road's. `dust` is the dirt
/// caked on it (0 to 1) and its colour, `ink` the width of the line round it. What it is drawn over it hides, and its own nearer
/// panels hide the farther, by their depth.
pub fn draw(meshes: &[(&Mesh, Pose)], lens: &Lens, x: f32, day: &Day, lamps: Lamps, dust: (f32, [u8; 3]), ink: f32) {
    if blip::unseen() { return; }
    let slot = DRAWN.replace((DRAWN.get() + 1).min(CARS - 1)) as f32;
    // SAFETY: the context lives as long as the window, and nothing else holds it here.
    let mut gl = unsafe { get_internal_gl() };
    // What is drawn so far lies under it.
    gl.flush();
    let (view, pass) = (gl.quad_gl.get_projection_matrix(), gl.quad_gl.get_active_render_pass());
    let ctx = gl.quad_context;
    let light = |c: V3, w: f32| { let c = c.map(|v| (v / 255.0).powi(2)); [c[0], c[1], c[2], w] };
    let row = |p: &Pose, k: usize| [p.axes[0][k], p.axes[1][k], p.axes[2][k], p.at[k]];
    let way = norm(SUN);
    let told = |p: &Pose, line: f32| -> [[f32; 4]; 16] { [
        view.row(0).to_array(), view.row(1).to_array(), row(p, 0), row(p, 1), row(p, 2), day.haze, [lamps.tail, lamps.left, lamps.right, lamps.head],
        [f32::from(dust.1[0]) / 255.0, f32::from(dust.1[1]) / 255.0, f32::from(dust.1[2]) / 255.0, dust.0], [lens.aside, lens.up, lens.back, x],
        [lens.ahead.0, lens.ahead.1, FOCAL, FOCAL * YS / XS], [way[0], way[1], way[2], slot], light(day.sun, line), light(day.sky, day.travel), light(day.horizon, 0.0),
        light(day.road, 0.0), light(day.land, 0.0),
    ] };
    WORKS.with(|w| {
        let Some(works) = w.get_or_init(|| works(ctx)) else { return };
        let held: Vec<BufferId> = meshes.iter().map(|m| m.0.held(ctx)).collect();
        match pass { Some(_) => ctx.begin_pass(pass, PassAction::Nothing), None => ctx.begin_default_pass(PassAction::Nothing) }
        ctx.apply_pipeline(&works.pipeline);
        // The glass last, over all the rest.
        for glass in [false, true] {
            for ((mesh, pose), points) in meshes.iter().zip(&held) {
                let (from, count) = if glass { (mesh.solid.len(), mesh.glass.len()) } else { (0, mesh.solid.len()) };
                if count == 0 { continue; }
                ctx.apply_bindings_from_slice(&[*points], works.triangles, &[]);
                for line in [0.0, ink].iter().take(if glass || ink == 0.0 { 1 } else { 2 }) {
                    ctx.apply_uniforms(UniformsSource::table(&told(pose, *line)));
                    ctx.draw(from as i32 * 6, count as i32 * 6, 1);
                }
            }
        }
        ctx.end_render_pass();
    });
}
