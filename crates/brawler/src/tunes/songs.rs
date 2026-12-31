//! What the band plays: a song for each stage, one for choosing a fighter and one for the walk to the ring. All of them are
//! our own; what they learned of tempo, scale and colour from twenty tunes of Hong Kong's action films, 1967 to 2008, is said
//! where it was used.

use super::band::{Inst::*, Song, DORIAN, MINOR, PHRYGIAN};

/// THE DOCKS: grunge. A clean guitar in the fog and two people minding their own business, and then all of it at once.
pub(super) const DOCK: Song = Song {
    bpm: 112.0, swing: 0.0, key: 62, scale: MINOR, pump: 0.1,
    lines: &[
        ('a', Clean, 0.8, "0.4.7.9.7.4.7.9. 2.4.6.9.6.4.6.9. g.3.6.8.6.3.6.8. 3.5.7.A.7.5.7.A."),
        ('b', Bass, 0.8, "0-----0-0---0-g- 2-----2-2---2-1- g-----g-g---g-1- 3-----3-3-4-3-1-"),
        ('B', Bass, 0.8, "0.0.0.0.0.0.0.g. 2.2.2.2.2.2.2.1. g.g.g.g.g.g.g.1. 3.3.3.3.4.4.3.1."),
        ('k', Kick, 1.0, "x..x..x...x..... x..x..x...x...x."),
        ('c', Snare, 1.0, "....X.......X... ....X.......X.o."),
        ('i', Rim, 0.7, "....x.......x..."),
        ('h', Hat, 0.4, "x.x.x.x.x.x.x.x."),
        ('C', Crash, 0.3, "x...x...x...x..."),
        ('G', Guitar, 0.85, "0-..0-0-..0-..0- 2-..2-2-..2-..1- g-..g-g-..g-..g- 3-..3-3-..4-3-1-"),
        ('g', Guitar, 0.85, "0-0.3-2.0...g-1. 0-0.3-2.4---2--- 0-0.3-2.0...g-1. 5---4---2---g---"),
        ('r', Bass, 0.85, "0-0.3-2.0...g-1. 0-0.3-2.4---2--- 0-0.3-2.0...g-1. 5---4---2---g---"),
        ('S', Solo, 0.62, "4-----7-6-4-2--- 4-----9-8-7-6--- 8-----6-4-3-1--- 3---5---7-------"),
        ('s', Solo, 0.6, "7-.7-.9-7-6-4--- 7-.7-.9-B-----9- 7-.7-.9-7-6-4--- 5---4---2-------"),
        ('H', Hah, 0.8, "......x.......x."),
    ],
    form: &["ab", "abkih", "*kcCGBS!", "*kcCGBS", "abkih!", "*kcgrhsH", "kcCGBS!", "*^kcCGBSH"],
};

