// The Programs view's Text mode (Programs.tsx): one program as plain text (one statement a
// line, `if`, `else` and `while` bodies indented, two spaces a level, `#` notes), which is also its copy and paste import and
// export. The engine parses the text (`parse_program_text`) and writes it
// (`program_text`); this file never parses. The draft re-parses as it is typed, with each
// line's status in the gutter, and is saved (`set_program`) on Apply or on leaving
// (closing, Esc, a nav tile, another program's tab, the page closing), so a half-typed
// line never runs. (391) Paused, it applies itself once typing stops (`AUTO_APPLY_MS`; the
// button reads "Applied"); running, also on any game-speed change the player makes (a speed
// button or key, pause or resume; `onPlayerSpeed`), never on a program's `set speed`. (328) Header lines first (`RESERVE = 3000`) carry the program variables
// its lines name: Apply sets each one's initial value (`set_variable`) before the lines.
// (387) The text is drawn in colors by kind: a colored copy under the clear text area.
// (461) At the end of a line the copy also shows the engine's completion of the word being typed
// (`program_complete`) in gray: Tab types it, Esc hides it; it is never in the text.

import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'preact/hooks';
import { engine, type CodeToken, type Entry, type ParsedText, type ProgramView, type View } from '../engine';
import { slotLetter, thisTabText } from '../format';
import { act, breakLine, gameEpoch, keepBreakNotice, onPlayerSpeed, parseProgramText, programComplete, setNotice, store, type Store } from '../store';
import { DOT_TITLE, GutterMark, entryStatus, flaggedStatus, freeTitle, newLineStatus, noteStatus, type LineStatus } from './Gutter';
import { InstructionPanel } from './Instructions';
import { blockHalfTyped, numberHalfTyped, indentText, insertedAt, insertLine, matchOrigins, originsOf } from './programEdit';
import { ProgramTabs } from './ProgramTabs';
import { cardLockedLine, commandHelp, lineThing, thingHelp, tip } from './helpText';
import { helpPointAt } from './HelpCard';
import { lineCommand } from './common';
import { codeSpans } from './codeColors';
import { isUndoKey } from './saveKey';

/** Wait this long after the last keystroke before re-parsing. */
const PARSE_DEBOUNCE_MS = 80;
/** Re-parse an untouched draft at most this often as the game plays (what is unlocked
 * this run can change). */
const REPARSE_MS = 1000;
/** (391) Paused, a draft applies itself this long after the last keystroke. */
const AUTO_APPLY_MS = 300;

/** Drafts a leave couldn't save (the engine or the clock refused: too many lines, the run
 * just ended), by program: the next open starts from it, so leaving never loses the text. Each
 * with its game (446: `gameEpoch`): a new career's programs never open on the old one's text. */
const unsaved = new Map<number, { text: string; epoch: number }>();

/** (399) The open Text draft, for the Library beside it (Library.tsx). The Library's Save
 * (new and a row's, 402: and Ctrl+S) save the lines on screen, so an edited draft is applied first (`flush`:
 * null, or why it would not apply); its Load overwrites the tab without a block (395), a
 * draft included, so the editor then shows the loaded lines (`follow`). */
const drafts = new Map<number, { flush: () => string | null; follow: () => void; lines: () => number | null }>();

/** Applies program `program`'s edited Text draft, if one is open: null when there is none
 * or it applied, else why not. */
