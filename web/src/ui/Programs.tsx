// The Programs view: a takeover opened by the Programs nav tile, editing one program in
// two first-class modes on the same lines. Text (TextEditor.tsx) is the program as text;
// Blocks is the block editor (ProgramLines.tsx, with a run gutter, a selected row
// and number fields), live: every edit goes to the engine at once. Both share the All
// instructions panel, the one place to add (334: a click adds a line in Text, a block in
// Blocks, below the caret's or selected row) and the run gutter (Gutter.tsx). The view remembers the last mode; a new
// player starts in Blocks. The right column of both (352): the Variables panel, the Library
// (Library.tsx, 344) and All instructions; the main area holds only the program.

import { useEffect, useRef, useState } from 'preact/hooks';
import { engine, type Entry } from '../engine';
import { storageGet, storageSet } from '../save';
import { PROGRAMS_MODE_KEY as MODE_KEY } from '../storageKeys';
import { runKey } from '../freshKeys';
import { panelText } from '../panelText';
import { act, held as clockHeld, parseProgramText, store, type Store } from '../store';
import { navShown } from './common';
import { HandsFreeMarker } from './Story';
import { InstructionPanel } from './Instructions';
import { Library } from './Library';
import { indentRow, insertedAt, insertLine, linesKey, movedLine, withGaps } from './programEdit';
import { editProgram } from './programStore';
import { ProgramLines } from './ProgramLines';
import { ProgramTabs } from './ProgramTabs';
import { isUndoKey } from './saveKey';
import { useLoadedTop } from './loadedTop';
import type { Takeover } from './Takeover';
import { followProgram } from './textDraft';
import { TextEditor } from './TextEditor';
import { VariablesPanel } from './VariablesPanel';

type ProgramsMode = 'text' | 'blocks';

// The last mode is kept under `MODE_KEY` (a UI preference, not game state).

function savedMode(): ProgramsMode {
  return storageGet(MODE_KEY) === 'text' ? 'text' : 'blocks';
}

/** The takeover: opened by the Programs nav tile, on the program the right column shows. */
export function programsTakeover(program: number, setProgram: (i: number) => void): Takeover {
  return {
    id: 'programs',
    label: 'Programs',
    title: 'Programs',
    intro: 'programs.intro',
    bleed: true,
    // 593: on the title line, so the tab row has its whole width for the tabs.
    controls: (s) => <HandsFreeMarker s={s} short />,
    // Open once Programming is bought (the engine's nav tile says so).
    shown: (s) => navShown(s.view, 'programs'),
    render: (s) => <ProgramsView s={s} program={program} setProgram={setProgram} />,
  };
}

function ProgramsView({ s, program, setProgram }: { s: Store; program: number; setProgram: (i: number) => void }) {
  const [mode, setMode] = useState<ProgramsMode>(savedMode);
  const pick = (m: ProgramsMode) => {
    setMode(m);
    // A private window may refuse storage: the mode still switches.
    storageSet(MODE_KEY, m);
  };
  const toggle = (
    <div class="mode-toggle" role="group" aria-label={panelText('programs.edit_as')}>
      {(['text', 'blocks'] as const).map((m) => (
        <button type="button" key={m} data-testid={`mode-${m}`} aria-pressed={mode === m} class={mode === m ? 'active' : ''} onClick={() => mode !== m && pick(m)}>
          {m === 'text' ? 'Text' : 'Blocks'}
        </button>
      ))}
    </div>
  );
  // 352: the right column of both modes, top to bottom: Variables (328), the Library (344:
  // saving the tab open here and loading into it), then All instructions; the main area
  // holds only the program. Keyed: a new tab or run starts its own default save name (134:
  // it kept the first's).
  const n = s.view.programs.length;
  const at = Math.min(program, Math.max(0, n - 1));
  const panel = (
    <>
      <VariablesPanel v={s.view} program={at} />
      {n > 0 && <Library key={`${at}:${runKey(s.view)}`} v={s.view} program={at} />}
    </>
  );
  return mode === 'text' ? (
    <TextEditor s={s} program={program} setProgram={setProgram} bar={toggle} panel={panel} />
  ) : (
    <BlockEditor s={s} program={program} setProgram={setProgram} bar={toggle} panel={panel} />
  );
}

/** Each line as a key, blank lines above it aside. */
function rowKeys(entries: Entry[]): string[] {
  return entries.map((e) => linesKey([e]));
}

