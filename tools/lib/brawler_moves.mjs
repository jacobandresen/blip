// Which piece of which recording every blow in Brawler is, and who strikes with it.

/** The blows that are recorded, in the game's order (`takes.rs`), and how many seconds of each before it lands and after. The ones called
 *  `…2` are with the other hand. Whoever has a list of them for a blow throws them in turn. */
export const MOVES = {
  lowPunch: [0.2, 0.4], highPunch: [0.4, 0.55], hook: [0.3, 0.55], haymaker: [0.42, 0.7], uppercut: [0.24, 0.8], lowKick: [0.24, 0.4],
  highKick: [0.48, 0.75], roundhouse: [0.33, 0.6], roundkick: [0.45, 0.75], jumpKick: [0.25, 0.35], flyingKick: [0.45, 0.4],
  lowPunch2: [0.2, 0.4], highPunch2: [0.4, 0.55], leap: [0.55, 0.6],
};
/** The ones in the air: carried by the hips, not by a foot. */
export const AIR = ['jumpKick', 'flyingKick', 'leap'];

/** What else is recorded, after the blows: the piece from one frame to another, played ahead the way the person faces at its start
 *  (`lying`: the way their feet point; `stood`: from the back foot, the right one if not mirrored, to the front one; `goes`: the way they go, or
 *  the other if below 0, `goes` times as far a step), `at` the frame that counts (a fall's landing); `quick` times as
 *  fast; `toward` the viewer by as many degrees; `flat` on their feet. `mirror` swaps left and right. */
export const ACTS = ['fall', 'rise', 'sway', 'walk', 'back', 'guard', 'win', 'bow'];

const cmu = (file, at, more) => ({ file: 'cmu/' + file, at, ...more });
const accad = (file, at, limb, more) => ({ file: 'accad/Male2_' + file, at, ...limb, ...more });
/** (What strikes, as recorded.) */
const RIGHT = { limb: 0 }, LEFT = { limb: 1 }, RIGHT_FOOT = { limb: 2 }, LEFT_FOOT = { limb: 3 };
/** (Recorded with the right foot in front: off the front leg here too.) */
const MIRRORED = { mirror: true };

/** The rug pulled from under them; and three ways up from the back: over the right knee, over the left, round over a hand. */
const RUG = { file: 'cmu/90_18', from: 66, to: 170, at: 121 };
const KNEE = { file: 'cmu/140_08', from: 330, to: 640, lying: true }, OTHER_KNEE = { file: 'cmu/140_09', from: 300, to: 580, lying: true };
const HAND = { file: 'cmu/139_18', from: 300, to: 560, lying: true };

/** On the balls of the feet, waiting: everybody sways like it, each as much as they do (takes.rs). */
const BOUNCE = { file: 'accad/Male2_E8_Bounce', from: 30, to: 210, stood: true, mirror: true };

/** How each walks: from the left foot coming down in front until it does again, and the same going back. */
const WALKS = {
  // In the stance: the front foot, then the back one after it. (Recorded with the right foot in front.)
  step: { file: 'accad/Male2_E4_QuickAdvance', from: 55, to: 70, goes: 1, mirror: true },
  slide: { file: 'accad/Male2_E4_QuickAdvance', from: 42, to: 55, goes: 1, mirror: true },
  stalk: { file: 'accad/Male2_E3_Advance', from: 52, to: 80, goes: 1, mirror: true },
  leap: { file: 'accad/Male2_E7_SuperFastAdvance', from: 22, to: 54, goes: 1, mirror: true },
  heavy: { file: 'cmu/17_08', from: 276, to: 495, goes: 1.35 },
  long: { file: 'cmu/104_28', from: 261, to: 377, goes: 1 },
  march: { file: 'cmu/91_19', from: 522, to: 670, goes: 1.2 },
  brisk: { file: 'cmu/132_18', from: 297, to: 403, goes: 1.1 },
  proud: { file: 'cmu/91_33', from: 644, to: 879, goes: 1.35 },
};
const GIVE = { file: 'accad/Male2_E6_QuickRetreat', from: 101, to: 113, goes: -1, mirror: true }, BACK = { file: 'accad/Male2_B5_WalkBackwards', from: 42, to: 74, goes: -1 };

