//! The letters: every room has one, and two monsters in one pop let another go. A letter bubble sinks from the ceiling
//! through the other half of the room, for anyone to catch. With all four of BLIP the room has a treat: every monster
//! turns into a sweet, and everyone gets a heart.

use super::*;

pub(super) const WORD: [&str; 4] = ["B", "L", "I", "P"];
const LETTER_PTS: i32 = 2000;
const TREAT_PTS: i32 = 10_000;
const LETTER_R: f32 = 20.0;
/// Down the whole room in 12 s: slow enough to be waited for on any platform.
const SINK: f32 = 44.0;
/// Seconds into a room its own letter comes. Pairs alone gave the bot one or two letters in two minutes.
const ROOM_LETTER: f32 = 12.0;
/// Seconds it waits on the floor.
const RESTS: f32 = 5.0;
/// Seconds of confetti and banner, nobody hurt, before the room counts as cleared.
pub(super) const TREAT_SECS: f32 = 4.0;

#[derive(Clone, Copy)]
pub(super) struct Letter { pub which: usize, pub x: f32, pub y: f32, pub t: f32, pub rest: f32 }

/// The word so far, the letters in the air (they go on into the next round), and the treat.
#[derive(Default)]
pub(super) struct Letters { pub have: [bool; 4], pub afloat: Vec<Letter>, pub words: i32, pub treat: f32 }

/// The next letter that is neither had nor in the air, in the other half of the room from x.
pub(super) fn let_go(g: &mut Game, x: f32, sfx: &Sounds) {
    let l = &mut g.letters;
    let Some(which) = (0..4).find(|&k| !l.have[k] && l.afloat.iter().all(|a| a.which != k)) else { return };
    let half = WIN_W as f32 / 2.0;
    let inward = blip::rand_range_f32(60.0, half - 70.0);
    let x = if x > half { inward } else { WIN_W as f32 - inward };
    l.afloat.push(Letter { which, x, y: HUD + TILE + LETTER_R, t: 0.0, rest: RESTS });
    play_sfx_volume(&sfx.sparkle, 0.8);
    blip::bot::add("letters", 1.0);
}

pub(super) fn sway(l: &Letter) -> f32 { l.x + (l.t * 1.6).sin() * 14.0 }

pub(super) fn update(g: &mut Game, dt: f32, sfx: &Sounds) {
    g.letters.treat = (g.letters.treat - dt).max(0.0);
    if g.state == State::Play && g.round_t >= ROOM_LETTER && g.round_t - dt < ROOM_LETTER {
        let x = g.p[usize::from(!g.p[0].alive)].cx();
        let_go(g, x, sfx);
    }
    let floor = WIN_H as f32 - TILE - LETTER_R;
    for i in (0..g.letters.afloat.len()).rev() {
        let l = &mut g.letters.afloat[i];
        l.t += dt;
        if l.y < floor { l.y = (l.y + SINK * dt).min(floor); } else { l.rest -= dt; }
        let l = *l;
        let by = g.p.iter().position(|p| {
            p.joined && p.alive && p.dead_t <= 0.0 && (p.cx() - sway(&l)).hypot(p.cy() - l.y) < LETTER_R + 15.0
        });
        if let Some(pi) = by {
            g.letters.afloat.remove(i);
            catch(g, pi, &l, sfx);
        } else if l.rest <= 0.0 {
            g.letters.afloat.remove(i);
        }
    }
}

fn pay(g: &mut Game, pi: usize, value: i32, x: f32, y: f32) {
    g.p[pi].score += value;
    g.pops.push(Popup { x, y, t: 0.0, value, c: rgba(1.0, 0.95, 0.6, 1.0) });
}

fn catch(g: &mut Game, pi: usize, l: &Letter, sfx: &Sounds) {
    g.letters.have[l.which] = true;
    pay(g, pi, LETTER_PTS, sway(l), l.y);
    g.burst(sway(l), l.y, 14, rgba(1.0, 0.85, 0.95, 1.0), 110.0, true);
    play_sfx(&sfx.fruit);
    blip::bot::add("letters_caught", 1.0);
    if g.letters.have.contains(&false) { return; }
    // The whole word.
    g.letters.have = [false; 4];
    g.letters.words += 1;
    g.letters.treat = TREAT_SECS;
    let words = g.letters.words;
    pay(g, pi, TREAT_PTS * words, sway(l), l.y - 18.0);
    share_heart(g);
    g.shots.clear();
    g.skull.active = false;
    for p in &mut g.p { p.safe = p.safe.max(TREAT_SECS); }
    let caught: Vec<(f32, f32)> = g.bubbles.iter_mut().filter(|b| b.active && b.trapped.is_some())
        .map(|b| { b.active = false; (b.x, b.y) }).collect();
    let free: Vec<(f32, f32)> = g.enemies.iter_mut().filter(|e| e.active && e.pop_in >= 1.0)
        .map(|e| { e.active = false; (e.x + E_W / 2.0, e.y + E_H / 2.0) }).collect();
    for (x, y) in caught.into_iter().chain(free) {
        g.fruits.push(Fruit { x: x - 8.0, y: y - 8.0, vx: 0.0, vy: -160.0, kind: 1, t: 0.0, on_ground: false, active: true });
        g.burst(x, y, 10, rgba(1.0, 0.8, 0.9, 1.0), 90.0, true);
    }
    play_sfx(&sfx.won);
    blip::bot::add("words", 1.0);
}

/// A letter in its bubble; it blinks before it goes.
pub(super) fn draw(blip: &Blip, g: &Game) {
    for l in &g.letters.afloat {
        if l.rest < 1.5 && blip::blink(6.0) { continue; }
        let (x, y) = (sway(l), l.y);
        let r = LETTER_R + (l.t * 3.0).sin() * 0.8;
        draw_glass(x, y, r, r, l.which % 2, 0.4, hsv(l.which as f32 * 0.22 + 0.9, 0.5, 1.0, 1.0));
        soft(blip, WORD[l.which], x - 7.0, y - 10.0, 3.0, (255, 226, 120), 1.0);
    }
}

/// The word in the top bar: the letters had are lit.
pub(super) fn draw_word(blip: &Blip, g: &Game, x: f32, y: f32) {
    for (k, letter) in WORD.iter().enumerate() {
        let lit = g.letters.have[k] || g.letters.treat > 0.0;
        soft(blip, letter, x + k as f32 * 14.0, y, 2.0, if lit { PEACH } else { CREAM }, if lit { 1.0 } else { 0.25 });
    }
}
