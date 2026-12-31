//! WARLOCK's renderer. The cellar is drawn in four passes:
//! 1. light: a small map of how much light there is and one of where it comes from (torches, staffs, spells, each blocked
//!    by walls), made here on the processor;
//! 2. stone: the chamber as stone.rs cut it, every point lit by how it faces the light, and dust adrift over it;
//! 3. figures: wizards, monsters and what stands about, from figures.rs's photographs, lit the same way but never darker
//!    than readable;
//! 4. magic: glows, bolts, sparks, waves and pillars added on top, so overlapping spells burn brighter.

use super::*;
use crate::magic::{Kind, Magic};
use blip::color::*;
use crate::sheet::{self, At};
use crate::stone::{self, Quarry};
use blip::math::hash;
use blip::macroquad::color::Color;

/// The seed art.rs hashes its cells with: `hash(x, y, ART_SEED)` gives the
/// values its duplicated `hash(x, y, ART_SEED)` gave, bitwise.
const ART_SEED: u32 = 1_427_579_731;
use blip::macroquad::material::{gl_use_default_material, gl_use_material, load_material, Material, MaterialParams};
use blip::macroquad::math::{vec2, Rect};
use blip::macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation, PipelineParams, ShaderSource, UniformDesc, UniformType};
use blip::macroquad::models::{draw_mesh, Mesh, Vertex};
use blip::macroquad::shapes::{draw_circle, draw_line, draw_rectangle};
use blip::macroquad::texture::{draw_texture_ex, DrawTextureParams, FilterMode, Texture2D};

/// Light-map samples per cell, each way.
const SUB: i32 = 4;
const LW: usize = COLS * SUB as usize;
const LH: usize = ROWS * SUB as usize;
const SUB_PX: f32 = CELL as f32 / SUB as f32;

/// The colour of the dark: a cold blue-grey, so shadow reads as stone, not void.
const AMBIENT: [f32; 3] = [0.36, 0.39, 0.54];
pub const TORCH_LIGHT: [f32; 3] = [1.25, 0.72, 0.34];

const VERT: &str = r"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying vec2 uv;
varying vec2 at;
varying vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
    at = vec2(position.x / 480.0, (position.y - 28.0) / 416.0);
}
";
/// What the fragment shaders share: `shine`, the light that falls on this place of the board, and `from`, the way it comes,
/// longer the more of it comes that one way.
const HEAD: &str = r"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 uv;
varying vec2 at;
varying vec4 color;
uniform sampler2D Texture;
uniform sampler2D Ways;
uniform sampler2D Light;
uniform sampler2D From;
uniform sampler2D Dust;
uniform vec4 Drift;
uniform float Time;
vec3 shine() { return texture2D(Light, at).rgb * 2.0; }
vec2 from() { return texture2D(From, at).xy * 2.0 - 1.0; }
vec3 facing(vec2 way) { return vec3(way, sqrt(max(0.04, 1.0 - dot(way, way)))); }
";
const PLAIN: &str = "void main() { gl_FragColor = color * texture2D(Texture, uv); }";
/// Stone: its relief under the light, a glint where it is wet or polished, fire in the cracks where there is any; and over it
/// the dust in the air, two layers that drift past each other, seen only where there is light. (A pass of its own in front of
/// the figures cost a tenth of a frame, and made them harder to see.)
const STONE: &str = r"
void main() {
    vec4 w = texture2D(Ways, uv);
    vec2 way = w.xy * 2.0 - 1.0;
    way += w.z * w.z * 0.5 * (texture2D(Dust, at * 3.1 + Drift.zw * 3.0).rg - 0.5);
    vec3 n = facing(way);
    vec3 l = normalize(vec3(from(), 0.5));
    vec3 s = shine();
    vec3 c = texture2D(Texture, uv).rgb * s * (0.30 + 1.15 * max(dot(n, l), 0.0));
    c += s * w.z * 0.30 * pow(max(dot(n, normalize(l + vec3(0.0, 0.0, 1.0))), 0.0), 26.0);
    c += vec3(1.0, 0.30, 0.05) * w.a * (0.55 + 0.25 * sin(Time * 1.6 + at.x * 21.0 + at.y * 13.0));
    float far = texture2D(Dust, at * vec2(0.42, 0.36) + Drift.xy).r;
    float near = texture2D(Dust, at * vec2(0.74, 0.62) + Drift.zw).g;
    c += s * smoothstep(0.10, 0.65, far * near) * 0.11;
    gl_FragColor = vec4(c, 1.0);
}
";
/// A figure. Its colour says how it is drawn: red, how much of it shows in the dark (from 0.5 up it looks the way it was
/// photographed, below that it is turned round; half as much again is shown); green, white heat; blue, how much of it has burnt away; alpha.
const FIGURE: &str = r"
void main() {
    vec4 t = texture2D(Texture, uv);
    vec3 w = texture2D(Ways, uv).rgb;
    float ahead = step(0.5, color.r);
    vec3 n = facing((w.xy * 2.0 - 1.0) * vec2(ahead * 2.0 - 1.0, 1.0));
    vec2 d = from();
    vec3 s = shine();
    vec3 c = t.rgb * ((color.r - 0.5 * ahead) * 1.5 + s * max(dot(n, normalize(vec3(d, 0.7))) * 0.85 + 0.15, 0.0));
    c += s * (0.12 + t.rgb) * 0.75 * (1.0 - n.z) * max(dot(n.xy, d), 0.0);
    c = mix(c, t.rgb * 1.15, w.b);
    c = mix(c, vec3(1.0, 0.95, 0.86), color.g);
    vec2 grain = floor(uv * vec2(320.0, 288.0));
    float left = fract(sin(dot(grain, vec2(12.9898, 78.233))) * 43758.5453) * 0.4 + 0.6 * fract(uv.y * 9.0) - color.b * 1.15;
    float burns = step(0.004, color.b);
    c = mix(c, vec3(1.0, 0.62, 0.22) + t.rgb, burns * (1.0 - smoothstep(0.0, 0.16, left)));
    gl_FragColor = vec4(c, t.a * color.a * mix(1.0, step(0.0, left), burns));
}
";
fn material(fragment: &str, blend: BlendState) -> Option<Material> {
    load_material(
        ShaderSource::Glsl { vertex: VERT, fragment: &format!("{HEAD}{fragment}") },
        MaterialParams {
            pipeline_params: PipelineParams {
                color_blend: Some(blend),
                alpha_blend: Some(BlendState::new(Equation::Add, BlendFactor::Zero, BlendFactor::One)),
                ..Default::default()
            },
            uniforms: vec![UniformDesc::new("Drift", UniformType::Float4), UniformDesc::new("Time", UniformType::Float1)],
            textures: ["Ways", "Light", "From", "Dust"].map(str::to_string).to_vec(),
        },
    )
    .ok()
}

/// How a figure is drawn: how much of it shows in the dark, white heat, how much has burnt away, its alpha, and how far it
/// leans over (radians).
#[derive(Clone, Copy)]
struct Look { lift: f32, heat: f32, burnt: f32, alpha: f32, lean: f32 }
/// What can hurt the wizard, or is one, never hides in the dark.
const ALIVE: Look = Look { lift: 0.44, heat: 0.0, burnt: 0.0, alpha: 1.0, lean: 0.0 };
const THING: Look = Look { lift: 0.14, ..ALIVE };

/// A static light's reach: the light-map samples it touches and how strongly.
struct Baked {
    weights: Vec<Ray>,
}

/// A light at a sample of the map: which, how strongly, and the way to it (shorter near it, where it shines from above).
type Ray = (u32, f32, [f32; 2]);

pub struct Art {
    quarry: Quarry,
    stone: Texture2D,
    /// The way every point of the stone faces, how wet it is and how much it glows.
    stone_ways: Texture2D,
    figures: Texture2D,
    title: Texture2D,
    glow: Texture2D,
    light_tex: Texture2D,
    from_tex: Texture2D,
    light: Vec<[f32; 3]>,
    from: Vec<[f32; 2]>,
    bytes: Vec<u8>,
    add: Option<Material>,
    lit_stone: Option<Material>,
    lit_figures: Option<Material>,
    baked_stamp: u32,
    torches: Vec<Baked>,
    candle_light: Vec<Baked>,
    banners: Vec<Cell>,
    candles: Vec<Cell>,
    /// A dragon skull's left cell, and whether it faces left.
    skull: Option<(Cell, bool)>,
    vignette: Vec<f32>,
}

fn c(r: f32, g: f32, b: f32, a: f32) -> Color {
    Color { r, g, b, a }
}

