// A fresh cabinet visit powers down; travelling between its pages keeps credit.
(function(){
  if(!document.getElementById('game-grid')||new URLSearchParams(location.search).has('manual'))return;
  var navigation=performance.getEntriesByType('navigation')[0],internal=false;
  try{var previous=new URL(document.referrer),scope=new URL('.',location.href);internal=previous.origin===scope.origin&&previous.pathname.startsWith(scope.pathname);}catch(e){}
  if((navigation&&navigation.type==='reload')||(!internal&&(!navigation||navigation.type!=='back_forward')))saveCoins(0);
}());
// Free play keeps the cabinet lit with no coin in it.
function blipPowered() { return getCoins()>0||document.documentElement.hasAttribute('data-freeplay'); }
document.documentElement.toggleAttribute('data-credit',blipPowered());
function updateCoinsHud() {
  document.documentElement.toggleAttribute('data-credit',blipPowered());
  blipUpdateCabinetHum();
}

/* ---- Audio ---- */
var _kioskAudioCtx = null;

function getKioskAudio() {
  if (Howler.ctx) {
    if (Howler.ctx.state === 'suspended') Howler.ctx.resume();
    return Howler.ctx;
  }
  if (!_kioskAudioCtx) _kioskAudioCtx = new (window.AudioContext || window.webkitAudioContext)();
  if (_kioskAudioCtx.state === 'suspended') _kioskAudioCtx.resume();
  return _kioskAudioCtx;
}

/* A deck press (blip-deck's click option): a soft plastic clack, its weight by the part. */
function blipDeckClick(kind) {
  var ctx = getKioskAudio(), t = ctx.currentTime;
  var spec = ({
    face:     { hp: 1900, ng: 0.16, nd: 0.020, thk: 128, tg: 0.10, td: 0.045 },
    dpad:     { hp: 1400, ng: 0.11, nd: 0.028, thk: 92,  tg: 0.09, td: 0.055 },
    shoulder: { hp: 1200, ng: 0.13, nd: 0.024, thk: 78,  tg: 0.11, td: 0.060 },
    menu:     { hp: 2600, ng: 0.10, nd: 0.014, thk: 180, tg: 0.05, td: 0.030 }
  })[kind];
  // the contact transient: a very short filtered-noise tick
  var src = blipNoise(ctx, spec.nd, function (t, p) { return 1 - p; });
  var hp = ctx.createBiquadFilter(); hp.type = 'highpass'; hp.frequency.value = spec.hp;
  var ng = ctx.createGain();
  ng.gain.setValueAtTime(spec.ng, t);
  ng.gain.exponentialRampToValueAtTime(0.0006, t + spec.nd);
  src.connect(hp); hp.connect(ng); ng.connect(blipOut(ctx));
  src.start(t); src.stop(t + spec.nd + 0.01);
  // the muted thock of the cap bottoming out
  var osc = ctx.createOscillator(), og = ctx.createGain();
  osc.type = 'sine'; osc.frequency.setValueAtTime(spec.thk, t);
  osc.frequency.exponentialRampToValueAtTime(spec.thk * 0.6, t + spec.td);
  og.gain.setValueAtTime(spec.tg, t);
  og.gain.exponentialRampToValueAtTime(0.0006, t + spec.td);
  osc.connect(og); og.connect(blipOut(ctx));
  osc.start(t); osc.stop(t + spec.td + 0.02);
}

var cabinetHum=null;
function blipUpdateCabinetHum(unlock) {
  var powered=blipPowered()&&!document.hidden;
  if(!powered) {
    if(cabinetHum&&!cabinetHum.offTimer) {
      var fading=cabinetHum;
      fading.output.gain.setTargetAtTime(0,fading.ctx.currentTime,.22);
      fading.offTimer=setTimeout(function(){
        fading.sources.forEach(function(source){source.stop();source.disconnect();});
        fading.nodes.forEach(function(node){node.disconnect();});
        if(cabinetHum===fading)cabinetHum=null;
      },1400);
    }
    return;
  }
  try {
    var existing=_kioskAudioCtx||Howler.ctx;
    if(!existing&&!unlock)return;
    var ctx=getKioskAudio();
    if(ctx.state!=='running') {ctx.resume().then(function(){blipUpdateCabinetHum();}).catch(function(){});return;}
    if(!cabinetHum) {
      var output=ctx.createGain(),filter=ctx.createBiquadFilter(),sources=[],nodes=[output,filter];
      filter.type='lowpass';filter.frequency.value=430;filter.Q.value=.65;
      output.gain.value=0;filter.connect(output);output.connect(blipOut(ctx));
      [[60,'sawtooth',.6],[120,'sine',.28],[93,'triangle',.12]].forEach(function(voice){
        var oscillator=ctx.createOscillator(),level=ctx.createGain();
        oscillator.type=voice[1];oscillator.frequency.value=voice[0];level.gain.value=voice[2];
        oscillator.connect(level);level.connect(filter);oscillator.start();sources.push(oscillator);nodes.push(level);
      });
      var buffer=ctx.createBuffer(1,ctx.sampleRate*2,ctx.sampleRate),data=buffer.getChannelData(0),smoothed=0;
      for(var i=0;i<data.length;i++){smoothed=.97*smoothed+.03*(Math.random()*2-1);data[i]=smoothed;}
      var fan=ctx.createBufferSource(),air=ctx.createGain();fan.buffer=buffer;fan.loop=true;air.gain.value=.55;
      fan.connect(air);air.connect(filter);fan.start();sources.push(fan);nodes.push(air);
      cabinetHum={ctx:ctx,output:output,sources:sources,nodes:nodes,offTimer:null};
    }
    clearTimeout(cabinetHum.offTimer);cabinetHum.offTimer=null;
    cabinetHum.output.gain.setTargetAtTime(.09,cabinetHum.ctx.currentTime,.35);
  }catch(e){}
}
['pointerdown','keydown','touchstart'].forEach(function(event){
  document.addEventListener(event,function(){blipUpdateCabinetHum(true);},{capture:true,passive:true});
});
document.addEventListener('visibilitychange',function(){blipUpdateCabinetHum();});
window.addEventListener('pagehide',function(){
  if(!cabinetHum)return;
  clearTimeout(cabinetHum.offTimer);
  cabinetHum.sources.forEach(function(source){source.stop();source.disconnect();});
  cabinetHum.nodes.forEach(function(node){node.disconnect();});cabinetHum=null;
});

