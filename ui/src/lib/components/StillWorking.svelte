<!-- In the foot of a dialog that can't be left while it works (D6, D7, D8, the reset): after a moment it says that the
     work goes on. Render it with the dialog: its room is kept from the start, so nothing moves when the line appears.
     In every language it fits two lines from the size `md` on. -->
<script lang="ts">
  import { t } from '../../i18n';

  const { busy }: { busy: boolean } = $props();

  /** Most of the time the work is over sooner, and a line that flashes by only alarms. */
  const AFTER_MS = 1000;

  let shown = $state(false);

  $effect(() => {
    if (!busy) {
      return;
    }
    const timer = setTimeout(() => (shown = true), AFTER_MS);
    return () => {
      clearTimeout(timer);
      shown = false;
    };
  });
</script>

<!-- The empty region is there first: screen readers announce what appears in it. -->
<span class="line" role="status">{shown ? t('settings-still-working') : ''}</span>

<style>
  .line {
    display: flex;
    align-items: center;
    min-height: 2lh;
    font: var(--type-body-sm);
    color: var(--ink-subtle);
  }
</style>
