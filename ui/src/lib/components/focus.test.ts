import { describe, expect, it } from 'vitest';
import { layerOpen } from './focus';

function page(html: string): void {
  document.body.innerHTML = `<main><input type="search" /></main>${html}`;
}

describe('layerOpen: something over the page has the keyboard', () => {
  it('is false on the bare page and beside a panel that is not modal', () => {
    page('');
    expect(layerOpen()).toBe(false);
    page('<div role="dialog" aria-label="Pending changes"></div>');
    expect(layerOpen()).toBe(false);
  });

  it('is true while a dialog, an open menu or the sidebar over the page is there', () => {
    page('<div role="alertdialog" aria-modal="true"></div>');
    expect(layerOpen()).toBe(true);
    page('<div class="dl-menu" role="listbox"></div>');
    expect(layerOpen()).toBe(true);
    page('<nav class="dl-sidebar dl-sidebar--overlay"></nav>');
    expect(layerOpen()).toBe(true);
  });
});
