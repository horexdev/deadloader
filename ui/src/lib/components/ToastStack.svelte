<!-- The strip of notices at the bottom of the content column: in the flow, so the page above gets shorter and nothing is
     ever covered. At most two at once, the newest at the bottom; one that finds no place waits (see notices.ts). -->
<script lang="ts" module>
  /** The time left of notices that were on screen in another strip: a change of screens gives no notice more time. */
  const left = new WeakMap<object, number>();
</script>

<script lang="ts">
  import Toast, { type ToastAction, type ToastDetails, type ToastKind } from './Toast.svelte';
  import { guardDoubleClick } from '../once';
  import { shownNotices, type NoticeEvent } from './notices';
  import type { IconComponent } from './types';

  export interface ToastData {
    id: string;
    kind?: ToastKind;
    title: string;
    text?: string;
    /** A file the text names, e.g. where an export went. */
    file?: string;
    icon?: IconComponent;
    action?: ToastAction;
    details?: ToastDetails;
    duration?: number | null;
    /** What kind of event it reports: a newer notice of the same kind replaces it. */
    event?: NoticeEvent;
  }

  interface Props {
    /** Oldest first. */
    toasts: ToastData[];
    dismissLabel: string;
    ondismiss: (id: string) => void;
    /** A dialog is open over the page: no notice runs out meanwhile. */
    paused?: boolean;
  }

  const { toasts, dismissLabel, ondismiss, paused = false }: Props = $props();

  const shown = $derived(shownNotices(toasts));

  let strip: HTMLElement | undefined = $state();
  /** Where the focus was before it came into the strip. */
  let from: HTMLElement | null = null;
  /** The last press in the strip was a key. */
  let byKey = false;
  /** The place of the notice that had the focus before the notices changed; -1: none had it. */
  let held = -1;

  function visible(): HTMLElement[] {
    return [...(strip?.querySelectorAll<HTMLElement>('.dl-toast:not([hidden])') ?? [])];
  }

  const holder = () => visible().findIndex((notice) => notice.contains(document.activeElement));

  $effect.pre(() => {
    void shown;
    held = holder();
  });

  // The focus doesn't get lost with a closed notice. It goes to the next one only after a key: after a click it would
  // stop that notice's time for good.
  $effect(() => {
    void shown;
    // Gone with the notice, or left in one that is hidden now; a screen that opened may have taken it already.
    const { activeElement: active } = document;
    if (held < 0 || holder() >= 0 || (active && active !== document.body && !strip?.contains(active))) {
      return;
    }
    const notices = visible();
    const next = byKey ? notices[Math.min(held, notices.length - 1)] : undefined;
    const back = from?.isConnected ? from : strip?.closest<HTMLElement>('main');
    (next?.querySelector<HTMLElement>('.dl-toast__close') ?? back)?.focus({ preventScroll: true });
  });

  function focusin(event: FocusEvent): void {
    if (event.relatedTarget instanceof HTMLElement && !strip?.contains(event.relatedTarget)) {
      from = event.relatedTarget;
    }
  }
</script>

<!-- Only listens for how its buttons are pressed and where the focus comes from. -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  bind:this={strip}
  class="dl-toast-stack"
  onfocusin={focusin}
  onkeydown={() => (byKey = true)}
  onpointerdown={() => (byKey = false)}
  onclickcapture={guardDoubleClick}
>
  {#each toasts as toast (toast.id)}
    <Toast
      kind={toast.kind}
      title={toast.title}
      text={toast.text}
      file={toast.file}
      icon={toast.icon}
      action={toast.action}
      details={toast.details}
      duration={toast.duration}
      hidden={!shown.includes(toast)}
      left={left.get(toast)}
      onleave={(ms) => left.set(toast, ms)}
      {paused}
      {dismissLabel}
      ondismiss={() => ondismiss(toast.id)}
    />
  {/each}
</div>
