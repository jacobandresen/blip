//! What is never still: clouds, mist, water and the light of a flame, each a small program for the graphics chip over one picture of noise.
//! Where those do not run the scenery is as it was painted.

use super::*;
use macroquad::material::{gl_use_default_material, gl_use_material, load_material, Material, MaterialParams};
use macroquad::miniquad::{BlendFactor, BlendState, Equation, PipelineParams, ShaderSource, UniformDesc, UniformType};
use macroquad::texture::Texture2D;

const VERTEX: &str = r"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying highp vec2 uv;
varying lowp vec4 tint;
uniform mat4 Model;
uniform mat4 Projection;
void main() { gl_Position = Projection * Model * vec4(position, 1.0); uv = texcoord; tint = color0 / 255.0; }
";
const HEAD: &str = r"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying highp vec2 uv;
varying lowp vec4 tint;
uniform sampler2D Texture;
uniform vec4 Drift;
";
/// The clouds lie in a flat layer overhead, so they crowd together toward the horizon; two layers of noise going over at different speeds
/// change their shape as they come.
const CLOUDS: &str = r"
uniform vec4 Sun;
uniform vec4 Shine;
uniform vec4 Lit;
uniform vec4 Dark;
float cloud(vec2 p) { return texture2D(Texture, p + Drift.xy).r * 0.68 + texture2D(Texture, p * 2.7 + Drift.zw).g * 0.32; }
void main() {
    float over = Dark.w - uv.y;
    float far = 60.0 / (over + 26.0);
    vec2 p = vec2((uv.x - 320.0) * far * 0.0055, far * 1.35);
    float n = cloud(p);
    float cover = smoothstep(0.80 - 0.5 * Lit.w, 1.06 - 0.5 * Lit.w, n) * smoothstep(0.0, 26.0, over);
    vec2 to = vec2(clamp((Sun.x - uv.x) / 90.0, -1.0, 1.0) * 0.024, 0.036);
    float light = clamp(0.52 + (n - cloud(p + to)) * 2.6, 0.0, 1.0);
    float shine = exp(-distance(uv, Sun.xy) / Sun.z) * Sun.w;
    gl_FragColor = vec4(mix(Dark.rgb, Lit.rgb, light) + Shine.rgb * shine * (0.4 + 0.8 * (1.0 - cover)), cover * 0.92);
}
";
const MIST: &str = r"
void main() {
    float n = texture2D(Texture, uv + Drift.xy).r * 0.6 + texture2D(Texture, uv * 1.9 + Drift.zw).g * 0.4;
    gl_FragColor = vec4(tint.rgb, tint.a * smoothstep(0.32, 0.70, n));
}
";
/// Water is a mirror whose every place is tilted a little. From where a point is on the canvas follows where on the water it is; the noise
/// there says how it is tilted, and that how far from its own mirror image what is seen in it lies. What does not come back is the deep.
const WATER: &str = r"
uniform sampler2D Mirror;
uniform vec4 Eye;
uniform vec4 Line;
uniform vec4 Deep;
uniform vec4 Glint;
vec2 tilt(vec2 p) { return texture2D(Texture, p).ba - 0.5; }
void main() {
    float size = max((uv.y - Eye.y) / Eye.z, 0.004);
    vec2 p = vec2((uv.x - Eye.x) / size + Eye.w, 460.0 * (1.0 / size + Line.w)) / 900.0;
    float fine = smoothstep(0.02, 0.30, size);
    vec2 t = tilt(p * vec2(0.7, 1.3) + Drift.xy) + tilt(p.yx * vec2(2.1, 1.2) + Drift.zw) * 0.8 + tilt(p * vec2(4.6, 7.0) + Drift.wx) * 0.7 * fine;
    float line = min(Line.x, uv.y);
    vec2 seen = vec2(uv.x + t.x * (30.0 + 46.0 * fine), 2.0 * line - uv.y - abs(t.y) * (20.0 + 70.0 * fine));
    vec3 back = texture2D(Mirror, vec2(seen.x / 640.0, clamp(seen.y, 2.0, line - 1.0) / 400.0)).rgb;
    float flat_on = clamp(0.94 - 0.42 * fine - t.y * 0.9, 0.12, 1.0);
    vec3 c = mix(Deep.rgb, back, flat_on);
    float road = exp(-pow((uv.x + t.x * 60.0 - Line.y) / (Line.z + (uv.y - line) * 0.9), 2.0));
    c += Glint.rgb * road * smoothstep(0.10, 0.20, t.y + 0.10 * road) * Glint.a;
    gl_FragColor = vec4(c, tint.a);
}
";
/// Light that falls on a place: added to what is there.
const LIGHT: &str = "void main() { vec4 c = texture2D(Texture, uv); gl_FragColor = vec4(c.rgb * c.a * tint.rgb, 1.0); }";

