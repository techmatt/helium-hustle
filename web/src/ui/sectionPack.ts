// The Buildings view's rows (Matt, 144): sections packed into rows by fit. Pure, for the
// unit checks; the view gives it the sections' sizes and the grid's column count.

export interface PackSection {
  /** Its category id. */
  cat: string;
  /** Its card count: what the run has unlocked in it, never fewer (`grownSizes`). */
  size: number;
}

/** One row of the view: the sections under one header. */
export interface PackRow {
  /** The row's key: its first section's category (a split keeps the earlier row mounted). */
  key: string;
  cats: string[];
}

/** Sections in order, each joining the row before it when all its cards fit in the
 * columns that row leaves free, otherwise starting a row of its own. A section wider than
 * a row always stands alone, wrapping inside it (nothing joins its last line). */
export function packSections(sections: PackSection[], cols: number): PackRow[] {
  const per = Math.max(1, Math.floor(cols));
  const rows: PackRow[] = [];
  let used = Infinity;
  for (const s of sections) {
    if (s.size <= 0) continue;
    if (rows.length > 0 && used + s.size <= per) {
      rows[rows.length - 1].cats.push(s.cat);
      used += s.size;
    } else {
      rows.push({ key: s.cat, cats: [s.cat] });
      used = s.size;
    }
  }
  return rows;
}

/** The most buildings each category has shown this run: sizes only grow, so selling never
 * re-merges sections. `seen` is the caller's per-run memory, updated in place. */
export function grownSizes(seen: Map<string, Set<string>>, shown: { id: string; category: string }[]): Map<string, number> {
  for (const b of shown) {
    let ids = seen.get(b.category);
    if (!ids) seen.set(b.category, (ids = new Set()));
    ids.add(b.id);
  }
  return new Map([...seen].map(([cat, ids]) => [cat, ids.size]));
}
