//! Drawing COAST: the sky for the time of day, the far scenery sliding with the bends, the road slice by slice from
//! the horizon in (each slice's ground, road, signs, scenery and cars, so a crest hides what is beyond it), then the
//! roadster and the HUD.

use crate::levels::{place, Far, Look, COLUMNS, STAGES};
use crate::props::Kind;
use crate::*;
use blip::macroquad::prelude::ImageFormat;
use blip::macroquad::texture::{Image, Texture2D};
use blip::color::from_rgb as rgb;
use blip::{blend, load_png_smooth, with_alpha, BlipColor, BLIP_INK, BLIP_RED, BLIP_SEA};

pub struct Art {
    /// What stands beside the road; none for a house, which is built as a solid (houses.rs).
    pub props: Vec<Option<Texture2D>>,
    /// The traffic from behind, and coming the other way from the front: per model, per colour.
    pub traffic: [[Texture2D; 4]; 3],
    pub oncoming: [[Texture2D; 4]; 3],
    /// The traffic's pictures as pixels, for the paint of their sides and roofs: the backs, then the fronts.
    pub traffic_px: Vec<Image>,
    /// The street racers' cars: three backs, then their fronts (at 24 on in traffic_px).
    pub street: [Texture2D; 6],
    pub postcard: Texture2D,
    /// Mama Torque: her mouth opening over three, and her wink.
    pub mama: [Texture2D; 4],
}

