// What search engines and link previews are told about the site and each game; the who-and-how comes from the
// registry (BLIP_GAMES).

import { fileURLToPath } from 'node:url';
import { GAMES } from '../../test/lib/games.mjs';

export const WEB_DIR = fileURLToPath(new URL('../../web/', import.meta.url));
/** Where the arcade is published (GitHub Pages). */
export const SITE = 'https://jacobandresen.github.io/blip/';
export const SITE_NAME = 'BLIP Arcade';

/** What kind of game each is, in the words a player would search for. */
const GENRE = {
  serpent: 'Snake game', bouncer: 'Brick breaker', defender: 'Space shooter', rally: 'Tennis game',
  meteors: 'Space rock shooter', brawler: 'Fighting game', bubbler: 'Bubble platformer', raider: "Shoot 'em up",
  adder: 'Multiplayer snake arena', warlock: 'Maze shooter', kubo: 'Cube-hopping game', coast: 'Road-trip racing game',
  orbit: 'Tube shooter',
};
/** Search-friendly title suffix per game (`Name – <suffix> | BLIP Arcade`, kept <= 70 chars total). */
const TITLE_TAG = {
  serpent: 'Free Online Retro Snake Game',
  bouncer: 'Free Online Brick Breaker (Breakout Tribute)',
  defender: 'Free Online Space Invaders-Style Shooter',
  rally: 'Free 2-Player Online Retro Tennis (Pong)',
  meteors: 'Free Online Asteroids-Style Space Shooter',
  brawler: 'Free 2-Player Online Retro Fighting Game',
  bubbler: 'Free 2-Player Co-op Bubble Platformer',
  raider: "Free 2-Player Co-op 1942-Style Shooter",
  adder: 'Free 2-Player Online Snake Arena Game',
  warlock: 'Free 2-Player Co-op Wizard of Wor Tribute',
  kubo: 'Free 2-Player Co-op Q*bert-Style Pyramid Game',
  coast: 'Free Online OutRun-Style Retro Racing Game',
  orbit: 'Free 2-Player Co-op Gyruss-Style Tube Shooter',
};
/** Search keywords per game, used in schema.org VideoGame metadata. */
const KEYWORDS = {
  serpent: 'snake game online, free retro snake, browser arcade game, no download',
  bouncer: 'brick breaker online, breakout tribute, free browser arcade game, arkanoid style',
  defender: 'space invaders style game, free online space shooter, retro arcade browser game',
  rally: 'pong online, 2 player tennis browser game, play with a friend online, retro arcade',
  meteors: 'asteroids style game, free online space rock shooter, retro vector arcade browser',
  brawler: 'fighting game online, 2 player browser fighting game, street fighter tribute, retro arcade',
  bubbler: 'bubble bobble tribute, 2 player co-op browser platformer, free kids arcade game',
  raider: '1942 style shooter, vertical shoot em up online, free retro shmup browser game',
  adder: 'multiplayer snake arena, 2 player online snake, viper amiga tribute, tron light cycle style',
  warlock: 'wizard of wor tribute, 2 player co-op maze shooter, free retro arcade browser game',
  kubo: 'qbert style game online, 2 player co-op cube hopping game, free retro pyramid arcade',
  coast: 'outrun style racing game, free retro road trip racer online, browser driving game',
  orbit: 'gyruss style tube shooter, 2 player co-op space shooter, free retro arcade browser game',
};
/** What a search result shows under the title: what you do, what makes it its own, that it is free. About 150
 * characters. Each game is a tribute with its own name, rules and look, never a copy: an original is named only as
 * what it pays tribute to. */
const DESCRIPTION = {
  serpent: 'Play Serpent, a free retro snake game in your browser with no download: eat to grow, chase a golden mouse, and dodge your own tail as obstacles arrive.',
  bouncer: 'Play Bouncer, a free brick breaker tribute to Breakout in your browser: dash the paddle, split the ball with power-ups, and smash exploding bricks.',
  defender: 'Play Defender, a free Space Invaders-style browser shooter: hold the line under crumbling shields against divers, death-ray saucers and motherships.',
  rally: 'Play Rally, a free 2-player Pong-style tennis game in your browser: two bats, one ball, first to seven. Play the computer or a friend on two devices.',
  meteors: 'Play Meteors, a free Asteroids-style space rock shooter in your browser: coast and spin, split rocks, collect crystals, outgun saucers and hyperspace.',
  brawler: 'Play Brawler, a free Street Fighter II-style browser fighting game: ten fighters with special moves, training, and 2-player online versus with a friend.',
  bubbler: 'Play Bubbler, a free Bubble Bobble-style platformer in your browser: trap plush monsters in bubbles and pop them for sweets, solo or 2-player co-op.',
  raider: "Play Raider, a free 1942-style vertical shoot 'em up in your browser: launch from the carrier over sea and islands, solo or 2-player co-op wingmen.",
  adder: 'Play Adder, a free 2-player snake arena tribute to Amiga Viper in your browser: steer freely, thread trail gaps and be the last one moving. No download.',
  warlock: 'Play Warlock, a free Wizard of Wor-style maze shooter in your browser: clear a candlelit tower of monsters and invisible wraiths, solo or 2-player co-op.',
  kubo: 'Play Kubo, a free Q*bert-style cube-hopping game in your browser: light every pyramid cube, dodge dice and shadows, ride balloons, solo or 2-player co-op.',
  coast: 'Play Coast, a free OutRun-style road-trip racing game in your browser: race the clock along a sunny coast in a roadster and choose your route at forks.',
  orbit: 'Play Orbit, a free Gyruss-style tube shooter in your browser: fly the rim of a star tunnel, chain swirls to a live techno beat, solo or 2-player co-op.',
};
/** Games played with a friend together rather than against each other. */
const COOP = new Set(['bubbler', 'raider', 'warlock', 'kubo', 'orbit']);

