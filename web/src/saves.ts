// The checkpoints (632, Matt, Dec 31; the Menu's saves before it, 396): one list a slot, of four
// kinds: the ones the player kept, the last few autosaves, the moment each main quest opened, and
// runs' first days; and the files (one checkpoint, the two libraries, everything). Kept in
// `savedb.ts`'s store; a slot's game stays `save.ts`'s. A checkpoint holds its game's state and
// not the action list that led to it, most of a save's size (`Moment`). Loading one goes one way
// (`leaveTo`): the game in play is autosaved first, then the page reloads to the loaded game,
// paused. store.ts hands this module its internals (`initSaves`), as it does autoplay.ts. The
// pure helpers at the top are unit-checked (scripts/unit/saves.mjs).

import type { Stamped } from './engine';
import type { Save } from './save';
// `.ts`: Node runs this file as it is for the unit checks.
import { dropDatabase, memoryDb, type SaveDb, type SaveMeta } from './savedb.ts';
import { SLOTS, type Slot } from './storageKeys.ts';
import { panelText } from './panelText.ts';

/** A checkpoint's game: a save without its actions, `list` telling where they stood. */
export type Moment = Omit<Save, 'actions' | 'careerId' | 'record' | 'page' | 'origin' | 'mode' | 'playedAt'> & {
  /** The game's list then: how many actions, their hash (`listHash`), and the state's tick. */
  list: { count: number; hash: string; tick: number };
};

/** Autosaves kept a slot, newest first; older ones drop off. */
export const MAX_AUTOSAVES = 5;
/** Play between two rolling autosaves. */
export const AUTOSAVE_MS = 5 * 60 * 1000;
/** Timelines whose first run is kept, the current one and the previous one (every run of theirs)
 * among them. */
export const MAX_TIMELINES = 5;

/** Where a save stands, exactly: the career's seed and the engine's fingerprint of its state. */
export function markOf(s: Pick<Save, 'seed'>, fingerprint: string): string {
  return `${s.seed}:${fingerprint}`;
}

/** The list last hashed, and how far: it is append-only within one game. */
let hashed: { list: Stamped[] | null; n: number; h: number } = { list: null, n: 0, h: 0 };

/** The hash of the first `n` actions of `list`: two games whose lists agree on it share those
 * actions (FNV-1a over their JSON). */
export function listHash(list: Stamped[], n: number): string {
  if (hashed.list !== list || hashed.n > n) hashed = { list, n: 0, h: 0x811c9dc5 };
  for (; hashed.n < n; hashed.n++) {
    const text = JSON.stringify(list[hashed.n]);
    let h = hashed.h;
    for (let i = 0; i < text.length; i++) h = Math.imul(h ^ text.charCodeAt(i), 0x01000193);
    hashed.h = h >>> 0;
  }
  return hashed.h.toString(16);
}

function tickOf(state: string): number {
  return Number((JSON.parse(state) as { tick?: number }).tick ?? 0);
}

/** `save` as a checkpoint holds it. `start`: a quest's or a run's, with nothing open over the game
 * (no summary, fall, wave or story page), as its first day stands once those are read. */
export function momentOf(save: Save, start: boolean): Moment {
  const { actions, careerId: _c, record: _r, page: _p, origin: _o, mode: _m, playedAt: _t, ...rest } = save;
  const list = { count: actions.length, hash: listHash(actions, actions.length), tick: tickOf(save.state) };
  if (!start) return { ...rest, list };
  const { revision, configHash, state, seed, scenario, actionsFrom, resumeSpeed, seenPopups, seenScenes, checkpoint } = rest;
  return { revision, configHash, state, seed, scenario, actionsFrom, speed: 0, resumeSpeed, seenPopups, seenScenes, checkpoint, list };
}

/** A checkpoint as the save it loads. Its actions are the first of `game`'s (the game in play)
 * when that game went through this moment; else they are not held anywhere, and the loaded game's
 * list starts at the checkpoint (`actionsFrom`). */
export function saveOfMoment(m: Moment, game: Pick<Save, 'seed' | 'actions' | 'actionsFrom'>): Save {
  const { list, ...rest } = m;
  // With none to hold, the empty list is the whole of it.
  const held =
    list.count === 0 ||
    (game.seed === m.seed && game.actionsFrom === m.actionsFrom && game.actions.length >= list.count && listHash(game.actions, list.count) === list.hash);
  return { ...rest, actions: held ? game.actions.slice(0, list.count) : [], actionsFrom: held ? m.actionsFrom : list.tick };
}

