// What every screen shares: the library, the settings, the game, the network, running downloads and toasts. Filled
// at start and kept current by the core's pushes (`subscribe`); screens read it and call `api` for their own data.

import type { ErrorAction } from './components/ErrorDialog.svelte';
import { withNotice } from './components/notices';
import type { ToastData } from './components/ToastStack.svelte';
import { once } from './once';
import { router } from './router.svelte';
import Undo2 from '@lucide/svelte/icons/undo-2';
import { describe, t } from '../i18n';
import {
  activity,
  api,
  catalog,
  downloads,
  isUserMessage,
  library as libraryApi,
  shell,
  subscribe,
  updates as updatesApi,
  type ApplyResult,
  type Applying,
  type ImportResult,
  type UpdateStep,
  type ApplyPreview,
  type CatalogEvent,
  type CatalogStatus,
  type GameStatus,
  type Installed,
  type LibraryView,
  type LogKind,
  type PendingChange,
  type Section,
  type Settings,
  type TaskSnapshot,
  type UiEvent,
  type CatalogError,
  type UpdateReport,
  type UserMessage,
  type Notice,
} from './api';

/** D13: what Play would change, and the profiles involved. */
export interface PlayConfirmation extends ApplyPreview {
  profile: string;
  applied: string;
}

/** A download (or an import from disk) finished in the library and waits for the user to pick variants (D4). */
export interface PendingChoice {
  key: string;
  modId: string;
  /** The variant groups (library file ids), one pick each. */
  choices: string[][];
  name: string;
  file: string;
  size: number | null;
  /** The GameBanana file it came from, for its description in D4. */
  source?: { section: Section; modId: number; fileId: number };
}

/** A line of "Finished this session" on the Downloads screen (S6); kept until deadloader closes. */
export interface FinishedDownload {
  key: string;
  name: string;
  file: string;
  /** `kept`: a choice put aside, so the mod is in the library but not turned on. */
  outcome: 'installed' | 'updated' | 'cancelled' | 'removed' | 'kept';
  variant?: string;
  version?: string;
  /** Unix ms. */
  at: number;
  /** What "Download again" needs. */
  again?: { section: Section; modId: number; fileId: number; author: string | null };
}

/** D12: an error the user asked to see in full, with the actions that fit it. */
export interface ShownError {
  message: UserMessage;
  actions: ErrorAction[];
}

export class AppState {
  library: LibraryView | null = $state(null);
  settings: Settings | null = $state(null);
  game: GameStatus | null = $state(null);
  network: CatalogStatus = $state({ kind: 'local_mode' });
  /** Network requests running now, downloads included (the sidebar's live count). */
  running = $state(0);
  tasks: TaskSnapshot[] = $state([]);
  /** Play is applying the profile. */
  playing = $state(false);
  confirm: PlayConfirmation | null = $state(null);
  toasts: ToastData[] = $state([]);
  /** D12, shown by the shell. Raw (replaced, never changed in place), so a shown message can be found again. */
  error: ShownError | null = $state.raw(null);
  /** Downloads finished this session, newest first. */
  history: FinishedDownload[] = $state([]);
  /** Downloads waiting for a variant pick (D4). */
  choices: PendingChoice[] = $state([]);
  /** Tasks whose install was reported, so leaving the queue isn't a cancel. */
  // Bookkeeping only, never rendered: no reactivity needed.
  // eslint-disable-next-line svelte/prefer-svelte-reactivity
  #installed = new Set<number>();
  /** The catalog's latest change other than its status (a page or mod page refreshed in the background). */
  catalogEvent: Exclude<CatalogEvent, { event: 'status' }> | null = $state(null);
  /** The latest mod update check (N3): the catalog's and library's badges and the mod page's Update buttons. */
  updates: UpdateReport | null = $state(null);
  /** When the last mod update check finished. */
  updatesAt: number | null = $state(null);
  /** "Check for updates" is running. */
  checking = $state(false);
  /** S9 is open (the sidebar's pending-changes item). */
  pendingOpen = $state(false);
  /** Apply (S9) is putting the selected profile into the game folder. */
  applying = $state(false);
  /** How far the running apply is (any apply: Apply, Play, an edit, the one after the game closed); null when none
   *  runs or it ends too quickly to report. */
  progress: Applying | null = $state(null);
  /** The last apply or Play found gameinfo.gi changed by another program (D10). */
  gameinfoForeign = $state(false);
  /** Why the library or the settings could not be read; their screens show it with "Try again". */
  libraryError: UserMessage | null = $state(null);
  settingsError: UserMessage | null = $state(null);
  /** F5 with automatic fixing off: a game update put the original gameinfo.gi back; the Library offers "Fix now". */
  gameinfoReset = $state(false);
  /** An update that arrived needs the user to map its files (D5, 169). */
  mapping: Extract<UpdateStep, { kind: 'needs_mapping' }> | null = $state(null);
  #toastId = 0;
  #copiedTold = false;
  /** Who hears of new log lines (Activity's live view). */
  #logListeners: ((kinds: LogKind[]) => void)[] = [];

