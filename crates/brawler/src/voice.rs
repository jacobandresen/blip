//! The fighters' voices: shouts, grunts and cries spelled out in letters, and a throat that says them. They are made on the
//! device as a fight is announced (`kit.rs`): thirty takes are a moment's work, and all of them would be a megabyte to download.

use crate::roster::ROSTER;
use blip::cosy::SR;
use crate::tunes::foley::{trimmed, Place};
use blip::wav::{encode_pcm16_music, low_pass, room, soft_limit_to_pcm16, Rng, MIX_KNEE};
use std::f32::consts::PI;

/// A throat: the pitch it speaks at, how far up its vowels sit (a shorter one lifts them) and how rough it gets in a shout.
#[derive(Clone, Copy)]
pub(crate) struct Throat { pub(crate) f0: f32, pub(crate) size: f32, pub(crate) rasp: f32 }

/// A fighter's throat, and what they say with it: the breath let go with a quick blow, the shout behind a big one, the grunt at a
/// light hit taken, the cry at a heavy one, and the last one. Between the blows (`temper.rs`) they groan when they hurt, growl when
/// their blood is up, and are heard to be afraid.
pub(crate) struct Voice {
    pub(crate) throat: Throat, breath: [&'static str; 2], kiai: [&'static str; 5], grunt: [&'static str; 4], cry: [&'static str; 3], last: &'static str,
    groan: [&'static str; 3], growl: [&'static str; 3], fear: [&'static str; 2],
}

/// Out of breath, all are alike but for their throats: in, and out. A high voice sounds in it, a low one hardly.
const PANTS: [[&str; 4]; 2] = [["HHHH_hhhhhh", "HHH_hhAAh", "HHHHH_hhhhAA", "HH_hhh_HHH_hhhh"], ["HHHH_hAAAAh", "HHH_AAAh", "HHHHH_hAAAAAh", "HH_hAAh_HHH_hAAAh"]];

/// In the roster's order.
pub(crate) const VOICES: [Voice; ROSTER] = [
    // RYUKA: the dojo.
    Voice { throat: Throat { f0: 122.0, size: 1.0, rasp: 0.35 }, breath: ["hs", "hh"], kiai: ["kiyaaah", "eeiih", "haaah", "seiyaah", "toaaah"], grunt: ["uuh", "agh", "ngh", "oof"], cry: ["aaargh", "ooohh", "uwaagh"], last: "uwaaaaah",
        groan: ["nnnuuuh~~~~", "huuuuuh~~~", "ssaaaAAh"], growl: ["hrrraaaaaaa", "seeiyaaaaa", "ooorraaaaah"], fear: ["HHuh_huh", "nnn_HHah"] },
    // BRUTUS: from the bottom of the barrel.
    Voice { throat: Throat { f0: 94.0, size: 0.88, rasp: 0.75 }, breath: ["huh", "hrh"], kiai: ["hraaah", "huuuh", "oraaah", "rraaagh", "hoooah"], grunt: ["ugh", "oof", "hrng", "uuf"], cry: ["rraaagh", "oooohh", "aauugh"], last: "oraaaaah",
        groan: ["uuuurrr~~~~~", "hooooooh~~~", "mmmnuuh~~~~"], growl: ["grrraaaaaaagh", "hah_hah_haaaaa", "hrrrooooooah"], fear: ["HHoo_oh", "uh_uh_nngh"] },
    // KESTREL
    Voice { throat: Throat { f0: 218.0, size: 1.16, rasp: 0.15 }, breath: ["hh", "hs"], kiai: ["haaah", "hiyaah", "yaaah", "taeeh", "ayaah"], grunt: ["ah", "uh", "eh", "ngh"], cry: ["aaaah", "uuuhh", "ooaaah"], last: "aaaaaah",
        groan: ["aaaah_HHAA", "nnnuuuAAh", "ooooouhAA"], growl: ["yeeaaaaaah", "hraaaaaaa", "kamooooon"], fear: ["HH_ah_ah", "oh_noo"] },
    // JADE
    Voice { throat: Throat { f0: 232.0, size: 1.2, rasp: 0.12 }, breath: ["hs", "hh"], kiai: ["kiyaah", "haiih", "taaah", "yaaah", "heeaah"], grunt: ["eh", "ah", "uh", "ngh"], cry: ["aaaah", "ooouhh", "uaaah"], last: "iyaaaaah",
        groan: ["eeeeh_sAAh", "mmmuuuAAh", "aaaaaAAAh"], growl: ["haaiiyaaaaa", "tsaaaaaaa", "yaaaaaaeh"], fear: ["HH_ih_ih", "nnh_HHah"] },
    // REGENT: gives orders.
    Voice { throat: Throat { f0: 98.0, size: 0.92, rasp: 0.3 }, breath: ["hm", "hh"], kiai: ["haaah", "raaah", "hoooh", "hraaah", "yaaaah"], grunt: ["ngh", "uuh", "hrm", "agh"], cry: ["aaargh", "ooouhh", "noooh"], last: "naaaaaah",
        groan: ["hrrrmm~~~~", "ngaaaaah~~~", "uuuuuuh~~~"], growl: ["hraaaaaaargh", "hah_ha_haaaaa", "hoooooorrr"], fear: ["HHnoo", "uh_nain_nain"] },
    // KITE
    Voice { throat: Throat { f0: 206.0, size: 1.14, rasp: 0.25 }, breath: ["ts", "hs"], kiai: ["taaah", "haaah", "seeiih", "yaaah", "hooaah"], grunt: ["uh", "ngh", "ah", "oof"], cry: ["aaagh", "uuuhh", "aaauh"], last: "aaaaaaah",
        groan: ["tsss_aaaAAh", "uuuuuhAA", "nnnuuuh~~"], growl: ["raaaaaaah", "ooraaaaaaa", "heh_heh_yaaaaa"], fear: ["HH_uh_HH", "oh_oh_oh"] },
    // AURELIA: across the whole arena.
    Voice { throat: Throat { f0: 184.0, size: 1.08, rasp: 0.45 }, breath: ["hh", "huh"], kiai: ["raaaah", "yaaaah", "haaaah", "araaah", "hiyaaah"], grunt: ["ugh", "ah", "ngh", "uuh"], cry: ["aaargh", "ooohh", "raaagh"], last: "raaaaaah",
        groan: ["ngaaaaaAAh", "uuuuh_sAAh", "hoooooh~~"], growl: ["aaarrraaaaaah", "hraaaaaaaa", "yaaaaaarrgh"], fear: ["HHah_aah", "nnn_noo"] },
    // MACK: breathes out with his hands, as boxers do.
    Voice { throat: Throat { f0: 108.0, size: 0.96, rasp: 0.5 }, breath: ["ts", "huh"], kiai: ["huuuh", "hoooh", "yaaah", "woooh", "oraaah"], grunt: ["uh", "oof", "agh", "huuf"], cry: ["aaaagh", "ooouhh", "aauuh"], last: "oooaaaah",
        groan: ["oooooh_maan~~", "uuuuuuh~~~", "sssuuuuAAh"], growl: ["yeeeaaaaaah", "kamoooooooon", "wooooooorrgh"], fear: ["oh_no_no", "HHoh_huh"] },
    // DRAKE: from the chest. (A falsetto made here read once as a chicken and once as a cat.) Short, half of it breath, and nothing after it.
    Voice { throat: Throat { f0: 136.0, size: 1.02, rasp: 0.45 }, breath: ["ts", "ss"], kiai: ["hwooah", "hooaah", "hwaah", "wataaah", "haaah"], grunt: ["uh", "ah", "hm", "ngh"], cry: ["aaagh", "ooohh", "waaagh"], last: "hwaaaaah",
        groan: ["hmmmmuuh~~~", "ssss_uuuhAA", "uuuuuuh~~~"], growl: ["wooooaaaaaah", "waaaaaaiii", "hooo_taaaaaa"], fear: ["HHuh_HH", "uuh_uuh"] },
    // LANCER
    Voice { throat: Throat { f0: 104.0, size: 0.95, rasp: 0.3 }, breath: ["hs", "huh"], kiai: ["haaah", "kiaaah", "huuuh", "hyaaah", "seeiaah"], grunt: ["uuh", "ngh", "oof", "hrm"], cry: ["aaaargh", "ooohh", "uuaagh"], last: "aaaaaaah",
        groan: ["hrrrmuuh~~~~", "uuuuuuh~~~", "sss_ooooh~~~"], growl: ["yeeaaaaaargh", "hraaaaaaagh", "kamon_raaaaah"], fear: ["HHuh_oh", "ngh_huh_huh"] },
];

/// What a letter does with the mouth: its three resonances, how loud the cords and the breath are, how many seconds it takes, and the
/// pitch of the noise it bursts out with (k and t) or hisses (s).
struct Letter { mouth: [f32; 3], cords: f32, breath: f32, secs: f32, noise: f32 }
/// How far down the cords fall in a creak: to some forty beats a second, each heard by itself.
const CREAK: f32 = 0.3;

fn letter(c: char) -> Letter {
    let of = |mouth, cords, breath, secs, noise| Letter { mouth, cords, breath, secs, noise };
    match c {
        'a' => of([860.0, 1300.0, 2650.0], 1.0, 0.0, 0.066, 0.0),
        'e' => of([560.0, 1850.0, 2550.0], 0.95, 0.0, 0.06, 0.0),
        'i' => of([330.0, 2250.0, 3000.0], 0.8, 0.0, 0.055, 0.0),
        'o' => of([520.0, 880.0, 2450.0], 0.95, 0.0, 0.066, 0.0),
        'u' => of([650.0, 1180.0, 2400.0], 0.95, 0.0, 0.055, 0.0),
        'w' => of([330.0, 720.0, 2300.0], 0.55, 0.0, 0.04, 0.0),
        'y' => of([300.0, 2200.0, 3000.0], 0.6, 0.0, 0.035, 0.0),
        'r' => of([480.0, 1250.0, 1650.0], 0.75, 0.05, 0.05, 0.0),
        'n' | 'm' => of([280.0, 1100.0, 2300.0], 0.35, 0.05, 0.06, 0.0),
        'g' => of([320.0, 1650.0, 2150.0], 0.3, 0.12, 0.045, 0.0),
        'k' => of([500.0, 1900.0, 2500.0], 0.0, 0.1, 0.034, 1900.0),
        't' => of([450.0, 1800.0, 2700.0], 0.0, 0.05, 0.03, 3600.0),
        'f' => of([500.0, 1100.0, 2400.0], 0.0, 0.5, 0.05, 0.0),
        's' => of([400.0, 1700.0, 2600.0], 0.0, 0.05, 0.075, 5200.0),
        // A voice let go on the breath; the creak it ends in (through the vowel next to it); breath drawn in; and nothing at all.
        'A' => of([760.0, 1250.0, 2600.0], 0.32, 0.7, 0.06, 0.0),
        '~' => of([0.0; 3], 0.8, 0.12, 0.06, 0.0),
        'H' => of([620.0, 1450.0, 2650.0], 0.0, 0.9, 0.07, 0.0),
        '_' => of([0.0; 3], 0.0, 0.0, 0.06, 0.0),
        // (Breath through whatever vowel is next to it.)
        _ => of([0.0; 3], 0.0, 0.8, 0.05, 0.0),
    }
}

/// `word` as `v` shouts it, the pitch going from `pitch[0]` times the voice's own up to `pitch[1]` and down to `pitch[2]`, trembling
/// as much as `shake` says, and out of air in the last `stop` seconds.
fn say(v: &Throat, word: &str, pitch: [f32; 3], shake: f32, stop: f32, seed: u32) -> Vec<f32> {
    let mut letters: Vec<Letter> = word.chars().map(letter).collect();
    // (A breath drawn swells, and one let go dies away.)
    let said: Vec<char> = word.chars().collect();
    let mut at = 0;
    for run in said.chunk_by(|a, b| a == b) {
        for (i, l) in letters[at..].iter_mut().take(run.len()).enumerate().filter(|_| run.len() > 2) {
            let k = (i as f32 + 0.5) / run.len() as f32;
            l.breath *= match run[0] { 'H' => 0.25 + k, 'h' => 1.25 - k, _ => 1.0 };
        }
        at += run.len();
    }
    for i in 0..letters.len() {
        if letters[i].mouth[0] > 0.0 { continue; }
        let near = letters[i + 1..].iter().chain(letters[..i].iter().rev()).find(|l| l.mouth[0] > 0.0);
        letters[i].mouth = near.map_or([600.0, 1300.0, 2500.0], |l| l.mouth);
    }
    let secs: f32 = letters.iter().map(|l| l.secs).sum();
    let mut rng = Rng(seed);
    let mut out = vec![0.0f32; ((secs + 0.09) * SR) as usize];
    let (mut at, mut left) = (0, letters[0].secs);
    let (mut mouth, mut cords, mut breath) = (letters[0].mouth, 0.0f32, 0.0f32);
    // The cords: where in a cycle they are, and how this cycle differs from the last. Shouting, every other one is weaker.
    let (mut turn, mut weak, mut off, mut dim) = (0.0f32, false, 0.0f32, 1.0f32);
    let (mut low_air, mut soft, mut fall) = (0.0f32, 0.0f32, 1.0f32);
    // Nobody holds a note while he hits: the pitch strays by a few parts in a hundred, slowly and quickly.
    let (mut slow, mut quick) = (0.0f32, 0.0f32);
    let (mut tubes, mut hiss) = ([(0.0f32, 0.0f32); 5], (0.0f32, 0.0f32));
    let mut shape = [(0.0f32, 0.0f32); 5];
    // Pushed, a voice rings at 2 to 4 kHz, some 15 dB under its loudest: these lift it there.
    let mut lift = [(0.95f32, 0.0f32), (0.75, 0.0)];
    for (i, o) in out.iter_mut().enumerate() {
        let t = i as f32 / SR;
        while left <= 0.0 && at + 1 < letters.len() { at += 1; left += letters[at].secs; }
        left -= 1.0 / SR;
        let l = &letters[at];
        for (m, to) in mouth.iter_mut().zip(l.mouth) { *m += (to - *m) / (0.013 * SR); }
        let end = ((secs + 0.05 - t) / stop).clamp(0.0, 1.0);
        cords += (l.cords * end - cords) / (0.007 * SR);
        breath += (l.breath * end - breath) / (0.006 * SR);
        let k = (t / secs).min(1.0);
        let (from, to, k) = if k < 0.3 { (pitch[0], pitch[1], k / 0.3) } else { (pitch[1], pitch[2], (k - 0.3) / 0.7) };
        fall += (if said[at] == '~' { CREAK } else { 1.0 } - fall) / (0.03 * SR);
        let tremble = shake * (2.0 * PI * 8.5 * t).sin();
        let stray = rng.noise();
        slow += (stray * 1.6 - slow) * 0.0009;
        quick += (stray * 0.5 - quick) * 0.004;
        turn += v.f0 * (1.0 + slow + quick) * fall * (from + (to - from) * k * k * (3.0 - 2.0 * k)) * (1.0 + off + 0.05 * tremble) / SR;
        if turn >= 1.0 {
            turn -= 1.0;
            weak = !weak;
            off = rng.noise() * (0.02 + 0.05 * v.rasp);
            dim = 1.0 - rng.next_f32() * (0.1 + 0.25 * v.rasp) - if weak { 0.45 * v.rasp } else { 0.0 };
        }
        // Air let through as they open, and stopped short: the snap of the closing is what makes a voice loud.
        // (In a creak they open no longer than before, and stay shut the rest of the time.)
        let turn = turn / fall;
        let flow = if turn < 0.36 { 0.5 * (PI * turn / 0.36).sin() } else if turn < 0.55 { -(PI * 0.5 * (turn - 0.36) / 0.19).sin() } else { -(-(turn - 0.55) / 0.012).exp() };
        // (Breath goes in pulses only while the cords do.)
        let open = if turn < 0.55 { 1.0 } else { (1.0 - 0.65 * cords.min(1.0)) * fall };
        let air = rng.noise();
        // (Breath is soft: half as loud with every octave over 800 Hz, before the mouth gets at it.)
        low_air += (air - low_air) * 0.11;
        soft += (low_air - soft) * 0.33;
        let mut x = flow * dim * cords * (1.0 - 0.45 * shake * (0.5 + tremble * 0.5)) + open * (2.2 * soft * breath + air * (0.15 + 0.38 * v.rasp) * cords);
        if i % 16 == 0 {
            for (s, (hz, wide)) in shape.iter_mut().zip([(mouth[0], 80.0), (mouth[1], 95.0), (mouth[2], 120.0), (3200.0, 145.0), (3800.0, 210.0)]) {
                let hz = (hz * v.size).min(6500.0);
                // (With the cords apart the mouth rings less.)
                *s = (2.0 * (PI * hz / SR).sin(), wide * (1.0 + 1.6 * (breath - cords).clamp(0.0, 1.0)) / hz);
            }
        }
        // (While the cords are open the lungs behind them swallow some of the ring.)
        let wet = if turn < 0.55 { 1.5 } else { 1.0 };
        for ((f, damp), (low, band)) in shape.iter().zip(&mut tubes) {
            *band += f * (x - *low - damp * wet * *band);
            *low += f * *band;
            x = *low;
        }
        for (by, last) in &mut lift { (x, *last) = (x - *by * *last, x); }
        x *= 12.0;
        if l.noise > 0.0 {
            // (k and t burst in their first hundredth of a second; s goes on.)
            let gone = l.secs - left;
            let amp = if l.noise > 5000.0 { 0.8 * (gone / 0.02).min(1.0) * (left / 0.02).clamp(0.0, 1.0) } else { 2.2 * (-gone / 0.006).exp() };
            let f = 2.0 * (PI * l.noise / SR).sin();
            hiss.1 += f * (air * amp - hiss.0 - 0.7 * hiss.1);
            hiss.0 += f * hiss.1;
            x += hiss.1;
        }
        *o = x;
    }
    out
}

/// What is said, and when.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub(crate) enum Cry { Breath, Kiai, Grunt, Hurt, Last, Pant, Groan, Growl, Fear }

/// How a voice goes through each shout (up, on, away: times its own pitch), and through each cry.
const SHOUTS: [[f32; 3]; 5] = [[1.3, 2.35, 1.55], [1.2, 2.15, 1.7], [1.35, 2.25, 1.4], [1.1, 2.0, 2.3], [1.6, 2.2, 1.25]];
const CRIES: [[f32; 3]; 3] = [[1.9, 2.2, 1.1], [1.35, 1.45, 0.85], [2.2, 1.9, 0.9]];
const GROANS: [[f32; 3]; 3] = [[1.2, 1.3, 0.85], [1.05, 1.4, 0.95], [1.5, 1.25, 0.8]];
const GROWLS: [[f32; 3]; 3] = [[1.35, 1.9, 1.5], [1.2, 1.55, 1.75], [1.7, 1.95, 1.15]];

/// `word` out of `throat`, as loud as 1 in its loudest fiftieth of a second.
pub(crate) fn call(throat: &Throat, word: &str, pitch: [f32; 3], shake: f32, seed: u32) -> Vec<f32> { evened(say(throat, word, pitch, shake, 0.12, seed)) }

fn evened(mut take: Vec<f32>) -> Vec<f32> {
    let loudest = take.chunks(882).map(|c| (c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt()).fold(1e-6, f32::max);
    for x in &mut take { *x /= loudest; }
    take
}

/// Take `n` of fighter `who`'s `cry`, heard at `place`: a WAV as loud as a voice pushed to its limit.
pub(crate) fn said(who: usize, cry: Cry, n: usize, place: &Place) -> Vec<u8> {
    let v = &VOICES[who];
    let (word, pitch, loud) = match cry {
        Cry::Breath => (v.breath[n], [1.3, 1.3, 1.0], 0.4),
        Cry::Kiai => (v.kiai[n], SHOUTS[n], 1.0),
        Cry::Grunt => (v.grunt[n], [1.5, 1.45 + 0.1 * n as f32, 0.95], 0.75),
        Cry::Hurt => (v.cry[n], CRIES[n], 1.0),
        Cry::Last => (v.last, [1.9, 2.3, 0.75], 1.0),
        Cry::Pant => (PANTS[(v.throat.f0 > 170.0) as usize][n], [1.2, 1.15, 0.95], 0.36),
        Cry::Groan => (v.groan[n], GROANS[n], 0.68),
        Cry::Growl => (v.growl[n], GROWLS[n], 1.0),
        Cry::Fear => (v.fear[n], [1.9, 2.0, 1.75], 0.6),
    };
    // (A high voice has less room over it.)
    let up = if v.throat.f0 > 170.0 && cry != Cry::Breath { 0.86 } else { 1.0 };
    // Growled, it is torn; afraid, it shakes, and a little when it hurts.
    let throat = Throat { rasp: v.throat.rasp + if cry == Cry::Growl { 0.4 } else { 0.0 }, ..v.throat };
    let shake = match cry { Cry::Fear => 1.0, Cry::Groan => 0.35, _ => 0.0 };
    // (A shout stops as the blow does.)
    let stop = if cry == Cry::Kiai { 0.05 } else { 0.12 };
    let mut take = evened(say(&throat, word, pitch.map(|p| p * up), shake, stop, 0x7A1 + ((who * 9 + cry as usize) * 8 + n) as u32 * 7919));
    // Dubbed onto a film's sound track: no chest under 300 Hz, no air over 7 kHz, and the louder it is the harder it is driven.
    let (drive, mut low) = (0.9 + 1.3 * loud * loud, 0.0f32);
    for x in &mut take { low += (*x - low) * (2.0 * PI * 300.0 / SR); *x = ((*x - low) * drive).tanh(); }
    low_pass(&mut take, 7000.0);
    room(&mut take, 0.2);
    place.fill(&mut take);
    for x in &mut take { *x *= loud * MIX_KNEE; }
    encode_pcm16_music(&trimmed(soft_limit_to_pcm16(&take, MIX_KNEE)))
}
