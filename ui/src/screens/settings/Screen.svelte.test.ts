import { flushSync, tick } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

// The screen talks to the mock core, the same one `pnpm dev:mock` uses.
vi.mock('@tauri-apps/api/core', () => import('../../mock/core'));

const { default: Screen } = await import('./Screen.svelte');
const { app } = await import('../../lib/app.svelte');
const { invoke, resetMock } = await import('../../mock/core');
const { render, click, doubleClick, laterPress, all, one } = await import('../../lib/test/render');

/** Lets the mock core answer and the screen render what came back. */
async function settle(): Promise<void> {
  for (let i = 0; i < 6; i++) {
    await tick();
    await Promise.resolve();
  }
  flushSync();
}

function button(root: ParentNode, text: string): HTMLButtonElement {
  const found = all<HTMLButtonElement>(root, 'button').find((b) => b.textContent?.trim() === text);
  if (!found) {
    throw new Error(`no button "${text}"`);
  }
  return found;
}

async function open(section: string, scenario?: string): Promise<HTMLElement> {
  history.replaceState(null, '', `${scenario ? `/?scenario=${scenario}` : '/'}#/settings/${section}`);
  resetMock();
  app.toasts = [];
  app.settings = await invoke('settings');
  app.library = await invoke('library');
  const { target } = render(Screen, {});
  await settle();
  return target;
}

afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

