//! Drawing: the sea, boats, islands, clouds and flak, the planes, the boss, the HUD, and the title and end screens.

use super::*;
use blip::with_alpha;

/// The open sea from high up, run past by `scroll` px: deep water, two sheets of ripples drifting across each other so that
/// it is never still, and the sun's glitter on it, with a crest breaking white here and there.
pub(super) fn draw_sea(blip: &Blip, art: &Art, scroll: f32) {
    let (w, h, t) = (WIN_W as f32, WIN_H as f32, blip::now());
    for k in [-1.0f32, 0.0] {
        draw_texture_ex(&art.sea, 0.0, scroll % h + k * h, BLIP_WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    }
    // (how wide a sheet's picture lies on the water, its own drift, and how strong it is)
    for (wide, dx, dy, a) in [(230.0f32, 4.0f32, 6.0f32, 0.7), (390.0, -5.0, -3.0, 0.6)] {
        let at = |v: f32| (v / wide).rem_euclid(1.0) * art.ripples.width();
        let k = art.ripples.width() / wide;
        let source = macroquad::math::Rect::new(at(dx * t), at(-scroll - dy * t), w * k, h * k);
        draw_texture_ex(&art.ripples, 0.0, 0.0, with_alpha(BLIP_WHITE, a), DrawTextureParams { dest_size: Some(vec2(w, h)), source: Some(source), ..Default::default() });
    }
    let (sx, sy) = (w * 0.3, h * 0.34);
    blip.fill_soft_circle(sx, sy, 270.0, BlipColor::new(1.0, 0.96, 0.84, 0.20));
    const RUN: f32 = 600.0;
    for i in 0..54 {
        let of = |n: i32| blip::math::hash(i, n, 0x6117);
        let run = of(0) * RUN + scroll;
        let (x, y) = (of(9 + (run / RUN) as i32) * w, run % RUN - 30.0);
        let sun = (1.0 - (x - sx).hypot(y - sy) / 230.0).max(0.0);
        let lit = (t * (0.8 + of(1)) + of(2) * std::f32::consts::TAU).sin().max(0.0).powi(3) * (0.4 + 0.6 * sun.sqrt());
        let half = 1.0 + 3.0 * of(3) * (1.0 - sun);
        blip.draw_line_ex(x - half, y, x + half * 0.4, y + 2.0 + half * 1.6, 1.0, BlipColor::new(0.94, 0.98, 1.0, lit));
    }
}

/// A billow of smoke, spray or fire: the one soft picture, `r` px across its half, turned a little its own way.
fn billow(art: &Art, x: f32, y: f32, r: f32, col: BlipColor) {
    let turn = 0.5 * (x * 12.9).sin();
    draw_texture_ex(&art.billow, x - r, y - r, col, DrawTextureParams { dest_size: Some(vec2(2.0 * r, 2.0 * r)), rotation: turn, ..Default::default() });
}

/// Vapour off a wingtip at (`x`, `y`): a streak thinning out along (`dx`, `dy`).
fn vapour(blip: &Blip, (x, y): (f32, f32), (dx, dy): (f32, f32), alpha: f32) {
    const N: i32 = 5;
    for k in 0..N {
        let (a, b) = (k as f32 / N as f32, (k + 1) as f32 / N as f32);
        blip.draw_line_ex(x + dx * a, y + dy * a, x + dx * b, y + dy * b, 1.6 - a, BlipColor::new(1.0, 1.0, 1.0, alpha * (1.0 - a)));
    }
}

pub(super) fn draw_boats(blip: &Blip, g: &Game, art: &Art) {
    for b in pool_iter(&g.boats) {
        // It rides the swell: a slow bob, and a roll that follows it.
        let bob = (g.sea_scroll * 0.05 + b.bob_phase).sin();
        let chop = (g.sea_scroll * 0.13 + b.bob_phase * 1.7).sin();
        let y_off = bob * 1.8 + chop * 0.6;
        let roll = bob * 0.11 + b.vx.signum() * 0.05;

        // White water astern, and the bow wave spreading in a V.
        let dir = if b.vx < 0.0 { -1.0 } else { 1.0 };
        let cy = b.y + BOAT_H as f32 / 2.0 + y_off;
        let stern_x = b.x + if dir > 0.0 { 0.0 } else { BOAT_W as f32 };
        let bow_x = b.x + if dir > 0.0 { BOAT_W as f32 } else { 0.0 };
        for k in 0..9 {
            let t = k as f32 / 9.0;
            billow(art, stern_x - dir * (2.0 + t * 62.0), cy, 4.0 + 5.0 * t, BlipColor::new(0.86, 0.94, 0.97, 0.6 * (1.0 - t)));
        }
        for side in [-1.0f32, 1.0] { vapour(blip, (bow_x, cy), (-dir * 84.0, side * 26.0), 0.55); }

        draw_texture_ex(&art.boat, b.x, b.y + y_off, BLIP_WHITE, DrawTextureParams {
            dest_size: Some(vec2(BOAT_W as f32, BOAT_H as f32)),
            flip_x: b.vx < 0.0,
            rotation: roll,
            ..Default::default()
        });
    }
}

/// Clouds below the planes, their shadows on the water a little off to the lower right. One over an island or a battery
/// thins out: the guns are always in sight.
pub(super) fn draw_clouds(g: &Game, art: &Art) {
    let island = |i: &Island| { let (w, h) = ISLAND_SIZES[i.size as usize]; (i.x + w as f32 / 2.0, i.y + h as f32 / 2.0) };
    let guns: Vec<(f32, f32)> = pool_iter(&g.islands).map(island).chain(land::guns(g)).collect();
    for (dx, dy, col) in [(PLANE_SHADOW_DX, PLANE_SHADOW_DY, BlipColor::new(0.0, 0.05, 0.14, 0.42)), (0.0, 0.0, BLIP_WHITE)] {
        for (k, c) in g.clouds.iter().enumerate() {
            let size = vec2(c.wide, c.wide * 0.73);
            let off = guns.iter().map(|(x, y)| ((x - c.x) / size.x).hypot((y - c.y) / size.y)).fold(f32::INFINITY, f32::min);
            let col = with_alpha(col, col.a * ((off - 0.25) * 3.0).clamp(0.35, 1.0));
            draw_texture_ex(&art.clouds[k % 3], c.x - size.x / 2.0 + dx, c.y - size.y / 2.0 + dy, col, DrawTextureParams { dest_size: Some(size), ..Default::default() });
        }
    }
}

/// Islands, part of the sea/sky scenery layer (drawn after the clouds, before
/// the aerial combat) — plus a slim HP bar, same idiom as the boss's, once
/// one has taken a hit.
pub(super) fn draw_islands(blip: &Blip, g: &Game, art: &Art) {
    for isl in pool_iter(&g.islands) {
        let (w, h) = ISLAND_SIZES[isl.size as usize];
        // The reef: turquoise shallows paling toward the shore, the swell washing in and out over them.
        let swell = 0.02 * (blip::now() * 1.3).sin();
        for (reach, col) in [(1.62, BlipColor::new(0.16, 0.60, 0.72, 0.55)), (1.34, BlipColor::new(0.42, 0.90, 0.88, 0.60))] {
            let size = vec2(w as f32, h as f32) * (reach + swell);
            draw_texture_ex(&art.billow, isl.x + (w as f32 - size.x) / 2.0, isl.y + (h as f32 - size.y) / 2.0, col, DrawTextureParams { dest_size: Some(size), ..Default::default() });
        }
        blip.draw_texture(&art.islands[isl.size as usize], isl.x, isl.y, w as f32, h as f32);
        for k in 0..FLAK_GUNS[isl.size as usize].len() {
            if isl.armed() { draw_flak_gun(blip, isl, k); } else { let (x, y) = flak_gun_pos(isl, k); draw_crater(blip, x, y); }
        }
        let max_hp = ISLAND_HP[isl.size as usize];
        if isl.armed() && isl.hp < max_hp {
            let frac = (isl.hp as f32 / max_hp as f32).clamp(0.0, 1.0);
            blip.draw_rect(isl.x, isl.y - 6.0, w as f32, 3.0, BLIP_GRAY);
            blip.fill_rect(isl.x, isl.y - 6.0, w as f32 * frac, 3.0, BLIP_RED);
        }
    }
}

/// What is left of a gun: a blackened crater.
pub(super) fn draw_crater(blip: &Blip, x: f32, y: f32) {
    for (r, dark) in [(17.0, 0.12), (9.0, 0.03)] { blip.fill_soft_circle(x, y, r, BlipColor::new(dark, dark * 0.9, dark * 0.8, 0.9)); }
}

/// A flak emplacement on an island.
pub(super) fn draw_flak_gun(blip: &Blip, isl: &Island, k: usize) {
    let (x, y) = flak_gun_pos(isl, k);
    draw_flak_pit(blip, x, y, &isl.guns[k]);
}

/// A heavy flak cannon in its pit at (`x`, `y`), wherever it stands: a ring of sandbags, the gun on its five-legged
/// mount, the crew round it, and the long barrel on the player. It leaps back as it fires, in a flash and brown smoke.
pub(super) fn draw_flak_pit(blip: &Blip, x: f32, y: f32, gun: &FlakGun) {
    use std::f32::consts::TAU;
    let steel = |k: f32| BlipColor::new(0.27 * k, 0.30 * k, 0.27 * k, 1.0);
    blip.fill_circle(x + 1.5, y + 2.0, 13.0, BlipColor::new(0.0, 0.0, 0.0, 0.28));
    for (r, lit) in [(11.5, 0.50), (10.5, 0.64)] {
        for b in 0..16 {
            let a = (b as f32 + if r > 11.0 { 0.5 } else { 0.0 }) / 16.0 * TAU;
            let k = lit * if (a.cos() + a.sin()) < 0.0 { 1.12 } else { 0.92 };
            blip.fill_circle(x + a.cos() * r, y + a.sin() * r, 2.2, BlipColor::new(k, k * 0.88, k * 0.62, 1.0));
        }
    }
    blip.fill_circle(x, y, 9.0, BlipColor::new(0.30, 0.25, 0.18, 1.0));
    for leg in 0..5 {
        let (s, c) = (leg as f32 / 5.0 * TAU).sin_cos();
        blip.draw_line_ex(x, y, x + s * 7.5, y + c * 7.5, 1.4, steel(0.6));
    }
    let (s, c) = gun.angle.sin_cos();
    for (along, aside) in [(-5.5, 3.5), (-6.5, -2.5), (-1.0, 6.0)] {
        let (cx, cy) = (x + s * along + c * aside, y + c * along - s * aside);
        blip.fill_circle(cx, cy, 1.7, BlipColor::new(0.50, 0.45, 0.28, 1.0));
        blip.fill_circle(cx - 0.3, cy - 0.3, 0.9, BlipColor::new(0.72, 0.60, 0.42, 1.0));
    }
    // the barrel runs back in its cradle and out again
    let fired = (gun.flash / FLAK_RECOIL).clamp(0.0, 1.0);
    let back = 5.0 * fired * fired;
    let at = |d: f32| (x + s * d, y + c * d);
    let ((bx, by), (mx, my), (tx, ty)) = (at(-5.0 - back), at(FLAK_BARREL * 0.45 - back), at(FLAK_BARREL - back));
    blip.draw_line_ex(bx + 1.5, by + 2.0, tx + 1.5, ty + 2.0, 2.4, BlipColor::new(0.0, 0.0, 0.0, 0.35));
    blip.fill_circle(x, y, 4.0, steel(0.75));
    blip.draw_line_ex(bx, by, mx, my, 4.4, steel(0.55));
    blip.draw_line_ex(mx, my, tx, ty, 2.8, steel(0.55));
    blip.draw_line_ex(bx - 0.5, by - 0.5, tx - 0.5, ty - 0.5, 1.2, steel(1.35));
    if fired > 0.0 {
        let (sx, sy) = at(FLAK_BARREL + 4.0 + 7.0 * (1.0 - fired));
        blip.fill_soft_circle(sx, sy, 9.0 + 9.0 * (1.0 - fired), BlipColor::new(0.62, 0.42, 0.26, 0.75 * fired));
    }
    if fired > 0.75 {
        let (fx, fy) = at(FLAK_BARREL + 9.0);
        blip.draw_line_ex(tx, ty, fx, fy, 4.0, BlipColor::new(1.0, 0.78, 0.35, 1.0));
        blip.fill_glow_circle(tx + s * 3.0, ty + c * 3.0, 4.5, BlipColor::new(1.0, 0.85, 0.5, 1.0));
    }
}

/// Flak bursts: a bright flash in a hard black puff, as wide as it can hurt, while it can; then a soft grey cloud that
/// drifts back and fades. The puffs billow out round the middle, each lit from the sun's side.
pub(super) fn draw_flak_bursts(blip: &Blip, g: &Game, art: &Art) {
    for b in pool_iter(&g.flak_bursts) {
        if b.t < FLAK_LETHAL {
            let k = b.t / FLAK_LETHAL;
            let r = FLAK_BURST_R * (0.45 + 0.55 * k);
            for lit in [false, true] {
                for n in 0..8 {
                    let a = n as f32 / 8.0 * std::f32::consts::TAU + b.x;
                    let wide = r * (0.3 + 0.1 * (n % 3) as f32);
                    let (x, y) = (b.x + a.cos() * (r - wide), b.y + a.sin() * (r - wide));
                    if lit { blip.fill_circle(x - wide * 0.2, y - wide * 0.3, wide * 0.62, BlipColor::new(0.24, 0.22, 0.21, 0.9)); }
                    else { blip.fill_circle(x, y, wide, BlipColor::new(0.09, 0.08, 0.08, 1.0)); }
                }
            }
            blip.fill_circle(b.x, b.y, r * 0.55, BlipColor::new(0.09, 0.08, 0.08, 1.0));
            blip.fill_soft_circle(b.x, b.y, r * 1.3 * (1.0 - k), BlipColor::new(1.0, 0.62, 0.25, 1.0));
        } else {
            let k = (b.t - FLAK_LETHAL) / FLAK_SMOKE;
            // ragged: a few dark puffs parting, one trailing below
            for (n, (dx, dy, r)) in [(-0.35, -0.2, 0.62), (0.4, -0.35, 0.5), (0.15, 0.3, 0.68), (-0.1, 0.95, 0.36)].into_iter().enumerate() {
                let (wide, dark) = (FLAK_BURST_R * (1.0 + 0.5 * k), 0.10 + 0.05 * n as f32);
                let flip = if (b.x as i32) % 2 == 0 { 1.0 } else { -1.0 };
                billow(art, b.x + dx * flip * wide, b.y + dy * wide, r * wide * 1.3, BlipColor::new(dark, dark, dark * 1.05, 0.9 * (1.0 - k)));
            }
        }
    }
}

/// A tracer with its nose at (`x`, `y`): a burning streak `len` long along its flight, white-hot in front and fading to
/// `glow` behind, in a haze of its own light.
pub(super) fn draw_tracer(blip: &Blip, (x, y): (f32, f32), (vx, vy): (f32, f32), len: f32, wid: f32, glow: BlipColor) {
    let v = vx.hypot(vy).max(1.0);
    let at = |d: f32| (x - vx / v * d * len, y - vy / v * d * len);
    let part = |from: f32, to: f32, wid: f32, col: BlipColor| {
        let ((ax, ay), (bx, by)) = (at(from), at(to));
        blip.draw_line_ex(ax, ay, bx, by, wid, col);
    };
    part(0.0, 0.7, wid * 2.8, with_alpha(glow, 0.25));
    part(0.6, 1.0, wid * 0.6, with_alpha(glow, 0.45));
    part(0.3, 0.7, wid * 0.9, with_alpha(glow, 0.85));
    part(0.0, 0.4, wid * 1.3, glow);
    part(0.0, 0.32, wid * 0.7, BlipColor::new(1.0, 0.95, 0.72, 1.0));
}

/// Vapour off both wingtips of a player's plane whose box is at (`x`, `y`), streaming straight back.
fn wingtips(blip: &Blip, (x, y): (f32, f32), long: f32, alpha: f32) {
    for side in [-1.0f32, 1.0] { vapour(blip, (x + PLAYER_W as f32 * (0.5 + 0.47 * side), y + PLAYER_H as f32 * 0.42), (0.0, long), alpha); }
}

/// How far the player's plane rolls (radians) for its `bank` (0.30 at full slide), and how much of the bank yaws its
/// nose into the turn.
const PLAYER_ROLL: f32 = 1.0 / 0.30;
const PLAYER_YAW: f32 = 0.55;

/// A player plane (the lead or the wingman), its middle at (`x`, `y`), `scale` times its size, at its slide's `bank`:
/// rolled into the turn, nose yawed a little after it; the wingtips pull streaks in a hard roll.
pub(super) fn draw_rolled(blip: &Blip, plane: &Airframe, (x, y): (f32, f32), scale: f32, bank: f32, tint: BlipColor) {
    let att = rolled(bank);
    // the wingtip vortices of a hard roll: the tips trace short white streaks behind
    let hard = (att.roll.abs() - 0.55) / 0.45;
    if hard > 0.0 {
        for side in [-1.0f32, 1.0] {
            let tip = (x + side * PLAYER_W as f32 * scale * 0.48 * att.roll.cos(), y - PLAYER_H as f32 * scale * 0.08);
            vapour(blip, tip, (-bank * 34.0, 34.0), 0.5 * hard.min(1.0));
        }
    }
    plane.draw(blip, x, y, scale, att, tint);
}

fn rolled(bank: f32) -> Attitude { Attitude::up(bank * PLAYER_YAW, (bank * PLAYER_ROLL).clamp(-1.1, 1.1)) }

/// The shadow of a player plane at (`x`, `y`), `high` 1 at the fight's height and 0 on the ground.
pub(super) fn draw_rolled_shadow(plane: &Airframe, (x, y): (f32, f32), scale: f32, bank: f32, high: f32) {
    plane.shadow(x + 1.5 + (PLANE_SHADOW_DX - 1.5) * high, y + 2.0 + (PLANE_SHADOW_DY - 2.0) * high, scale, rolled(bank), PLANE_SHADOW);
}

/// The duel ace marked out: a red ring round its cowling, its name over it, and a bar of the hits it still takes.
fn draw_duel_ace(blip: &Blip, g: &Game, e: &Enemy) {
    let (cx, cy) = (e.x + ENEMY_W as f32 / 2.0, e.y + ENEMY_H as f32 / 2.0);
    let (fx, fy) = (e.heading.sin(), e.heading.cos());
    blip.fill_circle(cx + fx * ENEMY_H as f32 * 0.36, cy + fy * ENEMY_H as f32 * 0.36, 3.2, BlipColor::new(0.85, 0.1, 0.1, 0.9));
    let name = ace_name(g.sess.level);
    let w = blip::text_width(name, 2.0);
    blip.draw_text(name, (cx - w / 2.0).clamp(2.0, WIN_W as f32 - w - 2.0), e.y - 24.0, 2.0, BLIP_CREAM);
    // the tier may have changed since it came in: never more than full
    let full = duel_full_hp(g.weapon_level).max(e.hp) as f32;
    let k = (e.hp as f32 / full).clamp(0.0, 1.0);
    blip.fill_rect(cx - 16.0, e.y - 7.0, 32.0, 3.0, BlipColor::new(0.0, 0.0, 0.0, 0.6));
    blip.fill_rect(cx - 16.0, e.y - 7.0, 32.0 * k, 3.0, BLIP_RED);
}

/// An enemy pulling hard (banked past 50 degrees) draws vapour off its wingtips, trailing back along its path.
fn draw_vortices(blip: &Blip, e: &Enemy) {
    let hard = (e.bank.abs() - 0.85) / 0.3;
    if hard <= 0.0 { return; }
    let (fx, fy) = (e.heading.sin(), e.heading.cos());
    let (cx, cy) = (e.x + ENEMY_W as f32 / 2.0, e.y + ENEMY_H as f32 / 2.0);
    let half = ENEMY_W as f32 * 0.48 * (0.55 + 0.45 * e.bank.cos());
    for side in [-1.0f32, 1.0] {
        vapour(blip, (cx + fy * side * half, cy - fx * side * half), (-fx * 34.0, -fy * 34.0), 0.5 * hard.min(1.0));
    }
}

fn draw_enemy(blip: &Blip, planes: &[Airframe; 2], e: &Enemy) {
    draw_vortices(blip, e);
    let (x, y) = e.centre();
    planes[e.kind as usize].draw(blip, x, y, 1.0, Attitude::heading(e.heading, e.lean(), 0.0), BLIP_WHITE);
    if e.burst > 0 && e.burst_t > 0.03 {
        let (fx, fy) = (e.heading.sin(), e.heading.cos());
        for side in [-15.0f32, 15.0] {
            blip.fill_glow_circle(x - fy * side + fx * 15.0, y + fx * side + fy * 15.0, 3.0, BlipColor::new(1.0, 0.8, 0.4, 1.0));
        }
    }
}

fn draw_enemy_shadow(planes: &[Airframe; 2], e: &Enemy) {
    let (x, y) = e.centre();
    planes[e.kind as usize].shadow(x + PLANE_SHADOW_DX, y + PLANE_SHADOW_DY, 1.0, Attitude::heading(e.heading, e.lean(), 0.0), PLANE_SHADOW);
}

/// How big a plane is on the deck, against one at the fight's height.
const PARKED: f32 = 0.62;

pub(super) fn draw_launch(blip: &Blip, g: &Game, art: &Art) {
    let Art { player, carrier: carrier_tex, farm, city, .. } = art;
    draw_sea(blip, art, g.sea_scroll);
    land::draw_land(blip, g, farm, city);
    draw_boats(blip, g, art);
    let t = g.launch_t;
    let cs = g.carrier_scale;
    let (cw, ch) = (CARRIER_W as f32 * cs, CARRIER_H as f32 * cs);
    let cx0 = WIN_W as f32 / 2.0 - CARRIER_DECK_X * cs;
    let top = g.ship_y;
    // wake: the bow wave peeling off both sides, a churned band astern
    let bow = (WIN_W as f32 / 2.0, top + 2.0 * cs);
    for side in [-1.0f32, 1.0] {
        for k in 0..14 {
            let f = k as f32 / 13.0;
            let (x, y) = (bow.0 + side * (8.0 + f * 70.0) * cs, bow.1 + f * 150.0 * cs);
            billow(art, x, y, (4.0 + f * 9.0) * cs, BlipColor::new(0.9, 0.95, 1.0, 0.7 * (1.0 - f)));
        }
    }
    let stern = top + ch - 10.0 * cs;
    for k in 0..26 {
        let f = k as f32 / 25.0;
        let jitter = ((k as f32 * 12.9898 + g.sea_scroll * 0.07).sin() * 43758.5).fract() - 0.5;
        let (x, y) = (WIN_W as f32 / 2.0 + jitter * (40.0 + f * 90.0) * cs, stern + f * 220.0 * cs);
        billow(art, x, y, (10.0 + f * 16.0) * cs, BlipColor::new(0.88, 0.94, 1.0, 0.6 * (1.0 - f)));
    }
    blip.draw_texture(carrier_tex, cx0, top, cw, ch);
    // planes parked aft, waiting their turn
    for (k, dx) in [-32.0f32, 32.0, -32.0, 32.0].into_iter().enumerate() {
        let at = (cx0 + (CARRIER_DECK_X + dx) * cs, top + (CARRIER_H as f32 - 112.0 + 48.0 * (k / 2) as f32) * cs);
        draw_rolled_shadow(player, at, PARKED * cs, 0.0, 0.0);
        draw_rolled(blip, player, at, PARKED * cs, 0.0, BLIP_WHITE);
    }
    draw_catapult(blip, g, cx0, top);

    // deck crew: the launch officer beside the plane, handlers aft
    let deck = |dx: f32, dy: f32| (cx0 + (CARRIER_DECK_X + dx) * cs, top + dy * cs);
    let crew = |x: f32, y: f32, shirt: BlipColor, low: bool| {
        let s = 1.5 * cs * if low { 0.8 } else { 1.0 };
        blip.fill_circle(x + 1.5 * s, y + 2.0 * s, 3.2 * s, BlipColor::new(0.0, 0.0, 0.0, 0.3));
        blip.fill_circle(x, y, 3.0 * s, shirt);
        blip.fill_circle(x, y - 0.6 * s, 1.6 * s, BlipColor::new(0.86, 0.68, 0.52, 1.0));
    };
    let spot_y = CARRIER_BOW + LAUNCH_DECK_POS * CARRIER_DECK_LEN;
    let yellow = BlipColor::new(0.95, 0.8, 0.2, 1.0);
    let blue = BlipColor::new(0.2, 0.35, 0.75, 1.0);
    let (ox, oy) = deck(-44.0, spot_y - 58.0);
    crew(ox, oy, yellow, t > LAUNCH_SIGNAL_END);
    // the flag: wound round overhead to rev up, held high, then down the deck
    let (fa, flen) = if t < LAUNCH_START_END { (t * 9.0, 9.0) } else if t < LAUNCH_SIGNAL_END { (-1.57, 11.0) } else { (-0.4, 10.0) };
    let (fx, fy) = (ox + fa.cos() * flen * cs, oy + fa.sin() * flen * cs);
    blip.draw_line_ex(ox, oy, fx, fy, 1.2 * cs, BlipColor::new(0.3, 0.25, 0.2, 1.0));
    blip.fill_rect(fx - 2.5 * cs, fy - 2.0 * cs, 5.0 * cs, 4.0 * cs, BlipColor::new(0.95, 0.2, 0.2, 1.0));
    for (dx, dy) in [(-60.0, spot_y + 70.0), (58.0, spot_y + 52.0)] {
        let (x, y) = deck(dx, dy);
        crew(x, y, blue, false);
    }

    // clouds only once there is height under the plane
    if g.launch_climb > 0.05 { draw_clouds(g, art); }

    // the plane: its shadow under it on the deck, falling behind as it climbs
    let climb = g.launch_climb;
    // seen from above, the plane grows as it climbs toward the camera
    // off the catapult it sinks a little toward the water before it climbs away
    let sink = if t > LAUNCH_ROLL_END { 0.06 * (std::f32::consts::PI * ((t - LAUNCH_ROLL_END) / 0.9).min(1.0)).sin() } else { 0.0 };
    let scale = PARKED + (1.0 - PARKED) * climb - sink;
    let pw = PLAYER_W as f32 * scale;
    let ph = PLAYER_H as f32 * scale;
    // straining against the hold-back at full power: a shudder
    let judder = if t > LAUNCH_START_END && t < LAUNCH_SIGNAL_END { 0.6 } else { 0.0 };
    let px = g.player_x + (PLAYER_W as f32 - pw) / 2.0 + (t * 71.0).sin() * judder;
    let py = g.player_y + (PLAYER_H as f32 - ph) / 2.0 + (t * 53.0).cos() * judder;
    let at = (px + pw / 2.0, py + ph / 2.0);
    draw_rolled_shadow(player, at, scale, g.player_bank, climb);
    draw_rolled(blip, player, at, scale, g.player_bank, BLIP_WHITE);
    // exhaust flames flickering from the stacks at full power
    if t > LAUNCH_START_END - 0.4 && t < LAUNCH_ROLL_END + 1.0 {
        let (cx, sy) = (px + pw / 2.0, py + ph * 0.32);
        for (k, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let f = 0.6 + 0.4 * (t * 47.0 + k as f32 * 2.1).sin().abs();
            blip.fill_glow_circle(cx + side * 5.0 * scale, sy, 2.2 * scale * f, BlipColor::new(1.0, 0.55, 0.15, 0.8));
            blip.fill_circle(cx + side * 5.0 * scale, sy, 0.9 * scale * f, BlipColor::new(0.75, 0.85, 1.0, 0.9));
        }
    }
    draw_wingman(blip, g, player, scale, climb);
    for p in pool_iter(&g.puffs) {
        let a = p.ttl / p.max_ttl;
        billow(art, p.x, p.y, p.r * 1.35, BlipColor::new(0.92, 0.94, 0.96, 0.8 * a));
    }
}

/// The fight: the sea, land, boats, islands and clouds, pickups, the planes and the boss, every round in the air,
/// and wrecks.
pub(super) fn draw_play(blip: &Blip, g: &Game, art: &Art) {
    let Art {
        player, enemies, bosses, powerup: pow_tex, health: health_tex,
        farm, city, ..
    } = art;
    draw_sea(blip, art, g.sea_scroll);
    land::draw_land(blip, g, farm, city);
    draw_boats(blip, g, art);
    draw_islands(blip, g, art);
    draw_splashes(g, art);
    draw_clouds(g, art);

    // Tinted by the tier it's about to grant, so the colour is a readable
    // preview of what catching it does — and it brightens as you approach
    // the max tier.
    let next_tier_color = weapon_tier_color((g.weapon_level + 1).min(MAX_WEAPON_LEVEL));
    for p in pool_iter(&g.powerups) {
        blip.draw_texture_tinted(pow_tex, p.x, p.y, POW_W, POW_H, next_tier_color);
    }
    for h in pool_iter(&g.health_pickups) {
        blip.draw_texture(health_tex, h.x, h.y, HEALTH_W, HEALTH_H);
    }
    for r in pool_iter(&g.rafts) { draw_raft(blip, r.x, r.y); }
    for c in pool_iter(&g.crates) { draw_crate(blip, c.x, c.y); }
    if let Some((x, y)) = g.medal { draw_medal(blip, x, y); }

    // Shadows first (a separate pass, not interleaved with the sprites) so a
    // low enemy's shadow never draws over another plane sitting behind it.
    for e in pool_iter(&g.enemies) {
        draw_enemy_shadow(enemies, e);
    }
    if g.boss.active {
        let (bw, bh) = boss_size(g.boss.tier);
        bosses[g.boss.tier].shadow(g.boss.x + bw / 2.0 + PLANE_SHADOW_DX, g.boss.y + bh / 2.0 + PLANE_SHADOW_DY, 1.0, boss_attitude(g), PLANE_SHADOW);
    }
    if g.state == State::Play && !g.respawn_grace.active() && g.stall_fall == 0.0 {
        draw_rolled_shadow(player, (g.player_x + PLAYER_W as f32 / 2.0, g.player_y + PLAYER_H as f32 / 2.0), 1.0, g.player_bank, 1.0);
    }

    // Planes going down: smoke under them, the burning plane shrinking
    // toward the sea with its shadow closing in, fire on top.
    for p in pool_iter(&g.puffs) {
        if p.fire || p.top { continue; }
        let a = p.ttl / p.max_ttl;
        billow(art, p.x, p.y, p.r * 1.35, BlipColor::new(0.20, 0.19, 0.18, 0.75 * a));
    }
    for w in pool_iter(&g.wrecks) {
        let k = w.t / w.dur;
        // falling faster and faster: the sea comes up slowly, then all at once
        let s = 1.0 - 0.55 * k.powf(1.6);
        let (x, y) = (w.x + ENEMY_W as f32 / 2.0, w.y + ENEMY_H as f32 / 2.0);
        let (plane, att) = (&enemies[w.kind as usize], Attitude::heading(w.heading, w.roll, w.pitch));
        plane.shadow(x + PLANE_SHADOW_DX * (1.0 - k), y + PLANE_SHADOW_DY * (1.0 - k), s, att, PLANE_SHADOW);
        let burn = 1.0 - 0.6 * k;
        plane.draw(blip, x, y, s, att, BlipColor::new(burn, burn * 0.85, burn * 0.75, 1.0));
    }
    for p in pool_iter(&g.puffs) {
        if !p.fire || p.top { continue; }
        let a = p.ttl / p.max_ttl;
        billow(art, p.x, p.y, p.r * 1.35, BlipColor::new(1.0, 0.45 + 0.4 * a, 0.1, a));
        blip.fill_circle(p.x, p.y, p.r * 0.5, BlipColor::new(1.0, 0.95, 0.6, a));
    }

    for d in pool_iter(&g.debris) {
        let a = (d.ttl / 0.5).min(1.0);
        let (s, c) = d.rot.sin_cos();
        blip.draw_line_ex(d.x - c * d.size, d.y - s * d.size, d.x + c * d.size, d.y + s * d.size, 2.2,
            BlipColor::new(0.22, 0.22, 0.2, a));
    }
    for e in pool_iter(&g.enemies) {
        draw_enemy(blip, enemies, e);
    }

    if g.boss.active {
        let (bw, bh) = boss_size(g.boss.tier);
        let frac = (g.boss.hp as f32 / g.boss.max_hp as f32).clamp(0.0, 1.0);
        // The final boss flashes white-hot once enraged (below half health) —
        // a plain colour tint on the same sprite, no extra art needed.
        let enraged = g.boss.tier == BOSS_SPECS.len() - 1 && frac <= 0.5;
        let tint = if enraged && blip::blink_at(g.boss.t, 8.0) {
            BlipColor::new(1.6, 1.4, 1.2, 1.0)
        } else {
            BlipColor::new(1.0, 1.0, 1.0, 1.0)
        };
        bosses[g.boss.tier].draw(blip, g.boss.x + bw / 2.0, g.boss.y + bh / 2.0, 1.0, boss_attitude(g), tint);
        for k in 0..g.boss.n_turrets {
            draw_turret(blip, g, k);
        }
        for i in 0..g.boss.n_lasers {
            draw_laser(blip, g, i);
        }
        blip.draw_rect(g.boss.x, g.boss.y - 8.0, bw, 4.0, BLIP_GRAY);
        blip.fill_rect(g.boss.x, g.boss.y - 8.0, bw * frac, 4.0, BLIP_RED);
    }

    // The player's rounds: every third a tracer, the rest a grey flicker between them.
    draw_flak_bursts(blip, g, art);
    for (i, b) in g.bullets.iter().enumerate().filter(|(_, b)| b.active) {
        if i % 3 == 0 {
            draw_tracer(blip, (b.x, b.y), (b.vx, -b.vy), 20.0 + 2.0 * b.r, b.r * 0.9, BlipColor::new(1.0, 0.62, 0.16, 1.0));
        } else {
            let v = b.vx.hypot(b.vy);
            blip.draw_line_ex(b.x, b.y, b.x - b.vx / v * 11.0, b.y + b.vy / v * 11.0, b.r * 0.55, BlipColor::new(0.95, 0.92, 0.82, 0.55));
        }
    }
    // Spent brass, tumbling off the wings.
    for c in pool_iter(&g.casings) {
        let a = (c.ttl / 0.45).clamp(0.0, 1.0);
        let (s, co) = c.rot.sin_cos();
        blip.draw_line_ex(c.x - co * 2.2, c.y - s * 2.2, c.x + co * 2.2, c.y + s * 2.2, 1.8,
            BlipColor::new(0.86, 0.66, 0.26, a));
    }
    // Muzzle flash at each gun for a frame or three after a burst.
    if g.muzzle_t > 0.0 && g.state == State::Play {
        let (n, fan, r) = weapon_guns(g.weapon_level);
        let cx = g.player_x + PLAYER_W as f32 / 2.0;
        let a = g.muzzle_t / 0.05;
        for i in 0..n {
            let dx = if n > 1 { (i as f32 / (n - 1) as f32 - 0.5) * fan } else { 0.0 };
            blip.fill_glow_circle(cx + dx, g.player_y + 2.0, r * 1.6 * a + 1.0,
                BlipColor::new(1.0, 0.85, 0.45, a));
        }
    }

    if g.state == State::Play && g.stall_fall > 0.0 {
        // Spinning down to the sea, its shadow closing in.
        let k = g.stall_fall / STALL_FALL;
        let s = 1.0 - 0.5 * k;
        let (x, y) = (g.player_x + PLAYER_W as f32 / 2.0, g.player_y + PLAYER_H as f32 / 2.0);
        let att = Attitude { pitch: 0.7 * k, ..Attitude::up(g.player_bank, 0.6 * (g.player_bank * 0.5).sin()) };
        player.shadow(x + PLANE_SHADOW_DX * (1.0 - k), y + PLANE_SHADOW_DY * (1.0 - k), s, att, PLANE_SHADOW);
        let d = 1.0 - 0.5 * k;
        player.draw(blip, x, y, s, att, BlipColor::new(d, d, d, 1.0));
    } else if g.state == State::Play {
        // Blink the plane while the post-respawn grace period is active.
        let blink = g.respawn_grace.active() && g.respawn_grace.blink(12.0);
        if !blink {
            // near a stall the airframe buffets
            let shake = if g.airspeed < STALL_WARN { 2.5 * (1.0 - g.airspeed / STALL_WARN) } else { 0.0 };
            let tt = blip::now();
            let (bx, by) = ((tt * 57.0).sin() * shake, (tt * 43.0).cos() * shake);
            // at full throttle, vapour streams off the wingtips
            if g.airspeed > 1.15 {
                let a = ((g.airspeed - 1.15) / (AIRSPEED_MAX - 1.15)).min(1.0) * 0.5;
                wingtips(blip, (g.player_x, g.player_y), 46.0, a);
            }
            // Slow flight is a glide, not a reverse: the camera overtakes a
            // plane riding the wind, wings rocking, engine idling.
            let gl = glide(g);
            let sway = (tt * 1.7).sin() * 0.07 * gl;
            let by = by + (tt * 1.3).sin() * 1.5 * gl;
            draw_rolled(blip, player, (g.player_x + bx + PLAYER_W as f32 / 2.0, g.player_y + by + PLAYER_H as f32 / 2.0), 1.0, g.player_bank + sway, BLIP_WHITE);
            draw_idle_prop(blip, g, g.player_x + bx, g.player_y + by, (g.player_bank + sway) * PLAYER_YAW, gl);
        }
        // the player's own smoke and flames, over the airframe
        for p in pool_iter(&g.puffs) {
            if blink || !p.top || p.fire { continue; }
            let a = p.ttl / p.max_ttl;
            billow(art, p.x, p.y, p.r * 1.35, BlipColor::new(0.20, 0.19, 0.18, 0.6 * a));
        }
        for p in pool_iter(&g.puffs) {
            if blink || !p.top || !p.fire { continue; }
            let a = p.ttl / p.max_ttl;
            billow(art, p.x, p.y, p.r * 1.35, BlipColor::new(1.0, 0.4 + 0.4 * a, 0.08, a));
            blip.fill_circle(p.x, p.y, p.r * 0.5, BlipColor::new(1.0, 0.95, 0.6, a));
        }
    }

    draw_wingman(blip, g, player, 1.0, 1.0);
    draw_formation(blip, g);
    for e in pool_iter(&g.explosions) {
        let k = (e.ttl / e.max_ttl).clamp(0.0, 1.0);
        if e.color.r > 0.9 && e.color.g < 0.8 { draw_fireball(blip, art, e); continue; }
        // a flash of light (a pickup's): a glare that fades and a ring running out of it
        let r = 14.0 * e.scale;
        blip.fill_soft_circle(e.x, e.y, r * 2.4, with_alpha(e.color, k));
        blip.fill_soft_circle(e.x, e.y, r * (0.5 + k), with_alpha(BLIP_WHITE, k * k));
        blip.draw_circle(e.x, e.y, r * (0.5 + 1.9 * (1.0 - k)), 1.5, with_alpha(e.color, k * 0.8));
    }
}

/// What stays sharp and still over the flight: the enemy's rounds, every word, the HUD and the calls.
pub(super) fn draw_over(blip: &Blip, g: &Game) {
    draw_radio(blip, g);
    blip.draw_hud_run(g.sess.score, g.sess.run_best(), g.sess.lives);
    blip.draw_hud_multiple(g.sess.score, g.streak.multiple());
    if g.state == State::Launch { return; }
    g.fx.draw(blip);
    draw_enemy_rounds(blip, g);
    draw_bottom_hud(blip, g);
    for e in pool_iter(&g.enemies) { if g.flights[e.flight].duel { draw_duel_ace(blip, g, e); } }
    if g.state == State::Play && g.stall_fall == 0.0 && g.airspeed < STALL_WARN && blip::blink(5.0) {
        blip.draw_text("STALL", g.player_x + PLAYER_W as f32 / 2.0 - 15.0, g.player_y - 14.0, 2.0, BLIP_RED);
    }

    if g.chain_banner.1 > 0.0 {
        blip.draw_logo(g.chain_banner.0, (WIN_W / 2) as f32, (WIN_H / 2 - 30) as f32, 3.0, if blip::blink(10.0) { BLIP_ORANGE } else { BLIP_GOLD });
    }
    if g.duel_banner > 0.0 {
        let a = (g.duel_banner / 0.4).min(1.0);
        blip.draw_message("ACE INBOUND", (WIN_W / 2) as f32, (WIN_H / 2 - 60) as f32, 2.0, BLIP_CREAM, a);
        blip.draw_logo(ace_name(g.sess.level), (WIN_W / 2) as f32, (WIN_H / 2 - 30) as f32, 3.0, if blip::blink(6.0) { BLIP_RED } else { BLIP_GOLD });
    }
    if g.max_power_banner.active() {
        let flash = ((g.max_power_banner.remaining() * 14.0) as i32 % 2) == 0;
        let color = if flash { weapon_tier_color(MAX_WEAPON_LEVEL) } else { BLIP_WHITE };
        blip.draw_logo("MAXIMUM POWER", (WIN_W / 2) as f32, (WIN_H / 2 - 12) as f32, 3.0, color);
    }

    if g.boss_intro.active() {
        let flash = ((g.boss_intro.remaining() * 10.0) as i32 % 2) == 0;
        let color = if flash { BLIP_RED } else { BLIP_WHITE };
        blip.draw_logo("GIANT AHEAD", (WIN_W / 2) as f32, (WIN_H / 2 - 30) as f32, 4.0, color);
    }
}

/// The catapult on the deck: its track slot from the plane's spot to the bow, the shuttle hooked under the plane
/// (riding with it down the track, stopped at the bow after), and the blast fence raised behind it until the run.
fn draw_catapult(blip: &Blip, g: &Game, cx0: f32, top: f32) {
    let cs = g.carrier_scale;
    let x = cx0 + CARRIER_DECK_X * cs;
    let spot = top + (CARRIER_BOW + LAUNCH_DECK_POS * CARRIER_DECK_LEN) * cs;
    let bow = top + (CARRIER_BOW + 4.0) * cs;
    blip.fill_rect(x - 1.2 * cs, bow, 2.4 * cs, spot + 14.0 * cs - bow, BlipColor::new(0.12, 0.12, 0.13, 0.9));
    blip.fill_rect(x + 1.2 * cs, bow, 0.8 * cs, spot + 14.0 * cs - bow, BlipColor::new(0.7, 0.7, 0.68, 0.5));
    let shuttle = (g.player_y + PLAYER_H as f32 * 0.3).max(bow + 2.0);
    blip.fill_rect(x - 2.5 * cs, shuttle, 5.0 * cs, 4.0 * cs, BlipColor::new(0.82, 0.78, 0.6, 1.0));
    // the blast fence: a panel hinged up behind the tail, lying flat again once the plane is away
    let t = g.launch_t;
    let up = if t < LAUNCH_SIGNAL_END { 1.0 } else { (1.0 - (t - LAUNCH_SIGNAL_END) / 1.2).max(0.0) };
    let (fy, fw) = (spot + 36.0 * cs, 54.0 * cs);
    blip.fill_rect(x - fw / 2.0 + 2.0, fy + 2.0, fw, (3.0 + 7.0 * up) * cs, BlipColor::new(0.0, 0.0, 0.0, 0.35 * up));
    blip.fill_rect(x - fw / 2.0, fy, fw, (2.0 + 5.0 * up) * cs, BlipColor::new(0.5 + 0.12 * up, 0.5 + 0.12 * up, 0.52 + 0.12 * up, 1.0));
    for k in 0..6 {
        blip.fill_rect(x - fw / 2.0 + (k as f32 + 0.5) * fw / 6.0, fy, 0.8 * cs, (2.0 + 5.0 * up) * cs, BlipColor::new(0.3, 0.3, 0.32, 0.8));
    }
}

/// A fireball as it is: a white flash, then lobes of flame billowing out and cooling from yellow through orange to
/// red, sparks flung clear, and a cloud of black smoke swelling as the fire dies. Its lobes are placed by its own
/// position, so each looks different and none draws a random number.
fn draw_fireball(blip: &Blip, art: &Art, e: &Explosion) {
    let age = 1.0 - (e.ttl / e.max_ttl).clamp(0.0, 1.0); // 0 .. 1
    let s = e.scale;
    let seed = (e.x * 7.3 + e.y * 3.1) as i32;
    let h = |k: i32| blip::math::hash(seed, k, 0xF12E);
    if e.scale <= SPARK {
        // a round striking: a glint and a few sparks thrown back
        blip.fill_soft_circle(e.x, e.y, 9.0, BlipColor::new(1.0, 0.92, 0.65, 1.0 - age));
        for k in 0..4 {
            let (s, c) = (h(k) * std::f32::consts::TAU).sin_cos();
            let (d0, d1) = (2.0 + 9.0 * age, 4.0 + 16.0 * age);
            blip.draw_line_ex(e.x + c * d0, e.y + s * d0, e.x + c * d1, e.y + s * d1, 1.0, BlipColor::new(1.0, 0.86, 0.5, 1.0 - age));
        }
        return;
    }
    // smoke first, under the fire: grows late and stays
    let smoke = ((age - 0.25) / 0.75).clamp(0.0, 1.0);
    for k in 0..5 {
        let a = h(k) * std::f32::consts::TAU;
        let d = (4.0 + 10.0 * smoke) * s * h(k + 10);
        let r = (6.0 + 12.0 * smoke) * s * (0.7 + 0.5 * h(k + 20));
        billow(art, e.x + a.cos() * d, e.y + a.sin() * d - 4.0 * smoke * s, r * 1.35, BlipColor::new(0.17, 0.16, 0.15, 0.7 * smoke * (1.0 - smoke * 0.6)));
    }
    // the fire: lobes that swell, then shrink as they cool
    let fire = (1.0 - age).powf(0.7);
    for k in 0..6 {
        let a = h(k + 30) * std::f32::consts::TAU;
        let d = (3.0 + 9.0 * age) * s * h(k + 40);
        let r = (5.0 + 10.0 * age.sqrt()) * s * (0.6 + 0.6 * h(k + 50)) * fire.max(0.15);
        let (cr, cg, cb) = if age < 0.3 { (1.0, 0.85 - age, 0.35) } else if age < 0.6 { (1.0, 0.5, 0.12) } else { (0.85, 0.25, 0.06) };
        billow(art, e.x + a.cos() * d, e.y + a.sin() * d, r * 1.35, BlipColor::new(cr, cg, cb, fire));
        billow(art, e.x + a.cos() * d, e.y + a.sin() * d, r * 0.8, BlipColor::new(1.0, 0.9, 0.55, 0.9 * fire * (1.0 - age)));
    }
    // the flash, gone in a few frames
    if age < 0.2 {
        let glare = 1.0 - age / 0.2;
        blip.fill_soft_circle(e.x, e.y, (26.0 + 60.0 * age) * s, BlipColor::new(1.0, 0.9, 0.6, glare));
        for k in 0..5 {
            let (a, d) = (h(k + 70) * std::f32::consts::TAU, (3.0 + 22.0 * age) * s * h(k + 80));
            blip.fill_circle(e.x + a.cos() * d, e.y + a.sin() * d, (4.0 + 12.0 * age) * s * (0.6 + 0.5 * h(k + 90)), BlipColor::new(1.0, 1.0, 0.92, glare));
        }
    }
    // sparks: hot fragments thrown out in straight lines, fading
    if age < 0.6 {
        for k in 0..8 {
            let a = h(k + 60) * std::f32::consts::TAU;
            let (d0, d1) = ((6.0 + 40.0 * age) * s, (10.0 + 52.0 * age) * s);
            blip.draw_line_ex(e.x + a.cos() * d0, e.y + a.sin() * d0, e.x + a.cos() * d1, e.y + a.sin() * d1, 1.2,
                BlipColor::new(1.0, 0.8, 0.4, 1.0 - age / 0.6));
        }
    }
}

/// Where wrecks went in: a column of white water thrown up, then a patch of foam that spreads, thins and drifts off.
fn draw_splashes(g: &Game, art: &Art) {
    for s in pool_iter(&g.splashes) {
        let k = s.t / SPLASH_SECS;
        for n in 0..5 {
            let of = |m: i32| blip::math::hash(n, m, (s.size * 977.0) as u32);
            let (a, d) = (of(0) * std::f32::consts::TAU, 20.0 * k.sqrt() * s.size * of(1));
            billow(art, s.x + a.cos() * d, s.y + a.sin() * d, (9.0 + 16.0 * k) * s.size * (0.7 + 0.5 * of(2)), BlipColor::new(0.86, 0.94, 0.97, 0.7 * (1.0 - k).powf(1.5)));
        }
        let up = 1.0 - k / 0.3;
        if up > 0.0 { billow(art, s.x, s.y, 20.0 * s.size * (1.3 - 0.5 * up), with_alpha(BLIP_WHITE, up.sqrt())); }
    }
}

/// A parachute: a khaki canopy on four lines that meet the load at (`cx`, `y`).
pub(super) fn draw_chute(blip: &Blip, cx: f32, y: f32) {
    let top = y - 22.0;
    for k in [-1.0f32, -0.4, 0.4, 1.0] {
        blip.draw_line_ex(cx + k * 13.0, top + 4.0, cx + k * 5.0, y + 1.0, 1.0, BlipColor::new(0.2, 0.2, 0.18, 0.8));
    }
    // canopy: a dome of gores, ink-edged, in rows
    for dy in -15..=0 {
        let hw = ((15 * 15 - dy * dy) as f32).sqrt();
        let c = if dy == -15 || dy == 0 { BLIP_INK } else { BlipColor::new(0.86, 0.82, 0.66, 1.0) };
        blip.fill_rect(cx - hw - 1.0, top + 4.0 + dy as f32, 1.0, 1.0, BLIP_INK);
        blip.fill_rect(cx + hw, top + 4.0 + dy as f32, 1.0, 1.0, BLIP_INK);
        blip.fill_rect(cx - hw, top + 4.0 + dy as f32, hw * 2.0, 1.0, c);
    }
    for k in [-7.0f32, 0.0, 7.0] { blip.draw_line_ex(cx + k * 0.3, top - 9.0, cx + k, top + 4.0, 1.0, BlipColor::new(0.6, 0.56, 0.42, 1.0)); }
    blip.fill_rect(cx - 15.0, top + 4.0, 30.0, 1.5, BLIP_INK);
}

/// An ammunition crate under its parachute: an olive box with a stencilled band.
pub(super) fn draw_crate(blip: &Blip, x: f32, y: f32) {
    let cx = x + CRATE_W / 2.0;
    blip.fill_circle(cx + 4.0, y + CRATE_H + 6.0, 7.0, BlipColor::new(0.0, 0.0, 0.0, 0.18));
    draw_chute(blip, cx, y);
    blip.fill_rect(x - 1.0, y - 1.0, CRATE_W + 2.0, CRATE_H + 2.0, BLIP_INK);
    blip.fill_rect(x, y, CRATE_W, CRATE_H, BlipColor::new(0.36, 0.42, 0.22, 1.0));
    blip.fill_rect(x, y + CRATE_H * 0.4, CRATE_W, 3.0, BLIP_GOLD);
    blip.fill_rect(x, y, CRATE_W, 2.0, BlipColor::new(0.5, 0.56, 0.32, 1.0));
}

/// The wingman's tint: a lighter, cooler paint job than the lead's, so the two read apart at a glance.
pub(super) const WING_TINT: BlipColor = BlipColor { r: 0.74, g: 0.86, b: 1.0, a: 1.0 };

/// The wingman's plane, at `scale` and as `high` as the take-off climb has brought it, with its shadow; it blinks after
/// a hit.
pub(super) fn draw_wingman(blip: &Blip, g: &Game, plane: &Airframe, scale: f32, high: f32) {
    let w = &g.wing;
    if !w.flying() || (g.state == State::Play && w.grace > 0.0 && blip::blink(12.0)) { return; }
    let at = (w.x + PLAYER_W as f32 / 2.0, w.y + PLAYER_H as f32 / 2.0);
    draw_rolled_shadow(plane, at, scale, w.bank, high);
    draw_rolled(blip, plane, at, scale, w.bank, WING_TINT);
    if w.muzzle_t > 0.0 {
        let (n, fan, r) = weapon_guns(w.weapon);
        let a = w.muzzle_t / 0.05;
        for i in 0..n {
            let dx = if n > 1 { (i as f32 / (n - 1) as f32 - 0.5) * fan } else { 0.0 };
            blip.fill_glow_circle(w.x + PLAYER_W as f32 / 2.0 + dx, w.y + 2.0, r * 1.6 * a + 1.0, BlipColor::new(0.7, 0.9, 1.0, a));
        }
    }
    if w.health <= 2 && blip::blink(6.0) {
        blip.fill_glow_circle(w.x + PLAYER_W as f32 / 2.0, w.y + PLAYER_H as f32 * 0.25, 4.0, BlipColor::new(1.0, 0.5, 0.1, 0.8));
    }
}

/// In formation: vapour trails off both planes' wingtips, the slot glowing, and FORMATION X2 by the score.
pub(super) fn draw_formation(blip: &Blip, g: &Game) {
    if !g.wing.flying() || g.state != State::Play { return; }
    let on = in_formation(g);
    if on {
        let a = (g.wing.slot_t * 2.0).min(1.0) * 0.45;
        for (x, y) in [(g.player_x, g.player_y), (g.wing.x, g.wing.y)] {
            wingtips(blip, (x, y), 70.0, a);
        }
    }
    // The badge stays while a slip keeps the clock (red, blinking), turns gold at X3, and a bar fills toward it.
    if on || g.wing.slot_t > 0.0 {
        let tight = g.wing.slot_t >= TIGHT_SECS;
        let col = if !on { if blip::blink(8.0) { BLIP_RED } else { BLIP_CREAM } } else if tight { BLIP_GOLD } else if blip::blink(4.0) { BLIP_CYAN } else { BLIP_CREAM };
        let text = format!("FORMATION X{}", if tight { 3 } else { 2 });
        let (cx, cy) = ((WIN_W / 2) as f32, (HUD_H + 34) as f32);
        blip.draw_message(&text, cx, cy, 2.0, col, 0.9);
        if !tight {
            let w = 120.0;
            blip.fill_rect(cx - w / 2.0, cy + 14.0, w, 3.0, BlipColor::new(0.0, 0.0, 0.0, 0.5));
            blip.fill_rect(cx - w / 2.0, cy + 14.0, w * g.wing.slot_t / TIGHT_SECS, 3.0, BLIP_GOLD);
        }
    }
    if !on {
        // Where the slot is: a faint ring off the nearer wing, so the wingman can find it.
        let side = if g.wing.x >= g.player_x { 1.0 } else { -1.0 };
        let sx = g.player_x + PLAYER_W as f32 / 2.0 + side * (SLOT_DX.0 + SLOT_DX.1) / 2.0;
        let (lo, hi) = slot_dy(g);
        let sy = g.player_y + PLAYER_H as f32 / 2.0 + (lo + hi) / 2.0;
        if sx > 10.0 && sx < WIN_W as f32 - 10.0 {
            blip.draw_circle(sx, sy, 16.0 + 2.0 * (blip::now() * 4.0).sin(), 1.5, BlipColor::new(0.6, 0.85, 1.0, 0.35));
        }
    }
}

/// The radio: the last call heard, low on the screen for a moment.
pub(super) fn draw_radio(blip: &Blip, g: &Game) {
    if g.wing.radio_t > 0.0 {
        // a '|' breaks a call too long for one line (36 characters at this size)
        let a = (g.wing.radio_t / 0.4).min(1.0);
        let lines: Vec<&str> = g.wing.radio.split('|').collect();
        for (k, line) in lines.iter().enumerate() {
            let y = (WIN_H - 78) as f32 - 34.0 * (lines.len() - 1 - k) as f32;
            blip.draw_message(line, (WIN_W / 2) as f32, y, 2.0, BLIP_CREAM, a);
        }
    }
}

/// The corner readouts: a mini plane and the lives bottom-left, the health
/// bar bottom-right, where a glance mid-fight lands.
/// 0 at cruise, rising to 1 as the throttle closes to the stall warning.
pub(super) fn glide(g: &Game) -> f32 {
    ((1.0 - g.airspeed) / (1.0 - STALL_WARN)).clamp(0.0, 1.0)
}

/// The player's propeller idling, slow enough to see its blades, over the disc of the plane drawn in the box at (`x`, `y`)
/// with its nose turned by `rot`.
pub(super) fn draw_idle_prop(blip: &Blip, g: &Game, x: f32, y: f32, rot: f32, gl: f32) {
    if gl <= 0.1 { return; }
    let ((s, c), hub) = (rot.sin_cos(), PLAYER_H as f32 / 2.0 - 1.4);
    let (hx, hy) = (x + PLAYER_W as f32 / 2.0 + hub * s, y + PLAYER_H as f32 / 2.0 - hub * c);
    // Seen from above, a blade's length shows as it swings across the nose.
    let reach = 9.0 * g.prop_angle.cos();
    blip.draw_line_ex(hx - reach * c, hy - reach * s, hx + reach * c, hy + reach * s, 2.2, BlipColor::new(0.08, 0.08, 0.09, ((gl - 0.1) / 0.4).min(1.0)));
}

/// Draw turret health, aimed barrels, a loaded-gun cue, muzzle flash and reload progress.
pub(super) fn draw_turret(blip: &Blip, g: &Game, k: usize) {
    let t = &g.boss.turrets[k];
    let r = turret_radius(g.boss.tier);
    let (x, y) = turret_pos(g, k);
    if t.hp <= 0 { return draw_mount(blip, x, y, r, None); }
    let (s, c) = t.angle.sin_cos();
    let (ox, oy) = (c * 1.9, -s * 1.9);
    let len = r * 2.6;
    let reloading = t.reload_t > 0.0;
    if !reloading {
        // The line of fire: where the next rounds will go.
        let due = if t.burst > 0 { 1.0 } else { (1.0 - t.next_t / 0.5).clamp(0.0, 1.0) };
        let a = 0.10 + 0.35 * due;
        let (mx, my) = (x + s * len, y + c * len);
        for d in 0..9 {
            let (d0, d1) = (6.0 + d as f32 * 12.0, 12.0 + d as f32 * 12.0);
            let fade = 1.0 - d as f32 / 9.0;
            blip.draw_line_ex(mx + s * d0, my + c * d0, mx + s * d1, my + c * d1, 1.2,
                BlipColor::new(1.0, 0.55, 0.3, a * fade));
        }
    }
    for side in [-1.0f32, 1.0] {
        let (bx, by) = (x + ox * side, y + oy * side);
        blip.draw_line_ex(bx, by, bx + s * len, by + c * len, 1.7, BlipColor::new(0.06, 0.06, 0.07, 1.0));
    }
    if t.flash > 0.0 {
        blip.fill_glow_circle(x + s * (len + 2.0), y + c * (len + 2.0), 3.0, BlipColor::new(1.0, 0.85, 0.45, 1.0));
    }
    draw_mount(blip, x, y, r, Some(BlipColor::new(0.50, 0.66, 0.74, 1.0)));
    if reloading {
        // the drum going on: an amber ring filling round the turret
        let done = 1.0 - t.reload_t / RELOAD_SECS;
        let dots = 14;
        for d in 0..dots {
            let lit = (d as f32 / dots as f32) < done;
            let a = d as f32 / dots as f32 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
            blip.fill_circle(x + a.cos() * (r + 3.2), y + a.sin() * (r + 3.2), 1.1,
                if lit { BlipColor::new(1.0, 0.75, 0.2, 1.0) } else { BlipColor::new(0.3, 0.25, 0.15, 0.7) });
        }
    }
}

/// What a giant's gun or laser turns in: an ink ring, the ring of its mount and a dome of `glass` lit from the upper left;
/// knocked out, a hole with soot about it.
fn draw_mount(blip: &Blip, x: f32, y: f32, r: f32, glass: Option<BlipColor>) {
    blip.fill_soft_circle(x + r * 0.2, y + r * 0.35, r * 1.8, BlipColor::new(0.0, 0.0, 0.0, if glass.is_some() { 0.5 } else { 0.9 }));
    blip.fill_circle(x, y, r + 1.0, BLIP_INK);
    blip.fill_circle(x, y, r, BlipColor::new(0.34, 0.38, 0.28, 1.0));
    let Some(glass) = glass else { return blip.fill_circle(x, y, r * 0.8, BlipColor::new(0.05, 0.04, 0.04, 1.0)) };
    blip.fill_circle(x, y, r * 0.8, shade(glass, 0.4));
    blip.fill_soft_circle(x - r * 0.14, y - r * 0.16, r * 0.8, glass);
    blip.fill_soft_circle(x - r * 0.3, y - r * 0.34, r * 0.36, BLIP_WHITE);
}

/// A laser turret: a bigger dark dome with a single heavy emitter. While it
/// charges, a thin line shows exactly where the beam will go, pulsing
/// faster as it nears firing; the beam itself is a white core in red glow.
pub(super) fn draw_laser(blip: &Blip, g: &Game, i: usize) {
    let l = &g.boss.lasers[i];
    let r = laser_radius(g.boss.tier);
    let (x, y) = mount_pos(g, l.fx, l.fy);
    if l.hp <= 0 { return draw_mount(blip, x, y, r, None); }
    let (s, c) = l.angle.sin_cos();
    let len = r * 2.4;
    let (mx, my) = (x + s * len, y + c * len);
    let far = 900.0;
    match l.phase {
        LaserPhase::Charging => {
            let k = 1.0 - l.t / LASER_CHARGE;
            let pulse = 0.5 + 0.5 * (g.boss.t * (8.0 + 22.0 * k)).sin();
            blip.draw_line_ex(mx, my, mx + s * far, my + c * far, 1.0 + k,
                BlipColor::new(1.0, 0.2, 0.2, 0.25 + 0.45 * k * pulse));
            blip.fill_glow_circle(mx, my, 1.5 + 3.0 * k, BlipColor::new(1.0, 0.3, 0.3, 0.6 + 0.4 * k));
        }
        LaserPhase::Firing => {
            let flick = 0.85 + 0.15 * (g.boss.t * 60.0).sin();
            blip.draw_line_ex(mx, my, mx + s * far, my + c * far, LASER_HALF_W * 2.8, BlipColor::new(1.0, 0.15, 0.15, 0.35 * flick));
            blip.draw_line_ex(mx, my, mx + s * far, my + c * far, LASER_HALF_W * 1.6, BlipColor::new(1.0, 0.3, 0.25, 0.8 * flick));
            blip.draw_line_ex(mx, my, mx + s * far, my + c * far, LASER_HALF_W * 0.6, BlipColor::new(1.0, 0.95, 0.9, 1.0));
            blip.fill_glow_circle(mx, my, 5.0, BlipColor::new(1.0, 0.6, 0.5, 1.0));
        }
        LaserPhase::Cooling => {}
    }
    blip.draw_line_ex(x, y, mx, my, 4.0, BlipColor::new(0.06, 0.06, 0.07, 1.0));
    draw_mount(blip, x, y, r, Some(BlipColor::new(if l.phase == LaserPhase::Cooling { 0.5 } else { 1.0 }, 0.22, 0.18, 1.0)));
}

/// The enemies' rounds, drawn after explosions and score popups so nothing hides a danger (a kill's "+300" and its
/// blast sat over the rounds coming at the plane): every one a red tracer, flak shells heavier.
pub(super) fn draw_enemy_rounds(blip: &Blip, g: &Game) {
    for b in pool_iter(&g.enemy_bullets) {
        draw_tracer(blip, (b.x, b.y), (b.vx, b.vy), 17.0, 2.6, BlipColor::new(1.0, 0.24, 0.10, 1.0));
    }
    for s in pool_iter(&g.flak) {
        draw_tracer(blip, (s.x, s.y), (s.vx, s.vy), 13.0, 4.0, BlipColor::new(0.95, 0.42, 0.14, 1.0));
    }
}

pub(super) fn draw_bottom_hud(blip: &Blip, g: &Game) {
    // Lives are the HUD's hearts; here only the health, bottom-right, in a blip box. It empties with hits, is full
    // again each life, and pickups restore some. Kept in from the edge, clear of the curved glass's rim.
    let (bar_w, bar_h) = (64.0, 8.0);
    let bar_x = WIN_W as f32 - bar_w - 30.0;
    let bar_y = (WIN_H - 22) as f32;
    let hp_frac = (g.health as f32 / PLAYER_HEALTH_MAX as f32).clamp(0.0, 1.0);
    let hp_color = if hp_frac > 0.6 { BLIP_LEAF } else if hp_frac > 0.3 { BLIP_GOLD } else { BLIP_HEART };
    blip.draw_panel(bar_x - 40.0, bar_y - 9.0, bar_w + 50.0, bar_h + 18.0, 1.0);
    blip.draw_text("HP", bar_x - 30.0, bar_y - 3.0, 2.0, BLIP_CREAM);
    blip.fill_rect(bar_x, bar_y, bar_w, bar_h, shade(BLIP_HEART, 0.35));
    blip.fill_rect(bar_x, bar_y, bar_w * hp_frac, bar_h, hp_color);
    blip.fill_rect(bar_x, bar_y, bar_w * hp_frac, 2.0, blend(hp_color, BLIP_CREAM, 0.5));
    // The belt: a gold bar over the health, blinking BINGO AMMO when low and WINCHESTER when empty.
    let af = g.ammo as f32 / AMMO_MAX as f32;
    blip.draw_panel(bar_x - 40.0, bar_y - 33.0, bar_w + 50.0, bar_h + 16.0, 1.0);
    blip.draw_text("AM", bar_x - 30.0, bar_y - 27.0, 2.0, BLIP_CREAM);
    blip.fill_rect(bar_x, bar_y - 24.0, bar_w, 6.0, shade(BLIP_GOLD, 0.3));
    blip.fill_rect(bar_x, bar_y - 24.0, bar_w * af, 6.0, if low(g.ammo) { BLIP_HEART } else { BLIP_GOLD });
    if g.state == State::Play && blip::blink(3.0) {
        if g.ammo <= 0 { blip.draw_message("WINCHESTER - NO AMMO", (WIN_W / 2) as f32, (WIN_H - 100) as f32, 2.0, BLIP_HEART, 1.0); }
        else if low(g.ammo) { blip.draw_message("BINGO AMMO", (WIN_W / 2) as f32, (WIN_H - 100) as f32, 2.0, BLIP_GOLD, 1.0); }
    }
    // The wingman's bar, bottom-left, with their planes left as pips.
    if g.wing.on {
        let x = 30.0 + 40.0;
        let f = if g.wing.flying() { (g.wing.health as f32 / PLAYER_HEALTH_MAX as f32).clamp(0.0, 1.0) } else { 0.0 };
        blip.draw_panel(x - 40.0, bar_y - 9.0, bar_w + 50.0 + 6.0 * g.wing.lives as f32, bar_h + 18.0, 1.0);
        blip.draw_text("P2", x - 30.0, bar_y - 3.0, 2.0, WING_TINT);
        blip.fill_rect(x, bar_y, bar_w, bar_h, shade(BLIP_HEART, 0.35));
        blip.fill_rect(x, bar_y, bar_w * f, bar_h, WING_TINT);
        for i in 0..g.wing.lives { blip.fill_rect(x + bar_w + 4.0 + 6.0 * i as f32, bar_y + 1.0, 4.0, 6.0, BLIP_CREAM); }
        let wf = g.wing.ammo as f32 / AMMO_MAX as f32;
        blip.fill_rect(x, bar_y - 4.0, bar_w * wf, 2.0, if low(g.wing.ammo) { BLIP_HEART } else { BLIP_GOLD });
    }
}

pub(super) fn draw_title(blip: &Blip, g: &Game, art: &Art) {
    let player = &art.player;
    draw_sea(blip, art, g.sea_scroll);
    draw_clouds(g, art);
    // A pair in fighting wing, lead and wingman, rocking gently as they hold the slot.
    let t = blip::now();
    let (mx, my, w) = (WIN_W as f32 / 2.0, WIN_H as f32 / 2.0, PLAYER_W as f32 * 1.6);
    for (dx, dy, tint, late) in [(-0.35 * w, -32.0, BLIP_WHITE, 0.0), (0.55 * w, 6.0, WING_TINT, 0.8)] {
        let (at, bank) = ((mx + dx, my + dy + (t * 1.1 + late).sin() * 3.0), (t * 0.8 + late).sin() * 0.08);
        draw_rolled_shadow(player, (at.0 + 4.0, at.1 + 6.0), 1.6, bank, 1.0);
        draw_rolled(blip, player, at, 1.6, bank, tint);
    }
    blip.smooth_edges();
    blip.draw_logo("RAIDER", (WIN_W / 2) as f32, (WIN_H / 4 - 10) as f32, 6.0, BLIP_GOLD);
    blip.draw_attract_bar();
    // In a match, player two is told how to fly the wing.
    if blip::two_players_allowed() && blip::blink(1.5) {
        blip.draw_message("P2: PRESS J TO FLY WING", (WIN_W / 2) as f32, (WIN_H / 2 + 52) as f32, 2.0, WING_TINT, 1.0);
    }
    blip.draw_start_prompt(330.0);
    blip.draw_how_to(&[
        web::controls().pick("ARROWS STEER  SPACE FIRE  G BREAK", "STICK STEERS  RED FIRE  BLUE BREAK", "DRAG STEERS  TAP FIRE OR BREAK"),
        "UP THROTTLE  TOO SLOW STALLS", "GET ON A RED ACE'S TAIL"], 390.0);
}

pub(super) fn draw_win(blip: &Blip, level: i32) {
    let buf = format!("WAVE {level}");
    blip.draw_logo("STAGE CLEAR", (WIN_W / 2) as f32, (WIN_H / 3) as f32, 5.0, BLIP_LEAF);
    blip.draw_message(&buf, (WIN_W / 2) as f32, (WIN_H / 2 + 10) as f32, 3.0, BLIP_GOLD, 1.0);
}

pub(super) fn draw_won(blip: &Blip, score: i32, hi: i32, waiting: bool) {
    blip.draw_end_screen("YOU WON!!", score, hi, BLIP_YELLOW, BLIP_GREEN, BLIP_YELLOW, !waiting);
    blip.draw_game_over_note(&format!("ALL {MAX_LEVEL} WAVES CLEARED"), BLIP_GREEN);
}