/** Each game's tribute details, highlights, specific AI notes, and related games for its dedicated landing page. */
const GUIDE = {
  serpent: {
    tribute: 'classic arcade Snake',
    year: '1970s–90s',
    hook: 'A sunlit meadow snake arcade where your best prey actually runs away from you.',
    highlights: [
      'A golden mouse that actively flees your head using grid pathfinding instead of sitting still.',
      'Growing body and new field obstacles turn wide-open grass into tight routing puzzles.',
      'Crisp single-coin pacing with smooth directional buffering so quick turns never drop.',
    ],
    aiNote: 'The golden mouse uses flood-fill distance maps from blip-ai to dodge into open space away from your head, scaling its craftiness from CHILL to WICKED without ever teleporting.',
    related: ['adder', 'bouncer', 'kubo'],
  },
  bouncer: {
    tribute: 'Breakout and Arkanoid',
    year: '1976',
    hook: 'A snappy brick breaker where your paddle can dash, power-ups split the ball, and chain-exploding bricks clear the wall.',
    highlights: [
      'Dashable paddle lets you rescue impossible corner angles and put real spin on the ball.',
      'Multi-ball splits, explosive bricks, and shifting layouts keep every clear lively.',
      'Zero-latency keyboard, mouse/touch drag, and gamepad steering built for tight catches.',
    ],
    aiNote: 'Ball pace, brick resilience, and hazard cadence scale cleanly across CHILL, SHARP, and WICKED while keeping every deflection physically honest and readable.',
    related: ['rally', 'serpent', 'defender'],
  },
  defender: {
    tribute: 'Space Invaders',
    year: '1978',
    hook: 'Hold the last line under crumbling pixel shields against diving aliens, death-ray saucers, and looming motherships.',
    highlights: [
      'Crumbling pixel-by-pixel shields give you cover you can shoot through — until they erode.',
      'Diving attackers, sweeping death-ray saucers, and multi-hit motherships escalate every wave.',
      'Clean horizontal pacing with crisp shot timing and readable enemy telegraphs.',
    ],
    aiNote: 'Formation march speed, diving frequency, and saucer targeting scale across CHILL, SHARP, and WICKED, while every death-ray warning stays full length so dodges are always fair.',
    related: ['raider', 'orbit', 'meteors'],
  },
  rally: {
    tribute: 'Pong',
    year: '1972',
    hook: 'Two bats, one ball, first to seven — every rally speeds up until somebody blinks.',
    highlights: [
      'Pure, tactile paddle physics where edge hits whip the ball across sharp angles.',
      'First-to-seven matches that escalate in pace with every consecutive return.',
      'Play solo against the computer or challenge a friend on a second phone or laptop.',
    ],
    aiNote: 'The computer bat predicts incoming ball trajectories and adjusts its reaction speed and angle-hunting across CHILL, SHARP, and WICKED — tough on WICKED, never robotic or unbeatable.',
    related: ['bouncer', 'adder', 'brawler'],
  },
  meteors: {
    tribute: 'Asteroids',
    year: '1979',
    hook: 'Coast through deep space on real inertia, shatter drifting rocks, harvest crystals, and outgun alien saucers.',
    highlights: [
      'True thrust-and-drift physics with screen wraparound and emergency hyperspace jumps.',
      'Shatter boulders into smaller rocks while racing out to grab high-value drifting crystals.',
      'Hostile saucers drop in to hunt you down when you linger too long.',
    ],
    aiNote: 'Alien saucers use aim prediction and evasion tuned by CHILL, SHARP, and WICKED, firing telegraphed shots that reward smart thrusting and wraparound angles.',
    related: ['orbit', 'defender', 'raider'],
  },
  brawler: {
    tribute: 'Street Fighter II',
    year: '1991',
    hook: 'Ten original martial artists, real frame-data combat, training mode, custom Hong Kong & boom-bap music, and online versus.',
    highlights: [
      'Ten distinct fighters — each with their own stance, special moves, spirit gauge, and home stage.',
      'Honest fighting-game fundamentals: high/low blocking, throws, counters, parries, and punishable whiffs.',
      'Procedural martial-arts cinema and boom-bap soundtrack synthesized in pure Rust, plus 2-player online versus.',
    ],
    aiNote: 'Every CPU fighter plays through the exact same Input struct as a human — no input reading! Ten distinct fighting personalities manage spacing, anti-airs, and combos across CHILL, SHARP, and WICKED.',
    related: ['rally', 'adder', 'warlock'],
  },
  bubbler: {
    tribute: 'Bubble Bobble',
    year: '1986',
    hook: 'A bright, joyful bubble platformer: trap mischievous plush monsters in bubbles, chain-pop them for sweets, solo or co-op.',
    highlights: [
      'Trap plush monsters in floating bubbles and chain-pop whole clusters for giant fruit and sweet combos.',
      'Hand-drawn multi-platform stages with currents, ledges, and playful secrets.',
      'Built for solo runs or 2-player co-op with a friend on a second device.',
    ],
    aiNote: 'Plush monsters use blip-ai side-view platform navigation (walking, leaping gaps, climbing ledges), coordinated flanking (ai_share), and escape-habit learning (ai_notice) so they cut off your favourite exit instead of piling onto one spot.',
    related: ['kubo', 'warlock', 'orbit'],
  },
  raider: {
    tribute: '1942',
    year: '1984',
    hook: 'Launch off the carrier over sparkling sea and islands, manage your throttle, roll out of trouble, and topple giant bosses.',
    highlights: [
      'Throttle control lets you surge ahead to intercept squadrons or pull back to thread bullet curtains.',
      'Hand-crafted sea and island stages culminating in multi-part aerial and naval bosses.',
      'Fly solo or team up as 2-player co-op wingmen across two devices.',
    ],
    aiNote: 'Enemy squadrons fly coordinated attack patterns with lead targeting and boss phases tuned across CHILL, SHARP, and WICKED — always preserving clear telegraph windows before heavy fire.',
    related: ['defender', 'orbit', 'meteors'],
  },
  adder: {
    tribute: 'the Amiga classic Viper',
    year: '1990s',
    hook: 'Steer freely in 360 degrees, thread razor-thin gaps between glowing trails, and be the last snake moving.',
    highlights: [
      'Smooth free-angle steering instead of rigid 90-degree grid turns.',
      'Random trail gaps create daring last-second escape routes and traps.',
      'Play against cunning rival snakes solo or face a friend online on two devices.',
    ],
    aiNote: 'Rival snakes use blip-ai steering (ai_steer) to probe ahead for open space, dodge walls and trails, and cut off opponents across CHILL, SHARP, and WICKED.',
    related: ['serpent', 'rally', 'brawler'],
  },
  warlock: {
    tribute: 'Wizard of Wor',
    year: '1980',
    hook: 'Step into a candlelit stone tower, hunt monsters through echoing corridors, reveal invisible wraiths, and survive the Warlock.',
    highlights: [
      'Atmospheric torchlit maze arenas with side-tunnel wraps and tension-building radar cues.',
      'Use your reveal pulse to expose invisible wraiths before they ambush you.',
      'Team up in 2-player co-op across two devices or brave the tower alone.',
    ],
    aiNote: 'Maze monsters run blip-ai flood-fill pathfinding (ai_map_flood) and coordinated flanking (ai_share) through the corridors, scaling cunning from CHILL to WICKED.',
    related: ['bubbler', 'kubo', 'brawler'],
  },
  kubo: {
    tribute: 'Q*bert',
    year: '1982',
    hook: 'Hop across a floating isometric pyramid, light every cube, dodge bouncing dice and shadows, and ride balloons to safety.',
    highlights: [
      'Crisp diagonal pyramid hopping with multi-step colour puzzles as stages deepen.',
      'Bouncing dice, pursuing shadows, and spring-loaded hazards keep every tile exciting.',
      'Play solo or coordinate colours in 2-player co-op on two devices.',
    ],
    aiNote: 'Pyramid pursuers use shortest-path grid navigation to corner you on the cube faces, scaling pursuit pressure across CHILL, SHARP, and WICKED while keeping balloon escapes fair.',
    related: ['bubbler', 'warlock', 'serpent'],
  },
  coast: {
    tribute: 'OutRun',
    year: '1986',
    hook: 'Drop the top on a sunny coastal roadster, chase checkpoints against the clock, and pick left or right at every fork.',
    highlights: [
      'Classic pseudo-3D coastal highways with hills, sweeping curves, palms, and branching forks.',
      'Real-feeling car handling and procedural sixties-inspired driving tunes.',
      'Beat the timer across changing coastal zones from beachside boulevards to sunset cliffs.',
    ],
    aiNote: 'Traffic lanes, passing cars, and rival roadsters adapt their density and lane timing across CHILL, SHARP, and WICKED while keeping every blind crest readable.',
    related: ['orbit', 'raider', 'bouncer'],
  },
  orbit: {
    tribute: 'Gyruss',
    year: '1983',
    hook: 'Sweep 360 degrees around the rim of a star tunnel, chain swirling enemy waves to a live techno beat, and make it home.',
    highlights: [
      'Circular tube-shooter action where you orbit the entire screen rim around incoming swarms.',
      'Live procedural techno soundtrack that pulses with your streak and wave rhythm.',
      'Blast through solo or fly side-by-side in 2-player co-op on two devices.',
    ],
    aiNote: 'Swirl formations and crossfire waves scale speed and aim across CHILL, SHARP, and WICKED, always giving readable bullet arcs from the tunnel center.',
    related: ['defender', 'raider', 'meteors'],
  },
};