export function flushDraft(program: number): string | null {
  return drafts.get(program)?.flush() ?? null;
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
 * applied yet (a header or note alone saves none); null when it holds none. */
export function draftLines(program: number): number | null {
  return drafts.get(program)?.lines() ?? null;
}

/** The Programs view's Text mode on `program` (Programs.tsx); `bar` is drawn in its top bar
 * (the Text | Blocks toggle). */
export function TextEditor({ s, program, setProgram, bar, panel }: { s: Store; program: number; setProgram: (i: number) => void; bar: ComponentChildren; panel?: ComponentChildren }) {
  const n = s.view.programs.length;
  if (n === 0) return null;
  const p = Math.min(program, n - 1);
  // One draft per program: switching tabs unmounts it, which applies a changed draft.
  return <ProgramDraft key={p} s={s} program={p} setProgram={setProgram} bar={bar} panel={panel} />;
}

/** The program's text as the engine writes it, with its variables' header lines. */
function textOf(entries: Entry[]): string {
  return engine.programTextWith(entries, store.view.variables);
}

/** (328) The header lines' variables the player changed: each one's value differs from
 * the header in `baseText` (the text the draft started from) and from the table. A header
 * left as it was never overwrites a value the Variables panel changed since. */
function changedHeaders(r: ParsedText, baseText: string): [string, string][] {
  const was = new Map(parse(baseText).result?.variables ?? []);
  return r.variables.filter(([n, x]) => was.get(n) !== x && store.view.variables.find((t) => t.name === n)?.initial !== x);
}

/** (391) A changed header the auto-apply leaves for Apply: a variable not in the table that
 * no line of the draft names yet (the player may still be typing it, or the line using it). */
function headerWaiting(r: ParsedText, text: string, baseText: string): boolean {
  const lines = text.split('\n').filter((_, k) => r.lines[k]?.entry != null);
  const named = (n: string) => lines.some((l) => new RegExp(`\\b${n}\\b`).test(l));
  return changedHeaders(r, baseText).some(([n]) => !store.view.variables.some((t) => t.name === n) && !named(n));
}

/** (461) The caret of the focused text area when it stands at the end of a line with nothing
 * selected, else null. */
function lineEnd(a: HTMLTextAreaElement): number | null {
  const at = a.selectionStart;
  const end = at === a.value.length || a.value[at] === '\n';
  return document.activeElement === a && at === a.selectionEnd && end ? at : null;
}

/** What the draft was last synced to: the program's lines (JSON) and their text. */
interface Base {
  entries: string;
  text: string;
}

/** The engine's parse of one draft text (or why it can't be taken). */
interface Parse {
  text: string;
  result: ParsedText | null;
  error: string | null;
}

function parse(text: string): Parse {
  try {
    return { text, result: parseProgramText(text), error: null };
  } catch (e) {
    return { text, result: null, error: String(e) };
  }
}

/** Whether the draft holds work not in `base`: its text changed, and (once parsed) to
 * other lines. */
function edited(draft: string, base: Base, parsed: Parse | null): boolean {
  if (draft === base.text) return false;
  if (parsed?.text === draft && parsed.result) {
    return JSON.stringify(parsed.result.entries) !== base.entries || changedHeaders(parsed.result, base.text).length > 0;
  }
  return true;
}

/** (398) Tells the engine whether the tab has a Text draft not applied yet, only when that
 * changes (`set_program_draft`): while it does, a program's `load` into the tab is held back
 * as for unsaved edits (docs/rulings/programs-tabs.md). */
function syncDraft(program: number, draft: boolean): void {
  const p = store.view?.programs[program];
  if (p && p.draft !== draft && !store.summary) act({ type: 'set_program_draft', program, draft });
}

/** (443) One time the text's last lines went: `at`, the engine's clear it made (its place in the
 * tab's list; null: none, or not applied yet), and `text`, what the text area held of the
 * program's lines before. */
interface Drop {
  at: number | null;
  text: string;
}

/** (443) The text holds no program line: blank, or variables' header lines alone. */
function lineless(text: string): boolean {
  return text.split('\n').every((l) => l.trim() === '' || /^\s*[A-Z][A-Z0-9_]+\s*=/.test(l));
}

/** (458) The draft the instruction panel made by putting one line into the unedited program, and
 * the text line it put in: of two equal lines, the new one is known. */
interface Placed {
  text: string;
  line: number;
}

/** Why the paused auto-apply (391) leaves an edited draft for Apply. */
type Hold =
  /** Typed while the game ran: only typing starts the timer. */
  | 'running'
  /** A new variable's header no line names yet: it would set a half-typed name. */
  | 'header'
  /** (458) A block line half typed over: the program would lose its place in it. */
  | 'block'
  /** (461) The number the caret is still at, until the caret leaves it. */
  | 'number';

/** What holds the parsed draft `r` (its text `text`) back while paused, null when it applies.
 * `typingNumber`: the caret stands at a number half typed. */
function autoApplyHold(r: ParsedText | null, text: string, base: Base, typingNumber: () => boolean): Hold | null {
  if (r && headerWaiting(r, text, base.text)) return 'header';
  if (r && blockHalfTyped(JSON.parse(base.entries) as Entry[], r.entries)) return 'block';
  return typingNumber() ? 'number' : null;
}

/** Sends the draft's lines as the program, unless they are its lines already. The pointer
 * stays on its instruction (`edit_program`, 140): the lines kept are matched by their
 * instruction, counts aside. Returns the program's lines after, or the error. */
function applyDraft(program: number, text: string, baseText: string, placed: Placed | null): { entries: Entry[] } | { error: string } {
  const r = parse(text);
  if (!r.result) return { error: r.error ?? 'the text could not be read' };
  // 329: a red header line (a name a variable can't take, a full table) stops Apply before
  // any header is set, so a refusal never leaves the table half changed.
  const badHead = r.result.lines.find((l) => l.status === 'red' && l.entry === null);
  if (badHead) return { error: badHead.reason ?? 'a header line is red' };
  // 328: the header lines' variables first, so the lines naming them read.
  for (const [name, value] of changedHeaders(r.result, baseText)) {
    if (!act({ type: 'set_variable', name, value })) return { error: store.notice ?? `${name} not set` };
  }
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
      return { error: store.summary ? 'the run ended' : (store.notice ?? 'not applied') };
    }
  }
  return { entries: store.view.programs[program]?.entries ?? [] };
}

