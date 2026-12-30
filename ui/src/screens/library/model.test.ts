import { describe, expect, it } from 'vitest';
import type { ModView, UpdateReport } from '../../lib/api';
import {
  cameraRepair,
  contextOf,
  oldCamera,
  byFolder,
  counts,
  filesInUse,
  fileLabel,
  heroName,
  matches,
  modVersion,
  moved,
  neighbour,
  pairs,
  parts,
  place,
  sections,
  targetIndex,
  variantNames,
  versionText,
  undoPart,
} from './model';

function mod(id: string, over: Partial<ModView> = {}): ModView {
  return {
    id,
    name: `Mod ${id}`,
    author: 'nyx',
    source: { kind: 'gamebanana', section: 'mod', mod_id: 1 },
    enabled: true,
    files: [
      {
        id: `${id}-1`,
        remote_file_id: null,
        archive_name: `${id}_ab12f.zip`,
        inner_path: 'pak01_dir.vpk',
        version: '1',
        len: 10,
        damaged: false,
        newer_in_library: null,
        camera: null,
        repaired_from: null,
      },
    ],
    variant_groups: [],
    add_ons: [[`${id}-1`, true]],
    bytes: 10,
    pending: false,
    in_game: null,
    ...over,
  };
}

const faun = mod('faun', {
  files: ['pink', 'red'].map((c) => ({
    id: `faun-${c}`,
    remote_file_id: null,
    archive_name: `faunceleste_${c}_5027e.rar`,
    inner_path: 'pak01_dir.vpk',
    version: 'v1',
    len: 5,
    damaged: false,
    newer_in_library: null,
    camera: null,
    repaired_from: null,
  })),
  variant_groups: [{ files: ['faun-pink', 'faun-red'], active: ['faun-red'] }],
  add_ons: [],
});

const report: UpdateReport = {
  checks: [{ mod_id: 'b', status: { kind: 'update_available', version: '2', date_updated: null, replaced: [], kept: [], others: [], posts: [] } }],
  available: 1,
  stopped: null,
};

const overlap = (winner: string, loser: string) => ({
  winner_mod: winner,
  winner_file: `${winner}-1`,
  loser_mod: loser,
  loser_file: `${loser}-1`,
  paths: ['models/x/y.vmdl_c'],
});

const ctx = contextOf([overlap('a', 'b')], report);

