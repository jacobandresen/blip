// The manual: its book on the fascia, the chapters it opens to, and
// the printed leaves.
//
//   node --test test/manual.mjs        (after npm run build:web)

import test from 'node:test';
import assert from 'node:assert/strict';
import { openPage, openPhone, playAnimationsAt, DESKTOP } from './lib/harness.mjs';
import { GAME_SLUGS } from './lib/games.mjs';

// The book's flights and page turns, four times as fast: these tests check where things go, not how long it takes.
playAnimationsAt(4);

for (const width of [1280, 390]) {
  test(`the book flies out of its pocket and back at ${width}px`, async (t) => {
    // It reads the flight while it is in the air: at its own speed.
    playAnimationsAt(1);
    t.after(() => playAnimationsAt(4));
    const { page, origin } = await openPage(t, 'chromium', { viewport: { width, height: 900 } });
    await page.goto(`${origin}/index.html`);
    const book = page.locator('#manual-book');
    assert.ok((await book.boundingBox()).x > width / 2, 'the book is stored on the right of the fascia');

    // The next flight, caught in the page the frame it starts (a round trip per step lost it under load): its first
    // and last frames, and the pocket then. It starts and ends as the book standing in the holder.
    const nextFlight = () => page.evaluate(() => new Promise((resolve) => {
      const look = () => {
        const book = document.querySelector('.manual-transit'), flying = book && book.getAnimations()[0];
        if (!flying) return requestAnimationFrame(look);
        const was = flying.currentTime;
        flying.pause();
        const at = (time) => { flying.currentTime = time; const r = book.getBoundingClientRect(); return { left: r.left, top: r.top, width: r.width }; };
        const first = at(0), last = at(flying.effect.getComputedTiming().endTime - 1);
        flying.currentTime = was;
        flying.play();
        const p = document.getElementById('manual-book').getBoundingClientRect();
        resolve({ first, last, pocket: { left: p.left, top: p.top, width: p.width } });
      };
      look();
    }));
    const atPocket = (frame, pocket) =>
      Math.abs(frame.left - pocket.left) < 1 && Math.abs(frame.top - pocket.top) < 1 && Math.abs(frame.width - pocket.width) < 1;

    let flight = nextFlight();
    await book.click();
    let f = await flight;
    assert.ok(atPocket(f.first, f.pocket), 'it leaves from the pocket');
    await page.waitForFunction(() => !document.getElementById('manual-overlay').inert);
    assert.equal(await book.evaluate((el) => getComputedStyle(el).visibility), 'hidden', 'the pocket is empty while it is open');

    flight = nextFlight();
    await page.getByRole('button', { name: 'Close manual', exact: true }).click();
    f = await flight;
    assert.ok(atPocket(f.last, f.pocket), 'it returns to the pocket');
    await page.waitForFunction(() => document.getElementById('manual-overlay').hidden);
    assert.equal(await book.evaluate((el) => getComputedStyle(el).visibility), 'visible');
    assert.equal(await book.evaluate((el) => document.activeElement === el), true, 'focus returns to the book');
    assert.equal(await page.locator('.manual-transit').count(), 0);
  });
}

test('with reduced motion the book opens and closes without a flight', async (t) => {
  const { page, origin } = await openPage(t, 'chromium', { viewport: { width: 1280, height: 900 } });
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto(`${origin}/index.html`);
  await page.locator('#manual-book').click();
  assert.equal(await page.locator('.manual-transit').count(), 0);
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => document.getElementById('manual-overlay').hidden);
  assert.equal(await page.locator('#manual-book').evaluate((el) => getComputedStyle(el).visibility), 'visible');
});

for (const [slug, title] of [['about', 'about blip'], ['controls', 'controls'], ['history', 'history']]) {
  test(`/${slug}.html opens the manual at its ${slug} chapter`, async (t) => {
    const { page, origin } = await openPage(t, 'chromium', { viewport: { width: 1280, height: 844 } });
    await page.goto(`${origin}/${slug}.html`);
    await page.waitForFunction(() => !document.getElementById('manual-overlay').hidden);
    assert.equal((await page.locator('#manual-book-title').textContent()).toLowerCase(), title);
  });
}

