//! What one fight sounds like: the two fighters' own blows and voices, several takes of each, heard where they meet. The device
//! makes them as the fight is announced, one a frame; all of them, for everybody everywhere, would be a hundred megabytes to download.

use crate::around;
use crate::moves::{DRIVEBY_BEAT, DRIVEBY_COMES, DRIVEBY_ROUNDS};
use crate::roster::{ROSTER, STAGES};
use crate::tunes::foley::{self, Hand, Place, SWING, WHISH};
use crate::voice::{self, Cry};
use blip::audio::LateSound;
use std::cell::Cell;

/// A kind of sound a fight is made of. First a fighter's own, then what belongs to the place.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Take {
    Said(Cry),
    /// A light blow, by the step of the combo it lands in; a heavy one; the same with a foot.
    Jab(usize), Heavy, Kick, BigKick,
    /// The air ahead of a quick limb, and of one with the body behind it; the cloth snapping as a leg unfolds.
    Air, BigAir, Cloth,
    Block, Fall, Land, Step,
    /// Something in the body giving way.
    Crack,
    /// All of it thrown against what stands at the end of the stage.
    Slam,
    /// MACK's friends pulling up, and out of the window.
    Car, Uzi,
    /// The place itself (`around.rs`): its bed, to loop, the four things heard there now and then, and the people watching.
    Bed, Around(usize), Crowd,
}

/// How many takes of each: of what every fighter has for themselves, and of what the place has.
pub(crate) const OWN: [(Take, usize); 18] = [
    (Take::Jab(0), 3), (Take::Jab(1), 3), (Take::Jab(2), 3), (Take::Heavy, 3), (Take::Kick, 3), (Take::BigKick, 3),
    (Take::Said(Cry::Breath), 2), (Take::Said(Cry::Kiai), 5), (Take::Said(Cry::Grunt), 4), (Take::Said(Cry::Hurt), 3), (Take::Said(Cry::Last), 1),
    (Take::Said(Cry::Pant), 4), (Take::Said(Cry::Groan), 3), (Take::Said(Cry::Growl), 3), (Take::Said(Cry::Fear), 2),
    (Take::Air, 3), (Take::BigAir, 2), (Take::Cloth, 2),
];
pub(crate) const SHARED: [(Take, usize); 14] = [
    (Take::Bed, 1), (Take::Block, 3), (Take::Fall, 2), (Take::Land, 2), (Take::Step, 3), (Take::Crack, 3), (Take::Slam, 3), (Take::Car, 1), (Take::Uzi, 1),
    (Take::Crowd, 3), (Take::Around(0), 2), (Take::Around(1), 2), (Take::Around(2), 2), (Take::Around(3), 2),
];

/// What each fighter hits with, in the roster's order.
const HANDS: [Hand; ROSTER] = [
    // RYUKA: bare knuckles out of a heavy sleeve.
    Hand { thud: 370.0, stick: 1.0, cloth: 1.7, chest: 1.0, ring: 0.0 },
    // BRUTUS: slabs.
    Hand { thud: 262.0, stick: 0.68, cloth: 0.9, chest: 1.7, ring: 0.0 },
    // KESTREL: the quick sharp one.
    Hand { thud: 455.0, stick: 1.25, cloth: 0.8, chest: 0.7, ring: 0.0 },
    // JADE: an open hand.
    Hand { thud: 425.0, stick: 0.95, cloth: 1.2, chest: 0.8, ring: 0.0 },
    // REGENT: gloves and boots.
    Hand { thud: 298.0, stick: 0.85, cloth: 0.7, chest: 1.35, ring: 0.0 },
    // KITE
    Hand { thud: 405.0, stick: 1.15, cloth: 0.55, chest: 0.8, ring: 0.0 },
    // AURELIA: bronze on the forearms.
    Hand { thud: 340.0, stick: 0.9, cloth: 0.7, chest: 1.1, ring: 1900.0 },
    // MACK: a boxer's hands, taped: all weight and hardly any crack.
    Hand { thud: 225.0, stick: 0.36, cloth: 0.35, chest: 1.6, ring: 0.0 },
    // DRAKE: the loudest sticks in Hong Kong.
    Hand { thud: 480.0, stick: 1.6, cloth: 0.7, chest: 0.85, ring: 0.0 },
    // LANCER
    Hand { thud: 322.0, stick: 1.1, cloth: 1.4, chest: 1.3, ring: 0.0 },
];

