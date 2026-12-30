import { flushSync } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import { all, click, one, render } from '../test/render';
import VersionList from './VersionList.svelte';

const FILES = ['base', 'grey', 'red', 'blue'].map((id) => ({ id, name: `faun_${id}`, size: '5 MB' }));

function start(on: string[], more: Record<string, unknown> = {}) {
  const props = $state({ files: FILES, on, onchange: (next: string[]): void => void (props.on = next), ...more });
  const onchange = vi.spyOn(props, 'onchange');
  const { target } = render(VersionList, props);
  return { target, props, onchange };
}

const names = (root: ParentNode) => all(root, '.name').map((n) => n.textContent);
const inputs = (root: ParentNode) => all<HTMLInputElement>(root, 'input');
const ticked = (root: ParentNode) => inputs(root).filter((i) => i.checked).map((i) => i.value);
const link = (root: ParentNode) => one<HTMLButtonElement>(root, 'button.dl-link');
const arrow = (root: ParentNode, name: string, label: string) => {
  const row = all(root, '.row').find((r) => r.textContent?.includes(name));
  return row?.querySelector<HTMLButtonElement>(`button[aria-label="${label}"]`) ?? null;
};

describe('VersionList', () => {
  it('is a choice of one until several are asked for', () => {
    const { target, onchange } = start(['grey']);
    expect(one(target, '[role=radiogroup]').getAttribute('aria-label')).toBe('Variants');
    expect(inputs(target).every((i) => i.type === 'radio')).toBe(true);
    expect(names(target)).toEqual(['faun_base', 'faun_grey', 'faun_red', 'faun_blue']);
    expect(ticked(target)).toEqual(['grey']);
    expect(all(target, '.row button')).toEqual([]);
    click(inputs(target)[2] as HTMLElement);
    flushSync();
    expect(onchange).toHaveBeenLastCalledWith(['red']);
    expect(ticked(target)).toEqual(['red']);
    expect(link(target).textContent).toBe('Turn on several at once');
  });

  it('lists what is on first, in its order, and puts a newly ticked file under it', () => {
    const { target, onchange } = start(['grey']);
    click(link(target));
    flushSync();
    expect(inputs(target).every((i) => i.type === 'checkbox')).toBe(true);
    expect(onchange).not.toHaveBeenCalled();
    expect(names(target)).toEqual(['faun_grey', 'faun_base', 'faun_red', 'faun_blue']);
    click(inputs(target).find((i) => i.value === 'red') as HTMLElement);
    flushSync();
    expect(onchange).toHaveBeenLastCalledWith(['grey', 'red']);
    expect(names(target)).toEqual(['faun_grey', 'faun_red', 'faun_base', 'faun_blue']);
    expect(ticked(target)).toEqual(['grey', 'red']);
    click(inputs(target)[0] as HTMLElement);
    flushSync();
    expect(onchange).toHaveBeenLastCalledWith(['red']);
    // It stays a list of ticks.
    expect(inputs(target)[0]?.type).toBe('checkbox');
  });

  it('moves a file with real buttons, keeps the focus on them and says the new place', () => {
    const { target, onchange } = start(['grey', 'base', 'red']);
    // Several are on already.
    expect(inputs(target)[0]?.type).toBe('checkbox');
    expect(arrow(target, 'faun_blue', 'Move up')).toBeNull();
    expect(arrow(target, 'faun_grey', 'Move up')?.getAttribute('aria-disabled')).toBe('true');
    expect(arrow(target, 'faun_red', 'Move down')?.getAttribute('aria-disabled')).toBe('true');
    click(arrow(target, 'faun_grey', 'Move up') as HTMLElement);
    expect(onchange).not.toHaveBeenCalled();
    const up = arrow(target, 'faun_red', 'Move up') as HTMLElement;
    up.focus();
    click(up);
    flushSync();
    expect(onchange).toHaveBeenLastCalledWith(['grey', 'red', 'base']);
    expect(names(target)).toEqual(['faun_grey', 'faun_red', 'faun_base', 'faun_blue']);
    expect(document.activeElement).toBe(arrow(target, 'faun_red', 'Move up'));
    expect(one(target, '[aria-live=polite]').textContent?.replace(/[⁨⁩]/g, '')).toBe('faun_red, position 2 of 3.');
  });

  it('goes back to one: the top one', () => {
    const { target, onchange } = start(['red', 'base']);
    expect(link(target).textContent).toBe('Keep one variant');
    click(link(target));
    flushSync();
    expect(onchange).toHaveBeenLastCalledWith(['red']);
    expect(inputs(target).every((i) => i.type === 'radio')).toBe(true);
    expect(ticked(target)).toEqual(['red']);
  });

  it('shows what is on when a change did not work', async () => {
    const { target } = start(['red'], { onchange: () => Promise.resolve() });
    click(inputs(target)[0] as HTMLElement);
    await vi.waitFor(() => expect(ticked(target)).toEqual(['red']));
  });

  it('says which one shows when it is asked to, under the ticks', () => {
    const { target } = start(['red'], { explain: true });
    expect(target.querySelector('.note')).toBeNull();
    click(link(target));
    flushSync();
    expect(one(target, '.note').textContent).toBe('Where they overlap, the higher one shows.');
  });

  it('has no link when there is nothing to choose between', () => {
    const { target } = start(['red'], { link: false });
    expect(target.querySelector('button.dl-link')).toBeNull();
  });
});