/** Arcade history & studio origin for each game: vivid, factual, engaging (never legalese). */
const ORIGIN = {
  serpent: {
    studio: 'Gremlin Industries (Blockade) & the 1990s mobile Snake era',
    year: '1976',
    story: 'Before Snake became a pocket obsession on late-90s Nokia phones, Gremlin Industries introduced the growing-trail genre in 1976 with Blockade in San Diego arcades. Its genius was pure economy: one rule — never cross a trail — turned an empty screen into a nerve-wracking spatial puzzle.',
    spin: 'Serpent brings that timeless loop into a warm, sunlit meadow where the prize fights back. Instead of waiting passively on a tile, the golden mouse uses blip-ai distance maps to flee your head, while new field stones gradually tighten every lane.',
  },
  bouncer: {
    studio: 'Atari (Breakout) & Taito (Arkanoid)',
    year: '1976 / 1986',
    story: 'Atari launched Breakout in 1976 — conceived by Nolan Bushnell and Steve Bristow and famously hand-prototyped on minimal TTL chips by Steve Wozniak and Steve Jobs. A decade later, Taito\'s Arkanoid (1986) supercharged the wall-smashing formula with power-up capsules, varied brick types, and arcade flair.',
    spin: 'Bouncer blends Breakout\'s razor-sharp focus with Arkanoid\'s fireworks: your paddle can dash to save impossible corner angles, power-ups split the ball into chaotic multi-ball storms, and chain-exploding bricks blow whole pockets open at once.',
  },
  defender: {
    studio: 'Taito (Space Invaders)',
    year: '1978',
    story: 'Designed by Tomohiro Nishikado at Taito in Tokyo, Space Invaders (1978) ignited the golden age of arcade gaming. Its accelerating four-note heartbeat — born from hardware speeding up as fewer aliens remained to draw — invented dynamic tension in action games.',
    spin: 'Defender honours that last-stand suspense with pixel-by-pixel crumbling shields you can carve firing slits through, diving squadrons that break formation, sweeping death-ray saucers with readable telegraphs, and multi-hit motherships.',
  },
  rally: {
    studio: 'Atari (Pong)',
    year: '1972',
    story: 'Built by engineer Allan Alcorn at Atari in 1972 as a training exercise for Nolan Bushnell, Pong became the first commercially runaway arcade hit — so popular at its Andy Capp\'s Tavern test cabinet that the coin box jammed full of quarters.',
    spin: 'Rally keeps Pong\'s two-bat purity intact while sharpening every detail: edge hits whip the ball across acute angles, every consecutive return cranks the tempo higher, and you can play first-to-seven against smart AI or a friend on a second phone or laptop.',
  },
  meteors: {
    studio: 'Atari (Asteroids)',
    year: '1979',
    story: 'Created by Lyle Rains and Ed Logg at Atari in 1979 on crisp monochrome vector monitors, Asteroids taught a generation of players real Newtonian drift — where rotating, thrusting, and braking mattered just as much as pulling the trigger.',
    spin: 'Meteors pairs that honest zero-gravity inertia and emergency hyperspace with a bold risk-reward twist: shattered rocks reveal gleaming crystals that tempt you to fly into the debris field before hostile alien saucers lock on.',
  },
  brawler: {
    studio: 'Capcom (Street Fighter II) & 1970s Hong Kong Martial Arts Cinema',
    year: '1991 / 1973',
    story: 'Capcom\'s Street Fighter II (1991), directed by Akira Nishitani and Akira Yasuda, invented the grammar of modern one-on-one fighting games: distinct global fighters, special moves, cancels, spacing, and tense mind-games. Beneath it all sits the choreography and spirit of 1970s Hong Kong kung-fu cinema — Enter the Dragon, Way of the Dragon, and Game of Death.',
    spin: 'Brawler fuses Street Fighter II\'s honest frame-data fundamentals with real recorded martial arts motion capture (CMU\'s karateka kata and Ohio State ACCAD\'s strikes), ten original fighters with signature combos and specials, and a procedural soundtrack blending 1970s Hong Kong film scores with gritty 90s Shaolin boom-bap.',
  },
  bubbler: {
    studio: 'Taito (Bubble Bobble)',
    year: '1986',
    story: 'Designed by Fukio Mitsuji at Taito in 1986, Bubble Bobble became one of the most beloved co-op cabinets of all time — pairing bright, storybook charm with deceptively deep bubble-chain scoring, air currents, and secret bonuses.',
    spin: 'Bubbler captures that joyful energy with mischievous plush monsters that actually think in 2D gravity: using blip-ai\'s floor navigation and flanking, they leap gaps, climb ledges, and try to surround you unless you trap and chain-pop them first.',
  },
  raider: {
    studio: 'Capcom (1942)',
    year: '1984',
    story: 'Designed by Yoshiki Okamoto at Capcom in 1984, 1942 set the blueprint for vertical military shoot-\'em-ups: dramatic aircraft-carrier takeoffs, tight enemy formations weaving over open ocean, and clutch evasive loops.',
    spin: 'Raider puts real throttle control in your hands so you can surge forward to break formations or ease back to thread dense patterns — culminating in multi-part sea and air bosses you can tackle solo or side-by-side as 2-player co-op wingmen.',
  },
  adder: {
    studio: 'Amiga Viper & the Tron / Achtung, die Kurve! Arena Lineage',
    year: '1990s',
    story: 'Growing out of 1982\'s Tron light cycles and 1990s European Amiga classics like Viper (and later Zatacka / Achtung, die Kurve!), free-steering trail arenas stripped multiplayer competition down to pure nerve, spatial reading, and split-second feints.',
    spin: 'Adder gives you silky 360-degree steering with periodic gaps in every trail — turning closed traps into hair-raising escape routes against blip-ai steering snakes or a friend on a second device.',
  },
  warlock: {
    studio: 'Midway & Dave Nutting Associates (Wizard of Wor)',
    year: '1980',
    story: 'Created by Jamie Fenton at Dave Nutting Associates and published by Midway in 1980, Wizard of Wor was years ahead of its time — offering simultaneous two-player dungeon shooting, side-tunnel wraparounds, invisible monsters, and early synthesized speech.',
    spin: 'Warlock reimagines that claustrophobic dungeon hunt inside a candlelit stone tower. Monsters coordinate through corridors using blip-ai flood-fill pathfinding and flanking, while your reveal pulse exposes invisible wraiths just in time.',
  },
  kubo: {
    studio: 'Gottlieb (Q*bert)',
    year: '1982',
    story: 'Conceived by Warren Davis and Jeff Lee at Gottlieb in 1982, Q*bert broke away from shooters with an Escher-like isometric pyramid of colour-changing cubes, diagonal controls, and unforgettable arcade charm.',
    spin: 'Kubo brings crisp diagonal pyramid hopping to keyboard, gamepad, and phone swipes — layering bouncing dice, pursuing shadows, spring traps, and balloon rescues across solo runs and 2-player co-op.',
  },
  coast: {
    studio: 'Sega AM2 (OutRun)',
    year: '1986',
    story: 'Directed by Yu Suzuki at Sega AM2 in 1986, OutRun pioneered "blue-sky" arcade driving: not grim circuit grinding, but sun-drenched coastal highways, sweeping hills, branching forks in the road, and radio-dial soundtracks.',
    spin: 'Coast puts you behind the wheel of an open-top roadster racing the clock along sunlit beaches and sunset cliffs — with real-feeling drift handling, branching stage forks, and procedural sixties driving tunes.',
  },
  orbit: {
    studio: 'Konami (Gyruss)',
    year: '1983',
    story: 'Designed by Yoshiki Okamoto at Konami in 1983, Gyruss dazzled arcades by wrapping a space shooter around a 360-degree tunnel of stars — pairing hypnotic circular movement with an electronic arrangement of Bach\'s Toccata and Fugue in D Minor.',
    spin: 'Orbit sweeps you smoothly around the star-tunnel rim against swirling enemy formations synced to a live procedural techno beat, playable solo or as a 2-player co-op duo on two devices.',
  },
};

