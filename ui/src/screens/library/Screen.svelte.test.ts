import { flushSync, tick } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

// The screen talks to the mock core, the same one `pnpm dev:mock` uses.
vi.mock('@tauri-apps/api/core', () => import('../../mock/core'));

// The list measures its viewport; happy-dom has no layout.
class FakeResizeObserver {
  observe(): void {}
  unobserve(): void {}
  disconnect(): void {}
}
vi.stubGlobal('ResizeObserver', FakeResizeObserver);

const { app } = await import('../../lib/app.svelte');
const { router } = await import('../../lib/router.svelte');
const { devtools, invoke, resetMock } = await import('../../mock/core');
const { default: Screen } = await import('./Screen.svelte');
const { all, click, doubleClick, fire, keydown, laterPress, one, openDialog, render } = await import('../../lib/test/render');

async function settle(): Promise<void> {
  for (let i = 0; i < 6; i += 1) {
    await tick();
    await Promise.resolve();
  }
  flushSync();
}

async function start(scenario?: string): Promise<HTMLElement> {
  history.replaceState(null, '', scenario ? `/?scenario=${scenario}#/library` : '/#/library');
  resetMock();
  router.go('library');
  Object.assign(app, { pendingOpen: false, mapping: null, updates: null, updatesAt: null, toasts: [], gameinfoForeign: false, progress: null });
  await app.start();
  const { target } = render(Screen, {});
  // happy-dom has no layout: give the list a viewport.
  for (const viewport of all(target, '.viewport')) {
    Object.defineProperty(viewport, 'clientHeight', { value: 800, configurable: true });
    viewport.dispatchEvent(new Event('scroll'));
  }
  await settle();
  return target;
}

function button(root: ParentNode, text: string): HTMLButtonElement {
  const found = all<HTMLButtonElement>(root, 'button').find((b) => b.textContent?.includes(text) || b.getAttribute('aria-label') === text);
  if (!found) {
    throw new Error(`no button "${text}"`);
  }
  return found;
}

function names(root: ParentNode): string[] {
  return all(root, '.dl-row__name').map((n) => n.textContent ?? '');
}

beforeEach(() => {
  vi.useRealTimers();
});

afterEach(() => {
  vi.restoreAllMocks();
  devtools.setGameRunning(false);
});

