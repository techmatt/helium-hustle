// The slots' games (632), each kept in localStorage under its own key (`slotKey`: `hh.save`,
// `hh.save.2`, `hh.save.3`) and tagged with the rules revision and config hash; its action list,
// but for the actions not yet stored, in IndexedDB (398: gameActions.ts); its checkpoints are
// saves.ts's, in IndexedDB (savedb.ts). A page plays one slot (`activeSlot`), and writes no other
// slot's game. A save from another revision or config is tried as it is, on this
// build's config (Matt, 290: docs/rulings/engine.md, *Saves*); one the engine can't load at
// page load is set aside (`hh.save.aside`, the newest few, each exportable from
// Settings, its whole action list inline), never deleted, and its slot is empty.
// In memory a `Save` always holds the whole list: only `writeSave` and `loadSave` page it.

import type { LastRun, Scenario, Stamped } from './engine';
import type { Speed } from './clock';
import type { StoryPage } from './story';
import type { SummaryBase } from './store';
import { gather, isPaged, type GameActions, type PackedActions, type PagedActions } from './gameActions';
import { ASIDE_KEY, CHECKPOINTS_KEY, SLOT_KEY, SLOTS, STORAGE_PREFIX, TAB_SLOT_KEY, slotKey, type Slot } from './storageKeys';
import { panelText } from './panelText.ts';

/** (632) How a career is played, chosen with each new game: only `programmer` is built. */
export const MODES = ['relaxed', 'hands_on', 'programmer', 'ultraviolet'] as const;
export type Mode = (typeof MODES)[number];
export const isMode = (x: unknown): x is Mode => MODES.includes(x as Mode);