/** A quest's or a run's row: the same each time it is reached, so the later one replaces it. */
export type StartRow = { kind: 'quest'; quest: string; name: string } | { kind: 'run'; timeline: number; run: number; first: boolean };

export function rowId(slot: Slot, r: StartRow): string {
  return r.kind === 'quest' ? `${slot}:quest:${r.quest}` : `${slot}:run:${r.timeline}:${r.run}`;
}

/** The slot's autosaves past the newest `max`: the ones to drop. */
export function rolledOff(list: SaveMeta[], slot: Slot, max = MAX_AUTOSAVES): string[] {
  return inSlot(list, slot, 'auto')
    .slice(max)
    .map((m) => m.id);
}

/** The slot's runs that roll off as `timeline` is played (Matt): every run of the current and the
 * previous timeline stays, and the first of the three before those; so does Act 1's (timeline 0),
 * and any later timeline's, from a game that has gone back. */
export function runsRolledOff(list: SaveMeta[], slot: Slot, timeline: number): string[] {
  return inSlot(list, slot, 'run')
    .filter((m) => {
      const t = m.timeline ?? 0;
      if (t === 0 || t >= timeline - 1) return false;
      return !m.first || t <= timeline - MAX_TIMELINES;
    })
    .map((m) => m.id);
}

/** What goes when the store is full, first to last: the oldest runs, any slot's; then the first
 * runs of timelines no longer their slot's latest. Never a quest's, a kept one or an autosave. */
export function firstToGo(list: SaveMeta[]): string[] {
  const latest = new Map<Slot, number>();
  for (const m of list) if (m.kind === 'run') latest.set(m.slot, Math.max(latest.get(m.slot) ?? 0, m.timeline ?? 0));
  const age = (a: SaveMeta, b: SaveMeta) => a.at - b.at;
  const runs = list.filter((m) => m.kind === 'run' && !m.first).sort(age);
  const starts = list.filter((m) => m.kind === 'run' && m.first && (m.timeline ?? 0) < (latest.get(m.slot) ?? 0)).sort(age);
  return [...runs, ...starts].map((m) => m.id);
}

/** The slot's rows of a kind in the list's order: kept ones by name, runs from the latest, the
 * others newest first. */
export function inSlot(list: SaveMeta[], slot: Slot, kind: SaveMeta['kind']): SaveMeta[] {
  const of = list.filter((m) => m.slot === slot && m.kind === kind);
  if (kind === 'kept') return of.sort((a, b) => a.name.localeCompare(b.name) || a.at - b.at);
  if (kind === 'run') return of.sort((a, b) => (b.timeline ?? 0) - (a.timeline ?? 0) || (b.run ?? 0) - (a.run ?? 0));
  return of.sort((a, b) => b.at - a.at);
}

/** `name`, or `name (2)`, `name (3)`... while `taken` holds it (an imported save keeps both). */
export function freeName(name: string, taken: string[]): string {
  if (!taken.includes(name)) return name;
  for (let n = 2; ; n++) if (!taken.includes(`${name} (${n})`)) return `${name} (${n})`;
}

/** The names both lists hold, in `incoming`'s order (each once). */
export function clashes(have: { name: string }[], incoming: { name: string }[]): string[] {
  const held = new Set(have.map((x) => x.name));
  return [...new Set(incoming.map((x) => x.name).filter((n) => held.has(n)))];
}

/** `incoming` merged into `have` by name (Import libraries): a new name is added at the
 * end; a name already held is replaced in place (`overwrite`) or left as it is. Of two
 * incoming entries with one name the later wins. */
export function mergeByName<T extends { name: string }>(have: T[], incoming: T[], overwrite: boolean): T[] {
  const out = [...have];
  const fresh = new Map<string, number>();
  for (const x of incoming) {
    const at = out.findIndex((y) => y.name === x.name);
    if (at < 0) {
      fresh.set(x.name, out.length);
      out.push(x);
    } else if (overwrite || fresh.has(x.name)) out[at] = x;
  }
  return out;
}

// ---- files ------------------------------------------------------------------------------

const SAVE_FORMAT = 'hh-save/2';
export const LIBRARIES_FORMAT = 'hh-libraries/1';
const BACKUP_FORMAT = 'hh-backup/2';

