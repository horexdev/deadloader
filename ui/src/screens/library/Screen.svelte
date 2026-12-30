<!-- S4 Library: the mods that are on in the selected profile, in its order, and the others by name, with search and a
     filter for what needs attention; the states (being read, empty, nothing found, game not found, applying), the mod
     details, the overlaps panel (C1), deleting (D6), the pending changes (S9), foreign files (F9, D11), gameinfo.gi
     changed by another program (D10) and updates (D5). What waits for Apply is said by the sidebar. `#/library/<mod id>`
     opens that mod's details, and its D5 when an update is available (the catalog's Update button). -->
<script lang="ts">
  import CircleArrowUp from '@lucide/svelte/icons/circle-arrow-up';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import LayoutGrid from '@lucide/svelte/icons/layout-grid';
  import LibraryBig from '@lucide/svelte/icons/library-big';
  import Plus from '@lucide/svelte/icons/plus';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import SearchX from '@lucide/svelte/icons/search-x';
  import Undo2 from '@lucide/svelte/icons/undo-2';
  import { onMount, tick, untrack } from 'svelte';
  import {
    api,
    imageUrl,
    library as libraryApi,
    links,
    updates as updatesApi,
    type Changed,
    type ForeignItem,
    type GameinfoStatus,
    type ModView,
    type Pending,
    type PendingChange,
    type RemovalPlan,
    type UpdatePick,
  } from '../../lib/api';
  import { app } from '../../lib/app.svelte';
  import LoadFailed from '../../shell/LoadFailed.svelte';
  import Notices from '../../shell/Notices.svelte';
  import { Banner, Button, Count, EmptyState, ProgressBar, RowSkeleton, SearchField, SegmentedControl } from '../../lib/components';
  import { layerOpen } from '../../lib/components/focus';
  import { once } from '../../lib/once';
  import { router } from '../../lib/router.svelte';
  import { formatDate, formatNumber, formatSize, formatTime, t } from '../../i18n';
  import Conflicts, { type Done } from './Conflicts.svelte';
  import DeleteDialog, { type Deletion } from './DeleteDialog.svelte';
  import Details from './Details.svelte';
  import Foreign from './Foreign.svelte';
  import GameinfoDialog from './GameinfoDialog.svelte';
  import ModList from './ModList.svelte';
  import PendingPanel from './PendingPanel.svelte';
  import TakeDialog from './TakeDialog.svelte';
  import UpdateDialog from './UpdateDialog.svelte';
  import { progressFiles, progressLeft, progressStep, progressValue } from './progress';
  import { FILTERS, contextOf, counts, fileLabel, hasUpdate, matches, undoPart, updateOf, variantNames, type FilterId, type Pair } from './model';
  import { joined, origin } from './text';

  let filter = $state<FilterId>('all');
  let query = $state('');
  /** The mod whose overlaps are shown in place of its details. */
  let overlapsFor = $state<string | null>(null);
  let busy: string[] = $state([]);
  let done: Done[] = $state([]);
  let deleting = $state<{ mod: ModView; plan: RemovalPlan; files: string[] | null } | null>(null);
  let removing = $state(false);
  let search: SearchField | undefined = $state();
  let list: ModList | undefined = $state();
  let split: HTMLElement | undefined = $state();
  let headerWidth = $state(0);
  /** The address of each mod's saved picture, null when it has none; no entry until the core has answered. */
  let pictures = $state<Record<string, string | null>>({});
  let pending = $state<Pending | null>(null);
  let foreign = $state<ForeignItem[]>([]);
  let taking = $state<ForeignItem | null>(null);
  let takeBusy = $state(false);
  let gameinfo = $state<GameinfoStatus | null>(null);
  /** D10 is open; `waiting` after Steam was asked to verify. */
  let d10 = $state<{ waiting: boolean } | null>(null);
  let d10Dismissed = false;
  let checkingGameinfo = $state(false);
  let updating = $state<ModView | null>(null);
  let updateBusy = $state(false);
  /** The mod whose D5 the address already opened, so it opens once per visit. */
  let updateShownFor: string | null = null;

  const view = $derived(app.library);
  const mods = $derived(view?.mods ?? []);
  const order = $derived(mods.map((m) => m.id));
  const ctx = $derived(contextOf(view?.conflicts ?? [], app.updates));
  const tally = $derived(counts(mods, ctx));
  const shows = (mod: ModView): boolean => matches(mod, filter, query, ctx, joined([origin(mod), ...variantNames(mod)]));
  const profile = $derived(view?.selected_profile ?? '');
  const running = $derived(app.game?.running === true);
  const missing = $derived(app.game !== null && !app.game.root);
  const local = $derived(app.settings?.catalog?.enabled !== true);
  const details = $derived(router.path[0] ? (mods.find((m) => m.id === router.path[0]) ?? null) : null);
  const detailsPlace = $derived(details ? mods.filter((m) => m.enabled).indexOf(details) + 1 : 0);
  const overlapsOpen = $derived(details !== null && overlapsFor === details.id);
  /** The words of the header's buttons no longer fit next to the title: the icons say it, with tooltips. */
  const narrow = $derived(headerWidth > 0 && headerWidth < (tally.updates > 1 ? 820 : 600));
  const diskBytes = $derived(mods.reduce((sum, m) => sum + m.bytes, 0));

  const checkedText = $derived.by(() => {
    const at = app.updatesAt;
    if (at === null) {
      return t('library-not-checked');
    }
    const today = new Date(at).toDateString() === new Date().toDateString();
    return today
      ? t('library-checked-today', { time: formatTime(at) })
      : t('library-checked-on', { date: formatDate(at) });
  });

  onMount(() => {
    void loadForeign();
    void checkGameinfo(false);
    const key = (event: KeyboardEvent) => {
      const typing = event.target instanceof HTMLElement && event.target.closest('input, textarea, [contenteditable]');
      if (layerOpen() || event.altKey || event.metaKey) {
        return;
      }
      if (event.ctrlKey ? event.key === 'f' : event.key === '/' && !typing) {
        event.preventDefault();
        search?.focus();
      }
    };
    window.addEventListener('keydown', key);
    return () => window.removeEventListener('keydown', key);
  });

  // The saved pictures of the whole list in one call; again when mods come or a local one got its GameBanana page.
  const pictured = $derived(mods.map((m) => `${m.id} ${m.source.kind}`).join('\n'));
  $effect(() => {
    if (pictured !== '') {
      void loadPictures(untrack(() => mods.map((m) => m.id)));
    }
  });

  // The overlaps belong to the mod they were opened from.
  $effect(() => {
    if (overlapsFor !== null && details?.id !== overlapsFor) {
      overlapsFor = null;
    }
  });

  // S9 follows the library while it is open.
  $effect(() => {
    if (app.pendingOpen) {
      void view;
      void app.game?.running;
      libraryApi
        .pending()
        .then((p) => (pending = p))
        .catch((error: unknown) => app.fail(error));
    }
  });

  // Apply or Play found gameinfo.gi changed by someone else (E3): D10.
  $effect(() => {
    if (app.gameinfoForeign) {
      app.gameinfoForeign = false;
      d10Dismissed = false;
      void checkGameinfo(false);
    }
  });

  // The catalog's Update button lands here with the mod (`#/library/<id>`): its D5.
  $effect(() => {
    const id = router.path[0] ?? null;
    if (id && id !== updateShownFor && app.updates) {
      const mod = mods.find((m) => m.id === id);
      if (mod && hasUpdate(mod.id, app.updates)) {
        updateShownFor = id;
        updating = mod;
      }
    }
    if (!id) {
      updateShownFor = null;
    }
  });

  // An update that arrived needs its files mapped (169).
  $effect(() => {
    const step = app.mapping;
    if (step) {
      updating = mods.find((m) => m.id === step.mod_id) ?? null;
    }
  });

  // The update went in while its dialog was open: there is nothing left to pick.
  $effect(() => {
    if (updating && !app.mapping && !hasUpdate(updating.id, app.updates)) {
      updating = null;
    }
  });

  /** The rows don't wait for the pictures, and do without them when they can't be found out. */
  async function loadPictures(ids: string[]): Promise<void> {
    const found = await libraryApi.pictures(ids).catch(() => ({}) as Record<string, string>);
    pictures = Object.fromEntries(ids.map((id) => [id, found[id] ? imageUrl(found[id]) : null]));
  }

  async function loadForeign(): Promise<void> {
    try {
      foreign = (await libraryApi.foreign()).items;
    } catch (error) {
      app.fail(error);
    }
  }

  async function leave(item: ForeignItem): Promise<void> {
    try {
      foreign = (await libraryApi.leaveForeign(item.name)).items;
    } catch (error) {
      app.fail(error);
    }
  }

  async function take(name: string): Promise<void> {
    if (!taking) {
      return;
    }
    const item = taking;
    takeBusy = true;
    try {
      const taken = await libraryApi.takeForeign(item.name, name);
      app.library = taken.changed.library;
      app.toast({ kind: 'success', event: 'library-added', title: t('library-taken', { name: item.name }) });
      taking = null;
      await loadForeign();
    } catch (error) {
      app.fail(error);
    } finally {
      takeBusy = false;
    }
  }

  function foreignFolder(item: ForeignItem): Promise<unknown> {
    return libraryApi.show({ kind: 'foreign', name: item.name }, false).catch((error: unknown) => app.fail(error));
  }

  /** D10: opens on a gameinfo.gi changed by another program, once per visit unless something finds it again. */
  async function checkGameinfo(fix: boolean): Promise<void> {
    checkingGameinfo = true;
    try {
      gameinfo = await libraryApi.gameinfo(fix);
      if (gameinfo.state === 'foreign') {
        if (!d10 && !d10Dismissed) {
          d10 = { waiting: false };
        }
      } else if (d10) {
        d10 = null;
        if (fix) {
          app.toast({ kind: 'success', title: t('library-d10-fixed'), text: t('library-d10-fixed-text') });
        }
      }
    } catch (error) {
      app.fail(error);
    } finally {
      checkingGameinfo = false;
    }
  }

  async function verify(): Promise<void> {
    try {
      await libraryApi.verifyGameFiles();
      d10 = { waiting: true };
    } catch (error) {
      app.fail(error);
    }
  }

  function gameinfoFile(asFile: boolean): Promise<unknown> {
    return libraryApi.show({ kind: 'gameinfo' }, asFile).catch((error: unknown) => app.fail(error));
  }

  // ---- S9

  async function pendingEdit(call: () => Promise<Changed>): Promise<void> {
    try {
      const changed = await call();
      app.library = changed.library;
    } catch (error) {
      app.fail(error);
    }
  }

  /** "Discard all", with a way back for ten seconds (decision 221). */
  async function discardAll(): Promise<void> {
    await pendingEdit(async () => {
      const changed = await libraryApi.discard();
      app.toast({
        kind: 'neutral',
        event: 'discarded',
        title: t('library-discarded'),
        action: {
          label: t('library-bring-back'),
          icon: Undo2,
          onclick: () => void pendingEdit(() => libraryApi.restoreDiscarded()),
        },
      });
      return changed;
    });
  }

  function revert(change: PendingChange): Promise<void> {
    const aspect = change.kind === 'enable' || change.kind === 'disable' ? 'enabled' : change.kind === 'order' ? 'order' : 'files';
    return pendingEdit(() => libraryApi.revert(change.mod_id, aspect));
  }

  // ---- D5

  function updateAll(): void {
    updating = mods.find((m) => hasUpdate(m.id, app.updates)) ?? null;
  }

  async function install(mod: ModView, picks: UpdatePick[]): Promise<void> {
    updateBusy = true;
    try {
      const started = await updatesApi.install(mod.id, picks);
      updating = null;
      for (const step of started.steps) {
        app.updateStep(step);
      }
      if (started.tasks.length > 0) {
        app.toast({ kind: 'info', event: 'update-started', title: t('library-update-downloading', { name: mod.name }) });
      }
    } catch (error) {
      app.fail(error);
      // The update may be in the library although the game folder refused it: show what is there.
      void app.reloadLibrary();
    } finally {
      updateBusy = false;
    }
  }

  async function map(mod: ModView, mappings: { old: string; new: string | null }[], version: string | null): Promise<void> {
    updateBusy = true;
    try {
      const changed = await updatesApi.map(mod.id, mappings, version);
      app.library = changed.library;
      app.mapping = null;
      updating = null;
      app.toast({
        kind: 'success',
        event: 'updated',
        title: t('library-updated', { name: mod.name }),
        text: t('library-updated-text'),
      });
    } catch (error) {
      app.fail(error);
    } finally {
      updateBusy = false;
    }
  }

  function closeUpdate(): void {
    updating = null;
    app.mapping = null;
  }

  function name(id: string): string {
    return mods.find((m) => m.id === id)?.name ?? id;
  }

  /** The mod is in front of the user, in the list or in the details: it shows its changes itself. */
  function inView(id: string): boolean {
    return details?.id === id || mods.some((m) => m.id === id && shows(m));
  }

  /** An edit: the library comes back; with `said`, a notice says what changed and can take it back (138), unless the
   *  mod itself still shows it, with the same control to take it back. */
  async function edit(id: string, call: () => Promise<Changed>, said?: { title: string; undo: () => void }): Promise<void> {
    busy = [...busy, id];
    try {
      const changed = await call();
      app.library = changed.library;
      if (said && changed.applied && !inView(id)) {
        app.toast({
          kind: 'success',
          event: 'mod-changed',
          title: said.title,
          action: { label: t('library-undo'), icon: Undo2, onclick: said.undo },
        });
      }
    } catch (error) {
      app.fail(error);
    } finally {
      busy = busy.filter((x) => x !== id);
    }
  }

  function toggle(mod: ModView, enabled: boolean): void {
    void edit(mod.id, () => api.setEnabled(mod.id, enabled), {
      title: t(enabled ? 'library-toast-enabled' : 'library-toast-disabled', { name: mod.name }),
      undo: () => void edit(mod.id, () => api.setEnabled(mod.id, !enabled)),
    });
  }

  function move(mod: ModView, index: number): void {
    void edit(mod.id, () => api.moveMod(mod.id, index));
  }

  function variant(mod: ModView, file: string): void {
    const before = mod.variant_groups.find((g) => g.files.includes(file))?.active ?? [];
    void edit(mod.id, () => api.switchVariant(mod.id, file), {
      title: t('library-toast-variant', { name: mod.name, variant: fileLabel(mod, file) }),
      undo: () => {
        if (before.length > 0) {
          void edit(mod.id, () => api.switchVariants(mod.id, before));
        }
      },
    });
  }

  /** Takes back switching a file of `mod` (as it was before) on or off. */
  function unpart(mod: ModView, file: string, on: boolean): void {
    const back = undoPart(mod, file, on);
    void edit(mod.id, () =>
      'part' in back ? api.switchPart(mod.id, file, back.part) : api.setEnabled(mod.id, back.enabled),
    );
  }

  /** Of a group of variants exactly these are on, the first one on top. */
  function variants(mod: ModView, files: string[]): Promise<void> {
    const [top = ''] = files;
    const before = mod.variant_groups.find((g) => g.files.includes(top))?.active ?? [];
    return edit(mod.id, () => api.switchVariants(mod.id, files), {
      title:
        files.length > 1
          ? t('library-n12-files', { name: mod.name })
          : t('library-toast-variant', { name: mod.name, variant: fileLabel(mod, top) }),
      undo: () => (before.length > 0 ? void edit(mod.id, () => api.switchVariants(mod.id, before)) : unpart(mod, top, true)),
    });
  }

  function part(mod: ModView, file: string, on: boolean): Promise<void> {
    return edit(mod.id, () => api.switchPart(mod.id, file, on), {
      title: t(on ? 'library-toast-enabled' : 'library-toast-disabled', { name: fileLabel(mod, file) }),
      undo: () => unpart(mod, file, on),
    });
  }

  /** ADR 0010: a repaired copy of `file` becomes the version in use. The details show it with the way back, so a notice
   *  comes only when they were closed meanwhile or the repaired file still waits for the game to close. */
  async function repairCamera(mod: ModView, file: string): Promise<void> {
    busy = [...busy, mod.id];
    try {
      const changed = await api.cameraRepair(file);
      app.library = changed.library;
      if (details?.id === mod.id && !changed.waiting_for_game) {
        return;
      }
      const copy = changed.library.mods.find((m) => m.id === mod.id)?.files.find((f) => f.repaired_from === file);
      app.toast({
        kind: 'success',
        event: 'camera',
        title: t('library-toast-camera-repaired', { name: mod.name }),
        text: changed.waiting_for_game ? t('library-toast-camera-waits') : undefined,
        action: copy
          ? { label: t('library-undo'), icon: Undo2, onclick: () => void useOriginal(mod, copy.id) }
          : undefined,
      });
    } catch (error) {
      app.fail(error);
    } finally {
      busy = busy.filter((x) => x !== mod.id);
    }
  }

  /** ADR 0010: back to the original file; the repaired copy is deleted. */
  async function useOriginal(mod: ModView, repaired: string): Promise<void> {
    busy = [...busy, mod.id];
    try {
      const changed = await api.cameraRepairUndo(repaired);
      app.library = changed.library;
      if (details?.id !== mod.id) {
        app.toast({ kind: 'info', event: 'camera', title: t('library-toast-camera-original', { name: mod.name }) });
      }
    } catch (error) {
      app.fail(error);
    } finally {
      busy = busy.filter((x) => x !== mod.id);
    }
  }

  async function addFromDisk(): Promise<void> {
    try {
      const outcomes = await api.addFromDisk({ title: t('library-add-title'), filter: t('library-add-filter') });
      app.imported(outcomes);
      await app.reloadLibrary();
    } catch (error) {
      app.fail(error);
    }
  }

  function open(id: string): void {
    // Only the catalog's Update button asks about the update right away.
    updateShownFor = id;
    router.open('library', id);
  }

  /** Back to the mod's row when its details close. */
  function rowOf(id: string): HTMLElement | null {
    return list?.focusMod(id) && document.activeElement instanceof HTMLElement ? document.activeElement : null;
  }

  function openOverlaps(id: string): void {
    done = [];
    overlapsFor = id;
  }

  async function closeOverlaps(): Promise<void> {
    overlapsFor = null;
    await tick();
    split?.querySelector<HTMLElement>('[data-opens="overlaps"]')?.focus();
  }

  function closeDetails(): void {
    router.go('library');
  }

  /** What had the focus when the deletion was asked for: the button in the details, or the row's menu. */
  let deleteOpener: Element | null = null;

  async function askDelete(mod: ModView, files: string[] | null): Promise<void> {
    deleteOpener = document.activeElement;
    try {
      const plan = await api.removalPlan(mod.id, files ?? undefined);
      deleting = { mod, plan, files };
    } catch (error) {
      app.fail(error);
    }
  }

  async function confirmDelete(deletion: Deletion): Promise<void> {
    if (!deleting) {
      return;
    }
    const { mod, files } = deleting;
    const shownInDetails = details?.id === mod.id;
    const fromDetails = shownInDetails && split?.querySelector('aside')?.contains(deleteOpener) === true;
    const next = list?.next(mod.id) ?? null;
    removing = true;
    try {
      await libraryApi.remove(mod.id, files, deletion);
      app.toast({
        kind: 'success',
        event: 'deleted',
        title: files ? t('library-deleted-files', { name: mod.name, count: files.length }) : t('library-deleted', { name: mod.name }),
      });
      deleting = null;
      await app.reloadLibrary();
      if (files) {
        // The button of the deleted file is gone with it.
        await tick();
        if (document.activeElement === null || document.activeElement === document.body) {
          split?.querySelector<HTMLElement>('aside')?.focus();
        }
        return;
      }
      if (shownInDetails) {
        if (next) {
          open(next);
        } else {
          router.go('library');
        }
      }
      await tick();
      if (!fromDetails && next) {
        list?.focusMod(next);
      }
    } catch (error) {
      app.fail(error);
    } finally {
      removing = false;
    }
  }

  async function rename(mod: ModView, next: string): Promise<void> {
    try {
      app.library = await links.rename(mod.id, next);
    } catch (error) {
      app.fail(error);
    }
  }

  async function link(mod: ModView, url: string) {
    try {
      const report = await links.link(mod.id, url);
      await app.reloadLibrary();
      return { matched: report.archives.filter((a) => a.remote_file_id !== null).length, total: report.archives.length };
    } catch (error) {
      return error as import('../../lib/api').LinkFailure;
    }
  }

  function showFolder(mod: ModView): Promise<unknown> {
    return libraryApi.show({ kind: 'mod_files', mod_id: mod.id }, false).catch((error: unknown) => app.fail(error));
  }

  function modPage(mod: ModView): void {
    if (mod.source.kind === 'gamebanana') {
      router.open('catalog', mod.source.section, String(mod.source.mod_id));
    }
  }

  // ---- C1

  function conflictMove(pair: Pair): void {
    const loser = mods.find((m) => m.id === pair.loser);
    const winnerIndex = order.indexOf(pair.winner);
    if (!loser || winnerIndex < 0) {
      return;
    }
    done = [...done, { pair, kind: 'move', who: loser.id, before: order.indexOf(loser.id) }];
    void edit(loser.id, () => api.moveMod(loser.id, winnerIndex));
  }

  function conflictDisable(pair: Pair): void {
    done = [...done, { pair, kind: 'disable', who: pair.winner, before: order.indexOf(pair.winner) }];
    void edit(pair.winner, () => api.setEnabled(pair.winner, false));
  }

  function conflictUndo(d: Done): void {
    done = done.filter((x) => x !== d);
    if (d.kind === 'move') {
      void edit(d.who, () => api.moveMod(d.who, d.before));
    } else {
      void edit(d.who, () => api.setEnabled(d.who, true));
    }
  }

  /** What the buttons start: a double click starts it once. */
  const press = {
    add: once(addFromDisk),
    check: once(() => app.checkUpdates()),
    fix: once(() => app.fixGameinfo()),
    leave: once(leave),
    verify: once(verify),
    revert: once(revert),
    discard: once(discardAll),
    apply: once(() => app.apply()),
    undoAll: once(() => app.undoApplied()),
    remove: once(askDelete),
    folder: once(showFolder, (mod) => mod.id),
    foreignFolder: once(foreignFolder, (item) => item.name),
    gameinfoFile: once(gameinfoFile, String),
    variant: once(variant, (mod, file) => `${mod.id}/${file}`),
    variants: once(variants, (mod, files) => `${mod.id}/${files.join('/')}`),
    // Undo appears where the button of the change was: together they are one press.
    conflict: once((work: () => void) => work()),
  };

  const filters = $derived(
    FILTERS.map((id) => ({ value: id, label: t(`library-filter-${id}`), count: formatNumber(tally[id]) })),
  );
