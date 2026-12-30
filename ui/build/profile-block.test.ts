// @vitest-environment node
// The foot of the sidebar with and without the buttons of the profile, measured in a real browser: the navigation stays
// where it is, and nothing is pushed out of reach.
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { browserPath, openBrowser, type Page } from './browser';

const path = browserPath();

/** The sidebar in use: the overlay while it is open. */
const SIDEBAR = `(document.querySelector('.dl-sidebar--overlay') ?? document.querySelector('.dl-sidebar'))`;
const APPLY = `${SIDEBAR}.querySelector('.dl-waiting .dl-btn--primary')`;

const NAVIGATION = `[...${SIDEBAR}.querySelectorAll('.dl-sidebar__nav a')].map((item) => {
  const box = item.getBoundingClientRect();
  return [item.getAttribute('href'), box.left, box.top, box.width, box.height];
})`;

/** The links and buttons of the sidebar that can't be clicked where they are, or after scrolling to them. */
const unreachable = (scroll: boolean) => `[...${SIDEBAR}.querySelectorAll('a, button')].filter((control) => {
  if (${scroll}) control.scrollIntoView({ block: 'nearest' });
  const box = control.getBoundingClientRect();
  const hit = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
  return !hit || !control.contains(hit) || box.left < 0 || box.right > ${SIDEBAR}.getBoundingClientRect().right;
}).map((control) => control.getAttribute('aria-label') ?? control.textContent.trim())`;

const VIEWS = [
  { name: 'the whole sidebar', size: { width: 1280, height: 800 }, overlay: false, scroll: false },
  { name: 'the icons', size: { width: 960, height: 600 }, overlay: false, scroll: false },
  { name: 'the sidebar over the page', size: { width: 960, height: 600 }, overlay: true, scroll: false },
  { name: 'the smallest window at a zoom of 200 %', size: { width: 480, height: 300 }, overlay: false, scroll: true },
];

describe.skipIf(path === undefined && !process.env.CI)('the foot of the sidebar', { timeout: 120_000 }, () => {
  let page: Page;

  beforeAll(async () => {
    page = await openBrowser(path ?? 'google-chrome');
  }, 120_000);

  afterAll(async () => {
    await page?.close();
  }, 30_000);

  it.each(VIEWS)('moves no item of the navigation and hides none when the buttons go: $name', async ({ size, overlay, scroll }) => {
    await page.open('?scenario=library-waiting#/library', size, `document.querySelector('.dl-row') && ${APPLY}`);
    if (overlay) {
      await page.run(`document.querySelector('.dl-sidebar__head button').click()`);
      await page.until(`document.querySelector('.dl-sidebar--overlay')`);
    }
    const before = await page.run(NAVIGATION);
    expect(await page.run(unreachable(scroll))).toEqual([]);
    await page.run(`${SIDEBAR}.scrollTop = 0`);

    await page.run(`(${APPLY}.focus({ preventScroll: true }), ${APPLY}.click())`);
    await page.until(`!${APPLY}`);
    await page.until(`document.activeElement.getAttribute('aria-haspopup') === 'listbox'`);
    await page.run(`${SIDEBAR}.scrollTop = 0`);
    expect(await page.run(NAVIGATION)).toEqual(before);
    expect(await page.run(unreachable(scroll))).toEqual([]);
  });

  it.each(VIEWS)('and the strip of notices leave each other alone: $name', async ({ size, overlay, scroll }) => {
    await page.open('?scenario=library-waiting#/library', size, `document.querySelector('.dl-row') && ${APPLY}`);
    await page.run(`document.querySelectorAll('.dl-toast__close').forEach((close) => close.click())`);
    await page.until(`document.querySelectorAll('.dl-toast').length === 0`);
    if (overlay) {
      await page.run(`document.querySelector('.dl-sidebar__head button').click()`);
      await page.until(`document.querySelector('.dl-sidebar--overlay')`);
    }
    const places = `[...${SIDEBAR}.querySelectorAll('a, button')].map((control) => {
      const box = control.getBoundingClientRect();
      return [box.left, box.top, box.width, box.height];
    })`;
    const before = await page.run(places);
    await page.run(`(() => {
      __mock.notice({ kind: 'damaged_files', files: ['haze_midnight_bloom_pak01_dir.vpk'] });
      __mock.notice({ kind: 'swept', files: 3 });
    })()`);
    await page.until(`document.querySelectorAll('.dl-toast:not([hidden])').length === 2`);
    expect(await page.run(places)).toEqual(before);
    expect(await page.run(unreachable(scroll))).toEqual([]);
    // The strip begins where the docked sidebar ends.
    const [strip, side] = await page.run<[number, number]>(
      `[document.querySelector('.dl-toast-stack').getBoundingClientRect().left, document.querySelector('.dl-sidebar').getBoundingClientRect().right]`,
    );
    expect(strip).toBeGreaterThanOrEqual(side);
  });

  it('leads from the status line to the game’s settings, from the sidebar over the page too', async () => {
    await page.open('#/library', { width: 960, height: 600 }, `document.querySelector('.dl-row')`);
    await page.run(`document.querySelector('.dl-sidebar__head button').click()`);
    await page.until(`document.querySelector('.dl-sidebar--overlay')`);
    await page.run(`document.querySelector('.dl-status a').click()`);
    await page.until(`!document.querySelector('.dl-sidebar--overlay') && document.querySelector('.st-row')`);
    expect(await page.run('location.hash')).toBe('#/settings/game');
  });
});
