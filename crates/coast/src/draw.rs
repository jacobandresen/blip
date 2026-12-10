//! Drawing COAST: the sky for the time of day, the far scenery sliding with the bends, the road slice by slice from
//! the horizon in (each slice's ground, road, signs, scenery and cars, so a crest hides what is beyond it), then the
//! roadster and the HUD.

use crate::levels::{place, Far, Look, COLUMNS, STAGES};
use crate::props::Kind;
use crate::*;
use blip::macroquad::prelude::{draw_texture_ex, vec2, DrawTextureParams, ImageFormat, Rect};
use blip::macroquad::texture::{Image, Texture2D};
use blip::color::from_rgb as rgb;
use blip::{blend, load_png_smooth, BlipColor, BLIP_INK, BLIP_RED, BLIP_SEA};

pub struct Art {
    pub props: Vec<Texture2D>,
    /// The traffic from behind, and coming the other way from the front: per model, per colour.
    pub traffic: [[Texture2D; 4]; 3],
    pub oncoming: [[Texture2D; 4]; 3],
    /// The traffic's pictures as pixels, for the paint of their sides and roofs: the backs, then the fronts.
    pub traffic_px: Vec<Image>,
    pub postcard: Texture2D,
}

impl Art {
    pub fn load() -> Art {
        let s = load_png_smooth;
        let props = Kind::ALL.iter().map(|k| s(match k {
            Kind::Pine => blip::png!("PINE"), Kind::Birch => blip::png!("BIRCH"), Kind::Palm => blip::png!("PALM"),
            Kind::Apple => blip::png!("APPLE"), Kind::Bush => blip::png!("BUSH"), Kind::Heather => blip::png!("HEATHER"),
            Kind::DuneGrass => blip::png!("DUNEGRASS"), Kind::House => blip::png!("HOUSE"), Kind::Cottage => blip::png!("COTTAGE"),
            Kind::Hut => blip::png!("HUT"), Kind::Lighthouse => blip::png!("LIGHTHOUSE"), Kind::Turbine => blip::png!("TURBINE"),
            Kind::Rock => blip::png!("ROCK"), Kind::Boulder => blip::png!("BOULDER"), Kind::Umbrella => blip::png!("UMBRELLA"),
            Kind::Lamp => blip::png!("LAMP"), Kind::ChevronL => blip::png!("CHEVRON_L"), Kind::ChevronR => blip::png!("CHEVRON_R"),
            Kind::Sheep => blip::png!("SHEEP"), Kind::Boat => blip::png!("BOAT"), Kind::Post => blip::png!("POST"),
            Kind::Buoy => blip::png!("BUOY"),
        })).collect();
        let png = |name: &str| -> &'static [u8] {
            match name {
                "HATCH0" => blip::png!("HATCH0"), "HATCH1" => blip::png!("HATCH1"), "HATCH2" => blip::png!("HATCH2"), "HATCH3" => blip::png!("HATCH3"),
                "VAN0" => blip::png!("VAN0"), "VAN1" => blip::png!("VAN1"), "VAN2" => blip::png!("VAN2"), "VAN3" => blip::png!("VAN3"),
                "TRUCK0" => blip::png!("TRUCK0"), "TRUCK1" => blip::png!("TRUCK1"), "TRUCK2" => blip::png!("TRUCK2"), "TRUCK3" => blip::png!("TRUCK3"),
                "HATCHF0" => blip::png!("HATCHF0"), "HATCHF1" => blip::png!("HATCHF1"), "HATCHF2" => blip::png!("HATCHF2"), "HATCHF3" => blip::png!("HATCHF3"),
                "VANF0" => blip::png!("VANF0"), "VANF1" => blip::png!("VANF1"), "VANF2" => blip::png!("VANF2"), "VANF3" => blip::png!("VANF3"),
                "TRUCKF0" => blip::png!("TRUCKF0"), "TRUCKF1" => blip::png!("TRUCKF1"), "TRUCKF2" => blip::png!("TRUCKF2"), _ => blip::png!("TRUCKF3"),
            }
        };
        let names = ["HATCH0", "HATCH1", "HATCH2", "HATCH3", "VAN0", "VAN1", "VAN2", "VAN3", "TRUCK0", "TRUCK1", "TRUCK2", "TRUCK3",
            "HATCHF0", "HATCHF1", "HATCHF2", "HATCHF3", "VANF0", "VANF1", "VANF2", "VANF3", "TRUCKF0", "TRUCKF1", "TRUCKF2", "TRUCKF3"];
        let traffic: Vec<Texture2D> = names.iter().map(|n| s(png(n))).collect();
        let traffic_px = names.iter().map(|n| Image::from_file_with_format(png(n), Some(ImageFormat::Png)).expect("built-in picture")).collect();
        Art {
            props,
            traffic: std::array::from_fn(|m| std::array::from_fn(|c| traffic[m * 4 + c].clone())),
            oncoming: std::array::from_fn(|m| std::array::from_fn(|c| traffic[12 + m * 4 + c].clone())),
            traffic_px,
            postcard: s(blip::png!("POSTCARD")),
        }
    }
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> BlipColor { blend(rgb(a), rgb(b), t) }

/// The sky through the day, by the trip's column: morning, noon, noon, afternoon, golden evening. Top, horizon, sun.
const SKIES: [([u8; 3], [u8; 3], [u8; 3]); COLUMNS] = [
    ([92, 168, 236], [206, 232, 246], [255, 248, 214]),
    ([70, 150, 236], [196, 228, 250], [255, 250, 224]),
    ([84, 156, 230], [214, 234, 244], [255, 246, 210]),
    ([104, 142, 214], [246, 218, 182], [255, 226, 160]),
    ([96, 96, 176], [255, 176, 128], [255, 196, 110]),
];
const SEA: [[u8; 3]; 2] = [[64, 146, 206], [78, 160, 216]];

/// The time of day at the car: (top, horizon, sun) blended into the stage being driven.
fn sky(g: &Game) -> (BlipColor, BlipColor, BlipColor) {
    let i = g.car.seg();
    let s = g.road.seg(i);
    let col = |leg: usize| place(g.road.route[leg.min(g.road.route.len() - 1)]).0;
    let to = SKIES[col(s.leg)];
    let (from, t) = if s.leg == 0 { (to, 1.0) } else { (SKIES[col(s.leg - 1)], (s.at as f32 / BLEND as f32).min(1.0)) };
    (mix(from.0, to.0, t), mix(from.1, to.1, t), mix(from.2, to.2, t))
}

pub fn draw(blip: &Blip, g: &Game, art: &Art, hair: &crate::roadster::Hair) {
    scene(blip, g, art, hair);
    match g.state {
        State::Title => title(blip),
        State::Radio => radio(blip, g),
        State::Results => results(blip, g),
        _ => hud(blip, g),
    }
    g.fx.draw(blip);
}

// ---- the scene ----------------------------------------------------------------------------------------------------

fn scene(blip: &Blip, g: &Game, art: &Art, hair: &crate::roadster::Hair) {
    let (top, haze, sun) = sky(g);
    blip.fill_bands(0.0, 0.0, SCREEN_W, HORIZON + 2.0, 24, |t| blend(top, haze, t * t));
    let (sx, sy, r) = sun_at(g);
    blip.fill_circle(sx, sy, r * 1.8, BlipColor { a: 0.18, ..sun });
    blip.fill_circle(sx, sy, r, sun);
    clouds(blip, g, haze);
    let (from, to, t) = g.road.look(g.car.seg());
    far_layer(blip, g, from, to, t, haze);
    // The ground out to the horizon.
    let ground = blend(mix(from.grass[0], to.grass[0], t), haze, 0.55);
    blip.fill_rect(0.0, HORIZON, SCREEN_W, SCREEN_H - HORIZON, ground);
    let mut slices = Vec::with_capacity(DRAW);
    g.road.project(&g.cam(), &mut slices);
    // Far slices are under a pixel tall (past about 35 segments): their ground is drawn as one band from the first of
    // them, a sixth of the quads, which software rendering needs (9 frames a second headless before).
    let mut from: Option<Pt> = None;
    for sl in slices.iter().rev() {
        let f = from.unwrap_or(sl.far);
        let ground = if sl.near.y <= f.y { from = None; None }
            else if sl.near.y - f.y < 1.5 { from = Some(f); None }
            else { from = None; Some(f) };
        slice(blip, g, art, sl, ground, haze);
    }
    roadster(blip, g, hair);
    flare(blip, g, sun);
}

