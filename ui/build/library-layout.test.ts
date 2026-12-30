// @vitest-environment node
// The Library in a real browser: the tool row is one line and stays put in every language, a mod that is switched does
// not move under the pointer, and nothing in the details or a row is squeezed or cut away.
import { readdirSync } from 'node:fs';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { browserPath, openBrowser, type Page } from './browser';

const path = browserPath();
const LANGUAGES = readdirSync(new URL('../src/i18n/locales', import.meta.url), { withFileTypes: true })
  .filter((entry) => entry.isDirectory())
  .map((entry) => entry.name);
const SIZES = [
  { width: 1280, height: 800 },
  { width: 960, height: 600 },
];
const LIST = `document.querySelector('.dl-row:not(.skeleton) .dl-row__sub')`;
const PANEL = `document.querySelector('aside .foot')`;

const LAYOUT = `(() => {
  const box = (selector) => {
    const { left, top, right, bottom } = document.querySelector(selector).getBoundingClientRect();
    return { left, top, right, bottom };
  };
  const cut = (selector) =>
    [...document.querySelectorAll(selector)].filter((e) => e.scrollWidth > e.clientWidth + 1).map((e) => e.textContent.trim());
  const bar = box('.main > .bar');
  const main = box('.main');
  const filters = [...document.querySelectorAll('.main > .bar [role=radio]')].map((e) => e.getBoundingClientRect());
  const buttons = [...document.querySelectorAll('.header button')].map((e) => e.getBoundingClientRect());
  const search = document.querySelector('.bar input').getBoundingClientRect();
  return {
    top: bar.top,
    height: bar.bottom - bar.top,
    lines: new Set(filters.map((f) => f.top)).size,
    room: main.right - Math.max(...filters.map((f) => f.right), ...buttons.map((b) => b.right)),
    search: search.width,
    title: document.querySelector('h1').clientWidth >= document.querySelector('h1').scrollWidth,
    cut: [...cut('.bar [role=radio]'), ...cut('.header .dl-btn'), ...cut('.dl-section__head')],
    sideways: document.querySelector('.list .viewport').scrollWidth - document.querySelector('.list .viewport').clientWidth,
  };
})()`;

interface Layout {
  top: number;
  height: number;
  lines: number;
  room: number;
  search: number;
  title: boolean;
  cut: string[];
  sideways: number;
}

