import { flushSync } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import type { ForeignItem } from '../../lib/api';
import { one, render } from '../../lib/test/render';
import Foreign from './Foreign.svelte';

function item(name: string, more: Partial<ForeignItem>): ForeignItem {
  return {
    name,
    kind: 'mod_file',
    slot: 1,
    bytes: 1024,
    files: null,
    modified_unix_ms: null,
    origin: null,
    vpk: { entries: 3, hero: null },
    takeable: true,
    left: false,
    ...more,
  };
}

const handlers = { ontake: vi.fn(), onleave: vi.fn(), onfolder: vi.fn() };

describe('the other files in the mod folder', () => {
  it('opens the list while a mod file still waits for a decision', () => {
    const { target } = render(Foreign, {
      items: [item('pak01_dir.vpk', {}), item('replays', { kind: 'folder', files: 2, left: true, takeable: false })],
      ...handlers,
    });
    expect(one(target, '.head button').getAttribute('aria-expanded')).toBe('true');
    expect(target.querySelector('#foreign-list')).not.toBeNull();
  });

  it('starts collapsed when nothing is left to decide, and opens on request', () => {
    const { target } = render(Foreign, {
      items: [
        item('pak01_dir.vpk', { left: true }),
        item('.dmm.json', { kind: 'other_file', left: true, takeable: false, vpk: null }),
      ],
      ...handlers,
    });
    const toggle = one<HTMLButtonElement>(target, '.head button');
    expect(toggle.getAttribute('aria-expanded')).toBe('false');
    expect(target.querySelector('#foreign-list')).toBeNull();
    expect(one(target, 'h2').textContent).toBe('Other files in the mod folder');
    toggle.click();
    flushSync();
    expect(target.querySelector('#foreign-list')).not.toBeNull();
  });
});
