<!-- Sidebar (design: Sidebar.md, Sidebar.dc.html): the main navigation and the global controls in three modes. The foot
     is the selected profile, what waits to go into the game (only while something does), one status line and Play.
     expanded: 240px with labels; rail: 56px icons with tooltips (automatically below 1100px, see layout.ts);
     overlay: the expanded sidebar over the content, opened from the rail; Esc, the close button, the scrim or choosing
     an item closes it. The page composes them: the rail stays in place and the overlay is rendered beside it. -->
<script lang="ts" module>
  export type SidebarRoute = 'catalog' | 'library' | 'profiles' | 'downloads' | 'activity' | 'settings';
  export type SidebarMode = 'expanded' | 'rail' | 'overlay';

  export interface SidebarLabels {
    /** Accessible name of the navigation. */
    nav: string;
    catalog: string;
    library: string;
    profiles: string;
    downloads: string;
    activity: string;
    settings: string;
    collapse: string;
    /** The collapse button's tooltip when it says more than the name, e.g. the key that leaves the sidebar. */
    collapseHint?: string;
    expand: string;
    close: string;
    /** Alternative text of the brand images. */
    appName: string;
    /** Between the two parts of the status line, with its spaces. */
    statusSeparator: string;
  }

  /** What waits to go into the game. */
  export interface SidebarWaiting {
    /** Locale-formatted number, for the rail; none when the whole profile changes. */
    count?: string | undefined;
    /** "See 4 changes", or "See changes" for another profile. */
    see: string;
    /** The panel with the changes is open. */
    open?: boolean;
    apply: {
      label: string;
      /** Why it can't be pressed. */
      reason?: string;
      busy?: boolean;
      unavailable?: boolean;
    };
  }

  export interface SidebarDownloads {
    count: string;
    /** Accessible name, e.g. "Downloads · 2". */
    label: string;
  }

  export interface SidebarProfile {
    name: string;
    /** "In the game" or "Not in the game yet"; absent when nothing can be said. */
    state?: string;
    /** Not what the game has yet (warning colour). */
    pending: boolean;
    label: string;
  }

  export interface SidebarGame {
    state: 'found' | 'running' | 'missing';
    /** Its part of the status line, e.g. "Deadlock on D:". */
    text: string;
    /** Tooltip, with the installation path. */
    title: string;
  }

  export interface SidebarNetwork {
    state: 'online' | 'offline' | 'local';
    /** Its part of the status line, e.g. "online". */
    text: string;
    /** Tooltip: the full status, with the running requests. */
    title: string;
  }

  export interface SidebarPlay {
    label: string;
    /** Accessible name and tooltip; says why Play is unavailable. */
    title: string;
    busy?: boolean;
    unavailable?: boolean;
  }
</script>

