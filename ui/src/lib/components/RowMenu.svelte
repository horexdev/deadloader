<!-- RowMenu: the three dots of a row and the menu they open. The menu is fixed to the window (it never makes the list
     scroll) and opens above the button when there is no room below. Arrows, Home and End move, Esc closes; the focus
     goes back to the button. -->
<script lang="ts" module>
  import type { IconComponent } from './types';

  export interface RowMenuItem {
    label: string;
    icon: IconComponent;
    /** Deletes something: red, below a line. */
    danger?: boolean;
    /** Begins a group of its own: a line above it. */
    line?: boolean;
    /** Why it can't be chosen now; the item stays in the menu and says it in its tooltip. */
    unavailable?: string | undefined;
    onchoose: () => void;
  }
</script>

<script lang="ts">
  import Ellipsis from '@lucide/svelte/icons/ellipsis';
  import { tick } from 'svelte';
  import { placeMenu, type MenuPlace } from './menu-place';
  import { tooltip } from './tooltip';

  interface Props {
    /** The name of the button and of the menu: "More actions for “Evening”". */
    label: string;
    items: RowMenuItem[];
    /** -1 in a row that does not hold the list's tab stop. */
    tabindex?: 0 | -1;
  }

  const { label, items, tabindex }: Props = $props();

  let open = $state(false);
  let trigger: HTMLButtonElement | undefined = $state();
  let menu: HTMLElement | undefined = $state();
  let place: MenuPlace | null = $state(null);

  function entries(): HTMLElement[] {
    return menu ? [...menu.querySelectorAll<HTMLElement>('[role="menuitem"]')] : [];
  }

  async function toggle(): Promise<void> {
    if (open) {
      close();
      return;
    }
    open = true;
    await tick();
    if (!menu || !trigger) {
      return;
    }
    const at = trigger.getBoundingClientRect();
    const width = menu.offsetWidth;
    // Its right edge under the button's.
    place = placeMenu(
      { top: at.top, bottom: at.bottom, left: at.right - width, width },
      menu.offsetHeight,
      { width: window.innerWidth, height: window.innerHeight },
    );
    entries()[0]?.focus({ preventScroll: true });
  }

  function close(): void {
    open = false;
    place = null;
    trigger?.focus({ preventScroll: true });
  }

  function choose(item: RowMenuItem): void {
    if (!open || item.unavailable) {
      return;
    }
    close();
    item.onchoose();
  }

  function keydown(event: KeyboardEvent): void {
    const list = entries();
    const at = list.indexOf(document.activeElement as HTMLElement);
    const to: Record<string, number> = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: list.length - 1 };
    const next = to[event.key];
    if (next !== undefined) {
      event.preventDefault();
      list[(next + list.length) % list.length]?.focus();
    } else if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      close();
    } else if (event.key === 'Tab') {
      // Tab goes on from the button.
      close();
    }
  }
</script>

<!-- The list moved under the menu. -->
<svelte:window onscrollcapture={(event) => open && event.target !== menu && close()} onresize={() => open && close()} />

<button
  bind:this={trigger}
  type="button"
  class="dl-btn dl-btn--ghost dl-btn--icon"
  aria-haspopup="menu"
  aria-expanded={open ? 'true' : 'false'}
  aria-label={label}
  {tabindex}
  {@attach tooltip({ text: open ? '' : label })}
  onclick={() => void toggle()}><Ellipsis class="dl-icon" /></button
>
{#if open}
  <div class="catcher" role="presentation" onclick={close}></div>
  <!-- svelte-ignore a11y_interactive_supports_focus -->
  <div
    bind:this={menu}
    class={['dl-menu', 'menu', !place && 'is-measured']}
    role="menu"
    aria-label={label}
    style:top={place?.top === undefined ? null : `${place.top}px`}
    style:bottom={place?.bottom === undefined ? null : `${place.bottom}px`}
    style:left={place ? `${place.left}px` : null}
    style:max-height={place ? `${place.maxHeight}px` : null}
    onkeydown={keydown}
  >
    {#each items as item, index (index)}
      {@const Icon = item.icon}
      {#if (item.danger || item.line) && index > 0}<div class="dl-menu__sep" role="separator"></div>{/if}
      <button
        type="button"
        class={['dl-option item', item.danger && 'item--danger']}
        role="menuitem"
        tabindex="-1"
        aria-disabled={item.unavailable ? 'true' : undefined}
        {@attach tooltip({ text: item.unavailable ?? '' })}
        onclick={() => choose(item)}><Icon class="dl-icon" />{item.label}</button
      >
    {/each}
  </div>
{/if}

<style>
  .catcher {
    position: fixed;
    inset: 0;
    z-index: calc(var(--z-menu) - 1);
  }

  .menu {
    position: fixed;
  }

  .is-measured {
    visibility: hidden;
  }

  .item {
    width: 100%;
    border: 0;
    background: transparent;
    text-align: left;
    white-space: nowrap;
  }

  .item:focus-visible {
    outline: none;
    background: var(--surface-hover);
    box-shadow: inset 0 0 0 2px var(--focus);
  }

  .item--danger:not([aria-disabled='true']) {
    color: var(--danger);
  }
</style>
