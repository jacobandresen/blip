// Draws the pixel pictures beside the names on the machines' marquees: one sheet, web/marquee.svg, a 18 x 14 cell for
// each game in the order below, which web/blip.css (--marquee-row) follows. Each picture faces right; the CSS mirrors
// the one after the name. The ink outline is added here.
//
//   node tools/make_marquee_art.mjs

import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const COLOURS = {
  w: '#fff4de', y: '#ffc83c', o: '#ff8a2b', r: '#e8402f', p: '#ff6fb0', v: '#8d4be0', b: '#3f7bf0', c: '#5fe0f5',
  g: '#46c552', d: '#1f7a3c', s: '#a9b2c8', n: '#8a5630', k: '#1d1530',
};
const OUTLINE = COLOURS.k;
const [W, H] = [16, 12];

const PICTURES = {
  serpent: [
    '................', '.........gggg...', '........ggwkgg..', '........ggggggr.', '........gggg..rr', '........ggg.....',
    '.dgg....ggg.....', 'dggggg..ggg.....', 'dgddgggggg......', 'dg..ddggg.......', 'gd..............', '................',
  ],
  bouncer: [
    'rrrr.oooo.yyyy..', 'rrrr.oooo.yyyy..', '................', '..gggg.cccc.....', '..gggg.cccc..w..', '.............w..',
    '...........w....', '........rww.....', '........wrw.....', '........wwr.....', '.....bbbbbbbbb..', '.....cccccccccc.',
  ],
  defender: [
    '..p........p....', '...p......p.....', '..pppppppppp....', '.ppkkppppkkpp...', '.ppkwppppkwpp...', 'pppppppppppppp..',
    'p.pppppppppp.p..', 'p.p........p.p..', '...ppp..ppp.....', '................', '.......c........', '.......c........',
  ],
  rally: [
    '....rrrr........', '...rrrrrr.......', '..rrrrrrrr......', '..rrrrrrrr...ww.', '..rrrrrrrr..wwww', '..rrrrrrrr..wwww',
    '...rrrrrr....ww.', '...nrrrr........', '..nnn...........', '.nnn............', 'nnn.............', 'nn..............',
  ],
  meteors: [
    '.......ssss.....', '.....ssssssss...', 'o...sswssssss...', '.oo.swsssskksss.', 'yy..ssssskkksss.', '.ooossssskkssss.',
    'o.yysssssssssss.', '..oossksssssss..', 'yo...skkssssks..', '..o...sssssss...', '........sss.....', '................',
  ],
  raider: [
    '.s.....ss.......', '.ss....sss......', '.sss...wsss.....', '..ss....ssss....', '..ssssssssssss.r', '.wssssssssccccrr',
    '.wssssssssccccrr', '..ssssssssssss.r', '..ss....ssss....', '.sss...wsss.....', '.ss....sss......', '.s.....ss.......',
  ],
  brawler: [
    '................', '.....rrrrrrr....', '...rrrwwrrrrr...', '.w.rrwrrrrrrrr.y', 'wwwrrrrrrrrrrr..', 'wwwrrrrrrrrrrryy',
    'wwwrrrrrrrrrrr..', 'wwwrrkrrrrrrrr.y', '.w.rrrkkkkrrr...', '...rrrrrrrrr....', '.....rrrrr......', '................',
  ],
  bubbler: [
    '......gg........', '....rrrrrr......', '...rryrryrr.....', '..rrrrrrrrrr.cc.', '...gwwggwwg.c..c', '...gwkggwkg.c..c',
    '..ggwkggwkgg.cc.', '.ggggggggpgg....', 'gg.gwwwwwwg...c.', 'g..gwwwwwwg.....', '...ggggggg......', '...oo...oo......',
  ],
  adder: [
    '................', 'oooooooo........', 'oyyyyyyo........', '......yo........', '......yo........', '......yo....y...',
    '......yo....yy..', '......yyyyyyyyy.', '......oooooooyyy', '............yy..', 'cccccccccc..y...', '................',
  ],
  warlock: [
    '......vv........', '.....vvv........', '....vvvvv....y..', '....vyvvv...yyy.', '...vvvvvv....y..', '...vvvyvv...n...',
    '..vvvvvvvv.n....', 'yyyyyyyyyyyn....', '.vvvvvvvvvvv....', '...wkwwkw.n.....', '...wwwwww.n.....', '....wwww..n.....',
  ],
  rounds: [
    '.....yy...ww....', '....yyyy..r.....', '.....r....r.....', '.....rrrrrr.....', '..sss.r..r.sss..', '.swwwsr.r.swwws.',
    'swwwwwrr.swwwwws', 'swwrrrrr.swwrwws', 'swwwwws..swwwwws', '.swwws....swwws.', '..sss......sss..', '................',
  ],
  kubo: [
    '.......yy.......', '.....yyyyyy.....', '...yyyyyyyyyy...', '.yyyyyyyyyyyyyy.', '.ooyyyyyyyyyyrr.', '.oooooyyyyrrrrr.',
    '.ooooooorrrrrrr.', '.ooooooorrrrrrr.', '.ooooooorrrrrrr.', '...oooookrrrr...', '.....ooorrr.....', '.......or.......',
  ],
  coast: [
    '................', '................', '......cc........', '.....cc.c.......', '....cc...c......', '.rrrrrrrrrrrrr..',
    'rrrrrrrrrrrrrryy', 'rwwwwwwwwwwwwwr.', 'rrkkkrrrrrkkkrr.', '..ksk.....ksk...', '..kkk.....kkk...', '................',
  ],
  orbit: [
    '................', '.........w......', '....pppp.....w..', '..ppppppppp..yy.', '.ppppvvppppyyy..', '.pppvvpppyyypp..',
    '.pppppyyyypppp..', '.ppyyyyppvvppp..', 'yyyypppvvpppp...', 'yy.pppppppppp...', '....pppppp......', '..w.............',
  ],
};

