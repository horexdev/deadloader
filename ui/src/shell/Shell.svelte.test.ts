import { createRawSnippet, flushSync, tick } from 'svelte';
import { describe, expect, it, vi } from 'vitest';

vi.mock('@tauri-apps/api/core', () => import('../mock/core'));

const { AppState } = await import('../lib/app.svelte');
const { router } = await import('../lib/router.svelte');
const { resetMock } = await import('../mock/core');
const { default: Shell } = await import('./Shell.svelte');
const { all, click, one, render } = await import('../lib/test/render');

const SEE = 'button[aria-haspopup="dialog"]';
const APPLY = '.dl-sidebar .dl-btn--primary';

async function open(scenario = '') {
  // Wide enough for the sidebar with its texts.
  Object.assign(window, { innerWidth: 1280, innerHeight: 800 });
  history.replaceState(null, '', `/?scenario=${scenario}#/catalog`);
  resetMock();
  router.go('catalog');
  const app = new AppState();
  await app.start();
  const children = createRawSnippet(() => ({ render: () => '<h1>Screen</h1>' }));
  const { target } = render(Shell, { app, router, children });
  return { app, target };
}

/** The library as it is, with this many changes waiting. */
function wait(app: InstanceType<typeof AppState>, count: number, profile?: string): void {
  if (app.library) {
    app.library = { ...app.library, pending_count: count, selected_profile: profile ?? app.library.selected_profile };
  }
  flushSync();
}

const said = (target: HTMLElement) => one(target, '[role="status"][data-profile-state]').textContent;

describe('the foot of the sidebar', () => {
  it('has no trace of changes when none wait', async () => {
    const { target } = await open();
    expect(one(target, '.dl-profile__state').textContent).toBe('In the game');
    expect(target.querySelector(SEE)).toBeNull();
    expect(target.querySelector(APPLY)).toBeNull();
  });

  it('opens the list of changes in the Library, also after leaving the Library with the list open', async () => {
    const { app, target } = await open('switched');
    click(one(target, SEE));
    expect(app.pendingOpen).toBe(true);
    expect(router.current).toBe('library');
    expect(one(target, SEE).getAttribute('aria-expanded')).toBe('true');
    router.go('catalog');
    flushSync();
    expect(one(target, SEE).getAttribute('aria-expanded')).toBe('false');
    click(one(target, SEE));
    expect(app.pendingOpen).toBe(true);
    expect(router.current).toBe('library');
    click(one(target, SEE));
    expect(app.pendingOpen).toBe(false);
  });

  it('applies the profile; the focus stays in the foot, and the double click’s second half opens nothing', async () => {
    const { app, target } = await open('switched');
    const apply = one(target, APPLY);
    apply.focus();
    const press = (element: Element, detail: number) => {
      element.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, detail, clientX: 100, clientY: 690 }));
      flushSync();
    };
    press(apply, 1);
    await vi.waitFor(() => expect(app.library?.pending_count).toBe(0));
    flushSync();
    await tick();
    const profile = one(target, '.dl-profile');
    expect(target.querySelector(APPLY)).toBeNull();
    expect(one(target, '.dl-profile__state').textContent).toBe('In the game');
    expect(document.activeElement).toBe(profile);
    // The profile has moved to where Apply was.
    press(profile, 2);
    expect(target.querySelector('[role="listbox"]')).toBeNull();
    // The keyboard has no such second half.
    click(profile);
    expect(target.querySelector('[role="listbox"]')).not.toBeNull();
  });

  it('is busy while any apply runs', async () => {
    const { app, target } = await open('switched');
    app.playing = true;
    flushSync();
    expect(one(target, APPLY).getAttribute('aria-busy')).toBe('true');
    app.playing = false;
    app.progress = { done: 1, total: 3, linked: 1, copied: 0, bytes_done: 0, bytes_total: 0, bytes_copied: 0, left_ms: null, finished: false };
    flushSync();
    expect(one(target, APPLY).getAttribute('aria-busy')).toBe('true');
  });

  it('announces once, politely, that the profile is not in the game yet', async () => {
    const { app, target } = await open();
    expect(said(target)).toBe('');
    wait(app, 1);
    expect(said(target)).toBe('Profile Default · Not in the game yet');
    const region = one(target, '[role="status"][data-profile-state]');
    const changes = vi.fn();
    const watcher = new MutationObserver(changes);
    watcher.observe(region, { childList: true, characterData: true, subtree: true });
    wait(app, 2);
    wait(app, 3, 'Ranked');
    await tick();
    expect(changes).not.toHaveBeenCalled();
    watcher.disconnect();
    // Applied and changed again: a new announcement.
    wait(app, 0);
    expect(said(target)).toBe('');
    wait(app, 1);
    expect(said(target)).toBe('Profile Ranked · Not in the game yet');
  });

  it('doesn’t announce what waited at the start, or what the profile button says when the menu gives it the focus back', async () => {
    const first = await open('switched');
    expect(said(first.target)).toBe('');
    const { app, target } = await open();
    click(one(target, '.dl-profile'));
    await vi.waitFor(() => expect(all(target, '[role="option"]').length).toBeGreaterThan(1));
    flushSync();
    click(all(target, '[role="option"]')[1] as HTMLElement);
    await vi.waitFor(() => expect(target.querySelector('[role="listbox"]')).toBeNull());
    expect(app.library?.pending_count).toBe(1);
    expect(document.activeElement?.getAttribute('aria-label')).toBe('Profile Evening · Not in the game yet');
    expect(said(target)).toBe('');
  });
});