/** Export libraries' file: every saved program and talent setup, as the engine holds them. */
export interface LibrariesFile {
  format: typeof LIBRARIES_FORMAT;
  rules_revision: number;
  programs: { name: string; entries: unknown[] }[];
  talents: { name: string; setup: unknown }[];
  /** (435) The startup program's name (absent: none marked). */
  startup?: string;
}

/** One checkpoint's file (its row's Export). */
export interface SaveFile {
  format: typeof SAVE_FORMAT;
  meta: SaveMeta;
  body: Moment;
}

/** The two libraries as a backup carries them. */
export interface Libraries {
  programs: unknown[];
  talents: unknown[];
  startup?: number | null;
}

/** Export everything's file: every slot's game with its whole action list, every checkpoint, both
 * libraries, the settings. */
export interface BackupFile {
  format: typeof BACKUP_FORMAT;
  at: number;
  rules_revision: number;
  /** The slot in play. */
  slot: Slot;
  games: { slot: Slot; save: Save }[];
  checkpoints: { meta: SaveMeta; body: Moment }[];
  /** `startup` (435): the startup program's slot in `programs`, null for none chosen;
   * absent while none was ever stored (the restored game's own mark is then taken). */
  libraries: Libraries;
  /** The browser's settings, as their storage keys hold them. */
  settings: Record<string, string>;
}

function parsed(text: string, format: string, what: string): Record<string, unknown> {
  let v: unknown;
  try {
    v = JSON.parse(text);
  } catch {
    throw new Error(panelText('notice.not_json', { what }));
  }
  const o = v as Record<string, unknown> | null;
  if (!o || typeof o !== 'object' || o.format !== format) {
    const is = o && typeof o === 'object' && typeof o.format === 'string' ? o.format : null;
    throw new Error(is === null ? panelText('notice.not_the_file', { what }) : panelText('notice.another_format', { what, format: is }));
  }
  return o;
}

const named = (x: unknown): x is { name: string } => !!x && typeof x === 'object' && typeof (x as { name?: unknown }).name === 'string';

const okSlot = (x: unknown): x is Slot => SLOTS.includes(x as Slot);

function okGame(s: unknown): boolean {
  const x = s as Save | null;
  return !!x && typeof x === 'object' && typeof x.state === 'string' && typeof x.seed === 'string';
}

function okSave(s: unknown): s is Save {
  return okGame(s) && Array.isArray((s as Save).actions);
}

function okMoment(b: unknown): b is Moment {
  const l = (b as Moment | null)?.list;
  return okGame(b) && !!l && typeof l === 'object' && Number.isInteger(l.count) && l.count >= 0 && typeof l.hash === 'string' && Number.isFinite(l.tick);
}

function okMeta(m: unknown): m is SaveMeta {
  const x = m as SaveMeta | null;
  if (!x || typeof x !== 'object' || typeof x.id !== 'string' || x.id === '' || typeof x.name !== 'string' || !Number.isFinite(x.at) || typeof x.when !== 'string') return false;
  if (!okSlot(x.slot)) return false;
  if (x.kind === 'quest') return typeof x.quest === 'string';
  if (x.kind === 'run') return Number.isInteger(x.timeline) && Number.isInteger(x.run);
  return x.kind === 'kept' || x.kind === 'auto';
}

export function readLibrariesFile(text: string): LibrariesFile {
  const o = parsed(text, LIBRARIES_FORMAT, 'a libraries file');
  const programs = Array.isArray(o.programs) ? o.programs.filter((p) => named(p) && Array.isArray((p as { entries?: unknown }).entries)) : [];
  const talents = Array.isArray(o.talents) ? o.talents.filter((t) => named(t) && 'setup' in (t as object)) : [];
  return {
    format: LIBRARIES_FORMAT,
    rules_revision: Number(o.rules_revision) || 0,
    programs: programs as LibrariesFile['programs'],
    talents: talents as LibrariesFile['talents'],
    ...(typeof o.startup === 'string' ? { startup: o.startup } : {}),
  };
}

export function readSaveFile(text: string): SaveFile {
  const o = parsed(text, SAVE_FORMAT, 'a save file');
  if (!okMeta(o.meta) || !okMoment(o.body)) throw new Error(panelText('notice.save_no_game'));
  return { format: SAVE_FORMAT, meta: o.meta, body: o.body };
}