/** Detailed martial arts roster, motion-capture provenance, and frame-data notes for Brawler's dedicated guide. */
export const BRAWLER_DOSSIER = {
  mocap: [
    {
      source: 'CMU Graphics Lab Motion Capture Database',
      url: 'http://mocap.cs.cmu.edu',
      credit: 'NSF EIA-0196217 · BVH conversion by B. Hahne (cgspeed)',
      detail: 'Supplies Subject 135 — a real karateka performing authentic Shotokan kata and strikes: Bassai, Empi, Heian Shodan, Mawashi-geri (roundhouse kick), Oi-zuki (lunge punch), Shuto-uke (knife-hand block), and Yoko-geri (side kick) — alongside recorded boxing drills and acrobatic spin kicks.',
    },
    {
      source: 'Ohio State University ACCAD Open Motion Project',
      url: 'https://accad.osu.edu/research/motion-lab/mocap-system-and-data',
      credit: 'Male2 martial arts set · CC BY 3.0 (cut, mirrored & retargeted)',
      detail: 'Drives traditional opening bows (WalkToBow, BowToReady), crisp jabs, crosses, body hooks, backfists, leading side kicks, spinning back kicks, axe kicks, crescent kicks, reverse spin crescents, and double kicks.',
    },
    {
      source: 'MakeHuman Public Domain Anatomy',
      url: 'http://www.makehumancommunity.org',
      credit: 'CC0 community assets fitted to 10 fighter builds',
      detail: 'Every recorded skeleton is retargeted onto ten distinct body proportions (from Kestrel\'s agile 0.86 bulk to Brutus\'s 1.28 heavyweight frame) and packed into art/moves.bin at build time.',
    },
  ],
  mechanics: [
    ['60 Hz Frame Data', 'Every normal and special has explicit startup, active, and recovery frames — slow heavy blows are genuinely punishable on block or whiff.'],
    ['High, Mid & Low Guard', 'Standing back blocks mids and overheads; crouching back stops low sweeps. Jump-ins lock their horizontal arc at take-off so anti-airs are honest.'],
    ['Signature 3-Hit Combos', 'Each fighter has a unique 3-button combo (like PPK or KKK) whose finisher accelerates to 60% startup inside hitstun for a +1000 style bonus.'],
    ['Stagger, Daze & Spirit', 'Heavy clean hits (12+ dmg) stagger foes; rapid punishment (46 dmg) triggers dizzy stars. Landing varied moves fills the spirit gauge for supers, while repeating a special within 2 seconds tires it to half damage.'],
  ],
  fighters: [
    { name: 'RYUKA', style: 'Shotokan Karate', stage: 'The Island', hp: 100, power: '1.00×', reach: '1.00×', speed: '132', combo: 'PPK · Rising Sun', tricks: 'Chi Bolt · Rising Fist · Still Water', note: 'Balanced karateka moving from CMU Subject 135 kata (Bassai, Empi, Oi-zuki, Mawashi-geri, Yoko-geri).' },
    { name: 'BRUTUS', style: 'Dockside Heavyweight', stage: 'The Docks', hp: 120, power: '1.28×', reach: '0.88×', speed: '96', combo: 'KPP · Dock Hammer', tricks: 'Bull Rush · Anchor Drop · Dock Quake', note: 'Highest HP and raw hitting power on the roster; devastating up close with body hooks and floor-shaking quakes.' },
    { name: 'KESTREL', style: 'Acrobatic Kickboxing', stage: 'The Air Base', hp: 108, power: '0.96×', reach: '1.12×', speed: '164', combo: 'KKK · Cyclone', tricks: 'Talon Kick · Hundred Pecks · Low Pass', note: 'Long-range aerial striker built around axe kicks, reverse spin crescents, and double-kick pressure.' },
    { name: 'JADE', style: 'Wushu & Open-Hand Kung Fu', stage: 'Moonlit Temple', hp: 96, power: '0.94×', reach: '1.14×', speed: '174', combo: 'KPK · Lotus Wheel', tricks: 'Lotus Kick · Mirror Palm · Petal Storm', note: 'Longest reach on the roster with razor-sharp knife-hand blocks, spinning jump kicks, and counter-palm traps.' },
    { name: 'REGENT', style: 'Military Close-Quarters', stage: 'The Air Base', hp: 106, power: '1.06×', reach: '1.02×', speed: '112', combo: 'PPK · Boot Parade', tricks: 'Violet Crush · Iron Grip · Ghost March', note: 'Heavy-booted commander mixing stern marches, command grabs, and a vanishing Ghost March ambush.' },
    { name: 'KITE', style: 'Commando Muay Thai', stage: 'The Rooftop', hp: 98, power: '0.98×', reach: '1.12×', speed: '202', combo: 'KKP · Elbow Rain', tricks: 'Spiral Dive · Reversal · Night Slide', note: 'Fastest footwork in Brawler — darts in with body crosses, low slides, and snapping roundhouses.' },
    { name: 'AURELIA', style: 'Arena Gladiator', stage: 'The Docks', hp: 106, power: '1.08×', reach: '0.94×', speed: '88', combo: 'PKP · Bronze Bell', tricks: 'Bronze Breaker · Shield Wall · Earth Bell', note: 'Bronze-braced juggernaut (1.08× scale) who absorbs pressure behind Shield Wall and punishes with Earth Bell.' },
    { name: 'MACK', style: 'Street Boxing', stage: 'The Hood', hp: 108, power: '1.05×', reach: '1.00×', speed: '142', combo: 'PPP · Main Event', tricks: 'Yo! Homies! · Skyline · Speed Bag', note: 'Chin-down taped-hand boxer with heavy punch chains, a lowrider drive-by special, and a 95 BPM 90s R&B soul theme.' },
    { name: 'DRAKE', style: 'Jeet Kune Do (Formless)', stage: 'The Pagoda', hp: 110, power: '1.05×', reach: '1.06×', speed: '196', combo: 'PKK · Water Wheel', tricks: 'Nunchaku · One-Inch Punch · Flying Side Kick', note: 'A loving tribute to Bruce Lee in the yellow-and-black tracksuit of Game of Death. Even his CPU AI is "formless" — broken rhythm with no pattern to read.' },
    { name: 'LANCER', style: 'American Tournament Karate', stage: 'The Colosseum', hp: 112, power: '1.10×', reach: '1.06×', speed: '150', combo: 'KKK · Full Circle', tricks: 'Whirlwind · Hip Throw · Scissor Sweep', note: 'A tribute to the American karate champion of Way of the Dragon\'s Colosseum duel: high spinning kicks, hip throws, and Heian Shodan stances.' },
  ],
};

