<!-- Mod details: whether the mod is on and in which place, its files (which variant, which parts), its version with the
     older ones kept (22/137/170), what it overlaps with, a local mod's name and GameBanana link (F10), delete (D6) and
     the library folder. -->
<script lang="ts">
  import CircleArrowUp from '@lucide/svelte/icons/circle-arrow-up';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import Link from '@lucide/svelte/icons/link';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import Undo2 from '@lucide/svelte/icons/undo-2';
  import X from '@lucide/svelte/icons/x';
  import type { LinkFailure, ModView } from '../../lib/api';
  import { Banner, Button, ModThumb, panel, TextInput, Toggle, tooltip, VersionList } from '../../lib/components';
  import { formatSize, t } from '../../i18n';
  import {
    cameraRepair,
    file as fileOf,
    fileLabel,
    isLocal,
    oldCamera,
    parts,
    updateOf,
    variantGroups,
    versionText,
    type Context,
  } from './model';
  import { joined, origin } from './text';

  interface Props {
    mod: ModView;
    /** Its place among the mods that are on. */
    place: number;
    /** The address of its saved picture; null: none; undefined: not known yet. */
    picture?: string | null | undefined;
    ctx: Context;
    /** Names of the other mods, by id. */
    names: (id: string) => string;
    toggleDisabled?: boolean;
    ontoggle: (enabled: boolean) => void;
    onvariant: (file: string) => void;
    /** Of a group of variants exactly these are on, the first one on top. */
    onvariants: (files: string[]) => Promise<void>;
    /** Switches one file of the mod on or off. */
    onpart: (file: string, on: boolean) => Promise<void>;
    onclose: () => void;
    /** Where the focus goes when the panel closes. */
    back: () => HTMLElement | null | undefined;
    ondelete: (files: string[] | null) => void;
    onfolder: () => void;
    onmodpage: () => void;
    onoverlaps: () => void;
    onrename: (name: string) => Promise<void>;
    /** F10: resolves to the number of archives matched, or a problem with the address. */
    onlink: (url: string) => Promise<LinkFailure | { matched: number; total: number }>;
    /** D5, when there is an update. */
    onupdate: () => void;
    /** ADR 0010: make a repaired copy of the file with the old camera; resolves when it is done or has failed. */
    oncamerarepair: (file: string) => Promise<void>;
    /** ADR 0010: go back from the repaired copy to the original file. */
    oncameraundo: (file: string) => Promise<void>;
  }

  const {
    mod,
    place,
    picture,
    ctx,
    names,
    toggleDisabled = false,
    ontoggle,
    onvariant,
    onvariants,
    onpart,
    onclose,
    back,
    ondelete,
    onfolder,
    onmodpage,
    onoverlaps,
    onrename,
    onlink,
    onupdate,
    oncamerarepair,
    oncameraundo,
  }: Props = $props();

  const uid = $props.id();
  const attach = panel({ onclose: () => onclose(), back: () => back() });

  const local = $derived(isLocal(mod));
  const split = $derived(parts(mod));
  const active = $derived(new Set([...split.main, ...split.addOns.filter(([, on]) => on).map(([f]) => f)]));
  /** Files kept as older versions: replaced by an update (137). */
  const older = $derived(mod.files.filter((f) => f.newer_in_library !== null && !active.has(f.id)));
  /** The active file is an older version and a newer one is in the library (170). */
  const newer = $derived(
    mod.files.find((f) => active.has(f.id) && f.newer_in_library !== null)?.newer_in_library ?? null,
  );
  /** The file in use with the old camera, and the one in use that is a repaired copy (ADR 0010). */
  const camera = $derived(oldCamera(mod));
  const repaired = $derived(cameraRepair(mod));
  let cameraBusy = $state(false);

  async function cameraAction(act: () => Promise<void>): Promise<void> {
    cameraBusy = true;
    await act();
    cameraBusy = false;
  }

  /** The parts that work together, each with its switch; a mod of one file has the mod's own. */
  const several = $derived(mod.add_ons.length + mod.variant_groups.length > 1);
  const groupsOn = $derived(mod.variant_groups.filter((g) => g.active.length > 0));
  /** Several variants of one group are on: they overlap, and the higher one shows. */
  const layered = $derived(groupsOn.some((g) => g.active.length > 1));
  const together = $derived(!layered && mod.add_ons.filter(([, on]) => on).length + groupsOn.length > 1);

  /** Whether there is a choice beside the older versions of one file, which make no sense together. */
  function choosable(files: string[]): boolean {
    return files.filter((id) => fileOf(mod, id)?.newer_in_library === null).length > 1;
  }

  const status = $derived(updateOf(mod.id, ctx.updates));
  const version = $derived.by(() => {
    const main = split.main[0];
    const own = versionText(main === undefined ? null : fileOf(mod, main)?.version) ?? t('library-no-version');
    return status?.kind === 'up_to_date' && !newer ? t('library-up-to-date', { version: own }) : own;
  });
  const overlaps = $derived(
    ctx.conflicts
      .filter((c) => c.winner_mod === mod.id || c.loser_mod === mod.id)
      .map((c) => {
        const covers = c.winner_mod === mod.id;
        return { covers, other: covers ? c.loser_mod : c.winner_mod, count: c.paths.length };
      })
      .sort((a, b) => Number(a.covers) - Number(b.covers)),
  );

  // svelte-ignore state_referenced_locally
  let name = $state(mod.name);
  let url = $state('');
  let linkError: string | undefined = $state();
  let linkNote: string | undefined = $state();
  let linking = $state(false);

  async function link(): Promise<void> {
    linking = true;
    linkError = undefined;
    linkNote = undefined;
    const result = await onlink(url.trim());
    linking = false;
    if ('matched' in result) {
      linkNote = t('library-link-done', { matched: result.matched, total: result.total });
    } else if ('kind' in result && result.kind === 'not_a_page') {
      linkError = t('library-link-not-a-page');
    } else if ('kind' in result && result.kind === 'removed') {
      linkError = t('library-link-removed');
    } else {
      linkError = t('library-link-failed');
    }
  }
