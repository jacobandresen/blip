//! Solid figures on the canvas: triangles with a picture on them, lit point by point.

use macroquad::material::{gl_use_default_material, gl_use_material, load_material, Material, MaterialParams};
use macroquad::miniquad::{ShaderSource, UniformDesc, UniformType};
use macroquad::models::Vertex;
use macroquad::texture::Texture2D;
use macroquad::window::get_internal_gl;

use crate::Blip;

/// The light a solid is drawn in. Ways are toward the light, in canvas directions but with y up and z toward the viewer.
#[derive(Copy, Clone, Debug)]
pub struct Light {
    /// Where the main light is.
    pub way: (f32, f32, f32),
    /// Its colour; 1 is a white wall in full light.
    pub key: (f32, f32, f32),
    /// The light from above, that has no one place.
    pub sky: (f32, f32, f32),
    /// The light thrown back by the ground.
    pub ground: (f32, f32, f32),
    /// The light from behind, which draws the edges out of the background.
    pub rim: (f32, f32, f32),
    /// Everything is taken this far (the last number, 0 to 1) toward a colour.
    pub toward: (f32, f32, f32, f32),
}

const VERTEX: &str = r"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;
varying highp vec2 uv;
varying lowp vec4 tint;
varying mediump vec4 way;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position.xy, 0.0, 1.0);
    gl_Position.z = position.z;
    uv = texcoord;
    tint = color0 / 255.0;
    way = normal;
}
";

// The picture is in the eye's scale of brightness and light adds up in its own, so colours are squared, lit and rooted.
// Between a fifth and a half shiny is skin: light goes into it and comes out red past the edge of the shadow, and what shines on it is
// broad and faint (a narrow gleam made it plastic).
const FRAGMENT: &str = r"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying highp vec2 uv;
varying lowp vec4 tint;
varying mediump vec4 way;
uniform sampler2D Texture;
uniform vec3 Way;
uniform vec3 Key;
uniform vec3 Sky;
uniform vec3 Ground;
uniform vec3 Rim;
uniform vec4 Toward;
void main() {
    // (Sharper than the smooth picture would be: a face is thirty points high.)
    vec4 own = texture2D(Texture, uv, -0.9);
    float alpha = own.a * tint.a;
    if (alpha < 0.3) discard;
    // (A clear place of a picture is white: its share comes off again, or hair had white specks along its edges.)
    own.rgb = max(own.rgb - (1.0 - own.a), 0.0) / own.a;
    vec3 n = normalize(way.xyz);
    // (A little past edge on is still the front: turned over, the outline sparkled.)
    if (n.z < -0.3) n = -n;
    n.z = max(n.z, 0.0);
    float shine = way.w;
    float skin = smoothstep(0.2, 0.3, shine) * (1.0 - smoothstep(0.5, 0.6, shine));
    vec3 body = own.rgb * own.rgb * tint.rgb;
    float turn = dot(n, Way);
    vec3 soft = vec3(0.08) + skin * vec3(0.20, 0.09, 0.05);
    vec3 lit = clamp((turn + soft) / (1.0 + soft), 0.0, 1.0);
    vec3 light = Key * lit + mix(Ground, Sky, 0.5 + 0.5 * n.y);
    vec3 half_way = normalize(Way + vec3(0.0, 0.0, 1.0));
    float gleam = pow(max(dot(n, half_way), 0.0), mix(mix(7.0, 70.0, shine), 13.0, skin)) * shine * mix(0.35, 1.2, shine) * (1.0 - 0.5 * skin) * max(turn, 0.0);
    float edge = 1.0 - max(n.z, 0.0);
    float rim = edge * edge * (0.25 + 0.75 * max(n.y, 0.0));
    vec3 c = body * light + Key * gleam * 0.55 + Rim * rim * (0.04 + body);
    c = c * (1.0 + 0.12 * c) / (0.9 + 0.32 * c);
    c = mix(sqrt(clamp(c, 0.0, 1.0)), Toward.rgb, Toward.a);
    gl_FragColor = vec4(c, alpha);
}
";

/// How many solids a cleared canvas has room for before each other, and how deep each is, in game pixels.
const SOLIDS: u32 = 64;
const DEEP: f32 = 128.0;

std::thread_local! {
    static DRAWN: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    static SOLID: std::cell::OnceCell<Option<Material>> = const { std::cell::OnceCell::new() };
}

/// The canvas is cleared, and how near its points are with it.
pub(crate) fn cleared() { DRAWN.set(0); }

fn solid() -> Option<Material> {
    let uniforms = ["Way", "Key", "Sky", "Ground", "Rim"].into_iter().map(|n| UniformDesc::new(n, UniformType::Float3))
        .chain([UniformDesc::new("Toward", UniformType::Float4)]).collect();
    // (Laid over what is there as everything else is: hair and torn cloth have soft edges.)
    use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Comparison, Equation, PipelineParams};
    let over = BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::OneMinusValue(BlendValue::SourceAlpha));
    load_material(ShaderSource::Glsl { vertex: VERTEX, fragment: FRAGMENT },
        MaterialParams { uniforms, pipeline_params: PipelineParams { color_blend: Some(over), depth_test: Comparison::LessOrEqual, depth_write: true, ..Default::default() }, ..Default::default() }).ok()
}

impl Blip {
    /// Draw the triangles of a solid over what is there; on a fine canvas (`set_fine`) what is nearer hides what is farther,
    /// elsewhere what comes later. A corner's z is how near it is, up to 64 game pixels either way of 0, its `normal` the way
    /// the surface faces there (y up, z toward the viewer) and how much it shines (0 cloth, about 0.4 skin, 1 glass); its
    /// colour multiplies the picture's.
    pub fn draw_solid(&self, picture: &Texture2D, mut corners: Vec<Vertex>, triangles: &[u16], light: &Light) {
        // Every solid has a slice of the depth to itself, nearer than those before it.
        let n = DRAWN.replace((DRAWN.get() + 1).min(SOLIDS - 1)) as f32;
        for v in &mut corners { v.position.z = 1.0 - 2.0 * (n + 0.5 + (v.position.z / DEEP).clamp(-0.49, 0.49)) / SOLIDS as f32; }
        SOLID.with(|m| {
            let m = m.get_or_init(solid);
            if let Some(m) = m {
                gl_use_material(m);
                for (name, v) in [("Way", light.way), ("Key", light.key), ("Sky", light.sky), ("Ground", light.ground), ("Rim", light.rim)] { m.set_uniform(name, [v.0, v.1, v.2]); }
                let t = light.toward;
                m.set_uniform("Toward", [t.0, t.1, t.2, t.3]);
            }
            // SAFETY: the context lives as long as the window, and nothing else holds it here.
            let gl = unsafe { get_internal_gl() }.quad_gl;
            gl.texture(Some(picture));
            gl.draw_mode(macroquad::prelude::DrawMode::Triangles);
            // (A draw call holds 5000 indices.)
            for part in triangles.chunks(4800) { gl.geometry(&corners, part); }
            if m.is_some() { gl_use_default_material(); }
        });
    }
}
