//! Everything that is not a fight: the title, the select screen, the
//! billing before a match, the bonus round, the ending and the card's poster.

use super::*;

pub(crate) fn select_info_size(text: &str, width: f32) -> f32 {
    if text_w(text, 2.0) <= width { 2.0 } else { 1.0 }
}

/// A tube's glow: a slow swell of a few percent, so a sign reads as lit
/// rather than as coloured text. No dropouts: on a sign this size they strobe.
pub(crate) fn tube(t: f32, phase: f32) -> f32 {
    0.96 + 0.04 * (t * 1.7 + phase).sin()
}

/// How long each pair of fighters holds the title screen.
pub(crate) const TITLE_TURN: f32 = 4.0;
pub(crate) const TITLE_LEFT_MOVES: [MoveId; 6] = [MoveId::HighKick, MoveId::LowKick,
    MoveId::HighPunch, MoveId::LowPunch, MoveId::Sweep, MoveId::Uppercut];
pub(crate) const TITLE_RIGHT_MOVES: [MoveId; 6] = [MoveId::Special, MoveId::JumpKick,
    MoveId::HighKick, MoveId::Sweep, MoveId::LowKick, MoveId::Uppercut];

/// One of the title's two fighters, `u` seconds into its turn: stands in,
/// shows a move, and takes the win before the next pair arrives.
pub(crate) fn title_fighter(who: usize, x: f32, facing: f32, u: f32, first: bool) -> Fighter {
    let mut f = Fighter::new(who, x, facing);
    let mv = if first { TITLE_LEFT_MOVES[who % TITLE_LEFT_MOVES.len()] }
        else { TITLE_RIGHT_MOVES[who % TITLE_RIGHT_MOVES.len()] };
    let at = (if first { 0.55 } else { 1.55 }) + (who % 4) as f32 * 0.08;
    let m = move_data(mv);
    let len = (m.startup + m.active + m.recovery) * F;
    if u >= at && u < at + len {
        f.act = Act::Attack;
        f.mv = mv;
        f.t = u - at;
    } else if u >= 2.9 {
        f.act = Act::Victory;
        f.t = u - 2.9;
    }
    f
}