/// MOONLIT TEMPLE: a fast one for guitars, with a koto running through it and an erhu over the top. (The One-Armed Swordsman's
/// last fight goes at 146, and is brave all the way.)
pub(super) const TEMPLE: Song = Song {
    bpm: 146.0, swing: 0.0, key: 67, scale: MINOR, pump: 0.12,
    lines: &[
        ('k', Kick, 1.0, "x...x.x...x.x... x...x.x...x...x."),
        ('c', Snare, 0.95, "....X.......X... ....X.......X..x"),
        ('h', Open, 0.22, "x.x.x.x.x.x.x.x."),
        ('r', Ride, 0.32, "x.xxx.x.x.xxx.x."),
        ('g', Guitar, 0.8, "0.0.0.0-0.0.0-0- f.f.f.f-f.f.f-f- 2.2.2.2-2.2.2-2- g.g.g.g-g.g.g-1-"),
        ('G', Guitar, 0.8, "0-----0-----0--- f-----f-----f--- 2-----2-----2--- g-----g---g-g---"),
        ('b', Bass, 0.8, "0.0.0.0.0.0.0.0. f.f.f.f.f.f.f.f. 2.2.2.2.2.2.2.2. g.g.g.g.g.g.1.1."),
        ('a', Koto, 0.6, "0.2.4.7.9.7.4.2. 0.3.5.7.A.7.5.3. 2.4.6.9.B.9.6.4. 1.3.6.8.A.8.6.3."),
        ('p', Pipa, 0.6, "7.9.B.9.7.9.B.9. 7.A.C.A.7.A.C.A. 9.B.D.B.9.B.D.B. 8.A.D.A.8.A.B.D."),
        ('e', Erhu, 0.75, "4-----7---6-4--- 3-----5---4-3--- 2-----4---6-7--- 8---7-6-4-------"),
        ('E', Erhu, 0.75, "B-----9-A-9-7--- A-----9-7---5--- 9-----B-D---B--- D---B-A-8-------"),
        ('S', Solo, 0.6, "4-----2-3-2-0--- 3-----2-0---f--- 2-----4-6---4--- 6---4-3-1-------"),
        ('v', Choir, 0.5, "0--------------- f--------------- 2--------------- g---------------"),
        ('w', Wood, 0.5, "x..x..x...x.x... x..x..x.x.x.x.x."),
        ('l', Luo, 0.5, "x............... ............x..."),
        ('H', Hah, 0.7, "x............... x.......x......."),
    ],
    form: &["ael", "*kchgbe", "kchgbep!", "*kcrGbEv", "kcrGbESH!", "aewb", "apwbke/!", "*kcrGbESl", "kchgbEpH!", "*^kcrGbESv"],
};

/// Choosing a fighter: a slow swagger, wah guitar and hand drums under a flute, before anybody has hit anybody. (The Big Boss
/// walks at 101.)
pub(super) const SELECT: Song = Song {
    bpm: 100.0, swing: 0.16, key: 69, scale: DORIAN, pump: 0.15,
    lines: &[
        ('k', Kick, 1.0, "x..x......x.x... x..x..x...x....."),
        ('c', Snare, 1.05, "....X..o.o..X... ....X..o.o..X..o"),
        ('h', Hat, 0.42, "x.xxx.x.x.xxx.x."),
        ('d', Bongo, 0.5, "x.ox.oxo.xox.oxx"),
        ('b', Bass, 0.85, "0--0..3.4.6.4.3. 0--0..3.4...7.6. 3--3..6.7.9.7.6. g--g..1.3.4.3.1."),
        ('w', Wah, 0.6, "..7...7...7..77. ..7...7...9.7.4. ..A...A...A..AA. ..6...6...8.6.4."),
        ('g', Guitar, 0.6, "0-..........0.0. 0-........3-2-0. 3-..........3.3. g-........1---1-"),
        ('s', Shamisen, 0.8, "7..9..7.6.4..... 7..9..A.B.9..... A..9..7.6.7..... 6..4..3.4......."),
        ('f', Flute, 0.9, "7-------9-7-6--- 4-------6-4-3--- 3---4---6---7--- 6-----4-0-------"),
        ('a', Clean, 0.6, "0...4...7...9... 0...4...7...6... 3...7...A...9... g...3...6...8..."),
        ('l', Luo, 0.4, "x............... ................"),
    ],
    form: &["dbwl", "*kchbws", "kchdbas!", "*kchbgf", "kchdbafw", "*kchbgfs!"],
};

