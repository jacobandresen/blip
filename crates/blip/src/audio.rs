//! Load sounds at startup and play them synchronously during the game loop.

use std::sync::{Mutex, OnceLock};

use macroquad::experimental::coroutines::{start_coroutine, Coroutine};

use macroquad::audio::{
    load_sound_from_bytes, play_sound, play_sound_once, set_sound_volume, stop_sound, PlaySoundParams, Sound,
};

/// An opaque handle to a decoded sound. Store these at startup; replaying them is free.
pub type BlipSound = Sound;

fn silent() -> bool {
    static SILENT: OnceLock<bool> = OnceLock::new();
    *SILENT.get_or_init(|| std::env::var("BLIP_SILENT").is_ok_and(|value| value == "1"))
}

/// Decode a WAV byte slice into a `BlipSound`. Await it at startup, not in
/// the game loop. The bytes are copied into the audio engine, so they only
/// need to live for the call.
pub async fn load_sound(bytes: &[u8]) -> BlipSound {
    load_sound_from_bytes(bytes)
        .await
        .expect("blip::audio::load_sound: decode failed")
}

/// Play a sound effect once at full volume.
pub fn play_sfx(s: &BlipSound) {
    if !silent() { play_sound_once(s); }
}

/// Play a sound effect once at a specific volume (0.0 = silent, 1.0 = full).
pub fn play_sfx_volume(s: &BlipSound, volume: f32) {
    if !silent() { play_sound(s, PlaySoundParams { looped: false, volume }); }
}

/// If `streak` just rose to a higher multiple, play the matching chime from `chimes` (`x2` -> index 0, clamping
/// at the last).
pub fn play_streak(streak: &mut crate::Streak, chimes: &[BlipSound], volume: f32) {
    if let (Some(m), false) = (streak.risen(), chimes.is_empty()) {
        let idx = (m as usize).saturating_sub(2).min(chimes.len() - 1);
        play_sfx_volume(&chimes[idx], volume);
    }
}

static CURRENT_MUSIC: Mutex<Option<Sound>> = Mutex::new(None);
static CURRENT_AMBIENT: Mutex<Option<Sound>> = Mutex::new(None);
static CURRENT_ALERT: Mutex<Option<Sound>> = Mutex::new(None);

// The rendered loops span 8 dB RMS; bound matching so sparse intros stay restrained.
const MUSIC_RMS_TARGET_DB: f64 = -17.5;
const MUSIC_GAIN_MIN: f32 = 0.5;
const MUSIC_GAIN_MAX: f32 = 1.3;

fn play_loop(current: &Mutex<Option<Sound>>, sound: &BlipSound, volume: f32) {
    stop_loop(current);
    if silent() { return; }
    play_sound(sound, PlaySoundParams { looped: true, volume });
    if let Ok(mut guard) = current.lock() {
        *guard = Some(sound.clone());
    }
}

fn stop_loop(current: &Mutex<Option<Sound>>) {
    if let Ok(mut guard) = current.lock() {
        if let Some(sound) = guard.take() {
            stop_sound(&sound);
        }
    }
}

/// Start looping music at a specific volume, replacing the current track.
fn play_music_volume(s: &BlipSound, volume: f32) {
    play_loop(&CURRENT_MUSIC, s, volume.clamp(0.0, 1.0));
}

fn stop_music() { stop_loop(&CURRENT_MUSIC); }

/// Start looping ambient sound at volume 0.18.
pub fn play_ambient(s: &BlipSound) {
    play_loop(&CURRENT_AMBIENT, s, 0.18);
}

pub fn stop_ambient() { stop_loop(&CURRENT_AMBIENT); }

/// Start a looping alert at volume 0.55, layered over music and ambient sound.
pub fn play_alert(s: &BlipSound) {
    play_loop(&CURRENT_ALERT, s, 0.55);
}

pub fn stop_alert() { stop_loop(&CURRENT_ALERT); }

