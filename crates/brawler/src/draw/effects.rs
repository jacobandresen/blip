//! What a blow, a special or a foot throws off: light, fire, dust and the blur of a fast limb. All of it soft, fading out
//! at its edges, so the solid things on the screen are the fighters.

use super::*;

pub(crate) const DIM: (f32, f32, f32) = (0.03, 0.02, 0.06);
/// A shadow on the boards, or the light round a lamp: full in the middle and gone at its edge.
pub(crate) fn soft_spot(blip: &Blip, at: V, w: f32, h: f32, col: BlipColor) {
    let ring = |k: f32, a: f32| (0..=24).map(move |i| {
        let (s, c) = (i as f32 / 24.0 * std::f32::consts::TAU).sin_cos();
        ((at.0 + c * w * k, at.1 + s * h * k), BlipColor { a, ..col })
    });
    let rings: Vec<_> = [(0.0, 1.0), (0.4, 0.86), (0.7, 0.42), (1.0, 0.0)].into_iter().flat_map(|(k, a)| ring(k, a * col.a)).collect();
    blip.fill_sheet(25, &rings);
}


/// Dust raised off the ground, `r` across.
pub(crate) fn dust(blip: &Blip, at: V, r: f32, a: f32) {
    for (dx, dy, k) in [(-0.5, 0.0, 1.5), (0.6, -0.3, 1.3), (0.1, -0.9, 1.2)] {
        soft_spot(blip, V(at.0 + dx * r, at.1 + dy * r), k * r, k * r * 0.8, rgba((0.70, 0.63, 0.54), a * 0.8));
    }
}

/// The blur along a path, its places and how wide it is there: solid at the head, thinning to nothing.
pub(crate) fn ribbon(blip: &Blip, path: &[(V, f32)], col: BlipColor) {
    if path.len() < 2 { return; }
    let last = path.len() - 1;
    let sheet: Vec<_> = path.iter().enumerate().flat_map(|(i, &(at, w))| {
        let (dx, dy) = unit(path[i.saturating_sub(1)].0, path[(i + 1).min(last)].0);
        // (A long one also comes in at its head, or that is a straight edge.)
        let fade = if i == 0 && last > 3 { 0.0 } else { (1.0 - i as f32 / last as f32).powf(1.2) };
        [(-1.0, 0.0), (-0.45, 0.7), (0.0, 1.0), (0.45, 0.7), (1.0, 0.0f32)].map(|(k, a)| ((at.0 - dy * w * k, at.1 + dx * w * k), with_alpha(col, col.a * a * fade)))
    }).collect();
    blip.fill_sheet(5, &sheet);
}

/// A flame from `at` licking back to `tail`, `r` wide at its head, burning by the clock `t`.
fn flame(blip: &Blip, at: V, tail: V, r: f32, hot: BlipColor, t: f32) {
    let (dx, dy) = unit(at, tail);
    let long = dist(at, tail);
    soft_spot(blip, along(at, tail, 0.2), r * 3.0, r * 2.6, with_alpha(hot, 0.45));
    for (j, (wide, reach, col)) in [(1.0, 1.0, hot), (0.8, 0.8, blend(hot, BLIP_YELLOW, 0.45)), (0.55, 0.55, blend(hot, BLIP_YELLOW, 0.85))].into_iter().enumerate() {
        for side in [-1.0f32, 1.0] {
            // (From a little before the head, narrow there, so the front is round.)
            let path: Vec<_> = (-1..=9).map(|i| {
                let k = i as f32 / 9.0;
                let lick = ((t * 26.0 + j as f32 * 1.7 + side) - k * 5.0).sin() * r * 0.55 * k + side * r * 0.34 * (1.0 - k);
                (V(at.0 + dx * long * reach * k - dy * lick, at.1 + dy * long * reach * k + dx * lick), if i < 0 { r * 0.3 * wide } else { r * wide * (1.0 - 0.6 * k) })
            }).collect();
            ribbon(blip, &path, col);
        }
    }
    soft_spot(blip, at, r * 1.15, r * 1.05, BlipColor { r: 1.0, g: 0.97, b: 0.86, a: 1.0 });
}