function BlockEditor({ s, program, setProgram, bar, panel }: { s: Store; program: number; setProgram: (i: number) => void; bar: preact.ComponentChildren; panel?: preact.ComponentChildren }) {
  const v = s.view;
  const n = v.programs.length;
  const p = n > 0 ? v.programs[Math.min(program, n - 1)] : null;
  // The row the instruction panel adds below: the last until one is clicked.
  // 524: `of`, the lines it was clicked in: the Variables panel's edits move the row with its line.
  const [picked, setRow] = useState<{ program: number; row: number; of: string[] } | null>(null);
  const setPicked = (to: { program: number; row: number }) => setRow({ ...to, of: rowKeys(store.view.programs[to.program]?.entries ?? []) });
  // 390: Tab indents the selected row (a block line with its body) and Shift+Tab un-indents
  // it, as its ⇥ and ⇤ buttons do (a move they refuse does nothing); the selection follows
  // the line. Only with focus on the page or the lines (a clicked row leaves it there): a
  // typing field, and a control elsewhere reached by keyboard, keep their Tab.
  const keys = useRef({ at: 0, selected: -1 });
  // 667: a program loaded into the tab shown shows from its top.
  const main = useRef<HTMLDivElement>(null);
  useLoadedTop(Math.min(program, n - 1), p?.loads ?? 0, () => main.current?.scrollTo({ top: 0 }));
  // 416: a break's framed line scrolled into view, once per break.
  const brkShown = useRef(0);
  useEffect(() => {
    const id = s.programBreak?.id ?? 0;
    if (!id || brkShown.current === id) return;
    const row = document.querySelector('.block-lines [data-load-break]');
    if (!row) return;
    brkShown.current = id;
    row.scrollIntoView({ block: 'center' });
  });
  useEffect(() => {
    const onKey = (ev: KeyboardEvent) => {
      if (ev.key !== 'Tab' || ev.ctrlKey || ev.altKey || ev.metaKey || ev.defaultPrevented) return;
      const t = ev.target as HTMLElement | null;
      const free = !t || t === document.body || t === document.documentElement || !!t.closest('.block-lines');
      if (!free || t?.isContentEditable || t?.closest('input, textarea, select')) return;
      ev.preventDefault();
      const { at: prog, selected: row } = keys.current;
      if (row < 0) return;
      let to = row;
      editProgram(prog, (now) => {
        const r = indentRow(now, row, !ev.shiftKey);
        to = r.row;
        return r.entries;
      });
      setPicked({ program: prog, row: to });
    };
    // 443: Ctrl+Z on an emptied tab puts back its latest clear (the only undo Blocks has). A
    // typing field keeps its own undo, and a page over the view takes the key, as Ctrl+S's.
    const onUndo = (ev: KeyboardEvent) => {
      if (!isUndoKey(ev) || ev.defaultPrevented || (ev.target as HTMLElement | null)?.closest?.('input, textarea, select')) return;
      if (clockHeld()) return;
      const { at: prog } = keys.current;
      if (store.view.programs[prog]?.undo_clear == null) return;
      ev.preventDefault();
      act({ type: 'undo_clear', program: prog });
    };
    document.addEventListener('keydown', onKey);
    document.addEventListener('keydown', onUndo);
    return () => {
      document.removeEventListener('keydown', onKey);
      document.removeEventListener('keydown', onUndo);
    };
  }, []);
  if (!p) {
    keys.current = { at: 0, selected: -1 };
    return null;
  }
  const at = Math.min(program, n - 1);
  const entries = p.entries;
  const selected = picked && picked.program === at ? Math.min(movedLine(picked.of, rowKeys(entries), picked.row), entries.length - 1) : entries.length - 1;
  // The program as text, one line per block (the engine's form), for the panel and inserts: 492,
  // without its blank lines, so a row is its text line.
  const text = engine.programText(entries.map((e) => ({ ...e, gap: 0 }))).replace(/\n$/, '');
  const insert = (line: string) => {
    // 311: a block line goes in at the row's indent (blocks nest); the lines below stay
    // its siblings, so it takes none into its body.
    const { lines, last } = insertLine(text === '' ? [] : text.split('\n'), selected, line);
    const parsed = parseProgramText(lines.join('\n'), at);
    // The new row: the inserted line's block (an `if`'s empty body line is dropped: the `if`).
    let row = parsed.lines[last]?.entry ?? null;
    for (let k = last; row === null && k >= 0; k--) row = parsed.lines[k]?.entry ?? null;
    editProgram(at, (es) => (row === null ? parsed.entries : withGaps(es, insertedAt(es, parsed.entries, row))));
    setPicked({ program: at, row: row ?? parsed.entries.length - 1 });
  };
  keys.current = { at, selected };
  // 443: Clear; a Text draft a failed leave kept for this tab goes with the lines.
  const clear = () => {
    if (entries.length > 0 && !act({ type: 'set_program', program: at, entries: [] })) return;
    followProgram(at);
  };
  return (
    <div class="text-editor block-editor" data-testid="block-editor" data-program={at}>
      <div class="te-bar">
        {bar}
        <ProgramTabs programs={v.programs} at={at} testid="blocks-tab-" pick={setProgram} drafted={p.draft} clear={clear} />
      </div>
      <div class="te-main">
        <div class="block-main" ref={main}>
          <ProgramLines key={at} s={s} program={at} blocks={{ selected, picked: picked?.program === at, select: (row) => setPicked({ program: at, row }) }} />
        </div>
        <div class="te-side">
          {panel}
          <InstructionPanel s={s} text={text} cursor={Math.max(0, selected)} program={at} insert={insert} />
        </div>
      </div>
    </div>
  );
}
