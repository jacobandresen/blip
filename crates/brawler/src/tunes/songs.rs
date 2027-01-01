//! What the band plays: a song for each stage, one for choosing a fighter and one for the title. All of them are our own; what they
//! learned of tempo, scale and colour from twenty tunes of Hong Kong's action films, 1967 to 2008, is said where it was used. The
//! tunes keep to five notes of their scale (0, 2, 3, 4 and 6) and touch the others in passing.

use super::band::{Inst::*, Song, DORIAN, MINOR, PHRYGIAN};

/// THE DOCKS: fog, a horn over the water, and a gang that is in no hurry. Everybody low has the same riff: bass, cellos, a guitar.
pub(super) const DOCK: Song = Song {
    bpm: 112.0, swing: 0.06, key: 62, scale: MINOR, pump: 0.1,
    lines: &[
        ('G', Gong, 0.7, "x............... ................ ................ ................"),
        ('a', Clean, 0.7, "0.4.7.9.7.4.7.9. 2.4.6.9.6.4.6.9. g.3.6.8.6.3.6.8. 3.5.7.A.7.5.7.A."),
        ('V', Vibes, 0.6, "7---..9-B------- 9---..7-6------- 6---..8-A------- 7---..A-9-------"),
        ('F', Horns, 0.6, "0--------------- ..........0----- f--------------- g-------1-------"),
        ('k', Kick, 1.0, "x..x..x...x..... x..x..x...x...x."),
        ('c', Snare, 1.0, "....X..o....X..o ....X..o....X.oo"),
        ('i', Rim, 0.7, "....x.......x..."),
        ('h', Hat, 0.42, "x.xxx.x.x.xxx.x."),
        ('d', Conga, 0.6, "o.ooX.oxo.ooX.xx"),
        ('B', Bass, 0.85, "0-----0.x.0---g- 2-----2.x.2---1- g-----g.x.g---1- 3-----3.x.4-3-1-"),
        ('b', Bass, 0.9, "0-0.3-2.0.x.g-1. 0-0.3-2.4---2.x. 0-0.3-2.0.x.g-1. 5---4---2---g---"),
        ('L', Cellos, 0.8, "0-0.3-2.0...g-1. 0-0.3-2.4---2--- 0-0.3-2.0...g-1. 5---4---2---g---"),
        ('g', Guitar, 0.6, "0-0.3-2.0...g-1. 0-0.3-2.4---2--- 0-0.3-2.0...g-1. 5---4---2---g---"),
        ('w', Wah, 0.6, "x.7xx.x7x.7xx.xx x.6xx.x6x.9x7.6x x.6xx.x6x.6xx.xx x.7xx.x7x.Ax9.7x"),
        ('r', Horns, 0.75, "........7.7v.... ........9-7-6v.. ........7.7v.... 5---4---2---4-v."),
        ('s', Strings, 0.75, "4---7-9-7---6-4- 3---4---2------- 4---7-9-B---9-7- 6---8---7-------"),
        ('e', Erhu, 0.8, "B-----9-7-9-B--- A-9-7-6-7------- C-----B-9-7-9--- 8---6-4-7-------"),
        ('H', Hah, 0.8, "......x.......x."),
    ],
    form: &["GaF", "adiBFV", "*kchbLr", "kchbLgrs!", "adihBVw?", "*kchdBwe", "kchdbLgrs/!", "*^kchbLgsrH", "^kchdbLgserH#"],
};

