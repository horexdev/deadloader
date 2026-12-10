// The product name is set apart wherever a translated text is shown as text (decisions 193, 211); what a screen
// reader or Windows reads (aria-label and other attributes) stays a plain string.

import Settings from '@lucide/svelte/icons/settings';
import { describe, expect, it, vi } from 'vitest';
import Button from './components/Button.svelte';
import ErrorDialog from './components/ErrorDialog.svelte';
import FieldError from './components/FieldError.svelte';
import Tooltip from './components/Tooltip.svelte';
import { all, one, render } from './test/render';

const brands = (target: Element): string[] => all(target, '.dl-brand').map((span) => span.textContent ?? '');

describe('the product name in shared components', () => {
  it('is set apart in a button’s label, and the text stays whole', () => {
    const { target } = render(Button, { label: 'Check for deadloader update' });
    expect(brands(target)).toEqual(['deadloader']);
    expect(one(target, '.dl-btn__label').textContent).toBe('Check for deadloader update');
  });

  it('stays plain in the accessible name of an icon-only button', () => {
    const { target } = render(Button, { label: 'About deadloader', icon: Settings, iconOnly: true });
    expect(one(target, 'button').getAttribute('aria-label')).toBe('About deadloader');
    expect(brands(target)).toEqual([]);
  });

  it('is set apart in the error under a field', () => {
    const { target } = render(FieldError, { id: 'e1', message: 'deadloader can’t save its data.' });
    expect(brands(target)).toEqual(['deadloader']);
    expect(one(target, '.dl-field__error').textContent).toBe('deadloader can’t save its data.');
  });

  it('is set apart in a tooltip and in its second line', () => {
    const { target } = render(Tooltip, { id: 't1', text: 'Close deadloader', sub: 'deadloader keeps your mods.' });
    expect(brands(target)).toEqual(['deadloader', 'deadloader']);
  });

  it('is set apart in a link action of the error dialog', () => {
    const { target } = render(ErrorDialog, {
      what: 'Something went wrong.',
      why: 'A newer version reads this file.',
      todo: 'Update and try again.',
      labels: {
        close: 'Close',
        closeEsc: 'Close (Esc)',
        details: 'Details',
        detailsLog: 'Details · log entry',
        copy: 'Copy',
        copied: 'Copied',
        openActivity: 'Open in Activity',
      },
      onclose: vi.fn(),
      actions: [{ label: 'Check for deadloader update', place: 'primary', href: '#/settings/general', icon: Settings }],
    });
    expect(brands(one(target, '.dl-dialog__foot a.dl-btn'))).toEqual(['deadloader']);
  });

  it('leaves file names and addresses alone', () => {
    const { target } = render(Button, { label: 'Open deadloader-data' });
    expect(brands(target)).toEqual([]);
  });
});