  /** Running downloads, for the sidebar. */
  get downloads(): number {
    return this.tasks.length;
  }

  async start(): Promise<void> {
    await subscribe((event) => this.handle(event));
    const [library, settings, game, tasks] = await Promise.all([
      api.library().catch((error: unknown) => {
        this.libraryError = this.message(error);
        return null;
      }),
      api.settings().catch((error: unknown) => {
        this.settingsError = this.message(error);
        return null;
      }),
      shell.gameStatus().catch(() => null),
      downloads.list().catch(() => []),
    ]);
    this.library = library;
    this.settings = settings;
    this.game = game;
    this.tasks = tasks;
    // The catalog opens in the background; its status arrives here or as a push.
    void catalog
      .status()
      .then((status) => {
        this.network = status;
      })
      .catch(() => undefined);
  }

  handle(event: UiEvent): void {
    switch (event.event) {
      case 'game':
        if (this.game) {
          this.game = { ...this.game, running: event.data.running };
        }
        break;
      case 'applied_after_game':
        this.library = event.data.library;
        void this.appliedAfterGame(event.data.changes, event.data.items, event.data.library);
        break;
      case 'updates':
        this.updates = event.data;
        // A check that stopped before asking GameBanana is not a check: the header keeps the earlier time.
        if (event.data.stopped === null) {
          this.updatesAt = Date.now();
          this.updatesFound(event.data.available);
        }
        break;
      case 'updates_changed':
        this.updates = event.data;
        break;
      case 'update_step':
        this.updateStep(event.data.step);
        break;
      case 'notice':
        if (event.data.kind === 'foreign') {
          this.toast({
            kind: 'info',
            title: describe({ id: 'N6', args: { count: event.data.files } }).what,
            action: { label: t('library-review'), onclick: () => router.go('library') },
          });
        } else if (event.data.kind === 'game_updated') {
          this.gameUpdated(event.data.fixed);
        } else {
          this.startFound(event.data);
        }
        break;
      case 'apply_after_game_failed':
        this.fail(event.data.message);
        break;
      case 'catalog':
        if (event.data.event === 'status') {
          this.network = event.data.data;
        } else {
          this.catalogEvent = event.data;
        }
        break;
      case 'download':
        this.followDownload(event.data);
        break;
      case 'installed':
        this.followInstalled(event.data.task, event.data.installed);
        if (event.data.installed.changed) {
          this.library = event.data.installed.changed.library;
        } else {
          void this.reloadLibrary();
        }
        break;
      case 'dropped':
        this.imported(event.data.outcomes);
        void this.reloadLibrary();
        break;
      case 'drop_failed':
        this.fail(event.data.message);
        break;
      case 'network':
        this.running = event.data.running;
        break;
      case 'log':
        for (const listener of this.#logListeners) {
          listener(event.data.kinds);
        }
        break;
      case 'applying':
        this.progress = event.data.finished ? null : event.data;
        break;
      default:
        break;
    }
  }

