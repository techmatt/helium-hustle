// A program's lines: a command line's row (ProgramLine), the editors of the lines that
// aren't commands (if, build, buy land, verbs; the text editor's notes and unparsed
// lines, shown but not edited here); they are added in the Programs view's instruction list
// (Build also from the Commands panel, 348). Every
// option, value and true/false mark is the view's.

import type { ComponentChildren, LiHTMLAttributes } from 'preact';
import { useMemo, useState } from 'preact/hooks';
import { engine } from '../engine';
import type { Amount, AtlasAction, Clause, ClauseView, Cmp, Condition, ConditionView, Entry, LineHover, LineOutcome, Reading, ResultView, Share, ShortView, VariableKind, Verb, VerbView, View } from '../engine';
import { ATLAS_ACTIONS } from './AtlasCard';
import { capitalize, num, slotLetter, tabText } from '../format';
import { inPanelOrder, panelEntries } from './resourceOrder';
import { Bar, ResChip, ShortNote, commandName, lineCommand, name, PanelLine } from './common';
import { clauseModulo, clauseValue, comparesNames, isVariable, isYesNo, nameClause, namesVariable, otherUnit, readingVariable, startId, readingEntries, readingGroups, sameEntry, takesModulo, withReading, yesNo, yesNoText } from './programEdit';
import { commandHelp, tip, buttonTip } from './helpText';
import { Grip } from './lineResult';
import { groupBuildings, groupTargets, type Grouped } from './pickerGroups';
import { parseProgramText, programLineHovers } from '../store';
import { multiValues, toggleMulti } from './multiTarget';
import { panelText } from '../panelText';
import { hoverHelp, nowTip, type LineAt } from './programHovers';

const CMPS: [Cmp, string][] = [
  ['gt', '>'],
  ['lt', '<'],
  ['ge', '>='],
  ['le', '<='],
  ['eq', '='],
];

/** Verbs' labels for a line whose verb isn't on offer now (a locked line, kept amber). */
const VERB_LABELS: Record<Verb, string> = {
  set_pads: 'Set pads',
  run: 'Run',
  set_mass_driver: 'Set mass driver',
  focus: 'Focus',
  pick: 'Pick',
  send_science: 'Send science',
  load_talents: 'Load talents',
  research: 'Research',
  load_program: 'Load',
  load_inline: 'Load',
  assign_processors: 'Assign processors',
  retire: 'Retire',
  fund: 'Fund',
  pay_atlas: 'Pay ATLAS',
  set_game_speed: 'Set speed',
};

/** (410) A `load` line: a Library program's (`load_program`) or inline code's (`load_inline`). */
function loadVerb(verb: Verb): boolean {
  return verb === 'load_program' || verb === 'load_inline';
}

/** (410) The Load row's program picker's last option: inline code, typed in a text box. */
const CODE = ' code';

/** A verb whose amount is a percent (`send science 40%`, `pay atlas 100%`). */
function percentVerb(verb: Verb): boolean {
  return verb === 'send_science' || verb === 'pay_atlas';
}

/** A reading's label: the view's while it is on offer, else built from names (a line can
 * hold a reading not shown yet). */
function readingLabel(v: View, r: Reading): string {
  const offered = v.readings.find((o) => sameEntry(o.reading, r));
  if (offered) return offered.label;
  switch (r.kind) {
    case 'amount':
    case 'percent':
      return name(v, r.resource);
    case 'free_processors':
      return 'Free processors';
    case 'free_land':
      return 'Free land';
    case 'idle_pads':
      return 'Idle pads';
    case 'returning_pads':
      return 'Returning pads';
    case 'per_day':
      return `${name(v, r.resource)} per day`;
    case 'owned':
      return `${name(v, r.building)} owned`;
    case 'run_day':
      return 'Run day';
    case 'run_number':
      return 'Run number';
    case 'timeline':
      return 'Timeline';
    case 'year':
      return 'Year';
    case 'years_to_arrival':
      return panelText('programs.years_to_arrival');
    case 'alert_level':
      return 'Alert level';
    case 'ideology_rank':
      return `${capitalize(r.axis)} rank`;
    case 'tech_level':
      return `${v.earth_tech?.tracks.find((t) => t.id === r.track && !t.hidden)?.name ?? targetWords(v, r.track)} Tech level`;
    case 'demand':
      return `${name(v, r.good)} demand`;
    case 'speculators':
      return `${name(v, r.good)} speculators`;
    case 'countdown':
      return r.adversary === 'atlas' ? 'ATLAS countdown' : 'Speculators countdown';
    case 'atlas_ask':
      return 'ATLAS ask';
    case 'atlas_next':
      return `ATLAS next ${ATLAS_ACTIONS[r.action as AtlasAction] ?? r.action.replace(/_/g, ' ')}`;
    case 'wave_target':
      return `Wave target ${name(v, r.good)}`;
    case 'researched':
      return `${targetWords(v, r.research)} researched`;
    case 'complete':
      return `${targetWords(v, r.project)} complete`;
    case 'completed':
      return `${targetWords(v, r.project)} completed`;
    case 'variable':
      return r.name;
  }
}

