// @vitest-environment node
// A banner of the catalog is as high as its text: the column it is in must not squeeze it. Measured in a real browser.
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { browserPath, openBrowser, type Page } from './browser';

const path = browserPath();

/** How far the text ends above the banner's lower edge, and whether it is whole at the top. */
const MEASURE = `(() => {
  const banner = document.querySelector('main .dl-banner');
  const box = banner.getBoundingClientRect();
  const text = banner.querySelector('.dl-banner__text').getBoundingClientRect();
  return { above: text.top - box.top, below: box.bottom - text.bottom };
})()`;

const SCREENS = [
  { name: 'GameBanana has trouble', address: '?scenario=catalog-rate-limited#/catalog' },
  { name: 'offline', address: '?scenario=catalog-offline#/catalog' },
  { name: 'a mod page while offline', address: '?scenario=catalog-offline#/catalog/mod/700000' },
];
const SIZES = [
  { width: 960, height: 600 },
  // The smallest window at a zoom of 200 %.
  { width: 480, height: 300 },
];

describe.skipIf(path === undefined && !process.env.CI)('the banners of the catalog', { timeout: 120_000 }, () => {
  let page: Page;

  beforeAll(async () => {
    page = await openBrowser(path ?? 'google-chrome');
  }, 120_000);

  afterAll(async () => {
    await page?.close();
  }, 30_000);

  for (const screen of SCREENS) {
    for (const size of SIZES) {
      it(`hold their text: ${screen.name}, ${size.width} × ${size.height}`, async () => {
        await page.open(screen.address, size, `document.querySelector('main .dl-banner__text')`);
        const { above, below } = await page.run<{ above: number; below: number }>(MEASURE);
        // The banner's padding is 8 px.
        expect(above).toBeGreaterThanOrEqual(8);
        expect(below).toBeGreaterThanOrEqual(8);
      });
    }
  }
});
