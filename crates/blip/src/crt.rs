//! The cabinet's CRT: the curved-glass, scanline and seal shaders (GLSL ES 1.00, for WebGL 1) that `Blip` draws the
//! finished frame through, and the CPU twin of the glass's curve.

use macroquad::math::{vec2, Vec2};
use macroquad::material::{load_material, Material, MaterialParams};
use macroquad::miniquad::{ShaderSource, UniformDesc, UniformType};

/// CPU twin of the shader's `curve()`: screen UV -> the picture UV drawn there.
pub(crate) fn curve(p: Vec2) -> Vec2 {
    let p = p * 2.0 - 1.0;
    let off = vec2(p.y.abs() / 12.0, p.x.abs() / 11.0);
    let p = (p + p * off * off) * 0.99;
    p * 0.5 + 0.5
}

pub(crate) const SEAL_FRAGMENT: &str = r"#version 100
void main() { gl_FragColor = vec4(0.0, 0.0, 0.0, 1.0); }
";

pub(crate) const CRT_VERTEX: &str = r"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying highp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
}
";

// Fragment floats are highp where the device has it: mediump can be 16 bits
// (NVIDIA's GLES is), too coarse for screen coordinates on a big canvas.
pub(crate) const CRT_FRAGMENT: &str = r"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif

varying vec2 uv;
varying lowp vec4 color;

uniform sampler2D Texture;
uniform vec4 _Time;
uniform vec2 ScreenSize;
uniform float Bloom;

// Bow 0..1 UVs into a convex tube (larger divisors = flatter); the <1 scale
// pulls the picture back so the pushed corners stay in range and the whole
// game, corners and HUD row included, stays visible.
vec2 curve(vec2 p) {
    p = p * 2.0 - 1.0;
    vec2 off = abs(p.yx) / vec2(12.0, 11.0);
    p = p + p * off * off;
    p *= 0.99;
    return p * 0.5 + 0.5;
}

// Cheap ordered dither against 8-bit banding in the dark gradients. The pixel
// is wrapped to a 64px cell: unwrapped, the dot product passes the 16-bit
// float limit toward the top right of a 1080p canvas and the result is NaN.
float dither(vec2 p) {
    return fract(sin(dot(mod(floor(p), 64.0), vec2(12.9898, 78.233))) * 43758.5453);
}

void main() {
    // The offscreen composite is stored y-flipped relative to the screen; undo
    // that here (a clean full flip, no half-texel offset from DrawTextureParams).
    vec2 fuv = vec2(uv.x, 1.0 - uv.y);

    vec2 cuv = curve(fuv);

    // The edge fade runs outward from the 0..1 boundary only, so every game
    // pixel is drawn at full weight.
    vec2 lo = smoothstep(vec2(-0.006), vec2(0.0), cuv);
    vec2 hi = smoothstep(vec2(-0.006), vec2(0.0), vec2(1.0) - cuv);
    float mask = lo.x * lo.y * hi.x * hi.y;

    vec3 col = texture2D(Texture, cuv).rgb;

    // ---- phosphor bloom: blur a ring of taps, keep the bright part, add back ----
    vec2 px = 1.0 / ScreenSize;
    vec3 b = vec3(0.0);
    b += texture2D(Texture, cuv + vec2( 1.5,  0.5) * px * 2.0).rgb;
    b += texture2D(Texture, cuv + vec2(-1.5, -0.5) * px * 2.0).rgb;
    b += texture2D(Texture, cuv + vec2( 0.5, -1.5) * px * 2.0).rgb;
    b += texture2D(Texture, cuv + vec2(-0.5,  1.5) * px * 2.0).rgb;
    b += texture2D(Texture, cuv + vec2( 2.5,  1.5) * px * 4.0).rgb;
    b += texture2D(Texture, cuv + vec2(-2.5, -1.5) * px * 4.0).rgb;
    b += texture2D(Texture, cuv + vec2( 1.5, -2.5) * px * 4.0).rgb;
    b += texture2D(Texture, cuv + vec2(-1.5,  2.5) * px * 4.0).rgb;
    b *= 0.125;
    col += max(b - 0.5, 0.0) * 0.7 * Bloom;

    // ---- tube vignette ----
    // Radial, easing only the last sliver near the glass edge, so corner HUD
    // text stays readable.
    float d = distance(cuv, vec2(0.5, 0.5));
    float vig = 1.0 - smoothstep(0.62, 1.02, d) * 0.42;
    col *= vig;

    // ---- glare on the glass (flat fuv, so it doesn't move with the curve) ----
    // Scaled by the pixel's own brightness so it only shows over lit phosphor —
    // over the black background it stays exactly black and can't band.
    float glare = smoothstep(0.7, 0.05,
        distance(fuv * vec2(1.0, 1.3), vec2(0.32, 0.30 * 1.3)));
    col += glare * 0.1 * dot(col, vec3(0.333));

    // gentle mains-hum brightness flicker
    col *= 1.0 + 0.002 * sin(_Time.x * 10.7);

    // dither the near-black gradients so the vignette doesn't step
    col += (dither(gl_FragCoord.xy) - 0.5) * (1.0 / 255.0);

    gl_FragColor = vec4(col * color.rgb * mask, 1.0);
}
";