<script lang="ts">
  import Activity from '@lucide/svelte/icons/activity';
  import Check from '@lucide/svelte/icons/check';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import Download from '@lucide/svelte/icons/download';
  import Gamepad2 from '@lucide/svelte/icons/gamepad-2';
  import Layers from '@lucide/svelte/icons/layers';
  import LayoutGrid from '@lucide/svelte/icons/layout-grid';
  import LibraryBig from '@lucide/svelte/icons/library-big';
  import ListTodo from '@lucide/svelte/icons/list-todo';
  import PanelLeftClose from '@lucide/svelte/icons/panel-left-close';
  import PanelLeftOpen from '@lucide/svelte/icons/panel-left-open';
  import Play from '@lucide/svelte/icons/play';
  import Settings from '@lucide/svelte/icons/settings';
  import Unplug from '@lucide/svelte/icons/unplug';
  import Wifi from '@lucide/svelte/icons/wifi';
  import WifiOff from '@lucide/svelte/icons/wifi-off';
  import X from '@lucide/svelte/icons/x';
  import { onDestroy, onMount, tick, untrack } from 'svelte';
  import appIcon from '../../assets/brand/icon-32.svg';
  import lockup from '../../assets/brand/lockup-dark.svg';
  import Button from './Button.svelte';
  import Count from './Count.svelte';
  import { guardDoubleClick } from '../once';
  import { trapTab } from './focus';
  import { tooltip } from './tooltip';
  import type { IconComponent } from './types';

  interface Props {
    mode: SidebarMode;
    current?: SidebarRoute;
    labels: SidebarLabels;
    /** The link target of each area. */
    hrefFor?: (route: SidebarRoute) => string;
    /** Quiet number after Library, e.g. the mod count. */
    libraryMeta?: string;
    downloads?: SidebarDownloads;
    profile: SidebarProfile;
    /** Absent while the game has everything: then nothing is shown. */
    waiting?: SidebarWaiting;
    game: SidebarGame;
    network: SidebarNetwork;
    play: SidebarPlay;
    /** Rail on a short window: the expand button moves into the head. */
    compact?: boolean;
    onnavigate?: (route: SidebarRoute, event: MouseEvent) => void;
    /** Collapse (expanded) or expand (rail). */
    ontoggle?: () => void;
    /** Close the overlay. */
    onclose?: () => void;
    onpending?: () => void;
    onapply?: () => void;
    onprofile?: () => void;
    onplay?: () => void;
  }

  const {
    mode,
    current,
    labels,
    hrefFor = (route) => `#/${route}`,
    libraryMeta,
    downloads,
    profile,
    waiting,
    game,
    network,
    play,
    compact = false,
    onnavigate,
    ontoggle,
    onclose,
    onpending,
    onapply,
    onprofile,
    onplay,
  }: Props = $props();

  const rail = $derived(mode === 'rail');
  const overlay = $derived(mode === 'overlay');
  const gameHref = $derived(`${hrefFor('settings')}/game`);
  const areas: { route: SidebarRoute; icon: IconComponent }[] = [
    { route: 'catalog', icon: LayoutGrid },
    { route: 'library', icon: LibraryBig },
    { route: 'profiles', icon: Layers },
    { route: 'downloads', icon: Download },
    { route: 'activity', icon: Activity },
    { route: 'settings', icon: Settings },
  ];
  /** The rail has room for one status: what is wrong first, then what the user should know, then that all is well. */
  const status = $derived.by(() => {
    const NetIcon = network.state === 'offline' ? WifiOff : network.state === 'local' ? Unplug : Wifi;
    const ofGame = game.state === 'missing' || (game.state === 'running' && network.state !== 'offline');
    return ofGame
      ? { Icon: Gamepad2, state: game.state, title: game.title, href: gameHref }
      : { Icon: NetIcon, state: network.state, title: network.title, href: hrefFor('activity') };
  });
  const statusText = $derived(`${game.text}${labels.statusSeparator}${network.text}`);
  /** Tooltips only where the labels are hidden. */
  const tip = (text: string) => tooltip({ text: rail ? text : '' });

  let nav: HTMLElement | undefined = $state();
  let closeButton: HTMLElement | undefined = $state();
  let profileButton: HTMLElement | undefined = $state();
  let waitingButtons: HTMLElement | undefined = $state();
  const opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;

  onMount(() => {
    if (overlay) {
      closeButton?.querySelector('button')?.focus();
    }
  });

  onDestroy(() => {
    if (overlay && opener?.isConnected) {
      opener.focus();
    }
  });

  // The buttons go when nothing waits any more; the focus that was on one of them moves to the profile above.
  $effect.pre(() => {
    if (!waiting && untrack(() => waitingButtons?.contains(document.activeElement))) {
      void tick().then(() => profileButton?.focus());
    }
  });

  /** A link that the address itself takes to its place (a section of the settings). */
  function follow() {
    if (overlay) {
      onclose?.();
    }
  }

  function navigate(route: SidebarRoute, event: MouseEvent) {
    onnavigate?.(route, event);
    if (overlay) {
      onclose?.();
    }
  }

  function handleKeydown(event: KeyboardEvent) {
    if (!overlay || !nav) {
      return;
    }
    if (event.key === 'Escape') {
      event.preventDefault();
      onclose?.();
      return;
    }
    trapTab(event, nav);
  }
</script>

