// Cards packed by height into columns (535, Matt: Stats' breakdown and modifiers), so short cards
// stack beside a long one and no column ends far above the rest. Pure, for the unit checks; the
// view (Packed.tsx) gives it the cards' measured heights.

/** A difference between columns this small needs no better packing, in pixels: about a small card. */
export const SMALL_HOLE = 70;

/** How far the shortest column ends above the longest. */
export function holeOf(columns: number[][], heights: number[], gap: number): number {
  const ends = columns.map((c) => endOf(c, heights, gap));
  return Math.max(...ends) - Math.min(...ends);
}

const endOf = (column: number[], heights: number[], gap: number) => column.reduce((sum, i) => sum + heights[i] + gap, 0);

/** The cards' indexes by column. In order, each goes under the column that ends highest, so the
 * usual order reads across; then, only while a hole is left, the one move or swap that levels the
 * columns most is made. A column keeps its cards in the usual order. */
export function packColumns(heights: number[], cols: number, gap: number): number[][] {
  const n = Math.max(1, Math.min(cols, heights.length));
  let columns: number[][] = Array.from({ length: n }, () => []);
  const ends = columns.map(() => 0);
  heights.forEach((h, i) => {
    const at = ends.indexOf(Math.min(...ends));
    columns[at].push(i);
    ends[at] += h + gap;
  });
  // The sum of squares falls with every step, so this ends.
  const spread = (cs: number[][]) => cs.reduce((s, c) => s + endOf(c, heights, gap) ** 2, 0);
  while (holeOf(columns, heights, gap) > SMALL_HOLE) {
    let best: number[][] | null = null;
    let least = spread(columns) - 1;
    for (let a = 0; a < n; a++) {
      for (const i of columns[a]) {
        for (let b = 0; b < n; b++) {
          if (a === b) continue;
          // `null`: i moves over, nothing comes back.
          for (const j of [null, ...columns[b]]) {
            const next = columns.map((c, k) =>
              k === a ? [...c.filter((x) => x !== i), ...(j === null ? [] : [j])] : k === b ? [...c.filter((x) => x !== j), i] : c,
            );
            const s = spread(next);
            if (s < least && next.every((c) => c.length > 0)) [best, least] = [next, s];
          }
        }
      }
    }
    if (!best) break;
    columns = best;
  }
  return columns.map((c) => c.sort((x, y) => x - y)).sort((a, b) => a[0] - b[0]);
}

/** The packing over `min` to `max` columns: the most columns that leave no more than a small hole,
 * else the count that leaves the least empty area (a column is wider with fewer). */
export function bestColumns(heights: number[], min: number, max: number, gap: number): number[][] {
  let best: number[][] = [heights.map((_, i) => i)];
  let least = Infinity;
  for (let cols = Math.min(max, heights.length); cols >= Math.max(1, Math.min(min, heights.length)); cols--) {
    const columns = packColumns(heights, cols, gap);
    const hole = holeOf(columns, heights, gap);
    if (hole <= SMALL_HOLE) return columns;
    if (hole / cols < least) [best, least] = [columns, hole / cols];
  }
  return best;
}