/** The arm put up to a blow, `at` the frame that meets it; whoever has none has the guard of their art (pose.rs). */
const PARRY = { file: 'accad/Male2_E16_BlockRightMiddle', from: 20, to: 33, at: 32, stood: true, mirror: true };
const OVERHEAD = { file: 'accad/Male2_E11_BlockLeftHigh', from: 20, to: 36, at: 34, stood: true, mirror: true };
const CROSSED = { file: 'accad/Male2_E17_BlockMiddleHigh', from: 16, to: 33, at: 30, stood: true, mirror: true };

/** A round won, each in their own way, and the bow before the first one. */
const WINS = {
  bows: { file: 'accad/Male2_D7_WalkToBow', from: 74, to: 158, quick: 1.4, toward: 35 },
  flexes: { file: 'cmu/79_94', from: 215, to: 600, quick: 1.3, toward: 60, flat: true },
  jumps: { file: 'cmu/79_69', from: 100, to: 480, quick: 1.3, toward: 50 },
  waves: { file: 'cmu/143_25', from: 385, to: 527, toward: 45 },
  hips: { file: 'cmu/54_16', from: 640, to: 900, toward: 45, flat: true },
  greets: { file: 'cmu/143_25', from: 60, to: 330, quick: 1.2, toward: 50 },
  hails: { file: 'cmu/54_16', from: 110, to: 370, toward: 40, flat: true },
  kneels: { file: 'accad/Male2_D9_Victory1', from: 30, to: 115, quick: 1.3, toward: 30 },
};
const BOW = { file: 'accad/Male2_D8_BowToReady', from: 0, to: 66, quick: 1.375, toward: 20, mirror: true };

/** Whose blows they are, in the roster's order, the bystanders last: the recording and the frame the blow lands on; `before` and `after` where another blow
 *  is too near to it for the usual seconds. */
