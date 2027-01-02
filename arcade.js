/* The arcade room (index.html): the aisle of cabinets, coins and launching a game. */

/* ------------------------------------------------------------------ */
/* Coin / credits                                                       */
/* ------------------------------------------------------------------ */
// ---- Startup chime ----
// Once, when the machine gets its first coin (0 -> 1): a relay thunk and
// a rising flyback whine settling on the hum's 58 Hz. The cards light
// when it finishes, a beat of booting between paying and playing.
function playStartupSound(onDone) {
  var ctx = getKioskAudio();
  var t = ctx.currentTime;

  var noise = blipNoise(ctx, 0.14);
  var noiseFilter = ctx.createBiquadFilter();
  noiseFilter.type = 'lowpass';
  noiseFilter.frequency.setValueAtTime(2200, t);
  noiseFilter.frequency.exponentialRampToValueAtTime(80, t + 0.14);
  var noiseGain = ctx.createGain();
  noiseGain.gain.setValueAtTime(0.5, t);
  noiseGain.gain.exponentialRampToValueAtTime(0.001, t + 0.16);
  noise.connect(noiseFilter); noiseFilter.connect(noiseGain); noiseGain.connect(blipOut(ctx));
  noise.start(t); noise.stop(t + 0.16);

  var osc  = ctx.createOscillator();
  var gain = ctx.createGain();
  osc.type = 'sine';
  osc.frequency.setValueAtTime(60, t + 0.06);
  osc.frequency.exponentialRampToValueAtTime(920, t + 0.4);
  osc.frequency.exponentialRampToValueAtTime(58, t + 0.9);
  gain.gain.setValueAtTime(0.0001, t + 0.06);
  gain.gain.exponentialRampToValueAtTime(0.2, t + 0.32);
  gain.gain.exponentialRampToValueAtTime(0.0001, t + 0.95);
  osc.connect(gain); gain.connect(blipOut(ctx));
  osc.start(t + 0.06); osc.stop(t + 0.96);

  if (typeof onDone === 'function') setTimeout(onDone, 900);
}

window.onCoinInserted = function() {
  // The corner button stops flashing the instant the coin lands — that's
  // the payoff for inserting it. The cards still wait for the power-up.
  updateCoinLock();
  updateCreditReadouts();
  var selected=document.querySelector('.card-focused');
  if(selected)selected.classList.add('card-ready');
  if (getCoins() === 1) {
    // This coin just brought the machine from empty to funded — power
    // up first, light up the cards once that finishes.
    playStartupSound(function () {
      updateCardDimming();
    });
  } else {
    updateCardDimming();
  }
};

// No credits: every card reads as unlit (still fully visible — just a
// light dim + desaturate) instead of a separate "NEED COIN" label —
// same gate as the card click itself, shown on the cards directly.
function updateCreditReadouts() {
  var credits=getCoins();
  document.querySelectorAll('.machine-credit').forEach(function(readout){readout.textContent='CREDIT '+credits;});
}
function updateBestReadouts() {
  document.querySelectorAll('#game-grid .card').forEach(function(card){
    var readout=card.querySelector('.machine-best'),slug=card.dataset.machine;
    if(!readout||!slug||!BLIP_GAMES[slug])return;
    var best=blipBest(slug);
    readout.innerHTML=best>0?'HI '+best+blipMedalDots(slug):'';readout.hidden=!(best>0);
  });
}
function updateCardDimming() {
  var enabled = getCoins() > 0;
  document.querySelectorAll('.card').forEach(function(card) {
    card.classList.toggle('no-credit', !enabled);
    card.classList.toggle('card-ready',enabled&&card.classList.contains('card-focused'));
  });
  updateCreditReadouts();
  updateCoinLock();
}

function updateCoinLock() {
  document.body.classList.toggle('need-coin', getCoins() <= 0);
}

function updateCreditsDisplay() {
  updateCoinsHud();
  updateCardDimming();
}

updateCreditsDisplay(); // initialise dimming to match coins on page load

