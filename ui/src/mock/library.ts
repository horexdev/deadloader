// The Library's part of the mock core: a library with conflicts, variants, add-ons and a local copied mod, pending
// changes while the game runs, foreign files, gameinfo.gi and mod updates. Invented data only: no GameBanana names,
// authors or pictures. Scenarios (`?scenario=library-…`) set up each state of the Library boards: `empty`, `local`,
// `game-missing`, `running` (four pending changes), `waiting` (the same without the game running), `applied` (the game
// closes once the UI listens: N12 and S9's result), `applying` (an apply reports its progress once the UI listens;
// Apply is slow and reports too) and `checking` (slow answers), `foreign`, `gameinfo-foreign` (D10), `updates` (D5 with
// a file mapping), `profile-empty` (nothing is on), `overlaps` (mods with several), `many` (300 mods), `parts` (mods of
// several files), `versions` (Celeste, `#/library/gb-710003`, with two of its four variants on), `switch` (Evening applied, Weekend selected: S9's switch with its file list). The shared `switched`
// scenario shows the profile switch.

import type {
  Applying,
  Changed,
  ConflictView,
  FileView,
  FolderFile,
  ForeignReport,
  GameinfoStatus,
  LibraryView,
  ModView,
  Pending,
  PendingChange,
  RemovalPlan,
  UpdateReport,
  UserMessage,
} from '../lib/api';

/** What the library mock needs from the core mock. */
export interface Host {
  library: LibraryView;
  gameRunning: boolean;
  gameRoot: string | null;
  catalogEnabled: () => boolean;
  push: (event: import('../lib/api').UiEvent) => void;
  /** The selected profile is in its game folder now (the Profiles screen's data). */
  applied?: () => void;
}

type Args = Record<string, unknown>;

const MB = 1_048_576;

function vpkFile(id: string, archive: string, inner: string, version: string, len: number): FileView {
  return {
    id,
    remote_file_id: null,
    archive_name: archive,
    inner_path: inner,
    version,
    len,
    damaged: false,
    newer_in_library: null,
    camera: null,
    repaired_from: null,
  };
}

function gb(n: number, name: string, author: string, version: string, mb: number, enabled = true): ModView {
  const id = `gb-${710_000 + n}`;
  const f = vpkFile(`${id}-1`, `${name.toLowerCase().replace(/\W+/g, '_')}.zip`, 'pak01_dir.vpk', version, mb * MB);
  f.remote_file_id = 1_900_000 + n;
  return {
    id,
    name,
    author,
    source: { kind: 'gamebanana', section: 'mod', mod_id: 710_000 + n },
    enabled,
    files: [f],
    variant_groups: [],
    add_ons: [[f.id, true]],
    bytes: f.len,
    pending: false,
    in_game: null,
  };
}

/** The library of the boards, with invented names. */
export function libraryMods(): ModView[] {
  const celeste = gb(3, 'Celeste — Coral Reef', 'velvet.paw', '1', 8);
  celeste.files = [
    vpkFile('gb-710003-pink', 'celeste_coral_pink_f5f81.rar', 'pak01_dir.vpk', '1', 8 * MB),
    vpkFile('gb-710003-crimson', 'celeste_coral_crimson_5027e.rar', 'pak01_dir.vpk', '1', 2.2 * MB),
  ];
  celeste.variant_groups = [{ files: ['gb-710003-pink', 'gb-710003-crimson'], active: ['gb-710003-pink'] }];
  celeste.add_ons = [];
  celeste.bytes = 10.2 * MB;
  const mcginnis = gb(4, 'McGinnis — Brass Knight', 'orbit', '1', 4.1);
  const team = vpkFile('gb-710004-team', 'brass_knight_team.zip', 'pak02_dir.vpk', '1', 0.6 * MB);
  mcginnis.files.push(team);
  mcginnis.add_ons.push([team.id, true]);
  mcginnis.bytes += team.len;
  const local = gb(9, 'haze_nightshift', '', '1', 38, false);
  local.id = 'local-1';
  local.author = null;
  local.source = { kind: 'local', imported_from: String.raw`D:\Mods\haze_nightshift.vpk` };
  local.files = [vpkFile('local-1-1', 'haze_nightshift.vpk', 'haze_nightshift.vpk', '', 38 * MB)];
  local.add_ons = [['local-1-1', true]];
  local.in_game = null;
  return [
    gb(1, 'Haze — Midnight Bloom', 'lumen', '2', 120),
    gb(2, 'Yamato — Ember Coat', 'kestrel_mods', '1', 34.2),
    celeste,
    mcginnis,
    gb(5, 'Yamato — Porcelain', 'nightjar', '1', 61),
    gb(6, 'Ivy — Neon Rider', 'velvet.paw', '1', 22),
    gb(7, 'Abrams — Ashen Veil', 'lumen', '1', 48),
    gb(8, 'Wraith — Formal', 'orbit', '1', 19, false),
    local,
    gb(10, 'Lash — Velvet Dusk', 'kestrel_mods', '1', 27),
    gb(11, 'Seven — Storm Glass', 'nightjar', '2', 75),
  ];
}