/// The title screen: the sign, the whole roster under it, and two fighters at
/// a time showing what they do. It still says only what is needed to start.
pub(crate) fn draw_title(blip: &Blip, g: &Game) {
    blip.on_title();
    let now = g.now;
    // A night stage, knocked back so the sign is the brightest thing on it.
    draw_place(blip, 1, 0.0, now, Roar::QUIET);
    warm_stages(blip, &[home_of(0), home_of(1)]);
    blip.fill_rect(0.0, 0.0, WIN_W as f32, FLOOR_Y, BlipColor { r: 0.02, g: 0.01, b: 0.08, a: 0.70 });

    // Rays turning slowly behind the sign, the way a fight poster has them.
    let sign = BlipColor { r: 1.0, g: 0.16, b: 0.38, a: 1.0 };
    let (cx, cy) = (WIN_W as f32 / 2.0, 62.0);
    for j in 0..14 {
        let ang = j as f32 * std::f32::consts::TAU / 14.0 + now * 0.12;
        for k in -2..=2 {
            let a = ang + k as f32 * 0.035;
            blip.draw_line_ex(cx + a.cos() * 60.0, cy + a.sin() * 26.0,
                cx + a.cos() * 520.0, cy + a.sin() * 520.0, 9.0, with_alpha(sign, 0.05));
        }
    }

    // A new pair every few seconds, so the title shows the whole roster.
    let n = ROSTER;
    let turn = (now / TITLE_TURN) as usize;
    let u = now % TITLE_TURN;
    let pair = [turn % n, (turn + n / 2) % n];
    for (i, (x, face)) in [(66.0f32, 1.0f32), (574.0, -1.0)].into_iter().enumerate() {
        let f = title_fighter(pair[i], x, face, u, i == 0);
        draw_body(blip, &f, now, 0.0, 0.0, i, true);
    }

    let glow = tube(now, 0.0);
    for (r, a) in [(150.0f32, 0.045f32), (96.0, 0.05)] {
        soft_spot(blip, V(cx, cy + 6.0), r * 1.7, r * 1.7, with_alpha(sign, a * glow));
    }
    blip.draw_logo("BRAWLER", cx, 22.0, 9.0, blip::BLIP_HEART);
    const WORDS: [&str; 11] = ["NO", "ONE", "TWO", "THREE", "FOUR", "FIVE", "SIX", "SEVEN", "EIGHT", "NINE", "TEN"];
    let tag = format!("{} FIGHTERS   ONE CHAMPION", WORDS[ROSTER]);
    blip.draw_centered_outlined(&tag, cx, 100.0, 2.0, blip::BLIP_SEA, INK);

    // The roster, one face each, with the pair on stage lit.
    let gap = 38.0;
    let x0 = cx - gap * (n as f32 - 1.0) / 2.0;
    for (i, a) in FIGHTERS.iter().enumerate() {
        let (x, lit) = (x0 + i as f32 * gap - 17.0, pair.contains(&i));
        blip.fill_rect(x - 1.0, 122.0, 36.0, 36.0, if lit { rgb(a.accent()) } else { INK });
        blip.fill_rect(x, 123.0, 34.0, 34.0, shade(rgb(a.color), if lit { 0.75 } else { 0.35 }));
        portrait(blip, i, &PLAIN, (x, 123.0, 34.0, 34.0), 1.5, 1.0, Mood::Calm);
    }

    // The controls. Two buttons: punch, then kick; the stick picks the height. A friend plays on their own device with
    // the same keys. A phone has the deck's pads, red cap and blue, and no keys to name.
    let dim = BlipColor { r: 0.74, g: 0.78, b: 0.86, a: 1.0 };
    let body = web::controls().pick("W A S D   F PUNCH  G KICK", "STICK   RED PUNCH  BLUE KICK", "DRAG    RED PUNCH  BLUE KICK");
    let x = (WIN_W as f32 - 32.0 * 12.0) / 2.0;
    blip.draw_panel(x - 18.0, 236.0, 32.0 * 12.0 + 36.0, 64.0, 0.9);
    blip.draw_centered(body, 250.0, 2.0, dim);
    // Size 2 for the rules and the keys (at 1 a phone shows them 4px tall),
    // so the rule is cut to what fits between the two fighters.
    blip.draw_centered("TOWARD HITS HIGH   BOTH IS SPECIAL", 276.0, 2.0, dim);

    // The prompt, on the boards: the one line that has to be found. It
    // breathes with the menu line; a sign this size blinking is a strobe.
    let chosen = game_chosen(g);
    blip.draw_centered_outlined(["PRESS PUNCH TO START", "HOW MANY CAN YOU BEAT?", "PRESS PUNCH TO TRAIN"][chosen], cx, 326.0, 3.0,
        blip::BLIP_GOLD, INK);
    // The games side by side, the chosen one lit between two arrows, up and down.
    let step = 150.0;
    for (i, name) in GAMES.iter().enumerate() {
        let (x, on) = (cx + (i as f32 - 1.0) * step, i == chosen);
        let half = text_w(name, 2.0) / 2.0;
        blip.draw_text(name, (x - half).round(), 356.0, 2.0, if on { BLIP_WHITE } else { with_alpha(dim, 0.55) });
        if !on { continue; }
        for side in [-1.0f32, 1.0] {
            let (at, tip) = (x + side * (half + 11.0), 362.0 + side * (4.0 + (now * 5.0).sin()));
            blip.fill_triangle((at, tip), (at - 6.0, tip - side * 7.0), (at + 6.0, tip - side * 7.0), blip::BLIP_GOLD);
        }
    }
    if !blip::net::active() { blip.draw_ai_choice(378.0); }
    // The record to beat, when the kiosk knows of one.
    let hi = web::high_score();
    if hi > 0 {
        blip.draw_centered_outlined(&format!("HI {hi}"), cx, 306.0, 2.0, blip::BLIP_GOLD, INK);
    }
}