/// A round thing in the light from above.
fn orb(blip: &Blip, at: V, r: f32, col: BlipColor) {
    const N: usize = 20;
    let sheet: Vec<_> = [0.0f32, 0.35, 0.6, 0.8, 0.93, 1.0].into_iter().flat_map(|k| (0..=N).map(move |i| {
        let (s, c) = (i as f32 / N as f32 * std::f32::consts::TAU).sin_cos();
        let lit = (-0.45 * c * k - 0.68 * s * k + 0.58 * (1.0 - k * k).sqrt()).max(0.0);
        ((at.0 + c * k * r, at.1 + s * k * r), blend(shade(col, 0.30 + 0.85 * lit), BLIP_WHITE, lit.powi(24) * 0.7))
    })).collect();
    blip.fill_sheet(N + 1, &sheet);
}

/// What only one kind of special does to the air or the floor round it, LANCER's whirl, the
/// fire behind a rising fist, the boards thrown up by a fist on the floor.
pub(crate) fn draw_special_mark(blip: &Blip, f: &Fighter, a: &Archetype, shift: f32, k: &Skeleton) {
    if f.act != Act::Attack || f.mv != MoveId::Special { return; }
    let m = f.scaled(move_data(MoveId::Special));
    let since = f.t - m.startup * F;
    let z = a.size;
    match f.special() {
        // The heel's path right round the body, seen a little from above.
        Special::TalonKick if a.build == Build::Duelist && (-0.06..0.30).contains(&since) => {
            let head = -(since + 0.06) * 26.0;
            let at = |ang: f32| V(f.x + f.facing * ang.cos() * 66.0 * z, f.y + shift - (72.0 - ang.sin() * 15.0) * z);
            let path: Vec<_> = (0..=14).map(|s| (at(head + s as f32 * 0.24), 8.0 * z * (1.0 - s as f32 / 16.0))).collect();
            ribbon(blip, &path, with_alpha(BLIP_WHITE, 0.8));
        }
        Special::Rise if f.airborne() && f.vy < 60.0 => {
            let fist = k.hand_lead;
            let long = ((FLOOR_Y - f.y) * 1.3).clamp(0.0, 92.0) * z;
            let hot = blend(rgb(a.trim), BlipColor { r: 1.0, g: 0.45, b: 0.08, a: 1.0 }, 0.5);
            let foot = |far: f32| V(fist.0 - f.facing * 16.0 * z * far, fist.1 + long * far);
            flame(blip, fist, foot(1.0), 11.0 * z, hot, f.t);
        }
        // Slabs of the floor heaved up in a row away from the fist, the nearest first.
        Special::Quake if (0.0..0.42).contains(&since) => {
            for j in 0..4 {
                let age = (since - 0.03 * j as f32) / 0.32;
                if !(0.0..1.0).contains(&age) { continue; }
                let x = f.x + f.facing * (46.0 + 27.0 * j as f32) * z.max(0.8);
                let high = (46.0 - 8.0 * j as f32) * (std::f32::consts::PI * age.sqrt()).sin();
                let foot = V(x, FLOOR_Y + shift + 2.0);
                // A broken corner of a slab: a lit face and a shaded one.
                let tip = (x + f.facing * 12.0, foot.1 - high);
                let (near, mid, far) = ((x - f.facing * 13.0, foot.1), (x + f.facing * 5.0, foot.1), (x + f.facing * 14.0, foot.1));
                dust(blip, V(x, foot.1 - 0.5 * high), 13.0, 0.5 * (1.0 - age));
                blip.fill_triangle(near, tip, mid, BlipColor { r: 0.66, g: 0.60, b: 0.54, a: 1.0 });
                blip.fill_triangle(mid, tip, far, BlipColor { r: 0.40, g: 0.35, b: 0.34, a: 1.0 });
            }
        }
        _ => {}
    }
}


