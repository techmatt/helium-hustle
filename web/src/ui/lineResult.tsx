// (413) A program row's grip (⠿, the drag handle) tinted by the line's last result this pass:
// green success, amber partial or skipped, red failed, grey with none. Its hover says why, as
// (468) the whole row's, the gutter's and Text's do (`passSentence`).
// The engine keeps the results (the view's `results`); this only words them.

import type { Entry, ProgramView, ResultView, View } from '../engine';
import { num } from '../format';
import { commandName, name, shortText } from './common';
import { tip } from './helpText';
import { passedText, skipReason, thisPass } from './passText';
import { panelText } from '../panelText';

/** A line's runs in words (430: one per processor each day it is lit): "sold 1 of 3",
 * "bought 2 of 5", "built 2 of 3", "ran 1 of 3". */
function runsText(v: View, e: Entry, r: ResultView): string | null {
  if (r.ran == null || r.count == null) return null;
  // The command's own name says what a run does: "Buy Ice", "Sell Cloud Compute".
  const word = e.op === 'command' ? commandName(v, e).split(' ')[0] : '';
  // 493: `buy GOOD` has no row of its own, so no name: its command says it.
  const buys = e.op === 'buy_land' || word === 'Buy' || (e.op === 'command' && e.command === 'buy');
  const did = e.op === 'build' ? 'built' : buys ? 'bought' : word === 'Sell' ? 'sold' : 'ran';
  return `${did} ${r.ran} of ${r.count}${r.so_far ? ` ${panelText('line.so_far')}` : ''}`;
}

/** (493) A pads command: its days skip for want of a ready pad, any other line's at its cap. */
export function padsLine(e: Entry): boolean {
  return e.op === 'command' && (e.command === 'load_pads' || e.command === 'launch_pads');
}

/** The result's kind, then why ("failed: needed 30 Regolith, had 12",
 * "partial: sold 1 of 3", "partial: built 2 of 3, needed 30 Regolith, had 12"). */
export function resultText(v: View, e: Entry, r: ResultView): string {
  const runs = runsText(v, e, r);
  if (r.kind === 'failed') {
    const s = r.short;
    if (r.locked) return panelText('line.locked', { why: r.locked });
    if (s?.cap != null) return panelText('line.failed_storage', { resource: name(v, s.resource), cap: num(s.cap) });
    if (s) return `failed: ${shortText(v, s, true)}`;
    // 468: the reason it failed with ("you have 2 pads, and this line needs 3").
    if (r.why) return `failed: ${r.why.replace(/\.$/, '')}`;
    return runs ? `failed: ${runs}` : panelText('line.failed');
  }
  // 417: a `buy` that filled its resource partway ("bought 1 of 3, at cap"), or found it full.
  // 430: a partial that ran short says of what ("built 2 of 3, needed 30 Regolith, had 12").
  if (r.kind === 'partial') {
    const why = r.why ? `, ${r.why.replace(/\.$/, '')}` : '';
    const short = !r.short ? why : r.short.cap != null ? panelText('line.needs_storage', { resource: name(v, r.short.resource) }) : `, ${shortText(v, r.short, true)}`;
    if (r.filled) {
      const { resource, gained, lost } = r.filled;
      return `partial: ${runs ? `${runs}, ` : ''}${panelText('line.filled', { gained: num(gained), resource: name(v, resource), lost: num(lost) })}${r.at_cap ? '' : short}`;
    }
    return `partial: ${runs ?? panelText('line.partial')}${r.at_cap ? panelText('line.at_cap') : short}`;
  }
  if (r.kind === 'success' && r.at_cap && !r.ran) return panelText('line.full', { so_far: r.so_far ? ` ${panelText('line.so_far')}` : '' });
  if (r.kind === 'skipped') {
    if (runs) return `skipped: ${runs}${padsLine(e) ? panelText('line.no_pad') : ''}`;
    if (r.short) return `skipped: ${shortText(v, r.short, true)}`;
    if (r.outcome === 'skipped') return `skipped: ${skipReason(e)}`;
    // 395: a `load` held back, by the tab the engine names (442: `this` its own).
    if (r.why) return `skipped: ${r.why}`;
    return panelText('line.skipped_no_pad');
  }
  // 513: Buy Power past the energy cap: what the stock gained and what was lost.
  if (r.filled) {
    const { resource, gained, lost } = r.filled;
    return `success: ${panelText('line.filled', { gained: num(gained), resource: name(v, resource), lost: num(lost) })}`;
  }
  if (runs) return `success: ${runs}`;
  if (r.outcome === 'skipped') return panelText('line.success_waiting', { why: skipReason(e) });
  if (r.outcome === 'done') {
    // 470: "funding stopped after the 2nd Picket, so this line sets nothing".
    if (r.why) return `success: ${r.why}`;
    if ((e.op === 'build' || e.op === 'buy_land') && e.up_to != null) return panelText('line.already_at', { target: e.var ?? e.up_to });
    return panelText('line.nothing');
  }
  // 509: an `assign processors` line that moved some, with too few for all its numbers.
  return r.why ? `success: ${r.why}` : 'success';
}

/** (468) What this pass did at line `j` of `p`, for every hover that says it, its full stop left
 * out: its last result and why ("Failed this pass: needed 30 Regolith, had 12"), a block
 * line's last check, or that it hasn't run yet. */
export function passSentence(v: View, p: ProgramView, j: number): string {
  const r = p.results?.[j];
  return r ? thisPass(r.kind, resultText(v, p.entries[j], r)) : passedText(p.entries[j], p.passed?.[j]);
}

/** The row's drag handle, tinted by `r` (none: its usual grey). */
export function Grip({ v, e, r }: { v: View; e: Entry; r: ResultView | null | undefined }) {
  if (!r) {
    return (
      <span class="grip" aria-hidden>
        ⠿
      </span>
    );
  }
  return (
    <span class={`grip result-${r.kind}`} data-result={r.kind} {...tip(`${thisPass(r.kind, resultText(v, e, r))}.`)}>
      ⠿
    </span>
  );
}