/* ---- The arcade's room ---- Each machine within two and a half of you plays a short attract jingle in its own
 * instrument, louder and more central the nearer it is; under them a murmur and now and then a coin. Like the hum it
 * starts on the first key or tap and stops with the page hidden; blipOut() carries the mute. */
// wave, root (Hz), beat (s), notes (semitones from the root, null a rest), decay (s), level.
var BLIP_ATTRACT = {
  rally:    {wave:'square',   root:440, beat:.18, decay:.06, level:.35, notes:[0,null,null,0,null,null,7]},
  bouncer:  {wave:'triangle', root:523, beat:.12, decay:.18, level:.8,  notes:[0,4,7,12,7,4,0,null,0,4,7,12,16]},
  defender: {wave:'sawtooth', root:220, beat:.1,  decay:.09, level:.3,  notes:[0,0,12,0,10,0,7,0,0,0,12,15,12,10,7]},
  bubbler:  {wave:'sine',     root:784, beat:.22, decay:.5,  level:.7,  notes:[0,4,7,4,9,7,4,null,2,5,9,7]},
  raider:   {wave:'square',   root:196, beat:.13, decay:.1,  level:.3,  notes:[0,null,0,3,null,5,null,7,5,3,0]},
  meteors:  {wave:'triangle', root:62,  beat:.45, decay:.22, level:1.4, notes:[0,1,0,1,0,1,0,1]},
  serpent:  {wave:'triangle', root:392, beat:.14, decay:.14, level:.8,  notes:[0,2,4,7,9,7,4,2,0,null,-5,0]},
  brawler:  {wave:'sawtooth', root:110, beat:.15, decay:.12, level:.35, notes:[0,null,0,7,null,5,3,null,0,null,12,10]},
  adder:    {wave:'sine',     root:659, beat:.2,  decay:.4,  level:.7,  notes:[0,7,4,12,null,7,9,7]},
  warlock:  {wave:'triangle', root:196, beat:.18, decay:.3,  level:.9,  notes:[0,null,7,5,null,3,7,12]},
  rounds:   {wave:'triangle', root:392, beat:.16, decay:.25, level:.8,  notes:[0,4,7,12,null,11,9,7,null,4,7,null]},
  kubo:     {wave:'sine',     root:523, beat:.17, decay:.3,  level:.8,  notes:[0,4,2,5,4,7,null,5,4,2,0,null]},
  coast:    {wave:'sine',     root:392, beat:.15, decay:.35, level:.8,  notes:[0,null,5,4,2,0,null,-3,-1,0,2,null]},
  orbit:    {wave:'triangle', root:165, beat:.12, decay:.12, level:.9,  notes:[0,null,12,0,null,3,12,null,7,null,12,10,null,7,3,null]}
};
var blipArcadeSound=(function(){
  var ROOM=.24,HEARD=2.5;
  var slugs=[],pos=0,placed=NaN,enabled=false,ducked=false,ctx=null,room=null,machines={},ambience=null,timer=null,coinAt=0,clicksAt=0,fxAt=0;
  function wanted() { return enabled&&!document.hidden; }
  function wake(unlock) {
    if(!wanted()){sleep();return;}
    if(room)return;
    try {
      var existing=_kioskAudioCtx||Howler.ctx;
      if(!existing&&!unlock)return;
      ctx=getKioskAudio();
      if(ctx.state!=='running'){ctx.resume().then(function(){wake();}).catch(function(){});return;}
      room=ctx.createGain();room.gain.value=ROOM*(ducked?.5:1);room.connect(blipOut(ctx));
      ambience=makeAmbience();
      coinAt=ctx.currentTime+8+Math.random()*12;
      clicksAt=ctx.currentTime+2.5+Math.random()*4;
      fxAt=ctx.currentTime+5+Math.random()*7;
      placed=NaN;place(pos);
      timer=setInterval(schedule,200);schedule();
    } catch(e) {}
  }
  function sleep() {
    if(!room)return;
    clearInterval(timer);timer=null;
    Object.keys(machines).forEach(drop);
    ambience.forEach(function(node){if(node.stop)node.stop();node.disconnect();});ambience=null;
    var fading=room;fading.gain.setTargetAtTime(0,ctx.currentTime,.1);setTimeout(function(){fading.disconnect();},600);
    room=null;
  }
  // Warm room air, gentle row-of-CRTs hum, and a softly breathing stereo murmur across the wooden hall.
  function makeAmbience() {
    var nodes=[];
    // Warm fan/room air bed (brown-smoothed noise, lowpass 340 Hz).
    var buf=ctx.createBuffer(1,Math.ceil(ctx.sampleRate*2.5),ctx.sampleRate),data=buf.getChannelData(0),s=0;
    for(var i=0;i<data.length;i++){s=.96*s+.04*(Math.random()*2-1);data[i]=s;}
    var air=ctx.createBufferSource(),airTone=ctx.createBiquadFilter(),airGain=ctx.createGain();
    air.buffer=buf;air.loop=true;airTone.type='lowpass';airTone.frequency.value=340;airGain.gain.value=.18;
    air.connect(airTone);airTone.connect(airGain);airGain.connect(room);air.start();
    nodes.push(air,airTone,airGain);
    // Subtle 50/100/150 Hz transformer warmth from the lit row of cabinets.
    var humFilter=ctx.createBiquadFilter();humFilter.type='lowpass';humFilter.frequency.value=220;humFilter.connect(room);
    nodes.push(humFilter);
    [[50,'sine',.032],[100,'sine',.014],[150,'triangle',.006]].forEach(function(v){
      var osc=ctx.createOscillator(),g=ctx.createGain();
      osc.type=v[1];osc.frequency.value=v[0];g.gain.value=v[2];
      osc.connect(g);g.connect(humFilter);osc.start();nodes.push(osc,g);
    });
    // Two gently panned murmur bands breathing out of phase across the room.
    [[-.45,460,.11],[.45,610,.17]].forEach(function(side){
      var noise=blipNoise(ctx,3),band=ctx.createBiquadFilter(),level=ctx.createGain(),swell=ctx.createOscillator(),depth=ctx.createGain();
      var pan=ctx.createStereoPanner?ctx.createStereoPanner():null;
      noise.loop=true;band.type='bandpass';band.frequency.value=side[1];band.Q.value=1.1;
      level.gain.value=.095;swell.frequency.value=side[2];depth.gain.value=.04;
      swell.connect(depth);depth.connect(level.gain);noise.connect(band);band.connect(level);
      if(pan){pan.pan.value=side[0];level.connect(pan);pan.connect(room);nodes.push(pan);}
      else level.connect(room);
      noise.start();swell.start();nodes.push(noise,band,level,swell,depth);
    });
    return nodes;
  }
  function machine(slug) {
    var tune=BLIP_ATTRACT[slug];
    if(!tune)return null;
    var gain=ctx.createGain(),pan=ctx.createStereoPanner?ctx.createStereoPanner():null,warm=ctx.createBiquadFilter();
    warm.type='lowpass';warm.frequency.value=2600;gain.gain.value=0;
    warm.connect(gain);if(pan){gain.connect(pan);pan.connect(room);}else gain.connect(room);
    // Machines start out of step, so the room never plays in unison.
    return {slug:slug,tune:tune,gain:gain,pan:pan,warm:warm,level:0,panAt:0,offset:0,next:ctx.currentTime+.3+Math.random()*3};
  }
  function drop(slug) {
    var m=machines[slug];delete machines[slug];
    m.gain.gain.setTargetAtTime(0,ctx.currentTime,.05);
    setTimeout(function(){m.warm.disconnect();m.gain.disconnect();if(m.pan)m.pan.disconnect();},400);
  }
  // Where you stand (in machines, as BlipAisle): who is heard, how loud and from which side.
  function place(at) {
    pos=at;
    // Small moves wait for the next; arriving on a machine always counts.
    if(!room||at===placed||(Math.abs(at-placed)<.01&&at!==Math.round(at)))return;
    placed=at;
    slugs.forEach(function(slug,i){
      var offset=BlipAisle.offset(i,at,slugs.length),d=Math.abs(offset),m=machines[slug];
      if(d>HEARD){if(m)drop(slug);return;}
      if(!m){m=machine(slug);if(!m)return;machines[slug]=m;}
      m.offset=offset;m.level=BlipAisle.machineLevel(d);m.panAt=BlipAisle.machinePan(offset);
      m.gain.gain.setTargetAtTime(m.level,ctx.currentTime,.05);
      if(m.pan)m.pan.pan.setTargetAtTime(m.panAt,ctx.currentTime,.05);
    });
  }
  function note(m,freq,at) {
    var tune=m.tune,osc=ctx.createOscillator(),env=ctx.createGain(),peak=.22*tune.level;
    osc.type=tune.wave;osc.frequency.value=freq;
    env.gain.setValueAtTime(.0001,at);env.gain.exponentialRampToValueAtTime(peak,at+.006);
    env.gain.exponentialRampToValueAtTime(.0001,at+tune.decay);
    osc.connect(env);env.connect(m.warm);osc.start(at);osc.stop(at+tune.decay+.02);
    osc.onended=function(){osc.disconnect();env.disconnect();};
  }
  // A look-ahead of 0.4 s: each machine's jingle, then six to ten seconds of quiet, plus distant hall life.
  function schedule() {
    if(!room)return;
    var horizon=ctx.currentTime+.4;
    Object.keys(machines).forEach(function(slug){
      var m=machines[slug],tune=m.tune;
      while(m.next<horizon){
        tune.notes.forEach(function(step,i){if(step!==null)note(m,tune.root*Math.pow(2,step/12),m.next+i*tune.beat);});
        m.next+=tune.notes.length*tune.beat+6+Math.random()*4;
      }
    });
    if(coinAt<horizon){coinDrop(coinAt);coinAt+=12+Math.random()*18;}
    if(clicksAt<horizon){distantClicks(clicksAt);clicksAt+=4.5+Math.random()*5;}
    if(fxAt<horizon){distantFx(fxAt);fxAt+=7+Math.random()*8;}
  }
  function distantSink(cutoff) {
    var lp=ctx.createBiquadFilter(),pan=ctx.createStereoPanner?ctx.createStereoPanner():null;
    lp.type='lowpass';lp.frequency.value=cutoff;
    if(pan){pan.pan.value=(Math.random()<.5?-1:1)*(.4+Math.random()*.5);lp.connect(pan);pan.connect(room);}
    else lp.connect(room);
    return {input:lp,close:function(){lp.disconnect();if(pan)pan.disconnect();}};
  }
  // A short flurry of muffled joystick and button clicks from a cabinet further down the aisle.
  function distantClicks(at) {
    var sink=distantSink(1400),count=3+Math.floor(Math.random()*4),t=at;
    for(var i=0;i<count;i++){
      var tick=blipNoise(ctx,.022,function(sec,p){return 1-p;}),bp=ctx.createBiquadFilter(),g=ctx.createGain();
      bp.type='bandpass';bp.frequency.value=1500+Math.random()*800;bp.Q.value=1.2;
      g.gain.setValueAtTime(.09+Math.random()*.04,t);g.gain.exponentialRampToValueAtTime(.0006,t+.022);
      tick.connect(bp);bp.connect(g);g.connect(sink.input);tick.start(t);tick.stop(t+.026);
      (function(tick,bp,g){tick.onended=function(){tick.disconnect();bp.disconnect();g.disconnect();};}(tick,bp,g));
      var thock=ctx.createOscillator(),tg=ctx.createGain();
      thock.type='sine';thock.frequency.setValueAtTime(115+Math.random()*35,t);thock.frequency.exponentialRampToValueAtTime(62,t+.036);
      tg.gain.setValueAtTime(.05,t);tg.gain.exponentialRampToValueAtTime(.0005,t+.038);
      thock.connect(tg);tg.connect(sink.input);thock.start(t);thock.stop(t+.042);
      (function(thock,tg,last){thock.onended=function(){thock.disconnect();tg.disconnect();if(last)sink.close();};}(thock,tg,i===count-1));
      t+=.09+Math.random()*.14;
    }
  }
  // A single muffled arcade sound effect (laser, jump, bonus ping, or soft blast) from across the room.
  function distantFx(at) {
    var sink=distantSink(950),kind=Math.floor(Math.random()*4);
    if(kind===3){
      var blast=blipNoise(ctx,.24,function(sec,p){return Math.pow(1-p,1.6);}),f=ctx.createBiquadFilter(),g=ctx.createGain();
      f.type='lowpass';f.frequency.setValueAtTime(420,at);f.frequency.exponentialRampToValueAtTime(90,at+.24);
      g.gain.setValueAtTime(.09,at);g.gain.exponentialRampToValueAtTime(.0005,at+.24);
      blast.connect(f);f.connect(g);g.connect(sink.input);blast.start(at);blast.stop(at+.26);
      blast.onended=function(){blast.disconnect();f.disconnect();g.disconnect();sink.close();};
      return;
    }
    var notes=kind===2?[[660,660,0,.075],[990,990,.075,.09]]:kind===1?[[240,580,0,.11]]:[[880,260,0,.14]];
    notes.forEach(function(n,i){
      var osc=ctx.createOscillator(),g=ctx.createGain(),s=at+n[2],e=s+n[3];
      osc.type=kind===0?'triangle':'sine';
      osc.frequency.setValueAtTime(n[0],s);osc.frequency.exponentialRampToValueAtTime(n[1],e);
      g.gain.setValueAtTime(.0005,s);g.gain.exponentialRampToValueAtTime(.075,s+.008);g.gain.exponentialRampToValueAtTime(.0005,e);
      osc.connect(g);g.connect(sink.input);osc.start(s);osc.stop(e+.02);
      osc.onended=function(){osc.disconnect();g.disconnect();if(i===notes.length-1)sink.close();};
    });
  }
  // Someone down the aisle drops a coin in.
  function coinDrop(at) {
    var side=ctx.createStereoPanner?ctx.createStereoPanner():null;
    if(side){side.pan.value=(Math.random()<.5?-1:1)*(.5+Math.random()*.4);side.connect(room);}
    [2400,3550,4900].forEach(function(freq,i){
      var osc=ctx.createOscillator(),ring=ctx.createGain(),start=at+i*.006;
      osc.type='triangle';osc.frequency.value=freq;
      ring.gain.setValueAtTime(.05/(i+1),start);ring.gain.exponentialRampToValueAtTime(.0004,start+.08);
      osc.connect(ring);ring.connect(side||room);osc.start(start);osc.stop(start+.09);
      osc.onended=function(){osc.disconnect();ring.disconnect();if(side&&i===2)side.disconnect();};
    });
  }
  function duck(on) {
    ducked=!!on;
    if(room)room.gain.setTargetAtTime(ROOM*(ducked?.5:1),ctx.currentTime,.15);
  }
  // For the tests: who is playing, and the level and pan each is heading for.
  function state() {
    return {running:!!room,ducked:ducked,machines:Object.keys(machines).map(function(slug){var m=machines[slug];return {slug:slug,offset:m.offset,level:m.level,pan:m.panAt};})};
  }
  function enable(names,at) {
    slugs=names.slice();pos=at||0;enabled=true;
    ['pointerdown','keydown','touchstart'].forEach(function(event){
      document.addEventListener(event,function(){wake(true);},{capture:true,passive:true});
    });
    document.addEventListener('visibilitychange',function(){wake();});
    window.addEventListener('pagehide',sleep);
    wake();
  }
  return {enable:enable,place:place,duck:duck,state:state};
}());