/// The sun on screen: high and pale in the morning, low and large toward evening. Centre and radius.
fn sun_at(g: &Game) -> (f32, f32, f32) {
    let col = place(g.road.route[g.leg.min(g.road.route.len() - 1)]).0;
    let sx = (SCREEN_W * 0.72 - g.sky_x * 0.15).rem_euclid(SCREEN_W + 200.0) - 100.0;
    (sx, 60.0 + col as f32 * 18.0, 16.0 + col as f32 * 4.0)
}

/// The camera's lens flare from a low sun ahead: a row of faint discs from the sun through the middle of the
/// picture, as in the evening chase-camera footage; none while the sun is high or off screen.
fn flare(blip: &Blip, g: &Game, sun: BlipColor) {
    let (sx, sy, _) = sun_at(g);
    let low = ((sy - 80.0) / 50.0).clamp(0.0, 1.0);
    let on = (1.0 - ((sx - SCREEN_W / 2.0) / (SCREEN_W * 0.6)).abs()).clamp(0.0, 1.0);
    let k = low * on;
    if k < 0.05 { return; }
    let (cx, cy) = (SCREEN_W / 2.0, SCREEN_H * 0.55);
    for (t, r, a) in [(0.45, 7.0, 0.22), (0.8, 16.0, 0.14), (1.25, 5.0, 0.26), (1.6, 26.0, 0.1), (2.0, 11.0, 0.18)] {
        let (x, y) = (sx + (cx - sx) * t, sy + (cy - sy) * t);
        blip.fill_circle(x, y, r, BlipColor { a: a * k, ..blend(sun, BLIP_WHITE, 0.4) });
    }
}

/// Drifting clouds, sliding with the bends.
fn clouds(blip: &Blip, g: &Game, haze: BlipColor) {
    // Fair-weather cumulus: a flat grey-blue base in the shade, sunlit puffs heaped on it, smaller and flatter with
    // the distance down to the horizon.
    let lit = blend(BLIP_WHITE, haze, 0.15);
    let base = blend(rgb([176, 190, 212]), haze, 0.3);
    for k in 0..6 {
        let h = |s: i32| blip::math::hash(k, s, 59);
        let x = (k as f32 * 151.0 - g.sky_x * 0.3 + blip::now() * 3.0).rem_euclid(SCREEN_W + 200.0) - 100.0;
        let y = 46.0 + h(1) * 70.0;
        let s = 1.15 - (y - 46.0) / 70.0 * 0.55;
        let w = (36.0 + h(2) * 34.0) * s;
        blip.fill_ellipse(x, y, w, 7.0 * s, 0.0, base);
        let puffs = 3 + (h(3) * 3.0) as i32;
        for p in 0..puffs {
            let f = (p as f32 + 0.5) / puffs as f32 * 2.0 - 1.0;
            let r = w * (0.42 - 0.22 * f.abs()) * (0.8 + 0.4 * blip::math::hash(k * 7 + p, 4, 59));
            let (px, py) = (x + f * w * 0.62, y - 4.0 * s - r * 0.55);
            blip.fill_ellipse(px, py + r * 0.18, r, r * 0.62, 0.0, base);
            blip.fill_ellipse(px - r * 0.1, py, r * 0.9, r * 0.55, 0.0, lit);
        }
    }
}

/// The far silhouette for a look: a sea horizon with islands, hills, forest, rooftops, cliffs or peaks.
fn far_layer(blip: &Blip, g: &Game, from: &Look, to: &Look, t: f32, haze: BlipColor) {
    for (look, alpha) in [(from, 1.0 - t), (to, t)] {
        if alpha <= 0.01 { continue; }
        let far = BlipColor { a: alpha, ..blend(rgb(look.far_ink), haze, 0.35) };
        let near = BlipColor { a: alpha, ..blend(rgb(look.near_ink), haze, 0.15) };
        let sea = BlipColor { a: alpha, ..blend(rgb(SEA[0]), haze, 0.3) };
        let shape = |x: f32, seed: u32, scale: f32| blip::math::fbm(x / scale, 0.5, seed, 3);
        let step = 4.0;
        let n = (SCREEN_W / step) as usize + 1;
        if look.far == Far::Sea || look.water != 0 { blip.fill_rect(0.0, HORIZON - 6.0, SCREEN_W, 8.0, sea); }
        for k in 0..n {
            let x = k as f32 * step;
            let wx1 = x + g.sky_x * 0.4;
            let wx2 = x + g.sky_x * 0.8;
            let h1 = match look.far {
                Far::Sea => if shape(wx1, 3, 90.0) > 0.62 { (shape(wx1, 4, 30.0) - 0.3) * 30.0 } else { 0.0 },
                Far::Hills => 14.0 + shape(wx1, 5, 120.0) * 40.0,
                // Tree tops: a point every 10 px.
                Far::Forest => { let p = ((wx1 / 10.0).fract() - 0.5).abs(); 16.0 + shape(wx1, 6, 60.0) * 24.0 + (0.5 - p) * 14.0 }
                Far::Town => 10.0 + shape(wx1, 7, 140.0) * 16.0 + ((wx1 / 22.0).floor() * 7.3).sin().abs() * 16.0,
                Far::Cliffs => 20.0 + shape(wx1, 8, 160.0) * 44.0,
                Far::Peaks => { let p = ((wx1 / 90.0).fract() - 0.5).abs(); 20.0 + (0.5 - p) * 110.0 * shape(wx1, 9, 200.0) }
            };
            if h1 > 0.0 { blip.fill_rect(x, HORIZON - h1, step, h1 + 1.0, far); }
            let h2 = match look.far {
                Far::Sea => 0.0,
                Far::Forest => 6.0 + shape(wx2, 10, 40.0) * 16.0,
                _ => 2.0 + shape(wx2, 11, 80.0) * 14.0,
            };
            if h2 > 0.0 { blip.fill_rect(x, HORIZON - h2 + 1.0, step, h2 + 1.0, near); }
        }
    }
}

