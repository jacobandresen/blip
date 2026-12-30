//! The roster and the stages: who the fighters are, what each is built
//! like and can do, and where each is at home.

/// What punch and kick together does.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum Special {
    ChiBolt, BullRush, TalonKick, DriveBy,
    /// DRAKE's nunchaku: the sticks whirled round the shoulder, then cracked out in line at the head.
    Nunchaku,
    /// DRAKE's other: Bruce Lee's signature one-inch punch. From touching distance, the fist travelling only
    /// the last inch behind legs, hips and shoulder firing in one chain; it throws the opponent across the stage.
    OneInch,
    /// Straight up behind the fist, through anybody jumping in.
    Rise,
    /// A stance that waits: a blow that meets it is turned, and whoever threw it is on the floor.
    Counter,
    /// A grab from a step away. No guard stops it; a jump or a blow does.
    Grab,
    /// The floor struck so hard that anybody standing near falls. Jump it, or guard low.
    Quake,
    /// Six blows in a row, light ones but the last.
    Flurry,
    /// Feet first along the boards.
    Slide,
    /// Gone in a puff, and back behind the opponent with a blow.
    Step,
}

/// What a fighter wears (`tools/lib/brawlers.mjs` dresses them); some of it changes how they move.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub(crate) enum Build { Gi, Duelist, Bare, Suit, Tunic, Uniform, Commando, Gladiator, Ganger, Track }