const SLUGS = [...GAME_SLUGS].sort();

async function openManual(t, query, { width = 1280, height = 844 } = {}) {
  const { page, origin } = await openPage(t, 'chromium', { hasTouch: width < 700, viewport: { width, height } });
  await page.goto(`${origin}/index.html?manual=${query}`);
  await page.waitForFunction(() => document.querySelector('.manual-page-content .manual-leaf-sheet')
    && document.getElementById('manual-page-count').textContent.split('/')[1].trim() !== '01'
    && !document.getElementById('manual-overlay').inert);
  // On a wide screen the book lands closed, its front cover up; open it.
  if (width > 700) {
    await page.locator('.manual-cover-closed').click();
    await page.waitForFunction(() => !document.querySelector('.manual-cover') && !document.getElementById('manual-overlay').inert);
  }
  return page;
}

for (const [width, height] of [[1280, 844], [390, 844], [320, 720]]) {
  test(`every printed leaf fits its paper at ${width}px`, async (t) => {
    const page = await openManual(t, 'about', { width, height });
    const wide = width > 700;
    const book = await page.evaluate(() => {
      const open = document.querySelector('.manual-open-book').getBoundingClientRect();
      return {
        centered: Math.abs(open.left + open.width / 2 - innerWidth / 2) < 2,
        inFront: Number(getComputedStyle(document.getElementById('manual-overlay')).zIndex) >= 10000,
        leaves: Number(document.getElementById('manual-page-count').textContent.split('/')[1]),
      };
    });
    assert.deepEqual({ centered: book.centered, inFront: book.inFront }, { centered: true, inFront: true });
    assert.ok(book.leaves > 3, `the manual is split into leaves, got ${book.leaves}`);

    while (await page.locator('#manual-prev').isEnabled()) await page.locator('#manual-prev').click();

    let portraits = 0, shown = 0;
    for (;;) {
      await page.waitForTimeout(wide ? 120 : 60);
      const spread = await page.evaluate(() => [...document.querySelectorAll('.manual-open-page')].flatMap((pageEl) => {
        const sheet = pageEl.querySelector('.manual-leaf-sheet:not(.manual-endpaper)');
        if (!sheet || pageEl.closest('.manual-flip, .manual-flip-cover') || getComputedStyle(pageEl).display === 'none') return [];
        const content = sheet.parentElement, box = sheet.getBoundingClientRect(), range = document.createRange();
        range.selectNodeContents(sheet);
        const text = [...range.getClientRects()].filter((r) => r.width && r.height);
        return [{
          scrolls: sheet.scrollHeight > sheet.clientHeight + 1 || content.scrollHeight > content.clientHeight + 1,
          textInside: text.every((r) => r.left >= box.left - 1 && r.right <= box.right + 1 && r.bottom <= box.bottom + 1),
          portraits: [...content.querySelectorAll('img.operator-photo')].map((img) =>
            `${getComputedStyle(img).filter.includes('grayscale(1)')}`),
        }];
      }));
      for (const leaf of spread) {
        assert.equal(leaf.scrolls, false, 'a leaf scrolls');
        assert.equal(leaf.textInside, true, 'a leaf\'s text leaves the page');
        for (const portrait of leaf.portraits) assert.equal(portrait, 'false', 'operator photos are printed in colour');
        portraits += leaf.portraits.length;
        shown++;
      }
      if (!(await page.locator('#manual-next').isEnabled())) break;
      await page.locator('#manual-next').click();
    }
    const expected = wide ? book.leaves - 1 : await page.evaluate(() => manualPages.filter((leaf) => !leaf.filler || leaf.note).length);
    assert.ok(shown >= expected, `every leaf was seen: ${shown} of ${expected}`);
    assert.ok(portraits > 0, 'the operators appear in the manual');
  });
}