/// One slice: its ground from `ground` (the far edge of the band it closes; none when it is part of a nearer band or
/// hidden), then its gates, scenery, postcards and cars.
fn slice(blip: &Blip, g: &Game, art: &Art, sl: &Slice, ground: Option<Pt>, haze: BlipColor) {
    let (n, f) = (sl.near, ground.unwrap_or(sl.far));
    let i = sl.i;
    let fog = ((sl.n as f32 / DRAW as f32).powf(1.6)).min(1.0) * 0.85;
    let (from, to, t) = g.road.look(i);
    let alt = (i / 3) % 2;
    let c = |pick: fn(&Look) -> [[u8; 3]; 2]| blend(mix(pick(from)[alt], pick(to)[alt], t), haze, fog);
    let (roads, count) = g.road.roads(i);
    if ground.is_some() {
        blip.fill_rect(0.0, f.y, SCREEN_W, n.y - f.y, c(|l| l.grass));
        // Tufts in the grass near by, darker and lighter blades, standing up from the ground.
        if sl.n < 40 && n.y - f.y > 0.5 {
            let (cx, w) = (roads[0].0, roads[0].1 + VERGE);
            let k = (1.0 - sl.n as f32 / 40.0) * (1.0 - fog);
            let blade = c(|l| l.grass);
            for j in 0..18 {
                let h = |s: i32| blip::math::hash(i as i32 * 17 + j, s, 409);
                let side = if h(1) < 0.5 { -1.0 } else { 1.0 };
                let x = cx + side * (w + 0.1 + h(2) * 2.2);
                let wet = if count == 1 { to.water } else { 0 };
                if wet != 0 && (wet == 2 || wet as f32 == side) { continue; }
                let y = n.y + (f.y - n.y) * h(3);
                let px = n.at(x) + (f.at(x) - n.at(x)) * h(3);
                let tall = (n.w() * 0.03).clamp(1.0, 7.0);
                let col = if h(4) < 0.5 { blend(blade, BLIP_INK, 0.25) } else { blend(blade, BLIP_WHITE, 0.18) };
                blip.fill_rect(px, y - tall, 1.0f32.max(tall * 0.25), tall, BlipColor { a: k, ..col });
                blip.fill_rect(px + tall * 0.35, y - tall * 0.7, 1.0f32.max(tall * 0.25), tall * 0.7, BlipColor { a: k, ..col });
            }
        }
        // The land as a patchwork of fields, each a shade lighter or darker, changing every few hundred metres.
        if sl.n < 120 {
            let (cx, w) = (roads[0].0, roads[0].1 + VERGE);
            for side in [-1.0f32, 1.0] {
                for k in 0..3 {
                    let h = blip::math::hash((i / 24) as i32 * 2 + (side > 0.0) as i32, k, 71);
                    let (a, b) = (cx + side * (w + 1.5 + 3.0 * k as f32), cx + side * (w + 4.5 + 3.0 * k as f32));
                    let shade = if h < 0.5 { BLIP_INK } else { BLIP_WHITE };
                    let col = BlipColor { a: 0.07 * (2.0 * h - 1.0).abs() * (1.0 - fog), ..shade };
                    blip.fill_quad((n.at(a), n.y), (n.at(b), n.y), (f.at(b), f.y), (f.at(a), f.y), col);
                }
            }
        }
        // Water beyond the verge on its side.
        let water = if count == 1 { to.water } else { 0 };
        if water != 0 {
            // One deep blue (the shallows, whitecaps and swells over it: waves()), barely banded.
            let sea = blend(mix(SEA[0], SEA[1], if (i / 2).is_multiple_of(2) { 0.0 } else { 0.25 }), haze, fog * 0.8);
            let (cx, w) = (roads[0].0, roads[0].1 + VERGE - 1.0);
            if water == -1 || water == 2 {
                blip.fill_quad((0.0, f.y), (f.at(cx - w), f.y), (n.at(cx - w), n.y), (0.0, n.y), sea);
            }
            if water == 1 || water == 2 {
                blip.fill_quad((f.at(cx + w), f.y), (SCREEN_W, f.y), (SCREEN_W, n.y), (n.at(cx + w), n.y), sea);
            }
            for side in [-1.0f32, 1.0] {
                if water == side as i8 || water == 2 { waves(blip, sl, n, f, cx + side * w, side, haze, fog); }
            }
        }
        for &(cx, w, _) in &roads[..count] {
            let quad = |a: f32, b: f32, col: BlipColor| blip.fill_quad((n.at(cx + a), n.y), (n.at(cx + b), n.y), (f.at(cx + b), f.y), (f.at(cx + a), f.y), col);
            let verge = w + VERGE - 1.0;
            quad(-verge, verge, c(|l| l.verge));
            quad(-w - (KERB - 1.0), w + (KERB - 1.0), c(|l| l.kerb));
            quad(-w, w, c(|l| l.road));
            // The asphalt's grain near by: specks of the stone in it, lighter and darker, sized by the distance.
            if sl.n < 45 {
                let k = (1.0 - sl.n as f32 / 45.0) * (1.0 - fog);
                for j in 0..14 {
                    let h = |s: i32| blip::math::hash(i as i32 * 31 + j, s, 211);
                    let (u, v) = (h(1) * 2.0 - 1.0, h(2));
                    let (x0, y) = (n.at(cx + u * w) + (f.at(cx + u * w) - n.at(cx + u * w)) * v, n.y + (f.y - n.y) * v);
                    let s = (n.w() * 0.012).clamp(1.0, 3.0);
                    let col = if h(3) < 0.5 { BlipColor { a: 0.12 * k, ..BLIP_INK } } else { BlipColor { a: 0.1 * k, ..BLIP_WHITE } };
                    blip.fill_rect(x0, y, s * (1.0 + h(4)), s, col);
                }
            }
            // Worn into the asphalt: darker tracks where the wheels run, in each lane; solid white lines at the edges.
            let lanes = (w * 3.0).round().max(1.0) as i32;
            let track = BlipColor { a: 0.1 * (1.0 - fog), ..BLIP_INK };
            for k in 0..lanes {
                let mid = -w + 2.0 * w * (k as f32 + 0.5) / lanes as f32;
                let half = w / lanes as f32;
                for s in [-0.45f32, 0.45] { quad(mid + s * half - 0.06, mid + s * half + 0.06, track); }
            }
            let edge = blend(BLIP_WHITE, haze, fog);
            quad(-w + 0.03, -w + 0.06, edge);
            quad(w - 0.06, w - 0.03, edge);
            let lane = blend(BLIP_CREAM, haze, fog);
            for k in 1..lanes {
                let lx = -w + 2.0 * w * k as f32 / lanes as f32;
                // Between the oncoming lane and the roadster's two, on a plain road: a warning line, long dashes and
                // short gaps, a little wider.
                if lanes == 3 && k == 1 {
                    if blind(&g.road, i) { for s in [-1.0, 1.0] { quad(lx + s * 0.03 - 0.014, lx + s * 0.03 + 0.014, lane); } }
                    else if i % 4 != 3 { quad(lx - 0.026, lx + 0.026, lane); }
                } else if alt == 0 {
                    quad(lx - 0.018, lx + 0.018, lane);
                }
            }
        }
    }
    wheel_tracks(blip, g, sl, ground.is_some(), fog);
    gate(blip, g, sl, fog);
    fork_sign(blip, g, sl, fog);
    for (k, p) in g.road.props_at(i).iter().enumerate() { prop(blip, g, art, sl, p, k, fog); }
    for card in g.road.cards.iter().filter(|c| c.seg == i && !c.taken) {
        let x = g.road.frame_x(i, 0, card.x);
        let w = 0.24 * n.w();
        let h = w * 0.75;
        let bob = (blip::now() * 4.0 + i as f32).sin() * 0.06 * w;
        let y = n.y - 420.0 * n.k * 0.85 + bob;
        blip.draw_shadow(n.at(x), n.y, w * 0.8);
        blip.draw_texture_tinted(&art.postcard, n.at(x) - w / 2.0, y - h, w, h, BlipColor { a: 1.0 - fog, ..BLIP_WHITE });
    }
    for can in g.road.cans.iter().filter(|c| c.seg == i && !c.taken) {
        let x = n.at(g.road.frame_x(i, 0, can.x));
        nitro_bottle(blip, x, n.y, 0.16 * n.w(), fog);
    }
    for car in g.cars.iter().filter(|c| c.seg() == i) { traffic_car(blip, g, art, sl, car, fog); }
}

/// Is the road short of sight at segment `i`: a car SIGHT segments on hidden by a crest from a driver's eye? There the
/// line to the oncoming lane is a solid double one (no overtaking), as on a real road.
fn blind(road: &Road, i: usize) -> bool {
    const SIGHT: usize = 60;
    let (eye, car) = (road.seg(i).y0 + 400.0, road.seg(i + SIGHT).y1 + 250.0);
    (1..SIGHT).any(|k| road.seg(i + k).y1 > eye + (car - eye) * k as f32 / SIGHT as f32)
}

/// The roadster's tracks in the verge on this slice: two ruts a wheelbase apart, darker than the ground, fading as
/// they age.
fn wheel_tracks(blip: &Blip, g: &Game, sl: &Slice, ground: bool, fog: f32) {
    if !ground || sl.n > 80 { return; }
    let (n, f) = (sl.near, sl.far);
    let (z0, z1) = (sl.i as f32 * SEG, (sl.i + 1) as f32 * SEG);
    let pts: Vec<(f32, f32)> = g.tracks.iter().filter(|(z, _)| *z >= z0 - SEG * 0.25 && *z < z1 + SEG * 0.25).copied().collect();
    if pts.is_empty() { return; }
    let x = pts.iter().map(|p| p.1).sum::<f32>() / pts.len() as f32;
    let x = g.road.frame_x(sl.i, 0, x);
    let col = BlipColor { a: 0.5 * (1.0 - fog), ..BLIP_INK };
    for side in [-1.0f32, 1.0] {
        let (a, b) = (x + side * 0.1 - 0.025, x + side * 0.1 + 0.025);
        blip.fill_quad((n.at(a), n.y), (n.at(b), n.y), (f.at(b), f.y), (f.at(a), f.y), col);
    }
}

