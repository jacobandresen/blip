//! Painting pictures at build time (a game's `gfx.rs`): an RGBA canvas with shapes, pixel text and ink outlines,
//! saved as PNG for `png!` to embed.

use png::{BitDepth, ColorType, Encoder};

/// How many of a pixel's 3x3 samples `inside` covers (0 to 9): an antialiased edge.
pub fn coverage(x: i32, y: i32, inside: impl Fn(f32, f32) -> bool) -> u32 {
    let mut n = 0;
    for sy in 0..3 {
        for sx in 0..3 {
            n += inside(x as f32 + (sx as f32 + 0.5) / 3.0, y as f32 + (sy as f32 + 0.5) / 3.0) as u32;
        }
    }
    n
}

/// A whole RGB tune between two pixel colours (0..1), as `(u8,u8,u8)` canvas art works in.
pub fn mix_rgb(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> (u8, u8, u8) {
    let f = |p: u8, q: u8| (p as f32 + (q as f32 - p as f32) * t) as u8;
    (f(a.0, b.0), f(a.1, b.1), f(a.2, b.2))
}

/// An RGBA8 image canvas. Origin is top-left; `(0,0,0,0)` background.
pub struct Image {
    /// Width in pixels.
    pub w: u32,
    /// Height in pixels.
    pub h: u32,
    /// The pixels row by row, four bytes each: red, green, blue, alpha.
    pub px: Vec<u8>,
}

impl Image {
    /// An empty, see-through canvas.
    pub fn new(w: u32, h: u32) -> Self {
        Self { w, h, px: vec![0u8; (w * h * 4) as usize] }
    }

    /// One opaque pixel; nothing outside the canvas.
    #[inline]
    pub fn set(&mut self, x: i32, y: i32, r: u8, g: u8, b: u8) {
        self.set_rgba(x, y, r, g, b, 255);
    }

    /// One pixel, written over what is there; nothing outside the canvas.
    #[inline]
    pub fn set_rgba(&mut self, x: i32, y: i32, r: u8, g: u8, b: u8, a: u8) {
        if x < 0 || y < 0 || (x as u32) >= self.w || (y as u32) >= self.h {
            return;
        }
        let off = ((y as u32 * self.w + x as u32) * 4) as usize;
        self.px[off] = r;
        self.px[off + 1] = g;
        self.px[off + 2] = b;
        self.px[off + 3] = a;
    }

    /// Rings every solid shape one pixel round in `ink` (the blip look's outline, `crate::look::INK`), on the
    /// clear pixels beside it; leave the shape a pixel of room at the image's edge.
    pub fn outline(&mut self, ink: [u8; 3]) {
        let solid = |img: &Self, x: i32, y: i32| img.get(x, y)[3] > 127;
        let ring: Vec<(i32, i32)> = (0..self.h as i32)
            .flat_map(|y| (0..self.w as i32).map(move |x| (x, y)))
            .filter(|&(x, y)| !solid(self, x, y) && [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|(dx, dy)| solid(self, x + dx, y + dy)))
            .collect();
        for (x, y) in ring {
            self.set(x, y, ink[0], ink[1], ink[2]);
        }
    }

    /// The blip message box (`Blip::draw_panel` at runtime) at (x, y), `w` by `h`: ink with cut corners and a
    /// cream rim two pixels in, for build-time art.
    pub fn panel(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let (ink, cream) = (crate::look::INK, crate::look::CREAM);
        for py in y..y + h {
            for px in x..x + w {
                let (dx, dy) = ((px - x).min(x + w - 1 - px), (py - y).min(y + h - 1 - py));
                if dx + dy < 2 { continue; }
                let rim = (dx == 2 || dx == 3 || dy == 2 || dy == 3) && dx >= 2 && dy >= 2 && dx + dy >= 5;
                let c = if rim { cream } else { ink };
                self.blend(px, py, [c[0], c[1], c[2], if rim { 255 } else { 240 }]);
            }
        }
    }

    /// The pixel at (x, y); clear outside the image.
    pub fn get(&self, x: i32, y: i32) -> [u8; 4] {
        if x < 0 || y < 0 || x as u32 >= self.w || y as u32 >= self.h { return [0; 4]; }
        let o = (y as usize * self.w as usize + x as usize) * 4;
        [self.px[o], self.px[o + 1], self.px[o + 2], self.px[o + 3]]
    }

    /// Paints every pixel from 3x3 samples of `colour` (RGB 0..1, `None` outside the shape): their mean, with the
    /// share inside as alpha, for antialiased edges.
    pub fn supersample(&mut self, colour: impl Fn(f32, f32) -> Option<(f32, f32, f32)>) {
        for py in 0..self.h as i32 {
            for px in 0..self.w as i32 {
                let (mut r, mut g, mut b, mut n) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
                for sy in 0..3 {
                    for sx in 0..3 {
                        if let Some(c) = colour(px as f32 + (sx as f32 + 0.5) / 3.0, py as f32 + (sy as f32 + 0.5) / 3.0) {
                            r += c.0;
                            g += c.1;
                            b += c.2;
                            n += 1.0;
                        }
                    }
                }
                if n > 0.0 {
                    let k = |v: f32| (v / n * 255.0) as u8;
                    self.set_rgba(px, py, k(r), k(g), k(b), (n / 9.0 * 255.0) as u8);
                }
            }
        }
    }

    /// Composite an unpremultiplied color over the existing pixel.
    pub fn blend(&mut self, x: i32, y: i32, color: [u8; 4]) {
        if x < 0 || y < 0 || x as u32 >= self.w || y as u32 >= self.h { return; }
        let offset = (y as usize * self.w as usize + x as usize) * 4;
        let src = color[3] as f32 / 255.0;
        let dst = self.px[offset + 3] as f32 / 255.0 * (1.0 - src);
        let alpha = src + dst;
        if alpha == 0.0 { return; }
        for (i, channel) in color[..3].iter().enumerate() {
            self.px[offset + i] = ((*channel as f32 * src + self.px[offset + i] as f32 * dst) / alpha).round() as u8;
        }
        self.px[offset + 3] = (alpha * 255.0).round() as u8;
    }

    /// Rasterize the runtime's pixel font into an asset without a graphics context.
    pub fn text(&mut self, text: &str, x: i32, y: i32, size: i32, color: [u8; 4]) {
        for (i, ch) in text.chars().enumerate() {
            let Some(glyph) = crate::glyphs::glyph_index(ch) else { continue; };
            for (row, bits) in crate::glyphs::FONT[glyph].iter().enumerate() {
                for column in 0..5 {
                    if bits & (1 << (4 - column)) == 0 { continue; }
                    for dy in 0..size {
                        for dx in 0..size {
                            self.blend(x + (i as i32 * 6 + column) * size + dx, y + row as i32 * size + dy, color);
                        }
                    }
                }
            }
        }
    }

    /// Antialiased line with flat ends, matching the runtime's line primitive.
    pub fn line(&mut self, from: (f32, f32), to: (f32, f32), width: f32, color: [u8; 4]) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let length = dx.hypot(dy);
        if length == 0.0 { return; }
        let (ux, uy) = (dx / length, dy / length);
        let radius = width / 2.0;
        let left = ((from.0.min(to.0) - radius).floor() as i32).max(0);
        let right = ((from.0.max(to.0) + radius).ceil() as i32).min(self.w as i32);
        let top = ((from.1.min(to.1) - radius).floor() as i32).max(0);
        let bottom = ((from.1.max(to.1) + radius).ceil() as i32).min(self.h as i32);
        for y in top..bottom {
            for x in left..right {
                let covered = coverage(x, y, |sx, sy| {
                    let (px, py) = (sx - from.0, sy - from.1);
                    let along = px * ux + py * uy;
                    (0.0..=length).contains(&along) && (px * uy - py * ux).abs() <= radius
                });
                if covered > 0 {
                    self.blend(x, y, [color[0], color[1], color[2], (color[3] as f32 * covered as f32 / 9.0).round() as u8]);
                }
            }
        }
    }

    /// A filled circle with a smooth edge, blended over what is there.
    pub fn circle(&mut self, cx: f32, cy: f32, radius: f32, color: [u8; 4]) {
        for y in ((cy - radius - 1.0).floor() as i32).max(0)..((cy + radius + 1.0).ceil() as i32).min(self.h as i32) {
            for x in ((cx - radius - 1.0).floor() as i32).max(0)..((cx + radius + 1.0).ceil() as i32).min(self.w as i32) {
                let coverage = (radius + 0.5 - (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy)).clamp(0.0, 1.0);
                self.blend(x, y, [color[0], color[1], color[2], (color[3] as f32 * coverage) as u8]);
            }
        }
    }

    /// Decode a generated sprite for composition into another asset.
    pub fn from_png(bytes: &[u8]) -> Self {
        let mut decoder = png::Decoder::new(bytes);
        decoder.set_transformations(png::Transformations::EXPAND);
        let mut reader = decoder.read_info().expect("PNG header");
        let mut pixels = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut pixels).expect("PNG pixels");
        assert_eq!(info.bit_depth, BitDepth::Eight);
        pixels.truncate(info.buffer_size());
        if info.color_type == ColorType::Rgb {
            pixels = pixels.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect();
        }
        Self { w: info.width, h: info.height, px: pixels }
    }

    /// Scale and composite with the same bilinear sampling as smooth runtime textures.
    pub fn blit(&mut self, source: &Self, x: f32, y: f32, width: f32, height: f32) {
        for py in (y.floor() as i32).max(0)..((y + height).ceil() as i32).min(self.h as i32) {
            for px in (x.floor() as i32).max(0)..((x + width).ceil() as i32).min(self.w as i32) {
                let sx = ((px as f32 + 0.5 - x) / width * source.w as f32 - 0.5).clamp(0.0, source.w as f32 - 1.0);
                let sy = ((py as f32 + 0.5 - y) / height * source.h as f32 - 0.5).clamp(0.0, source.h as f32 - 1.0);
                let (left, top) = (sx as u32, sy as u32);
                let (right, bottom) = ((left + 1).min(source.w - 1), (top + 1).min(source.h - 1));
                let (fx, fy) = (sx.fract(), sy.fract());
                let sample = |cx, cy, channel| source.px[((cy * source.w + cx) * 4) as usize + channel] as f32;
                let color = std::array::from_fn(|channel| {
                    let a = sample(left, top, channel) * (1.0 - fx) + sample(right, top, channel) * fx;
                    let b = sample(left, bottom, channel) * (1.0 - fx) + sample(right, bottom, channel) * fx;
                    (a * (1.0 - fy) + b * fy).round() as u8
                });
                self.blend(px, py, color);
            }
        }
    }

    /// Encode as a PNG file: with a palette when 256 colours or fewer say it all, else RGBA8.
    pub fn encode_png(&self) -> Vec<u8> {
        let mut colours: Vec<[u8; 4]> = self.px.chunks_exact(4).map(|p| [p[0], p[1], p[2], p[3]]).collect();
        colours.sort_unstable();
        colours.dedup();
        if colours.len() <= 256 { self.write_png(Some(&colours)) } else { self.write_png(None) }
    }

    /// Encode as a PNG file of 256 colours picked from the picture's own, each pixel the nearest: a painted backdrop in
    /// about half the bytes or fewer.
    pub fn encode_png_256(&self) -> Vec<u8> { self.write_png(Some(&palette_256(&self.px))) }

    /// Encodes the picture as a PNG, in palette colours if one is given.
    fn write_png(&self, palette: Option<&[[u8; 4]]>) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut enc = Encoder::new(&mut out, self.w, self.h);
            enc.set_color(if palette.is_some() { ColorType::Indexed } else { ColorType::Rgba });
            enc.set_depth(BitDepth::Eight);
            if let Some(p) = palette {
                enc.set_palette(p.iter().flat_map(|c| [c[0], c[1], c[2]]).collect::<Vec<u8>>());
                if p.iter().any(|c| c[3] < 255) { enc.set_trns(p.iter().map(|c| c[3]).collect::<Vec<u8>>()); }
            }
            // The crate's default is its fastest deflate, which left the
            // carrier at 254 KB; this is 12 times smaller, at build time only.
            enc.set_compression(png::Compression::Best);
            // (Filters guess a pixel from its neighbours' bytes; the numbers of a palette have no such order.)
            enc.set_adaptive_filter(if palette.is_some() { png::AdaptiveFilterType::NonAdaptive } else { png::AdaptiveFilterType::Adaptive });
            if palette.is_some() { enc.set_filter(png::FilterType::NoFilter); }
            let mut writer = enc.write_header().expect("png header");
            match palette {
                Some(p) => writer.write_image_data(&indexed(&self.px, p)),
                None => writer.write_image_data(&self.px),
            }.expect("png data");
        }
        out
    }
}