// Start opens the selected machine; its credit is spent by the game after the first frame.
var cardInFlight = false, pendingCard = null, focusArcadeCard = null, arcadeStepBack = null, arcadeWalk = null, arcadeWalkOut = null;
document.querySelectorAll('#game-grid .card').forEach(function(card){var tray=card.querySelector('.card-shot-wrap'),image=tray.querySelector('.card-shot'),rom=document.createElement('div');rom.className='game-rom';rom.append(image);tray.appendChild(rom);});
document.querySelectorAll('#game-grid .card').forEach(function(card){
  var title=card.querySelector('.card-title'),slug=(card.getAttribute('data-game-url')||'').split('/')[0];
  var players=blipTwoPlayer(slug)?2:1,name=title?title.textContent.trim():'';
  card.dataset.machine=slug;title.classList.add('machine-marquee');
  title.textContent='';var titleName=document.createElement('b');titleName.className='machine-marquee-name';titleName.textContent=name;title.appendChild(titleName);
  var screen=card.querySelector('.card-shot-wrap');
  var instructions=document.createElement('span');instructions.className='machine-instructions';instructions.setAttribute('aria-hidden','true');instructions.textContent=(players>1?'1 OR 2 PLAYERS · ':'')+((BLIP_GAMES[slug]||{}).legend||'');screen.appendChild(instructions);
  var attract=document.createElement('span');attract.className='machine-attract';attract.setAttribute('aria-hidden','true');attract.innerHTML='<b>PRESS START</b><span class="machine-meta"><span class="machine-best" hidden></span><span class="machine-credit">CREDIT 0</span></span>';card.querySelector('.game-rom').appendChild(attract);
  var speaker=document.createElement('span');speaker.className='machine-speaker';speaker.setAttribute('aria-hidden','true');card.appendChild(speaker);
  ['left','right'].forEach(function(side){var panelSide=document.createElement('span');panelSide.className='machine-side '+side;panelSide.setAttribute('aria-hidden','true');card.appendChild(panelSide);});
  var controls=document.createElement('div');controls.className='machine-controls';
  controls.innerHTML='<button type="button" class="machine-start" aria-label="Start '+name+'"><span class="machine-start-cap">START</span></button>';
  // The deck is the game page's own, the same <blip-deck>, so the cabinet's controls are the ones the player will use.
  var deck=document.createElement('div');deck.className='machine-deck';
  deck.innerHTML='<iframe src="machine-deck.html?game='+slug+'" tabindex="-1" aria-hidden="true" title="" onload="this.dataset.loaded=\'\'"></iframe>';
  controls.appendChild(deck);
  ['left','right'].forEach(function(side){var cheek=document.createElement('span');cheek.className='machine-deck-cheek '+side;cheek.setAttribute('aria-hidden','true');controls.appendChild(cheek);});
  card.appendChild(controls.querySelector('.machine-start'));
  // A sticker a small fan slapped on the cabinet, just over Start where she could reach.
  var sticker=(BLIP_GAMES[slug]||{}).sticker;
  if(sticker){var tag=document.createElement('span');tag.className='machine-sticker';tag.setAttribute('aria-hidden','true');tag.innerHTML='<b></b>';tag.firstChild.textContent=sticker;card.appendChild(tag);}
  card.querySelector('.machine-start').addEventListener('click',function(event){
    event.preventDefault();event.stopPropagation();
    if(!card.classList.contains('card-focused')){if(focusArcadeCard)focusArcadeCard(card);return;}
    attemptStart(card);
  });
  card.insertBefore(controls,card.querySelector('.machine-start'));
  var coinbox=document.createElement('button');
  coinbox.type='button';coinbox.className='machine-coinbox';coinbox.setAttribute('aria-label','Insert a coin at the '+(title?title.textContent.trim():'')+' machine');
  coinbox.innerHTML='<span class="machine-coin-mech" aria-hidden="true"><span class="machine-coin-slot"></span><span class="machine-coin-price">25¢</span></span>';
  coinbox.addEventListener('click',function(event){
    event.preventDefault();event.stopPropagation();
    if(focusArcadeCard)focusArcadeCard(card);
    var sharedSlot=document.getElementById('kiosk-insert-btn');
    var before=getCoins();
    if(sharedSlot)sharedSlot.click();
    if(getCoins()>before){
      coinbox.classList.remove('coin-inserting');
      void coinbox.offsetWidth;
      coinbox.classList.add('coin-inserting');
      window.setTimeout(function(){coinbox.classList.remove('coin-inserting');},300);
    } else coinbox.classList.remove('coin-inserting');
  });
  card.appendChild(coinbox);
});
updateCardDimming();
updateBestReadouts();
var cabinetDeparture = window.blipCabinetReturn;
if (cabinetDeparture && /^data:image\/png;base64,/.test(cabinetDeparture.frame || '')) {
  document.querySelector('.jukebox-game-screen').style.backgroundImage = 'url(' + JSON.stringify(cabinetDeparture.frame) + ')';
}
function rollOutArcade() {
  document.documentElement.removeAttribute('data-cabinet-arranging');
  if (!cabinetDeparture) return;
  var selector = document.getElementById('jukebox-front');
  selector.inert = true;
  document.body.classList.add('cabinet-return');
  document.documentElement.removeAttribute('data-cabinet-return');
  var reduced = matchMedia('(prefers-reduced-motion:reduce)').matches;
  var drive = reduced ? null : blipCardDrive(1100);
  var began = performance.now(), motionFrame, finished = false, fallback;
  function move(now) {
    if (drive) drive.update(Math.min(1, (now - began) / 1100));
    if (!finished) motionFrame = requestAnimationFrame(move);
  }
  function finish(event) {
    if (event && (event.target !== selector || event.animationName !== 'arcade-return')) return;
    if (finished) return;
    finished = true;
    clearTimeout(fallback);
    cancelAnimationFrame(motionFrame);
    if (drive) drive.stop();
    selector.removeEventListener('animationend', finish);
    document.body.classList.remove('cabinet-return');
    document.querySelector('.jukebox-game-screen').style.backgroundImage = 'none';
    selector.inert = false;
    cabinetDeparture = null;
    delete window.blipCabinetReturn;
    playArcadeDock();
    var selected = document.querySelector('.card-focused');
    if (selected) selected.focus({preventScroll:true});
    if (pendingCard) { var card = pendingCard; pendingCard = null; attemptStart(card); }
  }
  selector.addEventListener('animationend', finish);
  motionFrame = requestAnimationFrame(move);
  fallback = setTimeout(function () { finish(); }, reduced ? 50 : 1400);
}
function gameCardUrl(card) {return card.getAttribute('data-game-url')||'';}
function attemptStart(card) {
  if (!card || cardInFlight) return;
  if (document.body.classList.contains('cabinet-return')) { pendingCard=card; return; }
  if (!card.classList.contains('card')) return;
  var machineSlug=(gameCardUrl(card)||'').split('/')[0];
  if (!machineSlug) return;
  // Start on an empty machine pays for itself: the coin drops through this door, then the game opens.
  var paying=getCoins()<=0;
  if (paying) {
    var door=card.querySelector('.machine-coinbox');
    if (door) door.click();
    if (getCoins()<=0) return;
  }
  cardInFlight=true;
  if (paying) { window.setTimeout(function(){openMachine(card,machineSlug);},420); return; }
  openMachine(card,machineSlug);
}
async function openMachine(card,machineSlug) {
  try {
    sessionStorage.setItem('blip-last-game',machineSlug);
  } catch(e) {}
  if (matchMedia('(prefers-reduced-motion:reduce)').matches) { window.location.href=gameCardUrl(card); return; }
  // Freeze the frame actually on the CRT, rather than jumping back to a different still.
  var shot=card.querySelector('.card-shot'),art=machineSlug+'/screenshot.png';
  var strip=card.querySelector('.card-loop-strip'),loop=card.querySelector('.card-loop-frame');
  if(card.hasAttribute('data-loop-ready')&&strip&&strip.naturalWidth){
    try {
      var frozen=document.createElement('canvas');frozen.width=strip.naturalWidth;frozen.height=strip.naturalHeight/12;
      var index=Math.max(0,Math.min(11,Math.round(parseFloat(getComputedStyle(loop).backgroundPositionY)*11/100)));
      frozen.getContext('2d').drawImage(strip,0,index*frozen.height,frozen.width,frozen.height,0,0,frozen.width,frozen.height);
      art=frozen.toDataURL('image/png');
    } catch(e) {}
  }
  if(shot&&shot.getAttribute('src')!==art){
    shot.dataset.still=shot.getAttribute('src');shot.src=art;
    try {await shot.decode();} catch(e) {}
  }
  card.classList.add('card-launching');
  var nativeTransition=blipNativePageTransitions();
  try { sessionStorage.setItem('blip-cabinet-launch',JSON.stringify({slug:machineSlug,at:Date.now(),art:new URL(art,location.href).href,native:nativeTransition})); } catch(e) {}
  // The player walks up to the machine until its picture is where the game page shows it, then the page takes
  // over: the same machine, near (a cross-document transition's crossfade, or straight on without one).
  // The machine's monitor onto the game page's.
  prerender(gameCardUrl(card));
  // Where the game page's canvas is known, the walk ends with the cabinet's picture on its picture; else monitor on monitor.
  var game=blipGameFromPath('/'+gameCardUrl(card)),machine=gameMachine(game&&game.shape),shotEl=card.querySelector('.card-shot'),aspect=shotEl&&shotEl.naturalWidth?shotEl.naturalWidth/shotEl.naturalHeight:0;
  var walk=machine.box&&aspect?[pictureBox(machine.box,aspect),function(c){return cardPicture(c,aspect);}]:[machine.monitor,cardMonitor];
  arcadeWalk(card,walk[0],walk[1],WALK_MS,false).then(function(){window.location.href=gameCardUrl(card);});
}
function pictureBox(box,a){var r=containIn({left:box.x,top:box.y,width:box.w,height:box.h},a);return {x:r.left,y:r.top,w:r.width,h:r.height};}
// 1.8 s: at 1.4 the middle of the walk read as a rush on a phone.
var WALK_MS=1800;
window.addEventListener('pageswap',function(event){
  if(!event.viewTransition)return;
  if(!document.querySelector('#game-grid .card-launching'))event.viewTransition.skipTransition();
});
// Back from a game: the machine's screen holds the game's last frame, and the player walks back from it into the
// aisle while the pages cross-fade.
window.addEventListener('pagereveal',function(event){
  var back=window.blipMachineReturn;window.blipMachineReturn=null;
  if(!event.viewTransition){document.documentElement.removeAttribute('data-machine-return');return;}
  var card=back&&document.querySelector('#game-grid .card[data-game-url^="'+back.slug+'/"]');
  if(!card){document.documentElement.removeAttribute('data-machine-return');event.viewTransition.skipTransition();return;}
  card.classList.add('card-launching');
  // Stand where the game page's screen was, in front of the machine, then walk back from it into the aisle.
  // Picture on picture where the game page sent its canvas (and the frame drawn on it), else monitor on monitor.
  var frameAspect=back.picture&&back.picture.w/back.picture.h,walked=Promise.resolve();
  if(typeof arcadeWalk==='function'&&(back.picture||back.screen))
    walked=arcadeWalk(card,back.picture||back.screen,back.picture?function(c){return cardPicture(c,frameAspect);}:cardMonitor,WALK_MS,true);
  var shot=card.querySelector('.card-shot');
  if(shot&&/^data:image\/png;base64,/.test(back.frame||'')){shot.dataset.still=shot.getAttribute('src');shot.src=back.frame;}
  var faded=event.viewTransition.finished.catch(function(){});
  faded.then(function(){document.documentElement.removeAttribute('data-machine-return');});
  // The screen keeps the game's frame until the walk is over: switching mid-walk was the one jump on the way back.
  Promise.all([faded,walked]).then(function(){
    card.classList.remove('card-launching');
    if(shot&&shot.dataset.still){shot.src=shot.dataset.still;delete shot.dataset.still;}
  });
});
// The game page made ready while the player walks up to it, so it is there when they arrive (where the browser
// can: speculation rules).
function prerender(url) {
  if(!(HTMLScriptElement.supports&&HTMLScriptElement.supports('speculationrules')))return;
  var rules=document.createElement('script');rules.type='speculationrules';
  rules.textContent=JSON.stringify({prerender:[{source:'list',urls:[new URL(url,location.href).href]}]});
  document.head.appendChild(rules);
}
// The game page's machine at this window size: its monitor and deck, as it last measured itself here (game.js,
// blip-screen-box), or else as it lays itself out on a computer: the deck as deep as it last was (162 at first)
// along the bottom, the marquee bar's 78 above, and between them the monitor: on a computer in the cabinet's shape, at
// most 960; on a phone the width less 16 each side.
function gameMachine(shape) {
  var saved=null;
  try { saved=JSON.parse(localStorage.getItem('blip-screen-box')||'null'); } catch(e) {}
  var phone=blipPhone(),tall=innerWidth/(shape||.885); // (on a phone a deck is as deep as its game's picture leaves)
  if(saved&&!phone&&saved.w===innerWidth&&saved.h===innerHeight&&saved.monitor&&saved.panel)
    return {monitor:{x:saved.monitor[0],y:saved.monitor[1],w:saved.monitor[2],h:saved.monitor[3]},panel:{x:saved.panel[0],y:saved.panel[1],w:saved.panel[2],h:saved.panel[3]},
      box:saved.box&&{x:saved.box[0],y:saved.box[1],w:saved.box[2],h:saved.box[3]}};
  // A deck depth that could not be the page's (a stale record) is not taken.
  var wide=innerWidth>=1017,deck=phone?Math.max(134,Math.min(innerHeight-60-tall,innerWidth*.56)): // (--blip-deck-cap in blip.css, 3.2 of it)
    saved&&saved.deck>=100&&saved.deck<=innerHeight*.4?saved.deck:162;
  var top=phone?60:78,h=innerHeight-top-deck,w=wide?blipCabinetWidth(h):innerWidth-(phone?0:32),x=(innerWidth-w)/2;
  return {monitor:{x:x,y:top,w:w,h:h},panel:{x:x,y:top+h,w:w,h:deck}};
}
// A cabinet's monitor where it is drawn now: what the walks in and back measure.
function cardMonitor(card) {return card.querySelector('.card-shot-wrap').getBoundingClientRect();}
// The picture on a cabinet's screen where it is drawn now: its image (of aspect a, or its own) contained in the tube.
// The walks end with it over the game page's picture, so the cross-fade lays one picture on the same picture.
function cardPicture(card,a) {
  var shot=card.querySelector('.card-shot'),r=(card.querySelector('.game-rom')||card.querySelector('.card-shot-wrap')).getBoundingClientRect();
  return containIn(r,a||(shot&&shot.naturalWidth?shot.naturalWidth/shot.naturalHeight:r.width/r.height));
}
function containIn(r,a) {var w=Math.min(r.width,r.height*a),h=w/a;return {left:r.left+(r.width-w)/2,top:r.top+(r.height-h)/2,width:w,height:h};}
// Back from a game through the browser's page cache: stand back from the machine.
window.addEventListener('pageshow',function(event){
  updateBestReadouts();
  if(!event.persisted)return;
  if(typeof arcadeStepBack==='function')arcadeStepBack();
  if(typeof arcadeWalkOut==='function')arcadeWalkOut();
  document.querySelectorAll('#game-grid .card-launching').forEach(function(card){
    card.classList.remove('card-launching');
    var shot=card.querySelector('.card-shot');
    if(shot&&shot.dataset.still){shot.src=shot.dataset.still;delete shot.dataset.still;}
  });
  cardInFlight=false;
});