/// Waves on the water beside the road, from the shore at `shore` out on `side`: swells rolling in toward the shore
/// every WAVE_SECS (the surf's own rhythm, tunes.rs), lifting and brightening as they near it, then breaking into a line
/// of foam that runs up the beach and draws back; and the sun's glitter on the open water.
#[allow(clippy::too_many_arguments)]
fn waves(blip: &Blip, sl: &Slice, n: Pt, f: Pt, shore: f32, side: f32, haze: BlipColor, fog: f32) {
    if sl.n > 70 || n.y - f.y < 0.5 { return; }
    let now = blip::now();
    let z = sl.i as f32;
    // The swells reach the shore unevenly along it, as real ones do.
    let along = 0.12 * (z * 0.07).sin() + 0.06 * (z * 0.19 + 1.0).sin();
    let strip = |d0: f32, d1: f32, col: BlipColor| {
        let (a, b) = (shore + side * d0, shore + side * d1);
        blip.fill_quad((n.at(a), n.y), (n.at(b), n.y), (f.at(b), f.y), (f.at(a), f.y), col);
    };
    // The shallows: turquoise over the sand near the shore, deepening out to the sea's blue.
    let shallow = blend(rgb([92, 196, 206]), haze, fog * 0.8);
    strip(0.0, 0.8, BlipColor { a: 0.75 * (1.0 - fog * 0.5), ..shallow });
    strip(0.8, 1.8, BlipColor { a: 0.4 * (1.0 - fog * 0.5), ..shallow });
    strip(1.8, 3.2, BlipColor { a: 0.15 * (1.0 - fog * 0.5), ..shallow });
    // Whitecaps out on the open water, each breaking white then fading.
    if sl.n < 60 {
        for k in 0..4 {
            let h = |s: i32| blip::math::hash(sl.i as i32 * 5 + k, s, 83);
            let life = (now * (0.35 + 0.3 * h(1)) + h(2)).fract();
            if life > 0.4 { continue; }
            let d = 2.0 + h(3) * 8.0;
            let a = (1.0 - life / 0.4) * 0.8 * (1.0 - fog);
            strip(d, d + 0.12 + 0.2 * h(4), BlipColor { a, ..BLIP_WHITE });
        }
    }
    let light = blend(rgb([206, 232, 244]), haze, fog);
    for k in 0..3 {
        // Each swell: k thirds of the way through its run in from 5 half-widths out.
        let u = ((now / WAVE_SECS + k as f32 / 3.0 + along) % 1.0 + 1.0) % 1.0;
        let d = 5.0 * (1.0 - u);
        let near = u * u;
        let crest = BlipColor { a: 0.18 + 0.5 * near, ..light };
        strip(d, d + 0.05 + 0.12 * near, crest);
        strip(d + 0.05 + 0.12 * near, d + 0.2 + 0.25 * near, BlipColor { a: 0.18 * near, ..blend(rgb(SEA[0]), BLIP_INK, 0.3) });
    }
    // The break: foam running up the sand and back, thinning as it draws back.
    let u = ((now / WAVE_SECS + along) % 1.0 + 1.0) % 1.0;
    let run = if u < 0.25 { u / 0.25 } else { 1.0 - (u - 0.25) / 0.75 };
    let foam = BlipColor { a: (0.5 + 0.45 * run) * (1.0 - fog), ..BLIP_WHITE };
    strip(-0.1 * run, 0.06 + 0.14 * run, foam);
    // Glitter: specks lit where the sun's path crosses the water, twinkling.
    if sl.n > 20 {
        for k in 0..3 {
            let h = blip::math::hash(sl.i as i32, k, 59);
            let tw = ((now * 3.0 + h * 17.0).sin() * 0.5 + 0.5).powi(4);
            if tw < 0.3 { continue; }
            let x = shore + side * (1.0 + h * 6.0);
            blip.fill_rect(n.at(x), n.y - 1.0, (n.w() * 0.05).clamp(1.0, 4.0), 1.0, BlipColor { a: tw * (1.0 - fog * 0.5), ..rgb([255, 250, 230]) });
        }
    }
}

/// Seconds between waves breaking on the shore: the surf loop's two waves in its eight seconds (tunes.rs).
pub const WAVE_SECS: f32 = 4.0;

/// The start line, a checkpoint or the goal: an arch over the road.
fn gate(blip: &Blip, g: &Game, sl: &Slice, fog: f32) {
    let s = g.road.seg(sl.i);
    let (label, colour) = match s.gate {
        Gate::None => return,
        Gate::Start => ("START", BLIP_RED),
        Gate::Checkpoint => ("CHECKPOINT", BLIP_SEA),
        Gate::Goal => ("GOAL", BLIP_GOLD),
    };
    let n = sl.near;
    let (cx, w, _) = g.road.roads(sl.i).0[0];
    let (l, r) = (n.at(cx - w - 0.15), n.at(cx + w + 0.15));
    let top = n.y - 1800.0 * n.k * YS / XS;
    let post = (0.06 * n.w()).max(2.0);
    let alpha = 1.0 - fog;
    let ink = BlipColor { a: alpha, ..BLIP_INK };
    for x in [l, r] { blip.fill_rect(x - post / 2.0 - 1.0, top - 1.0, post + 2.0, n.y - top + 1.0, ink); blip.fill_rect(x - post / 2.0, top, post, n.y - top, BlipColor { a: alpha, ..BLIP_CREAM }); }
    let bh = (0.3 * n.w()).max(3.0);
    blip.fill_rect(l - 1.0, top - 1.0, r - l + 2.0, bh + 2.0, ink);
    blip.fill_rect(l, top, r - l, bh, BlipColor { a: alpha, ..colour });
    let size = (bh / 9.0).floor().clamp(1.0, 4.0);
    if bh > 8.0 {
        let tw = blip::text_width(label, size);
        blip.draw_text(label, ((l + r) / 2.0 - tw / 2.0).round(), (top + bh / 2.0 - 3.5 * size).round(), size, BlipColor { a: alpha, ..BLIP_WHITE });
    }
}

/// The fork's sign in the middle where the roads part: the two stages ahead, left and right.
fn fork_sign(blip: &Blip, g: &Game, sl: &Slice, fog: f32) {
    let s = g.road.seg(sl.i);
    if s.fork != Some(SIGN_AT) { return; }
    let Some((l, r)) = levels::next(g.road.route[s.leg]) else { return };
    let side = g.road.taken[s.leg];
    let a = g.road.apart(SIGN_AT);
    let mid = if side == 0 { 0.0 } else { -side as f32 * a / 2.0 };
    let n = sl.near;
    let w = 1.4 * n.w();
    let h = w * 0.42;
    let x = n.at(mid);
    let y = n.y - 900.0 * n.k * YS / XS;
    let alpha = 1.0 - fog;
    let post = (0.05 * n.w()).max(2.0);
    blip.fill_rect(x - post / 2.0, y, post, n.y - y, BlipColor { a: alpha, ..BLIP_CREAM });
    blip.fill_rect(x - w / 2.0 - 2.0, y - h - 2.0, w + 4.0, h + 4.0, BlipColor { a: alpha, ..BLIP_INK });
    blip.fill_rect(x - w / 2.0, y - h, w / 2.0, h, BlipColor { a: alpha, ..rgb([60, 140, 90]) });
    blip.fill_rect(x, y - h, w / 2.0, h, BlipColor { a: alpha, ..rgb([60, 110, 170]) });
    let size = (h / 30.0).floor().clamp(1.0, 3.0);
    if h > 12.0 {
        let line = |name: &str, cx: f32, arrow: &str| {
            let words: Vec<&str> = name.split(' ').collect();
            let rows = words.len() + 1;
            for (k, word) in std::iter::once(arrow).chain(words.iter().copied()).enumerate() {
                let tw = blip::text_width(word, size);
                let ty = y - h / 2.0 - rows as f32 * 4.5 * size + k as f32 * 9.0 * size;
                blip.draw_text(word, (cx - tw / 2.0).round(), ty.round(), size, BlipColor { a: alpha, ..BLIP_WHITE });
            }
        };
        line(STAGES[l].name, x - w / 4.0, "<<");
        line(STAGES[r].name, x + w / 4.0, ">>");
    }
}

fn prop(blip: &Blip, g: &Game, art: &Art, sl: &Slice, p: &crate::road::Prop, k: usize, fog: f32) {
    let n = sl.near;
    let info = p.kind.info();
    let tex = &art.props[p.kind.index()];
    let w = info.w * n.w();
    if w < 0.6 { return; }
    let h = w * tex.height() / tex.width();
    let x = n.at(g.road.frame_x(sl.i, 0, p.x));
    if x + w < -40.0 || x - w > SCREEN_W + 40.0 { return; }
    let tint = BlipColor { a: 1.0 - fog, ..BLIP_WHITE };
    let bob = if p.kind == Kind::Boat || p.kind == Kind::Buoy { (blip::now() * 1.6 + sl.i as f32).sin() * h * 0.03 } else { 0.0 };
    if !matches!(p.kind, Kind::Boat | Kind::Buoy) && w > 3.0 { cast_shadow(tex, x, n.y, w, h, fog); }
    if info.solid && !matches!(p.kind, Kind::Boat | Kind::Buoy) && w > 6.0 { blip.draw_shadow(x, n.y, w * 0.6); }
    let sways = matches!(p.kind, Kind::Pine | Kind::Birch | Kind::Palm | Kind::Apple | Kind::Bush | Kind::DuneGrass | Kind::Heather);
    if sways && w > 8.0 {
        // The sea wind bends trees and grass inland, more in the gusts, the top most; drawn in bands sheared
        // across, the base still.
        let t = blip::now();
        let phase = (sl.i * 3 + k) as f32;
        let lean = 0.035 + 0.025 * (t * 0.7 + phase * 0.3).sin() + 0.015 * (t * 2.3 + phase).sin();
        let bands = 8;
        let (tw, th) = (tex.width(), tex.height());
        for b in 0..bands {
            let u0 = b as f32 / bands as f32;
            let up = 1.0 - (u0 + 0.5 / bands as f32);
            let dx = lean * w * up * up;
            draw_texture_ex(tex, x - w / 2.0 + dx, n.y - h + h * u0, tint, DrawTextureParams {
                dest_size: Some(vec2(w, h / bands as f32 + 0.5)),
                source: Some(Rect::new(0.0, th * u0, tw, th / bands as f32)),
                ..Default::default()
            });
        }
    } else {
        blip.draw_texture_tinted(tex, x - w / 2.0, n.y - h + bob, w, h, tint);
    }
    if p.kind == Kind::Lighthouse && w > 3.0 {
        // The lamp turns: a flash every four seconds, from the lantern 26 px down the 150 px picture.
        let flash = ((blip::now() * std::f32::consts::TAU / 4.0 + sl.i as f32).sin().max(0.0)).powi(6);
        let ly = n.y - h + h * 26.0 / 150.0;
        blip.fill_circle(x, ly, w * (0.3 + flash * 0.9), BlipColor { a: (0.15 + flash * 0.5) * (1.0 - fog), ..rgb([255, 236, 160]) });
    }
    if p.kind == Kind::Turbine && w > 3.0 {
        // The blades turn, each turbine at its own phase.
        let (hx, hy) = (x, n.y - h + h * 16.0 / 190.0);
        let len = h * 0.36;
        let a0 = blip::now() * 1.8 + (sl.i * 7 + k) as f32;
        let col = BlipColor { a: 1.0 - fog, ..rgb([244, 244, 240]) };
        let thick = (w * 0.12).max(1.0);
        for b in 0..3 {
            let a = a0 + b as f32 * std::f32::consts::TAU / 3.0;
            blip.draw_line_ex(hx, hy, hx + a.cos() * len, hy + a.sin() * len, thick, col);
        }
    }
}