export function readBackupFile(text: string): BackupFile {
  const o = parsed(text, BACKUP_FORMAT, 'a backup file');
  // Two under one slot, or one id: the first stands.
  const slots = new Set<Slot>();
  const games = (Array.isArray(o.games) ? o.games : []).filter((g): g is { slot: Slot; save: Save } => {
    if (!okSlot(g?.slot) || !okSave(g?.save) || slots.has(g.slot)) return false;
    slots.add(g.slot);
    return true;
  });
  if (games.length === 0) throw new Error(panelText('notice.backup_no_game'));
  const ids = new Set<string>();
  const checkpoints = (Array.isArray(o.checkpoints) ? o.checkpoints : []).filter((c): c is { meta: SaveMeta; body: Moment } => {
    if (!okMeta(c?.meta) || !okMoment(c?.body) || ids.has(c.meta.id)) return false;
    ids.add(c.meta.id);
    return true;
  });
  const lib = (o.libraries ?? {}) as { programs?: unknown; talents?: unknown; startup?: unknown };
  const programs = Array.isArray(lib.programs) ? lib.programs : [];
  // 435: the startup mark, a slot of `programs` or null; anything else reads as none kept.
  const s = lib.startup;
  const startup = s === null ? { startup: null } : typeof s === 'number' && Number.isInteger(s) && s >= 0 && s < programs.length ? { startup: s } : {};
  const settings: Record<string, string> = {};
  for (const [k, v] of Object.entries((o.settings ?? {}) as Record<string, unknown>)) if (typeof v === 'string') settings[k] = v;
  return {
    format: BACKUP_FORMAT,
    at: Number(o.at) || 0,
    rules_revision: Number(o.rules_revision) || 0,
    slot: okSlot(o.slot) && slots.has(o.slot) ? o.slot : games[0].slot,
    games,
    checkpoints,
    libraries: { programs, talents: Array.isArray(lib.talents) ? lib.talents : [], ...startup },
    settings,
  };
}

// ---- the store's side -------------------------------------------------------------------

/** What store.ts hands over (`initSaves`). */
export interface Host {
  /** The slot in play. */
  slot(): Slot;
  /** The game in play as a save (`settle`: the clock's owed days played first). */
  snapshot(settle: boolean): Save;
  /** The engine's fingerprint of a state. */
  fingerprint(state: string): string;
  /** Where a state stands, as a row reads. */
  when(state: string): string;
  /** Why nothing may replace the game now (another tab plays it, the autopilot), or null. */
  blocked(): string | null;
  /** Why this build's engine can't read a game, or null. */
  unreadable(save: Pick<Save, 'revision' | 'configHash' | 'state'>): string | null;
  /** Stops the autoplayers and the clock, the owed days played and logged. */
  settle(): void;
  /** The clock again, after a leave that failed. */
  resume(): void;
  /** Writes `save` as the slot's game and reloads the page to it; false if it couldn't
   * (398: it may wait, its actions are written to IndexedDB first). */
  leave(save: Save, why: string): boolean | Promise<boolean>;
  /** Every slot's game but the one in play, with its whole action list. */
  otherGames(): Promise<{ slot: Slot; save: Save }[]>;
  /** Every slot's game replaced, then `then` run: all of it or none. Why it failed, or null. */
  replaceGames(games: { slot: Slot; save: Save }[], then: () => Promise<void>): Promise<string | null>;
  /** Reloads the page to `slot`'s game, just written. */
  reload(why: string, slot: Slot): void;
  /** The libraries and settings in browser storage, and writing them (a backup's). */
  libraries(): Libraries;
  settings(): Record<string, string>;
  restore(settings: Record<string, string>, libraries: Libraries): void;
  /** Every key of the game's gone from browser storage, then the page reloaded. */
  wipe(): void;
  revision(): number;
  /** This build's config, as its hash. */
  configHash(): string;
  notice(text: string | null): void;
  emit(): void;
  download(text: string, name: string): void;
}

/** `s` as a load writes it: paused. 446: with nothing holding its clock (a run summary, a fall,
 * a story page), the speed before a screen that does is the pause too, so "Keep previous" after
 * a retirement stays paused. */
export function pausedSave(s: Save): Save {
  const holding = !!s.summary || !!s.fall || (s.storyPages?.length ?? 0) > 0;
  return { ...s, speed: 0, ...(holding ? {} : { speedBeforeHold: 0 as const }) };
}

let host: Host;
let db: SaveDb = memoryDb();
let ready: Promise<void> = Promise.resolve();
/** (399) A load, restore or wipe is under way (the page reloads when it lands): a second
 * one asked meanwhile (a double click) is ignored, never queued behind it to fail as
 * "another tab". */
