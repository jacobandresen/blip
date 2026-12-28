//! The third bonus round's car: a wedge of a coupé in three parts, each beaten flat on its own.

use super::*;

/// The car in the light of the stage, its parts as far gone as `g.barrels` says.
pub(crate) fn draw_car(blip: &Blip, g: &Game, shake: f32) {
    let c = |r: f32, g: f32, b: f32| BlipColor { r, g, b, a: 1.0 };
    let (paint, low, chrome, glass) = (c(0.86, 0.16, 0.20), c(0.52, 0.08, 0.14), c(0.80, 0.82, 0.86), c(0.45, 0.70, 0.80));
    let floor = FLOOR_Y + shake;
    // How beaten each part is (0 new, 1 flat), and how far it jumps from the last blow.
    let gone: [f32; 3] = std::array::from_fn(|i| 1.0 - g.barrels[i].hp.max(0) as f32 / CAR_HP as f32);
    let jolt = g.barrels[..3].iter().map(|b| if b.hit_t < 0.2 { (b.hit_t * 70.0).sin() * 2.5 * (1.0 - b.hit_t / 0.2) } else { 0.0 }).sum::<f32>();
    let [nose, cabin, tail] = gone;
    let x = |v: f32| CAR_X + v + jolt * 0.6;
    let sill = floor - 15.0 + jolt;
    let up = |tall: f32, gone: f32| sill - tall * (1.0 - 0.55 * gone);
    blip.fill_ellipse(x(0.0), floor + 1.0, 128.0, 6.0, 0.0, with_alpha(INK, 0.45));
    // The outline first, a couple of pixels fatter, then the panels: a crumple is a dip in the middle of a top edge.
    let panel = |a: f32, b: f32, ta: f32, tb: f32, gone: f32, dip: f32, col: BlipColor| {
        let mid = (a + b) / 2.0;
        let (ya, yb) = (up(ta, gone), up(tb, gone));
        let ym = (ya + yb) / 2.0 + dip * gone;
        for (grow, col) in [(2.5, INK), (0.0, col)] {
            blip.fill_quad((x(a) - grow, ya - grow), (x(mid), ym - grow), (x(mid), sill + grow), (x(a) - grow, sill + grow), col);
            blip.fill_quad((x(mid), ym - grow), (x(b) + grow, yb - grow), (x(b) + grow, sill + grow), (x(mid), sill + grow), col);
        }
    };
    // Cabin: roof on its pillars, the glass in it while it lasts.
    let roof = up(76.0, cabin);
    for (grow, col) in [(2.5, INK), (0.0, paint)] {
        blip.fill_quad((x(-22.0) - grow, roof - grow), (x(42.0) + grow, roof - grow + 3.0 * cabin), (x(74.0) + grow, up(40.0, cabin)), (x(-58.0) - grow, up(36.0, cabin)), col);
    }
    let pane = |a: (f32, f32), b: (f32, f32), d: (f32, f32), e: (f32, f32)| blip.fill_quad(a, b, d, e, if cabin > 0.6 { shade(INK, 1.0) } else { glass });
    let (gt, gb) = (roof + 5.0, up(41.0, cabin));
    pane((x(-20.0), gt), (x(6.0), gt), (x(6.0), gb), (x(-46.0), gb));
    pane((x(11.0), gt), (x(39.0), gt), (x(62.0), gb), (x(11.0), gb));
    if cabin > 0.25 && cabin <= 0.6 {
        for (cx, cy) in [(-12.0, 0.5), (30.0, 0.45)] {
            let at = (x(cx), gt + (gb - gt) * cy);
            for k in 0..6 {
                let a = k as f32 * 1.047 + cx;
                blip.draw_line_ex(at.0, at.1, at.0 + a.cos() * 11.0, at.1 + a.sin() * 8.0, 1.0, BLIP_WHITE);
            }
        }
    }
    panel(-58.0, 64.0, 38.0, 40.0, cabin, 6.0, paint);
    panel(-122.0, -56.0, 24.0, 38.0, nose, 14.0, paint);
    panel(62.0, 118.0, 42.0, 36.0, tail, 12.0, paint);
    // The dark flank below the crease, the door and its handle, the vents behind it.
    blip.fill_rect(x(-120.0), sill - 9.0, 236.0, 9.0, low);
    blip.fill_rect(x(-120.0), sill - 11.0, 236.0, 2.0, blend(paint, BLIP_WHITE, 0.4));
    blip.draw_line_ex(x(-44.0), up(35.0, cabin), x(-40.0), sill, 1.5, INK);
    blip.draw_line_ex(x(28.0), up(37.0, cabin), x(28.0), sill, 1.5, INK);
    blip.fill_rect(x(14.0), up(26.0, cabin), 9.0, 3.0, chrome);
    for k in 0..4 { blip.draw_line_ex(x(38.0 + k as f32 * 6.0), up(30.0, cabin), x(35.0 + k as f32 * 6.0), up(16.0, cabin), 2.0, INK); }
    // Lamps: lit while their end of the car lives.
    let lamp = if nose < 0.5 { blip::BLIP_CREAM } else { c(0.25, 0.25, 0.28) };
    if nose < 0.5 { blip.fill_glow_circle(x(-120.0), up(16.0, nose), 12.0, with_alpha(blip::BLIP_CREAM, 0.35)); }
    blip.fill_rect(x(-122.0), up(18.0, nose), 7.0, 6.0, lamp);
    blip.fill_rect(x(111.0), up(28.0, tail), 7.0, 9.0, if tail < 0.5 { c(1.0, 0.45, 0.2) } else { c(0.25, 0.12, 0.12) });
    // The bumpers hang by one end once their part has gone.
    blip.draw_line_ex(x(-128.0), sill - 2.0 + 12.0 * f32::from(nose >= 1.0), x(-104.0), sill - 2.0, 5.0, chrome);
    blip.draw_line_ex(x(100.0), sill - 2.0, x(124.0), sill - 2.0 + 12.0 * f32::from(tail >= 1.0), 5.0, chrome);
    for (wx, flat) in [(-78.0f32, nose), (80.0, tail)] {
        let r = 17.0 - 4.0 * flat;
        blip.fill_circle(x(wx), floor - r, r + 1.5, INK);
        blip.fill_circle(x(wx), floor - r, r - 1.0, c(0.16, 0.16, 0.20));
        blip.fill_circle(x(wx), floor - r, r * 0.55, chrome);
        for k in 0..5 {
            let a = k as f32 * std::f32::consts::TAU / 5.0;
            blip.draw_line_ex(x(wx), floor - r, x(wx) + a.cos() * r * 0.5, floor - r + a.sin() * r * 0.5, 1.5, INK);
        }
    }
    // Bits fly off a part as it goes, and it smokes after.
    for (i, b) in g.barrels[..3].iter().enumerate().filter(|(_, b)| b.broke_t >= 0.0) {
        let t = b.broke_t;
        for j in 0..10 {
            let (vx, vy) = ((scatter(i * 10 + j, 0xd1) - 0.5) * 300.0, 130.0 + scatter(i * 10 + j, 0xd2) * 190.0);
            let (px, py) = (b.x + vx * t, floor - 30.0 - vy * t + 430.0 * t * t);
            if t > 1.0 || py > floor { continue; }
            blip.fill_rect(px - 4.0, py - 3.0, 9.0, 6.0, INK);
            blip.fill_rect(px - 3.0, py - 2.0, 7.0, 4.0, [paint, chrome, glass][j % 3]);
        }
        for j in 0..4 {
            let k = (t * 0.6 + j as f32 * 0.25).fract();
            blip.fill_circle(b.x + (scatter(j, 0xa7 + i as u32) - 0.5) * 26.0 + k * 10.0, sill - 22.0 - k * 52.0, 4.0 + k * 11.0,
                BlipColor { r: 0.72, g: 0.70, b: 0.74, a: 0.34 * (1.0 - k) });
        }
    }
}
