// (413) A program row's grip (⠿, the drag handle) tinted by the line's last result this pass:
// green success, amber partial or skipped, red failed, grey with none. Its hover says why.
// The engine keeps the results (the view's `results`); this only words them.

import type { Entry, ResultView, View } from '../engine';
import { num } from '../format';
import { commandName, name, shortText } from './common';
import { skipReason } from './Gutter';
import { tip } from './helpText';

/** A line's runs in words (430: one per processor each day it is lit): "sold 1 of 3",
 * "bought 2 of 5", "built 2 of 3", "ran 1 of 3". */
function runsText(v: View, e: Entry, r: ResultView): string | null {
  if (r.ran == null || r.count == null) return null;
  // The command's own name says what a run does: "Buy Ice", "Sell Cloud Compute".
  const word = e.op === 'command' ? commandName(v, e).split(' ')[0] : '';
  const did = e.op === 'build' ? 'built' : e.op === 'buy_land' || word === 'Buy' ? 'bought' : word === 'Sell' ? 'sold' : 'ran';
  return `${did} ${r.ran} of ${r.count}${r.so_far ? ' so far' : ''}`;
}

/** The grip's hover: the result's kind, then why ("failed: needed 30 Regolith, had 12",
 * "partial: sold 1 of 3", "partial: built 2 of 3, needed 30 Regolith, had 12"). */
export function resultText(v: View, e: Entry, r: ResultView): string {
  const runs = runsText(v, e, r);
  if (r.kind === 'failed') {
    const s = r.short;
    if (r.locked) return `failed: locked (${r.locked})`;
    if (s?.cap != null) return `failed: needs more ${name(v, s.resource)} storage (it holds at most ${num(s.cap)})`;
    if (s) return `failed: ${shortText(v, s, true)}`;
    // 416: a failed `load` line's reason ("no saved program named …").
    if (r.why) return `failed: ${r.why.replace(/\.$/, '')}`;
    return runs ? `failed: ${runs}` : "failed: couldn't run";
  }
  // 417: a `buy` that filled its resource partway ("bought 1 of 3, at cap"), or found it full.
  // 430: a partial that ran short says of what ("built 2 of 3, needed 30 Regolith, had 12").
  if (r.kind === 'partial') {
    const short = !r.short ? '' : r.short.cap != null ? `, needs more ${name(v, r.short.resource)} storage` : `, ${shortText(v, r.short, true)}`;
    return `partial: ${runs ?? 'part of its runs'}${r.at_cap ? ', at cap' : short}`;
  }
  if (r.kind === 'success' && r.at_cap && !r.ran) return `success: already full${r.so_far ? ' so far' : ''}`;
  if (r.kind === 'skipped') {
    if (runs) return `skipped: ${runs}`;
    if (r.short) return `skipped: ${shortText(v, r.short, true)}`;
    if (r.outcome === 'skipped') return `skipped: ${skipReason(e)}`;
    // 395: a `load` held back, by the tab the engine names (442: `this` its own).
    if (r.why) return `skipped: ${r.why}`;
    return 'skipped: no pad ready';
  }
  if (runs) return `success: ${runs}`;
  if (r.outcome === 'skipped') return `success: waiting (${skipReason(e)})`;
  if (r.outcome === 'done') {
    if ((e.op === 'build' || e.op === 'buy_land') && e.up_to != null) return `success: already at ${e.var ?? e.up_to}`;
    return 'success: nothing to do';
  }
  return 'success';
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
    <span class={`grip result-${r.kind}`} data-result={r.kind} {...tip(resultText(v, e, r))}>
      ⠿
    </span>
  );
}