var selectorPlane=document.getElementById('jukebox-front');
// The instructions printed on each bezel step down a whole pixel at a time until they fit; the pixel font blurs between.
var cardFitKey='';
function fitCardText() {
  var notes=document.querySelectorAll('#game-grid .machine-instructions');
  if(!notes.length||!notes[0].clientWidth)return;
  var key=document.fonts&&document.fonts.status;
  if(key===cardFitKey)return;
  cardFitKey=key;
  notes.forEach(function(note){
    note.style.fontSize='';
    for(var size=parseFloat(getComputedStyle(note).fontSize);size>5&&note.scrollWidth>note.clientWidth;size--)note.style.fontSize=(size-1)+'px';
  });
}
if(document.fonts&&document.fonts.ready)document.fonts.ready.then(function(){cardFitKey='';fitCardText();});
// The room drops back in from above when a game returns to it (arcade-return), by its own height.
function fitRoom(){
  fitCardText();
  var bezel=document.getElementById('screen-bezel');
  bezel.style.setProperty('--arcade-travel',(selectorPlane.offsetHeight+30)+'px');
}
new ResizeObserver(fitRoom).observe(selectorPlane);
window.addEventListener('resize',fitRoom);
fitRoom();

/* Light up the card of the game you're currently in (last started). */
(function () {
  try {
    var last = sessionStorage.getItem('blip-last-game');
    if (!last) return;
    var el = document.querySelector('.card[data-game-url^="' + last + '/"]');
    if (el) el.classList.add('card-active');
  } catch (e) {}
}());


