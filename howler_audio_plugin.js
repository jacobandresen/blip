// Replaces macroquad's built-in audio plugin with Howler.js for iOS reliability.
// Loaded after mq_js_bundle.js so this register_plugin call overwrites the macroquad_audio one.

if (typeof Howler !== 'undefined') {
  Howler.autoSuspend = false;
  // Disable Howler's built-in unlock: it calls unload() when ctx.sampleRate !== 44100,
  // which destroys all WASM-loaded sounds permanently (iOS often reports 48000 Hz).
  // cabinet.js handles unlock via a permanent gesture listener instead.
  Howler.autoUnlock = false;
}

(function () {
  'use strict';

  var sounds = new Map();
  var playbacks = new Map();
  var nextSoundId = 1;
  var nextPlaybackId = 1;

  function audio_init() {
    if (typeof Howler !== 'undefined') {
      Howler.autoSuspend = false;
      Howler.autoUnlock = false;
    }
  }

  // What goes over the top of the scale is rounded off instead of cut: straight up to 0.7 of it, then bending, to be at the
  // top with twice as much. (In Brawler a kick, a cry, the crowd and the band come to 1.6 together.)
  var softened = null;
  function softenTop() {
    var ctx = Howler.ctx;
    if (!ctx || softened === ctx || !Howler.masterGain) return;
    softened = ctx;
    var curve = new Float32Array(1025);
    for (var i = 0; i < curve.length; i++) {
      var x = (i - 512) / 256, a = Math.abs(x);
      curve[i] = a <= 0.7 ? x : Math.sign(x) * (0.7 + 0.3 * Math.tanh((a - 0.7) / 0.3) / Math.tanh(1.3 / 0.3));
    }
    var half = ctx.createGain(), bend = ctx.createWaveShaper();
    half.gain.value = 0.5;
    bend.curve = curve;
    Howler.masterGain.disconnect();
    Howler.masterGain.connect(half).connect(bend).connect(ctx.destination);
  }

  function audio_add_buffer(ptr, len) {
    var id = nextSoundId++;
    var bytes = wasm_memory.buffer.slice(ptr, ptr + len);
    var blob = new Blob([bytes], { type: 'audio/wav' });
    var url = URL.createObjectURL(blob);
    var howl = new Howl({
      src: [url],
      format: ['wav'],
      preload: true,
      html5: false,
      onload: function () { URL.revokeObjectURL(url); },
      onloaderror: function (_, err) {
        console.error('howler: failed to load sound:', err);
        URL.revokeObjectURL(url);
      }
    });
    sounds.set(id, howl);
    softenTop();
    return id;
  }

  function audio_source_is_loaded(id) {
    var h = sounds.get(id);
    // Before the first frame, the effects: the game waits a frame or more for each in turn, up to 2 s in all on a phone,
    // so let it go on (Howler holds a play until its sound is decoded). Later, music, which must start on its beat.
    return !!h && (h.state() === 'loaded' || !document.documentElement.hasAttribute('data-game-ready'));
  }

  function audio_play_buffer(soundId, volume, loop) {
    var howl = sounds.get(soundId);
    if (!howl) return 0;
    var pbId = nextPlaybackId++;
    var hid = howl.play();
    howl.volume(volume, hid);
    howl.loop(!!loop, hid);
    playbacks.set(pbId, { howl: howl, hid: hid });
    return pbId;
  }

  function audio_source_set_volume(soundId, volume) {
    var h = sounds.get(soundId);
    if (h) h.volume(volume);
    lastSet = h;
  }

  // The sound last given a volume, at `pace` times its own speed and pitch (blip::LoopVoice::set_at).
  var lastSet = null;
  function blip_pace(pace) {
    if (lastSet && lastSet.state() === 'loaded') lastSet.rate(pace);
  }

  function audio_source_stop(soundId) {
    var h = sounds.get(soundId);
    if (h) h.stop();
  }

  function audio_source_delete(soundId) {
    var h = sounds.get(soundId);
    if (!h) return;
    h.stop();
    h.unload();
    sounds.delete(soundId);
  }

  function audio_playback_stop(pbId) {
    var pb = playbacks.get(pbId);
    if (!pb) return;
    pb.howl.stop(pb.hid);
    playbacks.delete(pbId);
  }

  function audio_playback_set_volume(pbId, volume) {
    var pb = playbacks.get(pbId);
    if (pb) pb.howl.volume(volume, pb.hid);
  }

  miniquad_add_plugin({
    register_plugin: function (importObject) {
      importObject.env.audio_init              = audio_init;
      importObject.env.audio_add_buffer        = audio_add_buffer;
      importObject.env.audio_play_buffer       = audio_play_buffer;
      importObject.env.audio_source_is_loaded  = audio_source_is_loaded;
      importObject.env.audio_source_set_volume = audio_source_set_volume;
      importObject.env.audio_source_stop       = audio_source_stop;
      importObject.env.audio_source_delete     = audio_source_delete;
      importObject.env.audio_playback_stop     = audio_playback_stop;
      importObject.env.audio_playback_set_volume = audio_playback_set_volume;
      importObject.env.blip_pace               = blip_pace;
    }
  });
}());
