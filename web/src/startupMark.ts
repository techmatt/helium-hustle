// The startup mark as the page keeps it (435, Matt, Dec 21): the startup program belongs to
// the Program library, which is the player's and outside any save, so the page keeps the
// marked slot beside its library copy (`STARTUP_KEY`) and puts it back on every game it
// loads with `set_startup` (store.ts `refresh`); the engine's rule is unchanged. While the
// game in hand has no Metaprogramming the engine holds no mark, and the page moves its own with
// the library (`markAfterChange`). Also the Settings' "Speed after retirement" choice's
// reading. Plain TypeScript, so the unit checks load it in Node.

/** The stored mark: a slot of a library of `len` programs, null for none chosen (the empty
 * text, or a slot the library no longer has), undefined when nothing was ever stored (the
 * game's own mark is then taken). */
export function readMark(text: string | null, len: number): number | null | undefined {
  if (text === null) return undefined;
  if (!/^\d+$/.test(text)) return null;
  const n = Number(text);
  return n < len ? n : null;
}

/** The mark as stored (`readMark` reads it back). */
export function markText(mark: number | null): string {
  return mark === null ? '' : String(mark);
}

/** Where the mark stands once the library changed from `before` to `after`, as the engine
 * moves its own (`programs::delete_loadout`, `import_library`): one program fewer is a
 * delete (the mark goes with its slot, and moves up with a later one); anything else (a
 * rename, a save over a slot, a new slot, an import's merge) keeps the slot while the
 * library still has it. */
export function markAfterChange(before: readonly unknown[], after: readonly unknown[], mark: number | null): number | null {
  if (mark === null) return null;
  if (after.length === before.length - 1) {
    let gone = 0;
    while (gone < after.length && JSON.stringify(before[gone]) === JSON.stringify(after[gone])) gone++;
    // `gone`: the first slot that differs. Of identical neighbors (one name, the same
    // lines) the last is read as the one deleted; the slot left holds the same program.
    if (gone > mark) return mark;
    if (gone < mark) return mark - 1;
    return null;
  }
  return mark < after.length ? mark : null;
}

/** Import libraries: the slot the mark moves to, or undefined when it stays. The file's
 * marked program (`startup`, its name) takes the mark only if the import added it or wrote
 * it over the one held (`overwrite`); skipped, or not read, the mark stays where it is. */
export function markAfterImport(
  startup: string | undefined,
  read: readonly { name: string }[],
  held: readonly string[],
  overwrite: boolean,
  merged: readonly { name: string }[],
): number | undefined {
  if (startup === undefined || !read.some((p) => p.name === startup)) return undefined;
  if (held.includes(startup) && !overwrite) return undefined;
  const at = merged.findIndex((p) => p.name === startup);
  return at < 0 ? undefined : at;
}

/** Settings' "Speed after retirement": pause, the speed before the run ended, or a speed. */
export type AfterRetirement = 'pause' | 'keep' | number;

/** The stored choice (`pause` when none, or one that does not read). */
export function readAfterRetirement(text: string | null): AfterRetirement {
  if (text === 'keep') return 'keep';
  const n = text !== null && /^\d+$/.test(text) ? Number(text) : 0;
  return n > 0 ? n : 'pause';
}

/** The speed a new run starts at: the choice, `before` (the speed before the run ended) for
 * `keep`; a speed the game does not have pauses, and one not offered now (`offered`: 50x
 * and 200x before Accelerated Scheduling) falls to the fastest that is. */
export function newRunSpeedOf(choice: AfterRetirement, before: number, speeds: readonly number[], offered: (s: number) => number): number {
  if (choice === 'keep') return before;
  if (choice === 'pause' || !speeds.includes(choice)) return 0;
  return offered(choice);
}
