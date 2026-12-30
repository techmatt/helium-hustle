// (468) What a program line's hover says of this pass, wherever it shows: its row in the right
// column and in Blocks, its ⠿ handle, its gutter dot and its note in Text. The engine keeps the
// results (the view's `results` and `passed`); lineResult.tsx words the reasons.

import type { Entry, LineOutcome } from '../engine';
import { panelText } from '../panelText.ts';

/** A line the pass hasn't reached. */
export const NOT_YET = () => panelText('line.not_yet');

const SAID = {
  success: 'Done',
  get partial() {
    return panelText('line.done_part');
  },
  skipped: 'Skipped',
  failed: 'Failed',
};

/** What a line's result was. `waiting`: a `pick` or `fund` line waiting for its row or project is
 * no trouble, but not done either. */
export type Said = keyof typeof SAID | 'waiting';

/** A result and why (lineResult.tsx `resultText`; '' for no reason) as the hover's sentence, its
 * full stop left to the caller: "Failed this pass: no Mass Driver built". `earlier` (543): kept
 * from a pass before this one, "Failed on an earlier pass: …". */
export function thisPass({ said, reason }: { said: Said; reason: string }, earlier = false): string {
  if (said === 'waiting') return panelText(earlier ? 'line.waiting_earlier' : 'line.waiting', { why: reason });
  return panelText(earlier ? 'gutter.said_earlier' : 'gutter.said', { said: SAID[said], reason: reason && `: ${reason}` });
}

/** What the pass did at a line with no result of its own: a block line's last check, or a
 * line passed over. */
export function passedText(e: Entry, passed: LineOutcome | null | undefined): string {
  if (!passed) return NOT_YET();
  if (passed === 'jumped') return panelText('line.jumped');
  if (e.op === 'until_done') {
    // `false`: left by a `break`, or by a `while` around it turning false.
    const said = { done: 'Done', true: panelText('line.again'), false: 'Left' } as Partial<Record<LineOutcome, string>>;
    return panelText('gutter.this_pass', { said: said[passed] ?? 'Started' });
  }
  // A `while` turned false may have gone round first: its lines ran.
  if (passed === 'false' && e.op === 'while') return panelText('line.loop_false');
  return passed === 'false' ? panelText('line.if_false') : panelText('line.if_true');
}

/** Why a line with outcome `skipped` skipped: a `pick` whose row isn't reached does nothing
 * and moves on (293: gray, not trouble), as (405) a `fund` line whose project isn't open yet;
 * any other line's output would pass its cap. */
export function skipReason(e: Entry): string {
  if (e.op === 'act' && e.verb === 'pick') return panelText('line.wait_row');
  if (e.op === 'act' && e.verb === 'fund') return panelText('line.wait_project');
  return panelText('line.wait_cap');
}
