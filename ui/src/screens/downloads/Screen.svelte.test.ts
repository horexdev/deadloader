import { flushSync } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

// The screen talks to the mock core, the same one `pnpm dev:mock` uses; calls are recorded.
const calls: { command: string; args: Record<string, unknown> }[] = [];
vi.mock('@tauri-apps/api/core', async () => {
  const mock = await import('../../mock/core');
  return {
    ...mock,
    invoke: (command: string, args: Record<string, unknown> = {}) => {
      calls.push({ command, args });
      return mock.invoke(command, args);
    },
  };
});

const { AppState } = await import('../../lib/app.svelte');
const { resetMock } = await import('../../mock/core');
const { default: Screen } = await import('./Screen.svelte');
const { all, click, doubleClick, laterPress, one, render } = await import('../../lib/test/render');

async function start(scenario: string | null) {
  history.replaceState(null, '', scenario ? `/?scenario=${scenario}` : '/');
  resetMock();
  const app = new AppState();
  await app.start();
  await vi.waitFor(() => expect(app.network.kind).not.toBe('local_mode'));
  calls.length = 0;
  return app;
}

const plain = (text: string | null | undefined) => (text ?? '').replaceAll(String.fromCharCode(0xa0), ' ').replace(/\s+/g, ' ').trim();

function rowNamed(target: HTMLElement, name: string): HTMLElement {
  const row = all(target, '[role="listitem"]').find((r) => r.getAttribute('aria-label')?.startsWith(name));
  if (!row) {
    throw new Error(`no row ${name}`);
  }
  return row;
}

beforeEach(() => {
  calls.length = 0;
});

afterEach(() => {
  vi.restoreAllMocks();
});

