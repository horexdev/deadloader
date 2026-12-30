import { describe, expect, it } from 'vitest';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

const locales = import.meta.glob<string>('./i18n/locales/*/*.ftl', { query: '?raw', import: 'default', eager: true });

describe('the product name', () => {
  it('is spelled the same in every language', () => {
    const names = Object.entries(locales).flatMap(([file, source]) => [...source.matchAll(/deadloader/gi)].map((m) => ({ file, name: m[0] })));
    expect(names.length).toBeGreaterThan(1000);
    expect(names.filter(({ name }) => name !== 'deadloader')).toEqual([]);
  });
});

describe('the icon of the program file', () => {
  it('has every size Windows asks for, as pictures without metadata', () => {
    const ico = readFileSync(join(process.cwd(), '..', 'crates', 'app', 'icons', 'icon.ico'));
    const pictures = Array.from({ length: ico.readUInt16LE(4) }, (_, i) => {
      const entry = 6 + i * 16;
      const start = ico.readUInt32LE(entry + 12);
      return ico.subarray(start, start + ico.readUInt32LE(entry + 8));
    });
    expect(pictures.map((png) => png.readUInt32BE(16))).toEqual([16, 20, 24, 32, 48, 64, 256]);
    for (const png of pictures) {
      const chunks: string[] = [];
      for (let at = 8; at < png.length; at += 12 + png.readUInt32BE(at)) {
        chunks.push(png.toString('latin1', at + 4, at + 8));
      }
      expect(chunks).toEqual(['IHDR', 'IDAT', 'IEND']);
    }
  });
});