export function libraryConflicts(): ConflictView[] {
  const files = ['body', 'head', 'sword', 'scabbard', 'hair', 'eyes', 'arms', 'legs', 'cloth'];
  return [
    {
      winner_mod: 'gb-710002',
      winner_file: 'gb-710002-1',
      loser_mod: 'gb-710005',
      loser_file: 'gb-710005-1',
      paths: [
        ...files.map((f) => `models/heroes/yamato/yamato_${f}.vmdl_c`),
        ...['body', 'head', 'sword', 'hair', 'cloth'].map((f) => `materials/models/heroes/yamato/${f}.vmat_c`),
      ],
    },
  ];
}

/** What `winner` and `loser` both change, in `count` files. */
function overlap(winner: string, loser: string, count: number): ConflictView {
  return {
    winner_mod: winner,
    winner_file: `${winner}-1`,
    loser_mod: loser,
    loser_file: `${loser}-1`,
    paths: Array.from({ length: count }, (_, i) => `models/heroes/shared/part_${i + 1}.vmdl_c`),
  };
}

export function updateReport(changedFiles: boolean): UpdateReport {
  return {
    checks: [
      {
        mod_id: 'gb-710002',
        status: {
          kind: 'update_available',
          version: '2',
          date_updated: Date.now() - 3 * 86_400_000,
          replaced: [
            {
              remote_file_id: 1_900_002,
              archive_name: 'yamato_ember_coat.zip',
              files: ['gb-710002-1'],
              candidate: {
                file: {
                  id: 1_900_102,
                  file_name: changedFiles ? 'yamato_ember_coat_v2.zip' : 'yamato_ember_coat.zip',
                  size_bytes: 36.8 * MB,
                  date_added: Date.now() - 3 * 86_400_000,
                  version: '2',
                  description: null,
                },
                matched_by: 'same',
                in_library: [],
              },
            },
          ],
          kept: [],
          others: changedFiles
            ? [
                {
                  id: 1_900_103,
                  file_name: 'yamato_colors_alt.zip',
                  size_bytes: 3.1 * MB,
                  date_added: Date.now() - 3 * 86_400_000,
                  version: '2',
                  description: 'Alternative colours',
                },
              ]
            : [],
          posts: [],
        },
      },
      ...libraryMods()
        .filter((m) => m.source.kind === 'gamebanana' && m.id !== 'gb-710002')
        .map((m) => ({ mod_id: m.id, status: { kind: 'up_to_date' as const } })),
    ],
    available: 1,
    stopped: null,
  };
}

const FOREIGN: ForeignReport['items'] = [
  {
    name: '.dmm.json',
    kind: 'other_file',
    slot: null,
    bytes: 2_048,
    files: null,
    modified_unix_ms: Date.now() - 12 * 86_400_000,
    origin: 'deadlock_mod_manager',
    vpk: null,
    takeable: false,
    left: true,
  },
  {
    name: 'pak01_dir.vpk',
    kind: 'mod_file',
    slot: 1,
    bytes: 48 * MB,
    files: null,
    modified_unix_ms: Date.now() - 12 * 86_400_000,
    origin: null,
    vpk: { entries: 26, hero: 'haze' },
    takeable: true,
    left: false,
  },
  {
    name: 'replays',
    kind: 'folder',
    slot: null,
    bytes: 1.1 * MB,
    files: 3,
    modified_unix_ms: Date.now() - 6 * 86_400_000,
    origin: null,
    vpk: null,
    takeable: false,
    left: true,
  },
];

const GAMEINFO_FOREIGN: GameinfoStatus = {
  state: 'foreign',
  path: String.raw`D:\SteamLibrary\steamapps\common\Deadlock\game\citadel\gameinfo.gi`,
  diff: {
    expected: [
      { text: '\t\tSearchPaths', marked: false },
      { text: '\t\t{', marked: false },
      { text: '\t\t\tGame\t\t\t\tcitadel/addons', marked: true },
      { text: '\t\t\tMod\t\t\t\tcitadel', marked: false },
      { text: '\t\t\tWrite\t\t\t\tcitadel', marked: false },
      { text: '\t\t\tGame\t\t\t\tcitadel', marked: false },
      { text: '\t\t}', marked: false },
    ],
    found: [
      { text: '\t\tSearchPaths', marked: false },
      { text: '\t\t{', marked: false },
      { text: '\t\t\tGame\t\t\t\tcitadel/addons/dmm', marked: true },
      { text: '\t\t\tGame\t\t\t\tcitadel/addons', marked: true },
      { text: '\t\t\tMod\t\t\t\tcitadel', marked: false },
      { text: '\t\t\tWrite\t\t\t\tcitadel', marked: false },
      { text: '\t\t\tGame\t\t\t\tcitadel', marked: false },
      { text: '\t\t}', marked: false },
    ],
  },
};

