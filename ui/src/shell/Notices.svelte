<!-- The strip with the app's notices. The shell shows it under the screen; a screen that puts it somewhere else itself
     passes `own`, and the shell's goes. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import ToastStack from '../lib/components/ToastStack.svelte';
  import { modals } from '../lib/components/modals.svelte';
  import type { AppState } from '../lib/app.svelte';
  import { t } from '../i18n';
  import { strip } from './strip.svelte';

  interface Props {
    app: AppState;
    /** This is a screen's own place for the strip. */
    own?: boolean;
  }

  const { app, own = false }: Props = $props();

  onMount(() => {
    if (!own) {
      return;
    }
    strip.owners += 1;
    return () => {
      strip.owners -= 1;
    };
  });
</script>

<ToastStack
  toasts={app.toasts}
  dismissLabel={t('toast-dismiss')}
  ondismiss={(id) => app.dismiss(id)}
  paused={modals.open > 0}
/>
