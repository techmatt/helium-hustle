// A program line in words, as the Blocks view, its hovers and the help cards write it: a verb's
// label, a reading's, a condition's, a whole line's (`lineText`). No JSX; the editors that use
// them are `ProgramLogic.tsx`.

import { engine } from '../engine';
import type { AtlasAction, Clause, Cmp, Condition, Entry, Reading, Share, Verb, VerbView, View } from '../engine';
import { ATLAS_ACTIONS } from './AtlasCard';
import { capitalize, num, tabText } from '../format';
import { commandName, name } from './common';
import { isVariable, isYesNo, namesVariable, noteParts, readingVariable, sameEntry, yesNoText } from './programEdit';
import { multiValues } from './multiTarget';
import { panelText } from '../panelText';

export const CMPS: [Cmp, string][] = [
  ['gt', '>'],
  ['lt', '<'],
  ['ge', '>='],
  ['le', '<='],
  ['eq', '='],
];

/** Verbs' labels for a line whose verb isn't on offer now (a locked line, kept amber). */
export const VERB_LABELS: Record<Verb, string> = {
  set_pads: 'Set pads',
  prioritize: 'Prioritize',
  reserve: 'Reserve',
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
  pay_cipher: 'Pay CIPHER',
  set_game_speed: 'Set speed',
};

/** (410) A `load` line: a Library program's (`load_program`) or inline code's (`load_inline`). */
export function loadVerb(verb: Verb): boolean {
  return verb === 'load_program' || verb === 'load_inline';
}

/** (410) The Load row's program picker's last option: inline code, typed in a text box. */
export const CODE = ' code';

/** A verb whose amount is a percent (`send science 40%`, `pay atlas 100%`). */
function percentVerb(verb: Verb): boolean {
  return verb === 'send_science' || verb === 'pay_atlas';
}

/** A reading's label: the view's while it is on offer, else built from names (a line can
 * hold a reading not shown yet). */
