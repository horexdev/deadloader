<!-- LibraryRow: one installed mod in a section of the library, always `--row-h` high. A click on it or Enter opens the
     details, Space switches the mod on or off (decision 216). In the section with an order the number becomes the
     handle under the pointer or the focus. Keyboard reorder on the handle: Space/Enter picks up, ↑/↓ move, Space/Enter
     drops, Esc puts it back; Alt+↑/↓ moves one step without picking up. The list owns the order and announces each
     step in its live region. -->
<script lang="ts" module>
  /** What the user should know about the mod, said after its author and version. */
  export interface RowNote {
    text: string;
    kind: 'warning' | 'danger';
  }
</script>

<script lang="ts">
  import GripVertical from '@lucide/svelte/icons/grip-vertical';
  import type { Snippet } from 'svelte';
  import { guardDoubleClick } from '../once';
  import ModThumb from './ModThumb.svelte';
  import RowMenu, { type RowMenuItem } from './RowMenu.svelte';
  import Toggle from './Toggle.svelte';
  import { tooltip } from './tooltip';

  interface Props {
    name: string;
    /** "author, v1, 2 files". */
    sub: string;
    notes?: RowNote[];
    /** The picture's address; null: none; undefined: not known yet. */
    thumb?: string | null | undefined;
    /** Added from the PC, not from GameBanana. */
    local?: boolean;
    /** Its place in the order; absent in a section without one. */
    number?: string | undefined;
    /** On in this profile; off dims the row's content. */
    enabled: boolean;
    /** Accessible name of the toggle. */
    toggleLabel: string;
    /** Game not found: the library works, applying is off; say why in `toggleTitle`. */
    toggleDisabled?: boolean;
    toggleTitle?: string | undefined;
    /** "Reorder <name>, position 1 of 12"; absent: the mod can't be moved. */
    gripLabel?: string | undefined;
    /** How to use the handle, in its tooltip. */
    gripHint?: string;
    /** A change is being applied. */
    busy?: boolean;
    /** Something is wrong with its files. */
    error?: boolean;
    /** Its details are open. */
    selected?: boolean;
    /** Picked up with the keyboard. */
    grabbed?: boolean;
    /** Lifted by a pointer drag. */
    dragging?: boolean;
    /** -1 when another row holds the list's tab stop. */
    tabindex?: 0 | -1;
    /** Buttons before the menu (Update). */
    actions?: Snippet;
    menu?: { label: string; items: RowMenuItem[] };
    ontoggle?: (enabled: boolean) => void;
    ongrab?: () => void;
    onmove?: ((delta: -1 | 1) => void) | undefined;
    ondrop?: () => void;
    oncancel?: () => void;
    /** Enter or a click on the row: open the details. */
    onopen?: () => void;
  }

  const {
    name,
    sub,
    notes = [],
    thumb,
    local = false,
    number,
    enabled,
    toggleLabel,
    toggleDisabled = false,
    toggleTitle,
    gripLabel,
    gripHint = '',
    busy = false,
    error = false,
    selected = false,
    grabbed = false,
    dragging = false,
    tabindex = 0,
    actions,
    menu,
    ontoggle,
    ongrab,
    onmove,
    ondrop,
    oncancel,
    onopen,
  }: Props = $props();

  const uid = $props.id();
  const nameId = `${uid}-name`;

  function handleGripKeydown(event: KeyboardEvent) {
    const actions: Record<string, (() => void) | undefined> = grabbed
      ? {
          ArrowUp: () => onmove?.(-1),
          ArrowDown: () => onmove?.(1),
          ' ': ondrop,
          Enter: ondrop,
          Escape: oncancel,
        }
      : { ' ': ongrab, Enter: ongrab };
    const action = event.altKey ? undefined : actions[event.key];
    if (action) {
      event.preventDefault();
      action();
    }
  }

  function handleRowKeydown(event: KeyboardEvent) {
    if (event.defaultPrevented) {
      return;
    }
    if (event.altKey && (event.key === 'ArrowUp' || event.key === 'ArrowDown')) {
      event.preventDefault();
      onmove?.(event.key === 'ArrowUp' ? -1 : 1);
    } else if (event.key === 'Enter' && event.target === event.currentTarget) {
      event.preventDefault();
      onopen?.();
    } else if (event.key === ' ' && event.target === event.currentTarget && !event.altKey) {
      // The page must not scroll, also while the toggle is unavailable.
      event.preventDefault();
      if (!toggleDisabled && !busy) {
        ontoggle?.(!enabled);
      }
    }
  }

  function handleClick(event: MouseEvent) {
    // The controls of the row, its open menu included, have clicks of their own.
    if (!(event.target instanceof Element) || event.target.closest('button, label, a, input, .dl-menu, [role="presentation"]')) {
      return;
    }
    // The details may open under the pointer.
    guardDoubleClick(event);
    onopen?.();
  }
</script>

<!-- The row itself is focusable: Enter opens the details, Space switches the mod, Alt+arrows move it. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div
  class={[
    'dl-row',
    !enabled && 'is-off',
    error && 'is-error',
    selected && 'is-selected',
    grabbed && 'is-grabbed',
    dragging && 'is-dragging',
  ]}
  role="group"
  aria-labelledby={nameId}
  aria-busy={busy ? 'true' : undefined}
  aria-current={selected ? 'true' : undefined}
  {tabindex}
  onkeydown={handleRowKeydown}
  onclick={handleClick}
>
  <span class="dl-row__lead">
    {#if number !== undefined}<span class="dl-row__number">{number}</span>{/if}
    {#if gripLabel !== undefined}
      <button
        type="button"
        class="dl-row__grip"
        aria-label={gripLabel}
        aria-pressed={grabbed ? 'true' : 'false'}
        {tabindex}
        {@attach tooltip({ text: grabbed || dragging ? '' : gripHint })}
        onkeydown={handleGripKeydown}><GripVertical class="dl-icon" /></button
      >
    {/if}
  </span>
  <Toggle
    ariaLabel={toggleLabel}
    checked={enabled}
    disabled={toggleDisabled}
    title={toggleTitle}
    {busy}
    {tabindex}
    onchange={(next) => ontoggle?.(next)}
  />
  <ModThumb src={thumb} {local} />
  <div class="dl-row__main">
    <span class="dl-row__name" id={nameId}>{name}</span>
    <span class="dl-row__sub"
      ><span>{sub}</span>{#each notes as note (note.text)}<span class={['dl-row__note', note.kind === 'danger' && 'dl-row__note--danger']}
          >{note.text}</span
        >{/each}</span
    >
  </div>
  <div class="dl-row__actions">
    {@render actions?.()}
    {#if menu}<RowMenu label={menu.label} items={menu.items} {tabindex} />{/if}
  </div>
</div>
