import Pencil from '@lucide/svelte/icons/pencil';
import Trash from '@lucide/svelte/icons/trash';
import { flushSync } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import { all, click, hoverTooltip, keydown, one, render } from '../test/render';
import RowMenu from './RowMenu.svelte';

function setup(deletable = true) {
  const rename = vi.fn();
  const copy = vi.fn();
  const remove = vi.fn();
  const { target } = render(RowMenu, {
    label: 'More actions for “Evening”',
    items: [
      { label: 'Rename', icon: Pencil, onchoose: rename },
      { label: 'Duplicate', icon: Pencil, onchoose: copy },
      { label: 'Delete…', icon: Trash, danger: true, unavailable: deletable ? undefined : 'One profile is needed.', onchoose: remove },
    ],
  });
  const trigger = one<HTMLButtonElement>(target, 'button[aria-haspopup="menu"]');
  return { target, trigger, rename, copy, remove };
}

const items = (target: HTMLElement) => all(target, '[role="menuitem"]');
const focused = () => document.activeElement?.textContent?.trim();

describe('RowMenu', () => {
  it('opens a menu named like its button, with the focus on the first item', async () => {
    const { target, trigger } = setup();
    expect(trigger.getAttribute('aria-label')).toBe('More actions for “Evening”');
    expect(trigger.getAttribute('aria-expanded')).toBe('false');
    click(trigger);
    expect(trigger.getAttribute('aria-expanded')).toBe('true');
    expect(one(target, '[role="menu"]').getAttribute('aria-label')).toBe('More actions for “Evening”');
    await vi.waitFor(() => expect(focused()).toBe('Rename'));
  });

  it('moves with the arrows, Home and End, round and round', async () => {
    const { target, trigger } = setup();
    click(trigger);
    await vi.waitFor(() => expect(focused()).toBe('Rename'));
    const press = (key: string) => keydown(document.activeElement as HTMLElement, key);
    press('ArrowDown');
    expect(focused()).toBe('Duplicate');
    press('End');
    expect(focused()).toBe('Delete…');
    press('ArrowDown');
    expect(focused()).toBe('Rename');
    press('ArrowUp');
    expect(focused()).toBe('Delete…');
    press('Home');
    expect(focused()).toBe('Rename');
    expect(items(target)).toHaveLength(3);
  });

  it('closes on Esc and on a click next to it, and gives the focus back to its button', async () => {
    const { target, trigger } = setup();
    click(trigger);
    await vi.waitFor(() => expect(focused()).toBe('Rename'));
    keydown(document.activeElement as HTMLElement, 'Escape');
    expect(target.querySelector('[role="menu"]')).toBeNull();
    expect(document.activeElement).toBe(trigger);
    click(trigger);
    click(one(target, '[role="presentation"]'));
    expect(target.querySelector('[role="menu"]')).toBeNull();
    expect(document.activeElement).toBe(trigger);
  });

  it('runs what was chosen once, however often it is clicked', () => {
    const { target, trigger, copy } = setup();
    click(trigger);
    const item = items(target)[1] as HTMLElement;
    item.click();
    item.click();
    flushSync();
    expect(copy).toHaveBeenCalledOnce();
    expect(target.querySelector('[role="menu"]')).toBeNull();
  });

  it('keeps an item that isn’t available in the menu and says why', () => {
    const { target, trigger, remove } = setup(false);
    click(trigger);
    const item = items(target)[2] as HTMLElement;
    expect(item.getAttribute('aria-disabled')).toBe('true');
    expect(hoverTooltip(item)).toBe('One profile is needed.');
    click(item);
    expect(remove).not.toHaveBeenCalled();
    expect(one(target, '[role="menu"]')).toBeTruthy();
  });

  it('leaves the tab order with its row, and separates groups with a line', () => {
    const items = [
      { label: 'Up', icon: Pencil, onchoose: vi.fn() },
      { label: 'Mod page', icon: Pencil, line: true, onchoose: vi.fn() },
      { label: 'Delete', icon: Trash, danger: true, onchoose: vi.fn() },
    ];
    const { target } = render(RowMenu, { label: 'More actions', items, tabindex: -1 });
    const trigger = one<HTMLButtonElement>(target, 'button[aria-haspopup="menu"]');
    expect(trigger.tabIndex).toBe(-1);
    click(trigger);
    expect(all(target, '[role="menu"] > *').map((e) => e.getAttribute('role'))).toEqual([
      'menuitem',
      'separator',
      'menuitem',
      'separator',
      'menuitem',
    ]);
  });
});