/// MOONLIT TEMPLE: swordsmen. Violins with the tune, horns under it, cellos at a gallop, a lute and an erhu for the moonlight. (The
/// One-Armed Swordsman's last fight goes at 146, and is brave all the way.)
pub(super) const TEMPLE: Song = Song {
    bpm: 146.0, swing: 0.0, key: 67, scale: MINOR, pump: 0.08,
    lines: &[
        ('k', Kick, 0.9, "x...x.x...x.x... x...x.x...x...x."),
        ('c', Snare, 0.85, "....X.......X... ....X.......X..x"),
        ('T', Taiko, 0.9, "X..xx..xX..xx.xx"),
        ('t', Timpani, 0.7, "0.......0...0.0. f.......f...f.f. 2.......2...2.2. g.......g...1.1."),
        ('b', Bass, 0.8, "0.0.0.0.0.0.0.0. f.f.f.f.f.f.f.f. 2.2.2.2.2.2.2.2. g.g.g.g.g.g.1.1."),
        ('L', Cellos, 0.8, "0.000.0.0.000.0. f.fff.f.f.fff.f. 2.222.2.2.222.2. g.ggg.g.g.g.1.1."),
        ('y', Strum, 0.5, "0..00.000..00.00 f..ff.fff..ff.ff 2..22.222..22.22 g..gg.ggg..11.11"),
        ('a', Koto, 0.6, "0.2.4.7.9.7.4.2. 0.3.5.7.A.7.5.3. 2.4.6.9.B.9.6.4. 1.3.6.8.A.8.6.3."),
        ('p', Pipa, 0.65, "7.9.B.9.7.9.B.9. 7.A.C.A.7.A.C.A. 9.B.D.B.9.B.D.B. 8.A.D.A.8.A.B.D."),
        ('z', Shiver, 0.5, "4--------------- 3--------------- 4--------------- 3---------------"),
        ('e', Erhu, 0.8, "4-----7---6-4--- 3-----5---4-3--- 2-----4---6-7--- 8---7-6-4-------"),
        ('E', Erhu, 0.8, "B-----9-A-9-7--- A-----9-7---5--- 9-----B-D---B--- D---B-A-8-------"),
        ('s', Strings, 0.85, "7-----9-B---A-9- A-----9-7------- B-----D-E---D-B- A---8---9-------"),
        ('r', Horns, 0.6, "0-------4------- 3-------5---4--- 2-------6------- 1---3---4-------"),
        ('R', Horns, 0.75, "7.......7.7v.... 5.......5.5v.... 6.......6.6v.... 8.....8.8---6-v."),
        ('f', Dizi, 0.7, "B.A.9.7.9.A.B.D. C.A.9.7.A.9.7.5. D.B.A.9.A.B.D.E. D.B.A.8.A.B.A.8."),
        ('w', Wood, 0.5, "x..x..x...x.x... x..x..x.x.x.x.x."),
        ('l', Luo, 0.5, "x............... ............x..."),
        ('H', Hah, 0.7, "x............... x.......x......."),
    ],
    form: &["aezl<", "*kcTLbe", "kcTLbpy!", "*kctLbsr", "kcTLbysR!", "apew", "TtaLwf</!", "*kctLbysR", "kcTLbEprH!", "*^kctLbyserl#"],
};

/// Choosing a fighter: a slow swagger, wah guitar and congas under a flute, before anybody has hit anybody. (The Big Boss walks
/// at 101.)
pub(super) const SELECT: Song = Song {
    bpm: 100.0, swing: 0.16, key: 69, scale: DORIAN, pump: 0.12,
    lines: &[
        ('k', Kick, 1.0, "x..x......x.x... x..x..x...x....."),
        ('c', Snare, 1.0, "....X..o.o..X... ....X..o.o..X..o"),
        ('h', Hat, 0.42, "x.xxx.x.x.xxx.x."),
        ('d', Conga, 0.65, "o.ooX.oxo.ooX.xx"),
        ('b', Bass, 0.9, "0--0x.3.4.6.4.3x 0--0x.3.4.x.7.6. 3--3x.6.7.9.7.6x g--gx.1.3.4.3.1."),
        ('w', Wah, 0.7, "x.7xx.x7x.7xx.77 x.7xx.x7x.9x7.4x x.Axx.xAx.Axx.AA x.6xx.x6x.8x6.4x"),
        ('C', Clavinet, 0.6, "0.xx7.x0xx7x6.x. 0.xx7.x0xx4x3.x. 3.xxA.x3xxAx9.x. g.xx6.xgxx4x3.x."),
        ('V', Vibes, 0.6, "7-..9-..B---A--- ................ A-..B-..D---B--- ................"),
        ('f', Flute, 0.95, "7-------9-7-6--- 4-------6-4-3--- 3---4---6---7--- 6-----4-0-------"),
        ('s', Strings, 0.7, "................ ......4-6-7-9--- ................ ......B-A-9-8---"),
        ('r', Horns, 0.7, "............7.7v ................ ............A.Av 6---8---4---v..."),
        ('l', Luo, 0.4, "x............... ................"),
    ],
    form: &["dbwl", "*kchdbwV", "kchdbCrs!", "*kchdbwf", "kchdbCVfs", "*kchdbwfrs!"],
};