// Chute clink, collection-box rattle, then the credit chime.
function playCoinInsert() {
  var ctx = getKioskAudio();
  var t   = ctx.currentTime;

  var noise = blipNoise(ctx, 0.045);
  var noiseFilter = ctx.createBiquadFilter();
  noiseFilter.type = 'bandpass';
  noiseFilter.frequency.value = 4200;
  noiseFilter.Q.value = 1.1;
  var noiseGain = ctx.createGain();
  noiseGain.gain.setValueAtTime(0.4, t);
  noiseGain.gain.exponentialRampToValueAtTime(0.001, t + 0.045);
  noise.connect(noiseFilter); noiseFilter.connect(noiseGain); noiseGain.connect(blipOut(ctx));
  noise.start(t); noise.stop(t + 0.045);

  [2400, 3550, 4900].forEach(function (freq, i) {
    var osc = ctx.createOscillator(), gain = ctx.createGain();
    osc.type = 'triangle'; osc.frequency.value = freq;
    osc.connect(gain); gain.connect(blipOut(ctx));
    var start = t + i * 0.006;
    gain.gain.setValueAtTime(0.11 / (i + 1), start);
    gain.gain.exponentialRampToValueAtTime(0.0008, start + 0.085);
    osc.start(start); osc.stop(start + 0.09);
  });

  function boxHit(at, strength) {
    var noise=blipNoise(ctx,.035,function(t,p){return 1-p;}),filter=ctx.createBiquadFilter(),gain=ctx.createGain();
    filter.type='bandpass';filter.frequency.value=2600;filter.Q.value=1.4;
    gain.gain.setValueAtTime(strength,at);gain.gain.exponentialRampToValueAtTime(.001,at+.035);
    noise.connect(filter);filter.connect(gain);gain.connect(blipOut(ctx));noise.start(at);noise.stop(at+.036);
    [[920,.12,.19],[1470,.075,.15],[2240,.045,.105]].forEach(function(partial){
      var osc=ctx.createOscillator(),ring=ctx.createGain();osc.type='triangle';osc.frequency.value=partial[0];
      ring.gain.setValueAtTime(partial[1]*strength,at);ring.gain.exponentialRampToValueAtTime(.0005,at+partial[2]);
      osc.connect(ring);ring.connect(blipOut(ctx));osc.start(at);osc.stop(at+partial[2]);
    });
  }
  boxHit(t+.66,.9);
  boxHit(t+.73,.42);

  [{ freq: 1047, start: 0.86 }, { freq: 1319, start: 0.915 }].forEach(function(note) {
    [[1, 0.13, 0.17], [2.73, 0.028, 0.11]].forEach(function(partial) {
      var osc = ctx.createOscillator(), gain = ctx.createGain();
      var start = t + note.start, end = start + partial[2];
      osc.type = 'sine';
      osc.frequency.setValueAtTime(note.freq * partial[0], start);
      osc.frequency.exponentialRampToValueAtTime(note.freq * partial[0] * 0.985, end);
      gain.gain.setValueAtTime(partial[1], start);
      gain.gain.exponentialRampToValueAtTime(0.0008, end);
      osc.connect(gain); gain.connect(blipOut(ctx));
      osc.start(start); osc.stop(end + 0.005);
      osc.onended = function() { osc.disconnect(); gain.disconnect(); };
    });
  });
}