let leaving = false;
/** One write at a time, in the order asked. */
let chain: Promise<unknown> = Promise.resolve();

/** What the Menu's Saves tab reads. */
export const savesView: {
  /** The list has been read. */
  ready: boolean;
  /** False: the browser gave no store, so checkpoints last only until the page reloads (a load reloads it). */
  durable: boolean;
  /** Every slot's. */
  list: SaveMeta[];
  /** Checkpoints this build's engine can't read ("older version"): id to why. */
  unreadable: Map<string, string>;
} = { ready: false, durable: true, list: [], unreadable: new Map() };

function queued<T>(f: () => Promise<T>): Promise<T> {
  const next = chain.then(() => ready).then(f, f);
  chain = next.catch(() => {});
  return next;
}

async function relist(): Promise<void> {
  savesView.list = await db.list();
  host.emit();
}

/** Says why a store operation failed (storage full, blocked), and leaves the game playing. */
function failed(what: string, e: unknown): void {
  console.warn(what, e);
  host.notice(panelText('notice.store_failed', { what, why: e instanceof Error ? e.message : String(e) }));
}

/** Opens the store and reads the list. `open`: the store to use (the unit checks hand
 * `memoryDb`). */
export function initSaves(h: Host, open: () => Promise<SaveDb>): Promise<void> {
  host = h;
  leaving = false;
  savesView.ready = false;
  ready = open()
    .catch((e) => {
      console.warn('no save store', e);
      return memoryDb();
    })
    .then((d) => {
      db = d;
      savesView.durable = d.durable;
    });
  return queued(async () => {
    try {
      savesView.list = await db.list();
    } catch (e) {
      console.warn('checkpoints unreadable', e);
    }
    savesView.ready = true;
    host.emit();
  });
}

/** Marks the slot's checkpoints from another revision or config that this build can't read (the
 * Saves tab asks as it opens: each has to be read). */
export async function checkOlder(): Promise<void> {
  for (const m of savesView.list) {
    if (m.slot !== host.slot()) continue;
    if (m.revision === host.revision() && m.configHash === host.configHash()) continue;
    if (savesView.unreadable.has(m.id)) continue;
    try {
      const why = host.unreadable(await bodyOf(m.id));
      if (why) {
        savesView.unreadable.set(m.id, why);
        host.emit();
      }
    } catch {
      savesView.unreadable.set(m.id, panelText('saves.reason_unread'));
      host.emit();
    }
  }
}

async function bodyOf(id: string): Promise<Moment> {
  const raw = await db.body(id);
  if (raw === null) throw new Error(panelText('saves.gone'));
  return JSON.parse(raw) as Moment;
}

/** (399) A page whose game another tab took over stores nothing of it: says why and returns true. */
function refused(): boolean {
  const why = host.blocked();
  if (why) host.notice(why);
  return why !== null;
}

/** The last row's time: two in one millisecond still sort in the order made. */
let lastAt = 0;

function nextAt(): number {
  lastAt = Math.max(Date.now(), lastAt + 1, ...savesView.list.map((m) => m.at + 1));
  return lastAt;
}

const freshId = (slot: Slot, kind: 'kept' | 'auto', at: number) => `${slot}:${kind}:${at}:${Math.random().toString(36).slice(2, 8)}`;

/** The game in play's row and body. `start`: a quest's or a run's (`StartRow`). */
function rowNow(save: Save, row: { kind: 'kept' | 'auto'; name: string } | StartRow): { meta: SaveMeta; text: string } {
  const start = row.kind === 'quest' || row.kind === 'run';
  const text = JSON.stringify(momentOf(save, start));
  const at = nextAt();
  const slot = host.slot();
  const meta: SaveMeta = {
    name: '',
    ...row,
    id: start ? rowId(slot, row) : freshId(slot, row.kind, at),
    slot,
    at,
    revision: save.revision,
    configHash: save.configHash,
    when: host.when(save.state),
    size: text.length,
    mark: markOf(save, host.fingerprint(save.state)),
  };
  return { meta, text };
}

const isFull = (e: unknown) => (e as { name?: string } | null)?.name === 'QuotaExceededError';

/** Writes a row; the store full, the oldest runs make room (`firstToGo`). */
async function put(meta: SaveMeta, text: string): Promise<void> {
  for (;;) {
    try {
      await db.put(meta, text);
      savesView.unreadable.delete(meta.id);
      return;
    } catch (e) {
      const gone = isFull(e) ? firstToGo(await db.list()).find((id) => id !== meta.id) : undefined;
      if (gone === undefined) throw e;
      await db.remove([gone]);
    }
  }
}