function ProgramDraft({ s, program, setProgram, bar, panel }: { s: Store; program: number; setProgram: (i: number) => void; bar: ComponentChildren; panel?: ComponentChildren }) {
  const v = s.view;
  const p = v.programs[program];
  const currentJson = JSON.stringify(p.entries);
  const [base, setBase] = useState<Base>(() => ({ entries: currentJson, text: textOf(p.entries) }));
  // The draft lives here, not in the store: the game redraws every day, the text and caret stay.
  const [draft, setDraft] = useState(() => {
    const kept = unsaved.get(program);
    unsaved.delete(program);
    return kept?.epoch === gameEpoch ? kept.text : base.text;
  });
  const [parsed, setParsed] = useState<Parse | null>(null);
  const [applyError, setApplyError] = useState<string | null>(null);
  const area = useRef<HTMLTextAreaElement>(null);
  const gutter = useRef<HTMLDivElement>(null);
  const notes = useRef<HTMLDivElement>(null);
  const colors = useRef<HTMLPreElement>(null);
  const lastParse = useRef(0);
  // The caret's text line (the instruction panel inserts below it), and where an insert
  // puts the caret once the new draft is drawn.
  // Until the text area is clicked: the last line, so the panel appends.
  const [cursor, setCursor] = useState(() => draft.split('\n').length - 1);
  const caretAfter = useRef<number | null>(null);
  // 461: where the caret stands when it is at a line's end with nothing selected, else null
  // (no completion shows); `noGhost`: Esc hid the completion until the next key.
  const [caret, setCaret] = useState<number | null>(null);
  const [noGhost, setNoGhost] = useState(false);
  const placed = useRef<Placed | null>(null);
  // The latest of each, for the unmount and page-close handlers.
  const latest = useRef({ draft, base, parsed });
  latest.current = { draft, base, parsed };
  // 443: the times the text's last lines went that the browser's undo can still reverse,
  // oldest first (`drops`), and those its undo made, which its redo reverses (`redrops`);
  // `drop`: the latest of either. `noteDrop` puts the engine's lines back with the text.
  const drops = useRef<Drop[]>([]);
  const redrops = useRef<Drop[]>([]);
  const drop = useRef<Drop | null>(null);
  // The text as last seen, for what an input changed.
  const seen = useRef(draft);
  seen.current = draft;
  // 443: a clear the browser's undo knows nothing of (made in Blocks, or before this text area
  // opened or its text was rewritten): Ctrl+Z on the empty text puts it back.
  const elsewhere = useRef<number | null>(p.undo_clear);
  // The page rewrites the text: the browser's undo history of it is gone.
  const rewrite = (text: string) => {
    drops.current = [];
    redrops.current = [];
    drop.current = null;
    elsewhere.current = store.view.programs[program]?.undo_clear ?? null;
    setDraft(text);
  };
  // 446: a new run is not the one those clears were made in: an undo past its start brings
  // text back as an edit, never a clear of the old run's.
  const era = `${v.run}:${v.saga.ended}`;
  const eraSeen = useRef(era);
  useEffect(() => {
    if (eraSeen.current === era) return;
    eraSeen.current = era;
    drops.current = [];
    redrops.current = [];
    drop.current = null;
    elsewhere.current = store.view.programs[program]?.undo_clear ?? null;
  }, [era]);

  const reparse = (text: string) => {
    lastParse.current = performance.now();
    setParsed(parse(text));
  };

  // Parse on input, debounced (the first parse at once).
  useEffect(() => {
    if (parsed === null) {
      reparse(draft);
      return;
    }
    const t = window.setTimeout(() => reparse(draft), PARSE_DEBOUNCE_MS);
    return () => window.clearTimeout(t);
  }, [draft]);

  // As the game plays, re-parse now and then: a line may unlock (or lock, a new run).
  useEffect(() => {
    if (performance.now() - lastParse.current > REPARSE_MS) reparse(latest.current.draft);
  }, [s.version]);

  // The program changed from outside (a load_program line, a loaded save, 328: a variable's
  // initial value in the panel): an untouched draft follows it; an edited one is kept, and
  // Apply replaces the program with it.
  // 381: only a real change resyncs: an Apply leaves the entries as the base already holds
  // them, and the player's own text (`ELSE`, a spacing) stays until the view reopens.
  const tableJson = JSON.stringify(v.variables.map((x) => [x.name, x.initial]));
  const syncedTable = useRef(tableJson);
  useEffect(() => {
    const tableMoved = tableJson !== syncedTable.current;
    syncedTable.current = tableJson;
    if (currentJson === base.entries && !tableMoved) return;
    if (edited(draft, base, parsed)) return;
    const text = textOf(p.entries);
    setBase({ entries: currentJson, text });
    if (text !== draft) rewrite(text);
  }, [currentJson, tableJson]);

  // Leaving saves: closing the view (✕, Esc, a nav tile), another program's tab, or the
  // page closing.
  useEffect(() => {
    const leave = () => {
      const l = latest.current;
      if (edited(l.draft, l.base, l.parsed)) {
        const r = applyDraft(program, l.draft, l.base.text, placed.current);
        // Shown in the notice line once the view is gone.
        if ('error' in r) {
          unsaved.set(program, { text: l.draft, epoch: gameEpoch });
          // 398: the kept text is still a draft the engine must count. 399: told before the
          // notice, since an accepted action clears the notice line.
          syncDraft(program, true);
          setNotice(`Programs: Program ${slotLetter(program)} not saved (${r.error}); the text is kept there.`);
          return;
        }
        latest.current.base = { entries: JSON.stringify(r.entries), text: l.draft };
      }
      syncDraft(program, false);
    };
    window.addEventListener('pagehide', leave);
    return () => {
      window.removeEventListener('pagehide', leave);
      keepBreakNotice(leave);
    };
  }, []);

  // Reads the latest draft: the auto-apply timer and the speed hook call it after a redraw.
  // `auto` (391, the paused timer): the typed text stays whenever the engine holds its lines,
  // its header lines as typed, so a pause in typing never rewrites the text under the caret.
  const apply = (auto = false): string | null => {
    const { draft, base, parsed } = latest.current;
    const before = store.view.programs[program]?.entries ?? [];
    const r = applyDraft(program, draft, base.text, placed.current);
    if ('error' in r) {
      setApplyError(r.error);
      return r.error;
    }
    setApplyError(null);
    if (drop.current && drop.current.at === null && before.length > 0 && r.entries.length === 0) {
      drop.current.at = store.view.programs[program]?.undo_clear ?? null;
      drop.current.text = base.text;
    }
    const json = JSON.stringify(r.entries);
    // The engine may hold the lines a little differently (an indent it dropped): show its text then.
    // So may its header lines (381: a value the Variables panel changed since the draft's).
    const engineText = textOf(r.entries);
    const same =
      parsed?.text === draft &&
      parsed.result &&
      JSON.stringify(parsed.result.entries) === json &&
      (auto || JSON.stringify(parsed.result.variables) === JSON.stringify(parse(engineText).result?.variables ?? []));
    const text = same ? draft : engineText;
    const next = { entries: json, text };
    latest.current.base = next;
    setBase(next);
    if (text !== draft) rewrite(text);
    return null;
  };
  const applyRef = useRef(apply);
  applyRef.current = apply;

  // 443: puts clear `at` back in the engine at once, running or paused, its source with it.
  // `undone`: the text the browser's undo brought back, and the program's own before the
  // clear (`was`): where they differ it was never applied, and stays a draft over the lines;
  // null: the lines' own text.
  const putBack = (at: number, undone: { text: string; was: string } | null) => {
    const now = store.view.programs[program]?.entries ?? [];
    if (now.length > 0) {
      // Typed since, applied, and undone just now: the program is still those lines.
      if (JSON.stringify(now) !== latest.current.base.entries) return;
      if (!act({ type: 'set_program', program, entries: [] })) return;
      // A redo's own emptying, not applied before the next one: this was its clear.
      const last = drops.current.at(-1);
      if (last && last.at === null) {
        last.at = store.view.programs[program]?.undo_clear ?? null;
        last.text = latest.current.base.text;
      }
      latest.current.base = { entries: '[]', text: '' };
      setBase(latest.current.base);
    }
    // A redo past a clear an undo took off the list: the text is a plain edit.
    if (at > (store.view.programs[program]?.undo_clear ?? -1)) return;
    if (!act({ type: 'undo_clear', program, at })) return;
    const entries = store.view.programs[program]?.entries ?? [];
    const own = textOf(entries);
    // The program's own text comes back as it was typed, unless a variable its header lines
    // give was changed since (328: an untouched header never sets it back).
    const heads = (t: string) => JSON.stringify(parse(t).result?.variables ?? []);
    const draft = !undone || (undone.text === undone.was && heads(undone.text) !== heads(own)) ? own : undone.text;
    // 446: `was` is the program's text only where it reads as the lines put back; text over
    // other lines stays a draft, applied as any edit.
    const json = JSON.stringify(entries);
    const isOwn = undone !== null && JSON.stringify(parse(undone.was).result?.entries) === json;
    const next = { entries: json, text: draft !== own && isOwn ? undone.was : own };
    latest.current = { draft, base: next, parsed: parse(draft) };
    setBase(next);
    setParsed(latest.current.parsed);
    setApplyError(null);
    if (draft === undone?.text) setDraft(draft);
    else rewrite(draft);
  };

  // 443: the text's last lines gone, or back.
  const noteDrop = (text: string, kind: string) => {
    const was = seen.current;
    seen.current = text;
    const [undo, redo] = [kind === 'historyUndo', kind === 'historyRedo'];
    if (!undo && !redo) redrops.current = [];
    if (lineless(text) === lineless(was)) return;
    if (lineless(text)) {
      drop.current = { at: null, text: was };
      (undo ? redrops : drops).current.push(drop.current);
    } else if (undo || redo) {
      const back = (undo ? drops : redrops).current.pop();
      drop.current = null;
      if (back && back.at !== null) putBack(back.at, { text, was: back.text });
    }
  };

  // 443: Clear, the game running or paused. Deleted as the player would, so the browser's
  // undo brings the text back (`delete` fires the input event), then applied.
  const clear = () => {
    const a = area.current;
    a?.focus();
    if (a && a.value !== '') {
      a.select();
      if (!document.execCommand('delete')) {
        noteDrop('', '');
        setDraft('');
      }
    }
    latest.current = { ...latest.current, draft: '', parsed: parse('') };
    if (applyRef.current() === null) syncDraft(program, false);
  };

  // 443: Ctrl+Z on an emptied tab. A clear the browser has no undo for is put back here; one
  // it has is undone though the text area lost the focus (a click on Clear or a tab), but
  // never from another typing field or under a page over the view.
  const putBackRef = useRef(putBack);
  putBackRef.current = putBack;
  useEffect(() => {
    const onKey = (ev: KeyboardEvent) => {
      const a = area.current;
      if (!a || !isUndoKey(ev) || a.value !== '' || store.summary || store.fall || store.storyPages.length > 0) return;
      const t = ev.target as HTMLElement | null;
      if (t !== a && t?.closest?.('input, textarea, select')) return;
      if (drops.current.length === 0) {
        const at = elsewhere.current;
        if (at === null) return;
        ev.preventDefault();
        a.focus();
        putBackRef.current(at, null);
      } else if (t !== a) {
        ev.preventDefault();
        a.focus();
        document.execCommand('undo');
      }
    };
    document.addEventListener('keydown', onKey);
    return () => document.removeEventListener('keydown', onKey);
  }, []);

  // 399: the Library's hooks (`drafts`, above).
  useEffect(() => {
    drafts.set(program, {
      // Read during the Library's render: a parse of its own, the editor's left as it is.
      lines: () => {
        const l = latest.current;
        const now = l.parsed?.text === l.draft ? l.parsed : parse(l.draft);
        return edited(l.draft, l.base, now) ? (now.result?.entries.length ?? 0) : null;
      },
      // A click: the parse brought up to date first, so the text is kept as typed.
      flush: () => {
        const l = latest.current;
        if (l.parsed?.text !== l.draft) l.parsed = parse(l.draft);
        return edited(l.draft, l.base, l.parsed) ? applyRef.current() : null;
      },
      follow: () => {
        const entries = store.view.programs[program]?.entries ?? [];
        const text = textOf(entries);
        const next = { entries: JSON.stringify(entries), text };
        latest.current = { draft: text, base: next, parsed: parse(text) };
        setBase(next);
        rewrite(text);
        setApplyError(null);
        syncDraft(program, false);
      },
    });
    return () => {
      drafts.delete(program);
    };
  }, []);

  // 391: paused, typing applies itself once it stops; a program's own pause does not
  // apply a draft typed while running (only typing starts the timer). `held`: why the timer
  // won't take the draft's edit (`Hold`), so Apply is offered even while paused.
  const paused = s.speed === 0;
  const pausedNow = useRef(paused);
  pausedNow.current = paused;
  const [held, setHeld] = useState<Hold | null>(null);
  // 461: held on a number, `nudge` starts the timer again once the caret has left it
  // (`noteCursor`, a blur).
  const [nudge, setNudge] = useState(0);
  const typingNumber = () => {
    const a = area.current;
    return !!a && document.activeElement === a && numberHalfTyped(a.value, a.selectionStart, latest.current.base.text);
  };
  useEffect(() => {
    setHeld(!pausedNow.current && draft !== latest.current.base.text ? 'running' : null);
    if (!pausedNow.current) return;
    const fire = () => {
      const l = latest.current;
      if (!pausedNow.current || !edited(l.draft, l.base, l.parsed)) return;
      // Wait for the draft's own parse, so the text is kept as typed.
      if (l.parsed?.text !== l.draft) {
        t = window.setTimeout(fire, PARSE_DEBOUNCE_MS);
        return;
      }
      const hold = autoApplyHold(l.parsed.result, l.draft, l.base, typingNumber);
      if (hold) setHeld(hold);
      else applyRef.current(true);
    };
    let t = window.setTimeout(fire, AUTO_APPLY_MS);
    return () => window.clearTimeout(t);
  }, [draft, nudge]);

  // 391: any game-speed change the player makes applies the draft first (its parse brought
  // up to date: a click just after a keystroke keeps the text as typed).
  useEffect(
    () =>
      onPlayerSpeed(() => {
        const l = latest.current;
        if (l.parsed?.text !== l.draft) l.parsed = parse(l.draft);
        if (edited(l.draft, l.base, l.parsed)) applyRef.current();
        // 398: still unapplied (it failed): the engine hears of it before the clock moves.
        const c = latest.current;
        if (edited(c.draft, c.base, c.parsed)) syncDraft(program, true);
      }),
    [],
  );

  const noteCursor = () => {
    const a = area.current;
    if (!a) return;
    setCursor(a.value.slice(0, a.selectionStart).split('\n').length - 1);
    setCaret(lineEnd(a));
    if (held === 'number' && !typingNumber()) setNudge((n) => n + 1);
  };

  // 461: the completion after the caret. Asked for as each letter is typed (never debounced:
  // Tab takes what shows), in the text as the area holds it.
  const ghost = useMemo(() => {
    if (caret === null || noGhost) return null;
    try {
      const line = draft.slice(0, caret).split('\n').length - 1;
      const c = programComplete(draft, line);
      return c && { ...c, line };
    } catch {
      return null;
    }
  }, [draft, caret, noGhost]);
  // Typed in as any edit, so the browser's undo takes it back in one step.
  const takeGhost = (a: HTMLTextAreaElement): boolean => {
    if (!ghost || a.value !== draft || lineEnd(a) !== caret) return false;
    const at = a.selectionStart;
    a.setSelectionRange(at - ghost.back, at);
    if (!document.execCommand('insertText', false, ghost.insert)) {
      a.setRangeText(ghost.insert, at - ghost.back, at, 'end');
      setDraft(a.value);
    }
    noteCursor();
    return true;
  };

  // An instruction from the panel: a new line below the caret's line with its indent (in
  // the body under an `if` or `else` line; a block line at that indent too, with an empty
  // body line under it; an `else` at its `if`'s), or on the caret's line when that is empty; the caret
  // moves to the new line (the body line for a block).
  const insert = (line: string) => {
    const a = area.current;
    const was = a ? a.value : draft;
    const { lines, last } = insertLine(was.split('\n'), cursor, line);
    caretAfter.current = lines.slice(0, last + 1).join('\n').length;
    setApplyError(null);
    // 443: put in as typing would, so the browser's undo reaches past it.
    const text = lines.join('\n');
    placed.current = was === latest.current.base.text ? { text, line: last } : null;
    a?.focus();
    a?.select();
    if (!a || !document.execCommand('insertText', false, text)) rewrite(text);
    setCursor(last);
  };
  useLayoutEffect(() => {
    const a = area.current;
    const c = caretAfter.current;
    if (!a || c === null) return;
    caretAfter.current = null;
    // The caret first: focusing notes the caret's line.
    a.setSelectionRange(c, c);
    a.focus();
  }, [draft]);

  // 416: a break's line scrolled to the middle of the text area, once per break.
  const brkShown = useRef(0);
  useEffect(() => {
    const a = area.current;
    const id = s.programBreak?.id ?? 0;
    if (!a || brkText < 0 || brkShown.current === id) return;
    brkShown.current = id;
    const lh = parseFloat(getComputedStyle(a).lineHeight) || 20;
    a.scrollTop = Math.max(0, (brkText + 0.5) * lh - a.clientHeight / 2);
    sync();
  });

  // The gutter and notes scroll with the text area.
  const sync = () => {
    const a = area.current;
    if (!a) return;
    if (gutter.current) gutter.current.scrollTop = a.scrollTop;
    if (notes.current) notes.current.scrollTop = a.scrollTop;
    if (colors.current) {
      colors.current.scrollTop = a.scrollTop;
      colors.current.scrollLeft = a.scrollLeft;
    }
  };
  useLayoutEffect(sync);

  const dirty = edited(draft, base, parsed);
  const textLines = draft.split('\n');
  const result = parsed?.result ?? null;
  const statuses = result ? lineStatuses(v, s, program, p, result, textLines.length) : [];
  // 416: paused on a break of this tab (a `breakpoint` line, a failed `load`), the draft
  // untouched: its text line is framed as the current line, a load's reason in the notes
  // column.
  const brk = breakLine(s, program);
  const brkText = brk && result && !dirty ? result.lines.findIndex((l) => l?.entry === brk.line) : -1;
  const red = result?.lines.filter((l) => l.status === 'red').length ?? 0;
  const amber = result?.lines.filter((l) => l.status === 'amber').length ?? 0;
  const outside = currentJson !== base.entries && dirty;
  // 391: paused, the button only reads "Applied" (an auto-apply that failed offers it again).
  const autoApplied = paused && !applyError && !outside && !(dirty && held !== null);
  // 398: a draft the clock can play past unapplied (typed while running, a failed or held-back
  // auto-apply) is told to the engine, so a program's `load` never replaces the tab under it.
  // Paused typing that applies itself in ~300 ms isn't told (it never meets a tick).
  const holdsDraft = dirty && (!paused || applyError !== null || held !== null);
  // 399: read off a parse of the text as it is: before the debounced parse catches up, any
  // keystroke reads as an edit, so a space typed while running set the flag and cleared it
  // again (two recorded actions and saves a keystroke).
  useEffect(() => {
    const l = latest.current;
    syncDraft(program, holdsDraft && edited(l.draft, l.base, l.parsed?.text === l.draft ? l.parsed : parse(l.draft)));
  }, [holdsDraft, s.version]);
  // 387: the colors, cut from the draft as typed (the engine's words, by look); a line the
  // last parse left red stays plain.
  const tokens = useMemo(() => {
    try {
      return engine.programTokens(draft);
    } catch {
      return [];
    }
  }, [draft]);

  return (
    <div class="text-editor" data-testid="text-editor" data-program={program}>
      <div class="te-bar">
        {bar}
        <ProgramTabs programs={v.programs} at={program} testid="text-editor-tab-" title="Switch program (saves this one first)" pick={setProgram} drafted={draft !== ''} clear={clear} />
        <button
          type="button"
          class="te-apply"
          data-testid="text-editor-apply"
          disabled={autoApplied || !dirty}
          {...tip(
            autoApplied
              ? 'Paused: edits apply as you type'
              : dirty
                ? 'Save the text as this program (leaving the view or changing the game speed saves too)'
                : 'Nothing changed',
          )}
          onClick={() => apply()}
        >
          {autoApplied ? 'Applied' : 'Apply'}
        </button>
      </div>
      <p class="te-status" data-testid="text-editor-status">
        {applyError ? (
          <span class="neg">Not applied: {applyError}</span>
        ) : parsed?.error ? (
          <span class="neg">{parsed.error}</span>
        ) : (
          <>
            {red > 0 && <span class="neg">{red} {red === 1 ? 'line' : 'lines'} unparsed</span>}
            {red > 0 && amber > 0 && ', '}
            {amber > 0 && <span class="te-amber-text">{amber} locked this run</span>}
            {(red > 0 || amber > 0) && ' · '}
            <span class="muted">
              {outside
                ? 'The program changed outside the editor: Apply replaces it with this text.'
                : dirty
                  ? autoApplied
                    ? 'Applying when you stop typing.'
                    : 'Unsaved: Apply, change the game speed, or leave the view, to save.'
                  : 'Saved.'}
            </span>
          </>
        )}
      </p>
      <div class="te-main">
      <div class="te-editor">
        <div class="te-gutter" ref={gutter} aria-hidden="true">
          <div class="te-col">
            {textLines.map((_, k) => {
              const st = statuses[k];
              return (
                <div key={k} class={`te-row${k === brkText ? ' te-break' : ''}`}>
                  <GutterMark st={st ?? null} line={k} />
                </div>
              );
            })}
          </div>
        </div>
        <div class="te-code">
        {/* 387: the colored copy of the text under the text area, whose own text is clear. */}
        <pre class="te-colors" ref={colors} aria-hidden="true" data-testid="text-editor-colors">
          {textLines.map((line, k) => (
            <div key={k} class={`te-cline${k === brkText ? ' te-break' : ''}`} data-red={result?.lines[k]?.status === 'red' ? '' : undefined} data-load-break={k === brkText ? '' : undefined}>
              {result?.lines[k]?.status === 'red' ? line : codeSpans(line, tokens[k], nameCard(v, parsed?.text === draft ? result : null, k, tokens[k], line, program))}
              {ghost?.line === k && (
                <span class="te-ghost" data-testid="text-editor-ghost">
                  {ghost.show}
                </span>
              )}
              {line === '' ? ' ' : null}
            </div>
          ))}
        </pre>
        <textarea
          ref={area}
          class="te-area"
          data-testid="text-editor-area"
          aria-label={`Program ${slotLetter(program)} as text`}
          wrap="off"
          spellcheck={false}
          autocomplete="off"
          value={draft}
          onInput={(ev) => {
            setApplyError(null);
            setDraft(ev.currentTarget.value);
            noteDrop(ev.currentTarget.value, (ev as InputEvent).inputType ?? '');
            noteCursor();
          }}
          onKeyUp={noteCursor}
          // 401: the text area takes the pointer, so a name token's card (drawn under it in
          // the colored layer) opens from where the pointer is.
          onMouseMove={(ev) => helpPointAt(cardUnder(colors.current, ev.clientX, ev.clientY))}
          onMouseUp={noteCursor}
          onSelect={noteCursor}
          onFocus={noteCursor}
          onBlur={() => {
            setCaret(null);
            // 461: the player has left the number.
            if (held === 'number') setNudge((n) => n + 1);
          }}
          onScroll={sync}
          onKeyDown={(ev) => {
            // 461: Esc hides the completion (the view stays open) until the next key.
            if (ev.key === 'Escape' && ghost && !ev.ctrlKey && !ev.altKey && !ev.metaKey) {
              ev.preventDefault();
              ev.stopPropagation();
              setNoGhost(true);
              return;
            }
            if (noGhost && !['Shift', 'Control', 'Alt', 'Meta'].includes(ev.key)) setNoGhost(false);
            // Tab indents (two spaces) rather than leaving the field; Esc still closes the view.
            // 390: over selected lines, Tab indents each and Shift+Tab un-indents them (the
            // caret's line too), as in a code editor.
            if (ev.key !== 'Tab' || ev.ctrlKey || ev.altKey || ev.metaKey) return;
            const a = ev.currentTarget;
            // 461: Tab takes the completion that shows; with none it indents.
            if (!ev.shiftKey && takeGhost(a)) {
              ev.preventDefault();
              return;
            }
            const r = indentText(a.value, a.selectionStart, a.selectionEnd, ev.shiftKey);
            ev.preventDefault();
            if (r) {
              a.setSelectionRange(r.from, r.to);
              // insertText (delete for an emptied span) keeps the browser's undo; it fires
              // the input event itself.
              const done = r.insert === '' ? document.execCommand('delete') : document.execCommand('insertText', false, r.insert);
              if (!done) {
                a.setRangeText(r.insert, r.from, r.to, 'end');
                setDraft(a.value);
              }
              a.setSelectionRange(r.start, r.end);
              noteCursor();
            } else if (!ev.shiftKey && !document.execCommand('insertText', false, '  ')) {
              // No lines selected: Tab types two spaces. Shift+Tab with nothing to un-indent
              // does nothing (it stays in the field).
              a.setRangeText('  ', a.selectionStart, a.selectionEnd, 'end');
              setDraft(a.value);
            }
          }}
        />
        </div>
        <div class="te-notes" ref={notes}>
          <div class="te-col">
            {textLines.map((_, k) => {
              const st = statuses[k];
              // A command line's note row is the command's card (344: its note, then its flows,
              // each run and for its repeat count, as the Commands panel draws them).
              const at = result?.lines[k]?.entry;
              const e = at != null ? result?.entries[at] : undefined;
              const c = e?.op === 'command' ? lineCommand(v, e) : undefined;
              // 468: a line that runs says its last result this pass, as its Blocks row does.
              const said = st?.pass ?? st?.note;
              const hover = e?.op === 'command' && c ? commandHelp(c.id, e.count, said) : tip(said);
              // 466: a warning on a line that runs takes the note's place, its hover both.
              const warning = lineWarning(result, k);
              if (warning !== null && k !== brkText) {
                return (
                  <div key={k} class="te-row te-note te-note-warns" data-line-warning {...tip(said ? `${warning} ${said}` : warning)}>
                    ⚠ {warning}
                  </div>
                );
              }
              if (k === brkText && brk?.reason) {
                return (
                  <div key={k} class={`te-row te-note te-note-${brk.held ? 'held' : 'failed'} te-break`} data-testid="load-break-why" {...tip(`Load ${brk.held ? 'skipped' : 'failed'}: ${brk.reason}`)}>
                    {brk.reason}
                  </div>
                );
              }
              return (
                <div key={k} class={`te-row te-note te-note-${st?.dot ?? 'blank'}`} {...hover}>
                  {st?.note}
                  {st?.fired && (
                    <span class="te-fired" data-fired={`${st.fired.fired}/${st.fired.of}`}>
                      {st.note ? ' · ' : ''}fired {st.fired.fired}/{st.fired.of}
                    </span>
                  )}
                </div>
              );
            })}
          </div>
        </div>
      </div>
      {/* 352: the right column, Variables and Library above All instructions. The debounced
          parse's text: the engine isn't asked on every keystroke. */}
      <div class="te-side">
        {panel}
        <InstructionPanel s={s} text={parsed?.text ?? draft} cursor={cursor} insert={insert} />
      </div>
      </div>
    </div>
  );
}

