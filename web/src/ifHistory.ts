// The "fired k/10" beside an `if` in Text and Blocks: the days each `if` line of a program was true. Folded as days are
// played (`store.ts` `refresh`), read by `ui/Gutter.tsx`.

import type { Entry, LinesRun, View } from './engine';
import { runKey } from './freshKeys';
import { linesKey } from './ui/programEdit';

/** Per program: the days each `if` line was true, as bits (bit 0: the last day played),
 * over the `observed` days played since its lines last changed (`key`). Display only, not
 * saved: a reload starts it again. */
interface IfHistory {
  key: string;
  /** (492) The view's lines last found to match `key`, so a draw compares them once, not once a line. */
  held?: Entry[];
  bits: number[];
  observed: number;
}
const ifHistory: IfHistory[] = [];

/** A new game: the old one's days are forgotten. */
export function clearIfHistory(): void {
  ifHistory.length = 0;
}

/** A program's history key: its lines in this timeline's run, so a new run or timeline reloading the same lines doesn't count the old one's days. */
function ifKey(v: View, entries: Entry[]): string {
  return `${runKey(v)}:${linesKey(entries)}`;
}

/** Folds a span's `if_true` bits into each program's history; a program whose lines
 * changed, or a new run or timeline, starts over. */
export function noteIfTrue(v: View, ran: LinesRun): void {
  if (!ran.if_true || ran.days <= 0) return;
  v.programs.forEach((p, i) => {
    const key = ifKey(v, p.entries);
    let h = ifHistory[i];
    if (!h || h.key !== key) h = ifHistory[i] = { key, bits: [], observed: 0 };
    // 446: only the days these lines stood: a `load` or a new run may have come mid-span.
    const days = ran.stood[i] ?? ran.days;
    const now = ran.if_true[i] ?? [];
    h.bits = p.entries.map((_, j) => {
      const span = (now[j] ?? 0) >>> 0;
      // A shift by 32 or more is a shift by its low 5 bits in JS: the old bits are all out.
      return days >= 32 ? span : (((h.bits[j] ?? 0) << days) | span) >>> 0;
    });
    h.observed = Math.min(h.observed + days, 1_000_000);
  });
}

/** How many of a line's last `min(10, observed)` days its `if` was true (null: none
 * observed since the program's lines last changed). */
export function ifFired(v: View, program: number, line: number): { fired: number; of: number } | null {
  const h = ifHistory[program];
  const p = v.programs[program];
  if (!h || !p || h.observed === 0 || !h.key.startsWith(`${runKey(v)}:`)) return null;
  if (h.held !== p.entries && h.key !== ifKey(v, p.entries)) return null;
  h.held = p.entries;
  const of = Math.min(10, h.observed);
  let bits = (h.bits[line] ?? 0) & ((1 << of) - 1);
  let fired = 0;
  while (bits) {
    fired += bits & 1;
    bits >>>= 1;
  }
  return { fired, of };
}
