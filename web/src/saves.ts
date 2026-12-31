// The Menu's saves (396, Matt, Dec 18): named saves, the rolling autosaves, the two restart
// points (the start of the current run and of the current timeline), and the files (one
// save, the two libraries, everything). Kept in `savedb.ts`'s store; the game in play stays
// `save.ts`'s `hh.save`. Loading anything goes one way (`leaveTo`): the game in play is
// autosaved first, the loaded game's restart points are written, then the page reloads to
// the loaded game, paused. store.ts hands this module its internals (`initSaves`), as it
// does autoplay.ts. The pure helpers at the top are unit-checked (scripts/unit.mjs).

import type { Save } from './save';
// `.ts`: Node runs this file as it is for the unit checks.
import { dropDatabase, memoryDb, type SaveDb, type SaveMeta } from './savedb.ts';
import { panelText } from './panelText.ts';

/** A restart point: a game's state on the first day of a run, with what a save keeps beside
 * the state. Its actions are the first `actions` of its game's list (a point is always
 * behind the game it belongs to). */
export interface Point {
  state: string;
  actions: number;
  tick: number;
  seed: string;
  /** The run, and the timelines ended before it, it is the start of. */
  run: number;
  ended: number;
  /** A timeline was open (false through Act 1). */
  timeline: boolean;
  revision: number;
  configHash: string;
  /** Where it stands, as a save's row reads. */
  when: string;
  seenPopups: string[];
  seenScenes: string[];
}

/** The two points the game keeps (null: not kept, the game was loaded mid-run). */
export interface Points {
  run: Point | null;
  timeline: Point | null;
}

export const NO_POINTS: Points = { run: null, timeline: null };

/** A stored save's game: the save as `hh.save` holds one, and its own restart points. */
export interface SaveBody {
  save: Save;
  points: Points;
}

/** Autosaves kept, newest first; older ones drop off. */
export const MAX_AUTOSAVES = 5;
/** An autosave at most this often while the game is played. */
export const AUTOSAVE_MS = 5 * 60 * 1000;

/** A game's moment, to tell two snapshots apart: its state's fingerprint (the engine's)
 * and how many actions led to it. */
export function markOf(s: Pick<Save, 'seed' | 'actions'>, fingerprint: string): string {
  return `${s.seed}:${s.actions.length}:${fingerprint}`;
}

/** Where the game in play stands, for `pointFits`. */
export interface Standing {
  seed: string;
  tick: number;
  run: number;
  ended: number;
  timeline: boolean;
}

/** A stored point belongs to the game in play: the same seed and timeline, not ahead of it,
 * and for the run's point the same run. */
export function pointFits(p: Point | null, which: keyof Points, now: Standing): p is Point {
  if (!p || typeof p.state !== 'string') return false;
  if (p.seed !== now.seed || p.ended !== now.ended || p.timeline !== now.timeline || p.tick > now.tick) return false;
  return which === 'timeline' || p.run === now.run;
}

/** The autosaves past the newest `max`: the ones to drop. */
export function rolledOff(list: SaveMeta[], max = MAX_AUTOSAVES): string[] {
  return list
    .filter((m) => m.kind === 'auto')
    .sort((a, b) => b.at - a.at)
    .slice(max)
    .map((m) => m.id);
}