export const WHO = {
  // Kata: the karateka of CMU's subject 135.
  ryuka: {
    lowPunch: cmu('135_02', 755, RIGHT), lowPunch2: cmu('135_02', 2950, LEFT),
    highPunch: cmu('135_02', 1046, RIGHT), highPunch2: cmu('135_09', 1318, RIGHT),
    hook: cmu('135_01', 1603, RIGHT), haymaker: cmu('135_01', 3060, { ...RIGHT, after: 0.18 }), uppercut: cmu('135_02', 2100, RIGHT),
    lowKick: [cmu('135_01', 2340, RIGHT_FOOT), cmu('135_02', 4420, RIGHT_FOOT), cmu('74_06', 176, RIGHT_FOOT)],
    highKick: [cmu('135_04', 376, RIGHT_FOOT), cmu('135_07', 120, RIGHT_FOOT), cmu('135_04', 583, LEFT_FOOT), cmu('135_07', 774, RIGHT_FOOT),
      cmu('135_04', 812, RIGHT_FOOT)],
    roundhouse: [cmu('135_07', 441, LEFT_FOOT), cmu('135_07', 1126, LEFT_FOOT), accad('Extended_1', 428, LEFT_FOOT)],
    roundkick: [cmu('135_11', 346, RIGHT_FOOT), cmu('135_01', 3760, RIGHT_FOOT)],
    jumpKick: [cmu('75_16', 250, RIGHT_FOOT), cmu('135_04', 376, RIGHT_FOOT)],
    flyingKick: [accad('G1_SidekickLeadingLeft', 33, LEFT_FOOT), cmu('135_11', 1310, LEFT_FOOT)],
    fall: RUG, rise: KNEE, sway: BOUNCE, walk: WALKS.step, back: GIVE, guard: PARRY, win: WINS.bows, bow: BOW,
  },
  // A big man's: hooks to the body, swings from the floor, the sole of the foot.
  brutus: {
    lowPunch: accad('E10_BodyHookRight', 22, RIGHT), lowPunch2: accad('E9_BodyHookLeft', 35, LEFT),
    highPunch: accad('E6_HookRight', 33, RIGHT), highPunch2: accad('E5_HookLeft', 28, LEFT),
    hook: cmu('15_13', 1603, RIGHT), haymaker: cmu('17_10', 2162, RIGHT), uppercut: cmu('15_13', 1003, RIGHT),
    lowKick: [cmu('74_03', 225, RIGHT_FOOT), cmu('74_05', 179, RIGHT_FOOT), cmu('143_24', 180, LEFT_FOOT)],
    highKick: [accad('G18_PushKickRight', 28, RIGHT_FOOT), cmu('135_01', 603, RIGHT_FOOT), cmu('135_11', 886, RIGHT_FOOT)],
    roundhouse: [cmu('74_04', 170, RIGHT_FOOT), cmu('135_11', 1577, LEFT_FOOT)],
    roundkick: [accad('G17_PushKickLeft', 28, LEFT_FOOT), cmu('135_11', 2126, LEFT_FOOT)],
    jumpKick: [accad('G18_PushKickRight', 28, RIGHT_FOOT), cmu('135_01', 603, RIGHT_FOOT)],
    flyingKick: [cmu('74_04', 170, RIGHT_FOOT), accad('G18_PushKickRight', 28, RIGHT_FOOT)],
    fall: RUG, rise: HAND, sway: BOUNCE, walk: WALKS.heavy, back: BACK, win: WINS.flexes, bow: BOW,
  },
  // Taekwondo: the hands only to open the way for the feet.
  kestrel: {
    lowPunch: cmu('144_20', 910, RIGHT), lowPunch2: cmu('144_13', 854, LEFT),
    highPunch: cmu('143_23', 141, RIGHT), highPunch2: cmu('143_23', 226, LEFT),
    hook: accad('E11_BackfistLeft', 19, LEFT), haymaker: cmu('143_23', 511, RIGHT), uppercut: accad('E8_UppercutRight', 18, RIGHT),
    lowKick: [cmu('144_09', 2242, LEFT_FOOT), cmu('141_14', 359, LEFT_FOOT), cmu('144_09', 3032, LEFT_FOOT)],
    highKick: [accad('G6_AxeKick', 56, RIGHT_FOOT), accad('G11_RoundhouseLeadingRight', 37, RIGHT_FOOT), accad('G9_RoundhouseRight', 10, RIGHT_FOOT),
      cmu('144_09', 902, LEFT_FOOT), cmu('144_06', 2492, RIGHT_FOOT)],
    roundhouse: [accad('G16_DoubleKick', 32, RIGHT_FOOT), cmu('144_10', 962, LEFT_FOOT), cmu('144_09', 1969, LEFT_FOOT)],
    roundkick: [accad('G19_ReverseSpinCrescentLeft', 45, LEFT_FOOT), accad('Extended_3', 923, LEFT_FOOT)],
    jumpKick: [accad('G11_RoundhouseLeadingRight', 37, RIGHT_FOOT), cmu('144_10', 962, LEFT_FOOT)],
    flyingKick: [accad('Form_1', 377, RIGHT_FOOT), accad('G16_DoubleKick', 40, RIGHT_FOOT)],
    leap: cmu('88_06', 76, LEFT_FOOT),
    fall: RUG, rise: OTHER_KNEE, sway: BOUNCE, walk: WALKS.leap, back: GIVE, win: WINS.jumps, bow: BOW,
  },
  // Long arms and high crescents.
  jade: {
    lowPunch: cmu('135_02', 2529, RIGHT), lowPunch2: cmu('135_02', 1005, LEFT),
    highPunch: cmu('141_14', 118, RIGHT), highPunch2: cmu('141_14', 164, LEFT),
    hook: cmu('135_10', 458, RIGHT), haymaker: cmu('141_14', 198, RIGHT), uppercut: accad('E7_UppercutLeft', 26, LEFT),
    lowKick: [cmu('141_14', 256, RIGHT_FOOT), cmu('90_06', 395, RIGHT_FOOT), cmu('141_14', 359, LEFT_FOOT)],
    highKick: [accad('G12_CrescentLeft', 35, LEFT_FOOT), accad('G10_RoundhouseLeadingLeft', 24, LEFT_FOOT), accad('Extended_3', 184, LEFT_FOOT),
      cmu('144_10', 702, LEFT_FOOT)],
    roundhouse: [accad('G14_RoundhouseBodyLeft', 19, LEFT_FOOT), cmu('144_10', 1237, LEFT_FOOT)],
    roundkick: [accad('G20_ReverseSpinCrescentRight', 33, RIGHT_FOOT), accad('G19_ReverseSpinCrescentLeft', 45, LEFT_FOOT)],
    jumpKick: [accad('G12_CrescentLeft', 35, LEFT_FOOT), accad('Extended_3', 184, LEFT_FOOT)],
    flyingKick: [cmu('90_05', 297, LEFT_FOOT), accad('G12_CrescentLeft', 35, LEFT_FOOT)],
    leap: cmu('87_01', 262, RIGHT_FOOT),
    fall: RUG, rise: OTHER_KNEE, sway: BOUNCE, walk: WALKS.long, back: BACK, win: WINS.waves, bow: BOW,
  },
  // Upright, from the shoulder, nothing wasted.
  regent: {
    lowPunch: cmu('144_20', 1289, RIGHT), lowPunch2: cmu('144_13', 1240, LEFT),
    highPunch: cmu('143_23', 317, RIGHT), highPunch2: cmu('143_23', 416, LEFT),
    hook: accad('E12_BackfistRight', 28, RIGHT), haymaker: cmu('76_01', 772, LEFT), uppercut: cmu('13_17', 1317, RIGHT),
    lowKick: [cmu('144_05', 1639, RIGHT_FOOT), cmu('143_24', 617, RIGHT_FOOT), cmu('144_05', 149, RIGHT_FOOT)],
    highKick: [cmu('144_05', 818, RIGHT_FOOT), cmu('135_11', 610, RIGHT_FOOT), cmu('144_06', 921, RIGHT_FOOT), cmu('144_05', 2272, RIGHT_FOOT)],
    roundhouse: [cmu('144_05', 2063, RIGHT_FOOT), cmu('144_06', 1955, RIGHT_FOOT)],
    roundkick: [accad('G5_BackKick', 27, RIGHT_FOOT), accad('Form_1', 275, RIGHT_FOOT)],
    jumpKick: [cmu('144_05', 818, RIGHT_FOOT), cmu('144_06', 2492, RIGHT_FOOT)],
    flyingKick: [cmu('135_11', 886, RIGHT_FOOT), cmu('144_05', 2496, RIGHT_FOOT)],
    fall: RUG, rise: KNEE, sway: BOUNCE, walk: WALKS.march, back: BACK, win: WINS.hips, bow: BOW,
  },
  // Shins and hips behind every kick, short hands.
  kite: {
    lowPunch: accad('E14_BodyCrossRight', 31, RIGHT), lowPunch2: accad('E13_BodyCrossLeft', 11, LEFT),
    highPunch: cmu('17_10', 1572, RIGHT), highPunch2: cmu('17_10', 1611, LEFT),
    hook: cmu('17_10', 1656, RIGHT), haymaker: cmu('17_10', 895, RIGHT), uppercut: cmu('17_10', 850, LEFT),
    lowKick: [cmu('141_14', 297, RIGHT_FOOT), cmu('141_14', 446, RIGHT_FOOT), cmu('143_24', 180, LEFT_FOOT)],
    highKick: [accad('G15_RoundhouseBodyRight', 19, RIGHT_FOOT), cmu('143_24', 299, LEFT_FOOT), cmu('144_10', 432, LEFT_FOOT),
      cmu('144_09', 1691, LEFT_FOOT)],
    roundhouse: [accad('G8_RoundhouseLeft', 22, LEFT_FOOT), cmu('144_10', 1499, LEFT_FOOT), accad('Extended_1', 428, LEFT_FOOT)],
    roundkick: [accad('G18_PushKickRight', 28, RIGHT_FOOT), cmu('135_07', 1126, LEFT_FOOT)],
    jumpKick: [accad('G15_RoundhouseBodyRight', 19, RIGHT_FOOT), cmu('143_24', 299, LEFT_FOOT)],
    flyingKick: [accad('G8_RoundhouseLeft', 22, LEFT_FOOT), accad('G18_PushKickRight', 28, RIGHT_FOOT)],
    fall: RUG, rise: KNEE, sway: BOUNCE, walk: WALKS.brisk, back: GIVE, win: WINS.greets, bow: BOW,
  },
  // The arena: overarm, with the whole body behind it.
  aurelia: {
    lowPunch: cmu('13_17', 2489, RIGHT), lowPunch2: cmu('13_17', 2455, LEFT),
    highPunch: cmu('15_13', 2280, RIGHT), highPunch2: cmu('15_13', 1806, RIGHT),
    hook: cmu('15_13', 776, RIGHT), haymaker: cmu('15_13', 2740, RIGHT), uppercut: cmu('15_13', 1238, RIGHT),
    lowKick: [cmu('135_02', 3119, RIGHT_FOOT), cmu('74_05', 179, RIGHT_FOOT), cmu('90_05', 239, RIGHT_FOOT)],
    highKick: [cmu('144_05', 595, RIGHT_FOOT), cmu('141_14', 359, LEFT_FOOT), accad('Form_1', 199, LEFT_FOOT), cmu('144_10', 2560, LEFT_FOOT)],
    roundhouse: [cmu('144_09', 410, LEFT_FOOT), accad('Form_1', 366, LEFT_FOOT)],
    roundkick: [cmu('135_11', 1310, LEFT_FOOT), cmu('135_11', 1850, LEFT_FOOT)],
    jumpKick: [cmu('144_05', 595, RIGHT_FOOT), accad('Form_1', 275, RIGHT_FOOT)],
    flyingKick: [cmu('75_16', 250, RIGHT_FOOT), accad('Form_1', 366, LEFT_FOOT)],
    fall: RUG, rise: HAND, sway: BOUNCE, walk: WALKS.proud, back: BACK, guard: CROSSED, win: WINS.hails, bow: BOW,
  },
  // The boxers of CMU's subjects 13 and 14; kicked with as somebody who boxes does.
  mack: {
    lowPunch: cmu('13_17', 2199, LEFT), lowPunch2: cmu('13_17', 2402, RIGHT),
    highPunch: cmu('13_17', 1210, { ...LEFT, after: 0.13 }), highPunch2: cmu('13_17', 1237, { ...RIGHT, before: 0.13 }),
    hook: cmu('14_01', 1665, { ...LEFT, before: 0.2 }), haymaker: cmu('14_01', 1616, RIGHT), uppercut: cmu('14_01', 2317, RIGHT),
    lowKick: [cmu('143_24', 180, LEFT_FOOT), cmu('74_06', 176, RIGHT_FOOT), cmu('143_24', 617, RIGHT_FOOT)],
    highKick: [cmu('143_24', 617, RIGHT_FOOT), cmu('144_05', 366, RIGHT_FOOT), cmu('144_06', 2745, RIGHT_FOOT), cmu('74_04', 170, RIGHT_FOOT)],
    roundhouse: [cmu('141_14', 446, RIGHT_FOOT), cmu('144_09', 631, LEFT_FOOT)],
    roundkick: [cmu('144_09', 172, LEFT_FOOT), cmu('144_10', 432, LEFT_FOOT)],
    jumpKick: [cmu('144_05', 366, RIGHT_FOOT), cmu('144_06', 2745, RIGHT_FOOT)],
    flyingKick: [cmu('141_14', 446, RIGHT_FOOT), cmu('144_05', 366, RIGHT_FOOT)],
    fall: RUG, rise: HAND, sway: BOUNCE, walk: WALKS.slide, back: GIVE, win: WINS.kneels, bow: BOW,
  },
  // The strong side in front: straight leads, backfists, the lead side kick.
  drake: {
    lowPunch: accad('E16_BodyJabLeft', 21, LEFT), lowPunch2: accad('E15_BodyJabRight', 24, RIGHT),
    highPunch: accad('E1_JabLeft', 35, LEFT), highPunch2: accad('E4_CrossRight', 21, RIGHT),
    hook: accad('E11_BackfistLeft', 19, LEFT), haymaker: accad('E12_BackfistRight', 28, RIGHT), uppercut: accad('E8_UppercutRight', 18, RIGHT),
    lowKick: [accad('G3_SidekickLeadingRight', 20, RIGHT_FOOT, MIRRORED), accad('G2_FrontKick', 22, RIGHT_FOOT, MIRRORED),
      cmu('144_09', 3032, LEFT_FOOT)],
    highKick: [accad('G3_SidekickLeadingRight', 21, RIGHT_FOOT, MIRRORED), accad('G11_RoundhouseLeadingRight', 39, RIGHT_FOOT, MIRRORED),
      accad('G16_DoubleKick', 40, RIGHT_FOOT, MIRRORED), accad('Extended_3', 502, LEFT_FOOT)],
    roundhouse: [accad('G2_FrontKick', 22, RIGHT_FOOT, MIRRORED), accad('G16_DoubleKick', 32, RIGHT_FOOT, MIRRORED),
      accad('G10_RoundhouseLeadingLeft', 24, LEFT_FOOT)],
    roundkick: [accad('G4_SpinningBackKick', 37, LEFT_FOOT), accad('Extended_3', 1168, RIGHT_FOOT)],
    jumpKick: [accad('G2_FrontKick', 22, RIGHT_FOOT), accad('G3_SidekickLeadingRight', 21, RIGHT_FOOT)],
    flyingKick: [accad('G3_SidekickLeadingRight', 21, RIGHT_FOOT), accad('G1_SidekickLeadingLeft', 33, LEFT_FOOT)],
    fall: RUG, rise: OTHER_KNEE, sway: BOUNCE, walk: WALKS.leap, back: GIVE, bow: BOW,
  },
  // The champion in the Colosseum: straight hands, and one kick at the head after another, from the back leg or out of a spin, the
  // arms flung wide.
  lancer: {
    lowPunch: cmu('144_20', 1350, RIGHT), lowPunch2: cmu('144_13', 1360, LEFT),
    highPunch: cmu('13_17', 2623, RIGHT), highPunch2: cmu('13_17', 2596, LEFT),
    hook: cmu('135_10', 1733, LEFT), haymaker: cmu('135_06', 1766, RIGHT), uppercut: cmu('17_10', 2293, RIGHT),
    lowKick: [cmu('144_05', 149, RIGHT_FOOT), cmu('141_14', 446, RIGHT_FOOT), cmu('135_02', 4420, RIGHT_FOOT)],
    highKick: [accad('G9_RoundhouseRightT2', 28, RIGHT_FOOT), accad('Extended_3', 795, RIGHT_FOOT), accad('Extended_3', 502, LEFT_FOOT),
      cmu('144_10', 2829, LEFT_FOOT)],
    roundhouse: [accad('G13_CrescentRight', 28, RIGHT_FOOT), accad('G9_RoundhouseRightT2', 28, RIGHT_FOOT), accad('Extended_1', 428, LEFT_FOOT)],
    roundkick: [accad('Extended_3', 835, RIGHT_FOOT, { before: 0.65 }), accad('Extended_3', 923, LEFT_FOOT, { before: 0.65 })],
    jumpKick: [cmu('144_09', 1439, LEFT_FOOT), accad('G9_RoundhouseRightT2', 28, RIGHT_FOOT)],
    flyingKick: [accad('G4_SpinningBackKick', 37, LEFT_FOOT), accad('G20_ReverseSpinCrescentRight', 30, RIGHT_FOOT)],
    leap: accad('G20_ReverseSpinCrescentRight', 30, RIGHT_FOOT),
    fall: RUG, rise: KNEE, sway: BOUNCE, walk: WALKS.stalk, back: GIVE, guard: OVERHEAD, bow: BOW,
  },
  // The bystanders: headlong out of a car's way, up again from flat on their faces, and a walk back to where they stood.
  crowd: {
    fall: [{ file: 'cmu/127_23', from: 36, to: 78, goes: 1 }, { file: 'cmu/128_10', from: 48, to: 86, goes: 1 }, { file: 'cmu/128_11', from: 45, to: 82, goes: 1 }],
    rise: [{ file: 'cmu/140_01', from: 138, to: 640, quick: 1.5 }, { file: 'cmu/140_02', from: 156, to: 710, quick: 1.6 }],
    walk: WALKS.brisk,
  },
};

