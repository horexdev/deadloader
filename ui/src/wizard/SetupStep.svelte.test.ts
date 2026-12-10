import { flushSync, tick } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('@tauri-apps/api/core', () => import('../mock/core'));

const { AppState } = await import('../lib/app.svelte');
const { maintenance } = await import('../lib/api');
const { resetMock } = await import('../mock/core');
const { default: SetupStep } = await import('./SetupStep.svelte');
const { all, render } = await import('../lib/test/render');

async function settle(): Promise<void> {
  for (let i = 0; i < 6; i += 1) {
    await tick();
    await Promise.resolve();
  }
  flushSync();
}

afterEach(() => {
  vi.restoreAllMocks();
});

describe('the setup step of the first-run wizard', () => {
  it('offers to try again when the check fails, instead of checking for ever', async () => {
    resetMock();
    const app = new AppState();
    const check = vi.spyOn(maintenance, 'setupCheck').mockRejectedValueOnce({ id: 'Internal', args: { detail: 'x' } });
    const { target } = render(SetupStep, { app });
    await settle();
    expect(target.textContent).not.toContain('Checking');
    const retry = all<HTMLButtonElement>(target, 'button').find((b) => b.textContent?.includes('Try again'));
    expect(retry).toBeDefined();
    // The reason goes to the toast, which the window shows above the wizard.
    expect(app.toasts.at(-1)?.kind).toBe('error');

    retry?.click();
    await settle();
    expect(check).toHaveBeenCalledTimes(2);
    expect(all(target, '.wz-row').length).toBeGreaterThan(0);
  });
});