/** The Menu's order: named saves by name, autosaves newest first. */
export function sorted(list: SaveMeta[], kind: SaveMeta['kind']): SaveMeta[] {
  const of = list.filter((m) => m.kind === kind);
  return kind === 'auto' ? of.sort((a, b) => b.at - a.at) : of.sort((a, b) => a.name.localeCompare(b.name) || a.at - b.at);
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

const SAVE_FORMAT = 'hh-save/1';
export const LIBRARIES_FORMAT = 'hh-libraries/1';
const BACKUP_FORMAT = 'hh-backup/1';

/** Export libraries' file: every saved program and talent setup, as the engine holds them. */
export interface LibrariesFile {
  format: typeof LIBRARIES_FORMAT;
  rules_revision: number;
  programs: { name: string; entries: unknown[] }[];
  talents: { name: string; setup: unknown }[];
  /** (435) The startup program's name (absent: none marked). */
  startup?: string;
}

/** One save's file (its row's Export). */
export interface SaveFile {
  format: typeof SAVE_FORMAT;
  meta: SaveMeta;
  body: SaveBody;
}

/** The two libraries as a backup carries them. */
export interface Libraries {
  programs: unknown[];
  talents: unknown[];
  startup?: number | null;
}

/** Export everything's file: the game in play, every save, both libraries, the settings. */
export interface BackupFile {
  format: typeof BACKUP_FORMAT;
  at: number;
  rules_revision: number;
  game: SaveBody;
  saves: { meta: SaveMeta; body: SaveBody }[];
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

function okBody(b: unknown): b is SaveBody {
  const s = (b as SaveBody | null)?.save;
  return !!s && typeof s === 'object' && typeof s.state === 'string' && Array.isArray(s.actions) && typeof s.seed === 'string';
}

function okMeta(m: unknown): m is SaveMeta {
  const x = m as SaveMeta | null;
  return !!x && typeof x === 'object' && typeof x.id === 'string' && x.id !== '' && typeof x.name === 'string' && typeof x.at === 'number' && (x.kind === 'named' || x.kind === 'auto');
}

/** A body's points, each kept only if it is one. */
function pointsOf(b: SaveBody): Points {
  const ok = (p: Point | null | undefined) => (p && typeof p === 'object' && typeof p.state === 'string' && typeof p.actions === 'number' ? p : null);
  return { run: ok(b.points?.run), timeline: ok(b.points?.timeline) };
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
  if (!okMeta(o.meta) || !okBody(o.body)) throw new Error(panelText('notice.save_no_game'));
  return { format: SAVE_FORMAT, meta: o.meta, body: { save: o.body.save, points: pointsOf(o.body) } };
}

export function readBackupFile(text: string): BackupFile {
  const o = parsed(text, BACKUP_FORMAT, 'a backup file');
  if (!okBody(o.game)) throw new Error(panelText('notice.backup_no_game'));
  // Two rows under one id: the first stands.
  const ids = new Set<string>();
  const saves = (Array.isArray(o.saves) ? o.saves : []).filter((s): s is { meta: SaveMeta; body: SaveBody } => {
    if (!okMeta(s?.meta) || !okBody(s?.body) || ids.has(s.meta.id)) return false;
    ids.add(s.meta.id);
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
    game: { save: o.game.save, points: pointsOf(o.game) },
    saves: saves.map((s) => ({ meta: s.meta, body: { save: s.body.save, points: pointsOf(s.body) } })),
    libraries: { programs, talents: Array.isArray(lib.talents) ? lib.talents : [], ...startup },
    settings,
  };
}

/** A restart point as the save it loads: its game's first `actions` actions, nothing open. */
export function saveOfPoint(p: Point, game: Save): Save {
  return {
    revision: p.revision,
    configHash: p.configHash,
    state: p.state,
    seed: p.seed,
    scenario: game.scenario,
    actions: game.actions.slice(0, p.actions),
    speed: 0,
    resumeSpeed: game.resumeSpeed,
    seenPopups: p.seenPopups,
    seenScenes: p.seenScenes,
    record: null,
    ...(game.checkpoint ? { checkpoint: game.checkpoint } : {}),
  };
}

// ---- the store's side -------------------------------------------------------------------

/** What store.ts hands over (`initSaves`). */
export interface Host {
  /** The game in play as a save (`settle`: the clock's owed days played first). */
  snapshot(settle: boolean): Save;
  /** The engine's fingerprint of a state. */
  fingerprint(state: string): string;
  /** Where a state stands, as a row reads. */
  when(state: string): string;
  points(): Points;
  /** Why nothing may replace the game now (another tab plays it, the autopilot), or null. */
  blocked(): string | null;
  /** Why this build's engine can't read `save`, or null. */
  unreadable(save: Save): string | null;
  /** Stops the autoplayers and the clock, the owed days played and logged. */
  settle(): void;
  /** The clock again, after a leave that failed. */
  resume(): void;
  /** Writes `save` as the game in play and reloads the page to it; false if it couldn't
   * (398: it may wait, its actions are written to IndexedDB first). */
  leave(save: Save, why: string): boolean | Promise<boolean>;
  /** Reloads the page to the game in play, paused (a restore that kept it); `notice`, said
   * after the reload, after the notice standing now (a failed `leave`'s reason). */
  reload(why: string, notice?: string): void;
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

const POINTS_KEY = 'points';

let host: Host;
let db: SaveDb = memoryDb();
let ready: Promise<void> = Promise.resolve();
/** (399) A load, restore or wipe is under way (the page reloads when it lands): a second
 * one asked meanwhile (a double click, Load then Restart) is ignored, never queued behind
 * it to fail as "another tab" and put the old game's restart points back. */
let leaving = false;
/** One write at a time, in the order asked. */
let chain: Promise<unknown> = Promise.resolve();

/** What the Menu's Saves tab reads. */
export const savesView: {
  /** The list has been read. */
  ready: boolean;
  /** False: the browser gave no store, so saves last only until the page reloads (a load reloads it). */
  durable: boolean;
  list: SaveMeta[];
  /** Saves this build's engine can't read ("older version"): id to why. */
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

/** Opens the store and reads the list; resolves with the stored restart points. `open`: the
 * store to use (the unit checks hand `memoryDb`). */
export function initSaves(h: Host, open: () => Promise<SaveDb>): Promise<Points> {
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
    let stored: Points = NO_POINTS;
    try {
      const raw = await db.get(POINTS_KEY);
      const v = raw ? (JSON.parse(raw) as Points) : null;
      if (v && typeof v === 'object') stored = { run: v.run ?? null, timeline: v.timeline ?? null };
    } catch (e) {
      console.warn('restart points unreadable', e);
    }
    try {
      savesView.list = await db.list();
    } catch (e) {
      console.warn('saves unreadable', e);
    }
    savesView.ready = true;
    host.emit();
    void checkOlder();
    return stored;
  });
}

/** Marks the saves from another revision or config that this build can't read. */
async function checkOlder(): Promise<void> {
  for (const m of savesView.list) {
    if (m.revision === host.revision() && m.configHash === host.configHash()) continue;
    if (savesView.unreadable.has(m.id)) continue;
    try {
      const b = await bodyOf(m.id);
      const why = host.unreadable(b.save);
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

async function bodyOf(id: string): Promise<SaveBody> {
  const raw = await db.body(id);
  if (raw === null) throw new Error('the save is gone');
  return JSON.parse(raw) as SaveBody;
}

/** The game's restart points changed (a new run, a new timeline, a new game): kept. */
export function keepPoints(points: Points): void {
  const text = JSON.stringify(points);
  void queued(() => db.set(POINTS_KEY, text)).catch((e) => console.warn('restart points not kept', e));
}

/** (399) A page whose game is a stand-in (the saved one held, or playing in another tab)
 * stores nothing of it: says why and returns true. */
function refused(): boolean {
  const why = host.blocked();
  if (why) host.notice(why);
  return why !== null;
}

/** The last save's time: two saves in one millisecond still sort in the order made. */
let lastAt = 0;

function metaOf(kind: SaveMeta['kind'], name: string, save: Save, body: string, id?: string): SaveMeta {
  const at = Math.max(Date.now(), lastAt + 1, ...savesView.list.map((m) => m.at + 1));
  lastAt = at;
  return {
    id: id ?? `${kind}:${at}:${Math.random().toString(36).slice(2, 8)}`,
    kind,
    name,
    at,
    revision: save.revision,
    configHash: save.configHash,
    when: host.when(save.state),
    size: body.length,
    mark: markOf(save, host.fingerprint(save.state)),
  };
}

/** The game in play as a stored body: no page claim, no log of its own (a load opens one). */
function bodyNow(settle: boolean): { save: Save; text: string } {
  const save: Save = { ...host.snapshot(settle), careerId: undefined, record: null, page: undefined };
  return { save, text: JSON.stringify({ save, points: host.points() } satisfies SaveBody) };
}

/** Save as: a new named save, or over the one of that name (as the Programs Library's
 * Save). Resolves with the row's id, or null if it failed (said in the notice line). */
export function saveAs(name: string): Promise<string | null> {
  name = name.trim();
  if (!name || refused()) return Promise.resolve(null);
  const { save, text } = bodyNow(true);
  return queued(async () => {
    const old = savesView.list.find((m) => m.kind === 'named' && m.name === name);
    const meta = metaOf('named', name, save, text, old?.id);
    await db.put(meta, text);
    savesView.unreadable.delete(meta.id);
    await relist();
    return meta.id;
  }).catch((e) => (failed('Save', e), null));
}

/** Overwrite: the game in play over this named save, its name kept. */
export function overwrite(id: string): Promise<string | null> {
  if (refused()) return Promise.resolve(null);
  const { save, text } = bodyNow(true);
  return queued(async () => {
    const m = savesView.list.find((x) => x.id === id && x.kind === 'named');
    if (!m) return null;
    await db.put(metaOf('named', m.name, save, text, m.id), text);
    savesView.unreadable.delete(m.id);
    await relist();
    return m.id;
  }).catch((e) => (failed('Overwrite', e), null));
}

/** Rename: refused for a name another named save holds (Save as and Overwrite go by it). */
export function rename(id: string, name: string): Promise<void> {
  name = name.trim();
  if (!name) return Promise.resolve();
  return queued(async () => {
    if (savesView.list.some((m) => m.kind === 'named' && m.name === name && m.id !== id)) return host.notice(panelText('saves.name_taken', { name }));
    await db.rename(id, name);
    await relist();
  }).catch((e) => failed('Rename', e));
}

export function remove(id: string): Promise<void> {
  return queued(async () => {
    await db.remove([id]);
    savesView.unreadable.delete(id);
    await relist();
  }).catch((e) => failed('Delete', e));
}

/** An autosave of the game in play, unless the newest save already holds this very moment;
 * the oldest past `MAX_AUTOSAVES` drop off. Never touches a named save. */
export function autosave(): Promise<void> {
  const { save, text } = bodyNow(false);
  return queued(() => autosaveOf(save, text)).catch((e) => console.warn('autosave not kept', e));
}

async function autosaveOf(save: Save, text: string): Promise<void> {
  const meta = metaOf('auto', 'Autosave', save, text);
  const newest = [...savesView.list].sort((a, b) => b.at - a.at)[0];
  if (newest?.mark === meta.mark) return;
  await db.put(meta, text);
  const list = await db.list();
  const drop = rolledOff(list);
  if (drop.length > 0) await db.remove(drop);
  await relist();
}

/** The one way a stored game replaces the game in play: the game in play is autosaved, the
 * loaded game's restart points are written, and the page reloads to it, paused. */
export function leaveTo(body: SaveBody, name: string, from?: string): Promise<void> {
  if (leaving) return Promise.resolve();
  const why = host.blocked();
  if (why) {
    host.notice(why);
    return Promise.resolve();
  }
  const unread = host.unreadable(body.save);
  if (unread) {
    host.notice(panelText('saves.too_old', { name, why: unread }));
    return Promise.resolve();
  }
  leaving = true;
  host.settle();
  const now = bodyNow(false);
  const before = JSON.stringify(host.points());
  return queued(async () => {
    try {
      // 399: a game loaded from a save and not played since is that save: no autosave of it,
      // so looking through saves never rolls the game played before off the autosaves.
      if (!unchangedCopy(now.save)) await autosaveOf(now.save, now.text);
      await db.set(POINTS_KEY, JSON.stringify(body.points));
    } catch (e) {
      leaving = false;
      host.resume();
      return failed(`Loading "${name}"`, e);
    }
    const loaded: Save = { ...pausedSave(body.save), careerId: undefined, record: null, page: undefined, origin: from ? { id: from, mark: '' } : undefined };
    if (!(await host.leave(loaded, name))) {
      // The game in play goes on: its points again.
      leaving = false;
      await db.set(POINTS_KEY, before).catch(() => {});
      host.resume();
    }
  });
}

/** (399) Whether `save` is the Menu save it was loaded from, unplayed, and that save is still
 * listed. */
function unchangedCopy(save: Save): boolean {
  const o = save.origin;
  return !!o && !!o.mark && o.mark === markOf(save, host.fingerprint(save.state)) && savesView.list.some((m) => m.id === o.id);
}

/** Load: a named save or an autosave. */
export function load(id: string): Promise<void> {
  const m = savesView.list.find((x) => x.id === id);
  if (!m) return Promise.resolve();
  return queued(() => bodyOf(id)).then(
    (b) => leaveTo({ save: b.save, points: pointsOf(b) }, m.name, m.id),
    (e) => failed(`Loading "${m.name}"`, e),
  );
}

/** Restart this run, or this timeline: its point loaded, paused. Free: nothing is recorded
 * against the game. A timeline's start is also its first run's. */
export function restart(which: keyof Points): Promise<void> {
  // The owed days first: they may start a new run, whose point is then the one to load.
  const game = host.snapshot(true);
  const points = host.points();
  const p = points[which];
  if (!p) {
    host.notice(which === 'run' ? panelText('saves.no_run_start') : panelText('saves.no_timeline_start'));
    return Promise.resolve();
  }
  const save = saveOfPoint(p, game);
  return leaveTo({ save, points: which === 'run' ? points : { run: p, timeline: p } }, which === 'run' ? panelText('saves.run_start') : panelText('saves.timeline_start'));
}

/** The local date in an exported file's name: "2026-12-31". */
export function dateStamp(d = new Date()): string {
  const p = (n: number) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
}
const fileName = (name: string) => name.replace(/[^A-Za-z0-9 _.-]+/g, '_').trim() || 'save';

/** A row's Export: that save as a file. */
export function exportOne(id: string): Promise<void> {
  const m = savesView.list.find((x) => x.id === id);
  if (!m) return Promise.resolve();
  return queued(() => bodyOf(id)).then(
    (b) => host.download(JSON.stringify({ format: SAVE_FORMAT, meta: m, body: b } satisfies SaveFile), `helium-hustle-save-${fileName(m.name)}.json`),
    (e) => failed('Export', e),
  );
}

/** Import save: a save file's game joins the named saves, under a name not yet taken. */
export function importOne(text: string): Promise<string | null> {
  let f: SaveFile;
  try {
    f = readSaveFile(text);
  } catch (e) {
    host.notice(e instanceof Error ? e.message : String(e));
    return Promise.resolve(null);
  }
  return queued(async () => {
    const name = freeName(f.meta.name, savesView.list.filter((m) => m.kind === 'named').map((m) => m.name));
    const body = JSON.stringify(f.body);
    // 399: a file's time from a clock ahead is brought to now, so later saves sort and read
    // by their own time (`metaOf` puts each past every listed one).
    const meta: SaveMeta = { ...f.meta, at: Math.min(f.meta.at, Date.now()), id: `named:${Date.now()}:${Math.random().toString(36).slice(2, 8)}`, kind: 'named', name, size: body.length };
    await db.put(meta, body);
    await relist();
    void checkOlder();
    return meta.id;
  }).catch((e) => (failed('Import', e), null));
}

/** Export everything: the game in play, every save, both libraries and the settings. */
export function exportEverything(): Promise<void> {
  // 399: a stand-in page would export the stand-in as the game.
  if (refused()) return Promise.resolve();
  const game: SaveBody = { save: bodyNow(true).save, points: host.points() };
  return queued(async () => {
    const saves: BackupFile['saves'] = [];
    for (const meta of await db.list()) saves.push({ meta, body: await bodyOf(meta.id) });
    const file: BackupFile = { format: BACKUP_FORMAT, at: Date.now(), rules_revision: host.revision(), game, saves, libraries: host.libraries(), settings: host.settings() };
    host.download(JSON.stringify(file), `helium-hustle-backup-${dateStamp()}.json`);
  }).catch((e) => failed('Export everything', e));
}

/** Whether this build reads a backup's game (Import everything's confirmation says which
 * game the page reloads to). */
export function backupGameReads(f: BackupFile): boolean {
  return host.unreadable(f.game.save) === null;
}

/** Import everything: the file's saves, libraries and settings replace the browser's, in one
 * step (all of it lands or none), and the page reloads to the file's game, paused; the game
 * in play joins the autosaves first. A backup whose game this build can't read restores the
 * rest, and the game in play stays (reloaded paused); so does one whose game storage would
 * not take (429), and the page says so after the reload. The caller has confirmed. */
export function importEverything(f: BackupFile): Promise<void> {
  if (leaving) return Promise.resolve();
  const why = host.blocked();
  if (why) {
    host.notice(why);
    return Promise.resolve();
  }
  const reads = backupGameReads(f);
  leaving = true;
  host.settle();
  const now = bodyNow(false);
  return queued(async () => {
    try {
      const rows = f.saves.map((s) => {
        const body = JSON.stringify(s.body);
        // 399: no time ahead of now (the game in play's autosave stays the newest).
        return { meta: { ...s.meta, at: Math.min(s.meta.at, Date.now()), size: body.length }, body };
      });
      // The game in play, replaced by the backup's: kept as the newest autosave.
      if (reads) rows.push({ meta: metaOf('auto', 'Autosave', now.save, now.text), body: now.text });
      const drop = new Set(rolledOff(rows.map((r) => r.meta)));
      await db.replaceAll(
        rows.filter((r) => !drop.has(r.meta.id)),
        { [POINTS_KEY]: JSON.stringify(reads ? f.game.points : host.points()) },
      );
    } catch (e) {
      leaving = false;
      host.resume();
      return failed('Import everything', e);
    }
    host.restore(f.settings, f.libraries);
    if (!reads) return host.reload('a backup restored');
    const loaded: Save = { ...pausedSave(f.game.save), careerId: undefined, record: null, page: undefined };
    if (!(await host.leave(loaded, 'a backup file'))) {
      // The backup's game was not written (storage full; `leave` said why): the game in play
      // stays, with the backup's saves, libraries and settings, and its own restart points.
      await db.set(POINTS_KEY, JSON.stringify(host.points())).catch(() => {});
      if (host.blocked()) {
        // Another tab took the game over meanwhile: this page writes nothing more.
        leaving = false;
        host.resume();
        await relist().catch(() => {});
        return;
      }
      // 429: reloaded to it, as when the backup's game is unreadable, never played on here:
      // this page's game still holds the old libraries, and its next change would copy them
      // over the backup's. Written again first, in case anything did while `leave` waited.
      host.restore(f.settings, f.libraries);
      host.reload('a backup restored, its game not loaded', panelText('saves.backup_no_game'));
    }
  });
}

/** Wipe everything: every save, both libraries, the settings and the game in play. The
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
      return failed('Wipe everything', e);
    }
    // 399: a page that did not open IndexedDB (blocked by an older tab, a passing failure)
    // cleared only its stand-in: the database itself is deleted too (it may wait for
    // the other tab to close).
    if (!db.durable) dropDatabase();
    host.wipe();
  });
}
