// The game in play, kept in localStorage (`hh.save`) and tagged with the rules revision and
// config hash; its action list, but for the actions not yet stored, in IndexedDB (398:
// gameActions.ts); the Menu's named saves, autosaves and restart points are saves.ts's, in
// IndexedDB (savedb.ts). A save from another revision or config is tried as it is, on this
// build's config (Matt, 290: docs/rulings/engine.md, *Saves*); one the engine can't load at
// page load is set aside (`hh.save.aside`, the newest few, each exportable from Settings'
// Developer section, its whole action list inline), never deleted, and a new game starts.
// In memory a `Save` always holds the whole list: only `writeSave` and `loadSave` page it.

import type { LastRun, Scenario, Stamped } from './engine';
import type { Speed } from './clock';
import type { StoryPage } from './story';
import type { SummaryBase } from './store';
import { gather, isPaged, type GameActions, type PackedActions, type PagedActions } from './gameActions';
import { ASIDE_KEY, CHECKPOINTS_KEY, SAVE_KEY, STORAGE_PREFIX } from './storageKeys';

export { SAVE_KEY };

export interface Save {
  /** The career's play log (src/playlog.ts). */
  careerId?: string;
  revision: number;
  configHash: string;
  /** The state JSON as the engine produced it. */
  state: string;
  /** The game's record so far: its seed and scenario are in `state`/here. */
  seed: string;
  scenario: Scenario | null;
  actions: Stamped[];
  speed: Speed;
  /** A run summary still open (Continue starts the new run at Settings' Speed after retirement, 435). */
  summary?: LastRun | null;
  /** A fall left open (216): its battle, story or timeline summary. Only its phase (345: the
   * summary is the engine's `saga.last_end`, read again on load). */
  fall?: Pick<import('./store').Fall, 'phase'> | null;
  /** An arrival wave's replay left open (232), dropped on load if the engine no longer holds
   * its fight. */
  wave?: import('./engine').WaveFight | null;
  /** What the summarized run started with (the summary's deltas). */
  summaryBase?: SummaryBase | null;
  /** With a summary open, the ended run's last state (its backdrop), so a reload keeps
   * that day behind the summary. */
  backdrop?: string | null;
  /** The last speed played, for Continue. */
  resumeSpeed?: Speed;
  /** The one-off events whose popup this career has shown (Events' "Hide popups for
   * events you've already seen"). */
  seenPopups?: string[];
  /** The scenes this career has played (an act scene plays once a career; Story replays
   * them) and the big beats' occasions already come (`story.ts` `beatKey`). */
  seenScenes?: string[];
  /** A story modal chain's unread pages (the open one first) and the speed its last
   * page resumes: a reload mid-chain shows them again, the clock held. */
  storyPages?: StoryPage[];
  speedBeforeStory?: Speed;
  /** The speed set before the screen holding the clock (the autoplayer's Click through resumes it, 219). */
  speedBeforeHold?: Speed;
  /** (475) Pause was pressed on a popup before the ones still open: the game stays paused
   * after the last. Absent otherwise. */
  stayPaused?: boolean;
  /** The play record's recorder (`hh_sim::playrecord::Recorder`), so a reload keeps the
   * log's record whole. */
  record?: string | null;
  /** The page that wrote it: a claim by another tab always changes the save, so the
   * tab playing before hears of it (`storage` fires only on a change). */
  page?: string;
  /** A checkpoint's tick where the autoplayer handed the game back: a log opened from it
   * reads the human's play from there (its header's `human_from_tick`). */
  humanFrom?: number;
  /** The saved debug checkpoint this game was started from (src/checkpoints.ts): its log's
   * header names it. `rules_revision`: the revision the checkpoint was made on. */
  checkpoint?: CheckpointRef;
  /** (476) A "New game from…" start on its way in: the page that opens it loads the startup
   * program into Program A, and its first save drops this. */
  loadStartup?: true;
  /** (399) The Menu save this game was loaded from (its row id) and the game's mark once
   * loaded (`mark` empty until the page that loads it sets it): while the game still has
   * that mark it is that save unchanged, and a load leaving it writes no autosave of it
   * (saves.ts `leaveTo`). */
  origin?: { id: string; mark: string };
}