/** Whether a clause's reading takes the unit toggle: a capped resource (its list entry
 * is a percent), read as a percent or an amount. */
function toggles(v: View, r: Reading): boolean {
  if (r.kind === 'percent') return true;
  // 487: a resource variable, alone, is its resource's amount.
  if (r.kind === 'variable') return readingVariable(r, v.variables)?.kind === 'resource';
  return r.kind === 'amount' && v.readings.some((o) => o.reading.kind === 'percent' && sameEntry(o.reading, r));
}

/** A reading's unit, shown after its number: `%` for a fill, none for an amount or a count. */
function unit(r: Reading): string {
  return r.kind === 'percent' || r.kind === 'alert_level' || r.kind === 'demand' ? '%' : '';
}

/** The verb's display label: the view's, else its own (a verb not on offer now). */
function verbLabel(v: View, verb: Verb): string {
  return v.verbs.find((x) => x.verb === verb)?.label ?? VERB_LABELS[verb] ?? verb;
}

/** A target id in words when the view names no choice for it ("fringe_dividends" ->
 * "fringe dividends"): a locked line's track or part. */
function targetWords(v: View, id: string): string {
  const n = name(v, id);
  return n === id && !isVariable(id) ? id.replace(/_/g, ' ') : n;
}

/** A verb whose target is a name the player typed: a saved program or a talent setup. */
function namesSaved(verb: Verb): boolean {
  return verb === 'load_program' || verb === 'load_talents';
}

/** (509) The words for "as many as there are"; a line shows its one right word ([`allWord`]). */
const ALL_WORDS = ['all', 'max'];

/** The word for an `all` amount: (405) a Fund line's is `max`, its most a day. */
function allWord(verb: Verb): string {
  return verb === 'fund' ? 'max' : 'all';
}

/** (420) A verb whose target names several things (`focus industry, society`): the view's
 * `multi`, or `focus` itself while the verb isn't on offer (a locked line, kept amber). */
function multiVerb(spec: VerbView | undefined, verb: Verb): boolean {
  return spec ? !!spec.multi : verb === 'focus';
}

/** An `act` line's target in words: its choice's label, each one's for a multi target. */
function targetLabel(v: View, spec: VerbView | undefined, verb: Verb, target: string): string {
  // 425: a `focus` line whose verb isn't on offer still names its tracks (the view's `names` has none).
  const track = (id: string) => (verb === 'focus' ? v.earth_tech?.tracks.find((t) => t.id === id && !t.hidden)?.name : undefined);
  // 458: a saved program's or setup's name is the player's own words, never an id.
  const one = (id: string) => spec?.targets?.find((t) => t.value === id)?.label ?? track(id) ?? (namesSaved(verb) ? id : targetWords(v, id));
  return multiVerb(spec, verb) ? multiValues(target).map(one).join(', ') : one(target);
}

/** (509) What follows `assign processors` on a line of several tabs: `E 1, C all`. */
function sharesText(e: Extract<Entry, { op: 'assign' }>): string {
  const amount = (a: Share['amount']) => (a === 'all' ? a : 'n' in a ? String(a.n) : a.var);
  return e.shares.map((x) => `${tabText(x.tab)} ${amount(x.amount)}`).join(', ');
}

/** An `act` line as text: `<verb> <target> [amount]`, display names. */
function actText(v: View, e: Extract<Entry, { op: 'act' }>): string {
  const spec = v.verbs.find((x) => x.verb === e.verb);
  const target = e.target ? targetLabel(v, spec, e.verb, e.target) : '';
  const tab = e.tab != null ? (loadVerb(e.verb) ? `into ${tabText(e.tab)}` : tabText(e.tab)) : '';
  // 410: inline code in braces, as written.
  if (e.verb === 'load_inline') return [verbLabel(v, e.verb), `{${e.target ?? ''}}`, tab].join(' ');
  // 328: a variable standing for the amount by its name.
  const n = e.amount != null && e.amount !== 'all' ? (e.var ?? String(e.amount.n)) : '';
  const amount =
    e.amount == null
      ? ''
      : e.amount === 'all'
        ? allWord(e.verb)
        : e.verb === 'set_pads'
          ? `up to ${n}`
          : percentVerb(e.verb)
            ? `${n}%`
            : e.verb === 'set_game_speed'
              ? n === '0'
                ? 'pause'
                : `${n}x`
              : n;
  // 466: a Fund line's `up to N`.
  const upTo = e.up_to != null ? `up to ${e.up_to}` : '';
  // 470: the one cost a Fund line sets.
  const resource = e.resource ? name(v, e.resource) : '';
  return [verbLabel(v, e.verb), target, resource, tab, amount, upTo].filter((s) => s !== '').join(' ');
}