// Two footsteps, or one (count 1) when the aisle is walked a half machine at a time; feet alternate.
var machineStepFoot=0;
function playMachineStep(direction,count) {
  try {
    var ctx=getKioskAudio(), start=ctx.currentTime, output=blipOut(ctx);
    var buffer=ctx.createBuffer(1,Math.ceil(ctx.sampleRate*.095),ctx.sampleRate), data=buffer.getChannelData(0);
    for(var i=0;i<data.length;i++)data[i]=(Math.random()*2-1)*Math.exp(-i/(ctx.sampleRate*.022));
    for(var n=0;n<(count||2);n++) {
      let step=machineStepFoot=1-machineStepFoot;
      let at=start+n*.19, foot=ctx.createOscillator(), body=ctx.createGain();
      let grit=ctx.createBufferSource(), low=ctx.createBiquadFilter(), gritGain=ctx.createGain();
      let pan=ctx.createStereoPanner ? ctx.createStereoPanner() : null;
      if(pan){pan.pan.value=(direction<0?-1:1)*(step?-.16:.16);pan.connect(output);}
      var destination=pan||output;
      foot.type='sine';foot.frequency.setValueAtTime(106-step*7,at);foot.frequency.exponentialRampToValueAtTime(54,at+.1);
      body.gain.setValueAtTime(.0001,at);body.gain.exponentialRampToValueAtTime(.055,at+.012);body.gain.exponentialRampToValueAtTime(.0001,at+.13);
      foot.connect(body);body.connect(destination);foot.start(at);foot.stop(at+.14);
      grit.buffer=buffer;low.type='lowpass';low.frequency.value=460;
      gritGain.gain.setValueAtTime(.0001,at);gritGain.gain.exponentialRampToValueAtTime(.012,at+.009);gritGain.gain.exponentialRampToValueAtTime(.0001,at+.085);
      grit.connect(low);low.connect(gritGain);gritGain.connect(destination);grit.start(at);grit.stop(at+.095);
      grit.onended=function(){grit.disconnect();low.disconnect();gritGain.disconnect();};
      foot.onended=function(){foot.disconnect();body.disconnect();if(pan)pan.disconnect();};
    }
  } catch(e) {}
}