fn apart(a: [u8; 4], b: [u8; 4]) -> i32 { (0..4).map(|k| (a[k] as i32 - b[k] as i32).pow(2)).sum() }

fn nearest(palette: &[[u8; 4]], c: [u8; 4]) -> usize {
    (0..palette.len()).min_by_key(|&i| apart(palette[i], c)).unwrap_or(0)
}

/// Each pixel as its nearest colour's number.
fn indexed(px: &[u8], palette: &[[u8; 4]]) -> Vec<u8> {
    let mut known = std::collections::HashMap::new();
    px.chunks_exact(4).map(|p| {
        let c = [p[0], p[1], p[2], p[3]];
        *known.entry(c).or_insert_with(|| nearest(palette, c) as u8)
    }).collect()
}

/// 256 colours for a picture by median cut: the box of colours with the most spread is split at its mean until there are
/// 224, then each colour is the mean of the pixels nearest to it, twice over. The last 32 go to the colours worst served:
/// without them the purple stone of the Warlock's amulet, a few pixels of 260,000, came out grey.
fn palette_256(px: &[u8]) -> Vec<[u8; 4]> {
    let mut count = std::collections::BTreeMap::new();
    for p in px.chunks_exact(4) { *count.entry([p[0], p[1], p[2], p[3]]).or_insert(0u64) += 1; }
    let colours: Vec<([u8; 4], u64)> = count.into_iter().collect();
    let mean = |cs: &[([u8; 4], u64)]| -> [u8; 4] {
        let n: u64 = cs.iter().map(|c| c.1).sum();
        std::array::from_fn(|k| ((cs.iter().map(|c| c.0[k] as u64 * c.1).sum::<u64>() + n / 2) / n.max(1)) as u8)
    };
    // The widest channel of a box, and how much splitting it would help.
    let spread = |cs: &[([u8; 4], u64)]| -> (usize, u64) {
        let m = mean(cs);
        (0..4).map(|k| (k, cs.iter().map(|c| (c.0[k] as i64 - m[k] as i64).pow(2) as u64 * c.1).sum())).max_by_key(|s| s.1).unwrap()
    };
    let mut boxes = vec![(spread(&colours), colours.clone())];
    while boxes.len() < 224 {
        let at = (0..boxes.len()).max_by_key(|&i| boxes[i].0.1).unwrap();
        let ((k, gain), mut cs) = boxes.swap_remove(at);
        if gain == 0 { boxes.push(((k, 0), cs)); break; }
        cs.sort_by_key(|c| c.0[k]);
        let middle = mean(&cs)[k];
        let cut = cs.partition_point(|c| c.0[k] <= middle).clamp(1, cs.len() - 1);
        let rest = cs.split_off(cut);
        boxes.push((spread(&cs), cs));
        boxes.push((spread(&rest), rest));
    }
    let mut palette: Vec<[u8; 4]> = boxes.iter().map(|b| mean(&b.1)).collect();
    for _ in 0..2 {
        let mut near = vec![Vec::new(); palette.len()];
        for &c in &colours { near[nearest(&palette, c.0)].push(c); }
        for (p, cs) in palette.iter_mut().zip(&near) { if !cs.is_empty() { *p = mean(cs); } }
    }
    let mut off: Vec<i32> = colours.iter().map(|c| apart(palette[nearest(&palette, c.0)], c.0)).collect();
    while palette.len() < 256 {
        let worst = (0..off.len()).max_by_key(|&i| off[i]).unwrap();
        if off[worst] == 0 { break; }
        let new = colours[worst].0;
        palette.push(new);
        for (o, c) in off.iter_mut().zip(&colours) { *o = (*o).min(apart(new, c.0)); }
    }
    palette
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translucent_layers_preserve_color_and_coverage_on_transparent_art() {
        let mut image = Image::new(1, 1);
        image.blend(0, 0, [255, 0, 0, 128]);
        assert_eq!(image.px, [255, 0, 0, 128]);
        image.blend(0, 0, [0, 0, 255, 128]);
        assert_eq!(image.px, [85, 0, 170, 192]);
        image.blend(0, 0, [0, 255, 0, 255]);
        assert_eq!(image.px, [0, 255, 0, 255]);
    }

    #[test]
    fn scaled_sprites_blend_neighboring_pixels_without_losing_opacity() {
        let mut source = Image::new(2, 1);
        source.set(0, 0, 255, 0, 0);
        source.set(1, 0, 0, 0, 255);
        let mut image = Image::new(1, 1);
        image.blit(&source, 0.0, 0.0, 1.0, 1.0);
        assert_eq!(image.px, [128, 0, 128, 255]);
    }

    #[test]
    fn a_png_is_compressed_and_decodes_to_the_same_pixels() {
        // A gradient with a sprite's flat areas: 64 KB raw.
        let mut img = Image::new(128, 128);
        for y in 0..128i32 {
            for x in 0..128i32 {
                let v = if (x / 16 + y / 16) % 2 == 0 { 200 } else { (x + y) as u8 };
                img.set(x, y, v, 255 - v, 40);
            }
        }
        let png = img.encode_png();
        assert!(png.len() < img.px.len() / 8, "{} bytes for {} of pixels", png.len(), img.px.len());

        let back = Image::from_png(&png);
        assert_eq!((back.w, back.h), (128, 128));
        assert_eq!(back.px, img.px);
    }

    #[test]
    fn few_colours_are_kept_exactly_and_many_come_close() {
        let mut few = Image::new(64, 64);
        for i in 0..64 * 64 { few.set_rgba(i % 64, i / 64, (i % 7) as u8 * 30, 9, 200, if i % 5 == 0 { 0 } else { 255 }); }
        assert_eq!(Image::from_png(&few.encode_png()).px, few.px);

        let mut many = Image::new(128, 128);
        for y in 0..128 { for x in 0..128 { if x + y > 60 { many.set(x, y, x as u8, y as u8, (x + y) as u8 / 2); } } }
        let back = Image::from_png(&many.encode_png_256());
        for (a, b) in many.px.chunks_exact(4).zip(back.px.chunks_exact(4)) {
            assert_eq!(a[3], b[3], "clear stays clear");
            assert!((0..3).all(|k| a[k].abs_diff(b[k]) <= 12), "{a:?} became {b:?}");
        }
    }
}
