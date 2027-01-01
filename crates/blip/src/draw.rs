//! Drawing primitives, as `Blip` methods over macroquad's shape and texture API.
//! All coordinates are in virtual-canvas pixels. The canvas origin (0, 0) is the top-left corner.

use macroquad::color::{Color, WHITE};
use macroquad::math::{vec2, Rect};
use macroquad::models::{draw_mesh, Mesh, Vertex};
use macroquad::shapes::{
    draw_circle, draw_circle_lines, draw_ellipse, draw_ellipse_lines, draw_line, draw_rectangle, draw_rectangle_lines,
    draw_triangle,
};
use macroquad::texture::{draw_texture_ex, DrawTextureParams, Texture2D};
use macroquad::window::clear_background;

use crate::color::{with_alpha, BLIP_CREAM};
use crate::math::{scatter, wrap};
use crate::Blip;
use std::f32::consts::TAU;

/// A point of a sheet with a picture on it: where it is, where on the picture that is (0 to 1 each way) and the colour it is multiplied by.
pub type SheetPoint = ((f32, f32), (f32, f32), Color);

impl Blip {
    /// Fill the canvas with a solid colour. Call this at the start of your draw pass.
    pub fn clear(&self, c: Color) { clear_background(c); crate::lit::cleared(); }

    /// Draw a solid filled rectangle.
    pub fn fill_rect(&self, x: f32, y: f32, w: f32, h: f32, c: Color) { draw_rectangle(x, y, w, h, c); }

    /// Fill a rectangle with `bands` flat stripes top to bottom, each the colour `at(k)` gives for its place `k`
    /// (0 at the top band, 1 at the bottom): a sky, a sea, a gradient that reads as pixel art.
    pub fn fill_bands(&self, x: f32, y: f32, w: f32, h: f32, bands: usize, at: impl Fn(f32) -> Color) {
        if bands == 0 { return; }
        let bh = h / bands as f32;
        for i in 0..bands {
            let k = if bands == 1 { 0.0 } else { i as f32 / (bands - 1) as f32 };
            draw_rectangle(x, y + i as f32 * bh, w, bh + 1.0, at(k));
        }
    }

    /// Draw a 1-pixel outline rectangle (no fill).
    pub fn draw_rect(&self, x: f32, y: f32, w: f32, h: f32, c: Color) { draw_rectangle_lines(x, y, w, h, 1.0, c); }

    /// Draw a circle outline with the given radius and line width.
    pub fn draw_circle(&self, cx: f32, cy: f32, r: f32, width: f32, c: Color) {
        draw_circle_lines(cx, cy, r.max(0.0), width.max(0.0), c);
    }

    /// Draw a 1-pixel line between two points.
    pub fn draw_line(&self, x1: f32, y1: f32, x2: f32, y2: f32, c: Color) { draw_line(x1, y1, x2, y2, 1.0, c); }

    /// Draw a line of arbitrary thickness between two points.
    pub fn draw_line_ex(&self, x1: f32, y1: f32, x2: f32, y2: f32, thickness: f32, c: Color) {
        draw_line(x1, y1, x2, y2, thickness, c);
    }

    /// Join points in order; a marked endpoint selects the alternate colour.
    pub fn draw_polyline(&self, points: impl IntoIterator<Item = (f32, f32, bool)>, thickness: f32, color: Color,
        alternate: Color) {
        let mut previous = None;
        for (x, y, marked) in points {
            if let Some((px, py, was_marked)) = previous {
                self.draw_line_ex(px, py, x, y, thickness, if marked || was_marked { alternate } else { color });
            }
            previous = Some((x, y, marked));
        }
    }

    /// Draw a glowing line: a soft wide halo under a bright hairline core. Use for vector silhouettes (ship
    /// outlines, asteroid edges) that should read as "lit up" against a black background.
    pub fn draw_glow_line(&self, x1: f32, y1: f32, x2: f32, y2: f32, c: Color) {
        let (halo, mid) = glow_colors(c, 0.16);
        draw_line(x1, y1, x2, y2, 6.0, halo);
        draw_line(x1, y1, x2, y2, 2.5, mid);
        draw_line(x1, y1, x2, y2, 1.0, c);
    }