/* ---- The controls card ---- Printed card on a little arm: the "?" under the top bar brings it down.
 * A game page lists its keys. */
var BLIP_ARROWS = { '←': 'left', '→': 'right', '↑': 'up', '↓': 'down' };
function legendHtml(controls) {
  function caps(list) {
    return list.map(function (k) {
      return BLIP_ARROWS[k] ? '<kbd class="arrow ' + BLIP_ARROWS[k] + '" aria-label="' + BLIP_ARROWS[k] + ' arrow"></kbd>'
        : '<kbd' + (k.length > 1 ? ' class="wide' + (k === 'SPACE' ? ' space' : '') + (/^(RED|BLUE) /.test(k) ? ' ' + k.split(' ')[0].toLowerCase() : '') + '"' : '') + '>' + k + '</kbd>';
    }).join('');
  }
  return controls.map(function (c) {
    return '<span class="pc-group"><span class="pc-keys">' + caps(c[1]) +
      (c[2] ? '<i>or</i>' + caps(c[2]) : '') + '</span><span class="pc-label">' + c[0] + '</span></span>';
  }).join('');
}
function blipControlsCard(opts) {
  var card = document.createElement('div');
  card.id = 'controls-card';
  card.setAttribute('role', 'dialog');
  card.setAttribute('aria-label', opts.label + ' ' + opts.name);
  card.innerHTML = '<div class="cc-paper"><p class="cc-title">' + opts.label + '</p><p class="cc-game">' + opts.name + '</p>' + opts.html + '</div>';
  var button = document.createElement('button');
  button.id = 'card-button';
  button.type = 'button';
  button.setAttribute('aria-controls', 'controls-card');
  button.setAttribute('aria-expanded', 'false');
  button.setAttribute('aria-label', 'Controls card');
  button.title = 'Controls card';
  button.innerHTML = '<span aria-hidden="true">?</span>';
  document.body.appendChild(card);
  document.body.appendChild(button);
  var root = document.documentElement;
  function isOpen() { return root.hasAttribute('data-card'); }
  function set(open) {
    root.toggleAttribute('data-card', open);
    button.setAttribute('aria-expanded', open ? 'true' : 'false');
    playControlsCard(open);
    button.blur();
    if (opts.after) opts.after(open);
  }
  button.addEventListener('click', function () { set(!isOpen()); });
  card.addEventListener('click', function () { set(false); });
  // A press anywhere else puts the card away and still reaches what was pressed.
  document.addEventListener('pointerdown', function (e) {
    if (isOpen() && !card.contains(e.target) && !button.contains(e.target)) set(false);
  }, true);
  window.addEventListener('keydown', function (e) {
    if (e.key === 'Escape' && isOpen()) { set(false); e.stopImmediatePropagation(); e.preventDefault(); }
  }, true);
  return { set: set, isOpen: isOpen };
}

