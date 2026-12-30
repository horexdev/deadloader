import { describe, expect, it } from 'vitest';
import { sidebarNetwork } from './network';

describe('the network in the sidebar’s status line', () => {
  it('is online, with the running requests in its tooltip', () => {
    expect(sidebarNetwork({ kind: 'online' }, 0)).toEqual({
      state: 'online',
      text: 'online',
      title: 'Online. Click to open Activity',
    });
    expect(sidebarNetwork({ kind: 'online' }, 3)).toEqual({
      state: 'online',
      text: 'online',
      title: 'Online. 3 requests running. Click to open Activity',
    });
    expect(sidebarNetwork({ kind: 'online' }, 1).title).toBe('Online. 1 request running. Click to open Activity');
  });

  it('says local mode and offline in words, whatever runs', () => {
    expect(sidebarNetwork({ kind: 'local_mode' }, 0)).toMatchObject({ state: 'local', text: 'local mode' });
    const offline = sidebarNetwork({ kind: 'offline', since_unix_ms: 0 }, 2);
    expect(offline).toMatchObject({ state: 'offline', text: 'offline' });
    expect(offline.title).toMatch(/Showing the catalog saved at/);
  });
});