/** Detailed overview of every martial art represented by Brawler's 10 fighters, with official & curated links. */
export const MARTIAL_ARTS = [
  {
    id: 'shotokan-karate',
    slug: 'ryuka',
    name: 'Shotokan Karate',
    origin: 'Okinawa & Japan · Gichin Funakoshi (1930s)',
    fighters: ['RYUKA'],
    accent: '#e0362a',
    official: ['Japan Karate Association (JKA)', 'https://www.jka.or.jp/en/about-jka/what-is-karate/'],
    summary: 'Built on deep stances, explosive linear hip rotation, and decisive single-strike power ("ikken hissatsu"). Shotokan trains fundamental blocks, lunging punches, and snapping kicks through traditional solo forms (kata) like Bassai, Empi, and Heian Shodan.',
    inBrawler: 'RYUKA moves directly from CMU Subject 135\'s real Shotokan karateka recordings — Oi-zuki (lunge punch), Mawashi-geri (roundhouse kick), Yoko-geri (side kick), and Shuto-uke (knife-hand block) — balanced with Chi Bolt, Rising Fist, and Still Water counter.',
    links: [
      ['World Karate Federation (WKF)', 'https://www.wkf.net/karate'],
      ['Shotokan Karate (Wikipedia)', 'https://en.wikipedia.org/wiki/Shotokan'],
      ['Bassai Dai Kata', 'https://en.wikipedia.org/wiki/Bassai_Dai'],
      ['Karate History (Britannica)', 'https://www.britannica.com/sports/karate'],
    ],
  },
  {
    id: 'jeet-kune-do',
    slug: 'drake',
    name: 'Jeet Kune Do ("Way of the Intercepting Fist")',
    origin: 'Hong Kong & USA · Bruce Lee (1967)',
    fighters: ['DRAKE'],
    accent: '#fac43c',
    official: ['Bruce Lee Foundation — Jeet Kune Do', 'https://bruceleefoundation.org/jeet-kune-do/'],
    summary: 'Founded by Bruce Lee as a philosophy rather than a rigid style: "absorb what is useful, discard what is useless, add what is uniquely your own." It blends Wing Chun\'s centerline trapping, Western boxing footwork, fencing timing, and explosive short-range strikes like the one-inch punch.',
    inBrawler: 'DRAKE wears the iconic yellow-and-black tracksuit of Game of Death, wielding Nunchaku, the One-Inch Punch, and the Flying Side Kick. Even his CPU AI is coded as "formless" — breaking rhythm with no repeating pattern to read.',
    links: [
      ['Jeet Kune Do (Wikipedia)', 'https://en.wikipedia.org/wiki/Jeet_Kune_Do'],
      ['One-Inch Punch Mechanics', 'https://en.wikipedia.org/wiki/One-inch_punch'],
      ['Nunchaku History', 'https://en.wikipedia.org/wiki/Nunchaku'],
      ['Bruce Lee Biography (Britannica)', 'https://www.britannica.com/biography/Bruce-Lee'],
    ],
  },
  {
    id: 'american-karate',
    slug: 'lancer',
    name: 'American Tournament Karate & Tang Soo Do',
    origin: 'United States · 1960s–70s Full-Contact Era',
    fighters: ['LANCER'],
    accent: '#d8d2c5',
    official: ['World Tang Soo Do Association (WTSDA)', 'https://worldtangsoodo.com/about-us/history-of-tang-soo-do/'],
    summary: 'Born when Korean Tang Soo Do and Okinawan karate met 1960s–70s American point-sparring and full-contact tournaments. Famous for athletic high spinning kicks, sweeping hook kicks, and crisp upright guard transitions.',
    inBrawler: 'LANCER honours the American karate champion of Way of the Dragon\'s Colosseum duel: shirtless in white karate trousers, fighting with Whirlwind spinning kicks, Hip Throw, Scissor Sweep, and Heian Shodan stances.',
    links: [
      ['Tang Soo Do (Wikipedia)', 'https://en.wikipedia.org/wiki/Tang_Soo_Do'],
      ['American Kenpo & Tournament Karate', 'https://en.wikipedia.org/wiki/American_Kenpo'],
      ['Way of the Dragon (1972)', 'https://en.wikipedia.org/wiki/The_Way_of_the_Dragon'],
    ],
  },
  {
    id: 'wushu-kung-fu',
    slug: 'jade',
    name: 'Wushu & Traditional Chinese Kung Fu',
    origin: 'China · Centuries of Northern & Southern Styles',
    fighters: ['JADE'],
    accent: '#45b6f0',
    official: ['International Wushu Federation (IWUF)', 'https://www.iwuf.org/sport-wushu/about-wushu/'],
    summary: 'Encompasses hundreds of Chinese martial traditions — from acrobatic Northern long-fist kicking and aerial spins to Southern open-palm deflections and rapid centerline flurries.',
    inBrawler: 'JADE fights at Moonlit Temple with the longest reach on the roster, weaving spinning jump kicks, Lotus Kick, Mirror Palm counters, and Petal Storm open-hand flurries.',
    links: [
      ['Chinese Martial Arts (Wikipedia)', 'https://en.wikipedia.org/wiki/Chinese_martial_arts'],
      ['Wushu Sport & Forms', 'https://en.wikipedia.org/wiki/Wushu_(sport)'],
      ['Kung Fu Overview (Britannica)', 'https://www.britannica.com/sports/kung-fu'],
    ],
  },
  {
    id: 'boxing',
    slug: 'mack',
    name: 'Western Boxing',
    origin: 'England & Worldwide · Marquess of Queensberry (1867)',
    fighters: ['MACK'],
    accent: '#e09a2a',
    official: ['Olympics.com — Official Boxing Guide', 'https://olympics.com/en/sports/boxing/'],
    summary: 'The "sweet science" of head movement, tight high guards, footwork angles, jabs, crosses, hooks, and uppercuts — delivering maximum torque through weight transfer with taped hands.',
    inBrawler: 'MACK keeps his chin tucked behind taped gloves, slipping side-to-side and chaining heavy punch combos (Main Event, Skyline uppercut, Speed Bag flurry) backed by CMU & ACCAD boxing motion capture.',
    links: [
      ['International Boxing Hall of Fame', 'https://www.ibhof.com/'],
      ['Boxing History & Technique (Wikipedia)', 'https://en.wikipedia.org/wiki/Boxing'],
      ['Boxing (Britannica)', 'https://www.britannica.com/sports/boxing'],
    ],
  },
  {
    id: 'muay-thai',
    slug: 'kite',
    name: 'Muay Thai ("Art of Eight Limbs")',
    origin: 'Thailand · Centuries of Battlefield & Ring Tradition',
    fighters: ['KITE'],
    accent: '#3ec44f',
    official: ['IFMA — What is Muaythai?', 'https://muaythai.sport/what-is-muaythai/'],
    summary: 'Thailand\'s national combat sport turns fists, elbows, knees, and shins into eight striking weapons — renowned for blistering shin roundhouses, aggressive forward rhythm, and razor-sharp counters.',
    inBrawler: 'KITE brings the fastest footwork on the roster (202 walk speed) to The Rooftop, darting in with Elbow Rain combos, Spiral Dive, Reversal counters, and snapping body roundhouses.',
    links: [
      ['Muay Thai (Wikipedia)', 'https://en.wikipedia.org/wiki/Muay_Thai'],
      ['Muay Thai (Britannica)', 'https://www.britannica.com/sports/Muay-Thai'],
      ['Muay Boran Ancient Roots', 'https://en.wikipedia.org/wiki/Muay_boran'],
    ],
  },
  {
    id: 'kickboxing',
    slug: 'kestrel',
    name: 'Acrobatic Kickboxing & Savate',
    origin: 'Japan, Europe & USA · 1960s–70s',
    fighters: ['KESTREL'],
    accent: '#1fb7c4',
    official: ['WAKO — About Kickboxing', 'https://wako.sport/about-kickboxing/'],
    summary: 'Combines crisp boxing hands with high-altitude, acrobatic kicking — axe kicks, reverse spinning crescents, and rapid double kicks designed to control range and overwhelm guards from unusual angles.',
    inBrawler: 'KESTREL dominates mid-to-long range at The Air Base with Cyclone triple-kick chains, Talon Kick, Hundred Pecks flurries, and ACCAD-captured axe and reverse-spin crescent kicks.',
    links: [
      ['FISav — International Savate Federation', 'https://fisavate.org/en/savate/'],
      ['Kickboxing (Wikipedia)', 'https://en.wikipedia.org/wiki/Kickboxing'],
      ['Savate (French Foot Fighting)', 'https://en.wikipedia.org/wiki/Savate'],
    ],
  },
  {
    id: 'combatives',
    slug: 'regent',
    name: 'Military Close-Quarters Combatives',
    origin: '20th-Century Military Hand-to-Hand Training',
    fighters: ['REGENT'],
    accent: '#9a46d6',
    official: ['International Judo Federation (IJF) History', 'https://www.ijf.org/history'],
    summary: 'Pragmatic, no-nonsense battlefield hand-to-hand systems forged from judo throws, boxing hooks, stomps, and heavy-booted control techniques built to end a confrontation fast.',
    inBrawler: 'REGENT marches forward in heavy uniform boots with Violet Crush charges, Iron Grip command throws, and the sudden Ghost March flanking ambush.',
    links: [
      ['Hand-to-Hand Combat (Wikipedia)', 'https://en.wikipedia.org/wiki/Hand-to-hand_combat'],
      ['Defendu / Fairbairn System', 'https://en.wikipedia.org/wiki/Defendu'],
      ['Judo Grappling Roots', 'https://en.wikipedia.org/wiki/Judo'],
    ],
  },
  {
    id: 'pankration-gladiator',
    slug: 'aurelia',
    name: 'Ancient Arena Combat & Pankration',
    origin: 'Ancient Greece & Rome · 648 BCE onward',
    fighters: ['AURELIA'],
    accent: '#c87e36',
    official: ['United World Wrestling (UWW) — Pankration', 'https://uww.org/disciplines/pankration'],
    summary: 'Drawing on Ancient Greek Pankration ("all powers" — an Olympic no-holds-barred blend of boxing and wrestling) and Roman arena fighters who turned heavy bronze forearm guards into both shields and battering rams.',
    inBrawler: 'AURELIA brings bronze forearm braces (with their own metallic ring on impact!) to The Docks, pairing Shield Wall counters with Bronze Breaker charges and Earth Bell floor quakes.',
    links: [
      ['Pankration (Wikipedia)', 'https://en.wikipedia.org/wiki/Pankration'],
      ['Roman Gladiators (Britannica)', 'https://www.britannica.com/sports/gladiator'],
      ['Ancient Greek Boxing (Pygmachia)', 'https://en.wikipedia.org/wiki/Ancient_Greek_boxing'],
    ],
  },
  {
    id: 'heavyweight-brawling',
    slug: 'brutus',
    name: 'Dockside Bare-Knuckle Brawling & Catch Wrestling',
    origin: '19th-Century Ports & Catch-as-Catch-Can Grappling',
    fighters: ['BRUTUS'],
    accent: '#e2513a',
    official: ['United World Wrestling (UWW) — Wrestling History', 'https://uww.org/about-uww/history'],
    summary: 'Raw heavyweight power rooted in bare-knuckle prizefighting and catch wrestling: absorbing punishment to walk inside, crashing in with haymaker hooks, and slamming opponents into the floorboards.',
    inBrawler: 'BRUTUS carries the highest health (120) and power multiplier (1.28×) in Brawler — slow on his feet, terrifying at arm\'s length with Bull Rush, Anchor Drop grabs, and Dock Quake.',
    links: [
      ['Bare-Knuckle Boxing (Wikipedia)', 'https://en.wikipedia.org/wiki/Bare-knuckle_boxing'],
      ['Catch Wrestling', 'https://en.wikipedia.org/wiki/Catch_wrestling'],
      ['Prizefighting History (Britannica)', 'https://www.britannica.com/sports/boxing/The-bare-knuckle-era'],
    ],
  },
];