/** Keep this moment: the game as it stands, by a name of the player's. Resolves with the row's
 * id, or null if it failed (said in the notice line). */
export function keepNow(name: string): Promise<string | null> {
  name = name.trim();
  if (!name || refused()) return Promise.resolve(null);
  const save = host.snapshot(true);
  return queued(async () => {
    const { meta, text } = rowNow(save, { kind: 'kept', name: keptName(name, host.slot()) });
    await put(meta, text);
    await relist();
    return meta.id;
  }).catch((e) => (failed(panelText('saves.what_keep'), e), null));
}

const keptName = (name: string, slot: Slot, but?: string) =>
  freeName(
    name,
    savesView.list.filter((m) => m.slot === slot && m.kind === 'kept' && m.id !== but).map((m) => m.name),
  );

/** Keep on a row: a copy of it by a name of the player's, which never rolls off. */
export function keep(id: string, name: string): Promise<string | null> {
  name = name.trim();
  if (!name || refused()) return Promise.resolve(null);
  return queued(async () => {
    const m = savesView.list.find((x) => x.id === id);
    const text = m ? await db.body(id) : null;
    if (!m || text === null) throw new Error(panelText('saves.gone'));
    const at = nextAt();
    const { quest: _q, timeline: _t, run: _r, first: _f, ...rest } = m;
    // Its own time stays: when the moment was, not when it was kept.
    const meta: SaveMeta = { ...rest, id: freshId(m.slot, 'kept', at), kind: 'kept', name: keptName(name, m.slot) };
    await put(meta, text);
    await relist();
    return meta.id;
  }).catch((e) => (failed(panelText('saves.what_keep'), e), null));
}

/** Rename a kept one; under a name another holds, it is "name (2)". */
export function rename(id: string, name: string): Promise<void> {
  name = name.trim();
  if (!name || refused()) return Promise.resolve();
  return queued(async () => {
    await db.rename(id, keptName(name, host.slot(), id));
    await relist();
  }).catch((e) => failed(panelText('saves.what_rename'), e));
}

export function remove(id: string): Promise<void> {
  if (refused()) return Promise.resolve();
  return queued(async () => {
    await db.remove([id]);
    savesView.unreadable.delete(id);
    await relist();
  }).catch((e) => failed(panelText('saves.what_delete'), e));
}

/** An autosave of the game in play, unless an autosave or a kept checkpoint of the slot already
 * holds this very moment; the oldest past `MAX_AUTOSAVES` drop off. */
export function autosave(): Promise<void> {
  const save = host.snapshot(false);
  const made = rowNow(save, { kind: 'auto', name: '' });
  return queued(() => autosaveOf(made)).catch((e) => failed(panelText('saves.what_keep'), e));
}

async function autosaveOf({ meta, text }: { meta: SaveMeta; text: string }): Promise<void> {
  if (savesView.list.some((m) => m.slot === meta.slot && (m.kind === 'auto' || m.kind === 'kept') && m.mark === meta.mark)) return;
  await put(meta, text);
  const drop = rolledOff(await db.list(), meta.slot);
  if (drop.length > 0) await db.remove(drop);
  await relist();
}

/** The game in play stands at a main quest's opening or on a run's first day: its row, in place
 * of the one from the last time it was reached; `timeline`: the one played now, whose runs and
 * the previous one's stay (`runsRolledOff`). */
export function capture(row: StartRow, timeline: number): void {
  const made = rowNow(host.snapshot(false), row);
  void queued(async () => {
    await put(made.meta, made.text);
    if (row.kind === 'run') {
      const drop = runsRolledOff(await db.list(), made.meta.slot, timeline);
      if (drop.length > 0) await db.remove(drop);
    }
    await relist();
  }).catch((e) => failed(panelText('saves.what_keep'), e));
}

/** A slot's checkpoints gone; `keepKept`: but for the kept ones (a new game in a slot whose game
 * could not be read, and was set aside). */
export function clearSlot(slot: Slot, keepKept: boolean): Promise<void> {
  return queued(async () => {
    await db.remove((await db.list()).filter((m) => m.slot === slot && !(keepKept && m.kind === 'kept')).map((m) => m.id));
    await relist();
  });
}

