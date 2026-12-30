import { flushSync, tick, type ComponentProps } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import { all, click, destroy, hoverTooltip, keydown, one, render } from '../test/render';
import Sidebar from './Sidebar.svelte';

type SidebarProps = ComponentProps<typeof Sidebar>;

const labels = {
  nav: 'Main',
  catalog: 'Catalog',
  library: 'Library',
  profiles: 'Profiles',
  downloads: 'Downloads',
  activity: 'Activity',
  settings: 'Settings',
  collapse: 'Collapse sidebar',
  expand: 'Expand sidebar',
  close: 'Close sidebar',
  appName: 'deadloader',
  statusSeparator: ', ',
};

const base: SidebarProps = {
  mode: 'expanded',
  current: 'catalog',
  labels,
  libraryMeta: '11',
  profile: { name: 'Evening', state: 'In the game', pending: false, label: 'Profile Evening · In the game' },
  game: { state: 'found', text: 'Deadlock on D:', title: 'Deadlock found · D:\\SteamLibrary. Click to open Settings → Game' },
  network: { state: 'online', text: 'online', title: 'Online. Click to open Activity' },
  play: { label: 'Play', title: 'Play' },
};

/** Four changes wait. */
const waiting = {
  profile: { name: 'Evening', state: 'Not in the game yet', pending: true, label: 'Profile Evening · Not in the game yet' },
  waiting: { count: '4', see: 'See 4 changes', apply: { label: 'Apply' } },
} satisfies Partial<SidebarProps>;

function setup(extra: Partial<SidebarProps> = {}) {
  const props: SidebarProps = $state({ ...base, ...extra });
  const rendered = render(Sidebar, props);
  return { ...rendered, props, nav: one(rendered.target, 'nav.dl-sidebar') };
}

const items = (nav: HTMLElement) => all<HTMLAnchorElement>(nav, '.dl-sidebar__nav a.dl-nav-item');