/// THE AIR BASE: a march for spies. A drill square's snare, a low guitar that knows something, horns that give it away, and a
/// xylophone running down the stairs. (Project A marches at 121, Supercop runs at 127.)
pub(super) const AIRBASE: Song = Song {
    bpm: 128.0, swing: 0.0, key: 64, scale: PHRYGIAN, pump: 0.12,
    lines: &[
        ('k', Kick, 1.0, "x.....x.x...x... x.....x.x...x.x."),
        ('c', Snare, 0.95, "....X.......X..o"),
        ('m', Snare, 0.5, "x.ooX.oox.ooXoxo x.ooX.oox.xoXxxx"),
        ('h', Hat, 0.40, "x.xxx.xxx.xxx.xx"),
        ('t', Timpani, 0.75, "0.......0.0.0... 0.......0.0.0... f.......f.f.f... 1.......1.1.4..."),
        ('b', Bass, 0.85, "0.00x.0.3.0x1.0. 0.00x.0.4.3x1.0. f.ffx.f.1.fx0.f. 1.11x.1.4.3x1.0."),
        ('L', Cellos, 0.75, "0.00.00.0.00.00. 0.00.00.0.00.00. f.ff.ff.f.ff.ff. 1.11.11.1.11.11."),
        ('g', Twang, 0.9, "0-0.1-0.4---3-1- 0-0.1-0.3---1-0- f-f.0-f.3---1-0- 1-1.3-1.4---1---"),
        ('r', Horns, 0.75, "4---..4-7---9--- 9-----8-7---4--- 5---..5-9---7--- 8---..7-8-A---v."),
        ('s', Strings, 0.75, "B---B-A-9-A-9--- 7-------9-A-B--- C---C-B-9-7-9--- 8---A-C-8-------"),
        ('X', Xylophone, 0.7, "................ B.A.9.8.7.8.7.4. ................ C.B.A.9.8.A.8.4."),
        ('V', Vibes, 0.6, "7-------8------- 7-------9---8--- 7-------5------- 8-------7-------"),
        ('z', Shiver, 0.55, "7--------------- 8--------------- 7--------------- 8---------------"),
        ('w', Wah, 0.55, "x.xxx.7xx.xxx.7x x.xxx.7xx.9x8.7x x.xxx.5xx.xxx.5x x.xxx.8xx.Ax8.7x"),
        ('j', Jawbone, 0.5, "x............... ................"),
        ('H', Hey, 0.7, "............x..."),
    ],
    form: &["mtz<", "*kchbgm", "kchbgwX!", "*kchbLrm", "kchbLrsX!", "mtVgj", "mtLzX</!", "*kchbLrsH", "kchbgLsrXwH#"],
};

