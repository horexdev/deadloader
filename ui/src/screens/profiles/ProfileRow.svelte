<!-- One profile (board Profiles): its name and whether it is in the game, its first mods as pictures and how many there
     are, Select (or "Selected"), and the menu. Every row has the same height and the same columns, so nothing moves when
     another one is selected. Renaming happens in place. -->
<script lang="ts">
  import CopyPlus from '@lucide/svelte/icons/copy-plus';
  import FileOutput from '@lucide/svelte/icons/file-output';
  import FolderCog from '@lucide/svelte/icons/folder-cog';
  import Pencil from '@lucide/svelte/icons/pencil';
  import Trash from '@lucide/svelte/icons/trash';
  import { tick } from 'svelte';
  import Button from '../../lib/components/Button.svelte';
  import FieldError from '../../lib/components/FieldError.svelte';
  import ModThumb from '../../lib/components/ModThumb.svelte';
  import RowMenu, { type RowMenuItem } from '../../lib/components/RowMenu.svelte';
  import { tooltip } from '../../lib/components/tooltip';
  import { imageUrl, type ImageId, type ProfileOverview } from '../../lib/api';
  import { formatDate, formatTime, language, t } from '../../i18n';
  import { PICTURES, capitalize, modList, rootOf, since, stateOf } from './profiles';

  interface Props {
    profile: ProfileOverview;
    selected: boolean;
    /** Whether changes of the selected profile wait to go into the game; null for the other profiles. */
    waits: boolean | null;
    /** The game folders deadloader knows. */
    installations: readonly string[];
    /** The pictures of the mods by id; null until the core has answered. */
    pictures: Record<string, ImageId> | null;
    now: number;
    /** The last profile can't be deleted. */
    deletable: boolean;
    /** Rename in place: the field's value and its problem. */
    renaming: { value: string; error: string | null } | null;
    onselect: () => void;
    onrename: () => void;
    onrenameinput: (value: string) => void;
    onrenamesave: () => void;
    onrenamecancel: () => void;
    onduplicate: () => void;
    onexport: () => void;
    oninstallation: () => void;
    ondelete: () => void;
  }

  const {
    profile,
    selected,
    waits,
    installations,
    pictures,
    now,
    deletable,
    renaming,
    onselect,
    onrename,
    onrenameinput,
    onrenamesave,
    onrenamecancel,
    onduplicate,
    onexport,
    oninstallation,
    ondelete,
  }: Props = $props();

  const uid = $props.id();
  let field: HTMLInputElement | undefined = $state();

  const game = $derived(stateOf(profile, waits, installations));
  const line = $derived.by(() => {
    const id = `profiles-state-${game.kind}${game.drive ? '-on' : ''}`;
    const at = profile.last_applied_unix_ms ?? now;
    const when = since(at, now, language()) ?? t('profiles-just-now');
    // In some languages the line starts with the time ("3 gün önce oyundaydı").
    return capitalize(t(id, { drive: game.drive ?? '', when }));
  });
  /** The whole path matters only when there is a choice. */
  const folder = $derived(installations.length > 1 ? rootOf(profile, installations) : null);
  const appliedAt = $derived.by(() => {
    const at = profile.last_applied_unix_ms;
    return at === null ? null : t('profiles-applied-at', { when: `${formatDate(at)}, ${formatTime(at)}` });
  });
  const names = $derived(modList(profile.mod_names));
  const shown = $derived(profile.mod_ids.slice(0, PICTURES));

  const actions: RowMenuItem[] = $derived([
    { label: t('profiles-rename'), icon: Pencil, onchoose: onrename },
    { label: t('profiles-duplicate'), icon: CopyPlus, onchoose: onduplicate },
    { label: t('profiles-export'), icon: FileOutput, onchoose: onexport },
    { label: t('profiles-change-installation'), icon: FolderCog, onchoose: oninstallation },
    {
      label: t('profiles-delete-confirm'),
      icon: Trash,
      danger: true,
      unavailable: deletable ? undefined : t('profiles-delete-last'),
      onchoose: ondelete,
    },
  ]);

  function pictureOf(id: string): string | null | undefined {
    if (pictures === null) {
      return undefined;
    }
    const picture = pictures[id];
    return picture ? imageUrl(picture) : null;
  }

  $effect(() => {
    if (field) {
      const input = field;
      void tick().then(() => {
        input.focus();
        input.select();
      });
    }
  });

  function renameKeydown(event: KeyboardEvent) {
    if (event.key === 'Enter') {
      event.preventDefault();
      onrenamesave();
    } else if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      onrenamecancel();
    }
  }
</script>