test('the contents are inside the front cover only; turning a page leaves content on both sides', async (t) => {
  const page = await openManual(t, 'about');
  const left = () => page.evaluate(() => ({
    contents: getComputedStyle(document.querySelector('.manual-left-contents')).display !== 'none',
    leaf: document.querySelector('#manual-left-content .manual-leaf-sheet') !== null,
    folio: document.getElementById('manual-left-folio').textContent,
  }));
  assert.equal((await left()).contents, false, 'a chapter spread has no contents');
  assert.equal((await left()).leaf, true, 'its left page is a leaf');

  await page.locator('#manual-contents-tab').click();
  await page.waitForFunction(() => document.getElementById('manual-page-count').textContent.startsWith('01'));
  assert.deepEqual((await left()).contents, true, 'the Contents tab goes back to the front cover');

  await page.locator('#manual-next').click();
  await page.waitForFunction(() => document.querySelectorAll('.manual-flip').length === 0);
  const turned = await left();
  assert.equal(turned.contents, false, 'turning the page takes the contents away');
  assert.equal(turned.leaf && Number(turned.folio) > 0, true, 'a numbered leaf takes its place');
});

for (const slug of SLUGS) {
  test(`${slug} gets a spread: its screen in colour and a blurb on the left, its controls on the right`, async (t) => {
    const page = await openManual(t, 'controls');
    await page.evaluate((game) => showManualPage(manualGameStarts[game], 0), slug);
    await page.waitForFunction((game) => document.querySelector(`#manual-left-content [data-manual-game="${game}"]`), slug);
    // under the full suite's load the screenshot can still be on its way (measured 2026-12-05: one game in a run)
    await page.waitForFunction(() => document.querySelector('#manual-left-content .manual-figure img')?.naturalWidth > 0, null, { timeout: 10000 }).catch(() => {});
    const spread = await page.evaluate(() => {
      const figure = document.querySelector('#manual-left-content .manual-figure img');
      const blurb = document.querySelector('#manual-left-content .manual-game-blurb');
      return {
        screenshot: figure && figure.naturalWidth > 0,
        colour: figure && !getComputedStyle(figure).filter.includes('grayscale'),
        blurb: blurb ? blurb.textContent.length : 0,
        caption: document.querySelector('#manual-left-content figcaption')?.textContent.startsWith('Fig. '),
        controls: document.querySelectorAll('#manual-page-content [data-side="right"] .keytable tr').length,
        sides: [document.querySelector('#manual-left-content [data-side]')?.dataset.side,
          document.querySelector('#manual-page-content [data-side]')?.dataset.side],
      };
    });
    assert.deepEqual({ ...spread, blurb: spread.blurb > 60, controls: spread.controls > 0 },
      { screenshot: true, colour: true, blurb: true, caption: true, controls: true, sides: ['left', 'right'] });
  });
}

test('turning a page lifts a leaf that comes to rest, and the book is whole afterwards', async (t) => {
  const page = await openManual(t, 'about');
  await page.locator('#manual-prev').click();
  await page.waitForSelector('.manual-flip');
  await page.waitForFunction(() => document.querySelectorAll('.manual-flip, .manual-flip-cover').length === 0);
  assert.equal(await page.locator('#manual-page-content').count(), 1, 'one right-hand page');
  assert.equal(await page.locator('.manual-open-page').count(), 2, 'two pages, no leftovers of the turn');
});

test('a swipe across the open book turns its pages, left for next and right for previous', async (t) => {
  const { page, origin, cdp } = await openPhone(t);
  await page.goto(`${origin}/index.html?manual=about`);
  await page.waitForFunction(() => document.querySelector('.manual-page-content .manual-leaf-sheet')
    && document.getElementById('manual-page-count').textContent.split('/')[1].trim() !== '01'
    && !document.getElementById('manual-overlay').inert);
  const leaf = async () => Number((await page.locator('#manual-page-count').textContent()).split('/')[0]);
  const box = await page.locator('.manual-open-book').boundingBox();
  const y = box.y + box.height / 2;
  const swipe = async (from, to) => {
    await cdp.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ id: 1, x: box.x + box.width * from, y }] });
    await cdp.send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: [{ id: 1, x: box.x + box.width * to, y }] });
    await cdp.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [{ id: 1, x: box.x + box.width * to, y }] });
    await page.waitForTimeout(400);
  };
  const first = await leaf();
  await swipe(0.8, 0.2);
  assert.equal(await leaf(), first + 1, 'a left swipe turns to the next page');
  await swipe(0.2, 0.8);
  assert.equal(await leaf(), first, 'a right swipe turns back');
});