describe('the Library screen', () => {
  it('lists the profile’s mods in order with their badges and the tab counts', async () => {
    const target = await start();
    expect(names(target).slice(0, 2)).toEqual(['Haze — Midnight Bloom', 'Yamato — Ember Coat']);
    expect(one(target, 'h1').textContent).toBe('Library');
    expect(target.textContent).toContain('9 of 11 enabled');
    expect(target.textContent).toContain('Conflict · wins');
    expect(target.textContent).toContain('Update available');
    const tabs = all(target, '[role=tab]').map((t) => t.textContent?.replace(/\s+/g, ' ').trim());
    expect(tabs).toEqual(['All 11', 'Enabled 9', 'Disabled 2', 'Updates 1', 'Conflicts 2', 'Local 1']);
  });

  it('shows an empty library with the catalog and Add from disk, and only Add from disk in local mode', async () => {
    let target = await start('library-empty');
    expect(target.textContent).toContain('Your library is empty');
    expect(button(target, 'Browse catalog')).toBeTruthy();
    expect(button(target, 'Add from your PC')).toBeTruthy();
    document.body.replaceChildren();
    target = await start('library-local');
    expect(target.textContent).toContain('local mode');
    expect(all(target, 'button').some((b) => b.textContent?.includes('Browse catalog'))).toBe(false);
  });

  it('shows a banner with Fix now after a game update when automatic fixing is off (F5)', async () => {
    const target = await start();
    expect(target.textContent).not.toContain('Deadlock updated. Mods are off');
    app.gameinfoReset = true;
    await settle();
    expect(target.textContent).toContain('Deadlock updated. Mods are off');
    const fix = vi.spyOn(app, 'fixGameinfo').mockResolvedValue();
    button(target, 'Fix now').click();
    expect(fix).toHaveBeenCalled();
    app.gameinfoReset = false;
  });

  it('says why the library could not be read and offers to try again, instead of an empty screen', async () => {
    const target = await start();
    app.library = null;
    app.libraryError = { id: 'E23', args: { reason: 'damaged', file: 'manifest.json' } };
    await settle();
    expect(target.textContent).toContain('manifest.json');
    const retry = vi.spyOn(app, 'reloadLibrary').mockResolvedValue();
    button(target, 'Retry').click();
    expect(retry).toHaveBeenCalled();
    retry.mockRestore();
    app.libraryError = null;
    await app.reloadLibrary();
  });

  it('says when Deadlock wasn’t found and keeps the toggles off', async () => {
    const target = await start('library-game-missing');
    expect(target.textContent).toContain('Deadlock wasn’t found');
    expect(all<HTMLInputElement>(target, '.dl-row input[type=checkbox]').every((i) => i.disabled)).toBe(true);
  });

  it('switches a mod off at once; the row says so, no notice repeats it (138, 236)', async () => {
    const target = await start();
    one<HTMLInputElement>(target, '.dl-row input[type=checkbox]').click();
    await settle();
    expect(app.library?.mods[0]?.enabled).toBe(false);
    expect(app.toasts).toEqual([]);
  });

  it('says so, with Undo, when the row left the list with it', async () => {
    const target = await start();
    click(all(target, '[role=tab]').find((tab) => tab.textContent?.includes('Enabled')) as HTMLElement);
    await settle();
    one<HTMLInputElement>(target, '.dl-row input[type=checkbox]').click();
    await settle();
    const toast = app.toasts.at(-1);
    expect(toast?.title).toBe('Haze — Midnight Bloom disabled');
    toast?.action?.onclick();
    await settle();
    expect(app.library?.mods[0]?.enabled).toBe(true);
  });

  it('switches a part of a mod on and off under its row, without a notice about it', async () => {
    const target = await start('library-parts');
    const row = () => {
      const found = all(target, '.item').find((i) => i.textContent?.includes('McGinnis — Brass Knight'));
      if (!found) {
        throw new Error('the mock library needs a mod of two parts');
      }
      return found;
    };
    const state = () => app.library?.mods.find((m) => m.id === 'gb-710004')?.add_ons.map(([, on]) => on);
    expect(state()).toEqual([true, false]);
    expect(one(row(), '.dl-row').textContent).not.toContain('add-on');
    click(button(row(), 'Show add-ons'));
    await settle();
    expect(row().textContent).toContain('Off · ');
    const toggle = () => one<HTMLInputElement>(row(), '.dl-addon input[role=switch]');
    expect(all(row(), '.dl-addon input[role=switch]')).toHaveLength(1);
    toggle().click();
    await settle();
    expect(state()).toEqual([true, true]);
    expect(one(row(), '.dl-row').textContent).toContain('+ 1 add-on');
    toggle().click();
    await settle();
    expect(state()).toEqual([true, false]);
    expect(app.toasts).toEqual([]);
  });

  it('Undo after switching on a part of an unused mod takes the whole mod out again', async () => {
    const target = await start('library-parts');
    const wraith = () => app.library?.mods.find((m) => m.id === 'gb-710008');
    const row = () => all(target, '.item').find((i) => i.textContent?.includes('Wraith — Formal')) as HTMLElement;
    expect(wraith()?.enabled).toBe(false);
    click(button(target, 'Disabled'));
    await settle();
    click(button(row(), 'Show add-ons'));
    await settle();
    one<HTMLInputElement>(row(), '.dl-addon input[role=switch]').click();
    await settle();
    expect(wraith()?.enabled).toBe(true);
    expect(wraith()?.add_ons.map(([, on]) => on)).toEqual([true, true]);
    app.toasts.at(-1)?.action?.onclick();
    await settle();
    expect(wraith()?.enabled).toBe(false);
  });

  it('shows the parts of a mod that also has variants', async () => {
    const target = await start('library-parts');
    const row = all(target, '.item').find((i) => i.textContent?.includes('Celeste — Coral Reef'));
    if (!row) {
      throw new Error('the mock library needs a mod with variants');
    }
    click(button(row, 'Show variants'));
    await settle();
    expect(all(row, '.dl-variant')).toHaveLength(2);
    expect(all(row, '.dl-addon input[role=switch]')).toHaveLength(1);
  });

  it('offers to repair a skin with the old camera, then uses the copy and can go back to the original (ADR 0010)', async () => {
    const target = await start();
    devtools.oldCamera(0);
    app.library = await invoke('library');
    await settle();
    const first = app.library?.mods[0];
    if (!first) {
      throw new Error('the mock library needs a mod');
    }
    const row = one(target, '.dl-row');
    expect(row.textContent).toContain('Old camera');

    router.open('library', first.id);
    await settle();
    expect(one(target, '.dl-banner--warning').textContent).toContain('made before the game update of 16 October 2026');
    click(button(target, 'Repair camera'));
    await settle();

    const files = app.library?.mods[0]?.files ?? [];
    expect(files.map((f) => f.camera)).toEqual(['old', 'current']);
    expect(files[1]?.repaired_from).toBe(files[0]?.id);
    expect(all(target, '.dl-banner--warning')).toHaveLength(0);
    expect(one(target, '.dl-banner--success').textContent).toContain('Camera repaired');
    expect(one(target, '.dl-row').textContent).not.toContain('Old camera');
    // The details say it, with the way back (236).
    expect(app.toasts).toEqual([]);

    click(button(target, 'Use the original'));
    await settle();
    expect(app.library?.mods[0]?.files.map((f) => f.camera)).toEqual(['old']);
    expect(one(target, '.dl-banner--warning')).toBeDefined();
    expect(app.toasts).toEqual([]);
  });

  it('says why a camera could not be repaired, with the model, in the error dialog (E26)', async () => {
    const { describe: describeMessage } = await import('../../i18n');
    const text = describeMessage({
      id: 'E26',
      args: { reason: 'unsupported', model: 'models/heroes_wip/unicorn/unicorn.vmdl_c' },
    });
    expect(text.what).toBe('The camera of this skin could not be repaired.');
    expect(text.why).toContain('does not rewrite');
    expect(text.todo).toContain('The original file was not changed.');
  });

  it('filters by tab and search', async () => {
    const target = await start();
    click(button(target, 'Local'));
    await settle();
    expect(names(target)).toEqual(['haze_nightshift']);
  });

  it('reorders with the keyboard: Space picks up, arrows move, Space drops, Esc puts back', async () => {
    const target = await start();
    const grip = all(target, '.dl-row__grip')[3] as HTMLElement;
    keydown(grip, ' ');
    expect(target.textContent).toContain('McGinnis — Brass Knight picked up, position 4 of 11.');
    keydown(grip, 'ArrowUp');
    expect(names(target)[2]).toBe('McGinnis — Brass Knight');
    keydown(grip, ' ');
    await settle();
    expect(app.library?.mods[2]?.name).toBe('McGinnis — Brass Knight');

    const again = all(target, '.dl-row__grip')[2] as HTMLElement;
    keydown(again, ' ');
    keydown(again, 'ArrowUp');
    keydown(again, 'Escape');
    await settle();
    expect(names(target)[2]).toBe('McGinnis — Brass Knight');
    expect(target.textContent).toContain('back at position 3 of 11');
  });

  it('starts the details of each mod afresh: what was typed for one mod does not stay for the next', async () => {
    const target = await start();
    const mods = app.library?.mods ?? [];
    const local = mods.find((m) => m.source.kind === 'local');
    const other = mods.find((m) => m.id !== local?.id);
    if (!local || !other) {
      throw new Error('the mock library needs a local mod and another one');
    }
    const field = () => one<HTMLInputElement>(one(target, 'aside'), 'input:not([type="checkbox"])');
    router.open('library', local.id);
    await settle();
    expect(field().value).toBe(local.name);
    field().value = 'typed for this mod';
    fire(field(), 'input');
    await settle();
    expect(field().value).toBe('typed for this mod');

    router.open('library', other.id);
    await settle();
    router.open('library', local.id);
    await settle();
    expect(field().value).toBe(local.name);
  });

  it('opens a mod’s details from the address and deletes it through D6', async () => {
    const target = await start();
    router.open('library', 'gb-710003');
    await settle();
    const details = one(target, 'aside');
    expect(details.textContent).toContain('Celeste — Coral Reef');
    expect(details.textContent).toContain('Linked · no extra disk space');
    click(button(details, 'Delete mod'));
    await settle();
    const dialog = one(document.body, '[role=alertdialog]');
    expect(dialog.textContent).toContain('Delete “Celeste — Coral Reef”?');
    click(button(dialog, 'To the recycle bin'));
    click(all(dialog, 'button').at(-1) as HTMLElement);
    await settle();
    expect(app.library?.mods.some((m) => m.id === 'gb-710003')).toBe(false);
  });

  it('resolves a conflict in the panel and keeps it there with Done and Undo (150)', async () => {
    const target = await start();
    click(button(target, 'Conflicts'));
    await settle();
    const panel = one(target, 'aside');
    click(button(panel, 'Move Yamato — Porcelain above'));
    await settle();
    expect(panel.textContent).toContain('Done. Yamato — Porcelain now wins');
    expect(all(panel, 'button').some((b) => b.textContent?.includes('Move'))).toBe(false);
    laterPress();
    click(button(panel, 'Undo'));
    await settle();
    expect(app.library?.conflicts[0]?.winner_mod).toBe('gb-710002');
  });

  it('lists the changes made while the game runs, undoes one, and shows what was applied after it closed', async () => {
    const target = await start();
    devtools.setGameRunning(true);
    await settle();
    expect(target.textContent).toContain('Deadlock is running');
    one<HTMLInputElement>(target, '.dl-row input[type=checkbox]').click();
    await settle();
    expect(app.library?.pending_count).toBe(1);
    app.pendingOpen = true;
    await settle();
    let panel = one(target, '[role=dialog]');
    expect(panel.textContent).toContain('Disable · 1');
    expect(button(panel, 'Apply').getAttribute('aria-disabled')).toBe('true');
    click(button(panel, 'Undo this change'));
    await settle();
    expect(app.library?.pending_count).toBe(0);

    one<HTMLInputElement>(target, '.dl-row input[type=checkbox]').click();
    await settle();
    devtools.setGameRunning(false);
    await settle();
    panel = one(target, '[role=dialog]');
    expect(panel.textContent).toContain('Changes applied');
    click(button(panel, 'Undo all'));
    await settle();
    expect(app.library?.mods[0]?.enabled).toBe(true);
  });

  it('brings discarded changes back from the toast after Discard all (221)', async () => {
    const target = await start();
    devtools.setGameRunning(true);
    await settle();
    one<HTMLInputElement>(target, '.dl-row input[type=checkbox]').click();
    await settle();
    expect(app.library?.pending_count).toBe(1);
    app.pendingOpen = true;
    await settle();
    click(button(one(target, '[role=dialog]'), 'Discard all'));
    await settle();
    expect(app.library?.pending_count).toBe(0);
    const toast = app.toasts.at(-1);
    expect(toast?.title).toBe('Changes discarded');
    expect(toast?.action?.label).toBe('Bring back');
    toast?.action?.onclick();
    await settle();
    expect(app.library?.pending_count).toBe(1);
    expect(app.library?.mods[0]?.enabled).toBe(false);
    devtools.setGameRunning(false);
    await settle();
  });

  it('shows the notices itself, under the list and beside the details', async () => {
    const target = await start();
    app.fail({ id: 'E2', args: {} });
    router.open('library', app.library?.mods[0]?.id ?? '');
    await settle();
    const split = one(target, '.dl-split');
    expect(one(split, ':scope > .dl-split__strip .dl-toast').textContent).toContain('Deadlock');
    expect(split.querySelector(':scope > .dl-split__panel')).not.toBeNull();
    app.toasts = [];
    router.go('library');
  });

  it('shows the file list of a profile switch on request', async () => {
    const target = await start('library-switch');
    click(button(target, 'Review switch'));
    await settle();
    const panel = one(target, '[role=dialog]');
    expect(panel.textContent).toContain('Evening → Weekend');
    expect(panel.textContent).toContain('1 file added · 3 removed · 1 renumbered');
    expect(panel.querySelector('.file')).toBeNull();
    const show = button(panel, 'Show the file list');
    expect(show.getAttribute('aria-expanded')).toBe('false');
    click(show);
    await settle();
    expect(all(panel, '.label').map((l) => l.textContent)).toEqual(
      // Only the rows in view are drawn (here the first few: the list has no height in the test).
      expect.arrayContaining(['Added · 1', 'Removed · 3']),
    );
    expect(panel.textContent).toContain('Wraith — Formal');
    click(button(panel, 'Hide the file list'));
    await settle();
    expect(panel.querySelector('.file')).toBeNull();
  });

  it('shows how far an apply is in the banner, and drops the banner when it ends', async () => {
    const target = await start();
    expect(target.querySelector('.applying')).toBeNull();
    app.handle({
      event: 'applying',
      data: {
        done: 3,
        total: 4,
        linked: 9,
        copied: 1,
        bytes_done: 300,
        bytes_total: 400,
        bytes_copied: 100,
        left_ms: 4200,
        finished: false,
      },
    });
    await settle();
    const banner = one(target, '.applying');
    expect(banner.textContent).toContain('Applying profile');
    expect(banner.textContent).toContain('Step 4 of 4');
    expect(banner.textContent).toContain('9 files linked, 1 copied');
    expect(banner.textContent).toContain('About 5 s left');
    expect(one(banner, '[role=progressbar]').getAttribute('aria-valuenow')).toBe('75');

    app.handle({
      event: 'applying',
      data: {
        done: 4,
        total: 4,
        linked: 9,
        copied: 1,
        bytes_done: 400,
        bytes_total: 400,
        bytes_copied: 100,
        left_ms: null,
        finished: true,
      },
    });
    await settle();
    expect(target.querySelector('.applying')).toBeNull();
  });

  it('lists foreign files and takes one under management through D11', async () => {
    const target = await start('library-foreign');
    expect(target.textContent).toContain('Other files in the mod folder');
    expect(target.textContent).toContain('VPK, 26 files, looks like a skin for Haze');
    click(button(target, 'Add to library'));
    await settle();
    const dialog = one(document.body, '[role=dialog]');
    expect(dialog.textContent).toContain('Add pak01_dir.vpk to your library?');
    click(all(dialog, 'button').at(-1) as HTMLElement);
    await settle();
    expect(app.library?.mods.at(-1)?.name).toBe('pak01_dir (Haze skin)');
    expect(target.textContent).not.toContain('looks like a skin for Haze');
  });

  it('opens D10 for a gameinfo.gi another program changed, and closes it once Steam restored the file', async () => {
    const target = await start('library-gameinfo-foreign');
    void target;
    let dialog = one(document.body, '[role=alertdialog]');
    expect(dialog.textContent).toContain('Another program changed gameinfo.gi');
    click(button(dialog, 'Show differences'));
    expect(all(dialog, '.line.theirs').length).toBe(2);
    click(button(dialog, 'Verify game files in Steam'));
    await settle();
    dialog = one(document.body, '[role=alertdialog]');
    expect(dialog.textContent).toContain('Steam is verifying');
    click(button(dialog, 'Check again'));
    await settle();
    expect(document.body.querySelector('[role=alertdialog]')).toBeNull();
    expect(app.toasts.at(-1)?.title).toBe('gameinfo.gi is set up. Mods load again');
  });

  it('updates a mod through D5, mapping the files when the new version has a different set (169)', async () => {
    const target = await start('library-updates');
    await invoke('subscribe', { events: { onmessage: (e: unknown) => app.handle(e as never) } });
    await settle();
    click(button(target, 'Update all'));
    await settle();
    let dialog = one(document.body, '[role=dialog]');
    expect(dialog.textContent).toContain('The new version has a different set of files.');
    click(button(dialog, 'Install update'));
    await settle();
    dialog = one(document.body, '[role=dialog]');
    expect(dialog.textContent).toContain('couldn’t tell for every file');
  });

  it('offers an installed update no more, and closes a dialog left open for it', async () => {
    const target = await start();
    await invoke('subscribe', { events: { onmessage: (e: unknown) => app.handle(e as never) } });
    await settle();
    click(button(target, 'Update all'));
    await settle();
    const dialog = one(document.body, '[role=dialog]');
    expect(dialog.textContent).toContain('Install update');
    // It arrives meanwhile (its download was started before).
    await invoke('update_install', { modId: 'gb-710002', picks: [{ replaced: 1_900_002, file: 1_900_102 }] });
    await settle();
    expect(document.body.querySelector('[role=dialog]')).toBeNull();
    expect(app.updates?.available).toBe(0);
    expect(button(target, 'Update all').getAttribute('aria-disabled')).toBe('true');
  });

  it('moves the focus through the rows with the arrows, Home and End; one row is the tab stop (decision 216)', async () => {
    const target = await start();
    const rows = () => all(target, '.viewport .dl-row');
    const stops = () => rows().filter((r) => r.tabIndex === 0);
    expect(stops()).toHaveLength(1);
    expect(stops()[0]).toBe(rows()[0]);
    (rows()[0] as HTMLElement).focus();
    expect(keydown(rows()[0] as HTMLElement, 'ArrowDown')).toBe(false);
    await settle();
    expect(document.activeElement).toBe(rows()[1]);
    expect(stops()).toEqual([rows()[1]]);
    // The row's own controls leave the tab order with it.
    expect(all(rows()[0] as HTMLElement, 'button, input').every((c) => (c as HTMLElement).tabIndex === -1)).toBe(true);
    expect(all(rows()[1] as HTMLElement, 'button, input').every((c) => (c as HTMLElement).tabIndex === 0)).toBe(true);
    keydown(document.activeElement as HTMLElement, 'End');
    await settle();
    expect(document.activeElement).toBe(rows().at(-1));
    keydown(document.activeElement as HTMLElement, 'ArrowDown');
    await settle();
    expect(document.activeElement).toBe(rows().at(-1));
    keydown(document.activeElement as HTMLElement, 'Home');
    await settle();
    expect(document.activeElement).toBe(rows()[0]);
    // From a control inside a row the arrows move to the next row as well.
    const grip = one(rows()[0] as HTMLElement, '.dl-row__grip');
    grip.focus();
    keydown(grip, 'ArrowDown');
    await settle();
    expect(document.activeElement).toBe(rows()[1]);
  });

  it('moves a mod up, down and to the top from its details (decision 216)', async () => {
    const target = await start();
    const first = names(target).slice(0, 3);
    const third = app.library?.mods.find((m) => m.name === first[2]);
    router.open('library', third?.id ?? '');
    await settle();
    const details = () => one(target, 'aside');
    click(button(details(), 'Move up'));
    await settle();
    expect(names(target).slice(0, 3)).toEqual([first[0], first[2], first[1]]);
    click(button(details(), 'Move down'));
    await settle();
    expect(names(target).slice(0, 3)).toEqual(first);
    click(button(details(), 'Move to the top'));
    await settle();
    expect(names(target).slice(0, 3)).toEqual([first[2], first[0], first[1]]);
    expect(button(details(), 'Move to the top').getAttribute('aria-disabled')).toBe('true');
    expect(button(details(), 'Move up').getAttribute('aria-disabled')).toBe('true');
  });

  describe('a double click runs it once', () => {
    it('Add from your PC, Check for updates and Fix now', async () => {
      const { api, library, updates } = await import('../../lib/api');
      const add = vi.spyOn(api, 'addFromDisk').mockResolvedValue([]);
      const check = vi.spyOn(updates, 'check');
      const fix = vi.spyOn(library, 'gameinfo');
      const target = await start();
      await doubleClick(() => button(target, 'Add from your PC'));
      expect(add).toHaveBeenCalledTimes(1);
      await doubleClick(() => button(target, 'Check for updates'));
      expect(check).toHaveBeenCalledTimes(1);
      app.gameinfoReset = true;
      flushSync();
      const fixNow = button(target, 'Fix now');
      fixNow.click();
      fixNow.click();
      await settle();
      expect(fix.mock.calls.filter(([now]) => now)).toHaveLength(1);
    });

    it('Apply, and undoing one waiting change leaves the next one alone', async () => {
      const { api, library } = await import('../../lib/api');
      const target = await start();
      devtools.setGameRunning(true);
      await settle();
      for (const mod of app.library?.mods.slice(0, 3) ?? []) {
        app.library = (await api.setEnabled(mod.id, !mod.enabled)).library;
      }
      app.pendingOpen = true;
      await settle();
      const revert = vi.spyOn(library, 'revert');
      await doubleClick(() => target.querySelector('.panel button[aria-label="Undo this change"]'));
      expect(revert).toHaveBeenCalledTimes(1);
    });
  });

  it('takes / to the search field, but not from under an open dialog', async () => {
    const target = await start();
    const search = one(target, 'input[type="search"]');
    keydown(document.body, '/');
    expect(document.activeElement).toBe(search);
    const inDialog = openDialog();
    keydown(inDialog, '/');
    expect(document.activeElement).toBe(inDialog);
  });
});