/** The game folder as last applied: per mod whether it is in, its files there, in priority order. */
interface Snapshot {
  order: string[];
  files: Record<string, string[]>;
}

function activeFiles(m: ModView): string[] {
  return [...m.variant_groups.flatMap((g) => g.active), ...m.add_ons.filter(([, on]) => on).map(([f]) => f)];
}

/** Of each group with a file in `files`, exactly these are on, in this order. */
export function switchVariants(m: ModView, files: string[]): void {
  for (const group of m.variant_groups) {
    const picked = files.filter((f) => group.files.includes(f));
    if (picked.length > 0) {
      group.active = picked;
    }
  }
}

function snapshotOf(mods: ModView[]): Snapshot {
  const on = mods.filter((m) => m.enabled);
  return { order: on.map((m) => m.id), files: Object.fromEntries(on.map((m) => [m.id, activeFiles(m)])) };
}

/** The core's file list of an apply (S9): each file added, removed or moved to another slot, slots numbered in order. */
function folderFiles(game: Snapshot, mods: ModView[]): FolderFile[] {
  const slots = (snap: Snapshot) =>
    new Map(
      snap.order
        .flatMap((id) => (snap.files[id] ?? []).map((file) => ({ id, file })))
        .map((f, i) => [f.file, { ...f, slot: i + 1 }] as const),
    );
  const now = slots(game);
  const then = slots(snapshotOf(mods));
  const entry = (kind: FolderFile['kind'], file: string, id: string, from: number | null, to: number | null): FolderFile => ({
    kind,
    file,
    mod_id: id,
    name: mods.find((m) => m.id === id)?.name ?? null,
    from_slot: from,
    to_slot: to,
  });
  const added = [...then.values()].filter((f) => !now.has(f.file)).map((f) => entry('added', f.file, f.id, null, f.slot));
  const removed = [...now.values()].filter((f) => !then.has(f.file)).map((f) => entry('removed', f.file, f.id, f.slot, null));
  const renumbered = [...then.values()].flatMap((f) => {
    const before = now.get(f.file);
    return before && before.slot !== f.slot ? [entry('renumbered', f.file, f.id, before.slot, f.slot)] : [];
  });
  return [...added, ...removed, ...renumbered];
}

/** Indexes of one longest increasing run of `values` (the mods whose relative order is unchanged). */
function longestIncreasing(values: number[]): Set<number> {
  const len = values.map(() => 1);
  const prev: (number | null)[] = values.map(() => null);
  values.forEach((v, i) => {
    for (let j = 0; j < i; j += 1) {
      if ((values[j] ?? 0) < v && (len[j] ?? 0) + 1 > (len[i] ?? 0)) {
        len[i] = (len[j] ?? 0) + 1;
        prev[i] = j;
      }
    }
  });
  let at: number | null = len.length ? len.indexOf(Math.max(...len)) : null;
  const kept = new Set<number>();
  while (at !== null) {
    kept.add(at);
    at = prev[at] ?? null;
  }
  return kept;
}

/** Pending changes between the library and the snapshot, like `core::pending::changes`. */
export function changesOf(mods: ModView[], game: Snapshot): PendingChange[] {
  const out: PendingChange[] = [];
  const wanted = mods.filter((m) => m.enabled);
  for (const m of wanted) {
    const inGame = game.files[m.id];
    if (!inGame) {
      out.push({ mod_id: m.id, name: m.name, kind: 'enable' });
      continue;
    }
    const now = activeFiles(m);
    const from = inGame.filter((f) => !now.includes(f));
    const to = now.filter((f) => !inGame.includes(f));
    if (from.length > 0 || to.length > 0) {
      out.push({ mod_id: m.id, name: m.name, kind: 'variant', from, to });
    }
    for (const group of m.variant_groups) {
      const stay = group.active.filter((f) => inGame.includes(f));
      if (stay.join() !== inGame.filter((f) => stay.includes(f)).join()) {
        out.push({ mod_id: m.id, name: m.name, kind: 'variant_order', files: [...group.active] });
      }
    }
  }
  for (const id of game.order) {
    if (!wanted.some((m) => m.id === id)) {
      out.push({ mod_id: id, name: mods.find((m) => m.id === id)?.name ?? id, kind: 'disable' });
    }
  }
  const common = wanted.map((m) => m.id).filter((id) => game.order.includes(id));
  const kept = longestIncreasing(common.map((id) => game.order.indexOf(id)));
  common.forEach((id, i) => {
    if (!kept.has(i)) {
      out.push({
        mod_id: id,
        name: mods.find((m) => m.id === id)?.name ?? id,
        kind: 'order',
        above: common[i + 1] ?? null,
        below: common[i - 1] ?? null,
      });
    }
  });
  return out;
}

