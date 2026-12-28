//! Over the fight: health bars, the clock, and the banners that call a
//! round.

use super::*;

/// Health, rounds won and the clock. Bars drain toward the centre, so who is
/// ahead reads without reading.
pub(crate) fn draw_hud(blip: &Blip, g: &Game) {
    let pad = 16.0;
    // A portrait at the outer end of each bar.
    let face = 30.0;
    let inset = pad + face + 4.0;
    let bar_w = WIN_W as f32 / 2.0 - 36.0 - inset;
    let bar_h = 16.0;
    let y = 22.0;

    for i in 0..2 {
        let f = g.p[i];
        let frac = (f.health as f32 / f.arch().health as f32).clamp(0.0, 1.0);
        let x = if i == 0 { inset } else { WIN_W as f32 - inset - bar_w };
        let a = f.arch();
        let px = if i == 0 { pad } else { WIN_W as f32 - pad - face };
        let py = y - 7.0;
        blip.fill_rect(px - 2.0, py - 2.0, face + 4.0, face + 4.0, INK);
        // (The second of a mirror match in their alternate colours, as on the stage.)
        let mirror = (i == 1 && g.p[0].who == g.p[1].who) || ((g.mode == Mode::Versus || i == 0) && !g.demo && g.costume[i]);
        let back = if mirror { second_look(look_of(&a, 0.0)).cloth } else { rgb(a.color) };
        blip.fill_rect(px, py, face, face, shade(back, 0.45));
        let fw = if i == 0 { 1.0 } else { -1.0 };
        // Wincing while the last blow is still draining off the bar.
        let mood = if f.health == 0 || g.ghost[i] > f.health as f32 + 0.5 { Mood::Hurt } else { Mood::Calm };
        let look = Look { bulk: a.bulk * 0.82, size: 0.82, wind: (0.0, 0.5), whip: (0.0, 0.5), ..look_of(&a, 0.0) };
        let head = V(px + face / 2.0 + fw * 2.0, py + 13.0);
        light_from(Some(fw));
        draw_head(blip, &look, fw, head, V(head.0 - fw * 2.0, head.1 + 13.0), mood);
        light_from(None);
        // Battered under 30%: a bruise swelling under the eye and a cut on the cheek.
        if frac < 0.3 && f.health > 0 && a.build != Build::Spider {
            blip.fill_circle(head.0 + fw * 5.0, head.1 + 2.0, 2.2, BlipColor { r: 0.46, g: 0.22, b: 0.42, a: 0.75 });
            blip.fill_rect(head.0 + fw * 2.0 - 1.0, head.1 + 5.0, 3.0, 1.0, BlipColor { r: 0.80, g: 0.10, b: 0.10, a: 1.0 });
        }
        // The neck runs out of the frame; the name plate squares it off.
        blip.fill_rect(px - 2.0, py + face, face + 4.0, 3.0, INK);
        blip.draw_rect(px, py, face, face, rgb(a.accent()));
        blip.fill_rect(x - 2.0, y - 2.0, bar_w + 4.0, bar_h + 4.0, INK);
        blip.fill_rect(x, y, bar_w, bar_h, BlipColor { r: 0.35, g: 0.06, b: 0.06, a: 1.0 });
        let w = bar_w * frac;
        // Both bars empty away from the centre of the screen.
        let fx = if i == 0 { x + bar_w - w } else { x };
        let c = if frac > 0.45 { BlipColor { r: 0.95, g: 0.85, b: 0.2, a: 1.0 } }
                else if !f.enraged() && f.health > 0 { BlipColor { r: 0.95, g: 0.55, b: 0.15, a: 1.0 } }
                else { BlipColor { r: 0.95, g: 0.25, b: 0.2, a: 1.0 } };
        // What the last blow cost, draining after it.
        let lost = bar_w * ((g.ghost[i] / f.arch().health as f32).clamp(0.0, 1.0) - frac).max(0.0);
        let gx = if i == 0 { fx - lost } else { fx + w };
        blip.fill_rect(gx, y, lost, bar_h, BlipColor { r: 1.0, g: 0.92, b: 0.86, a: 1.0 });
        // Nearly out, and hitting harder for it, the bar beats: that and the glare are all that show it.
        let c = if f.enraged() && blip::blink_at(g.now, 6.0) { blend(c, BLIP_WHITE, 0.35) } else { c };
        blip.fill_rect(fx, y, w, bar_h, c);
        // A lit top edge and a shaded foot: a bar of enamel, not a rectangle.
        blip.fill_rect(fx, y, w, 3.0, blend(c, BLIP_WHITE, 0.45));
        blip.fill_rect(fx, y + bar_h - 4.0, w, 4.0, shade(c, 0.78));
        blip.draw_rect(x - 1.0, y - 1.0, bar_w + 2.0, bar_h + 2.0, blip::BLIP_CREAM);

        draw_spirit(blip, g, i, x, y + bar_h + 2.0, bar_w);

        // Full, the gauge says every other second how to spend it, where the player's own name was.
        let call = f.spirit_full() && (g.mode == Mode::Versus || i == 0) && !g.demo && g.now.rem_euclid(1.6) < 0.8;
        let name = if call { "PUNCH+KICK!" } else if i == 1 && g.shadow.is_some() { "SHADOW" } else { f.arch().name };
        let nx = if i == 0 { inset } else { WIN_W as f32 - inset - text_w(name, 2.0) };
        blip.draw_text_outlined(name, nx, y + bar_h + 12.0, 2.0, if call { blip::BLIP_GOLD } else { BLIP_WHITE }, INK);

        // Round pips: a fighter needs two, so two lamps say everything.
        for r in 0..if g.survival.is_some() { 0 } else { ROUNDS_TO_WIN } {
            // Inboard of the name, hard against the clock.
            let px = if i == 0 { x + bar_w - 10.0 - r as f32 * 14.0 } else { x + r as f32 * 14.0 };
            let lit = f.rounds > r;
            blip.fill_circle(px + 5.0, y + bar_h + 17.0, 5.5, INK);
            blip.fill_circle(px + 5.0, y + bar_h + 17.0, 4.0,
                if lit { blip::BLIP_GOLD } else { BlipColor { r: 0.25, g: 0.25, b: 0.28, a: 1.0 } });
        }
    }

    // The run's score, in a solo game: under the player's own name.
    if g.mode == Mode::Solo && !g.demo {
        blip.draw_coin(inset, 67.0, 2.0);
        blip.draw_text_outlined(&format!("{}", g.sess.score), inset + 24.0, 70.0, 2.0, PALE, INK);
    }

    let secs = g.clock.max(0.0).ceil() as i32;
    let cx = WIN_W as f32 / 2.0;
    blip.draw_panel(cx - 28.0, y - 8.0, 56.0, 38.0, 1.0);
    let tc = if secs <= 10 { BlipColor { r: 1.0, g: 0.35, b: 0.3, a: 1.0 } } else { BLIP_WHITE };
    let text = format!("{secs}");
    blip.draw_text(&text, cx - text_w(&text, 4.0) / 2.0, 20.0, 4.0, tc);

    // The stage's name gives way at the round's end to whose round it was, which is written there.
    if g.state == State::RoundEnd { return; }
    let foe = g.survival.map(|beaten| format!("FOE {}", beaten + 1));
    let stage = foe.as_deref().unwrap_or(STAGE_NAMES[g.stage % STAGES]);
    // A tight blip box: the round's calls land just under it.
    let tw = text_w(stage, 2.0);
    blip.draw_panel(cx - tw / 2.0 - 10.0, 59.0, tw + 18.0, 24.0, 1.0);
    blip.draw_text(stage, (cx - tw / 2.0).round(), 64.0, 2.0, PALE);
}