    /// Draw a solid filled circle. (`cx`, `cy`) is the centre, `r` is the radius.
    pub fn fill_circle(&self, cx: f32, cy: f32, r: f32, c: Color) { draw_circle(cx, cy, r, c); }

    /// Draw a solid filled ellipse centred on (`cx`, `cy`) with radii (`rx`, `ry`), rotated `rotation` degrees.
    pub fn fill_ellipse(&self, cx: f32, cy: f32, rx: f32, ry: f32, rotation: f32, c: Color) {
        draw_ellipse(cx, cy, rx, ry, rotation, c);
    }

    /// Draw an ellipse outline centred on (`cx`, `cy`) with radii (`rx`, `ry`), rotated `rotation` degrees.
    pub fn draw_ellipse(&self, cx: f32, cy: f32, rx: f32, ry: f32, rotation: f32, width: f32, c: Color) {
        draw_ellipse_lines(cx, cy, rx, ry, rotation, width, c);
    }

    /// Draw a capsule from (`x1`, `y1`) to (`x2`, `y2`), tapering from `r1` to `r2`.
    pub fn fill_capsule(&self, x1: f32, y1: f32, x2: f32, y2: f32, r1: f32, r2: f32, c: Color) {
        let (dx, dy) = (x2 - x1, y2 - y1);
        let len = (dx * dx + dy * dy).sqrt();
        // One end inside the other: only the bigger circle shows.
        if len <= (r1 - r2).abs() + 0.01 {
            if r1 >= r2 { draw_circle(x1, y1, r1, c) } else { draw_circle(x2, y2, r2, c) }
            return;
        }
        // One outline round both ends, as a fan: each end is the arc between the outer tangents, which touch the
        // circles where the normal makes an angle of acos((r1 - r2) / len) with the axis. (A strip and two whole
        // circles hid half of each circle and took twice the triangles.)
        let tilt = ((r1 - r2) / len).acos();
        let along = dy.atan2(dx);
        let mut vertices = Vec::with_capacity(22);
        for (x, y, r, from, span) in [
            (x1, y1, r1, along + tilt, TAU - 2.0 * tilt),
            (x2, y2, r2, along - tilt, 2.0 * tilt),
        ] {
            // (An end under 2.5 pixels shows no more than five sides.)
            let sides = if r < 2.5 { 5 } else { 10 };
            for i in 0..=sides {
                let (s, c0) = (from + span * i as f32 / sides as f32).sin_cos();
                vertices.push(Vertex::new(x + r * c0, y + r * s, 0.0, 0.0, 0.0, c));
            }
        }
        let indices = (1..vertices.len() as u16 - 1).flat_map(|i| [0, i, i + 1]).collect();
        draw_mesh(&Mesh { vertices, indices, texture: None });
    }

    /// A sheet of points, `rows` to a column, each with its own colour and the colours blended between them: a rounded,
    /// lit surface. Later columns lie over earlier ones.
    pub fn fill_sheet(&self, rows: usize, points: &[((f32, f32), Color)]) {
        sheet(None, rows, points.iter().map(|&((x, y), c)| Vertex::new(x, y, 0.0, 0.0, 0.0, c)).collect());
    }

    /// The same with a `picture` on it.
    pub fn draw_sheet(&self, picture: &Texture2D, rows: usize, points: &[SheetPoint]) {
        sheet(Some(picture), rows, points.iter().map(|&((x, y), (u, v), c)| Vertex::new(x, y, 0.0, u, v, c)).collect());
    }

    /// Fill the triangle `a`, `b`, `c`.
    pub fn fill_triangle(&self, a: (f32, f32), b: (f32, f32), c: (f32, f32), col: Color) {
        draw_triangle(a.into(), b.into(), c.into(), col);
    }

    /// A five-pointed star round (`x`, `y`), its points at `r`, turned clockwise by `turn` radians from upright.
    pub fn fill_star(&self, x: f32, y: f32, r: f32, turn: f32, col: Color) {
        let at = |k: i32| {
            let (a, r) = (turn + k as f32 * std::f32::consts::PI / 5.0, if k % 2 == 0 { r } else { r * 0.45 });
            (x + a.sin() * r, y - a.cos() * r)
        };
        for k in 0..10 { self.fill_triangle(at(k), at(k + 1), (x, y), col); }
    }