/** (401) Text line `k`'s name token and its card: a command line's command (its first `verb`
 * token), a Build, Research or Fund line's building, item or project (its first `thing`), as
 * the Blocks row's; an amber line's reason (the view's `locked`) adds "Locked: …". 424: a
 * Pick line's part, and a Focus line's tracks: each track token opens the one card of all
 * the tracks the line names (neither while the view has no Earth Tech). 442: a tab's `this`
 * (`line`, the line's text, in tab `program`): the sentence saying which tab it means. */
function nameCard(v: View, r: ParsedText | null, k: number, tokens: CodeToken[] | undefined, line: string, program: number): { at: number[]; attrs: Record<string, string> } | null {
  const l = r?.lines[k];
  const e = l && l.entry !== null ? r?.entries[l.entry] : undefined;
  if (!e || !tokens) return null;
  const locked = cardLockedLine(e, l?.status === 'amber' ? l.reason || null : null, l?.requires || null);
  const find = (kind: CodeToken['kind']) => tokens.findIndex((t) => t.kind === kind);
  let at: number[] = [];
  let attrs: Record<string, string> = {};
  const thisText = thisTabText(e, program);
  if (thisText !== null) {
    at = tokens.flatMap((t, i) => (t.kind === 'thing' && line.slice(t.from, t.to).toLowerCase() === 'this' ? [i] : []));
    attrs = tip(thisText) as Record<string, string>;
  } else if (e.op === 'command') {
    const c = lineCommand(v, e);
    if (!c) return null;
    at = [find('verb')];
    attrs = commandHelp(c.id, e.count, null, locked) as Record<string, string>;
  } else {
    const thing = lineThing(e, !!v.earth_tech);
    if (!thing) return null;
    // The thing after the line's verb (a `fund` line's project, not a later word).
    const verb = find('verb');
    const things = tokens.flatMap((t, i) => (i > verb && t.kind === 'thing' ? [i] : []));
    at = thing.kind === 'track' ? things : things.slice(0, 1);
    attrs = thingHelp(thing.kind, thing.id, null, locked) as Record<string, string>;
  }
  at = at.filter((i) => i >= 0);
  return at.length === 0 ? null : { at, attrs: { ...attrs, 'data-name-token': '' } };
}

