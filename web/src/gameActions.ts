// The slots' games' action lists, kept in IndexedDB (398; a list a slot, 632). `hh.save` (save.ts) is written
// synchronously, as the page closes too, and localStorage holds about 5 M characters for the
// whole page, while the action list only grows (11,236 actions, ~1.5 M characters, at a sim
// player's Timeline 4). So the list goes to savedb.ts's `actions` store in chunks of `CHUNK`
// actions under a key of its own game, and `hh.save` keeps the key, how many actions are in
// the store for certain (`actionsStored`, counted once the write committed) and the actions
// after those (`actionsTail`). A write rewrites only the chunks from the stored count on.
//
// The list is append-only within one game: a list that is not the one array this module
// last saw (a new game, a loaded checkpoint, a backup) gets a fresh key, written
// from its first action. A key `hh.save` no longer names is dropped once a save naming its
// successor has landed; the first save a page lands drops every other key (the leftovers of
// a closed page) but the other slots' and the set-aside saves' (`spare`). With no IndexedDB (`memoryDb`) the whole list stays in `hh.save`, as before.
// Unit-checked in scripts/unit.mjs.

import type { Stamped } from './engine';
// `.ts`: Node runs this file as it is for the unit checks.
import type { SaveDb } from './savedb.ts';

/** Actions a chunk holds (the last one fewer); a chunk's key carries its start, so a reader
 * does not depend on this number. */
export const CHUNK = 1000;

/** `hh.save`'s actions when they are kept in IndexedDB. */
export interface PagedActions {
  actionsKey: string;
  actionsStored: number;
  actionsTail: Stamped[];
}

/** `hh.save`'s actions: the whole list inline (no IndexedDB), or paged. */
export type PackedActions = { actions: Stamped[] } | PagedActions;

export function isPaged(x: unknown): x is PagedActions {
  const p = x as Partial<PagedActions> | null;
  return (
    !!p &&
    typeof p === 'object' &&
    typeof p.actionsKey === 'string' &&
    p.actionsKey !== '' &&
    Number.isInteger(p.actionsStored) &&
    (p.actionsStored as number) >= 0 &&
    Array.isArray(p.actionsTail)
  );
}

function newGameKey(): string {
  return `g${Date.now().toString(36)}${Math.random().toString(36).slice(2, 8)}`;
}

/** The chunks holding positions `from` to `to` (exclusive) of `list`, whole chunks from the
 * one `from` falls in, as `[start, JSON text]`. */
export function chunksOf(list: Stamped[], from: number, to: number): [number, string][] {
  const out: [number, string][] = [];
  for (let start = Math.floor(from / CHUNK) * CHUNK; start < to; start += CHUNK) {
    out.push([start, JSON.stringify(list.slice(start, Math.min(start + CHUNK, to)))]);
  }
  return out;
}

/** The first `count` actions the chunks hold, then `tail`; throws when the chunks hold fewer
 * (a gap, or the store cleared), never returning a shorter list. */
export function assemble(chunks: [number, string][], count: number, tail: Stamped[]): Stamped[] {
  const out: Stamped[] = [];
  for (const [start, text] of chunks) {
    if (out.length >= count) break;
    if (start !== out.length) break;
    const part = JSON.parse(text) as unknown;
    if (!Array.isArray(part)) throw new Error(`its stored actions from ${start} do not read as a list`);
    for (const a of part) out.push(a as Stamped);
  }
  if (out.length < count) throw new Error(`only ${out.length} of its ${count} stored actions were found in IndexedDB`);
  out.length = count;
  for (const a of tail) out.push(a);
  return out;
}

/** (429) What the chunks hold of the first `count` actions, gaps skipped, then `tail`; and
 * each gap, as positions `[from, to)` of the stored list. A chunk that does not read as a
 * list counts as a gap. For a set-aside save's Export (save.ts `asideFile`), which writes
 * what is left rather than nothing; a game is never loaded from it (`assemble` is that). */
export function gather(chunks: [number, string][], count: number, tail: Stamped[]): { actions: Stamped[]; missing: [number, number][] } {
  const actions: Stamped[] = [];
  const missing: [number, number][] = [];
  let at = 0;
  for (const [start, text] of [...chunks].sort((a, b) => a[0] - b[0])) {
    if (start >= count) break;
    let part: unknown;
    try {
      part = JSON.parse(text);
    } catch {
      continue;
    }
    if (!Array.isArray(part)) continue;
    const end = Math.min(start + part.length, count);
    if (end <= at) continue;
    if (start > at) missing.push([at, start]);
    for (let i = Math.max(at, start); i < end; i++) actions.push(part[i - start] as Stamped);
    at = end;
  }
  if (at < count) missing.push([at, count]);
  for (const a of tail) actions.push(a);
  return { actions, missing };
}

