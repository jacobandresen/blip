//! What every car is made of and seen by: a mesh of panels, each with its finish (paint, chrome, glass, rubber, a lamp),
//! and a shader that lights them point by point and mirrors in them the sky, the scenery going by and the road.
//!
//! A car's own frame, in the road's world units (a metre is about 278): x to the right, y up from the road, z forward from
//! the end nearest the camera.

use crate::road::{XS, YS};
use blip::macroquad::material::{gl_use_default_material, gl_use_material, load_material, Material, MaterialParams};
use blip::macroquad::math::vec4;
use blip::macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Comparison, Equation, PipelineParams, ShaderSource, UniformDesc, UniformType};
use blip::macroquad::models::Vertex;
use blip::macroquad::prelude::{Color, DrawMode};
use blip::macroquad::window::get_internal_gl;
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
pub struct Mesh { pub solid: Vec<[Corner; 4]>, pub glass: Vec<[Corner; 4]> }

impl Mesh {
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

const VERTEX: &str = r"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;
varying highp vec2 spot;
varying highp vec2 place;
varying lowp vec4 tint;
varying mediump vec4 way;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position.xy, 0.0, 1.0);
    gl_Position.z = position.z;
    spot = position.xy;
    place = texcoord;
    tint = color0 / 255.0;
    way = normal;
}
";

// Light adds up in its own scale, so colours are squared, lit and rooted. `place` is the point's height over the road and
// its distance from the road's middle; `way.w` the finish, its fraction how dirty it is.
const FRAGMENT: &str = r"#version 100
precision highp float;
varying highp vec2 spot;
varying highp vec2 place;
varying lowp vec4 tint;
varying mediump vec4 way;
uniform vec2 Ahead;
uniform vec2 Focal;
uniform vec3 Way;
uniform vec3 Sun;
uniform vec3 Sky;
uniform vec3 Horizon;
uniform vec3 Road;
uniform vec3 Land;
uniform vec4 Haze;
uniform vec4 Lamps;
uniform float Travel;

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