/// The stages, to the ear, in their order.
const PLACES: [Place; STAGES] = [
    // THE DOCKS: planks over water, sheds across it.
    Place { deep: 85.0, knock: 210.0, hollow: 1.0, grit: 0.1, walls: [(0.110, 0.20), (0.190, 0.10)], hall: (0.5, 0.06), ends: (230.0, 0.9, 0.0) },
    // MOONLIT TEMPLE: flagstones and a courtyard's walls.
    Place { deep: 100.0, knock: 420.0, hollow: 0.1, grit: 0.15, walls: [(0.140, 0.14), (0.0, 0.0)], hall: (1.1, 0.12), ends: (190.0, 0.35, 0.0) },
    // THE AIR BASE: concrete, and a hangar open behind it.
    Place { deep: 95.0, knock: 330.0, hollow: 0.0, grit: 0.35, walls: [(0.160, 0.20), (0.310, 0.12)], hall: (1.4, 0.09), ends: (320.0, 0.0, 0.0) },
    // THE ROOFTOP: tar and gravel, and nothing to give it back but the block across the street.
    Place { deep: 78.0, knock: 180.0, hollow: 0.35, grit: 0.8, walls: [(0.230, 0.09), (0.0, 0.0)], hall: (0.0, 0.0), ends: (300.0, 0.25, 0.0) },
    // THE HOOD: asphalt between brick walls.
    Place { deep: 90.0, knock: 280.0, hollow: 0.0, grit: 0.5, walls: [(0.060, 0.26), (0.130, 0.14)], hall: (0.4, 0.06), ends: (140.0, 1.0, 410.0) },
    // THE PAGODA: a wooden room.
    Place { deep: 92.0, knock: 250.0, hollow: 0.9, grit: 0.0, walls: [(0.022, 0.24), (0.045, 0.18)], hall: (0.45, 0.16), ends: (240.0, 0.15, 0.0) },
    // THE ISLAND: a lawn in the open, the house far off.
    Place { deep: 72.0, knock: 130.0, hollow: 0.0, grit: 0.3, walls: [(0.180, 0.08), (0.0, 0.0)], hall: (0.0, 0.0), ends: (170.0, 0.3, 0.0) },
    // THE COLOSSEUM: sand on stone, and tiers of it all the way round.
    Place { deep: 95.0, knock: 380.0, hollow: 0.0, grit: 0.6, walls: [(0.085, 0.22), (0.170, 0.15)], hall: (1.9, 0.15), ends: (360.0, 0.0, 0.0) },
];