/** A saved debug checkpoint, as a save and a play log's header name it. */
export interface CheckpointRef {
  id: string;
  name: string;
  rules_revision: number;
  config_hash: string;
  tick: number;
}

/** localStorage, which throws on every touch when the browser blocks site data: a read
 * gives null, a removal does nothing, so the game still plays (unsaved, and saying so). */
export function storageGet(key: string): string | null {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

export function storageSet(key: string, value: string): void {
  try {
    localStorage.setItem(key, value);
  } catch {}
}

export function storageRemove(key: string): void {
  try {
    localStorage.removeItem(key);
  } catch {}
}

/** Every key the game keeps in localStorage (all start `hh`; storageKeys.ts lists them): the
 * Menu's Wipe everything removes them, and Export everything reads the settings among them. */
export function storageKeys(): string[] {
  try {
    return Object.keys(localStorage).filter((k) => k.startsWith(STORAGE_PREFIX));
  } catch {
    return [];
  }
}

/** A save (`older`: from another rules revision or config, to try on this one; `text`: the
 * save as stored, its whole action list inline, to set aside), or why one was dropped (with
 * its career's play log id, to close it). */
type Loaded =
  | { save: Save; older?: string; text: () => string }
  // 399: `lost`, the save as stored when even setting it aside failed (storage full): the
  // caller downloads it, since the new game's first save writes over it.
  | { discarded: string; careerId?: string; lost?: string }
  // 398: a paged save while IndexedDB is not open: left as it is, to load on a later visit.
  | { unavailable: string }
  | null;

/** `hh.save` as stored: a `Save` with its actions packed (gameActions.ts). */
type StoredSave = Omit<Save, 'actions'> & PackedActions;

/** The page's action store (store.ts sets it before the first load or write). */
let paged: GameActions | null = null;

export function useGameActions(g: GameActions): void {
  paged = g;
}

/** The page's action store, if set. */
export function gameActionsInUse(): GameActions | null {
  return paged;
}

/** A stored save with its whole list inline (what a set-aside save keeps). */
function inline(stored: Record<string, unknown>, actions: Stamped[]): Save {
  const { actionsKey: _k, actionsStored: _s, actionsTail: _t, ...rest } = stored as Partial<PagedActions> & Record<string, unknown>;
  return { ...(rest as unknown as Save), actions };
}

/** The saved game, its action list read back whole from IndexedDB when it is kept there,
 * and whether it is from another revision or config; or why it was dropped. A save whose
 * stored actions are missing is set aside as it stands, never loaded short. */
export async function loadSave(revision: number, configHash: string): Promise<Loaded> {
  const raw = storageGet(SAVE_KEY);
  if (raw === null) return null;
  let stored: StoredSave | null = null;
  try {
    stored = JSON.parse(raw) as StoredSave;
  } catch {}
  if (stored === null || typeof stored !== 'object' || typeof stored.state !== 'string' || (!Array.isArray((stored as { actions?: unknown }).actions) && !isPaged(stored))) {
    const kept = setAside(raw, 'unreadable');
    return { discarded: `The saved game could not be read; it was ${asideWhere(kept)} and a new game started.`, lost: kept ? undefined : raw };
  }
  // 398: its actions are in IndexedDB, which this visit has no connection to (a passing
  // failure, a private window): the save stays as it is, never set aside (its stored actions
  // would be swept later), and the page plays nothing (store.ts `start`).
  if (isPaged(stored) && (!paged || !paged.durable)) {
    return { unavailable: "The saved game's action list is kept in the browser's IndexedDB, which did not open on this visit. The save is kept as it is: reload the page to play it." };
  }
  let actions: Stamped[];
  try {
    if (!paged) throw new Error('no action store');
    actions = await paged.unpack(stored);
  } catch (e) {
    const kept = setAside(raw, `its action list could not be read: ${e}`);
    return {
      discarded: `The saved game's action list could not be read back from the browser's IndexedDB (${e instanceof Error ? e.message : e}); the save was ${kept ? asideWhere(kept) : 'downloaded as a file without those actions (storage is full)'} and a new game started.`,
      careerId: stored.careerId,
      lost: kept ? undefined : raw,
    };
  }
  // Its own copy: the load path rebases `state` in place, and the set-aside copy is as stored.
  const save = inline(stored as unknown as Record<string, unknown>, actions);
  const text = isPaged(stored) ? () => JSON.stringify(inline(stored as unknown as Record<string, unknown>, actions)) : () => raw;
  if (save.revision !== revision) return { save, text, older: `rules revision ${save.revision} (this is ${revision})` };
  if (save.configHash !== configHash) return { save, text, older: `another config (${save.configHash}, this is ${configHash})` };
  return { save, text };
}

// ---- saves set aside (290: an autosave the engine can't load, kept to study) ----------

/** Where a save `setAside` returned `kept` for went, as the notice says it. */
export function asideWhere(kept: boolean): string {
  return kept ? 'set aside (Menu, Settings)' : 'downloaded as a file (storage is full)';
}

/** Saves set aside, newest first; older ones drop off. */
export const MAX_ASIDE = 3;

export interface Aside {
  /** Wall-clock ms it was set aside, and why. */
  at: number;
  why: string;
  /** The autosave's JSON as it was stored. */
  raw: string;
}

/** The IndexedDB keys of set-aside saves whose actions are kept there (398): the action
 * store never sweeps them. */
export function asideKeys(): string[] {
  return listAside().flatMap((a) => {
    try {
      const x: unknown = JSON.parse(a.raw);
      return isPaged(x) ? [x.actionsKey] : [];
    } catch {
      return [];
    }
  });
}

/** (429) A set-aside save's Export: the file's text and name, and what the row says beside it
 * (null when the file is whole). A paged save (398) gets its stored actions read back from
 * IndexedDB and written inline, as `inline` does; where chunks are missing the file holds the
 * rest, lists the gaps in `actionsMissing` (positions `[from, to)` of the stored list) and is
 * named "-partial". With no IndexedDB to read (a private window) it exports as stored. Any
 * other entry exports as stored. Reads only: the chunks stay for a later Export. */
export async function asideFile(a: Aside): Promise<{ text: string; name: string; note: string | null }> {
  const name = (partial: boolean) => `helium-hustle-save-${a.at}${partial ? '-partial' : ''}.json`;
  let stored: unknown = null;
  try {
    stored = JSON.parse(a.raw);
  } catch {}
  if (!isPaged(stored)) return { text: a.raw, name: name(false), note: null };
  let chunks: [number, string][];
  try {
    if (!paged || !paged.durable) throw new Error('the browser did not give the page IndexedDB on this visit');
    chunks = await paged.chunks(stored.actionsKey);
  } catch (e) {
    return { text: a.raw, name: name(true), note: `Exported as stored: its ${stored.actionsStored} stored actions could not be read (${e instanceof Error ? e.message : e}).` };
  }
  const { actions, missing } = gather(chunks, stored.actionsStored, stored.actionsTail);
  const save = inline(stored as unknown as Record<string, unknown>, actions);
  if (missing.length === 0) return { text: JSON.stringify(save), name: name(false), note: null };
  const ranges = missing.map(([from, to]) => (to - from === 1 ? `${from}` : `${from}–${to - 1}`)).join(', ');
  return {
    text: JSON.stringify({ ...save, actionsMissing: missing }),
    name: name(true),
    note: `Exported without stored actions ${ranges} (of ${stored.actionsStored}, counted from 0): they are missing from IndexedDB.`,
  };
}

export function listAside(): Aside[] {
  try {
    const v = JSON.parse(storageGet(ASIDE_KEY) ?? '[]') as Aside[];
    return Array.isArray(v) ? v.filter((a) => a && typeof a.raw === 'string') : [];
  } catch {
    return [];
  }
}

/** Moves the autosave `raw` into the set-aside list (the newest `MAX_ASIDE` kept, older
 * ones dropped while storage is full) and clears the autosave. The autosave is cleared first
 * so the copy needs no room for two; if even the new entry alone can't be stored, the
 * autosave is put back and this returns false (nothing is lost; the caller says so). */
export function setAside(raw: string, why: string): boolean {
  const list = [{ at: Date.now(), why, raw }, ...listAside()].slice(0, MAX_ASIDE);
  storageRemove(SAVE_KEY);
  while (list.length > 0) {
    try {
      localStorage.setItem(ASIDE_KEY, JSON.stringify(list));
      return true;
    } catch {
      list.pop();
    }
  }
  try {
    localStorage.setItem(SAVE_KEY, raw);
  } catch {
    // Nothing more to try: the raw text is the caller's to offer.
  }
  return false;
}

/** Downloads `text` as a file named `name` (a set-aside save's Export; a save storage
 * couldn't hold). The object URL lives only for the click. */
export function downloadText(text: string, name: string): void {
  const url = URL.createObjectURL(new Blob([text], { type: 'application/json' }));
  const a = document.createElement('a');
  a.href = url;
  a.download = name;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 0);
}

