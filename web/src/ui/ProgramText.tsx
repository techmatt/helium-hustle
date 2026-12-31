// The parts of a program's lines typed as text in Blocks: a `var` line's fields, a line naming a
// variable or a list (its text, and the box its Edit button opens), a note, a `load` line's code and
// an `assign processors` line's tabs, each read by the engine; and how a field inside a draggable
// row takes the pointer. The rows and their pickers are ProgramLogic.tsx's.

import type { ComponentChildren } from 'preact';
import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { engine } from '../engine';
import type { Entry, LineHover, View } from '../engine';
import { capitalize, num, tabText } from '../format';
import { NO_TAB, act, parseProgramText, programLineHovers, setNotice } from '../store';
import { panelText } from '../panelText';
import { PanelLine } from './common';
import { buttonTip, tip } from './helpText';
import { hoverHelp, nowTip, type LineAt } from './programHovers';
import { thingLabel } from './programWords';
import { LifePick, StartField, TypePick, idOf, kindOf } from './variableFields';

/** A press held in a field: where it went down (a click or a drag) and how it ends. */
let held: { x: number; y: number; release: () => void } | null = null;

/** The press is over: its row is draggable again. Safe to call twice. */
function release() {
  held?.release();
  held = null;
}

/**
 * A field inside a draggable row: focusing it, or a click in it, selects its whole text,
 * so typing replaces it; a drag in it selects text as usual and moves no row (the row is
 * undraggable from the press until the button comes up).
 */
export const fieldSelect = {
  // Focus from the keyboard (Tab) selects at once; a press waits for its mouseup, so a
  // drag selects what it covers.
  onFocus: (ev: FocusEvent) => held === null && (ev.currentTarget as HTMLInputElement).select(),
  onMouseDown: (ev: MouseEvent) => {
    if (ev.button !== 0) return;
    release();
    const el = ev.currentTarget as HTMLInputElement;
    // A press on selected text would drag it off as text: collapse it first, so the press
    // places the caret and a drag selects from there.
    if (document.activeElement === el && el.selectionStart !== el.selectionEnd) el.setSelectionRange(el.selectionEnd, el.selectionEnd);
    const row = el.closest<HTMLElement>('[draggable="true"]');
    if (row) row.draggable = false;
    // The row's `draggable` is set once by Preact (an unchanged prop isn't set again): it
    // comes back when the button comes up anywhere (after the field's own mouseup), or the
    // window loses the press (a context menu, a switch away).
    const end = (e: Event) => (e instanceof MouseEvent && e.button !== 0 ? undefined : release());
    held = {
      x: ev.clientX,
      y: ev.clientY,
      release: () => {
        if (row) row.draggable = true;
        window.removeEventListener('mouseup', end);
        window.removeEventListener('blur', end);
      },
    };
    window.addEventListener('mouseup', end);
    window.addEventListener('blur', end);
  },
  onMouseUp: (ev: MouseEvent) => {
    if (ev.button !== 0) return;
    const at = held;
    release();
    // A click (no drag): the whole text, not a caret where it landed.
    if (at && Math.abs(ev.clientX - at.x) < 4 && Math.abs(ev.clientY - at.y) < 4) {
      ev.preventDefault();
      (ev.currentTarget as HTMLInputElement).select();
    }
  },
};

/** (616) What a text's box takes in a Blocks row: a row's field, as wide as its text up to a limit. */
export const textField = (text: string) => ({ ...fieldSelect, style: { width: `${Math.min(24, Math.max(8, text.length + 2))}ch` } });

/** (524) A `var` line: its name, then the Variables panel's fields. The type is picked here only on
 * the line that gives the variable: another program's must hold the same type. */