/** Resolves once everything asked of the store so far has landed. */
export function storeIdle(): Promise<void> {
  return queued(async () => {});
}

/** A slot's stored action list gone (its game was deleted). */
export function dropActions(key: string): Promise<void> {
  return queued(() => db.dropChunks([key]));
}

/** The one way a stored game replaces the game in play: the game in play is autosaved, and the
 * page reloads to the loaded one, paused. */
export function leaveTo(save: Save, name: string, from?: SaveMeta): Promise<void> {
  if (leaving) return Promise.resolve();
  if (refused()) return Promise.resolve();
  const unread = host.unreadable(save);
  if (unread) {
    host.notice(panelText('saves.too_old', { name, why: unread }));
    return Promise.resolve();
  }
  leaving = true;
  host.settle();
  const now = host.snapshot(false);
  const made = rowNow(now, { kind: 'auto', name: '' });
  return queued(async () => {
    try {
      // 399: a game loaded from a checkpoint and not played since is that checkpoint: no autosave
      // of it, so looking through the list never rolls the game played before off the autosaves.
      if (!unchangedCopy(now, made.meta.mark)) await autosaveOf(made);
    } catch (e) {
      leaving = false;
      host.resume();
      return failed(panelText('saves.what_load', { name }), e);
    }
    const loaded: Save = { ...pausedSave(save), careerId: undefined, record: null, page: undefined, origin: from ? { id: from.id, at: from.at, mark: '' } : undefined };
    if (!(await host.leave(loaded, name))) {
      leaving = false;
      host.resume();
    }
  });
}

/** (399) Whether `save`, standing at `mark`, is the checkpoint it was loaded from, unplayed, and
 * that one is still listed (632: not a later one in its row). */
function unchangedCopy(save: Save, mark: string): boolean {
  const o = save.origin;
  return !!o && !!o.mark && o.mark === mark && savesView.list.some((m) => m.id === o.id && m.at === o.at);
}

/** Load: jumps to a checkpoint. `name`: what the row is called. */
export function load(id: string, name: string): Promise<void> {
  const m = savesView.list.find((x) => x.id === id);
  if (!m) return Promise.resolve();
  return queued(() => bodyOf(id)).then(
    // The owed days first: the list its actions are read from is the game's.
    (b) => leaveTo(saveOfMoment(b, host.snapshot(true)), name, m),
    (e) => failed(panelText('saves.what_load', { name }), e),
  );
}

/** The local date in an exported file's name: "2026-12-31". */
export function dateStamp(d = new Date()): string {
  const p = (n: number) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
}
const fileName = (name: string) => name.replace(/[^A-Za-z0-9 _.-]+/g, '_').trim() || 'save';

/** A row's Export: that checkpoint as a file. */
export function exportOne(id: string, name: string): Promise<void> {
  const m = savesView.list.find((x) => x.id === id);
  if (!m) return Promise.resolve();
  return queued(() => bodyOf(id)).then(
    (b) => host.download(JSON.stringify({ format: SAVE_FORMAT, meta: { ...m, name }, body: b } satisfies SaveFile), `helium-hustle-save-${fileName(name)}.json`),
    (e) => failed(panelText('saves.what_export'), e),
  );
}

/** Import save: a save file's game joins the kept checkpoints of the slot in play. */
export function importOne(text: string): Promise<string | null> {
  if (refused()) return Promise.resolve(null);
  let f: SaveFile;
  try {
    f = readSaveFile(text);
  } catch (e) {
    host.notice(e instanceof Error ? e.message : String(e));
    return Promise.resolve(null);
  }
  return queued(async () => {
    const slot = host.slot();
    const body = JSON.stringify(f.body);
    const { quest: _q, timeline: _t, run: _r, first: _f, ...rest } = f.meta;
    // 399: a file's time from a clock ahead is brought to now, so later ones sort and read by
    // their own time (`nextAt` puts each past every listed one).
    const meta: SaveMeta = { ...rest, at: Math.min(f.meta.at, Date.now()), id: freshId(slot, 'kept', Date.now()), slot, kind: 'kept', name: keptName(f.meta.name || f.meta.when, slot), size: body.length };
    await put(meta, body);
    await relist();
    void checkOlder();
    return meta.id;
  }).catch((e) => (failed(panelText('saves.what_import'), e), null));
}