/// One layer of a live mix (an engine, the wind, the sea), any number playing at once beside the music, ambient and
/// alert loops: `set` it each frame to the loop wanted, named by `key`, and its volume. It starts above silence,
/// changes the volume in place, swaps when the key changes and stops at silence.
#[derive(Default)]
pub struct LoopVoice { on: Option<(usize, Sound)>, volume: f32 }

impl LoopVoice {
    pub fn set(&mut self, key: usize, s: &BlipSound, volume: f32) {
        let volume = volume.clamp(0.0, 1.0);
        if silent() || volume < 0.005 { return self.stop(); }
        match &self.on {
            Some((k, cur)) if *k == key => {
                if (volume - self.volume).abs() > 0.005 { set_sound_volume(cur, volume); self.volume = volume; }
            }
            _ => {
                self.stop();
                play_sound(s, PlaySoundParams { looped: true, volume });
                self.on = Some((key, s.clone()));
                self.volume = volume;
            }
        }
    }

    pub fn stop(&mut self) {
        if let Some((_, s)) = self.on.take() { stop_sound(&s); }
    }
}

/// A voice let go stops: its loop would otherwise play on with nothing left to stop it.
impl Drop for LoopVoice {
    fn drop(&mut self) { self.stop(); }
}

enum Track {
    Idle,
    Loading(Coroutine<Option<(BlipSound, f32, f32)>>),
    Ready(BlipSound, f32, f32),
    Missing,
}

/// Plays a game's tunes from its music folder. Each loads in the background the
/// first time it is wanted, and starts once it has: a WAV is megabytes, and the
/// game must not wait on it.
pub struct Jukebox {
    files: Vec<String>,
    tracks: Vec<Track>,
    playing: Option<usize>,
    wanted: Option<usize>,
    /// Seconds left in the current loop, for `rotate`.
    left: f32,
    /// When each track last began, by count of starts (0: never), so a set comes back to the one after it.
    began: Vec<u32>,
    starts: u32,
}

impl Jukebox {
    /// `game`'s tunes `names`, as `web/<game>/music/<NAME>.wav`.
    pub fn new(game: &str, names: &[&str]) -> Self {
        let files = names.iter().map(|name| music_file(game, name)).collect();
        let tracks = names.iter().map(|_| Track::Idle).collect();
        let began = names.iter().map(|_| 0).collect();
        Self { files, tracks, playing: None, wanted: None, left: 0.0, began, starts: 0 }
    }

    /// The track playing, if any.
    pub fn playing(&self) -> Option<usize> { self.playing }

    /// Play track `i`: at once if it has loaded, else as soon as it has.
    pub fn play(&mut self, i: usize) {
        if i >= self.tracks.len() { return; }
        self.wanted = Some(i);
        self.fetch(i);
        self.settle();
    }

    /// Silence; the next `play` starts again.
    pub fn stop(&mut self) {
        stop_music();
        self.playing = None;
        self.wanted = None;
    }

    /// Play the tracks in turn, moving on each time a loop ends; the next one
    /// loads while this one plays.
    pub fn rotate(&mut self, dt: f32) { self.rotate_among(0..self.tracks.len(), dt) }

    /// As `rotate`, through the tracks of `set` only (a radio station's): coming to the set from another track, it
    /// takes up the set after the one it last played there.
    pub fn rotate_among(&mut self, set: std::ops::Range<usize>, dt: f32) {
        let n = set.len();
        if n == 0 || set.end > self.tracks.len() { return; }
        let after = |i: usize| set.start + (i - set.start + 1) % n;
        let Some(cur) = self.playing.filter(|i| set.contains(i)) else {
            if let Some(w) = self.wanted.filter(|i| set.contains(i)) { return self.play(w); }
            let last = set.clone().max_by_key(|&i| self.began[i]).unwrap_or(set.start);
            return self.play(if self.began[last] == 0 { set.start } else { after(last) });
        };
        self.fetch(after(cur));
        self.left -= dt;
        if self.left > 0.0 { return self.settle(); }
        let next = (1..=n).map(|k| set.start + (cur - set.start + k) % n)
            .find(|&i| matches!(self.tracks[i], Track::Ready(..)))
            .unwrap_or(cur);
        self.wanted = Some(next);
        self.switch(next);
    }