/// A nitrous bottle standing on the road at (x, ground), `w` wide: a blue cylinder with its white band and valve,
/// bobbing and glinting.
fn nitro_bottle(blip: &Blip, x: f32, ground: f32, w: f32, fog: f32) {
    if w < 1.0 { return; }
    let h = w * 2.6;
    let bob = (blip::now() * 4.0 + x * 0.01).sin() * 0.08 * h;
    let y = ground - h * 0.35 + bob;
    let a = 1.0 - fog;
    blip.draw_shadow(x, ground, w * 0.9);
    let blue = crate::rgb_nitro();
    blip.fill_rect(x - w / 2.0 - 1.0, y - h - 1.0, w + 2.0, h + 2.0, BlipColor { a, ..BLIP_INK });
    blip.fill_rect(x - w / 2.0, y - h, w, h, BlipColor { a, ..blue });
    blip.fill_rect(x - w / 2.0, y - h, w * 0.3, h, BlipColor { a: a * 0.5, ..BLIP_WHITE });
    blip.fill_rect(x - w / 2.0, y - h * 0.62, w, h * 0.16, BlipColor { a, ..BLIP_WHITE });
    blip.fill_rect(x - w * 0.18, y - h - w * 0.4, w * 0.36, w * 0.4, BlipColor { a, ..rgb([200, 204, 214]) });
    if w > 10.0 {
        let s = (w / 10.0).floor();
        blip.draw_text("N", (x - blip::text_width("N", s) / 2.0).round(), (y - h * 0.6).round(), s, BlipColor { a, ..BLIP_INK });
    }
    let glow = ((blip::now() * 5.0).sin() * 0.5 + 0.5) * 0.3;
    blip.fill_circle(x, y - h / 2.0, w * 1.1, BlipColor { a: glow * a, ..blue });
}

/// The shadow a picture standing at (x, ground) casts in the afternoon sun (high, to the right and a little behind, as
/// the roadster is lit): its silhouette laid on the ground away from the camera and to the left, drawn in bands, the
/// top falling farthest. (Away, as each slice's ground is drawn after the ground beyond it and would cover a shadow
/// falling toward the camera.)
fn cast_shadow(tex: &Texture2D, x: f32, ground: f32, w: f32, h: f32, fog: f32) {
    let bands = if w > 30.0 { 10 } else { 4 };
    let (tw, th) = (tex.width(), tex.height());
    let (long, side) = (0.2, 0.55);
    let tint = BlipColor { a: 0.34 * (1.0 - fog), ..BLIP_INK };
    for b in 0..bands {
        let (u0, u1) = (b as f32 / bands as f32, (b + 1) as f32 / bands as f32);
        let um = (u0 + u1) / 2.0;
        draw_texture_ex(tex, x - w / 2.0 - (1.0 - um) * h * side, ground - (1.0 - u0) * h * long, tint, DrawTextureParams {
            dest_size: Some(vec2(w, (u1 - u0) * h * long)),
            source: Some(Rect::new(0.0, th * u0, tw, th * (u1 - u0))),
            ..Default::default()
        });
    }
}

/// A traffic model's body as boxes behind its picture, whose sides and roofs show as it is seen from off-centre and
/// from above: the back face in picture pixels (x0, y0, x1, y1), the length in car widths, a picture pixel with the
/// box's paint, and whether its roof shows (a band painted round a box has none).
struct Box3 { back: [f32; 4], len: f32, paint: (u32, u32), roof: bool }

const fn b3(back: [f32; 4], len: f32, paint: (u32, u32), roof: bool) -> Box3 { Box3 { back, len, paint, roof } }

/// Hatchback: the body and the shorter cabin on it; camper: its coloured lower half and white upper; lorry: the box
/// and its band. From the front (FRONTS) the same, but the lorry is one box in the cream of its body. Lengths are kept short of true (2.3 widths for a hatchback) as the sprites are squat beside the
/// camera's height, and true lengths showed roofs as tall as the cars.
const BODIES: [&[Box3]; 3] = [
    &[b3([6.0, 42.0, 130.0, 74.0], 0.6, (10, 60), true), b3([18.0, 10.0, 118.0, 42.0], 0.4, (68, 12), true)],
    &[b3([6.0, 60.0, 142.0, 108.0], 0.7, (10, 90), false), b3([6.0, 8.0, 142.0, 60.0], 0.7, (10, 40), true)],
    &[b3([6.0, 6.0, 158.0, 134.0], 1.0, (12, 100), true), b3([6.0, 40.0, 158.0, 70.0], 1.0, (8, 50), false)],
];

const FRONTS: [&[Box3]; 3] = [
    BODIES[0],
    BODIES[1],
    &[b3([6.0, 6.0, 158.0, 134.0], 1.0, (12, 12), true)],
];

/// Each model's lamps in picture pixels, as gfx.rs paints them: the tail lamps from behind, the headlamps in front.
const TAILS: [[(f32, f32); 2]; 3] = [[(18.0, 55.0), (118.0, 55.0)], [(18.0, 92.0), (130.0, 92.0)], [(27.0, 122.0), (145.0, 122.0)]];
const HEADS: [[(f32, f32); 2]; 3] = [[(24.0, 51.0), (112.0, 51.0)], [(26.0, 84.0), (122.0, 84.0)], [(31.0, 111.0), (133.0, 111.0)]];

/// Where lines along the road at a slice meet on screen: points along it sit at vp + c * k (k the scale), so two
/// points fix vp.
fn vanishing(sl: &Slice) -> Option<(f32, f32)> {
    let (n, f) = (sl.near, sl.far);
    let dk = n.k - f.k;
    if dk.abs() < 1e-9 { return None; }
    Some((n.x - (n.x - f.x) / dk * n.k, n.y - (n.y - f.y) / dk * n.k))
}

