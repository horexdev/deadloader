// What the Library screen derives from the core's library view: the two sections, filters and counts, what overlaps, the
// files a mod uses, the words for its row (version, variant, files), and moving rows. Pure functions; the screen adds
// the texts.

import type { ConflictView, FileView, ModView, UpdateReport, UpdateStatus } from '../../lib/api';

export const FILTERS = ['all', 'updates', 'overlaps'] as const;
export type FilterId = (typeof FILTERS)[number];

/** The other mods that change the same files of the game, by id. */
export interface Overlap {
  /** They come after it: the game uses its files, not theirs. */
  covers: string[];
  coveredBy: string[];
}

/** What the screen knows besides the mods, looked up by mod. */
export interface Context {
  conflicts: ConflictView[];
  updates: UpdateReport | null;
  overlaps: ReadonlyMap<string, Overlap>;
  /** The mods with an update. */
  updatable: ReadonlySet<string>;
}

export function contextOf(conflicts: ConflictView[], updates: UpdateReport | null): Context {
  const overlaps = new Map<string, Overlap>();
  const of = (id: string): Overlap => {
    const known = overlaps.get(id) ?? { covers: [], coveredBy: [] };
    overlaps.set(id, known);
    return known;
  };
  for (const { winner, loser } of pairs(conflicts)) {
    of(winner).covers.push(loser);
    of(loser).coveredBy.push(winner);
  }
  const updatable = (updates?.checks ?? []).filter((c) => c.status.kind === 'update_available').map((c) => c.mod_id);
  return { conflicts, updates, overlaps, updatable: new Set(updatable) };
}

export function isLocal(mod: ModView): boolean {
  return mod.source.kind === 'local';
}

export function updateOf(id: string, updates: UpdateReport | null): UpdateStatus | null {
  return updates?.checks.find((c) => c.mod_id === id)?.status ?? null;
}

export function hasUpdate(id: string, updates: UpdateReport | null): boolean {
  return updateOf(id, updates)?.kind === 'update_available';
}

/** `words`: what the row says besides the name, the author and the files. */
export function matches(mod: ModView, filter: FilterId, query: string, ctx: Context, words = ''): boolean {
  if (filter === 'updates' ? !ctx.updatable.has(mod.id) : filter === 'overlaps' && !ctx.overlaps.has(mod.id)) {
    return false;
  }
  const text = query.trim().toLowerCase();
  return (
    text === '' ||
    [mod.name, mod.author ?? '', words, ...mod.files.map((f) => f.archive_name)].some((part) => part.toLowerCase().includes(text))
  );
}

export function counts(mods: ModView[], ctx: Context): Record<FilterId, number> {
  const of = (filter: FilterId) => mods.filter((mod) => matches(mod, filter, '', ctx)).length;
  return { all: mods.length, updates: of('updates'), overlaps: of('overlaps') };
}

export type Section = 'on' | 'off';

/** The shown mods and the section each is in, under one filter, search and profile (`key`). */
export interface Places {
  key: string;
  of: ReadonlyMap<string, Section>;
}

/**
 * Where each shown mod is. While the list is in use (`inUse`), a mod stays in the section it was in, also when it was
 * switched there or no longer matches; it moves once the list is left. A new `key` starts afresh.
 */
export function place(
  mods: ModView[],
  shows: (mod: ModView) => boolean,
  key: string,
  inUse: boolean,
  before: Places | null,
): Places {
  const kept = inUse && before?.key === key ? before.of : null;
  const of = new Map<string, Section>();
  for (const mod of mods) {
    const section = kept?.get(mod.id) ?? (shows(mod) ? (mod.enabled ? 'on' : 'off') : undefined);
    if (section) {
      of.set(mod.id, section);
    }
  }
  return { key, of };
}

export interface Row {
  mod: ModView;
  /** Its place among the mods that are on; null in the other section. */
  number: number | null;
}

