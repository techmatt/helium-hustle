// The Text editor's drafts (TextEditor.tsx), apart from its component: the ones open or kept, for the
// Library and the Variables panel, and what is read off one: its parse, whether it holds an edit, its
// block lines' colons, and its lines sent as the program.

import { engine, type Action, type Entry, type ParsedText } from '../engine';
import { act, carryBreaks, parseProgramText, renamedDraft, settleClock, store } from '../store';
import { panelText } from '../panelText';
import { blockHalfTyped, blockWord, insertedAt, isVarLine, matchOrigins, originsOf, withColons } from './programEdit';

/** Drafts a leave couldn't save (the engine or the clock refused: too many lines, the run
 * just ended), by program: the next open starts from it, so leaving never loses the text. Each
 * with its game (446: `gameEpoch`): a new career's programs never open on the old one's text. */
export const unsaved = new Map<number, { text: string; epoch: number }>();

/** (399) The open Text draft, for the Library beside it (Library.tsx). The Library's Save
 * (402: and Ctrl+S) saves the lines on screen, so an edited draft is applied first (`flush`:
 * null, or why it would not apply); its Load (620: asked twice over unsaved edits) replaces the tab, a
 * draft included, so the editor then shows the loaded lines (`follow`). (620) `rename`: a saved program or
 * talent setup is about to be renamed, `to` giving a text after it; what it returns is called once it is. */
export const drafts = new Map<
  number,
  { flush: () => string | null; follow: () => void; lines: () => number | null; rename: (to: (text: string) => string | null) => () => void }
>();

/** (620) Renames a saved program or talent setup, in the Text drafts too: the engine renames it in the
 * lines that load it, which it holds. No draft is an edit more or less for it. Whether it was taken. */
export function renameSaved(action: Action): boolean {
  settleClock();
  const to = (text: string) => renamedDraft(action, text);
  const kept = [...unsaved.values()].map((d) => ({ d, text: to(d.text) }));
  const open = [...drafts.values()].map((d) => d.rename(to));
  const carry = carryBreaks();
  if (!act(action)) return false;
  carry();
  for (const { d, text } of kept) if (text !== null) d.text = text;
  for (const then of open) then();
  return true;
}

/** Applies program `program`'s edited Text draft, if one is open: null when there is none
 * or it applied, else why not. */
export function flushDraft(program: number): string | null {
  return drafts.get(program)?.flush() ?? null;
}

/** (524) Applies every edited Text draft that is open, before the Variables panel edits the
 * programs' lines: null, or why one would not apply. */
export function flushDrafts(): string | null {
  for (const d of drafts.values()) {
    const why = d.flush();
    if (why !== null) return why;
  }
  return null;
}

/** After a Library Load into `program`: an open Text draft is dropped for the loaded lines. */
export function followProgram(program: number): void {
  unsaved.delete(program);
  const open = drafts.get(program);
  if (open) open.follow();
  // No editor open (Blocks): a draft a failed leave kept is gone with it, and so is its flag.
  else syncDraft(program, false);
}

/** The lines program `program`'s open Text draft would save, when it holds edits not
 * applied yet (a note alone saves none); null when it holds none. */
export function draftLines(program: number): number | null {
  return drafts.get(program)?.lines() ?? null;
}

/** The program's text as the engine writes it. */
export function textOf(entries: Entry[]): string {
  return engine.programText(entries);
}

/** What the draft was last synced to: the program's lines (JSON) and their text. */
export interface Base {
  entries: string;
  text: string;
}

/** The engine's parse of one draft text (or why it can't be taken). */
export interface Parse {
  text: string;
  result: ParsedText | null;
  error: string | null;
}

export function parse(text: string, program: number): Parse {
  try {
    return { text, result: parseProgramText(text, program), error: null };
  } catch (e) {
    return { text, result: null, error: String(e) };
  }
}

/** (524) The text's lines that bring variables: its `var` lines, and its `load`s of programs with their own. */
export function varLines(text: string): string[] {
  const lines = text.split('\n').map((l) => l.trim());
  return [...lines.filter(isVarLine), ...lines.filter((l) => /^load\s/i.test(l))];
}