/// A car of the traffic, its shadow and its indicator blinking on the side it will move to.
fn traffic_car(blip: &Blip, g: &Game, art: &Art, sl: &Slice, car: &Car, fog: f32) {
    let t = car.z / SEG - sl.i as f32;
    let pt = sl.along(t);
    let m = car.model as usize;
    let tex = if car.oncoming { &art.oncoming[m][car.colour] } else { &art.traffic[m][car.colour] };
    let w = car.width() * pt.w();
    // Each driver holds their line a little loosely: a slow drift of a few centimetres in the lane (seen only).
    let weave = (car.z / SEG * 0.09 + car.id as f32 * 1.7).sin() * 0.012;
    let x = pt.at(car.frame_x(&g.road) + weave);
    let h = w * tex.height() / tex.width();
    let (left, top) = (x - w / 2.0, pt.y - h);
    let s = w / tex.width();
    let lamp = |p: (f32, f32)| (left + p.0 * s, top + p.1 * s);
    // Oncoming, dipped headlamps show through the haze as two points of light before the car itself: the first tell.
    if car.oncoming && w < 6.0 {
        let r = (w * 0.08).max(1.2);
        for p in HEADS[m] { blip.fill_circle(lamp(p).0, lamp(p).1, r, BlipColor { a: 0.85 * (1.0 - fog * 0.4), ..rgb([255, 246, 210]) }); }
    }
    if w < 1.0 { return; }
    let alpha = 1.0 - fog * 0.8;
    // The camera's distance to the car's back, from the scale (pt's k is DEPTH * XS / distance).
    let depth = DEPTH * XS / pt.k;
    let vp = vanishing(sl);
    let length = |b: &Box3| depth / (depth + b.len * car.width() * ROAD_W);
    let bodies = if car.oncoming { FRONTS[m] } else { BODIES[m] };
    if let Some(vp) = vp {
        let r = length(&bodies[0]);
        blip.draw_shadow(vp.0 + (x - vp.0) * r, vp.1 + (pt.y - vp.1) * r, w * r * 1.05);
    }
    blip.draw_shadow(x, pt.y, w * 1.05);
    if let (Some(vp), true) = (vp, w > 6.0) {
        let px = &art.traffic_px[if car.oncoming { 12 } else { 0 } + m * 4 + car.colour];
        let ink = BlipColor { a: alpha, ..BLIP_INK };
        for b in bodies {
            let r = length(b);
            let far = |p: (f32, f32)| (vp.0 + (p.0 - vp.0) * r, vp.1 + (p.1 - vp.1) * r);
            let [x0, y0, x1, y1] = [left + b.back[0] * s, top + b.back[1] * s, left + b.back[2] * s, top + b.back[3] * s];
            let paint = px.get_pixel(b.paint.0, b.paint.1);
            let face = |a: (f32, f32), c: (f32, f32), col: BlipColor| {
                let (fa, fc) = (far(a), far(c));
                blip.fill_quad(a, c, fc, fa, BlipColor { a: alpha, ..col });
                for (p, q) in [(a, fa), (fa, fc), (fc, c)] { blip.draw_line_ex(p.0, p.1, q.0, q.1, s.max(1.0), ink); }
            };
            // The sides in shade, the roof in the sun.
            let side = blend(paint, BLIP_INK, 0.3);
            if x0 > vp.0 { face((x0, y0), (x0, y1), side); }
            if x1 < vp.0 { face((x1, y0), (x1, y1), side); }
            if b.roof && y0 > vp.1 { face((x0, y0), (x1, y0), blend(paint, BLIP_WHITE, 0.15)); }
        }
    }
    blip.draw_texture_tinted(tex, left, top, w, h, BlipColor { a: alpha, ..BLIP_WHITE });
    let glow = |p: (f32, f32), r: f32, a: f32, col: [u8; 3]| {
        let (lx, ly) = lamp(p);
        blip.fill_circle(lx, ly, r * 2.2, BlipColor { a: a * 0.3, ..rgb(col) });
        blip.fill_circle(lx, ly, r, BlipColor { a, ..rgb(col) });
    };
    if car.oncoming {
        // Dipped headlamps; a driver finding the roadster in their lane flashes full beam.
        let full = car.flash > 0.0 && blip::blink_at(car.flash, 4.0);
        for p in HEADS[m] { glow(p, if full { w * 0.12 } else { (w * 0.06).max(1.0) }, if full { 0.9 } else { 0.7 } * alpha, [255, 248, 220]); }
    } else if car.brake > 0.0 {
        // Brake lights as it slows.
        for p in TAILS[m] { glow(p, w * 0.07, 0.85 * alpha, [255, 70, 60]); }
    }
    if let Some(side) = car.signalling() {
        if blip::blink_at(car.signal, 3.0) || car.shift > 0.0 && blip::blink(3.0) {
            let s = (w * 0.12).max(2.0);
            let lx = x + side as f32 * (w / 2.0 - s * 0.4);
            let ly = pt.y - h * 0.42;
            blip.fill_circle(lx, ly, s * 1.6, BlipColor { a: 0.35, ..rgb([255, 190, 60]) });
            blip.fill_rect(lx - s / 2.0, ly - s / 2.0, s, s, rgb([255, 200, 70]));
        }
    }
}

/// The roadster (roadster.rs) behind its shadow, blinking while protected, smoking from its rear tyres when they
/// scrub or spin and throwing up dust off the road.
fn roadster(blip: &Blip, g: &Game, hair: &crate::roadster::Hair) {
    let c = &g.car;
    if c.safe > 0.0 && c.mode == Mode::Drive && blip::blink(10.0) { return; }
    let cx = SCREEN_W / 2.0;
    let now = blip::now();
    let [l, r] = crate::roadster::rear_wheels(g, cx);
    blip.draw_shadow((l.0 + r.0) / 2.0, (l.1 + r.1) / 2.0 + 4.0, (r.0 - l.0).abs().max(120.0) * 1.25);
    // Steam from under the bonnet of a car past half wrecked, beyond the two in the car.
    if c.damage > 0.5 {
        let (bx, by) = crate::roadster::bonnet(g, cx);
        let thick = ((c.damage - 0.5) / 0.5).min(1.0);
        for k in 0..5 {
            let t = (now * 1.3 + k as f32 * 0.2).fract();
            let drift = (now * 2.0 + k as f32 * 1.7).sin() * 8.0;
            blip.fill_circle(bx + drift + (k as f32 - 2.0) * 6.0, by - 6.0 - t * 40.0 * (0.4 + 0.6 * c.pct().max(0.2)), 5.0 + t * 14.0,
                BlipColor { a: (0.25 + 0.3 * thick) * (1.0 - t), ..rgb([228, 228, 232]) });
        }
    }
    // Nitrous: speed lines streaming past the edges of the view.
    if c.boost > 0.0 {
        let k = (c.boost / 0.3).min(1.0);
        for j in 0..14 {
            let h = |s: i32| blip::math::hash(j, s, 777);
            let t = (now * 3.5 + h(1)).fract();
            let ang = h(2) * std::f32::consts::TAU;
            let (dx, dy) = (ang.cos(), ang.sin() * 0.7);
            let (r0, r1) = (180.0 + t * 260.0, 200.0 + t * 380.0);
            let (ox, oy) = (SCREEN_W / 2.0, HORIZON + 40.0);
            blip.draw_line_ex(ox + dx * r0, oy + dy * r0, ox + dx * r1, oy + dy * r1, 3.0, BlipColor { a: 0.6 * k * t, ..BLIP_WHITE });
        }
    }
    crate::roadster::draw(blip, g, cx, &|pose, late| crate::roadster::occupants(blip, g, pose, cx, hair, late));
    // Nitrous flames from the tailpipe: a blue cone with a white core, flickering.
    if c.boost > 0.0 {
        let (ex, ey, k) = crate::roadster::exhaust(g, cx);
        let len = k * (90.0 + 40.0 * (now * 37.0).sin().abs()) * (c.boost / 0.3).min(1.0);
        let r = k * 26.0;
        blip.fill_circle(ex, ey - r * 0.4, r * 2.6, BlipColor { a: 0.22, ..crate::rgb_nitro() });
        blip.fill_triangle((ex - r, ey), (ex + r, ey), (ex + (now * 23.0).sin() * r * 0.5, ey + len * 0.5), BlipColor { a: 0.75, ..crate::rgb_nitro() });
        blip.fill_triangle((ex - r * 0.5, ey), (ex + r * 0.5, ey), (ex, ey + len * 0.28), BlipColor { a: 0.9, ..BLIP_WHITE });
        blip.fill_circle(ex, ey, r * 1.3, BlipColor { a: 0.45, ..crate::rgb_nitro() });
    }
    let y = (l.1 + r.1) / 2.0;
    let puff = |px: f32, k: f32| {
        let t = (now * 6.0 + k).fract();
        blip.fill_circle(px + (k - 0.5) * 10.0 * t, y - 4.0 - t * 18.0, 6.0 + t * 12.0, BlipColor { a: 0.5 * (1.0 - t), ..rgb([236, 236, 236]) });
    };
    if c.scrub > 0.02 || c.mode == Mode::Spin { for (k, px) in [l.0, r.0].iter().enumerate() { puff(*px, k as f32 * 0.37); puff(*px, 0.5 + k as f32 * 0.37); } }
    if c.off > 0.0 && c.speed > MAX_SPEED * 0.15 {
        let (from, to, t) = g.road.look(c.seg());
        let dust = mix(from.verge[0], to.verge[0], t);
        // A cloud thrown up behind, bigger the faster, and grit flung from the tyres.
        let big = 0.6 + c.pct();
        for k in 0..7 {
            let tt = (now * 4.0 + k as f32 * 0.143).fract();
            let side = (k as f32 * 1.7).sin();
            blip.fill_circle(l.0 + (r.0 - l.0) * (k % 3) as f32 / 2.0 + side * tt * 30.0, y - 4.0 - tt * 34.0 * big, (8.0 + tt * 28.0) * big, BlipColor { a: 0.6 * (1.0 - tt), ..blend(dust, BLIP_WHITE, 0.3) });
        }
        for k in 0..10 {
            let h = |s: i32| blip::math::hash(k, s, 91);
            let tt = (now * 3.0 + h(1)).fract();
            let x0 = if k % 2 == 0 { l.0 } else { r.0 };
            blip.fill_rect(x0 + (h(2) - 0.5) * 60.0 * tt, y - 50.0 * tt * (1.0 - tt) * 2.0 * big + tt * 20.0, 2.0, 2.0, blend(dust, BLIP_INK, 0.35));
        }
    }
}

