import Trash from '@lucide/svelte/icons/trash';
import { createRawSnippet, flushSync, type ComponentProps } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import { all, click, hoverTooltip, keydown, one, render } from '../test/render';
import LibraryRow from './LibraryRow.svelte';
import RowVariant from './RowVariant.svelte';

type RowProps = ComponentProps<typeof LibraryRow>;

const base: RowProps = {
  name: 'Faun Celeste',
  sub: 'basilisken, v1, 2 files',
  thumb: 'thumbs/00.jpg',
  number: '3',
  enabled: true,
  toggleLabel: 'Enabled',
  gripLabel: 'Reorder Faun Celeste, position 3 of 12',
};

function setup(extra: Partial<RowProps> = {}) {
  const props: RowProps = $state({ ...base, ...extra });
  const rendered = render(LibraryRow, props);
  return { ...rendered, props, row: one(rendered.target, '.dl-row') };
}

describe('LibraryRow', () => {
  it('lays out the number, the switch, the picture, the name with the line under it, and what can be done', () => {
    const actions = createRawSnippet(() => ({ render: () => '<button class="update">Update</button>' }));
    const { row } = setup({ actions, menu: { label: 'More actions', items: [{ label: 'Delete', icon: Trash, onchoose: vi.fn() }] } });
    expect(row.tabIndex).toBe(0);
    expect(row.getAttribute('role')).toBe('group');
    expect(document.getElementById(row.getAttribute('aria-labelledby') ?? '')?.textContent).toBe('Faun Celeste');
    expect(one(row, '.dl-row__number').textContent).toBe('3');
    expect(one(row, 'button.dl-row__grip').getAttribute('aria-label')).toBe('Reorder Faun Celeste, position 3 of 12');
    expect(one<HTMLInputElement>(row, '.dl-switch input').checked).toBe(true);
    expect(one(row, 'img.dl-row__thumb').getAttribute('alt')).toBe('');
    expect(one(row, '.dl-row__name').textContent).toBe('Faun Celeste');
    expect(one(row, '.dl-row__sub').textContent).toBe('basilisken, v1, 2 files');
    expect(one(row, '.dl-row__actions .update')).toBeTruthy();
    expect(one(row, '.dl-row__actions [aria-haspopup="menu"]').getAttribute('aria-label')).toBe('More actions');
  });

  it('says in the same line what the user should know, in its colour', () => {
    const { row } = setup({
      notes: [
        { text: 'Files damaged', kind: 'danger' },
        { text: 'Covers Goth Ivy', kind: 'warning' },
      ],
    });
    expect(all(row, '.dl-row__sub .dl-row__note').map((note) => note.textContent)).toEqual(['Files damaged', 'Covers Goth Ivy']);
    expect(one(row, '.dl-row__note--danger').textContent).toBe('Files damaged');
  });

  it('has neither a number nor a handle in a list without an order', () => {
    const { row } = setup({ number: undefined, gripLabel: undefined });
    expect(row.querySelector('.dl-row__grip, .dl-row__number')).toBeNull();
  });

  it('shows the local-mod placeholder instead of a thumbnail', () => {
    const { row } = setup({ thumb: null, local: true });
    expect(row.querySelector('img')).toBeNull();
    expect(one(row, '.dl-row__thumb svg')).toBeTruthy();
  });

  it('dims its content when off in this profile and flips with the toggle', () => {
    const ontoggle = vi.fn();
    const { row, props } = setup({ enabled: false, ontoggle });
    expect(row.classList).toContain('is-off');
    click(one(row, '.dl-switch input'));
    expect(ontoggle).toHaveBeenCalledWith(true);
    props.enabled = true;
    flushSync();
    expect(row.classList).not.toContain('is-off');
  });

  it('shows that a change is on its way', () => {
    const { row } = setup({ busy: true });
    expect(row.getAttribute('aria-busy')).toBe('true');
    expect(one(row, '.dl-switch').getAttribute('aria-busy')).toBe('true');
  });

  it('shows the error, selected, grabbed and dragging looks', () => {
    const { row, props } = setup({ error: true, selected: true });
    expect(row.classList).toContain('is-error');
    expect(row.classList).toContain('is-selected');
    props.grabbed = true;
    props.dragging = true;
    flushSync();
    expect(row.classList).toContain('is-grabbed');
    expect(row.classList).toContain('is-dragging');
    expect(one(row, '.dl-row__grip').getAttribute('aria-pressed')).toBe('true');
  });

  it('disables the toggle with a reason when changes cannot be applied', () => {
    const { row } = setup({ toggleDisabled: true, toggleTitle: 'Deadlock was not found' });
    expect(one<HTMLInputElement>(row, '.dl-switch input').disabled).toBe(true);
    expect(one(row, '.dl-switch').hasAttribute('title')).toBe(false);
    expect(hoverTooltip(one(row, '.dl-switch'))).toBe('Deadlock was not found');
  });

  it('reorders by keyboard: Space picks up, arrows move, Space drops, Esc cancels', () => {
    const ongrab = vi.fn();
    const onmove = vi.fn();
    const ondrop = vi.fn();
    const oncancel = vi.fn();
    const { row, props } = setup({ ongrab, onmove, ondrop, oncancel });
    const grip = one(row, '.dl-row__grip');
    expect(keydown(grip, ' ')).toBe(false);
    expect(ongrab).toHaveBeenCalledOnce();
    props.grabbed = true;
    flushSync();
    expect(keydown(grip, 'ArrowDown')).toBe(false);
    expect(keydown(grip, 'ArrowUp')).toBe(false);
    expect(onmove.mock.calls).toEqual([[1], [-1]]);
    keydown(grip, 'Enter');
    expect(ondrop).toHaveBeenCalledOnce();
    keydown(grip, 'Escape');
    expect(oncancel).toHaveBeenCalledOnce();
  });

  it('moves one step with Alt+arrows without picking up, from the grip or the row', () => {
    const onmove = vi.fn();
    const { row } = setup({ onmove });
    keydown(one(row, '.dl-row__grip'), 'ArrowUp', { altKey: true });
    keydown(row, 'ArrowDown', { altKey: true });
    expect(onmove.mock.calls).toEqual([[-1], [1]]);
    // Plain arrows on a row that is not picked up belong to the list.
    expect(keydown(row, 'ArrowDown')).toBe(true);
  });

  it('opens the details with Enter on the row itself or a click anywhere on it', () => {
    const onopen = vi.fn();
    const { row } = setup({ onopen });
    keydown(row, 'Enter');
    expect(onopen).toHaveBeenCalledOnce();
    keydown(one(row, '.dl-switch input'), 'Enter');
    expect(onopen).toHaveBeenCalledOnce();
    click(one(row, '.dl-row__name'));
    click(one(row, '.dl-row__thumb'));
    click(row);
    expect(onopen).toHaveBeenCalledTimes(4);
  });

  it('leaves the switch, the handle, the buttons and the menu their own clicks', async () => {
    const onopen = vi.fn();
    const remove = vi.fn();
    const actions = createRawSnippet(() => ({ render: () => '<button class="update"><span>Update</span></button>' }));
    const { row } = setup({ onopen, actions, menu: { label: 'More actions', items: [{ label: 'Delete', icon: Trash, onchoose: remove }] } });
    click(one(row, '.dl-switch input'));
    click(one(row, '.dl-switch__track'));
    click(one(row, '.dl-row__grip'));
    click(one(row, '.update span'));
    click(one(row, '[aria-haspopup="menu"]'));
    await vi.waitFor(() => expect(document.activeElement?.textContent).toContain('Delete'));
    click(one(row, '[role="presentation"]'));
    click(one(row, '[aria-haspopup="menu"]'));
    click(one(row, '[role="menuitem"]'));
    expect(remove).toHaveBeenCalledOnce();
    expect(onopen).not.toHaveBeenCalled();
  });

  it('takes its controls out of the tab order when another row holds the list tab stop', () => {
    const { row } = setup({ tabindex: -1, menu: { label: 'More actions', items: [] } });
    expect(row.tabIndex).toBe(-1);
    expect(one(row, '.dl-row__grip').tabIndex).toBe(-1);
    expect(one(row, '.dl-switch input').tabIndex).toBe(-1);
    expect(one(row, '[aria-haspopup="menu"]').tabIndex).toBe(-1);
  });

  it('switches the mod on or off with Space on the row itself (decision 216)', () => {
    const ontoggle = vi.fn();
    const { row, props } = setup({ ontoggle });
    expect(keydown(row, ' ')).toBe(false);
    expect(ontoggle.mock.calls).toEqual([[false]]);
    // Space on a control inside the row belongs to that control.
    keydown(one(row, '.dl-row__grip'), ' ', { altKey: true });
    expect(ontoggle).toHaveBeenCalledOnce();
    props.toggleDisabled = true;
    flushSync();
    keydown(row, ' ');
    expect(ontoggle).toHaveBeenCalledOnce();
  });
});