describe('Sidebar', () => {
  it('is the labelled main navigation with the six areas in order, marking the current page', () => {
    const { nav } = setup();
    expect(nav.getAttribute('aria-label')).toBe('Main');
    const links = items(nav);
    expect(links.map((a) => a.getAttribute('aria-label'))).toEqual([
      'Catalog',
      'Library',
      'Profiles',
      'Downloads',
      'Activity',
      'Settings',
    ]);
    expect(links.map((a) => a.getAttribute('href'))).toEqual([
      '#/catalog',
      '#/library',
      '#/profiles',
      '#/downloads',
      '#/activity',
      '#/settings',
    ]);
    expect(links[0]?.getAttribute('aria-current')).toBe('page');
    expect(links.slice(1).every((a) => !a.hasAttribute('aria-current'))).toBe(true);
    expect(one(links[1] as HTMLElement, '.dl-nav-item__meta').textContent).toBe('11');
  });

  it('shows the lockup and the collapse button when expanded', () => {
    const ontoggle = vi.fn();
    const { nav } = setup({ ontoggle });
    expect(nav.classList).not.toContain('dl-sidebar--rail');
    expect(one<HTMLImageElement>(nav, 'img.dl-sidebar__lockup').alt).toBe('deadloader');
    click(one(nav, '.dl-sidebar__head button[aria-label="Collapse sidebar"]'));
    expect(ontoggle).toHaveBeenCalledOnce();
  });

  it('reports navigation and supports custom hrefs', () => {
    const onnavigate = vi.fn((...args: [string, MouseEvent]) => args[1].preventDefault());
    const { nav } = setup({ onnavigate, hrefFor: (route) => `/${route}` });
    const library = items(nav)[1] as HTMLAnchorElement;
    expect(library.getAttribute('href')).toBe('/library');
    click(library);
    expect(onnavigate).toHaveBeenCalledWith('library', expect.any(MouseEvent));
  });

  it('shows the downloads count and names it', () => {
    const { nav } = setup({ downloads: { count: '2', label: 'Downloads · 2' } });
    const downloads = items(nav)[3] as HTMLElement;
    expect(downloads.getAttribute('aria-label')).toBe('Downloads · 2');
    expect(one(downloads, '.dl-count.dl-count--muted').textContent).toBe('2');
  });

  it('has the foot: the profile, one status line and Play, and nothing else while nothing waits', () => {
    const onprofile = vi.fn();
    const onplay = vi.fn();
    const { nav } = setup({ onprofile, onplay });
    const foot = one(nav, '.dl-sidebar__foot');
    const profile = one(foot, 'button.dl-profile');
    expect(profile.getAttribute('aria-label')).toBe('Profile Evening · In the game');
    expect(one(profile, '.dl-profile__name').textContent).toBe('Evening');
    expect(one(profile, '.dl-profile__state').textContent).toBe('In the game');
    expect(one(profile, '.dl-profile__state').classList).not.toContain('dl-profile__state--pending');
    click(profile);
    expect(onprofile).toHaveBeenCalledOnce();
    click(one(foot, 'button.dl-btn--play'));
    expect(onplay).toHaveBeenCalledOnce();
    expect(all(foot, 'button')).toHaveLength(2);
    expect(all(foot, 'a')).toHaveLength(2);
  });

  it('shows two buttons under the profile while something waits', () => {
    const onpending = vi.fn();
    const onapply = vi.fn();
    const { nav, props } = setup({ ...waiting, onpending, onapply });
    expect(one(nav, '.dl-profile__state').textContent).toBe('Not in the game yet');
    expect(one(nav, '.dl-profile__state').classList).toContain('dl-profile__state--pending');
    const see = one(nav, 'button[aria-haspopup="dialog"]');
    expect(see.textContent?.trim()).toBe('See 4 changes');
    expect(see.getAttribute('aria-expanded')).toBe('false');
    click(see);
    expect(onpending).toHaveBeenCalledOnce();
    props.waiting = { ...waiting.waiting, open: true };
    flushSync();
    expect(see.getAttribute('aria-expanded')).toBe('true');
    const apply = one(nav, '.dl-btn--primary');
    expect(apply.textContent?.trim()).toBe('Apply');
    click(apply);
    expect(onapply).toHaveBeenCalledOnce();
    // From top to bottom, so Tab goes the way the eye does.
    expect(all(nav, '.dl-sidebar__foot :is(a, button)').map((e) => e.textContent?.trim())).toEqual([
      'Evening Not in the game yet',
      'See 4 changes',
      'Apply',
      'Deadlock on D:',
      'online',
      'Play',
    ]);
  });

  it('says why Apply can’t be pressed, and keeps it reachable', () => {
    const onapply = vi.fn();
    const reason = 'Close Deadlock to apply the changes';
    const { nav } = setup({ ...waiting, onapply, waiting: { ...waiting.waiting, apply: { label: 'Apply', reason, unavailable: true } } });
    const apply = one<HTMLButtonElement>(nav, '.dl-btn--primary');
    expect(apply.getAttribute('aria-disabled')).toBe('true');
    expect(apply.disabled).toBe(false);
    expect(hoverTooltip(apply)).toBe(reason);
    click(apply);
    expect(onapply).not.toHaveBeenCalled();
  });

  it.each(['expanded', 'rail'] as const)('keeps the focus when the buttons go after Apply (%s)', async (mode) => {
    const { nav, props } = setup({ ...waiting, mode });
    one(nav, '.dl-btn--primary').focus();
    props.waiting = undefined;
    flushSync();
    await tick();
    expect(nav.querySelector('.dl-btn--primary')).toBeNull();
    expect(document.activeElement).toBe(one(nav, 'button[aria-haspopup="listbox"]'));
  });

  it('leaves the focus alone when it was elsewhere', async () => {
    const { nav, props } = setup(waiting);
    const library = items(nav)[1] as HTMLElement;
    library.focus();
    props.waiting = undefined;
    flushSync();
    await tick();
    expect(document.activeElement).toBe(library);
  });

  it('shows no state while there is none to claim', () => {
    const { nav } = setup({ profile: { name: 'Evening', pending: false, label: 'Profile Evening · Deadlock not found' } });
    expect(nav.querySelector('.dl-profile__state')).toBeNull();
  });

  it('has one status line whose parts lead to the game’s settings and to Activity', () => {
    const onnavigate = vi.fn((...args: [string, MouseEvent]) => args[1].preventDefault());
    const { nav } = setup({ onnavigate });
    const line = one(nav, '.dl-status');
    expect(line.textContent?.trim()).toBe('Deadlock on D:, online');
    const [game, network] = all<HTMLAnchorElement>(line, 'a') as [HTMLAnchorElement, HTMLAnchorElement];
    expect(game.getAttribute('href')).toBe('#/settings/game');
    expect(hoverTooltip(game)).toBe(base.game.title);
    expect(network.getAttribute('href')).toBe('#/activity');
    expect(hoverTooltip(network)).toBe('Online. Click to open Activity');
    click(network);
    expect(onnavigate).toHaveBeenCalledWith('activity', expect.any(MouseEvent));
  });

  it('marks what is wrong in the status line', () => {
    const { nav } = setup({
      game: { state: 'missing', text: 'Deadlock not found', title: 'x' },
      network: { state: 'offline', text: 'offline', title: 'x' },
    });
    const parts = all(nav, '.dl-status a');
    expect(parts.map((part) => part.dataset['state'])).toEqual(['missing', 'offline']);
  });

  it.each([
    ['found', 'online', 'lucide-wifi', '#/activity'],
    ['found', 'offline', 'lucide-wifi-off', '#/activity'],
    ['found', 'local', 'lucide-unplug', '#/activity'],
    ['running', 'online', 'lucide-gamepad-2', '#/settings/game'],
    ['running', 'offline', 'lucide-wifi-off', '#/activity'],
    ['missing', 'offline', 'lucide-gamepad-2', '#/settings/game'],
  ] as const)('has one status icon in the rail, for what matters most: %s, %s', (game, network, icon, href) => {
    const { nav } = setup({
      mode: 'rail',
      game: { state: game, text: 'the game', title: 'To the game' },
      network: { state: network, text: 'the network', title: 'To Activity' },
    });
    const status = one<HTMLAnchorElement>(nav, '.dl-sidebar__foot a');
    expect(all(nav, '.dl-sidebar__foot a')).toHaveLength(1);
    expect(one(status, 'svg').classList).toContain(icon);
    expect(status.getAttribute('href')).toBe(href);
    expect(status.getAttribute('aria-label')).toBe('the game, the network');
    expect(hoverTooltip(status)).toBe(`the game, the network${href === '#/activity' ? 'To Activity' : 'To the game'}`);
  });

  it('shows Play busy or unavailable with its reason', () => {
    const { nav } = setup({ play: { label: 'Applying…', title: 'Applying…', busy: true } });
    expect(one(nav, '.dl-btn--play').getAttribute('aria-busy')).toBe('true');
    const other = setup({ play: { label: 'Play', title: 'Deadlock is already running', unavailable: true } });
    const play = one(other.nav, '.dl-btn--play');
    expect(play.getAttribute('aria-disabled')).toBe('true');
    expect(play.getAttribute('aria-label')).toBe('Deadlock is already running');
  });

  it('collapses to the rail: app icon, icon-only items with tooltips, expand button in the foot', () => {
    const ontoggle = vi.fn();
    const { nav } = setup({ mode: 'rail', ontoggle });
    expect(nav.classList).toContain('dl-sidebar--rail');
    expect(nav.querySelector('.dl-sidebar__lockup')).toBeNull();
    expect(one<HTMLImageElement>(nav, '.dl-sidebar__head img.dl-sidebar__appicon').alt).toBe('deadloader');
    expect(nav.querySelector('.dl-profile')).toBeNull();
    const profile = one(nav, '.dl-sidebar__foot button[aria-label="Profile Evening · In the game"]');
    expect(profile.dataset['state']).toBe('applied');
    expect(hoverTooltip(profile)).toBe('Profile Evening · In the game');
    click(one(nav, '.dl-sidebar__foot button[aria-label="Expand sidebar"]'));
    expect(ontoggle).toHaveBeenCalledOnce();
    const library = items(nav)[1] as HTMLElement;
    library.focus();
    flushSync();
    expect(document.querySelector('body > .dl-tooltip')?.textContent).toBe('Library');
  });

  it('shows in the rail that something waits, with See and Apply as icons', () => {
    const onpending = vi.fn();
    const onapply = vi.fn();
    const reason = 'Close Deadlock to apply the changes';
    const { nav, props } = setup({ ...waiting, mode: 'rail', onpending, onapply });
    expect(one(nav, 'button[aria-haspopup="listbox"]').dataset['state']).toBe('pending');
    const see = one(nav, 'button[aria-label="See 4 changes"][aria-haspopup="dialog"]');
    expect(one(see, '.dl-count').textContent).toBe('4');
    expect(hoverTooltip(see)).toBe('See 4 changes');
    click(see);
    expect(onpending).toHaveBeenCalledOnce();
    const apply = one(nav, 'button[aria-label="Apply"]');
    expect(hoverTooltip(apply)).toBe('Apply');
    click(apply);
    expect(onapply).toHaveBeenCalledOnce();
    props.waiting = { ...waiting.waiting, apply: { label: 'Apply', reason, unavailable: true } };
    flushSync();
    expect(hoverTooltip(apply)).toBe(reason);
    // A switch to another profile isn't counted.
    props.waiting = { see: 'See changes', apply: { label: 'Apply' } };
    flushSync();
    expect(one(nav, 'button[aria-label="See changes"]').querySelector('.dl-count')).toBeNull();
  });

  it('moves the expand button into the head on short windows', () => {
    const { nav } = setup({ mode: 'rail', compact: true });
    expect(one(nav, '.dl-sidebar__head button[aria-label="Expand sidebar"] img.dl-sidebar__appicon').getAttribute('alt')).toBe('');
    expect(nav.querySelector('.dl-sidebar__foot button[aria-label="Expand sidebar"]')).toBeNull();
  });

  it('opens as an overlay with a scrim that closes on click, on Esc, on the close button and after choosing', () => {
    const opener = document.createElement('button');
    document.body.append(opener);
    opener.focus();
    const onclose = vi.fn();
    const onnavigate = vi.fn((...args: [string, MouseEvent]) => args[1].preventDefault());
    const { nav, target, instance } = setup({ mode: 'overlay', onclose, onnavigate });
    expect(nav.classList).toContain('dl-sidebar--overlay');
    const close = one(nav, '.dl-sidebar__head button[aria-label="Close sidebar"]');
    expect(document.activeElement).toBe(close);
    click(one(target, '.dl-sidebar-scrim'));
    keydown(close, 'Escape');
    click(close);
    click(items(nav)[2] as HTMLElement);
    expect(onclose).toHaveBeenCalledTimes(4);
    expect(onnavigate).toHaveBeenCalledWith('profiles', expect.any(MouseEvent));
    // Tab stays inside the overlay.
    const play = one(nav, '.dl-btn--play');
    play.focus();
    keydown(play, 'Tab');
    expect(document.activeElement).toBe(close);
    destroy(instance);
    expect(document.activeElement).toBe(opener);
  });

  it('does not close the docked sidebar on Esc', () => {
    const onclose = vi.fn();
    const { nav } = setup({ onclose });
    keydown(items(nav)[0] as HTMLElement, 'Escape');
    expect(onclose).not.toHaveBeenCalled();
  });

  it('names the key that switches between the sidebar and the page in the collapse button’s tooltip (decision 224)', () => {
    const { nav } = setup({ labels: { ...labels, collapseHint: 'Collapse sidebar. F6 switches between the sidebar and the page' } });
    const collapse = one(nav, 'button[aria-label="Collapse sidebar"]');
    expect(hoverTooltip(collapse)).toBe('Collapse sidebar. F6 switches between the sidebar and the page');
  });
});