/// Take `n` of `kind`, by fighter `who` at `stage`: a WAV.
pub(crate) fn make(kind: Take, n: usize, who: usize, stage: usize) -> Vec<u8> {
    let (h, p) = (&HANDS[who], &PLACES[stage]);
    // (Three takes running are of three sorts: see `foley::blow`.)
    let seed = (1 + who * 300 + n) as u32;
    // A long arm in a wide sleeve is slower through the air.
    let (pitch, flutter) = ((h.thud / 370.0).sqrt() * (1.0 + 0.09 * n as f32), 0.2 * h.cloth);
    match kind {
        Take::Said(cry) => voice::said(who, cry, n, p),
        Take::Jab(step) => foley::blow(h, step, 0.1, false, seed + 30 * step as u32).at(p, 18_500.0),
        Take::Heavy => foley::blow(h, 0, 1.0, false, seed + 90).at(p, 24_000.0),
        Take::Kick => foley::blow(h, 0, 0.35, true, seed + 120).at(p, 20_000.0),
        Take::BigKick => foley::blow(h, 0, 1.0, true, seed + 150).at(p, 24_500.0),
        Take::Air => foley::whoosh(WHISH, 800.0 * pitch, 2100.0 * pitch, flutter * 0.4, seed).at(p, 16_000.0),
        Take::BigAir => foley::whoosh(SWING, 330.0 * pitch, 1250.0 * pitch, flutter + 0.15, seed + 9).at(p, 17_000.0),
        Take::Cloth => foley::cloth(seed).at(p, 14_000.0 * h.cloth.min(1.3)),
        Take::Block => foley::block(seed).at(p, 17_000.0),
        Take::Fall => foley::fall(p, seed).at(p, 26_000.0),
        Take::Land => foley::land(p, seed).at(p, 24_000.0),
        Take::Step => foley::step(p, seed).at(p, 18_000.0),
        Take::Crack => foley::crack(seed).at(p, 17_000.0),
        Take::Slam => foley::slam(p, seed).at(p, 22_000.0),
        Take::Car => foley::pull_up(DRIVEBY_COMES.1, seed).at(p, 20_000.0),
        Take::Uzi => foley::burst(DRIVEBY_ROUNDS, DRIVEBY_BEAT, seed).at(p, 34_000.0),
        Take::Bed => around::bed(stage),
        Take::Around(which) => around::now_and_then(stage, which, n, p),
        Take::Crowd => around::crowd(stage, n, p),
    }
}

/// The takes of one kind, whose they are (nobody's: the place's), and which one played last.
struct Set { kind: Take, whose: Option<usize>, takes: Vec<LateSound>, last: Cell<usize> }

/// The sounds of the fight that is on.
#[derive(Default)]
pub(crate) struct Kit { on: Option<([usize; 2], usize)>, sets: Vec<Set> }

impl Kit {
    /// `who` meets whom, and at which stage: made anew when that changes.
    pub(crate) fn follow(&mut self, who: [usize; 2], stage: usize) {
        if self.on == Some((who, stage)) { return; }
        self.on = Some((who, stage));
        self.sets.clear();
        let own = |w: usize| OWN.iter().map(move |&(kind, takes)| (kind, takes, Some(w)));
        let shared = SHARED.iter().map(|&(kind, takes)| (kind, takes, None));
        let mut wait = 0;
        for (kind, takes, whose) in shared.chain(own(who[0])).chain(own(who[1]).filter(|_| who[1] != who[0])) {
            let takes = (0..takes).map(|n| { wait += 1; LateSound::made(wait, move || make(kind, n, whose.unwrap_or(0), stage)) }).collect();
            self.sets.push(Set { kind, whose, takes, last: Cell::new(usize::MAX) });
        }
    }

    /// What the place sounds like all the time.
    pub(crate) fn bed(&self) -> Option<&LateSound> { self.sets.iter().find(|s| s.kind == Take::Bed).map(|s| &s.takes[0]) }

    /// One of the takes of `kind` that is `who`'s (or the place's), never the same twice running; `roll` picks it.
    pub(crate) fn play(&self, kind: Take, who: usize, roll: usize, volume: f32) {
        let mine = |s: &&Set| s.whose.is_none_or(|w| w == who);
        let Some(set) = self.sets.iter().filter(mine).find(|s| s.kind == kind) else { return };
        let n = set.takes.len();
        let mut take = roll % n;
        if take == set.last.get() { take = (take + 1 + roll / n % (n - 1).max(1)) % n; }
        set.last.set(take);
        // (One mouth: what it was saying stops.)
        if matches!(kind, Take::Said(_)) {
            let said = self.sets.iter().filter(mine).filter(|s| matches!(s.kind, Take::Said(_)));
            for s in said.flat_map(|s| &s.takes).filter_map(LateSound::get) { blip::audio::stop_sound(&s); }
        }
        if let Some(s) = set.takes[take].get() { blip::audio::play_sfx_volume(&s, volume); }
    }
}