/** The cells of picture `rows` by colour, with ink where an empty cell touches a filled one. */
function cells(name, rows) {
  if (rows.length !== H || rows.some((r) => r.length !== W)) throw new Error(`${name}: a picture is ${W} x ${H}`);
  const at = (x, y) => (rows[y]?.[x] ?? '.') !== '.';
  const out = new Map();
  const add = (colour, x, y) => out.set(colour, [...(out.get(colour) ?? []), [x + 1, y + 1]]);
  for (let y = -1; y <= H; y++) for (let x = -1; x <= W; x++) {
    if (at(x, y)) { add(COLOURS[rows[y][x]], x, y); continue; }
    if ([-1, 0, 1].some((dy) => [-1, 0, 1].some((dx) => at(x + dx, y + dy)))) add(OUTLINE, x, y);
  }
  return out;
}

const pictures = Object.entries(PICTURES).map(([name, rows], row) => {
  const paths = [...cells(name, rows)].map(([colour, list]) => {
    // Runs of neighbours in one row are one rectangle.
    let d = '';
    for (let i = 0; i < list.length;) {
      const [x, y] = list[i];
      let n = 1;
      while (list[i + n]?.[1] === y && list[i + n][0] === x + n) n++;
      d += `M${x} ${y + row * (H + 2)}h${n}v1h-${n}z`;
      i += n;
    }
    return `<path fill="${colour}" d="${d}"/>`;
  });
  return `<!-- ${name} -->${paths.join('')}`;
});
const height = pictures.length * (H + 2);
const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W + 2} ${height}" width="${W + 2}" height="${height}" shape-rendering="crispEdges">
${pictures.join('\n')}
</svg>
`;
writeFileSync(fileURLToPath(new URL('../web/marquee.svg', import.meta.url)), svg);
console.log(`web/marquee.svg: ${pictures.length} pictures, ${svg.length} bytes`);
