//! Load sounds at startup and play them synchronously during the game loop.

use std::sync::{Mutex, OnceLock};

use macroquad::experimental::coroutines::{start_coroutine, Coroutine};

use macroquad::audio::{self as mq, Sound};
pub use macroquad::audio::PlaySoundParams;

/// An opaque handle to a decoded sound. Store these at startup; replaying them is free. The default is silence, which
/// needs no audio device: a game's rules run in a test with `Sounds::default()`.
#[derive(Clone, Debug, Default)]
pub struct BlipSound(Option<Sound>);

/// Play `s`, looped or once, at a volume.
pub fn play_sound(s: &BlipSound, params: PlaySoundParams) { if let Some(s) = &s.0 { mq::play_sound(s, params); } }
/// Stop `s`.
pub fn stop_sound(s: &BlipSound) { if let Some(s) = &s.0 { mq::stop_sound(s); } }
/// Change the volume of `s` as it plays.
pub fn set_sound_volume(s: &BlipSound, volume: f32) { if let Some(s) = &s.0 { mq::set_sound_volume(s, volume); } }
async fn decode(wav: &[u8]) -> Option<BlipSound> { mq::load_sound_from_bytes(wav).await.ok().map(|s| BlipSound(Some(s))) }

fn silent() -> bool {
    static SILENT: OnceLock<bool> = OnceLock::new();
    *SILENT.get_or_init(|| std::env::var("BLIP_SILENT").is_ok_and(|value| value == "1"))
}

/// Decode an effect (packed, or a WAV) into a `BlipSound`. Await it at startup, not in
/// the game loop. The bytes are copied into the audio engine, so they only
/// need to live for the call.
pub async fn load_sound(bytes: &[u8]) -> BlipSound {
    let wav = crate::pack::unpack(bytes);
    decode(wav.as_deref().unwrap_or(bytes))
        .await
        .expect("blip::audio::load_sound: decode failed")
}

