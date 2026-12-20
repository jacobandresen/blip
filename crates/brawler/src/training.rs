//! Training: the fighter's three tricks and their combo, learned one at a time on a partner who only stands there.
//! There is no clock and nobody is beaten. When all are done the ladder begins.

use super::*;

/// What there is to learn: the three tricks, then the combo.
pub(crate) const LESSONS: usize = 4;
/// How long "now fight" stays up before the ladder.
pub(crate) const TRAINED_SECS: f32 = 3.0;
/// Both buttons held this long leaves.
pub(crate) const LEAVE_SECS: f32 = 1.0;
/// Left alone this long, back to the title.
pub(crate) const TRAIN_IDLE: f32 = 60.0;
/// How often the partner throws a kick for a counter to catch.
const PARTNER_EVERY: f32 = 1.6;

/// One go at training.
#[derive(Copy, Clone, Default, Debug)]
pub(crate) struct Lesson {
    pub(crate) done: [bool; LESSONS],
    /// Counting down once everything is done.
    pub(crate) over: f32,
    /// How long both buttons have been held, and how long nothing has been touched.
    pub(crate) leave: f32,
    pub(crate) idle: f32,
    partner: f32,
}

impl Lesson {
    /// The lesson to do now: the first not done.
    pub(crate) fn next(&self) -> Option<usize> { self.done.iter().position(|d| !d) }
}

impl Game {
    /// The fighter just picked, at home, with a partner.
    pub(crate) fn start_training(&mut self) {
        self.stage = home_of(self.pick);
        let partner = if self.pick == 1 { 0 } else { 1 };
        self.p = [Fighter::new(self.pick, 230.0, 1.0), Fighter::new(partner, 400.0, -1.0)];
        self.round = 1;
        self.start_round();
        self.fruit_due = false;
        self.untouched = false;
        self.state = State::Training;
        self.fade = FADE;
        // (The boss has no combo: his punch needs none.)
        self.lesson = Some(Lesson { done: [false, false, false, combo_keys(self.pick).is_none()], ..Lesson::default() });
    }
}

/// One frame of training on `inp`; `both` is both buttons held.
pub(crate) fn update_training(g: &mut Game, dt: f32, inp: Input, both: bool) {
    let Some(mut l) = g.lesson else { return };
    let touched = both || inp.left || inp.right || inp.up || inp.down || inp.any_punch() || inp.any_kick() || inp.trick.is_some();
    l.idle = if touched { 0.0 } else { l.idle + dt };
    l.leave = if both { l.leave + dt } else { 0.0 };
    l.partner += dt;
    g.clock = ROUND_SECS;
    // Nobody tires and nobody is beaten here, and the brothers come whenever they are called.
    for f in g.p.iter_mut() { f.health = f.arch().health; }
    (g.p[0].special_rest, g.p[0].dizzy) = (0.0, 0.0);
    // Punches up close stay punches while the combo is being learned.
    if l.next() == Some(3) { g.p[1].throw_rest = 0.2; }
    if g.helpers.iter().all(Option::is_none) { g.p[0].called = false; }
    let wants_a_blow = l.next().is_some_and(|n| n < 3 && g.p[0].arch().trick(n).0 == Special::Counter);
    let mut partner = Input::default();
    if wants_a_blow && l.partner > PARTNER_EVERY && g.p[1].free() {
        // (A kick: a punch up close is a throw, which a counter does not stop.)
        let (near, left) = ((g.p[1].x - g.p[0].x).abs() < attack_range(&g.p[1], MoveId::LowKick) - 6.0, g.p[1].facing < 0.0);
        (partner.kick_low, partner.left, partner.right) = (near, !near && left, !near && !left);
        if near { l.partner = 0.0; }
    }
    let was = (g.p[0].act, g.p[0].t);
    step_fight(g, dt, inp, partner);
    let me = g.p[0];
    let began = me.act == Act::Attack && (was.0 != Act::Attack || me.t < was.1);
    let did = if !began { None }
        else if me.finishing { Some(3) }
        else if me.mv == MoveId::Special && inp.trick.is_some() { Some(me.trick as usize) }
        else { None };
    if let Some(n) = did.filter(|&n| !l.done[n]) {
        l.done[n] = true;
        blip::bot::add("lessons", 1.0);
        g.snd(Sfx::Fruit);
        if l.next().is_none() { l.over = TRAINED_SECS; g.snd(Sfx::Cheer); }
    }
    g.lesson = Some(l);
    if l.leave > LEAVE_SECS || l.idle > TRAIN_IDLE { *g = fresh_game(); return; }
    if l.over > 0.0 {
        let left = l.over - dt;
        g.lesson = Some(Lesson { over: left, ..l });
        if left <= 0.0 { to_the_ladder(g); }
    }
}

/// Everything learned: the first fight, with the same fighter.
fn to_the_ladder(g: &mut Game) {
    blip::bot::add("trained", 1.0);
    g.lesson = None;
    web::spend_coin();
    g.sess.reset(1);
    g.start_match(0);
    g.announce();
}
