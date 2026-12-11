<!-- Delete a profile (board ProfilesDelete). An applied one: its mods leave the game folder, they stay in the
     library. One that is not applied: nothing in the game changes, and Undo brings it back for a few seconds.
     Another profile becomes selected; "Export first" keeps a copy. -->
<script lang="ts">
  import Text from '../../lib/components/Text.svelte';
  import FileOutput from '@lucide/svelte/icons/file-output';
  import Trash from '@lucide/svelte/icons/trash';
  import Button from '../../lib/components/Button.svelte';
  import Dialog from '../../lib/components/Dialog.svelte';
  import type { ProfileOverview } from '../../lib/api';
  import { t } from '../../i18n';

  interface Props {
    profile: ProfileOverview;
    root: string | null;
    /** The profile selected afterwards, when this one is the selected one. */
    next: string | null;
    onexport: () => void;
    ondelete: () => void;
    oncancel: () => void;
  }

  const { profile, root, next, onexport, ondelete, oncancel }: Props = $props();
</script>

<Dialog title={t('profiles-delete-title', { name: profile.name })} kind="danger" icon={Trash} {oncancel}>
  {#if !profile.applied}
    <p>{t('profiles-delete-not-applied', { name: profile.name })}</p>
  {:else if profile.mods > 0}
    <p><Text value={t('profiles-delete-applied', { name: profile.name, count: profile.mods })} /></p>
    {#if root}<div class="dl-url">{`${root}\\game\\citadel\\addons`}</div>{/if}
  {:else}
    <p>{t('profiles-delete-applied-empty', { name: profile.name })}</p>
  {/if}
  {#if profile.applied}<p><Text value={t('profiles-delete-stay')} /></p>{/if}
  {#if next}<p class="next">{t('profiles-delete-next', { name: next })}</p>{/if}
  <p>{profile.applied ? t('profiles-delete-undoable') : t('profiles-delete-undo-soon')}</p>
  {#snippet footerStart()}
    <Button variant="ghost" icon={FileOutput} label={t('profiles-export-first')} onclick={onexport} />
  {/snippet}
  {#snippet footer()}
    <Button label={t('profiles-cancel')} data-autofocus="" onclick={oncancel} />
    <Button variant="danger" icon={Trash} label={t('profiles-delete-profile')} onclick={ondelete} />
  {/snippet}
</Dialog>

<style>
  .next {
    color: var(--ink);
  }
</style>
