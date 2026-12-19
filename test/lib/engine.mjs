// Launches Chromium through Playwright for the browser suites.

import { readFileSync } from 'node:fs';
import { chromium } from 'playwright';
import { chromiumBinary } from './chromium-binary.mjs';
import { blipNetSource } from './blip-net.mjs';

// One browser per set of launch flags, shared by every test of a test file (a process): launching Chromium for each
// test was most of the suites' time. Each test still gets a context of its own, so storage never leaks between
// tests; the browsers close after the file's last test.
const browsers = new Map();

// How fast the pages' CSS and web animations play, for suites that only wait out transitions (playAnimationsAt).
let animationRate = 1;

/** Play every animation in the pages this test file opens `rate` times as fast: for suites whose waits are a shell's
 * transitions, not frames they measure. */
export function playAnimationsAt(rate) { animationRate = rate; }
if (process.env.NODE_TEST_CONTEXT) {
  const { after } = await import('node:test');
  after(() => Promise.all([...browsers.values()].map(async (browser) => (await browser).close().catch(() => {}))));
}

async function launchBrowser(headless, args) {
  const browser = await chromium.launch({ headless, args, executablePath: chromiumBinary() });
  // BLIP_DECK names a local build of blip-deck (its dist/blip-deck.js): every context the tests open uses it in place
  // of the tagged one from jsDelivr, to try a new deck before it is released. No service worker, which would fetch
  // the deck itself, past the route.
  // blip-net: the tagged file from the test cache, or BLIP_NET's local build (test/lib/blip-net.mjs).
  const net = await blipNetSource(), newContextNet = browser.newContext.bind(browser);
  browser.newContext = async (options) => {
    const context = await newContextNet(options);
    await context.route(/\/blip-net@[^/]+\/dist\/blip-net\.js$/, (route) => route.fulfill({ contentType: 'text/javascript', body: net }));
    return context;
  };
  if (process.env.BLIP_DECK) {
    const deck = readFileSync(process.env.BLIP_DECK, 'utf8'), newContext = browser.newContext.bind(browser);
    browser.newContext = async (options) => {
      const context = await newContext({ ...options, serviceWorkers: 'block' });
      await context.route(/\/blip-deck@[^/]+\/dist\/blip-deck\.js$/, (route) => route.fulfill({ contentType: 'text/javascript', body: deck }));
      return context;
    };
  }
  return browser;
}

/** A fresh context and page on the shared browser. `close()` closes the context; `browser` is the shared one. */
export async function openContext({ headless = true, hasTouch = false, viewport, deviceScaleFactor, userAgent, isMobile, newDay = false } = {}) {
  // Background throttling off, so a headless page that is never "visible" keeps running the game loop.
  const args = ['--disable-backgrounding-occluded-windows', '--disable-renderer-backgrounding',
    '--disable-background-timer-throttling', '--mute-audio'];
  // BLIP_TEST_GPU=1 draws WebGL on the machine's GPU instead of in software (SwiftShader).
  if (process.env.BLIP_TEST_GPU === '1') args.push('--use-gl=angle', '--use-angle=gl-egl', '--ignore-gpu-blocklist', '--enable-gpu');
  args.push(hasTouch ? '--touch-events=enabled' : '--touch-events=disabled');
  if (!hasTouch) args.push('--blink-settings=primaryHoverType=2,availableHoverTypes=2,primaryPointerType=1,availablePointerTypes=1');

  // Outside node --test (a tool such as css_check), a browser of its own, closed with the page.
  const shared = Boolean(process.env.NODE_TEST_CONTEXT);
  const key = JSON.stringify([headless, args]);
  if (shared && !browsers.has(key)) browsers.set(key, launchBrowser(headless, args));
  const browser = shared ? await browsers.get(key) : await launchBrowser(headless, args);
  const context = await browser.newContext({ hasTouch, ...(viewport ? { viewport } : {}),
    ...(deviceScaleFactor === undefined ? {} : { deviceScaleFactor }), ...(userAgent ? { userAgent } : {}),
    ...(isMobile === undefined ? {} : { isMobile }) });
  const page = await context.newPage();
  // Today's game already won, so the arcade opens at its first machine whatever the date; `newDay` leaves it to play.
  if (!newDay) await page.addInitScript(() => {
    const d = new Date();
    try { localStorage.setItem('blip-today', JSON.stringify({ day: Date.UTC(d.getFullYear(), d.getMonth(), d.getDate()) / 864e5, row: 1 })); } catch (e) {}
  });
  if (animationRate !== 1) {
    const session = await context.newCDPSession(page);
    await session.send('Animation.enable');
    await session.send('Animation.setPlaybackRate', { playbackRate: animationRate });
  }
  return { browser, context, page, close: () => (shared ? context : browser).close().catch(() => {}) };
}