/// THE ROOFTOP: the city at night and somebody running across the top of it: congas and a clavinet that never stop, violins that
/// stab. (Police Story's theme goes at 152, and never looks down.)
pub(super) const ROOFTOP: Song = Song {
    bpm: 152.0, swing: 0.0, key: 66, scale: MINOR, pump: 0.12,
    lines: &[
        ('k', Kick, 1.0, "x.....x.x..x.... x..x..x...x..x.."),
        ('c', Snare, 0.95, "....X.......X... ....X.......X.x."),
        ('h', Hat, 0.40, "x.xxx.xxx.xxx.xx"),
        ('d', Conga, 0.65, "x.oXx.oXx.oXx.XX"),
        ('b', Bass, 0.85, "0.0.7.0.6.0.4.3. 0.0.7.0.4.3.2.3. f.f.5.f.4.f.2.f. g.g.6.g.1.g.3.g."),
        ('C', Clavinet, 0.7, "0.7x0.7x6.4x3.4x 0.7x0.7x4.3x2.3x f.5xf.5x4.2xf.2x g.6xg.6x1.3x4.3x"),
        ('w', Wah, 0.6, "x.xxx.7xx.xxx.7x x.xxx.7xx.9x7.6x x.xxx.5xx.xxx.5x x.xxx.6xx.8x6.4x"),
        ('q', Strings, 0.75, "7..7..7...7..7.. 7..7..7...7..9.. 5..5..5...5..5.. 6..6..6...8..6.."),
        ('S', Strings, 0.8, "7---..9-B---A-9- B-------..9-B-C- C---..B-9---7-9- 8---..9-A---8---"),
        ('s', Strings, 0.8, "7-----6-4---2--- 3---4---6------- 5-----4-2---0--- 1---3---4---3---"),
        ('L', Cellos, 0.7, "0-------0---2-3- 0-------4---3-2- f-------f---0-2- g-------1---3---"),
        ('r', Horns, 0.75, "7v....7.7v...... 7v....9-7-6-4-v. 5v....5.5v...... 6---..8-9-8-6-v."),
        ('X', Xylophone, 0.65, "7.9.B.9.7.9.B.9. 7.9.B.9.7.9.B.9. 5.7.9.7.5.7.9.7. 6.8.A.8.6.8.A.B."),
        ('z', Shiver, 0.55, "7--------------- 7--------------- 5--------------- 8---------------"),
        ('j', Jawbone, 0.5, "x............... ................"),
        ('y', Hey, 0.7, "x.......x......."),
    ],
    form: &["dCj", "*kchdbC", "kchdbCrq!", "*kchdbCS", "kchdbwsr!", "dCXz?", "dbCLzq</!", "*kchdbCSrL", "kchdbwsrXy!", "*^kchdbCSrXy#"],
};

/// THE HOOD (MACK's theme): mid-90s R&B and street-soul swagger — a bouncy syncopated bassline, minor-seventh chords with
/// shimmering vibes, crisp staccato string hits, a gliding synth hook, warm vocal pads and a 95 BPM head-nodding groove.
pub(super) const HOOD: Song = Song {
    bpm: 95.0, swing: 0.18, key: 65, scale: MINOR, pump: 0.28,
    lines: &[
        ('v', Dust, 0.7, "xxxxxxxxxxxxxxxx"),
        ('k', Boom, 1.0, "x..x......x.x... x..x..x...x..... x..x......x.x... x..x..x...x..x.."),
        ('c', Bap, 1.0, "....X.......X..o ....X..o....X... ....X.......X..o ....X..o....X.oo"),
        ('h', Hat, 0.44, "x.xxx.xxx.xxx.xx x.xxx.x.x.xxx.xx"),
        ('o', Open, 0.24, "......x......... ..............x."),
        ('T', Tamb, 0.30, "....x.......x... ....x..x....x.x."),
        ('b', Bass, 0.92, "7--7..x.7-9.A.9. 7--7..x...6.7.9. 3--3..x.3-5.7.6. 5--5..x.4-6.7.4."),
        ('s', Sub808, 0.68, "0-----....0---.. 0-----....g---.. d-----....d---.. f-----....e---.."),
        ('p', Upright, 0.78, "0-....0-..0..... ..0-..0-....g--- 3-....3-..3..... 5-....4-..4-----"),
        ('V', Vibes, 0.65, "7---..9-B------- 9---..7-6------- A---..C-D------- C---..B-9-------"),
        ('C', Choir, 0.48, "0--------------- 0-------g------- 3--------------- 5-------4-------"),
        ('q', Strings, 0.76, "7..7....9.7..... ..7..9..6....... A..A....C.A..... C..B....9.B....."),
        ('r', Strings, 0.74, "7-------9---B--- D---B---9---7--- A-------C---D--- C---B---9-------"),
        ('P', Piano, 0.80, "7.9.B---..9.7.6. 7-------........ A.C.D---..C.A.9. C---B---9---7---"),
        ('w', GLead, 0.62, "B-----D-E---D-B- 9---B---7------- D-----C-A---9-A- C---B---9---B---"),
        ('x', Scratch, 0.75, "..............x. ............x.xx ..............x. ........x.x.xxx."),
        ('y', Hey, 0.78, "....x.......x..."),
    ],
    form: &[
        "~vpV?",
        "*vkchbsqp",
        "*vkchobspVx?",
        "*vkchoTbsCpPq",
        "*vkchoTbsCrwy",
        "vCpqVx?",
        "*vkchoTbsCrPwy#",
    ],
};