/** (492) Whether Enter after `line` starts a block's body: it ends in the colon, or the engine reads
 * it, alone but for the draft's lines that bring variables (`vars`), as a line that opens one (an `else if` by its
 * condition). */
export function opensBlock(line: string, vars: string[], program: number): boolean {
  const text = line.trim();
  if (!blockWord(text)) return false;
  if (/(^else|:)$/i.test(text)) return true;
  const alone = [...vars, text.replace(/^else\s+(?=if\b)/i, '')];
  const status = parse(alone.join('\n'), program).result?.lines[vars.length]?.status;
  return status === 'ok' || status === 'amber';
}

/** (492) `text` with the colon of each of its lines `due` one that the engine reads as a block line. */
export function colons(text: string, program: number, due: (line: number) => boolean): string {
  let read: ParsedText | null | undefined;
  return withColons(text, (k) => {
    if (!due(k)) return false;
    read ??= parse(text, program).result;
    return !!read && read.lines[k]?.status !== 'red';
  });
}

/** Whether the draft holds work not in `base`: its text changed, and (once parsed) to
 * other lines. */
export function edited(draft: string, base: Base, parsed: Parse | null): boolean {
  if (draft === base.text) return false;
  if (parsed?.text === draft && parsed.result) {
    return JSON.stringify(parsed.result.entries) !== base.entries;
  }
  return true;
}

/** (398) Tells the engine whether the tab has a Text draft not applied yet, only when that
 * changes (`set_program_draft`): while it does, a program's `load` into the tab is held back
 * as for unsaved edits (docs/rulings/programs-tabs.md). */
export function syncDraft(program: number, draft: boolean): void {
  const p = store.view?.programs[program];
  if (p && p.draft !== draft && !store.summary) act({ type: 'set_program_draft', program, draft });
}

/** (443) One time the text's last lines went: `at`, the engine's clear it made (its place in the
 * tab's list; null: none, or not applied yet), and `text`, what the text area held of the
 * program's lines before. */
export interface Drop {
  at: number | null;
  text: string;
}

/** (443) The text holds no program line. */
export function lineless(text: string): boolean {
  return text.trim() === '';
}

/** (458) The draft the instruction panel made by putting one line into the unedited program, and
 * the text line it put in: of two equal lines, the new one is known. */
export interface Placed {
  text: string;
  line: number;
}

/** Why the paused auto-apply (391) leaves an edited draft for Apply. */
export type Hold =
  /** Typed while the game ran: only typing starts the timer. */
  | 'running'
  /** (458) A block line half typed over: the program would lose its place in it. */
  | 'block'
  /** (461) The number the caret is still at, until the caret leaves it. */
  | 'number';

/** What holds the parsed draft `r` back while paused, null when it applies.
 * `typingNumber`: the caret stands at a number half typed. */
export function autoApplyHold(r: ParsedText | null, base: Base, typingNumber: () => boolean): Hold | null {
  if (r && blockHalfTyped(JSON.parse(base.entries) as Entry[], r.entries)) return 'block';
  return typingNumber() ? 'number' : null;
}

/** Sends the draft's lines as the program, unless they are its lines already. The pointer
 * stays on its instruction (`edit_program`, 140): the lines kept are matched by their
 * instruction, counts aside. Returns the program's lines after, or the error. */
export function applyDraft(program: number, text: string, placed: Placed | null): { entries: Entry[] } | { error: string } {
  const r = parse(text, program);
  if (!r.result) return { error: r.error ?? panelText('editor.unreadable') };
  const now = store.view.programs[program]?.entries ?? [];
  const entries = r.result.entries;
  if (JSON.stringify(entries) !== JSON.stringify(now)) {
    const row = placed?.text === text ? (r.result.lines[placed.line]?.entry ?? null) : null;
    const from = row === null ? matchOrigins(now, entries) : originsOf(now, insertedAt(now, entries, row)).from;
    const sent =
      entries.length === 0
        ? act({ type: 'set_program', program, entries })
        : act({ type: 'edit_program', program, entries, from });
    if (!sent) {
      return { error: store.summary ? panelText('editor.run_ended') : (store.notice ?? panelText('editor.not_applied')) };
    }
  }
  return { entries: store.view.programs[program]?.entries ?? [] };
}
