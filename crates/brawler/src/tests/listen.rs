//! The fight and its music as they are heard, written out to be listened to:
//! cargo test --profile fast -p brawler listen -- --ignored (into BLIP_LISTEN, or target/fidelity/audio).

use super::*;
use blip::wav::{encode_pcm16_music, pcm_samples};

/// What the effects and the band are played at (`Sounds::play`, `Jukebox`).
const EFFECTS: f32 = 0.6;
const BAND: f32 = 0.7;

fn floats(wav: &[u8]) -> Vec<f32> { pcm_samples(wav).map(|s| s as f32).collect() }

/// Kept at half the rate, as the takes and the songs are.
fn save(name: &str, mix: &[f32]) {
    let to = std::env::var("BLIP_LISTEN").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/fidelity/audio").to_string());
    std::fs::create_dir_all(&to).expect("a folder");
    let twice: Vec<i16> = mix.iter().flat_map(|x| [x.clamp(-32_000.0, 32_000.0) as i16; 2]).collect();
    std::fs::write(format!("{to}/{name}.wav"), encode_pcm16_music(&twice)).expect("a file");
}

fn lay(mix: &mut [f32], at: usize, sound: &[f32], volume: f32) { for (m, x) in mix.iter_mut().skip(at).zip(sound) { *m += x * volume; } }

/// `secs` of a round between two CPUs, as the loop in `main.rs` plays it.
fn exchange(who: [usize; 2], stage: usize, song: &[f32], secs: f32, seed: u64) -> Vec<f32> {
    let _turn = simulating(seed);
    let mut g = Game { pick: who[0], ..Game::new() };
    g.start_match(0);
    g.stage = stage;
    g.state = State::Fight;
    g.demo = true;
    g.p = [Fighter::new(who[0], 230.0, 1.0), Fighter::new(who[1], 410.0, -1.0)];
    g.fruit_due = false;
    let (shipped, mut floor, mut band, mut made) = (tunes::sounds(), crate::sound::Floor::default(), 1.0f32, std::collections::HashMap::new());
    let rate = 22_050.0;
    let mut mix = vec![0.0f32; ((secs + 1.5) * rate) as usize];
    let frames = (secs / F) as usize;
    for frame in 0..frames {
        g.now += F;
        if g.state == State::Fight {
            let ins = [cpu_turn(&mut g, 0, F), cpu_turn(&mut g, 1, F)];
            step_fight(&mut g, F, ins[0], ins[1]);
        } else if g.state == State::RoundEnd { update_round_end(&mut g, F); }
        let heard = floor.give(g.sounds.drain(..), F);
        let hush = if g.slow > 0.0 || g.flash > 0.0 { 0.3 } else { heard.iter().fold(1.0f32, |left, h| left.min(crate::sound::hush(h.0))) };
        band = if hush < band { hush } else { (band + F * 2.0).min(hush) };
        let at = (frame as f32 * F * rate) as usize;
        for (s, volume) in heard {
            let n = frame / 7;
            let take = match s {
                Sfx::Of(kind, by) => made.entry(format!("{kind:?}{by}{}", n % 3)).or_insert_with(|| {
                    let takes = kit::OWN.iter().chain(&kit::SHARED).find(|t| t.0 == kind).map_or(1, |t| t.1);
                    floats(&kit::make(kind, n % 3 % takes, by, stage))
                }).clone(),
                other => { let name = format!("{other:?}").to_lowercase(); shipped.iter().find(|s| s.0 == name).map(|s| floats(&s.1)).unwrap_or_default() }
            };
            lay(&mut mix, at, &take, volume * EFFECTS);
        }
        let from = at % song.len();
        for k in 0..(F * rate) as usize + 1 { if at + k < mix.len() { mix[at + k] += song[(from + k) % song.len()] * BAND * band; } }
    }
    mix
}

fn songs() -> Vec<(String, Vec<f32>)> { tunes::music().into_iter().map(|(name, wav)| (name, floats(&wav))).collect() }

#[test]
#[ignore]
fn listen_to_the_tunes() { for (name, song) in songs() { save(&format!("tune_{}", name.to_lowercase()), &song); } }

/// Each fighter's own takes one after another: all that is said, and all the blows.
#[test]
#[ignore]
fn listen_to_the_fighters() {
    for (who, f) in FIGHTERS.iter().enumerate() {
        for (row, said) in [("voice", true), ("blows", false)] {
            let takes = kit::OWN.iter().filter(|t| matches!(t.0, Take::Said(_)) == said).flat_map(|t| (0..t.1).map(move |n| (t.0, n)));
            let mix: Vec<f32> = takes.flat_map(|(kind, n)| [floats(&kit::make(kind, n, who, home_of(who))), vec![0.0; 8000]].concat()).collect();
            save(&format!("{row}_{}", f.name.to_lowercase()), &mix);
        }
    }
}

#[test]
#[ignore]
fn listen_to_a_few_exchanges() {
    let songs = songs();
    for (a, b, seed) in [(DRAKE, LANCER, 3), (0, DRAKE, 5), (3, 1, 7), (7, 5, 11)] {
        let stage = home_of(b);
        let song = &songs.iter().find(|s| s.0 == TRACKS[STAGE_TRACK[stage]]).expect("a song").1;
        save(&format!("fight_{}_{}", FIGHTERS[a].name, FIGHTERS[b].name).to_lowercase(), &exchange([a, b], stage, song, 24.0, seed));
    }
}