</script>

<aside class="panel dl-split__panel" tabindex="-1" aria-labelledby={`${uid}-name`} {@attach attach}>
  <div class="head">
    <ModThumb src={picture} {local} large />
    <div class="title">
      <h2 id={`${uid}-name`}>{mod.name}</h2>
      <span class="caption">{local ? origin(mod) : joined([origin(mod), t('library-gamebanana')])}</span>
    </div>
    <Button variant="ghost" iconOnly icon={X} label={t('library-close-details')} onclick={onclose} />
  </div>
  <div class="row">
    <Toggle
      checked={mod.enabled}
      ariaLabel={t('library-toggle', { name: mod.name })}
      disabled={toggleDisabled}
      title={toggleDisabled ? t('library-toggle-missing') : undefined}
      onchange={ontoggle}
    />
    <span class="state">
      {#if mod.enabled}{t('library-is-on')}<span class="place">{t('library-place', { place })}</span>{:else}{t('library-is-off')}{/if}
    </span>
    {#if !local}
      <button type="button" class="dl-link link" onclick={onmodpage}>{t('library-open-mod-page')}</button>
    {/if}
  </div>
  <div class="body">
    {#if camera}
      <section class="section" aria-label={t('library-camera')}>
        <Banner kind="warning" title={t('library-camera-old-title')} text={t('library-camera-old-text')}>
          {#snippet actions()}
            <Button
              size="sm"
              variant="primary"
              label={t('library-camera-repair')}
              busy={cameraBusy}
              onclick={() => void cameraAction(() => oncamerarepair(camera.id))}
            />
          {/snippet}
        </Banner>
        <span class="caption">{t('library-camera-old-hint', { size: formatSize(camera.len) })}</span>
      </section>
    {:else if repaired}
      <section class="section" aria-label={t('library-camera')}>
        <Banner kind="success" title={t('library-camera-repaired-title')} text={t('library-camera-repaired-text')}>
          {#snippet actions()}
            <Button
              size="sm"
              icon={Undo2}
              label={t('library-camera-use-original')}
              busy={cameraBusy}
              onclick={() => void cameraAction(() => oncameraundo(repaired.id))}
            />
          {/snippet}
        </Banner>
      </section>
    {/if}

    <section class="section">
      <h3>{t('library-files')}</h3>
      {#each variantGroups(mod) as group, g (g)}
        <VersionList
          files={group.files.map((id) => ({
            id,
            name: fileLabel(mod, id),
            size: formatSize(fileOf(mod, id)?.len ?? 0),
            note: t('library-from', { archive: fileOf(mod, id)?.archive_name ?? '' }),
          }))}
          on={group.active}
          explain
          link={choosable(group.files) || group.active.length > 1}
          onchange={(files) => (files.length > 0 ? onvariants(files) : onpart(group.active[0] ?? '', false))}
        />
      {/each}
      {#if mod.add_ons.length > 0}
        <div class="box">
          {#each mod.add_ons as [id, on] (id)}
            {@const name = fileLabel(mod, id)}
            <div class="file">
              {#if several}
                <Toggle
                  checked={on}
                  ariaLabel={t('library-toggle', { name })}
                  disabled={toggleDisabled}
                  title={toggleDisabled ? t('library-toggle-missing') : undefined}
                  onchange={(next) => void onpart(id, next)}
                />
              {/if}
              <div class="stack">
                <span class={['name', !on && several && 'is-off']} {@attach tooltip({ text: t('library-from', { archive: fileOf(mod, id)?.archive_name ?? '' }) })}
                  >{name}</span
                >
                <span class="caption">{formatSize(fileOf(mod, id)?.len ?? 0)}</span>
              </div>
              {#if several}
                <Button
                  variant="ghost"
                  size="sm"
                  iconOnly
                  icon={Trash2}
                  label={t('library-delete-file')}
                  title={t('library-delete-file')}
                  aria-haspopup="dialog"
                  onclick={() => ondelete([id])}
                />
              {/if}
            </div>
          {/each}
        </div>
      {/if}
      {#if together}<p class="caption">{t('library-files-together')}</p>{/if}
      <p class="caption">
        {mod.in_game
          ? mod.in_game.copied
            ? t('library-copied', { size: formatSize(mod.in_game.bytes) })
            : t('library-linked')
          : t('library-not-in-game')}
      </p>
    </section>

    <section class="section">
      <h3>{t('library-version')}</h3>
      <div>{version}</div>
      {#if status?.kind === 'update_available'}
        <div class="actions">
          <span class="caption">{t('library-update-on-gb')}</span>
          <Button size="sm" icon={CircleArrowUp} label={t('library-update')} aria-haspopup="dialog" onclick={onupdate} />
        </div>
      {/if}
      {#if newer}
        <div class="actions">
          <span class="caption">{t('library-newer-in-library')}</span>
          <Button size="sm" label={t('library-switch-to')} onclick={() => onvariant(newer)} />
        </div>
      {/if}
      {#if older.length > 0}
        <div class="actions">
          <span class="caption"
            >{t('library-older', { count: older.length, size: formatSize(older.reduce((sum, f) => sum + f.len, 0)) })}</span
          >
          <Button size="sm" label={t('library-delete-old')} aria-haspopup="dialog" onclick={() => ondelete(older.map((f) => f.id))} />
        </div>
      {/if}
    </section>

    <!-- What a mod that is off would overlap with isn't known. -->
    {#if mod.enabled}
      <section class="section">
        <h3>{t('library-others')}</h3>
        {#each overlaps as o (o.other)}
          <div class="overlap">
            {t(o.covers ? 'library-covers' : 'library-covered', { name: names(o.other) })}
            <span class="caption">{t('library-files-count', { count: o.count })}</span>
          </div>
        {:else}
          <div>{t('library-no-overlaps')}</div>
        {/each}
        {#if overlaps.length > 0}
          <span class="fit"><Button size="sm" label={t('library-show-overlaps')} data-opens="overlaps" onclick={onoverlaps} /></span>
        {/if}
      </section>
    {/if}

    {#if local}
      <section class="section">
        <h3>{t('library-local-mod')}</h3>
        <TextInput label={t('library-name')} bind:value={name} />
        <div class="actions">
          <Button
            size="sm"
            label={t('library-rename')}
            unavailable={name.trim() === '' || name.trim() === mod.name}
            onclick={() => void onrename(name.trim())}
          />
        </div>
        <TextInput
          label={t('library-link-label')}
          hint={linkNote ?? t('library-link-hint')}
          error={linkError}
          mono
          busy={linking}
          placeholder="https://gamebanana.com/mods/…"
          bind:value={url}
        />
        <div class="actions">
          <Button size="sm" icon={Link} label={t('library-link')} busy={linking} unavailable={url.trim() === ''} onclick={() => void link()} />
        </div>
        {#if mod.source.kind === 'local' && mod.source.imported_from}
          <span class="caption">{t('library-imported-from')} <span class="dl-mono">{mod.source.imported_from}</span></span>
        {/if}
      </section>
    {/if}
  </div>
  <div class="foot">
    <Button icon={Trash2} label={t('library-delete-mod')} aria-haspopup="dialog" onclick={() => ondelete(null)} />
    <Button variant="ghost" icon={FolderOpen} label={t('library-open-folder')} onclick={onfolder} />
  </div>
</aside>

<style>
  .panel {
    display: flex;
    flex: none;
    flex-direction: column;
    width: 400px;
    box-sizing: border-box;
    overflow: hidden;
    background: var(--bg-app);
    border-left: 1px solid var(--line);
  }

  .panel:focus {
    outline: none;
  }

  .panel:focus-visible {
    outline: 2px solid var(--focus);
    outline-offset: -2px;
  }

  @media (max-width: 1099px) {
    .panel {
      width: 360px;
    }
  }

  /* No room for the list next to it: over the list. */
  @media (max-width: 899px) {
    .panel {
      position: absolute;
      top: 0;
      right: 0;
      bottom: 0;
      z-index: 40;
      box-shadow: var(--shadow-3);
    }
  }

  .head {
    display: flex;
    flex: none;
    gap: 12px;
    align-items: flex-start;
    padding: 16px 12px 12px 20px;
  }

  .title {
    flex: 1 1 0;
    min-width: 0;
  }

  h2 {
    margin: 0;
    font: 600 16px/22px var(--font-sans);
    color: var(--ink);
    overflow-wrap: anywhere;
  }

  h3 {
    margin: 0;
    font: var(--type-body-sm);
    font-weight: 600;
    color: var(--ink-muted);
  }

  .row {
    display: flex;
    flex: none;
    flex-wrap: wrap;
    gap: 4px 12px;
    align-items: center;
    padding: 0 20px 16px;
    border-bottom: 1px solid var(--line);
  }

  .state {
    flex: 1 1 auto;
  }

  .place {
    color: var(--ink-subtle);
  }

  .link {
    flex: none;
    padding: 0;
    font: var(--type-body);
    color: var(--ink-muted);
    text-decoration: underline;
    cursor: pointer;
    background: none;
    border: 0;
  }

  .link:hover {
    color: var(--ink);
  }

  .body {
    display: flex;
    flex: 1 1 auto;
    flex-direction: column;
    gap: 20px;
    min-height: 0;
    padding: 16px 20px;
    overflow: auto;
  }

  /* The body scrolls; nothing in it gives up height for that. */
  .body > :global(*) {
    flex: none;
  }

  .section {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 4px;
  }

  .section > h3:has(+ .box, + :global(.versions)) {
    margin-bottom: 4px;
  }

  .section > :global(.versions) {
    margin-bottom: 8px;
  }

  .caption {
    margin: 0;
    font: var(--type-body-sm);
    color: var(--ink-subtle);
  }

  .box {
    display: grid;
    margin-bottom: 4px;
    overflow: clip;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: 8px;
  }

  .box > :global(:first-child) {
    border-top: 0;
  }

  .file {
    display: flex;
    gap: 12px;
    align-items: center;
    min-height: 48px;
    box-sizing: border-box;
    padding: 6px 12px;
    border-top: 1px solid var(--line);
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

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 12px;
    align-items: center;
    padding: 4px 0;
  }

  .overlap {
    overflow-wrap: anywhere;
  }

  .fit {
    width: fit-content;
    padding-top: 4px;
  }

  .foot {
    display: flex;
    flex: none;
    flex-wrap: wrap;
    gap: 8px;
    justify-content: space-between;
    padding: 12px 20px;
    border-top: 1px solid var(--line);
  }
</style>
