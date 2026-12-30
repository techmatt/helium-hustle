// (413) A program row's grip (⠿, the drag handle) tinted by the line's last result this pass:
// green success, amber partial or skipped, red failed, grey with none. Its hover says why, as
// (468) the whole row's, the gutter's and Text's do (`passSentence`).
// The engine keeps the results (the view's `results`); this only words them.

import type { Entry, LineOutcome, ProgramView, ResultView, View } from '../engine';
import { num } from '../format';
import { commandName, name, shortText } from './common';
import { tip } from './helpText';
import { passedText, skipReason, thisPass, type Said } from './passText';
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

/** The hover of a `load` line that paused the game: it failed, or was held back by unsaved edits. */
export function loadBreakTip(brk: { held: boolean; reason: string | null }): string {
  const why = { reason: brk.reason ?? '' };
  return brk.held ? panelText('line.load_skipped', why) : panelText('line.load_failed', why);
}

/** (493) A pads command: its days skip for want of a ready pad, any other line's at its cap. */
export function padsLine(e: Entry): boolean {
  return e.op === 'command' && (e.command === 'load_pads' || e.command === 'launch_pads');
}

/** What the result says: its kind (a success that only waits is `waiting`) and why ("needed 30
 * Regolith, had 12", "sold 1 of 3", "built 2 of 3, needed 30 Regolith, had 12"; '' for a bare
 * success). */
export function resultText(v: View, e: Entry, r: ResultView): { said: Said; reason: string } {
  const waits = r.kind === 'success' && r.outcome === 'skipped' && !(r.at_cap && !r.ran) && runsText(v, e, r) === null;
  return waits ? { said: 'waiting', reason: skipReason(e) } : { said: r.kind, reason: reasonText(v, e, r) };
}

function reasonText(v: View, e: Entry, r: ResultView): string {
  const runs = runsText(v, e, r);
  if (r.kind === 'failed') {
    const s = r.short;
    if (r.locked) return panelText('line.locked', { why: r.locked });
    if (s?.cap != null) return panelText('line.failed_storage', { resource: name(v, s.resource), cap: num(s.cap) });
    if (s) return shortText(v, s, true);
    // 468: the reason it failed with ("no Mass Driver built").
    if (r.why) return r.why.replace(/\.$/, '');
    return runs ?? panelText('line.failed');
  }
  // 417: a `buy` that filled its resource partway ("bought 1 of 3, at cap"), or found it full.
  // 430: a partial that ran short says of what ("built 2 of 3, needed 30 Regolith, had 12").
  if (r.kind === 'partial') {
    const why = r.why ? `, ${r.why.replace(/\.$/, '')}` : '';
    const short = !r.short ? why : r.short.cap != null ? panelText('line.needs_storage', { resource: name(v, r.short.resource) }) : `, ${shortText(v, r.short, true)}`;
    return `${runs ?? panelText('line.partial')}${r.at_cap ? panelText('line.at_cap') : short}`;
  }
  if (r.kind === 'success' && r.at_cap && !r.ran) return panelText('line.full', { so_far: r.so_far ? ` ${panelText('line.so_far')}` : '' });
  if (r.kind === 'skipped') {
    // 561: a pad line short of energy or propellant says so, not "no pad ready".
    if (r.short) {
      const s = r.short;
      const lack = s.cap != null ? panelText('line.failed_storage', { resource: name(v, s.resource), cap: num(s.cap) }) : shortText(v, s, true);
      return runs ? `${runs}, ${lack}` : lack;
    }
    if (runs) return `${runs}${padsLine(e) ? panelText('line.no_pad') : ''}`;
    if (r.outcome === 'skipped') return skipReason(e);
    // 395: a `load` held back, by the tab the engine names (442: `this` its own).
    if (r.why) return r.why;
    return panelText('line.skipped_no_pad');
  }
  // 561: a repeated Load Pads line that reached its reserve partway, or was there from the start.
  if (runs && e.op === 'command' && e.above && (r.ran ?? 0) < (r.done ?? 0)) return `${runs}, ${panelText('line.at_reserve')}`;
  if (runs) return runs;
  if (r.outcome === 'done') {
    // 470: "funding stopped after the 2nd Picket, so this line sets nothing".
    if (r.why) return r.why;
    if ((e.op === 'build' || e.op === 'buy_land') && e.up_to != null) return panelText('line.already_at', { target: e.var ?? e.up_to });
    // 570: a count variable at 0 asks for no Load, whatever is over the reserve.
    if (e.op === 'command' && e.above && !(e.var && Number(v.variables.find((x) => x.name === e.var)?.current ?? 1) < 1)) return panelText('line.at_reserve');
    return panelText('line.nothing');
  }
  // 509: an `assign processors` line that moved some, with too few for all its numbers.
  return r.why ?? '';
}

/** (468) What this pass did at line `j` of `p`, for every hover that says it, its full stop left
 * out: its last result and why ("Failed this pass: needed 30 Regolith, had 12"), a block
 * line's last check, or that it hasn't run yet; (543) a line not run this pass whose note is
 * kept from an earlier one says that instead, then that this pass went past it, if it did. */
export function passSentence(v: View, p: ProgramView, j: number): string {
  const e = p.entries[j];
  const r = p.results?.[j];
  if (r) return thisPass(resultText(v, e, r));
  const kept = p.kept?.[j];
  const passed = p.passed?.[j];
  if (!kept) return passedText(e, passed);
  return `${thisPass(resultText(v, e, kept), true)}${passed ? `. ${passedText(e, passed)}` : ''}`;
}

/** (543) The note beside line `j` of `p`: the trouble of its last run, there until it runs again.
 * `fresh`: it ran on the last day (`outcome`; above 10x, by its last outcome in the
 * redraw: a jump over the line is none); else the note is drawn softer (`.old-note`). */
export function keptNote(v: View, p: ProgramView, j: number, outcome: LineOutcome | null): KeptNote | null {
  const r = p.kept?.[j];
  if (!r) return null;
  const e = p.entries[j];
  // A repeated line's last day may have skipped after days that ran (partial) or failed: the skip
  // is what it says last.
  const skipped = r.outcome === 'skipped';
  const kind = r.kind === 'partial' || (r.kind === 'failed' && !skipped) ? r.kind : 'skipped';
  const reason = kind === 'skipped' ? skipReason(e) : `${resultText(v, e, r).reason}${skipped ? `, ${skipReason(e)}` : ''}`;
  return { kind, text: `${kind}: ${reason}`, result: r, fresh: outcome !== null && outcome !== 'jumped' };
}

export interface KeptNote {
  kind: 'failed' | 'partial' | 'skipped';
  text: string;
  result: ResultView;
  fresh: boolean;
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
    <span class={`grip result-${r.kind}`} data-result={r.kind} {...tip(`${thisPass(resultText(v, e, r))}.`)}>
      ⠿
    </span>
  );
}
