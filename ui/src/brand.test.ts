import { describe, expect, it } from 'vitest';

const locales = import.meta.glob<string>('./i18n/locales/*/*.ftl', { query: '?raw', import: 'default', eager: true });

describe('the product name', () => {
  it('is spelled the same in every language', () => {
    const names = Object.entries(locales).flatMap(([file, source]) => [...source.matchAll(/deadloader/gi)].map((m) => ({ file, name: m[0] })));
    expect(names.length).toBeGreaterThan(1000);
    expect(names.filter(({ name }) => name !== 'deadloader')).toEqual([]);
  });
});
