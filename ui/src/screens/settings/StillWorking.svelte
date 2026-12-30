<!-- In the foot of a dialog that can't be left while it works (D7, D8): after a moment it says that the work goes on.
     Render it while the work runs. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import { t } from '../../i18n';

  /** Most of the time the work is over sooner, and a line that flashes by only alarms. */
  const AFTER_MS = 1000;

  let shown = $state(false);

  onMount(() => {
    const timer = setTimeout(() => (shown = true), AFTER_MS);
    return () => clearTimeout(timer);
  });
</script>

<!-- The empty region is there first: screen readers announce what appears in it. -->
<span class="st-meta" role="status">{shown ? t('settings-still-working') : ''}</span>