describe('library model', () => {
  it('counts what each filter shows', () => {
    const mods = [mod('a'), mod('b'), mod('c', { enabled: false })];
    expect(counts(mods, ctx)).toEqual({ all: 3, updates: 1, overlaps: 2 });
    expect(mods.filter((m) => matches(m, 'updates', '', ctx)).map((m) => m.id)).toEqual(['b']);
    expect(mods.filter((m) => matches(m, 'overlaps', '', ctx)).map((m) => m.id)).toEqual(['a', 'b']);
  });

  it('searches the name, the author, the files and the words the row adds', () => {
    const a = mod('a');
    expect(matches(a, 'all', ' MOD A', ctx)).toBe(true);
    expect(matches(a, 'all', 'nyx', ctx)).toBe(true);
    expect(matches(a, 'all', 'a_ab12f', ctx)).toBe(true);
    const local = mod('l', { source: { kind: 'local', imported_from: null }, author: null });
    expect(matches(local, 'all', 'nyx', ctx)).toBe(false);
    expect(matches(local, 'all', 'your pc', ctx)).toBe(false);
    expect(matches(local, 'all', 'your pc', ctx, 'Added from your PC')).toBe(true);
  });

  it('says for each mod whom it covers and who covers it, each once', () => {
    const { overlaps } = contextOf([overlap('a', 'b'), overlap('a', 'b'), overlap('a', 'c'), overlap('b', 'c')], null);
    expect(overlaps.get('a')).toEqual({ covers: ['b', 'c'], coveredBy: [] });
    expect(overlaps.get('b')).toEqual({ covers: ['c'], coveredBy: ['a'] });
    expect(overlaps.get('c')).toEqual({ covers: [], coveredBy: ['a', 'b'] });
    expect(overlaps.has('d')).toBe(false);
  });

  it('names files after their archive, or their folder inside a shared one', () => {
    expect(fileLabel(faun, 'faun-red')).toBe('faunceleste_red');
    const shared = mod('m', {
      files: ['pink', 'blue'].map((c) => ({
        id: `m-${c}`,
        remote_file_id: null,
        archive_name: 'haze.zip',
        inner_path: `${c}/pak01_dir.vpk`,
        version: null,
        len: 1,
        damaged: false,
        newer_in_library: null,
        camera: null,
        repaired_from: null,
      })),
    });
    expect(fileLabel(shared, 'm-blue')).toBe('blue');
    expect(fileLabel(mod('a'), 'a-1')).toBe('a');
  });

  it('writes versions as v1 and knows variants and add-ons', () => {
    expect(versionText('1')).toBe('v1');
    expect(versionText('V2')).toBe('V2');
    expect(versionText(null)).toBeNull();
    expect(modVersion(faun)).toBe('v1');
    expect(variantNames(faun)).toEqual(['faunceleste_red']);
    expect(filesInUse(faun)).toBe(1);
    const [group] = faun.variant_groups;
    const both = { ...faun, variant_groups: [{ files: group?.files ?? [], active: ['faun-red', 'faun-pink'] }] };
    expect(variantNames(both)).toEqual(['faunceleste_red', 'faunceleste_pink']);
    expect(parts(both).main).toEqual(['faun-red', 'faun-pink']);
    expect(filesInUse(both)).toBe(2);
    // The profile uses nothing of it: it would start with the first. With a part on, none is on.
    const none = { ...faun, variant_groups: [{ files: group?.files ?? [], active: [] }] };
    expect(variantNames(none)).toEqual(['faunceleste_pink']);
    expect(variantNames({ ...none, add_ons: [['m-1', true]] })).toEqual([]);
    const withAddOn = mod('m', {
      add_ons: [
        ['m-1', true],
        ['m-2', true],
      ],
    });
    expect(parts(withAddOn)).toEqual({ main: ['m-1'], addOns: [['m-2', true]] });
    expect(filesInUse(withAddOn)).toBe(2);
  });

  it('takes the first part that is on for the main file, and the rest can be switched', () => {
    const m = mod('m', {
      add_ons: [
        ['m-1', false],
        ['m-2', true],
        ['m-3', false],
      ],
    });
    expect(parts(m)).toEqual({ main: ['m-2'], addOns: [['m-1', false], ['m-3', false]] });
    const unused = mod('m', { add_ons: [['m-1', false], ['m-2', false]] });
    expect(parts(unused).main).toEqual(['m-1']);
  });

  it('takes back switching a part by what was in use before', () => {
    const m = (on: boolean[], enabled = true) => mod('m', { enabled, add_ons: on.map((x, i) => [`m-${i + 1}`, x]) });
    // Another part was on, whether the mod itself is on or off.
    expect(undoPart(m([true, false]), 'm-2', true)).toEqual({ part: false });
    expect(undoPart(m([true, false], false), 'm-2', true)).toEqual({ part: false });
    expect(undoPart(m([true, true]), 'm-2', false)).toEqual({ part: true });
    // The profile used no file of the mod: switching the part on brought the whole mod.
    expect(undoPart(m([false, false], false), 'm-2', true)).toEqual({ enabled: false });
    // The last part went off with the mod, which still remembers it.
    expect(undoPart(m([false, true]), 'm-2', false)).toEqual({ enabled: true });
    expect(undoPart(m([false, true], false), 'm-2', false)).toEqual({ enabled: false });
    const both = { ...faun, variant_groups: [{ files: ['faun-pink', 'faun-red'], active: ['faun-red', 'faun-pink'] }] };
    expect(undoPart(both, 'faun-red', false)).toEqual({ part: true });
    expect(undoPart(faun, 'faun-red', false)).toEqual({ enabled: true });
  });

  it('moves an item within bounds', () => {
    expect(moved(['a', 'b', 'c'], 2, 0)).toEqual(['c', 'a', 'b']);
    expect(moved(['a', 'b', 'c'], 0, 9)).toEqual(['b', 'c', 'a']);
  });

  it('groups conflicts by pair and paths by folder', () => {
    const merged = pairs([
      ...ctx.conflicts,
      { winner_mod: 'a', winner_file: 'a-2', loser_mod: 'b', loser_file: 'b-1', paths: ['models/x/z.vmdl_c'] },
    ]);
    expect(merged).toEqual([{ winner: 'a', loser: 'b', paths: ['models/x/y.vmdl_c', 'models/x/z.vmdl_c'] }]);
    expect(byFolder(['models/x/y.vmdl_c', 'materials/x/a.vmat_c', 'models/x/z.vmdl_c', 'top.txt'])).toEqual([
      { folder: 'models/x/', files: ['y.vmdl_c', 'z.vmdl_c'] },
      { folder: 'materials/x/', files: ['a.vmat_c'] },
      { folder: '', files: ['top.txt'] },
    ]);
  });
});

describe('moving within a filtered list', () => {
  it('lands next to the shown neighbour in the whole order', () => {
    const all = ['a', 'x', 'b', 'y', 'c'];
    // Only a, b, c are shown; c moved up between a and b.
    expect(targetIndex(all, ['a', 'c', 'b'], 'c')).toBe(2);
    // a moved to the bottom of the shown ones.
    expect(targetIndex(all, ['b', 'c', 'a'], 'a')).toBe(4);
    expect(targetIndex(all, ['c', 'a', 'b'], 'c')).toBe(0);
  });
});

