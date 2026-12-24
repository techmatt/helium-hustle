// (468) What a program line's hover says of this pass, wherever it shows: its row in the right
// column and in Blocks, its ⠿ handle, its gutter dot and its note in Text. The engine keeps the
// results (the view's `results` and `passed`); lineResult.tsx words the reasons.

import type { Entry, LineOutcome } from '../engine';

/** A line the pass hasn't reached. */
export const NOT_YET = 'Not run yet this pass';

const SAID = { success: 'Done', partial: 'Done in part', skipped: 'Skipped', failed: 'Failed' };

/** A result in words ("failed: you have 2 pads, and this line needs 3", "success") as the
 * hover's sentence, its full stop left to the caller: "Failed this pass: you have 2 pads, …". */
export function thisPass(kind: keyof typeof SAID, text: string): string {
  const reason = text.startsWith(`${kind}: `) ? text.slice(kind.length) : '';
  // A `pick` or `fund` line waiting for its row or project is no trouble, but not done either.
  const waits = /^: waiting \((.*)\)$/.exec(reason);
  if (waits) return `Waiting this pass: ${waits[1]}`;
  return `${SAID[kind]} this pass${reason}`;
}

/** What the pass did at a line with no result of its own: a block line's last check, or a
 * line passed over. */
export function passedText(e: Entry, passed: LineOutcome | null | undefined): string {
  if (!passed) return NOT_YET;
  if (passed === 'jumped') return 'Skipped this pass: the program passed over it';
  if (e.op === 'until_done') {
    // `false`: left by a `break`, or by a `while` around it turning false.
    const said = { done: 'Done', true: 'Going round again', false: 'Left' } as Partial<Record<LineOutcome, string>>;
    return `${said[passed] ?? 'Started'} this pass`;
  }
  // A `while` turned false may have gone round first: its lines ran.
  if (passed === 'false' && e.op === 'while') return 'Last check this pass: false, so the program went on past its lines';
  return passed === 'false' ? 'Last check this pass: false, so its lines were skipped' : 'Last check this pass: true';
}

/** Why a line with outcome `skipped` skipped: a `pick` whose row isn't reached does nothing
 * and moves on (293: gray, not trouble), as (405) a `fund` line whose project isn't open yet;
 * any other line's output would pass its cap. */
export function skipReason(e: Entry): string {
  if (e.op === 'act' && e.verb === 'pick') return "its row isn't reached yet";
  if (e.op === 'act' && e.verb === 'fund') return "its project isn't open yet";
  return 'its output would pass its cap';
}
