import { describe, expect, it } from 'vitest';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

// The colours of the app: warm white, near-black and green; yellow warns, red is for errors and deleting. They live in
// tokens.css, flat, and stay readable on every surface.
const src = join(process.cwd(), 'src');
const read = (...path: string[]): string => readFileSync(join(src, ...path), 'utf8');
const files = readdirSync(src, { recursive: true, encoding: 'utf8' })
  .map((file) => file.replaceAll('\\', '/'))
  .filter((file) => /\.(css|svelte|svg)$/.test(file));
const styles = files.filter((file) => !file.endsWith('.svg'));
const tokens = read('theme', 'tokens.css');
const components = read('theme', 'components.css');

function hex(token: string): string {
  const value = new RegExp(`--${token}:\\s*(#[0-9a-f]{6});`).exec(tokens)?.[1];
  if (value === undefined) {
    throw new Error(`--${token} is not a plain #rrggbb colour in tokens.css`);
  }
  return value;
}

function channels(colour: string): [number, number, number] {
  const at = (start: number): number => parseInt(colour.slice(start, start + 2), 16) / 255;
  return [at(1), at(3), at(5)];
}

function luminance(colour: string): number {
  const [r, g, b] = channels(colour).map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)) as [number, number, number];
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(a: string, b: string): number {
  const [x, y] = [luminance(a), luminance(b)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

/** Blue-violet to pink, unless so pale or dark that no hue is left to see. */
function isViolet(colour: string): boolean {
  const [r, g, b] = channels(colour);
  const max = Math.max(r, g, b);
  const spread = max - Math.min(r, g, b);
  if (spread < 0.02) {
    return false;
  }
  const sector = max === r ? ((g - b) / spread + 6) % 6 : max === g ? (b - r) / spread + 2 : (r - g) / spread + 4;
  return sector * 60 > 230 && sector * 60 < 345;
}

/** Pairs of tokens under `least`, as "text on surface 4.2". */
function tooClose(front: string[], back: string[], least: number): string[] {
  return front.flatMap((f) =>
    back
      .map((b) => ({ pair: `${f} on ${b}`, ratio: contrast(hex(f), hex(b)) }))
      .filter(({ ratio }) => ratio < least)
      .map(({ pair, ratio }) => `${pair} ${ratio.toFixed(2)}`),
  );
}

const SURFACES = ['bg-chrome', 'bg-app', 'surface', 'surface-raised', 'surface-hover', 'surface-sunken'];
const SOFT = ['success-soft', 'warning-soft', 'danger-soft', 'info-soft'];

describe('the colours', () => {
  it('are flat: the only gradient is the mask that fades a long description out', () => {
    const found = files.flatMap((file) =>
      read(file)
        .split('\n')
        .filter((line) => /gradient/i.test(line))
        .map((line) => `${file}: ${line.trim()}`),
    );
    expect(found).toEqual(['screens/catalog/Description.svelte: mask-image: linear-gradient(to bottom, #000 80%, transparent);']);
  });

  it('have no violet or pink left', () => {
    const found = files.flatMap((file) =>
      [...read(file).matchAll(/#[0-9a-f]{6}\b/gi)].filter(([colour]) => isViolet(colour.toLowerCase())).map(([colour]) => `${file}: ${colour}`),
    );
    expect(found).toEqual([]);
  });

  it('come from the tokens: no component or screen writes its own', () => {
    const found = styles
      .filter((file) => file !== 'theme/tokens.css')
      .flatMap((file) => {
        // Numeric entities and links in the markup are no colours: only declarations count.
        const css = file.endsWith('.css') ? read(file) : (/<style>([\s\S]*)<\/style>/.exec(read(file))?.[1] ?? '');
        return [...css.matchAll(/^.*:.*(?:#[0-9a-f]{3,8}\b|\b(?:rgb|hsl)a?\().*$/gim)].map(([line]) => `${file}: ${line.trim()}`);
      })
      .filter((line) => !line.includes('mask-image'));
    expect(found).toEqual(['theme/components.css: .dl-card__badges .dl-badge { box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.35); }']);
  });

  it('are used by names that exist', () => {
    const all = styles.map((file) => read(file)).join('\n');
    const defined = new Set([...all.matchAll(/(--[\w-]+)\s*[:=]/g)].map((match) => match[1]));
    const missing = [...all.matchAll(/var\((--[\w-]+)\)/g)].map((match) => match[1]).filter((name) => !defined.has(name));
    expect([...new Set(missing)]).toEqual([]);
  });

  it('are the background of the window before the page paints, so it doesn’t flash', () => {
    const startup = readFileSync(join(process.cwd(), '..', 'crates', 'app', 'src', 'startup.rs'), 'utf8');
    const [, r, g, b] = /background_color\(tauri::window::Color\(0x(\w\w), 0x(\w\w), 0x(\w\w), 0xff\)\)/.exec(startup) ?? [];
    expect(`#${r}${g}${b}`).toBe(hex('bg-app'));
  });
});

describe('contrast', () => {
  it('is at least 4.5 : 1 for every text colour on every surface', () => {
    const text = ['ink', 'ink-muted', 'ink-subtle', 'active-text', 'success', 'warning', 'danger', 'info'];
    expect(tooClose(text, [...SURFACES, 'surface-pressed', ...SOFT], 4.5)).toEqual([]);
  });

  it('is at least 4.5 : 1 for the text of filled buttons in every state', () => {
    expect(tooClose(['on-primary'], ['primary', 'primary-hover', 'primary-pressed'], 4.5)).toEqual([]);
    expect(tooClose(['on-danger'], ['danger', 'danger-hover', 'danger-pressed'], 4.5)).toEqual([]);
  });

  it('is at least 3 : 1 for the borders of controls and the focus ring', () => {
    expect(tooClose(['line-strong', 'focus'], SURFACES, 3)).toEqual([]);
  });

  it('is at least 3 : 1 for the switch that is on, and for the knob on it', () => {
    expect(tooClose(['active', 'active-hover'], [...SURFACES, 'surface-pressed'], 3)).toEqual([]);
    expect(tooClose(['active', 'active-hover', 'active-pressed'], ['ink'], 3)).toEqual([]);
  });
});

describe('what a colour means', () => {
  /** The declarations of the first rule whose selector list contains exactly `selector`. */
  function rule(selector: string, css = components): string {
    for (const [, selectors = '', body = ''] of css.replace(/\/\*[\s\S]*?\*\//g, '').matchAll(/([^{}]+)\{([^{}]*)\}/g)) {
      if (selectors.split(',').some((one) => one.trim() === selector)) {
        return body;
      }
    }
    throw new Error(`no rule for ${selector}`);
  }

  it('the main button and Play are the same warm white', () => {
    for (const button of ['.dl-btn--primary', '.dl-btn--play']) {
      expect(rule(button)).toMatch(/background: var\(--primary\)/);
      expect(rule(button)).toMatch(/color: var\(--on-primary\)/);
    }
  });

  it('a switch that is on is green with a light knob; a checkbox and a radio are warm white with a dark mark', () => {
    expect(rule('.dl-switch__input:checked + .dl-switch__track')).toMatch(/background: var\(--active\)/);
    expect(rule('.dl-switch__input:checked + .dl-switch__track .dl-switch__thumb')).toMatch(/background: var\(--ink\)/);
    expect(rule('.dl-check__input:checked + .dl-check__box')).toMatch(/background: var\(--ink\).*color: var\(--on-primary\)/);
    expect(rule('.dl-variant__radio:checked + .dl-variant__dot')).toMatch(/background: var\(--ink\)/);
    expect(rule('.dl-variant__radio:checked + .dl-variant__dot::after')).toMatch(/background: var\(--on-primary\)/);
  });

  it('a switch that can’t be used stays grey under the pointer', () => {
    const lively = [...components.matchAll(/^(\.dl-switch:(?:hover|active) \S*checked\S* .*)\{[^}]*--active/gm)].map((match) => match[1] ?? '');
    expect(lively).toHaveLength(2);
    expect(lively.filter((selectors) => selectors.split(',').some((one) => !one.includes(':checked:enabled')))).toEqual([]);
  });

  it.each([
    ['the page in the sidebar', '.dl-nav-item[aria-current="page"]', components],
    ['a library row', '.dl-row.is-selected', components],
    ['a tab', '.dl-tab[aria-selected="true"]', components],
    ['a segment', '.dl-seg__item[aria-checked="true"]', components],
    ['a request in Activity', '.act-row[aria-current="true"]', read('screens', 'activity', 'activity.css')],
    ['a step of the first start', '.wz-step[data-s="current"]', read('wizard', 'wizard.css')],
    ['a profile', '.pf-row.is-sel', read('screens', 'profiles', 'ProfileRow.svelte').split('<style>')[1] ?? ''],
  ])('%s that is selected is a plain raised fill: no stripe, no coloured border', (_what, selector, css) => {
    const body = rule(selector, css);
    expect(body).toMatch(/background:\s*var\(--surface-raised\)/);
    expect(body).not.toMatch(/box-shadow|border(?!-color:\s*transparent)/);
    expect(css).not.toContain(`${selector}::before`);
    expect(css).not.toContain(`${selector}::after`);
  });

  it('the icon of a dialog is yellow only when it warns and red only when it deletes', () => {
    expect(rule('.dl-dialog__icon')).toMatch(/color: var\(--ink-muted\)/);
    expect(rule('.dl-dialog--warning .dl-dialog__icon')).toMatch(/color: var\(--warning\)/);
    expect(rule('.dl-dialog--danger .dl-dialog__icon')).toMatch(/color: var\(--danger\)/);
  });

  it('the profile that is in the game says so in green, one that is not yet in yellow', () => {
    expect(rule('.dl-profile__state')).toMatch(/color: var\(--active-text\)/);
    expect(rule('.dl-profile__state--pending')).toMatch(/color: var\(--warning\)/);
  });

  it('a badge is never a tinted pill: only its text takes the colour', () => {
    const badges = [...components.matchAll(/\.dl-badge[\w-]*\s*\{([^}]*)\}/g)].map((match) => match[1] ?? '').join('\n');
    expect(badges).toContain('--badge-bg: var(--surface-raised)');
    expect(badges).not.toMatch(/-soft/);
  });
});