export class LibraryMock {
  game: Snapshot;
  updates: UpdateReport;
  foreign: ForeignReport['items'] = [];
  gameinfo: GameinfoStatus = { state: 'ours', path: null, diff: null };
  applying = false;
  slow = false;
  auto: { changes: PendingChange[]; at: number; restore: ModView[] } | null = null;
  undoing: number | null = null;
  /** What the last "Discard all" threw away, for "Bring back". */
  discarded: { selected: string; mods: ModView[] } | null = null;
  /** The game closes when the UI subscribes (`library-applied`). */
  closeOnSubscribe = false;
  /** An apply runs when the UI subscribes (`library-applying`), as after the game closed. */
  applyOnSubscribe = false;

  /** Pairs of mods that change the same files; who wins follows the order, like the core's overlap check. */
  private readonly overlaps: ConflictView[];

  constructor(private readonly host: Host) {
    this.overlaps = structuredClone(host.library.conflicts);
    this.game = snapshotOf(host.library.mods);
    this.updates = updateReport(false);
    this.refresh();
  }

  /** The UI subscribed: the update check at start reports, unless in local mode (157). */
  subscribed(): void {
    if (this.closeOnSubscribe) {
      // `library-applied`: the game closes once the UI listens, so N12 and S9's result show (143).
      this.closeOnSubscribe = false;
      this.host.gameRunning = false;
      this.host.push({ event: 'game', data: { running: false } });
      this.gameClosed();
    }
    if (this.applyOnSubscribe) {
      this.applyOnSubscribe = false;
      this.reportApply();
    }
    if (this.host.catalogEnabled() && this.host.library.mods.length > 0) {
      this.host.push({ event: 'updates', data: structuredClone(this.updates) });
    }
  }

  /** A slow apply's progress (as `wait` takes): 9 files linked at once, then two copies of 200 MB, the renames, the end. */
  reportApply(): void {
    const frames = 20;
    const every = 8000 / frames;
    const copy = 200 * MB;
    const report = (k: number): Applying => {
      const linked = Math.min(9, k * 3);
      const copying = Math.max(0, k - 3);
      const bytesCopied = Math.min(2 * copy, Math.round((copying * 2 * copy) / 14));
      const copied = Math.floor(bytesCopied / copy);
      const rate = copying * every >= 1000 ? bytesCopied / (copying * every) : 0;
      return {
        done: Math.min(13, linked + copied + (k >= 18 ? 2 : 0)),
        total: 13,
        linked,
        copied,
        bytes_done: linked * 20 * MB + bytesCopied,
        bytes_total: 9 * 20 * MB + 2 * copy,
        bytes_copied: bytesCopied,
        left_ms: rate > 0 ? Math.round((2 * copy - bytesCopied) / rate) : null,
        finished: false,
      };
    };
    for (let k = 1; k <= frames; k += 1) {
      setTimeout(() => {
        const data = report(k);
        this.host.push({ event: 'applying', data: k === frames ? { ...data, left_ms: null, finished: true } : data });
      }, k * every);
    }
  }