// The controls card's little arm: a servo whirr that climbs as the card swings out and falls as it
// is put away, a breath of air, and a soft latch at the end.
function playControlsCard(out) {
  try {
    var ctx=getKioskAudio(),t=ctx.currentTime,dur=out?.6:.42,level=out?1:.7,sink=blipOut(ctx);
    var motor=ctx.createOscillator(),tone=ctx.createBiquadFilter(),volume=ctx.createGain();
    motor.type='sawtooth';motor.frequency.setValueAtTime(out?120:300,t);motor.frequency.linearRampToValueAtTime(out?310:140,t+dur);
    tone.type='lowpass';tone.frequency.setValueAtTime(out?500:1100,t);tone.frequency.linearRampToValueAtTime(out?1200:450,t+dur);tone.Q.value=1.1;
    volume.gain.setValueAtTime(0,t);volume.gain.linearRampToValueAtTime(.05*level,t+.06);
    volume.gain.setValueAtTime(.05*level,t+dur-.07);volume.gain.linearRampToValueAtTime(0,t+dur);
    var cog=ctx.createOscillator(),teeth=ctx.createGain();
    cog.type='triangle';cog.frequency.setValueAtTime(out?20:46,t);cog.frequency.linearRampToValueAtTime(out?48:20,t+dur);teeth.gain.value=.016*level;
    cog.connect(teeth);teeth.connect(volume.gain);
    motor.connect(tone);tone.connect(volume);volume.connect(sink);
    motor.start(t);cog.start(t);motor.stop(t+dur+.05);cog.stop(t+dur+.05);
    motor.onended=function(){motor.disconnect();tone.disconnect();volume.disconnect();cog.disconnect();teeth.disconnect();};
    // The latch: a short tick and a low knock as the card seats.
    var tick=blipNoise(ctx,.05,function(t,p){return Math.pow(1-p,3);}),hp=ctx.createBiquadFilter(),tickGain=ctx.createGain();
    hp.type='highpass';hp.frequency.value=1500;tickGain.gain.value=.18*level;
    tick.connect(hp);hp.connect(tickGain);tickGain.connect(sink);tick.start(t+dur);
    tick.onended=function(){tick.disconnect();hp.disconnect();tickGain.disconnect();};
    var knock=ctx.createOscillator(),knockGain=ctx.createGain();
    knock.type='sine';knock.frequency.setValueAtTime(150,t+dur);knock.frequency.exponentialRampToValueAtTime(70,t+dur+.08);
    knockGain.gain.setValueAtTime(.16*level,t+dur);knockGain.gain.exponentialRampToValueAtTime(.001,t+dur+.1);
    knock.connect(knockGain);knockGain.connect(sink);knock.start(t+dur);knock.stop(t+dur+.12);
    knock.onended=function(){knock.disconnect();knockGain.disconnect();};
  }catch(e){}
}

function playManualPaper(lift) {
  // Page turns are a whisper: soft air through paper, quieter and rounder than the lift of the whole book.
  try {
    var ctx=getKioskAudio(),duration=lift?.4:.34;
    var paper=blipNoise(ctx,duration,function(t,p){return Math.pow(Math.sin(Math.PI*Math.pow(p,lift?1:.8)),1.8)*(.7+.3*Math.sin(p*(lift?31:22)));}),filter=ctx.createBiquadFilter(),soften=ctx.createBiquadFilter(),gain=ctx.createGain();
    filter.type='bandpass';filter.frequency.value=lift?1000:1250;filter.Q.value=.4;
    soften.type='lowpass';soften.frequency.value=lift?3200:2300;gain.gain.value=lift?.085:.04;
    paper.connect(filter);filter.connect(soften);soften.connect(gain);gain.connect(blipOut(ctx));paper.start();
    paper.onended=function(){paper.disconnect();filter.disconnect();soften.disconnect();gain.disconnect();};
  }catch(e){}
}

function playNoRoom() {
  var ctx  = getKioskAudio();
  var t    = ctx.currentTime;
  var osc  = ctx.createOscillator();
  var gain = ctx.createGain();
  osc.connect(gain);
  gain.connect(blipOut(ctx));
  osc.type = 'sawtooth';
  osc.frequency.setValueAtTime(200, t);
  osc.frequency.exponentialRampToValueAtTime(65, t + 0.38);
  gain.gain.setValueAtTime(0.32, t);
  gain.gain.exponentialRampToValueAtTime(0.001, t + 0.38);
  osc.start(t);
  osc.stop(t + 0.39);
}

function insertCoin() {
  var n = getCoins();
  if (n < MAX_COINS) {
    saveCoins(n + 1);
    playCoinInsert();
    updateCoinsHud();
    if (typeof window.onCoinInserted === 'function') window.onCoinInserted();
  } else {
    playNoRoom();
  }
}

function wireCoinSlot() {
  var slot=document.getElementById('kiosk-insert-btn');
  if(slot)slot.addEventListener('click',insertCoin);
  updateCoinsHud();
}
if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',wireCoinSlot);
else wireCoinSlot();


/* Poll the first gamepad and report logical button edges to games or the cabinet picker. */
function pollGamepad(onDown, onUp) {
  if (!navigator.getGamepads) return;

  var DEADZONE = 0.25;
  var held = {};

  var BTN_MAP = [
    { idx: 0,  code: 'Space'      },  // A / Cross   — Button 1
    { idx: 1,  code: 'KeyZ'       },  // B / Circle  — Button 2
    { idx: 2,  code: 'KeyZ'       },  // X / Square  — Button 2
    { idx: 3,  code: 'Space'      },  // Y / Triangle— Button 1
    { idx: 4,  code: 'KeyZ'       },  // L shoulder  — Button 2
    { idx: 5,  code: 'KeyZ'       },  // R shoulder  — Button 2
    { idx: 8,  code: 'Select'     },  // Select / Back — arcade menu
    { idx: 9,  code: 'Start'      },  // Start / Options — start the game
    { idx: 12, code: 'ArrowUp'    },
    { idx: 13, code: 'ArrowDown'  },
    { idx: 14, code: 'ArrowLeft'  },
    { idx: 15, code: 'ArrowRight' },
  ];

  function findPad() {
    var pads = navigator.getGamepads();
    for (var i = 0; i < pads.length; i++) {
      if (pads[i] && pads[i].connected) return pads[i];
    }
    return null;
  }

  // Poll continuously because some Linux gamepads omit `gamepadconnected`; lamp dims after `IDLE_MS`.
  var IDLE_MS = 10000;
  var root = document.documentElement;
  var lastInput = -Infinity, lamp = '';
  function setLamp(state) {
    if (state === lamp) return;
    lamp = state;
    if (state) root.setAttribute('data-pad', state);
    else root.removeAttribute('data-pad');
  }

  function tick() {
    var pad = findPad();
    if (!pad) setLamp('');
    if (pad) {
      var want = {};
      for (var j = 0; j < BTN_MAP.length; j++) {
        var m = BTN_MAP[j];
        var b = pad.buttons[m.idx];
        if (b && (b.pressed || b.value > 0.5)) want[m.code] = true;
      }
      var ax = pad.axes[0] || 0, ay = pad.axes[1] || 0;
      if (ax < -DEADZONE) want['ArrowLeft']  = true;
      if (ax >  DEADZONE) want['ArrowRight'] = true;
      if (ay < -DEADZONE) want['ArrowUp']    = true;
      if (ay >  DEADZONE) want['ArrowDown']  = true;

      var now = performance.now();
      for (var any in want) { lastInput = now; break; }
      setLamp(now - lastInput < IDLE_MS ? 'active' : 'idle');
      var code;
      for (code in want) {
        if (!held[code]) { held[code] = true; onDown(code); }
      }
      for (code in held) {
        if (held[code] && !want[code]) { held[code] = false; onUp(code); }
      }
    }
    requestAnimationFrame(tick);
  }

  requestAnimationFrame(tick);
}