impl Art {
    pub fn load() -> Self {
        let s = load_png_smooth;
        let props = Kind::ALL.iter().map(|k| Some(s(match k {
            Kind::Pine => blip::png!("PINE"), Kind::Birch => blip::png!("BIRCH"), Kind::Palm => blip::png!("PALM"),
            Kind::Apple => blip::png!("APPLE"), Kind::Bush => blip::png!("BUSH"), Kind::Heather => blip::png!("HEATHER"),
            Kind::DuneGrass => blip::png!("DUNEGRASS"), Kind::House | Kind::Cottage => return None,
            Kind::Hut => blip::png!("HUT"), Kind::Lighthouse => blip::png!("LIGHTHOUSE"), Kind::Turbine => blip::png!("TURBINE"),
            Kind::Rock => blip::png!("ROCK"), Kind::Boulder => blip::png!("BOULDER"), Kind::Umbrella => blip::png!("UMBRELLA"),
            Kind::Lamp => blip::png!("LAMP"), Kind::ChevronL => blip::png!("CHEVRON_L"), Kind::ChevronR => blip::png!("CHEVRON_R"),
            Kind::Sheep => blip::png!("SHEEP"), Kind::Boat => blip::png!("BOAT"), Kind::Post => blip::png!("POST"),
            Kind::Buoy => blip::png!("BUOY"), Kind::Marker => blip::png!("MARKER"),
            Kind::Pole => blip::png!("POLE"),
        }))).collect();
        let png = |name: &str| -> &'static [u8] {
            match name {
                "SALOON0" => blip::png!("SALOON0"), "SALOON1" => blip::png!("SALOON1"), "SALOON2" => blip::png!("SALOON2"), "SALOON3" => blip::png!("SALOON3"),
                "VAN0" => blip::png!("VAN0"), "VAN1" => blip::png!("VAN1"), "VAN2" => blip::png!("VAN2"), "VAN3" => blip::png!("VAN3"),
                "TRUCK0" => blip::png!("TRUCK0"), "TRUCK1" => blip::png!("TRUCK1"), "TRUCK2" => blip::png!("TRUCK2"), "TRUCK3" => blip::png!("TRUCK3"),
                "SALOONF0" => blip::png!("SALOONF0"), "SALOONF1" => blip::png!("SALOONF1"), "SALOONF2" => blip::png!("SALOONF2"), "SALOONF3" => blip::png!("SALOONF3"),
                "VANF0" => blip::png!("VANF0"), "VANF1" => blip::png!("VANF1"), "VANF2" => blip::png!("VANF2"), "VANF3" => blip::png!("VANF3"),
                "TRUCKF0" => blip::png!("TRUCKF0"), "TRUCKF1" => blip::png!("TRUCKF1"), "TRUCKF2" => blip::png!("TRUCKF2"), "TRUCKF3" => blip::png!("TRUCKF3"),
                "STREET0" => blip::png!("STREET0"), "STREET1" => blip::png!("STREET1"), "STREET2" => blip::png!("STREET2"),
                "STREETF0" => blip::png!("STREETF0"), "STREETF1" => blip::png!("STREETF1"), _ => blip::png!("STREETF2"),
            }
        };
        let names = ["SALOON0", "SALOON1", "SALOON2", "SALOON3", "VAN0", "VAN1", "VAN2", "VAN3", "TRUCK0", "TRUCK1", "TRUCK2", "TRUCK3",
            "SALOONF0", "SALOONF1", "SALOONF2", "SALOONF3", "VANF0", "VANF1", "VANF2", "VANF3", "TRUCKF0", "TRUCKF1", "TRUCKF2", "TRUCKF3",
            "STREET0", "STREET1", "STREET2", "STREETF0", "STREETF1", "STREETF2"];
        let traffic: Vec<Texture2D> = names.iter().map(|n| s(png(n))).collect();
        let traffic_px = names.iter().map(|n| Image::from_file_with_format(png(n), Some(ImageFormat::Png)).expect("built-in picture")).collect();
        Self {
            props,
            traffic: std::array::from_fn(|m| std::array::from_fn(|c| traffic[m * 4 + c].clone())),
            oncoming: std::array::from_fn(|m| std::array::from_fn(|c| traffic[12 + m * 4 + c].clone())),
            street: std::array::from_fn(|k| traffic[24 + k].clone()),
            traffic_px,
            postcard: s(blip::png!("POSTCARD")),
            mama: [s(blip::png!("MAMA0")), s(blip::png!("MAMA1")), s(blip::png!("MAMA2")), s(blip::png!("MAMA3"))],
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

/// How much the low sun warms the land, by the trip's column (none by day, a tint toward evening).
fn warmth(g: &Game) -> f32 {
    const WARM: [f32; COLUMNS] = [0.0, 0.0, 0.0, 0.05, 0.1];
    let s = g.road.seg(g.car.seg());
    let col = |leg: usize| place(g.road.route[leg.min(g.road.route.len() - 1)]).0;
    let to = WARM[col(s.leg)];
    if s.leg == 0 { return to; }
    let from = WARM[col(s.leg - 1)];
    from + (to - from) * (s.at as f32 / BLEND as f32).min(1.0)
}

/// The time of day at the car: (top, horizon, sun) blended into the stage being driven.
fn sky(g: &Game) -> (BlipColor, BlipColor, BlipColor) {
    let i = g.car.seg();
    let s = g.road.seg(i);
    let col = |leg: usize| place(g.road.route[leg.min(g.road.route.len() - 1)]).0;
    let to = SKIES[col(s.leg)];
    let (from, t) = if s.leg == 0 { (to, 1.0) } else { (SKIES[col(s.leg - 1)], (s.at as f32 / BLEND as f32).min(1.0)) };
    (mix(from.0, to.0, t), mix(from.1, to.1, t), mix(from.2, to.2, t))
}

pub fn draw(blip: &Blip, g: &Game, art: &Art, hair: &roadster::Hair) {
    scene(blip, g, art, hair);
    tunnel(blip, g);
    match g.state {
        State::Title => title(blip),
        State::Radio => radio(blip, g),
        State::Results => results(blip, g),
        _ => hud(blip, g, art),
    }
    g.fx.draw(blip);
}

// ---- the scene ----------------------------------------------------------------------------------------------------

fn scene(blip: &Blip, g: &Game, art: &Art, hair: &roadster::Hair) {
    let (top, haze, sun) = sky(g);
    // The sky deepening overhead and paling to a bright haze at the horizon (the light scattered through the most air).
    const ROWS: usize = 13;
    let air: Vec<_> = [0.0, SCREEN_W].iter().flat_map(|&x| (0..ROWS).map(move |k| {
        let t = k as f32 / (ROWS - 1) as f32;
        ((x, (HORIZON + 2.0) * t), blend(top, haze, t.powf(2.2)))
    })).collect();
    blip.fill_sheet(ROWS, &air);
    let (sx, sy, r) = sun_at(g);
    // The sun's glare spreading into the sky round it, plus soft atmospheric sunbeams fanning upward.
    for ray in [-0.75f32, -0.35, 0.10, 0.55] {
        blip.fill_quad((sx - 6.0, sy), (sx + 6.0, sy), (sx + ray * 260.0 + 30.0, 0.0), (sx + ray * 260.0 - 30.0, 0.0),
            with_alpha(sun, 0.032));
    }
    for (k, a) in [(11.0, 0.22), (3.4, 0.40)] { blip.fill_soft_circle(sx, sy, r * k, with_alpha(sun, a)); }
    blip.fill_circle(sx, sy, r, blend(sun, BLIP_WHITE, 0.4));
    clouds(blip, g, haze, sun);
    gulls(blip, g);
    let (from, to, t) = g.road.look(g.car.seg());
    far_layer(blip, g, from, to, t, haze);
    // Haze lying on the land at the horizon, thinning upward.
    let mist: Vec<_> = [0.0, SCREEN_W].iter().flat_map(|&x| [(-40.0, 0.0), (-18.0, 0.13), (-4.0, 0.36), (4.0, 0.5)].map(|(y, a)| ((x, HORIZON + y), with_alpha(haze, a)))).collect();
    blip.fill_sheet(4, &mist);
    // The ground out to the horizon.
    let ground = blend(mix(from.grass[0], to.grass[0], t), haze, 0.55);
    let far = blend(ground, haze, 0.35);
    blip.fill_sheet(3, &[0.0, SCREEN_W].map(|x| [((x, HORIZON), far), ((x, HORIZON + 50.0), ground), ((x, SCREEN_H), ground)]).concat());
    let mut slices = Vec::with_capacity(DRAW);
    g.road.project(&g.cam(), &mut slices);
    // Far slices are under a pixel tall (past about 35 segments): their ground is drawn as one band from the first of
    // them, a sixth of the quads, which software rendering needs (9 frames a second headless before).
    let mut from: Option<Pt> = None;
    for (n, sl) in slices.iter().enumerate().rev() {
        let f = from.unwrap_or(sl.far);
        let ground = if sl.near.y <= f.y { from = None; None }
            else if sl.near.y - f.y < 1.5 { from = Some(f); None }
            else { from = None; Some(f) };
        slice(blip, g, art, &slices, n, ground, haze);
    }
    // Over the nearer road, as her flames reach back along it, unless a crest hides her.
    if let Some(car) = &g.legend.car {
        if let Some(k) = slices.iter().position(|sl| sl.i == car.seg()) {
            let y = slices[k].near.y - slices[k].near.w() * car.width() * 0.5;
            if slices[..k].iter().all(|sl| sl.near.y > y) { mama_engine(blip, g, &slices[k], car); }
        }
    }
    // The evening light: the land warmed by a low sun as the trip goes on toward sunset.
    let warm = warmth(g);
    if warm > 0.0 {
        let v: Vec<_> = [0.0, SCREEN_W].iter().flat_map(|&x| [(HORIZON - 130.0, 0.0), (HORIZON - 30.0, warm), (SCREEN_H, warm)].map(|(y, a)| ((x, y), with_alpha(sun, a)))).collect();
        blip.fill_sheet(3, &v);
    }
    // Nitrous past the car's own top: the world smears out from the road ahead, greying at the edges, throbbing with
    // the pulse (mix.rs beats the heart at the same rate); the car and the two in it stay sharp.
    // Mama Torque's blast does the same for a moment, behind a flash.
    let blast = g.legend.lit.map_or(0.0, |t| 1.0 - t / 0.9).max(0.0);
    if g.rush.max(blast) > 0.01 { blip.speed_blur((g.rush * (0.85 + 0.15 * mix::heartbeat(g.pulse))).max(blast * 0.7), SCREEN_W / 2.0, HORIZON + 30.0); }
    if blast > 0.8 { blip.fill_rect(0.0, 0.0, SCREEN_W, SCREEN_H, with_alpha(rgb([190, 225, 255]), (blast - 0.8) * 1.8)); }
    roadster(blip, g, hair);
}

/// The sight closing in at the rush's height, over the car too: the edges darkening toward a blackout, pulsing with
/// the heart, but the road ahead always clear.
fn tunnel(blip: &Blip, g: &Game) {
    let k = g.rush * (0.8 + 0.2 * mix::heartbeat(g.pulse));
    if k < 0.02 { return; }
    const RINGS: usize = 14;
    for r in 0..RINGS {
        let inset = r as f32 * 10.0 * (1.0 + k);
        let col = with_alpha(rgb([16, 10, 14]), 0.07 * k);
        let (w, h) = (SCREEN_W - 2.0 * inset, SCREEN_H - 2.0 * inset);
        if w <= 0.0 || h <= 0.0 { break; }
        let t = 10.0 * (1.0 + k);
        blip.fill_rect(inset, inset, w, t, col);
        blip.fill_rect(inset, SCREEN_H - inset - t, w, t, col);
        blip.fill_rect(inset, inset + t, t, h - 2.0 * t, col);
        blip.fill_rect(SCREEN_W - inset - t, inset + t, t, h - 2.0 * t, col);
    }
}

/// The sun on screen: high and pale in the morning, low and large toward evening. Centre and radius.
fn sun_at(g: &Game) -> (f32, f32, f32) {
    let col = place(g.road.route[g.leg.min(g.road.route.len() - 1)]).0;
    let sx = (SCREEN_W * 0.72 - g.sky_x * 0.15).rem_euclid(SCREEN_W + 200.0) - 100.0;
    (sx, 60.0 + col as f32 * 18.0, 16.0 + col as f32 * 4.0)
}

/// Drifting clouds, sliding with the bends: fair-weather cumulus, each a heap of rounded puffs on a flat base, shaded
/// underneath and lit on the side toward the sun, smaller and flatter toward the horizon; a few wisps of cirrus high
/// up; and a low bank of cloud along the horizon.
fn clouds(blip: &Blip, g: &Game, haze: BlipColor, sun: BlipColor) {
    let now = blip::now();
    let (sx, _, _) = sun_at(g);
    let lit = blend(BLIP_WHITE, sun, 0.25);
    let mid = blend(rgb([226, 230, 238]), haze, 0.2);
    let shade = blend(rgb([158, 170, 196]), haze, 0.35);
    // Cirrus: long thin streaks, faint.
    for k in 0..4 {
        let h = |s: i32| blip::math::hash(k, s, 61);
        let x = (k as f32 * 210.0 + h(1) * 80.0 - g.sky_x * 0.15 + now * 1.0).rem_euclid(SCREEN_W + 300.0) - 150.0;
        let y = 22.0 + h(2) * 26.0;
        for j in 0..5 {
            let dx = j as f32 * 22.0 * (0.8 + h(3));
            blip.fill_ellipse(x + dx, y + j as f32 * 1.5 * (h(4) - 0.5), 30.0 + h(5) * 20.0, 1.6, -0.05, with_alpha(BLIP_WHITE, 0.18));
        }
    }
    // The bank along the horizon.
    for k in 0..14 {
        let h = |s: i32| blip::math::hash(k, s, 67);
        let x = (k as f32 * 52.0 - g.sky_x * 0.22).rem_euclid(SCREEN_W + 120.0) - 60.0;
        let r = 12.0 + h(1) * 34.0;
        blip.fill_ellipse(x + h(3) * 30.0, HORIZON - 24.0 - h(2) * 10.0, r, r * (0.2 + 0.2 * h(4)), 0.0, with_alpha(blend(mid, haze, 0.55), 0.18 + 0.14 * h(5)));
    }
    for k in 0..7 {
        let h = |s: i32| blip::math::hash(k, s, 59);
        let x = (k as f32 * 131.0 - g.sky_x * 0.3 + now * 3.0).rem_euclid(SCREEN_W + 240.0) - 120.0;
        let y = 52.0 + h(1) * 64.0;
        // Nearer clouds (higher on screen) are bigger.
        let s = 1.2 - (y - 52.0) / 64.0 * 0.6;
        let w = (34.0 + h(2) * 40.0) * s;
        let toward = (sx - x).signum();
        let puffs = 6 + (h(3) * 5.0) as i32;
        let puff = |p: i32| {
            let hp = |s: i32| blip::math::hash(k * 13 + p, s, 59);
            let f = (p as f32 + 0.5) / puffs as f32 * 2.0 - 1.0;
            // A dome: tall in the middle, low at the ends, every puff resting on the base line.
            let r = w * (0.36 - 0.2 * f.abs()) * (0.75 + 0.5 * hp(1));
            let px = x + f * w * 0.7 + (hp(2) - 0.5) * w * 0.12;
            let py = y - r * (0.5 + 0.5 * (1.0 - f.abs())) * (0.8 + 0.4 * hp(3));
            (px, py, r)
        };
        // The shadowed underside and body, then the mid tones, then the light on the sunward tops.
        blip.fill_ellipse(x, y, w * 0.76, 4.5 * s, 0.0, shade);
        for p in 0..puffs { let (px, py, r) = puff(p); blip.fill_ellipse(px, py + r * 0.15, r, r * 0.8, 0.0, shade); }
        for p in 0..puffs { let (px, py, r) = puff(p); blip.fill_ellipse(px + toward * r * 0.08, py - r * 0.06, r * 0.88, r * 0.66, 0.0, mid); }
        for p in 0..puffs { let (px, py, r) = puff(p); blip.fill_ellipse(px + toward * r * 0.22, py - r * 0.2, r * 0.6, r * 0.42, 0.0, lit); }
    }
}

/// Gulls over a watery stage: a few birds gliding and wheeling, wings flexing in a shallow M, some far and small.
fn gulls(blip: &Blip, g: &Game) {
    let (from, to, t) = g.road.look(g.car.seg());
    let sea = if to.water != 0 { t } else { 0.0 } + if from.water != 0 { 1.0 - t } else { 0.0 };
    if sea < 0.05 { return; }
    let now = blip::now();
    for k in 0..5 {
        let h = |s: i32| blip::math::hash(k, s, 433);
        let speed = 6.0 + h(1) * 10.0;
        let x = (h(2) * SCREEN_W + now * speed * if h(3) < 0.5 { 1.0 } else { -1.0 } - g.sky_x * 0.35).rem_euclid(SCREEN_W + 80.0) - 40.0;
        let y = 70.0 + h(4) * 70.0 + (now * 0.4 + h(5) * 6.0).sin() * 8.0;
        let s = 3.0 + (y - 70.0) / 70.0 * -1.5 + h(6) * 2.0;
        let flap = (now * (2.0 + h(7) * 2.0) + h(8) * 6.0).sin() * 0.5;
        let col = with_alpha(rgb([70, 74, 86]), 0.85 * sea);
        for side in [-1.0f32, 1.0] {
            let elbow = (x + side * s * 1.2, y - s * (0.45 + flap * 0.5));
            let tip = (x + side * s * 2.4, y - s * (0.1 + flap));
            blip.draw_line_ex(x, y, elbow.0, elbow.1, 1.2, col);
            blip.draw_line_ex(elbow.0, elbow.1, tip.0, tip.1, 1.0, col);
        }
    }
}

/// The far silhouettes for a look, three ridges each nearer and less hazed than the one behind: a sea horizon with
/// islands, hills, forest, rooftops, cliffs or peaks. Each ridge is drawn as a strip of slopes, not steps.
fn far_layer(blip: &Blip, g: &Game, from: &Look, to: &Look, t: f32, haze: BlipColor) {
    for (look, alpha) in [(from, 1.0 - t), (to, t)] {
        if alpha <= 0.01 { continue; }
        let far = with_alpha(blend(rgb(look.far_ink), haze, 0.35), alpha);
        let near = with_alpha(blend(rgb(look.near_ink), haze, 0.15), alpha);
        let sea = with_alpha(blend(rgb(SEA[0]), haze, 0.3 + (haze.r - haze.b).clamp(0.0, 0.5)), alpha);
        let farthest = with_alpha(blend(rgb(look.far_ink), haze, 0.68), alpha);
        let shape = |x: f32, seed: u32, scale: f32| blip::math::fbm(x / scale, 0.5, seed, 3);
        if look.far == Far::Sea || look.water != 0 {
            blip.fill_rect(0.0, HORIZON - 6.0, SCREEN_W, 8.0, sea);
            // Sunlit horizon sparkle path across the distant water.
            let (sx, _, _) = sun_at(g);
            let now = blip::now();
            for k in 0..7 {
                let d = (k as f32 - 3.0) * 18.0 + (now * 2.5 + k as f32).sin() * 4.0;
                let w = 14.0 - (k as f32 - 3.0).abs() * 2.5;
                blip.fill_rect(sx + d - w * 0.5, HORIZON - 4.0 + (k % 2) as f32 * 2.0, w, 1.5,
                    BlipColor { r: 1.0, g: 0.96, b: 0.84, a: alpha * 0.42 });
            }
        }
        // Slopes toward the sun lie in light, those away from it in shade, and the feet of the hills in haze.
        let (sx, _, _) = sun_at(g);
        let ridge = |par: f32, col: BlipColor, step: f32, height: &dyn Fn(f32) -> f32| {
            let n = (SCREEN_W / step) as usize + 2;
            let v: Vec<_> = (0..n).flat_map(|k| {
                let x = k as f32 * step;
                let at = |x: f32| height(x + g.sky_x * par).max(0.0);
                let rise = (at(x + 5.0) - at(x - 5.0)) / 10.0 * if x < sx { -1.0 } else { 1.0 };
                let tone = |c: BlipColor, k: f32| with_alpha(if k > 0.0 { blend(c, BLIP_WHITE, k) } else { blend(c, BLIP_INK, -k) }, alpha);
                [((x, HORIZON - at(x)), tone(col, (rise * 0.12).clamp(-0.09, 0.1))), ((x, HORIZON + 1.0), tone(blend(col, haze, 0.45), 0.0))]
            }).collect();
            blip.fill_sheet(2, &v);
        };
        // Farthest, the land beyond the land: mostly the sky's colour (none over open sea).
        if look.far != Far::Sea { ridge(0.25, farthest, 6.0, &|wx| 18.0 + shape(wx, 12, 220.0) * 46.0); }
        ridge(0.4, far, 4.0, &|wx| match look.far {
            Far::Sea => if shape(wx, 3, 90.0) > 0.62 { (shape(wx, 4, 30.0) - 0.3) * 30.0 } else { 0.0 },
            Far::Hills => 14.0 + shape(wx, 5, 120.0) * 40.0,
            // Tree tops: a point every 10 px.
            Far::Forest => { let p = ((wx / 10.0).fract() - 0.5).abs(); 16.0 + shape(wx, 6, 60.0) * 24.0 + (0.5 - p) * 14.0 }
            // Houses, each with its gabled roof, and now and then a church's spire.
            Far::Town => {
                let b = (wx / 22.0).floor();
                let u = (wx / 22.0).fract();
                let walls = 8.0 + shape(wx, 7, 140.0) * 14.0 + (b * 7.3).sin().abs() * 10.0;
                let roof = 7.0 * (1.0 - (2.0 * u - 1.0).abs());
                let spire = if blip::math::hash(b as i32, 3, 7) < 0.06 { 26.0 * (1.0 - (2.0 * u - 1.0).abs() * 4.0).max(0.0) } else { 0.0 };
                walls + roof + spire
            }
            Far::Cliffs => 20.0 + shape(wx, 8, 160.0) * 44.0,
            Far::Peaks => { let p = ((wx / 90.0).fract() - 0.5).abs(); 20.0 + (0.5 - p) * 110.0 * shape(wx, 9, 200.0) }
        });
        // Snow on the highest peaks.
        if look.far == Far::Peaks {
            let snow = with_alpha(blend(BLIP_WHITE, haze, 0.3), alpha * 0.85);
            let step = 4.0;
            for k in 0..(SCREEN_W / step) as usize + 1 {
                let x = k as f32 * step;
                let wx = x + g.sky_x * 0.4;
                let p = ((wx / 90.0).fract() - 0.5).abs();
                let h = 20.0 + (0.5 - p) * 110.0 * shape(wx, 9, 200.0);
                if h > 52.0 { blip.fill_rect(x, HORIZON - h, step, (h - 52.0) * 0.5, snow); }
            }
        }
        if look.far != Far::Sea {
            ridge(0.8, near, 4.0, &|wx| if look.far == Far::Forest { 6.0 + shape(wx, 10, 40.0) * 16.0 } else { 2.0 + shape(wx, 11, 80.0) * 14.0 });
        }
    }
}

/// One slice: its ground from `ground` (the far edge of the band it closes; none when it is part of a nearer band or
/// hidden), then its gates, scenery, postcards and cars.
fn slice(blip: &Blip, g: &Game, art: &Art, slices: &[Slice], n: usize, ground: Option<Pt>, haze: BlipColor) {
    let (at, sl) = (n, &slices[n]);
    let (n, f) = (sl.near, ground.unwrap_or(sl.far));
    let i = sl.i;
    let fog_at = |n: usize| ((n as f32 / DRAW as f32).powf(1.6)).min(1.0) * 0.85;
    let fog = fog_at(sl.n);
    let (from, to, t) = g.road.look(i);
    let alt = (i / 3) % 2;
    // A ground's colour at the near edge (0) or the far one (1): it drifts between its look's two shades along the way
    // and each slice begins with the colour the one before ended with, so no band shows an edge.
    let c = |pick: fn(&Look) -> [[u8; 3]; 2], end: usize| {
        let k = ((blip::math::fbm((i + end) as f32 * 0.23, 3.5, 977, 2) - 0.5) * 1.6 + 0.5).clamp(0.0, 1.0);
        let shade = |l: &Look| mix(pick(l)[0], pick(l)[1], k);
        blend(blend(shade(from), shade(to), t), haze, fog_at(sl.n + end))
    };
    let (roads, count) = g.road.roads(i);
    let (next, next_count) = g.road.roads(i + 1);
    let ends = [0, 1].map(|r| if next_count == count { (next[r].0, next[r].1) } else { (roads[r].0, roads[r].1) });
    if ground.is_some() {
        // Toned a fifth toward an olive grey: the looks' greens are brighter than grass in sunlight.
        let grass = |end: usize| blend(c(|l| l.grass, end), blend(rgb([118, 128, 96]), haze, fog), 0.2);
        blip.fill_sheet(2, &[((0.0, f.y), grass(1)), ((0.0, n.y), grass(0)), ((SCREEN_W, f.y), grass(1)), ((SCREEN_W, n.y), grass(0))]);
        // Tufts in the grass near by, darker and lighter blades, standing up from the ground.
        if sl.n < 40 && n.y - f.y > 0.5 {
            let (cx, w) = (roads[0].0, roads[0].1 + VERGE);
            let k = (1.0 - sl.n as f32 / 40.0) * (1.0 - fog);
            let blade = c(|l| l.grass, 0);
            for j in 0..18 {
                let h = |s: i32| blip::math::hash(i as i32 * 17 + j, s, 409);
                let side = if h(1) < 0.5 { -1.0 } else { 1.0 };
                let x = cx + side * (w + 0.1 + h(2) * 2.2);
                let wet = if count == 1 { to.water } else { 0 };
                if wet != 0 && (wet == 2 || wet as f32 == side) { continue; }
                let y = n.y + (f.y - n.y) * h(3);
                let px = n.at(x) + (f.at(x) - n.at(x)) * h(3);
                let tall = (n.w() * 0.03).clamp(1.0, 7.0);
                let col = if h(4) < 0.5 { blend(blade, BLIP_INK, 0.14) } else { blend(blade, BLIP_WHITE, 0.14) };
                blip.fill_rect(px, y - tall, 1.0f32.max(tall * 0.25), tall, with_alpha(col, k));
                blip.fill_rect(px + tall * 0.35, y - tall * 0.7, 1.0f32.max(tall * 0.25), tall * 0.7, with_alpha(col, k));
            }
        }
        land(blip, sl, n, f, roads[0], if count == 1 { to.water } else { 2 }, to.fields && count == 1, fog);
        // Water beyond the verge on its side.
        let water = if count == 1 { to.water } else { 0 };
        if water != 0 {
            let (cx, w) = (roads[0].0, roads[0].1 + VERGE - 1.0);
            for side in [-1.0f32, 1.0] {
                let widens = ends[0].0 - roads[0].0 + side * (ends[0].1 - roads[0].1);
                if water == side as i8 || water == 2 { waves(blip, sl, n, Pt { x: f.at(widens), ..f }, cx + side * w, side, haze, fog); }
            }
        }
        for (r, &(cx, w, _)) in roads[..count].iter().enumerate() {
            // The slice's far end is where the next one begins, so a road that widens or parts has straight edges.
            let far = |x: f32| {
                let (c2, w2) = ends[r];
                f.at(c2 + if x.abs() < w { x * w2 / w } else { x + (w2 - w).copysign(x) })
            };
            let quad = |a: f32, b: f32, col: BlipColor| blip.fill_quad((n.at(cx + a), n.y), (n.at(cx + b), n.y), (far(b), f.y), (far(a), f.y), col);
            let verge = w + VERGE - 1.0;
            // A sheet across the road through points (where, near colour, far colour), blended between.
            let sheet = |pts: &[(f32, BlipColor, BlipColor)]| {
                let v: Vec<_> = pts.iter().flat_map(|&(x, near, end)| [((n.at(cx + x), n.y), near), ((far(x), f.y), end)]).collect();
                blip.fill_sheet(2, &v);
            };
            let dirt = [0, 1].map(|end| blend(c(|l| l.verge, end), rgb([140, 140, 112]), 0.18));
            let clear = dirt.map(|d| with_alpha(d, 0.0));
            sheet(&[(-verge, dirt[0], dirt[1]), (verge, dirt[0], dirt[1])]);
            // Its edge frays into the grass, unevenly along the way.
            for s in [-1.0f32, 1.0] {
                let at = |p: Pt, end: usize, out: f32| {
                    let x = s * (verge - 0.02 + out * (0.12 + 0.2 * blip::math::hash((i + end) as i32, 7, 223)));
                    (if end == 0 { p.at(cx + x) } else { far(x) }, p.y)
                };
                blip.fill_sheet(2, &[(at(n, 0, 0.0), dirt[0]), (at(f, 1, 0.0), dirt[1]), (at(n, 0, 1.0), clear[0]), (at(f, 1, 1.0), clear[1])]);
            }
            // The verge's stones and soil near by, lighter and darker.
            if sl.n < 40 {
                let k = (1.0 - sl.n as f32 / 40.0) * (1.0 - fog);
                for j in 0..16 {
                    let h = |s: i32| blip::math::hash(i as i32 * 37 + j, s, 223);
                    let side = if h(5) < 0.5 { -1.0 } else { 1.0 };
                    let x = side * (KERB + (verge - KERB) * h(1));
                    let v = h(2);
                    let (x0, y) = (n.at(cx + x) + (far(x) - n.at(cx + x)) * v, n.y + (f.y - n.y) * v);
                    let s = (n.w() * 0.012).clamp(1.0, 2.6);
                    let col = if h(3) < 0.55 { with_alpha(BLIP_INK, 0.16 * k) } else { with_alpha(BLIP_WHITE, 0.14 * k) };
                    blip.fill_rect(x0, y - s * 0.5, s * (1.0 + h(4)), s * 0.7, col);
                }
            }
            let (kerb, road) = ([0, 1].map(|end| c(|l| l.kerb, end)), [0, 1].map(|end| c(|l| l.road, end)));
            let k = w + KERB - 1.0;
            sheet(&[(-k, kerb[0], kerb[1]), (k, kerb[0], kerb[1])]);
            // The asphalt, dusty from the verge along its edges.
            let dusty = [0, 1].map(|end| blend(road[end], dirt[end], 0.35));
            sheet(&[(-w, dusty[0], dusty[1]), (-w + 0.16, road[0], road[1]), (w - 0.16, road[0], road[1]), (w, dusty[0], dusty[1])]);
            // The asphalt's grain near by: specks of the stone in it, lighter and darker, sized by the distance.
            if sl.n < 45 {
                let k = (1.0 - sl.n as f32 / 45.0) * (1.0 - fog);
                for j in 0..18 {
                    let h = |s: i32| blip::math::hash(i as i32 * 31 + j, s, 211);
                    let (u, v) = (h(1) * 2.0 - 1.0, h(2));
                    let (x0, y) = (n.at(cx + u * w) + (far(u * w) - n.at(cx + u * w)) * v, n.y + (f.y - n.y) * v);
                    let s = (n.w() * 0.008).clamp(1.0, 1.8);
                    let col = if h(3) < 0.5 { with_alpha(BLIP_INK, 0.13 * k) } else { with_alpha(BLIP_WHITE, 0.1 * k) };
                    blip.fill_rect(x0, y, s * (1.0 + h(4)), s, col);
                }
            }
            // Shadows across the road from what stands on its sunward (right) side: the sun is ahead and to the right, so
            // trees, houses and lamps lay their shade leftward over the lanes, dappling the road as the car passes.
            if sl.n < 100 && count == 1 {
                for p in g.road.props_at(i) {
                    if p.x <= 0.0 || !p.kind.info().tall { continue; }
                    let Some(tex) = &art.props[p.kind.index()] else { continue };
                    let tall = p.kind.info().w * tex.height() / tex.width();
                    // Laid long over the ground: 1.2 of its height (the sprite's own shadow shows 0.55, foreshortened).
                    let (x1, x0) = (p.x - cx, p.x - cx - tall * 1.2);
                    let (a, b) = (x0.max(-w), x1.min(w));
                    if a >= b { continue; }
                    // Soft all round: nothing at the slice's near and far edges, full along its middle.
                    let dark = 0.2 * (1.0 - fog) * fade_in(sl.n, 100);
                    let tip = ((b - a) * 0.4).min(0.3);
                    let v: Vec<_> = [(a, 0.0), (a + tip, dark), (b, dark)].iter().flat_map(|&(x, d)| {
                        let (p, q) = ((n.at(cx + x), n.y), (far(x), f.y));
                        [(p, 0.0), (((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0), d), (q, 0.0)].map(|(p, d)| (p, with_alpha(BLIP_INK, d)))
                    }).collect();
                    blip.fill_sheet(3, &v);
                }
            }
            // Mended: now and then a patch of newer, darker asphalt over a few segments, and cracks sealed with tar.
            if sl.n < 120 {
                let h = |s: i32| blip::math::hash((i / 5) as i32, s, 97);
                if h(1) < 0.08 {
                    let u = (h(2) * 2.0 - 1.0) * w * 0.7;
                    quad(u - 0.22 - h(3) * 0.2, u + 0.22 + h(4) * 0.2, with_alpha(BLIP_INK, 0.12 * (1.0 - fog) * fade_in(sl.n, 120)));
                }
                if blip::math::hash((i / 12) as i32, 5, 97) < 0.3 {
                    let [a, b] = [i, i + 1].map(|k| w * 0.12 + 0.05 * (k as f32 * 0.7).sin() + 0.02 * (k as f32 * 1.9).sin());
                    blip.fill_quad((n.at(cx + a - 0.006), n.y), (n.at(cx + a + 0.006), n.y), (far(b + 0.006), f.y), (far(b - 0.006), f.y), with_alpha(BLIP_INK, 0.3 * (1.0 - fog) * fade_in(sl.n, 120)));
                }
            }
            // Worn into the asphalt: darker tracks where the wheels run, in each lane; solid white lines at the edges.
            let lanes = (w * 3.0).round().max(1.0) as i32;
            let (track, none) = (with_alpha(BLIP_INK, 0.13 * (1.0 - fog)), with_alpha(BLIP_INK, 0.0));
            for k in 0..lanes {
                let mid = -w + 2.0 * w * (k as f32 + 0.5) / lanes as f32;
                let half = w / lanes as f32;
                for s in [-0.45f32, 0.45] { let x = mid + s * half; sheet(&[(x - 0.1, none, none), (x, track, track), (x + 0.1, none, none)]); }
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
    cloud_shadow(blip, sl, n, f, fog);
    mirage(blip, g, sl, n, f, roads, count, haze);
    wheel_tracks(blip, g, sl, ground.is_some(), fog);
    if ground.is_some() { slope_light(blip, g, sl, n, f, fog); }
    gate(blip, g, sl, fog);
    fork_sign(blip, g, sl, fog);
    // The houses this slice cuts through, the farthest from the road first.
    let mut built: Vec<(usize, &Prop)> = (i.saturating_sub(houses::LONGEST)..=i).flat_map(|k| g.road.props_at(k).iter().map(move |p| (k, p)))
        .filter(|(k, p)| houses::plan(p.kind, *k).is_some_and(|h| k + houses::segs(&h) > i)).collect();
    built.sort_by(|a, b| b.1.x.abs().total_cmp(&a.1.x.abs()));
    let dusk = (warmth(g) * 5.0).min(0.9);
    for (k, p) in built { houses::draw(blip, slices, at, k, p.kind, g.road.frame_x(k, 0, p.x), haze, fog, dusk); }
    for (k, p) in g.road.props_at(i).iter().enumerate() { prop(blip, g, art, sl, p, k, fog); }
    for card in g.road.cards.iter().filter(|c| c.seg == i && !c.taken) {
        let x = g.road.frame_x(i, 0, card.x);
        let w = 0.24 * n.w();
        let h = w * 0.75;
        let bob = (blip::now() * 4.0 + i as f32).sin() * 0.06 * w;
        let y = n.y - 420.0 * n.k * 0.85 + bob;
        blip.draw_shadow(n.at(x), n.y, w * 0.8);
        blip.draw_texture_tinted(&art.postcard, n.at(x) - w / 2.0, y - h, w, h, with_alpha(BLIP_WHITE, 1.0 - fog));
    }
    for can in g.road.cans.iter().filter(|c| c.seg == i && !c.taken) {
        let x = n.at(g.road.frame_x(i, 0, can.x));
        nitro_bottle(blip, x, n.y, 0.16 * n.w(), fog);
    }
    for f in g.legend.fire.iter().filter(|f| f.0 == i) { fire_track(blip, sl, f.1, f.2, fog); }
    for car in g.cars.iter().chain(&g.legend.car).filter(|c| c.seg() == i) { traffic_car(blip, g, art, sl, car, fog); }
}

/// Is the road short of sight at segment `i`: a car SIGHT segments on hidden by a crest from a driver's eye? There the
/// line to the oncoming lane is a solid double one (no overtaking), as on a real road.
fn blind(road: &Road, i: usize) -> bool {
    const SIGHT: usize = 60;
    let (eye, car) = (road.seg(i).y0 + 400.0, road.seg(i + SIGHT).y1 + 250.0);
    (1..SIGHT).any(|k| road.seg(i + k).y1 > eye + (car - eye) * k as f32 / SIGHT as f32)
}

/// Crops a field can carry, and their colours (with the furrows' shade): grass, young wheat, ripe wheat, rapeseed in
/// flower, ploughed earth.
const CROPS: [([u8; 3], f32); 5] = [([104, 168, 78], 0.0), ([138, 190, 84], 0.5), ([212, 186, 104], 0.6), ([232, 210, 64], 0.4), ([150, 112, 78], 0.8)];
/// A field's length along the road (segments) and its width across (road half-widths).
const FIELD_SEGS: usize = 30;
const FIELD_W: f32 = 2.4;

/// How much shows, at slice `n`, of a detail drawn only nearer than `limit`: it fades in over the last quarter.
fn fade_in(n: usize, limit: usize) -> f32 { ((limit - n.min(limit)) as f32 / (limit as f32 * 0.25)).min(1.0) }

/// The land beyond the verge on this slice: farmland in fields with hedges between, or wild ground mottled lighter and
/// darker in patches, so no stretch is one flat colour.
fn land(blip: &Blip, sl: &Slice, n: Pt, f: Pt, road: (f32, f32, i8), water: i8, farm: bool, fog: f32) {
    if sl.n >= 140 { return; }
    let fog = 1.0 - (1.0 - fog) * fade_in(sl.n, 140);
    let i = sl.i;
    let (cx, w) = (road.0, road.1 + VERGE);
    let quad = |a: f32, b: f32, col: BlipColor| blip.fill_quad((n.at(a), n.y), (n.at(b), n.y), (f.at(b), f.y), (f.at(a), f.y), col);
    for side in [-1.0f32, 1.0] {
        if water == 2 || water as f32 == side { continue; }
        let s = (side > 0.0) as i32;
        if farm {
            let field = (i / FIELD_SEGS) as i32;
            for k in 0..4 {
                let (a, b) = (cx + side * (w - 0.2 + FIELD_W * k as f32), cx + side * (w - 0.2 + FIELD_W * (k + 1) as f32));
                let h = |salt: i32| blip::math::hash(field * 8 + k * 2 + s, salt, 503);
                let (crop, furrow) = CROPS[(h(1) * CROPS.len() as f32) as usize % CROPS.len()];
                quad(a, b, with_alpha(rgb(crop), 0.75 * (1.0 - fog)));
                // Rows along the road, converging on the horizon like the road's own lines.
                if furrow > 0.0 && sl.n < 70 {
                    let rows = 8;
                    for r in 0..rows {
                        let x = a + (b - a) * (r as f32 + 0.5) / rows as f32;
                        quad(x - 0.03, x + 0.03, with_alpha(BLIP_INK, 0.16 * furrow * (1.0 - fog) * fade_in(sl.n, 70)));
                    }
                }
                // A hedge where one field meets the next: a low dark wall of leaves across.
                if i.is_multiple_of(FIELD_SEGS) && sl.n < 90 {
                    let top = 160.0 * n.k * YS / XS;
                    // Clipped years ago and grown uneven since: lit on top, dark at the foot.
                    let leaf = |c: [u8; 3]| with_alpha(rgb(c), (1.0 - fog) * fade_in(sl.n, 90));
                    let v: Vec<_> = (0..=20).flat_map(|j| {
                        let x = n.at(a + (b - a) * j as f32 / 20.0);
                        let end = if k == 0 { (j as f32 * 0.45 + 0.3).min(1.0) } else { 1.0 };
                        let tall = top * end * (0.6 + 0.7 * blip::math::hash(field * 4 + k, j * 2 + s, 521));
                        [((x, n.y - tall), leaf([112, 158, 82])), ((x, n.y - tall * 0.62), leaf([78, 128, 66])), ((x, n.y), leaf([42, 76, 48]))]
                    }).collect();
                    blip.fill_sheet(3, &v);
                }
            }
        } else {
            // Lusher and drier ground, drifting into each other along the way and across it.
            let v: Vec<_> = (0..9).flat_map(|k| {
                let x = cx + side * (w + 0.2 + 1.2 * k as f32);
                [(n, i), (f, i + 1)].map(|(p, at)| {
                    let h = 2.0 * blip::math::fbm(at as f32 * 0.09, (k + 11 * s) as f32 * 0.7, 71, 3) - 1.0;
                    ((p.at(x), p.y), with_alpha(if h < 0.0 { BLIP_INK } else { BLIP_WHITE }, if k == 0 { 0.0 } else { 0.45 * h.abs() * (1.0 - fog) }))
                })
            }).collect();
            blip.fill_sheet(2, &v);
        }
    }
}

/// The ground lit by its slope, the sun being ahead: a rise faces the camera with the sun behind it and falls into
/// shade; ground falling away tilts toward the sun and brightens.
fn slope_light(blip: &Blip, g: &Game, sl: &Slice, n: Pt, f: Pt, fog: f32) {
    let s = g.road.seg(sl.i);
    let slope = ((s.y1 - s.y0) / SEG / 0.4).clamp(-1.0, 1.0);
    if slope.abs() < 0.05 || f.y >= n.y { return; }
    let col = if slope > 0.0 { with_alpha(rgb([30, 34, 60]), 0.14 * slope) } else { with_alpha(rgb([255, 240, 210]), -0.08 * slope) };
    blip.fill_rect(0.0, f.y, SCREEN_W, n.y - f.y, with_alpha(col, col.a * (1.0 - fog)));
}

/// The clouds' shadows drifting over the land and the road: a patch every so often along the way, a few hundred
/// metres long and some way across, sliding with the wind (the clouds above are drawn small and far; these are the
/// ones overhead).
fn cloud_shadow(blip: &Blip, sl: &Slice, n: Pt, f: Pt, fog: f32) {
    if sl.n >= 150 { return; }
    let fog = 1.0 - (1.0 - fog) * fade_in(sl.n, 150);
    let drift = blip::now() * 3.0;
    let z = sl.i as f32 + drift;
    let cell = (z / 90.0).floor() as i32;
    let h = |s: i32| blip::math::hash(cell, s, 811);
    if h(1) > 0.4 { return; }
    // Where in its cell the patch lies along the road, and its edges across: soft at both ends.
    let u = (z / 90.0).fract();
    let (u0, u1) = (0.2 * h(2), 0.55 + 0.4 * h(3));
    if u < u0 || u > u1 { return; }
    let edge = ((u - u0).min(u1 - u) / 0.2).min(1.0);
    let x0 = -12.0 + h(4) * 10.0;
    let x1 = x0 + 6.0 + h(5) * 14.0;
    let col = with_alpha(rgb([30, 40, 70]), 0.13 * edge * (1.0 - fog));
    let v: Vec<_> = [(x0, 0.0), (x0 + 1.6, col.a), (x1 - 1.6, col.a), (x1, 0.0)].iter()
        .flat_map(|&(x, a)| [((n.at(x), n.y), with_alpha(col, a)), ((f.at(x), f.y), with_alpha(col, a))]).collect();
    blip.fill_sheet(2, &v);
}

/// A hot afternoon's mirage far down the road: the sky seen in the asphalt near the horizon, shimmering.
fn mirage(blip: &Blip, g: &Game, sl: &Slice, n: Pt, f: Pt, roads: [(f32, f32, i8); 2], count: usize, haze: BlipColor) {
    if (40..140).contains(&sl.n) && warmth(g) > 0.0 {
        // Toward evening the low sun glints on the asphalt ahead instead, brightest under it.
        let (sx, _, _) = sun_at(g);
        let k = (1.0 - ((sl.n as f32 - 90.0) / 50.0).abs()) * warmth(g) * 5.0;
        for &(cx, w, _) in &roads[..count] {
            let (a, b) = (n.at(cx - w), n.at(cx + w));
            let near_sun = (1.0 - ((a + b) / 2.0 - sx).abs() / 260.0).max(0.0);
            let col = with_alpha(rgb([255, 226, 170]), 0.3 * k * near_sun);
            blip.fill_quad((a, n.y), (b, n.y), (f.at(cx + w), f.y), (f.at(cx - w), f.y), col);
        }
    }
    if !(60..130).contains(&sl.n) || warmth(g) > 0.06 { return; }
    let k = 1.0 - ((sl.n as f32 - 95.0) / 35.0).abs();
    let shimmer = 0.6 + 0.4 * (blip::now() * 9.0 + sl.i as f32 * 1.7).sin();
    for &(cx, w, _) in &roads[..count] {
        let col = with_alpha(blend(haze, BLIP_WHITE, 0.2), 0.35 * k * shimmer);
        blip.fill_quad((n.at(cx - w * 0.9), n.y), (n.at(cx + w * 0.9), n.y), (f.at(cx + w * 0.9), f.y), (f.at(cx - w * 0.9), f.y), col);
    }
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
    let col = with_alpha(BLIP_INK, 0.5 * (1.0 - fog));
    for side in [-1.0f32, 1.0] {
        let (a, b) = (x + side * 0.1 - 0.025, x + side * 0.1 + 0.025);
        blip.fill_quad((n.at(a), n.y), (n.at(b), n.y), (f.at(b), f.y), (f.at(a), f.y), col);
    }
}

/// Waves on the water beside the road, from the shore at `shore` out on `side`: swells rolling in toward the shore
/// every WAVE_SECS (the surf's own rhythm, tunes.rs), lifting and brightening as they near it, then breaking into a line
/// of foam that runs up the beach and draws back; and the sun's glitter on the open water.
fn waves(blip: &Blip, sl: &Slice, n: Pt, f: Pt, shore: f32, side: f32, haze: BlipColor, fog: f32) {
    // The water: turquoise over the sand near the shore, deepening out to the sea's blue.
    let edge = if side < 0.0 { 0.0 } else { SCREEN_W };
    // Toward evening it mirrors the sky's glow, the open water most.
    let glow = (haze.r - haze.b).clamp(0.0, 0.5);
    let depth = [(0.0, 0.8f32), (0.7, 0.6), (1.7, 0.3), (3.4, 0.08)].map(|(d, k)| {
        let water = blend(mix(SEA[0], SEA[1], 0.12), rgb([92, 196, 206]), k);
        (d, blend(blend(water, haze, glow * (1.1 - 0.7 * k)), haze, fog * 0.8))
    });
    let mut v: Vec<_> = depth.iter().flat_map(|&(d, c)| [((n.at(shore + side * d), n.y), c), ((f.at(shore + side * d), f.y), c)]).collect();
    let deep = depth[3].1;
    v.extend([((edge, n.y), deep), ((edge, f.y), deep)]);
    // (Near by, the shore's own strips can lie beyond the picture's edge: the last goes no farther back than that.)
    if (edge - n.at(shore + side * 3.4)) * side > 0.0 { blip.fill_sheet(2, &v); } else { blip.fill_sheet(2, &v[..8]); }
    if sl.n > 70 || n.y - f.y < 0.5 { return; }
    let now = blip::now();
    let z = sl.i as f32;
    // The swells reach the shore unevenly along it, as real ones do.
    let along = 0.12 * (z * 0.07).sin() + 0.06 * (z * 0.19 + 1.0).sin();
    let strip = |d0: f32, d1: f32, col: BlipColor| {
        let (a, b) = (shore + side * d0, shore + side * d1);
        blip.fill_quad((n.at(a), n.y), (n.at(b), n.y), (f.at(b), f.y), (f.at(a), f.y), col);
    };
    // Whitecaps out on the open water, each breaking white then fading.
    if sl.n < 60 {
        for k in 0..4 {
            let h = |s: i32| blip::math::hash(sl.i as i32 * 5 + k, s, 83);
            let life = (now * (0.35 + 0.3 * h(1)) + h(2)).fract();
            if life > 0.4 { continue; }
            let d = 2.0 + h(3) * 8.0;
            let a = (1.0 - life / 0.4) * 0.8 * (1.0 - fog);
            strip(d, d + 0.12 + 0.2 * h(4), with_alpha(BLIP_WHITE, a));
        }
    }
    let light = blend(rgb([206, 232, 244]), haze, fog);
    // A swell in section: the shaded face of the water, its bright crest and the slope behind, each running into the next.
    let swell = |d: f32, wide: f32, near: f32| {
        let (dark, none) = (blend(rgb(SEA[0]), BLIP_INK, 0.3), with_alpha(light, 0.0));
        let at = [(d - 0.5 * wide, with_alpha(dark, 0.0)), (d - 0.06 * wide, with_alpha(dark, 0.22 * near)), (d, with_alpha(light, 0.2 + 0.55 * near)), (d + wide, none)];
        let v: Vec<_> = at.iter().flat_map(|&(d, c)| [((n.at(shore + side * d), n.y), c), ((f.at(shore + side * d), f.y), c)]).collect();
        blip.fill_sheet(2, &v);
    };
    for k in 0..3 {
        // Each swell: k thirds of the way through its run in from 5 half-widths out.
        let u = ((now / WAVE_SECS + k as f32 / 3.0 + along) % 1.0 + 1.0) % 1.0;
        let d = 5.0 * (1.0 - u);
        let near = u * u;
        swell(d, 0.25 + 0.3 * near, near);
    }
    // The break: foam running up the sand and back, thinning as it draws back.
    let u = ((now / WAVE_SECS + along) % 1.0 + 1.0) % 1.0;
    let run = if u < 0.25 { u / 0.25 } else { 1.0 - (u - 0.25) / 0.75 };
    let foam = with_alpha(BLIP_WHITE, (0.5 + 0.45 * run) * (1.0 - fog));
    strip(-0.1 * run, 0.06 + 0.14 * run, foam);
    // Glitter: specks lit where the sun's path crosses the water, twinkling.
    if sl.n > 20 {
        for k in 0..3 {
            let h = blip::math::hash(sl.i as i32, k, 59);
            let tw = ((now * 3.0 + h * 17.0).sin() * 0.5 + 0.5).powi(4);
            if tw < 0.3 { continue; }
            let x = shore + side * (1.0 + h * 6.0);
            blip.fill_rect(n.at(x), n.y - 1.0, (n.w() * 0.05).clamp(1.0, 4.0), 1.0, with_alpha(rgb([255, 250, 230]), tw * (1.0 - fog * 0.5)));
        }
    }
}

/// Seconds between waves breaking on the shore: the surf loop's two waves in its eight seconds (tunes.rs).
pub const WAVE_SECS: f32 = 4.0;

/// A sign's round steel post at `x` from `top` down to `foot`, `w` wide, lit from the right.
fn sign_post(blip: &Blip, x: f32, top: f32, foot: f32, w: f32, alpha: f32) {
    let at = |u: f32, k: f32| { let c = with_alpha(blend(BLIP_INK, BLIP_CREAM, k), alpha); [((x + u * w, top), c), ((x + u * w, foot), c)] };
    blip.fill_rect(x - w / 2.0 - 1.0, top - 1.0, w + 2.0, foot - top + 1.0, with_alpha(BLIP_INK, alpha));
    blip.fill_sheet(2, &[at(-0.5, 0.55), at(0.2, 1.0), at(0.5, 0.8)].concat());
}

/// An enamelled board: brighter toward the sky, a white line round it where it is big enough to show.
fn enamel(blip: &Blip, x: f32, y: f32, w: f32, h: f32, c: BlipColor, alpha: f32) {
    let (hi, lo) = (with_alpha(blend(c, BLIP_WHITE, 0.16), alpha), with_alpha(blend(c, BLIP_INK, 0.16), alpha));
    blip.fill_sheet(2, &[((x, y), hi), ((x, y + h), lo), ((x + w, y), hi), ((x + w, y + h), lo)]);
    if h < 14.0 { return; }
    let (m, t) = ((h * 0.06).round().max(1.0), (h * 0.03).round().max(1.0));
    let line = with_alpha(BLIP_CREAM, alpha);
    for (x, y, w, h) in [(x + m, y + m, w - 2.0 * m, t), (x + m, y + h - m - t, w - 2.0 * m, t), (x + m, y + m, t, h - 2.0 * m), (x + w - m - t, y + m, t, h - 2.0 * m)] { blip.fill_rect(x, y, w, h, line); }
}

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
    let ink = with_alpha(BLIP_INK, alpha);
    for x in [l, r] {
        blip.draw_shadow(x, n.y, post * 3.0);
        sign_post(blip, x, top, n.y, post, alpha);
    }
    let bh = (0.3 * n.w()).max(3.0);
    blip.fill_rect(l - 1.0, top - 1.0, r - l + 2.0, bh + 2.0, ink);
    enamel(blip, l, top, r - l, bh, colour, alpha);
    let size = (bh / 9.0).floor().clamp(1.0, 4.0);
    if bh > 8.0 {
        let tw = blip::text_width(label, size);
        blip.draw_text(label, ((l + r) / 2.0 - tw / 2.0).round(), (top + bh / 2.0 - 3.5 * size).round(), size, with_alpha(BLIP_WHITE, alpha));
    }
}

/// The fork's sign in the middle where the roads part: the two stages ahead, left and right.
fn fork_sign(blip: &Blip, g: &Game, sl: &Slice, fog: f32) {
    let s = g.road.seg(sl.i);
    if s.fork != Some(SIGN_AT) { return; }
    let Some((l, r)) = next(g.road.route[s.leg]) else { return };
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
    for s in [-0.3, 0.3] {
        blip.draw_shadow(x + s * w, n.y, post * 3.0);
        sign_post(blip, x + s * w, y, n.y, post, alpha);
    }
    blip.fill_rect(x - w / 2.0 - 2.0, y - h - 2.0, w + 4.0, h + 4.0, with_alpha(BLIP_INK, alpha));
    enamel(blip, x - w / 2.0, y - h, w / 2.0, h, rgb([60, 140, 90]), alpha);
    enamel(blip, x, y - h, w / 2.0, h, rgb([60, 110, 170]), alpha);
    // Names only where the longest word fits its board; the arrows before that.
    let longest = [l, r].iter().flat_map(|&s| STAGES[s].name.split(' ')).map(|word| blip::text_width(word, 1.0)).fold(0.0, f32::max);
    let size = (h / 30.0).min((w / 2.0 - 6.0) / longest).floor().clamp(1.0, 3.0);
    let named = w / 2.0 - 6.0 >= longest;
    if h > 12.0 {
        let line = |name: &str, cx: f32, arrow: &str| {
            let words: Vec<&str> = if named { name.split(' ').collect() } else { vec![] };
            let rows = words.len() + 1;
            for (k, word) in std::iter::once(arrow).chain(words.iter().copied()).enumerate() {
                let tw = blip::text_width(word, size);
                let ty = y - h / 2.0 - rows as f32 * 4.5 * size + k as f32 * 9.0 * size;
                blip.draw_text(word, (cx - tw / 2.0).round(), ty.round(), size, with_alpha(BLIP_WHITE, alpha));
            }
        };
        line(STAGES[l].name, x - w / 4.0, "<<");
        line(STAGES[r].name, x + w / 4.0, ">>");
    }
}

fn prop(blip: &Blip, g: &Game, art: &Art, sl: &Slice, p: &Prop, k: usize, fog: f32) {
    let n = sl.near;
    let info = p.kind.info();
    let Some(tex) = &art.props[p.kind.index()] else { return };
    let w = info.w * n.w();
    if w < 0.6 { return; }
    let h = w * tex.height() / tex.width();
    let x = n.at(g.road.frame_x(sl.i, 0, p.x));
    if x + w < -40.0 || x - w > SCREEN_W + 40.0 { return; }
    let tint = with_alpha(BLIP_WHITE, 1.0 - fog);
    let bob = if p.kind == Kind::Boat || p.kind == Kind::Buoy { (blip::now() * 1.6 + sl.i as f32).sin() * h * 0.03 } else { 0.0 };
    if !matches!(p.kind, Kind::Boat | Kind::Buoy) && w > 3.0 { cast_shadow(blip, tex, x, n.y, w, h, vanishing(sl).map_or(HORIZON, |vp| vp.1), fog); }
    if info.solid && !matches!(p.kind, Kind::Boat | Kind::Buoy) && w > 6.0 { blip.draw_shadow(x, n.y, w * 0.6); }
    let sways = matches!(p.kind, Kind::Pine | Kind::Birch | Kind::Palm | Kind::Apple | Kind::Bush | Kind::DuneGrass | Kind::Heather);
    if sways && w > 8.0 {
        // The sea wind bends trees and grass inland, more in the gusts, the top most, the base still.
        let t = blip::now();
        let phase = (sl.i * 3 + k) as f32;
        let lean = 0.035 + 0.025 * (t * 0.7 + phase * 0.3).sin() + 0.015 * (t * 2.3 + phase).sin();
        const ROWS: usize = 6;
        let v: Vec<_> = [0.0f32, 1.0].iter().flat_map(|&u| (0..ROWS).map(move |r| {
            let t = r as f32 / (ROWS - 1) as f32;
            ((x + (u - 0.5 + lean * (1.0 - t) * (1.0 - t)) * w, n.y - h + h * t), (u, t), tint)
        })).collect();
        blip.draw_sheet(tex, ROWS, &v);
    } else {
        blip.draw_texture_tinted(tex, x - w / 2.0, n.y - h + bob, w, h, tint);
    }
    if p.kind == Kind::Lighthouse && w > 3.0 {
        // The lamp turns: a flash every four seconds, from the lantern 51 px down the 300 px picture.
        let flash = ((blip::now() * std::f32::consts::TAU / 4.0 + sl.i as f32).sin().max(0.0)).powi(6);
        let ly = n.y - h + h * 51.0 / 300.0;
        blip.fill_circle(x, ly, w * (0.3 + flash * 0.9), with_alpha(rgb([255, 236, 160]), (0.15 + flash * 0.5) * (1.0 - fog)));
    }
    if p.kind == Kind::Pole { wires(blip, sl.i, x, n.y - h, w, fog); }
    if p.kind == Kind::Turbine && w > 3.0 {
        // The blades turn, each turbine at its own phase.
        let (hx, hy) = (x, n.y - h + h * 32.0 / 380.0);
        let len = h * 0.36;
        let a0 = blip::now() * 1.8 + (sl.i * 7 + k) as f32;
        let col = with_alpha(rgb([244, 244, 240]), 1.0 - fog);
        let thick = (w * 0.12).max(1.0);
        for b in 0..3 {
            let a = a0 + b as f32 * std::f32::consts::TAU / 3.0;
            blip.draw_line_ex(hx, hy, hx + a.cos() * len, hy + a.sin() * len, thick, col);
        }
    }
}

/// A pole's slice and the ends of its cross-arm.
type PoleTop = (usize, (f32, f32), (f32, f32));

thread_local! {
    /// The last telegraph pole drawn (far to near): its slice and the ends of its cross-arm, to string wires to the next.
    static POLE: std::cell::Cell<Option<PoleTop>> = const { std::cell::Cell::new(None) };
}

/// The two wires from the pole behind to this one (POLE_GAP segments apart), sagging between, from the cross-arm's
/// ends 3 px from each side, 9 px down the 20 by 200 picture.
fn wires(blip: &Blip, i: usize, x: f32, top: f32, w: f32, fog: f32) {
    let s = w / 20.0;
    let arm = ((x - w / 2.0 + 3.0 * s, top + 9.0 * s), (x + w / 2.0 - 3.0 * s, top + 9.0 * s));
    if let Some((j, l, r)) = POLE.get() {
        if j == i + POLE_GAP {
            let col = with_alpha(rgb([46, 44, 52]), 0.75 * (1.0 - fog));
            for (a, b) in [(l, arm.0), (r, arm.1)] {
                let sag = (b.0 - a.0).hypot(b.1 - a.1) * 0.06;
                let mut p = a;
                for k in 1..=8 {
                    let t = k as f32 / 8.0;
                    let q = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t + sag * 4.0 * t * (1.0 - t));
                    blip.draw_line_ex(p.0, p.1, q.0, q.1, 1.0, col);
                    p = q;
                }
            }
        }
    }
    POLE.set(Some((i, arm.0, arm.1)));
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
    let blue = rgb_nitro();
    blip.fill_rect(x - w / 2.0 - 1.0, y - h - 1.0, w + 2.0, h + 2.0, with_alpha(BLIP_INK, a));
    blip.fill_rect(x - w / 2.0, y - h, w, h, with_alpha(blue, a));
    blip.fill_rect(x - w / 2.0, y - h, w * 0.3, h, with_alpha(BLIP_WHITE, a * 0.5));
    blip.fill_rect(x - w / 2.0, y - h * 0.62, w, h * 0.16, with_alpha(BLIP_WHITE, a));
    blip.fill_rect(x - w * 0.18, y - h - w * 0.4, w * 0.36, w * 0.4, with_alpha(rgb([200, 204, 214]), a));
    if w > 10.0 {
        let s = (w / 10.0).floor();
        blip.draw_text("N", (x - blip::text_width("N", s) / 2.0).round(), (y - h * 0.6).round(), s, with_alpha(BLIP_INK, a));
    }
    let glow = ((blip::now() * 5.0).sin() * 0.5 + 0.5) * 0.3;
    blip.fill_circle(x, y - h / 2.0, w * 1.1, with_alpha(blue, glow * a));
}

/// The shadow a picture standing at (x, ground) casts in the afternoon sun (high, to the right and a little behind, as
/// the roadster is lit): its silhouette laid on the ground away from the camera and to the left. (Away, as each slice's
/// ground is drawn after the ground beyond it and would cover a shadow falling toward the camera.) It lies in the
/// ground's own perspective, whose lines meet at the height `meet`, so far off it stays on the ground.
fn cast_shadow(blip: &Blip, tex: &Texture2D, x: f32, ground: f32, w: f32, h: f32, meet: f32, fog: f32) {
    let long = (h * 0.2).min((ground - meet).max(0.0) * (1.0 - 1.0 / (1.0 + h / 224.0)));
    let (tint, side) = (with_alpha(BLIP_INK, 0.34 * (1.0 - fog)), h * 0.55);
    let v = [0.0f32, 1.0].map(|u| [((x + (u - 0.5) * w - side, ground - long), (u, 0.0), tint), ((x + (u - 0.5) * w, ground), (u, 1.0), tint)]);
    blip.draw_sheet(tex, 2, &v.concat());
}

/// A traffic model's body as boxes behind its picture, whose sides and roofs show as it is seen from off-centre and
/// from above: the back face in picture pixels (x0, y0, x1, y1), the length in car widths, a picture pixel with the
/// box's paint, and whether its roof shows (a band painted round a box has none).
struct Box3 { back: [f32; 4], len: f32, paint: (u32, u32), roof: bool }

const fn b3(back: [f32; 4], len: f32, paint: (u32, u32), roof: bool) -> Box3 { Box3 { back, len, paint, roof } }

/// Saloon: the body and the shorter cabin on it; camper: its coloured lower half and white upper; lorry: the box
/// and its band. From the front (FRONTS) the same, but the lorry is one box in the cream of its body. Lengths are kept short of true (2.6 widths for a saloon) as the sprites are squat beside the
/// camera's height, and true lengths showed roofs as tall as the cars.
const BODIES: [&[Box3]; 3] = [
    &[b3([6.0, 40.0, 130.0, 75.0], 0.7, (9, 62), true), b3([29.0, 10.0, 107.0, 40.0], 0.45, (50, 12), true)],
    &[b3([6.0, 60.0, 142.0, 108.0], 0.7, (10, 90), false), b3([6.0, 8.0, 142.0, 60.0], 0.7, (10, 40), true)],
    &[b3([6.0, 6.0, 158.0, 134.0], 1.0, (12, 100), true), b3([6.0, 40.0, 158.0, 70.0], 1.0, (8, 50), false)],
];

const FRONTS: [&[Box3]; 3] = [
    BODIES[0],
    BODIES[1],
    &[b3([6.0, 6.0, 158.0, 134.0], 1.0, (12, 12), true)],
];

/// Each model's lamps in picture pixels, as gfx.rs paints them: the tail lamps from behind, the headlamps in front.
const TAILS: [[(f32, f32); 2]; 3] = [[(18.0, 55.0), (118.0, 55.0)], [(18.0, 92.0), (130.0, 92.0)], [(18.0, 122.0), (146.0, 122.0)]];
const HEADS: [[(f32, f32); 2]; 3] = [[(21.0, 55.0), (115.0, 55.0)], [(26.0, 84.0), (122.0, 84.0)], [(31.0, 109.0), (133.0, 109.0)]];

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
    let street = car.street().map(|k| k + if car.oncoming { 3 } else { 0 });
    let tex = if let Some(k) = street { &art.street[k] } else if car.oncoming { &art.oncoming[m][car.colour] } else { &art.traffic[m][car.colour] };
    let w = car.width() * pt.w();
    // Each driver holds their line a little loosely: a slow drift of a few centimetres in the lane (seen only).
    let weave = (car.z / SEG * 0.09 + car.id as f32 * 1.7).sin() * 0.012;
    let x = pt.at(car.frame_x(&g.road) + weave);
    let h = w * tex.height() / tex.width();
    let mama = car.id == u32::MAX;
    // Her car hops at every misfire.
    let hop = g.legend.cough().filter(|_| mama).map_or(0.0, |(_, t)| (t * 40.0).sin().abs() * (-t / 0.12).exp() * h * 0.09);
    let (left, top) = (x - w / 2.0, pt.y - h - hop);
    let s = w / tex.width();
    let lamp = |p: (f32, f32)| (left + p.0 * s, top + p.1 * s);
    // Oncoming, dipped headlamps show through the haze as two points of light before the car itself: the first tell.
    if car.oncoming && w < 6.0 {
        let r = (w * 0.08).max(1.2);
        for p in HEADS[m] { blip.fill_circle(lamp(p).0, lamp(p).1, r, with_alpha(rgb([255, 246, 210]), 0.85 * (1.0 - fog * 0.4))); }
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
        // Under the car, soft at its edges, reaching out a little on the side away from the sun.
        let v: Vec<_> = [(-0.68, 0.0), (-0.5, 1.0), (0.46, 1.0), (0.56, 0.0)].iter().flat_map(|&(u, k)| {
            [(1.0, pt.y + w * 0.05, 0.0), (1.0, pt.y, 1.0), (r, vp.1 + (pt.y - vp.1) * r, 1.0), (r * 0.94, vp.1 + (pt.y - vp.1) * r * 0.94, 0.0)]
                .map(|(s, y, a)| ((vp.0 + (x + u * w - vp.0) * s, y), with_alpha(BLIP_INK, 0.5 * k * a * (1.0 - fog))))
        }).collect();
        blip.fill_sheet(4, &v);
    } else { blip.draw_shadow(x, pt.y, w * 1.05); }
    if let Some(k) = car.street() {
        // Neon under the sills.
        let neon = rgb([[90, 255, 150], [255, 200, 70], [90, 190, 255]][k]);
        for (r, a) in [(0.62, 0.3), (0.5, 0.45)] { blip.fill_ellipse(x, pt.y, w * r, w * r * 0.16, 0.0, with_alpha(neon, a * alpha)); }
    }
    if let (Some(vp), true) = (vp, w > 6.0) {
        let px = &art.traffic_px[street.map_or(if car.oncoming { 12 } else { 0 } + m * 4 + car.colour, |k| 24 + k)];
        let ink = with_alpha(BLIP_INK, alpha);
        for b in bodies {
            let r = length(b);
            let far = |p: (f32, f32)| (vp.0 + (p.0 - vp.0) * r, vp.1 + (p.1 - vp.1) * r);
            let [x0, y0, x1, y1] = [left + b.back[0] * s, top + b.back[1] * s, left + b.back[2] * s, top + b.back[3] * s];
            let paint = px.get_pixel(b.paint.0, b.paint.1);
            let face = |a: (f32, f32), c: (f32, f32), col: BlipColor| {
                let (fa, fc) = (far(a), far(c));
                blip.fill_quad(a, c, fc, fa, with_alpha(col, alpha));
                for (p, q) in [(a, fa), (fa, fc), (fc, c)] { blip.draw_line_ex(p.0, p.1, q.0, q.1, s.max(1.0), ink); }
            };
            // The sides in shade, the roof in the sun.
            let side = blend(paint, BLIP_INK, 0.3);
            let lowest = std::ptr::eq(b, bodies.iter().max_by(|p, q| p.back[3].total_cmp(&q.back[3])).unwrap_or(b));
            let detail = |x: f32| {
                // A point on the side by its share of the length (u) and of the height (v).
                let (a, c) = ((x, y0), (x, y1));
                let (fa, fc) = (far(a), far(c));
                let at = |u: f32, v: f32| {
                    let (n, f) = ((a.0 + (c.0 - a.0) * v, a.1 + (c.1 - a.1) * v), (fa.0 + (fc.0 - fa.0) * v, fa.1 + (fc.1 - fa.1) * v));
                    (n.0 + (f.0 - n.0) * u, n.1 + (f.1 - n.1) * u)
                };
                let patch = |u0: f32, u1: f32, v0: f32, v1: f32, col: BlipColor| blip.fill_quad(at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1), with_alpha(col, alpha * col.a));
                if lowest {
                    // The light along the shoulder, the chrome strip and the sill's shadow; the round wheels in their dark
                    // arches, with hub caps.
                    patch(0.0, 1.0, 0.0, 0.16, with_alpha(BLIP_WHITE, 0.22));
                    if m == 0 { patch(0.03, 0.97, 0.36, 0.41, rgb([226, 230, 236])); }
                    patch(0.0, 1.0, 0.82, 1.0, with_alpha(BLIP_INK, 0.4));
                    let tall = c.1 - a.1;
                    let wheel = s * [17.0, 20.0, 22.0][m];
                    for u in [0.2, 0.8] {
                        let disc = |r: f32, col: BlipColor| {
                            let pts: Vec<(f32, f32)> = (0..10).map(|k| { let (sin, cos) = (k as f32 * std::f32::consts::TAU / 10.0).sin_cos(); at(u + cos * r * [0.12, 0.13, 0.09][m], 1.0 + (sin * r - 0.35) * wheel / tall) }).collect();
                            blip.fill_fan(at(u, 1.0 - 0.35 * wheel / tall), &pts, with_alpha(col, alpha));
                        };
                        disc(1.15, rgb([30, 28, 36]));
                        disc(0.95, rgb([62, 58, 68]));
                        disc(0.45, rgb([206, 210, 218]));
                    }
                    if m == 2 && b.roof { for k in 1..8 { let u = k as f32 / 8.0; patch(u - 0.006, u + 0.006, 0.04, 0.66, with_alpha(BLIP_INK, 0.3)); } }
                } else if b.roof {
                    // Side windows along the cabin, catching the sky.
                    patch(0.08, 0.92, 0.18, 0.7, with_alpha(rgb([70, 88, 112]), 0.9));
                    patch(0.08, 0.92, 0.18, 0.3, with_alpha(rgb([170, 196, 220]), 0.5));
                    for u in [&[0.5][..], &[0.36, 0.64], &[]][m] { patch(u - 0.025, u + 0.025, 0.18, 0.7, side); }
                }
            };
            if x0 > vp.0 { face((x0, y0), (x0, y1), side); detail(x0); }
            if x1 < vp.0 { face((x1, y0), (x1, y1), side); detail(x1); }
            if b.roof && y0 > vp.1 { face((x0, y0), (x1, y0), blend(paint, BLIP_WHITE, 0.15)); }
        }
    }
    blip.draw_texture_tinted(tex, left, top, w, h, with_alpha(BLIP_WHITE, alpha));
    let glow = |p: (f32, f32), r: f32, a: f32, col: [u8; 3]| {
        let (lx, ly) = lamp(p);
        blip.fill_glow_circle(lx, ly, r, with_alpha(rgb(col), a));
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
            blip.fill_glow_circle(lx, ly, s * 0.8, rgb([255, 200, 70]));
        }
    }
}

/// What comes out of Mama Torque's pipes: a puff of black smoke at every misfire, then the nitrous.
fn mama_engine(blip: &Blip, g: &Game, sl: &Slice, car: &Car) {
    let pt = sl.along(car.z / SEG - sl.i as f32);
    let (x, y, w) = (pt.at(car.frame_x(&g.road)), pt.y, car.width() * pt.w());
    let pipes = [(x - w * 0.25, y - w * 0.12), (x + w * 0.25, y - w * 0.12)];
    let (vp, depth) = (vanishing(sl), DEPTH * XS / pt.k);
    let word = |text: &str, t: f32, c: BlipColor| {
        if t < 0.55 && w > 24.0 { blip.draw_text_outlined(text, x - text.len() as f32 * 6.0, y - w * 0.85 - 20.0 - t * 30.0, 2.0, c, BLIP_INK); }
    };
    if let Some((k, t)) = g.legend.cough() {
        for j in 0..6 {
            let (u, side) = ((t * 1.6 - j as f32 * 0.05).clamp(0.0, 1.0), j as f32 - 2.5);
            if u <= 0.0 || u >= 1.0 { continue; }
            let p = pipes[j % 2];
            blip.fill_circle(p.0 + side * w * 0.09 * u, p.1 - w * 0.35 * u * u, w * (0.05 + 0.16 * u), with_alpha(rgb([52, 48, 54]), 0.6 * (1.0 - u)));
        }
        if t < 0.07 { for p in pipes { blip.fill_circle(p.0, p.1, w * 0.09, rgb([255, 190, 80])); } }
        word(["PLUTT!", "PRRT!"][k], t, BLIP_CREAM);
    }
    if g.legend.nitro && g.legend.lit.is_none() { word("KA-CHUNK!", 0.1, BLIP_GOLD); }
    let Some(lit) = g.legend.lit else { return };
    let glow = |r: f32, a: f32, c: [u8; 3]| for k in 1..=4 { blip.fill_circle(x, y - w * 0.2, r * k as f32 / 4.0, with_alpha(rgb(c), a / 4.0)); };
    if lit < 0.6 {
        // The blast: a fireball, and two rings of shocked air lying back along the road.
        let u = lit / 0.6;
        for j in 0..14 {
            let (a, r) = (j as f32 * 2.4, w * (0.3 + 1.5 * u.sqrt()) * (0.6 + 0.4 * blip::math::hash(j, 3, 71)));
            let c = [[255, 150, 60], [255, 220, 120], [150, 120, 255]][j as usize % 3];
            blip.fill_circle(x + a.cos() * r, y - w * 0.25 + a.sin() * r * 0.6, w * 0.3 * (1.0 - u), with_alpha(rgb(c), 0.75 * (1.0 - u)));
        }
        for (k, c) in [[235, 248, 255], [120, 190, 255]].into_iter().enumerate() {
            let r = w * (0.5 + (5.0 - 2.0 * k as f32) * u.sqrt());
            blip.draw_ellipse(x, y - w * 0.2, r, r * 0.45, 0.0, (10.0 * (1.0 - u)).max(1.0), with_alpha(rgb(c), 0.9 * (1.0 - u)));
        }
    }
    // Far off she is a blue star; the clutch and the brake cut the flame.
    let on = car.brake <= 0.0 && g.legend.clutch <= 0.0;
    glow(w * if on { 1.5 } else { 0.5 } + 5.0, 0.8, [90, 160, 255]);
    if !on { return; }
    let now = blip::now() as f32;
    for (k, p) in pipes.into_iter().enumerate() {
        // Laid back along the road, so it comes out toward the camera as perspective has it: five car lengths as the
        // shot lights, three after.
        let flick = 1.0 + 0.14 * (now * 61.0 + k as f32 * 2.0).sin() + 0.08 * (now * 97.0).sin();
        let back = ((3.0 + 2.0 * (-lit / 0.4).exp()) * CAR_LEN * flick).min(depth * 0.5);
        let at = |u: f32| { let v = vp.unwrap_or((x, y - w)); let m = depth / (depth - back * u); (v.0 + (p.0 - v.0) * m, v.1 + (p.1 - v.1) * m) };
        for (far, r, a, c) in [(1.0, 0.15, 0.35, [150, 90, 255]), (0.8, 0.11, 0.6, [70, 150, 255]), (0.55, 0.08, 0.8, [150, 220, 255]), (0.3, 0.05, 1.0, [255, 255, 255])] {
            let tip = at(far);
            blip.fill_capsule(p.0, p.1, tip.0, tip.1, (w * r).max(1.2), (w * r * 0.2).max(0.6), with_alpha(rgb(c), a));
        }
        // The bright knots a fast jet stands in.
        for j in 1..4 { let q = at(j as f32 * 0.2); blip.fill_circle(q.0, q.1, w * (0.055 - 0.011 * j as f32), with_alpha(BLIP_WHITE, 0.9)); }
    }
}

/// The fire her tyres leave on this slice, `t` seconds old: the road glowing along two tracks, flames standing on them.
fn fire_track(blip: &Blip, sl: &Slice, x: f32, t: f32, fog: f32) {
    let (n, f) = (sl.near, sl.far);
    let k = (1.0 - t / legend::FIRE_SECS).max(0.0);
    for (j, dx) in [-0.085f32, 0.085].into_iter().enumerate() {
        let (a, b) = (x + dx - 0.022, x + dx + 0.022);
        blip.fill_quad((n.at(a), n.y), (n.at(b), n.y), (f.at(b), f.y), (f.at(a), f.y), with_alpha(rgb([255, 120, 40]), 0.85 * k * (1.0 - fog)));
        let now = blip::now() as f32;
        let lick = 0.65 + 0.35 * (now * 23.0 + sl.i as f32 * 1.9 + j as f32 * 3.0).sin();
        let (px, r, h) = (n.at(x + dx), n.w() * 0.032, n.w() * 0.17 * k * lick);
        if h < 1.0 { continue; }
        let lean = (now * 9.0 + sl.i as f32).sin() * r * 0.6;
        for (m, a, c) in [(1.0, 0.75, [255, 110, 30]), (0.62, 0.9, [255, 205, 80])] {
            blip.fill_triangle((px - r * m, n.y), (px + r * m, n.y), (px + lean * m, n.y - h * m), with_alpha(rgb(c), a * k.sqrt() * (1.0 - fog)));
        }
    }
}

/// The roadster (roadster.rs) behind its shadow, blinking while protected, smoking from its rear tyres when they
/// scrub or spin and throwing up dust off the road.
fn roadster(blip: &Blip, g: &Game, hair: &roadster::Hair) {
    let c = &g.car;
    if c.safe > 0.0 && c.mode == Mode::Drive && blip::blink(10.0) { return; }
    let cx = SCREEN_W / 2.0;
    let now = blip::now();
    let [l, r] = roadster::rear_wheels(g, cx);
    let mid_x = (l.0 + r.0) / 2.0;
    let mid_y = (l.1 + r.1) / 2.0;
    let span = (r.0 - l.0).abs().max(120.0);
    // Layered ambient occlusion + soft ground shadow beneath the roadster so it sits firmly on the tarmac.
    for k in 0..6 {
        let u = k as f32 / 5.0;
        blip.fill_ellipse(mid_x - 7.0 * u, mid_y + 3.0 - 2.0 * u, span * (0.70 - 0.16 * u), 17.0 - 10.0 * u, 0.0, with_alpha(BLIP_INK, 0.10 + 0.04 * u));
    }
    // Steam from under the bonnet of a car past half wrecked, beyond the two in the car.
    if c.damage > 0.5 {
        let (bx, by) = roadster::bonnet(g, cx);
        let thick = ((c.damage - 0.5) / 0.5).min(1.0);
        for k in 0..5 {
            let t = (now * 1.3 + k as f32 * 0.2).fract();
            let drift = (now * 2.0 + k as f32 * 1.7).sin() * 8.0;
            blip.fill_circle(bx + drift + (k as f32 - 2.0) * 6.0, by - 6.0 - t * 40.0 * (0.4 + 0.6 * c.pct().max(0.2)), 5.0 + t * 14.0,
                with_alpha(rgb([228, 228, 232]), (0.25 + 0.3 * thick) * (1.0 - t)));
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
            blip.draw_line_ex(ox + dx * r0, oy + dy * r0, ox + dx * r1, oy + dy * r1, 3.0, with_alpha(BLIP_WHITE, 0.6 * k * t));
        }
    }
    let dusk = (warmth(g) * 5.0).min(0.6);
    let (sky_top, haze, sun) = sky(g);
    let of = |c: BlipColor| [c.r * 255.0, c.g * 255.0, c.b * 255.0];
    let s = g.road.look(c.seg()).1.road[0].map(|v| v as f32);
    let day = roadster::Day { sun: of(sun), sky: of(sky_top), horizon: of(blend(haze, BLIP_WHITE, 0.35)), road: s };
    roadster::draw(blip, g, cx, &day, &|pose, late| roadster::occupants(blip, g, pose, cx, hair, late));
    // Her tail lamps shed light under the brake, and a little toward evening.
    let shine = if c.braking && c.speed > 1.0 { 0.9 } else { dusk };
    if shine > 0.05 { for (x, y, k) in roadster::tail_lamps(g, cx) { blip.fill_soft_circle(x, y, 70.0 * k, with_alpha(rgb([255, 80, 60]), shine)); } }
    // Nitrous flames from the tailpipe: a blue cone with a white core, flickering.
    if c.boost > 0.0 {
        let (ex, ey, k) = roadster::exhaust(g, cx);
        let len = k * (90.0 + 40.0 * (now * 37.0).sin().abs()) * (c.boost / 0.3).min(1.0);
        let r = k * 26.0;
        blip.fill_circle(ex, ey - r * 0.4, r * 2.6, with_alpha(rgb_nitro(), 0.22));
        blip.fill_triangle((ex - r, ey), (ex + r, ey), (ex + (now * 23.0).sin() * r * 0.5, ey + len * 0.5), with_alpha(rgb_nitro(), 0.75));
        blip.fill_triangle((ex - r * 0.5, ey), (ex + r * 0.5, ey), (ex, ey + len * 0.28), with_alpha(BLIP_WHITE, 0.9));
        blip.fill_circle(ex, ey, r * 1.3, with_alpha(rgb_nitro(), 0.45));
    }
    let y = (l.1 + r.1) / 2.0;
    let puff = |px: f32, k: f32| {
        let t = (now * 6.0 + k).fract();
        blip.fill_soft_circle(px + (k - 0.5) * 10.0 * t, y - 4.0 - t * 18.0, 9.0 + t * 20.0, with_alpha(rgb([236, 236, 236]), 0.7 * (1.0 - t)));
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
            blip.fill_soft_circle(l.0 + (r.0 - l.0) * (k % 3) as f32 / 2.0 + side * tt * 30.0, y - 4.0 - tt * 34.0 * big, (12.0 + tt * 40.0) * big, with_alpha(blend(dust, BLIP_WHITE, 0.3), 0.8 * (1.0 - tt)));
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

fn hud(blip: &Blip, g: &Game, art: &Art) {
    let w = SCREEN_W;
    blip.draw_hud_bar(28.0);
    blip.draw_coin(8.0, 4.0, 2.0);
    let score = g.sess.score;
    blip.draw_number(score, 32.0, 7.0, 2.0, BLIP_CREAM);
    blip.draw_hud_multiple(score, g.streak.multiple());
    let stage = format!("STAGE {}/{}", (g.leg + 1).min(COLUMNS), COLUMNS);
    blip.draw_text(&stage, w - 8.0 - blip::text_width(&stage, 2.0), 7.0, 2.0, BLIP_CREAM);
    // The best, or a friend's dare until it is beaten.
    let (hi, dare) = (web::high_score().max(g.sess.score), web::dare());
    let (line, col) = if dare > 0 && g.sess.score <= dare { (format!("VS {dare}"), BLIP_RED) } else { (format!("HI {hi}"), BLIP_GOLD) };
    if hi > 0 || dare > 0 { blip.draw_text(&line, (w / 2.0 - blip::text_width(&line, 2.0) / 2.0).round(), 7.0, 2.0, col); }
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
        blip.fill_rect(16.0 + k as f32 * 8.0, SCREEN_H - 14.0, 6.0, 6.0, if on { c } else { with_alpha(BLIP_INK, 0.45) });
    }
    let gx = 16.0 + 16.0 * 8.0 + 8.0;
    blip.draw_panel(gx, SCREEN_H - 50.0, 34.0, 44.0, 0.9);
    let gear = format!("{}", g.car.gear + 1);
    blip.draw_text(&gear, (gx + 17.0 - blip::text_width(&gear, 4.0) / 2.0).round(), SCREEN_H - 42.0, 4.0, if g.car.shift > 0.0 { BLIP_WHITE } else { BLIP_GOLD });
    // Nitrous bottles held, beside the gear, counted: lit blue, the one burning draining.
    let count = format!("NITRO {}", g.car.nitro);
    blip.draw_text_outlined(&count, 16.0, SCREEN_H - 66.0, 2.0, if g.car.nitro > 0 { rgb_nitro() } else { BLIP_CREAM }, BLIP_INK);
    for k in 0..NITRO_MAX as usize {
        let x = gx + 42.0 + k as f32 * 16.0;
        let held = k < g.car.nitro as usize;
        let col = if held { rgb_nitro() } else { with_alpha(BLIP_INK, 0.45) };
        blip.fill_rect(x - 1.0, SCREEN_H - 41.0, 12.0, 34.0, BLIP_INK);
        blip.fill_rect(x, SCREEN_H - 40.0, 10.0, 32.0, col);
        blip.fill_rect(x + 3.0, SCREEN_H - 45.0, 4.0, 5.0, rgb([200, 204, 214]));
        if held { blip.fill_rect(x, SCREEN_H - 28.0, 10.0, 5.0, BLIP_WHITE); }
    }
    if g.car.boost > 0.0 {
        let x = gx + 42.0 + g.car.nitro as f32 * 16.0;
        let f = g.car.boost / BOOST_SECS;
        blip.fill_rect(x - 1.0, SCREEN_H - 41.0, 12.0, 34.0, BLIP_INK);
        blip.fill_rect(x, SCREEN_H - 8.0 - 32.0 * f, 10.0, 32.0 * f, if blip::blink(10.0) { BLIP_WHITE } else { rgb_nitro() });
    }
    // The damage, bottom right: a bar filling green to gold to red, blinking near a wreck.
    let dmg = g.car.damage;
    let (dx, cells) = (w - 16.0 - 10.0 * 9.0, 10);
    blip.draw_text_outlined("DAMAGE", dx, SCREEN_H - 32.0, 2.0, BLIP_CREAM, BLIP_INK);
    let warn = dmg > 0.7 && blip::blink(4.0);
    for k in 0..cells {
        let on = (k as f32) < (dmg * cells as f32).ceil() && dmg > 0.0;
        let c = if warn { BLIP_WHITE } else if k >= 7 { BLIP_RED } else if k >= 4 { BLIP_GOLD } else { rgb([110, 220, 140]) };
        blip.fill_rect(dx + k as f32 * 9.0, SCREEN_H - 14.0, 7.0, 6.0, if on { c } else { with_alpha(BLIP_INK, 0.45) });
    }
    overlays(blip, g, art);
}

/// The countdown, the stage's name, the fork's choice, the checkpoint, time up and the goal.
fn overlays(blip: &Blip, g: &Game, art: &Art) {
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
            // The crew parked past the line.
            if g.state_t > 1.5 { blip.draw_message("RIGHT ON TIME FOR DINNER!", w / 2.0, 280.0, 2.0, BLIP_WHITE, 1.0); }
        }
        _ => {}
    }
    if g.state != State::Play { return; }
    if let Some(t) = g.legend.said { mama_torque(blip, art, t, g.legend.lit); }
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
        if let Some((l, r)) = next(g.road.route[g.leg]) {
            let y = 128.0;
            blip.draw_panel(20.0, y - 18.0, w - 40.0, 36.0, 0.95);
            blip.draw_text(&format!("< {}", STAGES[l].name), 34.0, y - 7.0, 2.0, rgb([140, 220, 160]));
            let right = format!("{} >", STAGES[r].name);
            blip.draw_text(&right, w - 34.0 - blip::text_width(&right, 2.0), y - 7.0, 2.0, rgb([150, 200, 250]));
        }
        route_map(blip, g, w - 150.0, SCREEN_H - 120.0, 26.0);
    }
}

