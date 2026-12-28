// Each line's status in the Text editor (TextEditor.tsx): the parse's, or that of the program line it is.

import type { Entry, ParsedText, ProgramView, View } from '../engine';
import type { Store } from '../store';
import { DOT_TITLE, entryStatus, flaggedStatus, freeTitle, newLineStatus, noteStatus, type LineStatus } from './Gutter';
import { linesKey, MOST_PAIRS } from './programEdit';

/** Each text line's status: red and amber from the parse; an ok line takes the outcome of
 * the program line it matches (the draft's lines may differ from the program's). */
export function lineStatuses(v: View, s: Store, program: number, p: ProgramView, r: ParsedText, count: number): (LineStatus | null)[] {
  const map = matchLines(r.entries, p.entries);
  const out: (LineStatus | null)[] = [];
  for (let k = 0; k < count; k++) {
    const l = r.lines[k];
    if (!l || l.status === 'blank') {
      out.push(null);
      continue;
    }
    // An `else`, `continue`, `break` or `breakpoint` line never runs: free, like a note.
    const free = l.status === 'ok' && l.entry !== null ? freeTitle(r.entries[l.entry]) : null;
    if (l.status === 'note' || free !== null) {
      out.push(noteStatus(free ?? DOT_TITLE.note));
      continue;
    }
    if (l.status === 'red' || l.status === 'amber') {
      // An empty reason counts as none.
      out.push(flaggedStatus(l.status, l.reason || null));
      continue;
    }
    // The program line it is (the Blocks mode's status for it), or a new line not run yet.
    const j = l.entry === null ? null : map[l.entry];
    out.push(j === null || j === undefined ? newLineStatus() : entryStatus(v, s, program, j));
  }
  return out;
}

/** (466) Text line `k`'s warning, but on a locked line, whose note says that. */
export function lineWarning(r: ParsedText | null, k: number): string | null {
  const l = r?.lines[k];
  return l?.status === 'ok' ? l.warning : null;
}

/** For each draft entry, the program line it is (null: new or changed), blank lines aside (492):
 * by index when the lists are equal, else those the same at the start and the end, and a longest
 * common subsequence over the JSON of the ones between. */
function matchLines(draft: Entry[], prog: Entry[]): (number | null)[] {
  if (linesKey(draft) === linesKey(prog)) return draft.map((_, i) => i);
  const [x, y] = [draft, prog].map((es) => es.map((e) => linesKey([e])));
  const least = Math.min(x.length, y.length);
  let start = 0;
  while (start < least && x[start] === y[start]) start++;
  let end = 0;
  while (end < least - start && x[x.length - 1 - end] === y[y.length - 1 - end]) end++;
  const middle = commonRun(x.slice(start, x.length - end), y.slice(start, y.length - end));
  return x.map((_, i) => {
    if (i < start) return i;
    if (i >= x.length - end) return i - x.length + y.length;
    const j = middle[i - start];
    return j === null ? null : j + start;
  });
}

/** Per string of `a`, its place in `b` along a longest common subsequence (none if too long to find). */
function commonRun(a: string[], b: string[]): (number | null)[] {
  const n = a.length;
  const m = b.length;
  if (n * m > MOST_PAIRS) return a.map(() => null);
  // len[i][j]: the LCS of a[i..] and b[j..].
  const len = Array.from({ length: n + 1 }, () => new Uint32Array(m + 1));
  for (let i = n - 1; i >= 0; i--) {
    for (let j = m - 1; j >= 0; j--) {
      len[i][j] = a[i] === b[j] ? len[i + 1][j + 1] + 1 : Math.max(len[i + 1][j], len[i][j + 1]);
    }
  }
  const out: (number | null)[] = new Array(n).fill(null);
  let i = 0;
  let j = 0;
  while (i < n && j < m) {
    if (a[i] === b[j]) {
      out[i] = j;
      i++;
      j++;
    } else if (len[i + 1][j] >= len[i][j + 1]) i++;
    else j++;
  }
  return out;
}