/** The game in play's actions in the store (one per page: store.ts's, through save.ts). */
export interface GameActions {
  /** False: no IndexedDB, the whole list stays in `hh.save`. */
  readonly durable: boolean;
  /** `actions` as `hh.save` keeps them, now. */
  pack(actions: Stamped[]): PackedActions;
  /** After a write of `hh.save` from `pack` (`ok`: it landed): the actions past the stored
   * count are written to the store, and the keys no save names any more dropped. */
  wrote(ok: boolean): void;
  /** A saved game's whole list: inline, or its stored actions then its tail. Throws when the
   * store does not hold them (never a shorter list). */
  unpack(saved: { actions?: unknown } & Partial<PagedActions>): Promise<Stamped[]>;
  /** As `unpack`, for a game this page does not play (another slot's, for Export everything). */
  read(saved: { actions?: unknown } & Partial<PagedActions>): Promise<Stamped[]>;
  /** The whole of `actions` written under a fresh key, waited for: a game that replaces the
   * one in play at once (a load reloads the page to it), so `hh.save` takes no long tail. */
  persist(actions: Stamped[]): Promise<PackedActions>;
  /** A key `persist` gave that no save took: dropped. */
  discard(packed: PackedActions): void;
  /** (429) The chunks stored under `key`, as they are (a set-aside save's Export). Throws
   * with no IndexedDB. */
  chunks(key: string): Promise<[number, string][]>;
  /** This page writes nothing more (it reloads to another game, or another tab plays). */
  stop(): void;
  /** Resolves once the writes asked so far are done (the unit checks). */
  idle(): Promise<void>;
}

/** `spare`: keys never swept besides the page's own (save.ts `spareKeys`: the other slots' games'
 * and the set-aside saves', whose stored actions outlive this page's game). */
export function gameActions(db: SaveDb, spare: () => string[] = () => []): GameActions {
  /** The list this page plays, its key and how many of it the store holds for certain. */
  let cur: { list: Stamped[]; key: string; stored: number } | null = null;
  /** The key of the last `hh.save` that landed. */
  let confirmed: string | null = null;
  /** Keys this page used before `cur`'s, to drop once a save names `cur`'s. */
  const retired = new Set<string>();
  /** Keys `persist` wrote: never swept. */
  const kept = new Set<string>();
  let swept = false;
  let stopped = false;
  /** One store operation at a time, in the order asked. */
  let chain: Promise<void> = Promise.resolve();
  let flushQueued = false;
  const read = async (saved: { actions?: unknown } & Partial<PagedActions>): Promise<Stamped[]> => {
    if (!isPaged(saved)) {
      if (!Array.isArray(saved.actions)) throw new Error('it holds no action list');
      return saved.actions as Stamped[];
    }
    if (!db.durable) throw new Error('its action list is kept in IndexedDB, which this browser does not give the page now');
    return assemble(await db.chunks(saved.actionsKey), saved.actionsStored, saved.actionsTail);
  };
  const queue = (op: () => Promise<void>): Promise<void> => {
    const next = chain.then(op).catch((e) => console.warn('actions not stored', e));
    chain = next;
    return next;
  };

  async function flush(): Promise<void> {
    flushQueued = false;
    const c = cur;
    if (stopped || !c) return;
    const to = c.list.length;
    if (to > c.stored) {
      await db.putChunks(c.key, chunksOf(c.list, c.stored, to));
      c.stored = Math.max(c.stored, to);
    }
    if (stopped || confirmed !== c.key) return;
    let drop: string[];
    if (!swept) {
      swept = true;
      const spared = new Set(spare());
      drop = (await db.chunkGames()).filter((g) => g !== c.key && !kept.has(g) && !spared.has(g));
    } else drop = [...retired].filter((g) => g !== c.key);
    retired.clear();
    if (drop.length > 0 && !stopped) await db.dropChunks(drop);
  }

  return {
    durable: db.durable,
    pack(actions) {
      if (!db.durable || stopped) return { actions };
      if (!cur || cur.list !== actions || actions.length < cur.stored) {
        if (cur) retired.add(cur.key);
        cur = { list: actions, key: newGameKey(), stored: 0 };
      }
      return { actionsKey: cur.key, actionsStored: cur.stored, actionsTail: actions.slice(cur.stored) };
    },
    wrote(ok) {
      if (!db.durable || stopped || !cur) return;
      if (ok) confirmed = cur.key;
      if (flushQueued) return;
      flushQueued = true;
      void queue(flush);
    },
    async unpack(saved) {
      const list = await read(saved);
      if (isPaged(saved)) {
        cur = { list, key: saved.actionsKey, stored: saved.actionsStored };
        confirmed = saved.actionsKey;
      }
      return list;
    },
    read,
    async persist(actions) {
      if (!db.durable) return { actions };
      const key = newGameKey();
      kept.add(key);
      let err: unknown = null;
      await queue(async () => {
        try {
          await db.putChunks(key, chunksOf(actions, 0, actions.length));
        } catch (e) {
          err = e;
        }
      });
      if (err) {
        kept.delete(key);
        throw err;
      }
      return { actionsKey: key, actionsStored: actions.length, actionsTail: [] };
    },
    discard(packed) {
      if (!isPaged(packed)) return;
      kept.delete(packed.actionsKey);
      void queue(() => db.dropChunks([packed.actionsKey]));
    },
    async chunks(key) {
      if (!db.durable) throw new Error('this browser does not give the page IndexedDB now');
      return db.chunks(key);
    },
    stop() {
      stopped = true;
    },
    idle: () => chain,
  };
}