// Interlaced scanlines in the main blit's fragment shader, not a rectangle
// per screen row (hundreds of draw calls on a tall window). Reuses
// CRT_VERTEX.
pub(crate) const SCANLINE_FRAGMENT: &str = r"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif

varying vec2 uv;
varying lowp vec4 color;

uniform sampler2D Texture;
uniform float InterlaceField; // 0.0 or 1.0, flips every frame (Blip::interlace_field)
uniform float FieldDim;       // the fading field's share of its light (Blip::set_interlace)
uniform float Row;            // how many of the screen's pixels a line is high: 3 on a phone of three to a point

void main() {
    vec3 col = texture2D(Texture, uv).rgb;

    // The light a fading row gives up goes to the lit one, up to white, as a tube's beam widens where it is bright:
    // two rows together keep the picture's own brightness. (Only dimmed, Brawler lost a third of its light.)
    vec3 lit = min(col * (2.0 - FieldDim), 1.0);
    if (mod(floor(gl_FragCoord.y / Row), 2.0) == InterlaceField) lit = 2.0 * col - lit;

    gl_FragColor = vec4(lit * color.rgb, 1.0);
}
";

/// The curved-glass post-process, or None if it does not compile.
pub(crate) fn glass() -> Option<Material> {
    load_material(
        ShaderSource::Glsl { vertex: CRT_VERTEX, fragment: CRT_FRAGMENT },
        MaterialParams {
            uniforms: vec![UniformDesc::new("ScreenSize", UniformType::Float2),
                           UniformDesc::new("Bloom", UniformType::Float1)],
            ..Default::default()
        },
    )
    .ok()
}

