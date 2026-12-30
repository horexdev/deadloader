<!-- D4, what to turn on (board Versions): the archive held files that change the same things, so one of each group is
     turned on, or several in the order the user gives. Names come from the folders inside the archive; GameBanana's
     file description is shown when the mod page is at hand. -->
<script lang="ts">
  import { onMount } from 'svelte';
  import Button from '../../lib/components/Button.svelte';
  import Dialog from '../../lib/components/Dialog.svelte';
  import VersionList from '../../lib/components/VersionList.svelte';
  import { catalog, type ModView } from '../../lib/api';
  import type { PendingChoice } from '../../lib/app.svelte';
  import { formatList, formatSize, t } from '../../i18n';
  import { variantName } from './variants';

  interface Props {
    choice: PendingChoice;
    /** The library mod the download went into. */
    mod: ModView | undefined;
    /** The files to turn on, the winning one of each group first, and their names in one line. */
    onpick: (files: string[], names: string) => void;
    oncancel: () => void;
  }

  const { choice, mod, onpick, oncancel }: Props = $props();

  const groups = $derived(
    choice.choices.map((group) =>
      group.map((id) => {
        const file = mod?.files.find((f) => f.id === id);
        const path = file?.inner_path ?? id;
        return { id, name: variantName(path), size: formatSize(file?.len ?? 0), note: path };
      }),
    ),
  );
  const count = $derived(choice.choices.reduce((n, g) => n + g.length, 0));
  let several = $state(false);
  // svelte-ignore state_referenced_locally
  let picked: string[][] = $state(choice.choices.map((group) => group.slice(0, 1)));
  const chosen = $derived(picked.flat());
  let description: string | null = $state(null);

  onMount(() => {
    const source = choice.source;
    if (!source) {
      return;
    }
    catalog
      .details(source.section, source.modId, null)
      .then((page) => {
        const file = [...page.files, ...page.archived_files].find((f) => f.id === source.fileId);
        description = file?.description?.trim() || null;
      })
      .catch(() => undefined);
  });

  /** Back to one of each group, which always has one: the top one, or the first when nothing was ticked. */
  function setSeveral(next: boolean) {
    several = next;
    if (!next) {
      picked = choice.choices.map((group, g) => [picked[g]?.[0] ?? group[0] ?? '']);
    }
  }

  function turnOn() {
    const names = chosen.flatMap((id) => groups.flat().find((f) => f.id === id)?.name ?? []);
    onpick(chosen, formatList(names));
  }
</script>

<Dialog title={t(several ? 'versions-title-several' : 'versions-title-one')} {oncancel}>
  <p>{several ? t('versions-lead-several', { name: choice.name }) : t('versions-lead-one', { count, name: choice.name })}</p>
  {#if description}
    <figure class="description">
      <figcaption>{t('downloads-d4-description')}</figcaption>
      <blockquote>{description}</blockquote>
    </figure>
  {/if}
  {#each groups as files, g (g)}
    <!-- One link under the last list switches them all. -->
    <VersionList
      {files}
      on={picked[g] ?? []}
      bind:several={() => several, setSeveral}
      link={g === groups.length - 1}
      onchange={(next) => {
        picked[g] = next;
      }}
    />
  {/each}
  {#snippet footer()}
    <Button variant="ghost" label={t('library-later')} onclick={oncancel} />
    <Button
      variant="primary"
      label={several && chosen.length > 0 ? t('versions-turn-on-files', { count: chosen.length }) : t('versions-turn-on')}
      unavailable={chosen.length === 0}
      data-autofocus=""
      onclick={turnOn}
    />
  {/snippet}
</Dialog>

<style>
  .description {
    display: grid;
    gap: 4px;
    margin: 0;
    padding: 8px 12px;
    background: var(--surface-sunken);
    border: 1px solid var(--line);
    border-radius: 6px;
  }

  .description figcaption {
    font: var(--type-caption-strong);
    color: var(--ink-subtle);
  }

  .description blockquote {
    margin: 0;
    font: var(--type-body-sm);
    color: var(--ink);
  }
</style>