  /** Sets up a `library-…` scenario. */
  scenario(name: string): void {
    const lib = this.host.library;
    switch (name) {
      case 'library-empty':
      case 'library-local':
        lib.mods = [];
        lib.conflicts = [];
        this.game = snapshotOf(lib.mods);
        this.updates = { checks: [], available: 0, stopped: null };
        break;
      case 'library-game-missing':
        this.host.gameRoot = null;
        this.gameinfo = { state: 'missing', path: null, diff: null };
        break;
      case 'library-applied':
      case 'library-waiting':
      case 'library-running': {
        this.host.gameRunning = name !== 'library-waiting';
        this.closeOnSubscribe = name === 'library-applied';
        const mods = lib.mods;
        const byId = (id: string) => mods.find((m) => m.id === id) as ModView;
        byId('gb-710008').enabled = true;
        byId('gb-710007').enabled = false;
        const celeste = byId('gb-710003');
        const group = celeste.variant_groups[0];
        if (group) {
          group.active = ['gb-710003-crimson'];
        }
        const porcelain = byId('gb-710005');
        lib.mods = [mods[0] as ModView, porcelain, ...mods.slice(1).filter((m) => m !== porcelain)];
        break;
      }
      case 'library-switch': {
        // The board PendingProfileSwitch: Evening is in the game; Weekend turns one mod on and three off.
        lib.applied_profile = 'Evening';
        lib.selected_profile = 'Weekend';
        for (const m of lib.mods) {
          if (m.id === 'gb-710008') {
            m.enabled = true;
          } else if (['gb-710006', 'gb-710007', 'gb-710010'].includes(m.id)) {
            m.enabled = false;
          }
        }
        break;
      }
      case 'library-profile-empty':
        lib.selected_profile = 'Evening';
        lib.applied_profile = 'Evening';
        for (const m of lib.mods) {
          m.enabled = false;
        }
        this.game = snapshotOf(lib.mods);
        break;
      case 'library-overlaps':
        // Haze covers three others; Porcelain is covered by two and covers one.
        this.overlaps.push(
          overlap('gb-710001', 'gb-710005', 3),
          overlap('gb-710001', 'gb-710006', 1),
          overlap('gb-710001', 'gb-710007', 2),
          overlap('gb-710005', 'gb-710011', 4),
        );
        break;
      case 'library-many':
        lib.mods = Array.from({ length: 300 }, (_, i) => {
          const [name, author] = [`Mod ${i + 1} of many`, ['lumen', 'orbit', 'nightjar'][i % 3] ?? ''];
          return gb(100 + i, name, author, '1', 5 + (i % 40), i % 5 < 2);
        });
        this.overlaps.push(...Array.from({ length: 60 }, (_, i) => overlap(`gb-${710_100 + i * 5}`, `gb-${710_101 + i * 5}`, 2)));
        this.game = snapshotOf(lib.mods);
        break;
      case 'library-applying':
        this.slow = true;
        this.applyOnSubscribe = true;
        break;
      case 'library-checking':
        this.slow = true;
        break;
      case 'library-foreign':
        this.foreign = structuredClone(FOREIGN);
        break;
      case 'library-gameinfo-foreign':
        this.gameinfo = structuredClone(GAMEINFO_FOREIGN);
        break;
      case 'library-parts': {
        // A part that is off: of a mod without variants, and of one with them. And two parts of a mod not in use.
        const unused = lib.mods.find((x) => x.id === 'gb-710008');
        if (unused) {
          const hat = vpkFile('gb-710008-hat', 'wraith_formal_hat.zip', 'pak02_dir.vpk', '1', 0.4 * MB);
          unused.files.push(hat);
          unused.bytes += hat.len;
          unused.add_ons = unused.files.map((f) => [f.id, false]);
        }
        for (const id of ['gb-710003', 'gb-710004']) {
          const m = lib.mods.find((x) => x.id === id);
          if (id === 'gb-710003' && m) {
            const props = vpkFile(`${id}-props`, 'celeste_coral_props.zip', 'pak03_dir.vpk', '1', 1.4 * MB);
            m.files.push(props);
            m.add_ons.push([props.id, false]);
            m.bytes += props.len;
          } else if (m) {
            m.add_ons = m.add_ons.map(([f], i) => [f, i === 0]);
          }
        }
        this.game = snapshotOf(lib.mods);
        break;
      }
      case 'library-versions': {
        // Four colours, two of them on: the crimson one is on top.
        const m = lib.mods.find((x) => x.id === 'gb-710003');
        const group = m?.variant_groups[0];
        if (m && group) {
          for (const colour of ['greyscale', 'skyblue']) {
            const f = vpkFile(`${m.id}-${colour}`, `celeste_coral_${colour}.rar`, 'pak01_dir.vpk', '1', 5 * MB);
            m.files.push(f);
            group.files.push(f.id);
            m.bytes += f.len;
          }
          group.active = ['gb-710003-crimson', 'gb-710003-pink'];
        }
        this.game = snapshotOf(lib.mods);
        break;
      }
      case 'library-updates':
        this.updates = updateReport(true);
        break;
    }
    this.refresh();
  }

  /** The core's derived fields: pending flags and count, what is in the game. */
  refresh(): void {
    const lib = this.host.library;
    const at = (id: string) => lib.mods.findIndex((m) => m.id === id);
    const on = (id: string) => lib.mods.find((m) => m.id === id)?.enabled === true;
    lib.conflicts = this.overlaps
      .filter((c) => on(c.winner_mod) && on(c.loser_mod))
      .map((c) =>
        at(c.winner_mod) <= at(c.loser_mod)
          ? c
          : { winner_mod: c.loser_mod, winner_file: c.loser_file, loser_mod: c.winner_mod, loser_file: c.winner_file, paths: c.paths },
      );
    const changes = this.changes();
    const switched = lib.applied_profile !== lib.selected_profile;
    lib.pending = switched || changes.length > 0;
    lib.pending_count = switched ? 1 : changes.length;
    for (const m of lib.mods) {
      m.pending = !switched && changes.some((c) => c.mod_id === m.id);
      const files = this.game.files[m.id];
      m.in_game = files
        ? { copied: m.source.kind === 'local', bytes: m.files.filter((f) => files.includes(f.id)).reduce((s, f) => s + f.len, 0) }
        : null;
    }
  }