/// THE AIR BASE: a drill square, then machines. Four on the floor, a march on the snare, and a guitar that goes off like a siren.
/// (Project A marches at 121, Supercop runs at 127.)
pub(super) const AIRBASE: Song = Song {
    bpm: 128.0, swing: 0.0, key: 64, scale: PHRYGIAN, pump: 0.25,
    lines: &[
        ('k', Kick, 1.0, "x...x...x...x... x...x...x...x.x."),
        ('c', Snare, 1.0, "....X.......X..."),
        ('m', Snare, 0.5, "x.ooX.oox.ooXoxo x.ooX.oox.xoXxxx"),
        ('h', Open, 0.26, "..x...x...x...x."),
        ('z', Hat, 0.32, "xoxxxoxxxoxxxoxx"),
        ('g', Guitar, 0.8, "0.00.00.0.00.0-. 0.00.00.0.00.3-. f.ff.ff.f.ff.f-. 1.11.11.1.3-1-0-"),
        ('G', Guitar, 0.8, "0-------..0-0--- 0-------..0-3--- f-------..f-f--- 1-------..3-1---"),
        ('b', Synth, 0.55, "0.07.00.0.07.00. 0.07.00.0.07.03. f.f5.ff.f.f5.ff. 1.18.11.1.3A.11."),
        ('B', Bass, 0.8, "0.00.00.0.00.0.. 0.00.00.0.00.3.. f.ff.ff.f.ff.f.. 1.11.11.1.3.1.0."),
        ('r', Brass, 0.6, "4---..4-7---9--- 9-----8-7---4--- 5---..5-9---7--- 8---..7-8-A-----"),
        ('S', Solo, 0.6, "7-----------9--- 7-----------4--- 5---7---9---7--- 8---A---C-----A-"),
        ('s', Solo, 0.6, "B---B-A-9-A-9--- 7-------9-A-B--- C---C-B-9-7-9--- 8---A-C-8-------"),
        ('H', Hey, 0.8, "............x..."),
        ('T', Taiko, 0.8, "X.......X.X....."),
    ],
    form: &["~mbT", "*kczBgT", "kczBgbS!", "*kchBGrm", "kchBGrs!", "mbrT", "mbkzS/!", "*kchBGrsH", "kczBgbSH!"],
};

/// THE ROOFTOP: the city at night and somebody running across the top of it. (Police Story's theme goes at 152, and never
/// looks down.)
pub(super) const ROOFTOP: Song = Song {
    bpm: 152.0, swing: 0.0, key: 66, scale: MINOR, pump: 0.2,
    lines: &[
        ('k', Kick, 1.0, "x...x...x...x... x..xx...x..xx..."),
        ('c', Snare, 1.0, "....X.......X... ....X.......X.x."),
        ('h', Open, 0.24, "x.x.x.x.x.x.x.x."),
        ('b', Synth, 0.55, "0.0.0.0.0.0.0.0. 0.0.0.0.0.0.2.3. f.f.f.f.f.f.f.f. g.g.g.g.1.1.g.g."),
        ('B', Bass, 0.8, "0.0.0.0.0.0.0.0. 0.0.0.0.0.0.2.3. f.f.f.f.f.f.f.f. g.g.g.g.1.1.g.g."),
        ('g', Guitar, 0.75, "0.0.0.0.0.0.0.0. 0.0.0.0.0-..2-3- f.f.f.f.f.f.f.f. g.g.g.g.1-..g---"),
        ('G', Guitar, 0.8, "0-----0-----0--- 0-----0---2---3- f-----f-----f--- g-----g-1---g---"),
        ('q', Saws, 0.36, "7..7..7...7..7.. 7..7..7...7..7.. 5..5..5...5..5.. 6..6..6...8..6.."),
        ('a', Clean, 0.7, "7.9.B.9.7.9.B.9. 7.9.B.9.7.9.B.9. 5.7.9.7.5.7.9.7. 6.8.A.8.6.8.A.B."),
        ('S', Solo, 0.62, "7---..9-B---A-9- B-------..9-B-C- C---..B-9---7-9- 8---..9-A---8---"),
        ('s', Solo, 0.6, "7-----6-4---2--- 3---4---6------- 5-----4-2---0--- 1---3---4---3---"),
        ('y', Hey, 0.7, "x.......x......."),
        ('t', Tom, 0.8, "................ ........7.7.4.4. ................ ....7.4.7.4.2.0."),
    ],
    form: &["~abq", "*kchgBq", "kchgBqS!", "*kchGBS", "kchGBsq!", "abqt", "abkSt/!", "*kchGBSq", "kchgBqsy!", "*^kchGBSqy"],
};

