// @vitest-environment node
// With notices on screen, no control is under them and nothing covers them: measured in a real browser.
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { browserPath, openBrowser, type Page } from './browser';

const path = browserPath();

const CONTROLS = 'a[href], button, input, select, textarea, [tabindex]:not([tabindex="-1"]), [role="menuitem"]';

/** The strip and, for a grid of points on it, what else lies there. */
const MEASURE = `(() => {
  const strip = document.querySelector('.dl-toast-stack');
  const box = strip.getBoundingClientRect();
  const under = new Set();
  const over = new Set();
  const name = (e) => (e.getAttribute('aria-label') || e.textContent || e.className).trim().slice(0, 60);
  for (let y = Math.ceil(box.top) + 1; y < box.bottom; y += 6) {
    for (let x = Math.ceil(box.left) + 1; x < box.right; x += 6) {
      const stack = document.elementsFromPoint(x, y);
      if (!strip.contains(stack[0])) over.add(name(stack[0]));
      for (const element of stack) {
        const control = element.closest(${JSON.stringify(CONTROLS)});
        if (control && !strip.contains(control) && !control.contains(strip)) under.add(name(control));
      }
    }
  }
  return { under: [...under], over: [...over], height: box.height, width: box.width, bottom: box.bottom, right: box.right };
})()`;

interface Measured {
  under: string[];
  over: string[];
  height: number;
  width: number;
  bottom: number;
  right: number;
}

const NOTICES = `(() => {
  __mock.notice({ kind: 'damaged_files', log_id: 'app-1', files: [
    { id: 'a1b2', mod_name: 'Midnight Bloom', archive_name: 'haze_midnight_bloom_pak01_dir.vpk' },
  ] });
  __mock.notice({ kind: 'swept', files: 3 });
})()`;

/** Where the things at the top of the page and in the panel are. */
const PLACES = (selectors: string[]) => `${JSON.stringify(selectors)}.map((selector) => {
  const element = document.querySelector(selector);
  if (!element) throw new Error('no ' + selector);
  const box = element.getBoundingClientRect();
  return [selector, Math.round(box.left), Math.round(box.top)];
})`;

const SCREENS = [
  {
    name: 'the Library with the details open',
    address: '#/library/gb-710003',
    ready: `document.querySelector('.dl-row') && document.querySelector('aside .foot')`,
    fixed: ['main h1', '.dl-row', 'aside .foot'],
    scroller: '.list .viewport',
    zoomed: true,
  },
  {
    name: 'the Library with a banner over the list',
    address: '?scenario=library-game-missing#/library',
    ready: `document.querySelector('.dl-row') && document.querySelector('.main > .dl-banner')`,
    fixed: ['main h1', '.main > .bar', '.dl-row'],
    scroller: '.list .viewport',
    zoomed: false,
  },
  {
    name: 'Downloads',
    address: '?scenario=downloads#/downloads',
    ready: `document.querySelector('.queue .rows')`,
    fixed: ['main h1', '.queue .rows'],
    scroller: '.scroll',
    zoomed: false,
  },
  {
    name: 'Settings',
    address: '#/settings/network',
    ready: `document.querySelector('.st-row')`,
    fixed: ['main h1', '.st-nav', '.st-row'],
    scroller: '.st-content',
    zoomed: true,
  },
  {
    name: 'Activity with an entry open',
    address: '#/activity',
    ready: `document.querySelector('.act-row')`,
    prepare: `document.querySelector('.act-row').click()`,
    prepared: `document.querySelector('.act-aside__foot')`,
    fixed: ['main h1', '.act-row', '.act-aside__foot'],
    scroller: '.act-body [data-virtual-viewport]',
    zoomed: false,
  },
] as const;

const SIZES = [
  { width: 1280, height: 800 },
  { width: 960, height: 600 },
];
/** The smallest window at a zoom of 200 %. */
const ZOOMED = { width: 480, height: 300 };

describe.skipIf(path === undefined && !process.env.CI)('the strip of notices', { timeout: 120_000 }, () => {
  let page: Page;

  beforeAll(async () => {
    page = await openBrowser(path ?? 'google-chrome');
  }, 120_000);

  afterAll(async () => {
    await page?.close();
  }, 30_000);

  for (const screen of SCREENS) {
    for (const size of screen.zoomed ? [...SIZES, ZOOMED] : SIZES) {
      it(`covers no control and moves nothing: ${screen.name}, ${size.width} × ${size.height}`, async () => {
        await page.open(screen.address, size, screen.ready);
        if ('prepare' in screen) {
          await page.run(screen.prepare);
          await page.until(screen.prepared);
        }
        // What the start found is not what is measured.
        await page.run(`document.querySelectorAll('.dl-toast__close').forEach((close) => close.click())`);
        await page.until(`document.querySelectorAll('.dl-toast').length === 0`);
        // Zoomed so far, the panel has to end above the strip: its footer goes up with it.
        const fixed = size === ZOOMED ? ['main h1'] : [...screen.fixed];
        const scroller = JSON.stringify(screen.scroller);
        await page.run(`document.querySelector(${scroller}).scrollTop = 40`);
        const scrolled = await page.run<number>(`document.querySelector(${scroller}).scrollTop`);
        const before = await page.run(PLACES(fixed));

        await page.run(NOTICES);
        await page.until(`document.querySelectorAll('.dl-toast:not([hidden])').length === 2`);

        const strip = await page.run<Measured>(MEASURE);
        expect(strip.under).toEqual([]);
        expect(strip.over).toEqual([]);
        expect(strip.height).toBeGreaterThanOrEqual(96);
        expect(strip.width).toBeGreaterThan(300);
        expect(Math.round(strip.bottom)).toBe(size.height);
        expect(await page.run(PLACES(fixed))).toEqual(before);
        expect(await page.run<number>(`document.querySelector(${scroller}).scrollTop`)).toBe(scrolled);
      });
    }
  }
});