/// The select screen, laid out like the cabinets': a strip of faces along
/// the bottom, and above it whoever each cursor is on, standing full height
/// beside their numbers.
pub(crate) fn draw_select(blip: &Blip, g: &Game) {
    let versus = g.mode == Mode::Versus;
    // Behind them, dimmed, the home of whoever the cursor is on (in versus,
    // of player two: where that match will be), raised to the preview's floor.
    let ground = 236.0;
    let cursor = if versus { g.pick2 } else { g.pick };
    let home = home_of(cursor);
    draw_place(blip, home, ground - FLOOR_Y, g.now, Roar::QUIET);
    let cols = ROSTER.div_ceil(2);
    warm_stages(blip, &[home_of((cursor + 1) % ROSTER), home_of((cursor + ROSTER - 1) % ROSTER), home_of((cursor + cols) % ROSTER)]);
    blip.fill_rect(0.0, 0.0, WIN_W as f32, WIN_H as f32, BlipColor { r: 0.02, g: 0.02, b: 0.05, a: 0.48 });
    blip.fill_rect(0.0, 250.0, WIN_W as f32, WIN_H as f32 - 250.0, BlipColor { r: 0.03, g: 0.03, b: 0.06, a: 1.0 });
    stamp(blip, if versus { "CHOOSE YOUR FIGHTERS" } else { "CHOOSE YOUR FIGHTER" },
        20.0, 3.0, BLIP_YELLOW);
    let p1c = BlipColor { r: 1.0, g: 0.35, b: 0.35, a: 1.0 };
    let p2c = BlipColor { r: 0.40, g: 0.72, b: 1.0, a: 1.0 };
    let grey = BlipColor { r: 0.74, g: 0.77, b: 0.84, a: 1.0 };

    // The chosen fighters, drawn by the same code as in a match, so the
    // screen shows what you will control: player one on the left facing
    // right, player two mirrored.
    let sides: &[(usize, f32, f32, f32, BlipColor)] = if versus {
        &[(0, 84.0, 1.0, 164.0, p1c), (1, 556.0, -1.0, 356.0, p2c)]
    } else {
        &[(0, 214.0, 1.0, 306.0, BLIP_WHITE)]
    };
    for &(side, x, facing, tx, col) in sides {
        let who = g.picked(side);
        let a = FIGHTERS[who];
        let mut f = Fighter::new(who, x, facing);
        // Locked in, they celebrate; until then they stand in their guard.
        if g.locked[side] { f.act = Act::Victory; f.t = 1.0; }
        SECOND.set((side == 1 && g.picked(0) == g.picked(1)) || (g.locked[side] && g.costume[side]));
        draw_body(blip, &f, g.now, ground - FLOOR_Y, 0.0, side, true);
        SECOND.set(false);

        if versus {
            let lit = if g.locked[side] { 1.0 } else { 0.45 + 0.55 * (g.now * 5.0).sin().max(0.0) };
            let tag = if g.locked[side] { ["P1 READY", "P2 READY"][side] } else { ["P1", "P2"][side] };
            blip.draw_text(tag, tx, 82.0, 2.0, with_alpha(col, lit));
        }
        // A plate under the words: the stage behind them is not black.
        let plate_w = if versus { 184.0 } else { 268.0 };
        blip.fill_rect(tx - 8.0, 92.0, plate_w, 148.0, BlipColor { r: 0.02, g: 0.02, b: 0.05, a: 0.72 });
        blip.draw_text(a.name, tx, 101.0, 3.0, rgb(a.accent()));
        let info_w = plate_w - 16.0;
        // The three tricks and how to do them.
        for n in 0..3 {
            let (name, ty) = (a.trick(n).1, 139.0 + n as f32 * 19.0);
            draw_trick_keys(blip, n, tx - 6.0, ty, facing, 0);
            let room = info_w - TRICK_KEYS_W - 2.0;
            let size = select_info_size(name, room);
            blip.draw_text(name, tx + TRICK_KEYS_W + 2.0, ty - 3.5 * size, size, rgb(a.accent()));
        }
        // Show move speed, reach and damage; a full bar is the best of them.
        let stats = [("PWR", a.power / 1.28), ("SPD", a.walk / 202.0),
                     ("HP ", a.health as f32 / 120.0)];
        for (r, (label, v)) in stats.iter().enumerate() {
            let sy = 190.0 + r as f32 * 16.0;
            blip.draw_text(label, tx, sy, 2.0, grey);
            blip.fill_rect(tx + 46.0, sy, 60.0 * v.clamp(0.0, 1.0), 8.0, rgb(a.accent()));
            blip.draw_rect(tx + 46.0, sy, 60.0, 8.0, BlipColor { r: 0.3, g: 0.3, b: 0.36, a: 1.0 });
            let value = match r {
                0 => format!("{:.1}X", a.power),
                1 => format!("{:.0}", a.walk),
                _ => format!("{}", a.health),
            };
            blip.draw_text(&value, tx + 130.0, sy, 2.0, grey);
        }
    }

    // Two rows, however many there are.
    let columns = ROSTER.div_ceil(2);
    let cw = ((WIN_W as f32 - 8.0) / columns as f32 - 4.0).min(74.0).floor();
    let (ch, gap) = (44.0, 4.0);
    let x0 = (WIN_W as f32 - columns as f32 * (cw + gap) + gap) / 2.0;
    for (i, a) in FIGHTERS.iter().enumerate() {
        let x = x0 + (i % columns) as f32 * (cw + gap);
        let y0 = 250.0 + (i / columns) as f32 * (ch + gap);
        let on1 = g.pick == i;
        let on2 = versus && g.pick2 == i;
        let cx = x + cw / 2.0;
        blip.fill_rect(x, y0, cw, ch, shade(rgb(a.color), if on1 || on2 { 0.7 } else { 0.35 }));
        portrait(blip, i, &PLAIN, (x, y0, cw, ch), 2.0, 1.0, Mood::Calm);
        blip.fill_rect(x, y0 + ch - 16.0, cw, 16.0, BlipColor { r: 0.07, g: 0.07, b: 0.10, a: 1.0 });
        let name_size = select_info_size(a.name, cw - 4.0);
        blip.draw_text(a.name, cx - text_w(a.name, name_size) / 2.0, y0 + ch - 15.0, name_size,
            if on1 || on2 { BLIP_WHITE } else { BlipColor { r: 0.6, g: 0.6, b: 0.66, a: 1.0 } });
        let frame = if on1 && on2 { BLIP_WHITE }
            else if on1 { if versus { p1c } else { rgb(a.accent()) } }
            else if on2 { p2c }
            else { BlipColor { r: 0.3, g: 0.3, b: 0.35, a: 1.0 } };
        blip.draw_rect(x, y0, cw, ch, frame);
        if on1 || on2 {
            blip.draw_rect(x - 1.0, y0 - 1.0, cw + 2.0, ch + 2.0, frame);
            blip.draw_rect(x - 2.0, y0 - 2.0, cw + 4.0, ch + 4.0, frame);
        }
    }

    // The rules a player cannot find by pressing buttons, put where there is
    // nothing else to do but read them.
    blip.draw_centered("BACK GUARDS   BOTH BUTTONS: EASY SPECIAL", 348.0, 2.0, grey);
    let keys = web::controls() == web::Controls::Keys;
    // (A kick to confirm is the fighter in the other colours.)
    let prompt = if !versus { if keys { "ARROWS CHOOSE  F START  G OTHER COLOURS" } else { "PUNCH START   KICK: OTHER COLOURS" } }
        else if !g.locked[0] || !g.locked[1] { "PUNCH LOCKS IN   KICK: OTHER COLOURS" }
        else { "FIGHT" };
    blip.draw_centered(prompt, 374.0, 2.0, BLIP_WHITE);
}