  private followDownload(event: Extract<UiEvent, { event: 'download' }>['data']): void {
    switch (event.event) {
      case 'added':
        this.tasks = [...this.tasks.filter((t) => t.id !== event.task.id), event.task];
        break;
      case 'state':
        this.tasks = this.tasks.map((t) => (t.id === event.id ? { ...t, state: event.state } : t));
        break;
      case 'progress':
        this.tasks = this.tasks.map((t) =>
          t.id === event.id ? { ...t, bytes: event.bytes, total: event.total, speed: event.speed } : t,
        );
        break;
      case 'removed':
        this.followRemoved(event.id);
        this.tasks = this.tasks.filter((t) => t.id !== event.id);
        break;
    }
  }

  /** `listener` hears which logs got new lines; returns the function that stops it. */
  onLog(listener: (kinds: LogKind[]) => void): () => void {
    this.#logListeners = [...this.#logListeners, listener];
    return () => {
      this.#logListeners = this.#logListeners.filter((l) => l !== listener);
    };
  }

  private followInstalled(id: number, installed: Installed): void {
    const task = this.tasks.find((t) => t.id === id);
    this.#installed.add(id);
    if (!task) {
      return;
    }
    if (installed.outcome.choices.length > 0) {
      const source = againOf(task);
      this.choices = [
        ...this.choices,
        {
          key: `task-${id}`,
          modId: installed.outcome.mod_id,
          choices: installed.outcome.choices,
          name: nameOf(task),
          file: task.file_name,
          size: task.total ?? task.size,
          ...(source ? { source: { section: source.section, modId: source.modId, fileId: source.fileId } } : {}),
        },
      ];
      return;
    }
    this.remember(finished(task, 'installed'));
    // N2, once the mod is in the game. While Deadlock runs it only waits, and N4 says so.
    if (installed.changed?.applied && !inView(task.meta.section, task.meta.mod_id)) {
      this.toast({
        kind: 'success',
        event: 'installed',
        title: describe({ id: 'N2', args: { name: nameOf(task) } }).what,
        ...(router.current === 'library'
          ? {}
          : { action: { label: t('downloads-show-in-library'), onclick: () => router.go('library') } }),
      });
    }
  }

  private followRemoved(id: number): void {
    const task = this.tasks.find((t) => t.id === id);
    if (!task || this.#installed.delete(id)) {
      return;
    }
    const outcome = task.state.state === 'done' ? 'updated' : task.state.state === 'failed' ? 'removed' : 'cancelled';
    this.remember(finished(task, outcome));
  }

  /** Adds a line to "Finished this session". */
  remember(entry: FinishedDownload): void {
    this.history = [entry, ...this.history];
  }

  clearHistory(): void {
    this.history = [];
  }

  /** A choice that didn't come from a download (an import from disk with variants). */
  addChoice(choice: PendingChoice): void {
    this.choices = [...this.choices.filter((c) => c.key !== choice.key), choice];
  }

  /** D4: turns the picked variants on (136: at the top of the selected profile). False when it failed (a toast says why). */
  async chooseVariant(key: string, files: string[], variant: string): Promise<boolean> {
    const choice = this.choices.find((c) => c.key === key);
    if (!choice) {
      return false;
    }
    try {
      const changed = await api.choose(choice.modId, files);
      this.library = changed.library;
    } catch (error) {
      this.fail(error);
      return false;
    }
    this.choices = this.choices.filter((c) => c.key !== key);
    this.remember({ key, name: choice.name, file: choice.file, outcome: 'installed', variant, at: Date.now() });
    return true;
  }

  /** Cancel on a choice: the mod stays in the library, not turned on. */
  putChoiceAside(key: string): void {
    const choice = this.choices.find((c) => c.key === key);
    if (!choice) {
      return;
    }
    this.choices = this.choices.filter((c) => c.key !== key);
    this.remember({ key, name: choice.name, file: choice.file, outcome: 'kept', at: Date.now() });
  }

