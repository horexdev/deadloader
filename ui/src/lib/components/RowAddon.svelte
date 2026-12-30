<!-- One add-on (or the main files) of a library mod (design: LibraryRow.md, `.dl-addon`): enabled, disabled and
     reordered together with its mod, unless it is switched off by itself; shows the installed file, where it came from
     and its size or state. -->
<script lang="ts">
  import X from '@lucide/svelte/icons/x';
  import Button from './Button.svelte';
  import Toggle from './Toggle.svelte';
  import type { IconComponent } from './types';

  interface Props {
    icon: IconComponent;
    name: string;
    /** "· pak_x.vpk · from x.zip" (mono). */
    file: string;
    /** Size, or "On with the mod". */
    state: string;
    /** Whether the file is used with the mod; shows a switch when set, together with `toggleLabel`. */
    on?: boolean;
    /** Accessible name of the switch. */
    toggleLabel?: string;
    toggleDisabled?: boolean;
    ontoggle?: (on: boolean) => void;
    /** Shows the remove button when set. */
    removeLabel?: string;
    onremove?: () => void;
  }

  const {
    icon: Icon,
    name,
    file,
    state,
    on,
    toggleLabel,
    toggleDisabled = false,
    ontoggle,
    removeLabel,
    onremove,
  }: Props = $props();
</script>

<div class="dl-addon">
  <Icon class="dl-icon" />
  <span>{name} <span class="dl-addon__file">{file}</span></span>
  <span class="dl-addon__state">{state}</span>
  <span class="controls">
    {#if on !== undefined}
      <Toggle checked={on} ariaLabel={toggleLabel} disabled={toggleDisabled} onchange={ontoggle} />
    {/if}
    {#if removeLabel}
      <Button variant="ghost" size="sm" iconOnly icon={X} label={removeLabel} title={removeLabel} onclick={onremove} />
    {/if}
  </span>
</div>

<style>
  .controls {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
</style>
