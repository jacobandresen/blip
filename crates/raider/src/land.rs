//! Final level terrain after the carrier crossing: coast, flak, farmland and city.
//! Inland distances are pixels from the coastline, drawn at `coast_y - d`.

use super::*;

/// Pixels of sea scrolled before the coast reaches the top of the screen
/// (about 25 s at cruise).
pub const COAST_DIST: f32 = 1800.0;
const BEACH: f32 = 12.0;
/// How far above the waterline the shore's grass is whole: it hides where the fields end, wherever the coast winds.
const SHORE_TOP: f32 = 36.0;
/// The fields end this far inland, under the grass or the sand.
const FIELDS_FROM: f32 = 20.0;

/// A flak battery on land: one gun in a sandbag pit, shootable.
#[derive(Copy, Clone)]
pub struct Battery { pub x: f32, pub d: f32, pub gun: FlakGun, pub hp: i32 }

const BATTERY_HP: i32 = 4;
const BATTERY_SCORE: i32 = 80;
/// The coast belt is dense, inland sparse; land guns fire less often than
/// an island's, since several share the sky.
const BELT: (f32, f32) = (40.0, 720.0);
const BELT_GUNS: usize = 16;
const INLAND_GAP: f32 = 300.0;
const INLAND_END: f32 = 16_000.0;
const LAND_RELOAD: (f32, f32) = (3.4, 5.0);

pub fn is_land_level(g: &Game) -> bool { g.sess.level == MAX_LEVEL }

/// Screen y of the coastline (land above it), when the coast is in this level.
pub fn coast_y(g: &Game) -> Option<f32> {
    is_land_level(g).then_some(g.land_dist - COAST_DIST)
}

/// The shoreline is not ruled straight: a gentle wiggle across the screen.
fn wiggle(x: f32) -> f32 { (x * 0.021).sin() * 10.0 + (x * 0.053 + 1.3).sin() * 5.0 }

/// Is (`x`, `y`) on screen over land?
pub fn over_land(g: &Game, x: f32, y: f32) -> bool {
    coast_y(g).is_some_and(|cy| y < cy + wiggle(x))
}

/// The batteries for a fresh land level, laid out once.
pub fn lay_batteries() -> Vec<Battery> {
    let gun = |k: usize| FlakGun { angle: 0.0, reload: 1.0 + (k % 5) as f32 * 0.6, flash: 0.0 };
    let mut v = Vec::new();
    for k in 0..BELT_GUNS {
        let d = BELT.0 + (BELT.1 - BELT.0) * (k as f32 + rand_range_f32(0.0, 1.0) * 0.6) / BELT_GUNS as f32;
        v.push(Battery { x: rand_range_f32(24.0, WIN_W as f32 - 24.0), d, gun: gun(k), hp: BATTERY_HP });
    }
    let mut d = BELT.1 + INLAND_GAP;
    let mut k = BELT_GUNS;
    while d < INLAND_END {
        v.push(Battery { x: rand_range_f32(24.0, WIN_W as f32 - 24.0), d, gun: gun(k), hp: BATTERY_HP });
        d += rand_range_f32(0.7, 1.3) * INLAND_GAP;
        k += 1;
    }
    v
}

fn battery_pos(cy: f32, b: &Battery) -> (f32, f32) { (b.x, cy - b.d) }

/// Batteries in the upper part of the screen, ahead of the plane, fire.
pub fn update_batteries(g: &mut Game, dt: f32, sfx: &Sounds) {
    let Some(cy) = coast_y(g) else { return };
    for i in 0..g.batteries.len() {
        let (x, y) = battery_pos(cy, &g.batteries[i]);
        let (px, py) = target(g, x, y);
        let b = &mut g.batteries[i];
        if b.hp <= 0 || y < 10.0 || y > py - 60.0 { continue; }
        if aim_flak_gun(&mut b.gun, x, y, px, py, dt, LAND_RELOAD) {
            fire_flak(g, x, y, sfx);
        }
    }
}

