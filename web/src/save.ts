// Autosave in localStorage, tagged with the rules revision and config hash. A save
// from another revision or config is discarded, never migrated.

import type { LastRun, Scenario, Stamped } from './engine';
import type { Speed } from './clock';
import type { StoryPage } from './story';
import type { SummaryBase } from './store';

export const SAVE_KEY = 'hh.save';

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
  /** A run summary still open (Continue plays the new run at 1x). */
  summary?: LastRun | null;
  /** A fall left open (216): its battle, story or timeline summary. */
  fall?: import('./store').Fall | null;
  /** An arrival wave's replay left open (232). */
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

function storageRemove(key: string): void {
  try {
    localStorage.removeItem(key);
  } catch {}
}

/** A save, or why one was dropped (with its career's play log id, to close it). */
type Loaded = { save: Save } | { discarded: string; careerId?: string } | null;

/** The saved game, if it fits this engine and config; otherwise why it was dropped. */
export function loadSave(revision: number, configHash: string): Loaded {
  const raw = storageGet(SAVE_KEY);
  if (raw === null) return null;
  let save: Save | null = null;
  try {
    save = JSON.parse(raw) as Save;
  } catch {}
  if (save === null || typeof save !== 'object' || typeof save.state !== 'string' || !Array.isArray(save.actions)) {
    storageRemove(SAVE_KEY);
    return { discarded: 'The saved game could not be read, so a new game started.' };
  }
  if (save.revision !== revision) {
    storageRemove(SAVE_KEY);
    return {
      discarded: `The saved game was from rules revision ${save.revision} (this is ${revision}), so a new game started.`,
      careerId: save.careerId,
    };
  }
  if (save.configHash !== configHash) {
    storageRemove(SAVE_KEY);
    return {
      discarded: `The saved game used another config (${save.configHash}, this is ${configHash}), so a new game started.`,
      careerId: save.careerId,
    };
  }
  return { save };
}

/** Writes the save; on failure (storage full) returns why, so the page can say so. */
export function writeSave(save: Save): string | null {
  try {
    localStorage.setItem(SAVE_KEY, JSON.stringify(save));
    return null;
  } catch (e) {
    console.warn('autosave failed', e);
    return String(e);
  }
}

export function clearSave(): void {
  storageRemove(SAVE_KEY);
}

// ---- named checkpoints (debug: the autoplayer's switch-off, 158) ----------------------

const CHECKPOINTS_KEY = 'hh.checkpoints';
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