  /** The selected profile goes into another game folder, which has it already. */
  enterFolder(): void {
    this.game = snapshotOf(this.host.library.mods);
    this.refresh();
  }

  changes(): PendingChange[] {
    return changesOf(this.host.library.mods, this.game);
  }

  /** An edit: into the game at once unless the game runs (138). */
  changed(): Changed {
    this.auto = null;
    this.undoing = null;
    const lib = this.host.library;
    const live = lib.applied_profile === lib.selected_profile;
    const waiting = live && this.host.gameRunning && this.changes().length > 0;
    if (live && !this.host.gameRunning) {
      this.game = snapshotOf(lib.mods);
    }
    this.refresh();
    return { library: structuredClone(lib), applied: live && !this.host.gameRunning, waiting_for_game: waiting };
  }

  /** The game was closed: what waited goes in, with Undo (143). */
  gameClosed(): void {
    const changes = this.changes();
    if (changes.length === 0) {
      return;
    }
    const restore = structuredClone(this.host.library.mods);
    // The restore point is the library as the game had it.
    for (const m of restore) {
      m.enabled = this.game.order.includes(m.id);
      this.takeFilesFromGame(m);
    }
    restore.sort((a, b) => {
      const ia = this.game.order.indexOf(a.id);
      const ib = this.game.order.indexOf(b.id);
      return ia < 0 || ib < 0 ? 0 : ia - ib;
    });
    this.game = snapshotOf(this.host.library.mods);
    this.auto = { changes, at: Date.now(), restore };
    this.undoing = null;
    this.refresh();
    this.host.push({ event: 'applied_after_game', data: { changes: changes.length, items: changes, library: structuredClone(this.host.library) } });
  }

  /** The mod's files are those the game has, like `core::pending`; a mod that isn't in the game keeps its own. */
  private takeFilesFromGame(m: ModView): void {
    const files = this.game.files[m.id];
    if (!files) {
      return;
    }
    for (const group of m.variant_groups) {
      group.active = files.filter((f) => group.files.includes(f));
    }
    m.add_ons = m.add_ons.map(([f]) => [f, files.includes(f)]);
  }

  private mod(id: unknown): ModView {
    const found = this.host.library.mods.find((m) => m.id === id);
    if (!found) {
      throw { id: 'Internal', args: { detail: `mock: no mod ${String(id)}` } } satisfies UserMessage;
    }
    return found;
  }

  private wait<T>(value: T): Promise<T> | T {
    return this.slow ? new Promise((resolve) => setTimeout(() => resolve(value), 8000)) : value;
  }