/** The mods that are on in the profile's order, and the others by name. */
export function sections(mods: ModView[], places: Places, names: Intl.Collator): Record<Section, Row[]> {
  const on: Row[] = [];
  const off: Row[] = [];
  let number = 0;
  for (const mod of mods) {
    const section = places.of.get(mod.id);
    if (section === 'on' || (section === undefined && mod.enabled)) {
      number += 1;
    }
    if (section === 'on') {
      on.push({ mod, number });
    } else if (section === 'off') {
      off.push({ mod, number: null });
    }
  }
  return { on, off: off.sort((a, b) => names.compare(a.mod.name, b.mod.name)) };
}

/** What to show instead of `id` once it is gone: the one after it, else the one before. */
export function neighbour(ids: readonly string[], id: string): string | null {
  const at = ids.indexOf(id);
  return at < 0 ? null : (ids[at + 1] ?? ids[at - 1] ?? null);
}

/** The variants that are on, the winning one of a group first; of a mod the profile uses nothing of, the first ones. */
function chosen(mod: ModView): string[] {
  const used = mod.variant_groups.some((g) => g.active.length > 0) || mod.add_ons.some(([, on]) => on);
  return mod.variant_groups.flatMap((g) => (used ? g.active : g.files.slice(0, 1)));
}

/**
 * The main files and the add-ons: with variants, the chosen variants are the main files and every standalone file is
 * an add-on; without, the first standalone file that is on is the main one.
 */
export function parts(mod: ModView): { main: string[]; addOns: [string, boolean][] } {
  const variants = chosen(mod);
  if (variants.length > 0) {
    return { main: variants, addOns: mod.add_ons };
  }
  const main = mod.add_ons.find(([, on]) => on) ?? mod.add_ons[0];
  return { main: main ? [main[0]] : [], addOns: mod.add_ons.filter((part) => part !== main) };
}

/**
 * What takes back switching the file `id` of `mod` (as it was before) on or off: usually the file's own switch. The
 * first file of a mod the profile didn't use brings the whole mod, and the last one goes off with it; then it is the
 * mod's switch.
 */
export function undoPart(mod: ModView, id: string, on: boolean): { part: boolean } | { enabled: boolean } {
  const used = [
    ...mod.variant_groups.flatMap((g) => g.active),
    ...mod.add_ons.filter(([, isOn]) => isOn).map(([f]) => f),
  ];
  if (on && used.length === 0) {
    return { enabled: false };
  }
  if (!on && used.every((f) => f === id)) {
    return { enabled: mod.enabled };
  }
  return { part: !on };
}

export function file(mod: ModView, id: string): FileView | undefined {
  return mod.files.find((f) => f.id === id);
}

/** The groups with more than one file: the mod's variants. */
export function variantGroups(mod: ModView) {
  return mod.variant_groups.filter((g) => g.files.length > 1);
}

/** How many of its files the mod puts into the game. */
export function filesInUse(mod: ModView): number {
  return inUse(mod).size;
}

function stem(name: string): string {
  const base = name.split(/[\\/]/).pop() ?? name;
  return base.replace(/\.[^.]+$/, '');
}

/**
 * A file's name for people: its archive without the extension and GameBanana's `_xxxxx` suffix; when several files
 * of the mod come from the same archive, the folder or name inside it.
 */
export function fileLabel(mod: ModView, id: string): string {
  const f = file(mod, id);
  if (!f) {
    return id;
  }
  const shared = mod.files.filter((o) => o.archive_name === f.archive_name).length > 1;
  if (shared) {
    const inner = f.inner_path.split('/').filter(Boolean);
    const folder = inner.length > 1 ? inner[inner.length - 2] : undefined;
    return folder ?? stem(f.inner_path);
  }
  return stem(f.archive_name).replace(/_[0-9a-f]{5}$/i, '');
}

/** "v1" from the version GameBanana lists ("1", "v2", "2.0"), or null. */
export function versionText(version: string | null | undefined): string | null {
  const v = version?.trim();
  if (!v) {
    return null;
  }
  return /^v/i.test(v) ? v : `v${v}`;
}