/// Mama Torque and her words, sliding in from the left: she talks through each page, and winks at the last.
/// Out of the way of her nitrous half a second after it lights.
fn mama_torque(blip: &Blip, art: &Art, age: f32, lit: Option<f32>) {
    let left = lit.map_or(f32::MAX, |t| 0.5 - t).min(legend::WORDS_SECS - age);
    if left <= 0.0 { return; }
    let inn = blip::math::smoothstep01((age / 0.25).min(1.0)) * blip::math::smoothstep01((left / 0.25).min(1.0));
    let (x, y) = (70.0 - (1.0 - inn) * 600.0, 96.0);
    blip.draw_panel(x, y, 500.0, 104.0, 0.95);
    // Eight mouths a second, as a voice has syllables.
    let page = ((age / legend::PAGE_SECS) as usize).min(legend::WORDS.len() - 1);
    let t = age - page as f32 * legend::PAGE_SECS;
    let face = if t < 1.8 { [0, 2, 1, 2, 0, 1][(age * 8.0) as usize % 6] } else if page == legend::WORDS.len() - 1 && (2.2..2.8).contains(&t) { 3 } else { 0 };
    blip.fill_rect(x + 6.0, y + 6.0, 92.0, 92.0, BLIP_GOLD);
    blip.draw_texture(&art.mama[face], x + 8.0, y + 8.0, 88.0, 88.0);
    blip.draw_text("MAMA TORQUE", x + 112.0, y + 20.0, 2.0, BLIP_GOLD);
    for (k, line) in legend::WORDS[page].into_iter().enumerate() { blip.draw_text(line, x + 112.0, y + 45.0 + k as f32 * 22.0, 2.0, BLIP_WHITE); }
}

