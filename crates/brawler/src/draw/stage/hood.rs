//! The hood: a warm dusk block, fire escapes, murals, streetlamps and lowrider lights.

use super::*;

/// THE HOOD: a warm dusk block, fire escapes, murals, streetlamps and lowrider lights.
pub(super) fn draw_hood(blip: &Blip, shift: f32, now: f32, roar: Roar) {
    const HORIZON: f32 = 232.0;
    let low = c(0.68, 0.34, 0.28);
    draw_sky(blip, shift, HORIZON, c(0.10, 0.08, 0.18), low);

    // Setting sun low over the avenue with warm dusk halos.
    let (sun_x, sun_y) = (504.0, 114.0 + shift);
    for (r, a) in [(76.0f32, 0.10f32), (56.0, 0.16), (44.0, 0.22)] {
        blip.fill_circle(sun_x, sun_y, r, BlipColor { r: 1.0, g: 0.56, b: 0.30, a });
    }
    blip.fill_circle(sun_x, sun_y, 34.0, c(0.98, 0.62, 0.34));

    // Drifting dusk clouds, violet on top and warm peach underneath.
    draw_dusk_clouds(blip, shift, now, 5, 0x7a1, 52.0, 68.0, 86.0, 110.0,
        BlipColor { r: 0.34, g: 0.20, b: 0.32, a: 0.85 }, BlipColor { r: 0.94, g: 0.54, b: 0.34, a: 0.72 });

    // Far city towers hazed into the sunset behind the block.
    let far = hazed(c(0.16, 0.12, 0.22), low, 0.48);
    for i in 0..10 {
        let x = i as f32 * 68.0 - 12.0;
        let w = 36.0 + scatter(i, 0x7b1) * 34.0;
        let h = 64.0 + scatter(i, 0x7b2) * 90.0;
        blip.fill_rect(x, HORIZON - h + shift, w, h, far);
    }

    // Brick tenements along the block, with cornices, lit windows, and a rooftop water tower.
    for i in 0..8 {
        let x = i as f32 * 84.0 - 12.0;
        let h = 112.0 + scatter(i, 0x2f) * 86.0;
        let w = 74.0 + scatter(i, 0x31) * 18.0;
        let y = FLOOR_Y - h + shift;
        let brick = c(0.18 + 0.04 * scatter(i, 0x7c1), 0.13 + 0.02 * scatter(i, 0x7c2), 0.19);
        blip.fill_rect(x, y, w, h, brick);
        // Sun-catching side edge + heavy cornice ledge.
        let lit_side = if x + w * 0.5 < sun_x { x + w - 3.0 } else { x };
        blip.fill_rect(lit_side, y, 3.0, h, blend(brick, c(0.95, 0.55, 0.32), 0.28));
        blip.fill_rect(x - 2.0, y, w + 4.0, 5.0, shade(brick, 0.68));
        blip.fill_rect(x + 3.0, y + 6.0, w - 6.0, 3.0, c(0.36, 0.21, 0.22));
        // Rooftop water tower on building 1.
        if i == 1 {
            let tx = x + 22.0;
            for lx in [4.0f32, 18.0] { blip.draw_line_ex(tx + lx, y - 16.0, tx + lx, y, 2.0, c(0.10, 0.09, 0.14)); }
            blip.fill_rect(tx, y - 34.0, 22.0, 18.0, c(0.24, 0.17, 0.18));
            stroke(blip, V(tx - 2.0, y - 34.0), V(tx + 11.0, y - 43.0), 2.5, 1.5, c(0.14, 0.11, 0.16));
            stroke(blip, V(tx + 24.0, y - 34.0), V(tx + 11.0, y - 43.0), 2.5, 1.5, c(0.14, 0.11, 0.16));
        }
        // Apartment windows: warm lamps, occasional cool TV flicker, sills.
        for row in 0..4 {
            for col in 0..3 {
                let wx = x + 11.0 + col as f32 * 18.0;
                let wy = y + 18.0 + row as f32 * 22.0;
                let seed = i * 17 + row * 7 + col;
                let lit = scatter(seed, 0x7d1) > 0.38;
                let tv = scatter(seed, 0x7d2) > 0.86;
                let wcol = if tv {
                    let fl = 0.75 + 0.25 * (now * 6.0 + seed as f32).sin();
                    c(0.45 * fl, 0.68 * fl, 0.92 * fl)
                } else if lit {
                    c(0.92, 0.64, 0.32)
                } else {
                    c(0.08, 0.08, 0.13)
                };
                blip.fill_rect(wx, wy, 8.0, 11.0, wcol);
                blip.fill_rect(wx - 1.0, wy + 11.0, 10.0, 2.0, shade(brick, 1.35));
            }
        }
    }

    // Iron fire escape balconies and diagonal stairs on the left tenements.
    let iron = c(0.08, 0.07, 0.11);
    for (fx, fy) in [(48.0f32, 134.0f32), (48.0, 166.0), (144.0, 146.0), (144.0, 178.0)] {
        let y = fy + shift;
        blip.fill_rect(fx, y, 56.0, 2.5, iron);
        blip.fill_rect(fx, y - 10.0, 56.0, 1.5, iron);
        for p in 0..7 { blip.fill_rect(fx + p as f32 * 9.0, y - 10.0, 1.5, 10.0, iron); }
        blip.draw_line_ex(fx + 10.0, y, fx + 44.0, y + 32.0, 1.8, iron);
    }

    // Overhead power lines sagging gently between utility poles.
    let wire = BlipColor { r: 0.08, g: 0.07, b: 0.12, a: 0.70 };
    for y0 in [106.0f32, 114.0] {
        for s in 0..8 {
            let x0 = s as f32 * 80.0;
            let x1 = x0 + 80.0;
            let sag0 = ((x0 / WIN_W as f32) * std::f32::consts::PI).sin() * 14.0;
            let sag1 = ((x1 / WIN_W as f32) * std::f32::consts::PI).sin() * 14.0;
            blip.draw_line(x0, y0 + sag0 + shift, x1, y0 + sag1 + shift, wire);
        }
    }

    // Streetlamps with sodium-vapour halos and soft pools of light.
    for lx in [112.0f32, 404.0] {
        let top = 122.0 + shift;
        blip.fill_rect(lx - 2.0, top, 4.0, FLOOR_Y + shift - top, c(0.11, 0.10, 0.14));
        blip.draw_line_ex(lx, top + 2.0, lx + 18.0, top - 4.0, 2.5, c(0.11, 0.10, 0.14));
        let bulb = V(lx + 19.0, top - 2.0);
        let hum = 0.90 + 0.10 * (now * 7.0 + lx).sin();
        blip.fill_glow_circle(bulb.0, bulb.1, 34.0, BlipColor { r: 1.0, g: 0.72, b: 0.34, a: 0.18 * hum });
        blip.fill_circle(bulb.0, bulb.1, 3.5, c(1.0, 0.88, 0.62));
        // Soft downward light cone.
        for step in 0..6 {
            let k = step as f32 / 6.0;
            let cw = 12.0 + k * 42.0;
            blip.fill_rect(bulb.0 - cw * 0.5, bulb.1 + 8.0 + k * 100.0, cw, 18.0,
                BlipColor { r: 1.0, g: 0.74, b: 0.36, a: 0.035 * (1.0 - k) });
        }
    }

    // Crowd from the block watching behind the painted courtyard wall.
    draw_crowd(blip, 240.0 + shift, 28.0, hazed(c(0.18, 0.12, 0.20), low, 0.18), now, 0x7c0, 26, roar);

    // Painted brick courtyard wall (quiet dark band behind the fighters) with chain-link fence above.
    let wall_y = 228.0 + shift;
    let wall = c(0.22, 0.17, 0.22);
    // Chain-link fence strip along the left half.
    for i in 0..18 {
        let fx = i as f32 * 16.0;
        blip.draw_line(fx, wall_y - 26.0, fx + 16.0, wall_y, BlipColor { r: 0.36, g: 0.32, b: 0.40, a: 0.35 });
        blip.draw_line(fx + 16.0, wall_y - 26.0, fx, wall_y, BlipColor { r: 0.36, g: 0.32, b: 0.40, a: 0.35 });
    }
    blip.fill_rect(0.0, wall_y - 27.0, 290.0, 2.0, c(0.32, 0.28, 0.36));
    blip.fill_rect(0.0, wall_y, WIN_W as f32, FLOOR_Y + shift - wall_y, wall);
    blip.fill_rect(0.0, wall_y, WIN_W as f32, 3.0, shade(wall, 1.3));
    for row in 0..6 {
        let ry = wall_y + 10.0 + row as f32 * 10.0;
        if ry > FLOOR_Y + shift { break; }
        blip.fill_rect(0.0, ry, WIN_W as f32, 1.0, shade(wall, 0.80));
    }
    // Bold street-art mural along the wall (layered drop shadow + vibrant fill + highlight).
    for (idx, (mx, col)) in [
        (0, c(0.92, 0.28, 0.32)), (1, c(0.98, 0.68, 0.22)), (2, c(0.24, 0.78, 0.74)),
        (3, c(0.86, 0.36, 0.72)), (4, c(0.96, 0.84, 0.28)),
    ].into_iter().enumerate() {
        let bx = 252.0 + mx as f32 * 30.0;
        let by = wall_y + 14.0 + (idx % 2) as f32 * 4.0;
        blip.fill_rect(bx + 2.0, by + 2.0, 22.0, 26.0, INK);
        blip.fill_rect(bx, by, 22.0, 26.0, col);
        blip.fill_rect(bx + 3.0, by + 3.0, 16.0, 5.0, blend(col, BLIP_WHITE, 0.35));
        blip.fill_rect(bx + 6.0, by + 12.0, 10.0, 8.0, shade(col, 0.65));
    }

    // Parked classic lowrider on the right, gently bouncing with glowing headlights and tail lamps.
    let bob = (now * 1.6).sin() * 1.1;
    let cy = 266.0 + shift + bob;
    let body = c(0.24, 0.10, 0.22);
    let chrome = c(0.76, 0.78, 0.82);
    // Ground shadow under the car.
    blip.fill_rect(426.0, 286.0 + shift, 148.0, 7.0, BlipColor { r: 0.0, g: 0.0, b: 0.0, a: 0.36 });
    // Cabin & windows.
    blip.fill_rect(456.0, cy - 14.0, 72.0, 15.0, shade(body, 1.15));
    blip.fill_rect(464.0, cy - 12.0, 24.0, 10.0, c(0.36, 0.50, 0.60));
    blip.fill_rect(493.0, cy - 12.0, 27.0, 10.0, c(0.36, 0.50, 0.60));
    blip.draw_line(467.0, cy - 11.0, 474.0, cy - 3.0, BlipColor { r: 1.0, g: 0.90, b: 0.78, a: 0.35 });
    // Main chassis, chrome trim strip, and bumpers.
    blip.fill_rect(430.0, cy, 140.0, 19.0, body);
    blip.fill_rect(430.0, cy + 7.0, 140.0, 2.0, chrome);
    blip.fill_rect(426.0, cy + 12.0, 8.0, 5.0, chrome);
    blip.fill_rect(566.0, cy + 12.0, 8.0, 5.0, chrome);
    // Wheels with whitewall rims.
    for wx in [456.0f32, 540.0] {
        blip.fill_circle(wx, 285.0 + shift, 10.5, c(0.06, 0.06, 0.08));
        blip.fill_circle(wx, 285.0 + shift, 6.8, c(0.84, 0.84, 0.82));
        blip.fill_circle(wx, 285.0 + shift, 4.6, chrome);
    }
    // Pulsing tail lamp & soft headlight glow.
    let pulse = 0.85 + 0.15 * (now * 4.0).sin();
    blip.fill_glow_circle(566.0, cy + 7.0, 16.0, BlipColor { r: 1.0, g: 0.18, b: 0.14, a: 0.32 * pulse });
    blip.fill_rect(563.0, cy + 4.0, 6.0, 5.0, c(0.98, 0.22, 0.16));
    blip.fill_glow_circle(430.0, cy + 6.0, 18.0, BlipColor { r: 1.0, g: 0.88, b: 0.58, a: 0.24 });
    blip.fill_rect(429.0, cy + 4.0, 4.0, 5.0, c(1.0, 0.92, 0.68));
}
