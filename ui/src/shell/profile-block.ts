// What the foot of the sidebar says about the selected profile, what waits to go into the game, and the game itself.

import type { SidebarGame, SidebarProfile, SidebarWaiting } from '../lib/components/Sidebar.svelte';
import type { GameStatus, LibraryView } from '../lib/api';
import { formatNumber, t } from '../i18n';

interface Now {
  library: LibraryView | null;
  game: GameStatus | null;
  /** Any apply runs: Apply, Play, or the one after the game closed. */
  applying: boolean;
}

export function profileBlock({ library, game, applying }: Now): { profile: SidebarProfile; waiting?: SidebarWaiting } {
  if (library === null) {
    // Its screen says why it could not be read.
    const name = t('nav-profiles');
    return { profile: { name, state: undefined, pending: false, label: name } };
  }
  const name = library.selected_profile;
  const count = library.pending_count;
  const missing = game !== null && !game.root;
  if (count === 0) {
    // Without the game folder nothing is in the game, and nothing waits either: the status line says what is wrong.
    const state = missing ? undefined : t('profile-applied');
    return {
      profile: { name, state, pending: false, label: t('profile-button', { name, state: state ?? t('game-missing') }) },
    };
  }
  const state = t('profile-not-applied');
  // Another profile is in the game (or none): the core counts the switch as one, but all the mods change.
  const switched = library.applied_profile !== name;
  const running = game?.running === true;
  return {
    profile: { name, state, pending: true, label: t('profile-button', { name, state }) },
    waiting: {
      count: switched ? undefined : formatNumber(count),
      see: switched ? t('profile-see-switch') : t('profile-see-changes', { count }),
      apply: {
        label: applying ? t('play-applying') : t('library-apply'),
        reason: running ? t('library-close-to-apply') : missing ? t('library-toggle-missing') : undefined,
        busy: applying,
        unavailable: running || missing,
      },
    },
  };
}

export function gameStatus(status: GameStatus | null): SidebarGame {
  const root = status?.root ?? null;
  const state = status?.running ? 'running' : root ? 'found' : 'missing';
  const word = t(state === 'running' ? 'game-running' : state === 'found' ? 'game-found' : 'game-missing');
  const drive = root?.match(/^[A-Za-z]:/)?.[0];
  return {
    state,
    text: state === 'found' && drive ? t('game-on-drive', { drive }) : word,
    title: t('game-title', { what: root ? t('game-at-path', { status: word, path: root }) : word }),
  };
}