// ---- the HUD -------------------------------------------------------------------------------------------------------

fn hud(blip: &Blip, g: &Game) {
    let w = SCREEN_W;
    blip.draw_hud_bar(28.0);
    blip.draw_coin(8.0, 4.0, 2.0);
    let score = g.sess.score;
    blip.draw_number(score, 32.0, 7.0, 2.0, BLIP_CREAM);
    blip.draw_hud_multiple(score, g.streak.multiple());
    let stage = format!("STAGE {}/{}", (g.leg + 1).min(COLUMNS), COLUMNS);
    blip.draw_text(&stage, w - 8.0 - blip::text_width(&stage, 2.0), 7.0, 2.0, BLIP_CREAM);
    let hi = blip::web::high_score().max(g.sess.score);
    if hi > 0 {
        let line = format!("HI {hi}");
        blip.draw_text(&line, (w / 2.0 - blip::text_width(&line, 2.0) / 2.0).round(), 7.0, 2.0, BLIP_GOLD);
    }
    // The clock, big under the bar.
    let secs = g.time.ceil() as i32;
    let warn = g.time < WARN_SECS && g.state == State::Play;
    let col = if warn && blip::blink(4.0) { BLIP_RED } else if warn { BLIP_WHITE } else { BLIP_GOLD };
    blip.draw_centered_outlined("TIME", w / 2.0, 36.0, 2.0, BLIP_CREAM, BLIP_INK);
    blip.draw_centered_outlined(&secs.to_string(), w / 2.0, 62.0, 5.0, col, BLIP_INK);
    // What is next, and how far.
    let (at, what) = g.target();
    let km = ((at as f32 * SEG - g.car.z).max(0.0) * METRES / 1000.0 * 10.0).ceil() / 10.0;
    let line = format!("{what} {km:.1} KM");
    blip.draw_text_outlined(&line, w - 12.0 - blip::text_width(&line, 2.0), 38.0, 2.0, BLIP_WHITE, BLIP_INK);
    blip.draw_text_outlined(g.stage().name, 12.0, 38.0, 2.0, BLIP_CREAM, BLIP_INK);
    // The speed, bottom left.
    let kmh = g.car.kmh();
    let num = format!("{kmh}");
    blip.draw_text_outlined(&num, 16.0, SCREEN_H - 44.0, 4.0, BLIP_WHITE, BLIP_INK);
    blip.draw_text_outlined("KM/H", 16.0 + blip::text_width("000", 4.0) + 6.0, SCREEN_H - 30.0, 2.0, BLIP_CREAM, BLIP_INK);
    // The rev counter under it, Gran Turismo's way: a bar to 8000 with the red line at 7000, lighting white as the
    // gearbox is about to shift up; the gear beside the speed.
    let revs = g.car.rpm / 8000.0;
    let shift = g.car.rpm > RED_RPM * 0.92 && g.car.gear + 1 < GEARS.len() && blip::blink(12.0);
    for k in 0..16 {
        let on = (k as f32) < revs * 16.0;
        let c = if shift { BLIP_WHITE } else if k >= 14 { BLIP_RED } else if k >= 11 { BLIP_GOLD } else { rgb([110, 220, 140]) };
        blip.fill_rect(16.0 + k as f32 * 8.0, SCREEN_H - 14.0, 6.0, 6.0, if on { c } else { BlipColor { a: 0.45, ..BLIP_INK } });
    }
    let gx = 16.0 + 16.0 * 8.0 + 8.0;
    blip.draw_panel(gx, SCREEN_H - 50.0, 34.0, 44.0, 0.9);
    let gear = format!("{}", g.car.gear + 1);
    blip.draw_text(&gear, (gx + 17.0 - blip::text_width(&gear, 4.0) / 2.0).round(), SCREEN_H - 42.0, 4.0, if g.car.shift > 0.0 { BLIP_WHITE } else { BLIP_GOLD });
    // Nitrous bottles held, beside the gear, counted: lit blue, the one burning draining.
    let count = format!("NITRO {}", g.car.nitro);
    blip.draw_text_outlined(&count, 16.0, SCREEN_H - 66.0, 2.0, if g.car.nitro > 0 { crate::rgb_nitro() } else { BLIP_CREAM }, BLIP_INK);
    for k in 0..NITRO_MAX as usize {
        let x = gx + 42.0 + k as f32 * 16.0;
        let held = k < g.car.nitro as usize;
        let col = if held { crate::rgb_nitro() } else { BlipColor { a: 0.45, ..BLIP_INK } };
        blip.fill_rect(x - 1.0, SCREEN_H - 41.0, 12.0, 34.0, BLIP_INK);
        blip.fill_rect(x, SCREEN_H - 40.0, 10.0, 32.0, col);
        blip.fill_rect(x + 3.0, SCREEN_H - 45.0, 4.0, 5.0, rgb([200, 204, 214]));
        if held { blip.fill_rect(x, SCREEN_H - 28.0, 10.0, 5.0, BLIP_WHITE); }
    }
    if g.car.boost > 0.0 {
        let x = gx + 42.0 + g.car.nitro as f32 * 16.0;
        let f = g.car.boost / BOOST_SECS;
        blip.fill_rect(x - 1.0, SCREEN_H - 41.0, 12.0, 34.0, BLIP_INK);
        blip.fill_rect(x, SCREEN_H - 8.0 - 32.0 * f, 10.0, 32.0 * f, if blip::blink(10.0) { BLIP_WHITE } else { crate::rgb_nitro() });
    }
    // The damage, bottom right: a bar filling green to gold to red, blinking near a wreck.
    let dmg = g.car.damage;
    let (dx, cells) = (w - 16.0 - 10.0 * 9.0, 10);
    blip.draw_text_outlined("DAMAGE", dx, SCREEN_H - 32.0, 2.0, BLIP_CREAM, BLIP_INK);
    let warn = dmg > 0.7 && blip::blink(4.0);
    for k in 0..cells {
        let on = (k as f32) < (dmg * cells as f32).ceil() && dmg > 0.0;
        let c = if warn { BLIP_WHITE } else if k >= 7 { BLIP_RED } else if k >= 4 { BLIP_GOLD } else { rgb([110, 220, 140]) };
        blip.fill_rect(dx + k as f32 * 9.0, SCREEN_H - 14.0, 7.0, 6.0, if on { c } else { BlipColor { a: 0.45, ..BLIP_INK } });
    }
    overlays(blip, g);
}

/// The countdown, the stage's name, the fork's choice, the checkpoint, time up and the goal.
fn overlays(blip: &Blip, g: &Game) {
    let w = SCREEN_W;
    match g.state {
        State::Count => {
            let lit = (g.state_t.floor() as i32 + 1).min(3);
            blip.draw_panel(w / 2.0 - 70.0, 170.0, 140.0, 52.0, 1.0);
            for k in 0..3 {
                let on = k < lit;
                blip.fill_circle(w / 2.0 - 40.0 + k as f32 * 40.0, 196.0, 14.0, if on { BLIP_RED } else { rgb([70, 50, 60]) });
            }
            blip.draw_message(g.stage().name, w / 2.0, 260.0, 3.0, BLIP_CREAM, 1.0);
        }
        State::Play if g.state_t < 1.0 && g.leg == 0 && g.trip_t < 1.0 => {
            blip.draw_logo("GO!", w / 2.0, 120.0, 8.0, rgb([110, 220, 140]));
        }
        State::TimeUp => { blip.draw_logo(if g.car.wrecked() { "WRECKED" } else { "TIME UP" }, w / 2.0, 150.0, 7.0, BLIP_RED); }
        State::Goal => {
            blip::draw_fireworks(blip, g.state_t, (0.0, 60.0, w, 200.0), &[BLIP_GOLD, BLIP_RED, BLIP_SEA, BLIP_CREAM]);
            blip.draw_logo("GOAL!", w / 2.0, 110.0, 8.0, BLIP_GOLD);
            blip.draw_message(&format!("WELCOME TO {}", g.stage().name), w / 2.0, 200.0, 2.0, BLIP_CREAM, 1.0);
            if g.time_bonus > 0 { blip.draw_message(&format!("TIME BONUS {}", g.time_bonus), w / 2.0, 240.0, 2.0, BLIP_GOLD, 1.0); }
        }
        _ => {}
    }
    if g.state != State::Play { return; }
    // A checkpoint just passed: the stage's name and the time it added.
    if let Some(&t) = g.splits.last() {
        let since = g.trip_t - t;
        if since < 3.0 && g.leg > 0 {
            blip.draw_logo("CHECKPOINT", w / 2.0, 110.0, 5.0, BLIP_GOLD);
            blip.draw_message(&format!("{}  +{} SEC", g.stage().name, g.stage().time as i32), w / 2.0, 170.0, 2.0, BLIP_CREAM, 1.0);
        }
    }
    // The fork ahead: its two ways, and the trip's map.
    let s = g.road.seg(g.car.seg());
    let near_fork = g.road.split.get(g.leg).copied().flatten().is_some_and(|sp| sp > g.car.seg() && sp - g.car.seg() < WIDEN + 160);
    if near_fork && g.road.taken[s.leg] == 0 {
        if let Some((l, r)) = levels::next(g.road.route[g.leg]) {
            let y = 128.0;
            blip.draw_panel(20.0, y - 18.0, w - 40.0, 36.0, 0.95);
            blip.draw_text(&format!("< {}", STAGES[l].name), 34.0, y - 7.0, 2.0, rgb([140, 220, 160]));
            let right = format!("{} >", STAGES[r].name);
            blip.draw_text(&right, w - 34.0 - blip::text_width(&right, 2.0), y - 7.0, 2.0, rgb([150, 200, 250]));
        }
        route_map(blip, g, w - 150.0, SCREEN_H - 120.0, 26.0);
    }
}