/// The spirit gauge: a thin blue bar hung under the health, filling away from the clock's side as the health does, in
/// four notches; gold and beating when it is full. The boss has none.
fn draw_spirit(blip: &Blip, g: &Game, i: usize, x: f32, y: f32, w: f32) {
    let f = &g.p[i];
    if !f.has_spirit() { return; }
    // A little shorter than the health bar, at the clock's end.
    let (w, h) = (w * 0.72, 5.0);
    let x = if i == 0 { x + w * (1.0 / 0.72 - 1.0) } else { x };
    blip.fill_rect(x - 2.0, y - 1.0, w + 4.0, h + 3.0, INK);
    blip.fill_rect(x, y, w, h, BlipColor { r: 0.08, g: 0.12, b: 0.26, a: 1.0 });
    let full = f.spirit_full();
    let lit = w * (f.spirit / SPIRIT_FULL).clamp(0.0, 1.0);
    let c = if !full { BlipColor { r: 0.30, g: 0.68, b: 1.0, a: 1.0 } }
        else if blip::blink_at(g.now, 5.0) { BLIP_WHITE } else { blip::BLIP_GOLD };
    blip.fill_rect(if i == 0 { x + w - lit } else { x }, y, lit, h, c);
    blip.fill_rect(if i == 0 { x + w - lit } else { x }, y, lit, 1.0, blend(c, BLIP_WHITE, 0.5));
    if !full { for k in 1..4 { blip.fill_rect((x + w * k as f32 / 4.0).round(), y, 1.0, h, INK); } }
}