describe('the Settings screen', () => {
  it('offers no control for what deadloader does not do: GIF autoplay, downloading updates ahead', async () => {
    const catalog = await open('catalog');
    expect(catalog.textContent).not.toContain('GIF');
    const library = await open('library');
    expect(library.textContent).toContain('Check for mod updates');
    expect(library.textContent).not.toContain('Download updates automatically');
  });

  it('says why the settings could not be read and offers to try again, instead of an empty section', async () => {
    const target = await open('general');
    app.settings = null;
    app.settingsError = { id: 'E23', args: { reason: 'damaged', file: 'settings.json' } };
    await settle();
    expect(target.textContent).toContain('settings.json');
    all<HTMLButtonElement>(target, 'button')
      .find((b) => b.textContent?.trim() === 'Details')
      ?.click();
    expect(app.error?.message.id, 'Details opens the dialog at once').toBe('E23');
    app.error = null;
    all<HTMLButtonElement>(target, 'button')
      .find((b) => b.textContent?.trim() === 'Retry')
      ?.click();
    await vi.waitFor(() => expect(app.settings).not.toBeNull());
    expect(app.settingsError).toBeNull();
    expect(target.querySelector('.dl-empty--error')).toBeNull();
  });

  beforeEach(() => {
    history.replaceState(null, '', '/');
  });

  it('lists the sections and shows the one in the address', async () => {
    const target = await open('network', 'settings-local');
    expect(all(target, '.st-nav .dl-nav-item')).toHaveLength(11);
    expect(one(target, '.st-head h2').textContent).toBe('Network');
    expect(target.textContent).toContain('Local mode is on');
    click(button(target, 'Cache'));
    await settle();
    expect(one(target, '.st-head h2').textContent).toBe('Cache');
    expect(location.hash).toBe('#/settings/cache');
  });

  it('saves a switch through the core and offers the default back', async () => {
    const target = await open('catalog');
    const prefetch = all<HTMLInputElement>(target, 'input[role="switch"]').find(
      (i) => i.getAttribute('aria-label') === 'Load the next page in advance',
    );
    expect(prefetch?.checked).toBe(true);
    prefetch?.click();
    await settle();
    expect((await invoke<{ catalog: { prefetch_next_page: boolean } }>('settings')).catalog.prefetch_next_page).toBe(false);
    expect(target.textContent).toContain('Default: On');
    click(button(target, 'Restore default'));
    await settle();
    expect((await invoke<{ catalog: { prefetch_next_page: boolean } }>('settings')).catalog.prefetch_next_page).toBe(true);
  });

  it('says with the switch and its text alone that local mode is on', async () => {
    const target = await open('catalog');
    click(one(target, 'input[role="switch"], input[type="checkbox"]'));
    await settle();
    expect((await invoke<{ catalog: { enabled: boolean } }>('settings')).catalog.enabled).toBe(false);
    expect(target.textContent).toContain('Off (local mode)');
    expect(app.toasts).toEqual([]);
  });

  it('shows an added game folder in the list, without a notice', async () => {
    const target = await open('game');
    expect(target.textContent).not.toContain(String.raw`F:\Games`);
    click(button(target, 'Add manually…'));
    await vi.waitFor(() => {
      flushSync();
      expect(target.textContent).toContain(String.raw`F:\Games`);
    });
    expect(app.toasts).toEqual([]);
  });

  it('asks for the network step before the catalog turns on (F13)', async () => {
    const target = await open('catalog', 'settings-local');
    const toggle = all<HTMLInputElement>(target, 'input[role="switch"]')[0];
    toggle?.click();
    await settle();
    expect(target.textContent).toContain('One step first');
    // The switch stays off until the user agrees in the wizard.
    expect(all<HTMLInputElement>(target, 'input[role="switch"]')[0]?.checked).toBe(false);
    expect((await invoke<{ catalog: { enabled: boolean } }>('settings')).catalog.enabled).toBe(false);
  });

  it('rolls the game folder back through D7 and says what happened', async () => {
    const target = await open('game');
    click(button(target, 'Roll back…'));
    await settle();
    const dialog = one(document.body, '[role="alertdialog"]');
    expect(dialog.textContent).toContain('10 mod files it added in');
    expect(dialog.textContent).toContain('Also remove 2 other files from the mod folder');
    click(button(dialog, 'Roll back'));
    await settle();
    expect(document.body.querySelector('[role="alertdialog"]')).toBeNull();
    expect(target.textContent).toContain('Game folder on D: rolled back');
  });

  it('unlocks deleting all data only after the word is typed (D8)', async () => {
    const target = await open('game');
    click(button(target, 'Delete all data…'));
    await settle();
    const dialog = one(document.body, '[role="alertdialog"]');
    const confirm = button(dialog, 'Roll back, delete and close');
    expect(confirm.disabled).toBe(true);
    const input = one<HTMLInputElement>(dialog, '#d8-word');
    input.value = 'delete';
    input.dispatchEvent(new Event('input', { bubbles: true }));
    flushSync();
    expect(confirm.disabled).toBe(false);
    expect(dialog.textContent).toContain('Confirmed. This can’t be undone.');
  });

  it('checks an added domain before saving it', async () => {
    const target = await open('advanced');
    const input = one<HTMLInputElement>(target, '#st-domain');
    input.value = 'https://files.example.com/x';
    input.dispatchEvent(new Event('input', { bubbles: true }));
    click(button(target, 'Add'));
    await settle();
    expect(target.textContent).toContain('Enter the host name only');
    input.value = 'files.example.com';
    input.dispatchEvent(new Event('input', { bubbles: true }));
    laterPress();
    click(button(target, 'Add'));
    await settle();
    expect((await invoke<{ advanced: { extra_allowed_domains: string[] } }>('settings')).advanced.extra_allowed_domains).toEqual([
      'files.example.com',
    ]);
  });

  it('keeps an unsaved draft of the Advanced editor when the section is left, and says so (222)', async () => {
    const first = await open('advanced');
    await vi.waitFor(() => expect(one<HTMLTextAreaElement>(first, 'textarea').value).toContain('{'));
    const area = one<HTMLTextAreaElement>(first, 'textarea');
    area.value = `${area.value}\n// my note`;
    area.dispatchEvent(new Event('input', { bubbles: true }));
    await settle();
    expect(first.textContent).toContain('Unsaved edits. They are kept until you close deadloader.');

    history.replaceState(null, '', '/#/settings/advanced');
    const { target: again } = render(Screen, {});
    await settle();
    await vi.waitFor(() => expect(one<HTMLTextAreaElement>(again, 'textarea').value).toContain('// my note'));
    click(button(again, 'Discard my edits'));
    await settle();
    expect(one<HTMLTextAreaElement>(again, 'textarea').value).not.toContain('// my note');
    expect(again.textContent).not.toContain('Unsaved edits.');
  });

  it('shows where the Advanced text is wrong and saves nothing', async () => {
    const target = await open('advanced', 'settings-advanced-error');
    click(button(target, 'Check and save'));
    await settle();
    expect(target.textContent).toContain('This isn’t valid JSON, so it wasn’t saved.');
    expect(all(target, '.st-excerpt .is-err')).toHaveLength(1);
  });

  it('leads to the log entry when a file can’t be used, without the technical cause on the screen', async () => {
    const { maintenance } = await import('../../lib/api');
    const target = await open('advanced');
    await vi.waitFor(() => expect(one<HTMLTextAreaElement>(target, 'textarea').value).toContain('{'));
    vi.spyOn(maintenance, 'saveFile').mockResolvedValue({
      Err: { kind: 'invalid', detail: 'unsafe library path "../x"', log_id: 'app-9' },
    });
    click(button(target, 'Check and save'));
    await settle();
    expect(target.textContent).toContain('This isn’t a file deadloader can use');
    expect(target.textContent).not.toContain('unsafe library path');
    expect(one<HTMLAnchorElement>(target, '.dl-dialog__details a').getAttribute('href')).toBe('#/activity/app-9');
  });

  it('resets all settings after asking, with Undo in the toast', async () => {
    const target = await open('general');
    click(button(target, 'Reset all settings…'));
    await settle();
    click(button(one(document.body, '[role="alertdialog"]'), 'Reset settings'));
    await settle();
    const toast = app.toasts.at(-1);
    expect(toast?.title).toBe('All settings reset to their defaults');
    expect(toast?.action?.label).toBe('Undo');
  });

  it('can’t be cancelled while the reset runs, and can again when it failed', async () => {
    const { maintenance } = await import('../../lib/api');
    const target = await open('general');
    let fail: (error: unknown) => void = () => undefined;
    vi.spyOn(maintenance, 'reset').mockReturnValue(new Promise((_, reject) => (fail = reject)));
    click(button(target, 'Reset all settings…'));
    await settle();
    const dialog = one(document.body, '[role="alertdialog"]');
    const cancel = button(dialog, 'Cancel');
    expect(cancel.disabled).toBe(false);
    click(button(dialog, 'Reset settings'));
    expect(cancel.disabled).toBe(true);
    fail({ id: 'E23', args: {} });
    await settle();
    expect(cancel.disabled).toBe(false);
    click(cancel);
    expect(document.body.querySelector('[role="alertdialog"]')).toBeNull();
  });

  it.each([
    ['about', 'Open folder', { place: 'data' }],
    ['game', 'Open folder', { place: 'game' }],
    ['logs', 'Open logs folder', { place: 'logs' }],
  ])('opens one window on a double click: %s', async (section, label, place) => {
    const { maintenance } = await import('../../lib/api');
    const target = await open(section);
    const opened = vi.spyOn(maintenance, 'openFolder');
    await doubleClick(() => all(target, 'button').find((b) => (b.getAttribute('aria-label') ?? b.textContent)?.trim().startsWith(label)));
    expect(opened).toHaveBeenCalledOnce();
    expect(opened).toHaveBeenCalledWith(expect.objectContaining(place));
  });

  it('asks for a game folder once on a double click', async () => {
    const { maintenance } = await import('../../lib/api');
    const target = await open('game');
    const ask = vi.spyOn(maintenance, 'gameFolderDialog').mockResolvedValue(null);
    await doubleClick(() => button(target, 'Add manually…'));
    expect(ask).toHaveBeenCalledTimes(1);
  });

  describe('work that takes long says that it goes on', () => {
    const working = () => document.body.querySelector('[role="alertdialog"] [role="status"]')?.textContent?.trim() ?? null;

    it('Roll back', async () => {
      const { maintenance } = await import('../../lib/api');
      const target = await open('game');
      const rollback = vi.spyOn(maintenance, 'rollback').mockReturnValue(new Promise(() => undefined));
      click(button(target, 'Roll back…'));
      await settle();
      const confirm = button(one(document.body, '[role="alertdialog"]'), 'Roll back');
      expect(working(), 'its room is kept before the work starts').toBe('');
      vi.useFakeTimers();
      confirm.focus();
      click(confirm);
      // Work that is over in a moment says nothing.
      expect(working()).toBe('');
      await vi.advanceTimersByTimeAsync(1500);
      flushSync();
      expect(working()).toBe('Still working. This closes by itself when it’s done.');
      click(confirm);
      expect(rollback).toHaveBeenCalledTimes(1);
      expect(document.activeElement).toBe(confirm);
    });

    it('Reset all settings', async () => {
      const { maintenance } = await import('../../lib/api');
      const target = await open('general');
      vi.spyOn(maintenance, 'reset').mockReturnValue(new Promise(() => undefined));
      click(button(target, 'Reset all settings…'));
      await settle();
      const confirm = button(one(document.body, '[role="alertdialog"]'), 'Reset settings');
      expect(working(), 'its room is kept before the work starts').toBe('');
      vi.useFakeTimers();
      click(confirm);
      await vi.advanceTimersByTimeAsync(1500);
      flushSync();
      expect(working()).toBe('Still working. This closes by itself when it’s done.');
    });

    it('Delete all data', async () => {
      const { maintenance } = await import('../../lib/api');
      const target = await open('game');
      const wipe = vi.spyOn(maintenance, 'deleteAllData').mockReturnValue(new Promise(() => undefined));
      click(button(target, 'Delete all data…'));
      await settle();
      const dialog = one(document.body, '[role="alertdialog"]');
      const input = one<HTMLInputElement>(dialog, '#d8-word');
      input.value = 'delete';
      input.dispatchEvent(new Event('input', { bubbles: true }));
      flushSync();
      const confirm = button(dialog, 'Roll back, delete and close');
      expect(working(), 'its room is kept before the work starts').toBe('');
      vi.useFakeTimers();
      confirm.focus();
      click(confirm);
      await vi.advanceTimersByTimeAsync(1500);
      flushSync();
      expect(working()).toBe('Still working. This closes by itself when it’s done.');
      // The button is busy, not gone: the focus stays in the dialog.
      expect(confirm.disabled).toBe(false);
      expect(document.activeElement).toBe(confirm);
      click(confirm);
      expect(wipe).toHaveBeenCalledTimes(1);
    });
  });
});