describe('foreign files', () => {
  it('write hero folders as names', () => {
    expect(heroName('haze')).toBe('Haze');
    expect(heroName('lady_geist')).toBe('Lady Geist');
  });
});

describe('the camera of a skin (ADR 0010)', () => {
  function skin(camera: 'old' | 'current'): ModView {
    const m = mod('skin');
    m.files = m.files.map((f) => ({ ...f, camera }));
    return m;
  }

  /** The original with the old camera, kept as the older version, and the repaired copy in use. */
  function repaired(): ModView {
    const m = skin('old');
    const [original] = m.files.map((f) => ({ ...f, newer_in_library: 'skin-2' }));
    if (!original) {
      throw new Error('the fixture has a file');
    }
    m.files = [
      original,
      { ...original, id: 'skin-2', camera: 'current', newer_in_library: null, repaired_from: original.id },
    ];
    m.add_ons = [['skin-2', true]];
    m.variant_groups = [];
    return m;
  }

  it('finds the file in use that has the old camera', () => {
    const m = skin('old');
    expect(oldCamera(m)?.id).toBe('skin-1');
    expect(cameraRepair(m)).toBeNull();
  });

  it('says nothing about a skin built for the current game', () => {
    const m = skin('current');
    expect(oldCamera(m)).toBeNull();
  });

  it('after a repair the copy is in use: no warning, and the copy is known as a repair', () => {
    const m = repaired();
    expect(oldCamera(m)).toBeNull();
    expect(cameraRepair(m)?.id).toBe('skin-2');
  });
});

const everything = () => true;
const names = new Intl.Collator('en', { numeric: true, sensitivity: 'base' });

describe('the two sections', () => {
  const a = mod('a');
  const b = mod('b');
  const c = mod('c');
  const x = mod('x', { enabled: false, name: 'zebra 10' });
  const y = mod('y', { enabled: false, name: 'Zebra 9' });
  const ids = (list: { mod: ModView }[]) => list.map((row) => row.mod.id);
  const off = (m: ModView): ModView => ({ ...m, enabled: false });
  const on = (m: ModView): ModView => ({ ...m, enabled: true });

  it('keep the profile’s order for the mods that are on, with their numbers, and sort the rest by name', () => {
    const mods = [a, x, b, y, c];
    const rows = sections(mods, place(mods, everything, '', false, null), names);
    expect(ids(rows.on)).toEqual(['a', 'b', 'c']);
    expect(rows.on.map((row) => row.number)).toEqual([1, 2, 3]);
    expect(ids(rows.off)).toEqual(['y', 'x']);
  });

  it('number a mod by its place among all that are on, also when a search hides the others', () => {
    const mods = [a, x, b, c];
    const rows = sections(mods, place(mods, (m) => m.id === 'c', 'c', false, null), names);
    expect(rows.on.map((row) => [row.mod.id, row.number])).toEqual([['c', 3]]);
    expect(rows.off).toEqual([]);
  });

  it('keep a mod where it was switched, with its number, until the list is left', () => {
    const before = place([a, b, c, x], everything, '', false, null);
    const mods = [a, off(b), c, on(x)];
    const held = place(mods, everything, '', true, before);
    const rows = sections(mods, held, names);
    expect(rows.on.map((row) => [row.mod.id, row.number])).toEqual([['a', 1], ['b', 2], ['c', 3]]);
    expect(ids(rows.off)).toEqual(['x']);
    const left = sections(mods, place(mods, everything, '', false, held), names);
    expect(ids(left.on)).toEqual(['a', 'c', 'x']);
    expect(ids(left.off)).toEqual(['b']);
  });

  it('keep a row the filter no longer matches until the list is left, or the filter changes', () => {
    const overlapping = (m: ModView) => m.enabled;
    const before = place([a, b], overlapping, 'overlaps', false, null);
    const mods = [a, off(b)];
    expect([...place(mods, overlapping, 'overlaps', true, before).of.keys()]).toEqual(['a', 'b']);
    expect([...place(mods, overlapping, 'overlaps', false, before).of.keys()]).toEqual(['a']);
    expect([...place(mods, overlapping, 'all', true, before).of.keys()]).toEqual(['a']);
  });

  it('take in what appears meanwhile and let go of what was deleted', () => {
    const before = place([a, b], everything, '', false, null);
    expect([...place([b, c], everything, '', true, before).of.keys()]).toEqual(['b', 'c']);
  });
});

describe('after a deletion', () => {
  it('the next one follows, the one before when it was the last, none when it was the only one', () => {
    expect(neighbour(['a', 'b', 'c'], 'b')).toBe('c');
    expect(neighbour(['a', 'b', 'c'], 'c')).toBe('b');
    expect(neighbour(['a'], 'a')).toBeNull();
    expect(neighbour(['a'], 'z')).toBeNull();
  });
});