thread_local! {
    static SHADER: std::cell::OnceCell<Option<Material>> = const { std::cell::OnceCell::new() };
    static DRAWN: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// A new picture: none of its depth is taken.
pub fn cleared() { DRAWN.set(0); }

fn shader() -> Option<Material> {
    let kind = |n: &str| match n { "Ahead" | "Focal" => UniformType::Float2, "Haze" | "Lamps" => UniformType::Float4, "Travel" => UniformType::Float1, _ => UniformType::Float3 };
    let uniforms = ["Ahead", "Focal", "Way", "Sun", "Sky", "Horizon", "Road", "Land", "Haze", "Lamps", "Travel"].into_iter().map(|n| UniformDesc::new(n, kind(n))).collect();
    let over = BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::OneMinusValue(BlendValue::SourceAlpha));
    load_material(ShaderSource::Glsl { vertex: VERTEX, fragment: FRAGMENT },
        MaterialParams { uniforms, pipeline_params: PipelineParams { color_blend: Some(over), depth_test: Comparison::LessOrEqual, depth_write: true, ..Default::default() }, ..Default::default() }).ok()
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
/// panels hide the farther: by their depth on a fine canvas, and by their order everywhere.
pub fn draw(meshes: &[(&Mesh, Pose)], lens: &Lens, x: f32, day: &Day, lamps: Lamps, dust: (f32, [u8; 3]), ink: f32) {
    if blip::unseen() { return; }
    let n = DRAWN.replace((DRAWN.get() + 1).min(CARS - 1)) as f32;
    let eye = lens.eye();
    // Panels turned at least this far from the eye may lie on the car's outline.
    const EDGE: f32 = 0.3;
    let depth = |near: f32| 1.0 - 2.0 * (n + 0.01 + 0.98 * near) / CARS as f32;
    let vertex = |c: &Corner, pose: &Pose| -> (Vertex, f32, f32) {
        let (p, way) = (pose.point(c.p), pose.turn(c.n));
        let (sx, sy, zc) = lens.at(p);
        let near = 1.0 - ((zc - lens.back + 500.0 - c.over) / DEEP).clamp(0.0, 1.0);
        let low = (1.0 - (p[1] - 40.0) / 220.0).clamp(0.0, 1.0);
        let glass = c.skin.finish == Finish::Glass;
        let dirt = if glass { 0.0 } else { dust.0 * (0.2 + 0.5 * low) };
        let col: [f32; 3] = std::array::from_fn(|i| (f32::from(c.skin.col[i]) + (f32::from(dust.1[i]) * 0.9 - f32::from(c.skin.col[i])) * dirt) / 255.0);
        let mut v = Vertex::new(sx, sy, depth(near), p[1], x + p[0], Color::new(col[0], col[1], col[2], if !glass { 1.0 } else if c.skin == SCREEN { 0.10 } else { 0.42 }));
        v.normal = vec4(way[0], way[1], way[2], f32::from(c.skin.finish as u8) + dirt * 0.9);
        (v, dot(way, norm(sub(eye, p))), zc - c.over)
    };
    let outline = |(mut v, ..): (Vertex, f32, f32)| {
        let l = v.normal.x.hypot(v.normal.y).max(0.3);
        (v.position.x, v.position.y, v.position.z) = (v.position.x + ink * v.normal.x / l, v.position.y - ink * v.normal.y / l, depth(0.0));
        v.color = [INK[0], INK[1], INK[2], 255];
        v.normal.w = f32::from(Finish::Ink as u8);
        v
    };
    // The panels in the order they are drawn: the line first, then the farther before the nearer, the glass last.
    let (mut all, mut order) = (Vec::<[Vertex; 4]>::new(), Vec::<(u8, f32, usize)>::new());
    let mut put = |layer: u8, far: f32, q: [Vertex; 4]| { order.push((layer, far, all.len())); all.push(q); };
    for (mesh, pose) in meshes {
        let seen_from = pose.home(eye);
        for q in mesh.solid.iter().chain(&mesh.glass) {
            // The side the panel shows the eye is told before its corners are worked out: half of a car's are turned away.
            let face = cross(sub(q[2].p, q[0].p), sub(q[3].p, q[1].p));
            let shows = dot(face, sub(seen_from, q[0].p)) * dot(face, add(q[0].n, q[2].n)) >= 0.0;
            // Only panels near the turn of the body can show a line; the back of it is behind the rest.
            let turned = |c: &Corner| dot(c.n, norm(sub(seen_from, c.p)));
            let lined = ink > 0.0 && q[0].over == 0.0 && q[0].skin.finish != Finish::Glass && turned(&q[0]).max(turned(&q[2])) > -0.5;
            // (A line laid on a panel seen edge on is thinner than a texel and would break up into dots.)
            if !shows && !lined || q[0].over > 0.0 && turned(&q[0]).max(turned(&q[2])) < 0.16 { continue; }
            let v = [&q[0], &q[1], &q[2], &q[3]].map(|c| vertex(c, pose));
            if lined && (!shows || v.iter().any(|v| v.1 < EDGE)) { put(0, 0.0, v.map(outline)); }
            if shows { put(if q[0].skin.finish == Finish::Glass { 2 } else { 1 }, v.iter().map(|v| v.2).sum(), v.map(|v| v.0)); }
        }
    }
    order.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)));
    let square = |c: V3| c.map(|v| (v / 255.0).powi(2));
    SHADER.with(|m| {
        let m = m.get_or_init(shader);
        if let Some(m) = m {
            gl_use_material(m);
            m.set_uniform("Ahead", [lens.ahead.0, lens.ahead.1]);
            m.set_uniform("Focal", [FOCAL, FOCAL * YS / XS]);
            m.set_uniform("Way", norm(SUN));
            for (name, c) in [("Sun", day.sun), ("Sky", day.sky), ("Horizon", day.horizon), ("Road", day.road), ("Land", day.land)] { m.set_uniform(name, square(c)); }
            m.set_uniform("Haze", day.haze);
            m.set_uniform("Lamps", [lamps.tail, lamps.left, lamps.right, lamps.head]);
            m.set_uniform("Travel", day.travel);
        }
        // SAFETY: the context lives as long as the window, and nothing else holds it here.
        let gl = unsafe { get_internal_gl() }.quad_gl;
        gl.texture(None);
        gl.draw_mode(DrawMode::Triangles);
        // (A draw call holds 5000 indices: 800 panels are 4800.)
        let triangles: Vec<u16> = (0..800u16).flat_map(|k| [0, 1, 2, 0, 2, 3].map(|c| k * 4 + c)).collect();
        let mut corners = Vec::with_capacity(3200);
        for part in order.chunks(800) {
            corners.clear();
            corners.extend(part.iter().flat_map(|p| all[p.2]));
            gl.geometry(&corners, &triangles[..part.len() * 6]);
        }
        if m.is_some() { gl_use_default_material(); }
    });
}
