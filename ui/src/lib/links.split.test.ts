import { describe, expect, it } from 'vitest';
import { splitUrl } from './links';

describe('the address in the link dialog (D1)', () => {
  it('highlights the host of an ordinary address', () => {
    expect(splitUrl('https://gamebanana.com/mods/1?x=1')).toEqual({
      before: 'https://',
      host: 'gamebanana.com',
      after: '/mods/1?x=1',
    });
  });

  it('keeps a name before the host out of the highlight', () => {
    expect(splitUrl('https://gamebanana.com@evil.example/x').host).toBe('evil.example');
  });

  it('ends the host at a backslash, as browsers do', () => {
    // Browsers read "\" as "/": this address opens evil.example, not gamebanana.com.
    const parts = splitUrl('https://evil.example\\@gamebanana.com/mods/1');
    expect(parts.host).toBe('evil.example');
    expect(parts.after).toBe('\\@gamebanana.com/mods/1');
  });

  it('highlights nothing in what is not an address', () => {
    expect(splitUrl('not an address')).toEqual({ before: 'not an address', host: '', after: '' });
  });
});
