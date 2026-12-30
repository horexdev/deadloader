<!-- ModThumb: the small picture of an installed mod in a list (`.dl-row__thumb`, 64 × 36), or
     `large` (96 × 54) where the mod is shown on its own. A mod without one, or whose
     picture can't be loaded, gets a quiet box of the same size, so the rows keep their shape. -->
<script lang="ts">
  import HardDrive from '@lucide/svelte/icons/hard-drive';
  import Package from '@lucide/svelte/icons/package';

  interface Props {
    /** The picture's address (`imageUrl`); null: the mod has none; undefined: not known yet. */
    src: string | null | undefined;
    /** Added from the PC, not from GameBanana. */
    local?: boolean;
    large?: boolean;
  }

  const { src, local = false, large = false }: Props = $props();

  let failed: string | null = $state(null);
</script>

{#if src && src !== failed}
  <img
    class={['dl-row__thumb picture', large && 'is-large']}
    {src}
    alt=""
    loading="lazy"
    decoding="async"
    onerror={(event) => (failed = event.currentTarget.getAttribute('src'))}
  />
{:else}
  <span class={['dl-row__thumb none', large && 'is-large']} aria-hidden="true">
    {#if src !== undefined}{#if local}<HardDrive class="dl-icon" />{:else}<Package class="dl-icon" />{/if}{/if}
  </span>
{/if}

<style>
  .is-large {
    width: 96px;
    height: 54px;
  }

  .picture {
    object-position: 50% 30%;
  }

  .none {
    display: grid;
    place-items: center;
    color: var(--ink-subtle);
  }
</style>