export function readingLabel(v: View, r: Reading): string {
  const offered = v.readings.find((o) => sameEntry(o.reading, r));
  if (offered) return offered.label;
  switch (r.kind) {
    case 'amount':
    case 'percent':
      return name(v, r.resource);
    case 'free_processors':
      return 'Free processors';
    case 'total_processors':
      return 'Total processors';
    case 'cipher_processors':
      return 'CIPHER processors';
    case 'cipher_ask':
      return 'CIPHER ask';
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
      return r.adversary === 'atlas' ? 'ATLAS countdown' : r.adversary === 'cipher' ? 'CIPHER countdown' : 'Speculators countdown';
    case 'atlas_ask':
      return 'ATLAS ask';
    case 'cores':
      return 'Free cores';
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
export function toggles(v: View, r: Reading): boolean {
  if (r.kind === 'percent') return true;
  // 487: a resource variable, alone, is its resource's amount.
  if (r.kind === 'variable') return readingVariable(r, v.variables)?.kind === 'resource';
  return r.kind === 'amount' && v.readings.some((o) => o.reading.kind === 'percent' && sameEntry(o.reading, r));
}

/** A reading's unit, shown after its number: `%` for a fill, none for an amount or a count. */
export function unit(r: Reading): string {
  return r.kind === 'percent' || r.kind === 'alert_level' || r.kind === 'demand' ? '%' : '';
}

/** The verb's display label: the view's, else its own (a verb not on offer now). */
export function verbLabel(v: View, verb: Verb): string {
  return v.verbs.find((x) => x.verb === verb)?.label ?? VERB_LABELS[verb] ?? verb;
}

/** A target id in words when the view names no choice for it ("fringe_dividends" ->
 * "fringe dividends"): a locked line's track or part. */
export function targetWords(v: View, id: string): string {
  const n = name(v, id);
  return n === id && !isVariable(id) ? id.replace(/_/g, ' ') : n;
}

/** A verb whose target is a name the player typed: a saved program or a talent setup. */
function namesSaved(verb: Verb): boolean {
  return verb === 'load_program' || verb === 'load_talents';
}

/** (509) The words for "as many as there are"; a line shows its one right word ([`allWord`]). */
export const ALL_WORDS = ['all', 'max'];

/** The word for an `all` amount: (405) a Fund line's is `max`, its most a day. */
export function allWord(verb: Verb): string {
  return verb === 'fund' ? 'max' : 'all';
}

/** (420) A verb whose target names several things (`focus industry, society`): the view's
 * `multi`, or `focus` or (560) `prioritize` itself while the verb isn't on offer (a locked line, kept
 * amber). */
function multiVerb(spec: VerbView | undefined, verb: Verb): boolean {
  return spec ? !!spec.multi : verb === 'focus' || verb === 'prioritize';
}

/** An `act` line's target in words: its choice's label, each one's for a multi target. */
export function targetLabel(v: View, spec: VerbView | undefined, verb: Verb, target: string): string {
  // 425: a `focus` line whose verb isn't on offer still names its tracks (the view's `names` has none).
  const track = (id: string) => (verb === 'focus' ? v.earth_tech?.tracks.find((t) => t.id === id && !t.hidden)?.name : undefined);
  // 458: a saved program's or setup's name is the player's own words, never an id.
  const one = (id: string) => spec?.targets?.find((t) => t.value === id)?.label ?? track(id) ?? (namesSaved(verb) ? id : targetWords(v, id));
  return multiVerb(spec, verb) ? multiValues(target).map(one).join(', ') : one(target);
}

/** (509) What follows `assign processors` on a line of several tabs: `E 1, C all`. */
export function sharesText(e: Extract<Entry, { op: 'assign' }>): string {
  const amount = (a: Share['amount']) => (a === 'all' ? a : 'n' in a ? String(a.n) : a.var);
  return e.shares.map((x) => `${tabText(x.tab)} ${amount(x.amount)}`).join(', ');
}

/** An `act` line as text: `<verb> <target> [amount]`, display names. */
export function actText(v: View, e: Extract<Entry, { op: 'act' }>): string {
  const spec = v.verbs.find((x) => x.verb === e.verb);
  // 569: `set pads` with no good is every good.
  const target = e.target ? targetLabel(v, spec, e.verb, e.target) : e.verb === 'set_pads' ? 'all' : '';
  const tab = e.tab != null ? (loadVerb(e.verb) ? `into ${tabText(e.tab)}` : tabText(e.tab)) : '';
  // 410: inline code in braces, as written.
  if (e.verb === 'load_inline') return [verbLabel(v, e.verb), `{${e.target ?? ''}}`, tab].join(' ');
  // 328: a variable standing for the amount by its name.
  const n = e.amount != null && e.amount !== 'all' ? (e.var ?? ('percent' in e.amount ? `${e.amount.percent}%` : String(e.amount.n))) : '';
  const amount =
    e.amount == null
      ? ''
      : e.amount === 'all'
        ? allWord(e.verb)
          : e.verb === 'research'
            ? `below ${n}`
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
export function thingLabel(v: View, id: string): string {
  return v.variable_types.flatMap((t) => t.choices).find((o) => o.value === id)?.label ?? capitalize(targetWords(v, id));
}

/** A condition as text, display names, never ids: "Energy > 50%". */
function conditionText(v: View, when: Condition): string {
  const one = (c: Clause) =>
    isYesNo(c.reading)
      ? yesNoText(readingLabel(v, c.reading), Number(c.value) !== 0)
      : `${readingLabel(v, c.reading)}${c.modulo_var ? ` % ${c.modulo_var}` : c.modulo ? ` % ${c.modulo}` : ''} ${CMPS.find(([k]) => k === c.cmp)?.[1] ?? c.cmp} ${c.text != null ? `"${c.text}"` : c.name ? thingLabel(v, c.name) : (c.var ?? num(c.value, 2))}${unit(c.reading)}`;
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
    case 'note': {
      const { lead, words } = noteParts(e.text);
      return `${lead}#${words && ` ${words}`}`;
    }
    case 'unparsed':
      return e.text;
    case 'set':
    case 'lookup':
      return e.variable; // Never reached: it names a variable.
    case 'var':
    case 'list':
      return e.name; // Never reached, as above.
  }
}
