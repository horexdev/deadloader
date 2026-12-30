import { tick } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import { keydown, openDialog } from '../test/render';
import { panel, type PanelOptions } from './panel';

function button(parent: HTMLElement = document.body): HTMLButtonElement {
  const made = document.createElement('button');
  parent.append(made);
  return made;
}

/** A panel with a button in it. `close` takes it off the page, as the screen does. */
function open(options: PanelOptions) {
  const node = document.createElement('aside');
  node.tabIndex = -1;
  const inside = button(node);
  document.body.append(node);
  const detach = panel(options)(node) as () => void;
  const close = async () => {
    detach();
    node.remove();
    await tick();
    await tick();
  };
  return { node, inside, close };
}

describe('a panel beside or over a screen', () => {
  it('takes the focus when it opens and gives it back to the button that opened it', async () => {
    const opener = button();
    opener.focus();
    const { node, close } = open({ onclose: vi.fn() });
    expect(document.activeElement).toBe(node);
    await close();
    expect(document.activeElement).toBe(opener);
  });

  it('gives it back where the screen says, when the button is gone or the screen knows better', async () => {
    const opener = button();
    opener.focus();
    const row = button();
    const back = vi.fn(() => row);
    const { close } = open({ onclose: vi.fn(), back });
    opener.remove();
    await close();
    expect(document.activeElement).toBe(row);
  });

  it('leaves the focus alone when the user went on somewhere else', async () => {
    const opener = button();
    opener.focus();
    const elsewhere = button();
    const { close } = open({ onclose: vi.fn() });
    elsewhere.focus();
    await close();
    expect(document.activeElement).toBe(elsewhere);
  });

  it('closes on Esc from inside, but not when something in it used the key', () => {
    const onclose = vi.fn();
    const { inside, close } = open({ onclose });
    inside.addEventListener('keydown', (event) => event.key === 'Escape' && event.shiftKey && event.preventDefault());
    keydown(inside, 'Escape', { shiftKey: true });
    expect(onclose).not.toHaveBeenCalled();
    expect(keydown(inside, 'Escape')).toBe(false);
    expect(onclose).toHaveBeenCalledOnce();
    void close();
  });

  it('closes on Esc also when the button that had the focus is gone, the upper one first', async () => {
    const lower = vi.fn();
    const upper = vi.fn();
    const first = open({ onclose: lower });
    const second = open({ onclose: upper });
    second.inside.focus();
    second.inside.remove();
    keydown(document.body, 'Escape');
    expect(upper).toHaveBeenCalledOnce();
    expect(lower).not.toHaveBeenCalled();
    await second.close();
    (document.activeElement as HTMLElement).blur();
    keydown(document.body, 'Escape');
    expect(lower).toHaveBeenCalledOnce();
    await first.close();
  });

  it('leaves Esc and the focus to a dialog over it', async () => {
    const onclose = vi.fn();
    const inDialog = openDialog();
    const { close } = open({ onclose });
    expect(document.activeElement).toBe(inDialog);
    keydown(document.body, 'Escape');
    expect(onclose).not.toHaveBeenCalled();
    await close();
  });
});