/// A soft radial falloff, white, for every glow and streak.
fn glow_texture() -> Texture2D {
    let n = 64u16;
    let mut px = vec![0u8; n as usize * n as usize * 4];
    for y in 0..n as i32 {
        for x in 0..n as i32 {
            let dx = (x as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let dy = (y as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let d = (dx * dx + dy * dy).sqrt();
            let a = ((1.0 - d).max(0.0)).powf(2.2);
            let o = ((y * n as i32 + x) * 4) as usize;
            px[o] = 255;
            px[o + 1] = 255;
            px[o + 2] = 255;
            px[o + 3] = (a * 255.0) as u8;
        }
    }
    let t = Texture2D::from_rgba8(n, n, &px);
    t.set_filter(FilterMode::Linear);
    t
}

impl Art {
    pub fn new() -> Self {
        let title = blip::load_png(blip::png!("title"));
        let figures = blip::load_png_smooth(blip::png!("figures"));
        let ways = blip::load_png_smooth(blip::png!("ways"));
        let quarry = Quarry::new();
        let sheet = |w: usize, h: usize, bytes: &[u8]| {
            let t = Texture2D::from_rgba8(w as u16, h as u16, bytes);
            t.set_filter(FilterMode::Linear);
            t
        };
        let (stone, stone_ways) = (sheet(stone::W, stone::H, &quarry.colours), sheet(stone::W, stone::H, &quarry.ways));
        let bytes = vec![0u8; LW * LH * 4];
        let (light_tex, from_tex) = (sheet(LW, LH, &bytes), sheet(LW, LH, &bytes));
        let over = BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::OneMinusValue(BlendValue::SourceAlpha));
        let add = material(PLAIN, BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::One));
        let lit = |fragment, blend, ways: &Texture2D| material(fragment, blend).inspect(|m| {
            m.set_texture("Ways", ways.clone());
            m.set_texture("Light", light_tex.clone());
            m.set_texture("From", from_tex.clone());
        });
        let lit_stone = lit(STONE, over, &stone_ways);
        let lit_figures = lit(FIGURE, over, &ways);
        if let Some(m) = &lit_stone { m.set_texture("Dust", quarry.dust()); }
        let mut vignette = vec![1.0; LW * LH];
        for y in 0..LH {
            for x in 0..LW {
                let dx = (x as f32 + 0.5) / LW as f32 * 2.0 - 1.0;
                let dy = (y as f32 + 0.5) / LH as f32 * 2.0 - 1.0;
                vignette[y * LW + x] = 1.0 - 0.35 * (dx * dx + dy * dy).min(1.6) / 1.6;
            }
        }
        Self {
            quarry,
            stone,
            stone_ways,
            figures,
            title,
            glow: glow_texture(),
            light_tex,
            from_tex,
            light: vec![[0.0; 3]; LW * LH],
            from: vec![[0.0; 2]; LW * LH],
            bytes,
            add,
            lit_stone,
            lit_figures,
            baked_stamp: u32::MAX,
            torches: Vec::new(),
            candle_light: Vec::new(),
            banners: Vec::new(),
            candles: Vec::new(),
            skull: None,
            vignette,
        }
    }

    fn additive(&self, on: bool) {
        match (&self.add, on) {
            (Some(m), true) => gl_use_material(m),
            _ => gl_use_default_material(),
        }
    }

    /// A soft glow of radius `r` (additive when the additive pass is on).
    fn glow(&self, x: f32, y: f32, r: f32, col: Color) {
        draw_texture_ex(&self.glow, x - r, y - r, col, DrawTextureParams { dest_size: Some(vec2(r * 2.0, r * 2.0)), ..Default::default() });
    }

    /// A glow stretched along an angle: streaks, trails, beams.
    fn streak(&self, x: f32, y: f32, len: f32, wid: f32, angle: f32, col: Color) {
        draw_texture_ex(
            &self.glow,
            x - len / 2.0,
            y - wid / 2.0,
            col,
            DrawTextureParams { dest_size: Some(vec2(len, wid)), rotation: angle, ..Default::default() },
        );
    }

    /// A soft line `w` wide round a circle.
    fn ring(&self, x: f32, y: f32, r: f32, w: f32, col: Color) {
        let n = (r * 0.5).clamp(20.0, 72.0) as u16;
        // (The glow's own fall across the line: twice as wide as it looks.)
        let edges = [((r - w * 1.9).max(0.0), 0.0), (r + w * 1.9, 1.0)];
        let mut mesh = Mesh { vertices: Vec::new(), indices: Vec::new(), texture: Some(self.glow.clone()) };
        for k in 0..=n {
            let (s, co) = (k as f32 / n as f32 * TAU).sin_cos();
            mesh.vertices.extend(edges.map(|(r, v)| Vertex::new(x + co * r, y + s * r, 0.0, 0.5, v, col)));
            if k < n { mesh.indices.extend([0, 1, 2, 1, 3, 2].map(|i| k * 2 + i)); }
        }
        draw_mesh(&mesh);
    }

    /// Runes turning between two circles.
    fn ring_of_runes(&self, x: f32, y: f32, r: f32, turn: f32, col: Color) {
        self.ring(x, y, r, 1.5, col);
        self.ring(x, y, r * 0.7, 1.0, with_alpha(col, col.a * 0.7));
        for k in 0..8 {
            let a = k as f32 / 8.0 * TAU - turn;
            draw_glyph(x + a.cos() * r * 0.85, y + a.sin() * r * 0.85, k, r * 0.12, with_alpha(col, col.a * 0.85));
        }
    }

    /// Draws with the shader that lights the figures, or without it.
    fn lit(&self, on: bool) {
        match &self.lit_figures {
            Some(m) if on => gl_use_material(m),
            _ => gl_use_default_material(),
        }
    }

    /// Frame `k` of a figure, its middle at `x, y`, `size` game pixels tall, turned round when `flip`. (Call `lit` first.)
    fn figure(&self, at: At, k: u32, (x, y): (f32, f32), size: f32, flip: bool, look: Look) {
        let lit = c(look.lift + if flip { 0.0 } else { 0.5 }, look.heat, look.burnt, look.alpha);
        let how = if self.lit_figures.is_some() { lit } else { c(1.0, 1.0, 1.0, look.alpha * (1.0 - look.burnt)) };
        self.frame(at, k, (x, y), size, flip, look.lean, how);
    }

    /// The same in one colour and unlit, for the panel, a memory of where something was, and white heat.
    fn frame(&self, at: At, k: u32, (x, y): (f32, f32), size: f32, flip: bool, lean: f32, tint: Color) {
        // The Warlock's frames are two cells wide and tall, the old skull two wide.
        let (wide, tall) = if at == sheet::WARLOCK { (2.0, 2.0) } else if at == sheet::SKULL { (2.0, 1.0) } else { (1.0, 1.0) };
        let cells = at.0 + k * wide as u32;
        let (col, row) = (cells % sheet::COLS, at.1 + cells / sheet::COLS);
        let f = sheet::FRAME as f32;
        let (w, h) = (size * wide / tall, size);
        draw_texture_ex(&self.figures, x - w / 2.0, y - h / 2.0, tint, DrawTextureParams {
            dest_size: Some(vec2(w, h)),
            source: Some(Rect::new(col as f32 * f, row as f32 * f, wide * f, tall * f)),
            flip_x: flip,
            rotation: lean,
            ..Default::default()
        });
    }

    /// What stands on the floor throws a soft shadow away from the light, and has a small dark one right under it.
    fn shadow(&self, x: f32, foot: f32, w: f32) {
        let [fx, fy] = self.way_to_light(x, foot);
        let far = fx.hypot(fy).min(1.0);
        let black = |a: f32| c(0.0, 0.0, 0.02, a);
        self.streak(x - fx * w * 1.3, foot - fy * w * 0.6, w * (3.0 + far * 2.4), w * 1.7, (fy * 0.5).atan2(fx), black(0.30 + 0.45 * far));
        self.streak(x, foot, w * 2.6, w * 1.0, 0.0, black(0.75));
    }

    // ---- light ------------------------------------------------------------------

    /// The way the light comes from at a board pixel, from the last light map: longer the more of it comes that one way.
    fn way_to_light(&self, x: f32, y: f32) -> [f32; 2] {
        let lx = ((x / SUB_PX) as i32).clamp(0, LW as i32 - 1) as usize;
        let ly = (((y - HUD_H as f32) / SUB_PX) as i32).clamp(0, LH as i32 - 1) as usize;
        self.from[ly * LW + lx]
    }

    /// Cuts the chamber's stone, a strip a frame while its title card hides it.
    fn mason(&mut self, g: &Game) {
        let hidden = g.state == State::Play && g.intro > INTRO_SECS * CARD_DARK;
        if self.quarry.cut(if hidden { stone::H / 26 } else { stone::H }) {
            self.stone.update_from_bytes(stone::W as u32, stone::H as u32, &self.quarry.colours);
            self.stone_ways.update_from_bytes(stone::W as u32, stone::H as u32, &self.quarry.ways);
        }
    }

    fn bake(&mut self, g: &Game) {
        if self.baked_stamp == g.room_stamp {
            return self.mason(g);
        }
        self.baked_stamp = g.room_stamp;
        self.quarry.begin(g.walls.clone(), g.sess.level);
        self.mason(g);
        self.torches = g.torches.iter().map(|&t| {
            let (x, y) = torch_flame(t);
            Baked { weights: reach(&g.walls, x, y + 6.0, 150.0) }
        }).collect();
        self.dress(g);
        self.candle_light = self.candles.iter().map(|&cl| {
            let (x, y) = center(cl);
            Baked { weights: reach(&g.walls, x, y - 4.0, 80.0) }
        }).collect();
    }

    /// Choose where this room's banners, candles and bones go: off the
    /// paths that matter (spawns, runes, stairs, gates, casting circles).
    fn dress(&mut self, g: &Game) {
        let mut busy: Vec<Cell> = vec![g.player_spawn, g.exit];
        busy.extend(g.runes.iter().map(|r| r.tile));
        busy.extend(g.gates.iter().flat_map(|gt| [gt.a, gt.b]));
        if let Some(wl) = &g.warlock {
            busy.extend(wl.circles.iter().copied());
        }
        if let Some(b) = &g.bonus {
            busy.extend(b.stones.iter().copied());
        }
        let free = |cl: Cell| g.walls.floor(cl.c, cl.r) && !busy.iter().any(|b| (b.c - cl.c).abs() + (b.r - cl.r).abs() <= 1);
        let salt = g.room_stamp as i32 % 7;
        self.banners.clear();
        for r in 0..ROWS as i32 - 1 {
            for cc in 1..COLS as i32 - 1 {
                let cl = Cell { c: cc, r };
                if !g.walls.get(cc, r) || !g.walls.floor(cc, r + 1) || g.torches.iter().any(|t| (t.c - cc).abs() <= 1 && t.r == r) {
                    continue;
                }
                let spaced = self.banners.iter().all(|b| (b.c - cc).abs() + (b.r - r).abs() >= 4);
                if spaced && hash(cc + salt, r * 3, ART_SEED) > 0.62 {
                    self.banners.push(cl);
                }
            }
        }
        self.candles.clear();
        for r in 1..ROWS as i32 - 1 {
            for cc in 1..COLS as i32 - 1 {
                let cl = Cell { c: cc, r };
                if !free(cl) {
                    continue;
                }
                let walls = [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().filter(|&&(dc, dr)| g.walls.get(cc + dc, r + dr)).count();
                let spaced = self.candles.iter().all(|b| (b.c - cc).abs() + (b.r - r).abs() >= 5);
                if walls >= 2 && spaced && self.candles.len() < 4 && hash(cc * 5, r + salt, ART_SEED) > 0.45 {
                    self.candles.push(cl);
                }
            }
        }
        self.skull = None;
        'find: for r in (1..ROWS as i32 - 1).rev() {
            for cc in 1..COLS as i32 - 2 {
                let (a, b) = (Cell { c: cc, r }, Cell { c: cc + 1, r });
                let on_wall = g.walls.get(cc, r + 1) && g.walls.get(cc + 1, r + 1);
                let unlit = !self.candles.contains(&a) && !self.candles.contains(&b);
                if free(a) && free(b) && on_wall && unlit && hash(cc + salt, r, ART_SEED) > 0.55 {
                    self.skull = Some((a, hash(r, cc, ART_SEED) > 0.5));
                    break 'find;
                }
            }
        }
    }

    /// Rebuild the light map for this frame.
    fn relight(&mut self, g: &Game, t: f32) {
        self.bake(g);
        for (i, l) in self.light.iter_mut().enumerate() {
            let v = self.vignette[i];
            *l = [AMBIENT[0] * v, AMBIENT[1] * v, AMBIENT[2] * v];
        }
        self.from.fill([0.0; 2]);
        for (k, b) in self.torches.iter().enumerate() {
            let f = torch_flicker(t, k);
            let col = [TORCH_LIGHT[0] * f, TORCH_LIGHT[1] * f, TORCH_LIGHT[2] * f];
            for ray in &b.weights { shed(&mut self.light, &mut self.from, ray, col); }
        }
        for (k, b) in self.candle_light.iter().enumerate() {
            let f = torch_flicker(t * 1.3, k + 11) * 0.8;
            for ray in &b.weights { shed(&mut self.light, &mut self.from, ray, [1.2 * f, 0.8 * f, 0.42 * f]); }
        }
        let mut lights: Vec<(f32, f32, f32, [f32; 3])> = Vec::new();
        for idx in 0..2 {
            if g.active[idx] && g.state != State::Title {
                let (x, y) = g.wizard_px(idx);
                let col = if idx == 0 { [0.85, 0.92, 1.15] } else { [1.15, 0.85, 0.7] };
                let boost = 1.0 + g.wizards[idx].cast_t * 2.0;
                lights.push((x, y, 150.0, [col[0] * boost, col[1] * boost, col[2] * boost]));
            }
        }
        for b in &g.bolts {
            let (x, y) = proj_px(b);
            if b.proj == Proj::Lance {
                lights.push((x, y, 140.0, [1.3, 1.0, 1.5]));
            } else {
                lights.push((x, y, 90.0, [0.6, 0.85, 1.3]));
            }
        }
        if let Some((x, y)) = g.whelp_px() {
            lights.push((x, y, 80.0, [1.2, 0.6, 0.25]));
        }
        for f in &g.fires {
            let (x, y) = proj_px(f);
            let col = if f.proj == Proj::Warlock { [1.0, 0.45, 1.3] } else { [1.4, 0.6, 0.2] };
            lights.push((x, y, 85.0, col));
        }
        for r in &g.runes {
            let (x, y) = center(r.tile);
            if r.cleansed {
                lights.push((x, y, 90.0, [1.1, 0.85, 0.35]));
            } else {
                let p = 0.35 + 0.15 * (t * 2.5 + x).sin();
                lights.push((x, y, 55.0, [0.6 * p, 0.2 * p, 0.9 * p]));
            }
        }
        if g.way_is_lit() {
            let (x, y) = center(g.exit);
            lights.push((x, y, 110.0, [1.0, 0.85, 0.5]));
        }
        lights.extend(g.lights_px(0.0).map(|(x, y)| (x, y, 80.0, [1.1, 0.95, 0.55])));
        for gate in &g.gates {
            if gate.cooldown <= 0.0 {
                for cl in [gate.a, gate.b] {
                    let (x, y) = center(cl);
                    lights.push((x, y, 60.0, [0.3, 0.7, 1.0]));
                }
            }
        }
        if let Some(wl) = &g.warlock {
            if wl.wards > 0 {
                let (x, y) = center(wl.circles[wl.circle]);
                let k = if wl.state == WState::Materializing { 1.0 - wl.timer / 0.7 } else { 1.0 };
                lights.push((x, y, 120.0, [0.9 * k, 0.35 * k, 1.3 * k]));
            }
        }
        if let Some(b) = &g.bonus {
            for (i, s) in b.stones.iter().enumerate() {
                let lit = b.lit(i);
                let (x, y) = center(*s);
                lights.push((x, y, if lit { 120.0 } else { 50.0 }, if lit { [1.3, 1.0, 0.4] } else { [0.5, 0.2, 0.8] }));
            }
        }
        for f in &g.magic.flashes {
            let k = 1.0 - f.t / f.life;
            let k = k * k;
            let col = [f.c[0] * k * 1.6, f.c[1] * k * 1.6, f.c[2] * k * 1.6];
            if f.through {
                // a reveal's light: an expanding ring of it, seen through stone
                let e = 1.0 - (1.0 - f.t / f.life).powi(2);
                add_ring(&mut self.light, &mut self.from, f.x, f.y, f.r * e, 70.0, col);
            } else {
                lights.push((f.x, f.y, f.r * (0.6 + 0.4 * k), col));
            }
        }
        for (x, y, r, col) in lights {
            for ray in reach(&g.walls, x, y, r) { shed(&mut self.light, &mut self.from, &ray, col); }
        }
        for (px, l) in self.bytes.chunks_exact_mut(4).zip(&self.light) {
            for k in 0..3 { px[k] = ((l[k] * 0.5).min(1.0) * 255.0) as u8; }
        }
        self.light_tex.update_from_bytes(LW as u32, LH as u32, &self.bytes);
        for ((px, from), l) in self.bytes.chunks_exact_mut(4).zip(&mut self.from).zip(&self.light) {
            // (What comes from all round, the dark's own light, has no way to come from.)
            let all = brightness(*l);
            *from = from.map(|v| v / all);
            for k in 0..2 { px[k] = ((from[k] * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8; }
        }
        self.from_tex.update_from_bytes(LW as u32, LH as u32, &self.bytes);
    }

    // ---- the frame ----------------------------------------------------------------

    pub fn draw_frame(&mut self, blip: &Blip, g: &Game, t: f32) {
        match g.state {
            State::Title => self.draw_title(blip, t),
            State::Over => {
                self.draw_cellar(blip, g, t);
                draw_rectangle(0.0, 0.0, WIN_W as f32, WIN_H as f32, c(0.02, 0.02, 0.04, 0.72));
                draw_over(blip, g);
            }
            State::Play | State::Dead | State::Bonus => {
                self.draw_cellar(blip, g, t);
                self.draw_panel(blip, g, t);
                blip.draw_hud_run(g.sess.score, g.sess.run_best(), hud_lives(g));
                // One message at a time: the chamber's title card, else a banner, else a taunt.
                if g.intro > 0.0 && g.state == State::Play {
                    self.draw_title_card(blip, g);
                } else {
                    draw_taunt(blip, g);
                    draw_what_to_press(blip, g);
                }
            }
        }
    }

    fn draw_cellar(&mut self, blip: &Blip, g: &Game, t: f32) {
        let shake = g.magic.shake;
        // (Not the game's own random numbers: a device that draws more frames would fall out of a match.)
        let jolt = |salt: u32| (hash((t * 60.0) as i32, 0, salt) * 2.0 - 1.0) * shake;
        blip.set_offset(jolt(1), jolt(2));
        self.relight(g, t);
        self.draw_stone(t);
        self.draw_floor_pieces(g, t);
        self.draw_smoke(&g.magic);
        if g.state != State::Bonus && !g.way_is_lit() {
            let (x, y) = center(g.exit);
            self.ring_of_runes(x, y, 17.0, t * 0.5, with_alpha(RUNE_CLEAN, 0.8));
            blip.draw_centered_outlined(&g.number_on_the_way_down().to_string(), x + 1.0, y - 7.0, 2.0, BLIP_WHITE, BLIP_BLACK);
        }
        self.draw_figures(g, t);
        self.additive(true);
        self.draw_glows(g, t);
        self.draw_magic(&g.magic, t);
        self.additive(false);
        g.fx.draw(blip);
        blip.set_offset(0.0, 0.0);
        if let Some((col, tt, life)) = g.magic.tint {
            let k = 1.0 - tt / life;
            draw_rectangle(0.0, HUD_H as f32, WIN_W as f32, (ROWS as i32 * CELL) as f32, with_alpha(col, col.a * k));
        }
    }

    fn draw_stone(&self, t: f32) {
        if let Some(m) = &self.lit_stone {
            m.set_uniform("Time", t.rem_euclid(TAU * 100.0));
            m.set_uniform("Drift", [t * 0.009, t * -0.004, t * -0.014, t * -0.007].map(|v| v.rem_euclid(1.0)));
            gl_use_material(m);
        }
        draw_texture_ex(&self.stone, 0.0, HUD_H as f32, BLIP_WHITE, DrawTextureParams { dest_size: Some(vec2(WIN_W as f32, (ROWS as i32 * CELL) as f32)), ..Default::default() });
        gl_use_default_material();
    }

    /// What lies on the floor and hangs on the walls.
    fn draw_floor_pieces(&self, g: &Game, t: f32) {
        for gate in &g.gates {
            for cl in [gate.a, gate.b] {
                let (x, y) = center(cl);
                self.ring_of_runes(x, y, 13.0, t * 0.6, if gate.cooldown > 0.0 { c(0.3, 0.3, 0.35, 0.8) } else { c(0.45, 0.82, 1.0, 1.0) });
            }
        }
        if let Some(wl) = &g.warlock {
            for (i, cl) in wl.circles.iter().enumerate() {
                let (x, y) = center(*cl);
                let live = i == wl.circle && wl.wards > 0;
                let col = if wl.sealed[i] { c(0.35, 0.33, 0.4, 1.0) } else if live { c(0.85, 0.45, 1.0, 1.0) } else { c(0.45, 0.25, 0.55, 1.0) };
                self.ring_of_runes(x, y, 13.0, t * if live { 1.2 } else { 0.2 }, col);
                self.ring(x, y, 3.0, 1.0, with_alpha(col, 0.6));
            }
        }
        if g.bonus.is_some() {
            let col = with_alpha(WARLOCK_C, 0.5);
            for (k, &p) in bonus::STAR.iter().enumerate() {
                let ((x0, y0), (x1, y1)) = (center(p), center(bonus::STAR[(k + 2) % 5]));
                draw_line(x0, y0, x1, y1, 2.0, col);
            }
            let (x, y) = center(g.player_spawn);
            self.ring_of_runes(x, y, 150.0, t * 0.1, col);
        }
        let stones: Vec<(Cell, bool)> = g.runes.iter().map(|r| (r.tile, r.cleansed))
            .chain(g.bonus.iter().flat_map(|b| b.stones.iter().enumerate().map(|(i, &s)| (s, b.lit(i))))).collect();
        for (at, _) in &stones { let (x, y) = center(*at); self.shadow(x, y + 9.0, 11.0); }
        for &cl in &self.candles { let (x, y) = center(cl); self.shadow(x, y + 12.0, 10.0); }
        if let Some((cl, _)) = self.skull { let (x, y) = center(cl); self.shadow(x + 16.0, y + 11.0, 22.0); }
        self.lit(true);
        if g.state != State::Bonus { self.figure(sheet::STAIRS, u32::from(g.way_is_lit()), center(g.exit), 32.0, false, Look { lift: 0.42, ..THING }); }
        for &tc in &g.torches {
            let (x, y) = torch_flame(tc);
            self.figure(sheet::SCONCE, 0, (x, y + 3.0), 32.0, false, THING);
        }
        for &b in &self.banners {
            let (x, y) = center(b);
            self.figure(sheet::BANNER, 0, (x, y + 7.0), 27.0, false, Look { lift: 0.24, ..THING });
        }
        if let Some((cl, left)) = self.skull {
            let (x, y) = center(cl);
            self.figure(sheet::SKULL, 0, (x + 16.0, y), 32.0, left, THING);
        }
        for &cl in &self.candles { self.figure(sheet::CANDLES, 0, center(cl), 32.0, false, THING); }
        for (at, clean) in stones {
            let (x, y) = center(at);
            self.figure(sheet::STONE, u32::from(clean), (x, y - 5.0), 34.0, false, Look { lift: 0.30, ..THING });
        }
        self.lit(false);
    }

    fn draw_figures(&self, g: &Game, t: f32) {
        // Shadows first, so that no figure's falls over another figure.
        for e in g.enemies.iter().filter(|e| !e.gone && (e.kind != EnemyKind::Wraith || e.visible)) {
            let (x, y) = enemy_px(e);
            self.shadow(x, y + 13.0, match e.kind { EnemyKind::Imp | EnemyKind::Wraith => 7.0, _ => 11.0 });
        }
        for idx in 0..2 {
            if g.active[idx] { let (x, y) = g.wizard_px(idx); self.shadow(x, y + 13.0, 9.0); }
        }
        for p in &g.potions { let (x, y) = center(p.tile); self.shadow(x, y + 9.0, 6.0); }
        if let Some((x, y)) = g.whelp_px() { self.shadow(x, y + 14.0, 8.0); }

        self.lit(true);
        for p in &g.potions {
            if p.t > POTION_SECS - 2.0 && blip::blink_at(p.t, 8.0) { continue; }
            let (x, y) = center(p.tile);
            let k = match p.kind { PotionKind::Haste => 0, PotionKind::Gold => 1, PotionKind::Life => 2 };
            self.figure(sheet::FLASK, k, (x, y + 1.0 + (t * 3.0 + p.tile.c as f32).sin() * 1.5), 24.0, false, ALIVE);
        }
        self.lit(false);
        for s in &g.sightings {
            let k = 1.0 - s.t / SIGHTING_FADE;
            self.frame(sheet::WRAITH, 0, center(s.tile), 32.0, false, 0.0, c(0.4, 0.9, 1.0, 0.35 * k));
        }
        self.lit(true);
        for cp in &g.magic.corpses {
            // Struck, it reels white-hot; then it burns away from the head down.
            let k = cp.t / cp.life;
            let away = if cp.flip { 1.0 } else { -1.0 };
            let look = Look { heat: (1.0 - k * 4.0).max(0.0) * 0.85, burnt: ((k - 0.12) / 0.88).clamp(0.004, 1.0), lean: away * 0.35 * (k * 5.0).min(1.0), ..ALIVE };
            self.figure(cp.at, cp.k, (cp.x + away * 5.0 * (k * 4.0).min(1.0), cp.y - k * 5.0), cp.size, cp.flip, look);
        }
        self.draw_warlock(g, t);
        for e in g.enemies.iter().filter(|e| !e.gone) { self.draw_enemy(e, t); }
        if let (Some(w), Some((x, y))) = (&g.whelp, g.whelp_px()) {
            // It flickers in its last second, about to fly off.
            if w.left > 1.0 || blip::blink_at(t, 12.0) {
                self.figure(sheet::WHELP, (t * 9.0) as u32 % 2, (x, y + whelp_rise(t)), 32.0, w.face_left, ALIVE);
            }
        }
        for idx in 0..2 { self.draw_wizard(g, idx, t); }
        self.lit(false);
    }

    fn draw_enemy(&self, e: &Enemy, t: f32) {
        let (x, y) = enemy_px(e);
        let ph = (e.tile.c * 3 + e.tile.r * 5) as f32;
        let ahead = if e.face_left { -1.0 } else { 1.0 };
        match e.kind {
            EnemyKind::Imp => {
                // It flaps from cell to cell in hops, leaning into each.
                let hop = (e.lerp.clamp(0.0, 1.0) * std::f32::consts::PI).sin();
                let look = Look { lean: ahead * 0.16 * hop, ..ALIVE };
                self.figure(sheet::IMP, (t * 13.0 + ph) as u32 % 4, (x, y - 1.0 - hop * 3.0), 32.0, e.face_left, look);
            }
            EnemyKind::Wraith if e.visible => {
                let drift = (t * 3.0 + ph).sin() * 2.0;
                let k = if e.lunging { 3 } else { [0, 1, 2, 1][(t * 4.0 + ph) as usize % 4] };
                let look = Look { alpha: wraith_alpha(e, t), lean: if e.lunging { ahead * 0.2 } else { drift * 0.03 }, ..ALIVE };
                self.figure(sheet::WRAITH, k, (x, y + drift - 2.0), 33.0, e.face_left, look);
            }
            EnemyKind::Wraith => {}
            EnemyKind::Spellhound => {
                // One bound to a cell, so that its paws hold the ground.
                let k = if e.lerp < 1.0 { 1 + (e.lerp.max(0.0) * 6.0) as u32 % 6 } else { 0 };
                self.figure(sheet::HOUND, k, (x, y - 1.0), 34.0, e.face_left, ALIVE);
            }
            EnemyKind::Gargoyle => {
                let wakes = e.windup > 0.0;
                let k = if wakes { 1 + (t * 10.0) as u32 % 2 } else { 0 };
                let shiver = if wakes { (t * 60.0).sin() * 0.8 } else { 0.0 };
                self.figure(sheet::GARGOYLE, k, (x + shiver, y - 1.0), 34.0, false, ALIVE);
            }
        }
    }

    fn draw_warlock(&self, g: &Game, t: f32) {
        let Some(wl) = g.warlock.as_ref().filter(|w| w.wards > 0) else { return };
        let (x, y) = center(wl.circles[wl.circle]);
        // He burns his way in from elsewhere.
        let burnt = if wl.state == WState::Materializing { (wl.timer / 0.7).clamp(0.0, 1.0) } else { 0.0 };
        self.lit(false);
        for k in 0..6 {
            let a = t * 0.8 + k as f32 * TAU / 6.0;
            let r = 14.0 + (t * 2.0 + k as f32).sin() * 3.0;
            self.glow(x + a.cos() * r, y + 8.0 + a.sin() * r * 0.4, 14.0, c(0.05, 0.03, 0.08, 0.5 * (1.0 - burnt)));
        }
        self.lit(true);
        let k = match wl.state { WState::Materializing => 0, WState::Aiming => 1 + (t * 8.0) as u32 % 2, WState::Casting => 2, WState::Pausing => 3 };
        self.figure(sheet::WARLOCK, k, (x, y - 3.0 + warlock_sway(t)), WARLOCK_TALL, false, Look { burnt, ..ALIVE });
    }

    fn draw_wizard(&self, g: &Game, idx: usize, t: f32) {
        if !g.active[idx] { return; }
        let w = &g.wizards[idx];
        let (x, y) = g.wizard_px(idx);
        if g.state == State::Dead && g.dead_index == Some(idx) {
            // All that is left is the hat, and it takes its time coming down.
            let k = g.magic.corpses.iter().find(|c| c.at == sheet::WIZARD[idx]).map_or(1.0, |c| (c.t / 0.7).min(1.0));
            let swing = (k * 9.0).sin() * (1.0 - k);
            self.figure(sheet::HAT, idx as u32, (x + swing * 7.0, y - 12.0 + 19.0 * k), 20.0, false, Look { lean: swing * 0.5, ..ALIVE });
            return;
        }
        // Two cells to a stride.
        let k = if w.cast_t > 0.0 { 5 } else if w.moving {
            1 + ((((w.tile.c + w.tile.r) & 1) as f32 + w.lerp.clamp(0.0, 0.99)) * 2.0) as u32
        } else { 0 };
        let way = match w.facing { Dir::Down => 0, Dir::Up => 6, Dir::Left | Dir::Right => 12 };
        let (dx, _) = w.facing.delta();
        let breath = if w.moving { 0.0 } else { (t * 2.0 + idx as f32).sin() * 0.4 };
        // A cast kicks back.
        let kick = w.cast_t * 12.0;
        let lean = if w.moving { dx as f32 * 0.07 } else { dx as f32 * -0.03 * kick };
        self.figure(sheet::WIZARD[idx], way + k, (x - dx as f32 * kick, y - 2.0 + breath), 33.0, w.facing == Dir::Left, Look { lift: 0.47, lean, ..ALIVE });
    }

    /// Everything that gives off light, drawn additively over the figures.
    fn draw_glows(&self, g: &Game, t: f32) {
        for p in &g.potions {
            let (x, y) = center(p.tile);
            let k = 0.7 + 0.3 * (t * 4.0 + p.tile.r as f32).sin();
            self.glow(x, y + 4.0, 22.0 * k, with_alpha(potion_color(p.kind), 0.35));
        }
        // a hasted wizard runs in a wash of blue light
        for idx in 0..2 {
            if g.active[idx] && g.wizards[idx].haste > 0.0 {
                let (x, y) = g.wizard_px(idx);
                let fade = (g.wizards[idx].haste / 1.0).min(1.0);
                self.glow(x, y + 4.0, 30.0, c(0.3, 0.8, 1.0, 0.3 * fade));
                for k in 0..4 {
                    let a = t * 6.0 + k as f32 * TAU / 4.0;
                    self.glow(x + a.cos() * 12.0, y + 6.0 + a.sin() * 5.0, 2.5, c(0.6, 0.95, 1.0, 0.8 * fade));
                }
            }
        }
        // torch flames
        for (k, &tc) in g.torches.iter().enumerate() {
            let (x, y) = torch_flame(tc);
            let f = torch_flicker(t, k);
            self.glow(x, y, 44.0 * f, c(1.0, 0.5, 0.18, 0.3));
            self.glow(x, y - 2.0, 11.0 * f, c(1.0, 0.6, 0.22, 0.9));
            let sway = (t * 7.0 + k as f32).sin() * 1.2;
            self.streak(x + sway * 0.5, y - 5.0, 9.0, 20.0 * f, 0.0, c(1.0, 0.72, 0.32, 0.95));
            self.streak(x + sway, y - 4.0, 4.0, 10.0 * f, 0.0, c(1.0, 0.95, 0.75, 1.0));
            // Rising glowing embers drifting upward off each torch flame.
            for e in 0..2 {
                let age = (t * (0.75 + e as f32 * 0.35) + k as f32 * 0.41 + e as f32 * 0.5).fract();
                let ex = x + (age * 7.0 + k as f32).sin() * 4.0;
                let ey = y - 10.0 - age * 24.0;
                draw_rectangle(ex, ey, 1.5, 1.5, c(1.0, 0.78 - age * 0.35, 0.28, (1.0 - age) * 0.9));
            }
        }
        for (k, &cl) in self.candles.iter().enumerate() {
            let (x, y) = center(cl);
            self.glow(x, y - 4.0, 22.0, c(1.0, 0.6, 0.25, 0.22));
            for (n, (dx, dy)) in WICKS.into_iter().enumerate() {
                let f = torch_flicker(t * 1.5, k * 5 + n);
                self.streak(x + dx, y + dy - 2.0, 3.0, 7.0 * f, 0.0, c(1.0, 0.72, 0.32, 0.95));
                self.glow(x + dx, y + dy - 1.0, 1.6, c(1.0, 0.95, 0.8, 1.0));
            }
        }
        if g.state == State::Title {
            return;
        }
        // the staffs' crystals
        for idx in 0..2 {
            if !g.active[idx] || (g.state == State::Dead && g.dead_index == Some(idx)) {
                continue;
            }
            let w = &g.wizards[idx];
            let (x, y) = g.wizard_px(idx);
            let (tx, ty) = staff_tip(w);
            let col = if idx == 0 { c(0.55, 0.85, 1.0, 1.0) } else { c(1.0, 0.7, 0.4, 1.0) };
            let pulse = 0.8 + 0.2 * (t * 5.0 + idx as f32).sin() + w.cast_t * 4.0;
            self.glow(x + tx, y + ty, 14.0 * pulse, with_alpha(col, 0.5));
            self.glow(x + tx, y + ty, 4.0 * pulse, c(1.0, 1.0, 1.0, 0.9));
            if w.combo_t > 0.0 {
                // The reveal is still on the staff: a bolt now is a lance, and this is the line it goes through.
                let k = w.combo_t / LANCE_WINDOW;
                let mut end = w.tile;
                while g.walls.floor(end.next(w.facing).c, end.next(w.facing).r) { end = end.next(w.facing); }
                let (ex, ey) = center(end);
                let (dx, dy) = w.facing.delta();
                let far = (ex - x).abs() + (ey - y).abs() + 40.0;
                self.streak((x + ex) / 2.0, (y + ey) / 2.0, far, 9.0, (dy as f32).atan2(dx as f32), c(0.75, 0.95, 1.0, 0.55 * k));
                self.glow(x + tx, y + ty, 20.0 + 12.0 * k, c(0.9, 0.98, 1.0, 0.8 * k));
            }
            if w.protect > 0.0 {
                let k = (w.protect / RESPAWN_PROTECT).min(1.0);
                let r = 20.0 + (t * 6.0).sin() * 1.5;
                self.ring(x, y, r, 1.5, with_alpha(col, 0.6 * k));
                self.glow(x, y, r + 6.0, with_alpha(col, 0.18 * k));
                for j in 0..6 {
                    let a = t * 2.0 + j as f32 / 6.0 * TAU;
                    self.glow(x + a.cos() * r, y + a.sin() * r, 3.0, with_alpha(col, 0.8 * k));
                }
            }
        }
        // monster eyes and auras
        for e in g.enemies.iter().filter(|e| !e.gone) {
            let (x, y) = enemy_px(e);
            let fl = if e.face_left { -1.0 } else { 1.0 };
            match e.kind {
                EnemyKind::Imp => self.glow(x + fl, y - 5.0, 9.0, c(1.0, 0.7, 0.2, 0.30)),
                EnemyKind::Wraith => {
                    if !e.visible {
                        continue;
                    }
                    let a = wraith_alpha(e, t);
                    self.glow(x, y, 24.0, c(0.4, 0.6, 1.0, 0.22 * a));
                    self.glow(x + fl * 0.8, y - 8.0, 7.0, c(0.5, 0.9, 1.0, 0.7 * a));
                    if e.revealed > 0.0 || (e.lunging && e.charge > 0.0) {
                        self.ring(x, y, 15.0 + (t * 12.0).sin(), 1.5, c(0.6, 0.95, 1.0, 0.7 * a));
                    }
                }
                EnemyKind::Spellhound => {
                    let k = if e.hunting { 1.0 } else { 0.65 };
                    self.glow(x + fl * 10.8, y - 5.7, 3.0 + 3.0 * k, c(1.0, 0.5, 0.15, 0.8));
                    self.glow(x - fl, y - 7.0, 14.0 + 8.0 * k, c(1.0, 0.40, 0.1, 0.34 * k));
                    if e.hunting {
                        self.streak(x - fl * 14.0, y - 4.0, 26.0, 6.0, 0.0, c(1.0, 0.4, 0.1, 0.35));
                    }
                }
                EnemyKind::Gargoyle => {
                    let charge = if e.windup > 0.0 { 1.0 - e.windup / GARGOYLE_TELL } else { 0.0 };
                    self.glow(x, y - 2.0, 6.0 + charge * 16.0, c(1.0, 0.55, 0.15, 0.4 + charge * 0.6));
                    if charge > 0.0 {
                        // embers converge on the maw: the tell
                        for j in 0..8 {
                            let a = j as f32 / 8.0 * TAU + t * 3.0;
                            let r = 26.0 * (1.0 - charge);
                            self.glow(x + a.cos() * r, y - 2.0 + a.sin() * r, 2.5, c(1.0, 0.7, 0.3, charge));
                        }
                    }
                }
            }
        }
        if let (Some(w), Some((x, y))) = (&g.whelp, g.whelp_px()) {
            let swoop = whelp_rise(t);
            let fl = if w.face_left { -1.0 } else { 1.0 };
            self.glow(x, y + swoop, 24.0, c(1.0, 0.6, 0.2, 0.3));
            self.glow(x + fl * 9.0, y + swoop - 3.4, 4.0, c(1.0, 0.8, 0.4, 0.7));
            // a ring that shrinks as its time runs out
            let k = (w.left / WHELP_SECS).clamp(0.0, 1.0);
            self.ring(x, y + swoop, 10.0 + 10.0 * k, 1.0, c(1.0, 0.75, 0.3, 0.5));
        }
        // the Warlock's aura and aim
        if let Some(wl) = &g.warlock {
            if wl.wards > 0 {
                let (x, y) = center(wl.circles[wl.circle]);
                let fade = if wl.state == WState::Materializing { (1.0 - wl.timer / 0.7).clamp(0.0, 1.0) } else { 1.0 };
                self.glow(x, y, 34.0, c(0.7, 0.3, 1.0, 0.35 * fade));
                if wl.state == WState::Materializing {
                    for j in 0..10 {
                        let a = j as f32 / 10.0 * TAU + t * 6.0;
                        let r = 30.0 * (1.0 - fade) + 6.0;
                        self.glow(x + a.cos() * r, y + a.sin() * r * 0.6, 3.0, c(0.85, 0.5, 1.0, 0.9));
                    }
                }
                let y = y - 3.0 + warlock_sway(t);
                for dx in [-1.4, 2.0] { self.glow(x + dx, y - 11.0, 4.0, c(0.9, 0.5, 1.0, 0.8 * fade)); }
                if matches!(wl.state, WState::Aiming | WState::Casting) {
                    let k = if wl.state == WState::Casting { 1.0 } else { 1.0 - wl.timer / 0.95 };
                    let mut p = wl.aim_from;
                    let (dc, dr) = wl.aim_dir.delta();
                    let ang = if dc != 0 { 0.0 } else { std::f32::consts::FRAC_PI_2 };
                    for n in 0.. {
                        p = Cell { c: p.c + dc, r: p.r + dr };
                        if g.walls.get(p.c, p.r) || !Walls::in_bounds(p.c, p.r) {
                            break;
                        }
                        let (lx, ly) = center(p);
                        let pulse = 0.5 + 0.5 * (t * 10.0 - n as f32 * 0.8).sin();
                        self.streak(lx, ly, 36.0, 8.0 + 6.0 * k, ang, c(0.8, 0.35, 1.0, 0.35 + 0.5 * k * pulse));
                        self.glow(lx, ly, 4.0, c(1.0, 0.7, 1.0, 0.8 * k));
                        draw_glyph(lx, ly, n as usize, 4.0, c(1.0, 0.8, 1.0, 0.7 * k));
                    }
                    // What he is about to throw swells in his hand.
                    let (hx, hy) = (x - 11.0, y - 14.5);
                    self.glow(hx, hy, 9.0 + 17.0 * k, c(0.75, 0.3, 1.0, 0.5 + 0.5 * k));
                    for j in 0..3 {
                        let a = t * 9.0 + j as f32 * TAU / 3.0;
                        self.glow(hx + a.cos() * (13.0 - 5.0 * k), hy + a.sin() * 6.0, 2.5, c(0.95, 0.6, 1.0, k));
                    }
                }
            }
        }
        // runes, gates and the open stairs
        for r in &g.runes {
            let (x, y) = center(r.tile);
            if r.cleansed {
                self.glow(x, y - 2.0, 18.0, c(1.0, 0.8, 0.3, 0.45 + 0.1 * (t * 3.0).sin()));
            } else {
                let p = 0.5 + 0.5 * (t * 2.5 + x).sin();
                self.glow(x, y - 2.0, 10.0 + p * 4.0, c(0.7, 0.3, 1.0, 0.25 + 0.3 * p));
            }
        }
        for gate in &g.gates {
            if gate.cooldown <= 0.0 {
                for cl in [gate.a, gate.b] {
                    let (x, y) = center(cl);
                    self.glow(x, y, 22.0, c(0.3, 0.75, 1.0, 0.35 + 0.15 * (t * 4.0).sin()));
                }
            }
        }
        if g.way_is_lit() && g.state != State::Bonus {
            let (x, y) = center(g.exit);
            self.glow(x, y, 30.0, c(1.0, 0.8, 0.4, 0.4 + 0.15 * (t * 4.0).sin()));
            self.streak(x, y - 18.0, 16.0, 44.0, 0.0, c(1.0, 0.85, 0.5, 0.3));
        }
        if let Some(b) = &g.bonus {
            for (i, s) in b.stones.iter().enumerate() {
                let lit = b.lit(i);
                let (x, y) = center(*s);
                if lit {
                    self.glow(x, y, 34.0, c(1.0, 0.8, 0.3, 0.8));
                    self.streak(x, y - 30.0, 18.0, 70.0, 0.0, c(1.0, 0.85, 0.4, 0.5));
                }
            }
        }
        // the wisp and the lights of what got done: a bright head, and behind it where it was
        for k in (0..12).rev() {
            let fade = 1.0 - k as f32 / 12.0;
            for (x, y) in g.lights_px(k as f32 * 0.022) {
                self.glow(x, y, 4.0 + 8.0 * fade, c(1.0, 0.85, 0.45, 0.6 * fade));
                if k > 0 { continue; }
                self.glow(x, y, 40.0, c(1.0, 0.8, 0.4, 0.6));
                self.streak(x, y, 30.0 + 8.0 * (t * 9.0).sin(), 3.0, 0.0, c(1.0, 0.95, 0.8, 0.8));
                self.streak(x, y, 30.0 - 8.0 * (t * 9.0).sin(), 3.0, TAU / 4.0, c(1.0, 0.95, 0.8, 0.8));
                self.glow(x, y, 8.0, c(1.0, 1.0, 1.0, 1.0));
            }
        }
        // spells in flight
        for b in &g.bolts {
            let (x, y) = proj_px(b);
            let (dx, dy) = b.dir.delta();
            let (fx, fy) = (dx as f32, dy as f32);
            let ang = fy.atan2(fx);
            if b.proj == Proj::Lance {
                // the lance: a spear of white-gold light with a violet sheath, runes turning on it
                self.streak(x - fx * 30.0, y - fy * 30.0, 90.0, 30.0, ang, c(0.6, 0.3, 1.0, 0.7));
                self.streak(x - fx * 22.0, y - fy * 22.0, 70.0, 10.0, ang, c(1.0, 0.85, 0.5, 1.0));
                self.streak(x - fx * 16.0, y - fy * 16.0, 50.0, 4.0, ang, c(1.0, 1.0, 1.0, 1.0));
                self.glow(x, y, 40.0, c(0.8, 0.6, 1.0, 0.8));
                self.glow(x, y, 14.0, c(1.0, 0.95, 0.8, 1.0));
                self.glow(x, y, 6.0, c(1.0, 1.0, 1.0, 1.0));
                for k in 0..3 {
                    let back = 12.0 + k as f32 * 14.0;
                    draw_glyph(x - fx * back - fy * 6.0, y - fy * back - fx * 6.0, k + (t * 10.0) as usize, 3.0, c(1.0, 0.85, 1.0, 0.9 - k as f32 * 0.25));
                }
                continue;
            }
            // a comet: a long cold tail, a hot white head, arcs crackling about it
            self.streak(x - fx * 26.0, y - fy * 26.0, 80.0, 22.0, ang, c(0.25, 0.5, 1.0, 0.45));
            self.streak(x - fx * 14.0, y - fy * 14.0, 46.0, 9.0, ang, c(0.6, 0.85, 1.0, 0.9));
            self.glow(x, y, 26.0, c(0.35, 0.6, 1.0, 0.55));
            self.glow(x, y, 9.0, c(0.85, 0.95, 1.0, 1.0));
            self.glow(x, y, 4.0, c(1.0, 1.0, 1.0, 1.0));
            let seed = (t * 40.0) as i32;
            for k in 0..3 {
                let mut px = x;
                let mut py = y;
                for s in 0..4 {
                    let nx = px + (hash(seed + k * 7, s, ART_SEED) - 0.5) * 16.0 - fx * 6.0;
                    let ny = py + (hash(s, seed + k * 13, ART_SEED) - 0.5) * 16.0 - fy * 6.0;
                    draw_line(px, py, nx, ny, 1.2, c(0.75, 0.9, 1.0, 0.9 - s as f32 * 0.2));
                    px = nx;
                    py = ny;
                }
            }
        }
        for f in &g.fires {
            let (x, y) = proj_px(f);
            let (dx, dy) = f.dir.delta();
            let ang = (dy as f32).atan2(dx as f32);
            if f.proj == Proj::Warlock {
                self.glow(x, y, 22.0, c(0.75, 0.3, 1.0, 0.6));
                self.glow(x, y, 7.0, c(1.0, 0.85, 1.0, 1.0));
                for j in 0..3 {
                    let a = t * 14.0 + j as f32 * TAU / 3.0;
                    self.glow(x + a.cos() * 9.0, y + a.sin() * 9.0, 2.5, c(0.9, 0.6, 1.0, 1.0));
                }
            } else {
                let fl = 1.0 + 0.15 * (t * 40.0).sin();
                self.streak(x - dx as f32 * 10.0, y - dy as f32 * 10.0, 30.0, 12.0 * fl, ang, c(1.0, 0.4, 0.1, 0.6));
                self.glow(x, y, 16.0 * fl, c(1.0, 0.5, 0.15, 0.6));
                self.glow(x, y, 6.0, c(1.0, 0.9, 0.5, 1.0));
            }
        }
    }

    fn draw_magic(&self, m: &Magic, t: f32) {
        for w in &m.waves {
            let k = w.t / w.life;
            let e = 1.0 - (1.0 - k) * (1.0 - k);
            let r = w.r * e;
            let a = (1.0 - k) * w.c.a;
            // A hot edge, and a luminous band behind it.
            self.ring(w.x, w.y, r * 0.97, w.width * 7.0, with_alpha(w.c, a * 0.45));
            self.ring(w.x, w.y, r, w.width * 1.2, with_alpha(w.c, a));
            self.ring(w.x, w.y, r, w.width * 0.5, c(1.0, 1.0, 1.0, a * 0.7));
            if w.glyphs {
                let n = 12;
                for j in 0..n {
                    let ang = j as f32 / n as f32 * TAU + t * 0.8;
                    let gx = w.x + ang.cos() * r;
                    let gy = w.y + ang.sin() * r;
                    draw_glyph(gx, gy, j, 4.0, with_alpha(w.c, a));
                    self.glow(gx, gy, 6.0, with_alpha(w.c, a * 0.5));
                }
            }
        }
        for p in &m.pillars {
            let k = p.t / p.life;
            let a = if k < 0.15 { k / 0.15 } else { 1.0 - (k - 0.15) / 0.85 };
            let h = 260.0;
            let wob = 1.0 + 0.08 * (t * 30.0).sin();
            // (No wider: who stands beside the stone has to stay in sight.)
            self.streak(p.x, p.y - h / 2.0 + 8.0, p.w * 2.4 * wob, h * 1.2, 0.0, with_alpha(p.c, 0.35 * a));
            self.streak(p.x, p.y - h / 2.0 + 8.0, p.w * 1.6, h, 0.0, with_alpha(p.c, 0.7 * a));
            self.streak(p.x, p.y - h / 2.0 + 8.0, p.w * 0.6, h, 0.0, c(1.0, 1.0, 0.95, 0.9 * a));
            self.glow(p.x, p.y, p.w * 1.6, with_alpha(p.c, 0.6 * a));
            self.glow(p.x, p.y, p.w * 0.9, c(1.0, 1.0, 1.0, a));
        }
        for p in &m.parts {
            let k = p.t / p.life;
            let a = (1.0 - k) * p.c.a;
            match p.kind {
                Kind::Spark => {
                    let len = 0.035;
                    draw_line(p.x, p.y, p.x - p.vx * len, p.y - p.vy * len, p.size, with_alpha(p.c, a));
                    self.glow(p.x, p.y, p.size * 2.5, with_alpha(p.c, a * 0.6));
                }
                Kind::Mote => {
                    let tw = 0.65 + 0.35 * (p.t * 18.0 + p.spin * 3.0).sin();
                    self.glow(p.x, p.y, p.size * 3.0, with_alpha(p.c, a * 0.6 * tw));
                    self.glow(p.x, p.y, p.size * 0.9, c(1.0, 1.0, 1.0, a * tw));
                }
                Kind::Shard => {
                    let ang = p.spin * p.t;
                    let (ca, sa) = (ang.cos() * p.size, ang.sin() * p.size);
                    draw_line(p.x - ca, p.y - sa, p.x + ca, p.y + sa, 1.6, with_alpha(p.c, a));
                    self.glow(p.x, p.y, p.size * 2.0, with_alpha(p.c, a * 0.5));
                }
                Kind::Smoke => {}
            }
        }
    }

    fn draw_smoke(&self, m: &Magic) {
        for p in m.parts.iter().filter(|p| p.kind == Kind::Smoke) {
            let k = p.t / p.life;
            let r = p.size * (1.0 + k * 1.5);
            self.glow(p.x, p.y, r * 2.0, with_alpha(p.c, p.c.a * (1.0 - k)));
        }
    }

    /// The chamber's name on black, the way a chapter opens: it holds, then
    /// the cellar fades up behind it.
    fn draw_title_card(&self, blip: &Blip, g: &Game) {
        let left = g.intro / INTRO_SECS; // 1 → 0
        let dark = (left / CARD_DARK).min(1.0);
        let ink = (if left > 0.25 { 1.0 } else { left / 0.25 }).min(((1.0 - left) * 6.0).min(1.0));
        let top = HUD_H as f32;
        let h = (ROWS as i32 * CELL) as f32;
        draw_rectangle(0.0, top, WIN_W as f32, h, c(0.01, 0.01, 0.02, dark));
        let cy = top + h * 0.42;
        let gold = c(0.85, 0.66, 0.3, ink);
        let name = chamber_name(g);
        let sz = if blip::text_width(name, 4.0) <= WIN_W as f32 - 24.0 { 4.0 } else { 3.0 };
        let w = (WIN_W as f32 * 0.7) * ink;
        draw_rectangle(WIN_W as f32 / 2.0 - w / 2.0, cy - 16.0, w, 1.0, with_alpha(gold, ink * 0.8));
        draw_rectangle(WIN_W as f32 / 2.0 - w / 2.0, cy + sz * 7.0 + 12.0, w, 1.0, with_alpha(gold, ink * 0.8));
        if ink >= 1.0 {
            blip.draw_logo(name, WIN_W as f32 / 2.0, cy, sz, BLIP_GOLD);
        } else {
            blip.draw_centered_outlined(name, WIN_W as f32 / 2.0, cy, sz, gold, c(0.0, 0.0, 0.0, ink));
        }
        let sub = if g.double { "THIS CHAMBER PAYS DOUBLE".to_string() } else { format!("CHAMBER {}", g.sess.level) };
        blip.draw_centered_outlined(&sub, WIN_W as f32 / 2.0, cy + sz * 7.0 + 24.0, 2.0, c(0.7, 0.68, 0.65, ink), c(0.0, 0.0, 0.0, ink));
        self.additive(true);
        self.streak(WIN_W as f32 / 2.0, cy + sz * 3.5, 360.0 * ink, 40.0, 0.0, c(1.0, 0.55, 0.2, 0.18 * ink));
        self.additive(false);
    }

    // ---- the panel under the cellar -------------------------------------------------

    fn draw_panel(&self, blip: &Blip, g: &Game, t: f32) {
        let y0 = (HUD_H + ROWS as i32 * CELL) as f32;
        let h = PANEL_H as f32;
        // a carved stone slab with a gilt edge
        // (The cellar's own wall, under its brink.)
        for j in 0..3 {
            draw_texture_ex(&self.stone, 0.0, y0 + j as f32 * 32.0, c(2.4, 2.4, 2.4, 1.0), DrawTextureParams {
                dest_size: Some(vec2(WIN_W as f32, 32.5)),
                source: Some(Rect::new(0.0, (stone::H - 48) as f32, stone::W as f32, 48.0)),
                flip_x: j == 1,
                ..Default::default()
            });
        }
        draw_rectangle(0.0, y0, WIN_W as f32, h, c(0.02, 0.02, 0.04, 0.30));
        draw_rectangle(0.0, y0, WIN_W as f32, 2.0, c(0.79, 0.63, 0.29, 1.0));
        draw_rectangle(0.0, y0 + 2.0, WIN_W as f32, 1.0, c(0.3, 0.22, 0.1, 1.0));

        // the scrying glass: every monster, even the unseen, as a blip
        let cell = 5.0;
        let (rw, rh) = (COLS as f32 * cell, ROWS as f32 * cell);
        let rx = ((WIN_W as f32 - rw) / 2.0).round();
        let ry = y0 + 26.0;
        draw_rectangle(rx - 4.0, ry - 4.0, rw + 8.0, rh + 8.0, c(0.47, 0.37, 0.17, 1.0));
        draw_rectangle(rx - 3.0, ry - 3.0, rw + 6.0, rh + 6.0, c(0.79, 0.63, 0.29, 1.0));
        draw_rectangle(rx - 1.0, ry - 1.0, rw + 2.0, rh + 2.0, c(0.02, 0.03, 0.06, 1.0));
        for r in 0..ROWS as i32 {
            for cc in 0..COLS as i32 {
                if g.walls.get(cc, r) {
                    draw_rectangle(rx + cc as f32 * cell, ry + r as f32 * cell, cell, cell, c(0.1, 0.13, 0.2, 1.0));
                }
            }
        }
        let dot = |cl: Cell, col: Color| {
            draw_rectangle(rx + cl.c as f32 * cell + 1.0, ry + cl.r as f32 * cell + 1.0, cell - 2.0, cell - 2.0, col);
        };
        for r in &g.runes {
            dot(r.tile, if r.cleansed { RUNE_CLEAN } else { c(0.55, 0.25, 0.8, 1.0) });
        }
        if g.exit_open {
            dot(g.exit, EXIT_C);
        }
        for e in g.enemies.iter().filter(|e| !e.gone) {
            let col = match e.kind {
                EnemyKind::Imp => IMP,
                EnemyKind::Wraith => {
                    if e.visible { WRAITH } else { c(0.4, 0.5, 0.8, 0.35 + 0.25 * (t * 6.0).sin().abs()) }
                }
                EnemyKind::Spellhound => HOUND,
                EnemyKind::Gargoyle => GARGOYLE,
            };
            dot(e.tile, col);
        }
        if let Some(wl) = &g.warlock {
            if wl.wards > 0 {
                dot(wl.circles[wl.circle], WARLOCK_C);
            }
        }
        if let Some(w) = &g.whelp {
            dot(w.tile, if blip::blink_at(t, 8.0) { FIREBALL } else { RUNE_CLEAN });
        }
        for idx in 0..2 {
            if g.active[idx] && blip::blink_at(t, 4.0) {
                dot(g.wizards[idx].tile, if idx == 0 { WIZ_ROBE } else { WIZ_ROBE2 });
            }
        }
        // a sheen across the glass
        self.additive(true);
        self.streak(rx + rw * 0.3, ry + rh * 0.3, rw * 0.9, 10.0, -0.6, c(0.6, 0.7, 1.0, 0.12));
        self.additive(false);

        // the chamber's name above the glass
        let name = chamber_name(g);
        blip.draw_centered_outlined(name, WIN_W as f32 / 2.0, y0 + 5.0, 2.0, BLIP_GOLD, BLIP_INK);

        // left: each wizard's hats (lives) and reveal charge
        for idx in 0..2 {
            if idx == 1 && !g.two_player {
                continue;
            }
            let x0 = if idx == 0 { 14.0 } else { WIN_W as f32 - 162.0 };
            let yy = y0 + 30.0;
            let col = if idx == 0 { WIZ_ROBE } else { WIZ_ROBE2 };
            blip.draw_text(if idx == 0 { "P1" } else { "P2" }, x0, yy - 4.0, 2.0, col);
            for k in 0..g.lives[idx].clamp(0, 6) {
                self.frame(sheet::HAT, idx as u32, (x0 + 40.0 + k as f32 * 18.0, yy + 1.0), 22.0, false, 0.0, BLIP_WHITE);
            }
            // reveal: a crystal that fills as it recharges
            let cd = g.wizards[idx].reveal_cd;
            let frac = if cd <= 0.0 { 1.0 } else { 1.0 - cd / REVEAL_CD };
            let (ox, oy) = (x0 + 8.0, yy + 34.0);
            let lance = g.wizards[idx].combo_t > 0.0;
            blip.draw_text(if lance { "LANCE!" } else { "REVEAL" }, x0 + 24.0, oy - 6.0, 2.0, if lance { BLIP_WHITE } else if frac >= 1.0 { REVEAL_C } else { BLIP_GRAY });
            self.ring(ox, oy, 8.0, 1.5, c(0.5, 0.45, 0.35, 1.0));
            self.additive(true);
            self.glow(ox, oy, 7.0 * frac, with_alpha(REVEAL_C, 0.9));
            if frac >= 1.0 {
                self.glow(ox, oy, 14.0, with_alpha(REVEAL_C, 0.3 + 0.2 * (t * 4.0).sin()));
            }
            self.additive(false);
        }
        // right: what is left to do here
        if !g.two_player && g.bonus.is_none() {
            let x0 = WIN_W as f32 - 150.0;
            let yy = y0 + 30.0;
            let monsters = g.enemies.iter().filter(|e| !e.gone).count() as i32
                + if g.warlock.as_ref().is_some_and(|w| w.wards > 0) { 1 } else { 0 };
            let runes = g.runes.iter().filter(|r| !r.cleansed).count() as i32;
            self.frame(sheet::IMP, 1, (x0 + 10.0, yy + 3.0), 28.0, false, 0.0, BLIP_WHITE);
            blip.draw_number(monsters, x0 + 28.0, yy - 4.0, 2.0, BLIP_WHITE);
            self.frame(sheet::STONE, 0, (x0 + 76.0, yy + 1.0), 28.0, false, 0.0, BLIP_WHITE);
            blip.draw_number(runes, x0 + 94.0, yy - 4.0, 2.0, BLIP_WHITE);
            let (msg, col) = if g.whelp.is_some() {
                ("WHELP!", FIREBALL)
            } else if g.double {
                ("DOUBLE", RUNE_CLEAN)
            } else if g.exit_open {
                ("STAIRS OPEN", EXIT_C)
            } else if runes > 0 {
                ("CLEANSE", RUNE_CLEAN)
            } else {
                ("HUNT", IMP)
            };
            blip.draw_text(msg, x0 + 2.0, yy + 28.0, 2.0, col);
        }
    }

    // ---- title -----------------------------------------------------------------------

    fn draw_title(&self, blip: &Blip, t: f32) {
        let white = macroquad::color::WHITE;
        draw_texture_ex(&self.title, 0.0, 0.0, white, DrawTextureParams { dest_size: Some(vec2(WIN_W as f32, WIN_H as f32)), ..Default::default() });

        // the storm: every few seconds a forked bolt, and the sky flashes
        let period = 5.3;
        let cycle = (t / period).floor();
        let lt = t - cycle * period;
        let strike = lt < 0.32;
        let flash = if lt < 0.08 { 1.0 } else if lt < 0.14 { 0.25 } else if lt < 0.22 { 0.8 } else if lt < 0.32 { 0.3 } else { 0.0 };
        self.additive(true);
        if flash > 0.0 {
            for k in 0..5 {
                self.glow(k as f32 * 70.0, 120.0, 150.0, c(0.45, 0.5, 0.8, 0.16 * flash));
            }
            self.glow(60.0 + hash(cycle as i32, 1, ART_SEED) * 220.0, 120.0, 200.0, c(0.6, 0.65, 0.95, 0.3 * flash));
            let mut x = 30.0 + hash(cycle as i32, 1, ART_SEED) * 240.0;
            let mut y = 80.0;
            let mut k = 0;
            while y < 196.0 {
                let nx = x + (hash(cycle as i32 * 31 + k, 7, ART_SEED) - 0.5) * 34.0;
                let ny = y + 10.0 + hash(k, cycle as i32 + 3, ART_SEED) * 16.0;
                draw_line(x, y, nx, ny, 2.0, c(0.85, 0.9, 1.0, flash));
                self.streak((x + nx) / 2.0, (y + ny) / 2.0, 30.0, 10.0, (ny - y).atan2(nx - x), c(0.5, 0.6, 1.0, 0.4 * flash));
                if k % 3 == 1 {
                    // a fork that dies away
                    let (mut fx, mut fy) = (nx, ny);
                    for j in 0..3 {
                        let gx = fx + (hash(k * 7 + j, cycle as i32, ART_SEED) - 0.3) * 26.0;
                        let gy = fy + 9.0;
                        draw_line(fx, fy, gx, gy, 1.0, c(0.7, 0.8, 1.0, flash * (0.7 - j as f32 * 0.2)));
                        fx = gx;
                        fy = gy;
                    }
                }
                x = nx;
                y = ny;
                k += 1;
            }
        }
        self.additive(false);
        // the lit arch and the figure in it flash with the sky
        if strike {
            self.additive(true);
            self.glow(400.0, 300.0, 200.0, c(0.4, 0.45, 0.7, 0.12 * flash));
            self.additive(false);
        }

        // mist rolling over the maze
        for k in 0..8 {
            let fk = k as f32;
            let x = (fk * 97.0 + t * (8.0 + fk * 2.0)).rem_euclid(WIN_W as f32 + 300.0) - 150.0;
            let y = 250.0 + (fk * 37.0).rem_euclid(260.0) + (t * 0.4 + fk).sin() * 10.0;
            self.glow(x, y, 150.0, c(0.45, 0.5, 0.62, 0.10));
        }

        self.additive(true);
        // the torch on the pillar
        let f = torch_flicker(t, 3);
        let (tx, ty) = (308.0, 244.0);
        self.glow(tx, ty, 90.0 * f, c(1.0, 0.5, 0.18, 0.25));
        self.glow(tx, ty, 20.0 * f, c(1.0, 0.6, 0.25, 0.8));
        self.streak(tx, ty - 6.0, 12.0, 28.0 * f, 0.0, c(1.0, 0.7, 0.3, 0.95));
        self.streak(tx, ty - 4.0, 6.0, 14.0 * f, 0.0, c(1.0, 0.95, 0.75, 1.0));
        for k in 0..10 {
            let life = 2.2;
            let p = ((t + k as f32 * 0.37) / life).fract();
            let ex = tx + (p * 40.0 + k as f32).sin() * 8.0 + p * 10.0;
            let ey = ty - 10.0 - p * 120.0;
            self.glow(ex, ey, 2.2, c(1.0, 0.65, 0.3, 1.0 - p));
        }
        // the Warlock's eyes, burning in the dark of the hood
        let burn = 0.75 + 0.25 * (t * 3.0).sin() + flash * 0.4;
        for (ex, ey) in [(388.0f32, 194.0f32), (406.0, 194.0)] {
            self.glow(ex, ey, 12.0 * burn, c(0.75, 0.3, 1.0, 0.6));
            self.glow(ex, ey, 3.5, c(1.0, 0.85, 1.0, burn.min(1.0)));
        }
        // the inscription round the arch wakes letter by letter, the light running along it
        let strokes = runes::strokes();
        let n = runes::letters() as f32;
        let head = (t * 0.35).fract() * (n + 6.0) - 3.0;
        for &(i, a, b) in &strokes {
            let lag = head - i as f32;
            let lit = 0.3 + 0.7 * (if lag >= 0.0 { (-lag * 0.35).exp() } else { (1.0 + lag).max(0.0) });
            draw_line(a.0, a.1, b.0, b.1, 1.2, c(0.8, 0.5, 1.0, lit));
            self.glow((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0, 8.0 * lit, c(0.6, 0.2, 1.0, 0.3 * lit));
        }

        // his circle on the flagstones: a ring of turning script, breathing
        let (cx, cy, rx, ry) = (250.0f32, 452.0f32, 62.0f32, 15.0f32);
        let breath = 0.65 + 0.35 * (t * 1.7).sin();
        let hoop = |r: f32, col: Color, w: f32| {
            let n = 48;
            for k in 0..n {
                let a0 = k as f32 / n as f32 * TAU;
                let a1 = (k + 1) as f32 / n as f32 * TAU;
                draw_line(cx + a0.cos() * rx * r, cy + a0.sin() * ry * r, cx + a1.cos() * rx * r, cy + a1.sin() * ry * r, w, col);
            }
        };
        self.glow(cx, cy, 90.0, c(0.45, 0.1, 0.8, 0.22 * breath));
        for k in 0..10 {
            let a = k as f32 / 10.0 * TAU;
            self.glow(cx + a.cos() * rx * 0.92, cy + a.sin() * ry * 0.92, 18.0, c(0.6, 0.2, 1.0, 0.25 * breath));
        }
        hoop(1.0, c(0.75, 0.35, 1.0, 0.85 * breath), 1.5);
        hoop(0.84, c(0.6, 0.25, 1.0, 0.6 * breath), 1.0);
        hoop(0.63, c(0.8, 0.5, 1.0, 0.7 * breath), 1.0);
        for k in 0..16 {
            let a = k as f32 / 16.0 * TAU + t * 0.35;
            let (gx, gy) = (cx + a.cos() * rx * 0.92, cy + a.sin() * ry * 0.92);
            draw_glyph(gx, gy, k + 2, 2.0, c(0.95, 0.75, 1.0, 0.9 * breath));
        }
        // the spokes of a three-armed sigil inside, turning the other way
        for k in 0..3 {
            let a = k as f32 / 3.0 * TAU - t * 0.5;
            let (x0, y0) = (cx + a.cos() * rx * 0.63, cy + a.sin() * ry * 0.63);
            let (x1, y1) = (cx + (a + 2.1).cos() * rx * 0.2, cy + (a + 2.1).sin() * ry * 0.2);
            draw_line(x0, y0, x1, y1, 1.0, c(0.8, 0.5, 1.0, 0.6 * breath));
        }
        // and the dark it calls up, rising out of it as violet sparks
        for k in 0..18 {
            let life = 3.0;
            let p = ((t + k as f32 * 0.61) / life).fract();
            let a = hash(k, (t / life + k as f32 * 0.61 / life).floor() as i32, ART_SEED) * TAU;
            let x = cx + a.cos() * rx * 0.9 + (p * 9.0 + k as f32).sin() * 4.0;
            let y = cy + a.sin() * ry * 0.9 - p * 90.0;
            self.glow(x, y, 2.5 + (1.0 - p) * 2.0, c(0.75, 0.4, 1.0, (1.0 - p) * 0.9));
        }

        // black candles round the circle, and the stone on his breast
        for (k, &(x, foot, h)) in [(197.0f32, 445.0f32, 9.0f32), (303.0, 445.0, 8.0), (192.0, 460.0, 14.0), (250.0, 468.0, 11.0), (308.0, 460.0, 16.0)].iter().enumerate() {
            let f = torch_flicker(t, k + 5);
            let top = foot - h - 3.0;
            self.glow(x, foot, 26.0 * f, c(1.0, 0.55, 0.25, 0.18));
            self.glow(x, top, 9.0 * f, c(1.0, 0.6, 0.25, 0.7));
            self.streak(x, top - 2.0, 3.0, 8.0 * f, 0.0, c(1.0, 0.8, 0.45, 0.95));
            self.streak(x, top - 1.0, 1.6, 4.0 * f, 0.0, c(1.0, 1.0, 0.85, 1.0));
        }
        let gem = 0.6 + 0.4 * (t * 2.1).sin().abs();
        self.glow(396.0, 304.0, 22.0 * gem, c(0.6, 0.15, 1.0, 0.45));
        self.glow(396.0, 304.0, 4.5, c(0.95, 0.75, 1.0, gem));

        // in his claws, an orb of the void: black at the heart, violet at the rim,
        // the dark drawn into it in spirals
        let (hx, hy) = (192.0f32, 300.0f32);
        let swell = 1.0 + 0.1 * (t * 3.1).sin();
        self.glow(hx, hy, 60.0 * swell, c(0.55, 0.12, 0.9, 0.35));
        self.glow(hx, hy, 24.0 * swell, c(0.8, 0.35, 1.0, 0.7));
        for k in 0..14 {
            let p = (t * 0.7 + k as f32 / 14.0) % 1.0;
            let a = k as f32 * 2.4 + p * 5.0;
            let r = 34.0 * (1.0 - p) + 8.0;
            self.glow(hx + a.cos() * r, hy + a.sin() * r * 0.8, 2.6, c(0.85, 0.55, 1.0, p.min(1.0 - p) * 2.0));
        }
        self.additive(false);
        draw_circle(hx, hy, 8.5 * swell, c(0.02, 0.0, 0.04, 1.0));
        self.additive(true);
        self.ring(hx, hy, 9.0 * swell, 1.5, c(0.9, 0.6, 1.0, 0.9));
        for k in 0..3 {
            let a = t * 4.0 + k as f32 * TAU / 3.0;
            self.streak(hx + a.cos() * 9.0, hy + a.sin() * 9.0, 10.0, 2.5, a + 1.57, c(1.0, 0.7, 1.0, 0.8));
        }

        // the wizard's staff answers: a crystal of cold blue fire, the gem in
        // his hat burning with it
        let (sx, sy) = (164.0f32, 296.0f32);
        let pulse = 1.0 + 0.15 * (t * 5.0).sin();
        self.glow(sx, sy, 70.0 * pulse, c(0.25, 0.5, 1.0, 0.35));
        self.glow(sx, sy, 18.0 * pulse, c(0.6, 0.85, 1.0, 0.9));
        self.glow(sx, sy, 6.0, c(1.0, 1.0, 1.0, 1.0));
        for k in 0..4 {
            let a = t * 2.2 + k as f32 * TAU / 4.0;
            self.glow(sx + a.cos() * 16.0, sy + a.sin() * 6.0 - 2.0, 2.4, c(0.7, 0.9, 1.0, 0.9));
        }
        self.glow(124.0, 347.0, 7.0 * pulse, c(0.5, 0.8, 1.0, 0.8));

        // the two spells meet: beams pushing at one point that sways between them
        let clash = ((t * 0.45).fract() < 0.55) as i32 as f32;
        if clash > 0.0 {
            let m = 0.5 + 0.18 * (t * 2.3).sin() + 0.06 * (t * 7.0).sin();
            let (mx, my) = (sx + (hx - sx) * m, sy + (hy - sy) * m - 2.0);
            let seed = (t * 30.0) as i32;
            for (fx, fy, ex, ey, col) in [(sx, sy, mx, my, c(0.55, 0.85, 1.0, 0.95)), (hx, hy, mx, my, c(0.9, 0.55, 1.0, 0.95))] {
                self.streak((fx + ex) / 2.0, (fy + ey) / 2.0, ((ex - fx).powi(2) + (ey - fy).powi(2)).sqrt() + 6.0, 7.0, (ey - fy).atan2(ex - fx), with_alpha(col, 0.75));
                self.streak((fx + ex) / 2.0, (fy + ey) / 2.0, ((ex - fx).powi(2) + (ey - fy).powi(2)).sqrt(), 2.5, (ey - fy).atan2(ex - fx), c(1.0, 1.0, 1.0, 0.9));
                for strand in 0..2 {
                    let (mut x, mut y) = (fx, fy);
                    for k in 1..=4 {
                        let q = k as f32 / 4.0;
                        let nx = fx + (ex - fx) * q + (hash(seed + strand * 9, k, ART_SEED) - 0.5) * 8.0 * (1.0 - q * 0.5);
                        let ny = fy + (ey - fy) * q + (hash(k, seed + strand * 5, ART_SEED) - 0.5) * 10.0;
                        draw_line(x, y, nx, ny, 1.2, col);
                        x = nx;
                        y = ny;
                    }
                }
            }
            self.glow(mx, my, 30.0, c(0.9, 0.8, 1.0, 0.55));
            self.glow(mx, my, 8.0, c(1.0, 1.0, 1.0, 1.0));
            for k in 0..6 {
                let a = hash(seed, k, ART_SEED) * TAU;
                let r = 6.0 + hash(k, seed, ART_SEED) * 14.0;
                self.glow(mx + a.cos() * r, my + a.sin() * r, 1.8, c(1.0, 0.9, 1.0, 0.9));
            }
        }
        self.additive(false);

        // bats out of the tower, across the moon
        for k in 0..4 {
            let period = 9.0 + k as f32 * 1.7;
            let p = ((t + k as f32 * 2.3) / period).fract();
            if p > 0.6 {
                continue;
            }
            let q = p / 0.6;
            let x = 290.0 - q * 330.0 + k as f32 * 18.0;
            let y = 60.0 + k as f32 * 14.0 + (q * 9.0 + k as f32).sin() * 10.0 - q * 20.0;
            let flap = (t * 14.0 + k as f32 * 1.3).sin();
            let s = 5.0 - k as f32 * 0.6;
            let ink = c(0.02, 0.02, 0.04, 1.0);
            draw_line(x, y, x - s, y - s * 0.6 * flap, 1.5, ink);
            draw_line(x - s, y - s * 0.6 * flap, x - s * 1.8, y + s * 0.2, 1.2, ink);
            draw_line(x, y, x + s, y - s * 0.6 * flap, 1.5, ink);
            draw_line(x + s, y - s * 0.6 * flap, x + s * 1.8, y + s * 0.2, 1.2, ink);
            draw_circle(x, y, 1.5, ink);
        }

        // the name, gilded, over the storm
        let ty0 = 18.0;
        self.additive(true);
        let aura = 0.7 + 0.3 * (t * 1.3).sin();
        for k in 0..7 {
            let x = WIN_W as f32 / 2.0 + (k as f32 - 3.0) * 44.0;
            self.glow(x, ty0 + 26.0 + (t * 2.0 + k as f32).sin() * 3.0, 46.0, c(0.5, 0.12, 0.85, 0.32 * aura));
        }
        // witchfire licking up off the letters
        for k in 0..16 {
            let life = 1.4;
            let p = ((t + k as f32 * 0.29) / life).fract();
            let x = WIN_W as f32 / 2.0 - 140.0 + hash(k, (t / life + k as f32 * 0.29 / life).floor() as i32, ART_SEED) * 280.0;
            let y = ty0 + 8.0 - p * 26.0;
            self.glow(x + (p * 7.0 + k as f32).sin() * 3.0, y, 4.0 * (1.0 - p) + 1.0, c(0.7, 0.35, 1.0, (1.0 - p) * 0.7));
        }
        self.additive(false);
        blip.draw_logo("WARLOCK", WIN_W as f32 / 2.0, ty0, 7.0, BLIP_GOLD);
        draw_rectangle(WIN_W as f32 / 2.0 - 150.0, ty0 + 56.0, 300.0, 2.0, c(1.0, 0.86, 0.5, 0.55));
        self.additive(true);
        self.streak(WIN_W as f32 / 2.0, ty0 + 57.0, 380.0, 14.0, 0.0, c(1.0, 0.6, 0.25, 0.35 + 0.1 * (t * 2.0).sin()));
        self.additive(false);
        let hi = web::high_score();
        if hi > 0 { blip.draw_message(&format!("HI {hi}"), WIN_W as f32 / 2.0, ty0 + 80.0, 2.0, BLIP_GOLD, 1.0); }

        // his greeting, on a scrap of parchment
        const SAYS: [(&str, &str); 4] = [
            ("WELCOME TO", "MY CELLARS"),
            ("COME CLOSER,", "LITTLE WIZARD"),
            ("I AM NOT", "A VAMPIRE"),
            ("MIND YOUR", "ROBES"),
        ];
        let say = SAYS[((t / 6.0) as usize) % SAYS.len()];
        let show = ((t / 6.0).fract() * 6.0).clamp(0.0, 6.0);
        let a = (show * 3.0).min(1.0).min((5.4 - show).max(0.0) * 3.0);
        if a > 0.0 {
            let (bx, by, bw, bh) = (118.0, 150.0, 164.0, 44.0);
            // In the blip message box, its tail toward him.
            blip.draw_panel(bx, by - 4.0, bw, bh + 8.0, a);
            blip.fill_triangle((bx + bw, by + 12.0), (bx + bw, by + 28.0), (bx + bw + 40.0, by + 28.0), with_alpha(BLIP_CREAM, a));
            blip.fill_triangle((bx + bw - 2.0, by + 15.0), (bx + bw - 2.0, by + 26.0), (bx + bw + 30.0, by + 26.0), with_alpha(BLIP_INK, a));
            let ink = with_alpha(BLIP_CREAM, a);
            for (line, y) in [(say.0, by + 6.0), (say.1, by + 24.0)] {
                blip.draw_text(line, (bx + bw / 2.0 - blip::font::text_width(line, 2.0) / 2.0 + 1.0).round(), y, 2.0, ink);
            }
        }

        // the prompts, on a band of shadow along the bottom
        for k in 0..12 {
            draw_rectangle(0.0, 452.0 + k as f32 * 8.0, WIN_W as f32, 8.0, c(0.0, 0.0, 0.01, 0.06 * k as f32));
        }
        let by = web::controls();
        blip.draw_start_prompt(440.0);
        blip.draw_centered_outlined(
            by.pick("ARROWS MOVE  SPACE BOLT  Z REVEAL", "STICK MOVE  RED BOLT  BLUE REVEAL", "DRAG TO MOVE  TAP BOLT OR REVEAL"),
            WIN_W as f32 / 2.0,
            500.0,
            2.0,
            c(0.78, 0.76, 0.72, 1.0),
            BLIP_BLACK,
        );
        const TIPS: [&str; 7] = [
            "REVEAL BESIDE A RUNE TO CLEANSE IT",
            "THE SCRYING GLASS SEES WRAITHS",
            "STRIKE THE WHELP FOR DOUBLE",
            "GARGOYLES GLOW BEFORE THEY BREATHE",
            "REVEAL CALLS THE HOUNDS",
            "REVEAL THEN BOLT: A LANCE",
            "MONSTERS MAY DROP POTIONS",
        ];
        // A new tip every four seconds.
        let tip = TIPS[(t / 4.0) as usize % TIPS.len()];
        let fade = ((t / 4.0).fract() * 8.0).min(1.0).min((1.0 - (t / 4.0).fract()) * 8.0);
        blip.draw_centered_outlined(tip, WIN_W as f32 / 2.0, 522.0, 2.0, c(0.86, 0.66, 0.3, fade), with_alpha(BLIP_BLACK, fade));
    }
}

fn potion_color(k: PotionKind) -> Color {
    match k {
        PotionKind::Haste => POTION_HASTE,
        PotionKind::Gold => POTION_GOLD,
        PotionKind::Life => POTION_LIFE,
    }
}

// ---- helpers shared with the game -------------------------------------------------

use std::f32::consts::TAU;

/// Where a torch's flame burns: on the face of its wall, above the floor below.
pub fn torch_flame(tc: Cell) -> (f32, f32) {
    let (x, y) = center(tc);
    (x, y + 4.0)
}

pub fn torch_flicker(t: f32, k: usize) -> f32 {
    let p = k as f32 * 1.7;
    0.86 + 0.08 * (t * 9.0 + p).sin() + 0.06 * (t * 23.0 + p * 2.3).sin()
}

pub fn proj_px(p: &Projectile) -> (f32, f32) {
    let a = center(p.from);
    let b = center(p.tile);
    (lerp(a.0, b.0, p.lerp.min(1.0)), lerp(a.1, b.1, p.lerp.min(1.0)))
}

/// A chamber's title card is black until this share of it is left.
const CARD_DARK: f32 = 0.55;

/// The candles' wicks, in game pixels from the middle of their cell.
const WICKS: [(f32, f32); 5] = [(-6.2, 1.2), (-1.6, -5.4), (3.4, -0.6), (7.4, 4.4), (-3.4, 6.6)];

/// How tall the Warlock is, in game pixels, how he sways, and how high the whelp flies.
const WARLOCK_TALL: f32 = 44.0;
fn warlock_sway(t: f32) -> f32 { (t * 2.5).sin() * 1.5 }
fn whelp_rise(t: f32) -> f32 { (t * 7.0).sin() * 3.0 - 6.0 }

/// The staff crystal's offset from a wizard's centre, for the pose they hold.
pub fn staff_tip(w: &Wizard) -> (f32, f32) {
    let cast = w.cast_t > 0.0;
    match w.facing {
        Dir::Down => if cast { (8.4, -6.0) } else { (8.4, -10.6) },
        Dir::Up => if cast { (-5.4, -16.0) } else { (-7.6, -13.0) },
        Dir::Right => if cast { (14.8, -12.0) } else { (5.6, -14.0) },
        Dir::Left => if cast { (-14.8, -12.0) } else { (-5.6, -14.0) },
    }
}

pub fn wraith_alpha(e: &Enemy, t: f32) -> f32 {
    if e.lunging {
        if e.charge > 0.0 {
            0.35 + 0.65 * (1.0 - e.charge / WRAITH_CHARGE)
        } else {
            1.0
        }
    } else if e.revealed > 0.0 {
        0.9
    } else {
        0.55 + 0.25 * (t * 8.0).sin()
    }
}

/// A tiny rune: one of a few stave shapes, so a ring of them reads as script.
fn draw_glyph(x: f32, y: f32, n: usize, s: f32, col: Color) {
    draw_line(x, y - s, x, y + s, 1.0, col);
    match n % 4 {
        0 => draw_line(x, y - s * 0.4, x + s * 0.7, y - s, 1.0, col),
        1 => {
            draw_line(x, y - s * 0.2, x - s * 0.7, y - s * 0.8, 1.0, col);
            draw_line(x, y - s * 0.2, x + s * 0.7, y - s * 0.8, 1.0, col);
        }
        2 => draw_line(x - s * 0.6, y, x + s * 0.6, y - s * 0.6, 1.0, col),
        _ => {
            draw_line(x, y - s, x + s * 0.6, y - s * 0.3, 1.0, col);
            draw_line(x + s * 0.6, y - s * 0.3, x, y + s * 0.3, 1.0, col);
        }
    }
}

/// Is there a clear line from a light at `(x, y)` to the sample at `(px, py)`?
/// A wall stops the light, except the wall the sample sits in (so wall faces light up).
fn clear_line(walls: &Walls, x: f32, y: f32, px: f32, py: f32) -> bool {
    let (dx, dy) = (px - x, py - y);
    let dist = (dx * dx + dy * dy).sqrt();
    let steps = (dist / 5.0) as i32;
    let lc = Cell { c: (x / CELL as f32) as i32, r: ((y - HUD_H as f32) / CELL as f32) as i32 };
    let tc = Cell { c: (px / CELL as f32) as i32, r: ((py - HUD_H as f32) / CELL as f32) as i32 };
    for s in 1..steps {
        let k = s as f32 / steps as f32;
        let qx = x + dx * k;
        let qy = y + dy * k;
        let cl = Cell { c: (qx / CELL as f32).floor() as i32, r: ((qy - HUD_H as f32) / CELL as f32).floor() as i32 };
        if cl != lc && cl != tc && walls.get(cl.c, cl.r) {
            return false;
        }
    }
    true
}

fn brightness([r, g, b]: [f32; 3]) -> f32 { r * 0.35 + g * 0.45 + b * 0.2 }

/// Light `col` as `ray` brings it.
fn shed(light: &mut [[f32; 3]], from: &mut [[f32; 2]], &(i, much, way): &Ray, col: [f32; 3]) {
    let (l, f) = (&mut light[i as usize], &mut from[i as usize]);
    for k in 0..3 { l[k] += col[k] * much; }
    for k in 0..2 { f[k] += way[k] * brightness(col) * much; }
}

/// The samples a light of radius `r` reaches, how strongly, and the way to it from each.
fn reach(walls: &Walls, x: f32, y: f32, r: f32) -> Vec<Ray> {
    let mut out = Vec::new();
    let lx0 = (((x - r) / SUB_PX).floor() as i32).max(0);
    let lx1 = (((x + r) / SUB_PX).ceil() as i32).min(LW as i32 - 1);
    let ly0 = (((y - HUD_H as f32 - r) / SUB_PX).floor() as i32).max(0);
    let ly1 = (((y - HUD_H as f32 + r) / SUB_PX).ceil() as i32).min(LH as i32 - 1);
    for ly in ly0..=ly1 {
        for lx in lx0..=lx1 {
            let px = (lx as f32 + 0.5) * SUB_PX;
            let py = (ly as f32 + 0.5) * SUB_PX + HUD_H as f32;
            let d = ((px - x).powi(2) + (py - y).powi(2)).sqrt();
            if d >= r {
                continue;
            }
            if !clear_line(walls, x, y, px, py) {
                continue;
            }
            let f = 1.0 - d / r;
            // (A light hangs a little over the floor: right under it nothing is lit from the side.)
            let near = 1.0 / (d + 12.0);
            out.push(((ly as usize * LW + lx as usize) as u32, f * f, [(x - px) * near, (y - py) * near]));
        }
    }
    out
}

/// A band of light `w` wide around radius `r`, ignoring walls.
fn add_ring(light: &mut [[f32; 3]], from: &mut [[f32; 2]], x: f32, y: f32, r: f32, w: f32, col: [f32; 3]) {
    for ly in 0..LH {
        for lx in 0..LW {
            let px = (lx as f32 + 0.5) * SUB_PX;
            let py = (ly as f32 + 0.5) * SUB_PX + HUD_H as f32;
            let d = ((px - x).powi(2) + (py - y).powi(2)).sqrt();
            let off = (d - r).abs();
            if off < w && d <= r + w {
                let k = 1.0 - off / w;
                // inside the band the light lingers a little
                let k = if d < r { k.max(0.25) } else { k };
                shed(light, from, &((ly * LW + lx) as u32, k, [(x - px) / (d + 12.0), (y - py) / (d + 12.0)]), col);
            }
        }
    }
}

/// The frame a monster is struck down in.
pub fn portrait(kind: EnemyKind) -> (At, u32) {
    match kind {
        EnemyKind::Imp => (sheet::IMP, 0),
        EnemyKind::Wraith => (sheet::WRAITH, 3),
        EnemyKind::Spellhound => (sheet::HOUND, 2),
        EnemyKind::Gargoyle => (sheet::GARGOYLE, 2),
    }
}

pub fn chamber_name(g: &Game) -> &'static str {
    if g.state == State::Bonus {
        return "THE SPELL CIRCLE";
    }
    room_name(g.sess.level)
}
