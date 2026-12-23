// The run gutter both Programs modes share: one status dot per line (ran, skipped by its
// `if`, failed, not run, locked, unparsed), and on a repeated command line one small dot
// per day of its pass (430: its count is days on the line, each day a run per processor;
// green done, red failed, gray skipped at its cap, amber a day only some of whose runs went
// through, hollow pending, filling left to right) up
// to 8 days, a short bar with "done/total, N failed" past that. The Text mode draws it
// beside its text lines (TextEditor.tsx), the Blocks mode first in each row
// (ProgramLines.tsx). Everything here is the view's.

import { daysPerWake } from '../clock';
import type { Entry, LineOutcome, ProgramView, Repeat, View } from '../engine';
import { ifFired, type Store } from '../store';
import { shortText } from './common';
import { tip } from './helpText';

/** A status dot: ran (green), skipped by its `if` or at its cap (gray), won't parse (red), not unlocked
 * this run (amber), failed (a hollow red ring), not run (an empty ring), a note (none). */
type Dot = 'green' | 'gray' | 'red' | 'amber' | 'failed' | 'none' | 'note' | 'blank';

export interface LineStatus {
  dot: Dot;
  /** The notes column's text: why it is red, amber or failed. */
  note: string | null;
  title: string;
  /** An `if` line's days true of the last few. */
  fired: { fired: number; of: number } | null;
  /** A repeated command line's pass: its days as dots or a bar. */
  repeat: RepeatState | null;
}

/** A line done on the last day: nothing left to do (its goal held, no pad ready, or 417 a
 * `buy` with its resource full), so it took the day and did nothing else. */
export const DONE_TITLE = 'Done on the last day: nothing to do, so it only took the day';

/** A repeated line's pass as the gutter draws it. */
interface RepeatState {
  /** The line's repeat count. */
  of: number;
  done: number;
  failed: number;
  /** Bit k: day k (of the first 8) failed. */
  bits: number;
  /** Days skipped at their cap, and bit k: day k (of the first 8) skipped (gray). */
  skipped: number;
  skips: number;
  /** (430) Days only some of whose runs went through, and bit k: day k was one (amber). */
  partial: number;
  partials: number;
}

const DOT_OF: Record<LineOutcome, Dot> = {
  ran: 'green',
  done: 'green',
  true: 'green',
  // Didn't run: its output would pass its cap (gray, as the one-gutter ruling's "skipped").
  skipped: 'gray',
  jumped: 'gray',
  false: 'gray',
  failed: 'failed',
};

/** A false `if` or `while` line's gutter title. */
const FALSE_TITLE = "False on the last day: its check took the day; its block's lines were skipped";

/** An `else` line's gutter title: it never runs, like a note. */
const ELSE_TITLE = 'Else: free; its if decides which body runs';

/** (438) An `else if` line's gutter title on a day it wasn't checked. */
export const ELSE_IF_TITLE = 'Else if: checked, for the day, only when every branch above it was false; otherwise free';

/** What a line that is always free does, for its gutter title and its hover (416, 463). */
export function freeTitle(e: Entry | undefined): string | null {
  switch (e?.op) {
    case 'else':
      return ELSE_TITLE;
    case 'continue':
      return 'Continue: free; the program goes back to the top of the loop around it, or to its first line';
    case 'break':
      return 'Break: free; the program leaves the loop around it and goes on after it';
    case 'breakpoint':
      return 'Breakpoint: free; the game pauses at the end of any day a program passes it';
    default:
      return null;
  }
}

export const DOT_TITLE: Record<Dot, string> = {
  green: 'Ran on the last day',
  gray: 'Skipped on the last day: the program passed over it',
  // Unparsed, or refused only for where it stands (a second else).
  red: 'Not valid here',
  amber: 'Valid, but not unlocked yet this run',
  failed: 'Failed on the last day',
  none: 'Not run on the last day',
  note: 'A note',
  blank: '',
};

/** A repeated line's pass: the one in progress at the pointer, else its last one, whole
 * (a line the pointer loops straight back to still shows its finished pass); only a
 * partial record at the pointer's start (one a save took mid-pass) shows hollow. */