    /// Fill the quad `a`, `b`, `c`, `d` (convex, in order round it) as two triangles.
    pub fn fill_quad(&self, a: (f32, f32), b: (f32, f32), c: (f32, f32), d: (f32, f32), col: Color) {
        self.fill_triangle(a, b, c, col);
        self.fill_triangle(a, c, d, col);
    }

    /// Fill the polygon `pts` (in order round it, star-shaped about `centre`) as a fan from `centre`.
    pub fn fill_fan(&self, centre: (f32, f32), pts: &[(f32, f32)], col: Color) {
        for k in 0..pts.len() {
            self.fill_triangle(centre, pts[k], pts[(k + 1) % pts.len()], col);
        }
    }

    /// Draw `rays` alternating wedges from (`cx`, `cy`) to `reach`, starting at `turn`.
    /// Even ray counts cover the full circle.
    pub fn fill_sunburst(&self, cx: f32, cy: f32, rays: usize, turn: f32, reach: f32, colors: [Color; 2]) {
        if rays == 0 || reach <= 0.0 { return; }
        let step = TAU / rays as f32;
        let half = step * 0.5;
        for j in 0..rays {
            let c = colors[j % 2];
            if c.a <= 0.0 { continue; }
            let a0 = turn + j as f32 * step - half;
            let a1 = a0 + step;
            self.fill_triangle((cx, cy), (cx + a0.cos() * reach, cy + a0.sin() * reach),
                (cx + a1.cos() * reach, cy + a1.sin() * reach), c);
        }
    }

    /// Draw a soft glowing circle: a faint wide halo under a bright core. Good for thruster flames, muzzle
    /// flashes, and explosion particles.
    pub fn fill_glow_circle(&self, cx: f32, cy: f32, r: f32, c: Color) {
        self.fill_soft_circle(cx, cy, r * 2.6, with_alpha(c, c.a * 0.75));
        draw_circle(cx, cy, r, c);
    }

    /// Fill a circle of light: `c` at the middle, thinning to nothing at `r` with no edge to see.
    pub fn fill_soft_circle(&self, cx: f32, cy: f32, r: f32, c: Color) {
        const SIDES: u16 = 28;
        // Rings as (how far out, how strong): straight lines between them follow (1 - d)^2 closely enough to look round.
        const RINGS: [(f32, f32); 4] = [(0.25, 0.56), (0.5, 0.25), (0.75, 0.06), (1.0, 0.0)];
        let mut vertices = Vec::with_capacity(1 + RINGS.len() * SIDES as usize);
        vertices.push(Vertex::new(cx, cy, 0.0, 0.0, 0.0, c));
        for (out, lit) in RINGS {
            for i in 0..SIDES {
                let (s, k) = (TAU * i as f32 / SIDES as f32).sin_cos();
                vertices.push(Vertex::new(cx + r * out * k, cy + r * out * s, 0.0, 0.0, 0.0, with_alpha(c, c.a * lit)));
            }
        }
        let mut indices = Vec::with_capacity(SIDES as usize * 3 * (2 * RINGS.len() - 1));
        for i in 0..SIDES {
            let next = (i + 1) % SIDES;
            indices.extend([0, 1 + i, 1 + next]);
            for ring in 1..RINGS.len() as u16 {
                let (inner, outer) = (1 + (ring - 1) * SIDES, 1 + ring * SIDES);
                indices.extend([inner + i, outer + i, outer + next, inner + i, outer + next, inner + next]);
            }
        }
        draw_mesh(&Mesh { vertices, indices, texture: None });
    }

    /// Draw a soft overhead spotlight pool: lifts the centre of an arena or tabletop without washing out the edges.
    pub fn fill_spotlight(&self, cx: f32, cy: f32, r: f32, c: Color) {
        self.fill_soft_circle(cx, cy, r * 1.4, with_alpha(c, c.a * 2.0));
    }