export function DeclareLine({ v, e, set, at }: { v: View; e: Extract<Entry, { op: 'var' }>; set: (e: Entry) => void; at?: LineAt }) {
  const [typed, setTyped] = useState<string | null>(null);
  const x = v.variables.find((y) => y.name === e.name);
  const kind = kindOf(e.value);
  const gives = !!x?.by && at !== undefined && 'tab' in x.by && x.by.tab === at.program;
  const type = v.variable_types.find((t) => t.kind === kind);
  const id = idOf(e.value);
  const startName = gives || id === '' ? x?.start_name : thingLabel(v, id);
  // Redraws after every change, so a refused name goes back at once.
  const [, redraw] = useState(0);
  const commit = (text: string) => {
    setTyped(null);
    redraw((n) => n + 1);
    const name = text.trim().toUpperCase();
    if (name === '' || name === e.name) return;
    // A name this program declares already would leave the row as red text, which Blocks can't edit.
    const next = { ...e, name };
    const lines = at && v.programs[at.program]?.entries.map((l, i) => ({ ...(i === at.line ? next : l), gap: 0 }));
    const read = at && lines && parseProgramText(engine.programText(lines), at.program).lines.find((l) => l.entry === at.line);
    if (read?.status === 'red') return setNotice(read.reason);
    set(next);
  };
  return (
    <span class="line-logic line-declare" data-declares={e.name}>
      <LifePick now={e.life ?? 'run'} lives={v.variable_lives} label={panelText('variables.life_of', { name: e.name })} cls="variable-life" pick={(life) => set({ ...e, life: life === 'run' ? undefined : life })} />
      <b>var</b>
      <input
        type="text"
        class="variable-line-name syn-variable"
        aria-label={panelText('variables.line_name')}
        maxLength={v.variable_name_max}
        style={{ width: `${Math.max(4, (typed ?? e.name).length) + 1}ch` }}
        value={typed ?? e.name}
        // Capitals by CSS, and as it is sent: rewriting the box would move the caret.
        onInput={(ev) => setTyped(ev.currentTarget.value)}
        onChange={(ev) => commit(ev.currentTarget.value)}
        {...fieldSelect}
      />
      {gives && v.variable_types.length > 0 ? (
        <TypePick types={v.variable_types} now={kind} label={`${e.name} type`} cls="variable-type" pick={(to) => to !== kind && act({ type: 'set_variable_type', name: e.name, kind: to })} />
      ) : (
        <span class="muted">{type?.label ?? capitalize(kind)}</span>
      )}
      <StartField start={e.value} startName={startName} types={v.variable_types} label={panelText('variables.start_value', { name: e.name })} set={(value) => set({ ...e, value })} field={textField(id)} />
      {x && (
        <span class="muted variable-line-now">
          <PanelLine id="variables.line_now" vars={{ value: typeof x.current === 'string' ? num(x.current, 2) : (x.current_name ?? '') }} />
        </span>
      )}
    </span>
  );
}

/** (328) A line naming a program variable, or (496) a list, in Blocks: its text as the Text mode
 * writes it, (607) and a button that opens it whole in a text box (`set`: what it then reads as). */
export function VariableLine({ v, text, at, locked = null, set }: { v: View; text: string; at?: LineAt; locked?: string | null; set: (e: Entry) => void }) {
  // The line it was opened on: another line taking the row has none open.
  const [open, setOpen] = useState<string | null>(null);
  // 512: its words' hovers, as Text's, read while the pointer is on the line alone (each read
  // hands the engine the whole game). `locked`: the line's "Locked: ...".
  const [over, setOver] = useState(false);
  const marks = useMemo((): LineHover[] => {
    try {
      return over && at ? programLineHovers(at.program, at.line) : [];
    } catch {
      return [];
    }
  }, [over, over ? v : null, text, at?.program, at?.line]);
  if (open === text && at) {
    return (
      <span class="line-logic line-variable" data-variable-line>
        <ReadField data-line-text at={at} role="all_words" label={panelText('programs.edit_line')} placeholder="" hint={panelText('programs.edit_line_help')} now={text} of={text} read={(typed) => readInPlace(v, at, typed)} close={() => setOpen(null)} set={set} />
      </span>
    );
  }
  const parts: ComponentChildren[] = [];
  let done = 0;
  for (const h of marks) {
    if (h.from < done || h.to > text.length) continue;
    parts.push(text.slice(done, h.from), <span {...hoverHelp(h, locked, !!v.earth_tech)} {...nowTip(at, `@${h.from}`)}>{text.slice(h.from, h.to)}</span>);
    done = h.to;
  }
  parts.push(text.slice(done));
  return (
    <span class="line-logic line-variable" data-variable-line>
      <code onMouseEnter={() => setOver(true)} onMouseLeave={() => setOver(false)}>
        {parts}
      </code>
      {at && (
        <button type="button" class="tiny" data-testid="line-edit" {...buttonTip(panelText('programs.edit_line_help'))} onClick={() => setOpen(text)}>
          <PanelLine id="programs.edit_line" />
        </button>
      )}
    </span>
  );
}

/** What typed text reads as: a line, or why it is none (null: no reason to give). */
type Read = { entry: Entry } | { why: string | null };

/** (607) `text` read as the engine reads it in place of line `at` of its program, whose variables,
 * lists and blocks count. */
function readInPlace(v: View, at: LineAt, text: string): Read {
  if (text === '') return { why: null };
  const entries = v.programs[at.program]?.entries ?? [];
  const typed = entries.map((x, j): Entry => (j === at.line ? { op: 'unparsed', text, depth: x.depth, gap: x.gap } : x));
  const parsed = parseProgramText(engine.programText(typed), at.program);
  const line = parsed.lines.find((l) => l.entry === at.line);
  return !line || line.status === 'red' ? { why: line?.reason ?? null } : { entry: parsed.entries[at.line] };
}

/** One whole line read by itself, as the `act` or `assign` line of depth `depth` it must be. */
export function readAlone(text: string, depth: number | undefined): Read {
  const parsed = parseProgramText(text, NO_TAB);
  const line = parsed.lines[0];
  const entry = line?.entry != null ? parsed.entries[line.entry] : undefined;
  if (!entry || line.status === 'red' || (entry.op !== 'act' && entry.op !== 'assign')) return { why: line?.reason ?? null };
  return { entry: { ...entry, ...(depth ? { depth } : {}) } };
}