/// The kiosk card's picture: the first fighter of the
/// roster in a flying kick, out of a burst in his own red. Drawn small and
/// enlarged by the script, so it keeps the game's pixels.
pub(crate) fn draw_poster(blip: &Blip, g: &Game) {
    let c = |r: f32, g: f32, b: f32| BlipColor { r, g, b, a: 1.0 };
    let (w, h) = (WIN_W as f32, WIN_H as f32);
    blip.fill_rect(0.0, 0.0, w, h, c(0.30, 0.05, 0.07));
    // The burst comes from behind his back foot, where the kick started.
    let from = V(250.0, 250.0);
    blip.fill_sunburst(from.0, from.1, 18, 0.12, 620.0, [c(0.80, 0.15, 0.12), c(0.56, 0.08, 0.10)]);
    blip.fill_circle(from.0, from.1, 30.0, c(1.0, 0.86, 0.40));
    blip.fill_circle(from.0, from.1, 18.0, BLIP_WHITE);

    let mut f = Fighter::new(0, 300.0, 1.0);
    f.y = FLOOR_Y - 96.0;
    f.act = Act::Attack;
    f.shown.act = Act::Attack;
    f.mv = MoveId::FlyingKick;
    let m = move_data(MoveId::FlyingKick);
    f.t = (m.startup + m.active * 0.5) * F;
    draw_body(blip, &f, g.now, 0.0, 0.0, 0, false);
    // Where the heel is going.
    let hit = Spark { x: f.x + 96.0, y: f.y - 44.0, ttl: 0.12, life: 0.26, blocked: false };
    draw_splash(blip, &hit);
}

/// A framed head and shoulders, `pw` square with its top-left at
/// (`cx - pw / 2`, `py`), looking away from `side`.
pub(crate) fn draw_bust(blip: &Blip, who: usize, cx: f32, py: f32, pw: f32, side: f32, back: BlipColor, mood: Mood) {
    let (a, x) = (&FIGHTERS[who], cx - pw / 2.0);
    blip.fill_rect(x - 4.0, py - 4.0, pw + 8.0, pw + 8.0, INK);
    blip.fill_rect(x, py, pw, pw, back);
    portrait(blip, who, &PLAIN, (x, py, pw, pw), 1.9, -side, mood);
    blip.draw_rect(x, py, pw, pw, rgb(a.accent()));
    blip.draw_rect(x - 1.0, py - 1.0, pw + 2.0, pw + 2.0, rgb(a.accent()));
}

/// What each fighter has to say over a beaten opponent, in two lines.
pub(crate) const QUOTES: [[&str; 2]; ROSTER] = [
    ["A GOOD FIGHT.", "TRAIN HARD AND FIND ME AGAIN."],
    ["I CRUSH ROCKS FOR BREAKFAST.", "YOU WERE DESSERT."],
    ["TOO SLOW.", "THE WIND WAS ON MY SIDE."],
    ["KEEP UP.", "THE NEXT KICK IS ALREADY COMING."],
    ["YOUR DEFEAT WAS INEVITABLE.", "I MERELY CHOSE THE HOUR."],
    ["MISSION COMPLETE.", "YOU NEVER SAW ME COMING."],
    ["STAND TALL.", "EVEN WHEN THE EARTH DISAGREES."],
    ["THE BLOCK RAISED ME.", "THE BELL SETTLES IT."],
    ["NO STYLE IS THE STYLE.", "YOU FOUGHT A SHAPE. I WAS WATER."],
    ["KICK FIRST.", "THE QUESTIONS CAN WAIT."],
];