/** Detailed AI implementation notes per game: exact engine primitives, CHILL/SHARP/WICKED tuning, and playtest bot checks. */
const AI_DEEP = {
  serpent: {
    engine: 'Serpent\'s golden mouse runs blip-ai\'s flood-fill distance map (ai_map_flood + ai_map_from) seeded from your snake\'s head and body. Every move steps uphill to the cell farthest from danger, avoiding dead ends and field stones in O(1) per lookup.',
    tiers: 'CHILL gives the mouse slower pauses and wider obstacle spacing; SHARP runs the canonical chase pace; WICKED lets the mouse read escape corridors faster while keeping every obstacle warning and turn window honest.',
    bot: 'Serpent\'s playtest bot navigates via grid pathfinding and tail-safety checks through normal directional inputs, verifying in CI that skilled routing decisively beats random turning and never gets trapped by unfair spawns.',
  },
  bouncer: {
    engine: 'Bouncer uses deterministic ball-physics and adaptive stage pacing via blip::ai_level() rather than rubber-banding — every paddle deflection, angle spin, and multi-ball bounce follows exact geometry.',
    tiers: 'CHILL widens recovery time and eases ball acceleration; SHARP plays the classic Breakout/Arkanoid tempo; WICKED ramps ball velocity and tougher brick patterns while keeping every rebound physically readable.',
    bot: 'Bouncer\'s playtest bot tracks predicted ball intercepts with a 250 ms human reaction delay, ensuring dash saves and multi-ball splits reward skill over random paddle movement.',
  },
  defender: {
    engine: 'Defender\'s alien formations, diving attack runs, and death-ray saucers run deterministic state machines scaled by blip::ai_level(). Divers pick target lanes using your horizontal position, while saucers telegraph their beam sweep well ahead of impact.',
    tiers: 'CHILL slows formation march and diver frequency; SHARP delivers the classic escalating wave tension; WICKED tightens crossfire timing and saucer accuracy — without ever shortening the death-ray\'s warning telegraph.',
    bot: 'Defender\'s playtest bot balances shield cover, diver dodging, and saucer sniping through real left/right/fire inputs, measuring 16 px near-misses in CI to verify every wave stays dodgeable.',
  },
  rally: {
    engine: 'Rally\'s computer bat predicts the ball\'s intercept point along its travel vector (accounting for wall bounces) and intentionally aims toward the outer edges of its bat to whip sharp return angles.',
    tiers: 'CHILL adds human-like tracking lag and gentler center returns; SHARP plays a tight, competitive first-to-seven rally; WICKED tracks fast volleys sharply and hunts corners while staying beatable with angled spin.',
    bot: 'Rally\'s playtest bot tracks incoming trajectories with realistic reaction latency, verifying that deliberate bat positioning and edge-angle returns beat random movement.',
  },
  meteors: {
    engine: 'Meteors\' alien saucers compute lead-targeting shots against your ship\'s velocity vector while steering clear of drifting asteroid clusters — all in deterministic integer/seeded math.',
    tiers: 'CHILL widens saucer shot intervals and aim spread; SHARP balances crystal-hunting risk with saucer pressure; WICKED sharpens saucer lead-aim while keeping every shot visibly telegraphed and dodgeable.',
    bot: 'Meteors\' playtest bot flies with real thrust, rotation, and hyperspace inputs, checking near-misses within 16 px against rocks and saucer bolts so zero-gravity drift stays fair.',
  },
  brawler: {
    engine: 'Brawler\'s CPU (crates/brawler/src/cpu.rs) plays through the exact same Input struct as a human — zero input reading! Each of the 10 fighters has its own fighting personality (spacing, anti-air checks, block discipline, combo finishers), and DRAKE\'s Jeet Kune Do AI is coded as "formless" with broken rhythm and no readable pattern.',
    tiers: 'CHILL slows CPU rethink timers and leaves wider punish openings; SHARP plays honest footsies and blocks predictably; WICKED reacts tighter to jump-ins, punishes whiffs, and mixes throws/specials while obeying every startup frame and 2-second special rest.',
    bot: 'Brawler\'s playtest bot fights full 10-rung arcade ladders through real stick/punch/kick inputs, verifying in CI that smart blocking, spacing, and combos beat button-mashing and every fighter stays balanced.',
  },
  bubbler: {
    engine: 'Bubbler\'s plush monsters use blip-ai\'s gravity-aware platform navigation (ai_floors, ai_floor_to, ai_ledge) to walk, drop through trapdoors, leap gaps, and jump up onto ledges — combined with ai_share to split across flanking posts, ai_notice to cover your favourite escape route first, and active pathfinding pursuit when angry.',
    tiers: 'CHILL eases monster speed and flanking aggression; SHARP plays the classic co-op bubble-chain pace; WICKED tightens coordinated pincers and leap timing while keeping bubble-trap windows fair.',
    bot: 'Bubbler\'s playtest bot navigates multi-platform levels via real run/jump/bubble inputs, verifying that chain-popping bubbles for sweets beats random play and every level is completable.',
  },
  raider: {
    engine: 'Raider\'s enemy squadrons follow scripted formation arcs paired with lead-aimed bursts and multi-phase sea/air boss patterns driven by deterministic wave timers and blip::ai_level().',
    tiers: 'CHILL lowers bullet density and gives longer breaks between squadrons; SHARP delivers classic 1942-style ocean tension; WICKED accelerates formation weaves and boss patterns while preserving every heavy-fire warning.',
    bot: 'Raider\'s playtest bot uses real steering, throttle, and evasive-break inputs, tracking hits per minute and 16 px close calls at 250 ms human reaction time to catch unfair bullet walls in CI.',
  },
  adder: {
    engine: 'Adder\'s rival snakes run blip-ai\'s free-angle steering (ai_steer), fanning out look-ahead rays around their desired heading and lazily probing wall and trail clearances to thread narrow gaps and cut off rivals.',
    tiers: 'CHILL shortens look-ahead depth so rivals occasionally miss tight gaps; SHARP steers cleanly around trails; WICKED probes farther ahead to box you into shrinking arenas while obeying the same turn rate.',
    bot: 'Adder\'s playtest bot steers with real left/right inputs using ray clearances, ensuring survival and gap-threading skill decisively outlasts random steering.',
  },
  warlock: {
    engine: 'Warlock\'s dungeon monsters flood-fill the candlelit maze with blip-ai (ai_map_flood + ai_map_to) and coordinate ambushes across corridor junctions with ai_share, while invisible wraiths stalk between reveal pulses.',
    tiers: 'CHILL gives monsters slower corridor turns and longer pauses at junctions; SHARP delivers tense Wizard of Wor flanking; WICKED tightens pincer timing without ever shortening the Warlock\'s arrival warning.',
    bot: 'Warlock\'s playtest bot clears maze floors with real movement, bolt, and reveal-pulse inputs, checking that corridor awareness and radar reading beat random wandering.',
  },
  kubo: {
    engine: 'Kubo\'s pursuing snakes and shadows navigate the isometric pyramid via shortest-path grid distance maps, choosing downhill/uphill hops that corner you on unlit cubes while dice bounce deterministically down the steps.',
    tiers: 'CHILL slows pursuer hop cadence and leaves wider escape lanes; SHARP runs the classic pyramid rhythm; WICKED speeds pursuit decisions while keeping balloon rides and jump escapes 100% fair.',
    bot: 'Kubo\'s playtest bot hops diagonally across every pyramid level through normal inputs, verifying every authored stage in levels.md is solvable without unfair trap spawns.',
  },
  coast: {
    engine: 'Coast\'s highway traffic and rival roadsters schedule lane occupancy and passing speeds deterministically via blip::ai_level(), keeping crests and blind curves readable as you choose left or right at each fork.',
    tiers: 'CHILL opens wider passing lanes and generous checkpoint timers; SHARP balances sunlit cruising with tight overtakes; WICKED packs denser traffic and tighter clocks while always leaving a clean line.',
    bot: 'Coast\'s playtest bot steers, brakes, and picks forks with real inputs, measuring active driving variety and survivable obstacle dodging in CI.',
  },
  orbit: {
    engine: 'Orbit\'s enemy swarms fly parametric swirl paths out of the star-tunnel center, coordinating crossfire volleys on the live procedural techno beat via blip::ai_level().',
    tiers: 'CHILL eases swirl speed and volley density; SHARP plays the full Gyruss-inspired tunnel rhythm; WICKED sharpens crossfire cadence while keeping every radial shot arc readable from the center.',
    bot: 'Orbit\'s playtest bot sweeps the 360-degree rim with real movement, fire, and cannon inputs, checking close-call dodging and streak skill across seeds in CI.',
  },
};