/// THE PAGODA: Hong Kong, 1973. A wah guitar, congas and a bass that struts, horns that hit when he does, violins in unison on five
/// notes, a bamboo flute that answers them, gongs. (Enter the Dragon struts at 122; so do a third of the twenty.)
pub(super) const PAGODA: Song = Song {
    bpm: 122.0, swing: 0.1, key: 64, scale: DORIAN, pump: 0.12,
    lines: &[
        ('G', Gong, 0.9, "x............... ................ ................ ................"),
        ('t', Timpani, 0.8, "0--------------- ........0...0.0. 0--------------- ....0...4...0.0."),
        ('T', Taiko, 0.8, "X..X..X.X...X.x. X..X..X.x.x.X.X."),
        ('k', Kick, 1.0, "x..x..x...x..x.. x..x..x.x.x....."),
        ('c', Snare, 1.0, "....X..o.o..X..o ....X..o.o..X.oo"),
        ('h', Hat, 0.42, "x.xxx.xxx.xxx.xx"),
        ('o', Open, 0.26, "..............x."),
        ('d', Conga, 0.65, "o.ooX.oxo.ooX.xx"),
        ('b', Bass, 0.9, "0..0x.7.x.6.4.3. 0..0x.7.x.3.4.6. 3..3x.A.x.9.7.6. g..gx.6.x.4.3.2."),
        ('w', Wah, 0.75, "7.xx7.x7xx7.x.xx 7.xx7.x9xx7.6.4x A.xxA.xAxxA.x.xx 6.xx6.x8xx6.4.3x"),
        ('C', Clavinet, 0.65, "0.x7x.0x.x7.x6x. 0.x7x.0x.x4.3x2. 3.xAx.3x.xA.x9x. g.x6x.gx.x4.3x2."),
        ('r', Horns, 0.8, "7v........B-A-9v 7v.............. Av........D-B-Av 9---8---6-4-v..."),
        ('s', Strings, 0.85, "7-.79-A-B---A-9- 7-------..4-6-7- A-.AB-D-E---D-B- A-9-7-6-4-------"),
        ('S', Strings, 0.85, "E-----D-B-A-B--- 9---A---B------- D-----B-A-9-A--- B---A-9-7-------"),
        ('f', Dizi, 0.75, "B---D-B-A-9-A--- 9-7-9-A-B------- E---D-B-A---B-D- B-A-9-6-7-------"),
        ('e', Erhu, 0.85, "7-------9-7-6-4- 6---7-9-7------- A-----9-7---6-4- 3---4-6-4-------"),
        ('P', Pipa, 0.7, "B--------------- 9--------------- A--------------- 6-------4-------"),
        ('X', Xylophone, 0.65, "................ ........7.9.A.B. ................ ........E.D.B.A."),
        ('z', Shiver, 0.55, "4--------------- 3--------------- 4--------------- 6---------------"),
        ('q', Wood, 0.5, "x..x..x.x..x..x."),
        ('l', Luo, 0.5, "x...........x... ........x...x..."),
        ('H', Hah, 0.8, "......x.......x. ......x...x.x.x."),
    ],
    form: &["GtzP<", "*kchdbwr", "kchodbCsr!", "*kchodbwfH", "kchdbCSrX!", "GqPeT", "dbCqf?", "Tqzdb</!", "*^kchodbwsrH", "^kchodbCSrfXl#"],
};