// ---- Card navigation: keyboard arrows + joystick/gamepad ----
(function () {
  var cards = Array.prototype.slice.call(document.querySelectorAll('#game-grid .card'));
  if (!cards.length) return;
  // Start the selection on the game you're currently in (last started),
  // so the first arrow press steps away from there; else at today's game, until it is won.
  var lastGame = null;
  try { lastGame = sessionStorage.getItem('blip-last-game'); } catch (e) {}
  if (!lastGame && !blipToday().won) lastGame = blipToday().slug;
  var activeIdx = lastGame ? cards.findIndex(function (c) {
    return (gameCardUrl(c) || '').indexOf(lastGame + '/') === 0;
  }) : -1;
  var idx = activeIdx >= 0 ? activeIdx : 0;
  var navActive = true;
  var walkQueue=[],walking=false;
  var grid=document.getElementById('game-grid');
  // Reduced motion keeps whole-machine steps (move, walkNext); otherwise the aisle walks (BlipAisle).
  var stepWalk=matchMedia('(prefers-reduced-motion:reduce)');
  var aisle=BlipAisle.create(cards.length,idx),aisleFrame=0,aisleLast=0,aisleRoomNow=null;
  var held={},walked=0,stride=0,pendingStart=false;
  // Stepped up to the faced machine: lean 0 standing in the aisle, 1 at the machine.
  // leanP is the step's progress, eased into lean (smoothstep over LEAN_S): an exponential set off at full speed.
  var steppedUp=false,lean=0,leanP=0,LEAN_Z=150,LEAN_LIFT=60,LEAN_S=.45;
  // #game-grid's eye, 1100px in front of the room (arcade.css perspective), and the wall 215 behind the machines'
  // fronts (room.js WALL).
  var EYE=1100,WALL_BACK=-BlipRoom.WALL;
  // How far the walk has gone, in machines. The aisle's own position wraps round the loop when it settles;
  // this keeps counting (tests and captures read it).
  var roomTravel=aisle.pos,roomFrom=aisle.pos;
  // The wall and the floor (arcade.css .room-wall, .room-floor) slide past with the machines as the walk goes.
  var roomWall=document.createElement('div'),roomFloor=document.createElement('div');
  roomWall.className='room-wall';roomFloor.className='room-floor';
  roomWall.setAttribute('aria-hidden','true');roomFloor.setAttribute('aria-hidden','true');
  grid.insertBefore(roomFloor,grid.firstChild);grid.insertBefore(roomWall,roomFloor);
  // Each cabinet is the game page's machine seen from farther: where that page's monitor has the cabinet's shape
  // (267 x 219, at 16.5, 84 on its 300 wide front), its deck is the page's deck, as wide and deep and where it is
  // under the monitor, scaled as the monitor is; the deck's page is laid out at the game page's size and cropped to it.
  function fitDecks(){
    var machine=gameMachine(),style=grid.style;
    var names=['--deck-x','--deck-y','--deck-w','--deck-height','--deck-page-w','--deck-page-h','--deck-shift','--deck-shift-x','--deck-scale','--deck-squeeze',
      '--monitor-ring','--monitor-radius','--rom-inset','--rom-radius','--rom-ring'];
    if(Math.abs(machine.monitor.w/machine.monitor.h-BLIP_MONITOR_ASPECT)>.02){names.forEach(function(n){style.removeProperty(n);});grid.removeAttribute('data-fitted');return;}
    grid.setAttribute('data-fitted','');
    var m=machine.monitor,p=machine.panel,k=267/m.w;
    // With its housing, which stands 8 out each side and 10 above the deck (blip.css .deck-housing).
    var sx=8,sy=10;
    style.setProperty('--deck-x',(16.5+(p.x-sx-m.x)*k).toFixed(2)+'px');
    style.setProperty('--deck-y',(84+(p.y-sy-m.y)*k).toFixed(2)+'px');
    style.setProperty('--deck-w',((p.w+2*sx)*k).toFixed(2)+'px');
    style.setProperty('--deck-height',((p.h+sy)*k).toFixed(2)+'px');
    // The deck's page is the game page's whole window (its dials are sized by it), its deck as wide as the game
    // page's machine (deckWidth), cropped to the deck.
    style.setProperty('--deck-page-w',innerWidth+'px');
    style.setProperty('--deck-page-h',innerHeight+'px');
    style.setProperty('--deck-shift',(p.h+sy-innerHeight)+'px');
    style.setProperty('--deck-shift-x',(sx-p.x)+'px');
    style.setProperty('--deck-scale',k.toFixed(4));
    style.setProperty('--deck-squeeze','1');
    deckWidth=p.w;
    document.querySelectorAll('.machine-deck iframe').forEach(sizeDeck);
    // The monitor's frame and tube in the game page's pixels (blip.css --machine-monitor-ring, game.js's 15px inset,
    // the glass's 16/20 corners and 3px edge), scaled as the monitor is.
    var px=function(n){return (n*k).toFixed(2)+'px';};
    style.setProperty('--monitor-ring','inset 0 0 0 '+px(4)+' #000,inset 0 0 0 '+px(6)+' color-mix(in srgb,var(--trim) 70%,#fff),inset 0 0 0 '+px(8)+' #050507,0 4px 10px #000c');
    style.setProperty('--monitor-radius',px(6));
    style.setProperty('--rom-inset',px(15));
    style.setProperty('--rom-radius',px(16)+' / '+px(20));
    style.setProperty('--rom-ring','0 0 0 '+px(3)+' #000');
  }
  var deckWidth=0;
  function sizeDeck(frame){
    try{var root=frame.contentDocument&&frame.contentDocument.documentElement;if(!root)return;
      if(deckWidth)root.style.setProperty('--cabinet-width',deckWidth+'px');else root.style.removeProperty('--cabinet-width');}catch(e){}
  }
  grid.addEventListener('load',function(e){if(e.target.tagName==='IFRAME')sizeDeck(e.target);},true);
  fitDecks();
  window.addEventListener('resize',fitDecks);
  // A few things in the room (web/room.js), each standing in the gap to a machine's right, in its 3D space.
  // Neon hangs over a few of the machines.
  var THINGS={rally:'plant',raider:'change',meteors:'shield',serpent:'sword',kubo:'gumballs'};
  var SIGNS={rally:'arcade',defender:'rocket',coast:'palm'};
  cards.forEach(function(c){
    var slug=c.getAttribute('data-machine');
    if(THINGS[slug])BlipRoom.build(document,c,THINGS[slug]);
    if(SIGNS[slug])BlipRoom.hang(document,c,SIGNS[slug]);
  });
  // Each machine's shadow on the wall behind it (arcade.css).
  function shadow(c){
    ['card-backlight','card-floorshadow'].forEach(function(name){
      var el=document.createElement('span');el.className=name;el.setAttribute('aria-hidden','true');c.appendChild(el);
    });
  }
  // Living screens: a machine within two plays a few seconds of its game (tools/make_attract_strips.mjs, 12 frames),
  // farther ones show their still.
  var LOOP_NEAR=2;
  var screens=cards.map(function(c){
    var rom=c.querySelector('.game-rom');
    if(!rom)return null;
    var box=document.createElement('span'),frame=document.createElement('span'),picture=document.createElement('picture'),source=document.createElement('source'),strip=document.createElement('img');
    box.className='card-loop';box.setAttribute('aria-hidden','true');frame.className='card-loop-frame';
    picture.className='card-loop-picture';source.type='image/webp';
    strip.className='card-loop-strip';strip.alt='';strip.decoding='async';
    var fallbackUsed=false;
    function fallbackLoop(){
      if(fallbackUsed)return;
      fallbackUsed=true;
      if(source.parentNode)source.remove();
    }
    // Brawler fills its CRT; the other cabinets preserve their stills' aspect ratio.
    function showLoop(){
      var shape=strip.naturalWidth/(strip.naturalHeight/12),glass=rom.clientWidth/Math.max(1,rom.clientHeight);
      if(c.dataset.machine==='brawler') { frame.style.width='100%'; frame.style.height='100%'; }
      else {
        frame.style.width=(shape<glass?100*shape/glass:100).toFixed(2)+'%';
        frame.style.height=(shape<glass?100:100*glass/shape).toFixed(2)+'%';
      }
      frame.style.backgroundImage='url('+JSON.stringify(strip.currentSrc||strip.src)+')';
      c.setAttribute('data-loop-ready','');
    }
    strip.addEventListener('load',function(){
      if(strip.decode)strip.decode().then(showLoop,fallbackLoop);
      else showLoop();
    });
    strip.addEventListener('error',fallbackLoop);
    picture.appendChild(source);picture.appendChild(strip);frame.appendChild(picture);box.appendChild(frame);
    var still=rom.querySelector('.card-shot');
    rom.insertBefore(box,still?still.nextSibling:rom.firstChild);
    shadow(c);
    var slug=(c.getAttribute('data-game-url')||'').split('/')[0];
    return {strip:strip,source:source,near:false,src:slug+'/attract.webp',fallback:slug+'/attract.png'};
  });
  // Room between the machines for two players at each.
  function aisleSpacing(room) {
    return 300*room.scale*1.6;
  }
  // The cabinet's scale for the room. Short and wide (a phone on its side): the player stands close, cut off below Start.
  function aisleRoom() {
    var track=document.getElementById('game-grid'),w=track.clientWidth,h=track.clientHeight;
    var close=w>h*1.4&&h<520;
    track.toggleAttribute('data-close',close);
    // Start sits 459 authored pixels down, with a minimum 30.4px touch target.
    var closeScale=Math.min(h*.95/510,(h*.97-32)/459);
    var scale=Math.max(.3,Math.min(close?closeScale:h*.78/660,(w-56)/300));
    // The wall stands 215px behind the machines' fronts (a cabinet is 200 deep), seen through #game-grid's
    // perspective, 1100px from 38% of its height: --room-floor-y is where the floor meets it.
    var feet=close?h*.03+660*scale:h*.97,origin=h*.38,rate=EYE/(EYE+WALL_BACK*scale);
    var floorY=Math.round(origin+(feet-origin)*rate)+'px';
    if(track.style.getPropertyValue('--room-floor-y')!==floorY)track.style.setProperty('--room-floor-y',floorY);
    return {width:w,scale:scale,rate:rate,feet:feet,eye:origin,height:h};
  }
  // The wall moves at its depth's rate, modulo its patterns' 288px repeat (the width it stands out past the room's
  // right side). The floor lies flat in the room, from the wall to FLOOR_FRONT in front of the machines (far enough
  // to pass under the room's bottom edge), so the perspective draws its boards going away; it moves with the machines.
  var FLOOR_FRONT=250,lastWallTf='',lastFloorTf='';
  // Where the player has walked to from where they stand in the aisle: toward a machine's screen and back (walkTo).
  var cam={x:0,y:0,z:0};
  // While the eye walks in, what it has left behind is not drawn: machines two or more along once it is under way,
  // the neighbours' decks once half-way (each costs a frame at this pace; all are out of view by then).
  function walkHides(distance){return walking&&distance>=1.5&&cam.z>150;}
  function camera(){return 'translate3d('+cam.x.toFixed(1)+'px,'+cam.y.toFixed(1)+'px,'+cam.z.toFixed(1)+'px)';}
  // cam3d: this frame's camera() (poseCards).
  function slideRoom(room,cam3d,spacing) {
    var walked=roomTravel*spacing,back=Math.round(WALL_BACK*room.scale);
    // The wall stands back: the player's steps toward it bring it nearer by less (an element at z = 0 moved t toward
    // the eye looks as near as one at -W moved t (EYE + W) / EYE).
    var far=EYE/(EYE+back);
    var wallTf='translate3d('+(cam.x*far).toFixed(1)+'px,'+(cam.y*far).toFixed(1)+'px,'+(cam.z*far).toFixed(1)+'px) translateX('+(-(((walked*room.rate)%288+288)%288)).toFixed(1)+'px)';
    if(wallTf!==lastWallTf){lastWallTf=wallTf;roomWall.style.transform=wallTf;}
    if(roomFloor.depth!==back){roomFloor.depth=back;roomFloor.style.height=(FLOOR_FRONT+back)+'px';}
    // Where the machines' feet are: the bottom of the room, or below it close up.
    var under=(room.height-room.feet).toFixed(1)+'px';
    if(roomFloor.style.bottom!==under)roomFloor.style.bottom=under;
    var floorTf=cam3d+' translateX('+(-((walked%288+288)%288)).toFixed(1)+'px) translateZ('+FLOOR_FRONT+'px) rotateX(90deg)';
    if(floorTf!==lastFloorTf){lastFloorTf=floorTf;roomFloor.style.transform=floorTf;}
  }
  function aisleOffset(index) {
    return BlipAisle.offset(index,aisle.pos,cards.length);
  }
  // Every machine stands where the walk has got to. Transform and visibility only: this runs every frame.
  function poseCards(room,bob) {
    var closer=lean*LEAN_Z,lift=-lean*LEAN_LIFT*room.scale,cam3d=camera();
    var spacing=aisleSpacing(room),yStr=((bob||0)+lift).toFixed(2),zStr=closer.toFixed(1),scaleStr=room.scale.toFixed(4);
    cards.forEach(function(c,i){
      var offset=aisleOffset(i),distance=Math.abs(offset);
      // Past three and a half machines a cabinet is out of sight, and crosses to the aisle's other end unseen.
      var away=distance>3.5||walkHides(distance);
      if(!away||c.aisleAway===undefined){
        var tf=cam3d+' translateX(calc(-50% + '+(offset*spacing).toFixed(1)+'px)) translateY('+yStr+'px) translateZ('+zStr+'px) scale('+scaleStr+')';
        if(c.lastTf!==tf){c.lastTf=tf;c.style.transform=tf;}
        var z=String(30-Math.min(Math.round(distance*2),25));
        if(c.style.zIndex!==z)c.style.zIndex=z;
      }
      if(c.deckEl===undefined)c.deckEl=c.querySelector('.machine-deck');
      var deck=c.deckEl;
      if(deck){var hideDeck=walking&&distance>=.5&&cam.z>300;if(deck.walkHidden!==hideDeck){deck.walkHidden=hideDeck;deck.style.visibility=hideDeck?'hidden':'';}}
      if(c.aisleAway!==away){c.aisleAway=away;c.style.visibility=away?'hidden':'';}
      var screen=screens[i];
      if(!screen)return;
      var near=distance<=LOOP_NEAR;
      if(screen.near!==near){
        screen.near=near;
        if(near&&!screen.strip.getAttribute('src')){
          screen.source.srcset=screen.src;
          screen.strip.src=screen.fallback;
        }
        c.toggleAttribute('data-loop',near);
      }
    });
    roomTravel+=BlipAisle.offset(aisle.pos,roomFrom,cards.length);roomFrom=aisle.pos;
    grid.dataset.aislePos=(((aisle.pos%cards.length)+cards.length)%cards.length).toFixed(2);
    grid.dataset.roomTravel=roomTravel.toFixed(3);
    slideRoom(room,cam3d,spacing);
    blipArcadeSound.place(aisle.pos);
  }
  function highlight(force) {
    if (cardInFlight&&!force) return;
    grid.scrollLeft=0;
    var cardHadFocus=cards.indexOf(document.activeElement)>=0,room=aisleRoomNow=aisleRoom();
    cards.forEach(function (c, i) {
      c.tabIndex = i === idx ? 0 : -1;
      c.classList.toggle('card-focused', navActive && i === idx);
      if(c.classList.contains('card'))c.classList.toggle('card-ready',getCoins()>0&&navActive&&i===idx);
      c.querySelectorAll('.machine-start,.machine-coinbox').forEach(function(button){button.tabIndex=i===idx?0:-1;});
      // Once you're navigating, the focus glow is the only glow —
      // hand it over from the "last played" card.
      if (navActive) c.classList.remove('card-active');
      if(!c.classList.contains('card'))return;
      var offset=Math.round(aisleOffset(i));
      c.dataset.aisleOffset=String(offset);
      c.style.setProperty('--arc-scale',room.scale.toFixed(3));
    });
    if(!aisleFrame)poseCards(room);
    if(cardHadFocus)cards[idx].focus({preventScroll:true});
    fitRoom();
  }
  window.addEventListener('resize',function(){highlight(true);});
  focusArcadeCard=function(card){var selected=cards.indexOf(card);if(selected<0)return;walkTo(selected);};
  blipArcadeSound.enable(cards.map(function(c){return (c.getAttribute('data-game-url')||'').split('/')[0];}),aisle.pos);
  highlight();
  cards[idx].focus({preventScroll:true});

  function canWalk() {
    return !(cardInFlight||document.body.classList.contains('cabinet-return'));
  }
  // Who is holding the aisle (a key, the deck's stick, a gamepad) and which way; the latest press leads.
  function hold(source,dir) {
    if(dir)queuedUps=0;
    if(dir)held[source]={dir:dir,at:performance.now()};
    else delete held[source];
    if(dir)wakeAisle();
  }
  function heldNow() {
    var lead=null;
    for(var source in held)if(!lead||held[source].at>lead.at)lead=held[source];
    if(!lead||!canWalk())return {dir:0,heldFor:0,speed:1};
    return {dir:lead.dir,heldFor:(performance.now()-lead.at)/1000,speed:lead===held.pad?padSpeed():1};
  }
  // A gamepad's stick sets the pace: just past its dead zone a stroll, pushed right over a brisk walk.
  function padSpeed() {
    var pads=navigator.getGamepads?navigator.getGamepads():[];
    for(var i=0;i<pads.length;i++){
      var pad=pads[i];if(!pad||!pad.connected)continue;
      var x=Math.abs(pad.axes[0]||0);
      return x>.25?.3+(Math.min(x,1)-.25)/.75*1.2:1;
    }
    return 1;
  }
  function wakeAisle() {
    if(aisleFrame)return;
    aisleRoomNow=aisleRoomNow||aisleRoom();
    aisleLast=0;
    if(aisle.settled)walked=.45;
    grid.setAttribute('data-aisle-moving','');
    aisleFrame=requestAnimationFrame(aisleTick);
  }
  function aisleTick(now) {
    aisleFrame=0;
    var dt=aisleLast?(now-aisleLast)/1000:1/60,before=aisle.pos;
    aisleLast=now;
    BlipAisle.step(aisle,heldNow(),dt);
    // A footstep every half machine walked, the view dipping a little on each.
    var moved=Math.abs(aisle.pos-before);
    if(moved<1){
      walked+=moved;stride+=moved;
      while(walked>=.5){walked-=.5;playMachineStep(Math.sign(aisle.pos-before)||1,1);}
    }
    var bob=-2.5*Math.min(1,Math.abs(aisle.v))*Math.abs(Math.sin(stride*2*Math.PI));
    var leanTo=steppedUp?1:0;
    leanP=leanTo>leanP?Math.min(leanTo,leanP+dt/LEAN_S):Math.max(leanTo,leanP-dt/LEAN_S);
    lean=leanP*leanP*(3-2*leanP);
    poseCards(aisleRoomNow,bob);
    if(aisle.settled&&!aisle.drag&&!heldNow().dir&&lean===leanTo){arriveAisle();return;}
    aisleFrame=requestAnimationFrame(aisleTick);
  }
  function arriveAisle() {
    grid.removeAttribute('data-aisle-moving');
    stride=0;
    idx=BlipAisle.index(aisle.pos,cards.length);
    navActive=true;
    highlight();
    if(pendingStart){pendingStart=false;activate();}
  }
  // One machine along the aisle: a tap, an arrow button, a short swipe.
  function step(dir) {
    if(!canWalk())return;
    stepBack();
    if(stepWalk.matches){move(dir);return;}
    pendingStart=false;
    BlipAisle.press(aisle,dir);
    wakeAisle();
  }
  function walkTo(index) {
    if(!canWalk())return;
    stepBack();
    if(stepWalk.matches){idx=index;aisle=BlipAisle.create(cards.length,idx);navActive=true;highlight(true);return;}
    var base=aisle.target!=null?aisle.target:Math.round(aisle.pos);
    aisle.target=base+Math.round(BlipAisle.offset(index,base,cards.length));
    if(aisle.lead==null)aisle.lead=aisle.pos;
    aisle.settled=false;
    wakeAisle();
  }

  function move(delta) {
    if (!canWalk()) return;
    stepBack();
    if(walkQueue.length<cards.length*2)walkQueue.push(delta<0?-1:1);
    if(!walking)walkNext();
  }
  function walkNext() {
    if(cardInFlight) {
      walkQueue.length=0;walking=false;return;
    }
    if(!walkQueue.length){walking=false;return;}
    walking=true;
    var delta=walkQueue.shift();
    navActive = true;
    var previous=idx;
    idx = (idx + delta + cards.length) % cards.length;
    aisle=BlipAisle.create(cards.length,idx);
    if(idx!==previous) {
      highlight();
      playMachineStep(delta);
    }
    window.setTimeout(walkNext,2240);
  }

  // Up steps up to the machine faced: the view leans in, its controls light and the room quietens. Up again
  // plays it; Down, or walking on, steps back.
  // Pressed while the aisle is still settling or the room still arriving back from a game, Up waits for it rather
  // than being lost: two presses always step up and play.
  var queuedUps=0,upTimer=0;
  function stepUp() {
    if(cardInFlight)return;
    if(!canWalk()||!aisle.settled){queuedUps=Math.min(2,queuedUps+1);if(!upTimer)upTimer=setTimeout(retryUp,100);return;}
    if(steppedUp){activate();return;}
    setStepped(true);
  }
  function retryUp() {
    upTimer=0;
    if(!queuedUps||cardInFlight)return;
    if(!canWalk()||!aisle.settled){upTimer=setTimeout(retryUp,100);return;}
    var n=queuedUps;queuedUps=0;
    while(n--)stepUp();
  }
  function stepBack() {
    if(steppedUp)setStepped(false);
  }
  arcadeStepBack=stepBack;
  // Walking up to a machine (or back from it): the eye moves through the room, so the machine, its neighbours, the
  // floor and the wall each grow as near things do, with a step's dip of the head. The walk ends where the machine's
  // screen covers the box 'to' (the game page's screen): #game-grid's eye is EYE out, level with 50% 38% of it,
  // so a screen D away drawn w wide is drawn k w wide at D / k, and a point moves out from that level point as it nears.
  // pick(card): the box on the machine that is to cover 'to', measured where the eye is now.
  function walkTarget(card,to,pick){
    var glass=pick(card),box=grid.getBoundingClientRect();
    var ox=box.left+box.width*.5,oy=box.top+box.height*.38,k=to.w/glass.width;
    var near=EYE-(lean*LEAN_Z+cam.z),nearer=near/k;
    return {x:cam.x+((to.x+to.w/2-ox)*nearer-(glass.left+glass.width/2-ox)*near)/EYE,
      y:cam.y+((to.y+to.h/2-oy)*nearer-(glass.top+glass.height/2-oy)*near)/EYE,
      z:Math.min(cam.z+near-nearer,880)};
  }
  // back: start at the machine and walk away from it. Resolves when the walk ends.
  arcadeWalk=function(card,to,pick,ms,back){
    var end=walkTarget(card,to,pick),start={x:cam.x,y:cam.y,z:cam.z};
    walkMarqueeFor(card);
    // Back: stand at the machine while the game page fades (blip.css, 900 ms), then walk.
    return back?walkCam(end,start,ms,true,350):walkCam(start,end,ms,false,0);
  };
  // Nearing the machine, the controls printed on its bezel fade (the game page has none) and the top bar takes its
  // marquee, title and all: set up once a walk (walkMarqueeFor), then only the two opacities change frame by frame.
  var walkWords=null,walkMarquee=null;
  function walkMarqueeFor(card){
    if(!walkMarquee){
      walkMarquee=document.createElement('div');walkMarquee.className='walk-marquee';walkMarquee.setAttribute('aria-hidden','true');
      walkMarquee.appendChild(document.createElement('b'));
      (document.querySelector('.top-marquee-bar')||document.body).appendChild(walkMarquee);
    }
    walkWords=card.querySelector('.machine-instructions');
    var name=(card.querySelector('.machine-marquee-name')||{}).textContent||'',words=walkMarquee.firstChild;
    words.textContent=name;
    placeWalkName(words,name);
    ['background','--marquee-row'].forEach(function(p){walkMarquee.style.setProperty(p,getComputedStyle(card).getPropertyValue(p==='background'?'--machine-marquee':p));});
  }
  // The name as large and where the game page draws it (cabinet.js fitName remembers it), so the hand-over keeps its
  // size. Before that page has been seen at this width: a phone's name fits between the home switch and the game
  // page's ? button (its left edge 64px from the right), in whole pixels, 16px at most, centred on the 60px fascia; wider screens centre it at 20px.
  function placeWalkName(words,name){
    words.removeAttribute('style');
    var bar=walkMarquee.getBoundingClientRect(),fit=null;
    try{fit=JSON.parse(sessionStorage.getItem('blip-marquee-fit')||'{}')[name];}catch(e){}
    if(!(fit&&fit.w===innerWidth)){
      // A phone on its side has no name on the game page's bar (blip.css).
      if(matchMedia('(pointer:coarse) and (min-width:621px) and (max-width:950px) and (max-height:520px)').matches){words.style.visibility='hidden';return;}
      var logo=document.querySelector('.blip-logo'),home=document.getElementById('home-switch-btn');
      if(innerWidth>520||!logo||!home)return;
      // The game page squeezes the switch 12px right of the logo and pads the name 4px past it, 4px inside each end.
      var from=logo.getBoundingClientRect().right+12+home.offsetWidth+10,to=innerWidth-70,size=16;
      words.style.fontSize=size+'px';
      while(size>7&&words.scrollWidth>to-from-4){size--;words.style.fontSize=size+'px';}
      fit={x:from+(to-from-words.scrollWidth)/2,y:bar.bottom-30-size/2,size:size,hidden:words.scrollWidth>to-from-3};
    }
    words.classList.toggle('walk-name-small',fit.size<14);
    words.style.cssText='position:absolute;left:'+(fit.x-bar.left)+'px;top:'+(fit.y-bar.top)+'px;font-size:'+fit.size+'px;line-height:1'+(fit.hidden?';visibility:hidden':'');
  }
  function nearing(near){
    if(!walkMarquee)return;
    if(walkWords){if(near)walkWords.style.opacity=(1-near).toFixed(3);else walkWords.removeAttribute('style');}
    walkMarquee.style.opacity=near.toFixed(3);
  }
  // Back to where the player stood in the aisle, from wherever the eye is (a page restored from the cache).
  arcadeWalkOut=function(){return walkCam({x:cam.x,y:cam.y,z:cam.z},{x:0,y:0,z:0},WALK_MS,true);};
  function walkCam(start,end,ms,back,hold){
    var room=aisleRoomNow||aisleRoom();
    cam=start;
    walking=true;grid.setAttribute('data-walking','');
    var nearZ=Math.max(start.z,end.z),near=function(){return nearZ?Math.max(0,Math.min(1,cam.z/nearZ)):0;};
    function arrive(){cam=end;walking=false;grid.removeAttribute('data-walking');poseCards(room);nearing(near());}
    if(stepWalk.matches||!nearZ){arrive();return Promise.resolve();}
    // A step every 260px walked, at least two; each dips the head and sounds a footstep.
    var steps=Math.max(2,Math.round(Math.abs(end.z-start.z)/260)),t0=performance.now(),heard=0;
    return new Promise(function(done){
      function frame(now){
        var t=Math.max(0,Math.min(1,(now-t0-(hold||0))/ms)),e=t*t*(3-2*t);
        // Each step lowers the head and raises it again smoothly (sin², no corner where steps meet).
        var dip=-3.5*room.scale*Math.pow(Math.sin(Math.PI*steps*e),2)*(1-Math.abs(2*t-1)*.5);
        cam={x:start.x+(end.x-start.x)*e,y:start.y+(end.y-start.y)*e+dip,z:start.z+(end.z-start.z)*e};
        poseCards(room);
        nearing(near());
        var step=Math.floor(e*steps+.5);
        if(step>heard&&step<=steps){heard=step;playMachineStep(back?-1:1,1);}
        if(t<1||now-t0<(hold||0))requestAnimationFrame(frame);
        else{arrive();done();}
      }
      poseCards(room);
      requestAnimationFrame(frame);
    });
  }
  function setStepped(on) {
    steppedUp=on;
    grid.toggleAttribute('data-stepped-up',on);
    blipArcadeSound.duck(on);
    if(stepWalk.matches){lean=leanP=on?1:0;poseCards(aisleRoomNow||aisleRoom());return;}
    wakeAisle();
  }

  function activate() {
    if(cardInFlight)return;
    if(aisleFrame){pendingStart=true;return;}
    if (!navActive) { navActive = true; highlight(); }
    attemptStart(cards[idx]);
  }

  // The aisle arrows stay beside the machine feet, clear of each coin door.
  (function () {
    var bezel=document.getElementById('screen-bezel');
    if(!bezel)return;
    var bar=document.createElement('div');
    bar.className='card-pick';bar.id='card-pick';
    bar.innerHTML='<button type="button" class="pick-arrow pick-prev" aria-label="Walk to previous machine"><i></i></button>'+
      '<button type="button" class="pick-arrow pick-next" aria-label="Walk to next machine"><i></i></button>';
    bezel.appendChild(bar);
    [['.pick-prev',-1],['.pick-next',1]].forEach(function(entry){
      bar.querySelector(entry[0]).addEventListener('click',function(){step(entry[1]);this.blur();});
    });
  }());

  // A horizontal swipe walks one or more machines down the aisle.
  var track = document.getElementById('game-grid');
  var touchStart = null, suppressClick = false, suppressClickTimer = 0;
  // The chosen machine's screen says PRESS START; pressing it does. A cabinet's parts take no pointer events, so this is by place.
  function onScreen(e) {
    var glass=cards[idx]&&cards[idx].querySelector('.card-shot-wrap'),r=glass&&glass.getBoundingClientRect();
    return !!r&&e.clientX>=r.left&&e.clientX<=r.right&&e.clientY>=r.top&&e.clientY<=r.bottom;
  }
  function selectByTouch(card) {
    if(!card || cardInFlight)return;
    var selected=cards.indexOf(card);
    if(selected<0)return;
    walkTo(selected);
  }
  function suppressPointerClick() {
    suppressClick=true;window.clearTimeout(suppressClickTimer);
    suppressClickTimer=window.setTimeout(function(){suppressClick=false;},0);
  }
  // Past this a drag counts as walking; short of it the aisle springs back to where it was.
  function swipeEnough(dx,dy) {
    return Math.abs(dx)>Math.max(38,track.clientWidth*.09) && Math.abs(dx)>Math.abs(dy)*1.2;
  }
  track.addEventListener('pointerdown', function (e) {
    if (e.button !== undefined && e.button !== 0) return;
    if(e.target.closest&&e.target.closest('.machine-coinbox,.machine-start'))return;
    touchStart = {id:e.pointerId, x:e.clientX, y:e.clientY, card:e.target.closest && e.target.closest('.card'), screen:onScreen(e), unit:track.clientWidth*.34, dragging:false};
    if(e.pointerType==='touch' && track.setPointerCapture)track.setPointerCapture(e.pointerId);
  });
  // The aisle follows the finger, a machine for each third of the screen it travels.
  track.addEventListener('pointermove', function (e) {
    var start=touchStart;
    if(!start || start.id!==e.pointerId || stepWalk.matches)return;
    var dx=e.clientX-start.x,dy=e.clientY-start.y;
    if(!start.dragging) {
      if(!canWalk() || Math.abs(dx)<=12 || Math.abs(dx)<=Math.abs(dy)*1.2)return;
      start.dragging=true;start.dx0=dx;
      pendingStart=false;
      stepBack();
      if(track.setPointerCapture)try{track.setPointerCapture(e.pointerId);}catch(err){}
      BlipAisle.dragStart(aisle,performance.now());
      start.from=aisle.pos;
      wakeAisle();
    }
    BlipAisle.dragTo(aisle,start.from-(dx-start.dx0)/start.unit,performance.now());
  });
  function endDrag(start,e) {
    var dx=e.clientX-start.x,dy=e.clientY-start.y;
    BlipAisle.dragTo(aisle,start.from-(dx-start.dx0)/start.unit,performance.now());
    BlipAisle.dragEnd(aisle,performance.now(),!swipeEnough(dx,dy));
    wakeAisle();
    suppressPointerClick();
  }
  // Walking a step at a time, a swipe moves one machine per machine-width it covered.
  function stepSwipe(start,dx,dy) {
    if(!stepWalk.matches || !swipeEnough(dx,dy))return false;
    for(var n=Math.max(1,Math.round(Math.abs(dx)/start.unit));n>0;n--)move(dx<0?1:-1);
    suppressPointerClick();
    return true;
  }
  track.addEventListener('pointerup', function (e) {
    var start=touchStart;
    touchStart=null;
    if(!start || start.id!==e.pointerId)return;
    if(start.dragging){endDrag(start,e);e.preventDefault();return;}
    if(cardInFlight)return;
    var dx=e.clientX-start.x,dy=e.clientY-start.y;
    if(stepSwipe(start,dx,dy)){e.preventDefault();return;}
    if(Math.hypot(dx,dy)>12 || e.pointerType!=='touch')return;
    // A tap on a machine's screen plays it, once that machine is the one in front.
    if(start.screen && !(start.card&&!start.card.classList.contains('card-focused')))activate();
    else selectByTouch(start.card);
    e.preventDefault();
    suppressPointerClick();
  });
  track.addEventListener('pointercancel', function(e){
    var start=touchStart;
    touchStart=null;
    if(!start || start.id!==e.pointerId)return;
    if(start.dragging){endDrag(start,e);return;}
    if(e.pointerType!=='touch' || cardInFlight)return;
    stepSwipe(start,e.clientX-start.x,e.clientY-start.y);
  });
  track.addEventListener('click',function(e){
    if(suppressClick){suppressClick=false;window.clearTimeout(suppressClickTimer);return;}
    var card=e.target.closest&&e.target.closest('.card');
    if(card&&!card.classList.contains('card-focused')){if(focusArcadeCard)focusArcadeCard(card);return;}
    if(onScreen(e))activate();
  });

  // Trackpad swipe or mouse wheel walks the aisle; small decaying momentum events after a step are absorbed.
  var wheelAcc=0,wheelDir=0,wheelLock=0,wheelMag=0,wheelReset=0;
  track.addEventListener('wheel', function (e) {
    if (e.ctrlKey || !canWalk()) return;
    var scale=e.deltaMode===1?32:e.deltaMode===2?300:1;
    var dx=e.deltaX*scale,dy=e.deltaY*scale;
    var delta=Math.abs(dx)>=Math.abs(dy)?dx:dy;
    if (!delta) return;
    e.preventDefault();
    var now=performance.now(),dir=delta>0?1:-1,mag=Math.abs(delta);
    clearTimeout(wheelReset);
    wheelReset=setTimeout(function(){wheelAcc=0;wheelMag=0;},160);
    if (dir!==wheelDir) { wheelAcc=0; wheelLock=0; wheelMag=0; wheelDir=dir; }
    if (now<wheelLock && mag<90 && mag<=wheelMag+4) { wheelMag=mag; wheelLock=now+180; return; }
    wheelMag=mag;
    wheelAcc+=delta;
    if (Math.abs(wheelAcc)>=60) {
      step(dir);
      wheelAcc=0;
      wheelLock=now+260;
    }
  }, { passive: false });

  // A press is a tap of one machine; held, it walks until let go. Reduced motion keeps the key's own repeat.
  function walkKey(e,dir) {
    if(stepWalk.matches){move(dir);return;}
    if(e.repeat)return;
    step(dir);
    hold('key:'+e.code,dir);
  }
  document.addEventListener('keyup',function(e){if(held['key:'+e.code])hold('key:'+e.code,0);});
  window.addEventListener('blur',function(){held={};});
  document.addEventListener('keydown', function (e) {
    if(e.target.closest&&e.target.closest('input,textarea,select,[contenteditable]'))return;
    var control=e.target.closest&&e.target.closest('button,a');
    if(control&&(e.code==='Space'||e.code==='Enter'))return;
    if(control&&/^(Arrow|Key[WASD])/.test(e.code))control.blur();
    switch (e.code) {
      case 'KeyD': case 'ArrowRight': walkKey(e,1);  e.preventDefault(); break;
      case 'KeyA': case 'ArrowLeft':  walkKey(e,-1); e.preventDefault(); break;
      case 'KeyS': case 'ArrowDown': case 'Escape': stepBack(); e.preventDefault(); break;
      case 'KeyW': case 'ArrowUp':    if(!e.repeat)stepUp(); e.preventDefault(); break;
      case 'KeyF': case 'KeyG': case 'Space': case 'Enter': activate(); e.preventDefault(); break;
    }
  });

  pollGamepad(
    function (code) {
      if (code === 'ArrowRight') { step(1); if(!stepWalk.matches)hold('pad',1); }
      else if (code === 'ArrowLeft') { step(-1); if(!stepWalk.matches)hold('pad',-1); }
      else if (code === 'ArrowDown') stepBack();
      else if (code === 'ArrowUp') stepUp();
      else if (code === 'Select') insertFocusedCoin();
      else if (code === 'Space'||code === 'KeyZ'||code === 'Start') activate();
    },
    function (code) {
      if ((code === 'ArrowRight'||code === 'ArrowLeft') && held.pad) hold('pad',0);
    }
  );
}());

