//! The keys: which ones each player answers to, and one frame of them as
//! the `Input` the rules read.

use super::*;
pub(crate) use blip::input::{any_held, any_pressed};

/// The keys one player answers to: a stick and two buttons. Two at one
/// keyboard get sets that never overlap (W A S D with F G; the arrows with
/// J K); alone, player one also answers to the arrows and the fire keys.
pub(crate) struct Pad {
    pub(crate) up: &'static [KeyCode],
    pub(crate) down: &'static [KeyCode],
    pub(crate) left: &'static [KeyCode],
    pub(crate) right: &'static [KeyCode],
    pub(crate) punch: &'static [KeyCode],
    pub(crate) kick: &'static [KeyCode],
}

pub(crate) static P1_ALONE: Pad = Pad {
    up: &[BLIP_KEY_W, BLIP_KEY_UP],
    down: &[BLIP_KEY_S, BLIP_KEY_DOWN],
    left: &[BLIP_KEY_A, BLIP_KEY_LEFT],
    right: &[BLIP_KEY_D, BLIP_KEY_RIGHT],
    // The generic fire keys (Space, button 2) are the low attacks, the
    // pokes you open with; C and X are the high ones.
    punch: &[BLIP_KEY_F, BLIP_KEY_SPACE],
    kick: &[BLIP_KEY_G, BLIP_KEY_BUTTON2],
};

pub(crate) static P1_SHARING: Pad = Pad {
    up: &[BLIP_KEY_W],
    down: &[BLIP_KEY_S],
    left: &[BLIP_KEY_A],
    right: &[BLIP_KEY_D],
    punch: &[BLIP_KEY_F],
    kick: &[BLIP_KEY_G],
};

pub(crate) static P2: Pad = Pad {
    up: &[BLIP_KEY_UP],
    down: &[BLIP_KEY_DOWN],
    left: &[BLIP_KEY_LEFT],
    right: &[BLIP_KEY_RIGHT],
    punch: &[BLIP_KEY_J],
    kick: &[BLIP_KEY_K],
};

/// The keys player `who` uses in this mode.
pub(crate) fn pad(mode: Mode, who: usize) -> &'static Pad {
    // Who comes first. Matching on the mode first handed player two
    // player one's keys whenever the game was in one-player mode,
    // which is every screen before the mode has been chosen.
    match (who, mode) {
        (1, _) => &P2,
        (_, Mode::Solo) => &P1_ALONE,
        _ => &P1_SHARING,
    }
}

/// A push of the stick, as the fighter faces.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum Push { Down, Toward, Back }

/// The move of the stick and the button (false punch, true kick) for each of the three tricks, the same for everybody.
pub(crate) const TRICK_KEYS: [(&[Push], bool); 3] = [
    (&[Push::Down, Push::Toward], false),
    (&[Push::Down, Push::Back], true),
    (&[Push::Back, Push::Down, Push::Toward], true),
];
/// How soon each push must follow the last, and the button the last push, in seconds: comfortable on a touch pad, and
/// too quick for walking about to make one.
pub(crate) const PUSH_GAP: f32 = 0.32;

/// The last pushes of one stick, for the tricks.
#[derive(Copy, Clone, Default)]
pub(crate) struct Motion { pushes: [Option<(Push, f32)>; 3], held: Option<Push> }

impl Motion {
    /// One frame of the stick. A diagonal is the way to the next push: down and toward after down counts as toward (a
    /// stick rolls through it), and any other counts as nothing, so a kick out of a low guard stays a sweep.
    pub(crate) fn watch(&mut self, inp: Input, facing: f32, now: f32) {
        let side = (inp.right as i32 - inp.left as i32) as f32 * facing;
        let push = match (inp.down, inp.up) {
            (_, true) => { *self = Motion::default(); return; }
            (true, _) if side == 0.0 => Some(Push::Down),
            (true, _) if side > 0.0 && self.held == Some(Push::Down) => Some(Push::Toward),
            (true, _) => return,
            _ if side > 0.0 => Some(Push::Toward),
            _ if side < 0.0 => Some(Push::Back),
            _ => None,
        };
        if push == self.held { return; }
        self.held = push;
        if let Some(p) = push { self.pushes = [self.pushes[1], self.pushes[2], Some((p, now))]; }
    }

    /// How many of the pushes of `keys` have just been made, in order.
    pub(crate) fn made(&self, keys: &[Push], now: f32) -> usize {
        (1..=keys.len()).rev().find(|&n| {
            let mut after = now;
            (0..n).rev().all(|k| self.pushes[3 - n + k].is_some_and(|(p, at)| {
                let quick = after - at <= PUSH_GAP;
                after = at;
                p == keys[k] && quick
            }))
        }).unwrap_or(0)
    }

    /// The trick this button press completes. The longest move first: the second half of the third is the first.
    pub(crate) fn trick(&self, kick: bool, now: f32) -> Option<u8> {
        (0..3u8).rev().find(|&n| {
            let (keys, button) = TRICK_KEYS[n as usize];
            button == kick && self.made(keys, now) == keys.len()
        })
    }
}

/// While a blow holds the frame: keep watching the stick, and keep a button for the frame after.
pub(crate) fn watch_frozen(g: &mut Game, who: usize) {
    watch_stick(g, who);
    let k = pad(g.mode, who);
    g.frozen[who].0 |= any_pressed(k.punch);
    g.frozen[who].1 |= any_pressed(k.kick);
}

/// The stick now, and its pushes remembered for the tricks.
fn watch_stick(g: &mut Game, who: usize) -> Input {
    let k = pad(g.mode, who);
    let inp = Input {
        left: any_held(k.left), right: any_held(k.right), up: any_held(k.up), down: any_held(k.down), ..Default::default()
    };
    g.motion[who].watch(inp, g.p[who].facing, g.now);
    inp
}

/// Player `who`'s keys as an `Input`, with the late second button of a
/// special allowed for.
pub(crate) fn human_input(g: &mut Game, who: usize) -> Input {
    let k = pad(g.mode, who);
    let mut inp = watch_stick(g, who);
    // Two buttons; the stick picks the height. Held toward the opponent a
    // punch or kick is the overhead one, otherwise the low poke (down and
    // up turn them into the sweep and the flying kick in grounded_move()).
    let toward = if g.p[who].facing > 0.0 { inp.right } else { inp.left };
    // (With what was pressed while a blow held the frame: the next of a combo is pressed just then.)
    let (held_punch, held_kick) = std::mem::take(&mut g.frozen[who]);
    let (punch, kick) = (any_pressed(k.punch) || held_punch, any_pressed(k.kick) || held_kick);
    let (plo, phi) = (punch && !toward, punch && toward);
    let (low, high) = (kick && !toward, kick && toward);
    if punch { g.punch_at[who] = g.now; }
    if kick { g.kick_at[who] = g.now; }
    // Punch and kick together inside a short window is the special: easy on a
    // stick, and in the way of no other move.
    let (pa, ka) = (g.punch_at[who], g.kick_at[who]);
    let together = (pa - ka).abs() <= 0.08 && g.now - pa.max(ka) <= 0.08
        && pa > 0.0 && ka > 0.0;
    if together {
        inp.special = true;
        g.punch_at[who] = -1.0;
        g.kick_at[who] = -1.0;
    } else if let Some(n) = (punch || kick).then(|| g.motion[who].trick(kick, g.now)).flatten() {
        inp.trick = Some(n);
        g.motion[who] = Motion::default();
    } else {
        inp.punch_low = plo;
        inp.punch_high = phi;
        inp.kick_low = low;
        inp.kick_high = high;
    }
    inp
}