function repeatOf(p: ProgramView, j: number, of: number): RepeatState {
  const rep: Repeat | null = p.repeats?.[j] ?? null;
  const atStart = p.running > 0 && p.entry === j && p.step === 0;
  if (!rep || (atStart && rep.done < of)) return { of, done: 0, failed: 0, bits: 0, skipped: 0, skips: 0, partial: 0, partials: 0 };
  return { of, done: Math.min(rep.done, of), failed: rep.failed, bits: rep.first_fails, skipped: rep.skipped ?? 0, skips: rep.first_skips ?? 0, partial: rep.partial ?? 0, partials: rep.first_partials ?? 0 };
}

/** Program variable `name`'s current value as a count: whole, at least 0 (unknown: 0). */
function varCount(v: View, name: string): number {
  const x = Number(v.variables.find((x) => x.name === name)?.current ?? 0);
  return Number.isFinite(x) ? Math.max(0, Math.floor(x)) : 0;
}

/** A line that never runs: a note, or a free line (with its `freeTitle`). */
export function noteStatus(title: string = DOT_TITLE.note): LineStatus {
  return { dot: 'note', note: null, title, fired: null, repeat: null };
}

/** A red (unparsed) or amber (locked) line, and why: the notes column says the engine's
 * reason as it is (a locked one says what it waits on: "requires a Microwave Receiver"), the
 * title adds it to the dot's; no reason, a bare title. */
export function flaggedStatus(dot: 'red' | 'amber', reason: string | null): LineStatus {
  const note = reason;
  return { dot, note, title: `${DOT_TITLE[dot]}${reason !== null ? `: ${reason}` : ''}`, fired: null, repeat: null };
}

/** Why a line with outcome `skipped` skipped, for the gutter and the line's hover: a `pick`
 * whose row isn't reached does nothing and moves on (293: gray, not trouble), as (405) a
 * `fund` line whose project isn't open yet; any other line's output would pass its cap. */
export function skipReason(e: Entry): string {
  if (e.op === 'act' && e.verb === 'pick') return "its row isn't reached yet";
  if (e.op === 'act' && e.verb === 'fund') return "its project isn't open yet";
  return 'its output would pass its cap';
}

/** Program line `j`'s status in the gutter: locked or unparsed as the view says, else
 * what it did on the last day (or over the redraw's days above 10x). */
export function entryStatus(v: View, s: Store, program: number, j: number): LineStatus {
  const p = v.programs[program];
  const e = p.entries[j];
  if (e.op === 'note') return noteStatus();
  const error = e.op === 'unparsed' ? (p.errors?.[j] ?? 'not valid here') : null;
  if (error !== null) return flaggedStatus('red', error);
  // Amber as the Text mode's parse says it (an `else` under a locked `if` too).
  const locked = p.locked?.[j] ?? null;
  if (locked !== null) return flaggedStatus('amber', locked);
  // An `else` line never runs (its `if` decides), nor a `continue`, `break` or `breakpoint`: free, like a note.
  const free = freeTitle(e);
  if (free !== null) return noteStatus(free);
  const span = daysPerWake(s.speed) > 1;
  const outcomes = span ? (s.lines?.lines[program] ?? []) : p.outcomes;
  const outcome = outcomes[j] ?? null;
  const dot: Dot = outcome ? DOT_OF[outcome] : 'none';
  const short = dot === 'failed' ? (p.shorts[j] ?? null) : null;
  const skipped = `skipped: ${skipReason(e)}`;
  const note = dot === 'failed' ? (short ? `failed: ${shortText(v, short, true)}` : 'failed') : outcome === 'skipped' ? skipped : null;
  // 438: an `else if` not checked (a branch above ran, or the chain wasn't reached) is free,
  // as an `else` is; checked, it shows as an `if` does.
  if (e.op === 'else_if' && outcome !== 'true' && outcome !== 'false') return noteStatus(ELSE_IF_TITLE);
  const fired = e.op === 'if' || e.op === 'else_if' || e.op === 'while' ? ifFired(program, j) : null;
  // A count a variable stands for is its value now, whole and at least 0, as the engine
  // resolves it each time the line runs (328, `variables::count`).
  const of = e.op !== 'command' ? 0 : e.var ? varCount(v, e.var) : e.count;
  const repeat = e.op === 'command' && of > 1 ? repeatOf(p, j, of) : null;
  // Done (293: a verb whose goal already holds) reads apart from ran in its title; a false
  // if or while took the day (gray, as the lines it skipped, but not skipped itself).
  const title = note ?? (outcome === 'done' ? DONE_TITLE : outcome === 'false' ? FALSE_TITLE : DOT_TITLE[dot]);
  return { dot, note, title, fired, repeat };
}