export interface Save {
  /** The career's play log (src/playlog.ts). */
  careerId?: string;
  /** (632) The slot's mode; absent in a save from before it (a Programmer game). */
  mode?: Mode;
  /** (632) Wall-clock ms the game was last played. */
  playedAt?: number;
  revision: number;
  configHash: string;
  /** The state JSON as the engine produced it. */
  state: string;
  /** The game's record so far: its seed and scenario are in `state`/here. */
  seed: string;
  scenario: Scenario | null;
  actions: Stamped[];
  /** (632) `actions` starts at this tick, not at the seed: the game was loaded from a checkpoint
   * whose earlier actions the game in play did not hold (saves.ts `saveOfMoment`), so it does not
   * replay from its seed. Absent: the whole list. */
  actionsFrom?: number;
  speed: Speed;
  /** A run summary still open (Continue starts the new run at Settings' Speed after retirement, 435). */
  summary?: LastRun | null;
  /** A fall left open (216): its battle, story or timeline summary. Only its phase (345: the
   * summary is the engine's `saga.last_end`, read again on load). */
  fall?: Pick<import('./store').Fall, 'phase'> | null;
  /** An arrival wave's replay left open (232), dropped on load if the engine no longer holds
   * its fight. */
  wave?: import('./engine').WaveFight | null;
  /** (617) The battle on screen was paused by its speed bar. */
  battlePaused?: boolean;
  /** What the summarized run started with (the summary's deltas). */
  summaryBase?: SummaryBase | null;
  /** With a summary open, the ended run's last state (its backdrop), so a reload keeps
   * that day behind the summary. */
  backdrop?: string | null;
  /** The last speed played other than pause, for Resume. */
  resumeSpeed?: Speed;
  /** The one-off events whose popup this career has shown (Settings' "Hide popups for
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
  /** (667) The red notice that the startup program didn't load was up. Absent otherwise. */
  startupNotice?: boolean;
  /** (667) Program A's tab has yet to flash for it (a summary or popup still covers the page). */
  startupFlashDue?: boolean;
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
  /** (399) The checkpoint this game was loaded from (its row, and when it was written: a quest's or
   * a run's row may since hold a later one) and the game's mark once loaded (`mark` empty until
   * the page that loads it sets it): while the game still has that mark it is that checkpoint
   * unchanged, and a load leaving it writes no autosave of it (saves.ts `leaveTo`). */
  origin?: { id: string; at: number; mark: string };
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
export type StoredSave = Omit<Save, 'actions'> & PackedActions;

// ---- the slots (632) ----------------------------------------------------------------------

/** The slot this page plays. Held here, not read again: another page may move `hh.slot`. */
let slot: Slot = 1;

export function activeSlot(): Slot {
  return slot;
}

/** The slot this page plays from here on, and the splash screen's Continue. */
export function setActiveSlot(s: Slot): void {
  slot = s;
  storageSet(SLOT_KEY, String(s));
  try {
    sessionStorage.setItem(TAB_SLOT_KEY, String(s));
  } catch {}
}

/** (638) The slot this tab last played, for a refresh: null with none, or with no game in it now. */
export function tabSlot(): Slot | null {
  try {
    const stored = sessionStorage.getItem(TAB_SLOT_KEY);
    return SLOTS.find((s) => String(s) === stored && !slotEmpty(s)) ?? null;
  } catch {
    return null;
  }
}

export function slotEmpty(s: Slot): boolean {
  return storageGet(slotKey(s)) === null;
}

/** A slot's game as stored (its actions packed), or null: empty, or not a game's JSON. */
export function peekSlot(s: Slot): StoredSave | null {
  try {
    const x = JSON.parse(storageGet(slotKey(s)) ?? 'null') as StoredSave | null;
    return x && typeof x === 'object' && typeof x.state === 'string' ? x : null;
  } catch {
    return null;
  }
}

/** The slot a visit's Continue plays: the one last played, or, that one empty, the held one
 * played most recently (slot 1 with none). */
export function lastSlot(): Slot {
  const stored = SLOTS.find((s) => String(s) === storageGet(SLOT_KEY)) ?? 1;
  if (!slotEmpty(stored)) return stored;
  const held = SLOTS.filter((s) => !slotEmpty(s)).map((s) => ({ s, at: peekSlot(s)?.playedAt ?? 0 }));
  return held.sort((a, b) => b.at - a.at)[0]?.s ?? 1;
}

/** Whether a localStorage key is a slot's game (another tab wrote it). */
export function isSlotKey(key: string | null): boolean {
  return SLOTS.some((s) => slotKey(s) === key);
}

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
export function withActions(stored: Record<string, unknown>, actions: Stamped[]): Save {
  const { actionsKey: _k, actionsStored: _s, actionsTail: _t, ...rest } = stored as Partial<PagedActions> & Record<string, unknown>;
  return { ...(rest as unknown as Save), actions };
}

/** The active slot's game, its action list read back whole from IndexedDB when it is kept there,
 * and whether it is from another revision or config; or why it was dropped. A save whose
 * stored actions are missing is set aside as it stands, never loaded short. */
export async function loadSave(revision: number, configHash: string): Promise<Loaded> {
  const raw = storageGet(slotKey(slot));
  if (raw === null) return null;
  let stored: StoredSave | null = null;
  try {
    stored = JSON.parse(raw) as StoredSave;
  } catch {}
  if (stored === null || typeof stored !== 'object' || typeof stored.state !== 'string' || (!Array.isArray((stored as { actions?: unknown }).actions) && !isPaged(stored))) {
    const kept = setAside(raw, 'unreadable');
    return { discarded: panelText('saves.unreadable', { where: asideWhere(kept) }), lost: kept ? undefined : raw };
  }
  // 398: its actions are in IndexedDB, which this visit has no connection to (a passing
  // failure, a private window): the save stays as it is, never set aside (its stored actions
  // would be swept later), and the splash screen says so (store.ts `start`).
  if (isPaged(stored) && (!paged || !paged.durable)) {
    return { unavailable: panelText('saves.held') };
  }
  let actions: Stamped[];
  try {
    if (!paged) throw new Error('no action store');
    actions = await paged.unpack(stored);
  } catch (e) {
    const kept = setAside(raw, `its action list could not be read: ${e}`);
    return {
      discarded: panelText('saves.actions_unreadable', { error: e instanceof Error ? e.message : String(e), where: kept ? asideWhere(kept) : panelText('saves.aside_downloaded_partial') }),
      careerId: stored.careerId,
      lost: kept ? undefined : raw,
    };
  }
  // Its own copy: the load path rebases `state` in place, and the set-aside copy is as stored.
  const save = withActions(stored as unknown as Record<string, unknown>, actions);
  const text = isPaged(stored) ? () => JSON.stringify(withActions(stored as unknown as Record<string, unknown>, actions)) : () => raw;
  if (save.revision !== revision) return { save, text, older: panelText('saves.why_revision', { saved: save.revision, now: revision }) };
  if (save.configHash !== configHash) return { save, text, older: panelText('saves.why_config', { saved: save.configHash, now: configHash }) };
  return { save, text };
}

// ---- saves set aside (290: a slot's game the engine can't load, kept to study) ----------

/** Where a save `setAside` returned `kept` for went, as the notice says it. */
export function asideWhere(kept: boolean): string {
  return kept ? panelText('saves.aside_menu') : panelText('saves.aside_downloaded');
}

/** Saves set aside, newest first; older ones drop off. */
export const MAX_ASIDE = 3;

export interface Aside {
  /** Wall-clock ms it was set aside, and why. */
  at: number;
  why: string;
  /** The save's JSON as it was stored. */
  raw: string;
}

/** The IndexedDB keys the action store never sweeps: those of the slots' games (632) and of the
 * set-aside saves (398) whose actions are kept there. */
export function spareKeys(): string[] {
  const slots = SLOTS.flatMap((s) => {
    const x = peekSlot(s);
    return isPaged(x) ? [x.actionsKey] : [];
  });
  return slots.concat(asideKeys());
}

function asideKeys(): string[] {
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
    return { text: a.raw, name: name(true), note: panelText('saves.exported_as_stored', { actions: stored.actionsStored, error: e instanceof Error ? e.message : String(e) }) };
  }
  const { actions, missing } = gather(chunks, stored.actionsStored, stored.actionsTail);
  const save = withActions(stored as unknown as Record<string, unknown>, actions);
  if (missing.length === 0) return { text: JSON.stringify(save), name: name(false), note: null };
  const ranges = missing.map(([from, to]) => (to - from === 1 ? `${from}` : `${from}–${to - 1}`)).join(', ');
  return {
    text: JSON.stringify({ ...save, actionsMissing: missing }),
    name: name(true),
    note: panelText('saves.exported_without', { missing: ranges, actions: stored.actionsStored }),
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

/** Moves the slot's game `raw` into the set-aside list (the newest `MAX_ASIDE` kept, older
 * ones dropped while storage is full) and clears the slot. The slot is cleared first
 * so the copy needs no room for two; if even the new entry alone can't be stored, the
 * game is put back and this returns false (nothing is lost; the caller says so). */
export function setAside(raw: string, why: string): boolean {
  const list = [{ at: Date.now(), why, raw }, ...listAside()].slice(0, MAX_ASIDE);
  storageRemove(slotKey(slot));
  while (list.length > 0) {
    try {
      localStorage.setItem(ASIDE_KEY, JSON.stringify(list));
      return true;
    } catch {
      list.pop();
    }
  }
  try {
    localStorage.setItem(slotKey(slot), raw);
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
  if (replacing) return null;
  const packed = paged ? paged.pack(save.actions) : { actions: save.actions };
  let failed: string | null = null;
  try {
    localStorage.setItem(slotKey(slot), storedText(save, packed));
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
    return panelText('saves.reason_tab');
  }
  const text = storedText(save, packed);
  for (;;) {
    try {
      localStorage.setItem(slotKey(slot), text);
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

/** `replaceSlots` is under way: this page's own game is written over nothing. */
let replacing = false;

/** (632) Every slot's game replaced by `games` (a slot not named is emptied), all of it or none: on
 * failure returns why, and what the slots held stands. Their action lists go to IndexedDB first. */
export async function replaceSlots(games: { slot: Slot; save: Save }[], mine: () => boolean, then: () => Promise<void>): Promise<string | null> {
  const packed: PackedActions[] = [];
  const before = SLOTS.map((s) => [s, storageGet(slotKey(s))] as const);
  const undo = (why: string): string => {
    for (const s of SLOTS) storageRemove(slotKey(s));
    for (const [s, text] of before) if (text !== null) storageSet(slotKey(s), text);
    for (const k of packed) paged?.discard(k);
    return why;
  };
  try {
    for (const g of games) packed.push(paged ? await paged.persist(g.save.actions) : { actions: g.save.actions });
  } catch (e) {
    for (const k of packed) paged?.discard(k);
    return String(e);
  }
  if (!mine()) {
    for (const k of packed) paged?.discard(k);
    return panelText('saves.reason_tab');
  }
  try {
    replacing = true;
    for (const s of SLOTS) storageRemove(slotKey(s));
    games.forEach((g, i) => localStorage.setItem(slotKey(g.slot), storedText(g.save, packed[i])));
    await then();
  } catch (e) {
    replacing = false;
    return undo(e instanceof Error ? e.message : String(e));
  }
  paged?.stop();
  return null;
}

// ---- the autoplayer's saves (debug: one each time it is switched Off, 158) -------------

/** Saves kept, newest first; older ones drop off (and while storage is full). */
const MAX_PILOT_SAVES = 10;

export interface PilotSave {
  name: string;
  /** Wall-clock ms it was written. */
  at: number;
  save: Save;
}

export function listPilotSaves(): PilotSave[] {
  try {
    const v = JSON.parse(storageGet(CHECKPOINTS_KEY) ?? '[]') as PilotSave[];
    return Array.isArray(v) ? v.filter((c) => c && typeof c.name === 'string' && c.save && typeof c.save.state === 'string') : [];
  } catch {
    return [];
  }
}

function writePilotSaves(list: PilotSave[]): boolean {
  try {
    localStorage.setItem(CHECKPOINTS_KEY, JSON.stringify(list));
    return true;
  } catch {
    return false;
  }
}

/** Adds a save first, dropping the oldest past the limit or while storage is full;
 * returns why it could not be kept at all, or null. */
export function addPilotSave(c: PilotSave): string | null {
  const list = [c, ...listPilotSaves()].slice(0, MAX_PILOT_SAVES);
  while (list.length > 0) {
    if (writePilotSaves(list)) return list[0] === c ? null : 'storage full';
    list.pop();
  }
  return 'storage full';
}

/** Drops the oldest of them (the slot's game comes first when storage fills); returns
 * whether there was one. */
export function dropOldestPilotSave(): boolean {
  const list = listPilotSaves();
  if (list.length === 0) return false;
  return writePilotSaves(list.slice(0, -1));
}

export function removePilotSave(at: number): void {
  writePilotSaves(listPilotSaves().filter((c) => c.at !== at));
}
