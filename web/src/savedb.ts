// Where the checkpoints are kept (632; saves before it, 396): the browser's IndexedDB, database
// `helium-hustle`. Each slot's game stays in localStorage (`hh.save`, save.ts: it must be written
// as the page closes, which only a synchronous store can do); the checkpoints go here, since a
// late slot's run to megabytes and localStorage holds about five in all. Three stores: `meta` (a
// checkpoint's row, small, read whole for the list), `body` (its game's state, as JSON text, read
// one at a time) and `actions` (398: the slots' games' action lists, in chunks: gameActions.ts;
// `hh.save` keeps only the actions not yet written here). `memoryDb` is the same interface over
// maps, for the unit checks and a browser with no IndexedDB (checkpoints then last only until the
// page reloads, and the Menu says so; a game keeps its whole action list in its own key).

import type { Slot } from './storageKeys.ts';

/** What a checkpoint is: kept by the player (`kept`), an autosave (`auto`), the moment a main
 * quest opened (`quest`), or a run's first day (`run`). */
export type CheckpointKind = 'kept' | 'auto' | 'quest' | 'run';

/** A checkpoint's row in the Menu's list: all the list shows, without its game. */
export interface SaveMeta {
  /** A quest's and a run's row have the same id each time they are reached (saves.ts `rowId`), so
   * the later one replaces it. */
  id: string;
  slot: Slot;
  kind: CheckpointKind;
  /** The player's name for it (`kept`), or the quest's title (`quest`); else empty. */
  name: string;
  /** Wall-clock ms it was written. */
  at: number;
  /** The rules revision and config it was written on. */
  revision: number;
  configHash: string;
  /** Where its game stands, the full date in it ("Timeline 1 · 2125, day 354 · Run 5"). */
  when: string;
  /** Its body's length in characters. */
  size: number;
  /** Where its game stood (saves.ts `markOf`): two of one moment share it. */
  mark: string;
  /** `quest`: the quest's id. */
  quest?: string;
  /** `run`: its timeline (0: Act 1, before there is one), its number, and whether it is its
   * timeline's first. */
  timeline?: number;
  run?: number;
  first?: boolean;
}

export interface SaveDb {
  /** False: nothing here outlives the page (`memoryDb` standing in for IndexedDB). */
  readonly durable: boolean;
  list(): Promise<SaveMeta[]>;
  body(id: string): Promise<string | null>;
  put(meta: SaveMeta, body: string): Promise<void>;
  /** A row's name alone (Rename). */
  rename(id: string, name: string): Promise<void>;
  remove(ids: string[]): Promise<void>;
  /** Everything gone: checkpoints and every game's actions. */
  clear(): Promise<void>;
  /** Every checkpoint replaced by `rows`, in one step: all of it lands or none does (Import
   * everything). The games' actions are left as they are. */
  replaceAll(rows: { meta: SaveMeta; body: string }[]): Promise<void>;
  /** (398) Writes chunks of game `game`'s action list, each `[start, text]`: the position of
   * its first action, and its actions as a JSON array. One transaction: resolves once
   * committed. */
  putChunks(game: string, chunks: [number, string][]): Promise<void>;
  /** Game `game`'s chunks, as `[start, text]` in start order. */
  chunks(game: string): Promise<[number, string][]>;
  /** The games that have chunks stored. */
  chunkGames(): Promise<string[]>;
  /** Every chunk of these games gone. */
  dropChunks(games: string[]): Promise<void>;
}

/** A chunk's key in the `actions` store: the game's key, `#`, its start padded so the keys
 * sort in start order. A game key holds no `#`. */
function chunkKey(game: string, start: number): string {
  return `${game}#${String(start).padStart(10, '0')}`;
}

function chunkOf(key: string): [string, number] {
  const at = key.lastIndexOf('#');
  return [key.slice(0, at), Number(key.slice(at + 1))];
}

/** `durable`: true for the unit checks of what IndexedDB would do (a browser with no
 * IndexedDB gets the default, false). */
export function memoryDb(durable = false): SaveDb {
  const meta = new Map<string, SaveMeta>();
  const body = new Map<string, string>();
  const chunks = new Map<string, string>();
  return {
    durable,
    list: async () => [...meta.values()].map((m) => ({ ...m })),
    body: async (id) => body.get(id) ?? null,
    put: async (m, b) => {
      meta.set(m.id, { ...m });
      body.set(m.id, b);
    },
    rename: async (id, name) => {
      const m = meta.get(id);
      if (m) meta.set(id, { ...m, name });
    },
    remove: async (ids) => {
      for (const id of ids) {
        meta.delete(id);
        body.delete(id);
      }
    },
    clear: async () => {
      meta.clear();
      body.clear();
      chunks.clear();
    },
    replaceAll: async (rows) => {
      meta.clear();
      body.clear();
      for (const r of rows) {
        meta.set(r.meta.id, { ...r.meta });
        body.set(r.meta.id, r.body);
      }
    },
    putChunks: async (game, list) => {
      for (const [start, t] of list) chunks.set(chunkKey(game, start), t);
    },
    chunks: async (game) =>
      [...chunks.entries()]
        .filter(([k]) => chunkOf(k)[0] === game)
        .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
        .map(([k, t]): [number, string] => [chunkOf(k)[1], t]),
    chunkGames: async () => [...new Set([...chunks.keys()].map((k) => chunkOf(k)[0]))],
    dropChunks: async (games) => {
      for (const k of [...chunks.keys()]) if (games.includes(chunkOf(k)[0])) chunks.delete(k);
    },
  };
}

const DB_NAME = 'helium-hustle';
/** 3 (632): checkpoints a slot; the rows from before it are gone (`upgrade`). */
const DB_VERSION = 3;
/** How long an open blocked by another tab's connection waits before the page goes on
 * without the store (398). */