/** Most days drawn as dots; past it, a bar. */
const MAX_DOTS = 8;

/** One line's gutter: its status dot, or its days on a repeated line. */
export function GutterMark({ st, line }: { st: LineStatus | null; line: number }) {
  const r = st?.repeat;
  // A red or amber line shows its status, never its runs.
  if (r && st && st.dot !== 'red' && st.dot !== 'amber') {
    // Not run on the last day (jumped with its `if`, or not reached): the last pass, muted.
    // A gray with a note (skipped at its cap) was reached today: its pass is current.
    const stale = (st.dot === 'gray' && st.note === null) || st.dot === 'none' ? ' rep-stale' : '';
    const title = `${r.done}/${r.of} days${r.failed > 0 ? `, ${r.failed} failed` : ''}${r.partial > 0 ? `, ${r.partial} in part` : ''}${r.skipped > 0 ? `, ${r.skipped} skipped at the cap` : ''}${stale ? ' (an earlier pass)' : ''}`;
    if (r.of <= MAX_DOTS) {
      return (
        <span class={`rep-dots${stale}`} data-line={line} data-line-status={st.dot} data-repeat={`${r.done}/${r.of}`} data-repeat-failed={r.failed} data-repeat-skipped={r.skipped} {...tip(title)}>
          {Array.from({ length: r.of }, (_, k) => (
            <span key={k} class={`rep-dot ${k >= r.done ? 'rep-pending' : r.bits & (1 << k) ? 'rep-failed' : r.skips & (1 << k) ? 'rep-skipped' : r.partials & (1 << k) ? 'rep-partial' : 'rep-done'}`} />
          ))}
        </span>
      );
    }
    const failed = Math.min(r.failed, r.done);
    const skipped = Math.min(r.skipped, r.done - failed);
    const partial = Math.min(r.partial, r.done - failed - skipped);
    const ok = r.done - failed - skipped - partial;
    return (
      <span class={`rep-bar${stale}`} data-line={line} data-line-status={st.dot} data-repeat={`${r.done}/${r.of}`} data-repeat-failed={r.failed} data-repeat-skipped={r.skipped} {...tip(title)}>
        <span class="rep-bar-ok" style={{ width: `${(100 * ok) / r.of}%` }} />
        <span class="rep-bar-partial" style={{ width: `${(100 * partial) / r.of}%` }} />
        <span class="rep-bar-skipped" style={{ width: `${(100 * skipped) / r.of}%` }} />
        <span class="rep-bar-failed" style={{ width: `${(100 * failed) / r.of}%` }} />
      </span>
    );
  }
  return (
    <span
      class={`te-dot te-${st?.dot ?? 'blank'}`}
      data-line={line}
      data-line-status={st?.dot ?? 'blank'}
      data-fired={st?.fired ? `${st.fired.fired}/${st.fired.of}` : undefined}
      {...tip(st?.title)}
    />
  );
}

/** The Blocks mode's gutter cell for program line `j`. */
export function RunGutter({ s, program, j }: { s: Store; program: number; j: number }) {
  const st = entryStatus(s.view, s, program, j);
  return (
    <span class="block-gutter" aria-hidden="true">
      <GutterMark st={st} line={j} />
    </span>
  );
}