/** What CMU's database calls the recordings above; ACCAD's say it in their names. */
export const TITLES = {
  '13_17': 'boxing', '14_01': 'boxing', '15_13': 'boxing', '17_08': "muscular, heavyset person's walk", '17_10': 'boxing', '54_16': 'superhero',
  '74_03': 'kick', '74_04': 'kick', '74_05': 'kick', '74_06': 'kick', '75_16': 'jump kick', '76_01': 'walk backwards then attack with a punch',
  '79_69': 'very happy', '79_94': 'flexing', '87_01': 'jump with kick and spin', '88_06': 'jump and spin kick', '90_05': 'jump kick', '90_06': 'jump kick',
  '90_18': 'rug pull fall', '91_19': 'march', '91_33': 'macho walk', '104_28': 'stern walk', '127_23': 'run, dive over, roll, run',
  '128_10': 'run, dive over, roll, run', '128_11': 'run, dive over, roll, run', '132_18': 'walk fast', '135_01': 'karate: Bassai (kata)',
  '135_02': 'karate: Empi (kata)', '135_04': 'karate: front kick', '135_06': 'karate: Heian Shodan (kata)', '135_07': 'karate: Mawashi-geri (roundhouse kick)',
  '135_09': 'karate: Oi-zuki (lunge punch)', '135_10': 'karate: Shuto-uke (knife hand block)', '135_11': 'karate: Yoko-geri (side kick)',
  '139_18': 'get up from ground, laying on back', '140_01': 'get up, face down', '140_02': 'get up, face down', '140_08': 'get up from ground, laying on back',
  '140_09': 'get up from ground, laying on back', '141_14': 'punch and kick', '143_23': 'punching', '143_24': 'kicking', '143_25': 'waving',
  '144_05': 'front kicking', '144_06': 'front kicking', '144_09': 'left front kicking', '144_10': 'left front kicking', '144_13': 'left punch sequence',
  '144_20': 'punch sequence',
};
