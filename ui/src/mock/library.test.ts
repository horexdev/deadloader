import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { Changed, ForeignReport, GameinfoStatus, LibraryView, Pending, UiEvent } from '../lib/api';
import { devtools, invoke, resetMock } from './core';
import { LibraryMock, libraryMods } from './library';

beforeEach(() => {
  // The Library's own mock data is seeded on its route.
  history.replaceState(null, '', '/#/library');
  resetMock();
});

function host(running = false) {
  const library: LibraryView = {
    selected_profile: 'Evening',
    applied_profile: 'Evening',
    pending: false,
    pending_count: 0,
    mods: libraryMods(),
    conflicts: [],
  };
  return { library, gameRunning: running, gameRoot: 'D:\\Deadlock', catalogEnabled: () => true, push: () => undefined };
}

describe('the library mock', () => {
  it('applies edits at once while the game is closed', async () => {
    const changed = await invoke<Changed>('set_enabled', { modId: 'gb-710001', enabled: false });
    expect(changed.applied).toBe(true);
    expect(changed.library.pending_count).toBe(0);
  });

  it('lists edits made while the game runs, takes them back one by one, and applies the rest when it closes', async () => {
    devtools.setGameRunning(true);
    const changed = await invoke<Changed>('set_enabled', { modId: 'gb-710001', enabled: false });
    expect(changed.waiting_for_game).toBe(true);
    await invoke('move_mod', { modId: 'gb-710011', index: 0 });
    let pending = await invoke<Pending>('pending');
    expect(pending.changes.map((c) => c.kind).sort()).toEqual(['disable', 'order']);
    await invoke('pending_revert', { modId: 'gb-710001', aspect: 'enabled' });
    pending = await invoke<Pending>('pending');
    expect(pending.changes.map((c) => c.kind)).toEqual(['order']);

    devtools.setGameRunning(false);
    pending = await invoke<Pending>('pending');
    expect(pending.changes).toEqual([]);
    expect(pending.applied_after_game?.changes.length).toBe(1);
    const undone = await invoke<Changed>('pending_undo_applied');
    expect(undone.library.mods[0]?.id).toBe('gb-710001');
  });

  it('switches a part of a mod on and off, and takes it back with the pending change', async () => {
    const part = async (on: boolean) => {
      const changed = await invoke<Changed>('switch_part', { modId: 'gb-710004', file: 'gb-710004-team', on });
      return changed.library.mods.find((m) => m.id === 'gb-710004');
    };
    expect((await part(false))?.add_ons).toEqual([['gb-710004-1', true], ['gb-710004-team', false]]);
    devtools.setGameRunning(true);
    expect((await part(true))?.pending).toBe(true);
    const pending = await invoke<Pending>('pending');
    expect(pending.changes).toMatchObject([{ kind: 'variant', from: [], to: ['gb-710004-team'] }]);
    const back = await invoke<Changed>('pending_revert', { modId: 'gb-710004', aspect: 'files' });
    expect(back.library.pending_count).toBe(0);
    expect(back.library.mods.find((m) => m.id === 'gb-710004')?.add_ons[1]).toEqual(['gb-710004-team', false]);
    devtools.setGameRunning(false);
  });

  it('has several variants of a mod on, and their order waits for the game like a change', async () => {
    history.replaceState(null, '', '/?scenario=library-versions#/library');
    resetMock();
    const celeste = (library: LibraryView) => library.mods.find((m) => m.id === 'gb-710003');
    const on = (library: LibraryView) => celeste(library)?.variant_groups[0]?.active;
    const before = await invoke<LibraryView>('library');
    expect(on(before)).toEqual(['gb-710003-crimson', 'gb-710003-pink']);
    expect(before.pending).toBe(false);
    devtools.setGameRunning(true);
    const files = ['gb-710003-pink', 'gb-710003-crimson'];
    const changed = await invoke<Changed>('switch_variants', { modId: 'gb-710003', files });
    expect(changed.waiting_for_game).toBe(true);
    expect((await invoke<Pending>('pending')).changes).toMatchObject([{ kind: 'variant_order', files }]);
    const back = await invoke<Changed>('pending_revert', { modId: 'gb-710003', aspect: 'files' });
    expect(on(back.library)).toEqual(['gb-710003-crimson', 'gb-710003-pink']);
    expect(back.library.pending_count).toBe(0);
    devtools.setGameRunning(false);
    const one = await invoke<Changed>('switch_part', { modId: 'gb-710003', file: 'gb-710003-crimson', on: false });
    expect(on(one.library)).toEqual(['gb-710003-pink']);
    const off = await invoke<Changed>('switch_part', { modId: 'gb-710003', file: 'gb-710003-pink', on: false });
    expect(celeste(off.library)?.enabled).toBe(false);
    expect(on(off.library)).toEqual(['gb-710003-pink']);
  });

  it('switches the mod off with its last part', async () => {
    const changed = await invoke<Changed>('switch_part', { modId: 'gb-710001', file: 'gb-710001-1', on: false });
    const mod = changed.library.mods.find((m) => m.id === 'gb-710001');
    expect(mod?.enabled).toBe(false);
    expect(mod?.add_ons).toEqual([['gb-710001-1', true]]);
  });

  it('sets up the running board with four pending changes', () => {
    const mock = new LibraryMock(host());
    mock.scenario('library-running');
    expect(mock.changes().map((c) => c.kind).sort()).toEqual(['disable', 'enable', 'order', 'variant']);
  });

  it('sets up the applied board: the game closed after the UI subscribed, and the four changes went in with Undo', () => {
    const pushed: UiEvent[] = [];
    const mock = new LibraryMock({ ...host(), push: (event) => pushed.push(event) });
    mock.scenario('library-applied');
    expect(mock.changes()).toHaveLength(4);
    mock.subscribed();
    const applied = pushed.find((e) => e.event === 'applied_after_game');
    // N12 names the four changes.
    expect(applied?.event === 'applied_after_game' && applied.data.items.map((c) => c.kind).sort()).toEqual([
      'disable',
      'enable',
      'order',
      'variant',
    ]);
    expect(mock.changes()).toEqual([]);
    expect(mock.auto?.changes).toHaveLength(4);
  });

  it('sets up the profile switch board with the files it adds, removes and renumbers', () => {
    const mock = new LibraryMock(host());
    mock.scenario('library-switch');
    const pending = mock.handlers().pending?.({}) as Pending;
    expect(pending.switch).toEqual({ from: 'Evening', to: 'Weekend', turned_on: 1, turned_off: 3 });
    const { files } = pending.folder;
    expect(files.filter((f) => f.kind === 'added').map((f) => [f.name, f.to_slot])).toEqual([['Wraith — Formal', 7]]);
    expect(files.filter((f) => f.kind === 'removed').map((f) => f.from_slot)).toEqual([7, 8, 9]);
    expect(files.filter((f) => f.kind === 'renumbered').map((f) => [f.from_slot, f.to_slot])).toEqual([[10, 8]]);
    expect([pending.folder.added, pending.folder.removed, pending.folder.renumbered]).toEqual([1, 3, 1]);
  });

  it('sets up the applying board: an apply reports its progress once the UI listens, then ends', () => {
    vi.useFakeTimers();
    try {
      const pushed: UiEvent[] = [];
      const mock = new LibraryMock({ ...host(), push: (event) => pushed.push(event) });
      mock.scenario('library-applying');
      mock.subscribed();
      vi.advanceTimersByTime(60_000);
      const reports = pushed.flatMap((e) => (e.event === 'applying' ? [e.data] : []));
      expect(reports.length).toBeGreaterThan(5);
      expect(reports.at(-1)?.finished).toBe(true);
      const running = reports.slice(0, -1);
      expect(running.every((r) => !r.finished && r.done <= r.total)).toBe(true);
      // The board's moment: every file linked but one, copied, with the time left.
      expect(running.some((r) => r.linked === 9 && r.copied === 1 && r.left_ms !== null)).toBe(true);
    } finally {
      vi.useRealTimers();
    }
  });

  it('takes a foreign file under management and fixes gameinfo after Steam checked the files', async () => {
    resetMock();
    const mock = new LibraryMock(host());
    mock.scenario('library-foreign');
    const handlers = mock.handlers();
    const before = handlers.foreign_files?.({}) as ForeignReport;
    expect(before.items.map((i) => i.name)).toContain('pak01_dir.vpk');
    handlers.foreign_take?.({ name: 'pak01_dir.vpk', modName: 'Haze skin' });
    const after = handlers.foreign_files?.({}) as ForeignReport;
    expect(after.items.map((i) => i.name)).not.toContain('pak01_dir.vpk');

    mock.scenario('library-gameinfo-foreign');
    expect((handlers.gameinfo_status?.({ fix: true }) as GameinfoStatus).state).toBe('foreign');
    handlers.verify_game_files?.({});
    expect((handlers.gameinfo_status?.({ fix: true }) as GameinfoStatus).state).toBe('ours');
  });
});