struct Air { noise: Texture2D, clouds: Option<Material>, mist: Option<Material>, water: Option<Material>, light: Option<Material> }

std::thread_local! { static AIR: Air = Air::new(); }

impl Air {
    fn new() -> Self {
        let made = |body: &str, uniforms: &[&str], textures: &[&str], add: bool| {
            let blend = BlendState::new(Equation::Add, if add { BlendFactor::One } else { BlendFactor::Value(macroquad::miniquad::BlendValue::SourceAlpha) },
                if add { BlendFactor::One } else { BlendFactor::OneMinusValue(macroquad::miniquad::BlendValue::SourceAlpha) });
            load_material(ShaderSource::Glsl { vertex: VERTEX, fragment: &format!("{HEAD}{body}") }, MaterialParams {
                uniforms: ["Drift"].iter().chain(uniforms).map(|name| UniformDesc::new(name, UniformType::Float4)).collect(),
                textures: textures.iter().map(|t| (*t).to_string()).collect(),
                pipeline_params: PipelineParams { color_blend: Some(blend), ..Default::default() },
            }).ok()
        };
        Self { noise: noise_tile(), clouds: made(CLOUDS, &["Sun", "Shine", "Lit", "Dark"], &[], false), mist: made(MIST, &[], &[], false),
            water: made(WATER, &["Eye", "Line", "Deep", "Glint"], &["Mirror"], false), light: made(LIGHT, &[], &[], true) }
    }
}

/// Two pictures of noise in lumps within lumps, each meeting itself at the edges, and how the first one slopes.
fn noise_tile() -> Texture2D {
    const N: usize = 256;
    let lumps = |x: usize, y: usize, salt: u32| (0..5).map(|i| {
        let cells = 4 << i;
        let (u, v) = ((x * cells) as f32 / N as f32, (y * cells) as f32 / N as f32);
        let at = |i: f32, j: f32| dice(i % cells as f32, j % cells as f32, salt + cells as u32);
        let (i0, j0) = (u.floor(), v.floor());
        let (a, b) = (ease(0.0, 1.0, u - i0), ease(0.0, 1.0, v - j0));
        let top = at(i0, j0) + (at(i0 + 1.0, j0) - at(i0, j0)) * a;
        let low = at(i0, j0 + 1.0) + (at(i0 + 1.0, j0 + 1.0) - at(i0, j0 + 1.0)) * a;
        (top + (low - top) * b) * 0.516 / (1 << i) as f32
    }).sum::<f32>();
    let one: Vec<f32> = (0..N * N).map(|i| lumps(i % N, i / N, 500)).collect();
    let bytes: Vec<u8> = (0..N * N).flat_map(|i| {
        let (x, y) = (i % N, i / N);
        let (dx, dy) = (one[y * N + (x + 1) % N] - one[y * N + (x + N - 1) % N], one[(y + 1) % N * N + x] - one[(y + N - 1) % N * N + x]);
        // (Stretched: noise added up keeps near the middle.)
        let wide = |v: f32| 0.5 + (v - 0.5) * 1.7;
        [wide(one[i]), wide(lumps(x, y, 600)), 0.5 + dx * 3.2, 0.5 + dy * 3.2].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8)
    }).collect();
    blip::load_tile(N as u16, N as u16, &bytes)
}

fn drift(m: &Material, now: f32, by: [f32; 4]) { m.set_uniform("Drift", by.map(|v| (v * now).rem_euclid(1.0))); }
fn four([a, b, c]: Paint, d: f32) -> [f32; 4] { [a, b, c, d] }

