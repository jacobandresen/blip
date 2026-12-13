//! The bath house: steam off the tub, and the painted mountain on the wall.

use super::*;

/// THE BATH HOUSE: indoors, steam off the tub, and on the wall the painted
/// mountain every bath house has. The tub's wooden side is the quiet band.
pub(crate) fn draw_bathhouse(blip: &Blip, shake: f32, t: f32, roar: Roar) {
    const HORIZON: f32 = 268.0;
    let wall = c(0.86, 0.80, 0.66);
    let wood = c(0.42, 0.27, 0.16);
    blip.fill_rect(0.0, shake, WIN_W as f32, FLOOR_Y, wall);

    // Cedar timber wainscoting strips on the plaster wall outside the mural.
    for i in 0..8 {
        let sx = i as f32 * 9.0;
        blip.draw_line(sx, 26.0 + shake, sx, 214.0 + shake, shade(wall, 0.90));
        blip.draw_line(576.0 + sx, 26.0 + shake, 576.0 + sx, 214.0 + shake, shade(wall, 0.90));
    }

    // The mural: graded sky, a red sun, painted clouds, Mount Fuji with sunlit snow, pines, and surf.
    let (mx, my, mw, mh) = (70.0, 44.0 + shake, 500.0, 164.0);
    blip.fill_bands(mx, my, mw, mh - 18.0, 10, |k| blend(c(0.46, 0.72, 0.90), c(0.84, 0.90, 0.92), k));
    blip.fill_circle(452.0, my + 50.0, 38.0, BlipColor { r: 0.96, g: 0.42, b: 0.28, a: 0.14 });
    blip.fill_circle(452.0, my + 50.0, 28.0, c(0.90, 0.26, 0.20));
    // Stylized painted clouds flanking Fuji.
    for (cx, cy, cw) in [(136.0f32, my + 44.0, 64.0f32), (378.0, my + 32.0, 56.0)] {
        blip.fill_rect(cx, cy, cw, 6.0, BlipColor { r: 1.0, g: 0.98, b: 0.94, a: 0.80 });
        blip.fill_rect(cx + 12.0, cy - 5.0, cw * 0.55, 5.0, BlipColor { r: 1.0, g: 0.98, b: 0.94, a: 0.80 });
    }
    let rows = 18;
    for r in 0..rows {
        let f = r as f32 / rows as f32;
        // Concave volcanic slope widens gracefully toward the base.
        let curve = (1.0 - f).powf(1.25);
        let w = 350.0 * curve + 24.0;
        let left = 300.0 - w / 2.0;
        let ry = my + mh - 18.0 - (r + 1) as f32 * 7.2;
        let peak = if f > 0.70 { c(0.96, 0.97, 1.0) } else { c(0.28, 0.42, 0.68) };
        blip.fill_rect(left, ry, w, 8.0, peak);
        // Sunlit eastern slope catching warm red-gold light from the sun.
        blip.fill_rect(300.0 + w * 0.12, ry, w * 0.38, 8.0,
            if f > 0.70 { c(1.0, 0.94, 0.90) } else { blend(peak, c(0.62, 0.58, 0.76), 0.35) });
    }
    // Painted dark lakeside pines along the base of Fuji.
    let pine = c(0.14, 0.30, 0.26);
    for (px, ph) in [(112.0f32, 26.0f32), (144.0, 20.0), (492.0, 28.0), (528.0, 22.0)] {
        for tier in 0..3 {
            let tw = 24.0 - tier as f32 * 6.0;
            blip.fill_rect(px - tw * 0.5, my + mh - 24.0 - tier as f32 * (ph * 0.3), tw, 7.0, pine);
        }
    }
    blip.fill_rect(mx, my + mh - 18.0, mw, 18.0, c(0.22, 0.46, 0.66));
    // Rolling painted waves & foam crests along the lakeside (overlapping swells, not polka dots).
    for i in 0..24 {
        let wx = mx + 6.0 + i as f32 * 21.0;
        blip.fill_circle(wx, my + mh - 13.0, 9.0, c(0.30, 0.58, 0.78));
        blip.fill_circle(wx + 4.0, my + mh - 16.0, 5.5, c(0.90, 0.96, 1.0));
        blip.fill_circle(wx + 9.0, my + mh - 14.0, 4.0, c(0.22, 0.46, 0.66));
    }
    for (x, y, w, h) in [(mx - 6.0, my - 6.0, mw + 12.0, 6.0), (mx - 6.0, my + mh, mw + 12.0, 6.0),
                         (mx - 6.0, my, 6.0, mh), (mx + mw, my, 6.0, mh)] {
        blip.fill_rect(x, y, w, h, wood);
    }
    // Hanging indigo noren curtains at either side of the beam, swaying softly.
    let noren = c(0.18, 0.24, 0.46);
    for base_x in [14.0f32, 580.0] {
        for p in 0..2 {
            let sw = (t * 1.1 + base_x + p as f32).sin() * 1.5;
            let nx = base_x + p as f32 * 23.0;
            blip.fill_rect(nx + sw * 0.5, 30.0 + shake, 20.0, 56.0, noren);
            blip.fill_circle(nx + 10.0 + sw * 0.5, 58.0 + shake, 6.0, c(0.94, 0.92, 0.86));
            blip.fill_circle(nx + 10.0 + sw * 0.5, 58.0 + shake, 3.5, noren);
        }
    }

    // The beam, and paper lanterns hung from it.
    blip.fill_rect(0.0, shake, WIN_W as f32, 26.0, wood);
    blip.fill_rect(0.0, 26.0 + shake, WIN_W as f32, 4.0, shade(wood, 0.7));
    for i in 0..4 {
        let x = 34.0 + i as f32 * 190.0;
        let glow = 0.88 + 0.12 * (t * 8.0 + i as f32 * 2.0).sin();
        blip.fill_glow_circle(x, 46.0 + shake, 18.0, BlipColor { r: 1.0, g: 0.78, b: 0.40, a: 0.16 * glow });
        blip.fill_circle(x, 46.0 + shake, 9.0, c(0.96, 0.90, 0.72));
        blip.fill_rect(x - 9.0, 44.0 + shake, 18.0, 2.0, c(0.74, 0.20, 0.18));
    }

    // Tiles down to the water, the bathers in it, and steam rising off it.
    let tile = c(0.72, 0.84, 0.88);
    blip.fill_rect(0.0, 214.0 + shake, WIN_W as f32, HORIZON - 214.0, tile);
    for i in 0..33 { blip.draw_line(i as f32 * 20.0, 214.0 + shake, i as f32 * 20.0, HORIZON + shake, shade(tile, 0.86)); }
    for j in 0..3 { blip.draw_line(0.0, 214.0 + j as f32 * 18.0 + shake, WIN_W as f32, 214.0 + j as f32 * 18.0 + shake, shade(tile, 0.86)); }
    draw_crowd(blip, HORIZON + 8.0 + shake, 26.0, c(0.62, 0.44, 0.34), t, 0xb47, 22, roar);
    blip.fill_rect(0.0, HORIZON + shake, WIN_W as f32, 9.0, c(0.36, 0.64, 0.74));
    // Warm water shimmer ripples across the bath surface.
    for i in 0..12 {
        let rx = ((i as f32 * 56.0) + (t * 14.0 + i as f32 * 11.0).sin() * 10.0).rem_euclid(WIN_W as f32);
        blip.fill_rect(rx, HORIZON + 3.0 + (i % 2) as f32 * 3.0 + shake, 18.0, 1.5,
            BlipColor { r: 0.92, g: 0.96, b: 0.94, a: 0.42 });
    }
    for i in 0..9 {
        let sx = scatter(i, 0xb5);
        let rise = (t * (0.10 + sx * 0.08) + sx).fract();
        blip.fill_circle(30.0 + i as f32 * 72.0 + (t + sx * 6.0).sin() * 6.0, HORIZON - rise * 70.0 + shake,
            9.0 + rise * 12.0, BlipColor { r: 1.0, g: 1.0, b: 1.0, a: 0.16 * (1.0 - rise) });
    }

    // The tub's side: one flat run of boards under a pale rim.
    let tub = c(0.60, 0.42, 0.24);
    blip.fill_rect(0.0, HORIZON + 9.0 + shake, WIN_W as f32, FLOOR_Y - HORIZON - 9.0, tub);
    blip.fill_rect(0.0, HORIZON + 7.0 + shake, WIN_W as f32, 6.0, blend(tub, BLIP_WHITE, 0.3));
    for i in 0..17 { blip.draw_line(i as f32 * 40.0, HORIZON + 13.0 + shake, i as f32 * 40.0, FLOOR_Y + shake, shade(tub, 0.74)); }
    for y in [HORIZON + 26.0, FLOOR_Y - 12.0] { blip.fill_rect(0.0, y + shake, WIN_W as f32, 3.0, shade(tub, 0.6)); }

    // Wash buckets and folded cotton towels stacked at either edge.
    for (x, n) in [(6.0f32, 3), (606.0, 2)] {
        for i in 0..n {
            let top = FLOOR_Y - 18.0 * (i + 1) as f32 + shake;
            blip.fill_rect(x, top, 28.0, 18.0, c(0.84, 0.68, 0.36));
            blip.fill_rect(x, top + 5.0, 28.0, 2.0, c(0.50, 0.36, 0.18));
            blip.draw_rect(x, top, 28.0, 18.0, c(0.46, 0.32, 0.16));
        }
        // Folded white towel draped on top of the stack.
        let top = FLOOR_Y - 18.0 * n as f32 + shake;
        blip.fill_rect(x + 4.0, top - 4.0, 20.0, 5.0, c(0.95, 0.94, 0.90));
        blip.fill_rect(x + 18.0, top - 3.0, 5.0, 10.0, c(0.90, 0.88, 0.84));
    }
}
