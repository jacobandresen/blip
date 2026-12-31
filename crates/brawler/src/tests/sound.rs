//! What a fight sounds like: the generated effects and themes.

use super::*;

// ---- what a fight sounds like -------------------------------------------

/// Every sample of a mono 16-bit WAV, as floats.
pub(crate) fn wav_samples(wav: &[u8]) -> Vec<f32> {
    blip::wav::pcm_samples(wav).map(|s| s as f32 / 32768.0).collect()
}

/// How much energy a sound carries at one frequency — one bin of a
/// discrete Fourier transform, done the direct way. Forty of these is a
/// coarse spectrum, which is all any question here needs.
pub(crate) fn bin(s: &[f32], hz: f32) -> f32 {
    let w = 2.0 * std::f32::consts::PI * hz / 44_100.0;
    let (mut re, mut im) = (0.0f32, 0.0f32);
    for (i, x) in s.iter().enumerate() {
        re += x * (w * i as f32).cos();
        im += x * (w * i as f32).sin();
    }
    (re * re + im * im).sqrt() / s.len() as f32
}

/// The frequency a sound sits on and how much it stands out. Not zero
/// crossings: a hit is two thirds hiss, and noise swamps the thump's pitch.
pub(crate) fn dominant(wav: &[u8], lo: f32, hi: f32) -> (f32, f32) {
    let s = wav_samples(wav);
    let n = 40;
    let bins: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            let hz = lo * (hi / lo).powf(i as f32 / (n - 1) as f32);
            (hz, bin(&s, hz))
        })
        .collect();
    let mean = bins.iter().map(|b| b.1).sum::<f32>() / n as f32;
    let peak = bins.iter().copied().fold((0.0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
    (peak.0, peak.1 / mean.max(1e-9))
}

/// Where the middle of a sound's energy is between `lo` and `hi` Hz.
fn centre(wav: &[u8], lo: f32, hi: f32) -> f32 {
    let s = wav_samples(wav);
    let bins: Vec<(f32, f32)> = (0..60).map(|i| { let hz = lo * (hi / lo).powf(i as f32 / 59.0); (hz, bin(&s, hz).powi(2) * hz) }).collect();
    (bins.iter().map(|b| b.0.ln() * b.1).sum::<f32>() / bins.iter().map(|b| b.1).sum::<f32>().max(1e-9)).exp()
}

const HOME: usize = 6;

#[test]
pub(crate) fn a_combo_climbs_as_it_lands() {
    // Each light hit of a string lands higher than the one before (over nine takes: a short burst of noise is a lottery).
    for (who, f) in FIGHTERS.iter().enumerate() {
        let at = |step: usize| (0..9).map(|n| centre(&kit::make(Take::Jab(step), n, who, HOME), 120.0, 6000.0)).sum::<f32>() / 9.0;
        let c = [0, 1, 2].map(at);
        println!("{:8} {c:.0?}", f.name);
        assert!(c[1] > c[0] * 1.05 && c[2] > c[1] * 1.05, "{}'s light hits do not climb: {c:?}", f.name);
    }
}

#[test]
pub(crate) fn a_body_hitting_the_floor_does_not_sound_like_a_jab() {
    // A knockdown is the biggest thing in a round: lower than a jab, wherever it is, and longer: several blows, not one.
    for (stage, name) in STAGE_NAMES.iter().enumerate() {
        let at = |kind| centre(&kit::make(kind, 0, 0, stage), 60.0, 3000.0);
        let (fall, heavy, jab) = (at(Take::Fall), at(Take::Heavy), at(Take::Jab(0)));
        println!("{name:15} fall {fall:.0} Hz, heavy {heavy:.0}, jab {jab:.0}");
        assert!(fall < jab * 0.8 && heavy < jab, "at {name} a body lands at {fall:.0} Hz, a heavy blow at {heavy:.0}, a jab at {jab:.0}");
    }
    let secs = |kind| wav_seconds(&kit::make(kind, 0, 0, HOME));
    assert!(secs(Take::Fall) > secs(Take::Jab(0)) * 1.2, "a body lands in {:.2} s, a jab in {:.2}", secs(Take::Fall), secs(Take::Jab(0)));
}

#[test]
pub(crate) fn the_air_goes_past_when_the_blow_can_land() {
    for (kind, at) in [(Take::Air, WHISH), (Take::BigAir, SWING)] {
        let s = wav_samples(&kit::make(kind, 0, 0, HOME));
        let loud = |i: usize| s[i * 220..(i + 1) * 220].iter().map(|x| x * x).sum::<f32>();
        let peak = (0..s.len() / 220).max_by(|&a, &b| loud(a).total_cmp(&loud(b))).unwrap() as f32 * 0.01;
        assert!((peak - at).abs() < 0.03, "{kind:?} is loudest at {peak:.3}s, and its blow lands at {at}s");
    }
}

/// How a sound's energy lies in eight bands, in dB, evened out: alike is a few dB apart over all of them.
fn look(wav: &[u8]) -> [f32; 8] {
    let s = wav_samples(wav);
    let db = [150.0, 300.0, 450.0, 700.0, 1100.0, 1800.0, 2800.0, 4500.0].map(|hz: f32| {
        let near: f32 = (0..9).map(|i| bin(&s, hz * (0.84 + 0.04 * i as f32)).powi(2)).sum();
        10.0 * near.max(1e-14).log10()
    });
    let mean = db.iter().sum::<f32>() / 8.0;
    db.map(|d| d - mean)
}
fn apart(a: &[f32; 8], b: &[f32; 8]) -> f32 { (a.iter().zip(b).map(|(a, b)| (a - b).powi(2)).sum::<f32>() / 8.0).sqrt() }

#[test]
pub(crate) fn every_place_is_known_with_the_eyes_shut() {
    let all = |kind: Take| -> Vec<(Vec<f32>, [f32; 8])> { (0..STAGES).map(|stage| { let wav = kit::make(kind, 0, 0, stage); (wav_samples(&wav), look(&wav)) }).collect() };
    let rms = |s: &[f32]| (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt();
    let beds = all(Take::Bed);
    for a in 0..STAGES {
        let s = &beds[a].0;
        assert!((0.09..0.14).contains(&rms(s)), "{} hums at {:.3}", STAGE_NAMES[a], rms(s));
        // It goes round without a jump.
        let step = s.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        assert!((s[0] - s[s.len() - 1]).abs() <= step, "{}'s loop jumps", STAGE_NAMES[a]);
        for b in 0..a { let d = apart(&beds[a].1, &beds[b].1); assert!(d > 1.5, "{} and {} sound alike: {d:.1} dB", STAGE_NAMES[a], STAGE_NAMES[b]); }
    }
    // Nothing heard now and then is heard in two places.
    let calls: Vec<([f32; 8], usize, usize)> = (0..4).flat_map(|k| all(Take::Around(k)).into_iter().enumerate().map(move |(stage, (_, l))| (l, stage, k))).collect();
    for (i, a) in calls.iter().enumerate() { for b in &calls[..i] { let d = apart(&a.0, &b.0); assert!(d > 1.5, "{} {} and {} {} sound alike: {d:.1} dB", STAGE_NAMES[a.1], a.2, STAGE_NAMES[b.1], b.2); } }
}

#[test]
pub(crate) fn everybody_hits_in_a_way_of_their_own_and_every_place_answers_in_its_own() {
    let hits: Vec<[f32; 8]> = (0..ROSTER).map(|who| look(&kit::make(Take::Heavy, 0, who, HOME))).collect();
    for a in 0..ROSTER { for b in 0..a {
        let d = apart(&hits[a], &hits[b]);
        assert!(d > 1.0, "{} and {} hit alike: {d:.1} dB apart", FIGHTERS[a].name, FIGHTERS[b].name);
    } }
    let falls: Vec<Vec<u8>> = (0..STAGES).map(|stage| kit::make(Take::Fall, 0, 0, stage)).collect();
    for a in 0..STAGES { for b in 0..a {
        let d = apart(&look(&falls[a]), &look(&falls[b]));
        assert!(d > 1.0 || (wav_seconds(&falls[a]) - wav_seconds(&falls[b])).abs() > 0.2, "{} and {} have the same floor: {d:.1} dB", STAGE_NAMES[a], STAGE_NAMES[b]);
    } }
}

#[test]
pub(crate) fn one_blow_and_one_voice_are_heard_at_a_time() {
    let of = |kind| (Sfx::Of(kind, 0), 1.0);
    let mut floor = crate::sound::Floor::default();
    // Everything a knockout asks for in one frame: the last blow and the bone at once, the cry on its heels, and then the crowd.
    let asked = [of(Take::BigAir), (Sfx::Counter, 1.0), of(Take::Crack), of(Take::BigKick), (Sfx::Ready, 1.0), (Sfx::Ko, 1.0), of(Take::Said(Cry::Last)), of(Take::Crowd)];
    let heard: Vec<(usize, Sfx)> = (0..120).flat_map(|k| floor.give(if k == 0 { &asked[..] } else { &[] }.iter().copied(), F).into_iter().map(move |(s, _)| (k, s))).collect();
    let at = |s: (Sfx, f32)| heard.iter().find(|h| h.1 == s.0).map(|h| h.0);
    assert_eq!((heard.len(), at(asked[2]), at(asked[5])), (4, Some(0), Some(0)), "{heard:?}");
    assert!((3..12).contains(&at(asked[6]).unwrap()) && (40..90).contains(&at(asked[7]).unwrap()), "{heard:?}");
    // The place itself waits till nobody strikes.
    let gulls = of(Take::Around(1));
    let when = (0..300).find(|&k| {
        let asked = [Some(gulls).filter(|_| k == 0), Some(of(Take::Air)).filter(|_| k < 120 && k % 15 == 0)];
        floor.give(asked.into_iter().flatten(), F).contains(&gulls)
    });
    assert!(when.is_some_and(|k| k > 120), "heard at {when:?}");
}

#[test]
pub(crate) fn a_click_dies_away_at_any_pitch() {
    for hz in (0..60).map(|i| 60.0 * 1.1f32.powi(i)).filter(|hz| *hz < 16_000.0) { for q in [0.5f32, 0.9, 1.2, 3.0, 8.0] {
        let mut s = tunes::foley::Foley::new(0.3, 1);
        s.band(0.0, hz, q, 1.0, 0.0002, 0.03);
        let most = |s: &[f32]| s.iter().map(|x| x.abs()).fold(0.0, f32::max);
        assert!(most(&s.buf) < 2.0 + q && most(&s.buf[7000..]) < 0.05, "{hz:.0} Hz, q {q}: {} and then {}", most(&s.buf), most(&s.buf[7000..]));
    } }
}

#[test]
pub(crate) fn no_boom_drowns_the_fight() {
    // The loudest twentieth of a second, and how much of it all is under 120 Hz (kept at half the rate `bin` counts in: 240 there).
    let told = |wav: Vec<u8>| {
        let s = wav_samples(&wav);
        let loud = s.chunks(1102).map(|c| (c.iter().map(|x| x * x).sum::<f32>() / 1102.0).sqrt()).fold(0.0, f32::max);
        let power = |lo: f32, hi: f32| (0..60).map(|i| { let hz = lo * (hi / lo).powf(i as f32 / 59.0); bin(&s, hz).powi(2) * hz * (hi / lo).ln() }).sum::<f32>();
        (loud, power(60.0, 240.0) / power(60.0, 18_000.0))
    };
    let blow = (0..ROSTER).map(|who| told(kit::make(Take::BigKick, 0, who, HOME)).0).sum::<f32>() / ROSTER as f32;
    let shipped = tunes::sounds();
    let find = |name: &str| shipped.iter().find(|s| s.0 == name).unwrap().1.clone();
    let booms = [("knockout", find("ko")), ("super", find("super_blow"))].into_iter().chain(STAGE_NAMES.iter().enumerate().map(|(stage, &name)| (name, kit::make(Take::Slam, 0, 0, stage))));
    for (name, wav) in booms {
        let (loud, deep) = told(wav);
        println!("{name:15} {:+.1} dB of a kick, {:.0}% under 120 Hz", 20.0 * (loud / blow).log10(), 100.0 * deep);
        assert!(loud < blow * 1.2 && deep < 0.5, "{name}: {loud:.2} beside a kick's {blow:.2}, {:.0}% of it under 120 Hz", 100.0 * deep);
    }
}

#[test]
pub(crate) fn the_gun_is_the_loudest_thing_in_the_street() {
    let rms = |s: &[f32]| (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt();
    let burst = wav_samples(&kit::make(Take::Uzi, 0, 7, 4));
    let beat = (DRIVEBY_BEAT * 22_050.0) as usize;
    let blow = wav_samples(&kit::make(Take::BigKick, 0, 7, 4));
    assert!(rms(&burst[..beat * DRIVEBY_ROUNDS]) > rms(&blow[..beat]) * 1.2, "a kick drowns the gun");
    // Every round is heard by itself: louder as it goes off than just before the next.
    for k in 0..DRIVEBY_ROUNDS {
        let (off, before) = (&burst[k * beat..][..beat / 4], &burst[(k + 1) * beat - beat / 4..][..beat / 5]);
        assert!(rms(off) > rms(before) * 2.0, "round {k} runs into the next: {:.2} then {:.2}", rms(off), rms(before));
    }
}

#[test]
pub(crate) fn a_fight_makes_its_sounds_while_it_is_announced() {
    // One a frame, and the slowest of them within a frame's time on something ten times slower than this.
    let t = std::time::Instant::now();
    let (mut n, mut slowest) = (0, (0.0f32, String::new()));
    for (kind, takes) in kit::OWN.into_iter().chain(kit::SHARED) {
        for k in 0..takes {
            let at = std::time::Instant::now();
            let wav = std::hint::black_box(kit::make(kind, k, 7, COLOSSEUM));
            assert!(wav_samples(&wav).iter().all(|x| x.is_finite() && x.abs() < 0.99), "{kind:?} clips");
            let ms = at.elapsed().as_secs_f32() * 1000.0;
            if ms > slowest.0 { slowest = (ms, format!("{kind:?} {k}, {:.1}s", wav_seconds(&wav))); }
            n += 1;
        }
    }
    println!("{n} takes in {} ms, the slowest {:.1} ms ({})", t.elapsed().as_millis(), slowest.0, slowest.1);
    assert!((n as f32) < 60.0 * VS_SECS, "{n} takes, one a frame, are not there at the bell");
}

/// How often the cords open in the middle of a take: the lag at which 45 ms of it is most like itself.
fn pitch(s: &[f32]) -> f32 {
    // (Dulled first, or a loud vowel's own ring is taken for the cords.)
    let mid: Vec<f32> = s[s.len() * 2 / 5..][..1030].windows(30).map(|w| w.iter().sum()).collect();
    let like = |lag: usize| {
        let (a, b) = (&mid[..500], &mid[lag..lag + 500]);
        let power = |x: &[f32]| x.iter().map(|v| v * v).sum::<f32>().max(1e-9);
        a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>() / (power(a) * power(b)).sqrt()
    };
    // (Twice the lag is as alike: the shortest that is nearly the best.)
    let lags = 22_050 / 650..22_050 / 60;
    let best = lags.clone().map(like).fold(0.0, f32::max);
    let first = lags.clone().find(|&l| like(l) > best * 0.92 && like(l) >= like(l + 1)).unwrap_or(lags.start);
    22_050.0 / first as f32
}

#[test]
pub(crate) fn everybody_shouts_and_cries_in_a_voice_of_their_own() {
    let rms = |s: &[f32]| (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt();
    let mut shouts = vec![];
    for (who, f) in FIGHTERS.iter().enumerate() {
        let takes = |cry: Cry, n: usize| -> Vec<Vec<f32>> { (0..n).map(|k| wav_samples(&kit::make(Take::Said(cry), k, who, HOME))).collect() };
        let [breaths, kiai, grunts, cries, last] = [(Cry::Breath, 2), (Cry::Kiai, 5), (Cry::Grunt, 4), (Cry::Hurt, 3), (Cry::Last, 1)].map(|(cry, n)| takes(cry, n));
        let [pants, groans, growls, fears] = [(Cry::Pant, 4), (Cry::Groan, 3), (Cry::Growl, 3), (Cry::Fear, 2)].map(|(cry, n)| takes(cry, n));
        let told = |s: &[Vec<f32>]| s.iter().map(|s| format!("{:.2}s {:3.0}Hz {:.2} | ", s.len() as f32 / 22_050.0, pitch(s), rms(s))).collect::<String>();
        println!("{:8} {} || {} || {}", f.name, told(&kiai), told(&grunts), told(&cries));
        let loud: Vec<&Vec<f32>> = kiai.iter().chain(&grunts).chain(&cries).chain(&last).collect();
        assert!(breaths.iter().chain(loud.iter().copied()).flatten().all(|x| x.is_finite() && x.abs() < 0.99), "{} clips", f.name);
        // A shout is a chest's, not a whistle's.
        for shout in &kiai { assert!(pitch(shout) < 620.0, "{} shouts at {:.0} Hz", f.name, pitch(shout)); }
        // A breath is quieter than anything said, and the last cry the longest.
        for breath in &breaths { assert!(loud.iter().all(|s| rms(breath) < rms(s)), "{}'s breath is as loud as a shout", f.name); }
        assert!(loud[..loud.len() - 1].iter().all(|s| s.len() < last[0].len()), "{}'s last cry is cut short", f.name);
        // How they feel is told apart: the breath is caught quietly, the growl is loud, fear is not.
        let loudness = |s: &[Vec<f32>]| s.iter().map(|s| rms(s)).sum::<f32>() / s.len() as f32;
        let [pant, groan, growl, fear] = [&pants, &groans, &growls, &fears].map(|s| loudness(s));
        println!("{:8} pant {pant:.3} groan {groan:.3} growl {growl:.3} fear {fear:.3}, a shout {:.3}", f.name, loudness(&kiai));
        assert!(pant < groan && groan < growl && fear < growl * 0.8, "{}'s moods sound alike: {pant:.3} {groan:.3} {growl:.3} {fear:.3}", f.name);
        shouts.extend(kiai.into_iter().chain(growls).chain(groans).chain(fears).chain(pants));
    }
    for (i, a) in shouts.iter().enumerate() { for b in &shouts[i + 1..] { assert_ne!(a, b); } }
}

#[test]
pub(crate) fn the_crowd_reacts_for_longer_than_it_takes_to_notice() {
    // Thirty-odd onlookers have been drawn watching every round in
    // silence. A cheer that is over before the eye reaches them is the
    // same as no cheer.
    let [cheer, roar] = ["cheer", "roar"].map(|name| tunes::sounds().into_iter().find(|(n, _)| n == name).expect("a crowd").1);
    assert!(wav_seconds(&cheer) > 0.6, "the knockdown cheer is {:.2}s", wav_seconds(&cheer));
    assert!(wav_seconds(&roar) > wav_seconds(&cheer) * 1.5,
        "a KO gets no more of a reaction than a knockdown");
    // It has to be a room, not a chord: in the octave where voices carry, no one frequency stands far above the rest (in seven
    // recorded crowds the loudest is 2.2 to 5.9 times the mean).
    let (hz, peak) = dominant(&roar, 700.0, 1400.0);
    assert!(peak < 5.0, "the crowd has a pitch in it: {hz:.0} Hz is {peak:.1} times the rest");
    // And it must not clip: it plays under a hit and a bell.
    let peak = wav_samples(&roar).iter().fold(0.0f32, |m, s| m.max(s.abs()));
    assert!(peak < 0.99, "the crowd clips at {peak:.3}");
}

#[test]
pub(crate) fn every_song_is_its_own_and_goes_somewhere() {
    let songs = tunes::music();
    let mut heard: Vec<f32> = vec![];
    for (name, wav) in &songs {
        let secs = wav_seconds(wav);
        let s = wav_samples(wav);
        let rms = |s: &[f32]| (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt();
        let parts: Vec<f32> = s.chunks(s.len() / 24).map(rms).collect();
        let (low, high) = parts.iter().fold((9.0f32, 0.0f32), |m, &p| (m.0.min(p), m.1.max(p)));
        println!("{name:10} {secs:5.1}s rms {:.3}, {}", rms(&s), parts.iter().map(|p| format!("{:.0}", p * 100.0)).collect::<Vec<_>>().join(" "));
        // Longer than a round (or the time spent choosing), so nobody hears it come round.
        assert!(secs > if ["SELECT", "WALKOUT"].contains(&name.as_str()) { 30.0 } else { ROUND_SECS }, "{name} is over in {secs:.0}s");
        assert!(heard.iter().all(|h| (h - secs).abs() > 0.25), "{name} is as long as another song: the same tempo and form");
        assert!(high > low * 1.6, "{name} never lets up: {low:.2} to {high:.2}");
        assert!(s.iter().all(|x| x.abs() < 0.99), "{name} clips");
        heard.push(secs);
    }
}
