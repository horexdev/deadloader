import { describe, expect, it } from 'vitest';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

// Read as text: the test setup doesn't process this stylesheet.
const css = readFileSync(join(process.cwd(), 'src', 'app.css'), 'utf8');

describe('the window frame', () => {
  it('never scrolls as a whole: only the areas inside the shell scroll', () => {
    const root = /html,\s*body,\s*#app\s*\{([^}]*)\}/.exec(css)?.[1] ?? '';
    expect(root).toMatch(/height:\s*100%/);
    expect(root).toMatch(/overflow:\s*hidden/);
  });

  it('has no minimum size of its own: the window keeps it, and zoom makes the page smaller than 960×600', () => {
    // At 110 % zoom a 960 px window is 873 CSS px wide: a CSS minimum of 960 px would stick out of it, cut off.
    const src = join(process.cwd(), 'src');
    const offenders = readdirSync(src, { recursive: true, encoding: 'utf8' })
      .filter((file) => /\.(css|svelte)$/.test(file) && !file.startsWith('theme'))
      .filter((file) => /var\(--window-min-[wh]\)/.test(readFileSync(join(src, file), 'utf8')));
    expect(offenders).toEqual([]);
  });
});

describe('the product name in texts', () => {
  it('is set apart in the accent text colour, nothing more (decision 193)', () => {
    const rule = /\.dl-brand\s*\{([^}]*)\}/.exec(css)?.[1] ?? '';
    expect(rule).toMatch(/color:\s*var\(--accent-text\)/);
    expect(rule).not.toMatch(/font-weight|background|gradient/);
  });

  it('keeps the product name readable on filled buttons: there it takes the button’s own text colour', () => {
    const rule = /\.dl-btn--primary \.dl-brand,\s*\.dl-btn--danger \.dl-brand,\s*\.dl-btn--play \.dl-brand\s*\{([^}]*)\}/.exec(css)?.[1];
    expect(rule).toContain('color: inherit');
  });
});

describe('the close button of the window', () => {
  it('shows a dark X on its red hover background (219)', () => {
    const bar = readFileSync(join(process.cwd(), 'src', 'shell', 'TitleBar.svelte'), 'utf8');
    const rule = /\.titlebar__button--close:hover\s*\{([^}]*)\}/.exec(bar)?.[1] ?? '';
    expect(rule).toMatch(/background:\s*var\(--danger\)/);
    expect(rule).toMatch(/color:\s*var\(--on-accent\)/);
  });
});

describe('a mod that is off in the profile', () => {
  const components = readFileSync(join(process.cwd(), 'src', 'theme', 'components.css'), 'utf8');

  it('keeps its text readable: the muted text colour, not a see-through row (218)', () => {
    const dimmed = /([^{}]*)\{\s*opacity:\s*var\(--opacity-row-disabled\);?\s*\}/.exec(components)?.[1] ?? '';
    expect(dimmed).toContain('.dl-row.is-off .dl-row__thumb');
    expect(dimmed).toContain('.dl-row.is-off .dl-row__badges');
    expect(dimmed).not.toContain('.dl-row__main');
    const name = /\.dl-row\.is-off \.dl-row__name\s*\{([^}]*)\}/.exec(components)?.[1] ?? '';
    expect(name).toMatch(/color:\s*var\(--ink-muted\)/);
  });
});
