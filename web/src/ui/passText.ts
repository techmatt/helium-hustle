// (468) What a program line's hover says of this pass, wherever it shows: its row in the right
// column and in Blocks, its ⠿ handle, its gutter dot and its note in Text. The engine keeps the
// results (the view's `results` and `passed`); lineResult.tsx words the reasons.

import type { Entry, LineOutcome } from '../engine';
import { panelRow, panelText } from '../panelText.ts';

/** A line the pass hasn't reached. */
export const NOT_YET = () => panelText('line.not_yet');

const SAID = { success: 'Done', get partial() {
    return panelText('line.done_part');
  }, skipped: 'Skipped', failed: 'Failed' };

/** A result in words ("failed: you have 2 pads, and this line needs 3", "success") as the
 * hover's sentence, its full stop left to the caller: "Failed this pass: you have 2 pads, …". */
export function thisPass(kind: keyof typeof SAID, text: string): string {
  // A `pick` or `fund` line waiting for its row or project is no trouble, but not done either.
  const [before, after] = panelRow('line.success_waiting').text.split('{why}');
  if (text.startsWith(before) && text.endsWith(after)) return panelText('line.waiting', { why: text.slice(before.length, text.length - after.length) });
  const reason = text.startsWith(`${kind}: `) ? text.slice(kind.length) : '';
  return panelText('gutter.said', { said: SAID[kind], reason });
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
