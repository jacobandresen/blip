// Shared plumbing for the browser suites: a static server over web/, headless browsers, and the waits they need.

import { openContext } from './engine.mjs';
export { playAnimationsAt } from './engine.mjs';
import { createFileServer, listenOn, WEB_DIR } from './server.mjs';

export { createFileServer, listenOn, WEB_DIR };

/** Wait for the game's first frame. A minute: a game boots slowly while the other test lane loads the machine. */
export function gameReady(page, timeout = 60000) {
  return page.waitForFunction(() => document.documentElement.hasAttribute('data-game-ready'), null, { timeout });
}

/** Wait for a navigation (from a click, say) to reach `url`. */
export function arrivedAt(page, url, opts) {
  return page.waitForURL(url, opts);
}

/** Drop `n` coins through the page's coin button. */
export function insertCoins(page, n = 1) {
  return page.evaluate((n) => { for (let i = 0; i < n; i++) document.getElementById('insert-coin-btn').click(); }, n);
}

/** Wait until the arcade has laid out its machines. */
export function arcadeArranged(page) {
  return page.waitForFunction(() => !document.documentElement.hasAttribute('data-cabinet-arranging'));
}

/** The arcade has laid out its aisle and focused a machine whose Start can be pressed. */
export function machineReady(page) {
  return page.waitForFunction(() => document.querySelector('.card-focused .machine-start') &&
    !document.documentElement.hasAttribute('data-cabinet-arranging'));
}

export const PHONE = { width: 390, height: 844 };
export const DESKTOP = { width: 1280, height: 800 };

/** Make a page a phone, as Chrome's device mode does: its metrics, touch, and the notch's safe-area insets. */
export async function emulatePhone(page, { width = PHONE.width, height = PHONE.height, scale = 2, touch = true, insets = null } = {}) {
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: scale, mobile: touch,
    screenOrientation: width > height ? { type: 'landscapePrimary', angle: 90 } : { type: 'portraitPrimary', angle: 0 } });
  await cdp.send('Emulation.setTouchEmulationEnabled', { enabled: touch });
  if (insets) await cdp.send('Emulation.setSafeAreaInsetsOverride', { insets });
  return cdp;
}

/** A browser page that is a phone of the given size (see emulatePhone), with its CDP session. */
export async function openPhone(t, { width = PHONE.width, height = PHONE.height } = {}, emulation = {}) {
  const touch = emulation.touch ?? true;
  const handle = await openPage(t, { hasTouch: touch, viewport: { width, height } });
  return { ...handle, cdp: await emulatePhone(handle.page, { width, height, ...emulation }) };
}

/** The arcade with a machine ready to start; touch below 700px wide. */
export async function openArcade(t, { width = DESKTOP.width, height = DESKTOP.height, touch = width < 700, fullscreen = false, query = '', reduce = false, capabilities = null } = {}) {
  const { page, origin } = await openPage(t, { hasTouch: touch, viewport: { width, height } });
  if (reduce) await page.emulateMedia({ reducedMotion: 'reduce' });
  if (fullscreen) await page.addInitScript(() => localStorage.setItem('blip-fullscreen', '1'));
  if (capabilities) await page.addInitScript((values) => {
    for (const [name, value] of Object.entries(values)) Object.defineProperty(navigator, name, { configurable: true, value });
  }, capabilities);
  await page.goto(`${origin}/index.html${query}`);
  await machineReady(page);
  return { page, origin };
}

export async function openPage(t, opts = {}) {
  const handle = await startPage(opts);
  t.after(async () => {
    await handle.close();
  });
  return handle;
}

export async function startPage(opts = {}) {
  const server = createFileServer();
  await listenOn(server, 0);
  let handle;
  try { handle = await openContext(opts); }
  catch (error) { await new Promise((r) => server.close(r)); throw error; }
  return {
    ...handle, server, origin: `http://127.0.0.1:${server.address().port}`,
    async close() {
      await handle.close();
      await new Promise((r) => server.close(r));
    },
  };
}