/** (401) The name token with a card under the point (x, y) in the colored layer, if any. */
function cardUnder(layer: HTMLElement | null, x: number, y: number): HTMLElement | null {
  if (!layer) return null;
  for (const el of layer.querySelectorAll<HTMLElement>('[data-name-token]')) {
    const b = el.getBoundingClientRect();
    if (x >= b.left && x < b.right && y >= b.top && y < b.bottom) return el;
  }
  return null;
}

/** A header line's gutter title (328). */
const HEADER_TITLE = "A variable's initial value: this line never runs.";

/** Each text line's status: red and amber from the parse; an ok line takes the outcome of
 * the program line it matches (the draft's lines may differ from the program's). */
function lineStatuses(v: View, s: Store, program: number, p: ProgramView, r: ParsedText, count: number): (LineStatus | null)[] {
  const map = matchLines(r.entries, p.entries);
  const out: (LineStatus | null)[] = [];
  for (let k = 0; k < count; k++) {
    const l = r.lines[k];
    if (!l || l.status === 'blank') {
      out.push(null);
      continue;
    }
    // An `else`, `continue`, `break` or `breakpoint` line never runs: free, like a note.
    const free = l.status === 'ok' && l.entry !== null ? freeTitle(r.entries[l.entry]) : null;
    if (l.status === 'note' || free !== null) {
      out.push(noteStatus(free ?? DOT_TITLE.note));
      continue;
    }
    // 328: a variable's header line sets its initial value; it never runs.
    if (l.status === 'header') {
      out.push(noteStatus(HEADER_TITLE));
      continue;
    }
    if (l.status === 'red' || l.status === 'amber') {
      // An empty reason counts as none.
      out.push(flaggedStatus(l.status, l.reason || null));
      continue;
    }
    // The program line it is (the Blocks mode's status for it), or a new line not run yet.
    const j = l.entry === null ? null : map[l.entry];
    out.push(j === null || j === undefined ? newLineStatus() : entryStatus(v, s, program, j));
  }
  return out;
}