<div class={['pf-row', selected && 'is-sel']} role="listitem" aria-current={selected ? 'true' : undefined}>
  {#if renaming}
    <div class="dl-field rename">
      <div class="rename-line">
        <div class="dl-input rename-input">
          <input
            bind:this={field}
            type="text"
            data-rename="true"
            value={renaming.value}
            aria-label={t('profiles-name-label')}
            aria-invalid={renaming.error ? 'true' : 'false'}
            aria-describedby={`${uid}-msg`}
            oninput={(event) => onrenameinput(event.currentTarget.value)}
            onkeydown={renameKeydown}
          />
        </div>
        <Button label={t('profiles-save')} onclick={onrenamesave} />
        <Button variant="ghost" label={t('profiles-cancel')} onclick={onrenamecancel} />
      </div>
      {#if renaming.error}
        <FieldError id={`${uid}-msg`} message={renaming.error} />
      {:else}
        <span class="dl-field__hint" id={`${uid}-msg`}>{t('profiles-rename-hint')}</span>
      {/if}
    </div>
  {:else}
    <div class="pf-main">
      <span class="pf-name" {@attach tooltip({ text: profile.name })}>{profile.name}</span>
      <span
        class={['pf-game', `is-${game.kind}`, waits && 'is-pending']}
        {@attach tooltip({ text: appliedAt ?? folder ?? '', sub: appliedAt ? (folder ?? undefined) : undefined })}>{line}</span
      >
    </div>
    <div class="pf-mods">
      {#if shown.length > 0}
        <!-- Focusable on purpose: the tooltip names the mods, also for the keyboard. -->
        <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
        <div class="pf-pictures" role="img" tabindex="0" aria-label={names} {@attach tooltip({ text: names })}>
          {#each shown as id (id)}<ModThumb src={pictureOf(id)} />{/each}
        </div>
      {/if}
      <span class="pf-count"
        >{profile.mods === 0 ? t('profiles-mod-count-none') : t('profiles-mod-count', { count: profile.mods })}</span
      >
    </div>
  {/if}
  <div class="pf-action">
    {#if selected}
      <span class="pf-selected" {@attach tooltip({ text: t('profiles-selected-title') })}>{t('profiles-selected')}</span>
    {:else if !renaming}
      <Button class="select" label={t('profiles-select')} aria-label={t('profiles-select-of', { name: profile.name })} onclick={onselect} />
    {/if}
  </div>
  <RowMenu label={t('profiles-more-of', { name: profile.name })} items={actions} />
</div>

<style>
  /* Board Profiles: flat rows on the columns of the list (Screen.svelte). */
  .pf-row {
    display: grid;
    grid-column: 1 / -1;
    grid-template-columns: subgrid;
    align-items: center;
    padding: 14px 8px 14px 12px;
    border-bottom: 1px solid var(--line);
  }

  .pf-row.is-sel {
    background: var(--surface-raised);
  }

  .pf-main {
    display: grid;
    min-width: 220px;
  }

  .pf-name,
  .pf-game {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    justify-self: start;
    max-width: 100%;
  }

  .pf-name {
    font: 600 16px/22px var(--font-sans);
    color: var(--ink);
  }

  .pf-game {
    font: var(--type-body-sm);
    color: var(--ink-subtle);
  }

  .pf-game.is-now {
    color: var(--active-text);
  }

  .pf-game.is-pending {
    color: var(--warning);
  }

  .pf-mods {
    container-type: inline-size;
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
  }

  .pf-pictures {
    flex: none;
    display: flex;
    gap: 6px;
    border-radius: var(--radius-xs);
  }

  /* In a narrow window the last pictures go, so that the count always has its place right after them. */
  @container (width < 440px) {
    .pf-pictures > :global(:nth-child(n + 5)) {
      display: none;
    }
  }

  @container (width < 370px) {
    .pf-pictures > :global(:nth-child(n + 4)) {
      display: none;
    }
  }

  @container (width < 300px) {
    .pf-pictures > :global(:nth-child(n + 3)) {
      display: none;
    }
  }

  .pf-pictures:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: 2px;
  }

  .pf-count {
    flex: none;
    color: var(--ink-muted);
    white-space: nowrap;
  }

  .pf-action {
    justify-self: end;
  }

  /* It takes the button's place, so the second click of a double click lands on it. */
  .pf-selected {
    user-select: none;
    font: var(--type-body-sm);
    color: var(--ink-subtle);
    white-space: nowrap;
  }

  .rename {
    grid-column: 1 / 3;
    max-width: 480px;
  }

  .rename-line {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .rename-input {
    flex: 1 1 200px;
    min-width: 0;
  }
</style>
