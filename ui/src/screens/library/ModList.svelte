<!-- The library's list: the mods that are on in the profile's order, then the others by name, two sections in one
     scroller. Only the rows in view are drawn. Reorder by pointer (the handle) and keyboard (Space picks up, ↑↓, Space
     drops, Esc, Alt+↑↓), with a live region.
     A mod that was just switched stays where it is until the pointer and the keyboard have left the list, so nothing
     moves under the pointer.
     One row is the list's tab stop; ↑↓, Home/End and PageUp/PageDown move the focus between rows (decision 216). -->
<script lang="ts" module>
  import type { Section } from './model';

  /** The folded sections, as long as the app runs. */
  const folded: Record<Section, boolean> = $state({ on: false, off: false });
</script>

<script lang="ts">
  import ArrowDown from '@lucide/svelte/icons/arrow-down';
  import ArrowUp from '@lucide/svelte/icons/arrow-up';
  import ArrowUpToLine from '@lucide/svelte/icons/arrow-up-to-line';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import ChevronRight from '@lucide/svelte/icons/chevron-right';
  import ExternalLink from '@lucide/svelte/icons/external-link';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import { flushSync, tick, untrack, type Snippet } from 'svelte';
  import type { ModView } from '../../lib/api';
  import { Button, LibraryRow, ROW_H, SECTION_H } from '../../lib/components';
  import type { RowNote } from '../../lib/components/LibraryRow.svelte';
  import type { RowMenuItem } from '../../lib/components/RowMenu.svelte';
  import { formatNumber, language, t } from '../../i18n';
  import {
    damaged,
    isLocal,
    moved,
    neighbour,
    oldCamera,
    place,
    sections,
    targetIndex,
    type Context,
    type Places,
    type Row,
  } from './model';
  import { overlapNotes, rowText } from './text';
  import { dropIndex, rowsIn, scrollFor } from './vlist';

  interface Props {
    /** Every mod of the library view, in its order. */
    mods: ModView[];
    /** Whether the filter and the search let the mod through. */
    shows: (mod: ModView) => boolean;
    /** Names the filter and the search: when it changes, the list starts afresh. */
    filterKey: string;
    ctx: Context;
    profile: string;
    /** The saved picture of each mod: its address, or null when there is none; no entry while that isn't known. */
    pictures: Record<string, string | null>;
    /** The mod whose details are open. */
    selected?: string | null;
    /** Game not found: toggles are off, with why. */
    toggleDisabled?: boolean;
    /** Mods whose change is running (busy toggle). */
    busy?: string[];
    /** Updates can't be installed now. */
    updatesBlocked?: boolean;
    ontoggle: (mod: ModView, enabled: boolean) => void;
    /** `index` in the whole order (0 = wins over all). */
    onmove: (mod: ModView, index: number) => void;
    onopen: (mod: ModView) => void;
    onupdate: (mod: ModView) => void;
    onmodpage: (mod: ModView) => void;
    onfolder: (mod: ModView) => void;
    ondelete: (mod: ModView) => void;
    /** In place of the mods that are on, when the profile has none. */
    emptyProfile: Snippet;
    /** In place of the list, when the filter and the search let nothing through. */
    nothing: Snippet;
  }

  const {
    mods,
    shows,
    filterKey,
    ctx,
    profile,
    pictures,
    selected = null,
    toggleDisabled = false,
    busy = [],
    updatesBlocked = false,
    ontoggle,
    onmove,
    onopen,
    onupdate,
    onmodpage,
    onfolder,
    ondelete,
    emptyProfile,
    nothing,
  }: Props = $props();

  const uid = $props.id();
  const OVERSCAN = 4;
  /** Between the two sections. */
  const APART = 12;

  let viewport: HTMLElement | undefined = $state();
  let scrollTop = $state(0);
  let viewHeight = $state(0);
  /** The box of a profile without mods, as high as its words need. */
  let boxHeight = $state(0);

  // ---- which mods, in which section

  let pointerIn = $state(false);
  let hasFocus = $state(false);
  /** The keyboard was used last, not the pointer: a click leaves the focus behind, which doesn't keep the list in use. */
  let byKeyboard = $state(false);
  const inUse = $derived(pointerIn || (hasFocus && byKeyboard));

  let before: Places | null = null;
  const places = $derived.by(() => {
    before = place(mods, shows, `${profile}\n${filterKey}`, inUse, before);
    return before;
  });
  const names = $derived(new Intl.Collator(language(), { numeric: true, sensitivity: 'base' }));
  const parted = $derived(sections(mods, places, names));

  /** The order shown while a row is picked up with the keyboard (null otherwise). */
  let preview = $state<string[] | null>(null);
  const on: Row[] = $derived.by(() => {
    const rows = parted.on;
    // The numbers belong to the places, not to the mods that trade them.
    return preview
      ? preview.flatMap((id, i) => {
          const mod = rows.find((row) => row.mod.id === id)?.mod;
          return mod ? [{ mod, number: rows[i]?.number ?? null }] : [];
        })
      : rows;
  });
  const off = $derived(parted.off);
  const boxShown = $derived(on.length === 0 && mods.length > 0 && filterKey === '');

  const PARTS = ['on', 'off'] as const;
  const shown = $derived({ on: folded.on ? [] : on, off: folded.off ? [] : off });
  /** Where the first row of each section begins. */
  const tops = $derived.by(() => {
    const onHeight = on.length > 0 ? SECTION_H + shown.on.length * ROW_H + APART : boxShown ? boxHeight : 0;
    return { on: SECTION_H, off: onHeight + SECTION_H };
  });
  const flat = $derived([
    ...shown.on.map((row, index) => ({ row, section: 'on' as Section, index })),
    ...shown.off.map((row, index) => ({ row, section: 'off' as Section, index })),
  ]);
  const ids = $derived(flat.map(({ row }) => row.mod.id));
  const order = $derived(mods.map((m) => m.id));
  const enabled = $derived(mods.filter((m) => m.enabled).map((m) => m.id));
  const onIds = $derived(on.map((row) => row.mod.id));

  const topOf = (at: number): number => {
    const item = flat[at];
    return item ? tops[item.section] + item.index * ROW_H : 0;
  };

  // ---- drawing, focus

  /** The row the keyboard is on (decision 216); the list's tab stop while it is in view or holds the focus. */
  let activeId = $state<string | null>(null);
  const activeIndex = $derived(activeId === null ? -1 : ids.indexOf(activeId));
  const stop = $derived.by(() => {
    const inView = (at: number) => topOf(at) + ROW_H > scrollTop && topOf(at) < scrollTop + Math.max(viewHeight, 1);
    if (activeIndex >= 0 && (hasFocus || inView(activeIndex))) {
      return ids[activeIndex];
    }
    return ids.find((_, at) => topOf(at) + ROW_H > scrollTop) ?? ids[0];
  });

  /** The rows in view, and the focused one while it is scrolled away: taking it out would drop the focus. */
  function drawn(section: Section): { row: Row; index: number }[] {
    const rows = shown[section];
    const { start, end } = rowsIn(rows.length, ROW_H, scrollTop - tops[section], viewHeight, OVERSCAN);
    const out = rows.slice(start, end).map((row, offset) => ({ row, index: start + offset }));
    const focused = hasFocus ? rows.findIndex((row) => row.mod.id === activeId) : -1;
    const row = rows[focused];
    if (row && (focused < start || focused >= end)) {
      out.push({ row, index: focused });
    }
    return out;
  }

  function rowIndex(target: EventTarget | null): number | undefined {
    const id = target instanceof Element ? target.closest<HTMLElement>('[data-id]')?.dataset.id : undefined;
    const at = id === undefined ? -1 : ids.indexOf(id);
    return at < 0 ? undefined : at;
  }

  function keepInView(at: number): void {
    if (viewport) {
      // The head of the section comes along with its first row.
      const head = flat[at]?.index === 0 ? SECTION_H : 0;
      viewport.scrollTop = scrollFor(topOf(at) - head, ROW_H + head, viewport.scrollTop, viewport.clientHeight);
    }
  }

  /** What in a row can have the focus. */
  const PLACES_IN_ROW = ['.dl-row', '.dl-row__grip', '.dl-switch__input', '[aria-haspopup="menu"]', '[aria-haspopup="dialog"]'] as const;

  function focusIn(id: string, selector: string): boolean {
    if (!ids.includes(id)) {
      return false;
    }
    activeId = id;
    hasFocus = true;
    flushSync();
    const item = viewport?.querySelector(`[data-id="${CSS.escape(id)}"]`);
    const element = item?.querySelector<HTMLElement>(selector) ?? item?.querySelector<HTMLElement>('.dl-row');
    element?.focus({ preventScroll: true });
    return element !== undefined && element !== null;
  }

  function focusRow(at: number): void {
    const id = ids[at];
    if (id === undefined) {
      return;
    }
    keepInView(at);
    scrollTop = viewport?.scrollTop ?? scrollTop;
    focusIn(id, '.dl-row');
  }

  /** The mod shown after `id`, else the one before it: what to go on with once `id` is deleted. */
  export function next(id: string): string | null {
    return neighbour(ids, id);
  }

  /** Puts the focus on the row of a mod; false when it isn't in the list. */
  export function focusMod(id: string): boolean {
    const at = ids.indexOf(id);
    focusRow(at);
    return at >= 0;
  }

  // The mod whose details were opened from elsewhere, or after another was deleted, is in sight.
  $effect(() => {
    const id = selected;
    untrack(() => {
      const at = id === null ? -1 : ids.indexOf(id);
      if (at >= 0 && viewport && (topOf(at) >= viewport.scrollTop + viewport.clientHeight || topOf(at) + ROW_H <= viewport.scrollTop)) {
        keepInView(at);
      }
    });
  });

  // Rows that change places lose the focus with their old place on the page: it goes back to the same thing in the row.
  $effect.pre(() => {
    void flat;
    untrack(() => {
      const focused = document.activeElement;
      const id = focused?.closest<HTMLElement>('[data-id]')?.dataset.id;
      if (!focused || id === undefined || !viewport?.contains(focused)) {
        return;
      }
      const selector = PLACES_IN_ROW.find((one) => focused.matches(one)) ?? '.dl-row';
      void tick().then(() => {
        if (document.activeElement === null || document.activeElement === document.body) {
          focusIn(id, selector);
        }
      });
    });
  });

  function listKeydown(event: KeyboardEvent): void {
    if (event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey || grabbed) {
      return;
    }
    const from = rowIndex(event.target);
    if (from === undefined) {
      return;
    }
    const page = Math.max(1, Math.floor(viewHeight / ROW_H));
    const steps: Record<string, number> = {
      ArrowUp: from - 1,
      ArrowDown: from + 1,
      Home: 0,
      End: ids.length - 1,
      PageUp: from - page,
      PageDown: from + page,
    };
    const to = steps[event.key];
    if (to === undefined) {
      return;
    }
    event.preventDefault();
    focusRow(Math.min(ids.length - 1, Math.max(0, to)));
  }

  function listFocusin(event: FocusEvent): void {
    hasFocus = true;
    const at = rowIndex(event.target);
    if (at !== undefined) {
      activeId = ids[at] ?? null;
    }
  }

  function listFocusout(event: FocusEvent): void {
    if (!(event.relatedTarget instanceof Node) || !viewport?.contains(event.relatedTarget)) {
      hasFocus = false;
    }
  }

  // ---- order: only among the mods that are on

  let grabbed = $state<string | null>(null);
  let saved: string[] | null = null;
  let live = $state('');

  function announce(key: string, mod: ModView, index: number): void {
    live = t(key, { name: mod.name, position: index + 1, total: on.length });
  }

  function grab(mod: ModView): void {
    saved = [...onIds];
    preview = [...onIds];
    grabbed = mod.id;
    announce('library-live-picked', mod, onIds.indexOf(mod.id));
  }

  function step(mod: ModView, delta: -1 | 1): void {
    const from = onIds.indexOf(mod.id);
    const to = from + delta;
    if (from < 0 || to < 0 || to >= onIds.length) {
      return;
    }
    const changed = moved(onIds, from, to);
    if (grabbed === mod.id) {
      preview = changed;
      announce('library-live-moved-grabbed', mod, to);
    } else {
      announce('library-live-moved', mod, to);
      onmove(mod, targetIndex(order, changed, mod.id));
    }
    keepInView(to);
  }

  function letGo(): void {
    grabbed = null;
    preview = null;
    saved = null;
  }

  function drop(mod: ModView): void {
    const changed = preview ?? onIds;
    announce('library-live-dropped', mod, changed.indexOf(mod.id));
    const differs = saved !== null && saved.join() !== changed.join();
    letGo();
    if (differs) {
      onmove(mod, targetIndex(order, changed, mod.id));
    }
  }

  function cancel(mod: ModView): void {
    announce('library-live-back', mod, (saved ?? onIds).indexOf(mod.id));
    letGo();
  }

  /** The menu moves a mod by its place in the profile, also when a search hides its neighbours. */
  function moveTo(mod: ModView, to: number): void {
    announce('library-live-moved', mod, to);
    onmove(mod, targetIndex(order, moved(enabled, enabled.indexOf(mod.id), to), mod.id));
  }

  // ---- pointer drag on the handle

  /** The row, where it started, and where the pointer is in its section. */
  let drag = $state<{ id: string; from: number; y: number; offset: number } | null>(null);
  const target = $derived(drag ? dropIndex(on.length, ROW_H, drag.from, drag.y) : null);
  /** The line sits above the row that will follow the dropped one. */
  const dropLine = $derived(drag && target !== null ? (target + (target >= drag.from ? 1 : 0)) * ROW_H : null);

  function sectionY(event: PointerEvent): number {
    const box = viewport?.getBoundingClientRect();
    return event.clientY - (box?.top ?? 0) + (viewport?.scrollTop ?? 0) - tops.on;
  }

  function pointerDown(event: PointerEvent): void {
    const grip = (event.target as HTMLElement | null)?.closest('.dl-row__grip');
    const id = grip?.closest<HTMLElement>('[data-id]')?.dataset.id;
    if (id === undefined || event.button !== 0 || grabbed) {
      return;
    }
    const from = onIds.indexOf(id);
    if (from < 0) {
      return;
    }
    event.preventDefault();
    (event.currentTarget as HTMLElement).setPointerCapture?.(event.pointerId);
    const y = sectionY(event);
    drag = { id, from, y, offset: y - from * ROW_H };
  }

  function pointerMove(event: PointerEvent): void {
    if (!drag) {
      return;
    }
    drag = { ...drag, y: sectionY(event) };
    const mod = on[drag.from]?.mod;
    const index = target ?? drag.from;
    const above = moved(on, drag.from, index)[index + 1]?.mod.name;
    if (mod && above !== undefined) {
      live = t('library-live-drag', { name: mod.name, above, position: index + 1, total: on.length });
    } else if (mod) {
      announce('library-live-moved', mod, index);
    }
  }

  function pointerUp(): void {
    if (!drag) {
      return;
    }
    const { from } = drag;
    const index = target ?? from;
    const mod = on[from]?.mod;
    drag = null;
    if (mod && index !== from) {
      announce('library-live-dropped', mod, index);
      onmove(mod, targetIndex(order, moved(onIds, from, index), mod.id));
    }
  }

  // ---- a row's words and menu

  const nameOf = $derived.by(() => {
    const byId = new Map(mods.map((m) => [m.id, m.name]));
    return (id: string): string => byId.get(id) ?? id;
  });

  function notes(mod: ModView): RowNote[] {
    return [
      ...(damaged(mod) ? [{ text: t('library-note-damaged'), kind: 'danger' as const }] : []),
      ...(oldCamera(mod) ? [{ text: t('library-note-camera'), kind: 'warning' as const }] : []),
      ...overlapNotes(ctx.overlaps.get(mod.id), nameOf).map((text) => ({ text, kind: 'warning' as const })),
    ];
  }

  function menuItems(mod: ModView, movable: boolean): RowMenuItem[] {
    const at = enabled.indexOf(mod.id);
    const first = at <= 0 ? t('library-already-top') : undefined;
    const last = at >= enabled.length - 1 ? t('library-already-bottom') : undefined;
    return [
      ...(movable
        ? [
            { label: t('library-move-top'), icon: ArrowUpToLine, unavailable: first, onchoose: () => moveTo(mod, 0) },
            { label: t('library-move-up'), icon: ArrowUp, unavailable: first, onchoose: () => moveTo(mod, at - 1) },
            { label: t('library-move-down'), icon: ArrowDown, unavailable: last, onchoose: () => moveTo(mod, at + 1) },
          ]
        : []),
      ...(isLocal(mod)
        ? []
        : [{ label: t('library-open-mod-page'), icon: ExternalLink, line: true, onchoose: () => onmodpage(mod) }]),
      { label: t('library-open-folder'), icon: FolderOpen, line: isLocal(mod), onchoose: () => onfolder(mod) },
      { label: t('library-delete-mod'), icon: Trash2, danger: true, onchoose: () => ondelete(mod) },
    ];
  }

  /** How many are on or off now, also while a mod that was just switched still stands with the others. */
  const countOf = (section: Section): number =>
    [...on, ...off].filter((row) => row.mod.enabled === (section === 'on')).length;
