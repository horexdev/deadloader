<!-- Toast: one notice in the strip under the content (ToastStack), a line that says what just happened. Neutral, success
     and info notices leave after 6 s; warnings and errors stay until dismissed. The timer pauses while the notice is
     hovered or focused, and while a dialog is open. It is no live region itself: shell/Announcer.svelte reads it out. -->
<script lang="ts">
  import Check from '@lucide/svelte/icons/check';
  import Info from '@lucide/svelte/icons/info';
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import X from '@lucide/svelte/icons/x';
  import { onDestroy, untrack } from 'svelte';
  import Button from './Button.svelte';
  import type { IconComponent } from './types';

  export type ToastKind = 'neutral' | 'success' | 'info' | 'warning' | 'error';

  export interface ToastAction {
    label: string;
    icon?: IconComponent;
    onclick: () => void;
    /** The notice stays after the press: it names what the screen that opens doesn't, e.g. which profiles are broken. */
    stays?: boolean;
  }

  export interface ToastDetails {
    label: string;
    /** Opens the whole story, e.g. the error dialog. */
    onclick: () => void;
  }

  interface Props {
    kind?: ToastKind;
    /** What happened, one sentence. */
    title: string;
    /** Why, or what to do. */
    text?: string;
    /** A file the text names, after it in a monospace font ("Saved as D:\Shared\Evening.json"). */
    file?: string;
    /** Overrides the kind's icon (e.g. gamepad-2 for "Deadlock was closed"). */
    icon?: IconComponent;
    /** At most one action, e.g. Undo. */
    action?: ToastAction;
    details?: ToastDetails;
    /** Accessible name of the dismiss button. */
    dismissLabel: string;
    /** Called on the dismiss button and when the lifetime ends. */
    ondismiss: () => void;
    /** Lifetime in ms; null keeps it until dismissed. Defaults by kind: 6 s, 10 s with an action, null for warnings
     *  and errors. */
    duration?: number | null;
    /** A dialog is open: the timer stands still. */
    paused?: boolean;
    /** It waits for a place in the strip; its time runs. */
    hidden?: boolean;
    /** The time it has left when it was on screen before, in another strip. */
    left?: number;
    /** Called with the time left when this strip goes away. */
    onleave?: (left: number) => void;
  }

  const {
    kind = 'neutral',
    title,
    text,
    file,
    icon,
    action,
    details,
    dismissLabel,
    ondismiss,
    duration,
    paused = false,
    hidden = false,
    left,
    onleave,
  }: Props = $props();

  const uid = $props.id();

  const defaults: Record<ToastKind, IconComponent> = {
    neutral: Info,
    success: Check,
    info: Info,
    warning: TriangleAlert,
    error: TriangleAlert,
  };
  const Icon = $derived(icon ?? defaults[kind]);
  // An action (Undo) needs time to be read and pressed: 10 s instead of 6 (decision 214).
  const lifetime = $derived(
    duration !== undefined ? duration : kind === 'warning' || kind === 'error' ? null : action ? 10_000 : 6000,
  );

  let timer: ReturnType<typeof setTimeout> | undefined;
  let remaining = untrack(() => left ?? lifetime ?? 0);
  let startedAt = 0;
  let hovered = false;
  let focused = false;

  function start() {
    if (lifetime === null || timer !== undefined || paused || hovered || focused) {
      return;
    }
    startedAt = Date.now();
    timer = setTimeout(() => {
      timer = undefined;
      ondismiss();
    }, remaining);
  }

  function pause() {
    if (timer === undefined) {
      return;
    }
    clearTimeout(timer);
    timer = undefined;
    remaining = Math.max(0, remaining - (Date.now() - startedAt));
  }

  $effect(() => {
    if (hidden) {
      // Taken off the screen under the pointer or the focus, it hears of neither leaving.
      hovered = false;
      focused = false;
    }
    if (paused) {
      pause();
    } else {
      start();
    }
  });

  onDestroy(() => {
    pause();
    onleave?.(remaining);
  });
</script>

<div
  class={['dl-toast', kind !== 'neutral' && `dl-toast--${kind}`, left !== undefined && 'dl-toast--resumed']}
  role="group"
  aria-labelledby={`${uid}-title`}
  {hidden}
  onpointerenter={() => {
    hovered = true;
    pause();
  }}
  onpointerleave={() => {
    hovered = false;
    start();
  }}
  onfocusin={() => {
    focused = true;
    pause();
  }}
  onfocusout={() => {
    focused = false;
    start();
  }}
>
  <Icon class="dl-icon dl-toast__icon" />
  <div class="dl-toast__body">
    <div class="dl-toast__line">
      <span class="dl-toast__title" id={`${uid}-title`}>{title}</span>
      {#if text}<span class="dl-toast__text"
          >{file ? `${text} ` : text}{#if file}<span class="dl-mono file">{file}</span>{/if}</span
        >{/if}
    </div>
    {#if action || details}
      <div class="dl-toast__actions">
        {#if action}
          <Button
            variant={kind === 'error' || kind === 'warning' ? 'secondary' : 'ghost'}
            label={action.label}
            icon={action.icon}
            onclick={action.onclick}
          />
        {/if}
        {#if details}<Button variant="ghost" label={details.label} onclick={details.onclick} />{/if}
      </div>
    {/if}
  </div>
  <Button
    variant="ghost"
    iconOnly
    class="dl-toast__close"
    icon={X}
    label={dismissLabel}
    title={dismissLabel}
    onclick={ondismiss}
  />
</div>

<style>
  /* From ProfilesScreen.dc.html: the exported file in the toast's text. */
  .file {
    color: var(--ink);
  }
</style>
