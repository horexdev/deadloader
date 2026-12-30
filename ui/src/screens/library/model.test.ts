import { describe, expect, it } from 'vitest';
import type { ModView, UpdateReport } from '../../lib/api';
import {
  badges,
  cameraRepair,
  oldCamera,
  byFolder,
  conflictRole,
  counts,
  fileLabel,
  heroName,
  matches,
  modVersion,
  moved,
  pairs,
  parts,
  partsKind,
  targetIndex,
  variantName,
  versionText,
  type Context,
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
  variant_groups: [{ files: ['faun-pink', 'faun-red'], active: 'faun-red' }],
  add_ons: [],
});

const report: UpdateReport = {
  checks: [{ mod_id: 'b', status: { kind: 'update_available', version: '2', date_updated: null, replaced: [], kept: [], others: [], posts: [] } }],
  available: 1,
  stopped: null,
};

const ctx: Context = {
  conflicts: [{ winner_mod: 'a', winner_file: 'a-1', loser_mod: 'b', loser_file: 'b-1', paths: ['models/x/y.vmdl_c'] }],
  updates: report,
};

describe('library model', () => {
  it('counts and filters the tabs and the search', () => {
    const local = mod('l', { source: { kind: 'local', imported_from: null }, enabled: false, author: null });
    const mods = [mod('a'), mod('b'), local];
    expect(counts(mods, ctx)).toEqual({ all: 3, enabled: 2, disabled: 1, updates: 1, conflicts: 2, local: 1 });
    expect(matches(mods[0] as ModView, 'all', 'MOD A', ctx)).toBe(true);
    expect(matches(mods[0] as ModView, 'all', 'nyx', ctx)).toBe(true);
    expect(matches(local, 'all', 'nyx', ctx)).toBe(false);
  });

  it('says who wins a conflict', () => {
    expect(conflictRole('a', ctx.conflicts)).toBe('wins');
    expect(conflictRole('b', ctx.conflicts)).toBe('loses');
    expect(conflictRole('c', ctx.conflicts)).toBeNull();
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
    expect(variantName(faun)).toBe('faunceleste_red');
    expect(partsKind(faun)).toBe('variants');
    expect(partsKind(mod('a'))).toBeNull();
    const withAddOn = mod('m', {
      add_ons: [
        ['m-1', true],
        ['m-2', true],
      ],
    });
    expect(parts(withAddOn)).toEqual({ main: ['m-1'], addOns: [['m-2', true]] });
    expect(partsKind(withAddOn)).toBe('addons');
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
  });

  it('lists badges by importance; conflicts only for enabled mods', () => {
    const b = mod('b', { pending: true, in_game: { copied: true, bytes: 10 } });
    expect(badges(b, ctx)).toEqual(['pending', 'update', 'loses', 'copied']);
    expect(badges(mod('a', { enabled: false }), ctx)).toEqual([]);
    expect(badges(faun, ctx)).toEqual(['variants']);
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
  const ctx: Context = { conflicts: [], updates: null };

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

  it('finds the file in use that has the old camera, and marks the row', () => {
    const m = skin('old');
    expect(oldCamera(m)?.id).toBe('skin-1');
    expect(cameraRepair(m)).toBeNull();
    expect(badges(m, ctx)).toContain('camera');
  });

  it('says nothing about a skin built for the current game', () => {
    const m = skin('current');
    expect(oldCamera(m)).toBeNull();
    expect(badges(m, ctx)).not.toContain('camera');
  });

  it('after a repair the copy is in use: no warning, and the copy is known as a repair', () => {
    const m = repaired();
    expect(oldCamera(m)).toBeNull();
    expect(cameraRepair(m)?.id).toBe('skin-2');
    expect(badges(m, ctx)).not.toContain('camera');
  });

  it('puts the camera badge right after the ones about damage and waiting changes', () => {
    const m = skin('old');
    m.pending = true;
    m.files = m.files.map((f) => ({ ...f, damaged: true }));
    m.source = { kind: 'local', imported_from: null };
    expect(badges(m, ctx).slice(0, 3)).toEqual(['pending', 'damaged', 'camera']);
  });
});