/// A fighter's identity, in the only terms that change how they play.
#[derive(Copy, Clone)]
pub(crate) struct Archetype {
    pub(crate) name: &'static str,
    pub(crate) health: i32,
    pub(crate) walk: f32,
    pub(crate) back_walk: f32,
    pub(crate) jump_scale: f32,
    /// Scales every attack's damage and reach: the heavies hit hardest from
    /// closest, the light fighters poke from outside.
    pub(crate) power: f32,
    pub(crate) reach: f32,
    pub(crate) special: Special,
    pub(crate) special_name: &'static str,
    /// Their second and third tricks (`special` is the first). Each has its own move of the stick: see `TRICK_KEYS`.
    pub(crate) more: [(Special, &'static str); 2],
    /// Their own combo: the buttons in order (P a punch, K a kick) and what it is called. The first two must land;
    /// the last becomes the roundkick or the haymaker.
    pub(crate) combo: (&'static str, &'static str),
    pub(crate) color: (f32, f32, f32),
    pub(crate) trim: (f32, f32, f32),
    pub(crate) build: Build,
    /// Limb and torso thickness, around 1.0: where a heavyweight looks like
    /// one without being any bigger.
    pub(crate) bulk: f32,
    /// The whole fighter's scale: body, hurtbox and reach together, so a
    /// small fighter is hard to hit and has to get close.
    pub(crate) size: f32,
}

impl Archetype {
    /// Trick `n` (0 to 2): what it does and what it is called.
    pub(crate) fn trick(&self, n: usize) -> (Special, &'static str) {
        if n == 0 { (self.special, self.special_name) } else { self.more[n - 1] }
    }
    /// The colour a fighter's name, frame and bars are drawn in on screen: the trim, unless it is too dark to read
    /// on the menus' dark ground (DRAKE's black stripe), when it is the main colour.
    pub(crate) fn accent(&self) -> (f32, f32, f32) {
        let (r, g, b) = self.trim;
        if r + g + b < 0.6 { self.color } else { self.trim }
    }
}

pub(crate) const FIGHTERS: [Archetype; ROSTER] = [
    Archetype {
        name: "RYUKA", health: 100, walk: 132.0, back_walk: 108.0, jump_scale: 1.0,
        power: 1.0, reach: 1.0, special: Special::ChiBolt, special_name: "CHI BOLT",
        more: [(Special::Rise, "RISING FIST"), (Special::Counter, "STILL WATER")],
        combo: ("PPK", "RISING SUN"),
        color: (0.92, 0.92, 0.96), trim: (0.85, 0.25, 0.25),
        build: Build::Gi, bulk: 1.0, size: 1.0,
    },
    Archetype {
        name: "BRUTUS", health: 120, walk: 96.0, back_walk: 78.0, jump_scale: 0.88,
        power: 1.28, reach: 0.88, special: Special::BullRush, special_name: "BULL RUSH",
        more: [(Special::Grab, "ANCHOR DROP"), (Special::Quake, "DOCK QUAKE")],
        combo: ("KPP", "DOCK HAMMER"),
        color: (0.30, 0.20, 0.26), trim: (0.95, 0.75, 0.2),
        build: Build::Bare, bulk: 1.28, size: 1.0,
    },
    Archetype {
        name: "KESTREL", health: 108, walk: 164.0, back_walk: 140.0, jump_scale: 1.12,
        power: 0.96, reach: 1.12, special: Special::TalonKick, special_name: "TALON KICK",
        more: [(Special::Flurry, "HUNDRED PECKS"), (Special::Slide, "LOW PASS")],
        combo: ("KKK", "CYCLONE"),
        color: (0.25, 0.65, 0.85), trim: (0.95, 0.95, 0.35),
        build: Build::Suit, bulk: 0.86, size: 1.0,
    },
    Archetype {
        name: "JADE", health: 96, walk: 174.0, back_walk: 146.0, jump_scale: 1.18,
        power: 0.94, reach: 1.14, special: Special::TalonKick, special_name: "LOTUS KICK",
        more: [(Special::Counter, "MIRROR PALM"), (Special::Flurry, "PETAL STORM")],
        combo: ("KPK", "LOTUS WHEEL"),
        color: (0.16, 0.32, 0.72), trim: (0.96, 0.80, 0.34),
        build: Build::Tunic,
        bulk: 0.94, size: 1.0,
    },
    Archetype {
        name: "REGENT", health: 106, walk: 112.0, back_walk: 92.0, jump_scale: 0.96,
        power: 1.06, reach: 1.02, special: Special::BullRush, special_name: "VIOLET CRUSH",
        more: [(Special::Grab, "IRON GRIP"), (Special::Step, "GHOST MARCH")],
        combo: ("PPK", "BOOT PARADE"),
        color: (0.78, 0.12, 0.18), trim: (0.72, 0.74, 0.84),
        build: Build::Uniform,
        bulk: 1.20, size: 1.0,
    },
    Archetype {
        name: "KITE", health: 98, walk: 202.0, back_walk: 168.0, jump_scale: 1.16,
        power: 0.98, reach: 1.12, special: Special::TalonKick, special_name: "SPIRAL DIVE",
        more: [(Special::Counter, "REVERSAL"), (Special::Slide, "NIGHT SLIDE")],
        combo: ("KKP", "ELBOW RAIN"),
        color: (0.16, 0.44, 0.30), trim: (0.86, 0.22, 0.24),
        build: Build::Commando,
        bulk: 0.90, size: 1.0,
    },
    Archetype {
        name: "AURELIA", health: 106, walk: 88.0, back_walk: 74.0, jump_scale: 0.86,
        power: 1.08, reach: 0.94, special: Special::BullRush, special_name: "BRONZE BREAKER",
        more: [(Special::Counter, "SHIELD WALL"), (Special::Quake, "EARTH BELL")],
        combo: ("PKP", "BRONZE BELL"),
        color: (0.64, 0.38, 0.16), trim: (0.98, 0.76, 0.34),
        build: Build::Gladiator,
        bulk: 1.24, size: 1.08,
    },
    Archetype {
        name: "MACK", health: 108, walk: 142.0, back_walk: 116.0, jump_scale: 1.02,
        power: 1.05, reach: 1.0, special: Special::DriveBy, special_name: "YO! HOMIES!",
        more: [(Special::Rise, "SKYLINE"), (Special::Flurry, "SPEED BAG")],
        combo: ("PPP", "MAIN EVENT"),
        color: (0.18, 0.18, 0.24), trim: (0.78, 0.12, 0.16),
        build: Build::Ganger,
        bulk: 1.04, size: 1.0,
    },
    // DRAKE: a tribute to Bruce Lee under a name of his own, fighting in jeet kune do, in the yellow suit with the black
    // stripe of Game of Death.
    Archetype {
        // (Health 94 and power 1.04 had him winning 32% of CPU rounds against the field, not a master. With the
        // intercepting fist and his flowing chains, 110 and 1.08 put him at 58%; the giant is still too much. With knockdowns that fly, 1.08 took 72%: 1.05.)
        name: "DRAKE", health: 110, walk: 196.0, back_walk: 164.0, jump_scale: 1.14,
        power: 1.05, reach: 1.06, special: Special::Nunchaku, special_name: "NUNCHAKU",
        more: [(Special::OneInch, "ONE-INCH PUNCH"), (Special::TalonKick, "FLYING SIDE KICK")],
        combo: ("PKK", "WATER WHEEL"),
        color: (0.98, 0.80, 0.12), trim: (0.10, 0.09, 0.10),
        build: Build::Track,
        bulk: 0.92, size: 1.0,
    },
    // A tribute to the American karate champion who met Bruce Lee in the Colosseum in Way of the Dragon (his own
    // name, as every tribute here has): shirtless in white karate trousers, the hairy chest, the high spinning kick.
    Archetype {
        name: "LANCER", health: 112, walk: 150.0, back_walk: 124.0, jump_scale: 1.08,
        // (Reach 1.06: at 1.10 his throw's hitbox reached 14 px past the arms drawn. Power 1.10: kicking first, as he
        // does, at 1.04 and health 104 he took 43% of his CPU rounds; at 1.10 and 112, 56%.)
        power: 1.10, reach: 1.06, special: Special::TalonKick, special_name: "WHIRLWIND",
        more: [(Special::Grab, "HIP THROW"), (Special::Slide, "SCISSOR SWEEP")],
        combo: ("KKK", "FULL CIRCLE"),
        color: (0.94, 0.93, 0.88), trim: (0.12, 0.11, 0.12),
        build: Build::Duelist,
        bulk: 1.02, size: 1.02,
    },
];

/// The clumsy ones, who trip over the boards and over their own misses now and then: the heavies, the officer in his
/// boots and the boxer. The rest are surefooted.
pub(crate) fn clumsy(who: usize) -> bool {
    matches!(FIGHTERS[who].build, Build::Bare | Build::Gladiator | Build::Uniform | Build::Ganger)
}

/// How many there are to pick; the ladder is the others.
pub(crate) const ROSTER: usize = 10;
/// The two masters, who end the ladder.
pub(crate) const DRAKE: usize = 8;
pub(crate) const LANCER: usize = 9;

/// The stages. Scenery only: the same floor line, height and walls in all.
pub(crate) const STAGES: usize = 8;
pub(crate) const STAGE_NAMES: [&str; STAGES] =
    ["THE DOCKS", "MOONLIT TEMPLE", "THE AIR BASE", "THE ROOFTOP", "THE HOOD", "THE PAGODA", "THE ISLAND", "THE COLOSSEUM"];
pub(crate) const COLOSSEUM: usize = 7;

/// Where a fighter is at home. As in Street Fighter II, a fight is held at
/// the opponent's; a ladder never meets two of a kind in a row, so it never
/// visits one stage twice.
pub(crate) fn home_of(who: usize) -> usize {
    match FIGHTERS[who].build {
        Build::Tunic => 1,
        Build::Suit | Build::Uniform => 2,
        Build::Commando => 3,
        Build::Ganger => 4,
        // DRAKE's own: a five-storey pagoda at dusk, a nod to the tower in Game of Death.
        Build::Track => 5,
        // RYUKA fights at THE ISLAND: a karate tournament's grounds, after Enter the Dragon's.
        Build::Gi => 6,
        // LANCER at THE COLOSSEUM, where Way of the Dragon's last fight was.
        Build::Duelist => COLOSSEUM,
        // BRUTUS and AURELIA at THE DOCKS.
        _ => 0,
    }
}

/// Jeet kune do, "no way as way": a fighter whose next move has no pattern to read (DRAKE). The CPU plays them
/// with a broken rhythm and an even spread of choices (see `cpu_think`).
pub(crate) fn formless(who: usize) -> bool { FIGHTERS[who].build == Build::Track }