</script>

<div class="dl-split dl-split--beside" bind:this={split}>
  <div class="main dl-split__main">
    <div class="header" bind:clientWidth={headerWidth}>
      <div class="heading">
        <h1>{t('library-title')}</h1>
        {#if mods.length > 0}
          <div class="sub">{t('library-total', { count: mods.length, size: formatSize(diskBytes) })}</div>
        {/if}
      </div>
      {#if mods.length > 0}
        <Button
          icon={Plus}
          iconOnly={narrow}
          label={t('library-add-disk')}
          title={narrow ? t('library-add-disk') : undefined}
          onclick={() => void press.add()}
        />
        {#if !local}
          <Button
            icon={RefreshCw}
            iconOnly={narrow}
            label={app.checking ? t('library-checking') : t('library-check')}
            busy={app.checking}
            title={narrow ? t('library-check') : checkedText}
            onclick={() => void press.check()}
          />
        {/if}
        {#if tally.updates > 1}
          <Button
            icon={CircleArrowUp}
            iconOnly={narrow}
            label={t('library-update-all')}
            title={narrow ? t('library-update-all') : undefined}
            unavailable={app.checking || app.applying}
            aria-haspopup="dialog"
            onclick={updateAll}
          >
            {#if !narrow}<Count value={formatNumber(tally.updates)} muted />{/if}
          </Button>
        {/if}
      {/if}
    </div>

    {#if mods.length > 0}
      <!-- Above the banners: it stays where it is, whatever they say and however wide the list is. -->
      <div class="bar">
        <div class="search">
          <SearchField
            bind:this={search}
            label={t('library-search')}
            placeholder={t('library-search')}
            clearLabel={t('library-search-clear')}
            shortcut={narrow ? undefined : '/'}
            debounceMs={150}
            onsearch={(q) => (query = q)}
          />
        </div>
        <SegmentedControl plain label={t('library-show')} options={filters} bind:value={filter} />
      </div>
    {/if}

    {#if missing}
      <Banner kind="error" title={t('library-missing-what')} text={t('library-missing-why')}>
        {#snippet actions()}
          <Button variant="primary" size="sm" icon={FolderOpen} label={t('library-choose-folder')} onclick={() => router.go('settings')} />
          <Button variant="ghost" size="sm" label={t('library-search-again')} onclick={() => void app.refreshGame()} />
        {/snippet}
      </Banner>
    {/if}
    {#if app.gameinfoReset && !running}
      <Banner kind="warning" title={t('library-gameinfo-reset-title')} text={t('library-gameinfo-reset-text')}>
        {#snippet actions()}
          <Button variant="primary" size="sm" label={t('library-gameinfo-fix-now')} onclick={() => void press.fix()} />
        {/snippet}
      </Banner>
    {/if}
    {#if app.playing || app.applying || app.progress}
      <div class="dl-banner dl-banner--neutral applying" role="status" aria-busy="true">
        <span class="dl-banner__text">
          <strong>{t('library-applying-what', { name: profile })}</strong>
          <span class="dl-banner__why">{t('library-applying-why')}</span>
        </span>
        <div class="progress">
          {#if app.progress}
            <ProgressBar
              value={progressValue(app.progress)}
              label={t('library-applying-what', { name: profile })}
              lead={progressStep(app.progress)}
              detail={progressFiles(app.progress) || undefined}
              rate={progressLeft(app.progress) || undefined}
            />
          {:else}
            <ProgressBar value={0} state="indeterminate" label={t('library-applying-what', { name: profile })} />
          {/if}
        </div>
      </div>
    {/if}

    {#if !view && app.libraryError}
      <div class="empty">
        <LoadFailed {app} error={app.libraryError} onretry={() => void app.reloadLibrary()} />
      </div>
    {:else if view && mods.length === 0}
      <div class="empty">
        <EmptyState
          icon={LibraryBig}
          title={t('library-empty-title')}
          text={local ? t('library-empty-local-text') : t('library-empty-text')}
          level={2}
        >
          {#snippet actions()}
            {#if !local}
              <Button variant="primary" icon={LayoutGrid} label={t('library-browse')} onclick={() => router.go('catalog')} />
            {/if}
            <Button
              variant={local ? 'primary' : 'secondary'}
              icon={Plus}
              label={t('library-add-disk')}
              onclick={() => void press.add()}
            />
          {/snippet}
        </EmptyState>
      </div>
    {:else if view}
      <ModList
        bind:this={list}
        {mods}
        {shows}
        filterKey={filter === 'all' && query.trim() === '' ? '' : `${filter} ${query.trim()}`}
        {ctx}
        {profile}
        {pictures}
        selected={details?.id ?? null}
        toggleDisabled={missing}
        {busy}
        updatesBlocked={app.checking || app.applying}
        ontoggle={toggle}
        onmove={move}
        onopen={(mod) => open(mod.id)}
        onupdate={(mod) => (updating = mod)}
        onmodpage={modPage}
        onfolder={(mod) => void press.folder(mod)}
        ondelete={(mod) => void press.remove(mod, null)}
      >
        {#snippet emptyProfile()}
          <div class="profile-empty">
            <div class="words">
              <h2>{t('library-profile-empty-title', { name: profile })}</h2>
              <p>{t(local ? 'library-profile-empty-local' : 'library-profile-empty-text')}</p>
            </div>
            {#if !local}
              <Button icon={LayoutGrid} label={t('library-browse')} onclick={() => router.go('catalog')} />
            {/if}
          </div>
        {/snippet}
        {#snippet nothing()}
          <EmptyState compact icon={SearchX} title={t('library-no-match-title')} text={t('library-no-match-text')} />
        {/snippet}
      </ModList>
    {:else}
      <div class="loading">
        <span class="dl-visually-hidden" role="status">{t('library-loading')}</span>
        {#each [0, 1, 2, 3, 4, 5, 6, 7] as index (index)}<RowSkeleton {index} />{/each}
      </div>
    {/if}
    {#if foreign.length > 0}
      <Foreign items={foreign} ontake={(item) => (taking = item)} onleave={(item) => void press.leave(item)} onfolder={(item) => void press.foreignFolder(item)} />
    {/if}
  </div>

  <div class="dl-split__strip"><Notices {app} own /></div>

  {#if details && overlapsOpen}
    <Conflicts
      {mods}
      about={details.id}
      {ctx}
      {done}
      onclose={() => void closeOverlaps()}
      back={() => rowOf(details.id)}
      onmove={(pair) => void press.conflict(() => conflictMove(pair))}
      ondisable={(pair) => void press.conflict(() => conflictDisable(pair))}
      onvariant={(mod) => open(mod.id)}
      onundo={(d) => void press.conflict(() => conflictUndo(d))}
    />
  {:else if details}
    <!-- A panel of its own per mod: what was typed for one mod (a new name, a link) must not stay for the next. -->
    {#key details.id}
      {@const id = details.id}
      <Details
        mod={details}
        place={detailsPlace}
        picture={pictures[id]}
        {ctx}
        names={name}
        toggleDisabled={missing}
        ontoggle={(on) => toggle(details, on)}
        onvariant={(file) => void press.variant(details, file)}
        onvariants={(files) => press.variants(details, files)}
        onpart={(file, on) => part(details, file, on)}
        onclose={closeDetails}
        back={() => rowOf(id)}
        ondelete={(files) => void press.remove(details, files)}
        onfolder={() => void press.folder(details)}
        onmodpage={() => modPage(details)}
        onoverlaps={() => openOverlaps(id)}
        onrename={(next) => rename(details, next)}
        onlink={(url) => link(details, url)}
        oncamerarepair={(file) => repairCamera(details, file)}
        oncameraundo={(file) => useOriginal(details, file)}
        onupdate={() => (updating = details)}
      />
    {/key}
  {/if}
  {#if app.pendingOpen}
    <PendingPanel
      {pending}
      {mods}
      {ctx}
      {profile}
      {running}
      {missing}
      applying={app.applying}
      onclose={() => (app.pendingOpen = false)}
      onrevert={(change) => void press.revert(change)}
      ondiscard={() => void press.discard()}
      onapply={() => void press.apply()}
      onundoall={() => void press.undoAll()}
    />
  {/if}
</div>

{#if taking}
  <TakeDialog item={taking} {profile} busy={takeBusy} onconfirm={(n) => void take(n)} oncancel={() => (taking = null)} />
{/if}
{#if d10 && gameinfo}
  <GameinfoDialog
    status={gameinfo}
    waiting={d10.waiting}
    checking={checkingGameinfo}
    onverify={() => void press.verify()}
    oncheck={() => void checkGameinfo(true)}
    onfile={() => void press.gameinfoFile(true)}
    onfolder={() => void press.gameinfoFile(false)}
    oncancel={() => {
      d10 = null;
      d10Dismissed = true;
    }}
  />
{/if}
{#if updating}
  {@const status = updateOf(updating.id, app.updates)}
  {@const mod = updating}
  <UpdateDialog
    {mod}
    status={app.mapping ? null : status?.kind === 'update_available' ? status : null}
    step={app.mapping && app.mapping.mod_id === mod.id ? app.mapping : null}
    busy={updateBusy}
    oninstall={(picks) => void install(mod, picks)}
    onmap={(mappings, version) => void map(mod, mappings, version)}
    oncancel={closeUpdate}
  />
{/if}

{#if deleting}
  <DeleteDialog
    name={deleting.mod.name}
    plan={deleting.plan}
    deletion={app.settings?.library?.deletion === 'recycle_bin' ? 'recycle_bin' : 'permanent'}
    busy={removing}
    onconfirm={(d) => void confirmDelete(d)}
    oncancel={() => (deleting = null)}
  />
{/if}

<style>
  .main {
    --library-side: 24px;

    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  @media (max-width: 1099px) {
    .main {
      --library-side: 16px;
    }
  }

  /* A small window at a large zoom (decision 217): the header scrolls away with the list. */
  @media (max-height: 460px) {
    .main {
      overflow-y: auto;
    }
  }

  .header {
    display: flex;
    flex: none;
    gap: 8px;
    align-items: center;
    padding: 16px var(--library-side) 12px;
  }

  .heading {
    flex: 1 1 0;
    min-width: 0;
  }

  h1 {
    margin: 0;
    overflow: hidden;
    font: var(--type-title-lg);
    color: var(--ink);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .sub {
    overflow: hidden;
    font: var(--type-body-sm);
    color: var(--ink-muted);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .header > :global(.dl-btn) {
    flex: none;
  }

  .bar {
    display: flex;
    flex: none;
    gap: 12px;
    align-items: center;
    padding: 0 var(--library-side) 12px;
  }

  .search {
    flex: 0 1 280px;
    min-width: 0;
  }

  .bar > :global(.dl-seg) {
    flex: none;
  }

  /* Narrower than the smallest window: only at a large zoom. The filter goes below the search. */
  @media (max-width: 779px) {
    .bar {
      flex-wrap: wrap;
    }

    .search {
      flex: 1 1 100%;
    }

    .bar > :global(.dl-seg) {
      flex: 0 1 auto;
      flex-wrap: wrap;
      min-width: 0;
    }
  }

  /* A lower screen (a notice came) takes its height from the list, never from the banners. */
  .main > :global(.dl-banner) {
    flex: none;
    margin: 0 var(--library-side) 12px;
  }

  .progress {
    flex: 1 0 100%;
    padding-bottom: 4px;
  }

  .empty,
  .loading {
    flex: 1 1 auto;
    min-height: 0;
    overflow: hidden;
    border-top: 1px solid var(--line);
  }

  .empty {
    display: grid;
    align-content: start;
    padding: 56px var(--library-side) 0;
    overflow: auto;
  }

  /* The library is usually there at once: no flash of an empty shape. */
  .loading {
    padding: 40px var(--library-side) 0;
    animation: dl-fade-in var(--duration-slow) var(--ease-standard) 200ms both;
  }

  .profile-empty {
    display: flex;
    flex-wrap: wrap;
    gap: 12px 16px;
    align-items: center;
    padding: 20px;
    border: 1px solid var(--line);
    border-radius: 8px;
  }

  .words {
    flex: 1 1 280px;
    min-width: 0;
  }

  .words h2,
  .words p {
    margin: 0;
    font: var(--type-body);
  }

  .words h2 {
    font-weight: 600;
  }

  .words p {
    color: var(--ink-muted);
  }
</style>