/// THE HOOD: hip hop. A dusty piano, a kick and a snare off a sampler, a lute out of some old kung fu film cut to fit, hands
/// on a record, and everybody on the corner.
pub(super) const HOOD: Song = Song {
    bpm: 92.0, swing: 0.24, key: 65, scale: MINOR, pump: 0.35,
    lines: &[
        ('v', Dust, 1.0, "xxxxxxxxxxxxxxxx"),
        ('k', Boom, 1.0, "x..x......x.x... x.x.......x..x.."),
        ('c', Bap, 1.0, "....X.......X... ....X..o....X..o"),
        ('h', Hat, 0.5, "x.x.x.x.x.x.x.xx x.x.x.xxx.x.x.x."),
        ('o', Open, 0.24, "......x......... ..............x."),
        ('p', Upright, 0.8, "0-....0-....0... ..0-..0-....g... 5-....5-....5... ..4-..4-..6-...."),
        ('b', Bass, 0.85, "0--0..0...g.0.2. 0--0..0.....g... f--f..f...e.f.0. e--e..e...g.1.g."),
        ('s', Sub808, 0.7, "0-----....0---.. 0-----....0--... f-----....f---.. e-----....g---.."),
        ('t', Pipa, 0.8, "7..7.9..B.A.9.7. 6..6.7..4....... 7..7.9..C.B.9.7. B..A.9..8.6.4..."),
        ('w', GLead, 0.5, "B-----9-A-9-7--- 6---7---4------- C-----B-9-7-9--- B---9---8-------"),
        ('r', Stab, 0.6, "0.............0. ................ 5.............5. ....4.......6..."),
        ('x', Scratch, 0.9, "............x.x. ..........x.x.xx ............x.x. ......x.x.x.xxx."),
        ('y', Hey, 0.9, "....x.......x..."),
        ('H', Hah, 0.8, "..............x. ......x.......x."),
    ],
    form: &["vpt?", "*vkchpbx", "*vkchobstr", "*vkchobswyp", "vkcbpxt?", "*vkchobswyrH", "*vkchobstrx?"],
};

/// THE PAGODA: Hong Kong, 1973. Wah guitar, hand drums and a bass that struts, brass that hits when he does, a bamboo flute and
/// an erhu on five notes, gongs. (Enter the Dragon struts at 122; so do a third of the twenty.)
pub(super) const PAGODA: Song = Song {
    bpm: 122.0, swing: 0.1, key: 64, scale: DORIAN, pump: 0.15,
    lines: &[
        ('k', Kick, 1.0, "x..x..x...x..x.. x..x..x.x.x....."),
        ('c', Snare, 1.1, "....X..o.o..X..o ....X..o.o..X.oo"),
        ('h', Hat, 0.42, "x.xxx.xxx.xxx.xx"),
        ('o', Open, 0.28, "..............x."),
        ('d', Bongo, 0.55, "x.ox.oxo.xox.oxx"),
        ('T', Taiko, 1.0, "X..X..X.X...X.x. X..X..X.x.x.X.X."),
        ('b', Bass, 0.85, "0..0.07...6.4.3. 0..0.07...3.4.6. 3..3.3A...9.7.6. g..g.g6...4.3.2."),
        ('w', Wah, 0.7, "7.77..7.7.77..7. 7.77..7.9.7.6.4. A.AA..A.A.AA..A. 6.66..6.8.6.4.3."),
        ('r', Brass, 0.62, "7.7.......B-A-9- 7.7............. A.A.......D-B-A- 9---8---6-......"),
        ('f', Dizi, 0.72, "B---D-B-A-9-A--- 9-7-9-A-B------- E---D-B-A---B-D- B-A-9-6-7-------"),
        ('e', Erhu, 0.8, "7-------9-7-6-4- 6---7-9-7------- A-----9-7---6-4- 3---4-6-4-------"),
        ('p', Pipa, 0.65, "7.9.7.4.7.9.A.9. 7.9.7.4.3.4.6.4. A.B.A.7.A.B.D.B. 6.7.9.7.6.4.3.4."),
        ('P', Pipa, 0.7, "B--------------- 9--------------- A--------------- 6-------4-------"),
        ('g', Guitar, 0.75, "0-..0.0.3-2-0... 0-..0.0.3-4-6... 3-..3.3.6-4-3... g-..g.g.1-2-1..."),
        ('l', Luo, 0.55, "x...........x... ........x...x..."),
        ('G', Gong, 0.9, "x............... ................ ................ ................"),
        ('q', Wood, 0.5, "x..x..x.x..x..x."),
        ('H', Hah, 0.85, "......x.......x. ......x...x.x.x."),
    ],
    form: &["GTle", "*kchdbwr", "kchodbwrf!", "*kchodbgrfH", "kchdbwep!", "GTlqP", "Tqbdwf/!", "*^kchodbgrfH", "^kchodbgrefT!"],
};

