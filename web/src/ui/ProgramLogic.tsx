// A program's lines: a command line's row (ProgramLine), the editors of the lines that
// aren't commands (if, build, buy land, verbs; the text editor's notes and unparsed
// lines, shown but not edited here); they are added in the Programs view's instruction list
// (Build also from the Commands panel, 348). Every
// option, value and true/false mark is the view's.

import type { ComponentChildren, LiHTMLAttributes } from 'preact';
import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { engine } from '../engine';
import type { Above, Amount, Clause, ClauseView, Cmp, Condition, ConditionView, Entry, LineHover, LineOutcome, Note, Reading, ResultView, VariableKind, Verb, VerbView, View } from '../engine';
import { capitalize, num, slotLetter, tabText } from '../format';
import { inPanelOrder, panelEntries } from './resourceOrder';
import { Bar, ResChip, commandName, lineCommand, name, PanelLine } from './common';
import { aboveText, clauseModulo, clauseValue, comparesNames, isYesNo, nameClause, otherUnit, readAbove, readingVariable, startId, readingEntries, readingGroups, sameEntry, takesModulo, textClause, withReading, yesNo } from './programEdit';
import { commandHelp, tip, buttonTip } from './helpText';
import { Grip, SlotReason } from './lineResult';
import { groupBuildings, groupTargets, type Grouped } from './pickerGroups';
import { NO_TAB, act, parseProgramText, programLineHovers, setNotice } from '../store';
import { LifePick, StartField, TextValue, TypePick, idOf, kindOf } from './variableFields';
import { multiValues, toggleMulti, toggleOrdered } from './multiTarget';
import { panelText } from '../panelText';
import { hoverHelp, nowTip, type LineAt } from './programHovers';
import { CMPS, VERB_LABELS, loadVerb, CODE, percentVerb, readingLabel, toggles, unit, verbLabel, targetWords, ALL_WORDS, allWord, targetLabel, sharesText, actText, thingLabel, lineText } from './programWords';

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
const fieldSelect = {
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

/** A number field that keeps what is being typed through redraws (the game redraws
 * every day) and sends it when the field is left or Enter is pressed. `commit` checks the text and refuses what it can't use, which then reverts.
 * A text input (`inputmode` numeric), not `type="number"`: a number input's selection
 * can't be set, so a press on its selected text would drag the text rather than select. */
function NumberField({ value, commit, ...rest }: { value: string; commit: (text: string) => void } & Record<string, unknown>) {
  const [draft, setDraft] = useState<string | null>(null);
  // Redraws after every change, so refused text goes back to the value at once.
  const [, redraw] = useState(0);
  return (
    <input
      type="text"
      inputMode="decimal"
      autoComplete="off"
      {...fieldSelect}
      {...rest}
      value={draft ?? value}
      onInput={(ev) => setDraft(ev.currentTarget.value)}
      onChange={(ev) => {
        const text = ev.currentTarget.value.trim();
        setDraft(null);
        redraw((n) => n + 1);
        commit(text);
      }}
      onBlur={() => setDraft(null)}
    />
  );
}

/** A line's "up to" box: a whole number from 1, or empty (`null`) for no limit; anything
 * else reverts (a variable's name, set in Text, shows as it is). */
function UpTo({ at, value, title, set }: { at?: LineAt; value: number | string | null | undefined; title: string; set: (n: number | null) => void }) {
  return (
    <label class="up-to" {...nowTip(at, 'up_to', { tail: title })}>
      up to
      <NumberField
        inputMode="numeric"
        placeholder="any"
        aria-label="Up to"
        value={value == null ? '' : String(value)}
        commit={(text) => {
          if (text === '') set(null);
          else if (/^\d{1,9}$/.test(text) && Number(text) >= 1) set(Number(text));
        }}
      />
    </label>
  );
}

/** (523) `research cheapest`'s "below" box: a whole number from 1, or empty (`null`) for any price;
 * anything else reverts. Its hover: the item the line would buy now. */
function Below({ at, value, set }: { at?: LineAt; value: number | null; set: (n: number | null) => void }) {
  return (
    <label class="up-to" {...nowTip(at, 'thing', { tail: panelText('programs.whole_from_1') })}>
      below
      <NumberField
        inputMode="numeric"
        size={5}
        placeholder="any"
        aria-label="Below"
        value={value === null ? '' : String(value)}
        commit={(text) => {
          if (text === '') set(null);
          else if (/^\d{1,9}$/.test(text) && Number(text) >= 1) set(Number(text));
        }}
      />
    </label>
  );
}

/** (561) A Load Pads line's "above" box: `100`, `25%`, or empty (`null`) for no reserve; anything
 * else reverts (a variable's name, set in Text, shows as it is). */
function Reserve({ at, value, set }: { at: LineAt; value: Above | null; set: (above: Above | null) => void }) {
  return (
    <label class="up-to" {...nowTip(at, 'up_to', { tail: panelText('programs.above_field') })}>
      above
      <NumberField
        inputMode="text"
        size={5}
        placeholder="–"
        aria-label="Above"
        data-testid="load-above"
        value={value === null ? '' : aboveText(value)}
        commit={(text) => {
          const above = readAbove(text);
          if (above !== undefined) set(above);
        }}
      />
    </label>
  );
}

/** `e` with its `up_to` set to `n`; null drops it. */
function withUpTo<E extends { up_to?: number | string | null }>(e: E, n: number | null): E {
  const { up_to: _, ...rest } = e;
  return (n === null ? rest : { ...e, up_to: n }) as E;
}

/** (487) The right side of a comparison of names (`GOOD = titanium`): the names its type holds,
 * then the other variables of that type. */
function NamePick({ v, c, kind, set }: { v: View; c: Clause; kind: VariableKind; set: (c: Clause) => void }) {
  const choices = v.variable_types.find((t) => t.kind === kind)?.choices ?? [];
  const others = v.variables.filter((x) => x.kind === kind && !(c.reading.kind === 'variable' && c.reading.name === x.name));
  const now = c.name ?? c.var ?? '';
  const listed = choices.some((o) => o.value === now) || others.some((x) => x.name === now);
  return (
    <select aria-label="Name" data-testid="clause-name" value={now} onChange={(ev) => set(nameClause(c.reading, ev.currentTarget.value))}>
      {!listed && <option value={now}>{thingLabel(v, now)}</option>}
      {choices.map((o) => (
        <option key={o.value} value={o.value}>
          {o.label}
        </option>
      ))}
      {others.length > 0 && (
        <optgroup label="Variables">
          {others.map((x) => (
            <option key={x.name} value={x.name}>
              {x.name}
            </option>
          ))}
        </optgroup>
      )}
    </select>
  );
}

/** (616) What a text's box takes in a Blocks row: a row's field, as wide as its text up to a limit. */
const textField = (text: string) => ({ ...fieldSelect, style: { width: `${Math.min(24, Math.max(8, text.length + 2))}ch` } });

/** The text pick's entry for a typed text, not another variable. */
const TYPED = ' text';

/** (616) The right side of a comparison of texts (`GOAL = "max ideology"`): a text box, or another text
 * variable, picked where there is one. */
function TextPick({ v, c, set }: { v: View; c: Clause; set: (c: Clause) => void }) {
  const others = v.variables.filter((x) => x.kind === 'text' && !(c.reading.kind === 'variable' && c.reading.name === x.name)).map((x) => x.name);
  const held = readingVariable(c.reading, v.variables);
  if (c.var && !others.includes(c.var)) others.push(c.var);
  return (
    <>
      {others.length > 0 && (
        <select
          aria-label="Text"
          data-testid="clause-text-of"
          value={c.var ?? TYPED}
          onChange={(ev) => {
            const to = ev.currentTarget.value;
            set(to === TYPED ? textClause(c.reading, held ? startId(held) : '') : nameClause(c.reading, to));
          }}
        >
          <option value={TYPED}>Text</option>
          <optgroup label="Variables">
            {others.map((x) => (
              <option key={x} value={x}>
                {x}
              </option>
            ))}
          </optgroup>
        </select>
      )}
      {!c.var && <TextValue field={textField(c.text ?? '')} value={c.text ?? ''} label="Text" cls="clause-text" set={(text) => set(textClause(c.reading, text))} />}
    </>
  );
}

/** The comparison list's entry that puts a resource's name on the right, not a number. */
const NAMED = 'name';

/** One clause: `<reading> [% N] <op> <number>[%]`, `op` one of `>`, `<`, `>=`, `<=`, `=`;
 * the `% N` field on run day, run number and timeline once Metaprogramming is researched (293; 452).
 * (487) A variable that holds a name compares with one, by `=`. */
function ClauseEdit({ v, c, now, set, at: line, role }: { v: View; c: Clause; now?: ClauseView; set: (c: Clause) => void; at?: LineAt; role: 'clause0' | 'clause1' }) {
  const entries = readingEntries(v, c.reading, (r) => readingLabel(v, r));
  const at = entries.findIndex((en) => en.readings.some((o) => sameEntry(o.reading, c.reading)));
  const entry = entries[at];
  const thing = entry?.group ? entry.readings.findIndex((o) => sameEntry(o.reading, c.reading)) : -1;
  // 512: a variable alone on the left says its own value.
  const part = c.reading.kind === 'variable' && !c.modulo && !c.modulo_var ? `variable=${c.reading.name}` : role;
  const pick = (reading: Reading) => set(withReading(c, reading, v.variables));
  // 487: a comparison of names, and the variable alone on its left.
  const kind = comparesNames(c, v.variables);
  const held = readingVariable(c.reading, v.variables);
  // The variables a number box takes by name (`credits < RESERVE`, `% CYCLE`).
  const names = v.variables.filter((x) => x.kind === 'number').map((x) => x.name);
  // What the number box takes.
  const takesOf: Partial<Record<Reading['kind'], string>> = {
    percent: panelText('programs.percent_of_cap'),
    per_day: panelText('programs.per_day'),
    alert_level: panelText('programs.percent_of_alert'),
    demand: panelText('programs.percent_demand'),
  };
  const takes = `${takesOf[c.reading.kind] ?? panelText('programs.an_amount')}${names.length > 0 ? panelText('programs.or_variable') : ''}`;
  // Refused text reverts (NumberField redraws to the value).
  const apply = (next: Clause | null) => next && set(next);
  return (
    <span class="clause">
      <select
        aria-label="Reading"
        // 512: what it reads now, as in Text (its name too: a long one is cut at narrow widths).
        {...nowTip(line, part, { otherwise: entry?.label })}
        value={String(at)}
        onChange={(ev) => pick(entries[Number(ev.currentTarget.value)].readings[0].reading)}
      >
        {/* 431: under the list's titles (Resources, Capacity, Markets), the engine's. */}
        {readingGroups(entries).map((g) => {
          const options = g.items.map(({ entry: en, at: i }) => (
            <option key={i} value={String(i)} {...grayed(en.readings.every((o) => o.unavailable))}>
              {en.label}
            </option>
          ));
          return g.title ? (
            <optgroup key={g.title} label={g.title} data-reading-title={g.title}>
              {options}
            </optgroup>
          ) : (
            options
          );
        })}
      </select>
      {entry?.group && (
        // 295: a per-thing gauge's thing (a resource's daily rate, a building's count owned).
        <select aria-label={entry.group} {...nowTip(line, part, { otherwise: entry.readings[thing]?.item ?? undefined })} value={String(thing)} onChange={(ev) => pick(entry.readings[Number(ev.currentTarget.value)].reading)}>
          {entry.readings.map((o, i) => (
            <option key={i} value={String(i)} {...grayed(o.unavailable)}>
              {o.item ?? o.label}
            </option>
          ))}
        </select>
      )}
      {takesModulo(c.reading) && (v.meta_open || c.modulo || c.modulo_var) && (
        <label class="modulo" {...nowTip(line, part, { tail: panelText('programs.remainder') })}>
          %
          <NumberField
            inputMode="text"
            size={2}
            placeholder="–"
            aria-label={panelText('programs.remainder_by')}
            value={c.modulo_var ?? (c.modulo ? String(c.modulo) : '')}
            commit={(text) => apply(clauseModulo(c, text, names))}
          />
        </label>
      )}
      {isYesNo(c.reading) ? (
        // 472: a yes-or-no reading's choice, in place of the comparison and number.
        <select aria-label={panelText('programs.yes_or_no')} value={Number(c.value) !== 0 ? 'yes' : 'no'} onChange={(ev) => set(yesNo(c.reading, ev.currentTarget.value === 'yes'))}>
          <option value="yes">{c.reading.kind}</option>
          <option value="no">not {c.reading.kind}</option>
        </select>
      ) : (
        <>
          <select
            aria-label="Comparison"
            value={kind ? NAMED : c.cmp}
            onChange={(ev) => {
              const to = ev.currentTarget.value;
              if (to === NAMED) set(held?.kind === 'text' ? textClause(c.reading, startId(held)) : nameClause(c.reading, held ? startId(held) : ''));
              else set({ ...(kind ? withReading(c, c.reading, v.variables) : c), cmp: to as Cmp });
            }}
          >
            {/* 487: names compare by `=` alone; a resource variable by its stock too. */}
            {(!kind || kind === 'resource') &&
              CMPS.map(([k, word]) => (
                <option key={k} value={k}>
                  {word}
                </option>
              ))}
            {(kind || held?.kind === 'resource') && <option value={NAMED}>{kind && kind !== 'resource' ? '=' : '= name'}</option>}
          </select>
          {kind === 'text' ? (
            <TextPick v={v} c={c} set={set} />
          ) : kind ? (
            <NamePick v={v} c={c} kind={kind} set={set} />
          ) : (
          <NumberField
            aria-label="Number"
            inputMode="text"
            size={c.var ? Math.max(4, c.var.length) : undefined}
            // 512: a variable's value now, as in Text, over what the box takes.
            {...(c.var ? nowTip(line, `variable=${c.var}`, { tail: takes }) : { title: takes })}
            // The engine's "500.000000" as 500; a variable by its name.
            value={c.var ?? String(Number(c.value))}
            // The same number written another way ("06", "500.0") is no edit.
            commit={(text) => apply(clauseValue(c, text, names))}
          />
          )}
          {kind ? null : toggles(v, c.reading) ? (
            <button
              type="button"
              class="unit unit-toggle"
              data-unit-toggle
              aria-label="Unit"
              {...tip(c.reading.kind === 'percent' ? panelText('programs.unit_to_amount') : panelText('programs.unit_to_percent'))}
              onClick={() => set({ ...c, reading: otherUnit(c.reading) })}
            >
              {c.reading.kind === 'percent' ? '%' : 'amt'}
            </button>
          ) : (
            unit(c.reading) && (
              <span class="unit" data-unit>
                {unit(c.reading)}
              </span>
            )
          )}
        </>
      )}
      {now && (
        // 388: a small filled box, dark green true, dark red false (the value in its hover).
        <span
          class={`cond-now ${now.holds ? 'is-true' : 'is-false'}`}
          data-cond-now={now.holds ? 'true' : 'false'}
          role="img"
          aria-label={now.holds ? 'true' : 'false'}
          {...nowTip(line, part, { head: now.holds ? 'True' : 'False' })}
        />
      )}
    </span>
  );
}

function ConditionEdit({ v, when, now, set, at }: { v: View; when: Condition; now: ConditionView | null; set: (c: Condition) => void; at?: LineAt }) {
  const rest = when.rest;
  return (
    <>
      <ClauseEdit at={at} role="clause0" v={v} c={when.first} now={now?.clauses[0]} set={(first) => set({ ...when, first })} />
      <select
        aria-label="Join"
        class="join"
        value={rest?.join ?? ''}
        onChange={(ev) => {
          const join = ev.currentTarget.value as 'and' | 'or' | '';
          set({ ...when, rest: join === '' ? null : { join, clause: rest?.clause ?? when.first } });
        }}
      >
        <option value="">…</option>
        <option value="and">and</option>
        <option value="or">or</option>
      </select>
      {rest && <ClauseEdit at={at} role="clause1" v={v} c={rest.clause} now={now?.clauses[1]} set={(clause) => set({ ...when, rest: { ...rest, clause } })} />}
    </>
  );
}

/**
 * One command line's row: its chips and name, progress bar, count −/+ and why it failed.
 * The caller (ProgramLines.tsx) gives what it shares with the logic lines: the row's
 * class, drag handlers, tooltip tail (`ranText`) and indent button. A reason is a compact
 * slot after the name (334; 340: the right column too), so the row keeps its height.
 */
export function ProgramLine(props: {
  v: View;
  /** (512) The program the line is in. */
  program: number;
  e: Extract<Entry, { op: 'command' }>;
  i: number;
  outcome: LineOutcome | null;
  /** Framed: the next line to run. */
  current: boolean;
  /** Runs done of the current line. */
  step: number;
  /** The reason in the row's slot, and its color: its lock, or (543) the trouble of its last run,
   * kept until it runs again. */
  slot: { note: Note; tone: string } | null;
  /** (413) Its last result this pass: the grip's tint and hover. */
  result: ResultView | null;
  /** Why the line isn't unlocked this run (the view's `locked`), if so. */
  locked: string | null;
  /** (401) The hover card's Locked line: the command's own wait, else `locked`. */
  cardLocked: string | null;
  ranText: string;
  rowClass: string;
  drag: LiHTMLAttributes<HTMLLIElement>;
  indent: ComponentChildren;
  /** Blocks mode: the run gutter, first in the row. */
  gutter?: ComponentChildren;
  /** Blocks mode: the repeat count is a number field, first (`4x sell cloud compute`). */
  setCount?: (n: number) => void;
  /** Blocks mode, a command with targets (351: Promote): the target is a dropdown. */
  setTarget?: (target: string) => void;
  /** Blocks mode, a command of a family (393: Fund, Overclock): the command is a dropdown. */
  setCommand?: (command: string) => void;
  /** Blocks mode, a Fund command (431): its `up to rank K` is a number field (null: none). */
  setRank?: (rank: number | null) => void;
  /** Blocks mode, Load Pads (561): its `above` is a field (null: none). */
  setAbove?: (above: Above | null) => void;
  /** (431) A Fund line's `up to rank K` is held now: the row's `target-met` tint, as an
   * `up to N` line's. */
  targetMet?: boolean;
  bump: (by: number) => void;
  remove: () => void;
}) {
  const at = { program: props.program, line: props.i };
  const { v, e, i, outcome, current, step, slot, ranText, rowClass, drag, indent, gutter, setCount, setTarget, setCommand, setRank, setAbove, bump, remove } = props;
  const frac = current && step > 0 ? step / e.count : outcome ? 1 : 0;
  // 351: a parameterized command's line (Buy, Promote) runs its target's row; the row's id
  // keys its card and the scripts' `data-command`.
  const command = lineCommand(v, e);
  const id = command?.id ?? e.command;
  // 393: a pad line's goods (`set pads`'s, the traded ones), once program logic is open.
  const goods = (command?.pads && v.program_logic && v.verbs.find((x) => x.verb === 'set_pads')?.targets) || null;
  // 334 (P1): the reason in full, for the row's hover and the name's (its card is the
  // nearest). 344: both hovers are the command's card (`commandHelp`), its costs and gains as
  // the Commands panel draws them, each run and for the line's repeat count.
  // 401: the view's reason ("requires X") is the card's last line, "Locked: requires X".
  // 468: the row's and the name's hover say the same: the line's last result this pass.
  const said = `${ranText}.`;
  return (
    <li
      class={`${rowClass}${slot?.note.over_cap ? ' over-cap' : ''}${props.targetMet ? ' target-met' : ''}`}
      data-target-met={props.targetMet ? '' : undefined}
      data-line={i}
      data-command={id}
      {...drag}
      // The name can be cut short at narrow widths: the card's title carries it whole.
      // 512: what it sells or buys, as in Text, under the status.
      {...commandHelp(id, e.count, said, props.cardLocked)}
      {...nowTip(at, 'thing')}
    >
      {gutter}
      <Grip result={props.result} said={ranText} />
      {setCount && (
        <label class="repeat-count" {...tip(panelText('programs.repeat'))}>
          <NumberField
            inputMode="numeric"
            aria-label={panelText('programs.repeat_count')}
            data-testid="repeat-count"
            value={String(e.count)}
            commit={(text) => {
              if (/^\d{1,9}$/.test(text) && Number(text) >= 1) setCount(Number(text));
            }}
          />
          x
        </label>
      )}
      {/* The current line is marked by its frame (style.css `.line.current`), never by
          text in the name, so no line's text moves as the pointer walks. */}
      {/* Cut short in a narrow right column ("Sell Cloud Compute (x…"): the card has it
          whole, with the command's flows (as the row's). */}
      <span class="line-main" {...commandHelp(id, e.count, said, props.cardLocked)} {...nowTip(at, 'thing')}>
        <span class="line-name">
          {panelEntries(v.resources, command?.produces ?? {}).map(([res]) => (
            <ResChip key={res} v={v} id={res} />
          ))}{' '}
          {setTarget && command?.group && command.verb ? (
            <>
              {command.verb}{' '}
              <select
                aria-label={`${command.verb} target`}
                data-testid="line-target"
                value={command.target_id ?? ''}
                onClick={(ev) => ev.stopPropagation()}
                onChange={(ev) => setTarget(ev.currentTarget.value)}
              >
                {v.commands
                  .filter((x) => x.group === command.group && x.target_id && (x.known || x.id === command.id))
                  .map((x) => (
                    <option key={x.id} value={x.target_id ?? ''} {...grayed(!x.unlocked)}>
                      {x.target ?? x.name}
                    </option>
                  ))}
              </select>
            </>
          ) : setTarget && command?.pads && (goods || e.target) ? (
            // 393: `load pads [good]`: every pad, or one good's.
            <>
              {command.name}{' '}
              <select
                aria-label={`${command.name} good`}
                {...(e.target ? nowTip(at, 'good') : {})}
                data-testid="line-target"
                value={e.target ?? ''}
                onClick={(ev) => ev.stopPropagation()}
                onChange={(ev) => setTarget(ev.currentTarget.value)}
              >
                <option value="">all</option>
                {(goods ?? [{ value: e.target ?? '', label: name(v, e.target ?? '') }]).map((x) => (
                  <option key={x.value} value={x.value}>
                    {x.label}
                  </option>
                ))}
              </select>
            </>
          ) : setCommand && command?.verb && !command.group ? (
            // 393: a family's commands (Fund, Overclock) are one line shape: the target picks the command.
            <>
              {command.verb}{' '}
              <select
                aria-label={`${command.verb} target`}
                data-testid="line-target"
                value={command.id}
                onClick={(ev) => ev.stopPropagation()}
                onChange={(ev) => setCommand(ev.currentTarget.value)}
              >
                {v.commands
                  .filter((x) => x.verb === command.verb && !x.group && (x.known || x.id === command.id))
                  .map((x) => (
                    <option key={x.id} value={x.id} {...grayed(!x.unlocked)}>
                      {x.target ?? x.name}
                    </option>
                  ))}
              </select>
            </>
          ) : setCount ? (
            commandName(v, e)
          ) : (
            `${commandName(v, e)}${e.up_to_rank != null ? ` ${panelText('programs.up_to_rank', { rank: e.up_to_rank })}` : ''}${e.above ? ` above ${aboveText(e.above)}` : ''} (x${e.count})`
          )}
          {setAbove && command?.id === 'load_pads' && (v.program_logic || e.above) && <Reserve at={at} value={e.above ?? null} set={setAbove} />}
          {setRank && command?.rank_target && (
            // 431: `fund <axis> up to rank K`: empty funds every time.
            <label class="up-to" {...nowTip(at, 'up_to', { tail: panelText('programs.up_to_rank_help') })}><PanelLine id="programs.up_to_rank_label" /><NumberField
                inputMode="text"
                size={3}
                placeholder="–"
                aria-label={panelText('programs.up_to_rank_name')}
                data-testid="up-to-rank"
                value={e.up_to_rank == null ? '' : String(e.up_to_rank)}
                commit={(text) => {
                  const t = text.replace('\u2212', '-');
                  if (t === '') setRank(null);
                  else if (/^-?\d{1,6}$/.test(t)) setRank(Number(t));
                }}
              />
            </label>
          )}
        </span>
        {/* 334 (P1; 340: the right column too): a reason stays on the row's line, compact,
            in its own slot beside the name (the name's ellipsis never cuts it); the hover has
            it whole. */}
        {slot && (
          <span class={`line-status ${slot.tone}`} data-line-why>
            {'· '}
            <SlotReason v={v} note={slot.note} />
          </span>
        )}
      </span>
      <Bar frac={frac} tone={outcome === 'failed' ? 'red' : outcome === 'skipped' ? 'gray' : 'green'} />
      {!setCount && (
        <>
          <button type="button" class="tiny" disabled={e.count <= 1} onClick={() => bump(-1)}>
            −
          </button>
          <button type="button" class="tiny" onClick={() => bump(1)}>
            +
          </button>
        </>
      )}
      <span class="line-buttons">
        {indent}
        <button type="button" class="tiny" {...buttonTip('Remove')} onClick={remove}>
          ×
        </button>
      </span>
    </li>
  );
}

/** (376) An option known this career (495: or named by a panel) but not available now: grayed, still
 * choosable (a line naming it is passed over or fails as any line it can't carry out). */
export function grayed(off: boolean | undefined): { class?: string; title?: string } {
  return off ? { class: 'unavailable', title: panelText('programs.not_available') } : {};
}

/** (524) A `var` line: its name, then the Variables panel's fields. The type is picked here only on
 * the line that gives the variable: another program's must hold the same type. */
function DeclareLine({ v, e, set, at }: { v: View; e: Extract<Entry, { op: 'var' }>; set: (e: Entry) => void; at?: LineAt }) {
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

/** The editor of one non-command line (the row's grip and buttons are the caller's). `at`: the
 * line it is, for what its parts say now (512). */
export function LogicBody({ v, e, now, set, at }: { v: View; e: Entry; now: ConditionView | null; set: (e: Entry) => void; at?: LineAt }) {
  switch (e.op) {
    case 'if':
    case 'else_if':
    case 'while':
      // 438: an `else if`'s condition is edited as an `if`'s.
      return (
        <span class="line-logic" data-holds={now ? String(now.holds) : undefined}>
          <b {...nowTip(at, 'if')}>{e.op === 'if' ? 'If' : e.op === 'else_if' ? 'Else if' : 'While'}</b>
          <ConditionEdit at={at} v={v} when={e.when} now={now} set={(when) => set({ ...e, when })} />
        </span>
      );
    case 'else':
      return (
        <span class="line-logic">
          <b>Else</b>
        </span>
      );
    case 'continue':
    case 'break':
    case 'breakpoint':
      // 416, 463: free, and nothing to edit.
      return (
        <span class="line-logic">
          <b>{lineText(v, e)}</b>
        </span>
      );
    case 'until_done':
      return (
        <span class="line-logic">
          <b>Until done</b>
        </span>
      );
    case 'build': {
      // 376: every building unlocked this career, grayed while locked this run.
      const options = v.buildings.filter((b) => b.known || b.id === e.building);
      return (
        <span class="line-logic">
          <b>Build</b>
          <select aria-label="Building" value={e.building} onChange={(ev) => set({ ...e, building: ev.currentTarget.value })}>
            {/* 402: under the Buildings panel's section headings, in its order. */}
            <GroupedOptions
              list={groupBuildings(v, options)}
              option={(b) => (
                <option key={b.id} value={b.id} {...grayed(!b.unlocked)}>
                  {b.name}
                </option>
              )}
            />
          </select>
          <UpTo
            at={at}
            value={e.up_to}
            title={panelText('programs.build_up_to')}
            set={(n) => set({ ...e, up_to: n })}
          />
        </span>
      );
    }
    case 'buy_land':
      return (
        <span class="line-logic">
          <b>Buy Land</b>
          {/* 388: as Build's, the land owned in all. */}
          <UpTo
            at={at}
            value={e.up_to}
            title={panelText('programs.land_up_to')}
            set={(n) => set(withUpTo(e, n))}
          />
          <span class="muted">
            {num(v.land_price)} {name(v, 'credits')}
          </span>
        </span>
      );
    case 'act':
      return <ActEdit at={at} v={v} e={e} set={set} />;
    case 'assign':
      return (
        <span class="line-logic">
          <b>{VERB_LABELS.assign_processors}</b>
          <ReadField
            data-assign-tabs
            at={at}
            role="all_words"
            label={panelText('programs.tabs_and_processors')}
            placeholder="E 1, C all"
            hint={panelText('programs.assign_tabs')}
            now={sharesText(e)}
            of={sharesText(e)}
            read={(text) => readAlone(`assign processors ${text}`, e.depth)}
            set={set}
          />
        </span>
      );
    case 'note':
      // A `#` comment: shown, never run; its text edited in place.
      return (
        <span class="line-logic line-note" data-note>
          #
          <NoteField text={e.text} commit={(text) => set({ ...e, text })} />
        </span>
      );
    case 'unparsed':
      // A text-editor line that doesn't parse, kept as typed until fixed there.
      return (
        <span class="line-logic line-unparsed" data-unparsed>
          <b>unparsed:</b> <code>{e.text}</code>
        </span>
      );
    case 'var':
      // Keyed: another `var` line taking this row starts its fields afresh.
      return <DeclareLine key={e.name} v={v} e={e} set={set} at={at} />;
    case 'set':
    case 'list':
    case 'lookup':
      return <VariableLine v={v} at={at} text={lineText(v, e)} set={set} />;
    case 'command':
      return null;
  }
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
function readAlone(text: string, depth: number | undefined): Read {
  const parsed = parseProgramText(text, NO_TAB);
  const line = parsed.lines[0];
  const entry = line?.entry != null ? parsed.entries[line.entry] : undefined;
  if (!entry || line.status === 'red' || (entry.op !== 'act' && entry.op !== 'assign')) return { why: line?.reason ?? null };
  return { entry: { ...entry, ...(depth ? { depth } : {}) } };
}

/** A note's text: kept through the daily redraws, sent when left or on Enter. */
function NoteField({ text, commit }: { text: string; commit: (text: string) => void }) {
  const [draft, setDraft] = useState<string | null>(null);
  return (
    <input
      type="text"
      class="note-field"
      aria-label="Note"
      placeholder="a note"
      value={draft ?? text}
      onInput={(ev) => setDraft(ev.currentTarget.value)}
      onChange={(ev) => {
        setDraft(null);
        if (ev.currentTarget.value !== text) commit(ev.currentTarget.value);
      }}
    />
  );
}

/** A fresh `act` line for `verb`: its first target and its default amount. */
export function newAct(v: View, verb: Verb): Extract<Entry, { op: 'act' }> {
  const spec = v.verbs.find((x) => x.verb === verb);
  const target = spec?.targets?.[0]?.value ?? null;
  // `pay atlas` starts with no amount: all of new Insight (477).
  const amount: Amount | null =
    spec?.amount === 'count'
      ? { n: 1 }
      : spec?.amount === 'n_or_all'
        ? 'all'
        : spec?.amount === 'percent' && verb !== 'pay_atlas'
          ? { n: 0 }
          : spec?.amount === 'speed'
            ? { n: 10 }
            : null;
  return { op: 'act', verb, target, tab: spec?.tab ? 0 : null, amount };
}

/** (402) A dropdown's options under `<optgroup>` headings: the ungrouped first. */
function GroupedOptions<T>({ list, option }: { list: Grouped<T>; option: (item: T) => ComponentChildren }) {
  return (
    <>
      {list.loose.map(option)}
      {list.groups.map((g) => (
        <optgroup key={g.label} label={g.label}>
          {g.items.map(option)}
        </optgroup>
      ))}
    </>
  );
}

/** (410) Inline code's text box (`introspect; fund nationalists`): Enter or leaving it reads
 * the code as the engine reads `load {<code>} into <tab>`. Code that reads becomes the row;
 * code that doesn't stays in the box, "doesn't read" beside it, the engine's reason its hover.
 * (491) An empty box is `load {}`, which clears the tab: just picked, only Enter applies it. */
function CodeField({ at, e, set }: { at?: LineAt; e: Extract<Entry, { op: 'act' }>; set: (e: Entry) => void }) {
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
function ReadField({ at, role, label, placeholder, hint, now, of, read, picked, close, set, ...data }: {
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

/** (420) A multi verb's target (`focus`): one toggle per choice, the ticked ones the line's
 * target; the last one ticked stays (the line names at least one). A named thing the list
 * lacks (not on offer now) shows first, ticked. (560) `ordered` (`prioritize`): the ticked ones
 * come first, in the line's order, and a click adds one after them. */
function MultiTarget({ v, e, targets, ordered, set }: { ordered: boolean; v: View; e: Extract<Entry, { op: 'act' }>; targets: { value: string; label: string; unavailable?: boolean }[]; set: (e: Entry) => void }) {
  const named = multiValues(e.target);
  const extra = named.filter((x) => !targets.some((t) => t.value === x)).map((x) => ({ value: x, label: targetWords(v, x), unavailable: true }));
  const order = targets.map((t) => t.value);
  const all = [...extra, ...targets];
  const chips = ordered ? [...named.flatMap((x) => all.find((t) => t.value === x) ?? []), ...all.filter((t) => !named.includes(t.value))] : all;
  return (
    <span class="multi-target" role="group" aria-label="Target" data-multi-target={named.join(',')}>
      {chips.map((t) => {
        const on = named.includes(t.value);
        const next = ordered ? toggleOrdered(e.target, t.value) : toggleMulti(order, e.target, t.value);
        return (
          <button
            key={t.value}
            type="button"
            class={`multi-chip${on ? ' on' : ''}${t.unavailable ? ' unavailable' : ''}`}
            aria-pressed={on}
            data-value={t.value}
            {...buttonTip(next === null ? panelText('programs.names_one') : t.unavailable ? panelText('programs.not_available') : on ? panelText('programs.leave_out', { label: t.label }) : ordered ? panelText('programs.add_last', { label: t.label }) : panelText('programs.add_one', { label: t.label }))}
            onClick={() => next !== null && set({ ...e, target: next })}
          >
            {t.label}
          </button>
        );
      })}
    </span>
  );
}

/** What a verb's amount takes. */
function amountHelp(e: Extract<Entry, { op: 'act' }>, amount: VerbView['amount']): string {
  if (amount === 'count') return panelText(e.target ? 'programs.pads_exact' : 'programs.pads_each');
  if (e.verb === 'pay_atlas') return panelText('programs.atlas_percent');
  if (amount === 'percent') return panelText('programs.funnel_percent');
  if (e.verb === 'run') return panelText('programs.run_count');
  if (e.verb === 'fund') return e.resource ? panelText('programs.fund_a_day') : panelText('programs.fund_each_a_day');
  return panelText('programs.whole_or_all');
}

/** The one editor of every verb: `<verb> <target> [tab] [amount]`, each slot a dropdown or a
 * number as the view's verb list says. */
function ActEdit({ v, e, set, at }: { v: View; e: Extract<Entry, { op: 'act' }>; set: (e: Entry) => void; at?: LineAt }) {
  // 410: an inline load edits as the Load row, its picker on "code…" with a text box.
  const inline = e.verb === 'load_inline';
  // 493: kept as what the line named then, so the box never shows over another line taking the row.
  const [coding, setCoding] = useState<string | null>(null);
  const code = inline || (coding === (e.target ?? '') && e.verb === 'load_program');
  const spec = v.verbs.find((x) => x.verb === (inline ? 'load_program' : e.verb));
  const targets = spec?.targets ?? null;
  const known = inline || !e.target || targets?.some((t) => t.value === e.target);
  // A line whose verb isn't on offer now (locked, kept amber) shows its target as words.
  const options: { value: string; label: string; unavailable?: boolean }[] | null =
    targets && !known && e.target ? [{ value: e.target, label: targetLabel(v, spec, e.verb, e.target) }, ...targets] : targets;
  const verbs = spec ? v.verbs : [{ verb: e.verb, label: verbLabel(v, e.verb), targets: null }, ...v.verbs];
  const amountText = e.amount == null ? '' : e.amount === 'all' ? allWord(e.verb) : String(e.amount.n);
  // 470: the costs of the Fund line's project; one the project's choice doesn't list stays shown.
  const costs = inPanelOrder(v.resources, targets?.find((t) => t.value === e.target)?.costs ?? [], (id) => id);
  const resources = e.resource && !costs.includes(e.resource) ? [e.resource, ...costs] : costs;
  const rest = spec ? '' : actText(v, e).slice(verbLabel(v, e.verb).length).trim();
  return (
    <span class="line-logic" data-verb={e.verb}>
      <select aria-label="Verb" value={inline && spec ? 'load_program' : e.verb} onChange={(ev) => {
          setCoding(null);
          set({ ...newAct(v, ev.currentTarget.value as Verb), ...(e.depth ? { depth: e.depth } : {}) });
        }}>
        {/* A verb with nothing to name yet (Fund with no open project) would make a line the
            engine refuses: offered, not pickable. (391: Load with an empty library names its
            placeholder, so it is pickable.) */}
        {verbs.map((x) => {
          const none = !!x.targets && x.targets.length === 0 && x.verb !== e.verb;
          return (
            <option key={x.verb} value={x.verb} disabled={none}>
              {x.label}
              {none ? ` ${panelText('programs.nothing_to_name')}` : ''}
            </option>
          );
        })}
      </select>
      {options && spec?.multi && <MultiTarget v={v} e={e} targets={targets ?? []} ordered={!!spec.ordered} set={set} />}
      {options && !spec?.multi && (
        <select
          aria-label="Target"
          {...(e.verb === 'set_pads' || e.verb === 'set_mass_driver' ? nowTip(at, 'good') : e.target === 'cheapest' && e.amount != null ? nowTip(at, 'thing') : {})}
          value={code ? CODE : e.target ?? ''}
          onChange={(ev) => {
            const value = ev.currentTarget.value;
            // 410: "code…" shows the text box; the line changes once its code reads.
            if (value === CODE) return setCoding(e.target ?? '');
            setCoding(null);
            // 466: a project built only once takes no `up to`. 470: a cost the new project lacks goes.
            const { up_to: upTo, resource, ...line } = e;
            const to = targets?.find((t) => t.value === value);
            // 523: `below N` stays with `cheapest` alone.
            const kept = { ...(upTo != null && to?.up_to ? { up_to: upTo } : {}), ...(resource && to?.costs?.includes(resource) ? { resource } : {}), ...(e.verb === 'research' && !to?.below ? { amount: null } : {}) };
            set({ ...line, ...kept, verb: inline ? 'load_program' : e.verb, target: value === '' ? null : value });
          }}
        >
          {/* 569: every good, `set pads all N`. */}
          {e.verb === 'set_pads' && <option value="">all</option>}
          {/* 402: Research's and Fund's choices under their panel's headings. */}
          <GroupedOptions
            list={groupTargets(v, e.verb, options)}
            option={(t) => (
              <option key={t.value} value={t.value} {...grayed(t.unavailable)}>
                {t.label}
              </option>
            )}
          />
          {loadVerb(e.verb) && <option value={CODE}>code…</option>}
        </select>
      )}
      {spec && resources.length > 0 && (
        // 470: every cost, or one of the project's.
        <select
          aria-label="Resource"
          data-testid="fund-resource"
          {...tip(
            e.resource
              ? panelText('programs.fund_one_cost')
              : panelText('programs.fund_every_cost'),
          )}
          value={e.resource ?? ''}
          onChange={(ev) => {
            const value = ev.currentTarget.value;
            const { resource: _, ...line } = e;
            // A line for one resource has an amount.
            set(value === '' ? line : { ...line, resource: value, amount: e.amount ?? 'all' });
          }}
        >
          <option value="">all</option>
          {resources.map((id) => (
            <option key={id} value={id}>
              {name(v, id)}
            </option>
          ))}
        </select>
      )}
      {/* 478: once its code is in, the line itself keeps the box; the row may show another line later. */}
      {code && spec && (
        <CodeField
          at={at}
          e={e}
          set={(x) => {
            setCoding(null);
            set(x);
          }}
        />
      )}
      {/* A verb not on offer: the rest of the line as its text says it. */}
      {rest && <span class="muted">{rest}</span>}
      {spec?.tab && (
        <label {...nowTip(at, 'tab')}>
          {loadVerb(e.verb) ? 'into' : ''}
          <select aria-label="Program" value={String(e.tab ?? 0)} onChange={(ev) => set({ ...e, tab: ev.currentTarget.value === 'this' ? 'this' : Number(ev.currentTarget.value) })}>
            {v.programs.map((_, i) => (
              <option key={i} value={String(i)}>
                Program {slotLetter(i)}
              </option>
            ))}
            {/* 442: the tab the line runs in, whichever that is; the row's hover says so. */}
            <option value="this">this</option>
          </select>
        </label>
      )}
      {spec && spec.amount === 'speed' && (
        // 359: `set speed`, one of the speeds the player has, or pause.
        <select aria-label="Speed" value={amountText} onChange={(ev) => set({ ...e, amount: { n: Number(ev.currentTarget.value) } })}>
          {/* A speed not open yet (a locked line, kept amber) still shows as its own. */}
          {[...(spec.speeds ?? []), ...((spec.speeds ?? []).some((x) => x.value === amountText) || !amountText ? [] : [{ value: amountText, label: `${amountText}x` }])].map((x) => (
            <option key={x.value} value={x.value}>
              {x.label}
            </option>
          ))}
        </select>
      )}
      {spec && spec.amount !== 'none' && spec.amount !== 'speed' && (
        <label class="up-to" {...nowTip(at, spec.amount === 'count' ? 'up_to' : spec.amount === 'percent' ? 'thing' : 'all', { tail: amountHelp(e, spec.amount) })}>
          {/* A draft survives the daily redraws (NumberField); refused text reverts. */}
          <NumberField
            inputMode="text"
            size={4}
            aria-label="Amount"
            placeholder={e.verb === 'pay_atlas' ? '100' : e.verb === 'fund' ? 'max' : ''}
            value={amountText}
            commit={(raw) => {
              const text = raw.toLowerCase().replace(/%$/, '');
              const least = e.verb === 'assign_processors' || e.verb === 'fund' || e.verb === 'run' || e.verb === 'set_pads' || percentVerb(e.verb) ? 0 : 1;
              if (text === '' && e.verb === 'pay_atlas') set({ ...e, amount: null });
              else if (ALL_WORDS.includes(text) && spec.amount !== 'count' && spec.amount !== 'percent') set({ ...e, amount: 'all' });
              else if (/^\d{1,9}$/.test(text) && Number(text) >= least) {
                // 466: a Fund rate of 0 stops the funding: no `up to` on it.
                const { up_to: upTo, ...line } = e;
                set({ ...line, ...(upTo != null && Number(text) > 0 ? { up_to: upTo } : {}), amount: { n: Number(text) } });
              }
            }}
          />
          {spec.amount === 'percent' ? '%' : ''}
        </label>
      )}
      {spec && targets?.find((t) => t.value === e.target)?.below && (
        // 523: `research cheapest below N`.
        <Below at={at} value={e.amount != null && e.amount !== 'all' ? e.amount.n : null} set={(n) => set({ ...e, amount: n === null ? null : { n } })} />
      )}
      {spec && (e.up_to != null || targets?.find((t) => t.value === e.target)?.up_to) && amountText !== '0' && (
        // 466: `fund <project> up to N`, on a project that can be built again (one not open yet
        // isn't among the targets, but its line may hold a count).
        <UpTo
          at={at}
          value={e.up_to}
          title={
            e.resource
              ? panelText('programs.fund_until_resource')
              : panelText('programs.fund_until')
          }
          set={(n) => set(withUpTo(e, n))}
        />
      )}
    </span>
  );
}