function insertFocusedCoin() {
  if(cardInFlight || document.body.classList.contains('cabinet-return'))return;
  var coinbox=document.querySelector('.card-focused .machine-coinbox');
  if(coinbox)coinbox.click();
}
document.addEventListener('keydown', function(e) {
  if ((e.key === '5' || e.key === 'c' || e.key === 'C')&&!e.repeat &&
      !(e.target.closest&&e.target.closest('input,textarea,select,[contenteditable]'))) {
    insertFocusedCoin();
    e.preventDefault();
  }
  konamiCheck(e.key);
});

var KONAMI = ['ArrowUp','ArrowUp','ArrowDown','ArrowDown','ArrowLeft','ArrowRight','ArrowLeft','ArrowRight','b','a'];
var konamiIdx = 0;
function konamiCheck(key) {
  konamiIdx = (key === KONAMI[konamiIdx]) ? konamiIdx + 1 : (key === KONAMI[0] ? 1 : 0);
  if (konamiIdx === KONAMI.length) {
    konamiIdx = 0;
    konamiActivate();
  }
}
function konamiActivate() {
  var n = getCoins();
  var added = Math.min(5, MAX_COINS - n);
  saveCoins(Math.min(n + 5, MAX_COINS));
  updateCoinsHud();
  updateCardDimming();
  for (var i = 0; i < added; i++) {
    setTimeout(playCoinInsert, i * 90);
  }
  document.body.classList.remove('konami-shake');
  void document.body.offsetWidth;
  document.body.classList.add('konami-shake');
  document.body.addEventListener('animationend', function() {
    document.body.classList.remove('konami-shake');
  }, { once: true });
}

// Reveal the assembled rack once the machines in view have their pictures, or after 2 s without: a first visit on a
// 4 Mbit/s line was a blank page for 8.5 s while all of them came.
document.addEventListener('DOMContentLoaded', function () {
  var shots = Array.from(document.querySelectorAll('#game-grid .card-shot')), n = shots.length;
  var at = Math.max(0, shots.findIndex(function (image) { return image.closest('.card-focused'); }));
  var seen = Promise.all([at, (at + 1) % n, (at + n - 1) % n].map(function (i) {
    return shots[i].decode().catch(function () {});
  }));
  Promise.race([seen, new Promise(function (late) { setTimeout(late, 2000); })]).then(function () {
    requestAnimationFrame(function () {
      cardFitKey='';
      fitRoom();
      requestAnimationFrame(rollOutArcade);
    });
  });
}, {once:true});