describe('the Downloads screen (S6)', () => {
  it('shows the empty state with the catalog and Add from disk', async () => {
    const app = await start(null);
    const { target } = render(Screen, { app });
    expect(one(target, '.dl-empty__title').textContent).toBe('No downloads');
    expect(one<HTMLAnchorElement>(target, '.dl-empty a').getAttribute('href')).toBe('#/catalog');
    expect(target.querySelector('.queue')).toBeNull();
  });

  it('lists the queue in the design’s order with totals and limits', async () => {
    const app = await start('downloads');
    const { target } = render(Screen, { app });
    const stats = plain(one(target, '.stats').textContent);
    expect(stats).toContain('Active 6');
    expect(stats).toContain('Queued 2');
    expect(stats).toContain('Up to 4 downloads at a time · no speed limit');
    const stages = all(target, '.queue [role="listitem"] .stage').map((s) => plain(s.textContent));
    expect(stages[0]).toBe('Waiting for your choice');
    expect(stages.at(-1)).toBe('Queued');
    expect(stages).toContain('Failed');
    expect(stages).toContain('Verifying');
    const update = rowNamed(target, 'Seven — Storm Crown');
    expect(plain(update.querySelector('.dl-badge')?.textContent)).toBe('Update v2');
    expect(update.querySelector<HTMLAnchorElement>('a.name')?.getAttribute('href')).toMatch(/^#\/catalog\/mod\/\d+$/);
  });

  it('shows the mod’s picture in each row, and the placeholder without one or when it can’t be loaded', async () => {
    const app = await start('downloads');
    const { target } = render(Screen, { app });
    const row = rowNamed(target, 'Vindicta — Coral Reef');
    const task = app.tasks.find((t) => t.meta.mod_name === 'Vindicta — Coral Reef');
    const img = one<HTMLImageElement>(row, 'img.thumb');
    expect(img.getAttribute('src')).toBe(`https://dl.localhost/img/${task?.meta.thumbnail}`);
    expect(img.getAttribute('alt')).toBe('');
    expect(row.querySelector('span.thumb')).toBeNull();
    // A skeleton and a spinner under the picture until it has loaded.
    expect(one(row, '[aria-busy="true"] .dl-skel')).toBeTruthy();
    expect(one(row, '[aria-busy="true"] .dl-spinner')).toBeTruthy();
    img.dispatchEvent(new Event('load'));
    flushSync();
    expect(row.querySelector('[aria-busy="true"], .dl-skel, .dl-spinner')).toBeNull();
    const plainRow = rowNamed(target, 'Always Show Item Icons');
    expect(plainRow.querySelector('img')).toBeNull();
    expect(plainRow.querySelector('span.thumb')).not.toBeNull();
    img.dispatchEvent(new Event('error'));
    flushSync();
    expect(row.querySelector('img')).toBeNull();
    expect(row.querySelector('span.thumb')).not.toBeNull();
    expect(row.querySelector('.dl-spinner')).toBeNull();
  });

  it('pauses, resumes and cancels a download', async () => {
    const app = await start('downloads');
    const { target } = render(Screen, { app });
    click(one(rowNamed(target, 'Vindicta — Coral Reef'), 'button[aria-label^="Pause:"]'));
    click(one(rowNamed(target, 'Haze — Midnight Bloom — Paused'), 'button[aria-label^="Resume:"]'));
    click(one(rowNamed(target, 'Kelvin — Porcelain'), 'button[aria-label^="Cancel download of"]'));
    await vi.waitFor(() => expect(calls.filter((c) => c.command === 'download_control')).toHaveLength(3));
    expect(calls.map((c) => c.args.action)).toEqual(['pause', 'resume', 'cancel']);
  });

  it('shows a failure in the row with Retry, and its details in D12 on request', async () => {
    const app = await start('downloads');
    const { target } = render(Screen, { app });
    const row = rowNamed(target, 'Dynamo — Neon Rider');
    expect(plain(one(row, '.error').textContent)).toContain('deadloader can’t unpack this RAR archive.');
    click(one(row, '.error button'));
    await vi.waitFor(() => expect(calls.at(-1)?.args).toMatchObject({ action: 'retry' }));
    const big = rowNamed(target, 'Lady Geist — Ember Coat');
    expect(plain(one(big, '.error').textContent)).toContain('It would unpack to 3.80 GB. The limit is 2.00 GB.');
    const details = all(big, '.error button').find((b) => b.textContent?.includes('Show details'));
    click(details as HTMLElement);
    expect(app.error?.message.id).toBe('E9');
    expect(app.error?.actions.map((a) => a.label)).toEqual(['Remove task', 'Open Settings → Downloads']);
    expect(app.error?.actions[1]?.href).toBe('#/settings/downloads');
  });

  it('leads to the mod page when the file isn’t available on GameBanana (E27)', async () => {
    const app = await start('downloads');
    app.tasks = app.tasks.map((task) =>
      task.meta.mod_name === 'Dynamo — Neon Rider' ? { ...task, state: { state: 'failed', message: { id: 'E27', args: {} } } } : task,
    );
    const { target } = render(Screen, { app });
    const row = rowNamed(target, 'Dynamo — Neon Rider');
    expect(plain(one(row, '.error').textContent)).toContain('This file isn’t available on GameBanana right now.');
    expect(all(row, '.error button').some((b) => b.textContent?.includes('Retry'))).toBe(true);
    click(all(row, '.error button').find((b) => b.textContent?.includes('Show details')) as HTMLElement);
    expect(app.error?.actions.map((a) => a.label)).toEqual(['Remove task', 'Open mod page']);
    expect(app.error?.actions[1]?.href).toMatch(/^#\/catalog\//);
  });

  it('shows the kept archive of a RAR that can’t be unpacked in File Explorer (E11)', async () => {
    const app = await start('downloads');
    const { target } = render(Screen, { app });
    const row = rowNamed(target, 'Dynamo — Neon Rider');
    const task = app.tasks.find((t) => t.meta.mod_name === 'Dynamo — Neon Rider');
    const open = all(row, '.error button').find((b) => b.textContent?.includes('Open folder'));
    expect(open).toBeDefined();
    expect(row.querySelector('[role="status"]')).toBeNull();
    click(open as HTMLElement);
    await vi.waitFor(() => expect(calls.find((c) => c.command === 'download_show_archive')?.args).toEqual({ id: task?.id }));
    await vi.waitFor(() => expect(plain(one(row, '.error [role="status"]').textContent)).toBe('Opened in Explorer'));
    const other = rowNamed(target, 'Lady Geist — Ember Coat');
    expect(all(other, '.error button').some((b) => b.textContent?.includes('Open folder'))).toBe(false);
  });

  it('cancels a download while it is verified or installed, and says so in the history', async () => {
    const app = await start('downloads');
    const { target } = render(Screen, { app });
    for (const name of ['Abrams — Brass Knight', 'Wraith — Ashen Veil']) {
      click(one(rowNamed(target, name), 'button[aria-label^="Cancel download of"]'));
      laterPress();
      await vi.waitFor(() => expect(app.tasks.some((task) => task.meta.mod_name === name)).toBe(false));
    }
    await vi.waitFor(() => expect(calls.filter((c) => c.args.action === 'cancel')).toHaveLength(2));
    await vi.waitFor(() => expect(app.tasks.some((t) => ['verifying', 'installing'].includes(t.state.state))).toBe(false));
    const cancelled = app.history.filter((h) => h.outcome === 'cancelled').map((h) => h.name);
    expect(cancelled).toEqual(expect.arrayContaining(['Abrams — Brass Knight', 'Wraith — Ashen Veil']));
  });

  it('lets the user pick a variant in D4 and turns it on', async () => {
    const app = await start('downloads-choice');
    const { target } = render(Screen, { app });
    click(one(rowNamed(target, 'Pocket — Four Outfits'), 'button.dl-btn--primary'));
    const dialog = one(document.body, '.dl-dialog');
    expect(one(dialog, '.dl-dialog__title').textContent).toBe('Which variant to turn on?');
    expect(plain(dialog.textContent)).toContain('The archive has 4 variants of Pocket — Four Outfits.');
    const options = all<HTMLInputElement>(dialog, 'input[type="radio"]');
    expect(options).toHaveLength(4);
    expect(plain(dialog.querySelector('.versions .row')?.textContent)).toContain('Tracksuit');
    click(options[2] as HTMLElement);
    click(one(dialog, '.dl-dialog__foot .dl-btn--primary'));
    await vi.waitFor(() => expect(app.choices).toEqual([]));
    expect(calls.find((c) => c.command === 'choose')?.args).toEqual({ modId: 'gb-700042', files: ['gb-700042-1-2'] });
    expect(app.history[0]?.variant).toBe('Racing silks');
    // "Finished this session" says it; a notice would say it twice (236).
    expect(app.toasts.filter((toast) => toast.title.includes('Pocket'))).toEqual([]);
  });

  it('turns on several variants at once in D4, in their order', async () => {
    const app = await start('downloads-choice');
    const { target } = render(Screen, { app });
    click(one(rowNamed(target, 'Pocket — Four Outfits'), 'button.dl-btn--primary'));
    const dialog = one(document.body, '.dl-dialog');
    const ok = () => one(dialog, '.dl-dialog__foot .dl-btn--primary');
    const link = () => click(one(dialog, 'button.dl-link'));
    const boxes = () => all<HTMLInputElement>(dialog, 'input[type="checkbox"]');
    link();
    flushSync();
    expect(one(dialog, '.dl-dialog__title').textContent).toBe('What to turn on?');
    expect(plain(dialog.textContent)).toContain('Where they overlap, the higher one shows.');
    expect(ok().textContent).toContain('Turn on 1 file');
    click(boxes()[0] as HTMLElement);
    flushSync();
    expect(boxes().some((b) => b.checked)).toBe(false);
    expect(ok().getAttribute('aria-disabled')).toBe('true');
    click(ok());
    expect(calls.some((c) => c.command === 'choose')).toBe(false);
    // One again: there is always one chosen.
    link();
    flushSync();
    expect(all<HTMLInputElement>(dialog, 'input[type="radio"]').map((r) => r.checked)).toEqual([true, false, false, false]);
    link();
    flushSync();
    click(boxes()[2] as HTMLElement);
    flushSync();
    expect(ok().textContent).toContain('Turn on 2 files');
    click(one(dialog, '[aria-label="Move down"]'));
    flushSync();
    click(ok());
    await vi.waitFor(() => expect(app.choices).toEqual([]));
    expect(calls.find((c) => c.command === 'choose')?.args).toEqual({ modId: 'gb-700042', files: ['gb-700042-1-2', 'gb-700042-1-0'] });
    expect(app.history[0]?.variant).toBe('Racing silks and Tracksuit');
  });

  it('remembers what finished this session, and clears it', async () => {
    const app = await start('downloads');
    const { target } = render(Screen, { app });
    const words = all(target, '.history [role="listitem"]').map((r) => plain(r.textContent));
    expect(words.some((w) => w.includes('Updated to v2'))).toBe(true);
    expect(words.some((w) => w.includes('Cancelled'))).toBe(true);
    click(one(target, '.history button'));
    flushSync();
    expect(app.history).toEqual([]);
    expect(plain(one(target, '.history').textContent)).toContain('Nothing finished yet in this session.');
  });

  it('says downloads wait while offline, and tries again on request', async () => {
    const app = await start('downloads-offline');
    const { target } = render(Screen, { app });
    expect(plain(one(target, '.dl-banner').textContent)).toContain('Offline. Downloads are paused');
    expect(all(target, '.stage').map((s) => plain(s.textContent))).toContain('Paused · offline');
    click(one(target, '.dl-banner button'));
    await vi.waitFor(() => expect(calls.some((c) => c.command === 'catalog_retry_now')).toBe(true));
  });

  it('says the disk is full and retries those downloads', async () => {
    const app = await start('downloads-disk-full');
    const { target } = render(Screen, { app });
    const banner = one(target, '.dl-banner--error');
    expect(plain(banner.textContent)).toContain('Not enough disk space.');
    expect(one<HTMLAnchorElement>(banner, 'a').getAttribute('href')).toBe('#/library');
    click(one(banner, 'button'));
    await vi.waitFor(() => expect(calls.filter((c) => c.args.action === 'retry').length).toBeGreaterThan(0));
  });

  describe('a double click runs it once', () => {
    it('Cancel takes away one download, not the next one that moved under the pointer', async () => {
      const app = await start('downloads');
      const { target } = render(Screen, { app });
      const cancels = () => all(target, '.queue button').filter((b) => /^(Cancel|Remove)/.test(b.getAttribute('aria-label') ?? ''));
      const before = cancels().length;
      expect(before).toBeGreaterThan(2);
      await doubleClick(() => cancels()[1]);
      expect(calls.filter((c) => c.args.action === 'cancel')).toHaveLength(1);
    });

    it('Open folder opens one window', async () => {
      const app = await start('downloads');
      const { target } = render(Screen, { app });
      const row = () => rowNamed(target, 'Dynamo — Neon Rider');
      await doubleClick(() => all(row(), '.error button').find((b) => b.textContent?.includes('Open folder')));
      await vi.waitFor(() => expect(one(row(), '.error [role="status"]')).toBeTruthy());
      expect(calls.filter((c) => c.command === 'download_show_archive')).toHaveLength(1);
    });

    it('Pause doesn’t pause and resume', async () => {
      const app = await start('downloads');
      const { target } = render(Screen, { app });
      await doubleClick(() => all(target, '.buttons button')[0]);
      expect(new Set(calls.filter((c) => c.command === 'download_control').map((c) => c.args.action))).toEqual(new Set(['pause']));
    });

    it('Download again downloads the file once', async () => {
      const app = await start(null);
      app.remember({
        key: 'task-1',
        name: 'Haze',
        file: 'haze.zip',
        outcome: 'cancelled',
        at: Date.now(),
        again: { section: 'mod', modId: 1, fileId: 2, author: null },
      });
      const { target } = render(Screen, { app });
      const again = one(target, 'button[aria-label*="haze.zip"]');
      again.click();
      again.click();
      await vi.waitFor(() => expect(app.history).toHaveLength(0));
      expect(calls.filter((c) => c.command === 'download_install')).toHaveLength(1);
    });
  });
});
