// One press starts the work once: a double click is one press, and so is a press while the work still runs.

/** Windows' own double-click time. */
const DOUBLE_CLICK_MS = 500;
/** How far the pointer may slip between the two clicks, in px. */
const DOUBLE_CLICK_SLIP = 4;

/**
 * For a button that goes when it is pressed: the second click of a double click must not press what has moved under the
 * pointer. Call it with the click; until the double-click time is over, a click at the same place reaches only the
 * same button.
 */
export function guardDoubleClick(first: MouseEvent): void {
  // 0: pressed with a key, which has no place on the screen.
  if (first.detail === 0) {
    return;
  }
  const swallow = (click: MouseEvent): void => {
    const near =
      Math.abs(click.clientX - first.clientX) <= DOUBLE_CLICK_SLIP && Math.abs(click.clientY - first.clientY) <= DOUBLE_CLICK_SLIP;
    if (near && click.detail > 0 && click.target !== first.target) {
      click.preventDefault();
      click.stopPropagation();
    }
  };
  window.addEventListener('click', swallow, true);
  setTimeout(() => window.removeEventListener('click', swallow, true), DOUBLE_CLICK_MS);
}

/**
 * `work` for a button. A press does nothing while an earlier one still runs, and nothing within a double click of it:
 * the work may be over by then, and the second click would start it again, or hit what has moved under the pointer.
 * With `keyOf`, presses for different things (two profiles) don't wait for each other.
 */
export function once<Args extends unknown[]>(
  work: (...args: Args) => unknown,
  keyOf: (...args: Args) => string = () => '',
): (...args: Args) => Promise<void> {
  const presses = new Map<string, { at: number; running: boolean }>();
  return async (...args) => {
    const key = keyOf(...args);
    const now = performance.now();
    const last = presses.get(key);
    if (last && (last.running || now - last.at < DOUBLE_CLICK_MS)) {
      return;
    }
    const press = { at: now, running: true };
    presses.set(key, press);
    try {
      await work(...args);
    } finally {
      press.running = false;
    }
  };
}
