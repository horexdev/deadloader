<!-- The window: title bar, sidebar (expanded, rail, or the rail with the overlay, decisions 139/141), the current
     screen, D13 and the toasts. Screens live in src/screens/<route>/Screen.svelte and are found by their folder. -->
<script lang="ts">
  import { flushSync, untrack, type Snippet } from 'svelte';
  import Sidebar, { type SidebarMode, type SidebarRoute } from '../lib/components/Sidebar.svelte';
  import ToastStack from '../lib/components/ToastStack.svelte';
  import { api } from '../lib/api';
  import type { AppState } from '../lib/app.svelte';
  import { SIDEBAR_AUTO_COLLAPSE_PX } from '../lib/layout';
  import { DOUBLE_CLICK_MS, once } from '../lib/once';
  import type { Router } from '../lib/router.svelte';
  import { formatNumber, t } from '../i18n';
  import ErrorHost from './ErrorHost.svelte';
  import PlayConfirm from './PlayConfirm.svelte';
  import ProfileSwitcher from './ProfileSwitcher.svelte';
  import TitleBar from './TitleBar.svelte';
  import { sidebarNetwork } from './network';
  import { gameStatus, profileBlock } from './profile-block';
  import { regionSwitch } from './regions';

  interface Props {
    app: AppState;
    router: Router;
    children: Snippet;
  }

  const { app, router, children }: Props = $props();

  /** Below this sidebar height the rail moves its expand button into the head (design: Sidebar). */
  const COMPACT_RAIL_PX = 640;

  let width = $state(window.innerWidth);
  let height = $state(window.innerHeight);
  let overlayOpen = $state(false);
  /** The profile button the switcher is open from. */
  let switcher: HTMLElement | null = $state(null);
  /** When Apply in the sidebar was pressed last. */
  let appliedAt = -Infinity;
  const pressApply = once(() => app.apply());
  let content: HTMLElement | undefined = $state();
  let body: HTMLElement | undefined = $state();
  /** F6: between the sidebar (the overlay while it is open) and the screen (decision 224). */
  const switchRegion = regionSwitch(() => ({
    sidebar: body?.querySelector<HTMLElement>('.dl-sidebar--overlay') ?? body?.querySelector<HTMLElement>('.dl-sidebar'),
    content,
  }));
  /** While the content slides to its place after a collapse or expand: how far it starts from it (px). */
  let slideFrom: number | null = $state(null);

  const narrow = $derived(width < SIDEBAR_AUTO_COLLAPSE_PX);
  const collapsed = $derived(app.settings?.ui?.sidebar_collapsed === true);
  const mode: SidebarMode = $derived(narrow || collapsed ? 'rail' : 'expanded');

  // The overlay belongs to a narrow window; widening it closes the overlay for good.
  $effect(() => {
    if (!narrow) {
      overlayOpen = false;
    }
  });

  const labels = $derived({
    nav: t('nav-main'),
    catalog: t('nav-catalog'),
    library: t('nav-library'),
    profiles: t('nav-profiles'),
    downloads: t('nav-downloads'),
    activity: t('nav-activity'),
    settings: t('nav-settings'),
    collapse: t('sidebar-collapse'),
    collapseHint: t('sidebar-collapse-hint'),
    expand: t('sidebar-expand'),
    close: t('sidebar-close'),
    appName: 'deadloader',
    statusSeparator: t('status-separator'),
  });

  const library = $derived(app.library);
  const foot = $derived(
    profileBlock({ library, game: app.game, applying: app.applying || app.playing || app.progress !== null }),
  );
  const waits = $derived(foot.waiting !== undefined);
  /** S9 is on screen: it is part of the Library. */
  const pendingShown = $derived(app.pendingOpen && router.current === 'library');

  /** What a screen reader hears when the profile stops being what the game has: once, not for every further change. */
  let said = $state('');
  let waited = untrack(() => waits);
  $effect(() => {
    if (waits === waited) {
      return;
    }
    waited = waits;
    // The menu of profiles gives the focus back to the profile button, which says the same.
    said = untrack(() => (waits && !switcher ? foot.profile.label : ''));
  });

  const network = $derived(sidebarNetwork(app.network, app.running));

  const play = $derived.by(() => {
    const running = app.game?.running === true;
    const missing = !app.game?.root;
    const label = app.playing ? t('play-applying') : t('play');
    const title = app.playing ? label : running ? t('play-running') : missing ? t('play-missing') : label;
    return { label, title, busy: app.playing, unavailable: running || missing };
  });

  const downloads = $derived(
    app.downloads > 0
      ? { count: formatNumber(app.downloads), label: t('nav-downloads-count', { count: app.downloads }) }
      : undefined,
  );

  /** The screen has changed: the focus goes to its heading, or to the screen while it has none yet, so Tab goes on from
   *  its top. A screen that put the focus somewhere itself keeps it there, and so does an open dialog. */
  export function focusScreen(): void {
    const active = document.activeElement;
    if (!content || document.querySelector('[aria-modal="true"]') || (active !== content && content.contains(active))) {
      return;
    }
    const heading = content.querySelector<HTMLElement>('h1');
    if (heading) {
      heading.tabIndex = -1;
    }
    (heading ?? content).focus();
  }

  function navigate(route: SidebarRoute, event: MouseEvent): void {
    event.preventDefault();
    overlayOpen = false;
    router.go(route);
  }

  /** Applies `change` to the layout at once and slides the content from where it was: one layout, then only a
   *  transform (design: Motion). Under reduced motion the animation takes 0 ms. */
  function slideContent(change: () => void): void {
    const before = content?.getBoundingClientRect().left;
    change();
    flushSync();
    const after = content?.getBoundingClientRect().left;
    if (before === undefined || after === undefined || before === after) {
      return;
    }
    // A slide still running starts again from here: the attribute has to go for one style pass.
    slideFrom = null;
    flushSync();
    content?.getBoundingClientRect();
    slideFrom = before - after;
  }

  function slideEnded(event: AnimationEvent): void {
    if (event.target === event.currentTarget) {
      slideFrom = null;
    }
  }

  async function toggle(): Promise<void> {
    if (narrow) {
      overlayOpen = true;
      return;
    }
    // Wide windows remember the choice (139).
    const settings = app.settings;
    if (!settings) {
      return;
    }
    const next = { ...settings, ui: { ...settings.ui, sidebar_collapsed: !collapsed } };
    slideContent(() => {
      app.settings = next;
    });
    try {
      app.settings = await api.updateSettings(next);
    } catch (error) {
      app.settings = settings;
      app.fail(error);
    }
  }

  const common = $derived({
    current: router.current,
    labels,
    libraryMeta: library ? formatNumber(library.mods.length) : undefined,
    downloads,
    profile: foot.profile,
    waiting: foot.waiting && { ...foot.waiting, open: pendingShown },
    game: gameStatus(app.game),
    network,
    play,
    compact: height - 36 < COMPACT_RAIL_PX,
    onnavigate: navigate,
    onpending: () => {
      overlayOpen = false;
      app.pendingOpen = !pendingShown;
      if (app.pendingOpen && router.current !== 'library') {
        router.go('library');
      }
    },
    onapply: () => {
      appliedAt = performance.now();
      void pressApply();
    },
    onprofile: (event?: MouseEvent) => {
      // After a quick apply the profile stands where Apply was: the second half of a double click is not for it.
      if (performance.now() - appliedAt < DOUBLE_CLICK_MS) {
        return;
      }
      const anchor = event?.currentTarget instanceof HTMLElement ? event.currentTarget : null;
      switcher = switcher ? null : anchor;
    },
    onplay: () => void app.requestPlay(),
  });
