// What a mod's row says under its name, in the UI's language.
import type { ModView } from '../../lib/api';
import { t } from '../../i18n';
import { filesInUse, isLocal, modVersion, variantNames, type Overlap } from './model';

/** "a, b, c", with the comma of the language. */
export function joined(parts: (string | null)[]): string {
  const said = parts.filter((part): part is string => part !== null && part !== '');
  return said.length > 0 ? said.reduce((first, next) => t('library-join', { first, next })) : '';
}

/** Who made the mod, or that it came from this PC. */
export function origin(mod: ModView): string {
  return isLocal(mod) ? t('library-imported') : (mod.author ?? t('library-unknown-author'));
}

/** "basilisken, v2, variant greyscale, 2 files", or "basilisken, v2, 2 variants at once". */
export function rowText(mod: ModView): string {
  const variants = variantNames(mod);
  const [variant] = variants;
  const files = filesInUse(mod);
  return joined([
    origin(mod),
    modVersion(mod),
    variants.length > 1
      ? t('versions-row', { count: variants.length })
      : variant === undefined
        ? null
        : t('library-row-variant', { name: variant }),
    files > Math.max(1, variants.length) ? t('library-files-count', { count: files }) : null,
  ]);
}

/** "Covered by X and 1 more", "Covers Y": first what keeps this mod's files out of the game. */
export function overlapNotes(overlap: Overlap | undefined, nameOf: (id: string) => string): string[] {
  const note = (ids: string[], one: string): string[] => {
    const [first, ...more] = ids;
    if (first === undefined) {
      return [];
    }
    const name = nameOf(first);
    return [more.length > 0 ? t(`${one}-more`, { name, more: more.length }) : t(one, { name })];
  };
  return [...note(overlap?.coveredBy ?? [], 'library-covered'), ...note(overlap?.covers ?? [], 'library-covers')];
}