/** (487) An ideology, resource or project by name, as a variable's list has it. */
function thingLabel(v: View, id: string): string {
  return v.variable_types.flatMap((t) => t.choices).find((o) => o.value === id)?.label ?? capitalize(targetWords(v, id));
}

/** A condition as text, display names, never ids: "Energy > 50%". */
function conditionText(v: View, when: Condition): string {
  const one = (c: Clause) =>
    isYesNo(c.reading)
      ? yesNoText(readingLabel(v, c.reading), Number(c.value) !== 0)
      : `${readingLabel(v, c.reading)}${c.modulo_var ? ` % ${c.modulo_var}` : c.modulo ? ` % ${c.modulo}` : ''} ${CMPS.find(([k]) => k === c.cmp)?.[1] ?? c.cmp} ${c.name ? thingLabel(v, c.name) : (c.var ?? num(c.value, 2))}${unit(c.reading)}`;
  return when.rest ? `${one(when.first)} ${when.rest.join} ${one(when.rest.clause)}` : one(when.first);
}

/** A line as text (tooltips, the notes key). */
export function lineText(v: View, e: Entry): string {
  // 487: a line naming a variable as the Text mode writes it, as Blocks shows it.
  if (namesVariable(e)) return engine.programText([{ ...e, depth: 0 }]).trim();
  switch (e.op) {
    case 'command': {
      // 431: a Fund line's `up to rank K`.
      const what = `${commandName(v, e)}${e.up_to_rank != null ? ` ${panelText('programs.up_to_rank', { rank: e.up_to_rank })}` : ''}`;
      return e.count > 1 ? `${e.count}x ${what}` : what;
    }
    case 'build':
      return `Build ${name(v, e.building)}${e.up_to != null ? ` up to ${e.up_to}` : ''}`;
    case 'buy_land':
      return `Buy Land${e.up_to != null ? ` up to ${e.up_to}` : ''}`;
    case 'if':
      return `If ${conditionText(v, e.when)}`;
    case 'else_if':
      return `Else if ${conditionText(v, e.when)}`;
    case 'while':
      return `While ${conditionText(v, e.when)}`;
    case 'until_done':
      return 'Until done';
    case 'else':
      return 'Else';
    case 'continue':
      return 'Continue';
    case 'break':
      return 'Break';
    case 'breakpoint':
      return 'Breakpoint';
    case 'act':
      return actText(v, e);
    case 'assign':
      return `${VERB_LABELS.assign_processors} ${sharesText(e)}`;
    case 'note':
      return `# ${e.text}`;
    case 'unparsed':
      return e.text;
    case 'set':
    case 'lookup':
      return e.variable; // Never reached: it names a variable.
    case 'list':
      return e.name; // Never reached, as above.
  }
}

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
  const takes = `${takesOf[c.reading.kind] ?? 'An amount'}${names.length > 0 ? panelText('programs.or_variable') : ''}`;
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
      {takesModulo(c.reading) && (v.startup_open || c.modulo || c.modulo_var) && (
        <label class="modulo" {...nowTip(line, part, { tail: panelText('programs.remainder') })}>
          %
          <NumberField
            inputMode="text"
            size={2}
            placeholder="–"
            aria-label="Remainder by"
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
              if (to === NAMED) set(nameClause(c.reading, held ? startId(held) : ''));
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
          {kind ? (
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
  short: ShortView | null;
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
  /** (431) A Fund line's `up to rank K` is held now: the row's `target-met` tint, as an
   * `up to N` line's. */
  targetMet?: boolean;
  bump: (by: number) => void;
  remove: () => void;
}) {
  const at = { program: props.program, line: props.i };
  const { v, e, i, outcome, current, step, short, ranText, rowClass, drag, indent, gutter, setCount, setTarget, setCommand, setRank, bump, remove } = props;
  const frac = current && step > 0 ? step / e.count : outcome ? 1 : 0;
  // A failed line says why (today's last run of it); the tooltip has it in full. No
  // command runs part way (rules 43), so a line that ran has nothing to say.
  const why = outcome === 'failed' ? short : null;
  // 351: a parameterized command's line (Buy, Promote) runs its target's row; the row's id
  // keys its card and the scripts' `data-command`.
  const command = lineCommand(v, e);
  const id = command?.id ?? e.command;
  // 393: a pad line's goods (`set pads`'s, the traded ones), once program logic is open.
  const goods = (command?.pads && v.program_logic && v.verbs.find((x) => x.verb === 'set_pads')?.targets) || null;
  // A command locked again (used in an earlier run): the view's reason, or, failing
  // that, a failure with no input short.
  const lockedWhy = props.locked;
  const locked = lockedWhy !== null || (outcome === 'failed' && !why && command?.unlocked === false);
  // 340: a need over its resource's storage cap (waiting never meets it): amber.
  const over = why?.cap ?? null;
  // 334 (P1): the reason in full, for the row's hover and the name's (its card is the
  // nearest). 344: both hovers are the command's card (`commandHelp`), its costs and gains as
  // the Commands panel draws them, each run and for the line's repeat count.
  // 401: the view's reason ("requires X") is the card's last line, "Locked: requires X".
  // 468: the row's and the name's hover say the same: the line's last result this pass.
  const said = `${ranText}${locked && !lockedWhy ? panelText('programs.locked_run') : ''}.`;
  return (
    <li
      class={`${rowClass}${locked && !lockedWhy ? ' is-locked' : ''}${over !== null ? ' over-cap' : ''}${props.targetMet ? ' target-met' : ''}`}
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
      <Grip v={v} e={e} r={props.result} />
      {setCount && (
        <label class="repeat-count" {...tip(panelText('programs.repeat'))}>
          <NumberField
            inputMode="numeric"
            aria-label="Repeat count"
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
            `${commandName(v, e)}${e.up_to_rank != null ? ` ${panelText('programs.up_to_rank', { rank: e.up_to_rank })}` : ''} (x${e.count})`
          )}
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
        {(why || locked) && (
          <span class={`line-status ${why ? (over !== null ? 'over-cap' : 'why') : 'locked'}`} data-line-why>
            {'· '}
            {why ? <ShortNote v={v} s={why} compact cap={over} /> : 'locked'}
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
            label="Tabs and processors"
            placeholder="E 1, C all"
            hint={panelText('programs.assign_tabs')}
            now={sharesText(e)}
            of={sharesText(e)}
            line={(text) => `assign processors ${text}`}
            depth={e.depth}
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
    case 'set':
    case 'list':
    case 'lookup':
      return <VariableLine v={v} at={at} text={lineText(v, e)} />;
    case 'command':
      return null;
  }
}

/** (328) A line naming a program variable, or (496) a list, shown read-only in Blocks: its text as the Text
 * mode writes it; it is edited there. */
export function VariableLine({ v, text, at, locked = null }: { v: View; text: string; at?: LineAt; locked?: string | null }) {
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
      <span class="muted">{' '}<PanelLine id="programs.edit_in_text" /></span>
    </span>
  );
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
    spec?.amount === 'up_to'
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
      line={(text) => `load {${text}} into ${tabText(e.tab ?? 0)}`}
      picked={!applied}
      depth={e.depth}
      set={set}
    />
  );
}

/** A part of a line typed as text and read by the engine (410 a `load` line's code, 509 an `assign
 * processors` line's tabs): `line` makes the whole line of it, `now` is what the line holds.
 * `picked`: just picked and not yet the line's, so an empty box applies on Enter alone. */
function ReadField({ at, role, label, placeholder, hint, now, of, line: lineOf, picked, depth, set, ...data }: {
  /** (516) The line, whose words' hovers the box shows over its hint (`nowHover`'s `role`). */
  at?: LineAt;
  role: string;
  label: string;
  placeholder: string;
  hint: string;
  now: string;
  /** 493: names the line typed over: the draft is gone once another line takes the row. */
  of: string;
  line: (text: string) => string;
  picked?: boolean;
  depth?: number;
  set: (e: Entry) => void;
  'data-inline-code'?: boolean;
  'data-assign-tabs'?: boolean;
}) {
  const [typed, setTyped] = useState<{ of: string; text: string; why: string | null } | null>(null);
  const draft = typed?.of === of ? typed.text : null;
  const why = typed?.of === of ? typed.why : null;
  const commit = (raw: string, enter = false) => {
    const text = raw.trim();
    if (text === now && (!picked || !enter)) return setTyped(null);
    const parsed = parseProgramText(lineOf(text));
    const line = parsed.lines[0];
    const entry = line?.entry != null ? parsed.entries[line.entry] : undefined;
    if (!entry || line.status === 'red' || (entry.op !== 'act' && entry.op !== 'assign')) {
      setTyped({ of, text: raw, why: line?.reason ?? "doesn't read" });
      return;
    }
    setTyped(null);
    set({ ...entry, ...(depth ? { depth } : {}) });
  };
  const text = draft ?? now;
  return (
    <>
      <input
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
        onKeyDown={(ev) => {
          // A just-picked empty box has no change event to apply it.
          if (picked && ev.key === 'Enter' && ev.currentTarget.value.trim() === '') commit('', true);
        }}
        onChange={(ev) => commit(ev.currentTarget.value)}
      />
      {/* 334: rows keep their height: a compact note on the row's line, the reason in its hover. */}
      {why !== null && (
        <span class="inline-code-why" data-inline-why={why} {...tip(why)}>
          doesn't read
        </span>
      )}
    </>
  );
}

/** (420) A multi verb's target (`focus`): one toggle per choice, the ticked ones the line's
 * target; the last one ticked stays (the line names at least one). A named thing the list
 * lacks (not on offer now) shows first, ticked. */
function MultiTarget({ v, e, targets, set }: { v: View; e: Extract<Entry, { op: 'act' }>; targets: { value: string; label: string; unavailable?: boolean }[]; set: (e: Entry) => void }) {
  const named = multiValues(e.target);
  const extra = named.filter((x) => !targets.some((t) => t.value === x)).map((x) => ({ value: x, label: targetWords(v, x), unavailable: true }));
  const order = targets.map((t) => t.value);
  return (
    <span class="multi-target" role="group" aria-label="Target" data-multi-target={named.join(',')}>
      {[...extra, ...targets].map((t) => {
        const on = named.includes(t.value);
        const next = toggleMulti(order, e.target, t.value);
        return (
          <button
            key={t.value}
            type="button"
            class={`multi-chip${on ? ' on' : ''}${t.unavailable ? ' unavailable' : ''}`}
            aria-pressed={on}
            data-value={t.value}
            {...buttonTip(next === null ? panelText('programs.names_one') : t.unavailable ? panelText('programs.not_available') : on ? `Leave ${t.label} out` : `Add ${t.label}`)}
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
  if (amount === 'up_to') return panelText('programs.whole_from_1');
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
      {options && spec?.multi && <MultiTarget v={v} e={e} targets={targets ?? []} set={set} />}
      {options && !spec?.multi && (
        <select
          aria-label="Target"
          {...(e.verb === 'set_pads' || e.verb === 'set_mass_driver' ? nowTip(at, 'good') : {})}
          value={code ? CODE : e.target ?? ''}
          onChange={(ev) => {
            const value = ev.currentTarget.value;
            // 410: "code…" shows the text box; the line changes once its code reads.
            if (value === CODE) return setCoding(e.target ?? '');
            setCoding(null);
            // 466: a project built only once takes no `up to`. 470: a cost the new project lacks goes.
            const { up_to: upTo, resource, ...line } = e;
            const to = targets?.find((t) => t.value === value);
            const kept = { ...(upTo != null && to?.up_to ? { up_to: upTo } : {}), ...(resource && to?.costs?.includes(resource) ? { resource } : {}) };
            set({ ...line, ...kept, verb: inline ? 'load_program' : e.verb, target: value === '' ? null : value });
          }}
        >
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
        <label class="up-to" {...nowTip(at, spec.amount === 'up_to' ? 'up_to' : spec.amount === 'percent' ? 'thing' : 'all', { tail: amountHelp(e, spec.amount) })}>
          {spec.amount === 'up_to' ? 'up to' : ''}
          {/* A draft survives the daily redraws (NumberField); refused text reverts. */}
          <NumberField
            inputMode="text"
            size={4}
            aria-label="Amount"
            placeholder={e.verb === 'pay_atlas' ? '100' : e.verb === 'fund' ? 'max' : ''}
            value={amountText}
            commit={(raw) => {
              const text = raw.toLowerCase().replace(/%$/, '');
              const least = e.verb === 'assign_processors' || e.verb === 'fund' || e.verb === 'run' || percentVerb(e.verb) ? 0 : 1;
              if (text === '' && e.verb === 'pay_atlas') set({ ...e, amount: null });
              else if (ALL_WORDS.includes(text) && spec.amount !== 'up_to' && spec.amount !== 'percent') set({ ...e, amount: 'all' });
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