describe.skipIf(path === undefined && !process.env.CI)('the Library', { timeout: 120_000 }, () => {
  let page: Page;

  beforeAll(async () => {
    page = await openBrowser(path ?? 'google-chrome');
  }, 120_000);

  afterAll(async () => {
    await page?.close();
  }, 30_000);

  const speak = (language: string) =>
    page.run(`import('/src/i18n/index.ts').then((i18n) => i18n.setLanguage(${JSON.stringify(language)}))
      .then(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))))`);

  for (const size of SIZES) {
    it(`has its tools in one line that stays put, in every language, ${size.width} × ${size.height}`, async () => {
      const tops = new Set<number>();
      const heights = new Set<number>();
      for (const address of ['#/library', '#/library/gb-710002']) {
        await page.open(address, size, address.includes('gb') ? `${LIST} && ${PANEL}` : LIST);
        for (const language of LANGUAGES) {
          await speak(language);
          const layout = await page.run<Layout>(LAYOUT);
          const where = `${language}, ${address}`;
          tops.add(layout.top);
          heights.add(layout.height);
          expect(layout.lines, where).toBe(1);
          expect(layout.room, where).toBeGreaterThanOrEqual(12);
          expect(layout.search, where).toBeGreaterThanOrEqual(64);
          expect(layout.title, where).toBe(true);
          expect(layout.cut, where).toEqual([]);
          expect(layout.sideways, where).toBe(0);
        }
      }
      expect([...tops]).toHaveLength(1);
      expect([...heights]).toHaveLength(1);
    });
  }

  it('leaves room to search in the smallest window at a zoom of 200 %, where the filter takes a line of its own', async () => {
    await page.open('#/library', { width: 480, height: 300 }, LIST);
    for (const language of ['ru', 'es-419', 'pl']) {
      await speak(language);
      const layout = await page.run<Layout>(LAYOUT);
      expect(layout.search, language).toBeGreaterThanOrEqual(150);
      expect(layout.room, language).toBeGreaterThanOrEqual(12);
      expect(layout.cut, language).toEqual([]);
    }
  });

  it('keeps the rows where they are while mods are switched', async () => {
    await page.open('#/library', { width: 960, height: 600 }, LIST);
    const places = () =>
      page.run(`[...document.querySelectorAll('.dl-row')].map((row) => [row.querySelector('.dl-row__name').textContent, row.getBoundingClientRect().top])`);
    const before = await places();
    await page.run(`(async () => {
      const list = document.querySelector('.list .viewport');
      list.dispatchEvent(new PointerEvent('pointerenter'));
      for (const at of [1, 3, 0]) {
        document.querySelectorAll('.dl-row .dl-switch__input')[at].click();
        await new Promise((resolve) => setTimeout(resolve, 60));
      }
    })()`);
    await page.until(`document.querySelectorAll('.dl-row.is-off').length >= 3`);
    expect(await places()).toEqual(before);
    await page.run(`document.querySelector('.list .viewport').dispatchEvent(new PointerEvent('pointerleave'))`);
    await page.until(`document.querySelectorAll('section.part:first-child .dl-row.is-off').length === 0`);
  });

  /** What has no room: a link, a button or a sentence that is cut or leaves its box. Names may end in an ellipsis. */
  const cramped = (root: string) => `(() => {
    const root = document.querySelector('${root}');
    const right = root.getBoundingClientRect().right;
    const all = [...root.querySelectorAll('.versions, .versions .link, .versions .note, .versions .row, .versions .dl-btn, .dl-dialog__foot .dl-btn, .dl-dialog__title')];
    return all.filter((e) => e.scrollWidth > e.clientWidth + 1 || e.getBoundingClientRect().right > right).map((e) => e.className + ': ' + e.textContent.trim());
  })()`;

  for (const size of SIZES) {
    it(`shows the variants of a mod, one or several, in every language, ${size.width} × ${size.height}`, async () => {
      const link = (root: string) => page.run(`document.querySelector('${root} .versions .link').click()`);
      const ticks = (root: string) => page.until(`document.querySelector('${root} .versions input[type=checkbox]')`);
      const look = async (root: string, where: string) => {
        for (const language of LANGUAGES) {
          await speak(language);
          expect(await page.run<string[]>(cramped(root)), `${language}, ${where}`).toEqual([]);
        }
      };
      await page.open('?scenario=library-versions#/library/gb-710003', size, PANEL);
      await ticks('aside');
      await look('aside', 'the details with two on');
      const rows = await page.run<number[]>(`[...document.querySelectorAll('aside .versions .row')].map((row) => row.offsetHeight)`);
      expect(new Set(rows).size, 'the rows are as high with the buttons as without').toBeLessThanOrEqual(2);
      expect(Math.max(...rows) - Math.min(...rows)).toBeLessThanOrEqual(1);
      await link('aside');
      await page.until(`document.querySelector('aside .versions input[type=radio]')`);
      await look('aside', 'the details with one on');

      const row = `[...document.querySelectorAll('.dl-btn--primary')].at(-1)`;
      await page.open('?scenario=downloads-choice#/downloads', size, `document.querySelector('.dl-btn--primary')`);
      await page.run(`${row}.click()`);
      await page.until(`document.querySelector('.dl-dialog .versions')`);
      await look('.dl-dialog', 'the choice of one');
      await link('.dl-dialog');
      await ticks('.dl-dialog');
      await page.run(`[...document.querySelectorAll('.dl-dialog .versions input:not(:checked)')][0].click()`);
      await look('.dl-dialog', 'the choice of several');
    });
  }

  it('squeezes and cuts nothing in the panels, also when they have to scroll', async () => {
    const size = { width: 960, height: 420 };
    await page.open('?scenario=library-parts#/library/gb-710003', size, PANEL);
    // The choice of a variant and the parts have the height of their rows.
    const boxes = await page.run<number[][]>(
      `[...document.querySelectorAll('aside .box')].map((box) => [box.clientHeight, [...box.children].reduce((sum, row) => sum + row.offsetHeight, 0)])`,
    );
    expect(boxes).toHaveLength(2);
    for (const [height, rows] of boxes) {
      expect(height).toBe(rows);
      expect(height).toBeGreaterThan(40);
    }
    const sections = await page.run<number[][]>(`[...document.querySelectorAll('aside .section')].map((e) => [e.clientHeight, e.scrollHeight])`);
    for (const [height, content] of sections) {
      expect(height).toBe(content);
    }
    const sideways = `(() => { const body = document.querySelector('aside .body'); return body.scrollWidth - body.clientWidth; })()`;
    expect(await page.run<number>(sideways)).toBe(0);
    await page.open('?scenario=library-overlaps#/library/gb-710005', size, `document.querySelector('[data-opens]')`);
    await page.run(`document.querySelector('[data-opens]').click()`);
    await page.until(`document.querySelector('aside .pair')`);
    expect(await page.run<number>(sideways)).toBe(0);
  });
});