/// THE ISLAND: a tournament. Drums the size of a door, a riff that comes down like one, a shamisen, and a flute that has all
/// the time in the world. (The master's training goes at 138 and is heard at 69: this is as heavy at 104.)
pub(super) const ISLAND: Song = Song {
    bpm: 104.0, swing: 0.0, key: 62, scale: PHRYGIAN, pump: 0.1,
    lines: &[
        ('G', Gong, 0.9, "x............... ................ ................ ................"),
        ('T', Taiko, 1.0, "X..x..X.x..xX.x. X..x..X.x.xxX.xx"),
        ('t', Timpani, 0.8, "0.......0...0... 0.......0...0... 0.......0...0... 1-------4-------"),
        ('k', Kick, 1.0, "x.....x...x..... x.....x...x..x.."),
        ('c', Snare, 1.0, "........X....... ........X.....o."),
        ('h', Hat, 0.42, "x.x.x.x.x.x.x.x."),
        ('b', Bass, 0.9, "0-..0.0.1---0... 0-..0.0.3-1-0... 0-..0.0.1---3... 5---4---3---1---"),
        ('L', Cellos, 0.9, "0-..0.0.1---0... 0-..0.0.3-1-0... 0-..0.0.1---3... 5---4---3---1---"),
        ('g', Guitar, 0.6, "0-..0.0.1---0... 0-..0.0.3-1-0... 0-..0.0.1---3... 5---4---3---1---"),
        ('r', Horns, 0.75, "7-------7-7-8-v. 7-------A---8-v. 7-------7-7-8-v. C---B---A---8-v."),
        ('S', Strings, 0.85, "B-------C---B--- A-----8-A------- B-------C---E--- C---8---B---A---"),
        ('s', Shamisen, 0.9, "7..7..8.B..A.8.. 7..7..5.4....... 7..7..8.B..C.B.. A.8.7.5.8......."),
        ('a', Koto, 0.6, "4.5.7.5.4.5.7.8. 7.5.4.5.7.5.4.1. 3.5.7.5.3.5.7.A. 8.7.5.4.5.7.8.B."),
        ('f', Flute, 1.0, "7-------8---7--- 5-----4-5------- 7-------A---B--- A-----8-7-------"),
        ('z', Shiver, 0.55, "4--------------- 5--------------- 4--------------- 1---------------"),
        ('H', Hah, 0.85, "x.......x....... x.......x...x..."),
        ('w', Wood, 0.5, "....x.......x.x."),
    ],
    form: &["GTfw", "*kcTbLH", "kcTbLgs!", "*kchbLSr", "kchbLgSrH!", "wafz", "TtbLz</!", "*^kcTbLgsrH", "^kchTbLSrg#"],
};

/// THE COLOSSEUM: a duel. A bell, somebody whistling, one low guitar; horses; and then the amplifiers, a trumpet and the kettledrums. (The Way of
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
        ('T', Timpani, 0.7, "0.......0...0.0. g.......g...g.g. f.......f...f.f. e.......e...1.4."),
        ('l', Cellos, 0.7, "0-------------g- g-------------f- f-------------e- e-------1---4---"),
        ('j', Jawbone, 0.55, "x............... ................"),
        ('W', Whip, 0.8, "............x... ................"),
    ],
    form: &["wtBj", "*tskbnoW", "*KcgbmhW", "KcGbmvlho!", "*KcgbShW", "KcGbSmvT!", "wtBj", "wtsknbTl<!", "*^KcGbmvlhW", "^KcgbSmTho#"],
};