/// A player round at (`x`, `y`) hitting a battery: true if it was used up.
pub fn hit_battery(g: &mut Game, x: f32, y: f32, sfx: &Sounds) -> bool {
    let Some(cy) = coast_y(g) else { return false };
    for i in 0..g.batteries.len() {
        let (bx, by) = battery_pos(cy, &g.batteries[i]);
        if g.batteries[i].hp <= 0 || (bx - x).hypot(by - y) > 10.0 { continue; }
        g.batteries[i].hp -= 1;
        if g.batteries[i].hp <= 0 {
            g.spawn_explosion(bx, by, 1.2, EXPLOSION_ORANGE);
            g.score_at(bx, by, BATTERY_SCORE * g.sess.level);
            play_take(&sfx.enemy_explode, 0.7);
        } else {
            g.spawn_explosion(x, y, 0.4, EXPLOSION_ORANGE);
        }
        return true;
    }
    false
}



/// The land above the coastline: fields with hedgerows and roads, the city
/// from `g.city_from` inland, and the beach and surf along the shore.
pub fn draw_land(blip: &Blip, g: &Game, farm: &Texture2D, city_tex: &Texture2D) {
    let Some(cy) = coast_y(g) else { return };
    if cy + 20.0 < 0.0 { return; }
    let d_top = cy;                       // inland distance at the top edge
    let d_low = (cy - WIN_H as f32).max(0.0);
    let city = g.city_from.unwrap_or(f32::MAX);
    draw_fields(farm, cy, d_low, d_top, city);
    if city < d_top { draw_city(blip, city_tex, cy, d_top, city); }
    draw_shore(cy);
    draw_batteries(blip, g, cy);
}