/** A note's text: kept through the daily redraws, sent when left or on Enter. */
export function NoteField({ text, commit }: { text: string; commit: (text: string) => void }) {
  const [draft, setDraft] = useState<string | null>(null);
  return (
    <input
      type="text"
      class="note-field"
      aria-label="Note"
      placeholder={panelText('programs.note_field')}
      value={draft ?? text}
      onInput={(ev) => setDraft(ev.currentTarget.value)}
      onChange={(ev) => {
        setDraft(null);
        if (ev.currentTarget.value !== text) commit(ev.currentTarget.value);
      }}
    />
  );
}

/** (410) Inline code's text box (`introspect; fund nationalists`): Enter or leaving it reads
 * the code as the engine reads `load {<code>} into <tab>`. Code that reads becomes the row;
 * code that doesn't stays in the box, "doesn't read" beside it, the engine's reason its hover.
 * (491) An empty box is `load {}`, which clears the tab: just picked, only Enter applies it. */
export function CodeField({ at, e, set }: { at?: LineAt; e: Extract<Entry, { op: 'act' }>; set: (e: Entry) => void }) {
  const applied = e.verb === 'load_inline';
  return (
    <ReadField
      data-inline-code
      at={applied ? at : undefined}
      role="code_words"
      label="Code"
      placeholder={applied ? panelText('programs.clears_tab') : 'line; line'}
      hint={panelText('programs.inline_lines')}
      now={applied ? (e.target ?? '') : ''}
      of={`${e.verb}:${e.target ?? ''}`}
      read={(text) => readAlone(`load {${text}} into ${tabText(e.tab ?? 0)}`, e.depth)}
      picked={!applied}
      set={set}
    />
  );
}

/** A line, or a part of one, typed as text and read by the engine (410 a `load` line's code, 509 an
 * `assign processors` line's tabs, 607 a line naming a variable, whole): `read` reads it, `now` is
 * what the line holds. `close`: a box opened to type in, and closed by applying, leaving it as it
 * was, or Escape.
 * `picked`: just picked and not yet the line's, so an empty box applies on Enter alone. */
export function ReadField({ at, role, label, placeholder, hint, now, of, read, picked, close, set, ...data }: {
  /** (516) The line, whose words' hovers the box shows over its hint (`nowHover`'s `role`). */
  at?: LineAt;
  role: string;
  label: string;
  placeholder: string;
  hint: string;
  now: string;
  /** 493: names the line typed over: the draft is gone once another line takes the row. */
  of: string;
  read: (text: string) => Read;
  picked?: boolean;
  close?: () => void;
  set: (e: Entry) => void;
  'data-inline-code'?: boolean;
  'data-assign-tabs'?: boolean;
  'data-line-text'?: boolean;
}) {
  const box = useRef<HTMLInputElement>(null);
  // Closed: a box going away while it is typed in still sends its change.
  const left = useRef(false);
  useEffect(() => {
    if (close) box.current?.focus();
  }, []);
  const [typed, setTyped] = useState<{ of: string; text: string; why: string | null } | null>(null);
  const draft = typed?.of === of ? typed.text : null;
  const why = typed?.of === of ? typed.why : null;
  const commit = (raw: string, enter = false) => {
    if (left.current) return;
    const text = raw.trim();
    if (text === now && (!picked || !enter)) return setTyped(null);
    const got = read(text);
    if (!('entry' in got)) {
      setTyped({ of, text: raw, why: got.why ?? panelText('programs.does_not_read') });
      return;
    }
    setTyped(null);
    if (close) {
      left.current = true;
      close();
    }
    set(got.entry);
  };
  const text = draft ?? now;
  return (
    <>
      <input
        ref={box}
        type="text"
        class="inline-code"
        {...data}
        aria-label={label}
        placeholder={placeholder}
        autoComplete="off"
        spellcheck={false}
        size={Math.max(14, text.length + 1)}
        value={text}
        {...nowTip(at, role, { tail: hint })}
        onInput={(ev) => setTyped({ of, text: ev.currentTarget.value, why })}
        // A drag in it selects text and moves no row.
        onMouseDown={fieldSelect.onMouseDown}
        onBlur={(ev) => ev.currentTarget.value.trim() === now && close?.()}
        onKeyDown={(ev) => {
          if (close && (ev.key === 'Escape' || (ev.key === 'Enter' && ev.currentTarget.value.trim() === now))) {
            ev.stopPropagation();
            left.current = true;
            close();
          }
          // Refused text may read now, and unchanged it has no change event.
          else if (close && ev.key === 'Enter' && why !== null) commit(ev.currentTarget.value);
          // A just-picked empty box has no change event to apply it.
          if (picked && ev.key === 'Enter' && ev.currentTarget.value.trim() === '') commit('', true);
        }}
        onChange={(ev) => commit(ev.currentTarget.value)}
      />
      {/* 334: rows keep their height: a compact note on the row's line, the reason in its hover. */}
      {why !== null && (
        <span class="inline-code-why" data-inline-why={why} {...tip(why)}><PanelLine id="programs.does_not_read" /></span>
      )}
    </>
  );
}