    /// Start loading track `i` unless it is loaded or on its way.
    fn fetch(&mut self, i: usize) {
        if !matches!(self.tracks[i], Track::Idle) { return; }
        let file = self.files[i].clone();
        self.tracks[i] = Track::Loading(start_coroutine(async move {
            // A missing file is a quiet game, not a stopped one.
            let wav = macroquad::file::load_file(&file).await.ok()?;
            let sound = load_sound_from_bytes(&wav).await.ok()?;
            Some((sound, wav_seconds(&wav), music_gain(&wav)))
        }));
    }

    /// Take in whatever has loaded, and play the wanted track if it now can.
    fn settle(&mut self) {
        for track in &mut self.tracks {
            if let Track::Loading(c) = track {
                if let Some(done) = c.retrieve() {
                    *track = match done {
                        Some((s, secs, gain)) => Track::Ready(s, secs, gain),
                        None => Track::Missing,
                    };
                }
            }
        }
        if let Some(i) = self.wanted {
            if self.playing != Some(i) { self.switch(i); }
        }
    }

    fn switch(&mut self, i: usize) {
        if let Track::Ready(s, secs, gain) = &self.tracks[i] {
            play_music_volume(s, 0.7 * gain);
            self.playing = Some(i);
            self.left = *secs;
            self.starts += 1;
            self.began[i] = self.starts;
        }
    }
}

/// Where a game's tune is: its music folder, beside the game's own page.
fn music_file(game: &str, name: &str) -> String {
    if cfg!(target_arch = "wasm32") {
        format!("music/{name}.wav")
    } else {
        format!("{}/../../web/{game}/music/{name}.wav", env!("CARGO_MANIFEST_DIR"))
    }
}

/// The length of a 16-bit mono PCM WAV, from its header.
fn wav_seconds(wav: &[u8]) -> f32 {
    if wav.len() < 44 { return 0.0; }
    let rate = u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]) as f32;
    let data = u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]) as f32;
    data / 2.0 / rate.max(1.0)
}

fn music_gain(wav: &[u8]) -> f32 {
    if wav.len() < 46 || &wav[0..4] != b"RIFF" || &wav[8..12] != b"WAVE" || &wav[36..40] != b"data" {
        return 1.0;
    }
    let bytes = u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]) as usize;
    let end = wav.len().min(44 + bytes) & !1;
    let samples = wav[44..end].chunks_exact(2).map(|s| i16::from_le_bytes([s[0], s[1]]) as f64);
    let (sum, count) = samples.fold((0.0, 0usize), |(sum, count), s| (sum + s * s, count + 1));
    if count == 0 { return 1.0; }
    let rms = (sum / count as f64).sqrt() / i16::MAX as f64;
    if rms < 1e-5 { return 1.0; }
    let db = 20.0 * rms.log10();
    (10.0f64.powf((MUSIC_RMS_TARGET_DB - db) / 20.0) as f32)
        .clamp(MUSIC_GAIN_MIN, MUSIC_GAIN_MAX)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_wav_header_gives_its_length() {
        let wav = crate::wav::encode_at(&vec![0i16; 22_050 * 3], 22_050);
        assert!((super::wav_seconds(&wav) - 3.0).abs() < 1e-4);
    }

    #[test]
    fn jukebox_gain_balances_track_loudness_without_large_boosts() {
        let quiet = crate::wav::encode_at(&[4_000i16; 100], 22_050);
        let loud = crate::wav::encode_at(&[8_000i16; 100], 22_050);
        let q = super::music_gain(&quiet);
        let l = super::music_gain(&loud);
        assert!((q / l - 2.0).abs() < 0.02, "the louder track should receive half the gain: {q} vs {l}");
        assert!((0.5..=1.3).contains(&q) && (0.5..=1.3).contains(&l));
        assert_eq!(super::music_gain(b"not a wav"), 1.0);
    }
}
