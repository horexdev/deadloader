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
Object.defineProperty(HTMLElement.prototype, 'clientHeight', {
  configurable: true,
  get(this: HTMLElement) {
    return this.classList.contains('viewport') ? 800 : 0;
  },
});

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

/** Without the marks that keep a name's direction. */
function plain(text: string | null | undefined): string {
  return (text ?? '').replace(/[\u2068\u2069]/g, '');
}

function names(root: ParentNode): string[] {
  return all(root, '.dl-row__name').map((n) => n.textContent ?? '');
}

/** The sections by their headings: the mods in each, with the numbers they show. */
function sections(root: ParentNode): Record<string, string[]> {
  return Object.fromEntries(
    all(root, 'section.part').map((part) => [
      one(part, 'h2').textContent ?? '',
      all(part, '.dl-row').map((row) => [row.querySelector('.dl-row__number')?.textContent, one(row, '.dl-row__name').textContent].filter(Boolean).join(' ')),
    ]),
  );
}

function row(root: ParentNode, name: string): HTMLElement {
  const found = all(root, '.dl-row').find((r) => one(r, '.dl-row__name').textContent === name);
  if (!found) {
    throw new Error(`no row "${name}"`);
  }
  return found;
}

const toggleOf = (r: HTMLElement) => one<HTMLInputElement>(r, 'input[role=switch]');

function pointer(root: ParentNode, into: boolean): void {
  fire(one(root, '.viewport'), into ? 'pointerenter' : 'pointerleave', { bubbles: false });
}

async function choose(root: ParentNode, mod: string, item: string): Promise<void> {
  click(one(row(root, mod), '[aria-haspopup="menu"]'));
  await settle();
  const found = all(root, '[role="menuitem"]').find((i) => i.textContent?.trim() === item);
  if (!found) {
    throw new Error(`no "${item}" in the menu of ${mod}`);
  }
  click(found);
  await settle();
}

const menuOf = async (root: ParentNode, mod: string): Promise<string[]> => {
  click(one(row(root, mod), '[aria-haspopup="menu"]'));
  await settle();
  const items = all(root, '[role="menuitem"]').map((i) => i.textContent?.trim() ?? '');
  keydown(document.activeElement ?? document.body, 'Escape');
  return items;
};

beforeEach(() => {
  vi.useRealTimers();
});

afterEach(() => {
  vi.restoreAllMocks();
  devtools.setGameRunning(false);
});