/// DRAKE's word over a beaten opponent: one of five, by who it was.
fn drake_quote(loser: usize) -> [&'static str; 2] {
    const SAYS: [[&str; 2]; 5] = [
        ["NO STYLE IS THE STYLE.", "YOU FOUGHT A SHAPE. I WAS WATER."],
        ["TEN THOUSAND KICKS, ONCE?", "I DRILLED ONE KICK FOR YEARS."],
        ["STOP THINKING.", "FEEL IT COMING. THEN MOVE."],
        ["I POINTED AT THE MOON.", "YOU WATCHED MY FINGER."],
        ["EMPTY YOUR CUP", "BEFORE YOU ASK FOR MORE."],
    ];
    SAYS[loser % SAYS.len()]
}

/// The winner's word on the match, along the foot of the screen.
pub(crate) fn draw_quote(blip: &Blip, g: &Game) {
    let (a, b) = (g.p[0].rounds, g.p[1].rounds);
    if a == b { return; }
    let who = g.p[if a > b { 0 } else { 1 }].who;
    let arch = &FIGHTERS[who];
    // On the floor in front of the fighters, clear of their feet.
    let (top, pw) = (FLOOR_Y + 12.0, 50.0);
    blip.fill_rect(0.0, top - 8.0, WIN_W as f32, WIN_H as f32 - top + 8.0,
        BlipColor { r: 0.02, g: 0.02, b: 0.05, a: 0.90 });
    blip.fill_rect(0.0, top - 8.0, WIN_W as f32, 2.0, rgb(arch.accent()));
    draw_bust(blip, who, 52.0, top, pw, -1.0, shade(rgb(arch.accent()), 0.4), Mood::Happy);
    blip.draw_text(arch.name, 96.0, top - 1.0, 1.0, rgb(arch.accent()));
    // DRAKE has a word for each opponent, not one line for all of them.
    let loser = g.p[if a > b { 1 } else { 0 }].who;
    let lines = if formless(who) { drake_quote(loser) } else { QUOTES[who] };
    for (k, line) in lines.iter().enumerate() {
        blip.draw_text(line, 96.0, top + 12.0 + k as f32 * 20.0, 2.0, BLIP_WHITE);
    }
}

/// The bonus round: the fighter, the barrels, the clock and the count.
pub(crate) fn draw_bonus(blip: &Blip, g: &Game) {
    draw_stage(blip, g);
    draw_targets(blip, g, g.shake_px());
    draw_fighter(blip, g, 0);
    for s in g.hitspark.iter().filter(|s| s.ttl > 0.0) { draw_splash(blip, s); }

    stamp(blip, if formless(g.p[0].who) && !g.wrecking() { "BREAK THE BOARDS" } else { "BONUS ROUND" }, 14.0, 3.0, BLIP_YELLOW);
    // (Enter the Dragon's line, under DRAKE's.)
    if formless(g.p[0].who) && !g.wrecking() {
        // (Either side of the clock, which stood on it.)
        let (left, mid) = ("BOARDS DON'T", WIN_W as f32 / 2.0);
        blip.draw_text(left, mid - 34.0 - text_w(left, 1.0), 58.0, 1.0, PALE);
        blip.draw_text("HIT BACK", mid + 34.0, 58.0, 1.0, PALE);
    }
    let grey = PALE;
    blip.draw_text(&format!("SCORE {}", g.sess.score), 16.0, 16.0, 1.0, grey);
    let down = g.barrels.iter().filter(|b| b.broke_t >= 0.0).count();
    if g.bonus_done > 0.0 {
        stamp(blip, &format!("{} OF {}", down, g.bonus_total), 110.0, 5.0, BLIP_WHITE);
        if g.bonus[0] > 0 {
            stamp(blip, "PERFECT", 166.0, 4.0, BLIP_YELLOW);
            stamp(blip, &format!("BONUS {}", g.bonus[0]), 206.0, 2.0, grey);
        }
    } else {
        let secs = g.clock.max(0.0).ceil() as i32;
        let hurry = if secs <= 5 { BlipColor { r: 1.0, g: 0.35, b: 0.3, a: 1.0 } } else { BLIP_WHITE };
        stamp(blip, &format!("{secs}"), 46.0, 4.0, hurry);
        if g.clock > BONUS_SECS - 1.8 {
            let falling = g.barrels.iter().any(|b| b.rolls);
            stamp(blip, if g.wrecking() { "WRECK THE CAR!" } else if falling { "SMASH THEM AS THEY FALL!" } else { "BREAK THE BARRELS!" }, 110.0, 3.0, BLIP_WHITE);
        }
    }
}