/// The blur behind the striking limb through the peak snap of heavy and special attacks,
/// plus signature charge/release accents (Ryuka's cupped chi orb, Aurelia's bronze gleam).
pub(crate) fn draw_strike_trail(blip: &Blip, f: &Fighter, a: &Archetype, rig: Rig, now: f32, idx: usize, k: &Skeleton) {
    let m = f.scaled(move_data(f.mv));
    let start = m.startup * F;
    let active_end = start + m.active * F;
    let z = a.size;

    // RYUKA's Chi Bolt gathers a glowing orb between his cupped palms before launch.
    if f.mv == MoveId::Special && a.build == Build::Gi && f.special() == Special::ChiBolt && f.t < start {
        let charge = (f.t / start.max(0.001)).clamp(0.0, 1.0);
        let mid = along(k.hand_lead, k.hand_rear, 0.5);
        let r = (3.0 + 6.5 * charge) * z;
        let hot = rgb(a.trim);
        soft_spot(blip, mid, r * 3.2, r * 3.2, with_alpha(hot, 0.45 * charge));
        soft_spot(blip, mid, r * 1.2, r * 1.2, blend(hot, BLIP_YELLOW, 0.7));
        soft_spot(blip, mid, r * 0.6, r * 0.6, BLIP_WHITE);
    }

    // AURELIA's Bronze Breaker flashes a golden shock-arc ahead of her armoured lead forearm.
    if f.mv == MoveId::Special && a.build == Build::Gladiator && f.special() == Special::BullRush && f.t >= start * 0.75 && f.t <= active_end + 2.0 * F {
        let lead = V(k.hand_lead.0 + f.facing * 6.0 * z, k.hand_lead.1);
        let gold = rgb(a.trim);
        soft_spot(blip, lead, 9.0 * z, 22.0 * z, with_alpha(blend(gold, BLIP_WHITE, 0.35), 0.7));
    }

    // Skip generic trail on moves that have their own weapon visuals.
    if f.mv == MoveId::Special && matches!(f.special(), Special::Nunchaku | Special::DriveBy
        | Special::Counter | Special::Flurry | Special::Grab | Special::Quake) {
        return;
    }
    let heavy = matches!(f.mv,
        MoveId::LowKick | MoveId::HighKick | MoveId::Roundhouse | MoveId::JumpKick | MoveId::FlyingKick
        | MoveId::Uppercut | MoveId::Hook | MoveId::Sweep | MoveId::Special | MoveId::Roundkick | MoveId::Haymaker);
    if !heavy { return; }

    // Draw the smear from late startup through the end of the active window.
    let from = start * 0.56;
    let until = active_end + 2.0 * F;
    if f.t < from || f.t > until { return; }

    let leg = matches!(f.mv, MoveId::LowKick | MoveId::HighKick | MoveId::Roundhouse | MoveId::JumpKick | MoveId::FlyingKick
        | MoveId::Sweep | MoveId::Roundkick)
        || (f.mv == MoveId::Special && matches!(f.special(), Special::TalonKick | Special::Slide));
    let pick_point = |sk: &Skeleton, who_f: &Fighter| {
        if leg {
            let switched = match who_f.mv {
                MoveId::HighKick => who_f.alt_kick,
                MoveId::Roundhouse => true,
                _ => false,
            };
            let (knee, ankle) = if who_f.far_leads ^ (switched && !who_f.airborne()) {
                (sk.knee_rear, sk.ankle_rear)
            } else {
                (sk.knee_lead, sk.ankle_lead)
            };
            let (dx, dy, _) = foot_dir(knee, ankle, who_f.facing, rig.ground, z);
            V(ankle.0 + dx * FOOT * 0.45 * a.bulk * z, ankle.1 + dy * FOOT * 0.45 * a.bulk * z)
        } else if who_f.alt_punch {
            sk.hand_rear
        } else {
            sk.hand_lead
        }
    };

    let fade = if f.t > active_end {
        (1.0 - (f.t - active_end) / (2.0 * F)).clamp(0.0, 1.0)
    } else {
        ((f.t - from) / (start - from).max(0.001)).clamp(0.0, 1.0)
    };
    let tint = blend(rgb(a.accent()), BLIP_WHITE, 0.55);
    let mut prev = pick_point(k, f);
    // A special kick's swoosh is broad: one clear crescent to read the move by.
    let special = leg && f.mv == MoveId::Special;
    let (steps, broad) = if special { (6, 2.6) } else { (4, 1.4) };
    let mut path = vec![(prev, 3.6 * z * a.bulk.min(1.2) * broad)];
    for step in 1..=steps {
        let mut was = *f;
        was.t = (f.t - step as f32 * F * 0.75).max(0.0);
        let sk = skeleton(rig, &pose_of(now - step as f32 * F * 0.75, &was, idx));
        let cur = pick_point(&sk, &was);
        // Guard against tiny jitter or discontinuous wraps.
        let d = dist(prev, cur);
        if d < 2.0 * z || d > 52.0 * z { break; }
        path.push((cur, (3.6 - 2.4 * step as f32 / steps as f32) * z * a.bulk.min(1.2) * broad));
        prev = cur;
    }
    ribbon(blip, &path, with_alpha(tint, if special { 0.85 } else { 0.42 } * fade));
}