    /// Draw recessed inner-wall shadows along the top and sides of a sunken court or pit.
    pub fn fill_inset_shadow(&self, x: f32, y: f32, w: f32, h: f32, depth: f32, a: f32) {
        let top = Color::new(0.0, 0.0, 0.02, a);
        let side = Color::new(0.0, 0.0, 0.02, a * 0.85);
        draw_rectangle(x, y, w, depth, top);
        draw_rectangle(x, y, depth * 0.85, h, side);
        draw_rectangle(x + w - depth * 0.85, y, depth * 0.85, h, side);
    }

    /// Draw a deterministic twinkling starfield across `(x, y, w, h)` with subtle warm/cool star tints and
    /// soft halos on the brightest stars. Pass non-zero `drift` for slow parallax motion.
    pub fn draw_starfield(&self, x: f32, y: f32, w: f32, h: f32, count: usize, salt: u32, t: f32, drift: (f32, f32)) {
        for i in 0..count {
            let sx = scatter(i, salt ^ 0x11);
            let sy = scatter(i, salt ^ 0x23);
            let layer = (i % 3) as f32;
            let spd = 0.4 + layer * 0.6;
            let px = x + wrap(sx * w + t * drift.0 * spd, 0.0, w);
            let py = y + wrap(sy * h + t * drift.1 * spd, 0.0, h);
            let tw = 0.45 + 0.55 * (t * (0.9 + scatter(i, salt ^ 0x37) * 1.8) + i as f32 * 1.7).sin();
            let bright = layer == 2.0 && i % 5 == 0;
            let s = if bright { 2.0 } else { 1.0 };
            let a = (0.28 + layer * 0.18) * tw;
            let col = match i % 4 {
                0 => Color::new(0.80, 0.89, 1.0, a),
                1 => Color::new(1.0, 0.91, 0.76, a),
                _ => with_alpha(BLIP_CREAM, a),
            };
            if bright { draw_circle(px.round() + 1.0, py.round() + 1.0, 2.8, with_alpha(col, a * 0.22)); }
            draw_rectangle(px.round(), py.round(), s, s, col);
        }
    }

    /// Draw a texture stretched to fill the given rectangle.
    pub fn draw_texture(&self, tex: &Texture2D, x: f32, y: f32, w: f32, h: f32) {
        self.draw_texture_tinted(tex, x, y, w, h, WHITE);
    }