/** Handcrafted SEO title (<= 65 chars) and meta description (125-156 chars, complete sentence) for each game's guide page. */
const GUIDE_SEO = {
  serpent: {
    title: 'Serpent Guide – Controls, AI & Snake Tribute | BLIP Arcade',
    desc: 'Learn how to play Serpent, a free non-commercial Snake tribute in your browser: controls, fleeing golden mouse AI, origins, and tips. No ads or download.',
  },
  bouncer: {
    title: 'Bouncer Guide – Controls, AI & Breakout Tribute | BLIP Arcade',
    desc: 'Explore Bouncer, a free non-commercial Breakout and Arkanoid tribute: paddle dash controls, multi-ball power-ups, arcade history, and AI details. No ads.',
  },
  defender: {
    title: 'Defender Guide – Controls, AI & Space Invaders Tribute | BLIP',
    desc: 'Master Defender, a free non-commercial Space Invaders tribute in your browser: crumbling shields, saucer AI, controls, and Taito arcade history. No ads.',
  },
  rally: {
    title: 'Rally Guide – 2P Controls, AI & Pong Tribute | BLIP Arcade',
    desc: 'Play Rally, a free non-commercial 2-player Pong tribute in your browser: bat physics, prediction AI, two-device online play, and Atari history. No ads.',
  },
  meteors: {
    title: 'Meteors Guide – Controls, AI & Asteroids Tribute | BLIP Arcade',
    desc: 'Inside Meteors, a free non-commercial Asteroids tribute in your browser: drift physics, crystal risk-reward, saucer AI, controls, and Atari origins.',
  },
  brawler: {
    title: 'Brawler Guide – 10 Fighters, Martial Arts & AI | BLIP Arcade',
    desc: 'Full guide to Brawler, a free non-commercial Street Fighter II tribute: all 10 fighters, CMU & ACCAD mocap data, frame data, AI, and 2P online versus.',
  },
  bubbler: {
    title: 'Bubbler Guide – Co-op, AI & Bubble Bobble Tribute | BLIP',
    desc: 'Explore Bubbler, a free non-commercial Bubble Bobble tribute: 2-player co-op, blip-ai platforming monsters, controls, and Taito arcade origins. No ads.',
  },
  raider: {
    title: 'Raider Guide – Co-op, Controls & 1942 Tribute | BLIP Arcade',
    desc: 'Full guide to Raider, a free non-commercial 1942 shoot-\'em-up tribute: throttle controls, 2-player wingman co-op, boss AI, and Capcom arcade origins.',
  },
  adder: {
    title: 'Adder Guide – 2P Controls, Steering AI & Viper Tribute | BLIP',
    desc: 'Learn Adder, a free non-commercial Amiga Viper snake arena tribute: 360-degree steering, blip-ai ray-probing rivals, 2-device online play, and history.',
  },
  warlock: {
    title: 'Warlock Guide – Co-op, AI & Wizard of Wor Tribute | BLIP',
    desc: 'Step inside Warlock, a free non-commercial Wizard of Wor maze shooter tribute: reveal pulse, blip-ai corridor flanking, 2P co-op, and Midway origins.',
  },
  kubo: {
    title: 'Kubo Guide – Co-op, Controls & Q*bert Tribute | BLIP Arcade',
    desc: 'Master Kubo, a free non-commercial Q*bert pyramid tribute in your browser: diagonal controls, pursuer AI, 2-player co-op, and Gottlieb arcade history.',
  },
  coast: {
    title: 'Coast Guide – Controls, Traffic AI & OutRun Tribute | BLIP',
    desc: 'Cruise Coast, a free non-commercial OutRun racing tribute in your browser: coastal roadster controls, branching forks, traffic AI, and Sega AM2 origins.',
  },
  orbit: {
    title: 'Orbit Guide – Co-op, Controls & Gyruss Tribute | BLIP Arcade',
    desc: 'Explore Orbit, a free non-commercial Gyruss tube shooter tribute: 360-degree rim controls, live techno beat, 2P co-op, wave AI, and Konami origins.',
  },
};

/** Three concrete, accurate gameplay & scoring tips for every game guide. */
const PRO_TIPS = {
  serpent: [
    'Herd the golden mouse toward a corner or stone cluster before closing in — chasing straight behind it lets its flood-fill AI slip into open grass.',
    'Follow your own tail in wide loops once you grow long; your tail always vacates the square ahead of you, keeping an escape corridor open.',
    'Queue quick 90-degree turns slightly early — Serpent buffers directional taps so tight zigzags round field stones never drop.',
  ],
  bouncer: [
    'Use your paddle dash right at impact to whip sharp diagonal angles and carve tunnels behind the top rows for runaway clears.',
    'Keep at least one ball alive during multi-ball chaos by tracking the lowest ball first rather than chasing high rebounds.',
    'Target explosive bricks whenever a gap opens — one chain detonation clears stubborn corners and drops fresh power-ups.',
  ],
  defender: [
    'Carve a narrow firing slit through the middle of a shield so you can pick off aliens while staying protected from downward bolts.',
    'Watch the top of the screen for death-ray saucers — their full warning beam gives you time to slide clear and counter-fire for big points.',
    'Trim the outer columns of the formation early; narrowing the swarm slows how fast it reaches the edges and drops closer.',
  ],
  rally: [
    'Hit the ball with the outer third of your bat to send steep cross-court angles that force your opponent to sprint across the court.',
    'Stay near center court after every return — waiting at the top or bottom wall leaves the far corner wide open as the rally speeds up.',
    'Mix flat center returns with sudden edge cuts to break your opponent\'s rhythm on match point.',
  ],
  meteors: [
    'Tap thrust in short bursts instead of holding it down — keeping your drift slow makes threading asteroid fields far safer.',
    'Sweep out for drifting crystals right after clearing a big rock, before alien saucers warp in to contest the center.',
    'Save hyperspace for genuine dead-ends, and use screen wraparound edges to flank saucers from behind.',
  ],
  brawler: [
    'Finish your fighter\'s signature 3-hit combo (like PPK or KKK) — the final strike accelerates to 60% startup inside hitstun and pays a +1,000 style bonus.',
    'Mix your moves instead of repeating one special: throwing a special again within 2 seconds tires it to half damage, while varied attacks build your spirit gauge fast.',
    'Block high against jump-ins and low against sweeps — jump arcs lock at take-off, so a well-timed anti-air uppercut beats predictable leaps every time.',
  ],
  bubbler: [
    'Trap multiple plush monsters before popping — chaining a whole cluster of bubbles in one pop triggers massive fruit and sweet bonuses. Pop again within eight seconds, and do not get touched, and each pop pays more, up to five times.',
    'Use upper ledges to break the plushies\' flanking pincers; their blip-ai platforming has to leap or climb to follow you.',
    'In 2-player co-op, let one player herd monsters into a lane while the partner bubbles and chain-pops the whole wave.',
  ],
  raider: [
    'Use your throttle actively: push forward to wipe out formations before they fan out, then ease back to open wide lanes through bullet spreads.',
    'Save your evasive break for dense boss volleys rather than stray single shots.',
    'In 2-player co-op, split left and right lanes so wingmen cover both flanks without overlapping fire.',
  ],
  adder: [
    'Stay calm and claim the center early, then spiral outward — hugging walls too soon lets rival snakes seal you into a shrinking corner.',
    'Watch for periodic trail gaps opening behind rivals; diving through a fresh gap turns a certain trap into a huge open arena.',
    'Cut smoothly across a rival\'s nose at an angle rather than head-on so their ray-probing steering runs out of room first.',
  ],
  warlock: [
    'Trigger your reveal pulse whenever radar cues or quiet corridors hint at an invisible wraith — never sprint blindly into an unlit intersection.',
    'Use the side wraparound tunnels to escape a pincer when Warlock\'s blip-ai monsters split up to flank you from both ends.',
    'In 2-player co-op, hold perpendicular corridors so you crossfire monsters without crossing each other\'s line of sight.',
  ],
  kubo: [
    'Clear the tricky bottom corners early while the pyramid is still quiet — getting forced down there later with pursuers overhead is perilous.',
    'Lure chasing snakes toward the edge right before hopping onto a waiting balloon; they tumble off the pyramid for a clean board reset.',
    'Plan multi-colour stages in loops so you don\'t accidentally step back over a finished gold cube and flip it off.',
  ],
  coast: [
    'Ease off slightly before blind crests and tight coastal hairpins — staying on the asphalt beats slamming into a roadside palm every time.',
    'Read traffic lanes two cars ahead so you pass cleanly through gaps instead of braking behind slow cruisers.',
    'Try both left and right routes at every fork: some coastal branches reward high-speed sweeps while others test tight rhythm.',
  ],
  orbit: [
    'Keep moving smoothly around the star-tunnel rim while firing inward — stationary ships get caught fast by crossfire swirls.',
    'Chain whole incoming swirls before they settle into orbit to keep your streak multiplier climbing on the techno beat.',
    'Save your heavy cannon blast for dense center clusters or stubborn bosses, and coordinate opposite rim arcs in 2-player co-op.',
  ],
};