// iOS suspends AudioContext on load and re-suspends after backgrounding.
// Howler's autoUnlock is disabled (it calls unload() on non-44100 Hz devices, destroying
// all WASM sounds), so we resume Howler.ctx manually on any gesture and on tab refocus.
(function () {
  function unlockAudio() {
    if (typeof Howler === 'undefined') return;
    if (!Howler.ctx) {
      // Force Howler to create its AudioContext now, while inside a user gesture.
      // On iOS, a context created outside a gesture starts suspended; inside one it starts running.
      // Howler.volume() triggers _setupAudioContext() internally via `ctx || _()`.
      Howler.volume();
    }
    if (Howler.ctx && Howler.ctx.state !== 'running') {
      Howler.ctx.resume();
    }
  }
  // iOS counts a touch's end, not its start, as the gesture that may start sound,
  // and the touch strip suppresses the click that would follow.
  ['touchstart', 'touchend', 'pointerup'].forEach(function (type) {
    document.addEventListener(type, unlockAudio, { passive: true, capture: true });
  });
  document.addEventListener('click',      unlockAudio, { capture: true });
  document.addEventListener('visibilitychange', function () {
    if (!document.hidden) unlockAudio();
  });
}());

function blipCardDrive(duration) {
  try {
    var ctx=getKioskAudio(), out=ctx.createGain(), filter=ctx.createBiquadFilter();
    filter.type='lowpass'; filter.frequency.value=850;
    filter.connect(out); out.connect(blipOut(ctx)); out.gain.value=0;
    var motor=ctx.createOscillator(), harmonic=ctx.createOscillator();
    motor.type='sine'; harmonic.type='triangle';
    var overtone=ctx.createGain(); overtone.gain.value=.22;
    motor.connect(filter); harmonic.connect(overtone); overtone.connect(filter);
    var friction=blipNoise(ctx,.4), rub=ctx.createGain();
    friction.loop=true; rub.gain.value=.12;
    friction.connect(rub); rub.connect(filter);
    motor.start(); harmonic.start(); friction.start();
    var stopped=false;
    function stop() {
      if(stopped) return; stopped=true;
      out.gain.setTargetAtTime(0,ctx.currentTime,.015);
      [motor,harmonic,friction].forEach(function(node){node.stop(ctx.currentTime+.08);});
      setTimeout(function(){out.disconnect();filter.disconnect();},150);
    }
    window.addEventListener('pagehide',stop,{once:true});
    setTimeout(stop,duration);
    return {update:function(progress){
      var speed=Math.sin(progress*Math.PI), now=ctx.currentTime;
      motor.frequency.setTargetAtTime(62+speed*74,now,.025);
      harmonic.frequency.setTargetAtTime(124+speed*148,now,.025);
      out.gain.setTargetAtTime(.04+.105*speed,now,.025);
    },stop:stop};
  } catch(e) {return null;}
}

function playArcadeDock() {
  try {
    var ctx=getKioskAudio(),start=ctx.currentTime,output=ctx.createGain(),nodes=[output];
    output.gain.value=.85;output.connect(blipOut(ctx));
    // Both catches engage together; a short second strike is the latch's rebound.
    [0,.032].forEach(function(offset,index){
      var at=start+offset,snap=blipNoise(ctx,.09,function(t){return Math.exp(-t/.009);}),filter=ctx.createBiquadFilter(),gain=ctx.createGain();
      filter.type='highpass';filter.frequency.value=950;gain.gain.value=index?.28:.9;
      snap.connect(filter);filter.connect(gain);gain.connect(output);snap.start(at);nodes.push(snap,filter,gain);
      [163,431,1187].forEach(function(frequency,partial){
        var tone=ctx.createOscillator(),body=ctx.createGain();tone.type='triangle';tone.frequency.value=frequency;
        body.gain.setValueAtTime((index?.07:.18)/(partial+1),at);body.gain.exponentialRampToValueAtTime(.0001,at+.12);
        tone.connect(body);body.connect(output);tone.start(at);tone.stop(at+.14);nodes.push(tone,body);
      });
    });
    setTimeout(function(){nodes.forEach(function(node){node.disconnect();});},300);
  } catch(e) {}
}

/* ---- The front-end switch ---- Home Screen, on the top bar of the cabinet and of every game page:
 * beside the logo, else just left of the manual; where the bar has no room for it, centred on the
 * logo's height just after it, with the game's name made small enough to fit what is left of its sign. */
