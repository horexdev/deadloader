import { afterEach, describe, expect, it } from 'vitest';
import { regionSwitch } from './regions';

function page(): { sidebar: HTMLElement; content: HTMLElement } {
  document.body.innerHTML = `
    <nav id="side"><button id="collapse">c</button><a id="catalog" href="#/catalog">Catalog</a
      ><a id="library" href="#/library" aria-current="page">Library</a><button id="play">Play</button></nav>
    <main id="main" tabindex="-1"><button id="add">Add</button><div id="row" tabindex="0">row</div></main>`;
  return {
    sidebar: document.getElementById('side') as HTMLElement,
    content: document.getElementById('main') as HTMLElement,
  };
}

function f6(init: KeyboardEventInit = {}): KeyboardEvent {
  return new KeyboardEvent('keydown', { key: 'F6', cancelable: true, ...init });
}

afterEach(() => {
  document.body.innerHTML = '';
});

describe('F6 between the sidebar and the page (decision 224)', () => {
  it('goes to the current area’s item in the sidebar, and back to where the focus was in the page', () => {
    const { sidebar, content } = page();
    const press = regionSwitch(() => ({ sidebar, content }));
    document.getElementById('row')?.focus();
    const event = f6();
    press(event);
    expect(event.defaultPrevented).toBe(true);
    expect(document.activeElement?.id).toBe('library');
    press(f6());
    expect(document.activeElement?.id).toBe('row');
  });

  it('remembers the place in the sidebar too', () => {
    const { sidebar, content } = page();
    const press = regionSwitch(() => ({ sidebar, content }));
    document.getElementById('play')?.focus();
    press(f6());
    expect(document.activeElement?.id).toBe('add');
    press(f6());
    expect(document.activeElement?.id).toBe('play');
  });

  it('starts from the page’s first control when nothing was focused there, or the page itself when it has none', () => {
    const { sidebar, content } = page();
    const press = regionSwitch(() => ({ sidebar, content }));
    document.getElementById('catalog')?.focus();
    press(f6());
    expect(document.activeElement?.id).toBe('add');
    content.innerHTML = '<p>Nothing here</p>';
    document.getElementById('catalog')?.focus();
    press(f6());
    expect(document.activeElement).toBe(content);
  });

  it('forgets a remembered element that is gone', () => {
    const { sidebar, content } = page();
    const press = regionSwitch(() => ({ sidebar, content }));
    document.getElementById('row')?.focus();
    press(f6());
    document.getElementById('row')?.remove();
    press(f6());
    expect(document.activeElement?.id).toBe('add');
  });

  it('leaves other keys, key combinations and an open dialog alone', () => {
    const { sidebar, content } = page();
    const press = regionSwitch(() => ({ sidebar, content }));
    document.getElementById('row')?.focus();
    const other = new KeyboardEvent('keydown', { key: 'F5', cancelable: true });
    press(other);
    const combo = f6({ ctrlKey: true });
    press(combo);
    expect(other.defaultPrevented || combo.defaultPrevented).toBe(false);
    const dialog = document.createElement('div');
    dialog.setAttribute('aria-modal', 'true');
    document.body.append(dialog);
    const blocked = f6();
    press(blocked);
    expect(blocked.defaultPrevented).toBe(false);
    expect(document.activeElement?.id).toBe('row');
  });
});