  /** Files dropped on the window or added from disk (134): one toast for what joined the library, one per refusal. */
  imported(outcomes: ImportResult[]): void {
    const added = outcomes.filter((o) => 'Ok' in o).length;
    if (added > 0) {
      this.toast({ kind: 'success', event: 'library-added', title: t('library-added', { count: added }) });
    }
    for (const outcome of outcomes) {
      if ('Err' in outcome) {
        this.fail(outcome.Err);
      }
    }
  }

  /** Apply (S9): the selected profile goes into the game folder. */
  async apply(): Promise<void> {
    if (this.applying || this.playing) {
      return;
    }
    this.applying = true;
    try {
      const result = await api.apply();
      this.applied(result);
      const enabled = result.library.mods.filter((m) => m.enabled).length;
      // The open list of changes, now empty, says it.
      if (this.changesInView) {
        return;
      }
      this.toast({
        kind: 'success',
        event: 'applied',
        title: describe({ id: 'N8', args: { name: result.library.selected_profile, count: enabled } }).what,
      });
    } catch (error) {
      this.fail(error);
    } finally {
      this.applying = false;
      this.progress = null;
    }
  }

  /** After Apply or Play: the library, and D10 when gameinfo.gi is someone else's (E3). */
  private applied(result: ApplyResult): void {
    this.library = result.library;
    this.tellCopied(result.library);
    if (result.gameinfo_foreign) {
      this.gameinfoForeign = true;
      if (router.current === 'library') {
        // D10 opens there by itself.
        return;
      }
      const text = describe({ id: 'E3', args: {} });
      this.toast({
        kind: 'warning',
        title: text.what,
        text: text.why ?? undefined,
        action: { label: t('library-show-differences'), onclick: () => router.go('library') },
      });
    }
  }

  /** N11, once per session: deadloader and the game are on different drives, so every enabled mod takes its size a
   *  second time. The Library marks each such mod; this says what it adds up to. */
  private tellCopied(library: LibraryView): void {
    if (this.#copiedTold) {
      return;
    }
    const bytes = library.mods.reduce((sum, mod) => sum + (mod.in_game?.copied ? mod.in_game.bytes : 0), 0);
    if (bytes === 0) {
      return;
    }
    this.#copiedTold = true;
    const text = describe({ id: 'N11', args: { size: bytes } });
    this.toast({ kind: 'info', title: text.what, ...(text.why ? { text: text.why } : {}) });
  }

  /** An update the user picked in D5 arrived (169): in the library, or waiting for the user to map files. */
  updateStep(step: UpdateStep): void {
    if (step.kind === 'applied') {
      this.library = step.changed.library;
      const mod = step.changed.library.mods.find((m) => m.id === step.mod_id);
      if (mod?.source.kind === 'gamebanana' ? inView(mod.source.section, mod.source.mod_id) : inView()) {
        return;
      }
      this.toast({
        kind: 'success',
        event: 'updated',
        title: t('library-updated', { name: mod?.name ?? step.mod_id }),
        text: t('library-updated-text'),
      });
    } else if (step.kind === 'already_installed') {
      this.library = step.changed.library;
      this.toast({ kind: 'info', event: 'updated', title: t('library-update-already') });
    } else {
      this.mapping = step;
      router.open('library', step.mod_id);
    }
  }

  /** Looks for the game again ("Search again" when Deadlock wasn't found). */
  async refreshGame(): Promise<void> {
    this.game = await shell.gameStatus().catch(() => this.game);
  }

