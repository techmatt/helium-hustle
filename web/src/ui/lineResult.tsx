// What a program line says of itself, drawn: its ⠿ grip tinted by its last result this pass (413:
// green success, amber partial or skipped, red failed, grey with none), its hover's sentence
// (468) and the reason in its row's slot. Every word is the engine's (the view's `says`, 581):
// the same in the row, the grip, the gutter, Text's note and the tab's light.

import type { LineOutcome, LineSays, Note, ProgramView, ResultView, View } from '../engine';
import { panelText } from '../panelText';
import { fillWords, saidText } from '../said';
import { ResChip } from './common';
import { tip } from './helpText';

/** The hover of a `load` line that paused the game: it failed, or was held back by unsaved edits. */
export function loadBreakTip(brk: { held: boolean; reason: string | null }): string {
  const why = { reason: brk.reason ?? '' };
  return brk.held ? panelText('line.load_skipped', why) : panelText('line.load_failed', why);
}

/** What this pass did at a line and why, for every hover that says it, its last full stop left out. */
export function passSentence(says: LineSays | null | undefined): string {
  return says ? saidText(says.pass, '. ') : '';
}

/** (543) The note beside a line that runs: the trouble of its last run, there until it runs again.
 * `fresh`: it ran on the last day (`outcome`; above 10x, by its last outcome in the
 * redraw: a jump over the line is none); else the note is drawn softer (`.old-note`). */
export interface KeptNote extends Note {
  fresh: boolean;
}

export function keptNote(p: ProgramView, j: number, outcome: LineOutcome | null): KeptNote | null {
  const note = p.says[j]?.note;
  if (!note || note.kind === 'invalid' || note.kind === 'locked') return null;
  return { ...note, fresh: outcome !== null && outcome !== 'jumped' };
}

/** A note's short form in its row's slot. A shortage draws its resource's icon; the narrow right
 * column keeps that and the amount alone (461; style.css `.short-word`). */
export function SlotReason({ v, note }: { v: View; note: Note }) {
  const [first, ...rest] = note.short;
  if (first?.row !== 'line.slot_needs') return <>{saidText(note.short, ' · ')}</>;
  const { need, resource } = first.vars;
  const [before, after] = panelText(first.row, { need: '\n', resource: '' }).split('\n');
  return (
    <span class="short-note" data-over-cap={note.over_cap ? '' : undefined}>
      <span class="short-word">{before}</span>
      {'resource' in resource && <ResChip v={v} id={resource.resource.id} />}
      {fillWords(need)}
      {after}
      {rest.length > 0 && <span class="short-word"> · {saidText(rest, ' · ')}</span>}
    </span>
  );
}

/** The row's drag handle, tinted by the line's result this pass (none: its usual grey), its
 * hover the line's sentence. */
export function Grip({ result, said }: { result: ResultView | null | undefined; said: string }) {
  if (!result) {
    return (
      <span class="grip" aria-hidden>
        ⠿
      </span>
    );
  }
  return (
    <span class={`grip result-${result.kind}`} data-result={result.kind} {...tip(`${said}.`)}>
      ⠿
    </span>
  );
}
