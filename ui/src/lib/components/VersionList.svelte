<!-- The files of a mod that change the same things (board Versions): a choice of one, and behind the link "Turn on
     several at once" a list of ticks in the order the game uses them, the top one first. In the choice after an install
     (D4) and in the mod's details. -->
<script lang="ts" module>
  export interface Version {
    id: string;
    name: string;
    size: string;
    /** Shown on hover, e.g. the path in the archive. */
    note?: string | undefined;
  }
</script>

<script lang="ts">
  import ArrowDown from '@lucide/svelte/icons/arrow-down';
  import ArrowUp from '@lucide/svelte/icons/arrow-up';
  import Check from '@lucide/svelte/icons/check';
  import { t } from '../../i18n';
  import Button from './Button.svelte';
  import { tooltip } from './tooltip';

  interface Props {
    files: Version[];
    /** What is on; the first one shows where they overlap. */
    on: string[];
    /** Several may be on; they are as soon as `on` has more than one. */
    several?: boolean;
    /** The link between one and several. */
    link?: boolean;
    /** Says under the ticks which of them shows. */
    explain?: boolean;
    /** The new `on`. The list shows what it is given: a change that fails leaves it as it was. */
    onchange: (on: string[]) => void | Promise<void>;
  }

  let { files, on, several = $bindable(false), link = true, explain = false, onchange }: Props = $props();

  const uid = $props.id();
  let list: HTMLElement | undefined = $state();
  let live = $state('');

  $effect.pre(() => {
    if (on.length > 1) {
      several = true;
    }
  });

  const rows = $derived.by(() => {
    if (!several) {
      return files;
    }
    const ticked = on.flatMap((id) => files.find((f) => f.id === id) ?? []);
    return [...ticked, ...files.filter((f) => !on.includes(f.id))];
  });

  // A row that moves takes the focus off its button for a moment; it comes back.
  let held: HTMLElement | null = null;
  $effect.pre(() => {
    void rows;
    const focused = document.activeElement;
    held = focused instanceof HTMLElement && list?.contains(focused) ? focused : null;
  });
  $effect(() => {
    void rows;
    if (held?.isConnected && document.activeElement !== held) {
      held.focus({ preventScroll: true });
    }
  });

  async function change(next: string[]): Promise<void> {
    await onchange(next);
    several ||= on.length > 1;
    for (const input of list?.querySelectorAll('input') ?? []) {
      input.checked = several ? on.includes(input.value) : on[0] === input.value;
    }
  }

  function tick(id: string): void {
    void change(on.includes(id) ? on.filter((f) => f !== id) : [...on, id]);
  }

  function move(file: Version, by: 1 | -1): void {
    const next = on.filter((f) => f !== file.id);
    const at = on.indexOf(file.id) + by;
    next.splice(at, 0, file.id);
    live = t('library-live-moved', { name: file.name, position: at + 1, total: on.length });
    void change(next);
  }

  function keepOne(): void {
    several = false;
    if (on.length > 1) {
      void change(on.slice(0, 1));
    }
  }
</script>

<div class="versions">
  <div class="box" role={several ? 'group' : 'radiogroup'} aria-label={t('library-variants')} bind:this={list}>
    {#each rows as file (file.id)}
      {@const place = on.indexOf(file.id)}
      <div class="row">
        <label class="pick">
          {#if several}
            <input class="dl-check__input" type="checkbox" value={file.id} checked={place >= 0} onchange={() => tick(file.id)} />
            <span class="dl-check__box mark"><Check class="dl-icon dl-check__tick" /></span>
          {:else}
            <input
              class="dl-variant__radio"
              type="radio"
              name={`${uid}-one`}
              value={file.id}
              checked={place === 0}
              onchange={() => void change([file.id])}
            />
            <span class="dl-variant__dot mark"></span>
          {/if}
          <span class="stack">
            <span class={['name', several && place < 0 && 'is-off']} {@attach tooltip({ text: file.note ?? '' })}>{file.name}</span>
            <span class="size">{file.size}</span>
          </span>
        </label>
        {#if several && place >= 0}
          <span class="order" role="group" aria-label={file.name}>
            <Button
              variant="ghost"
              size="sm"
              iconOnly
              icon={ArrowUp}
              label={t('library-move-up')}
              title={t('library-move-up')}
              unavailable={place === 0}
              onclick={() => move(file, -1)}
            />
            <Button
              variant="ghost"
              size="sm"
              iconOnly
              icon={ArrowDown}
              label={t('library-move-down')}
              title={t('library-move-down')}
              unavailable={place === on.length - 1}
              onclick={() => move(file, 1)}
            />
          </span>
        {/if}
      </div>
    {/each}
  </div>
  {#if explain && several}<p class="note">{t('versions-note')}</p>{/if}
  {#if link}
    <button type="button" class="dl-link link" onclick={() => (several ? keepOne() : (several = true))}
      >{t(several ? 'versions-one' : 'versions-several')}</button
    >
  {/if}
  <span class="dl-visually-hidden" aria-live="polite">{live}</span>
</div>

<style>
  /* From Versions.dc.html. */
  .versions {
    position: relative;
    display: grid;
    container-type: inline-size;
    grid-template-columns: minmax(0, 1fr);
    gap: 12px;
  }

  .box {
    display: grid;
    overflow: clip;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: 8px;
  }

  .row {
    display: flex;
    gap: 12px;
    align-items: center;
    min-height: 48px;
    box-sizing: border-box;
    padding-right: 12px;
  }

  .row + .row {
    border-top: 1px solid var(--line);
  }

  .row:hover {
    background: var(--surface-hover);
  }

  .pick {
    position: relative;
    display: flex;
    flex: 1 1 0;
    gap: 12px;
    align-items: center;
    align-self: stretch;
    min-width: 0;
    padding: 6px 0 6px 12px;
    cursor: pointer;
  }

  /* In the middle of the room a switch takes, so the names stand under those of the parts. */
  .mark {
    flex: none;
    width: 18px;
    height: 18px;
    box-sizing: border-box;
    margin: 0 9px;
  }

  .stack {
    display: grid;
    flex: 1 1 0;
    min-width: 0;
  }

  .name {
    overflow: hidden;
    font: var(--type-body-strong);
    color: var(--ink);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .name.is-off {
    color: var(--ink-muted);
  }

  .size {
    font: var(--type-body-sm);
    color: var(--ink-subtle);
  }

  .order {
    display: flex;
    flex: none;
    gap: 12px;
  }

  /* The details in a small window: the room goes to the names. */
  @container (max-width: 340px) {
    .order {
      gap: 0;
    }
  }

  .note {
    margin: 0;
    font: var(--type-body-sm);
    color: var(--ink-subtle);
  }

  .link {
    justify-self: start;
    padding: 0;
    font: var(--type-body);
    text-align: start;
    background: none;
    border: 0;
  }
</style>
