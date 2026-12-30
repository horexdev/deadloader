import { flushSync, type ComponentProps } from 'svelte';
import { describe, expect, it, vi } from 'vitest';
import { all, click, fire, hoverTooltip, one, render } from '../test/render';
import components from '../../theme/components.css?raw';
import CatalogCard from './CatalogCard.svelte';

type CardProps = ComponentProps<typeof CatalogCard>;

const base: CardProps = {
  href: '#/mod/652300',
  title: 'Faun Celeste (QUALITY UPDATE)',
  byline: 'basilisken, Skins → Celeste',
  thumb: 'thumbs/00.jpg',
  likes: '221',
  likesLabel: '221 likes',
  date: '3 days ago',
  dateTitle: '11 Oct 2026, 14:20',
};

function setup(extra: Partial<CardProps> = {}) {
  const props: CardProps = $state({ ...base, ...extra });
  const rendered = render(CatalogCard, props);
  return { ...rendered, props, card: one(rendered.target, 'article.dl-card') };
}

describe('CatalogCard', () => {
  it('shows the thumbnail, the title as the card link, the byline and the meta line', () => {
    const { card } = setup();
    const img = one<HTMLImageElement>(card, '.dl-card__thumb img');
    expect(img.getAttribute('src')).toBe('thumbs/00.jpg');
    expect(img.alt).toBe('');
    expect(img.getAttribute('loading')).toBe('lazy');
    const link = one<HTMLAnchorElement>(card, 'h3.dl-card__title a.dl-card__link');
    expect(link.getAttribute('href')).toBe('#/mod/652300');
    expect(link.textContent).toBe('Faun Celeste (QUALITY UPDATE)');
    expect(link.hasAttribute('data-grid-focus')).toBe(true);
    expect(one(card, '.dl-card__author').textContent).toBe('basilisken, Skins → Celeste');
    const meta = one(card, '.dl-card__meta');
    expect(meta.textContent).toContain('221 likes');
    const date = all(meta, ':scope > span')[1];
    expect(date?.textContent).toBe('3 days ago');
    expect(date?.hasAttribute('title')).toBe(false);
    expect(hoverTooltip(date ?? meta)).toBe('11 Oct 2026, 14:20');
  });

  it('falls back to the missing-image box when there is no thumbnail or it fails', () => {
    const none = setup({ thumb: null });
    expect(one(none.card, '.dl-card__thumb-missing svg')).toBeTruthy();
    const failing = setup();
    fire(one(failing.card, '.dl-card__thumb img'), 'error', { bubbles: false });
    expect(failing.card.querySelector('.dl-card__thumb img')).toBeNull();
    expect(one(failing.card, '.dl-card__thumb-missing')).toBeTruthy();
  });

  it('shows a skeleton and a spinner under the thumbnail until it has loaded', () => {
    const { card, props } = setup();
    const thumb = one(card, '.dl-card__thumb');
    expect(thumb.getAttribute('aria-busy')).toBe('true');
    expect(one(thumb, '.dl-skel.dl-skel--thumb')).toBeTruthy();
    expect(one(thumb, '.dl-spinner')).toBeTruthy();
    // The placeholder comes first, so the picture covers it as soon as it has pixels.
    expect(thumb.firstElementChild?.classList).toContain('dl-skel');
    fire(one(thumb, 'img'), 'load', { bubbles: false });
    expect(thumb.hasAttribute('aria-busy')).toBe(false);
    expect(thumb.querySelector('.dl-skel, .dl-spinner')).toBeNull();
    // Another picture (a larger variant after a resize) loads again.
    props.thumb = 'thumbs/00-530.jpg';
    flushSync();
    expect(one(thumb, '.dl-spinner')).toBeTruthy();
  });

  it('keeps the missing-image placeholder, without a spinner, when the thumbnail fails', () => {
    const { card } = setup();
    fire(one(card, '.dl-card__thumb img'), 'error', { bubbles: false });
    expect(one(card, '.dl-card__thumb-missing')).toBeTruthy();
    expect(card.querySelector('.dl-spinner, .dl-skel')).toBeNull();
    expect(one(card, '.dl-card__thumb').hasAttribute('aria-busy')).toBe(false);
  });

  it('tells the page when its thumbnail failed, so the page can be fetched again', () => {
    const onthumberror = vi.fn();
    const { card } = setup({ onthumberror });
    fire(one(card, '.dl-card__thumb img'), 'error', { bubbles: false });
    expect(onthumberror).toHaveBeenCalledTimes(1);
  });

  it('says in words at the end of the last line that the mod is installed, instead of the date', () => {
    const { card, props } = setup({ status: { kind: 'installed', label: 'Installed' } });
    const status = one(card, '.dl-card__meta .dl-card__status');
    expect(status.textContent).toBe('Installed');
    expect(status.classList).toContain('is-installed');
    expect(one(card, '.dl-card__meta').textContent).not.toContain('3 days ago');
    // The picture carries no labels.
    expect(card.querySelector('.dl-card__thumb .dl-badge')).toBeNull();
    props.status = { kind: 'update', label: 'Update available' };
    flushSync();
    expect(one(card, '.dl-card__status').textContent).toBe('Update available');
    expect(one(card, '.dl-card__status').classList).not.toContain('is-installed');
    props.status = undefined;
    flushSync();
    expect(one(card, '.dl-card__meta').textContent).toContain('3 days ago');
  });

  it('keeps the title on one line and shows the whole one in a tooltip when it doesn’t fit', () => {
    const { card } = setup();
    const link = one(card, '.dl-card__link');
    expect(hoverTooltip(link)).toBeNull();
    Object.defineProperty(link, 'scrollWidth', { value: 400 });
    Object.defineProperty(link, 'clientWidth', { value: 196 });
    expect(hoverTooltip(link)).toBe('Faun Celeste (QUALITY UPDATE)');
  });

  it('toggles the favourite as a pressed button', () => {
    const onfavourite = vi.fn();
    const { card, props } = setup({ favourite: false, favouriteLabel: 'Add to favourites', onfavourite });
    const fav = one(card, 'button.dl-card__fav');
    expect(fav.getAttribute('aria-pressed')).toBe('false');
    expect(fav.getAttribute('aria-label')).toBe('Add to favourites');
    click(fav);
    expect(onfavourite).toHaveBeenCalledOnce();
    props.favourite = true;
    flushSync();
    expect(fav.getAttribute('aria-pressed')).toBe('true');
  });

  it('offers quick install as a small solid primary icon button, with busy and retry states', () => {
    const oninstall = vi.fn();
    const { card, props } = setup({ quickInstall: { label: 'Install' }, oninstall });
    const button = one(card, '.dl-card__meta button.dl-card__quick');
    expect(button.classList).toContain('dl-btn--primary');
    expect(button.classList).toContain('dl-btn--icon');
    expect(button.getAttribute('aria-label')).toBe('Install');
    click(button);
    expect(oninstall).toHaveBeenCalledOnce();
    props.quickInstall = { label: 'Installing, 62 %', busy: true };
    props.status = { kind: 'busy', label: 'Installing · 62 %' };
    flushSync();
    expect(one(card, '.dl-card__quick').getAttribute('aria-busy')).toBe('true');
    expect(one(card, '.dl-card__meta').textContent).toContain('Installing · 62 %');
    props.quickInstall = { label: 'Retry', error: true };
    props.error = true;
    flushSync();
    expect(one(card, '.dl-card__quick').dataset['state']).toBe('error');
    expect(card.classList).toContain('is-error');
  });

  it('is dimmed and not openable while offline and not saved', () => {
    const { card } = setup({ offline: 'Offline' });
    expect(card.getAttribute('aria-disabled')).toBe('true');
    const link = one<HTMLAnchorElement>(card, '.dl-card__link');
    expect(link.getAttribute('aria-disabled')).toBe('true');
    const event = new MouseEvent('click', { bubbles: true, cancelable: true });
    link.dispatchEvent(event);
    expect(event.defaultPrevented).toBe(true);
    expect(one(card, '.dl-card__meta').textContent).toContain('Offline');
  });

  it('blurs sensitive thumbnails with the generic label and reveals on click (Enter clicks the link)', () => {
    const onreveal = vi.fn();
    const { card } = setup({
      nsfw: { blurredThumb: 'blur/06_blur.png', label: 'Sensitive content', hint: 'Click to show' },
      onreveal,
      favourite: false,
      favouriteLabel: 'Add to favourites',
    });
    expect(one(card, '.dl-card__thumb').classList).toContain('dl-card__thumb--blurred');
    expect(one<HTMLImageElement>(card, '.dl-card__thumb img').getAttribute('src')).toBe('blur/06_blur.png');
    expect(one(card, '.dl-card__nsfw span').textContent.trim()).toBe('Sensitive content');
    expect(one(card, '.dl-card__nsfw small').textContent).toBe('Click to show');
    expect(card.querySelector('.dl-card__fav')).toBeNull();
    const link = one(card, '.dl-card__link');
    const event = new MouseEvent('click', { bubbles: true, cancelable: true });
    link.dispatchEvent(event);
    expect(event.defaultPrevented).toBe(true);
    expect(onreveal).toHaveBeenCalledOnce();
  });

  it('calls onopen for the link so the page can route without reloading', () => {
    const onopen = vi.fn((event: MouseEvent) => event.preventDefault());
    const { card } = setup({ onopen });
    click(one(card, '.dl-card__link'));
    expect(onopen).toHaveBeenCalledOnce();
  });

  it('opens from the likes and the date too, which lie over its link to have their tooltips', () => {
    const onopen = vi.fn((event: MouseEvent) => event.preventDefault());
    const { card } = setup({ onopen });
    for (const selector of ['.dl-card__likes', '.dl-card__status']) {
      one(card, selector).dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, ctrlKey: true }));
      expect(onopen, selector).toHaveBeenCalledOnce();
      expect(onopen.mock.calls[0]?.[0]).toMatchObject({ ctrlKey: true, target: one(card, '.dl-card__link') });
      onopen.mockClear();
    }
  });

  it('takes its controls out of the tab order when it does not hold the grid tab stop', () => {
    const { card } = setup({ tabindex: -1, favourite: false, favouriteLabel: 'Fav', quickInstall: { label: 'Install' } });
    const tabbable = [one(card, '.dl-card__link'), one(card, '.dl-card__fav'), one(card, '.dl-card__quick')];
    expect(tabbable.map((el) => el.tabIndex)).toEqual([-1, -1, -1]);
  });

  it("shows when the heart is pointed at, like the icon buttons' hover (decision 194)", () => {
    const hover = /\.dl-card__fav:hover[^{]*\{([^}]*)\}/.exec(components)?.[1] ?? '';
    expect(hover).toMatch(/background:\s*var\(--surface-hover\)/);
    expect(hover).not.toMatch(/transform|scale/);
  });
});
