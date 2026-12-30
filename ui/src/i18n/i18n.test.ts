import { afterEach, describe, expect, it } from 'vitest';
import {
  describe as describeMessage,
  formatDate,
  formatNumber,
  formatSize,
  formatClock,
  formatInstant,
  formatTime,
  language,
  setLanguage,
  setRegion,
  t,
} from './i18n';
import { LANGS } from './languages';

const NBSP = ' ';
const MiB = 1024 * 1024;

afterEach(async () => {
  setRegion(undefined);
  await setLanguage('en', []);
});

describe('the regional format (178)', () => {
  const twenty_past_two = new Date(2026, 9, 15, 14, 20);

  it('takes the 12- or 24-hour clock from the region, and the words from the language', async () => {
    setRegion('en-GB');
    expect(formatTime(twenty_past_two)).toBe('14:20');
    setRegion('en-US');
    expect(formatTime(twenty_past_two)).toMatch(/^2:20\s?PM$/u);
    // A Russian region with an English UI: 24 hours, but no Russian words in English text.
    setRegion('ru-RU');
    expect(formatTime(twenty_past_two)).toBe('14:20');
    expect(formatDate(twenty_past_two, new Date(2026, 0, 1))).toBe('October 15');
  });

  it('writes log times to the second, and exactly to the millisecond with the date', () => {
    const moment = new Date(2026, 9, 15, 14, 32, 9, 601);
    setRegion('en-GB');
    expect(formatClock(moment)).toBe('14:32:09');
    // Words and their order come from the language (English here), the clock from the region.
    expect(formatInstant(moment)).toBe('Thu, Oct 15, 2026, 14:32:09.601');
    setRegion('en-US');
    expect(formatClock(moment)).toMatch(/^2:32:09\sPM$/u);
  });

  it("writes numbers the region's way", () => {
    setRegion('de-DE');
    expect(formatNumber(1.5)).toBe('1,5');
    setRegion(undefined);
    expect(formatNumber(1.5)).toBe('1.5');
  });

  it('ignores a region that is not a locale', () => {
    setRegion('not a locale');
    expect(formatNumber(1.5)).toBe('1.5');
  });
});

describe('choosing the language', () => {
  it('starts in English, which is always loaded', () => {
    expect(language()).toBe('en');
    expect(t('e13')).toBe('Changes can’t be applied while Deadlock is running.');
  });

  it('negotiates "system" and loads the translation', async () => {
    expect(await setLanguage('system', ['ru-RU', 'en-US'])).toBe('ru');
    expect(language()).toBe('ru');
    expect(t('e2')).toBe('Deadlock не найден.');
  });

  it('lets an explicit language win', async () => {
    expect(await setLanguage('de', ['ru-RU'])).toBe('de');
    expect(t('e12')).toBe('Nicht genug Speicherplatz.');
  });

  it('keeps the language of the last call when loads overlap', async () => {
    const first = setLanguage('ja', []);
    const second = setLanguage('ko', []);
    await Promise.all([first, second]);
    expect(language()).toBe('ko');
  });

  it.each(LANGS)('loads %s', async (lang) => {
    await setLanguage(lang, []);
    expect(language()).toBe(lang);
    expect(t('internal')).not.toBe('internal');
  });
});

describe('t', () => {
  it('formats a value or an attribute', () => {
    expect(t('e15.todo')).toBe('Copy the link and open it yourself.');
    expect(t('n2', { name: 'Haze V2' })).toBe('Haze V2 installed and enabled');
  });

  it('adds no bidi isolation marks around values (no right-to-left languages, decision 106)', () => {
    expect(t('n2', { name: 'Haze V2' })).not.toMatch(/[⁦-⁩]/);
  });

  it('returns the id of a text that does not exist, so it is visible', () => {
    expect(t('no-such-text')).toBe('no-such-text');
    expect(t('e1.nothing')).toBe('e1.nothing');
  });
});