/// What each bolt-thrower throws: every one the same hitbox, each its own colour of fire, or a bullet.
pub(crate) fn draw_bolt(blip: &Blip, who: usize, at: V, dir: f32, now: f32) {
    let a = &FIGHTERS[who];
    if a.special == Special::DriveBy {
        let hot = BlipColor { r: 1.0, g: 0.66, b: 0.22, a: 1.0 };
        soft_spot(blip, at, 14.0, 14.0, with_alpha(hot, 0.52));
        ribbon(blip, &[(at, 4.0), (V(at.0 - dir * 18.0, at.1), 3.4), (V(at.0 - dir * 44.0, at.1), 2.0)], hot);
        soft_spot(blip, at, 5.0, 3.0, BLIP_WHITE);
        return;
    }
    flame(blip, V(at.0 + dir * 3.0, at.1), V(at.0 - dir * 58.0, at.1 - 3.0), 12.5, rgb(a.trim), now);
}

/// One of the eight bonus fruits, sitting on the boards at `x`.
pub(crate) fn draw_fruit(blip: &Blip, kind: usize, x: f32, ground: f32) {
    let y = ground - 9.0;
    let c = |r: f32, g: f32, b: f32| BlipColor { r, g, b, a: 1.0 };
    let (red, green, gold) = (c(0.88, 0.14, 0.16), c(0.30, 0.70, 0.28), c(0.98, 0.84, 0.22));
    let ball = |dx: f32, dy: f32, r: f32, col: BlipColor| {
        orb(blip, V(x + dx, y + dy), r + 0.6, col);
    };
    let stalk = |x0: f32, y0: f32, x1: f32, y1: f32, col: BlipColor| {
        stroke(blip, V(x + x0, y + y0), V(x + x1, y + y1), 1.2, 1.0, col);
    };
    soft_spot(blip, V(x, ground), 13.0, 2.6, rgba(DIM, 0.5));
    match kind {
        // Cherries: two on one stalk.
        0 => {
            stalk(-5.0, 0.0, 2.0, -12.0, green);
            stalk(5.0, 2.0, 2.0, -12.0, green);
            ball(-5.0, 2.0, 4.5, red);
            ball(5.0, 3.5, 4.5, red);
        }
        // Strawberry: seeded, with a leaf cap.
        1 => {
            ball(0.0, 0.0, 7.0, red);
            for (dx, dy) in [(-3.0f32, -1.0f32), (2.5, 1.0), (-0.5, 3.5), (3.0, -3.0)] {
                blip.fill_circle(x + dx, y + dy, 0.9, BLIP_WHITE);
            }
            stalk(-4.0, -7.0, 4.0, -7.0, green);
        }
        // Orange.
        2 => {
            ball(0.0, 0.0, 7.0, c(0.98, 0.58, 0.14));
            stalk(0.0, -7.0, 4.0, -10.0, green);
        }
        // Apple.
        3 => {
            ball(0.0, 0.0, 7.0, red);
            stalk(0.0, -6.0, 1.0, -11.0, c(0.45, 0.28, 0.14));
            blip.fill_circle(x - 2.5, y - 2.5, 1.6, BLIP_WHITE);
        }
        // Melon: netted green.
        4 => {
            ball(0.0, 0.0, 7.5, green);
            for dx in [-3.5f32, 0.0, 3.5] { stalk(dx, -6.0, dx, 6.0, c(0.60, 0.88, 0.50)); }
            stalk(0.0, -7.0, 0.0, -11.0, c(0.45, 0.28, 0.14));
        }
        // The flagship of another fleet: a yellow dart with red wings.
        5 => {
            ball(0.0, 0.0, 4.0, gold);
            stroke(blip, V(x - 8.0, y + 4.0), V(x - 2.0, y - 2.0), 2.4, 1.6, red);
            stroke(blip, V(x + 8.0, y + 4.0), V(x + 2.0, y - 2.0), 2.4, 1.6, red);
            stalk(0.0, -4.0, 0.0, -10.0, c(0.30, 0.45, 0.95));
        }
        // Bell.
        6 => {
            ball(0.0, -1.0, 6.5, gold);
            blip.fill_rect(x - 8.0, y + 3.0, 16.0, 3.0, gold);
            blip.fill_circle(x, y + 7.0, 1.8, c(0.75, 0.80, 0.90));
        }
        // Key.
        _ => {
            ball(0.0, -4.0, 4.5, c(0.45, 0.75, 0.95));
            blip.fill_rect(x - 1.5, y, 3.0, 9.0, c(0.80, 0.84, 0.90));
            blip.fill_rect(x + 1.5, y + 4.0, 3.0, 2.0, c(0.80, 0.84, 0.90));
        }
    }
}


