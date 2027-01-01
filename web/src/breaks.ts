// (416) Breaks: the clock pauses at a `breakpoint` line and, with Settings' switch on, at a `load`
// line that failed or was held back by unsaved edits. Here: which lines have been broken on, the
// pause itself and its notice, and the row Programs frames. The days are `store.ts`'s (`runTicks`
// passes `breakWatch` to the engine and calls `breakAt` after); what this needs of it is `initBreaks`'s.

import type { Entry, View } from './engine';
import * as playlog from './playlog';
import { panelText } from './panelText.ts';
import type { Store } from './store';
import { linesKey } from './ui/programEdit';

/** What of the store a break uses. */
export interface BreakHooks {
  store(): Store;
  emit(): void;
  setNotice(text: string): void;
  setSpeed(speed: 0): void;
  /** The wake in progress owes no more days. */
  forgetTimeAway(): void;
  /** What holds the clock now (a modal, a summary) hands it back paused. */
  holdPaused(): void;
}

let h: BreakHooks;

export function initBreaks(hooks: BreakHooks): void {
  h = hooks;
}

/** The `load` lines broken on (`program:line`), each with the run and its tab's lines then:
 * it breaks again only once its tab's lines or the run differ (or a game loads). */
const broken = new Map<string, string>();
/** (441) The same for the `load` lines broken on because unsaved edits held them back, with the
 * tab those edits are in: once it has none (`forgetHeld`), the line may break again. */
const heldBroken = new Map<string, { was: string; tab: number }>();
let breaks = 0;

/** A game loaded or begun breaks afresh. */
export function forgetBroken(): void {
  broken.clear();
  heldBroken.clear();
}

/** A run and its tab `program`'s lines, as `broken` keeps them: the run number and falls,
 * then the lines' `linesKey` (blank lines aside). */
function brokenKey(run: number, ended: number, entries: Entry[] | undefined): string {
  return `${run}:${ended}|${linesKey(entries ?? [])}`;
}

/** What a state's JSON holds of the run and its tabs' lines. */
type ProgramsHead = { career: { run_number: number }; saga?: { ended?: number }; run: { programs: { entries: Entry[] }[] } };

/** `heldBy`: the tab whose unsaved edits held the load back (none: it failed). */
export function noteBroken(state: string, [program, line]: [number, number], heldBy?: number): void {
  const g = JSON.parse(state) as ProgramsHead;
  const was = brokenKey(g.career.run_number, g.saga?.ended ?? 0, g.run.programs[program]?.entries);
  if (heldBy === undefined) broken.set(`${program}:${line}`, was);
  else heldBroken.set(`${program}:${line}`, { was, tab: heldBy });
}

/** (441) Forgets the held back lines whose tab has no unsaved edits now. At every new view, an
 * action's too: edits saved and new ones made in one pause break again. */
export function forgetHeld(v: View): void {
  for (const [k, { tab }] of [...heldBroken]) {
    if (!v.programs[tab]?.unsaved) heldBroken.delete(k);
  }
}

/** `advance_run`'s watch: every `breakpoint` line, and with Settings' switch on the failed and the
 * held back `load` lines but those broken on that still stand as they were (a changed tab or
 * a new run forgets its line). */
export function breakWatch(): string {
  if (!h.store().breakOnLoad) return JSON.stringify({ loads: null, held: [] });
  return JSON.stringify({ loads: stillBroken(broken, (was) => was), held: stillBroken(heldBroken, (x) => x.was) });
}

/** The lines broken on that still stand, read off the view (the wake's start: a tab a `load`
 * changes mid-wake is caught at the next one), so no wake parses the whole state. */
function stillBroken<T>(lines: Map<string, T>, wasOf: (x: T) => string): [number, number][] {
  if (lines.size === 0) return [];
  const v = h.store().view;
  const still: [number, number][] = [];
  for (const [k, x] of [...lines]) {
    const [program, line] = k.split(':').map(Number);
    if (brokenKey(v.run, v.saga.ended, v.programs[program]?.entries) === wasOf(x)) still.push([program, line]);
    else lines.delete(k);
  }
  return still;
}

/** (638) A rename (620) is no edit to the lines that load what was renamed, but it does rewrite them: call
 * this just before one, and what it returns once it is taken. The lines broken on stay so, and a
 * standing break keeps its row framed. */
export function carryBreaks(): () => void {
  // Only those that stand now: one whose tab was edited since is forgotten, as at a wake's start.
  stillBroken(broken, (was) => was);
  stillBroken(heldBroken, (x) => x.was);
  const b = h.store().programBreak;
  const stands = b !== null && breakLine(h.store(), b.program) !== null;
  return () => {
    const v = h.store().view;
    const now = (k: string) => brokenKey(v.run, v.saga.ended, v.programs[Number(k.split(':')[0])]?.entries);
    for (const k of [...broken.keys()]) broken.set(k, now(k));
    for (const [k, x] of heldBroken) x.was = now(k);
    if (b !== null && stands && h.store().programBreak === b) b.entries = linesKey(v.programs[b.program]?.entries ?? []);
    h.emit();
  };
}

/** Breaks on line `line` of tab `program`: a `breakpoint` passed (`reason` null), or a `load`
 * line just failed, or (`heldBack`) was held back by unsaved edits (why). Pauses (as the space key does, but no player speed change: a Text
 * draft is not applied, and the hands-free marker never hears of it) and asks App to open
 * Programs on it, with the notice. A modal the day opened keeps the game paused when it
 * closes. `gone` (446): the tab was loaded over since, so no row is framed. */
export function breakAt([program, line]: [number, number], reason: string | null, heldBack = false, gone = false): void {
  // The wake in progress has run its days: none more are owed at the old speed.
  h.forgetTimeAway();
  h.setSpeed(0);
  h.holdPaused();
  const p = h.store().view.programs[program];
  const why = { reason: (reason ?? '').replace(/\.$/, '') };
  const notice = reason === null ? panelText('notice.paused_breakpoint') : heldBack ? panelText('notice.paused_load_skipped', why) : panelText('notice.paused_load_failed', why);
  h.store().programBreak = { id: ++breaks, program, line, reason, held: heldBack, entries: gone ? '' : linesKey(p?.entries ?? []), notice, opened: false };
  playlog.log('program_break', { program, line, reason, ...(heldBack ? { held: true } : {}) });
  h.setNotice(notice);
  h.emit();
}

/** (416) The break's line in tab `program` as the view now holds it: the row Programs frames,
 * or null (no break, another tab, playing on, or its lines changed since). */
export function breakLine(s: Store, program: number): { line: number; reason: string | null; held: boolean } | null {
  const b = s.programBreak;
  if (!b || b.program !== program || s.speed !== 0) return null;
  const p = s.view.programs[program];
  if (!p || linesKey(p.entries) !== b.entries) return null;
  return { line: b.line, reason: b.reason, held: b.held };
}

/** (441) Runs `f`, keeping a standing break's "Paused: …" notice over it: a break may move
 * Programs off a tab with a Text draft, whose lines are then applied by actions, and an
 * accepted action clears the notice line. What `f` itself says (a draft not saved) follows it. */
export function keepBreakNotice(f: () => void): void {
  const b = h.store().programBreak;
  if (b === null || h.store().notice !== b.notice) return f();
  // Taken down meanwhile, so a refusal in `f` never reads it as its own reason.
  h.store().notice = null;
  f();
  if (h.store().programBreak !== b) return;
  if (h.store().notice !== null) b.notice += ` ${h.store().notice}`;
  h.setNotice(b.notice);
}
