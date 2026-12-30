// One press starts the work once: a double click is one press, and so is a press while the work still runs.

/** Windows' own double-click time. */
export const DOUBLE_CLICK_MS = 500;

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