/// Farmland: the baked tile (gfx.rs), at twice its size, stacked inland from the coast and riding with it, up to
/// where the city starts (the city draws over the rest).
fn draw_fields(farm: &Texture2D, cy: f32, d_low: f32, d_top: f32, city: f32) {
    let (w, h) = (WIN_W as f32, WIN_H as f32);
    let (k0, k1) = (((d_low - FIELDS_FROM).max(0.0) / h) as i32, (d_top.min(city) / h) as i32);
    for k in k0..=k1 {
        let y = cy - FIELDS_FROM - (k + 1) as f32 * h;
        draw_texture_ex(farm, 0.0, y, BLIP_WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    }
}

/// The city: the baked tile (gfx.rs) at twice its size, riding with the land like the fields, from `city` inland.
fn draw_city(blip: &Blip, city_tex: &Texture2D, cy: f32, d_top: f32, city: f32) {
    let (w, h) = (WIN_W as f32, WIN_H as f32);
    let edge = cy - city; // screen y where the city begins; it lies above
    let (k0, k1) = ((city / h) as i32, (d_top / h) as i32);
    for k in k0..=k1 {
        let (top, bottom) = (cy - (k + 1) as f32 * h, (cy - k as f32 * h).min(edge));
        if bottom <= top { continue; }
        // the part of this tile above the city's edge: its top rows
        let src_h = (bottom - top) / h * city_tex.height();
        draw_texture_ex(city_tex, 0.0, top, BLIP_WHITE, DrawTextureParams {
            dest_size: Some(vec2(w, bottom - top)),
            source: Some(macroquad::math::Rect::new(0.0, 0.0, city_tex.width(), src_h)),
            ..Default::default()
        });
    }
    draw_city_edge(blip, edge);
}

/// Where town meets country: a ring road along the city's edge, and on the country side a belt of trees with
/// houses and their gardens strung along it.
fn draw_city_edge(blip: &Blip, edge: f32) {
    if !(-40.0..WIN_H as f32 + 60.0).contains(&edge) { return; }
    let w = WIN_W as f32;
    let h = |k: i32, salt: u32| blip::math::hash(k, 0, salt);
    for k in 0..(w / 14.0) as i32 + 1 {
        let x = k as f32 * 14.0 + h(k, 0xED01) * 8.0;
        if h(k, 0xED02) < 0.45 {
            // a house in its garden, roof lit on the sunny side
            let (gx, gy) = (x - 2.0, edge + 9.0 + h(k, 0xED03) * 10.0);
            blip.fill_rect(gx, gy, 14.0, 14.0, BlipColor::new(0.36, 0.50, 0.26, 1.0));
            blip.fill_rect(gx + 4.0, gy + 4.0, 8.0, 6.0, BlipColor::new(0.12, 0.12, 0.10, 0.5));
            blip.fill_rect(gx + 2.0, gy + 2.0, 8.0, 3.0, BlipColor::new(0.64, 0.34, 0.24, 1.0));
            blip.fill_rect(gx + 2.0, gy + 5.0, 8.0, 3.0, BlipColor::new(0.44, 0.24, 0.17, 1.0));
        } else {
            let (tx, ty, r) = (x, edge + 12.0 + h(k, 0xED04) * 14.0, 4.0 + h(k, 0xED05) * 3.0);
            blip.fill_circle(tx + 2.0, ty + 2.0, r, BlipColor::new(0.08, 0.10, 0.06, 0.45));
            blip.fill_circle(tx, ty, r, BlipColor::new(0.17, 0.30, 0.14, 1.0));
            blip.fill_circle(tx - r * 0.3, ty - r * 0.3, r * 0.55, BlipColor::new(0.26, 0.42, 0.20, 1.0));
        }
    }
    // the ring road, kerbs either side
    blip.fill_rect(0.0, edge - 1.0, w, 8.0, BlipColor::new(0.58, 0.57, 0.53, 1.0));
    blip.fill_rect(0.0, edge, w, 6.0, BlipColor::new(0.25, 0.25, 0.26, 1.0));
    for k in 0..(w / 12.0) as i32 + 1 {
        blip.fill_rect(k as f32 * 12.0, edge + 2.5, 6.0, 1.0, BlipColor::new(0.85, 0.83, 0.75, 0.8));
    }
}

/// The shore, one mesh from the land out: grass down to the dunes, sand dry and wet, the surf washing up it and
/// shallows paling out to sea.
fn draw_shore(cy: f32) {
    if !(-60.0..WIN_H as f32 + 80.0).contains(&cy) { return; }
    const STEP: f32 = 6.0;
    let cols = (WIN_W as f32 / STEP) as u16 + 1;
    let col = |r, g, b, a| BlipColor::new(r, g, b, a);
    let mut vertices = Vec::new();
    for i in 0..cols {
        let x = i as f32 * STEP;
        let tuft = (x * 0.31).sin() * (x * 0.083 + 2.0).sin() * 5.0;
        let wash = (blip::now() * 1.1 + x * 0.015).sin() * 2.5;
        let green = 1.0 + 0.12 * (x * 0.19).sin() * (x * 0.041).cos();
        for (off, c) in [
            (-SHORE_TOP - 20.0, col(0.34 * green, 0.45 * green, 0.21, 0.0)),
            (-SHORE_TOP, col(0.34 * green, 0.45 * green, 0.21, 1.0)),
            (-BEACH - 4.0 + tuft, col(0.38 * green, 0.47 * green, 0.24, 1.0)),
            (-BEACH - 2.0 + tuft, col(0.86, 0.79, 0.60, 1.0)),
            (-5.0, col(0.84, 0.76, 0.56, 1.0)),
            (wash - 2.0, col(0.66, 0.58, 0.42, 1.0)),
            (wash - 0.5, col(0.95, 0.98, 1.0, 0.95)),
            (wash + 2.5, col(0.90, 0.97, 1.0, 0.85)),
            (wash + 6.0, col(0.42, 0.86, 0.86, 0.60)),
            (46.0, col(0.16, 0.60, 0.72, 0.0)),
        ] { vertices.push(macroquad::models::Vertex::new(x, cy + wiggle(x) + off, 0.0, 0.0, 0.0, c)); }
    }
    let rows = vertices.len() as u16 / cols;
    let indices = (0..cols - 1).flat_map(|i| (0..rows - 1).flat_map(move |j| {
        let (a, b) = (i * rows + j, (i + 1) * rows + j);
        [a, b, a + 1, a + 1, b, b + 1]
    })).collect();
    macroquad::models::draw_mesh(&macroquad::models::Mesh { vertices, indices, texture: None });
}

/// Where the batteries stand on the screen, once the coast is in sight.
pub fn guns(g: &Game) -> impl Iterator<Item = (f32, f32)> + '_ {
    let coast = coast_y(g);
    g.batteries.iter().filter_map(move |b| coast.map(|cy| battery_pos(cy, b)))
}

/// Each battery: sandbags round a gun pit, the barrel on the player; a
/// blackened crater once it is knocked out.
fn draw_batteries(blip: &Blip, g: &Game, cy: f32) {
    for b in &g.batteries {
        let (x, y) = battery_pos(cy, b);
        if y < -12.0 || y > WIN_H as f32 + 12.0 { continue; }
        if b.hp <= 0 {
            for (r, dark) in [(15.0, 0.12), (8.0, 0.03)] { blip.fill_soft_circle(x, y, r, BlipColor::new(dark, dark * 0.9, dark * 0.8, 0.9)); }
            continue;
        }
        draw_flak_pit(blip, x, y, &b.gun);
    }
}