/// The trip's map: five columns of stages, the way so far in gold, where the car is blinking and the next two ringed.
fn route_map(blip: &Blip, g: &Game, x: f32, y: f32, step: f32) {
    let at = |id: usize| { let (c, r) = place(id); (x + c as f32 * step, y + (r as f32 - c as f32 / 2.0) * step * 0.9) };
    blip.draw_panel(x - 18.0, y - step * 2.6, step * 4.0 + 36.0, step * 4.6 + 8.0, 0.85);
    for id in 0..STAGES.len() {
        if let Some((l, r)) = next(id) {
            let (a, b, c) = (at(id), at(l), at(r));
            let dim = with_alpha(BLIP_CREAM, 0.5);
            blip.draw_line(a.0, a.1, b.0, b.1, dim);
            blip.draw_line(a.0, a.1, c.0, c.1, dim);
        }
    }
    for w in g.road.route.windows(2) { let (a, b) = (at(w[0]), at(w[1])); blip.draw_line_ex(a.0, a.1, b.0, b.1, 3.0, BLIP_GOLD); }
    let here = g.road.route[g.leg.min(g.road.route.len() - 1)];
    let ahead = next(here).filter(|_| g.road.taken[g.leg.min(g.road.taken.len() - 1)] == 0);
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
    blip.draw_start_prompt(SCREEN_H - 120.0);
}

