import Undo2 from '@lucide/svelte/icons/undo-2';
import { flushSync } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { all, click, destroy, fire, keydown, one, render } from '../test/render';
import Toast from './Toast.svelte';
import ToastStack, { type ToastData } from './ToastStack.svelte';

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

describe('Toast', () => {
  it('says what happened in one line with a kind icon and a dismiss button', () => {
    const ondismiss = vi.fn();
    const { target } = render(Toast, {
      kind: 'success',
      title: 'Haze V2 installed and enabled',
      text: 'It is first in the list.',
      dismissLabel: 'Dismiss',
      ondismiss,
    });
    const toast = one(target, '.dl-toast');
    expect(toast.classList).toContain('dl-toast--success');
    // The window's live regions read it out (shell/Announcer.svelte); a second one here would say it twice.
    expect(toast.getAttribute('role')).toBe('group');
    expect(toast.getAttribute('aria-labelledby')).toBe(one(toast, '.dl-toast__title').id);
    expect(one(toast, 'svg.dl-toast__icon').classList).toContain('lucide-check');
    expect(one(toast, '.dl-toast__line').textContent).toBe('Haze V2 installed and enabled It is first in the list.');
    expect(one(toast, '.dl-toast__title').textContent).toBe('Haze V2 installed and enabled');
    expect(one(toast, '.dl-toast__text').textContent).toBe('It is first in the list.');
    const dismiss = one(toast, 'button[aria-label="Dismiss"]');
    click(dismiss);
    expect(ondismiss).toHaveBeenCalledOnce();
  });

  it('names a file after the text in a monospace font', () => {
    const { target } = render(Toast, {
      title: 'Profile “Evening” exported',
      text: 'Saved as',
      file: String.raw`D:\Shared\Evening.json`,
      dismissLabel: 'Dismiss',
      ondismiss: vi.fn(),
    });
    const text = one(target, '.dl-toast__text');
    expect(text.textContent).toBe(String.raw`Saved as D:\Shared\Evening.json`);
    expect(one(text, '.dl-mono').textContent).toBe(String.raw`D:\Shared\Evening.json`);
  });

  it('never times errors out', () => {
    const ondismiss = vi.fn();
    const { target } = render(Toast, { kind: 'error', title: 'Download failed.', dismissLabel: 'Dismiss', ondismiss });
    expect(one(target, '.dl-toast').classList).toContain('dl-toast--error');
    vi.advanceTimersByTime(60_000);
    expect(ondismiss).not.toHaveBeenCalled();
  });

  it('keeps warnings until dismissed', () => {
    const ondismiss = vi.fn();
    render(Toast, { kind: 'warning', title: 'Antivirus check pending.', dismissLabel: 'Dismiss', ondismiss });
    vi.advanceTimersByTime(60_000);
    expect(ondismiss).not.toHaveBeenCalled();
  });

  it('gives a toast with an action 10 s: Undo needs time to be read and pressed (214)', () => {
    const ondismiss = vi.fn();
    render(Toast, {
      kind: 'success',
      title: 'Haze disabled',
      action: { label: 'Undo', onclick: vi.fn() },
      dismissLabel: 'Dismiss',
      ondismiss,
    });
    vi.advanceTimersByTime(9_999);
    expect(ondismiss).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1);
    expect(ondismiss).toHaveBeenCalledOnce();
  });

  it('times out neutral, success and info toasts after 6 s', () => {
    for (const kind of ['neutral', 'success', 'info'] as const) {
      const ondismiss = vi.fn();
      render(Toast, { kind, title: 'x', dismissLabel: 'Dismiss', ondismiss });
      vi.advanceTimersByTime(5_999);
      expect(ondismiss).not.toHaveBeenCalled();
      vi.advanceTimersByTime(1);
      expect(ondismiss).toHaveBeenCalledOnce();
    }
  });

  it('pauses its timer while hovered or focused', () => {
    const ondismiss = vi.fn();
    const { target } = render(Toast, { title: 'x', dismissLabel: 'Dismiss', ondismiss });
    const toast = one(target, '.dl-toast');
    vi.advanceTimersByTime(4_000);
    fire(toast, 'pointerenter', { bubbles: false });
    vi.advanceTimersByTime(10_000);
    expect(ondismiss).not.toHaveBeenCalled();
    fire(toast, 'pointerleave', { bubbles: false });
    fire(toast, 'focusin');
    vi.advanceTimersByTime(10_000);
    expect(ondismiss).not.toHaveBeenCalled();
    fire(toast, 'focusout');
    vi.advanceTimersByTime(1_999);
    expect(ondismiss).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1);
    expect(ondismiss).toHaveBeenCalledOnce();
  });

  it('stands still while a dialog is open', () => {
    const props = $state({ title: 'x', dismissLabel: 'Dismiss', ondismiss: vi.fn(), paused: false });
    render(Toast, props);
    vi.advanceTimersByTime(4_000);
    props.paused = true;
    flushSync();
    vi.advanceTimersByTime(60_000);
    expect(props.ondismiss).not.toHaveBeenCalled();
    props.paused = false;
    flushSync();
    vi.advanceTimersByTime(1_999);
    expect(props.ondismiss).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1);
    expect(props.ondismiss).toHaveBeenCalledOnce();
  });

  it('offers one action and Details', () => {
    const onclick = vi.fn();
    const ondetails = vi.fn();
    const { target } = render(Toast, {
      kind: 'success',
      icon: Undo2,
      title: 'Deadlock was closed — 4 changes applied.',
      action: { label: 'Undo', icon: Undo2, onclick },
      details: { label: 'Details', onclick: ondetails },
      dismissLabel: 'Dismiss',
      ondismiss: vi.fn(),
    });
    const actions = one(target, '.dl-toast__actions');
    const [action, details] = all(actions, 'button');
    expect(action?.textContent?.trim()).toBe('Undo');
    click(action as HTMLElement);
    expect(onclick).toHaveBeenCalledOnce();
    expect(details?.textContent?.trim()).toBe('Details');
    click(details as HTMLElement);
    expect(ondetails).toHaveBeenCalledOnce();
  });
});