const BLOCKED_MS = 5000;

/** (399) Deletes the whole database, best effort (Wipe everything on a page that did not
 * open it: the request waits while another tab holds a connection). */
export function dropDatabase(): void {
  try {
    if (typeof indexedDB !== 'undefined') indexedDB.deleteDatabase(DB_NAME);
  } catch (e) {
    console.warn('save store not deleted', e);
  }
}
const STORES = ['meta', 'body', 'actions'] as const;
/** The stores a checkpoint lives in (Import everything replaces these). */
const ROW_STORES = ['meta', 'body'] as const;
type StoreName = (typeof STORES)[number];

function request<T>(r: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    r.onsuccess = () => resolve(r.result);
    r.onerror = () => reject(r.error);
  });
}

/** Resolves once the transaction has committed (what it wrote is on disk). */
function done(t: IDBTransaction): Promise<void> {
  return new Promise((resolve, reject) => {
    t.oncomplete = () => resolve();
    t.onerror = () => reject(t.error);
    t.onabort = () => reject(t.error ?? new Error('the save store refused the write'));
  });
}

/** The browser's IndexedDB store; rejects where the browser has none or blocks it. */
export async function openIndexedDb(): Promise<SaveDb> {
  if (typeof indexedDB === 'undefined') throw new Error('no IndexedDB');
  const open = indexedDB.open(DB_NAME, DB_VERSION);
  open.onupgradeneeded = () => {
    const db = open.result;
    // 632 (Matt, Dec 31): the named saves, autosaves and restart points from before the slots go
    // for good; the game in play's actions stay.
    for (const s of [...ROW_STORES, 'kv']) if (db.objectStoreNames.contains(s)) db.deleteObjectStore(s);
    for (const s of STORES) if (!db.objectStoreNames.contains(s)) db.createObjectStore(s);
  };
  // 398: an upgrade an older tab's connection blocks (one frozen, its versionchange never
  // heard) would hold the page on Loading: after BLOCKED_MS blocked, the page goes on
  // without the store (a connection that opens later is closed at once).
  const db = await new Promise<IDBDatabase>((resolve, reject) => {
    let gaveUp = false;
    // 399: an open queued behind a pending delete (Wipe everything on a page an older tab
    // kept from the store) hears no `blocked`: it gives up on its own clock too.
    const deadline = setTimeout(() => {
      if (open.readyState === 'done') return;
      gaveUp = true;
      reject(new Error('the save store did not open'));
    }, 2 * BLOCKED_MS);
    open.onsuccess = () => (clearTimeout(deadline), gaveUp ? open.result.close() : resolve(open.result));
    open.onerror = () => (clearTimeout(deadline), reject(open.error));
    open.onblocked = () =>
      setTimeout(() => {
        if (open.readyState === 'done') return;
        gaveUp = true;
        reject(new Error('the save store is held by another tab of an older build'));
      }, BLOCKED_MS);
  });
  // Another tab upgrading or wiping the database must not wait on this one.
  db.onversionchange = () => db.close();
  const tx = (stores: StoreName[], mode: IDBTransactionMode) => db.transaction(stores, mode);
  return {
    durable: true,
    list: () => request(tx(['meta'], 'readonly').objectStore('meta').getAll() as IDBRequest<SaveMeta[]>),
    body: async (id) => ((await request(tx(['body'], 'readonly').objectStore('body').get(id))) as string | undefined) ?? null,
    put: (m, b) => {
      const t = tx(['meta', 'body'], 'readwrite');
      t.objectStore('meta').put(m, m.id);
      t.objectStore('body').put(b, m.id);
      return done(t);
    },
    rename: async (id, name) => {
      const t = tx(['meta'], 'readwrite');
      const s = t.objectStore('meta');
      const m = (await request(s.get(id))) as SaveMeta | undefined;
      if (m) s.put({ ...m, name }, id);
      return done(t);
    },
    remove: (ids) => {
      const t = tx(['meta', 'body'], 'readwrite');
      for (const id of ids) {
        t.objectStore('meta').delete(id);
        t.objectStore('body').delete(id);
      }
      return done(t);
    },
    clear: () => {
      const t = tx([...STORES], 'readwrite');
      for (const s of STORES) t.objectStore(s).clear();
      return done(t);
    },
    replaceAll: (rows) => {
      const t = tx([...ROW_STORES], 'readwrite');
      for (const s of ROW_STORES) t.objectStore(s).clear();
      for (const r of rows) {
        t.objectStore('meta').put(r.meta, r.meta.id);
        t.objectStore('body').put(r.body, r.meta.id);
      }
      return done(t);
    },
    putChunks: (game, list) => {
      const t = tx(['actions'], 'readwrite');
      for (const [start, text] of list) t.objectStore('actions').put(text, chunkKey(game, start));
      return done(t);
    },
    chunks: async (game) => {
      const s = tx(['actions'], 'readonly').objectStore('actions');
      const range = IDBKeyRange.bound(`${game}#`, `${game}#\uffff`);
      const [keys, texts] = await Promise.all([request(s.getAllKeys(range)), request(s.getAll(range) as IDBRequest<string[]>)]);
      return keys.map((k, i): [number, string] => [chunkOf(String(k))[1], texts[i]]);
    },
    chunkGames: async () => {
      const keys = await request(tx(['actions'], 'readonly').objectStore('actions').getAllKeys());
      return [...new Set(keys.map((k) => chunkOf(String(k))[0]))];
    },
    dropChunks: (games) => {
      const t = tx(['actions'], 'readwrite');
      for (const g of games) t.objectStore('actions').delete(IDBKeyRange.bound(`${g}#`, `${g}#\uffff`));
      return done(t);
    },
  };
}