/// A super setting off: its name across the middle of the darkened stage, flying in and settling.
pub(crate) fn draw_super(blip: &Blip, g: &Game) {
    if g.flash <= 0.0 { return; }
    let k = ((SUPER_FLASH - g.flash) / 0.16).clamp(0.0, 1.0);
    let f = g.p[g.flash_by];
    let from = if g.flash_by == 0 { -1.0 } else { 1.0 };
    let (w, mid) = (WIN_W as f32, 102.0);
    // A band in the fighter's colour behind the name, opening from the middle.
    let tall = 44.0 * k;
    blip.fill_rect(0.0, mid + 14.0 - tall / 2.0, w, tall, with_alpha(shade(rgb(f.arch().accent()), 0.55), 0.85));
    blip.fill_rect(0.0, mid + 14.0 - tall / 2.0 - 3.0, w, 3.0, BLIP_WHITE);
    blip.fill_rect(0.0, mid + 14.0 + tall / 2.0, w, 3.0, BLIP_WHITE);
    let name = f.special_name();
    stamp_at(blip, name, w / 2.0 + from * (1.0 - k) * w * 0.6, mid, 4.0, BLIP_WHITE);
}

/// The words over the fight for the current state: the round call, the
/// result, the continue count.
pub(crate) fn draw_banner(blip: &Blip, g: &Game) {
    let cy = 150.0;
    match g.state {
        State::RoundIntro => {
            // One round each: this one decides it.
            let last = g.p.iter().all(|f| f.rounds == g.rounds_to_win() - 1);
            let r = if g.survival.is_some() { g.p[1].arch().name.to_string() } else if last { "FINAL ROUND".to_string() } else { format!("ROUND {}", g.round) };
            stamp(blip, &r, cy, 4.0, blip::BLIP_GOLD);
            // How far up the ladder this is.
            if g.mode == Mode::Solo {
                let rung = if g.shadow.is_some() { "THE LAST CHALLENGER".to_string() } else { g.survival.map_or_else(|| format!("FIGHT {} OF {}", g.opponent_index + 1, RUNGS), |n| format!("{n} BEATEN - NEXT")) };
                stamp(blip, &rung, cy - 28.0, 2.0, PALE);
            }
            let left = g.phase.remaining();
            if left < 0.7 {
                // It lands big and settles.
                let sz = if left > 0.6 { 7.0 } else { 5.0 };
                stamp(blip, "FIGHT!", cy + 46.0 - (sz - 5.0) * 4.0, sz, BLIP_WHITE);
            }
        }
        State::RoundEnd => {
            stamp(blip, g.banner, cy, 5.0, blip::BLIP_GOLD);
            // The verdict lands once the slow motion is over.
            if !g.call.is_empty() && g.slow <= 0.0 {
                // (Above the banner: below it is where the fighters' heads are.)
                stamp(blip, g.call, cy - 84.0, 3.0, BLIP_WHITE);
            } else if g.slow <= 0.0 && g.result != RoundResult::Draw {
                // Whose round it was, in their colour.
                let a = g.p[(g.result == RoundResult::P2) as usize].arch();
                let name = if g.shadow.is_some() && g.result == RoundResult::P2 { "SHADOW" } else { a.name };
                stamp(blip, &format!("{name} WINS"), cy - 84.0, 3.0, rgb(a.accent()));
            }
            // The tally, once the fighters have settled.
            if g.bonus != [0; 3] && g.slow <= 0.0 {
                // The three bonuses count in one after another, and then the letter lands beside them.
                let age = ROUND_END - SLOW_MO_SECS * SLOW_MO - g.phase.remaining();
                let (x, top) = (WIN_W as f32 * 0.74, 108.0);
                blip.draw_panel(x - 92.0, top - 10.0, 218.0, 74.0, 1.0);
                for (k, name) in ["TIME", "VITAL", "STYLE"].into_iter().enumerate() {
                    let run = ((age - k as f32 * 0.2) / 0.2).clamp(0.0, 1.0);
                    if run <= 0.0 { continue; }
                    let (y, n) = (top + k as f32 * 19.0, (g.bonus[k] as f32 * run) as i32 / 100 * 100);
                    blip.draw_text(name, x - 80.0, y, 2.0, PALE);
                    let n = format!("{n}");
                    blip.draw_text(&n, x + 60.0 - text_w(&n, 2.0), y, 2.0, BLIP_WHITE);
                }
                let landed = age - 0.7;
                if landed > 0.0 {
                    let sz = if landed < 0.08 { 8.0 } else { 6.0 };
                    let letter = grade(g.bonus);
                    let c = match letter { "S" => blip::BLIP_GOLD, "A" => BlipColor { r: 1.0, g: 0.45, b: 0.35, a: 1.0 }, "B" => BlipColor { r: 0.40, g: 0.72, b: 1.0, a: 1.0 }, _ => PALE };
                    stamp_at(blip, letter, x + 95.0, top + 27.0 - sz * 4.0, sz, c);
                }
            }
        }
        State::MatchEnd => {
            stamp(blip, g.banner, cy, 4.0, blip::BLIP_GOLD);
            draw_quote(blip, g);
        }
        State::Challenger => {
            blip.draw_panel(WIN_W as f32 * 0.1, cy - 30.0, WIN_W as f32 * 0.8, 130.0, 1.0);
            // It flashes, as it always has.
            let c = if blip::blink_at(g.now, 8.0) { BLIP_YELLOW } else { BLIP_WHITE };
            stamp(blip, "HERE COMES", cy - 12.0, 4.0, c);
            stamp(blip, "A NEW CHALLENGER", cy + 34.0, 4.0, c);
        }
        State::Continue => {
            blip.draw_panel(WIN_W as f32 * 0.06, cy - 30.0, WIN_W as f32 * 0.88, 178.0, 1.0);
            stamp(blip, "CONTINUE", cy - 14.0, 4.0, blip::BLIP_GOLD);
            // The count lands big each second and settles.
            let left = g.cont.remaining();
            let sz = if left.fract() > 0.82 { 9.0 } else { 7.0 };
            let n = format!("{}", left.ceil() as i32);
            stamp(blip, &n, cy + 26.0 - (sz - 7.0) * 4.0, sz, BLIP_WHITE);
            stamp(blip, "ONE COIN - PRESS PUNCH TO FIGHT AGAIN", cy + 96.0, 2.0, PALE);
            stamp(blip, advice(&g.taken), cy + 122.0, 2.0, BLIP_YELLOW);
        }
        State::Over if g.mode == Mode::Versus => {
            // Two people played a match; one of them won it. "GAME
            // OVER" and a score belong to a run against the ladder and
            // say nothing at all about what just happened here.
            let (a, b) = (g.p[0].rounds, g.p[1].rounds);
            let (text, col) = if a > b {
                ("PLAYER 1 WINS", BlipColor { r: 1.0, g: 0.35, b: 0.35, a: 1.0 })
            } else if b > a {
                ("PLAYER 2 WINS", BlipColor { r: 0.40, g: 0.72, b: 1.0, a: 1.0 })
            } else {
                ("DRAW GAME", BLIP_YELLOW)
            };
            // On a plate, because the result sits over two fighters
            // still standing on the stage and yellow on a sunset is
            // not text, it is a smudge.
            blip.draw_panel(WIN_W as f32 * 0.1, cy - 18.0, WIN_W as f32 * 0.8, 122.0, 1.0);
            blip.draw_centered(text, cy, 4.0, col);
            blip.draw_centered(&format!("{a} - {b}"), cy + 46.0, 3.0, BLIP_WHITE);
            if !g.phase.active() {
                blip.draw_centered("PRESS PUNCH TO PLAY AGAIN", cy + 84.0, 2.0, blip::BLIP_GOLD);
            }
        }
        State::Over => {
            blip.draw_medals(g.sess.run_best(), cy - 62.0);
            stamp(blip, "GAME OVER", cy, 5.0, BlipColor { r: 0.95, g: 0.3, b: 0.3, a: 1.0 });
            let beaten = g.survival.map_or(String::new(), |n| format!("{n} BEATEN   "));
            let s = format!("{beaten}SCORE {}", g.sess.score);
            stamp(blip, &s, cy + 50.0, 2.0, BLIP_WHITE);
            if !g.phase.active() { blip.draw_centered(web::controls().pick("PRESS START", "PRESS START", "PRESS PUNCH"), cy + 86.0, 2.0, blip::BLIP_GOLD); }
        }
        State::Won => {
            blip.draw_medals(g.sess.run_best(), cy - 62.0);
            stamp(blip, "CHAMPION", cy, 5.0, blip::BLIP_GOLD);
            let s = format!("SCORE {}", g.sess.score);
            stamp(blip, &s, cy + 50.0, 2.0, BLIP_WHITE);
            if !g.phase.active() { blip.draw_centered(web::controls().pick("PRESS START", "PRESS START", "PRESS PUNCH"), cy + 86.0, 2.0, blip::BLIP_GOLD); }
        }
        _ => {}
    }
}