/** Export everything: every slot's game, every checkpoint, both libraries and the settings. */
export function exportEverything(): Promise<void> {
  // 399: a page another tab took over would export its older game.
  if (refused()) return Promise.resolve();
  const game = { slot: host.slot(), save: withoutPage(host.snapshot(true)) };
  return queued(async () => {
    const checkpoints: BackupFile['checkpoints'] = [];
    for (const meta of await db.list()) checkpoints.push({ meta, body: await bodyOf(meta.id) });
    const games = [game, ...(await host.otherGames()).map((g) => ({ ...g, save: withoutPage(g.save) }))].sort((a, b) => a.slot - b.slot);
    const file: BackupFile = { format: BACKUP_FORMAT, at: Date.now(), rules_revision: host.revision(), slot: game.slot, games, checkpoints, libraries: host.libraries(), settings: host.settings() };
    host.download(JSON.stringify(file), `helium-hustle-backup-${dateStamp()}.json`);
  }).catch((e) => failed(panelText('saves.what_export_all'), e));
}

/** A game as a file holds it: no page claim, no log of its own (a load opens one). */
const withoutPage = (s: Save): Save => ({ ...s, careerId: undefined, record: null, page: undefined, origin: undefined });

/** The backup's games this build reads (Import everything's question says which it does not). */
export function backupReads(f: BackupFile): BackupFile['games'] {
  return f.games.filter((g) => host.unreadable(g.save) === null);
}

/** Import everything: the file's games, checkpoints, libraries and settings replace the browser's,
 * and the page reloads to the file's slot in play, paused; the game in play joins that slot's
 * autosaves first. A game this build can't read is left out, its checkpoints with it. All of the
 * games and checkpoints land or none does (429: storage may not take them): the browser then
 * holds what it did, and the game plays on. Not on a visit without the store (638): the checkpoints
 * and the game in play would go with the page as it reloads. The caller has confirmed. */
export function importEverything(f: BackupFile): Promise<void> {
  if (leaving) return Promise.resolve();
  if (refused()) return Promise.resolve();
  if (!db.durable) {
    host.notice(panelText('saves.import_no_store'));
    return Promise.resolve();
  }
  const games = backupReads(f);
  if (games.length === 0) {
    host.notice(panelText('saves.backup_too_old'));
    return Promise.resolve();
  }
  const slot = games.some((g) => g.slot === f.slot) ? f.slot : games[0].slot;
  leaving = true;
  host.settle();
  const made = rowNow(host.snapshot(false), { kind: 'auto', name: '' });
  return queued(async () => {
    // First: a page closed partway through what follows must not have lost the game in play.
    try {
      await autosaveOf(made);
    } catch (e) {
      leaving = false;
      host.resume();
      return failed(panelText('saves.what_import_all'), e);
    }
    const rows = f.checkpoints
      .filter((c) => games.some((g) => g.slot === c.meta.slot))
      .map((c) => {
        const body = JSON.stringify(c.body);
        // 399: no time ahead of now (the game in play's autosave stays the newest).
        return { meta: { ...c.meta, at: Math.min(c.meta.at, Date.now()), size: body.length }, body };
      });
    // The game in play, replaced by the backup's: kept as the newest autosave.
    rows.push({ meta: { ...made.meta, id: freshId(slot, 'auto', made.meta.at), slot }, body: made.text });
    const drop = new Set(
      rolledOff(
        rows.map((r) => r.meta),
        slot,
      ),
    );
    const why = await host.replaceGames(
      games.map((g) => ({ slot: g.slot, save: pausedSave(withoutPage(g.save)) })),
      () => db.replaceAll(rows.filter((r) => !drop.has(r.meta.id))),
    );
    if (why !== null) {
      leaving = false;
      host.resume();
      return failed(panelText('saves.what_import_all'), new Error(why));
    }
    host.restore(f.settings, f.libraries);
    host.reload('a backup restored', slot);
  });
}

/** Wipe everything: every slot's game and checkpoints, both libraries and the settings. The
 * caller has confirmed. */
export function wipeEverything(): Promise<void> {
  if (leaving) return Promise.resolve();
  leaving = true;
  host.settle();
  return queued(async () => {
    try {
      await db.clear();
    } catch (e) {
      leaving = false;
      host.resume();
      return failed(panelText('saves.what_wipe'), e);
    }
    // 399: a page that did not open IndexedDB (blocked by an older tab, a passing failure)
    // cleared only its stand-in: the database itself is deleted too (it may wait for
    // the other tab to close).
    if (!db.durable) dropDatabase();
    host.wipe();
  });
}