impl Scene<'_> {
    /// The sky's clouds, going over.
    pub(super) fn clouds(&self, sky: &Sky) {
        AIR.with(|air| {
            let Some(m) = &air.clouds else { return };
            self.off(0.0);
            let (sun, clouds, wind) = (&sky.sun, &sky.clouds, sky.clouds.wind);
            gl_use_material(m);
            drift(m, self.show.now, [-0.0042 * wind, 0.0006, -0.0075 * wind, 0.0022]);
            m.set_uniform("Sun", [sun.at.0, sun.at.1, sun.r * 3.4, sun.glare]);
            m.set_uniform("Shine", four(sun.col, 0.0));
            m.set_uniform("Lit", four(clouds.lit, clouds.much));
            m.set_uniform("Dark", four(clouds.dark, sky.horizon));
            let points = [(-ASIDE, -44.0), (-ASIDE, sky.horizon), (W + ASIDE, -44.0), (W + ASIDE, sky.horizon)].map(|p| (p, p, BLIP_WHITE));
            self.blip.draw_sheet(&air.noise, 2, &points);
            gl_use_default_material();
        });
    }

    /// Mist so far off, thickest at the row `y` and gone `h` above and below it: `col`'s alpha is how thick, `wind` how fast it drifts.
    pub(super) fn mist(&self, size: f32, (y, h): (f32, f32), col: BlipColor, wind: f32) {
        AIR.with(|air| {
            let Some(m) = &air.mist else { return };
            self.off(size);
            gl_use_material(m);
            let t = self.show.now + 70.0 * size;
            drift(m, t, [-0.011 * wind, 0.0016, -0.019 * wind, -0.0026]);
            let points: Vec<_> = [-ASIDE, W + ASIDE].into_iter().flat_map(|x| [(-1.0, 0.0), (-0.5, 0.62), (0.0, 1.0), (0.45, 0.7), (1.0, 0.0f32)].map(|(k, a)| {
                ((x, y + h * k), (x / (300.0 + 500.0 * size), (y + h * k) / (110.0 + 190.0 * size)), with_alpha(col, col.a * a))
            })).collect();
            self.blip.draw_sheet(&air.noise, 5, &points);
            gl_use_default_material();
        });
    }

    /// Water `low` under the ground here, from what is `far` off to what is `near`. In it lies all that is drawn so far, turned over at the
    /// waterline of what stands at `shore`, and the `sun`'s road where there is one.
    pub(super) fn water(&self, low: f32, (far, near): (f32, f32), shore: f32, deep: Paint, sun: Option<&Sun>) {
        AIR.with(|air| {
            let Some(m) = &air.water else { return };
            let Some(mirror) = self.blip.glimpse() else { return };
            // (The canvas itself is what it is drawn on: `Eye` is where all lines meet, how far below that the water is where things are
            // as big as at the fight, and how far aside the eye has gone.)
            let ((x, y), (_, one)) = (self.at(W / 2.0, 0.0, 0.0), self.at(W / 2.0, -low, 1.0));
            // (Going nearer makes a thing `z` times as big: what is seen there is so much nearer too.)
            let z = self.view.zoom;
            let across = self.at(W / 2.0, -low, 1.0).0;
            self.blip.set_offset(0.0, 0.0);
            gl_use_material(m);
            drift(m, self.show.now, [0.006, -0.012, -0.017, 0.009]);
            m.set_uniform("Eye", [x, y, (one - y) / z, W / 2.0 - (across - x) / z]);
            m.set_uniform("Line", [self.at(0.0, -low, shore).1, sun.map_or(0.0, |s| self.at(W / 2.0, 0.0, 0.0).0 + s.at.0 - W / 2.0), sun.map_or(1.0, |s| s.r * 0.8), 1.0 - 1.0 / z]);
            m.set_uniform("Deep", four(deep, 0.0));
            m.set_uniform("Glint", sun.map_or([0.0; 4], |s| four(s.col, 0.9)));
            m.set_texture("Mirror", mirror);
            let (top, foot) = (self.at(0.0, -low, far).1, self.at(0.0, -low, near).1);
            let points = [(-2.0, top), (-2.0, foot), (W + 2.0, top), (W + 2.0, foot)].map(|p| (p, p, BLIP_WHITE));
            self.blip.draw_sheet(&air.noise, 2, &points);
            gl_use_default_material();
        });
    }

    /// The `n`th card as light that falls on what is there, as strong at each place across as the `lamps` near it are now: where each is, and
    /// how bright.
    pub(super) fn lit(&self, n: usize, lamps: &[(f32, f32)], lying: bool) {
        AIR.with(|air| {
            let Some(m) = &air.light else { return };
            let glow = |x: f32| {
                let near = |lamp: f32| (-((x - lamp) / 90.0).powi(2)).exp() + 1e-4;
                let all: f32 = lamps.iter().map(|l| near(l.0)).sum();
                shade(BLIP_WHITE, (lamps.iter().map(|l| near(l.0) * l.1).sum::<f32>() / all).clamp(0.0, 1.0))
            };
            gl_use_material(m);
            if lying { self.lying(n, 0.0, glow); } else {
                self.off(self.cards[n].0);
                let (x, y, w, h) = self.still(n).at;
                let points: Vec<_> = (0..=20).flat_map(|i| [0.0, 1.0].map(|v| {
                    let u = i as f32 / 20.0;
                    ((x + w * u, y + h * v), (u, v), glow(x + w * u))
                })).collect();
                self.blip.draw_sheet(&self.still(n).tex, 2, &points);
            }
            gl_use_default_material();
        });
    }
}

/// How bright the `i`th flame burns now, 1 when it is still: it shivers all the time, and now and then a draught nearly takes it.
pub(super) fn burning(now: f32, i: usize) -> f32 {
    let at = |fast: f32, salt: u32| noise(now * fast + i as f32 * 31.7, 0.5, 400 + salt);
    let draught = ease(0.66, 0.86, at(0.45, 0));
    0.90 - 0.16 * at(9.0, 1) + 0.12 * at(2.6, 2) - draught * (0.12 + 0.40 * at(14.0, 3))
}