test('on a phone the handwritten note is still a page of the book', async (t) => {
  const page = await openManual(t, 'controls', { width: 390, height: 844 });
  for (let turns = 0; turns < 60 && !(await page.locator('.manual-open-page .manual-note-card').count()); turns++) {
    await page.locator('#manual-next').click();
    await page.waitForTimeout(60);
  }
  assert.equal(await page.locator('.manual-open-page .manual-note-card').count(), 1, 'turning pages reaches the note');
});

test('the second notes page carries a handwritten note, taped near the foot and signed Jacob Andresen', async (t) => {
  const page = await openManual(t, 'controls');
  await page.evaluate(() => {
    const second = manualPages.map((leaf, index) => (leaf.filler ? index : -1)).filter((index) => index >= 0)[1];
    showManualPage(second, 0);
  });
  await page.waitForSelector('.manual-open-page .manual-note-card');
  await page.evaluate(() => document.fonts.ready);
  const note = await page.evaluate(() => {
    const card = document.querySelector('.manual-note-card').getBoundingClientRect();
    const sheet = document.querySelector('.manual-note-card').closest('.manual-open-page').getBoundingClientRect();
    return {
      body: document.querySelector('.manual-note-body').textContent,
      regards: document.querySelector('.manual-note-regards').textContent,
      signature: document.querySelector('.manual-signature').textContent,
      lines: Math.round(document.querySelector('.manual-note-body').getBoundingClientRect().height / 34),
      nearFoot: sheet.bottom - card.bottom < 110 && card.top > sheet.top + sheet.height * 0.4,
      insidePage: card.left >= sheet.left && card.right <= sheet.right,
      fonts: [document.fonts.check("25px Caveat"), document.fonts.check("58px 'Mrs Saint Delafield'", 'Jacob Andresen')],
      notes: document.querySelectorAll('.manual-note-card').length,
    };
  });
  assert.deepEqual(note, {
    body: 'Blip Arcade is a tribute to the golden age of arcade games. I hope you enjoy this as much as I enjoyed playing the old games.',
    regards: 'Kind regards,',
    signature: 'Jacob Andresen',
    lines: 3,
    nearFoot: true,
    insidePage: true,
    fonts: [true, true],
    notes: 1,
  });
});

test('chapter 3 is called The golden age, and lists each studio', async (t) => {
  const page = await openManual(t, 'history');
  const names = await page.evaluate(() => ({
    contents: document.querySelector('.manual-contents [data-chapter="history"] span').textContent.replace(/\s+/g, ' ').trim(),
    heading: document.querySelector('.manual-subchapter-title')?.textContent,
    studios: document.querySelectorAll('#manual-studio-contents button').length,
  }));
  assert.deepEqual(names, { contents: '3 The golden age', heading: 'THE GOLDEN AGE', studios: 6 });
});