/// Where the `k`th of `beaten` stands at the ending: half in a line to the champion's left, the rest to
/// the right, each line running from the stage's edge to 70 px short of the middle.
pub(crate) fn ending_place(k: usize, beaten: usize) -> f32 {
    let w = WIN_W as f32;
    let left = beaten.div_ceil(2);
    let (i, count, from, to) = if k < left { (k, left, 22.0, w / 2.0 - 70.0) }
        else { (k - left, beaten - left, w / 2.0 + 70.0, w - 22.0) };
    from + (to - from) * (i as f32 + 0.5) / count.max(1) as f32
}

/// What became of each champion, in a line.
const ENDINGS: [&str; ROSTER] = [
    "THE ROAD GOES ON. THERE IS ALWAYS SOMEBODY STRONGER.",
    "THE BELT COMES HOME TO THE DOCKS.",
    "GROUNDED NO LONGER. SHE FLIES AT DAWN.",
    "SHE TAKES THE NIGHT TRAIN HOME. JUSTICE NEVER RESTS.",
    "THE GENERAL SALUTES. FOR ONCE, THE CROWD DOES NOT.",
    "THE BERET IS ON THE HOOK BEFORE ANYBODY NOTICES.",
    "THE BRONZE BELT IS HEAVY. SHE CARRIES IT LIGHTLY.",
    "THE LOWRIDER ROLLS HOME UNDER THE DUSK LIGHT.",
    "HE OPENS A SCHOOL WITH NO NAME ON THE DOOR. THE LINE GOES ROUND THE BLOCK.",
    "HE OPENS A KARATE SCHOOL. THE BOW AT THE DOOR IS NOT OPTIONAL.",
];

/// The ladder cleared: the champion at home with a fist in the air, everyone
/// who was beaten bowing in turn along the back, and paper coming down.
pub(crate) fn draw_ending(blip: &Blip, g: &Game) {
    let (w, n) = (WIN_W as f32, ROSTER);
    let home = home_of(g.pick);
    // The crowd going up again and again, a new roar every 2.6 s.
    let roar = Roar { at: g.now - g.now.rem_euclid(2.6), loud: 0.3, n: (g.now / 2.6) as u32 };
    draw_place(blip, home, 0.0, g.now, roar);

    // The others in two lines either side of the champion, facing in, spaced to fit however many there
    // are. (Nine fixed places ran out when the roster grew past ten, and the ending panicked.)
    for (k, who) in (1..n).map(|j| (g.pick + j) % n).enumerate() {
        let x = ending_place(k, n - 1);
        let mut f = Fighter::new(who, x, if x < w / 2.0 { 1.0 } else { -1.0 });
        f.act = Act::Bow;
        f.shown.act = Act::Bow;
        f.bows = true;
        // A wave of bows running along the line.
        f.t = (g.now * 0.8 + k as f32 * 0.22).rem_euclid(2.4);
        draw_body(blip, &f, g.now, 0.0, 0.0, k, true);
    }
    let mut champ = Fighter::new(g.pick, w / 2.0, 1.0);
    champ.act = Act::Victory;
    champ.shown.act = Act::Victory;
    champ.t = 1.0 + g.now;
    // DRAKE's ending is Fist of Fury's: frozen at the top of a flying kick, the picture gone to sepia.
    let freeze = formless(g.pick);
    if freeze {
        let m = champ.scaled(move_data(MoveId::FlyingKick));
        champ.act = Act::Attack;
        champ.shown.act = Act::Attack;
        champ.mv = MoveId::FlyingKick;
        // (Low enough to clear the lines of text above.)
        champ.y = FLOOR_Y - 58.0;
        champ.vy = 0.0;
        champ.vx = FLY_SPEED;
        champ.t = (m.startup + m.active * 0.5) * F;
    }
    draw_body(blip, &champ, g.now, 0.0, 0.0, 0, true);
    if freeze {
        blip.fill_rect(0.0, 0.0, w, WIN_H as f32, BlipColor { r: 0.44, g: 0.30, b: 0.14, a: 0.32 });
    }

    // Paper, in everybody's colours.
    for i in 0..70 {
        let who = &FIGHTERS[i % n];
        let fall = 34.0 + scatter(i, 0xc1) * 40.0;
        let y = (scatter(i, 0xc2) * 420.0 + g.now * fall).rem_euclid(420.0) - 10.0;
        let x = scatter(i, 0xc3) * w + (g.now * 2.0 + i as f32).sin() * 10.0;
        let flat = ((g.now * 6.0 + i as f32 * 1.3).sin() * 0.5 + 0.5) * 4.0 + 1.0;
        blip.fill_rect(x, y, 5.0, flat, rgb(if i % 2 == 0 { who.trim } else { who.color }));
    }

    stamp(blip, "CHAMPION", 34.0, 6.0, BLIP_YELLOW);
    stamp(blip, FIGHTERS[g.pick].name, 92.0, 3.0, rgb(FIGHTERS[g.pick].accent()));
    // The score counts from the last continue, so say how the run went.
    let run = match g.continues {
        _ if g.shadow == Some(true) => "NO CONTINUES, AND NOT EVEN A SHADOW LEFT".to_string(),
        0 => "THE WHOLE LADDER WITHOUT A CONTINUE".to_string(),
        1 => "SCORE SINCE THE CONTINUE".to_string(),
        n => format!("{n} CONTINUES"),
    };
    // A run that beats the kiosk's record says so.
    let hi = web::high_score();
    let s = if hi > 0 && g.sess.score > hi { format!("NEW RECORD {}", g.sess.score) }
            else { format!("SCORE {}", g.sess.score) };
    stamp(blip, &s, 126.0, 2.0, BLIP_WHITE);
    stamp(blip, ENDINGS[g.pick], 162.0, 1.0, BLIP_WHITE);
    stamp(blip, &run, 148.0, 1.0, if g.continues == 0 { BLIP_YELLOW } else { BlipColor { r: 0.8, g: 0.8, b: 0.86, a: 1.0 } });
    // The end credits, a card at a time.
    let (what, whose) = CREDITS[(g.now / 3.5) as usize % CREDITS.len()];
    stamp(blip, what, 336.0, 1.0, PALE);
    stamp(blip, whose, 347.0, 2.0, BLIP_WHITE);
    if !g.phase.active() && blip::blink_at(g.now, 2.0) {
        stamp(blip, web::controls().pick("PRESS START", "PRESS PUNCH", "PRESS PUNCH"), 372.0, 2.0, BLIP_YELLOW);
    }
}