/// THE ISLAND: a tournament. Drums the size of a door, a riff that comes down like one, a shamisen, and a flute that has all
/// the time in the world. (The master's training goes at 138 and is heard at 69: this is as heavy at 104.)
pub(super) const ISLAND: Song = Song {
    bpm: 104.0, swing: 0.0, key: 62, scale: PHRYGIAN, pump: 0.12,
    lines: &[
        ('T', Taiko, 1.0, "X..x..X.x..xX.x. X..x..X.x.xxX.xx"),
        ('k', Kick, 1.0, "x.....x...x..... x.....x...x..x.."),
        ('c', Snare, 1.05, "........X....... ........X.....o."),
        ('C', Crash, 0.28, "x...x...x...x..."),
        ('h', Hat, 0.42, "x.x.x.x.x.x.x.x."),
        ('g', Guitar, 0.9, "0-..0.0.1---0... 0-..0.0.3-1-0... 0-..0.0.1---3... 5---4---3---1---"),
        ('G', Guitar, 0.8, "0-----------0-0- 5-----------5-4- 3-----------3-3- 1-------4-------"),
        ('b', Bass, 0.85, "0-..0.0.1---0... 0-..0.0.3-1-0... 0-..0.0.1---3... 5---4---3---1---"),
        ('B', Bass, 0.85, "0.0.0.0.0.0.0.0. f.f.f.f.f.f.e.e. 3.3.3.3.3.3.3.3. 1.1.1.1.4.4.4.4."),
        ('s', Shamisen, 0.9, "7..7..8.B..A.8.. 7..7..5.4....... 7..7..8.B..C.B.. A.8.7.5.8......."),
        ('t', Koto, 0.6, "4.5.7.5.4.5.7.8. 7.5.4.5.7.5.4.1. 3.5.7.5.3.5.7.A. 8.7.5.4.5.7.8.B."),
        ('f', Flute, 1.0, "7-------8---7--- 5-----4-5------- 7-------A---B--- A-----8-7-------"),
        ('S', Solo, 0.62, "B-------C---B--- A-----8-A------- B-------C---E--- C---8---B---A---"),
        ('H', Hah, 0.9, "x.......x....... x.......x...x..."),
        ('w', Wood, 0.5, "....x.......x.x."),
    ],
    form: &["~Tfw", "*kcgbhT", "kcgbhs!", "*kcCGBf", "kcCGBSH!", "tfw", "*^kcgbhsTH", "^kcCGBSs!"],
};