/** (466) Text line `k`'s warning, but on a locked line, whose note says that. */
function lineWarning(r: ParsedText | null, k: number): string | null {
  const l = r?.lines[k];
  return l?.status === 'ok' ? l.warning : null;
}

/** For each draft entry, the program line it is (null: new or changed): by index when the
 * lists are equal, else a longest common subsequence over the entries' JSON. */
function matchLines(draft: Entry[], prog: Entry[]): (number | null)[] {
  const a = draft.map((e) => JSON.stringify(e));
  const b = prog.map((e) => JSON.stringify(e));
  if (a.length === b.length && a.every((x, i) => x === b[i])) return a.map((_, i) => i);
  const n = a.length;
  const m = b.length;
  // len[i][j]: the LCS of a[i..] and b[j..].
  const len: number[][] = Array.from({ length: n + 1 }, () => new Array<number>(m + 1).fill(0));
  for (let i = n - 1; i >= 0; i--) {
    for (let j = m - 1; j >= 0; j--) {
      len[i][j] = a[i] === b[j] ? len[i + 1][j + 1] + 1 : Math.max(len[i + 1][j], len[i][j + 1]);
    }
  }
  const out: (number | null)[] = new Array(n).fill(null);
  let i = 0;
  let j = 0;
  while (i < n && j < m) {
    if (a[i] === b[j]) {
      out[i] = j;
      i++;
      j++;
    } else if (len[i + 1][j] >= len[i][j + 1]) i++;
    else j++;
  }
  return out;
}