  /** F5: the game was updated. Fixed by the core: N1. Not fixed (automatic fixing is off): "Fix now". */
  /** What the start did or found on its own: said once, so a recovered crash or unused settings don't pass unseen. */
  private startFound(notice: Exclude<Notice, { kind: 'foreign' | 'game_updated' }>): void {
    switch (notice.kind) {
      case 'recovered':
        this.toast({
          kind: 'info',
          title: describe({ id: 'N5', args: { reason: notice.undone ? 'undone' : 'completed' } }).what,
        });
        break;
      case 'swept':
        this.toast({ kind: 'info', title: t('notice-swept', { count: notice.files }) });
        break;
      case 'broken_profiles':
        this.toast({
          kind: 'warning',
          title: t('notice-broken-profiles', { names: notice.names.join(', ') }),
          text: t('notice-broken-profiles-text'),
          action: { label: t('notice-open-profiles'), onclick: () => router.go('profiles'), stays: true },
        });
        break;
      case 'damaged_files':
        this.fail({
          id: 'E14',
          args: {
            names: notice.files.map((f) => `${f.mod_name} (${f.archive_name})`).join(', '),
            ...(notice.log_id === null ? {} : { log_id: notice.log_id }),
          },
        });
        break;
      case 'settings_corrected':
        this.toast({
          kind: 'warning',
          title: t('notice-settings-corrected'),
          text: t('notice-settings-corrected-text', { fields: notice.fields.join(', ') }),
          action: { label: t('notice-open-settings'), onclick: () => router.go('settings'), stays: true },
        });
        break;
      case 'settings_unreadable':
        this.fail(notice.message);
        break;
      case 'app_update': {
        const url = notice.url;
        this.toast({
          kind: 'info',
          title: describe({ id: 'N9', args: { version: notice.version } }).what,
          // Said once per start, so it stays until the user closes it.
          duration: null,
          // Loaded on the click: `links` needs this module, which is still loading when it is read.
          action: {
            label: t('action-open-release-page'),
            onclick: () => void import('./links').then((links) => links.openLink(url)),
          },
        });
        break;
      }
    }
  }

  private gameUpdated(fixed: boolean): void {
    this.gameinfoReset = !fixed;
    if (fixed) {
      const text = describe({ id: 'N1', args: {} });
      this.toast({ kind: 'success', event: 'game-updated', title: text.what, ...(text.why ? { text: text.why } : {}) });
    } else if (router.current !== 'library') {
      // The Library has a banner with the same button.
      this.toast({
        kind: 'warning',
        event: 'game-updated',
        title: t('library-gameinfo-reset-title'),
        text: t('library-gameinfo-reset-text'),
        action: { label: t('library-gameinfo-fix-now'), onclick: () => void this.fixGameinfo() },
      });
    }
  }

  /** "Fix now" (F5): our lines go back into an original gameinfo.gi; a file someone else changed opens D10. */
  async fixGameinfo(): Promise<void> {
    try {
      const status = await libraryApi.gameinfo(true);
      this.gameinfoReset = false;
      if (status.state === 'ours') {
        this.gameUpdated(true);
      } else if (status.state === 'foreign') {
        this.gameinfoForeign = true;
        router.go('library');
      } else {
        // Still the original: the game is running, or its folder is gone. The banner comes back.
        this.gameinfoReset = status.state === 'vanilla';
      }
    } catch (error) {
      this.fail(error);
    }
  }

  /** "Check for updates" (38, F8). */
  async checkUpdates(): Promise<void> {
    if (this.checking) {
      return;
    }
    this.checking = true;
    try {
      this.updates = await updatesApi.check();
      const stopped = this.updates.stopped;
      if (stopped !== null) {
        this.checkStopped(stopped);
        return;
      }
      this.updatesAt = Date.now();
      this.updatesFound(this.updates.available);
    } catch (error) {
      this.fail(error);
    } finally {
      this.checking = false;
    }
  }

  /** N3, after a check at start as after one the user asked for. The Library counts them on "Update all" and in its
   *  tabs. */
  private updatesFound(count: number): void {
    if (count > 0 && router.current !== 'library') {
      this.toast({ kind: 'info', event: 'update-check', title: describe({ id: 'N3', args: { count } }).what });
    }
  }

  /** The user asked for a check and GameBanana could not be asked: say why (the core reports it as a result). */
  private checkStopped(stopped: CatalogError): void {
    switch (stopped.kind) {
      case 'local_mode':
        this.toast({ kind: 'info', event: 'update-check', title: t('catalog-local-title'), text: t('catalog-local-do') });
        break;
      case 'offline':
        this.toast({ kind: 'info', event: 'update-check', title: t('network-offline'), text: t('library-not-checked') });
        break;
      case 'rate_limited':
      case 'api_changed':
      case 'blocked':
      case 'refused':
      case 'internal':
        this.fail(stopped.message);
        break;
      default:
        this.fail(new Error(`update check stopped: ${stopped.kind}`));
    }
  }

