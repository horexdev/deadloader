import { describe, expect, it } from 'vitest';
import { dropIndex, indexAt, layout, rowsIn, scrollFor, visible } from './vlist';

const none = new Map<number, number>();

describe('lists of blocks', () => {
  it('stack with gaps and taller measured blocks', () => {
    const at = layout(4, new Map([[1, 150]]), 56, 4);
    expect(at.tops).toEqual([0, 60, 214, 274]);
    expect(at.total).toBe(330);
    expect(layout(0, none, 56, 4)).toEqual({ tops: [], total: 0 });
  });

  it('draw only what intersects the viewport, plus overscan', () => {
    const at = layout(10_000, none, 56, 4);
    expect(visible(at, 6000, 600, 2)).toEqual({ start: 98, end: 112 });
    expect(visible(at, 0, 0, 2)).toEqual({ start: 0, end: 2 });
  });

  it('find the item at a height', () => {
    const at = layout(3, none, 56, 4);
    expect(indexAt(at, 0)).toBe(0);
    expect(indexAt(at, 59)).toBe(0);
    expect(indexAt(at, 60)).toBe(1);
    expect(indexAt(at, 9999)).toBe(2);
  });
});

describe('a section of library rows', () => {
  it('draws the rows in view, plus overscan, counted from where the section begins', () => {
    expect(rowsIn(300, 56, 5600, 560, 2)).toEqual({ start: 98, end: 112 });
    // The section begins 280 px below the top of the view.
    expect(rowsIn(300, 56, -280, 560, 2)).toEqual({ start: 0, end: 7 });
    expect(rowsIn(3, 56, 0, 560, 2)).toEqual({ start: 0, end: 3 });
  });

  it('draws none of a section that is far above or below the view', () => {
    expect(rowsIn(300, 56, -2000, 560, 2)).toEqual({ start: 0, end: 0 });
    expect(rowsIn(3, 56, 4000, 560, 2)).toEqual({ start: 3, end: 3 });
    expect(rowsIn(0, 56, 0, 560, 2)).toEqual({ start: 0, end: 0 });
  });

  it('drops a dragged row where the pointer passes the middle of the others', () => {
    // Row 3 dragged up: the middle of row 1 is at 84.
    expect(dropIndex(4, 56, 3, 80)).toBe(1);
    expect(dropIndex(4, 56, 3, 0)).toBe(0);
    expect(dropIndex(4, 56, 0, 500)).toBe(3);
    expect(dropIndex(4, 56, 0, 100)).toBe(1);
  });

  it('scrolls just enough to show a row', () => {
    expect(scrollFor(0, 56, 300, 200)).toBe(0);
    expect(scrollFor(560, 56, 0, 200)).toBe(416);
    expect(scrollFor(112, 56, 100, 200)).toBe(100);
  });
});