/// The title and attract theme: Shaolin martial arts meets 90s New York boom bap — temple gong, taiko, wailing erhu, pipa and
/// shakuhachi fused with dusty vinyl, menacing low horns, haunting upright piano, rattling tambourine and a head-nodding breakbeat.
pub(super) const WALKOUT: Song = Song {
    bpm: 94.0, swing: 0.22, key: 60, scale: MINOR, pump: 0.36,
    lines: &[
        ('v', Dust, 1.0, "xxxxxxxxxxxxxxxx"),
        ('G', Gong, 0.9, "x............... ................ ................ ................"),
        ('l', Luo, 0.55, "x............... ................ ............x... ................"),
        ('D', Taiko, 0.85, "X.......X...X... X.......X.x.X.x."),
        ('w', Wood, 0.45, "..x...x...x..x.. ..x...x...x.x.o."),
        ('k', Boom, 1.0, "x..x....x.x..... x..x......x...x. x..x....x.x..... x..x....x.x...x."),
        ('c', Bap, 1.0, "....X.......X..o ....X..o....X... ....X.......X..o ....X..o..o.X.oo"),
        ('h', Hat, 0.46, "x.x.x.xxx.x.x.x. x.x.x.x.x.x.x.xx"),
        ('o', Open, 0.24, "..............x. ......x........."),
        ('T', Tamb, 0.34, "....x.......x.x. ....x..x....x..."),
        ('b', Bass, 0.90, "7--7..x.7-9.7.6. 7--7..x...6.8.6. 5--5..x.5-7.5.4. 4--4..x.6-8.9.6."),
        ('u', Sub808, 0.72, "0-----..0---.... 0-----....g---.. f-----..f---.... e-----....g---.."),
        ('L', Cellos, 0.78, "0-----0.2---0--- 0-----g.1---g--- f-----f.0---f--- e-----e.g---1---"),
        ('p', Upright, 0.72, "0-....0-....0... ..0-..0-....g... f-....f-....f... ..e-..e-..g-...."),
        ('P', Piano, 0.85, "7...9...B---9-7. 6---7---4------- C...B...9---7-9. B---9---8---6---"),
        ('F', Horns, 0.78, "0-------....0-g. 0---2---g---v... f-------....f-e. e-------g-1-v..."),
        ('r', Horns, 0.76, "......7.9-7-v... ........6.4-v... ......C.B-9-v... 8---9---B-D-v..."),
        ('s', Strings, 0.76, "7-------9---B--- D---B---9---7--- C-------B---9--- 8---9---B-------"),
        ('z', Shiver, 0.55, "4--------------- 4--------------- 5--------------- 4---------------"),
        ('e', Erhu, 0.82, "7-----9-B---9-7- 6-----7-4------- C-----B-9---7-9- B-----9-8---6---"),
        ('t', Pipa, 0.80, "7..9.B..7---.... 6..7.9..4---.... C..B.9..C---.... B..9.8..6.7.8.9."),
        ('f', Flute, 0.78, "7-------9-7-6--- 4-------........ C-------B-9-7--- 8-------........"),
        ('x', Scratch, 0.88, "............x.x. ..........x.x.xx ............x.x. ......x.x.x.xxx."),
        ('y', Hey, 0.88, "....x.......x..."),
        ('H', Hah, 0.82, "x.............x. ......x.......x."),
    ],
    form: &[
        "GvzfFp<",
        "*vkchTbuPl",
        "*vkchoTbupFwx?",
        "*vkchoTbuLsrPy",
        "Gvzfptlw?",
        "*vkchoTbuDetxH",
        "*vkchoTbuDFsrPyH",
        "*vkchoTbuDLerPtxlH#",
    ],
};