  /** N12: the toast names what went in; the words come with the Library's code, loaded when first needed. */
  private async appliedAfterGame(edits: number, items: PendingChange[], library: LibraryView): Promise<void> {
    // The open list of changes lists them, with the same Undo.
    if (this.changesInView) {
      return;
    }
    const { appliedSummary } = await import('../screens/library/applied');
    const text = appliedSummary(items, library.mods);
    this.toast({
      kind: 'success',
      event: 'applied',
      title: describe({ id: 'N12', args: { count: items.length > 0 ? items.length : Math.max(edits, 1) } }).what,
      ...(text ? { text } : {}),
      action: { label: t('library-undo'), icon: Undo2, onclick: () => void this.undoApplied() },
    });
  }

  /** Undo of what was applied when the game closed (N12, 147). */
  async undoApplied(): Promise<void> {
    try {
      this.library = (await libraryApi.undoApplied()).library;
    } catch (error) {
      this.fail(error);
    }
  }

  async reloadLibrary(): Promise<void> {
    try {
      this.library = await api.library();
      this.libraryError = null;
    } catch (error) {
      // What is on screen stays; with nothing on screen the Library shows the reason.
      this.libraryError = this.library === null ? this.message(error) : null;
    }
  }

  /** "Try again" after the settings could not be read. */
  async reloadSettings(): Promise<void> {
    try {
      this.settings = await api.settings();
      this.settingsError = null;
    } catch (error) {
      this.settingsError = this.message(error);
    }
  }

  /** Anything thrown, as a message the UI can show (a core message as it is, anything else as an internal error). */
  message(error: unknown): UserMessage {
    return this.#messageOf(error);
  }

  /** Play: D13 first when a profile switch would take mods out of the game (146), otherwise at once. Pressed again
   *  while it looks at the switch, it does nothing. */
  readonly requestPlay = once(() => this.#askAndPlay());

  async #askAndPlay(): Promise<void> {
    if (this.playing || this.game?.running) {
      return;
    }
    const library = this.library;
    const switched = library !== null && library.applied_profile !== library.selected_profile;
    if (switched) {
      try {
        const preview = await shell.applyPreview();
        if (preview.turned_off.length > 0) {
          this.confirm = { ...preview, profile: library.selected_profile, applied: library.applied_profile ?? '' };
          return;
        }
      } catch (error) {
        this.fail(error);
        return;
      }
    }
    await this.play();
  }

  async confirmPlay(): Promise<void> {
    if (!this.confirm) {
      return;
    }
    this.confirm = null;
    await this.play();
  }

  async play(): Promise<void> {
    if (this.playing) {
      return;
    }
    this.playing = true;
    try {
      const result = await shell.play();
      this.applied(result);
      this.game = this.game ? { ...this.game, running: true } : this.game;
    } catch (error) {
      this.fail(error);
    } finally {
      this.playing = false;
      this.progress = null;
    }
  }

  /** S9 is on screen: what was applied is in front of the user. */
  private get changesInView(): boolean {
    return this.pendingOpen && router.current === 'library';
  }

