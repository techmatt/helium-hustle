// The Programs view's Text mode (Programs.tsx): one program as plain text (one statement a
// line, block bodies (`if`, `while`, `until done`...) indented, two spaces a level, `#` notes), which is also its copy and paste import and
// export. The engine parses the text (`parse_program_text`) and writes it
// (`program_text`); this file never parses. The draft re-parses as it is typed, with each
// line's status in the gutter, and is saved (`set_program`) on Apply or on leaving
// (closing, Esc, a nav tile, another program's tab, the page closing), so a half-typed
// line never runs. (391) Paused, it applies itself once typing stops (`AUTO_APPLY_MS`; the
// button reads "Applied"); running, also on any game-speed change the player makes (a speed
// button or key, pause or resume; `onPlayerSpeed`), never on a program's `set speed`. (524) The
// draft's own `var` lines count as it is read, and it is read again when the variables change.
// (387) The text is drawn in colors by kind: a colored copy under the clear text area.
// (461) At the end of a line the copy also shows the engine's completion of the word being typed
// (`program_complete`) in gray: Tab types it, Esc hides it; it is never in the text.
// (615) A red line, or (616) one with a warning, that the engine knows the one fix for (`program_fixes`) shows it in the notes column: a click types it.
// (492) A line that opens a block gets its colon as the caret leaves it (`leaveLine`), pasted ones
// on Apply; Enter keeps the indent, a level deeper after such a line, and Backspace at a line's
// first word goes a level back. (641) An `else` or `else if` lines up with its `if` as its colon is
// typed, or on Enter with none (`lineUp`).

import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'preact/hooks';
import { engine, type LineFix } from '../engine';
import { slotLetter } from '../format';
import { act, breakLine, gameEpoch, held as clockHeld, keepBreakNotice, onPlayerSpeed, programComplete, programFixes, setNotice, store, type Store } from '../store';
import { GutterMark } from './Gutter';
import { InstructionPanel } from './Instructions';
import { backspaceKey, elseIndent, elseLine, enterKey, numberHalfTyped, indentText, insertLine, linesPutIn, movedLine } from './programEdit';
import { ProgramTabs } from './ProgramTabs';
import { commandHelp, fixTip, tip } from './helpText';
import { loadBreakTip } from './lineResult';
import { useLoadedTop } from './loadedTop';
import { useTextHovers } from './textHovers';
import { lineCommand, PanelLine } from './common';
import { codeSpans } from './codeColors';
import { isUndoKey } from './saveKey';
import { applyDraft, autoApplyHold, type Base, colons, drafts, type Drop, edited, type Hold, lineless, opensBlock, type Parse, parse, type Placed, syncDraft, textOf, unsaved, varLines } from './textDraft';
import { lineStatuses, lineWarning } from './textStatus';
import { panelText } from '../panelText';

/** The lined-up `else` lines whose caret an undo or redo puts back (641). */
const MOST_MOVES = 50;
/** Wait this long after the last keystroke before re-parsing. */
const PARSE_DEBOUNCE_MS = 80;
/** Re-parse an untouched draft at most this often as the game plays (what is unlocked
 * this run can change). */
const REPARSE_MS = 1000;
/** (391) Paused, a draft applies itself this long after the last keystroke. */
const AUTO_APPLY_MS = 300;


/** The Programs view's Text mode on `program` (Programs.tsx); `bar` is drawn in its top bar
 * (the Text | Blocks toggle). */
export function TextEditor({ s, program, setProgram, bar, panel }: { s: Store; program: number; setProgram: (i: number) => void; bar: ComponentChildren; panel?: ComponentChildren }) {
  const n = s.view.programs.length;
  if (n === 0) return null;
  const p = Math.min(program, n - 1);
  // One draft per program: switching tabs unmounts it, which applies a changed draft.
  return <ProgramDraft key={p} s={s} program={p} setProgram={setProgram} bar={bar} panel={panel} />;
}

/** (461) The caret of the focused text area when it stands at the end of a line with nothing
 * selected, else null. */
function lineEnd(a: HTMLTextAreaElement): number | null {
  const at = a.selectionStart;
  const end = at === a.value.length || a.value[at] === '\n';
  return document.activeElement === a && at === a.selectionEnd && end ? at : null;
}