{#if overlay}
  <div class="dl-sidebar-scrim" role="presentation" onclick={onclose}></div>
{/if}
<!-- The overlay listens for Esc and keeps Tab inside while it is open. -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<nav
  bind:this={nav}
  class={['dl-sidebar', rail && 'dl-sidebar--rail', overlay && 'dl-sidebar--overlay']}
  aria-label={labels.nav}
  onkeydown={handleKeydown}
>
  <div class="dl-sidebar__head">
    {#if !rail}
      <img class="dl-sidebar__lockup" src={lockup} alt={labels.appName} />
      {#if overlay}
        <span bind:this={closeButton} class="contents"
          ><Button variant="ghost" size="sm" iconOnly icon={X} label={labels.close} title={labels.close} onclick={onclose}
          /></span
        >
      {:else}
        <Button
          variant="ghost"
          size="sm"
          iconOnly
          icon={PanelLeftClose}
          label={labels.collapse}
          title={labels.collapseHint ?? labels.collapse}
          onclick={ontoggle}
        />
      {/if}
    {:else if compact}
      <button
        type="button"
        class="dl-btn dl-btn--ghost dl-btn--icon head-expand"
        aria-label={labels.expand}
        {@attach tip(labels.expand)}
        onclick={ontoggle}><img class="dl-sidebar__appicon" src={appIcon} alt="" /></button
      >
    {:else}
      <img class="dl-sidebar__appicon" src={appIcon} alt={labels.appName} />
    {/if}
  </div>

  <div class="dl-sidebar__nav">
    {#each areas as area (area.route)}
      {@const Icon = area.icon}
      {@const label = area.route === 'downloads' && downloads ? downloads.label : labels[area.route]}
      <a
        class="dl-nav-item"
        href={hrefFor(area.route)}
        aria-current={current === area.route ? 'page' : undefined}
        aria-label={label}
        {@attach tip(labels[area.route])}
        onclick={(event) => navigate(area.route, event)}
      >
        <Icon class="dl-icon" /><span class="dl-nav-item__label">{labels[area.route]}</span>
        {#if area.route === 'library' && libraryMeta}<span class="dl-nav-item__meta">{libraryMeta}</span>{/if}
        {#if area.route === 'downloads' && downloads}<Count value={downloads.count} muted />{/if}
      </a>
    {/each}
  </div>

  <div class="dl-sidebar__foot">
    {#if rail && !compact}
      <button
        type="button"
        class="dl-nav-item"
        aria-label={labels.expand}
        {@attach tip(labels.expand)}
        onclick={ontoggle}><PanelLeftOpen class="dl-icon" /></button
      >
    {/if}
    {#if rail}
      <button
        bind:this={profileButton}
        type="button"
        class="dl-nav-item dl-profile-icon"
        data-state={profile.pending ? 'pending' : profile.state ? 'applied' : undefined}
        aria-haspopup="listbox"
        aria-label={profile.label}
        {@attach tip(profile.label)}
        onclick={onprofile}><Layers class="dl-icon" /></button
      >
    {:else}
      <button
        bind:this={profileButton}
        type="button"
        class="dl-profile"
        aria-haspopup="listbox"
        aria-label={profile.label}
        onclick={onprofile}
      >
        <span class="dl-profile__name">{profile.name}</span><ChevronDown class="dl-icon" />
        {#if profile.state}<span class={['dl-profile__state', profile.pending && 'dl-profile__state--pending']}
            >{profile.state}</span
          >{/if}
      </button>
    {/if}
    {#if waiting}
      <!-- After a quick apply the profile stands where Apply was. -->
      <div bind:this={waitingButtons} class="dl-waiting" role="presentation" onclickcapture={guardDoubleClick}>
        {#if rail}
          <button
            type="button"
            class="dl-nav-item"
            aria-label={waiting.see}
            aria-haspopup="dialog"
            aria-expanded={waiting.open ? 'true' : 'false'}
            {@attach tip(waiting.see)}
            onclick={onpending}><ListTodo class="dl-icon" />{#if waiting.count}<Count value={waiting.count} />{/if}</button
          >
        {:else}
          <Button
            label={waiting.see}
            aria-haspopup="dialog"
            aria-expanded={waiting.open ? 'true' : 'false'}
            onclick={onpending}
          />
        {/if}
        <Button
          variant="primary"
          size={rail ? 'lg' : 'md'}
          iconOnly={rail}
          icon={rail ? Check : undefined}
          label={waiting.apply.label}
          title={waiting.apply.reason ?? (rail ? waiting.apply.label : undefined)}
          busy={waiting.apply.busy}
          unavailable={waiting.apply.unavailable}
          onclick={onapply}
        />
      </div>
    {/if}
    {#if rail}
      <a
        class="dl-nav-item dl-status-icon"
        data-state={status.state}
        href={status.href}
        aria-label={statusText}
        {@attach tooltip({ text: statusText, sub: status.title })}
        onclick={(event) => (status.href === gameHref ? follow() : navigate('activity', event))}
        ><status.Icon class="dl-icon" /></a
      >
    {:else}
      <p class="dl-status">
        <a data-state={game.state} href={gameHref} {@attach tooltip({ text: game.title })} onclick={follow}>{game.text}</a
        >{labels.statusSeparator}<a
          data-state={network.state}
          href={hrefFor('activity')}
          {@attach tooltip({ text: network.title })}
          onclick={(event) => navigate('activity', event)}>{network.text}</a
        >
      </p>
    {/if}
    <Button
      variant="play"
      label={play.label}
      icon={Play}
      busy={play.busy}
      unavailable={play.unavailable}
      aria-label={play.title}
      title={play.title}
      onclick={onplay}
    />
  </div>
</nav>

<style>
  /* Small layout details from Sidebar.dc.html. */
  .contents {
    display: contents;
  }

  .head-expand {
    width: 40px;
    height: 40px;
    padding: 0;
  }
</style>