describe('a message from the core', () => {
  it('becomes what happened, why and what to do', () => {
    expect(describeMessage({ id: 'E13', args: {} })).toEqual({
      what: 'Changes can’t be applied while Deadlock is running.',
      why: '',
      todo: 'Close Deadlock. deadloader applies the changes right after.',
      files: [],
    });
  });

  it('picks the "why" that matches the reason', () => {
    const inUse = describeMessage({ id: 'E18', args: { reason: 'in_use', detail: 'os error 32' } });
    expect(inUse.why).toMatch(/in use by another program/);
    const denied = describeMessage({ id: 'E18', args: { reason: 'access_denied' } });
    expect(denied.why).not.toBe(inUse.why);
  });

  it('names the files it is about, never the technical cause', () => {
    const named = describeMessage({ id: 'E14', args: { names: 'Night Shift (haze.vpk)\nEmber Coat (geist.vpk)', detail: 'os error 32' } });
    expect(named.files).toEqual(['Night Shift (haze.vpk)', 'Ember Coat (geist.vpk)']);
    expect(describeMessage({ id: 'E18', args: { detail: 'os error 32' } }).files).toEqual([]);
  });

  it('falls back to the general "why" for a missing or unknown reason', () => {
    const general = describeMessage({ id: 'E18', args: { reason: 'other' } }).why;
    expect(describeMessage({ id: 'E18', args: {} }).why).toBe(general);
    expect(describeMessage({ id: 'E18', args: { reason: 'from_the_future' } }).why).toBe(general);
  });

  it('tells an unreadable profile file from one that is not a profile', () => {
    const unreadable = describeMessage({ id: 'E17', args: { reason: 'unreadable', file: 'D:\\x.json' } });
    const notAProfile = describeMessage({ id: 'E17', args: { reason: 'not_a_profile' } });
    expect(unreadable.why).toMatch(/can’t be read/);
    expect(unreadable.why).not.toBe(notAProfile.why);
    expect(unreadable.todo).not.toBe(notAProfile.todo);
  });

  it('says when deadloader tries again while GameBanana has trouble, whatever the cause is', () => {
    const busy = describeMessage({ id: 'E5', args: { status: '429', retry_in_s: '12' } });
    expect(busy.what).toBe('GameBanana is having trouble right now.');
    expect(busy.why).toBe('');
    expect(busy.todo).toBe('deadloader tries again in 12 seconds.');
    expect(describeMessage({ id: 'E5', args: { status: '503', retry_in_s: '12' } })).toEqual(busy);
    expect(describeMessage({ id: 'E5', args: {} }).todo).toMatch(/in a moment/);
  });

  it('says that a mod didn’t download, not what the connection did', () => {
    const stopped = describeMessage({ id: 'E6', args: { reason: 'gave_up' } });
    expect(stopped).toEqual({
      what: 'The mod didn’t download.',
      why: '',
      todo: 'Check your internet connection and try again.',
      files: [],
    });
    for (const reason of ['dns', 'connect', 'tls', 'timeout', 'connection_lost', 'http_status']) {
      expect(describeMessage({ id: 'E6', args: { reason, status: '404', host: 'files.gamebanana.com' } }), reason).toEqual(stopped);
    }
    // Not a download: the catalog, or the check for a new version.
    expect(describeMessage({ id: 'E6', args: { reason: 'other' } }).what).toBe('deadloader couldn’t connect.');
    expect(describeMessage({ id: 'E6', args: { reason: 'local_mode' } }).todo).toMatch(/catalog/);
    const unavailable = describeMessage({ id: 'E27', args: {} });
    expect(unavailable.what).toBe('The mod didn’t download.');
    expect(unavailable.why).toBe('This file isn’t available on GameBanana right now.');
    expect(unavailable.todo).toMatch(/another file/);
  });

  it('says the same about any damaged download', () => {
    const size = describeMessage({ id: 'E7', args: { reason: 'size', expected: '10', actual: '9' } });
    expect(size.what).toBe('The downloaded file is damaged.');
    expect(size.todo).toBe('Download it again.');
    expect(describeMessage({ id: 'E7', args: { reason: 'checksum' } })).toEqual(size);
  });

  it('tells a site that is not allowed from an address that does not work', () => {
    const plain = describeMessage({ id: 'E16', args: { host: 'x.example' } });
    // The user decides whether to trust the site and types it into Settings, so its name is what they need.
    expect(plain.what).toBe('deadloader didn’t connect to an unknown site, x.example.');
    expect(plain.todo).toBe('If you trust it, allow it in Settings → Advanced.');
    expect(describeMessage({ id: 'E16', args: { reason: 'not_listed', host: 'x.example' } })).toEqual(plain);
    expect(describeMessage({ id: 'E16', args: {} }).what).toBe('deadloader didn’t connect to an unknown site.');
    const insecure = describeMessage({ id: 'E16', args: { reason: 'not_https', host: 'gamebanana.com' } });
    expect(insecure.what).toBe('GameBanana gave an address that doesn’t work.');
    expect(insecure.todo).not.toMatch(/Settings → Advanced/);
    for (const reason of ['bad_redirect', 'too_many_redirects']) {
      expect(describeMessage({ id: 'E16', args: { reason } }), reason).toEqual(insecure);
    }
  });

  it('names the entry an archive problem is about', () => {
    const m = describeMessage({ id: 'E8', args: { reason: 'not_a_vpk', entry: 'haze.vpk' } });
    expect(m.why).toContain('haze.vpk');
  });

  it('shows disk space in Explorer units when the core knows the sizes', () => {
    const m = describeMessage({ id: 'E12', args: { needed: String(236 * MiB), available: String(96 * MiB) } });
    expect(m.why).toContain(`236${NBSP}MB`);
    expect(m.why).toContain(`96.0${NBSP}MB`);
    expect(describeMessage({ id: 'E12', args: {} }).why).toBe('The disk is full.');
  });

  it('shows the limits of E9 as sizes or counts, depending on the reason', () => {
    const big = describeMessage({ id: 'E9', args: { reason: 'too_large', limit: String(2048 * MiB) } });
    expect(big.why).toContain(`2.00${NBSP}GB`);
    const many = describeMessage({ id: 'E9', args: { reason: 'too_many_files', limit: '256', found: '300' } });
    expect(many.why).toContain('300');
    expect(many.why).toContain('256');
  });

  it('warns that one over-compressed file is a sign of a malicious archive, and where its limit is (188)', () => {
    const bomb = describeMessage({ id: 'E9', args: { reason: 'ratio', entry: 'pak01_dir.vpk', limit: '100' } });
    expect(bomb.why).toContain('pak01_dir.vpk');
    expect(bomb.why).toBe('pak01_dir.vpk is packed the way harmful archives often are.');
    expect(bomb.todo).toContain('Settings → Advanced');
    expect(bomb.todo).not.toContain('Settings → Downloads');
    // The other limits are still raised in Settings → Downloads.
    const big = describeMessage({ id: 'E9', args: { reason: 'too_large', limit: String(2048 * MiB) } });
    expect(big.todo).toContain('Settings → Downloads');
  });

  it('says what an archive over the size limit would unpack to, when its list tells', () => {
    const limit = String(2048 * MiB);
    const measured = describeMessage({
      id: 'E9',
      args: { reason: 'too_large', limit, unpacked: String(3892 * MiB), entry: 'mina.vpk' },
    });
    expect(measured.why).toBe(`It would unpack to 3.80${NBSP}GB. The limit is 2.00${NBSP}GB.`);
    // Headers that claim less than the limit are not believed: the limit was reached on real bytes.
    const lying = describeMessage({ id: 'E9', args: { reason: 'too_large', limit, unpacked: String(10 * MiB) } });
    expect(lying.why).toBe(`It unpacks to more than 2.00${NBSP}GB.`);
  });

  it('says which of its files deadloader can’t read, and what to do with each', () => {
    const settings = describeMessage({
      id: 'E23',
      args: { file: 'settings.json', reason: 'damaged', line: '3', column: '7' },
    });
    expect(settings.what).toBe('deadloader can’t read your settings.');
    expect(settings.why).toBe('The file settings.json is damaged.');
    expect(settings.todo).toMatch(/default settings/);
    const library = describeMessage({ id: 'E23', args: { file: 'manifest.json', reason: 'damaged' } });
    expect(library.what).toBe('deadloader can’t read your library.');
    expect(library.todo).toContain('manifest.json.bak');
    const newer = describeMessage({ id: 'E23', args: { file: 'manifest.json', reason: 'newer' } });
    expect(newer.why).toMatch(/newer version of deadloader/);
    expect(newer.todo).toBe('Update deadloader.');
    expect(describeMessage({ id: 'E23', args: { file: 'Ranked.json', reason: 'invalid' } }).what).toContain('Ranked.json');
  });

  it('lists what an archive without mod files holds, shortened', () => {
    const two = describeMessage({ id: 'E10', args: { contents: 'README.txt\npreview.png' } });
    expect(two.why).toContain('README.txt and preview.png');
    const lines = ['a.txt', 'b.txt', 'c.txt', 'd.txt', 'e.txt', 'f.txt', 'g.txt'].join('\n');
    expect(describeMessage({ id: 'E10', args: { contents: lines } }).why).toContain(
      'a.txt, b.txt, c.txt, d.txt, e.txt, and 2 more',
    );
    expect(describeMessage({ id: 'E10', args: { contents: '' } }).why).toBe('The archive is empty.');
  });

  it('treats an id this UI does not know as a mistake of deadloader', () => {
    expect(describeMessage({ id: 'E99', args: { detail: 'x' } })).toEqual({
      ...describeMessage({ id: 'Internal', args: {} }),
    });
  });

  it('is translated', async () => {
    await setLanguage('de', []);
    const m = describeMessage({ id: 'E12', args: { needed: String(236 * MiB), available: String(96 * MiB) } });
    expect(m.what).toBe('Nicht genug Speicherplatz.');
    expect(m.why).toContain(`96,0${NBSP}MB`);
  });
});