/// Seals the frame's alpha to 1 (writes alpha only): a translucent shape lowers the target's alpha where it
/// blends, and the frame is then blitted with alpha onto black, so glass and glows came out darkened.
pub(crate) fn seal() -> Option<Material> {
    load_material(
        ShaderSource::Glsl { vertex: CRT_VERTEX, fragment: SEAL_FRAGMENT },
        MaterialParams {
            pipeline_params: macroquad::miniquad::PipelineParams {
                color_write: (false, false, false, true),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .ok()
}

/// The interlaced scanlines laid over the picture.
pub(crate) fn scanlines() -> Option<Material> {
    load_material(
        ShaderSource::Glsl { vertex: CRT_VERTEX, fragment: SCANLINE_FRAGMENT },
        MaterialParams {
            uniforms: vec![
                UniformDesc::new("InterlaceField", UniformType::Float1),
                UniformDesc::new("FieldDim", UniformType::Float1),
                UniformDesc::new("Row", UniformType::Float1),
            ],
            ..Default::default()
        },
    )
    .ok()
}

/// A plain copy, unblended: the canvas's own alpha is not to darken what it is copied onto.
pub(crate) const COPY_FRAGMENT: &str = r"#version 100
precision mediump float;
varying highp vec2 uv;
uniform sampler2D Texture;
void main() { gl_FragColor = vec4(texture2D(Texture, uv).rgb, 1.0); }
";

/// Speed: the picture smeared outward from `Centre` (texture coordinates), more the farther out, the middle kept
/// sharp; toward the edges the colour drains to grey and the light dims, as sight narrows under a strong push.
pub(crate) const SPEED_FRAGMENT: &str = r"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying highp vec2 uv;
uniform sampler2D Texture;
uniform vec2 Centre;
uniform float Amount;
uniform float Aspect;
void main() {
    vec2 d = uv - Centre;
    float r = length(d * vec2(Aspect, 1.0));
    float out_ = smoothstep(0.1, 0.7, r) * Amount;
    vec3 acc = vec3(0.0);
    for (int i = 0; i < 12; i++) {
        float t = float(i) / 11.0;
        acc += texture2D(Texture, Centre + d * (1.0 - out_ * 0.16 * t)).rgb;
    }
    acc /= 12.0;
    float grey = dot(acc, vec3(0.299, 0.587, 0.114));
    vec3 c = mix(acc, vec3(grey), min(1.0, out_ * 1.1));
    c *= 1.0 - smoothstep(0.3, 0.85, r) * Amount * 0.8;
    gl_FragColor = vec4(c, 1.0);
}
";

/// The copy and the speed blur (Blip::speed_blur), or None if they do not compile.
pub(crate) fn speed() -> Option<(Material, Material)> {
    let copy = load_material(ShaderSource::Glsl { vertex: CRT_VERTEX, fragment: COPY_FRAGMENT }, MaterialParams::default()).ok()?;
    let blur = load_material(
        ShaderSource::Glsl { vertex: CRT_VERTEX, fragment: SPEED_FRAGMENT },
        MaterialParams {
            uniforms: vec![
                UniformDesc::new("Centre", UniformType::Float2),
                UniformDesc::new("Amount", UniformType::Float1),
                UniformDesc::new("Aspect", UniformType::Float1),
            ],
            ..Default::default()
        },
    )
    .ok()?;
    Some((copy, blur))
}

/// Steps taken out of edges: where the brightness changes, the picture is averaged along the edge and not across it
/// (after FXAA; Timothy Lottes, 2009).
const SMOOTH_FRAGMENT: &str = r"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying highp vec2 uv;
uniform sampler2D Texture;
uniform vec2 Texel;
float bright(vec2 d) { return dot(texture2D(Texture, uv + d * Texel).rgb, vec3(0.299, 0.587, 0.114)); }
void main() {
    vec3 here = texture2D(Texture, uv).rgb;
    float m = dot(here, vec3(0.299, 0.587, 0.114));
    float a = bright(vec2(-1.0, -1.0)), b = bright(vec2(1.0, -1.0)), c = bright(vec2(-1.0, 1.0)), d = bright(vec2(1.0, 1.0));
    float low = min(m, min(min(a, b), min(c, d))), high = max(m, max(max(a, b), max(c, d)));
    if (high - low < max(0.04, high * 0.12)) { gl_FragColor = vec4(here, 1.0); return; }
    vec2 along = vec2((c + d) - (a + b), (a + c) - (b + d));
    float least = max((a + b + c + d) * 0.03, 0.008);
    along = clamp(along / (min(abs(along.x), abs(along.y)) + least), -6.0, 6.0) * Texel;
    vec3 near = 0.5 * (texture2D(Texture, uv - along / 6.0).rgb + texture2D(Texture, uv + along / 6.0).rgb);
    vec3 far = 0.5 * near + 0.25 * (texture2D(Texture, uv - along * 0.5).rgb + texture2D(Texture, uv + along * 0.5).rgb);
    float f = dot(far, vec3(0.299, 0.587, 0.114));
    gl_FragColor = vec4(f < low || f > high ? near : far, 1.0);
}
";

/// The smoothing of edges (Blip::smooth_edges), or None if it does not compile.
pub(crate) fn smooth() -> Option<Material> {
    load_material(ShaderSource::Glsl { vertex: CRT_VERTEX, fragment: SMOOTH_FRAGMENT },
        MaterialParams { uniforms: vec![UniformDesc::new("Texel", UniformType::Float2)], ..Default::default() }).ok()
}
