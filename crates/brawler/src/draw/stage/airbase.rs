//! The air base: midday on the apron, a jet parked behind the ground crew.

use super::*;

/// THE AIR BASE: midday on the apron, a jet parked behind the ground crew.
/// The brightest stage; the tarmac behind the fighters is kept bare.
pub(crate) fn draw_airbase(blip: &Blip, shake: f32, t: f32, roar: Roar) {
    // A high horizon: the jet stands above the fighters' heads and what is
    // behind them is bare tarmac.
    const HORIZON: f32 = 222.0;
    let low = c(0.76, 0.87, 0.95);
    draw_sky(blip, shake, HORIZON, c(0.26, 0.50, 0.86), low);

    // Distant jet contrail high across the blue noon sky.
    let cx = (t * 6.0 + 180.0).rem_euclid(WIN_W as f32 + 260.0) - 130.0;
    blip.draw_line(cx - 120.0, 44.0 + shake, cx, 36.0 + shake, BlipColor { r: 1.0, g: 1.0, b: 1.0, a: 0.36 });
    blip.fill_circle(cx, 36.0 + shake, 1.4, BLIP_WHITE);

    for i in 0..6 {
        let sx = scatter(i, 0xa1);
        let y = 40.0 + sx * 105.0 + shake;
        let w = 80.0 + scatter(i, 0xa2) * 120.0;
        let x = (t * (4.0 + sx * 4.0) + sx * 900.0) % (WIN_W as f32 + 240.0) - 120.0;
        // Layered cumulus puff silhouette instead of flat double-bars.
        blip.fill_circle(x + w * 0.28, y + 1.0, 11.0, BlipColor { a: 0.88, ..BLIP_WHITE });
        blip.fill_circle(x + w * 0.52, y - 3.0, 14.0, BlipColor { a: 0.90, ..BLIP_WHITE });
        blip.fill_circle(x + w * 0.74, y + 2.0, 10.0, BlipColor { a: 0.86, ..BLIP_WHITE });
        blip.fill_rect(x, y + 2.0, w, 8.0, BlipColor { a: 0.9, ..BLIP_WHITE });
        blip.fill_rect(x + 14.0, y + 9.0, w * 0.72, 4.0, c(0.84, 0.90, 0.96));
    }

    // Distant ridge behind the base, hangars, windsock, and control tower with sweeping radar.
    let ridge = hazed(c(0.32, 0.44, 0.36), low, 0.55);
    for i in 0..9 {
        let rx = i as f32 * 88.0 - 20.0;
        let rh = 16.0 + scatter(i, 0xa9) * 20.0;
        blip.fill_rect(rx, HORIZON - rh + shake, 94.0, rh + 2.0, ridge);
    }
    let shed = hazed(c(0.50, 0.54, 0.58), low, 0.35);
    for x in [36.0f32, 120.0, 500.0] {
        blip.fill_circle(x + 30.0, HORIZON - 14.0 + shake, 30.0, shed);
        blip.fill_rect(x, HORIZON - 14.0 + shake, 60.0, 16.0, shed);
        blip.fill_rect(x + 18.0, HORIZON - 16.0 + shake, 24.0, 18.0, shade(shed, 0.7));
        for rib in 0..5 {
            blip.fill_rect(x + 20.0 + rib as f32 * 5.0, HORIZON - 15.0 + shake, 1.0, 16.0, shade(shed, 0.55));
        }
    }
    // Striped orange-and-white windsock fluttering near the runway.
    let (wx, wy) = (472.0, HORIZON - 46.0 + shake);
    blip.fill_rect(wx, wy, 2.0, 48.0, c(0.46, 0.48, 0.52));
    for seg in 0..4 {
        let wave = (t * 5.5 - seg as f32 * 0.9).sin() * (1.2 + seg as f32 * 0.6);
        let col = if seg % 2 == 0 { c(0.94, 0.38, 0.16) } else { c(0.96, 0.96, 0.94) };
        blip.fill_rect(wx + 2.0 + seg as f32 * 5.0, wy + 2.0 + wave, 5.0, 6.0 - seg as f32 * 0.7, col);
    }
    let tower = hazed(c(0.62, 0.64, 0.66), low, 0.25);
    blip.fill_rect(596.0, HORIZON - 84.0 + shake, 10.0, 86.0, tower);
    blip.fill_rect(584.0, HORIZON - 100.0 + shake, 34.0, 18.0, tower);
    blip.fill_rect(587.0, HORIZON - 96.0 + shake, 28.0, 7.0, c(0.26, 0.46, 0.66));
    blip.draw_line(590.0, HORIZON - 95.0 + shake, 597.0, HORIZON - 90.0 + shake, BlipColor { r: 1.0, g: 1.0, b: 1.0, a: 0.45 });
    // Rotating radar dish atop the tower.
    blip.fill_rect(600.0, HORIZON - 110.0 + shake, 2.0, 10.0, shade(tower, 0.7));
    let rad = (t * 2.6).cos() * 11.0;
    blip.draw_line_ex(601.0 - rad, HORIZON - 110.0 + shake, 601.0 + rad, HORIZON - 110.0 + shake, 2.5, shade(tower, 0.65));

    // The jet: nose to the left, canopy glint, air intake, wing pylons, afterburner nozzle, wheel chocks.
    let y = HORIZON + 4.0 + shake;
    let (skin, dark) = (c(0.66, 0.70, 0.74), c(0.44, 0.48, 0.54));
    // Soft shadow cast by the jet on the apron.
    blip.fill_rect(170.0, y - 3.0, 275.0, 6.0, BlipColor { r: 0.0, g: 0.0, b: 0.0, a: 0.22 });
    for wx in [222.0f32, 372.0, 392.0] {
        blip.draw_line_ex(wx, y - 22.0, wx, y - 4.0, 3.0, dark);
        blip.fill_circle(wx, y - 4.0, 5.0, c(0.14, 0.14, 0.16));
        blip.fill_circle(wx, y - 4.0, 2.0, c(0.60, 0.62, 0.66));
        // Yellow wheel chocks.
        blip.fill_rect(wx - 7.0, y - 2.0, 4.0, 3.0, c(0.94, 0.78, 0.18));
    }
    stroke(blip, V(404.0, y - 36.0), V(446.0, y - 84.0), 9.0, 4.0, dark);
    // Tail flash stripe on the vertical stabilizer.
    stroke(blip, V(422.0, y - 64.0), V(440.0, y - 78.0), 3.0, 2.5, c(0.86, 0.24, 0.20));
    stroke(blip, V(420.0, y - 30.0), V(462.0, y - 34.0), 5.0, 3.0, dark);
    // Exhaust nozzle.
    blip.fill_rect(436.0, y - 36.0, 12.0, 12.0, c(0.22, 0.24, 0.28));
    stroke(blip, V(196.0, y - 26.0), V(436.0, y - 30.0), 13.0, 9.0, skin);
    // Fuselage top highlight + air intake.
    stroke(blip, V(204.0, y - 35.0), V(420.0, y - 36.0), 2.5, 2.0, blend(skin, BLIP_WHITE, 0.30));
    blip.fill_rect(268.0, y - 23.0, 28.0, 8.0, c(0.24, 0.28, 0.34));
    stroke(blip, V(196.0, y - 26.0), V(150.0, y - 23.0), 13.0, 2.5, dark);
    // Canopy + glass glint.
    stroke(blip, V(232.0, y - 38.0), V(270.0, y - 40.0), 7.0, 5.0, c(0.26, 0.48, 0.72));
    stroke(blip, V(236.0, y - 41.0), V(262.0, y - 42.0), 2.0, 1.5, BlipColor { r: 0.88, g: 0.96, b: 1.0, a: 0.75 });
    stroke(blip, V(300.0, y - 22.0), V(392.0, y - 12.0), 6.0, 3.0, dark);
    blip.fill_rect(200.0, y - 28.0, 228.0, 2.0, c(0.80, 0.22, 0.20));
    blip.fill_circle(338.0, y - 30.0, 6.0, c(0.92, 0.94, 0.96));
    blip.fill_circle(338.0, y - 30.0, 3.5, c(0.20, 0.36, 0.70));
    // Parked yellow ground-power cart on the left apron.
    blip.fill_rect(108.0, y - 16.0, 28.0, 13.0, c(0.90, 0.74, 0.20));
    blip.fill_rect(108.0, y - 16.0, 28.0, 3.0, c(0.98, 0.88, 0.46));
    blip.fill_circle(114.0, y - 3.0, 3.5, c(0.14, 0.14, 0.16));
    blip.fill_circle(130.0, y - 3.0, 3.5, c(0.14, 0.14, 0.16));

    // The ground crew along the barrier, and bare tarmac down to the kerb.
    draw_crowd(blip, HORIZON + 14.0 + shake, 28.0, hazed(c(0.24, 0.30, 0.20), low, 0.12),
        t, 0xa7c, 30, roar);
    blip.fill_rect(0.0, HORIZON + 10.0 + shake, WIN_W as f32, 9.0, c(0.80, 0.80, 0.78));
    for i in 0..17 { blip.fill_rect(i as f32 * 40.0, HORIZON + 10.0 + shake, 20.0, 9.0, c(0.86, 0.30, 0.24)); }
    let tarmac = c(0.50, 0.52, 0.55);
    blip.fill_rect(0.0, HORIZON + 19.0 + shake, WIN_W as f32, FLOOR_Y - HORIZON - 19.0, tarmac);
    blip.fill_rect(0.0, HORIZON + 40.0 + shake, WIN_W as f32, 2.5, c(0.92, 0.80, 0.28));
    blip.fill_rect(0.0, FLOOR_Y - 8.0 + shake, WIN_W as f32, 8.0, shade(tarmac, 0.8));

    // Ammunition crates stacked at either edge.
    for (x, n) in [(2.0f32, 3), (598.0, 2)] {
        for i in 0..n {
            let top = FLOOR_Y - 26.0 * (i + 1) as f32 + shake;
            let crate_c = c(0.36, 0.42, 0.26);
            blip.fill_rect(x, top, 40.0, 26.0, crate_c);
            blip.fill_rect(x, top, 40.0, 4.0, blend(crate_c, BLIP_WHITE, 0.2));
            blip.fill_rect(x + 8.0, top + 11.0, 24.0, 3.0, c(0.90, 0.86, 0.60));
            blip.draw_rect(x, top, 40.0, 26.0, shade(crate_c, 0.5));
        }
    }
}