/// A song's name as it comes on the radio, under the stage's: a quaver and the title, fading in and out over four
/// seconds.
pub fn on_air(blip: &Blip, file: &str, age: f32) {
    let a = (age / 0.3).min(1.0) * ((4.0 - age) / 0.5).clamp(0.0, 1.0);
    if a <= 0.0 { return; }
    let title = file.replace('_', " ");
    let (x, y) = (8.0, 60.0);
    blip.draw_panel(x, y, blip::text_width(&title, 2.0) + 36.0, 26.0, a);
    let gold = with_alpha(BLIP_GOLD, a);
    blip.fill_circle(x + 12.0, y + 18.0, 3.5, gold);
    blip.fill_rect(x + 14.0, y + 6.0, 1.5, 12.0, gold);
    blip.fill_rect(x + 14.0, y + 6.0, 5.0, 2.0, gold);
    blip.draw_text(&title, x + 26.0, y + 7.0, 2.0, with_alpha(BLIP_CREAM, a));
}

fn radio(blip: &Blip, g: &Game) {
    let w = SCREEN_W;
    blip.draw_attract_bar();
    blip.draw_panel(90.0, 80.0, w - 180.0, 240.0, 1.0);
    blip.draw_logo("RADIO", w / 2.0, 100.0, 5.0, rgb([255, 176, 96]));
    blip.draw_centered("PICK A STATION", 146.0, 2.0, BLIP_CREAM);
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
    let how = web::controls().pick("< > TUNE   FIRE TO GO", "< > TUNE   FIRE TO GO", "SWIPE TO TUNE   NITRO TO GO");
    blip.draw_centered(how, 290.0, 2.0, BLIP_WHITE);
    let left = (RADIO_SECS - g.state_t).ceil().max(0.0) as i32;
    blip.draw_text(&format!("{left}"), w - 104.0 - blip::text_width(&format!("{left}"), 3.0), 92.0, 3.0, BLIP_CREAM);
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
        ("QUARTER MILE", g.quarter.map_or("-".into(), |t| format!("{t:.1} S"))),
        ("CLOSE PASSES", format!("{}", g.closes)),
        ("POSTCARDS", format!("{}", g.cards)),
        ("TIME BONUS", format!("{}", g.time_bonus)),
    ];
    for (k, (label, value)) in lines.iter().enumerate() {
        let y = 144.0 + k as f32 * 21.0;
        blip.draw_text(label, 70.0, y, 2.0, BLIP_CREAM);
        blip.draw_text(value, 330.0 - blip::text_width(value, 2.0), y, 2.0, BLIP_WHITE);
    }
    blip.draw_text(&format!("SCORE {}", g.sess.score), 70.0, 274.0, 3.0, BLIP_WHITE);
    let hi = web::high_score();
    if hi > 0 && g.sess.score >= hi { blip.draw_centered("NEW BEST!", 304.0, 2.0, if blip::blink(4.0) { BLIP_GOLD } else { BLIP_WHITE }); }
    else if hi > 0 { blip.draw_centered(&format!("BEST {hi}"), 304.0, 2.0, blend(BLIP_CREAM, BLIP_INK, 0.35)); }
    blip.draw_medals(g.sess.score, 328.0);
    if !g.over_wait.active() {
        let again = web::controls().pick("PRESS START", "TAP TO PLAY", "TAP TO PLAY");
        blip.draw_centered(again, h - 92.0, 3.0, BLIP_WHITE);
    }
}