/** (615) The click-to-fixes of a draft's red and warned lines; none for a text the engine can't take. */
function fixesOf(text: string, program: number): LineFix[] {
  try {
    return programFixes(text, program);
  } catch {
    return [];
  }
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
  // 620: the draft as a rename just left it: no typing, so what holds it back from applying still does.
  const renamedTo = useRef<string | null>(null);
  // The page rewrites the text: the browser's undo history of it is gone.
  const rewrite = (text: string) => {
    drops.current = [];
    redrops.current = [];
    drop.current = null;
    lined.current = [];
    moves.current = [];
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
    setParsed(parse(text, program));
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

  // 524: a variable came, went or changed type (a line in another program, the Variables panel):
  // the lines naming it read otherwise now, paused too. 620: so do `load` lines as a program or talent
  // setup is saved, renamed or deleted.
  const names = JSON.stringify([v.variables.map((x) => [x.name, x.kind]), v.library.map((l) => l.name), v.talents.map((t) => t.name)]);
  const namesSeen = useRef(names);
  useEffect(() => {
    if (namesSeen.current === names) return;
    namesSeen.current = names;
    reparse(latest.current.draft);
  }, [names]);

  // The program changed from outside (a load_program line, a loaded save): an untouched draft
  // follows it; an edited one is kept, and Apply replaces the program with it.
  // 381: only a real change resyncs: an Apply leaves the entries as the base already holds
  // them, and the player's own text (`ELSE`, a spacing) stays until the view reopens.
  // 493: also once the parse finds the draft no edit (a blank line typed just before the change).
  const dirty = edited(draft, base, parsed);
  useEffect(() => {
    if (currentJson === base.entries) return;
    if (dirty) return;
    const text = textOf(p.entries);
    setBase({ entries: currentJson, text });
    if (text === draft) return;
    // 524: a line put in or taken out above the caret (the Variables panel's) moves its line too.
    setCursor(movedLine(draft.split('\n'), text.split('\n'), cursor));
    rewrite(text);
  }, [currentJson, dirty]);

  // Leaving saves: closing the view (Esc, a nav tile), another program's tab, or the
  // page closing.
  useEffect(() => {
    const leave = () => {
      const l = latest.current;
      if (edited(l.draft, l.base, l.parsed)) {
        const r = applyDraft(program, l.draft, placed.current);
        // Shown in the notice line once the view is gone.
        if ('error' in r) {
          unsaved.set(program, { text: l.draft, epoch: gameEpoch });
          // 398: the kept text is still a draft the engine must count. 399: told before the
          // notice, since an accepted action clears the notice line.
          syncDraft(program, true);
          setNotice(panelText('editor.not_saved', { program: slotLetter(program), why: r.error }));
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

  // 492: the text line the player last typed in, whose colon goes in once the caret leaves it (null:
  // none, or its colon was undone); `pasted`: the lines that came in at once, their colons due on Apply;
  // `typing`: the editor's own typing, no edit of the player's.
  const colonDue = useRef<number | null>(null);
  const pasted = useRef(new Set<string>());
  const typing = useRef(false);
  // Types `insert` over `from`..`to` as a step of the browser's own undo; the caret goes after it.
  const typeOver = (a: HTMLTextAreaElement, from: number, to: number, insert: string) => {
    typing.current = true;
    a.setSelectionRange(from, to);
    const done = insert === '' ? document.execCommand('delete') : document.execCommand('insertText', false, insert);
    if (!done) {
      a.setRangeText(insert, from, to, 'end');
      setDraft(a.value);
    }
    typing.current = false;
  };
  // The caret left the line it was typed in: its colon goes in, the caret where the player put it. `as`:
  // the text the line must read in, when it is about to be indented another way (`lineUp`).
  const leaveLine = (a: HTMLTextAreaElement, as = a.value) => {
    const line = colonDue.current;
    colonDue.current = null;
    if (line === null) return;
    if (colons(as, program, (k) => k === line) === as) return;
    const lines = a.value.split('\n');
    const old = lines.slice(0, line + 1).join('\n').length;
    const at = old - lines[line].length + lines[line].trimEnd().length;
    const [start, end, dir] = [a.selectionStart, a.selectionEnd, a.selectionDirection];
    // The colon takes the place of the line's last spaces, if it had any.
    const moved = (c: number) => (c >= old ? c + at + 1 - old : Math.min(c, at));
    typeOver(a, at, old, ':');
    a.setSelectionRange(moved(start), moved(end), dir);
  };
  // 641: the `else` and `else if` lines lined up with their `if` so far: an Enter never moves one again
  // (the player may have moved it back), a colon typed does. `moves`: each move's text and caret before
  // and after, for an undo or redo of it, which leaves the caret elsewhere.
  const lined = useRef<number[]>([]);
  const moves = useRef<{ text: string; caret: number }[][]>([]);
  // Lines up text line `line`, whose end or whose new line below (`body`, just started by Enter) the
  // caret is at, as an undo step of its own that keeps what was typed. A colon the line is due goes in
  // first, as its own step.
  const lineUp = (a: HTMLTextAreaElement, line: number, body: boolean) => {
    const indent = elseIndent(a.value.split('\n'), line);
    if (indent === null) return;
    const own = /^[ \t]*/.exec(a.value.split('\n')[line])?.[0] ?? '';
    // The new line's indent is the old one and, under a line that opens a block, a level more.
    const moved = () => a.value.split('\n').map((l, k) => (k === line || (body && k === line + 1) ? indent + l.slice(own.length) : l));
    if (body && colonDue.current === line) leaveLine(a, moved().join('\n'));
    const caret = a.selectionStart;
    const from = a.value.split('\n').slice(0, line).reduce((n, l) => n + l.length + 1, 0);
    const was = { text: a.value, caret };
    if (!lined.current.includes(line)) lined.current.push(line);
    if (body) typeOver(a, from, caret, moved().slice(line, line + 2).join('\n'));
    else {
      typeOver(a, from, from + own.length, indent);
      const now = caret + indent.length - own.length;
      a.setSelectionRange(now, now);
    }
    moves.current = [...moves.current.slice(1 - MOST_MOVES), [was, { text: a.value, caret: a.selectionStart }]];
  };
  // The player's own colon, just typed: one that ends an `else` or `else if` line lines it up.
  const colonTyped = (a: HTMLTextAreaElement) => {
    const at = a.selectionStart;
    const line = lineAt(a);
    const text = a.value.split('\n')[line];
    if (a.value[at - 1] === ':' && a.value.slice(at).split('\n')[0].trim() === '' && elseLine(text)?.colon) lineUp(a, line, false);
  };
  const leaveRef = useRef(leaveLine);
  leaveRef.current = leaveLine;
  // A press anywhere else leaves the line too, while the text area still has the focus to type with.
  useEffect(() => {
    const away = (ev: PointerEvent) => {
      const a = area.current;
      if (a && ev.target !== a && document.activeElement === a) leaveRef.current(a);
    };
    document.addEventListener('pointerdown', away, true);
    return () => document.removeEventListener('pointerdown', away, true);
  }, []);
  const lineAt = (a: HTMLTextAreaElement) => a.value.slice(0, a.selectionStart).split('\n').length - 1;
  // `text` with its pasted lines' colons, but for the line the caret is in, due its own on leaving.
  const pastedColons = (text: string): string => {
    const [a, lines] = [area.current, text.split('\n')];
    const here = a && document.activeElement === a ? lineAt(a) : null;
    if (here !== null && pasted.current.has(lines[here])) colonDue.current = here;
    return colons(text, program, (k) => k !== here && pasted.current.has(lines[k]));
  };
  // Those colons over the text as applied, in one undo step: the caret and the focus stay.
  const colonPasted = (text: string) => {
    const a = area.current;
    if (!a || a.value === text) return;
    const focused = document.activeElement;
    const left = a.value.slice(0, a.selectionStart).split('\n');
    const above = text.split('\n').slice(0, left.length);
    const caret = above.join('\n').length - above[left.length - 1].length + Math.min(left[left.length - 1].length, above[left.length - 1].length);
    a.focus();
    typeOver(a, 0, a.value.length, text);
    a.setSelectionRange(caret, caret);
    // With nothing focused before, the keys go back to the page (the speed keys).
    if (focused !== a) a.blur();
    if (focused !== a && focused instanceof HTMLElement) focused.focus();
  };

  // Reads the latest draft: the auto-apply timer and the speed hook call it after a redraw. The
  // typed text stays whenever the engine holds its lines, so a pause in typing never rewrites the
  // text under the caret.
  const apply = (): string | null => {
    // 493: a press on Apply leaves the line first, which may just have given it its colon.
    if (latest.current.parsed?.text !== latest.current.draft) latest.current.parsed = parse(latest.current.draft, program);
    const { draft, base, parsed } = latest.current;
    const before = store.view.programs[program]?.entries ?? [];
    const r = applyDraft(program, draft, placed.current);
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
    const same = parsed?.text === draft && parsed.result && JSON.stringify(parsed.result.entries) === json;
    const text = same ? pastedColons(draft) : textOf(r.entries);
    const next = { entries: json, text };
    latest.current.base = next;
    setBase(next);
    if (same) colonPasted(text);
    else if (text !== draft) rewrite(text);
    pasted.current.clear();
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
    // The program's own text comes back as it was typed.
    const draft = undone?.text ?? own;
    // 446: `was` is the program's text only where it reads as the lines put back; text over
    // other lines stays a draft, applied as any edit.
    const json = JSON.stringify(entries);
    const isOwn = undone !== null && JSON.stringify(parse(undone.was, program).result?.entries) === json;
    const next = { entries: json, text: draft !== own && isOwn ? undone.was : own };
    latest.current = { draft, base: next, parsed: parse(draft, program) };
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
    latest.current = { ...latest.current, draft: '', parsed: parse('', program) };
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
      if (!a || !isUndoKey(ev) || a.value !== '' || clockHeld()) return;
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

  // 399: the Library's hooks (`drafts`, textDraft.ts).
  useEffect(() => {
    drafts.set(program, {
      // Read during the Library's render: a parse of its own, the editor's left as it is.
      lines: () => {
        const l = latest.current;
        const now = l.parsed?.text === l.draft ? l.parsed : parse(l.draft, program);
        return edited(l.draft, l.base, now) ? (now.result?.entries.length ?? 0) : null;
      },
      // A click: the parse brought up to date first, so the text is kept as typed.
      flush: () => {
        const l = latest.current;
        if (l.parsed?.text !== l.draft) l.parsed = parse(l.draft, program);
        return edited(l.draft, l.base, l.parsed) ? applyRef.current() : null;
      },
      follow: () => {
        const entries = store.view.programs[program]?.entries ?? [];
        const text = textOf(entries);
        const next = { entries: JSON.stringify(entries), text };
        latest.current = { draft: text, base: next, parsed: parse(text, program) };
        setBase(next);
        rewrite(text);
        setApplyError(null);
        syncDraft(program, false);
      },
      // 620: the draft, the text it is compared with, and the texts an undo would bring back.
      rename: (to) => {
        const l = latest.current;
        const [text, own] = [to(l.draft), to(l.base.text)];
        const stale = [...drops.current, ...redrops.current].some((d) => to(d.text) !== null);
        const synced = JSON.stringify(store.view.programs[program]?.entries ?? []) === l.base.entries;
        return () => {
          if (text === null && own === null && !stale) return;
          const entries = synced ? JSON.stringify(store.view.programs[program]?.entries ?? []) : l.base.entries;
          const next = { entries, text: own ?? l.base.text };
          const draft = text ?? l.draft;
          latest.current = { draft, base: next, parsed: parse(draft, program) };
          setBase(next);
          setParsed(latest.current.parsed);
          if (text !== null) renamedTo.current = text;
          if (text !== null || stale) rewrite(draft);
        };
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
    const byRename = renamedTo.current === draft;
    renamedTo.current = null;
    if (byRename && held !== null) return;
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
      const hold = autoApplyHold(l.parsed.result, l.base, typingNumber);
      if (hold) setHeld(hold);
      else applyRef.current();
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
        if (l.parsed?.text !== l.draft) l.parsed = parse(l.draft, program);
        if (edited(l.draft, l.base, l.parsed)) applyRef.current();
        // 398: still unapplied (it failed): the engine hears of it before the clock moves.
        const c = latest.current;
        if (edited(c.draft, c.base, c.parsed)) syncDraft(program, true);
      }),
    [],
  );

  const noteCursor = () => {
    const a = area.current;
    if (!a || typing.current) return;
    const line = lineAt(a);
    if (colonDue.current !== null && colonDue.current !== line) leaveLine(a);
    setCursor(line);
    setCaret(lineEnd(a));
    if (held === 'number' && !typingNumber()) setNudge((n) => n + 1);
  };

  // 461: the completion after the caret. Asked for as each letter is typed (never debounced:
  // Tab takes what shows), in the text as the area holds it.
  const ghost = useMemo(() => {
    if (caret === null || noGhost) return null;
    try {
      const line = draft.slice(0, caret).split('\n').length - 1;
      const c = programComplete(draft, line, program);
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

  // 615: the red lines' fixes, 616: and the warned ones', by text line, in the text last parsed.
  const fixes = useMemo(() => {
    if (!parsed?.result?.lines.some((l) => l.status === 'red' || l.warning)) return new Map<number, LineFix>();
    return new Map(fixesOf(parsed.text, program).map((f) => [f.line, f]));
  }, [parsed]);
  // A click on line `k`'s: typed in as any edit, one step of the browser's undo, the caret and the scroll
  // where they were but for a value to type over.
  const takeFix = (k: number) => {
    const a = area.current;
    if (!a) return;
    a.focus({ preventScroll: true });
    leaveLine(a);
    // Asked again of the text as it stands: the last parse may be behind it.
    const fix = fixesOf(a.value, program).find((f) => f.line === k);
    if (!fix) return;
    const [start, end, dir, scroll] = [a.selectionStart, a.selectionEnd, a.selectionDirection, a.scrollTop];
    const lines = a.value.split('\n');
    const from = lines.slice(0, fix.at).reduce((n, l) => n + l.length + 1, 0);
    const to = fix.kind === 'line' ? from + lines[fix.at].length : from;
    const insert = fix.kind === 'line' ? fix.text : `${fix.text}\n`;
    typeOver(a, from, to, insert);
    if (fix.select) {
      a.setSelectionRange(from + fix.select[0], from + fix.select[1]);
      const lh = parseFloat(getComputedStyle(a).lineHeight) || 20;
      a.scrollTop = Math.min(scroll, fix.at * lh);
    } else {
      const moved = (c: number) => (c < from ? c : c >= to ? c + insert.length - (to - from) : Math.min(c, from + insert.length));
      a.setSelectionRange(moved(start), moved(end), dir);
      a.scrollTop = scroll;
    }
    noteCursor();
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
    // 492: the program's lines as they stand, or with a colon the engine doesn't store.
    const base = latest.current.base;
    placed.current = was === base.text || JSON.stringify(parse(was, program).result?.entries) === base.entries ? { text, line: last } : null;
    a?.focus();
    a?.select();
    if (!a || !document.execCommand('insertText', false, text)) rewrite(text);
    // 492: the lines came with their colons.
    colonDue.current = null;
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

  // 667: a program loaded into this tab shows from its top, once the draft holds it (an edited one
  // is kept). Before the break's scroll below, which wins.
  const toTop = useRef(false);
  useLoadedTop(program, p.loads, () => (toTop.current = true));
  useLayoutEffect(() => {
    if (!toTop.current || !area.current || (currentJson !== base.entries && !dirty)) return;
    toTop.current = false;
    area.current.scrollTop = 0;
  });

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

  const textLines = draft.split('\n');
  const result = parsed?.result ?? null;
  const hovers = useTextHovers({ s, colors, draft, result: parsed?.text === draft ? result : null, program });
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
    syncDraft(program, holdsDraft && edited(l.draft, l.base, l.parsed?.text === l.draft ? l.parsed : parse(l.draft, program)));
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
        <ProgramTabs programs={v.programs} at={program} testid="text-editor-tab-" title={panelText('editor.switch')} pick={setProgram} drafted={draft !== ''} clear={clear} />
        <button
          type="button"
          class="te-apply"
          data-testid="text-editor-apply"
          disabled={autoApplied || !dirty}
          {...tip(
            autoApplied
              ? panelText('editor.paused')
              : dirty
                ? panelText('editor.save')
                : panelText('editor.nothing_changed'),
          )}
          onClick={() => apply()}
        >
          {autoApplied ? 'Applied' : 'Apply'}
        </button>
      </div>
      <p class="te-status" data-testid="text-editor-status">
        {applyError ? (
          <span class="neg"><PanelLine id="editor.not_applied_why" vars={{ why: applyError }} /></span>
        ) : parsed?.error ? (
          <span class="neg">{parsed.error}</span>
        ) : (
          <>
            {red > 0 && <span class="neg"><PanelLine id="editor.unparsed" vars={{ count: red, lines: red === 1 ? 'line' : 'lines' }} /></span>}
            {red > 0 && amber > 0 && ', '}
            {amber > 0 && <span class="te-amber-text"><PanelLine id="editor.locked_run" vars={{ locked: amber }} /></span>}
            {(red > 0 || amber > 0) && ' · '}
            <span class="muted">
              {outside
                ? panelText('editor.changed_outside')
                : dirty
                  ? autoApplied
                    ? panelText('editor.applying')
                    : panelText('editor.unsaved')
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
              {result?.lines[k]?.status === 'red' ? line : codeSpans(line, tokens[k])}
              {ghost?.line === k && (
                <span class="te-ghost" data-testid="text-editor-ghost">
                  {ghost.show}
                </span>
              )}
              {line === '' ? ' ' : null}
            </div>
          ))}
          {/* 512: the words' cards, over the line under the pointer. */}
          {hovers.marks}
        </pre>
        <textarea
          ref={area}
          class="te-area"
          data-testid="text-editor-area"
          aria-label={panelText('editor.name', { program: slotLetter(program) })}
          wrap="off"
          spellcheck={false}
          autocomplete="off"
          value={draft}
          onInput={(ev) => {
            const [a, kind] = [ev.currentTarget, (ev as InputEvent).inputType ?? ''];
            hovers.close();
            setApplyError(null);
            // 492: which line is due a colon: the one typed in. An undo or redo makes none due;
            // lines that came in at once wait for Apply.
            if (!typing.current) {
              const [due, now, was] = [colonDue.current, lineAt(a), seen.current];
              if (kind.startsWith('history')) colonDue.current = null;
              else {
                for (const l of linesPutIn(was, a.value)) pasted.current.add(l);
                // Typed on before the key that left the line came up: that line's colon first.
                if (due !== null && due !== now && was.split('\n').length === a.value.split('\n').length) leaveLine(a);
                colonDue.current = now;
              }
            }
            // 641: the lines lined up, wherever edits above them put them, while they start with `else`.
            if (lined.current.length > 0) {
              const [before, lines] = [seen.current.split('\n'), a.value.split('\n')];
              lined.current = lined.current.map((l) => movedLine(before, lines, l)).filter((l) => /^\s*else\b/i.test(lines[l]));
            }
            if (kind === 'historyUndo' || kind === 'historyRedo') {
              const to = moves.current.map((m) => m[kind === 'historyUndo' ? 0 : 1]).reverse().find((m) => m.text === a.value);
              if (to) a.setSelectionRange(to.caret, to.caret);
            }
            setDraft(a.value);
            noteDrop(a.value, kind);
            if (!typing.current && kind === 'insertText' && (ev as InputEvent).data === ':') colonTyped(a);
            noteCursor();
          }}
          onKeyUp={noteCursor}
          // 401, 512: the text area takes the pointer, so a word's card opens from where it is.
          onMouseMove={hovers.move}
          onMouseLeave={hovers.close}
          onMouseUp={noteCursor}
          onSelect={noteCursor}
          onFocus={noteCursor}
          onBlur={() => {
            setCaret(null);
            // 461: the player has left the number.
            if (held === 'number') setNudge((n) => n + 1);
          }}
          onScroll={() => {
            sync();
            hovers.close();
          }}
          onKeyDown={(ev) => {
            // 461: Esc hides the completion (the view stays open) until the next key.
            if (ev.key === 'Escape' && ghost && !ev.ctrlKey && !ev.altKey && !ev.metaKey) {
              ev.preventDefault();
              ev.stopPropagation();
              setNoGhost(true);
              return;
            }
            if (noGhost && !['Shift', 'Control', 'Alt', 'Meta'].includes(ev.key)) setNoGhost(false);
            // 492: Enter keeps the line's indent, a level deeper after a line that opens a block
            // (whose colon goes in as a step of its own, so one undo takes it out); Backspace at
            // the start of an indented line's text goes a level back.
            if ((ev.key === 'Enter' || ev.key === 'Backspace') && !ev.isComposing && !ev.ctrlKey && !ev.altKey && !ev.metaKey) {
              const a = ev.currentTarget;
              const [start, end] = [a.selectionStart, a.selectionEnd];
              const back = ev.key === 'Backspace';
              if (back && start !== end) return;
              const k = back ? backspaceKey(a.value, start) : enterKey(a.value, start, end, (l) => opensBlock(l, varLines(a.value), program));
              if (!k) return;
              ev.preventDefault();
              const line = lineAt(a);
              const due = colonDue.current === line;
              // 641: an `else` ended with no colon typed lines up too, its new line with it: last, so
              // one undo takes back that alone.
              const ends = !back && start === end && a.value.slice(end).split('\n')[0].trim() === '';
              const up = ends && elseLine(a.value.split('\n')[line])?.colon === false && !lined.current.includes(line);
              typeOver(a, k.from, k.to, k.insert);
              if (back) colonDue.current = line;
              if (up) lineUp(a, line, true);
              if (!back && due) leaveLine(a);
              noteCursor();
              return;
            }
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
              const said = st?.pass;
              const hover = e?.op === 'command' && c ? commandHelp(c.id, e.count, said) : tip(said);
              const warning = lineWarning(result, k);
              // 615: a red line's fix takes the note's place, its hover the reason's too; 616: so does
              // the fix of a line with a warning.
              const fix = (st?.dot === 'red' || warning !== null) && k !== brkText ? fixes.get(k) : undefined;
              if (fix) {
                const line = fix.text.trim();
                return (
                  <button
                    key={k}
                    type="button"
                    class={`te-row te-note ${warning !== null ? 'te-note-warns' : 'te-note-red'} te-fix`}
                    data-testid="line-fix"
                    data-line-warning={warning !== null ? '' : undefined}
                    // Keep the caret in the text area.
                    onMouseDown={(ev) => ev.preventDefault()}
                    onClick={() => takeFix(k)}
                    {...fixTip(fix, warning ?? st?.pass ?? null, v.variable_lives)}
                  >
                    {warning !== null && '⚠ '}
                    {fix.kind === 'var' ? panelText('editor.fix_add', { line }) : line}
                  </button>
                );
              }
              // 466: a warning on a line that runs takes the note's place, its hover both.
              if (warning !== null && k !== brkText) {
                return (
                  <div key={k} class="te-row te-note te-note-warns" data-line-warning {...tip(said ? `${warning} ${said}` : warning)}>
                    ⚠ {warning}
                  </div>
                );
              }
              if (k === brkText && brk?.reason) {
                return (
                  <div key={k} class={`te-row te-note te-note-${brk.held ? 'held' : 'failed'} te-break`} data-testid="load-break-why" {...tip(loadBreakTip(brk))}>
                    {brk.reason}
                  </div>
                );
              }
              // 543: a kept note has its own color, whatever the last day's dot; softer once older.
              const kept = st?.kept;
              const tone = kept ? `${kept.kind}${kept.fresh ? '' : ' old-note'}` : (st?.dot ?? 'blank');
              return (
                <div key={k} class={`te-row te-note te-note-${tone}`} data-note-old={kept && !kept.fresh ? '' : undefined} {...hover}>
                  {st?.note}
                  {st?.checked && (
                    <span class="te-fired" data-fired={st.fired ? `${st.fired.fired}/${st.fired.of}` : undefined} data-checked>
                      {st.note ? ' · ' : ''}{st.checked}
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
        <InstructionPanel s={s} text={parsed?.text ?? draft} cursor={cursor} program={program} insert={insert} />
      </div>
      </div>
    </div>
  );
}
