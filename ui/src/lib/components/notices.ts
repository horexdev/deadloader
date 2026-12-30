// Which notices there are and which of them are on screen (the strip shows two at most).

import type { ToastData } from './ToastStack.svelte';

/** Kinds of events whose newest notice makes the one before it pointless: "X deleted" after "Y deleted". */
export type NoticeEvent =
  | 'applied'
  | 'camera'
  | 'copied'
  | 'deleted'
  | 'discarded'
  | 'game-folder'
  | 'game-updated'
  | 'image-host'
  | 'installed'
  | 'library-added'
  | 'mod-changed'
  | 'profile-deleted'
  | 'profile-exported'
  | 'profile-imported'
  | 'settings-reset'
  | 'update-check'
  | 'update-started'
  | 'updated';

function replaces(next: ToastData, old: ToastData): boolean {
  if (next.kind === 'error' || old.kind === 'error') {
    // Two failures are two things to know, unless the same one happened again.
    return next.kind === old.kind && next.title === old.title && next.text === old.text;
  }
  return next.event !== undefined && next.event === old.event;
}

/** `list` (oldest first) with `next` at its end and without the notices it replaces. */
export function withNotice(list: readonly ToastData[], next: ToastData): ToastData[] {
  return [...list.filter((old) => !replaces(next, old)), next];
}

/** The notices on screen, oldest first: the newest `max`, but only an error can take the place of an error. The
 *  others wait, and come up if they are still there when a place gets free. */
export function shownNotices(list: readonly ToastData[], max = 2): ToastData[] {
  const errors = list.filter((notice) => notice.kind === 'error').slice(-max);
  const others = list.filter((notice) => notice.kind !== 'error');
  const rest = others.slice(Math.max(0, others.length - (max - errors.length)));
  return list.filter((notice) => errors.includes(notice) || rest.includes(notice));
}
