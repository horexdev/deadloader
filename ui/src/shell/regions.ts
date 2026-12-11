// F6 moves the keyboard focus between the sidebar and the screen's content (decision 224): each side keeps the
// place the focus left it at.

import { focusableWithin } from '../lib/components/focus';

export interface Regions {
  sidebar: HTMLElement | null | undefined;
  content: HTMLElement | null | undefined;
}

function still(element: HTMLElement | null, root: HTMLElement): element is HTMLElement {
  return element !== null && element.isConnected && root.contains(element) && !element.closest('[hidden], [inert]');
}

/** A keydown handler for the window. `regions` is asked on every press: the sidebar changes with its mode. */
export function regionSwitch(regions: () => Regions): (event: KeyboardEvent) => void {
  let inSidebar: HTMLElement | null = null;
  let inContent: HTMLElement | null = null;

  return (event) => {
    if (event.key !== 'F6' || event.ctrlKey || event.altKey || event.metaKey || event.defaultPrevented) {
      return;
    }
    const { sidebar, content } = regions();
    // A dialog keeps the focus to itself.
    if (!sidebar || !content || document.querySelector('[aria-modal="true"]')) {
      return;
    }
    event.preventDefault();
    const active = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    if (active && sidebar.contains(active)) {
      inSidebar = active;
      (still(inContent, content) ? inContent : (focusableWithin(content)[0] ?? content)).focus();
      return;
    }
    if (active && content.contains(active) && active !== content) {
      inContent = active;
    }
    const current = sidebar.querySelector<HTMLElement>('[aria-current="page"]');
    (still(inSidebar, sidebar) ? inSidebar : (current ?? focusableWithin(sidebar)[0] ?? sidebar)).focus();
  };
}