</script>

<svelte:window bind:innerWidth={width} bind:innerHeight={height} onkeydown={switchRegion} />

<div class="window dl-root">
  <TitleBar />
  <div class="body" bind:this={body} data-sliding={slideFrom === null ? undefined : ''}>
    <Sidebar mode={mode} {...common} ontoggle={() => void toggle()} />
    {#if narrow && overlayOpen}
      <Sidebar mode="overlay" {...common} onclose={() => (overlayOpen = false)} />
    {/if}
    <main
      class="content"
      tabindex="-1"
      bind:this={content}
      data-sliding={slideFrom === null ? undefined : ''}
      style:--slide-from={slideFrom === null ? undefined : `${slideFrom}px`}
      onanimationend={slideEnded}
    >
      {@render children()}
    </main>
  </div>
  <div class="dl-visually-hidden" role="status" data-profile-state>{said}</div>
  {#if app.confirm}
    <PlayConfirm
      confirmation={app.confirm}
      onconfirm={() => void app.confirmPlay()}
      oncancel={() => (app.confirm = null)}
    />
  {/if}
  <ErrorHost {app} />
  {#if switcher}
    <ProfileSwitcher
      {app}
      anchor={switcher}
      onclose={() => (switcher = null)}
      onmanage={() => {
        switcher = null;
        router.go('profiles');
      }}
    />
  {/if}
  <ToastStack toasts={app.toasts} dismissLabel={t('toast-dismiss')} ondismiss={(id) => app.dismiss(id)} />
</div>

<style>
  .window {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--bg-app);
  }

  .body {
    position: relative;
    display: flex;
    flex: 1 1 auto;
    min-height: 0;
  }

  .content {
    flex: 1;
    min-width: 0;
    overflow: auto;
    background: var(--bg-app);
  }

  /* The focus is put here when the screen changes; it is no control, so it draws no ring. The next Tab does. */
  .content:focus,
  .content :global(h1:focus) {
    outline: none;
  }

  /* Collapse or expand: the content covers the sidebar or uncovers it on its way to its new place; the gap it leaves
     behind has the sidebar's colour, and nothing sticks out of the window meanwhile. */
  .body[data-sliding] {
    overflow: clip;
    background: var(--bg-chrome);
  }

  .content[data-sliding] {
    animation: content-slide var(--duration-slow) var(--ease-standard);
  }

  @keyframes content-slide {
    from {
      transform: translateX(var(--slide-from));
    }
  }
</style>