  /** Says something in the strip under the content. Only what the screen doesn't show already (decision 236). */
  toast(toast: Omit<ToastData, 'id'>): void {
    this.#toastId += 1;
    const id = String(this.#toastId);
    const { action } = toast;
    // Pressed, it has answered what the notice asked, and the notice goes; a failure comes as a notice of its own.
    const press = (): unknown => {
      if (!action?.stays) {
        this.dismiss(id);
      }
      return action?.onclick();
    };
    this.toasts = withNotice(this.toasts, { ...toast, ...(action ? { action: { ...action, onclick: once(press) } } : {}), id });
  }

  dismiss(id: string): void {
    this.toasts = this.toasts.filter((t) => t.id !== id);
  }

  /** A core message as an error notice with what happened and what to do; its "Details" opens D12 (155), which links
   *  to the failure's log entry in Activity. */
  fail(error: unknown): void {
    let message = this.#messageOf(error, (logged) => {
      message = logged;
    });
    const text = describe(message);
    this.toast({
      kind: 'error',
      title: text.what,
      text: [text.why, text.todo].filter(Boolean).join(' '),
      details: { label: t('errors-details'), onclick: () => this.showError(message) },
    });
  }

  /** D12: the whole story of an error (what, why, what to do, Details) with its actions. Open it on the user's
   *  request, e.g. "Show details", never by itself while the user browses (155). */
  showError(error: unknown, actions: ErrorAction[] = []): void {
    this.error = { message: this.#messageOf(error), actions };
  }

  /**
   * A core message as it is (the core logged it). Anything else, and a call that never got an answer from the core
   * (an internal error without a log entry), is an internal error at once, and in the background its text and stack go
   * to the app log; when the entry is written, the message with its `log_id` replaces the one D12 shows and is handed
   * to `logged`, so Details links to it like a core error's.
   */
  #messageOf(error: unknown, logged?: (message: UserMessage) => void): UserMessage {
    const lost = isUserMessage(error) && error.id === 'Internal' && !error.args.log_id ? error.args.detail : undefined;
    if (isUserMessage(error) && lost === undefined) {
      return error;
    }
    const detail = lost ?? thrownText(error);
    const message: UserMessage = isUserMessage(error) ? error : { id: 'Internal', args: { detail } };
    const known = this.#named.get(message);
    if (known !== undefined) {
      return known ?? message;
    }
    this.#named.set(message, null);
    const stack = error instanceof Error && typeof error.stack === 'string' ? error.stack : null;
    activity
      .logUiError(detail, stack)
      .then((id) => {
        if (id === null) {
          return;
        }
        const named: UserMessage = { id: message.id, args: { ...message.args, log_id: id } };
        this.#named.set(message, named);
        logged?.(named);
        if (this.error?.message === message) {
          this.error = { ...this.error, message: named };
        }
      })
      // Best effort: the error is shown either way.
      .catch(() => undefined);
    return message;
  }

  /** The errors the UI sent to the log, with the message that names the entry; `null` while it is being written. */
  readonly #named = new WeakMap<UserMessage, UserMessage | null>();

  closeError(): void {
    this.error = null;
  }
}

/** Downloads, or the page of this very mod, is open: what happened to the mod is in front of the user there. */
function inView(section?: string, modId?: string | number): boolean {
  const { current, path } = router;
  return current === 'downloads' || (current === 'catalog' && path[0] === section && path[1] === String(modId));
}

/** Something thrown, as text for D12's Details and the log: an Error's name and message, else what it holds. */
function thrownText(error: unknown): string {
  if (error instanceof Error || typeof error !== 'object' || error === null) {
    return String(error);
  }
  try {
    return JSON.stringify(error) ?? String(error);
  } catch {
    return String(error);
  }
}

function nameOf(task: TaskSnapshot): string {
  return task.meta.mod_name || task.file_name;
}

/** The GameBanana file a task downloads, for "Download again". */
function againOf(task: TaskSnapshot): FinishedDownload['again'] {
  const section = task.meta.section;
  const modId = Number(task.meta.mod_id);
  const fileId = Number(task.meta.file_id);
  if ((section !== 'mod' && section !== 'sound') || !Number.isFinite(modId) || !Number.isFinite(fileId)) {
    return undefined;
  }
  return { section, modId, fileId, author: task.meta.author ?? null };
}

function finished(task: TaskSnapshot, outcome: FinishedDownload['outcome']): FinishedDownload {
  const again = againOf(task);
  const version = task.meta.version;
  return {
    key: `task-${task.id}`,
    name: nameOf(task),
    file: task.file_name,
    outcome,
    ...(outcome === 'updated' && version ? { version } : {}),
    at: Date.now(),
    ...(again ? { again } : {}),
  };
}

export const app = new AppState();
