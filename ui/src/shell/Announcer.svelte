<!-- What a screen reader hears of the notices: two live regions that are on the page from its start and never go away
     with a screen, since a region that appears together with its text is often not read. Errors interrupt; the rest
     waits until the reader is free. -->
<script lang="ts">
  import type { ToastData } from '../lib/components/ToastStack.svelte';

  interface Props {
    toasts: ToastData[];
  }

  const { toasts }: Props = $props();

  const errors = $derived(toasts.filter((toast) => toast.kind === 'error'));
  const others = $derived(toasts.filter((toast) => toast.kind !== 'error'));

  function words(toast: ToastData): string {
    return [toast.title, toast.text, toast.file].filter(Boolean).join(' ');
  }
</script>

<div class="dl-visually-hidden" role="status" aria-live="polite" aria-atomic="false">
  {#each others as toast (toast.id)}<p>{words(toast)}</p>{/each}
</div>
<div class="dl-visually-hidden" role="alert" aria-live="assertive" aria-atomic="false">
  {#each errors as toast (toast.id)}<p>{words(toast)}</p>{/each}
</div>