(function () {
  function build() {
    var root = document.documentElement;
    if (!document.body.classList.contains('cabinet-page') || !document.querySelector('.blip-logo') ||
        root.hasAttribute('data-appstyle')) return;
    var up = blipGameFromPath(location.pathname) ? '../' : '';
    function switchButton(id, cls, label, title, html) {
      var b = document.getElementById(id);
      if (b) return b;
      b = document.createElement('button');
      b.type = 'button'; b.id = id; b.className = cls; b.title = title; b.innerHTML = html;
      b.setAttribute('aria-label', label);
      document.body.appendChild(b);
      return b;
    }
    var button = switchButton('home-switch-btn', 'home-switch', 'Switch to the home screen', 'Home screen',
      '<svg viewBox="0 0 12 12" aria-hidden="true"><rect x="1" y="1" width="4" height="4" rx="1.2"/><rect x="7" y="1" width="4" height="4" rx="1.2"/><rect x="1" y="7" width="4" height="4" rx="1.2"/><rect x="7" y="7" width="4" height="4" rx="1.2"/></svg>');
    button.addEventListener('click', function () { blipSetFrontend('home'); location.replace(up + 'home.html'); });
    // The way to the source, in the bar's far corner: its words show as a bubble under it (blip.css).
    var code = document.createElement('a');
    code.id = 'github-link'; code.href = 'https://github.com/jacobandresen/blip'; code.target = '_blank'; code.rel = 'noopener';
    code.setAttribute('aria-label', 'Blip on GitHub: come and help build the arcade');
    code.innerHTML = '<svg viewBox="0 0 14 14" aria-hidden="true"><path d="M4 4.2V9.8M10 4.2V5.2Q10 7 8 7H6Q4 7 4 8.6"/><circle cx="4" cy="2.8" r="1.5"/><circle cx="10" cy="2.8" r="1.5"/><circle cx="4" cy="11.2" r="1.5"/></svg>' +
      '<span><b>The next game could be yours!</b>Got an idea, a bug or a new level? Come and build Blip with us on GitHub.</span>';
    document.body.appendChild(code);
    var mute = document.getElementById('mute-btn');
    if (mute) {
      blipSyncMuteButton(blipMuted());
      mute.addEventListener('click', function () { blipSetMuted(!blipMuted()); this.blur(); });
    }
    function shown(el) {
      if (!el) return null;
      var style = getComputedStyle(el), r = el.getBoundingClientRect();
      return r.width > 0 && style.visibility !== 'hidden' && style.display !== 'none' && Number(style.opacity) > 0.05 ? r : null;
    }
    // Squeezed, the switch takes the sign's left end: the sign runs from the pair to the next part on the bar.
    function fitName(from) {
      var sign = document.querySelector('#marquee-name.machine-marquee'), name = sign && sign.querySelector('.machine-marquee-name');
      if (!name) return;
      ['left', 'width', 'transform', 'paddingLeft', 'visibility'].forEach(function (k) { sign.style[k] = ''; });
      name.style.fontSize = '';
      if (from) {
        var next = ['#card-button', '.manual-pocket'].map(function (q) { return shown(document.querySelector(q)); })
          .filter(function (r) { return r && r.left > from; }).map(function (r) { return r.left; });
        var to = Math.min.apply(null, next.concat(innerWidth - 8)) - 6;
        sign.style.left = from + 'px'; sign.style.width = Math.max(40, to - from) + 'px';
        sign.style.transform = 'none'; sign.style.paddingLeft = '4px';
      }
      // Whole pixels only: the pixel font blurs between.
      for (var size = parseFloat(getComputedStyle(name).fontSize); size > 7 && name.scrollWidth > sign.clientWidth - 8; size--)
        name.style.fontSize = (size - 1) + 'px';
      // Smaller than 7px cannot be read: a name that still does not fit gives way; the logo leads back.
      if (sign.scrollWidth > sign.clientWidth + 1) sign.style.setProperty('visibility', 'hidden', 'important');
      // The arcade's walk-in draws the name where and as large as it lands here (arcade.js walkMarqueeFor).
      try {
        var r = name.getBoundingClientRect(), fits = JSON.parse(sessionStorage.getItem('blip-marquee-fit') || '{}');
        fits[name.textContent] = { w: innerWidth, x: Math.round(r.left), y: Math.round(r.top), size: parseFloat(getComputedStyle(name).fontSize), hidden: sign.style.visibility === 'hidden' };
        sessionStorage.setItem('blip-marquee-fit', JSON.stringify(fits));
      } catch (e) {}
    }
    function place() {
      // Measure the sign where it stands unsqueezed and shown: squeezed by the last run, it would free its own space for the
      // switch, and the two would trade places on every run; hidden, the same.
      fitName(0);
      var sign = document.querySelector('#marquee-name');
      if (sign) sign.style.removeProperty('visibility');
      var logo = document.querySelector('.blip-logo').getBoundingClientRect();
      var manual = shown(document.querySelector('.manual-pocket'));
      var blockers = ['#card-button', '.manual-pocket', '#marquee-name']
        .map(function (q) { return shown(document.querySelector(q)); }).filter(Boolean);
      var size = button.offsetWidth;
      var free = function (x) { return x > logo.right + 4 && x + size < innerWidth - 8 && !blockers.some(function (b) { return x < b.right + 8 && x + size > b.left - 8; }); };
      var left = [logo.right + 10, manual ? manual.left - 10 - size : -1].filter(free)[0];
      var squeezed = left === undefined;
      if (squeezed) left = logo.right + 12;   // clear of the logo, leaving the name what room there is
      button.style.left = Math.round(left) + 'px';
      button.style.top = squeezed ? Math.round((logo.top + logo.bottom - size) / 2) + 'px' : '';
      if (mute) {
        mute.style.left = Math.round(left + size + 10) + 'px';
        mute.style.top = button.style.top;
      }
      fitName(squeezed ? Math.round(left + size + 6) : 0);
    }
    place();
    window.addEventListener('resize', place);
    window.addEventListener('load', place);
    if (document.fonts && document.fonts.ready) document.fonts.ready.then(place);
    new ResizeObserver(place).observe(document.querySelector('.blip-logo'));
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', build, { once: true });
  else build();
}());

/* ---- The manual, in its pocket on the top bar ---- Opened in place on the arcade; from a game page, in a new tab.
 * The page's own script calls this first (arcade.js, game.js). */
function blipManualPocket() {
  if (document.querySelector('.manual-pocket')) return;
  var game = blipGameFromPath(location.pathname), up = game ? '../' : '';
  var book = document.createElement(document.getElementById('manual-overlay') ? 'button' : 'a');
  book.className = 'cabinet-manual';
  book.id = 'manual-book';
    book.setAttribute('data-page-card', 'true');
  book.setAttribute('aria-label', 'Lift the BLIP Arcade Manual');
  book.title = 'Open the BLIP manual';
  if (book.tagName === 'BUTTON') book.type = 'button';
  else {
    book.href = up + 'index.html?manual=controls' + (game ? '&game=' + game.slug : '');
    if (game) { book.target = '_blank'; book.rel = 'noopener'; book.title = 'Manual (opens in a new tab)'; book.setAttribute('aria-label', 'Open manual in a new tab'); }
  }
  var pocket = document.createElement('div');
  pocket.className = 'manual-pocket';
  var lip = document.createElement('span');
  lip.className = 'manual-pocket-lip';
  lip.textContent = 'MANUAL';
  lip.setAttribute('aria-hidden', 'true');
  pocket.append(book, lip);
  document.body.appendChild(pocket);
}