    /// Draw a texture stretched to fill the given rectangle, multiplied by a tint colour: hit flashes,
    /// transparency, palette swaps.
    pub fn draw_texture_tinted(&self, tex: &Texture2D, x: f32, y: f32, w: f32, h: f32, tint: Color) {
        draw_texture_ex(tex, x, y, tint, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    }

    /// The same, mirrored when `face` is negative: a figure drawn facing right turns to the way it is going.
    pub fn draw_texture_facing(&self, tex: &Texture2D, x: f32, y: f32, w: f32, h: f32, tint: Color, face: f32) {
        let params = DrawTextureParams { dest_size: Some(vec2(w, h)), flip_x: face < 0.0, ..Default::default() };
        draw_texture_ex(tex, x, y, tint, params);
    }

    /// Draw cell (`col`, `row`) of a `cols` x `rows` sprite sheet, rotated by `rotation` radians (clockwise)
    /// about its centre.
    pub fn draw_texture_cell(&self, tex: &Texture2D, col: u32, cols: u32, row: u32, rows: u32,
        x: f32, y: f32, w: f32, h: f32, rotation: f32) {
        let (cw, ch) = (tex.width() / cols as f32, tex.height() / rows as f32);
        draw_texture_ex(tex, x, y, WHITE, DrawTextureParams {
            dest_size: Some(vec2(w, h)),
            source: Some(Rect::new(cw * col as f32, ch * row as f32, cw, ch)),
            rotation,
            ..Default::default()
        });
    }

    /// Draw the `(sx, sy, sw, sh)` pixel region of a texture into the given rectangle; a negative `w` mirrors it.
    pub fn draw_texture_region(&self, tex: &Texture2D, sx: f32, sy: f32, sw: f32, sh: f32,
        x: f32, y: f32, w: f32, h: f32) {
        draw_texture_ex(tex, x, y, WHITE, DrawTextureParams {
            dest_size: Some(vec2(w.abs(), h)),
            source: Some(Rect::new(sx, sy, sw, sh)),
            flip_x: w < 0.0,
            ..Default::default()
        });
    }
}

fn sheet(texture: Option<&Texture2D>, rows: usize, points: Vec<Vertex>) {
    if rows < 2 { return; }
    // (A draw call holds 5000 indices; a longer sheet goes in pieces that share a column.)
    let step = (4900 / (6 * (rows - 1))).max(1);
    let cols = points.len() / rows;
    for from in (0..cols.saturating_sub(1)).step_by(step) {
        let to = (from + step).min(cols - 1);
        let vertices = points[from * rows..(to + 1) * rows].to_vec();
        let r = rows as u16;
        let mut indices = Vec::with_capacity(6 * (to - from) * (rows - 1));
        for a in (0..(to - from) as u16).flat_map(|c| c * r..(c + 1) * r - 1) { indices.extend([a, a + r, a + 1, a + r, a + r + 1, a + 1]); }
        draw_mesh(&Mesh { vertices, indices, texture: texture.cloned() });
    }
}

fn glow_colors(c: Color, halo_alpha: f32) -> (Color, Color) {
    (with_alpha(c, c.a * halo_alpha), with_alpha(c, c.a * 0.35))
}

/// Decode a PNG (usually `include_bytes!`) into a texture that keeps crisp
/// pixels when scaled: for pixel art.
pub fn load_png(bytes: &[u8]) -> Texture2D {
    let tex = Texture2D::from_file_with_format(bytes, Some(macroquad::prelude::ImageFormat::Png));
    tex.set_filter(macroquad::texture::FilterMode::Nearest);
    tex
}

/// The same, smoothed when scaled: for shaded sprites and soft edges.
pub fn load_png_smooth(bytes: &[u8]) -> Texture2D {
    let tex = load_png(bytes);
    tex.set_filter(macroquad::texture::FilterMode::Linear);
    tex
}

/// A browser (WebGL 1) draws a picture that shrinks smoothly, or repeats, black unless its sides are powers of two; a desktop draws it well.
fn assert_shrinks(w: u32, h: u32) {
    assert!(w.is_power_of_two() && h.is_power_of_two(), "a {w} x {h} picture would be black in a browser: its sides must be powers of two");
}

/// The same for a picture drawn much smaller than it is, as on a solid (`draw_solid`): its sides are powers of two.
pub fn load_png_shrunk(bytes: &[u8]) -> Texture2D {
    use macroquad::miniquad::{FilterMode, MipmapFilterMode};
    let tex = load_png_smooth(bytes);
    assert_shrinks(tex.width() as u32, tex.height() as u32);
    // SAFETY: the context lives as long as the window, and nothing else holds it here.
    let gl = unsafe { macroquad::window::get_internal_gl() }.quad_context;
    gl.texture_generate_mipmaps(tex.raw_miniquad_id());
    gl.texture_set_min_filter(tex.raw_miniquad_id(), FilterMode::Linear, MipmapFilterMode::Linear);
    tex
}

/// A smooth picture that goes on for ever: past one edge it begins again at the other. Its sides are powers of two.
pub fn load_tile(w: u16, h: u16, rgba: &[u8]) -> Texture2D {
    use macroquad::miniquad::{FilterMode, MipmapFilterMode, TextureWrap};
    assert_shrinks(w.into(), h.into());
    let tex = Texture2D::from_rgba8(w, h, rgba);
    let id = tex.raw_miniquad_id();
    // SAFETY: the context lives as long as the window, and nothing else holds it here.
    let gl = unsafe { macroquad::window::get_internal_gl() }.quad_context;
    gl.texture_generate_mipmaps(id);
    gl.texture_set_wrap(id, TextureWrap::Repeat, TextureWrap::Repeat);
    gl.texture_set_mag_filter(id, FilterMode::Linear);
    gl.texture_set_min_filter(id, FilterMode::Linear, MipmapFilterMode::Linear);
    tex
}
