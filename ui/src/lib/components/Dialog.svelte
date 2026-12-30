<!-- Dialog (design: Dialog.md): a modal decision. Render it while it is open ({#if}); it focuses its first control
     (or the one marked data-autofocus, e.g. Cancel in destructive dialogs), traps Tab, cancels on Esc and gives focus
     back to the opener when it closes. The scrim has no blur and does not close the dialog. -->
<script lang="ts">
  import X from '@lucide/svelte/icons/x';
  import { onDestroy, onMount, type Snippet } from 'svelte';
  import Button from './Button.svelte';
  import { initialFocus, trapTab } from './focus';
  import { modals } from './modals.svelte';
  import type { IconComponent } from './types';

  export type DialogKind = 'default' | 'warning' | 'danger';
  export type DialogSize = 'sm' | 'md' | 'lg';

  interface Props {
    /** The question or what happened, never just "Warning". */
    title: string;
    /** Colours the head icon; `danger` also defaults the role to alertdialog. */
    kind?: DialogKind;
    size?: DialogSize;
    role?: 'dialog' | 'alertdialog';
    /** Head icon: quiet, unless `kind` says it warns or deletes. */
    icon?: IconComponent;
    /** Esc cancels; turn it off while an action cannot be interrupted (D8 while deleting). */
    closeOnEscape?: boolean;
    /** With a label, a close button in the head ("Close (Esc)") that cancels. */
    closeLabel?: string;
    oncancel: () => void;
    /** The body; it scrolls while head and foot stay. */
    children: Snippet;
    /** Footer buttons, the primary on the right. */
    footer?: Snippet;
    /** Secondary actions on the left of the footer (e.g. Open folder). */
    footerStart?: Snippet;
  }

  const {
    title,
    kind = 'default',
    size = 'sm',
    role,
    icon: Icon,
    closeOnEscape = true,
    closeLabel,
    oncancel,
    children,
    footer,
    footerStart,
  }: Props = $props();

  const uid = $props.id();
  const titleId = `${uid}-title`;
  const bodyId = `${uid}-body`;
  const opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  let dialog: HTMLElement | undefined = $state();

  onMount(() => {
    modals.open += 1;
    if (dialog) {
      initialFocus(dialog).focus();
    }
  });

  onDestroy(() => {
    modals.open -= 1;
    if (opener?.isConnected) {
      opener.focus();
    }
  });

  function handleKeydown(event: KeyboardEvent) {
    if (!dialog) {
      return;
    }
    if (event.key === 'Escape') {
      if (closeOnEscape && !event.defaultPrevented) {
        event.preventDefault();
        oncancel();
      }
      return;
    }
    trapTab(event, dialog);
  }

  /** Alt+Left and Alt+Right are the browser's own keys: they would show another page under the dialog. */
  function stay(event: KeyboardEvent) {
    if (event.altKey && (event.key === 'ArrowLeft' || event.key === 'ArrowRight')) {
      event.preventDefault();
    }
  }
</script>

<svelte:window onkeydown={stay} />

<div class="dl-scrim"></div>
<div class="layer">
  <div
    bind:this={dialog}
    class={['dl-dialog', size !== 'sm' && `dl-dialog--${size}`, kind !== 'default' && `dl-dialog--${kind}`]}
    role={role ?? (kind === 'danger' ? 'alertdialog' : 'dialog')}
    aria-modal="true"
    aria-labelledby={titleId}
    aria-describedby={bodyId}
    tabindex="-1"
    onkeydown={handleKeydown}
  >
    <div class="dl-dialog__head">
      {#if Icon}<Icon class="dl-icon dl-icon--md dl-dialog__icon" />{/if}
      <h2 class="dl-dialog__title" id={titleId}>{title}</h2>
      {#if closeLabel}
        <Button variant="ghost" size="sm" iconOnly icon={X} label={closeLabel} title={closeLabel} onclick={oncancel} />
      {/if}
    </div>
    <div class="dl-dialog__body" id={bodyId}>{@render children()}</div>
    {#if footer || footerStart}
      <div class="dl-dialog__foot">
        {#if footerStart}<div class="dl-dialog__foot-start">{@render footerStart()}</div>{/if}
        {@render footer?.()}
      </div>
    {/if}
  </div>
</div>

<style>
  /* Centres the dialog above the scrim, as in the design's screens. */
  .layer {
    position: fixed;
    inset: 0;
    z-index: var(--z-dialog);
    display: grid;
    place-items: center;
  }

  .dl-dialog__foot {
    align-items: center;
  }

  /* Takes the room the buttons leave. A sentence in it wraps; buttons in it can't get narrower than their labels, so
     the foot wraps for them as before. */
  .dl-dialog__foot-start {
    flex: 1 1 0;
    min-width: min-content;
  }

  .dl-dialog:focus {
    outline: none;
  }
</style>
