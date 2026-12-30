import { describe, expect, it } from 'vitest';
import { shownNotices, withNotice } from './notices';
import type { ToastData } from './ToastStack.svelte';

let id = 0;
function notice(title: string, more: Partial<ToastData> = {}): ToastData {
  id += 1;
  return { id: String(id), kind: 'success', title, ...more };
}

const titles = (list: readonly ToastData[]) => list.map((n) => n.title);

describe('a new notice', () => {
  it('replaces the older one of the same kind of event', () => {
    let list = withNotice([], notice('Y deleted', { event: 'deleted' }));
    list = withNotice(list, notice('Copied', { event: 'copied' }));
    list = withNotice(list, notice('X deleted', { event: 'deleted' }));
    expect(titles(list)).toEqual(['Copied', 'X deleted']);
  });

  it('joins the others when it belongs to no kind', () => {
    const list = withNotice(withNotice([], notice('One')), notice('Two'));
    expect(titles(list)).toEqual(['One', 'Two']);
  });

  it('never takes the place of an error, unless it is the same error again', () => {
    let list = withNotice([], notice('Not deleted', { kind: 'error', event: 'deleted' }));
    list = withNotice(list, notice('X deleted', { event: 'deleted' }));
    expect(titles(list)).toEqual(['Not deleted', 'X deleted']);
    list = withNotice(list, notice('Not deleted', { kind: 'error', text: 'Another reason' }));
    expect(titles(list)).toEqual(['Not deleted', 'X deleted', 'Not deleted']);
    list = withNotice(list, notice('Not deleted', { kind: 'error', text: 'Another reason' }));
    expect(list.filter((n) => n.kind === 'error')).toHaveLength(2);
    expect(list.at(-1)?.text).toBe('Another reason');
  });
});

describe('the notices on screen', () => {
  it('are the newest two, the newest at the bottom', () => {
    expect(titles(shownNotices([notice('1'), notice('2'), notice('3')]))).toEqual(['2', '3']);
  });

  it('keep an error that newer successes would push out', () => {
    const list = [notice('failed', { kind: 'error' }), notice('2'), notice('3'), notice('4')];
    expect(titles(shownNotices(list))).toEqual(['failed', '4']);
  });

  it('keep two errors, whatever comes after them; a newer error takes the place of the oldest', () => {
    const list = [notice('e1', { kind: 'error' }), notice('e2', { kind: 'error' }), notice('3')];
    expect(titles(shownNotices(list))).toEqual(['e1', 'e2']);
    expect(titles(shownNotices([...list, notice('e3', { kind: 'error' })]))).toEqual(['e2', 'e3']);
  });
});