describe('the Library screen', () => {
  it('separates the mods that are on, in the profile’s order, from the others, by name', async () => {
    const target = await start();
    expect(one(target, 'h1').textContent).toBe('Library');
    expect(one(target, '.sub').textContent).toMatch(/^11 mods, 459\sMB on disk$/);
    const lists = sections(target);
    expect(Object.keys(lists)).toEqual(['On in profile Default', 'Off']);
    expect(lists['On in profile Default']?.slice(0, 3)).toEqual([
      '1 Haze — Midnight Bloom',
      '2 Yamato — Ember Coat',
      '3 Celeste — Coral Reef',
    ]);
    expect(lists['On in profile Default']).toHaveLength(9);
    expect(lists.Off).toEqual(['haze_nightshift', 'Wraith — Formal']);
    expect(all(target, '.dl-section__count').map((c) => c.textContent)).toEqual(['9', '2']);
    expect(target.textContent).toContain('The higher a mod, the more it counts');
  });

  it('filters by what needs attention, each with its count, and searches', async () => {
    const target = await start();
    const filters = all(target, '[role=radiogroup] [role=radio]');
    expect(filters.map((f) => f.textContent?.replace(/\s+/g, ' ').trim())).toEqual(['All 11', 'With an update 1', 'Overlapping 2']);
    click(filters[2] as HTMLElement);
    await settle();
    expect(names(target)).toEqual(['Yamato — Ember Coat', 'Yamato — Porcelain']);
    // The number stays the mod's place in the whole order.
    expect(all(target, '.dl-row__number').map((n) => n.textContent)).toEqual(['2', '5']);
    click(filters[0] as HTMLElement);
    const search = one<HTMLInputElement>(target, 'input[type=search]');
    search.value = 'your pc';
    fire(search, 'input');
    await new Promise((resolve) => setTimeout(resolve, 200));
    await settle();
    expect(names(target)).toEqual(['haze_nightshift']);
    search.value = 'nothing like this';
    fire(search, 'input');
    await new Promise((resolve) => setTimeout(resolve, 200));
    await settle();
    expect(target.textContent).toContain('Nothing found');
    expect(target.querySelector('section.part')).toBeNull();
  });

  it('says in the row whom the mod covers and who covers it, the first by name and how many more', async () => {
    const target = await start('library-overlaps');
    const notes = (name: string) => all(row(target, name), '.dl-row__note').map((n) => n.textContent);
    expect(notes('Haze — Midnight Bloom')).toEqual(['Covers Yamato — Porcelain and 2 more']);
    expect(notes('Yamato — Porcelain')).toEqual(['Covered by Yamato — Ember Coat and 1 more', 'Covers Seven — Storm Glass']);
    expect(notes('Celeste — Coral Reef')).toEqual([]);
    expect(target.querySelector('.dl-row .dl-badge')).toBeNull();
  });

  it('says author, version, variant and how many files in the row', async () => {
    const target = await start();
    const sub = (name: string) => one(row(target, name), '.dl-row__sub').firstElementChild?.textContent;
    expect(sub('Haze — Midnight Bloom')).toBe('lumen, v2');
    expect(sub('Celeste — Coral Reef')).toBe('velvet.paw, v1, variant celeste_coral_pink');
    expect(sub('McGinnis — Brass Knight')).toBe('orbit, v1, 2 files');
    expect(sub('haze_nightshift')).toBe('Added from your PC');
  });

  it('folds a section away and back', async () => {
    const target = await start();
    const head = all(target, '.dl-section__head')[0] as HTMLElement;
    const fold = one(head, 'button');
    expect(fold.getAttribute('aria-expanded')).toBe('true');
    click(fold);
    expect(fold.getAttribute('aria-expanded')).toBe('false');
    expect(names(target)).toEqual(['haze_nightshift', 'Wraith — Formal']);
    click(fold);
    expect(names(target)).toHaveLength(11);
  });

  describe('a mod that was just switched', () => {
    const states = (target: HTMLElement) => all(target, '.dl-row').map((r) => `${one(r, '.dl-row__name').textContent}: ${toggleOf(r).checked}`);

    it('stays where it is while the pointer is in the list, then moves', async () => {
      const target = await start();
      const before = names(target);
      pointer(target, true);
      for (const name of ['Yamato — Ember Coat', 'Celeste — Coral Reef', 'haze_nightshift']) {
        fire(one(target, '.viewport'), 'pointerdown');
        toggleOf(row(target, name)).focus();
        toggleOf(row(target, name)).click();
        await settle();
      }
      expect(names(target)).toEqual(before);
      expect(states(target)).toContain('Yamato — Ember Coat: false');
      expect(states(target)).toContain('haze_nightshift: true');
      expect(one(row(target, 'Yamato — Ember Coat'), '.dl-row__number').textContent).toBe('2');
      expect(one(row(target, 'Abrams — Ashen Veil'), '.dl-row__number').textContent).toBe('7');
      // The counts say how many are on now.
      expect(all(target, '.dl-section__count').map((c) => c.textContent)).toEqual(['8', '3']);
      pointer(target, false);
      await settle();
      const lists = sections(target);
      expect(lists.Off).toEqual(['Celeste — Coral Reef', 'Wraith — Formal', 'Yamato — Ember Coat']);
      expect(lists['On in profile Default']).toContain('6 haze_nightshift');
      expect(lists['On in profile Default']).toHaveLength(8);
    });

    it('stays while the keyboard is in the list, then moves', async () => {
      const target = await start();
      const before = names(target);
      const first = row(target, before[0] ?? '');
      first.focus();
      keydown(first, ' ');
      await settle();
      expect(app.library?.mods[0]?.enabled).toBe(false);
      expect(names(target)).toEqual(before);
      keydown(document.body, 'Tab');
      one(target, 'input[type=search]').focus();
      await settle();
      expect(sections(target).Off).toContain(before[0]);
    });

    it('can’t be dragged where it no longer belongs', async () => {
      const target = await start();
      pointer(target, true);
      toggleOf(row(target, 'Yamato — Ember Coat')).click();
      await settle();
      expect(row(target, 'Yamato — Ember Coat').querySelector('.dl-row__grip')).toBeNull();
      expect(await menuOf(target, 'Yamato — Ember Coat')).toEqual(['Mod page', 'Open folder', 'Delete mod']);
    });

    it('keeps the focus on its switch when it moves', async () => {
      const target = await start();
      pointer(target, true);
      fire(one(target, '.viewport'), 'pointerdown');
      const toggle = toggleOf(row(target, 'Yamato — Ember Coat'));
      toggle.focus();
      toggle.click();
      await settle();
      pointer(target, false);
      await settle();
      await settle();
      expect(document.activeElement).toBe(toggleOf(row(target, 'Yamato — Ember Coat')));
    });

    it('leaves a filter it no longer fits only once the list is left', async () => {
      const target = await start();
      click(all(target, '[role=radio]')[2] as HTMLElement);
      await settle();
      pointer(target, true);
      toggleOf(row(target, 'Yamato — Ember Coat')).click();
      await settle();
      expect(names(target)).toEqual(['Yamato — Ember Coat', 'Yamato — Porcelain']);
      pointer(target, false);
      await settle();
      expect(names(target)).toEqual([]);
      expect(target.textContent).toContain('Nothing found');
    });
  });

  describe('the menu of a mod', () => {
    it('has what can be done with it; one that is off has no order', async () => {
      const target = await start();
      expect(await menuOf(target, 'Celeste — Coral Reef')).toEqual([
        'Move to the very top',
        'Move up',
        'Move down',
        'Mod page',
        'Open folder',
        'Delete mod',
      ]);
      expect(await menuOf(target, 'Wraith — Formal')).toEqual(['Mod page', 'Open folder', 'Delete mod']);
      expect(await menuOf(target, 'haze_nightshift')).toEqual(['Open folder', 'Delete mod']);
    });

    it('moves the mod among those that are on, and keeps the focus on its button', async () => {
      const target = await start();
      const on = () => sections(target)['On in profile Default']?.map((n) => n.replace(/^\d+ /, '')) ?? [];
      const first = on();
      // Between Abrams and Lash in the profile stand two mods that are off.
      await choose(target, 'Lash — Velvet Dusk', 'Move up');
      expect(on().slice(6, 8)).toEqual(['Lash — Velvet Dusk', 'Abrams — Ashen Veil']);
      expect(document.activeElement).toBe(one(row(target, 'Lash — Velvet Dusk'), '[aria-haspopup="menu"]'));
      await choose(target, 'Lash — Velvet Dusk', 'Move down');
      expect(on()).toEqual(first);
      await choose(target, 'Lash — Velvet Dusk', 'Move to the very top');
      expect(on().slice(0, 2)).toEqual(['Lash — Velvet Dusk', first[0]]);
    });

    it('says why the first can’t go up and the last can’t go down', async () => {
      const target = await start();
      const items = async (mod: string) => {
        click(one(row(target, mod), '[aria-haspopup="menu"]'));
        await settle();
        const off = all(target, '[role="menuitem"][aria-disabled="true"]').map((i) => i.textContent?.trim());
        keydown(document.activeElement ?? document.body, 'Escape');
        return off;
      };
      expect(await items('Haze — Midnight Bloom')).toEqual(['Move to the very top', 'Move up']);
      expect(await items('Seven — Storm Glass')).toEqual(['Move down']);
    });

    it('opens the mod’s page in the catalog', async () => {
      const target = await start();
      await choose(target, 'Celeste — Coral Reef', 'Mod page');
      expect([router.current, ...router.path]).toEqual(['catalog', 'mod', '710003']);
      router.go('library');
    });
  });

  it('brings the mod whose details open from elsewhere into sight', async () => {
    const target = await start('library-many');
    const id = app.library?.mods.find((m) => m.name === 'Mod 260 of many')?.id ?? '';
    router.open('library', id);
    await settle();
    expect(one(target, '.viewport').scrollTop).toBeGreaterThan(1000);
    const scrolled = one(target, '.viewport').scrollTop;
    router.open('library', app.library?.mods.find((m) => m.name === 'Mod 259 of many')?.id ?? '');
    await settle();
    expect(one(target, '.viewport').scrollTop).toBe(scrolled);
  });

  it('opens the details with a click on the row and marks the row, without asking about an update', async () => {
    const target = await start();
    await invoke('subscribe', { events: { onmessage: (e: unknown) => app.handle(e as never) } });
    await settle();
    click(one(row(target, 'Yamato — Ember Coat'), '.dl-row__name'));
    await settle();
    expect(one(target, 'aside h2').textContent).toBe('Yamato — Ember Coat');
    expect(all(target, '.dl-row.is-selected .dl-row__name').map((n) => n.textContent)).toEqual(['Yamato — Ember Coat']);
    expect(document.querySelector('[aria-modal="true"]')).toBeNull();
    // From the catalog's Update button it does ask.
    router.go('library');
    await settle();
    router.open('library', 'gb-710002');
    await settle();
    expect(one(document.body, '[aria-modal="true"]').textContent).toContain('Update Yamato — Ember Coat?');
  });

  it('updates a mod from its row; several at once from the header', async () => {
    const target = await start();
    await invoke('subscribe', { events: { onmessage: (e: unknown) => app.handle(e as never) } });
    await settle();
    expect(all(target, '.dl-row').filter((r) => r.textContent?.includes('Update')).map((r) => one(r, '.dl-row__name').textContent)).toEqual([
      'Yamato — Ember Coat',
    ]);
    expect(all(target, 'button').some((b) => b.textContent?.includes('Update all'))).toBe(false);
    click(button(row(target, 'Yamato — Ember Coat'), 'Update'));
    await settle();
    expect(one(document.body, '[role=dialog]').textContent).toContain('Update Yamato — Ember Coat?');
    click(button(one(document.body, '[role=dialog]'), 'Later'));
    await settle();
    const report = structuredClone($state.snapshot(app.updates));
    const status = report?.checks.find((c) => c.mod_id === 'gb-710002')?.status;
    const other = report?.checks.find((c) => c.mod_id === 'gb-710005');
    if (!report || !status || !other) {
      throw new Error('the mock library needs an update');
    }
    other.status = status;
    app.updates = report;
    await settle();
    expect(button(target, 'Update all').textContent).toContain('2');
  });

  it('asks once for the saved pictures of the whole list', async () => {
    const { library } = await import('../../lib/api');
    const ask = vi.spyOn(library, 'pictures');
    const target = await start();
    expect(ask).toHaveBeenCalledOnce();
    expect(ask.mock.calls[0]?.[0]).toHaveLength(11);
    expect(one(row(target, 'Haze — Midnight Bloom'), 'img').getAttribute('src')).toBeTruthy();
    expect(row(target, 'haze_nightshift').querySelector('img')).toBeNull();
    toggleOf(row(target, 'Haze — Midnight Bloom')).click();
    await settle();
    expect(ask).toHaveBeenCalledOnce();
  });

  describe('a profile without mods', () => {
    it('says what to do, above the mods that are off', async () => {
      const target = await start('library-profile-empty');
      const box = one(target, '.profile-empty');
      expect(box.textContent).toContain('No mods in profile Evening yet');
      expect(Object.keys(sections(target))).toEqual(['Off']);
      click(button(box, 'Browse catalog'));
      expect(router.current).toBe('catalog');
      router.go('library');
    });

    it('doesn’t send to a catalog that is off', async () => {
      const target = await start('library-profile-empty');
      if (app.settings) {
        app.settings = { ...app.settings, catalog: { ...app.settings.catalog, enabled: false } };
      }
      await settle();
      expect(one(target, '.profile-empty').textContent).not.toContain('catalog');
    });
  });

  it('shows the shape of the list while the library is being read', async () => {
    const target = await start();
    const view = app.library;
    app.library = null;
    await settle();
    expect(all(target, '.dl-row.skeleton').length).toBeGreaterThan(3);
    expect(one(target, '[role=status]').textContent).toContain('Reading your library');
    app.library = view;
    await settle();
    expect(target.querySelector('.skeleton')).toBeNull();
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

  it('says so, with Undo, when the mod isn’t in the list that is shown', async () => {
    const target = await start();
    click(all(target, '[role=radio]')[2] as HTMLElement);
    await settle();
    toggleOf(row(target, 'Yamato — Ember Coat')).click();
    await settle();
    const toast = app.toasts.at(-1);
    expect(toast?.title).toBe('Yamato — Ember Coat disabled');
    toast?.action?.onclick();
    await settle();
    expect(app.library?.mods[1]?.enabled).toBe(true);
  });

  describe('the files of a mod in its details', () => {
    const open = async (target: HTMLElement, id: string) => {
      router.open('library', id);
      await settle();
      return one(target, 'aside');
    };
    const part = (panel: ParentNode, name: string) => {
      const found = all(panel, '.file').find((f) => f.textContent?.includes(name));
      if (!found) {
        throw new Error(`no file ${name}`);
      }
      return found;
    };
    const state = (id: string) => app.library?.mods.find((m) => m.id === id)?.add_ons.map(([, on]) => on);

    it('have a switch each when they work together', async () => {
      const target = await start('library-parts');
      const panel = await open(target, 'gb-710004');
      expect(state('gb-710004')).toEqual([true, false]);
      expect(all(panel, '.file input[role=switch]')).toHaveLength(2);
      expect(panel.textContent).not.toContain('work together');
      toggleOf(part(panel, 'brass_knight_team')).click();
      await settle();
      expect(state('gb-710004')).toEqual([true, true]);
      expect(panel.textContent).toContain('They change different things, so they work together.');
      expect(one(row(target, 'McGinnis — Brass Knight'), '.dl-row__sub').textContent).toContain('2 files');
      toggleOf(part(panel, 'brass_knight_team')).click();
      await settle();
      expect(state('gb-710004')).toEqual([true, false]);
      expect(app.toasts).toEqual([]);
    });

    it('switch the mod off with the last one (239)', async () => {
      const target = await start('library-parts');
      const panel = await open(target, 'gb-710004');
      toggleOf(part(panel, 'mcginnis_brass_knight')).click();
      await settle();
      expect(app.library?.mods.find((m) => m.id === 'gb-710004')?.enabled).toBe(false);
      expect(sections(target).Off).toContain('McGinnis — Brass Knight');
    });

    it('have no switch when there is one: the mod has it', async () => {
      const target = await start();
      const panel = await open(target, 'gb-710001');
      expect(all(panel, '.file')).toHaveLength(1);
      expect(panel.querySelector('.file input')).toBeNull();
    });

    it('can be deleted one by one', async () => {
      const { api } = await import('../../lib/api');
      const plan = vi.spyOn(api, 'removalPlan');
      const target = await start('library-parts');
      const panel = await open(target, 'gb-710004');
      click(button(part(panel, 'brass_knight_team'), 'Delete this file'));
      await settle();
      expect(plan).toHaveBeenCalledWith('gb-710004', ['gb-710004-team']);
    });

    it('stand under the choice of a variant when the mod has one', async () => {
      const target = await start('library-parts');
      const panel = await open(target, 'gb-710003');
      expect(all(panel, '[role=radiogroup] .dl-variant__radio')).toHaveLength(2);
      expect(one(panel, '[role=radiogroup]').textContent).not.toContain('Active');
      expect(all(panel, '.file input[role=switch]')).toHaveLength(1);
      click(all(panel, '.dl-variant__radio')[1] as HTMLElement);
      await settle();
      expect(app.library?.mods.find((m) => m.id === 'gb-710003')?.variant_groups[0]?.active).toEqual(['gb-710003-crimson']);
    });

    describe('that change the same things', () => {
      const CELESTE = 'Celeste — Coral Reef';
      const active = () => app.library?.mods.find((m) => m.id === 'gb-710003')?.variant_groups[0]?.active;
      const versions = (panel: ParentNode) => one(panel, '.versions');
      const listed = (panel: ParentNode) => all(versions(panel), '.name').map((n) => n.textContent);
      const box = (panel: ParentNode, id: string) => one<HTMLInputElement>(versions(panel), `input[value="${id}"]`);

      it('can be on together, in the order the user gives', async () => {
        const target = await start('library-parts');
        const panel = await open(target, 'gb-710003');
        expect(one(row(target, CELESTE), '.dl-row__sub').textContent).toMatch(/variant .*celeste_coral_pink/);
        click(button(versions(panel), 'Turn on several at once'));
        await settle();
        expect(panel.textContent).toContain('Where they overlap, the higher one shows.');
        click(box(panel, 'gb-710003-crimson'));
        await settle();
        expect(active()).toEqual(['gb-710003-pink', 'gb-710003-crimson']);
        const sub = one(row(target, CELESTE), '.dl-row__sub').textContent ?? '';
        expect(sub).toContain('2 variants at once');
        expect(sub).not.toContain('files');
        click(all(versions(panel), 'button').filter((b) => b.getAttribute('aria-label') === 'Move up')[1] as HTMLElement);
        await settle();
        expect(active()).toEqual(['gb-710003-crimson', 'gb-710003-pink']);
        expect(listed(panel)).toEqual(['celeste_coral_crimson', 'celeste_coral_pink']);
        click(button(versions(panel), 'Keep one variant'));
        await settle();
        expect(active()).toEqual(['gb-710003-crimson']);
        expect(panel.textContent).not.toContain('Where they overlap');
      });

      it('opens as a list of ticks when several are on, and the last one goes off with the mod', async () => {
        const target = await start('library-versions');
        const panel = await open(target, 'gb-710003');
        expect(all(versions(panel), 'input[type=checkbox]')).toHaveLength(4);
        click(box(panel, 'gb-710003-crimson'));
        await settle();
        expect(active()).toEqual(['gb-710003-pink']);
        expect(all(versions(panel), 'input[type=checkbox]')).toHaveLength(4);
        click(box(panel, 'gb-710003-pink'));
        await settle();
        expect(app.library?.mods.find((m) => m.id === 'gb-710003')?.enabled).toBe(false);
        expect(active()).toEqual(['gb-710003-pink']);
        expect(sections(target).Off).toContain(CELESTE);
      });

      it('wait for the game with a new order, which can be taken back', async () => {
        const target = await start('library-versions');
        devtools.setGameRunning(true);
        const panel = await open(target, 'gb-710003');
        click(all(versions(panel), 'button').find((b) => b.getAttribute('aria-label') === 'Move down') as HTMLElement);
        await settle();
        expect(app.library?.pending_count).toBe(1);
        app.pendingOpen = true;
        await settle();
        const waiting = one(target, '.panel[role=dialog]');
        expect(plain(waiting.textContent)).toContain('New order, top first: celeste_coral_pink, celeste_coral_crimson');
        click(button(waiting, 'Undo this change'));
        await settle();
        expect(active()).toEqual(['gb-710003-crimson', 'gb-710003-pink']);
        devtools.setGameRunning(false);
      });
    });
  });

  it('says in the details what is on, in which place, and which version it is', async () => {
    const target = await start();
    await invoke('subscribe', { events: { onmessage: (e: unknown) => app.handle(e as never) } });
    router.open('library', 'gb-710010');
    await settle();
    const panel = one(target, 'aside');
    expect(panel.textContent).toContain('On, number 8 in the order');
    expect(panel.textContent).toContain('kestrel_mods, GameBanana');
    expect(panel.textContent).toContain('v1, nothing newer yet');
    expect(panel.textContent).toContain('Overlaps with none of them');
    expect(panel.textContent).toContain('In the game folder · no extra disk space');
    router.open('library', 'gb-710008');
    await settle();
    // What a mod that is off would overlap with isn't known.
    expect(one(target, 'aside').textContent).not.toContain('Other mods');
    expect(one(target, 'aside .state').textContent?.trim()).toBe('Off');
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
    expect(row.textContent).toContain('The camera may go wrong in the game');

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
    expect(one(target, '.dl-row').textContent).not.toContain('camera');
    // The details say it, with the way back (236).
    expect(app.toasts).toEqual([]);

    click(button(target, 'Use the original'));
    await settle();
    expect(app.library?.mods[0]?.files.map((f) => f.camera)).toEqual(['old']);
    expect(one(target, '.dl-banner--warning')).toBeDefined();
    expect(app.toasts).toEqual([]);
  });

  it('says that a camera could not be repaired and what to do (E26)', async () => {
    const { describe: describeMessage } = await import('../../i18n');
    const text = describeMessage({
      id: 'E26',
      args: { reason: 'unsupported', model: 'models/heroes_wip/unicorn/unicorn.vmdl_c' },
    });
    expect(text.what).toBe('The camera of this skin couldn’t be repaired.');
    expect(text.why).toBe('');
    expect(text.todo).toContain('The original file hasn’t changed.');
  });

  it('reorders with the keyboard: Space picks up, arrows move, Space drops, Esc puts back', async () => {
    const target = await start();
    const grip = all(target, '.dl-row__grip')[3] as HTMLElement;
    keydown(grip, ' ');
    expect(target.textContent).toContain('McGinnis — Brass Knight picked up, position 4 of 9.');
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
    expect(target.textContent).toContain('back at position 3 of 9');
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

  describe('deleting a mod', () => {
    const confirm = async () => {
      const dialog = one(document.body, '[role=alertdialog]');
      click(all(dialog, 'button').at(-1) as HTMLElement);
      await settle();
      await settle();
    };

    it('from its details shows the next one there, with the focus in the panel', async () => {
      const target = await start();
      router.open('library', 'gb-710003');
      await settle();
      expect(one(target, 'aside').textContent).toContain('Celeste — Coral Reef');
      click(button(one(target, 'aside'), 'Delete mod'));
      await settle();
      expect(one(document.body, '[role=alertdialog]').textContent).toContain('Delete “Celeste — Coral Reef”?');
      click(button(one(document.body, '[role=alertdialog]'), 'To the recycle bin'));
      await confirm();
      expect(app.library?.mods.some((m) => m.id === 'gb-710003')).toBe(false);
      expect(one(target, 'aside h2').textContent).toBe('McGinnis — Brass Knight');
      expect(document.activeElement).toBe(one(target, 'aside'));
    });

    it('shows the one before after the last, and closes the panel after the only one', async () => {
      const target = await start();
      router.open('library', 'gb-710008');
      await settle();
      click(button(one(target, 'aside'), 'Delete mod'));
      await settle();
      await confirm();
      expect(one(target, 'aside h2').textContent).toBe('haze_nightshift');
      if (app.library) {
        app.library = { ...app.library, mods: app.library.mods.filter((m) => m.id === 'local-1') };
      }
      await settle();
      vi.spyOn(app, 'reloadLibrary').mockImplementation(() => {
        app.library = app.library && { ...app.library, mods: [] };
        return Promise.resolve();
      });
      laterPress();
      click(button(one(target, 'aside'), 'Delete mod'));
      await settle();
      await confirm();
      expect(target.querySelector('aside')).toBeNull();
    });

    it('can’t be cancelled while it runs, and says that it goes on when it takes long', async () => {
      const { library } = await import('../../lib/api');
      const target = await start();
      await choose(target, 'Celeste — Coral Reef', 'Delete mod');
      const remove = vi.spyOn(library, 'remove').mockReturnValue(new Promise(() => undefined));
      const dialog = one(document.body, '[role=alertdialog]');
      const said = () => dialog.querySelector('[role=status]')?.textContent;
      expect(button(dialog, 'Cancel').disabled).toBe(false);
      expect(said(), 'its room is kept before the work starts').toBe('');
      vi.useFakeTimers();
      try {
        click(all(dialog, 'button').at(-1) as HTMLElement);
        await vi.advanceTimersByTimeAsync(100);
        flushSync();
        expect(remove).toHaveBeenCalledTimes(1);
        expect(button(dialog, 'Cancel').disabled).toBe(true);
        expect(said()).toBe('');
        await vi.advanceTimersByTimeAsync(1000);
        flushSync();
        expect(said()).toContain('Still working');
        keydown(dialog, 'Escape');
        flushSync();
        expect(document.body.contains(dialog)).toBe(true);
      } finally {
        vi.useRealTimers();
      }
    });

    it('from its menu leaves the list where it is, with the focus on the next row', async () => {
      const target = await start();
      one(target, '.viewport').scrollTop = 60;
      await choose(target, 'Celeste — Coral Reef', 'Delete mod');
      await confirm();
      expect(target.querySelector('aside')).toBeNull();
      expect(document.activeElement).toBe(row(target, 'McGinnis — Brass Knight'));
      expect(one(target, '.viewport').scrollTop).toBe(60);
    });
  });

  it('resolves an overlap in the panel and keeps it there with Done and Undo (150)', async () => {
    const target = await start();
    router.open('library', 'gb-710005');
    await settle();
    expect(one(target, 'aside').textContent).toContain('Covered by Yamato — Ember Coat');
    click(button(one(target, 'aside'), 'Show overlaps'));
    await settle();
    const panel = one(target, 'aside');
    expect(panel.getAttribute('aria-label')).toBe('Overlaps');
    expect(document.activeElement).toBe(panel);
    click(button(panel, 'Move Yamato — Porcelain above'));
    await settle();
    expect(panel.textContent).toContain('Done. Yamato — Porcelain now wins');
    expect(all(panel, 'button').some((b) => b.textContent?.includes('Move'))).toBe(false);
    laterPress();
    click(button(panel, 'Undo'));
    await settle();
    expect(app.library?.conflicts[0]?.winner_mod).toBe('gb-710002');
    // Esc leads back to the mod it was opened from, to the button that opened it.
    keydown(panel, 'Escape');
    await settle();
    expect(one(target, 'aside h2').textContent).toBe('Yamato — Porcelain');
    expect(document.activeElement).toBe(button(one(target, 'aside'), 'Show overlaps'));
  });

  describe('the panels', () => {
    it('details take the focus, close with Esc and give it back to the row', async () => {
      const target = await start();
      row(target, 'Celeste — Coral Reef').focus();
      keydown(row(target, 'Celeste — Coral Reef'), 'Enter');
      await settle();
      const panel = one(target, 'aside');
      expect(document.activeElement).toBe(panel);
      keydown(panel, 'Escape');
      await settle();
      expect(target.querySelector('aside')).toBeNull();
      expect(document.activeElement).toBe(row(target, 'Celeste — Coral Reef'));
    });

    it('waiting changes take the focus, close with Esc and give it back to the button', async () => {
      const target = await start('library-switch');
      const opener = document.createElement('button');
      document.body.append(opener);
      opener.focus();
      app.pendingOpen = true;
      await settle();
      const panel = one(target, '[role=dialog]');
      expect(document.activeElement).toBe(panel);
      keydown(panel, 'Escape');
      await settle();
      expect(app.pendingOpen).toBe(false);
      expect(document.activeElement).toBe(opener);
    });
  });

  it('leaves to the sidebar what waits for Apply', async () => {
    let target = await start('library-switch');
    expect(target.querySelector('.dl-banner')).toBeNull();
    document.body.replaceChildren();
    target = await start('library-running');
    expect(target.querySelector('.dl-banner')).toBeNull();
    expect(target.textContent).not.toContain('Pending');
  });

  it('lists the changes made while the game runs, undoes one, and shows what was applied after it closed', async () => {
    const target = await start();
    devtools.setGameRunning(true);
    await settle();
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
    app.pendingOpen = true;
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
    click(button(row(target, 'Yamato — Ember Coat'), 'Update'));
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
    click(button(row(target, 'Yamato — Ember Coat'), 'Update'));
    await settle();
    const dialog = one(document.body, '[role=dialog]');
    expect(dialog.textContent).toContain('Install update');
    // It arrives meanwhile (its download was started before).
    await invoke('update_install', { modId: 'gb-710002', picks: [{ replaced: 1_900_002, file: 1_900_102 }] });
    await settle();
    expect(document.body.querySelector('[role=dialog]')).toBeNull();
    expect(app.updates?.available).toBe(0);
    expect(target.querySelector('.dl-row__actions .dl-btn:not(.dl-btn--icon)')).toBeNull();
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

  it('goes to the search with / and with Ctrl+F, but not under a dialog', async () => {
    const target = await start();
    const search = one(target, 'input[type=search]');
    keydown(document.body, '/');
    expect(document.activeElement).toBe(search);
    search.blur();
    keydown(row(target, 'Celeste — Coral Reef'), 'f', { ctrlKey: true });
    expect(document.activeElement).toBe(search);
    // From another field too: there "/" is a letter, Ctrl+F isn't.
    router.open('library', 'local-1');
    await settle();
    const field = one<HTMLInputElement>(target, 'aside input[type=text], aside input:not([type])');
    field.focus();
    keydown(field, '/');
    expect(document.activeElement).toBe(field);
    keydown(field, 'f', { ctrlKey: true });
    expect(document.activeElement).toBe(search);
    await choose(target, 'Celeste — Coral Reef', 'Delete mod');
    keydown(document.activeElement ?? document.body, 'f', { ctrlKey: true });
    expect(document.activeElement).not.toBe(search);
  });

  describe('a double click runs it once', () => {
    it('Open folder', async () => {
      const { library } = await import('../../lib/api');
      const show = vi.spyOn(library, 'show').mockResolvedValue(null);
      const target = await start();
      router.open('library', 'gb-710003');
      await settle();
      await doubleClick(() => button(one(target, 'aside'), 'Open folder'));
      expect(show).toHaveBeenCalledTimes(1);
      // Another mod's folder doesn't wait for it.
      await choose(target, 'Lash — Velvet Dusk', 'Open folder');
      expect(show).toHaveBeenCalledTimes(2);
    });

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