/// THE COLOSSEUM: a duel. A bell, somebody whistling, one low guitar; horses; and then the amplifiers and a trumpet. (The Way of
/// the Dragon opens so before its last fight, and goes at 133.)
pub(super) const COLOSSEUM: Song = Song {
    bpm: 133.0, swing: 0.0, key: 64, scale: MINOR, pump: 0.12,
    lines: &[
        ('B', Bell, 0.8, "0--------------- ................ 0--------------- ................"),
        ('w', Whistle, 0.75, "4-7-------8-9-8- 6-------4---6-8- 5-7-------9-8-7- 4-----------...."),
        ('t', Twang, 0.95, "0-..0-2-3-2-0--- g-..g-1-2-1-g--- f-..f-0-2-0-f--- e-..e-g-1---4---"),
        ('s', Strum, 0.6, "0.000.000.000.00 g.ggg.ggg.ggg.gg f.fff.fff.fff.ff e.eee.eee.eee.ee"),
        ('n', Snare, 0.45, "x.ooX.oox.ooX.oo"),
        ('k', Kick, 0.9, "x...x...x...x..."),
        ('K', Kick, 1.0, "x..xx.x.x..xx.x."),
        ('c', Snare, 1.0, "....X.......X... ....X.......X..x"),
        ('h', Open, 0.22, "x.x.x.x.x.x.x.x."),
        ('g', Guitar, 0.85, "0.000.000.0-0-0- g.ggg.ggg.g-g-g- f.fff.fff.f-f-f- e.eee.eee.e-e-1-"),
        ('G', Guitar, 0.8, "0-----0---0-0--- g-----g---g-g--- f-----f---f-f--- e-----e---e---1-"),
        ('b', Bass, 0.8, "0.000.000.000.00 g.ggg.ggg.ggg.gg f.fff.fff.fff.ff e.eee.eee.eee.11"),
        ('m', Trumpet, 0.75, "4---..7-7-8-9--- 8---..6-4---6-8- 9---..8-7-5-7--- 8-------..4-8-B-"),
        ('S', Solo, 0.6, "B---..9-A-9-7--- 8---..D-B-A-8--- 7---..9-C-B-9--- 8---B---A---8---"),
        ('v', Choir, 0.6, "0--------------- g--------------- f--------------- e---------------"),
        ('o', Hah, 0.85, "....x.x......... ............x.x."),
        ('W', Whip, 0.8, "............x... ................"),
    ],
    form: &["wtB", "*tskbnoW", "*KcgbmhW", "KcGbmvho!", "*KcgbShW", "KcGbSmv!", "wtBs", "wtsknbo!", "*^KcGbmvhW", "^KcgbSmho!"],
};

/// The walk to the ring: stamps, claps, and a guitar for the back row.
pub(super) const WALKOUT: Song = Song {
    bpm: 86.0, swing: 0.08, key: 67, scale: MINOR, pump: 0.2,
    lines: &[
        ('T', Taiko, 1.0, "X.x.....X.x....."),
        ('k', Kick, 1.0, "x.x.....x.x..... x.x.....x.x..x.."),
        ('c', Clap, 0.9, "....X.......X..."),
        ('C', Snare, 0.9, "....X.......X..."),
        ('H', Hey, 0.8, "............x..."),
        ('h', Hat, 0.42, "x.x.x.x.x.x.x.xx"),
        ('G', Guitar, 0.85, "0-----..0-g-0--- 0-----..0-3-2--- f-----..f-e-f--- g-----..g---g---"),
        ('b', Bass, 0.8, "0-----..0-g-0--- 0-----..0-3-2--- f-----..f-e-f--- g-----..g---g---"),
        ('S', Solo, 0.65, "7---..7-6-7-9--- 7---..4-6------- 5---..5-5-4-7--- 6-----8-A---8---"),
        ('v', Choir, 0.55, "0--------------- 0--------------- f--------------- g---------------"),
    ],
    form: &["TcHv", "*TckbGh", "TckCbGSh!", "*TcCkbGvS", "TckCbGSvH!"],
};