describe('messages that used to mislead', () => {
  it('says that Steam did not open when that is what failed, and keeps "not found" otherwise', () => {
    const steam = describeMessage({ id: 'E2', args: { reason: 'steam' } });
    expect(steam.what).toBe('Steam didn’t open.');
    expect(steam.todo).toBe('Open Steam yourself and continue there.');
    expect(describeMessage({ id: 'E2', args: {} }).what).toBe('Deadlock wasn’t found.');
    expect(describeMessage({ id: 'E2', args: {} }).todo).toBe('Choose the game folder yourself.');
  });

  it('does not send the user to a Repair action that does not exist', () => {
    expect(describeMessage({ id: 'E14', args: {} }).todo).toBe('Delete the mod and install it again.');
  });
});

describe('every message of the core with only the arguments it must have', () => {
  it('never shows a raw placeholder', async () => {
    const { ERROR_IDS, NOTICE_IDS } = await import('./catalog');
    const raw: string[] = [];
    for (const id of [...ERROR_IDS, ...NOTICE_IDS]) {
      const text = describeMessage({ id, args: {} });
      for (const part of [text.what, text.why, text.todo]) {
        if (part && /\{\s*\$|\{\$/.test(part)) {
          raw.push(`${id}: ${part}`);
        }
      }
    }
    // E24 comes without an HTTP status from three places in the core; the text must not need one.
    expect(raw.filter((line) => line.startsWith('E24'))).toEqual([]);
  });
});

describe('notifications', () => {
  it('have the same shape, with an optional "why"', () => {
    expect(describeMessage({ id: 'N4', args: {} })).toEqual({
      what: 'Deadlock is running',
      why: 'Your changes are applied when you close the game.',
      todo: null,
      files: [],
    });
    expect(describeMessage({ id: 'N9', args: { version: '1.3.0' } }).why).toBeNull();
  });

  it('say when the saved catalog is from', () => {
    const now = new Date(2026, 9, 15, 16, 0);
    const today = describeMessage({ id: 'N7', args: { saved: new Date(2026, 9, 15, 14, 20) } }, now);
    expect(today.what).toBe(`Offline. Showing the catalog saved at ${formatTime(new Date(2026, 9, 15, 14, 20))}`);
    const before = describeMessage({ id: 'N7', args: { saved: new Date(2026, 9, 12, 9, 0) } }, now);
    expect(before.what).toBe(`Offline. Showing the catalog saved on ${formatDate(new Date(2026, 9, 12), now)}`);
  });

  it('use plural forms', () => {
    expect(describeMessage({ id: 'N3', args: { count: 1 } }).what).toBe('1 mod update available');
    expect(describeMessage({ id: 'N3', args: { count: '3' } }).what).toBe('3 mod updates available');
  });
});

describe('plural forms of Slavic languages', () => {
  const cases = {
    ru: ['файл', 'файла', 'файлов', 'файл', 'файла'],
    uk: ['файл', 'файли', 'файлів', 'файл', 'файли'],
    pl: ['plik', 'pliki', 'plików', 'plików', 'pliki'],
    cs: ['soubor', 'soubory', 'souborů', 'souborů', 'souborů'],
  } as const;
  const counts = [1, 2, 5, 21, 22] as const;

  it.each(Object.entries(cases))('%s', async (lang, words) => {
    await setLanguage(lang, []);
    counts.forEach((n, i) => {
      const text = describeMessage({ id: 'N6', args: { count: n } }).what;
      expect(text, `${n}`).toMatch(new RegExp(`(^|\\s)${n}\\s${words[i]}(?=[\\s,.])`, 'u'));
    });
  });
});

describe('sizes, in Windows Explorer units', () => {
  it.each([
    [0, '0 bytes'],
    [1, '1 byte'],
    [532, '532 bytes'],
    [1023, '1,023 bytes'],
    [1024, '1.00 KB'],
    [1340, '1.30 KB'],
    [23506, '22.9 KB'],
    [2400016, '2.28 MB'],
    [2400000000, '2.23 GB'],
    [1000 * MiB, '0.97 GB'],
    [5 * 1024 * 1024 * MiB, '5.00 TB'],
  ])('%d → %s', (bytes, expected) => {
    // Truncated to three significant digits, like StrFormatByteSize; the unit never wraps onto its own line.
    expect(formatSize(bytes)).toBe(expected.replaceAll(' ', NBSP));
  });

  it.each([
    ['de', '1,30 KB'],
    ['fr', '1,30 Ko'],
    ['ru', '1,30 КБ'],
    ['uk', '1,30 КБ'],
    ['ja', '1.30 KB'],
  ] as const)('%s labels them like its Explorer', async (lang, expected) => {
    await setLanguage(lang, []);
    expect(formatSize(1340)).toBe(expected.replaceAll(' ', NBSP));
  });
});

describe('numbers and dates', () => {
  it('follow the language', async () => {
    expect(formatNumber(1234567)).toBe('1,234,567');
    await setLanguage('de', []);
    expect(formatNumber(1234567)).toBe('1.234.567');
  });

  it('give the year only when it is not this year', () => {
    const now = new Date(2026, 9, 15);
    expect(formatDate(new Date(2026, 9, 12), now)).not.toContain('2026');
    expect(formatDate(new Date(2025, 9, 12), now)).toContain('2025');
  });
});
