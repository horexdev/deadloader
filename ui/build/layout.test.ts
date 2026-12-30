// @vitest-environment node
// Measured in a real browser: the names of Activity's columns stand over their columns, and the likes and the date of a
// catalog card are under the pointer for their tooltips while the whole card still opens the mod.
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { browserPath, openBrowser, type Page } from './browser';

const path = browserPath();

const SIZES = [
  { width: 1280, height: 800 },
  { width: 960, height: 600 },
];

/** For every column: how far its name stands from its cells in the first row, left and right. */
const OFFSETS = `(() => {
  const edges = (row) => [...row.children].map((cell) => {
    const box = cell.getBoundingClientRect();
    return [box.left, box.right];
  });
  const names = edges(document.querySelector('.act-head'));
  const cells = edges(document.querySelector('.act-row'));
  return names.length === cells.length
    ? names.map(([left, right], i) => Math.max(Math.abs(left - cells[i][0]), Math.abs(right - cells[i][1])))
    : [names.length, cells.length];
})()`;
const SCROLLBAR = `(() => {
  const list = document.querySelector('.act-body [data-virtual-viewport]');
  return list.offsetWidth - list.clientWidth;
})()`;

describe.skipIf(path === undefined && !process.env.CI)('small things of the layout', { timeout: 120_000 }, () => {
  let page: Page;

  beforeAll(async () => {
    page = await openBrowser(path ?? 'google-chrome');
  }, 120_000);

  afterAll(async () => {
    await page?.close();
  }, 30_000);

  it.each(SIZES)('the names of Activity’s columns stand over the columns, with a scrollbar and without: $width', async (size) => {
    await page.open('#/activity', size, `document.querySelector('.act-row')`);
    expect(await page.run(SCROLLBAR)).toBeGreaterThan(0);
    for (const tab of [0, 1, 2]) {
      await page.run(`document.querySelectorAll('.dl-tab')[${tab}].click()`);
      await page.until(`document.querySelectorAll('.dl-tab')[${tab}].getAttribute('aria-selected') === 'true' && document.querySelector('.act-row')`);
      await page.until(`Math.max(...${OFFSETS}) < 1`).catch(() => undefined);
      expect(Math.max(...(await page.run<number[]>(OFFSETS))), `tab ${tab}`).toBeLessThan(1);
    }
    // One entry fits: no scrollbar.
    await page.run(`(() => {
      const field = document.querySelector('.act-filters input[type="search"]');
      field.value = document.querySelector('.act-row').lastElementChild.textContent;
      field.dispatchEvent(new Event('input', { bubbles: true }));
    })()`);
    await page.until(`document.querySelector('.act-row') && ${SCROLLBAR} === 0`);
    expect(Math.max(...(await page.run<number[]>(OFFSETS)))).toBeLessThan(1);
  });

  it.each(SIZES)('the likes and the date of a card can be pointed at, and the whole card opens the mod: $width', async (size) => {
    const DATED = `[...document.querySelectorAll('.dl-card')].find((card) => card.querySelector('.dl-card__status:not([class*="is-"])'))`;
    for (const part of ['.dl-card__likes', '.dl-card__status', '.dl-card__author', '.dl-card__thumb']) {
      await page.open('#/catalog', size, DATED);
      await page.run(`${DATED}.querySelector('.dl-card__meta').scrollIntoView({ block: 'end' })`);
      const place = `(() => {
        const box = ${DATED}.querySelector('${part}').getBoundingClientRect();
        return document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
      })()`;
      const pointed = await page.run<boolean>(`${DATED}.querySelector('${part}').contains(${place})`);
      expect(pointed, part).toBe(part === '.dl-card__likes' || part === '.dl-card__status');
      const href = await page.run(`${DATED}.querySelector('a').getAttribute('href')`);
      await page.run(`${place}.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }))`);
      await page.until(`location.hash === '${href}'`);
    }
  });
});