/// Who gave what the fighters are made of (the files by name: CREDITS.md).
const CREDITS: [(&str, &str); 4] = [
    ("KARATE, BOXING AND KICKS WERE RECORDED AT", "CMU GRAPHICS LAB  MOCAP.CS.CMU.EDU"),
    ("MARTIAL ARTS WERE RECORDED AT", "ACCAD, THE OHIO STATE UNIVERSITY"),
    ("THE FALLS AND THE JUMP KICKS WERE RECORDED AT", "CMU GRAPHICS LAB  MOCAP.CS.CMU.EDU"),
    ("BODIES AND CLOTHES ARE BY", "THE MAKEHUMAN COMMUNITY"),
];

/// The billing before a match: the two fighters, where they meet, and in a
/// solo run the whole ladder with the ones already beaten struck out.
pub(crate) fn draw_vs(blip: &Blip, g: &Game) {
    let (w, h) = (WIN_W as f32, WIN_H as f32);
    let age = VS_SECS - g.phase.remaining();
    let who = [g.p[0].arch(), g.p[1].arch()];
    let grey = PALE;

    // Each side leans to its fighter's colour, the left warm and the right
    // cold, so two of a kind still stand on different ground.
    let warm = BlipColor { r: 0.75, g: 0.16, b: 0.12, a: 1.0 };
    let cold = BlipColor { r: 0.12, g: 0.26, b: 0.70, a: 1.0 };
    let tint = [blend(rgb(who[0].accent()), warm, 0.6), blend(rgb(who[1].accent()), cold, 0.6)];
    // Under the colours, where they are about to meet: the stage itself,
    // its floor under the two of them.
    draw_place(blip, g.stage, 302.0 - FLOOR_Y, g.now, Roar::QUIET);
    let slant = 0.24;
    let edge = |y: f32| w / 2.0 + (h / 2.0 - y) * slant;
    for row in 0..(h as i32 / 2) {
        let y = row as f32 * 2.0;
        let k = 0.22 + 0.26 * y / h;
        blip.fill_rect(0.0, y, edge(y), 2.0, with_alpha(shade(tint[0], k), 0.80));
        blip.fill_rect(edge(y), y, w - edge(y), 2.0, with_alpha(shade(tint[1], k), 0.80));
    }
    stroke(blip, V(edge(0.0), 0.0), V(edge(h), h), 5.0, 5.0, INK);
    stroke(blip, V(edge(0.0), 0.0), V(edge(h), h), 1.5, 1.5, BLIP_WHITE);

    // A portrait each, sliding in from the wings, and the fighters themselves
    // squaring up under the letters.
    let off = (1.0 - (age / 0.35).min(1.0)).powi(2) * 260.0;
    let (pw, py) = (128.0, 44.0);
    let ground = 302.0;
    for i in 0..2 {
        let side = if i == 0 { -1.0 } else { 1.0 };
        let a = &who[i];
        let cx = w / 2.0 + side * (218.0 + off);
        draw_bust(blip, g.p[i].who, cx, py, pw, side, shade(tint[i], 0.75), Mood::Calm);
        let shadow = i == 1 && g.shadow.is_some();
        if shadow { blip.fill_rect(cx - pw / 2.0, py, pw, pw, with_alpha(INK, 0.7)); }
        blip.fill_rect(cx - pw / 2.0 - 4.0, py + pw, pw + 8.0, 34.0, INK);
        if g.mode == Mode::Versus {
            let label = if i == 0 { "PLAYER 1" } else { "PLAYER 2" };
            blip.draw_text(label, cx - text_w(label, 1.0) / 2.0, py - 16.0, 1.0, grey);
        }
        let name = if shadow { "SHADOW" } else { a.name };
        blip.draw_text(name, cx - text_w(name, 3.0) / 2.0, py + pw + 6.0, 3.0, BLIP_WHITE);
        // DRAKE's billing carries his creed under the name.
        if formless(g.p[i].who) {
            let creed = "NO WAY AS WAY";
            blip.draw_text(creed, cx - text_w(creed, 1.0) / 2.0, py + pw + 38.0, 1.0, BLIP_YELLOW);
        }

        let f = Fighter::new(g.p[i].who, w / 2.0 + side * (64.0 + off), -side);
        SHADOW.set(shadow);
        draw_body(blip, &f, g.now, ground - FLOOR_Y, 0.0, i, true);
        SHADOW.set(false);
    }

    // It lands big and settles.
    if age > 0.35 {
        let sz = if age < 0.45 { 11.0 } else { 8.0 };
        stamp_at(blip, "VS", w / 2.0, 62.0 - (sz - 8.0) * 4.0, sz, BLIP_YELLOW);
        let (a, b) = (g.p[0].who, g.p[1].who);
        // DRAKE meeting LANCER: a kicker against a fighter of no style.
        let duelist = |w: usize| FIGHTERS[w].build == Build::Duelist;
        if (formless(a) && duelist(b)) || (formless(b) && duelist(a)) {
            stamp_at(blip, "STYLE VS STYLE", w / 2.0, 140.0, 2.0, BLIP_WHITE);
        }
    }
    let stage = STAGE_NAMES[g.stage % STAGES];
    let place = if g.shadow.is_some() { "THE LAST CHALLENGER".to_string() } else if g.survival.is_some() { format!("SURVIVAL - {stage}") } else if g.mode == Mode::Solo { format!("FIGHT {} OF {} - {stage}", g.opponent_index + 1, RUNGS) } else { stage.to_string() };
    stamp(blip, &place, 14.0, 2.0, grey);
    if g.mode != Mode::Solo { return; }

    // The ladder: everyone still to come, and a cross through the beaten.
    let (cw, gap) = (40.0, 6.0);
    let x0 = (w - RUNGS as f32 * cw - (RUNGS as f32 - 1.0) * gap) / 2.0;
    let y0 = 342.0;
    for (rung, foe) in g.build_ladder().into_iter().enumerate() {
        let a = &FIGHTERS[foe];
        let x = x0 + rung as f32 * (cw + gap);
        let (beaten, next) = (rung < g.opponent_index, rung == g.opponent_index);
        blip.fill_rect(x - 2.0, y0 - 2.0, cw + 4.0, cw + 4.0, INK);
        blip.fill_rect(x, y0, cw, cw, shade(rgb(a.color), 0.4));
        portrait(blip, foe, &PLAIN, (x, y0, cw, cw), 1.5, -1.0, if beaten { Mood::Hurt } else { Mood::Calm });
        blip.fill_rect(x - 2.0, y0 + cw, cw + 4.0, 4.0, INK);
        if beaten {
            blip.fill_rect(x, y0, cw, cw, with_alpha(INK, 0.55));
            let red = BlipColor { r: 0.95, g: 0.25, b: 0.2, a: 1.0 };
            stroke(blip, V(x + 7.0, y0 + 7.0), V(x + cw - 7.0, y0 + cw - 7.0), 2.2, 2.2, red);
            stroke(blip, V(x + cw - 7.0, y0 + 7.0), V(x + 7.0, y0 + cw - 7.0), 2.2, 2.2, red);
        }
        let lit = next && blip::blink_at(g.now, 5.0);
        let frame = if lit { BLIP_YELLOW } else if next { BLIP_WHITE }
            else { BlipColor { r: 0.3, g: 0.3, b: 0.35, a: 1.0 } };
        blip.draw_rect(x, y0, cw, cw, frame);
        if next { blip.draw_rect(x - 1.0, y0 - 1.0, cw + 2.0, cw + 2.0, frame); }
    }
    stamp(blip, if g.shadow.is_some() { "IT KNOWS EVERYTHING YOU KNOW" } else { tip(g.opponent_index) }, y0 - 24.0, 2.0, BLIP_YELLOW);
}
