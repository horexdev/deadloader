// The attachment of a panel that opens beside or over a screen (mod details, waiting changes):
// `<aside tabindex="-1" {@attach panel({ onclose })}>`. The focus goes into the panel when it opens, Esc closes it, and
// the focus goes back to the button that opened it. It isn't modal: Tab goes on into the rest of the window.
import { tick } from 'svelte';
import type { Attachment } from 'svelte/attachments';
import { layerOpen } from './focus';

export interface PanelOptions {
  onclose: () => void;
  /** Where the focus goes back to, when that isn't simply the button that opened the panel. */
  back?: () => HTMLElement | null | undefined;
}

/** The panels on screen, the one opened last on top. */
const stack: HTMLElement[] = [];

/** Nothing has the focus: what had it is gone. */
function unfocused(): boolean {
  return document.activeElement === null || document.activeElement === document.body;
}

export function panel({ onclose, back }: PanelOptions): Attachment<HTMLElement> {
  return (node) => {
    const opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    stack.push(node);
    // A dialog that is open keeps the focus.
    if (!layerOpen()) {
      node.focus({ preventScroll: true });
    }

    function keydown(event: KeyboardEvent): void {
      if (event.key !== 'Escape' || event.defaultPrevented || layerOpen()) {
        return;
      }
      const inside = event.target instanceof Node && node.contains(event.target);
      if (inside || (unfocused() && stack.at(-1) === node)) {
        event.preventDefault();
        onclose();
      }
    }
    window.addEventListener('keydown', keydown);

    return () => {
      window.removeEventListener('keydown', keydown);
      stack.splice(stack.indexOf(node), 1);
      void tick().then(() => {
        // The user went on somewhere else, or another panel took the place of this one.
        if (!unfocused() && !node.contains(document.activeElement)) {
          return;
        }
        const target = back?.() ?? (opener?.isConnected ? opener : null);
        target?.focus({ preventScroll: true });
      });
    };
  };
}
