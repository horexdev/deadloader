import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { once } from './once';

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

describe('once: one press runs the work once', () => {
  it('does nothing on a press while the work runs, however long that takes', async () => {
    let finish: () => void = () => undefined;
    const work = vi.fn(() => new Promise<void>((resolve) => (finish = resolve)));
    const press = once(work);
    void press();
    void press();
    await vi.advanceTimersByTimeAsync(5000);
    void press();
    expect(work).toHaveBeenCalledTimes(1);
    finish();
    await vi.advanceTimersByTimeAsync(0);
    void press();
    expect(work).toHaveBeenCalledTimes(2);
  });

  it('does nothing on the second click of a double click, though the work is done by then', async () => {
    const work = vi.fn();
    const press = once(work);
    await press();
    await vi.advanceTimersByTimeAsync(300);
    await press();
    expect(work).toHaveBeenCalledTimes(1);
    await vi.advanceTimersByTimeAsync(300);
    await press();
    expect(work).toHaveBeenCalledTimes(2);
  });

  it('can be pressed again after the work failed', async () => {
    const work = vi.fn().mockRejectedValueOnce(new Error('no')).mockResolvedValue(undefined);
    const press = once(work);
    await expect(press()).rejects.toThrow('no');
    await vi.advanceTimersByTimeAsync(600);
    await press();
    expect(work).toHaveBeenCalledTimes(2);
  });

  it('keeps presses for different things apart when it is told what they are for', async () => {
    const work = vi.fn((name: string) => Promise.resolve(name));
    const press = once(work, (name) => name);
    await press('Default');
    await press('Evening');
    await press('Default');
    expect(work.mock.calls).toEqual([['Default'], ['Evening']]);
  });
});
