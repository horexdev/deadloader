import { flushSync } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { LibraryView, TaskSnapshot } from './api';

// The app state talks to the mock core, the same one `pnpm dev:mock` uses.
vi.mock('@tauri-apps/api/core', () => import('../mock/core'));

const { AppState } = await import('./app.svelte');
const { router } = await import('./router.svelte');
const { devtools, invoke, resetMock } = await import('../mock/core');
const { activity } = await import('./api');

let app: InstanceType<typeof AppState>;

beforeEach(async () => {
  resetMock();
  app = new AppState();
  await app.start();
});

afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

describe('the app state', () => {
  it('tells who listens which logs got new lines, until they stop', () => {
    const heard: string[][] = [];
    const stop = app.onLog((kinds) => heard.push(kinds));
    app.handle({ event: 'log', data: { kinds: ['network', 'files'] } });
    stop();
    app.handle({ event: 'log', data: { kinds: ['app'] } });
    expect(heard).toEqual([['network', 'files']]);
  });

  it('starts with the library, the settings, the game and the network', () => {
    expect(app.library?.selected_profile).toBe('Default');
    expect(app.settings).not.toBeNull();
    expect(app.game).toEqual({ running: false, root: expect.stringContaining('Deadlock'), installations: 2 });
    expect(app.network).toEqual({ kind: 'online' });
  });

  it('keeps the latest catalog change and update report for the screens', () => {
    const query = { section: 'mod' as const, filter: { kind: 'browse' as const, sort: 'newest' as const, category: null }, page: 2 };
    app.handle({ event: 'catalog', data: { event: 'page_updated', data: query } });
    expect(app.catalogEvent).toEqual({ event: 'page_updated', data: query });
    app.handle({ event: 'catalog', data: { event: 'status', data: { kind: 'offline', since_unix_ms: 5 } } });
    expect(app.catalogEvent?.event).toBe('page_updated');
    const report = { checks: [{ mod_id: 'gb-700003', status: { kind: 'up_to_date' as const } }], available: 0, stopped: null };
    app.handle({ event: 'updates', data: report });
    expect(app.updates).toEqual(report);
  });

  it('says how many updates the check at start found, once', () => {
    const report = (available: number, stopped: import('./api').CatalogError | null = null) => ({ checks: [], available, stopped });
    app.toasts = [];
    app.handle({ event: 'updates', data: report(0) });
    app.handle({ event: 'updates', data: report(2, { kind: 'offline', since_unix_ms: 5 }) });
    app.handle({ event: 'updates_changed', data: report(2) });
    expect(app.toasts).toEqual([]);
    app.handle({ event: 'updates', data: report(2) });
    expect(app.toasts.map((toast) => [toast.kind, toast.title])).toEqual([['info', '2 mod updates available']]);
    // The Library counts them itself.
    app.toasts = [];
    router.go('library');
    app.handle({ event: 'updates', data: report(2) });
    expect(app.toasts).toEqual([]);
    router.go('catalog');
  });

  it('takes the report again when the library changed, without calling it a new check', () => {
    const check = (kind: 'up_to_date' | 'not_checked') => ({ checks: [{ mod_id: 'gb-700003', status: { kind } }], available: 0, stopped: null });
    app.handle({ event: 'updates', data: check('not_checked') });
    app.updatesAt = 5;
    app.handle({ event: 'updates_changed', data: check('up_to_date') });
    expect(app.updates).toEqual(check('up_to_date'));
    expect(app.updatesAt).toBe(5);
  });

  it('says plainly that an update pressed again is installed', () => {
    const library = structuredClone($state.snapshot(app.library)) as NonNullable<typeof app.library>;
    app.handle({
      event: 'update_step',
      data: { task: null, step: { kind: 'already_installed', mod_id: 'gb-700003', changed: { library, applied: false, waiting_for_game: false } } },
    });
    expect(app.toasts.at(-1)).toMatchObject({ kind: 'info', title: 'This update is already installed' });
  });

  describe('a check for updates that could not ask GameBanana', () => {
    // The time of the last real check, taken before the stopped one: it must stay.
    let checkedAt: number | null = null;
    const stoppedBy = async (stopped: import('./api').CatalogError): Promise<void> => {
      const { updates } = await import('./api');
      vi.spyOn(updates, 'check').mockResolvedValue({ checks: [], available: 0, stopped });
      checkedAt = app.updatesAt;
      vi.useFakeTimers({ now: Date.now() + 60_000 });
      await app.checkUpdates();
    };

    it('says that the catalog is off in local mode and does not count as a check', async () => {
      await stoppedBy({ kind: 'local_mode' });
      expect(app.toasts.at(-1)?.title).toBe('The catalog is off (local mode)');
      expect(app.toasts.at(-1)?.text).toContain('Turn on the catalog');
      expect(app.updatesAt).toBe(checkedAt);
    });

    it('says that it is offline', async () => {
      await stoppedBy({ kind: 'offline', since_unix_ms: 5 });
      expect(app.toasts.at(-1)?.title).toBe('Offline');
      expect(app.toasts.at(-1)?.text).toBe('Updates not checked yet');
      expect(app.updatesAt).toBe(checkedAt);
    });

    it('shows the message the core sent with the reason', async () => {
      await stoppedBy({ kind: 'api_changed', message: { id: 'E3', args: { endpoint: 'Mod/1/Files' } } });
      expect(app.toasts.at(-1)?.kind).toBe('error');
      expect(app.updatesAt).toBe(checkedAt);
    });
  });

  describe('mods that had to be copied into the game (N11)', () => {
    it('says once per session that mods are copied and how much disk space that takes', async () => {
      const { api } = await import('./api');
      const fresh = new AppState();
      await fresh.start();
      const library = JSON.parse(JSON.stringify(fresh.library)) as LibraryView;
      const enabled = library.mods.filter((m) => m.enabled);
      expect(enabled.length).toBeGreaterThan(2);
      enabled.forEach((mod, index) => {
        mod.in_game = { copied: index < 2, bytes: 5 * 1024 * 1024 };
      });
      const apply = vi.spyOn(api, 'apply').mockResolvedValue({ library, changed: true, gameinfo_foreign: false });

      await fresh.apply();
      const told = fresh.toasts.filter((t) => t.title === 'deadloader and Deadlock are on different drives, so mods are copied');
      expect(told.length).toBe(1);
      expect(told[0]?.text).toContain('10.0');

      await fresh.apply();
      expect(
        fresh.toasts.filter((t) => t.title === 'deadloader and Deadlock are on different drives, so mods are copied').length,
      ).toBe(1);
      apply.mockRestore();
    });

    it('says nothing when the mods are linked', async () => {
      const { api } = await import('./api');
      const fresh = new AppState();
      await fresh.start();
      const library = JSON.parse(JSON.stringify(fresh.library)) as LibraryView;
      for (const mod of library.mods) {
        mod.in_game = mod.enabled ? { copied: false, bytes: 5 * 1024 * 1024 } : null;
      }
      const apply = vi.spyOn(api, 'apply').mockResolvedValue({ library, changed: true, gameinfo_foreign: false });
      await fresh.apply();
      expect(fresh.toasts.some((t) => t.title.includes('different drives'))).toBe(false);
      apply.mockRestore();
    });
  });

  describe('what the start found', () => {
    afterEach(() => {
      history.replaceState(null, '', '/');
    });

    it('says that an interrupted change was completed or undone (N5)', () => {
      app.handle({ event: 'notice', data: { kind: 'recovered', undone: false } });
      expect(app.toasts.at(-1)?.title).toBe('An interrupted change was completed');
      app.handle({ event: 'notice', data: { kind: 'recovered', undone: true } });
      expect(app.toasts.at(-1)?.title).toContain('was undone');
    });

    it('says how many leftover library files were deleted', () => {
      app.handle({ event: 'notice', data: { kind: 'swept', files: 3 } });
      expect(app.toasts.at(-1)?.title).toBe('Deleted leftover library files that no mod used: 3');
    });

    it('names the profiles that could not be read and leads to Profiles', () => {
      app.handle({ event: 'notice', data: { kind: 'broken_profiles', names: ['Evening', 'Ranked'] } });
      const toast = app.toasts.at(-1);
      expect(toast?.kind).toBe('warning');
      expect(toast?.title).toBe('Profiles that couldn’t be read: Evening, Ranked');
      expect(toast?.text).toBe('Their files are left as they are.');
      toast?.action?.onclick();
      expect(location.hash).toBe('#/profiles');
    });

    it('reports damaged library files as E14 with the mods, their files and the log entry in the details', () => {
      app.handle({
        event: 'notice',
        data: {
          kind: 'damaged_files',
          files: [
            { id: 'a1b2', mod_name: 'Night Shift', archive_name: 'haze_nightshift.vpk' },
            { id: 'c3d4', mod_name: 'Ember Coat', archive_name: 'geist.vpk' },
          ],
          log_id: 'app-7',
        },
      });
      const toast = app.toasts.at(-1);
      expect(toast?.kind).toBe('error');
      expect(toast?.title).toBe('A mod file is missing or damaged in the library.');
      toast?.details?.onclick();
      expect(app.error?.message.id).toBe('E14');
      expect(app.error?.message.args).toEqual({
        names: 'Night Shift (haze_nightshift.vpk)\nEmber Coat (geist.vpk)',
        log_id: 'app-7',
      });
      app.error = null;
    });

    it('names the settings that were set back to their defaults and leads to Settings', () => {
      app.handle({ event: 'notice', data: { kind: 'settings_corrected', fields: ['general.zoom_percent'] } });
      const toast = app.toasts.at(-1);
      expect(toast?.kind).toBe('warning');
      expect(toast?.title).toBe('Some settings were set back to their defaults');
      expect(toast?.text).toBe('They couldn’t be used as written: general.zoom_percent.');
      toast?.action?.onclick();
      expect(location.hash).toBe('#/settings');
    });

    it('says that a newer deadloader is out and offers its release page (N9)', async () => {
      const url = 'https://github.com/horexdev/deadloader/releases/tag/v9.0.0';
      app.handle({ event: 'notice', data: { kind: 'app_update', version: '9.0.0', url } });
      const toast = app.toasts.at(-1);
      expect(toast?.kind).toBe('info');
      expect(toast?.title).toBe('deadloader 9.0.0 is available');
      expect(toast?.action?.label).toBe('Open release page');
      expect(toast?.duration, 'it stays until closed').toBeNull();
      const { prompts } = await import('./prompts.svelte');
      const asked = vi.spyOn(prompts, 'askLink').mockResolvedValue({ open: false, always: false });
      toast?.action?.onclick();
      await vi.waitFor(() => expect(asked).toHaveBeenCalledWith(url));
      asked.mockRestore();
    });

    it('shows the core’s message when settings.json could not be read (E23)', () => {
      const message = { id: 'E23' as const, args: { reason: 'damaged', kind: 'settings', file: 'settings.json' } };
      app.handle({ event: 'notice', data: { kind: 'settings_unreadable', message } });
      const toast = app.toasts.at(-1);
      expect(toast?.kind).toBe('error');
      expect(toast?.title).toBe('deadloader can’t read your settings.');
    });
  });

  describe('a game update that put the original gameinfo.gi back (F5)', () => {
    // "Fix now" can open the Library; the mock core picks its data by the address, so put it back.
    afterEach(() => {
      history.replaceState(null, '', '/');
    });

    it('says that the mods were restored when the core fixed the file', () => {
      app.handle({ event: 'notice', data: { kind: 'game_updated', fixed: true } });
      expect(app.toasts.at(-1)?.title).toBe('Deadlock updated. Mods are back on');
      expect(app.gameinfoReset).toBe(false);
    });

    it('offers Fix now when automatic fixing is off, and fixes on request', async () => {
      app.handle({ event: 'notice', data: { kind: 'game_updated', fixed: false } });
      expect(app.gameinfoReset).toBe(true);
      const toast = app.toasts.at(-1);
      expect(toast?.title).toBe('Deadlock updated. Mods are off');
      expect(toast?.action?.label).toBe('Fix now');

      const { library } = await import('./api');
      const fix = vi.spyOn(library, 'gameinfo').mockResolvedValue({ state: 'ours', path: 'gameinfo.gi', diff: null });
      await app.fixGameinfo();
      expect(fix).toHaveBeenCalledWith(true);
      expect(app.gameinfoReset).toBe(false);
      expect(app.toasts.at(-1)?.title).toBe('Deadlock updated. Mods are back on');
    });

    it('hands a file changed by another program over to the dialog about it', async () => {
      app.handle({ event: 'notice', data: { kind: 'game_updated', fixed: false } });
      const { library } = await import('./api');
      vi.spyOn(library, 'gameinfo').mockResolvedValue({ state: 'foreign', path: 'gameinfo.gi', diff: null });
      await app.fixGameinfo();
      expect(app.gameinfoReset).toBe(false);
      expect(app.gameinfoForeign).toBe(true);
    });
  });

  describe('data that could not be loaded', () => {
    it('keeps the reason when the library does not load at start, and drops it when a retry works', async () => {
      const { api } = await import('./api');
      const failing = new AppState();
      vi.spyOn(api, 'library').mockRejectedValueOnce({ id: 'E23', args: { reason: 'damaged', file: 'manifest.json' } });
      await failing.start();
      expect(failing.library).toBeNull();
      expect(failing.libraryError?.id).toBe('E23');

      await failing.reloadLibrary();
      expect(failing.library).not.toBeNull();
      expect(failing.libraryError).toBeNull();
    });

    it('keeps the reason when the settings do not load, and retries them', async () => {
      const { api } = await import('./api');
      const failing = new AppState();
      vi.spyOn(api, 'settings').mockRejectedValueOnce({ id: 'E1', args: { reason: 'other' } });
      await failing.start();
      expect(failing.settings).toBeNull();
      expect(failing.settingsError?.id).toBe('E1');

      await failing.reloadSettings();
      expect(failing.settings).not.toBeNull();
      expect(failing.settingsError).toBeNull();
    });
  });

  it('knows how many network requests are running (the sidebar)', () => {
    expect(app.running).toBe(0);
    devtools.setRunning(2);
    expect(app.running).toBe(2);
    devtools.setRunning(0);
    expect(app.running).toBe(0);
  });

  it('follows the game starting and stopping', () => {
    devtools.setGameRunning(true);
    flushSync();
    expect(app.game?.running).toBe(true);
    devtools.setGameRunning(false);
    expect(app.game?.running).toBe(false);
  });

  it('counts running downloads and takes the installed mod into the library', async () => {
    vi.useFakeTimers();
    const before = app.library?.mods.length ?? 0;
    await invoke('download_install', { section: 'mod', modId: 700_001, fileId: 1, name: 'Seven — Ember Coat', author: null });
    expect(app.downloads).toBe(1);
    await vi.advanceTimersByTimeAsync(10_000);
    expect(app.downloads).toBe(0);
    expect(app.library?.mods.length).toBe(before + 1);
  });

  it('asks before Play takes mods out of the game for a profile switch (D13)', async () => {
    await invoke('select_profile', { name: 'Evening' });
    app.library = await invoke('library');
    await app.requestPlay();
    expect(app.confirm?.turned_off.length).toBeGreaterThan(0);
    expect(app.game?.running).toBe(false);

    await app.confirmPlay();
    expect(app.confirm).toBeNull();
    expect(app.library?.applied_profile).toBe('Evening');
    expect(app.game?.running).toBe(true);
  });

  it('plays at once when nothing leaves the game', async () => {
    await app.requestPlay();
    expect(app.confirm).toBeNull();
    expect(app.game?.running).toBe(true);
  });

  it('plays once when Play is pressed twice while a profile switch is looked at', async () => {
    const { shell } = await import('./api');
    // The switch takes nothing out of the game, so Play goes on without asking.
    const preview = vi.spyOn(shell, 'applyPreview').mockResolvedValue({ turned_on: [], turned_off: [] } as never);
    const play = vi.spyOn(shell, 'play');
    await invoke('select_profile', { name: 'Evening' });
    app.library = await invoke('library');
    await Promise.all([app.requestPlay(), app.requestPlay()]);
    expect(preview).toHaveBeenCalled();
    expect(play).toHaveBeenCalledTimes(1);
  });

  it('plays once when the question about the switch is answered twice (D13)', async () => {
    const { shell } = await import('./api');
    const play = vi.spyOn(shell, 'play');
    await invoke('select_profile', { name: 'Evening' });
    app.library = await invoke('library');
    await app.requestPlay();
    await Promise.all([app.confirmPlay(), app.confirmPlay()]);
    expect(play).toHaveBeenCalledTimes(1);
    app.game = { running: false, root: 'D:', installations: 1 };
    await app.confirmPlay();
    expect(play).toHaveBeenCalledTimes(1);
  });

  it('runs the action of a toast once on a double click', () => {
    const undo = vi.fn();
    app.toast({ title: 'Deleted', action: { label: 'Undo', onclick: undo } });
    app.toasts.at(-1)?.action?.onclick();
    app.toasts.at(-1)?.action?.onclick();
    expect(undo).toHaveBeenCalledTimes(1);
  });

  it('takes a notice away when its action was pressed: its question is answered', () => {
    const seen: string[][] = [];
    app.toasts = [];
    app.toast({ title: 'Other' });
    app.toast({ title: 'Deleted', action: { label: 'Undo', onclick: () => seen.push(app.toasts.map((toast) => toast.title)) } });
    app.toasts.at(-1)?.action?.onclick();
    // Gone before the work starts, so a notice about its failure can't be the one that goes.
    expect(seen).toEqual([['Other']]);
    expect(app.toasts.map((toast) => toast.title)).toEqual(['Other']);
  });

  it('says in a notice of its own that the action failed', async () => {
    app.toasts = [];
    const { library } = await import('./api');
    vi.spyOn(library, 'gameinfo').mockRejectedValueOnce({ id: 'E2', args: {} });
    app.handle({ event: 'notice', data: { kind: 'game_updated', fixed: false } });
    expect(app.toasts.map((toast) => toast.kind)).toEqual(['warning']);
    app.toasts.at(-1)?.action?.onclick();
    await vi.waitFor(() => expect(app.toasts.map((toast) => toast.kind)).toEqual(['error']));
    app.toasts = [];
  });

  it.each([
    { kind: 'broken_profiles' as const, names: ['Evening', 'Ranked'] },
    { kind: 'settings_corrected' as const, fields: ['network.proxy'] },
  ])('keeps the notice whose button opens a screen that does not say what it names: $kind', (notice) => {
    app.toasts = [];
    app.handle({ event: 'notice', data: notice });
    app.toasts.at(-1)?.action?.onclick();
    expect(app.toasts).toHaveLength(1);
    app.toasts = [];
    router.go('catalog');
  });

  it('names the changes applied when the game was closed (N12)', async () => {
    const library = app.library as LibraryView;
    const [first, second] = library.mods;
    app.handle({
      event: 'applied_after_game',
      data: {
        changes: 5,
        items: [
          { mod_id: first?.id ?? '', name: first?.name ?? '', kind: 'enable' },
          { mod_id: second?.id ?? '', name: second?.name ?? '', kind: 'disable' },
        ],
        library,
      },
    });
    await vi.waitFor(() => expect(app.toasts.at(-1)?.title).toBe('Deadlock closed. 2 changes applied'));
    expect(app.toasts.at(-1)?.text).toBe(`${first?.name} on and ${second?.name} off`);
    expect(app.toasts.at(-1)?.action).toBeDefined();
  });

  it('shows a failure as a toast', async () => {
    devtools.setGameRunning(true);
    await app.play();
    expect(app.toasts.at(-1)?.kind).toBe('error');
  });

  it('opens D12 from the toast of a failure, with its log entry (155)', () => {
    const message = { id: 'E13', args: { log_id: 'app-20261016-0912-0007' } };
    app.fail(message);
    const toast = app.toasts.at(-1);
    expect(toast?.details?.label).toBe('Details');
    expect(app.error).toBeNull();
    toast?.details?.onclick();
    expect(app.error?.message).toEqual(message);
    app.closeError();
  });

  it('opens D12 for an error with its actions, and closes it', () => {
    const retry = vi.fn();
    app.showError({ id: 'E9', args: { reason: 'too_large', limit: '2147483648' } }, [
      { label: 'Retry', place: 'primary', run: retry },
    ]);
    expect(app.error?.message.id).toBe('E9');
    expect(app.error?.actions.map((a) => a.label)).toEqual(['Retry']);
    app.closeError();
    expect(app.error).toBeNull();
  });

  it('opens D12 for anything thrown, as an internal error', () => {
    app.showError(new Error('boom'));
    expect(app.error?.message).toEqual({ id: 'Internal', args: { detail: 'Error: boom' } });
    expect(app.error?.actions).toEqual([]);
  });

  describe('a mistake of the UI itself', () => {
    it('shows its toast at once, then logs it with its stack and links D12 to the entry', async () => {
      const thrown = new TypeError("Cannot read properties of undefined (reading 'kind')");
      app.fail(thrown);
      // The toast doesn't wait for the log.
      const toast = app.toasts.at(-1);
      expect(toast?.kind).toBe('error');

      await vi.waitFor(() => {
        toast?.details?.onclick();
        expect(app.error?.message.args['log_id']).toEqual(expect.any(String));
      });
      const message = app.error?.message;
      expect(message).toMatchObject({
        id: 'Internal',
        args: { detail: "TypeError: Cannot read properties of undefined (reading 'kind')" },
      });
      const entry = await activity.entry(String(message?.args['log_id']));
      expect(entry?.kind).toBe('app');
      if (entry?.kind !== 'app') {
        throw new Error('an app entry');
      }
      expect(entry.record.lvl).toBe('error');
      expect(entry.record.msg).toBe('ui error');
      expect(entry.record.fields).toEqual({
        error: "TypeError: Cannot read properties of undefined (reading 'kind')",
        stack: thrown.stack,
      });
    });

    it('names the entry in D12 when D12 is already open', async () => {
      app.showError(new Error('boom'));
      expect(app.error?.message.args['log_id']).toBeUndefined();
      await vi.waitFor(() => expect(app.error?.message.args['log_id']).toEqual(expect.any(String)));
      expect(app.error?.message.args['detail']).toBe('Error: boom');
    });

    it('logs something thrown that is not an Error as readable text, without a stack', async () => {
      const log = vi.spyOn(activity, 'logUiError');
      app.fail({ reason: 'odd' });
      await vi.waitFor(() => expect(log).toHaveBeenCalledWith('{"reason":"odd"}', null));
      expect(app.toasts.at(-1)?.kind).toBe('error');
    });

    it('keeps the error without a log entry when the log cannot be written', async () => {
      const log = vi.spyOn(activity, 'logUiError').mockRejectedValue({ id: 'Internal', args: {} });
      app.showError(new Error('boom'));
      await vi.waitFor(() => expect(log).toHaveBeenCalled());
      await Promise.resolve();
      expect(app.error?.message).toEqual({ id: 'Internal', args: { detail: 'Error: boom' } });
    });

    it('logs a call that never got an answer from the core, once, however often its details are opened', async () => {
      const log = vi.spyOn(activity, 'logUiError');
      const lost = { id: 'Internal' as const, args: { detail: 'Error: ipc broke' } };
      const shown = app.message(lost);
      await vi.waitFor(() => expect(log).toHaveBeenCalledWith('Error: ipc broke', null));
      app.showError(shown);
      await vi.waitFor(() => expect(app.error?.message.args['log_id']).toEqual(expect.any(String)));
      app.showError(shown);
      expect(app.error?.message.args['log_id']).toEqual(expect.any(String));
      expect(log).toHaveBeenCalledTimes(1);
    });

    it('never logs a core message again: the core logged it and named the entry', () => {
      const log = vi.spyOn(activity, 'logUiError');
      app.fail({ id: 'E13', args: { log_id: 'app-1' } });
      app.showError({ id: 'E9', args: {} });
      expect(log).not.toHaveBeenCalled();
    });
  });

  describe('downloads finished this session', () => {
    const snapshot = (id: number, state: TaskSnapshot['state']): TaskSnapshot => ({
      id,
      url: `https://gamebanana.com/dl/${id}`,
      file_name: `cafe_${id}.zip`,
      md5: null,
      size: 46_200_000,
      initiator: 'user',
      meta: { section: 'mod', mod_id: '700011', file_id: String(1_800_000 + id), mod_name: 'Cafe (4 Variants)' },
      state,
      bytes: 0,
      total: 46_200_000,
      speed: 0,
    });
    const added = (id: number, state: TaskSnapshot['state'] = { state: 'downloading' }) =>
      app.handle({ event: 'download', data: { event: 'added', task: snapshot(id, state) } });
    const removed = (id: number) => app.handle({ event: 'download', data: { event: 'removed', id } });
    const installed = (id: number, choices: string[][]) =>
      app.handle({
        event: 'installed',
        data: {
          task: id,
          installed: {
            outcome: { mod_id: 'gb-700000', new_files: choices.flat(), choices, skipped: [] },
            changed:
              choices.length === 0 ? { library: app.library as LibraryView, applied: true, waiting_for_game: false } : null,
          },
        },
      });

    it('remembers an installed download once, not as cancelled when it leaves the queue', () => {
      added(41);
      installed(41, []);
      app.handle({ event: 'download', data: { event: 'state', id: 41, state: { state: 'done' } } });
      removed(41);
      expect(app.history.map((h) => [h.name, h.file, h.outcome])).toEqual([['Cafe (4 Variants)', 'cafe_41.zip', 'installed']]);
      expect(app.history[0]?.again).toEqual({ section: 'mod', modId: 700011, fileId: 1800041, author: null });
    });

    it('says that a mod was installed and enabled, with the way to it (N2)', () => {
      const before = app.toasts.length;
      added(44);
      installed(44, []);
      const toast = app.toasts.at(-1);
      expect(app.toasts.length).toBe(before + 1);
      expect(toast?.kind).toBe('success');
      expect(toast?.title).toBe('Cafe (4 Variants) installed and enabled');
      expect(toast?.action?.label).toBe('Show in Library');
      toast?.action?.onclick();
      expect(location.hash).toBe('#/library');
      history.replaceState(null, '', '/');
    });

    describe('says nothing about what the screen shows (236)', () => {
      afterEach(() => {
        app.toasts = [];
        app.pendingOpen = false;
        router.go('catalog');
        history.replaceState(null, '', '/');
      });

      const said = (id: number) => {
        app.toasts = [];
        added(id);
        installed(id, []);
        return app.toasts.map((toast) => toast.title);
      };

      it('installed: not on Downloads and not on the mod’s own page, but on another mod’s', () => {
        router.go('downloads');
        expect(said(51)).toEqual([]);
        router.open('catalog', 'mod', '700011');
        expect(said(52)).toEqual([]);
        router.open('catalog', 'mod', '700012');
        expect(said(53)).toEqual(['Cafe (4 Variants) installed and enabled']);
        router.open('catalog', 'sound', '700011');
        expect(said(54)).toHaveLength(1);
      });

      it('installed: no way to the Library in the Library itself', () => {
        router.go('library');
        expect(said(55)).toHaveLength(1);
        expect(app.toasts[0]?.action).toBeUndefined();
      });

      it('one notice for installs in a row, the last one', () => {
        router.go('catalog');
        said(56);
        added(57);
        installed(57, []);
        expect(app.toasts).toHaveLength(1);
      });

      it('updated: not on Downloads', () => {
        const step = {
          kind: 'applied' as const,
          mod_id: app.library?.mods[0]?.id ?? '',
          changed: { library: app.library as LibraryView, applied: true, waiting_for_game: false },
        };
        router.go('downloads');
        app.toasts = [];
        app.updateStep(step);
        expect(app.toasts).toEqual([]);
        router.go('library');
        app.updateStep(step);
        expect(app.toasts).toHaveLength(1);
      });

      it('a profile applied: not over the open list of changes that has just emptied', async () => {
        const { api } = await import('./api');
        const library = app.library as LibraryView;
        const apply = vi.spyOn(api, 'apply').mockResolvedValue({ library, changed: true, gameinfo_foreign: false });
        router.go('library');
        app.pendingOpen = true;
        app.toasts = [];
        const applied = () => app.toasts.filter((toast) => toast.title.includes('applied')).length;
        await app.apply();
        expect(applied()).toBe(0);
        app.pendingOpen = false;
        await app.apply();
        expect(applied()).toBe(1);
        apply.mockRestore();
      });

      it('gameinfo.gi of another program: not in the Library, where the dialog about it opens', async () => {
        const { api } = await import('./api');
        const library = app.library as LibraryView;
        const apply = vi.spyOn(api, 'apply').mockResolvedValue({ library, changed: true, gameinfo_foreign: true });
        const warnings = () => app.toasts.filter((toast) => toast.kind === 'warning').length;
        router.go('library');
        app.toasts = [];
        await app.apply();
        expect(warnings()).toBe(0);
        router.go('catalog');
        await app.apply();
        expect(warnings()).toBe(1);
        app.gameinfoForeign = false;
        apply.mockRestore();
      });

      it('mods off after a game update: not in the Library, which has a banner with the same button', () => {
        router.go('library');
        app.toasts = [];
        app.handle({ event: 'notice', data: { kind: 'game_updated', fixed: false } });
        expect(app.toasts).toEqual([]);
        expect(app.gameinfoReset).toBe(true);
        router.go('catalog');
        app.handle({ event: 'notice', data: { kind: 'game_updated', fixed: false } });
        app.handle({ event: 'notice', data: { kind: 'game_updated', fixed: true } });
        expect(app.toasts.map((toast) => toast.title)).toEqual(['Deadlock updated. Mods are back on']);
      });

      it('updates found: not in the Library, which counts them', async () => {
        const { updates } = await import('./api');
        const check = vi.spyOn(updates, 'check').mockResolvedValue({ checks: [], available: 2, stopped: null });
        router.go('library');
        app.toasts = [];
        await app.checkUpdates();
        expect(app.toasts).toEqual([]);
        router.go('catalog');
        await app.checkUpdates();
        expect(app.toasts).toHaveLength(1);
        check.mockRestore();
      });
    });

    it('says nothing yet while the download still waits for a variant to be picked', () => {
      const before = app.toasts.length;
      added(45);
      installed(45, [['f-a', 'f-b']]);
      expect(app.toasts.length).toBe(before);
    });

    it('keeps a download with variants waiting for the choice (D4)', () => {
      added(42);
      installed(42, [['f-a', 'f-b', 'f-c']]);
      removed(42);
      expect(app.history).toEqual([]);
      expect(app.choices).toEqual([
        {
          key: 'task-42',
          modId: 'gb-700000',
          choices: [['f-a', 'f-b', 'f-c']],
          name: 'Cafe (4 Variants)',
          file: 'cafe_42.zip',
          size: 46_200_000,
          source: { section: 'mod', modId: 700011, fileId: 1800042 },
        },
      ]);
    });

    it('remembers cancelled downloads, and failed ones that were removed', () => {
      added(43);
      removed(43);
      added(44, { state: 'failed', message: { id: 'E9', args: {} } });
      removed(44);
      expect(app.history.map((h) => [h.file, h.outcome])).toEqual([
        ['cafe_44.zip', 'removed'],
        ['cafe_43.zip', 'cancelled'],
      ]);
    });

    it('remembers an update that finished as updated', () => {
      app.handle({
        event: 'download',
        data: { event: 'added', task: { ...snapshot(45, { state: 'installing' }), meta: { ...snapshot(45, { state: 'queued' }).meta, replaces: '1', version: '2.0' } } },
      });
      app.handle({ event: 'download', data: { event: 'state', id: 45, state: { state: 'done' } } });
      removed(45);
      expect(app.history.map((h) => [h.outcome, h.version])).toEqual([['updated', '2.0']]);
    });

    it('turns the picked variant on and remembers it', async () => {
      added(46);
      installed(46, [['gb-700000-1-0', 'gb-700000-1-1']]);
      removed(46);
      expect(await app.chooseVariant('task-46', ['gb-700000-1-1'], 'blue')).toBe(true);
      expect(app.choices).toEqual([]);
      expect(app.history.map((h) => [h.outcome, h.variant])).toEqual([['installed', 'blue']]);
    });

    it('puts a choice aside: the mod stays in the library, not turned on', () => {
      added(47);
      installed(47, [['a', 'b']]);
      app.putChoiceAside('task-47');
      expect(app.choices).toEqual([]);
      expect(app.history.map((h) => h.outcome)).toEqual(['kept']);
      app.clearHistory();
      expect(app.history).toEqual([]);
    });
  });
});