for (const [width, height] of [[1920, 1080], [1440, 900], [1366, 768], [1280, 844], [1280, 720], [1180, 820], [1024, 600], [768, 1024], [390, 844], [360, 640], [320, 568]]) {
  test(`the operators fill exactly one page at ${width}x${height}: six cards, the last for you, and a pitch`, async (t) => {
    const page = await openManual(t, 'about', { width, height });
    const index = await page.evaluate(() => {
      const found = manualPages.map((leaf, i) => (leaf.operators ? i : -1)).filter((i) => i >= 0);
      showManualPage(found[0], 0);
      return { found, last: manualPages.length - 1 };
    });
    assert.deepEqual(index.found, [index.last], 'the operators are the last page, and the only one');
    await page.waitForSelector('.manual-operators');
    const roster = await page.evaluate(() => {
      const section = document.querySelector('.manual-operators');
      const sheet = section.closest('.manual-leaf-sheet');
      return {
        title: section.querySelector('.manual-operators-title').textContent,
        introShown: getComputedStyle(section.querySelector('.manual-operators-intro')).display !== 'none',
        cards: [...section.querySelectorAll('td.operator .operator-name')].map((name) => name.textContent),
        pitch: section.querySelector('.operators-pitch').textContent,
        scrolls: sheet.scrollHeight > sheet.clientHeight + 1,
        photos: [...section.querySelectorAll('.operator-photo')].every((photo) => {
          const r = photo.getBoundingClientRect(), card = photo.closest('.operator').getBoundingClientRect();
          return r.width > 8 && r.width <= card.width / 2 && r.bottom <= card.bottom;
        }),
        textFits: [...section.querySelectorAll('.operator, .operators-pitch')].every((box) => {
          const r = box.getBoundingClientRect(), page = sheet.getBoundingClientRect();
          return r.left >= page.left && r.right <= page.right && r.bottom <= page.bottom;
        }),
      };
    });
    assert.equal(roster.title, 'The operators');
    if (height >= 844) assert.equal(roster.introShown, true, 'an introduction sits under the title');
    assert.deepEqual(roster.cards, ['Jacob Andresen', 'Björn Harrtell', 'Claude', 'Copilot', 'Codex', 'You?']);
    assert.match(roster.pitch, /HELP WANTED/);
    assert.match(roster.pitch, /github\.com\/jacobandresen\/blip/);
    assert.deepEqual({ scrolls: roster.scrolls, textFits: roster.textFits, photos: roster.photos }, { scrolls: false, textFits: true, photos: true },
      'every card, photo and the pitch sit inside the one page');
  });
}

test('the contents list The operators at its page', async (t) => {
  const page = await openManual(t, 'about');
  const entry = await page.evaluate(() => {
    const button = document.querySelector('[data-chapter="operators"]');
    return { enabled: !button.disabled, page: Number(button.dataset.page), last: manualPages.length - 1 };
  });
  assert.deepEqual(entry, { enabled: true, page: entry.last, last: entry.last });
});

test('page turns vary and never repeat the style just used', async (t) => {
  const page = await openManual(t, 'controls');
  await page.evaluate(() => {
    window.__flips = [];
    const animate = HTMLElement.prototype.animate;
    HTMLElement.prototype.animate = function (...args) {
      if (this.classList.contains('manual-flip')) window.__flips.push(args[1].duration);
      return animate.apply(this, args);
    };
  });
  for (let turn = 0; turn < 7; turn++) {
    await page.locator('#manual-next').click();
    await page.waitForTimeout(1100);
  }
  const durations = await page.evaluate(() => window.__flips);
  assert.equal(durations.length, 7);
  assert.ok(new Set(durations).size >= 3, `three kinds of turn were used: ${durations}`);
  durations.slice(1).forEach((ms, i) => assert.notEqual(ms, durations[i], `turn ${i + 2} repeated the style of turn ${i + 1}`));
});

for (const [width, height] of [[1280, 800], [800, 600], [390, 844]]) {
  test(`a torn corner keeps every word readable at ${width}px`, async (t) => {
    const page = await openManual(t, 'controls', { width, height });
    const torn = await page.evaluate(() => manualPages.findIndex((leaf) => leaf.torn));
    assert.ok(torn >= 0, 'one leaf is torn');
    await page.evaluate((index) => showManualPage(index, 0), torn);
    await page.waitForFunction(() => document.querySelector('.manual-open-right[data-torn]'));
    await page.waitForTimeout(500);
    const result = await page.evaluate(() => {
      const tear = document.querySelector('.manual-open-right .manual-tear').getBoundingClientRect();
      const hits = [];
      const walker = document.createTreeWalker(document.getElementById('manual-page-content'), NodeFilter.SHOW_TEXT);
      for (let node = walker.nextNode(); node; node = walker.nextNode()) {
        if (!node.textContent.trim()) continue;
        const range = document.createRange();
        range.selectNodeContents(node);
        for (const r of range.getClientRects()) {
          if (r.width && r.height && r.right > tear.left && r.left < tear.right && r.bottom > tear.top && r.top < tear.bottom) hits.push(node.textContent.trim().slice(0, 30));
        }
      }
      return { visible: tear.width > 20 && tear.height > 20, hits };
    });
    assert.equal(result.visible, true, 'the missing corner shows');
    assert.deepEqual(result.hits, [], 'text runs into the missing corner');
  });
}