/** Each game's marquee trim colour and sprite row in web/marquee.svg (matches web/blip.css). */
const CABINET = {
  serpent: ['#3ec44f', 0], bouncer: ['#1fb7c4', 1], defender: ['#b046d6', 2], rally: ['#e2513a', 3],
  meteors: ['#8e98b3', 4], raider: ['#3a6fe0', 5], brawler: ['#e0362a', 6], bubbler: ['#45b6f0', 7],
  adder: ['#e09a2a', 8], warlock: ['#9a46d6', 9], kubo: ['#fac43c', 10], coast: ['#28b496', 11],
  orbit: ['#ec4894', 12],
};

/** Text for an attribute or element. */
export function esc(s) {
  return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
}

/** One game as the outside world sees it. */
// Descriptive captions for each game's 3 action gallery screenshots (shot-1.png .. shot-3.png).
export const SHOT_CAPTIONS = {
  serpent:  ['Opening arena: threading early food pickups before the tail grows long', 'Stage 2 pace: tighter turns and bonus fruit windows across the board', 'Stage 3 pressure: carving safe corridors with a full-length serpent'],
  bouncer:  ['Stage 1 wall: angling the ball into upper brick pockets', 'Stage 3 formation: juggling power-ups and multi-hit bricks', 'Stage 5 challenge: high-speed rebounds through a dense fortress'],
  defender: ['Wave 1 descent: lining up shots across the marching formation', 'Wave 2 volley: weaving between enemy dive patterns and fire', 'Wave 4 swarm: holding the line as the fleet accelerates'],
  rally:    ['Opening serve: reading paddle angle and spin across the court', 'Mid-match rally: faster rebounds testing reaction at the baseline', 'Match-point pace: tight corner returns at peak ball speed'],
  raider:   ['Sector 1 river: threading canyon banks while refueling over depots', 'Sector 2 narrows: dodging patrolling choppers and river bridges', 'Sector 3 gauntlet: high-speed canyon flight under heavy crossfire'],
  meteors:  ['Wave 1 drift: splitting large boulders with clean thruster taps', 'Wave 2 asteroid field: managing fragments as alien saucers enter', 'Wave 3 chaos: threading tight gaps through a crowded sector'],
  bubbler:  ['Cavern 1: trapping early foes in bubbles and popping chains', 'Cavern 3: riding air currents across multi-tier stone ledges', 'Cavern 6: chaining multi-enemy pops in a tight vertical room'],
  brawler:  ['Opening bout: footsies, pokes, and spacing on the first stage', 'Mid-arcade climb: trading specials and combos in a heated round', 'Late-stage clash: high-stakes defense and counter-hits under pressure'],
  adder:    ['Level 1 grid: steering through early barriers and pickups', 'Level 2 maze: tighter walls demanding split-second turns', 'Level 3 speedrun: navigating narrow lanes at full tempo'],
  warlock:  ['Dungeon Room 1: casting bolts down narrow corridors', 'Dungeon Room 3: kiting pursuing monsters through stone halls', 'Dungeon Room 5: surviving ambushes in a deeper labyrinth'],
  kubo:     ['Stage 1 pyramid: hopping tiles while dodging rolling hazards', 'Stage 4 puzzle: flipping multi-step cubes under faster pursuit', 'Stage 8 gauntlet: using edge discs to lure chasers off the board'],
  coast:    ['Stage 1 highway: carving coastal curves past early traffic', 'Stage 2 sunset stretch: threading tight overtakes at full throttle', 'Stage 3 sprint: holding the racing line through rapid switchbacks'],
  orbit:    ['Wave 1 orbit: locking onto incoming threats around the core', 'Wave 2 siege: rotating cleanly as hazards close from all angles', 'Wave 3 overdrive: surviving dense crossfire in deep space'],
};

export function gameInfo(slug) {
  const game = GAMES.find((g) => g.slug === slug);
  if (!game) throw new Error(`no game ${slug}`);
  const name = game.name.charAt(0) + game.name.slice(1).toLowerCase();
  if (!DESCRIPTION[slug]) throw new Error(`no description of ${slug}: add it to DESCRIPTION`);
  const two = !!game.net; // with a friend, each on their own device
  const controlRows = (game.controls || []).map(([label, keys, alt]) => ({
    label: label.charAt(0) + label.slice(1).toLowerCase(), keys, alt: alt || null,
  }));
  const touchRows = (game.touchControls || []).map(([label, keys]) => ({
    label: label.charAt(0) + label.slice(1).toLowerCase(), keys,
  }));
  const medals = Array.isArray(game.medals) && game.medals.length === 3 ? game.medals : null;
  const controls = controlRows.map((c) => `${c.label}: ${c.keys.join(' ')}${c.alt ? ' or ' + c.alt.join(' ') : ''}`).join('; ');
  const genre = GENRE[slug] || 'Arcade game';
  const tag = TITLE_TAG[slug] || `${genre}, free online`;
  const [trim, marqueeRow] = CABINET[slug] || ['#f4c542', 0];
  const guide = GUIDE[slug];
  const origin = ORIGIN[slug];
  const aiDeep = AI_DEEP[slug];
  const guideSeo = GUIDE_SEO[slug];
  const tips = PRO_TIPS[slug];
  const shotCaptions = SHOT_CAPTIONS[slug];
  if (!guide || !origin || !aiDeep || !guideSeo || !tips || !shotCaptions) throw new Error(`no guide/origin/aiDeep/guideSeo/tips/shots data for ${slug}`);
  const shots = shotCaptions.map((caption, i) => ({
    file: `shot-${i + 1}.png`,
    url: `${SITE}${slug}/shot-${i + 1}.png`,
    caption,
  }));
  return {
    slug, name, genre, two, controls, controlRows, touchRows, medals, coop: COOP.has(slug), trim, marqueeRow, guide, origin, aiDeep, guideSeo, tips, shots,
    keywords: KEYWORDS[slug] || `${genre.toLowerCase()}, free browser arcade game`,
    url: `${SITE}${slug}/`, guideUrl: `${SITE}games/${slug}/`, image: `${SITE}${slug}/share.jpg`,
    title: `${name} \u2013 ${tag} | ${SITE_NAME}`,
    description: DESCRIPTION[slug],
  };
}

export const SLUGS = GAMES.map((g) => g.slug);
