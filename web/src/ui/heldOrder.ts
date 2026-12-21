// An order held while the pointer is over a list (429: the Adversaries panel). A list that
// sorts itself as the game plays would move a row out from under the pointer; while held, the
// rows keep the places they had.

/** The order to show: `sorted` (the list's own order now) when nothing is held; else `held`'s
 * keys that are still in the list, in `held`'s order, then any new key in `sorted`'s order. */
export function heldOrder(sorted: string[], held: string[] | null): string[] {
  if (!held) return sorted;
  const now = new Set(sorted);
  const kept = held.filter((k) => now.has(k));
  const seen = new Set(kept);
  return [...kept, ...sorted.filter((k) => !seen.has(k))];
}
