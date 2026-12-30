import { flushSync } from 'svelte';
import { describe, expect, it } from 'vitest';
import { fire, one, render } from '../test/render';
import ModThumb from './ModThumb.svelte';

function setup(src: string | null | undefined) {
  const props: { src: string | null | undefined } = $state({ src });
  return { ...render(ModThumb, props), props };
}

describe('ModThumb', () => {
  it('shows the picture of a mod, which says nothing to a screen reader: the name stands next to it', () => {
    const { target } = setup('thumbs/1.jpg');
    const img = one<HTMLImageElement>(target, 'img.dl-row__thumb');
    expect(img.getAttribute('src')).toBe('thumbs/1.jpg');
    expect(img.alt).toBe('');
    expect(img.getAttribute('loading')).toBe('lazy');
  });

  it('shows a quiet placeholder for a mod without a picture', () => {
    const { target } = setup(null);
    expect(target.querySelector('img')).toBeNull();
    expect(one(target, '.dl-row__thumb svg')).toBeTruthy();
  });

  it('shows the placeholder when the picture can’t be loaded, and tries another one', () => {
    const { target, props } = setup('thumbs/1.jpg');
    fire(one(target, 'img'), 'error', { bubbles: false });
    expect(target.querySelector('img')).toBeNull();
    expect(one(target, '.dl-row__thumb svg')).toBeTruthy();
    props.src = 'thumbs/2.jpg';
    flushSync();
    expect(one(target, 'img').getAttribute('src')).toBe('thumbs/2.jpg');
  });

  it('is an empty box while it isn’t known yet whether there is a picture', () => {
    const { target } = setup(undefined);
    expect(one(target, '.dl-row__thumb').childElementCount).toBe(0);
  });

  it('is larger where a mod is shown on its own', () => {
    const { target } = render(ModThumb, { src: 'thumbs/1.jpg', large: true });
    expect(one(target, 'img').classList).toContain('is-large');
    const none = render(ModThumb, { src: null, large: true });
    expect(one(none.target, '.dl-row__thumb').classList).toContain('is-large');
  });
});