/** The version of the mod's main file. */
export function modVersion(mod: ModView): string | null {
  const main = parts(mod).main[0];
  return versionText(main ? file(mod, main)?.version : null);
}

/** The names of the variants that are on, the winning one first: of the group with several, else of the first group. */
export function variantNames(mod: ModView): string[] {
  const groups = variantGroups(mod);
  const group = groups.find((g) => g.active.length > 1) ?? groups[0];
  return chosen(mod)
    .filter((id) => group?.files.includes(id))
    .map((id) => fileLabel(mod, id));
}

/** Files missing from the library or no longer readable (E14). */
export function damaged(mod: ModView): boolean {
  return mod.files.some((f) => f.damaged);
}

/** The file in use whose hero model has the old camera (ADR 0010), if there is one. */
export function oldCamera(mod: ModView): FileView | null {
  const used = inUse(mod);
  return mod.files.find((f) => used.has(f.id) && f.camera === 'old') ?? null;
}

/** The file in use that is a copy deadloader made by repairing the camera, if there is one. */
export function cameraRepair(mod: ModView): FileView | null {
  const used = inUse(mod);
  return mod.files.find((f) => used.has(f.id) && f.repaired_from !== null) ?? null;
}

/** The files the profile puts into the game: the main files and the add-ons that are on. */
function inUse(mod: ModView): Set<string> {
  const { main, addOns } = parts(mod);
  return new Set([...main, ...addOns.filter(([, on]) => on).map(([id]) => id)]);
}

/** The order of `ids` with the item at `from` moved to `to`. */
export function moved<T>(ids: readonly T[], from: number, to: number): T[] {
  const out = [...ids];
  const [item] = out.splice(from, 1);
  if (item !== undefined) {
    out.splice(Math.max(0, Math.min(to, out.length)), 0, item);
  }
  return out;
}

/** The conflicting pairs of mods, each once with all their paths (C1 groups them by folder). */
export interface Pair {
  winner: string;
  loser: string;
  paths: string[];
}

export function pairs(conflicts: ConflictView[]): Pair[] {
  const out: Pair[] = [];
  for (const c of conflicts) {
    const found = out.find((p) => p.winner === c.winner_mod && p.loser === c.loser_mod);
    if (found) {
      found.paths.push(...c.paths.filter((p) => !found.paths.includes(p)));
    } else {
      out.push({ winner: c.winner_mod, loser: c.loser_mod, paths: [...c.paths] });
    }
  }
  return out;
}

/** Paths grouped by their folder ("models/heroes/yamato/"), the folders in order of first appearance. */
export function byFolder(paths: string[]): { folder: string; files: string[] }[] {
  const out: { folder: string; files: string[] }[] = [];
  for (const path of paths) {
    const cut = path.lastIndexOf('/');
    const folder = cut >= 0 ? path.slice(0, cut + 1) : '';
    const name = path.slice(cut + 1);
    const group = out.find((g) => g.folder === folder);
    if (group) {
      group.files.push(name);
    } else {
      out.push({ folder, files: [name] });
    }
  }
  return out;
}

/**
 * The index in the profile's whole order (`all`) for `id` after it was moved within the shown list (`shown`, a
 * filtered part of `all` in the new order): right above the shown item that now follows it, else right below the
 * one before it.
 */
export function targetIndex(all: readonly string[], shown: readonly string[], id: string): number {
  const rest = all.filter((x) => x !== id);
  const at = shown.indexOf(id);
  const next = shown[at + 1];
  if (next !== undefined && rest.includes(next)) {
    return rest.indexOf(next);
  }
  const before = shown[at - 1];
  return before !== undefined && rest.includes(before) ? rest.indexOf(before) + 1 : 0;
}

/** A hero folder name as people write it ("lady_geist" → "Lady Geist"); the game's internal names stay as they are. */
export function heroName(hero: string): string {
  return hero
    .split('_')
    .filter(Boolean)
    .map((w) => w.charAt(0).toUpperCase() + w.slice(1))
    .join(' ');
}
