<!-- What a screen shows when the data it lists could not be read: what happened, why, what to do, "Try again" and
     the details. Without it the screen would simply be empty. -->
<script lang="ts">
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
  import Button from '../lib/components/Button.svelte';
  import EmptyState from '../lib/components/EmptyState.svelte';
  import type { UserMessage } from '../lib/api';
  import type { AppState } from '../lib/app.svelte';
  import { describe, t } from '../i18n';

  interface Props {
    app: AppState;
    error: UserMessage;
    onretry: () => void;
  }

  const { app, error, onretry }: Props = $props();

  const text = $derived(describe(error));
</script>

<EmptyState icon={TriangleAlert} title={text.what} text={[text.why, text.todo].filter(Boolean).join(' ')} error level={2}>
  {#snippet actions()}
    <Button variant="primary" icon={RefreshCw} label={t('action-retry')} onclick={onretry} />
    <Button variant="ghost" label={t('errors-details')} onclick={() => app.showError(error)} />
  {/snippet}
</EmptyState>