test('on a wide screen the book lands closed, its cover swings open about the spine, and the book is whole again at the end', async (t) => {
  const { page, origin } = await openPage(t, 'chromium', { viewport: DESKTOP });
  await page.goto(`${origin}/index.html`);
  await page.waitForSelector('.card-focused');
  await page.waitForTimeout(1500);
  await page.evaluate(() => {
    window.__covers = 0;
    new MutationObserver(() => { if (document.querySelector('.manual-cover')) window.__covers++; })
      .observe(document.getElementById('manual-overlay'), { childList: true, subtree: true });
  });
  await page.evaluate(() => document.getElementById('manual-book').click());
  await page.waitForSelector('.manual-cover-closed', { timeout: 8000 });
  assert.equal(await page.evaluate(() => getComputedStyle(document.querySelector('.manual-open-book')).opacity), '0', 'closed, it is only the book');
  await page.keyboard.press('Enter');
  await page.waitForFunction(() => !document.querySelector('.manual-cover') && !document.getElementById('manual-overlay').inert, null, { timeout: 8000 });
  assert.ok(await page.evaluate(() => window.__covers) >= 1, 'a cover swung open');
  assert.equal(await page.locator('.manual-cover').count(), 0, 'the cover is gone once it lies open');
  assert.equal(await page.evaluate(() => getComputedStyle(document.querySelector('.manual-open-left')).visibility), 'visible', 'the left page is back');
});

for (const [width, height] of [[1280, 800], [390, 844]]) {
  test(`the torn leaf is torn on its back too, at the other foot, at ${width}px`, async (t) => {
    const page = await openManual(t, 'controls', { width, height });
    const wide = width > 700;
    const torn = await page.evaluate(() => manualPages.findIndex((leaf) => leaf.torn === 'br'));
    assert.ok(torn >= 0 && await page.evaluate((i) => manualPages[i + 1].torn, torn) === 'bl', 'the next page is the leaf\'s back');
    await page.evaluate(([index, step]) => showManualPage(index + step, 0), [torn, wide ? 2 : 1]);
    await page.waitForFunction(() => document.querySelector('.manual-open-page[data-torn="bl"]'));
    await page.waitForTimeout(500);
    const result = await page.evaluate(() => {
      const holder = document.querySelector('.manual-open-page[data-torn="bl"]');
      const tear = holder.querySelector('.manual-tear').getBoundingClientRect(), sheet = holder.getBoundingClientRect();
      const hits = [];
      const walker = document.createTreeWalker(holder, NodeFilter.SHOW_TEXT);
      for (let node = walker.nextNode(); node; node = walker.nextNode()) {
        if (!node.textContent.trim() || node.parentElement.closest('.manual-folio, .manual-turn, button')) continue;
        const range = document.createRange();
        range.selectNodeContents(node);
        for (const r of range.getClientRects()) {
          if (r.width && r.height && r.right > tear.left && r.left < tear.right && r.bottom > tear.top && r.top < tear.bottom) hits.push(node.textContent.trim().slice(0, 30));
        }
      }
      return { atLeftFoot: Math.abs(tear.left - sheet.left) < 2 && Math.abs(tear.bottom - sheet.bottom) < 2, visible: tear.width > 20, hits };
    });
    assert.deepEqual([result.atLeftFoot, result.visible], [true, true]);
    assert.deepEqual(result.hits, [], 'text runs into the missing corner');
  });
}