</script>

<svelte:window onkeydowncapture={() => (byKeyboard = true)} onpointerdowncapture={() => (byKeyboard = false)} />

{#snippet item({ row: { mod, number }, index }: { row: Row; index: number }, section: Section)}
  {@const movable = section === 'on' && mod.enabled}
  {@const dragged = drag?.id === mod.id ? drag : null}
  <li
    class="item"
    data-id={mod.id}
    aria-setsize={shown[section].length}
    aria-posinset={index + 1}
    style:top={`${index * ROW_H}px`}
    style:transform={dragged ? `translateY(${dragged.y - dragged.offset - index * ROW_H}px)` : null}
    style:z-index={dragged ? 1 : null}
  >
    <LibraryRow
      name={mod.name}
      sub={rowText(mod)}
      notes={notes(mod)}
      thumb={pictures[mod.id]}
      local={isLocal(mod)}
      number={number === null ? undefined : formatNumber(number)}
      enabled={mod.enabled}
      toggleLabel={t('library-toggle', { name: mod.name })}
      {toggleDisabled}
      toggleTitle={toggleDisabled ? t('library-toggle-missing') : undefined}
      gripLabel={movable ? t('library-grip', { name: mod.name, position: number ?? 0, total: enabled.length }) : undefined}
      gripHint={t('library-reorder-hint')}
      busy={busy.includes(mod.id)}
      error={damaged(mod)}
      selected={selected === mod.id}
      grabbed={grabbed === mod.id}
      dragging={dragged !== null}
      tabindex={stop === mod.id ? 0 : -1}
      menu={{ label: t('library-more', { name: mod.name }), items: menuItems(mod, movable) }}
      ontoggle={(next) => ontoggle(mod, next)}
      ongrab={() => grab(mod)}
      onmove={movable ? (delta) => step(mod, delta) : undefined}
      ondrop={() => drop(mod)}
      oncancel={() => cancel(mod)}
      onopen={() => onopen(mod)}
    >
      {#snippet actions()}
        {#if ctx.updatable.has(mod.id)}
          <Button
            size="sm"
            label={t('library-update')}
            aria-haspopup="dialog"
            tabindex={stop === mod.id ? 0 : -1}
            unavailable={updatesBlocked}
            onclick={() => onupdate(mod)}
          />
        {/if}
      {/snippet}
    </LibraryRow>
  </li>
{/snippet}

<div class="list">
  <div class="dl-visually-hidden" aria-live="polite">{live}</div>
  <!-- The list listens for the navigation keys its rows bubble up (one listener instead of one per row). -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="viewport"
    bind:this={viewport}
    bind:clientHeight={viewHeight}
    onscroll={() => (scrollTop = viewport?.scrollTop ?? 0)}
    onpointerenter={() => (pointerIn = true)}
    onpointerleave={() => (pointerIn = false)}
    onpointerdown={pointerDown}
    onpointermove={pointerMove}
    onpointerup={pointerUp}
    onpointercancel={() => (drag = null)}
    onkeydown={listKeydown}
    onfocusin={listFocusin}
    onfocusout={listFocusout}
  >
    {#if on.length === 0 && off.length === 0 && !boxShown}
      {@render nothing()}
    {/if}
    {#if boxShown}
      <div class="box" bind:offsetHeight={boxHeight}>{@render emptyProfile()}</div>
    {/if}
    {#each PARTS as section (section)}
      {#if (section === 'on' ? on : off).length > 0}
        {@const open = !folded[section]}
        <section class="part" aria-labelledby={`${uid}-${section}`}>
          <div class="dl-section__head">
            <button
              type="button"
              id={`${uid}-${section}-fold`}
              class="fold dl-focusable"
              aria-expanded={open ? 'true' : 'false'}
              aria-label={open ? t('library-collapse') : t('library-expand')}
              aria-labelledby={`${uid}-${section}-fold ${uid}-${section}`}
              onclick={() => (folded[section] = open)}
              >{#if open}<ChevronDown class="dl-icon" />{:else}<ChevronRight class="dl-icon" />{/if}</button
            >
            <h2 id={`${uid}-${section}`}>
              {section === 'on' ? t('library-section-on', { name: profile }) : t('library-section-off')}
            </h2>
            <span class="dl-section__count">{formatNumber(countOf(section))}</span>
            <span class="hint">{section === 'on' ? t('library-section-on-hint') : t('library-section-off-hint')}</span>
          </div>
          {#if open}
            <ul class="rows" aria-labelledby={`${uid}-${section}`} style:height={`${shown[section].length * ROW_H}px`}>
              {#each drawn(section) as one (one.row.mod.id)}{@render item(one, section)}{/each}
              {#if section === 'on' && drag}
                <li class="dl-row-placeholder mark" style:top={`${drag.from * ROW_H}px`} aria-hidden="true"></li>
              {/if}
              {#if section === 'on' && dropLine !== null}
                <li class="dl-drop-line mark" style:top={`${dropLine}px`} aria-hidden="true"></li>
              {/if}
            </ul>
          {/if}
        </section>
      {/if}
    {/each}
  </div>
</div>

<style>
  .list {
    display: flex;
    flex-direction: column;
    flex: 1 1 auto;
    min-height: 0;
    border-top: 1px solid var(--line);
    container-type: inline-size;
  }

  /* A small window at a large zoom (decision 217): once the header has scrolled away, the list has the window. */
  @media (max-height: 460px) {
    .list {
      flex: none;
      height: calc(100vh - var(--titlebar-h) - var(--space-4));
    }
  }

  .viewport {
    flex: 1 1 auto;
    min-height: 0;
    overflow: auto;
    padding: 0 var(--library-side) var(--space-4);
  }

  .box {
    padding: 12px 0;
  }

  .part + .part {
    margin-top: 12px;
  }

  .fold {
    display: grid;
    flex: none;
    place-items: center;
    width: 24px;
    height: 24px;
    padding: 0;
    color: var(--ink-muted);
    background: transparent;
    border: 0;
    border-radius: var(--radius-xs);
    cursor: pointer;
  }

  .fold:hover {
    color: var(--ink);
    background: var(--surface-hover);
  }

  h2 {
    min-width: 0;
    margin: 0;
    overflow: hidden;
    font: var(--type-body-strong);
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .dl-section__count,
  .hint {
    flex: none;
    font: var(--type-body-sm);
    color: var(--ink-subtle);
    white-space: nowrap;
  }

  .hint {
    margin-left: auto;
  }

  /* The name of the section comes first. */
  @container (max-width: 560px) {
    .hint {
      display: none;
    }

    /* What the user should know about the mod comes before who made it. */
    .rows :global(.dl-row__sub > :first-child:not(:last-child)) {
      display: none;
    }
  }

  .rows {
    position: relative;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .item,
  .mark {
    position: absolute;
    left: 0;
    right: 0;
  }
</style>