describe('RowVariant', () => {
  it('switches variants with native radios and shows remote ones as links to the mod page', () => {
    const onselect = vi.fn();
    const { target } = render(RowVariant, {
      name: 'Crimson',
      size: '2.2 MB',
      hint: 'Select to switch',
      group: 'faun',
      checked: false,
      onselect,
    });
    const radio = one<HTMLInputElement>(target, 'label.dl-variant input.dl-variant__radio');
    expect(radio.type).toBe('radio');
    expect(radio.name).toBe('faun');
    click(radio);
    expect(onselect).toHaveBeenCalledOnce();
    const active = render(RowVariant, { name: 'Bubblegum', size: '8 MB', group: 'faun', checked: true, activeLabel: 'Active' });
    expect(one(active.target, '.dl-badge--active').textContent).toBe('Active');
    const remote = render(RowVariant, {
      name: 'Base · Leather',
      size: 'On GameBanana',
      group: 'faun',
      remote: { label: 'Mod page', href: '#/mod/652300' },
    });
    const row = one(remote.target, '.dl-variant--remote');
    expect(row.querySelector('input')).toBeNull();
    expect(one<HTMLAnchorElement>(row, 'a.dl-btn.dl-btn--sm').getAttribute('href')).toBe('#/mod/652300');
  });
});