/// MACK's friends rolling in, firing from the window.
pub(crate) fn draw_driveby(blip: &Blip, driveby: &DriveBy, shake: f32) {
    let face = driveby.facing;
    let x = driveby_car_x_at(driveby.start_x, face, driveby.t);
    let y = FLOOR_Y + shake - 16.0 + driveby_bounce(driveby.t);
    draw_lowrider(blip, x, y, face);
    soft_spot(blip, V(x + face * 96.0, y - 19.0), 26.0, 18.0, rgba((1.0, 0.80, 0.42), 0.5));
    for at in DRIVEBY_SHOT_TIMES {
        if driveby.t < at || driveby.t >= at + 0.12 { continue; }
        let flash = V(x + face * 39.0, y - 40.0);
        soft_spot(blip, flash, 26.0, 20.0, rgba((1.0, 0.68, 0.25), 0.9));
        ribbon(blip, &[(V(flash.0 - face * 2.0, flash.1), 5.0), (V(flash.0 + face * 10.0, flash.1), 4.0), (V(flash.0 + face * 26.0, flash.1), 1.0)], BLIP_WHITE);
    }
}

/// Where a blow landed: for damage a hot flash, sparks thrown out of it and a little dust; for a guard a cold glint, one
/// long thin cross. Whether the exchange cost you reads from the shape as well as the colour.
pub(crate) fn draw_splash(blip: &Blip, s: &Spark) {
    let age = 1.0 - (s.ttl / s.life).clamp(0.0, 1.0);
    let big = s.life > 0.2;
    let reach = if big { 40.0 } else { 27.0 };
    let fade = 1.0 - age * age;
    let c = V(s.x, s.y);
    let turn = s.x * 0.05;
    if s.blocked {
        let cold = BlipColor { r: 0.56, g: 0.80, b: 1.0, a: 1.0 };
        soft_spot(blip, c, reach * 0.9, reach * 0.9, with_alpha(cold, 0.55 * fade));
        for (ang, long) in [(0.35f32, 1.0f32), (0.35 + std::f32::consts::FRAC_PI_2, 0.62)] {
            for way in [-1.0f32, 1.0] {
                let far = way * reach * long * (0.7 + 0.5 * age);
                ribbon(blip, &[(c, 3.4 * fade), (V(c.0 + ang.cos() * far * 0.5, c.1 + ang.sin() * far * 0.5), 1.8 * fade), (V(c.0 + ang.cos() * far, c.1 + ang.sin() * far), 0.4)], blend(cold, BLIP_WHITE, 0.6));
            }
        }
        soft_spot(blip, c, 6.0 * fade, 6.0 * fade, BLIP_WHITE);
        return;
    }
    let hot = BlipColor { r: 1.0, g: 0.56, b: 0.16, a: 1.0 };
    dust(blip, V(c.0, c.1 - 6.0 * age), reach * (0.4 + 0.5 * age), 0.34 * (1.0 - age));
    soft_spot(blip, c, reach * 1.25, reach * 1.25, with_alpha(hot, 0.75 * fade));
    // Sparks: each its own way, length and speed, drooping as they slow.
    for j in 0..if big { 18 } else { 12 } {
        let roll = |k: u32| scatter(j + (s.x * 3.0) as usize, 0x3e0 + k);
        let ang = turn + (j as f32 + 0.8 * roll(0)) * std::f32::consts::TAU / if big { 18.0 } else { 12.0 };
        let speed = reach * (0.7 + 1.0 * roll(1));
        let at = |k: f32| V(c.0 + ang.cos() * speed * k, c.1 + ang.sin() * speed * k + 14.0 * k * k);
        let head = 0.35 + 0.95 * age.sqrt();
        ribbon(blip, &[(at(head), 2.3 * fade + 0.3), (at(head * 0.8), 1.7 * fade), (at(head * 0.45), 0.4)], blend(hot, BLIP_YELLOW, 0.4 + 0.6 * roll(2)));
    }
    let core = reach * 0.95 * (1.0 - age).powf(1.6);
    soft_spot(blip, c, core, core, BlipColor { r: 1.0, g: 0.98, b: 0.86, a: 1.0 });
}