/// The trip's map: five columns of stages, the way so far in gold, where the car is blinking and the next two ringed.
fn route_map(blip: &Blip, g: &Game, x: f32, y: f32, step: f32) {
    let at = |id: usize| { let (c, r) = place(id); (x + c as f32 * step, y + (r as f32 - c as f32 / 2.0) * step * 0.9) };
    blip.draw_panel(x - 18.0, y - step * 2.6, step * 4.0 + 36.0, step * 4.6 + 8.0, 0.85);
    for id in 0..STAGES.len() {
        if let Some((l, r)) = levels::next(id) {
            let (a, b, c) = (at(id), at(l), at(r));
            let dim = BlipColor { a: 0.5, ..BLIP_CREAM };
            blip.draw_line(a.0, a.1, b.0, b.1, dim);
            blip.draw_line(a.0, a.1, c.0, c.1, dim);
        }
    }
    for w in g.road.route.windows(2) { let (a, b) = (at(w[0]), at(w[1])); blip.draw_line_ex(a.0, a.1, b.0, b.1, 3.0, BLIP_GOLD); }
    let here = g.road.route[g.leg.min(g.road.route.len() - 1)];
    let ahead = levels::next(here).filter(|_| g.road.taken[g.leg.min(g.road.taken.len() - 1)] == 0);
    for id in 0..STAGES.len() {
        let (px, py) = at(id);
        let on_route = g.road.route.contains(&id);
        let c = if id == here { if blip::blink(3.0) { BLIP_WHITE } else { BLIP_GOLD } } else if on_route { BLIP_GOLD } else { rgb([120, 110, 130]) };
        blip.fill_circle(px, py, 4.0, BLIP_INK);
        blip.fill_circle(px, py, 3.0, c);
        if ahead.is_some_and(|(l, r)| id == l || id == r) { blip.draw_circle(px, py, 7.0, 2.0, BLIP_WHITE); }
    }
}

// ---- the menus ----------------------------------------------------------------------------------------------------

fn title(blip: &Blip) {
    blip.draw_attract_bar();
    blip.draw_logo("COAST", SCREEN_W / 2.0, 70.0, 9.0, rgb([255, 176, 96]));
    blip.draw_centered_outlined("A SUMMER ROAD TRIP", SCREEN_W / 2.0, 158.0, 2.0, BLIP_CREAM, BLIP_INK);
    if blip::blink(1.6) { blip.draw_start_prompt(SCREEN_H - 120.0); }
}

fn radio(blip: &Blip, g: &Game) {
    let (w, h) = (SCREEN_W, SCREEN_H);
    blip.draw_attract_bar();
    blip.draw_panel(90.0, 80.0, w - 180.0, 240.0, 1.0);
    blip.draw_logo("RADIO", w / 2.0, 100.0, 5.0, rgb([255, 176, 96]));
    blip.draw_centered("PICK A STATION", 152.0, 2.0, BLIP_CREAM);
    // The dial: the stations, the needle on the one picked.
    let (x0, x1, y) = (130.0, w - 130.0, 210.0);
    blip.fill_rect(x0, y - 2.0, x1 - x0, 4.0, BLIP_CREAM);
    for (k, name) in STATIONS.iter().enumerate() {
        let x = x0 + (x1 - x0) * (k as f32 + 0.5) / STATIONS.len() as f32;
        let on = k == g.radio;
        blip.fill_rect(x - 1.0, y - 8.0, 2.0, 16.0, BLIP_CREAM);
        let words: Vec<&str> = name.split(' ').collect();
        for (r, word) in words.iter().enumerate() {
            let tw = blip::text_width(word, 2.0);
            blip.draw_text(word, (x - tw / 2.0).round(), y + 20.0 + r as f32 * 18.0, 2.0, if on { BLIP_GOLD } else { rgb([150, 140, 160]) });
        }
        if on {
            blip.fill_rect(x - 2.0, y - 22.0, 4.0, 30.0, BLIP_RED);
            for b in 0..5 {
                let bh = 4.0 + ((blip::now() * 7.0 + b as f32 * 1.3).sin() * 0.5 + 0.5) * 12.0;
                blip.fill_rect(x - 14.0 + b as f32 * 6.0, y - 30.0 - bh, 4.0, bh, BLIP_GOLD);
            }
        }
    }
    let how = blip::web::controls().pick("< > TUNE   FIRE TO GO", "< > TUNE   FIRE TO GO", "SWIPE TO TUNE   NITRO TO GO");
    blip.draw_centered(how, 290.0, 2.0, BLIP_WHITE);
    let left = (RADIO_SECS - g.state_t).ceil().max(0.0) as i32;
    blip.draw_centered(&format!("{left}"), h - 120.0, 3.0, BLIP_CREAM);
}

fn results(blip: &Blip, g: &Game) {
    let (w, h) = (SCREEN_W, SCREEN_H);
    blip.draw_attract_bar();
    blip.draw_panel(40.0, 40.0, w - 80.0, h - 70.0, 1.0);
    let arrived = g.arrived();
    let (title, col) = if arrived.is_some() { ("TRIP DONE", BLIP_GOLD) } else if g.car.wrecked() { ("WRECKED", BLIP_RED) } else { ("TIME UP", BLIP_RED) };
    blip.draw_logo(title, w / 2.0, 58.0, 5.0, col);
    let place_line = match arrived { Some(name) => format!("YOU REACHED {name}"), None => format!("YOU STOPPED IN {}", g.stage().name) };
    blip.draw_centered(&place_line, 110.0, 2.0, BLIP_CREAM);
    route_map(blip, g, w - 200.0, 220.0, 32.0);
    let lines = [
        ("DISTANCE", format!("{:.1} KM", g.metres / 1000.0)),
        ("STAGES", format!("{}", g.leg + 1)),
        ("CLOSE PASSES", format!("{}", g.closes)),
        ("POSTCARDS", format!("{}", g.cards)),
        ("TIME BONUS", format!("{}", g.time_bonus)),
    ];
    for (k, (label, value)) in lines.iter().enumerate() {
        let y = 150.0 + k as f32 * 24.0;
        blip.draw_text(label, 70.0, y, 2.0, BLIP_CREAM);
        blip.draw_text(value, 330.0 - blip::text_width(value, 2.0), y, 2.0, BLIP_WHITE);
    }
    blip.draw_centered(&format!("SCORE {}", g.sess.score), 300.0, 3.0, BLIP_WHITE);
    let hi = blip::web::high_score();
    if hi > 0 && g.sess.score >= hi { blip.draw_centered("NEW BEST!", 334.0, 2.0, if blip::blink(4.0) { BLIP_GOLD } else { BLIP_WHITE }); }
    else if hi > 0 { blip.draw_centered(&format!("BEST {hi}"), 334.0, 2.0, blend(BLIP_CREAM, BLIP_INK, 0.35)); }
    if !g.over_wait.active() {
        let again = blip::web::controls().pick("PRESS START", "PRESS START", "TAP TO PLAY");
        blip.draw_centered(again, h - 92.0, 3.0, BLIP_WHITE);
    }
}