describe('ToastStack', () => {
  const toasts = [1, 2, 3, 4].map((n) => ({ id: `t${n}`, kind: 'warning' as const, title: `Toast ${n}` }));
  const visible = (target: HTMLElement) => all(target, '.dl-toast:not([hidden])');
  const close = (toast: Element | undefined) => one(toast as HTMLElement, 'button[aria-label="Dismiss"]');

  function strip(list: ToastData[]) {
    const props = $state({
      toasts: list,
      dismissLabel: 'Dismiss',
      ondismiss: (id: string) => {
        props.toasts = props.toasts.filter((t) => t.id !== id);
      },
    });
    return { props, ...render(ToastStack, props) };
  }

  it('shows the newest two, newest at the bottom', () => {
    const { target } = render(ToastStack, { toasts, dismissLabel: 'Dismiss', ondismiss: vi.fn() });
    expect(visible(target).map((t) => one(t, '.dl-toast__title').textContent)).toEqual(['Toast 3', 'Toast 4']);
  });

  it('reports which toast was dismissed, and shows the one that waited', () => {
    const { target, props } = strip(toasts);
    click(close(visible(target)[0]));
    expect(props.toasts.map((t) => t.id)).toEqual(['t1', 't2', 't4']);
    expect(visible(target).map((t) => one(t, '.dl-toast__title').textContent)).toEqual(['Toast 2', 'Toast 4']);
  });

  it('goes on counting where it was when another strip takes over', () => {
    const list: ToastData[] = [{ id: 'a', title: 'x' }];
    const ondismiss = vi.fn();
    const { instance } = render(ToastStack, { toasts: list, dismissLabel: 'Dismiss', ondismiss });
    vi.advanceTimersByTime(4_000);
    destroy(instance);
    render(ToastStack, { toasts: list, dismissLabel: 'Dismiss', ondismiss });
    vi.advanceTimersByTime(1_999);
    expect(ondismiss).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1);
    expect(ondismiss).toHaveBeenCalledOnce();
  });

  describe('closed with the keyboard', () => {
    const press = (button: HTMLElement) => {
      button.focus();
      keydown(button, 'Enter');
      click(button);
    };

    it('moves the focus to the next notice, then back to where it came from', () => {
      const from = document.createElement('button');
      document.body.append(from);
      const { target } = strip(toasts.slice(2));
      from.focus();
      press(close(visible(target)[0]));
      expect(document.activeElement).toBe(close(visible(target)[0]));
      press(close(visible(target)[0]));
      expect(visible(target)).toEqual([]);
      expect(document.activeElement).toBe(from);
    });

    it('goes to the page when the place it came from is gone', () => {
      const main = document.createElement('main');
      main.tabIndex = -1;
      const { target } = strip(toasts.slice(3));
      document.body.append(main);
      main.append(target);
      press(close(visible(target)[0]));
      expect(document.activeElement).toBe(main);
    });
  });

  describe('pressed twice in a row', () => {
    const press = (element: Element, x = 100) => {
      element.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, detail: 1, clientX: x, clientY: 700 }));
      flushSync();
    };

    /** Something of the page that comes under the pointer when the strip gets lower. */
    function under() {
      const row = document.createElement('button');
      const pressed = vi.fn();
      row.addEventListener('click', pressed);
      document.body.append(row);
      return { row, pressed };
    }

    it('gives the second click neither to the next notice nor to the page under it', () => {
      const { row, pressed } = under();
      const { target } = strip(toasts.slice(2));
      press(close(visible(target)[1]));
      press(close(visible(target)[0]));
      press(row);
      expect(visible(target)).toHaveLength(1);
      expect(pressed).not.toHaveBeenCalled();
      vi.advanceTimersByTime(500);
      press(row);
      expect(pressed).toHaveBeenCalledOnce();
    });

    it('lets a click somewhere else through at once, also when the strip went with its screen', () => {
      const { row, pressed } = under();
      const { target, instance } = strip(toasts.slice(3));
      press(close(visible(target)[0]));
      destroy(instance);
      press(row);
      expect(pressed).not.toHaveBeenCalled();
      press(row, 300);
      expect(pressed).toHaveBeenCalledOnce();
    });
  });

  it('does not put the focus on the next notice after a click: it would never leave then', () => {
    const { target } = strip([
      { id: 'a', title: 'a' },
      { id: 'b', title: 'b' },
    ]);
    const button = close(visible(target)[0]);
    fire(button, 'pointerdown');
    button.focus();
    click(button);
    expect(target.contains(document.activeElement)).toBe(false);
    vi.advanceTimersByTime(6_000);
    flushSync();
    expect(visible(target)).toEqual([]);
  });
});