/// Play a sound effect once at full volume.
pub fn play_sfx(s: &BlipSound) {
    play_sfx_volume(s, 1.0);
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

static CURRENT_MUSIC: Mutex<Option<BlipSound>> = Mutex::new(None);
static CURRENT_AMBIENT: Mutex<Option<BlipSound>> = Mutex::new(None);
static CURRENT_ALERT: Mutex<Option<BlipSound>> = Mutex::new(None);

// The rendered loops span 8 dB RMS; bound matching so sparse intros stay restrained.
const MUSIC_RMS_TARGET_DB: f64 = -17.5;
const MUSIC_GAIN_MIN: f32 = 0.5;
const MUSIC_GAIN_MAX: f32 = 1.3;

fn play_loop(current: &Mutex<Option<BlipSound>>, sound: &BlipSound, volume: f32) {
    stop_loop(current);
    if silent() { return; }
    play_sound(sound, PlaySoundParams { looped: true, volume });
    if let Ok(mut guard) = current.lock() {
        *guard = Some(sound.clone());
    }
}

fn stop_loop(current: &Mutex<Option<BlipSound>>) {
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

/// Stop the ambient loop.
pub fn stop_ambient() { stop_loop(&CURRENT_AMBIENT); }

/// Start a looping alert at volume 0.55, layered over music and ambient sound.
pub fn play_alert(s: &BlipSound) {
    play_loop(&CURRENT_ALERT, s, 0.55);
}

/// Stop the alert loop.
pub fn stop_alert() { stop_loop(&CURRENT_ALERT); }

/// One layer of a live mix (an engine, the wind, the sea), any number playing at once beside the music, ambient and
/// alert loops: `set` it each frame to the loop wanted, named by `key`, and its volume. It starts above silence,
/// changes the volume in place, swaps when the key changes and stops at silence.
#[derive(Default)]
pub struct LoopVoice { on: Option<(usize, BlipSound)>, volume: f32 }

impl LoopVoice {
    /// Play the loop `s`, named by `key`, at `volume` (0..1); call it every frame.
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

    /// As `set`, played at `pace` times its own speed (0.5 to 4): its pitch follows, as an engine's does its revs. Natively it
    /// keeps its own.
    pub fn set_at(&mut self, key: usize, s: &BlipSound, volume: f32, pace: f32) {
        self.set(key, s, volume);
        if self.on.is_some() {
            // (The page paces the sound it was last asked to set.)
            set_sound_volume(s, self.volume);
            crate::web::pace(pace);
        }
    }

    /// As `set`, to a loop that may not have arrived yet: silent until it has.
    pub fn set_late(&mut self, key: usize, s: &LateSound, volume: f32) {
        match s.get() { Some(s) => self.set(key, &s, volume), None => self.stop() }
    }

    /// Fall silent.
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

impl Track {
    /// Start loading `file` in the background.
    fn load(file: &str) -> Self {
        let file = file.to_string();
        Self::Loading(start_coroutine(async move {
            // A missing file is a quiet game, not a stopped one.
            let wav = crate::pack::unpack(&macroquad::file::load_file(&file).await.ok()?)?;
            let sound = decode(&wav).await?;
            Some((sound, wav_seconds(&wav), music_gain(&wav)))
        }))
    }

    /// Take in what has loaded.
    fn settle(&mut self) {
        let Self::Loading(c) = self else { return };
        if let Some(done) = c.retrieve() {
            *self = match done { Some((s, secs, gain)) => Self::Ready(s, secs, gain), None => Self::Missing };
        }
    }
}

/// A background sound kept beside the music and fetched once the game is up, so that the game does not wait for it: an
/// ambient loop, a bird. An effect that answers the player belongs in `Sounds`.
pub struct LateSound(std::cell::RefCell<Track>);

/// Silence, as `BlipSound`'s default.
impl Default for LateSound {
    fn default() -> Self { Self(Track::Missing.into()) }
}

impl LateSound {
    /// Start fetching `web/<game>/music/<name>.blp`.
    pub fn fetch(game: &str, name: &str) -> Self { Self(Track::load(&music_file(game, name)).into()) }

    /// A sound the device makes itself (`make` gives a WAV), `wait` frames from now: many of them, a frame apart, hold up
    /// no frame for long.
    pub fn made(wait: usize, make: impl FnOnce() -> Vec<u8> + Send + 'static) -> Self {
        if silent() { return Self::default(); }
        Self(Track::Loading(start_coroutine(async move {
            for _ in 0..wait { macroquad::window::next_frame().await; }
            let wav = make();
            Some((decode(&wav).await?, wav_seconds(&wav), 1.0))
        })).into())
    }

    /// The sound, once it is here.
    pub fn get(&self) -> Option<BlipSound> {
        let mut track = self.0.borrow_mut();
        track.settle();
        if let Track::Ready(s, ..) = &*track { Some(s.clone()) } else { None }
    }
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
    /// How loud the track is of what it usually is (`dip`).
    dipped: f32,
}

/// Which tune plays at `level`: 0 is the title's, then one more for each entry of `from`, the levels a new tune starts on.
pub fn tune_from(level: i32, from: &[i32]) -> usize { from.iter().filter(|&&at| level >= at).count() }

impl Jukebox {
    /// `game`'s tunes `names`, as `web/<game>/music/<NAME>.blp`.
    pub fn new(game: &str, names: &[&str]) -> Self {
        let files = names.iter().map(|name| music_file(game, name)).collect();
        let tracks = names.iter().map(|_| Track::Idle).collect();
        let began = names.iter().map(|_| 0).collect();
        Self { files, tracks, playing: None, wanted: None, left: 0.0, began, starts: 0, dipped: 1.0 }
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

    /// Play on at `part` of its usual loudness (1.0: all of it), while something else is to be heard. Call it every frame.
    pub fn dip(&mut self, part: f32) {
        if (part - self.dipped).abs() < 0.01 { return; }
        self.dipped = part;
        if let Some(Track::Ready(s, _, gain)) = self.playing.map(|i| &self.tracks[i]) { set_sound_volume(s, 0.7 * gain * part); }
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
        self.tracks[i] = Track::load(&self.files[i]);
    }

    /// Take in whatever has loaded, and play the wanted track if it now can.
    fn settle(&mut self) {
        self.tracks.iter_mut().for_each(Track::settle);
        if let Some(i) = self.wanted {
            if self.playing != Some(i) { self.switch(i); }
        }
    }

    fn switch(&mut self, i: usize) {
        if let Track::Ready(s, secs, gain) = &self.tracks[i] {
            play_music_volume(s, 0.7 * gain * self.dipped);
            self.playing = Some(i);
            self.left = *secs;
            self.starts += 1;
            self.began[i] = self.starts;
        }
    }
}

/// Music in layers: sets of `L` loops, started together, whose volumes the game moves as it plays. The loops may differ in
/// length by whole multiples. The game keeps its own beat and passes it in, so what it does on the beat is heard on the
/// beat: a set starts as a bar of the game's does, and starts again should the two drift apart. The beat heard
/// (`beat`) is this device's own: no rule of a match may read it.
pub struct Stems<const L: usize> {
    files: Vec<[String; L]>,
    tracks: Vec<[Track; L]>,
    bps: Vec<f32>,
    playing: Option<usize>,
    volumes: [f32; L],
    /// The game's beat when the set began and when last looked at; seconds since, by the sound card; and the clock.
    began: f32,
    last: f32,
    at: f64,
    clock: f64,
}

/// Beats to a bar, and how far the music may be off the game's beat.
const BAR: f32 = 4.0;
const DRIFT: f32 = 0.12;

impl<const L: usize> Stems<L> {
    /// `game`'s `sets` (a name and its tempo) of `layers`, as `web/<game>/music/<SET>_<LAYER>.blp`.
    pub fn new(game: &str, sets: &[(&str, f32)], layers: [&str; L]) -> Self {
        let files: Vec<_> = sets.iter().map(|(set, _)| layers.map(|layer| music_file(game, &format!("{set}_{layer}")))).collect();
        let tracks = sets.iter().map(|_| std::array::from_fn(|_| Track::Idle)).collect();
        let bps = sets.iter().map(|s| s.1 / 60.0).collect();
        Self { files, tracks, bps, playing: None, volumes: [0.0; L], began: 0.0, last: 0.0, at: 0.0, clock: 0.0 }
    }

    /// Load set `i` before it is wanted.
    pub fn fetch(&mut self, i: usize) {
        let Some(set) = self.tracks.get_mut(i) else { return };
        for (track, file) in set.iter_mut().zip(&self.files[i]) {
            if matches!(track, Track::Idle) { *track = Track::load(file); }
            track.settle();
        }
    }

    /// Each frame: play set `i`, the game being `beat` beats in, with its layers moving toward `volumes`. A beat that
    /// falls back (a new level) starts the set afresh.
    pub fn play(&mut self, i: usize, beat: f32, volumes: [f32; L], dt: f32) {
        self.fetch(i);
        let afresh = beat < self.last - 0.5;
        let bar = afresh || beat < 0.25 || (beat / BAR).floor() > (self.last / BAR).floor();
        self.last = beat;
        let now = stems_clock();
        // A paused page holds its sound too, so a long gap did not play.
        if now - self.clock < 0.5 { self.at += now - self.clock; }
        self.clock = now;
        let on = self.playing == Some(i) && !afresh;
        if bar && (!on || (self.beat().unwrap_or(beat) - beat).abs() > DRIFT) {
            if self.tracks[i].iter().any(|t| matches!(t, Track::Idle | Track::Loading(_))) { return; }
            self.stop();
            for (track, &volume) in self.tracks[i].iter().zip(&volumes) {
                if let (Track::Ready(s, ..), false) = (track, silent()) { play_sound(s, PlaySoundParams { looped: true, volume }); }
            }
            (self.playing, self.volumes, self.began, self.at) = (Some(i), volumes, beat, 0.0);
            return;
        }
        if !on { return; }
        for (k, track) in self.tracks[i].iter().enumerate() {
            // In quickly enough to land on a beat, out over half a second.
            let step = (volumes[k] - self.volumes[k]).clamp(-1.5 * dt, 8.0 * dt);
            if step == 0.0 { continue; }
            self.volumes[k] += step;
            if let (Track::Ready(s, ..), false) = (track, silent()) { set_sound_volume(s, self.volumes[k]); }
        }
    }

    /// Stop the set that plays, every layer of it.
    pub fn stop(&mut self) {
        let Some(i) = self.playing.take() else { return };
        for track in &self.tracks[i] { if let Track::Ready(s, ..) = track { stop_sound(s); } }
    }

    /// The beat heard now, counted as the game's, if a set is playing.
    pub fn beat(&self) -> Option<f32> { self.playing.map(|i| self.began + self.at as f32 * self.bps[i]) }
}

/// Real seconds, which the sound card keeps (a match's clock waits for the other device); a bot run's own in a bot run.
fn stems_clock() -> f64 {
    if crate::bot::active() { crate::bot::clock() as f64 } else { macroquad::time::get_time() }
}

/// Where a game's tune is: its music folder, beside the game's own page.
fn music_file(game: &str, name: &str) -> String {
    if cfg!(target_arch = "wasm32") {
        format!("music/{name}.blp")
    } else {
        format!("{}/../../web/{game}/music/{name}.blp", env!("CARGO_MANIFEST_DIR"))
    }
}

/// The length of a 16-bit mono PCM WAV, from its header.
fn wav_seconds(wav: &[u8]) -> f32 {
    if wav.len() < 44 { return 0.0; }
    let rate = u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]) as f32;
    let data = u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]) as f32;
    data / 2.0 / rate.max(1.0)
}

/// The gain that brings a tune to MUSIC_RMS_TARGET_DB, so every game's music is as loud.
fn music_gain(wav: &[u8]) -> f32 {
    if wav.len() < 46 || &wav[0..4] != b"RIFF" || &wav[8..12] != b"WAVE" || &wav[36..40] != b"data" {
        return 1.0;
    }
    let bytes = u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]) as usize;
    let end = wav.len().min(44 + bytes) & !1;
    let samples = crate::wav::pcm_samples(&wav[..end]).map(|s| s as f64);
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
