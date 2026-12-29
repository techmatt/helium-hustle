// Saved debug checkpoints (Matt, 2026-12-01; 193): games the skilled sim player played
// natively, one as each Act 1 quest starts and Act 2's first (The Lunar Frontier, 234), and a few named
// ones with debug overrides,
// written by `hh-sim checkpoints make` into `public/checkpoints/` (docs/checkpoints.md).
// The Menu loads one (New game from…, Set current quest) instead of playing to it in the page. No rules here: a file is
// a state the engine wrote, with the seed and actions that replay to it.

import type { Stamped } from './engine';

/** A checkpoint as the index lists it (`hh_sim::checkpoints::Checkpoint`, less its game). */
export interface SavedCheckpoint {
  id: string;
  name: string;
  /** The main quest current at it. */
  quest: string | null;
  /** A named one is its own debug entry; the others are Set current quest's. */
  named: boolean;
  /** A named one listed under New game from… only behind the developer switch (372, src/dev.ts). */
  dev?: boolean;
  /** The rules revision and config it was made on: another than this build's is stale. */
  rules_revision: number;
  config_hash: string;
  seed: string;
  tick: number;
  run: number;
  day: number;
  /** The cheat actions laid over its save (already applied in its state). */
  overrides: unknown[];
}

/** A checkpoint file: the index's entry with the game. */
export interface SavedCheckpointFile extends SavedCheckpoint {
  actions: Stamped[];
  /** The state JSON as the engine wrote it. */
  state: string;
}

const DIR = `${import.meta.env.BASE_URL}checkpoints/`;

let index: SavedCheckpoint[] = [];
let read = false;

/** `loadIndex` has answered (with checkpoints or none): until then the list is unknown. */
export function checkpointsRead(): boolean {
  return read;
}

/** The checkpoints this build ships (empty until `loadIndex` answers, or with none made). */
export function savedCheckpoints(): SavedCheckpoint[] {
  return index;
}

/** Reads the index; a build with no checkpoints keeps the empty list. */
export async function loadIndex(): Promise<void> {
  try {
    const r = await fetch(`${DIR}index.json`, { cache: 'no-cache' });
    if (!r.ok) return; // a build with none: `read` is still set below
    const v = (await r.json()) as SavedCheckpoint[];
    if (Array.isArray(v)) index = v.filter((c) => c && typeof c.id === 'string' && typeof c.name === 'string');
  } catch {
  } finally {
    read = true;
  }
}

export async function fetchCheckpoint(id: string): Promise<SavedCheckpointFile> {
  const r = await fetch(`${DIR}${id}.json`, { cache: 'no-cache' });
  if (!r.ok) throw new Error(`${id}.json: ${r.status}`);
  const c = (await r.json()) as SavedCheckpointFile;
  if (typeof c.state !== 'string' || !Array.isArray(c.actions)) throw new Error(`${id}.json: not a checkpoint`);
  return c;
}

/** What an override does, in a few words (a tooltip); `names`: the view's display names
 * (204: the project and its resources showed by id). */
export function overrideText(o: unknown, names: Record<string, string> = {}): string {
  const c = o as { kind?: string; project?: string; costs?: Record<string, string>; research?: string; quest?: string };
  const nm = (id: string) => names[id] ?? id;
  if (c.kind === 'project_costs' && c.costs) {
    return `${nm(c.project ?? '')} costs ${Object.entries(c.costs)
      .map(([k, v]) => `${Number(v).toLocaleString()} ${nm(k)}`)
      .join(', ')}`;
  }
  if (c.kind === 'kept_research') return `${nm(c.research ?? '')} researched`;
  if (c.kind === 'side_quest') return `${nm(c.quest ?? '')} done`;
  return JSON.stringify(o);
}