/** `save` as `hh.save` stores it (`packed`: its actions, from `paged.pack`). */
function storedText(save: Save, packed: PackedActions): string {
  const { actions: _all, ...rest } = save;
  return JSON.stringify({ ...rest, ...packed } satisfies StoredSave);
}

/** Writes the save (398: its actions past those already in IndexedDB inline, the rest
 * written there after); on failure (storage full) returns why, so the page can say so. */
export function writeSave(save: Save): string | null {
  const packed = paged ? paged.pack(save.actions) : { actions: save.actions };
  let failed: string | null = null;
  try {
    localStorage.setItem(SAVE_KEY, storedText(save, packed));
  } catch (e) {
    console.warn('autosave failed', e);
    failed = String(e);
  }
  paged?.wrote(failed === null);
  return failed;
}

/** Writes `save`, a game that replaces the one in play (a load: the page reloads to it next),
 * its whole action list put in IndexedDB first, so `hh.save` takes no long tail. On failure
 * returns why, and the game in play's save stands. `retry`: called once more after a full
 * storage, while it returns true (the oldest checkpoints dropped). `mine`: false once
 * another tab has taken the game over (while the actions were written), and nothing is. */
export async function writeLoadedSave(save: Save, retry: () => boolean, mine: () => boolean): Promise<string | null> {
  let packed: PackedActions = { actions: save.actions };
  if (paged) {
    try {
      packed = await paged.persist(save.actions);
    } catch (e) {
      // The store refused: inline (it may still fit).
      console.warn('actions not stored', e);
    }
  }
  if (!mine()) {
    paged?.discard(packed);
    return 'another tab took the game over';
  }
  const text = storedText(save, packed);
  for (;;) {
    try {
      localStorage.setItem(SAVE_KEY, text);
      paged?.stop();
      return null;
    } catch (e) {
      if (retry()) continue;
      console.warn('save failed', e);
      paged?.discard(packed);
      return String(e);
    }
  }
}

