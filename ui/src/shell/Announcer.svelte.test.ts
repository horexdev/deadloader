import { flushSync } from 'svelte';
import { describe, expect, it } from 'vitest';
import type { ToastData } from '../lib/components/ToastStack.svelte';
import { all, one, render } from '../lib/test/render';
import Announcer from './Announcer.svelte';

describe('what a screen reader hears of the notices', () => {
  it('has its two live regions before anything happens', () => {
    const { target } = render(Announcer, { toasts: [] });
    const polite = one(target, '[role="status"]');
    const urgent = one(target, '[role="alert"]');
    expect(polite.getAttribute('aria-live')).toBe('polite');
    expect(urgent.getAttribute('aria-live')).toBe('assertive');
    // Only what is new is read, not every notice still on screen.
    expect([polite, urgent].map((r) => r.getAttribute('aria-atomic'))).toEqual(['false', 'false']);
    expect(polite.textContent.trim() + urgent.textContent.trim()).toBe('');
  });

  it('reads errors at once and everything else when the reader is free', () => {
    const props = $state<{ toasts: ToastData[] }>({ toasts: [] });
    const { target } = render(Announcer, props);
    const [polite, urgent] = [one(target, '[role="status"]'), one(target, '[role="alert"]')];
    props.toasts = [
      { id: '1', kind: 'success', title: 'Evening exported', text: 'Saved as', file: 'D:\\Evening.json' },
      { id: '2', kind: 'error', title: 'The mod wasn’t downloaded.', text: 'Try again later.' },
    ];
    flushSync();
    expect(all(polite, 'p').map((p) => p.textContent)).toEqual(['Evening exported Saved as D:\\Evening.json']);
    expect(all(urgent, 'p').map((p) => p.textContent)).toEqual(['The mod wasn’t downloaded. Try again later.']);
    // The same region, not a new one: a region that appears with its text is often not read.
    expect(one(target, '[role="status"]')).toBe(polite);
  });
});