  handlers(): Record<string, (args: Args) => unknown> {
    const lib = () => this.host.library;
    return {
      library: () => {
        this.refresh();
        return structuredClone(lib());
      },
      set_enabled: (args) => {
        this.mod(args.modId).enabled = Boolean(args.enabled);
        return this.changed();
      },
      move_mod: (args) => {
        const m = this.mod(args.modId);
        lib().mods = lib().mods.filter((x) => x !== m);
        lib().mods.splice(Number(args.index), 0, m);
        return this.changed();
      },
      switch_variant: (args) => {
        const m = this.mod(args.modId);
        for (const group of m.variant_groups) {
          if (group.files.includes(String(args.file))) {
            group.active = [String(args.file)];
          }
        }
        m.add_ons = m.add_ons.map(([f, on]) => [f, f === args.file ? true : on]);
        return this.changed();
      },
      switch_variants: (args) => {
        const m = this.mod(args.modId);
        m.enabled ||= activeFiles(m).length === 0;
        switchVariants(m, args.files as string[]);
        return this.changed();
      },
      switch_part: (args) => {
        const m = this.mod(args.modId);
        const used = m.variant_groups.some((g) => g.active.length > 0) || m.add_ons.some(([, on]) => on);
        if (args.on && !used) {
          // A mod the profile doesn't use comes as a whole.
          m.enabled = true;
          for (const group of m.variant_groups) {
            group.active = group.files.slice(0, 1);
          }
          m.add_ons = m.add_ons.map(([f]) => [f, true]);
        } else if (!args.on && activeFiles(m).every((f) => f === args.file)) {
          // The last file goes off with the mod, which remembers it.
          m.enabled = false;
        } else {
          for (const group of m.variant_groups.filter((g) => g.files.includes(String(args.file)))) {
            const others = group.active.filter((f) => f !== args.file);
            group.active = !args.on ? others : others.length > 1 ? [String(args.file), ...others] : [String(args.file)];
          }
          m.add_ons = m.add_ons.map(([f, on]) => [f, f === args.file ? Boolean(args.on) : on]);
        }
        return this.changed();
      },
      apply: () => {
        if (this.host.gameRunning) {
          throw { id: 'E13', args: {} } satisfies UserMessage;
        }
        lib().applied_profile = lib().selected_profile;
        this.host.applied?.();
        this.game = snapshotOf(lib().mods);
        this.undoing = null;
        this.refresh();
        if (this.slow) {
          this.reportApply();
        }
        return this.wait({ library: structuredClone(lib()), changed: true, gameinfo_foreign: this.gameinfo.state === 'foreign' });
      },
      pending: (): Pending => {
        this.refresh();
        const l = lib();
        const switched = l.applied_profile !== l.selected_profile;
        const changes = switched ? [] : this.changes();
        const on = this.changes().filter((c) => c.kind === 'enable').length;
        const off = this.changes().filter((c) => c.kind === 'disable').length;
        const files = folderFiles(this.game, l.mods);
        const count = (kind: FolderFile['kind']) => files.filter((f) => f.kind === kind).length;
        return {
          switch: switched ? { from: l.applied_profile, to: l.selected_profile, turned_on: on, turned_off: off } : null,
          changes,
          folder: {
            added: count('added'),
            removed: count('removed'),
            renumbered: count('renumbered'),
            addons: this.host.gameRoot ? `${this.host.gameRoot}\\game\\citadel\\addons` : null,
            files,
          },
          applied_after_game: this.auto ? { changes: this.auto.changes, at_unix_ms: this.auto.at } : null,
          undoing: this.undoing,
        };
      },
      pending_revert: (args) => {
        const change = this.changes().find((c) => c.mod_id === args.modId);
        const m = this.mod(args.modId);
        if (change?.kind === 'enable') {
          m.enabled = false;
        } else if (change?.kind === 'disable') {
          m.enabled = true;
        } else if (change?.kind === 'variant' || change?.kind === 'variant_order') {
          this.takeFilesFromGame(m);
        } else if (change?.kind === 'order') {
          const target = this.game.order.indexOf(m.id);
          const after = this.game.order[target + 1];
          lib().mods = lib().mods.filter((x) => x !== m);
          const at = after ? lib().mods.findIndex((x) => x.id === after) : lib().mods.length;
          lib().mods.splice(at < 0 ? lib().mods.length : at, 0, m);
        }
        const undoing = this.undoing;
        const result = this.changed();
        this.undoing = undoing;
        return result;
      },
      pending_restore_discarded: () => {
        const before = this.discarded;
        if (!before) {
          throw { id: 'Internal', args: { detail: 'nothing to bring back' } } satisfies UserMessage;
        }
        this.discarded = null;
        const l = lib();
        l.selected_profile = before.selected;
        l.mods = before.mods;
        return this.changed();
      },
      pending_discard: () => {
        const l = lib();
        this.discarded = { selected: l.selected_profile, mods: structuredClone(l.mods) };
        if (l.applied_profile !== l.selected_profile && l.applied_profile) {
          l.selected_profile = l.applied_profile;
          return this.changed();
        }
        for (const m of l.mods) {
          m.enabled = this.game.order.includes(m.id);
          this.takeFilesFromGame(m);
        }
        l.mods.sort((a, b) => {
          const ia = this.game.order.indexOf(a.id);
          const ib = this.game.order.indexOf(b.id);
          return ia < 0 || ib < 0 ? 0 : ia - ib;
        });
        return this.changed();
      },
      pending_undo_applied: () => {
        const auto = this.auto;
        if (!auto) {
          throw { id: 'Internal', args: { detail: 'nothing to undo' } } satisfies UserMessage;
        }
        lib().mods = auto.restore;
        const result = this.changed();
        if (result.waiting_for_game) {
          this.undoing = auto.at;
        }
        return result;
      },
      foreign_files: (): ForeignReport => ({ root: this.host.gameRoot, items: structuredClone(this.foreign) }),
      foreign_leave: (args): ForeignReport => {
        this.foreign = this.foreign.map((f) => (f.name === args.name ? { ...f, left: true } : f));
        return { root: this.host.gameRoot, items: structuredClone(this.foreign) };
      },
      foreign_take: (args) => {
        if (this.host.gameRunning) {
          throw { id: 'E13', args: {} } satisfies UserMessage;
        }
        const item = this.foreign.find((f) => f.name === args.name);
        this.foreign = this.foreign.filter((f) => f.name !== args.name);
        const m = gb(90, String(args.modName || args.name), '', '', (item?.bytes ?? 0) / MB);
        m.id = `local-${lib().mods.length + 2}`;
        m.author = null;
        m.source = { kind: 'local', imported_from: `${this.host.gameRoot ?? ''}\\game\\citadel\\addons\\${String(args.name)}` };
        m.files[0] = vpkFile(`${m.id}-1`, String(args.name), String(args.name), '', item?.bytes ?? 0);
        m.add_ons = [[`${m.id}-1`, true]];
        lib().mods.push(m);
        return { mod_id: m.id, changed: this.changed() };
      },
      gameinfo_status: (args): GameinfoStatus => {
        if (args.fix && this.gameinfo.state !== 'ours' && this.gameinfo.state !== 'missing' && this.gameinfoRestored) {
          this.gameinfo = { state: 'ours', path: this.gameinfo.path, diff: null };
        }
        return structuredClone(this.gameinfo);
      },
      verify_game_files: () => {
        // Steam restores the original file; "Check again" then finds it.
        this.gameinfoRestored = true;
        return null;
      },
      show_place: () => null,
      removal_plan: (args): RemovalPlan => {
        const m = this.mod(args.modId);
        return {
          mod_id: m.id,
          files: m.files.map((f) => f.id),
          bytes: m.bytes,
          removes_mod: true,
          profiles: m.enabled ? [lib().selected_profile] : [],
          applied_in: [],
        };
      },
      remove: (args) => {
        const m = this.mod(args.modId);
        lib().mods = lib().mods.filter((x) => x !== m);
        lib().conflicts = lib().conflicts.filter((c) => c.winner_mod !== m.id && c.loser_mod !== m.id);
        this.changed();
        return { files: m.files.map((f) => f.id), leftovers: [] };
      },
      mod_rename: (args) => {
        this.mod(args.modId).name = String(args.name);
        return structuredClone(lib());
      },
      mod_link: (args) => {
        const url = String(args.url);
        if (!/gamebanana\.com\/(mods|sounds)\/\d+/.test(url)) {
          throw { kind: 'not_a_page' };
        }
        const m = this.mod(args.modId);
        m.source = { kind: 'gamebanana', section: 'mod', mod_id: Number(/\d+/.exec(url.split('/').pop() ?? '')?.[0] ?? 0) };
        return {
          mod_id: m.id,
          archives: m.files.map((f) => ({ archive_name: f.archive_name, files: [f.id], remote_file_id: 1_950_001, matched_by: 'md5' })),
        };
      },
      mod_link_files: () => null,
      updates_check: () => {
        // Like the core: local mode is a result with `stopped`, not a failure.
        if (!this.host.catalogEnabled()) {
          return { checks: this.updates.checks.map((c) => ({ mod_id: c.mod_id, status: { kind: 'not_checked' } })), available: 0, stopped: { kind: 'local_mode' } };
        }
        return this.wait(structuredClone(this.updates));
      },
      updates_dismiss: () => null,
      update_install: (args) => {
        if (this.updates.checks.some((c) => c.mod_id === args.modId && c.status.kind === 'up_to_date')) {
          return { tasks: [], steps: [{ kind: 'already_installed', mod_id: args.modId, changed: this.changed() }] };
        }
        const changed = this.updates.checks.some((c) => c.mod_id === args.modId && c.status.kind === 'update_available' && c.status.others.length > 0);
        const m = this.mod(args.modId);
        const v2 = vpkFile(`${m.id}-2`, 'yamato_ember_coat_v2.zip', 'pak01_dir.vpk', '2', 36.8 * MB);
        m.files.push(v2);
        if (changed) {
          return {
            tasks: [],
            steps: [
              {
                kind: 'needs_mapping',
                mod_id: m.id,
                replaced: 1_900_002,
                new_files: [v2.id],
                proposals: [{ old: `${m.id}-1`, proposed: { kind: 'tie', candidates: [v2.id], shared_paths: 9, identical: 2 } }],
                version: '2',
              },
            ],
          };
        }
        return this.finishUpdate(m, v2);
      },
      update_map: (args) => {
        const m = this.mod(args.modId);
        const v2 = m.files.find((f) => f.version === '2') as FileView;
        return this.finishUpdate(m, v2).steps[0]?.changed;
      },
    };
  }

  gameinfoRestored = false;

  private finishUpdate(m: ModView, v2: FileView) {
    m.add_ons = m.add_ons.map(([f, on]) => [f === `${m.id}-1` ? v2.id : f, on]);
    const old = m.files.find((f) => f.id === `${m.id}-1`);
    if (old) {
      old.newer_in_library = v2.id;
    }
    this.updates = {
      ...this.updates,
      available: 0,
      checks: this.updates.checks.map((c) => (c.mod_id === m.id ? { mod_id: m.id, status: { kind: 'up_to_date' } } : c)),
    };
    const changed = this.changed();
    this.host.push({ event: 'updates_changed', data: structuredClone(this.updates) });
    return { tasks: [], steps: [{ kind: 'applied' as const, mod_id: m.id, changed }] };
  }
}