// ---- named checkpoints (debug: the autoplayer's switch-off, 158) ----------------------

/** Checkpoints kept, newest first; older ones drop off (and while storage is full). */
export const MAX_CHECKPOINTS = 10;

export interface Checkpoint {
  name: string;
  /** Wall-clock ms it was written. */
  at: number;
  save: Save;
}

export function listCheckpoints(): Checkpoint[] {
  try {
    const v = JSON.parse(storageGet(CHECKPOINTS_KEY) ?? '[]') as Checkpoint[];
    return Array.isArray(v) ? v.filter((c) => c && typeof c.name === 'string' && c.save && typeof c.save.state === 'string') : [];
  } catch {
    return [];
  }
}

function writeCheckpoints(list: Checkpoint[]): boolean {
  try {
    localStorage.setItem(CHECKPOINTS_KEY, JSON.stringify(list));
    return true;
  } catch {
    return false;
  }
}

/** Adds a checkpoint first, dropping the oldest past the limit or while storage is full;
 * returns why it could not be kept at all, or null. */
export function addCheckpoint(c: Checkpoint): string | null {
  const list = [c, ...listCheckpoints()].slice(0, MAX_CHECKPOINTS);
  while (list.length > 0) {
    if (writeCheckpoints(list)) return list[0] === c ? null : 'storage full';
    list.pop();
  }
  return 'storage full';
}

/** Drops the oldest checkpoint (the autosave comes first when storage fills); returns
 * whether there was one. */
export function dropOldestCheckpoint(): boolean {
  const list = listCheckpoints();
  if (list.length === 0) return false;
  return writeCheckpoints(list.slice(0, -1));
}

export function removeCheckpoint(at: number): void {
  writeCheckpoints(listCheckpoints().filter((c) => c.at !== at));
}
