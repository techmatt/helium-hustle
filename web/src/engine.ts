// Typed wrapper over hh-wasm (crates/hh-wasm/src/lib.rs). No rules live here: prices,
// rates, caps and what is affordable all come from the engine's view.
//
// A state goes back to the engine as the JSON string it produced. Quantities are `Fx`
// decimal strings ("12.500000"); `Number()` on one is for display only.

import init, * as wasm from './wasm/hh_wasm.js';
import { setPanelSource, type PanelTextRow } from './panelText';

export type Fx = string;
export type Amounts = Record<string, Fx>;

export interface Action {
  type: string;
  [field: string]: unknown;
}

export interface Stamped {
  tick: number;
  action: Action;
}

/** hh-core's `Scenario`, kept whole: saves, play logs and records persist it, and
 * hh-sim's `playlog.rs` and `scripts/wasm-smoke.mjs` read it back (`start` too), though the
 * page reads only `name` and `description`. */
export interface Scenario {
  name: string;
  description: string;
  start: { tick: number; resources: Record<string, Fx>; buildings: Record<string, number> };
}

/** One thing a help card's row names (hh-core `view::HelpItem`): a content row by kind and
 * id (`building`, `command`, `research`, `project`), a nav tile (`tile`), Buy Land
 * (`action`), the day's own boredom growth (`day`), or a whole kind folded (`kinds`). */
export interface HelpItem {
  kind: 'building' | 'command' | 'research' | 'project' | 'tile' | 'action' | 'day' | 'kinds';
  id: string;
  name: string;
}

/** When boredom retires this run at today's pace (643; hh-core view/forecast.rs). */
export interface BoredomForecast {
  /** The days until it does and the calendar year then; null when the swarm arrives first. */
  days: number | null;
  year: number | null;
  cap: Fx;
  /** What is left to the cap. */
  left: Fx;
  /** What adds to and removes boredom a day, signed: growth as of the next day, the rest their mean over
   * the last `flow_average_days`. `taken`: what a relief really took off a day, when boredom was too low
   * for all of it; null otherwise. */
  rows: { source: string; label: string; per_day: Fx; taken: Fx | null }[];
  net: Fx;
  /** The net a day as the run (or, when the swarm comes first, the timeline) ends. */
  net_at_end: Fx;
  /** [run day, boredom] of the run so far, to now. */
  past: [number, Fx][];
  /** [run day, boredom] where the line ahead bends, from now to its last day. */
  ahead: [number, Fx][];
  /** Growth's next step: its run day, the growth a day from then, and each later year's factor once that
   * is what follows. */
  next: { day: number; rate: Fx; per_year: Fx | null } | null;
}

/** A resource's help card rows: "Made by", "Used for", "Stored in"; Boredom's "Raised by",
 * "Eased by", "Cap from". Never an empty row. */
export interface ResourceHelp {
  id: string;
  rows: { label: string; items: HelpItem[] }[];
}

export interface ResourceView {
  id: string;
  name: string;
  amount: Fx;
  cap: Fx | null;
  /** The next day's rate (before the cap's cut, unmet demand counted). */
  per_day: Fx;
  /** The stock's actual change that day. */
  change_per_day: Fx;
  /** What the cap throws away that day (`per_day` reads this far past the change). */
  overflow: Fx;
  /** What that day's surplus over the cap gives projects (329: the "to projects" mark). */
  to_projects: Fx;
  /** (489) What that day's surplus over the cap sold for credits (the Power Export Treaty). */
  sold: Fx;
  /** Demand left unmet that day (`per_day` reads this far below the change, the cap aside). */
  unmet: Fx;
  visible: boolean;
  /** (376) Shown now or at any point this career: the Programs editor lists it. */
  known: boolean;
  /** (663) What the player's reserve keeps of it now; 0: none, or reserves are off. */
  reserve: Fx;
}

/** (663) A row of the Projects page's Reserve panel (hh-core `view::reserves`). */
export interface ReserveRow {
  id: string;
  name: string;
  /** What is set, whether or not reserves are on (`{ n: 0 }`: nothing). */
  set: ReserveAmount;
  /** What that comes to now. */
  amount: Fx;
  /** The slider's stops, lowest first. */
  stops: ReserveAmount[];
  /** Where `set` stands among them: 1.5 is halfway from the second to the third. */
  at: Fx;
}

/** One factor in a card value's math: `× value` (`+` when `add`: a flat addition to the base,
 * before the multipliers), named by its source. */
export interface Factor {
  label: string;
  value: Fx;
  add: boolean;
}

/** A card value and its math (the engine's): `base`, each lasting factor, = `value`. */
export interface LineMath {
  base: Fx;
  factors: Factor[];
  value: Fx;
}

/** One effect line item (hh-core `view::effects::EffectItem`, 289): an icon, a number in its
 * form, a label. `pct`: `value` is the change (0.5 reads +50%); `add`: signed; `num`: plain;
 * `name`: the label alone. */
export interface EffectItem {
  icon: string | null;
  form: 'pct' | 'add' | 'num' | 'name';
  value: Fx;
  digits: number;
  label: string;
  /** The change helps the player (green) or costs them (red). */
  good: boolean;
  /** A current value's math (a building's per-copy number with bonuses in), for its hover. */
  math: LineMath | null;
  /** A live modifier's sources other than ×1, each with its own change (Stats' Active
   * modifiers; absent elsewhere). */
  sources?: { label: string; value: Fx }[];
  /** What the number comes to now, as a sentence, for its hover (462: an Abstract Theorems
   * tier's yearly escalation); absent elsewhere. */
  hover?: string;
  /** (482) The thing an "Opens ..." item names, whose own card shows for it; absent elsewhere. */
  opens?: Opened;
}

/** (482) A thing a card opens: its kind and its id in the view's list of that kind. */
export interface Opened {
  kind: 'building' | 'command' | 'research' | 'project';
  id: string;
}

/** One target and what changes on it (hh-core `view::effects::EffectGroup`, 289): "Fabricator
 * upgrade:" then its items. `when`: a condition in prose, if any. */
export interface EffectGroup {
  target: string;
  when: string | null;
  items: EffectItem[];
  /** (334) The group as a full sentence, which a project's card shows; absent elsewhere, and
   * (495) on what a project makes a day, whose `target` is empty: its items alone. */
  sentence?: string;
  /** (535) What a live modifier affects: `stats.area_<area>` titles its card (Stats' Active
   * modifiers; absent elsewhere). */
  area?: string;
}

/** A building card's effect line, per working copy, lasting modifiers and its overclock in, shortages and caps out. */
export interface EffectLine extends LineMath {
  kind: 'produces' | 'upkeep' | 'stores' | 'grants';
  resource: string;
}

export interface BuildingView {
  id: string;
  name: string;
  description: string;
  category: string;
  /** The axis whose boredom tool it is (the Recreation Dome), if any. */
  ideology: string | null;
  owned: number;
  active: number;
  /** Active copies whose upkeep the last pass paid: the ones giving effects (a Garden's: `effectiveness`). */
  working: number;
  /** (587) The Meditation Garden's: the effectiveness all its copies share, 0 to 1; null for the rest. */
  effectiveness: Fx | null;
  /** (587) Below 100%, that in words and which way it is moving; null at 100%. */
  effectiveness_note: string | null;
  bonus: number;
  cost: Amounts;
  /** Each price's math: base, per-copy scaling, its axis's discount. */
  cost_math: Record<string, LineMath>;
  land: number;
  short: string[];
  /** Resources whose price exceeds their cap: refused until storage grows (267). */
  over_cap: string[];
  /** What one copy makes a day in content, before modifiers (the card shows `lines`). */
  produces: Amounts;
  /** The card's effect lines at what one copy gives this run, with their math. */
  lines: EffectLine[];
  /** What one copy does beyond those (289): a command it upgrades, a system, what it opens. */
  effects: EffectGroup[];
  affordable: boolean;
  /** It can be switched off (it has upkeep): the card shows its run-fewer/run-more buttons. */
  pausable: boolean;
  /** How many can be sold now (owned above its floor, content `min_count`). */
  sellable: number;
  /** Why none can be sold, the Sell buttons' hover ("Your last Solar Panel can't be sold."); null while any can or none is owned. */
  sell_blocked: string | null;
  unlocked: boolean;
  /** Locked: what it still needs, named ("Needs research: Advanced Blueprints", 329). */
  lock_reason: string | null;
  visible: boolean;
  /** (376) Unlocked now or at any point this career: the Programs editor lists it, grayed while not `unlocked`. */
  known: boolean;
  stall: 'input_starved' | 'output_capped' | null;
  /** Ran below full capacity today: the input it was short of. */
  starved: ShortView | null;
  buy: Action;
}

/** Who ran short the last day, and of what. */
export interface ShortView {
  source: string;
  label: string;
  resource: string;
  need: Fx;
  had: Fx;
  /** The fraction it ran at (0: not at all). */
  ran: Fx;
  /** The resource's storage cap when `need` is over it (waiting never meets it); else null. */
  cap: Fx | null;
}

/** One source's line in a resource's breakdown: the last day and the rolling average. */
export interface FlowRow {
  source: string;
  label: string;
  produced: Fx;
  consumed: Fx;
  avg_produced: Fx;
  avg_consumed: Fx;
  /** One of Energy's users, listed in the order they are paid: programs, then buildings. */
  in_pay_order: boolean;
}

export interface BreakdownView {
  resource: string;
  rows: FlowRow[];
  shorts: ShortView[];
  /** The faction rank moving what is made of it ("Rationalist rank 5"), counted in `rows`; `value` its multiplier. */
  rank: { label: string; value: Fx } | null;
  /** The overclocks that raised what buildings made of it (or `used`, as a material) on the last day, counted in `rows`. */
  overclocks: { label: string; value: Fx; used: boolean }[];
}

export interface CommandView {
  id: string;
  name: string;
  description: string;
  unlocked: boolean;
  visible: boolean;
  /** (376) Unlocked now or at any point this career: the Programs editor lists it, grayed while not `unlocked`. */
  known: boolean;
  costs: Amounts;
  produces: Amounts;
  /** What one run does to boredom now, signed (negative: it relieves), Dream's already × its axis. */
  boredom: Fx;
  /** A boredom tool's `boredom` as its math (289; Dream's: base, the Gardens, the Humanist rank,
   * talents; 499, Theorize's: base, talents); null for the rest. */
  boredom_math: LineMath | null;
  /** (489) The credits one run really pays, with their math; null for one that makes none. */
  pays: LineMath | null;
  /** (499) The science one run makes as its math (a talent's extra, Theorize's rank, every
   * production bonus); null for Buy Science and a command that makes none. */
  science_math: LineMath | null;
  /** (489) What one Promote adds to its good's demand today, in percentage points; null before
   * Market Awareness and for the rest. */
  promote_math: LineMath | null;
  /** (513) Buy Energy's credits and energy a run, and (515) the Insight of any command that makes
   * some, each with its math; empty for the rest. */
  flow_math: Record<string, LineMath>;
  /** The axis whose boredom tool it is, if any. */
  ideology: string | null;
  /** (522) What that axis's rank scales here: `boredom` (Dream) or `science` (Theorize). */
  tool_scales: string | null;
  /** A per-target command folded into one card (Buy, Promote, Fund, Overclock) and its target's label. */
  verb: string | null;
  target: string | null;
  /** 351: a parameterized command's row (Buy, Promote): its group and target, what a
   * program line names (`{ command: 'buy', target: 'ice' }`); null for the rest. */
  group: string | null;
  target_id: string | null;
  /** 393: a pad command (Load Pads, Launch Pads): its program line may name one traded good
   * (`{ command: 'load_pads', target: 'he3' }`), none for every pad. */
  pads: boolean;
  /** 431: a Fund command: its program line may carry `up to rank K`. */
  rank_target: boolean;
}

/** The five comparisons, written `<`, `>`, `<=`, `>=`, `=`. */
export type Cmp = 'lt' | 'gt' | 'le' | 'ge' | 'eq';

/** What a condition reads (hh-core `state::Reading`): one reading per thing. `amount`
 * for the uncapped resources (credits, science), `percent` for a capped resource's fill
 * or boredom's, or its `amount` (the editor's unit toggle). All open with Conditional Logic
 * (`ideology_rank` and `tech_level` once their panel is open too, 431) but `run_number` and
 * `timeline`, which are Metaprogramming's (452). */
export type Reading =
  | { kind: 'amount' | 'percent' | 'per_day'; resource: string }
  | { kind: 'owned'; building: string }
  | { kind: 'ideology_rank'; axis: string }
  /** (431) An Earth Tech track's Tech level: the nodes reached on it this timeline, by position. */
  | { kind: 'tech_level'; track: string }
  | { kind: 'demand'; good: string }
  | {
      kind:
        | 'free_processors'
        | 'total_processors'
        | 'cipher_processors'
        | 'cipher_ask'
        | 'free_land'
        | 'idle_pads'
        | 'returning_pads'
        | 'run_day'
        | 'run_number'
        | 'timeline'
        | 'year'
        | 'years_to_arrival'
        | 'alert_level'
        | 'atlas_ask'
        | 'cores';
    }
  /** (483) The speculators on a good's market. */
  | { kind: 'speculators'; good: string }
  /** Days to an adversary's next action (306), or left of CIPHER's ransom (666). */
  | { kind: 'countdown'; adversary: 'speculators' | 'atlas' | 'cipher' }
  /** ATLAS's next action is this one (306, Threat Forecasting). */
  | { kind: 'atlas_next'; action: string }
  /** (483) This good would get the most of the next speculator wave (Threat Forecasting). */
  | { kind: 'wave_target'; good: string }
  /** (472) Yes or no: a research item held this run or kept for good; a project completed in its
   * scope. Its clause is `eq` 1 (it is) or `eq` 0 (it isn't) and nothing else. */
  | { kind: 'researched'; research: string }
  | { kind: 'complete'; project: string }
  /** (472) A repeatable project's completions, the count `fund ... up to N` reads. */
  | { kind: 'completed'; project: string }
  /** (328) A program variable's current value. */
  | { kind: 'variable'; name: string };

/** `<reading> <cmp> <value>`: the right side is a number, (487) a name, or (616) a text. */
export interface Clause {
  reading: Reading;
  cmp: Cmp;
  value: Fx;
  /** `% N` on the reading (293): run day, run number and timeline only. */
  modulo?: number | null;
  /** (328) A variable standing for `modulo`. */
  modulo_var?: string | null;
  /** (328) A program variable standing for `value` (then 0). (487) Beside a variable that holds a
   * name, one of its type. */
  var?: string | null;
  /** (487) The id of the ideology, resource or project a variable is compared with, by `eq`
   * alone (`value` is then 0). */
  name?: string | null;
  /** (616) The text a text variable is compared with, by `eq` alone (`value` is then 0). */
  text?: string | null;
}

/** (328) What an `X = value` line gives its variable: a number, a reading's value now, itself
 * plus, minus, times or over a number, (487) an ideology's or project's id (a resource is its reading),
 * or (616) a text. */
export type SetValue = { number: Fx } | { reading: Reading } | { add: Fx } | { sub: Fx } | { mul: Fx } | { div: Fx } | { name: string } | { text: string };

/** The verbs of an `act` line (hh-core `state::Verb`). */
export type Verb =
  | 'set_pads'
  | 'prioritize'
  | 'reserve'
  | 'run'
  | 'set_mass_driver'
  | 'focus'
  | 'pick'
  | 'send_science'
  | 'load_talents'
  | 'research'
  | 'load_program'
  | 'load_inline'
  | 'assign_processors'
  | 'retire'
  | 'fund'
  | 'pay_atlas'
  | 'pay_cipher'
  | 'set_game_speed';

/** (663) A resource's reserve: an amount, or a percent of its storage (hh-core `state::Reserve`). */
export type ReserveAmount = { n: number } | { percent: number };

/** An `act` line's amount: N, all, or (663, a `reserve` line's) a percent of storage. */
export type Amount = ReserveAmount | 'all';

/** A verb on offer (hh-core `view::VerbView`): its slots and their choices now. */
export interface VerbView {
  verb: Verb;
  label: string;
  /** Choices for the target slot (null: the verb takes none).
   * (376) `unavailable`: known this career (unlocked earlier, or 495: named by a panel), not available now
   * (grayed, still choosable).
   * (466) `up_to`: a project that can be built again, whose `fund` line takes `up to N`.
   * (470) `costs`: a project's cost resources; its `fund` line may name one.
   * (523) `below`: `research cheapest`, whose line takes `below N` (its `amount`).
   * (663) `percent`: a resource with a storage limit, whose `reserve` line takes a percent too. */
  targets: { value: string; label: string; unavailable?: boolean; up_to?: boolean; costs?: string[]; below?: boolean; percent?: boolean }[] | null;
  /** It takes a program tab. */
  tab: boolean;
  /** `count`: `set pads`' exact N, 0 or more (569); `percent`: send science's funnel step (293); `speed`: one of `speeds` (359);
   * `reserve`: a `ReserveAmount`, none on `reserve on` and `off` (663). */
  amount: 'none' | 'n_or_all' | 'count' | 'percent' | 'speed' | 'reserve';
  /** `set speed`'s choices (359): the speeds the player has, `value` the amount (0: pause). */
  speeds?: { value: string; label: string }[];
  /** (420) The target names one or more of `targets` (`focus`): their values, `,` between. */
  multi?: boolean;
  /** (560) A `multi` target whose order counts (`prioritize`): its values as the player ordered them. */
  ordered?: boolean;
}

export interface Condition {
  first: Clause;
  rest: { join: 'and' | 'or'; clause: Clause } | null;
}

/** A program instruction (hh-core `state::Op`). */
export type Op =
  /** `target` (351): for a parameterized command (Buy, Promote) `command` is its group and
   * `target` the resource, which picks the row that runs. */
  /** (431) `up_to_rank`: a Fund command's line funds while its axis's rank is below it, and is
   * done at it or above (absent: it funds every time). */
  | { op: 'command'; command: string; target?: string; count: number; up_to_rank?: number | null }
  | { op: 'build'; building: string; up_to: number | null }
  /** (388) `up_to`: done once that much land is owned in all (absent: buy one every pass). */
  | { op: 'buy_land'; up_to?: number | null }
  | { op: 'if'; when: Condition }
  /** (438) `else if <condition>`: follows an `if` or an earlier `else if`, or its body, at
   * that depth. Checked (its day) only when every branch above it was false; else free. */
  | { op: 'else_if'; when: Condition }
  /** Follows an `if` or `else if`, or its body: its indented lines run when every branch
   * above was false. Free. */
  | { op: 'else' }
  /** (311) A step on reaching it; its body loops while it holds, checked after each step. */
  | { op: 'while'; when: Condition }
  /** (374) `until done:` A step on reaching it; its body runs in passes until one where every
   * line was done (run, and its goal, if it has one, met). */
  | { op: 'until_done' }
  /** (466) `up_to`, a Fund line's on a repeatable project: done once that many have completed
   * this timeline (a string: the program variable standing for it). (470) `resource`, a Fund
   * line's: the one cost whose rate it sets (absent: every cost). */
  | { op: 'act'; verb: Verb; target?: string | null; resource?: string | null; tab?: Tab | null; amount?: Amount | null; up_to?: number | string | null }
  /** (509) `assign processors <tab> <N | all>, <tab> <N | all>...`: two tabs or more. */
  | { op: 'assign'; shares: Share[] }
  /** (463) `continue`: free; round the innermost loop, or to the program's first line. */
  | { op: 'continue' }
  /** (463) `break`: free; leaves the innermost loop, and stands only in one. */
  | { op: 'break' }
  /** (416) `breakpoint`: free; the game pauses at the end of any day a program passes it. */
  | { op: 'breakpoint' }
  /** A `#` comment line from the text editor (text without the `#`): free, never runs. */
  | { op: 'note'; text: string }
  /** A text-editor line that doesn't parse, kept as typed until fixed: free, never runs. */
  | { op: 'unparsed'; text: string }
  /** (328) `<VARIABLE> = ...`: a step; sets a program variable. */
  | { op: 'set'; variable: string; value: SetValue }
  /** (524) `var <NAME> = <value>`, at the top of a program: free; the variable's start value; (527)
   * `life` (absent: the run) from `timeline var` and `forever var`. */
  | { op: 'var'; name: string; value: VariableValue; life?: VariableLife }
  /** (496) `<LIST> = [a, b, c]`: free; the program's own list. */
  | { op: 'list'; name: string; entries: VariableValue[] }
  /** (496) `<VARIABLE> = <LIST>[key]`: a step; sets a variable to one of the list's entries. */
  | { op: 'lookup'; variable: string; list: string; key: { number: Fx } | { reading: Reading } };

/** The program tab a line names: its slot (0-based) or (442) `this`, the tab the line runs in. */
export type Tab = number | 'this';

/** (509) One tab's processors on an `assign` line: a number, a number variable, or the rest. */
export interface Share {
  tab: Tab;
  amount: { n: number } | { var: string } | 'all';
}

/** A program line: an instruction and its `depth` (absent: 0), one more than the block
 * line (`if`, `else if`, `else`, `while`, `until done`) whose body holds it (311: blocks nest); (328) `var`: the program
 * variable standing for its own number (a count, `up to`, a verb's amount) or (616) the name it loads; (492) `gap`: the blank
 * lines above it in the text (absent: none), which do nothing. */
export type Entry = Op & { depth?: number; var?: string | null; gap?: number };

/** (487) A program variable's type (hh-core `state::VarType`). */
export type VariableKind = 'number' | 'ideology' | 'resource' | 'project' | 'text';

/** (527) How long a variable's value lasts (hh-core `state::VarLife`), in the order they are listed. */
export type VariableLife = 'run' | 'timeline' | 'forever';

/** (487) A variable's value: a number, a name's id under its type, or (616) a text as typed. */
export type VariableValue = Fx | { ideology: string } | { resource: string } | { project: string } | { text: string };

/** (524) A program: a tab's (0-based), or a saved one's (its place in the library). */
export type ProgramAt = { tab: number } | { library: number };

/** (328) A program variable (the Variables panel): (487) its type, its start and current value,
 * and both as the game writes them when they are names (a text in its quotes); (524) the program whose `var` line gives
 * it, and by name the programs that declare it, use it, and declare it with another value; (527) how
 * long its value lasts. One no loaded program declares any more has no `by` and no `declares`:
 * `declared` is the program that last did, `start` its line's, each null where that isn't known. */
export interface VariableView {
  name: string;
  kind: VariableKind;
  life: VariableLife;
  start: VariableValue | null;
  current: VariableValue;
  start_name: string | null;
  current_name: string | null;
  by: ProgramAt | null;
  /** (527) The Variables panel shows it: declared, or named by a program. */
  listed: boolean;
  programs: { declares: string | null; declared: string | null; uses: string[]; others: { program: string; value: string }[] };
}

/** (487) A type a variable may have, and the names one of it may hold (none: a number or a text). */
export interface VariableTypeView {
  kind: VariableKind;
  label: string;
  choices: { value: string; label: string }[];
}

/** (466) What the editors warn of on a line that still runs (hh-core `programs::Warning`): in Blocks'
 * slot, and whole. */
export interface LineWarning {
  short: Said;
  full: Said;
}

export type LineOutcome = 'ran' | 'skipped' | 'failed' | 'true' | 'false' | 'jumped' | 'done';

/** (413) A line's last result this pass (hh-core `view::ResultView`): `partial` only some
 * of its runs went through (430: a line runs once per processor each day it is lit);
 * `skipped` neither done nor failed (a cap, no pad ready). */
export interface ResultView {
  kind: 'success' | 'partial' | 'skipped' | 'failed';
  outcome: LineOutcome;
  short: ShortView | null;
  /** A locked line passed over: why. */
  locked: string | null;
  /** (468) Why it failed, where the engine has a reason besides `short` ("no Mass Driver built");
   * (569) why a `set pads` line that did what it could left its good short of N; (442) a `load` held back: "Program B has unsaved edits". */
  why?: Said;
  /** A line with several runs this pass (430: a repeated command line's days, or one day's
   * runs on several processors): the runs that did something, those had so far, those due. */
  ran: number | null;
  done: number | null;
  count: number | null;
  /** The pass is still going. */
  so_far?: boolean;
  /** (417) A `buy` that found its resource full this pass (done, not skipped). */
  at_cap?: boolean;
}

/** A clause's reading now, and whether the clause holds. */
export interface ClauseView {
  value: Fx | null;
  holds: boolean;
  name?: string;
  why?: string;
}

export interface ConditionView {
  holds: boolean;
  /** (487) `name`: what the variable of a comparison of names holds now; `why`: why a variable's
   * value can't be read there (the demand of a good that isn't traded). */
  clauses: ClauseView[];
}

/** A reading a condition may use now, with its display label and value. */
export interface ReadingView {
  reading: Reading;
  label: string;
  value: Fx | null;
  /** A per-thing gauge's one entry (295: "Daily rate", "Buildings owned", "Ideology rank",
   * "Tech level", "Demand") and the thing's name in its dropdown; null for a reading that is its own entry. */
  group: string | null;
  item: string | null;
  /** (431) The title it is listed under ("Resources", "Capacity", "Markets"): the list holds
   * each title's readings together, in the engine's order. */
  section: string;
  /** (376) Its resource was shown earlier this career but isn't now: grayed, still choosable. */
  unavailable?: boolean;
}

/** A saved program in the loadout library: a display name and its lines. */
export interface Loadout {
  name: string;
  entries: Entry[];
}

export interface ProgramView {
  entries: Entry[];
  /** Assigned processors, less those CIPHER took from it (666): `hacked`, which return to it. */
  processors: number;
  hacked: number;
  /** Of `processors`, the ones running: fewer while Data Centers go unpaid. */
  running: number;
  entry: number;
  step: number;
  outcomes: (LineOutcome | null)[];
  /** Per line, the input it was short of the last time it ran today. */
  shorts: (ShortView | null)[];
  /** Per line, an `if` line's condition as it reads now. */
  conditions: (ConditionView | null)[];
  /** (388) Per line, its target held now (the test `until done` uses, but for `set pads`, which
   * has no goal, 592; null: no target). Blocks tints a held one. */
  targets_met: (boolean | null)[];
  /** (328) Per line naming a program variable, its text (Blocks shows it, with an Edit button). */
  texts: (string | null)[];
  /** Per line, why it is not unlocked this run (it is kept, and skipped). */
  locked: (string | null)[];
  /** (401) Per line, what the thing it names waits on while locked ("requires 4 shipments"):
   * its hover card's Locked line. */
  requires: (string | null)[];
  /** (466) Per line, what the editors warn of on it (it still runs). */
  warnings: (LineWarning | null)[];
  /** Per repeated command line, its current or last pass (the run gutter's dots). */
  repeats: (Repeat | null)[];
  /** (413) Per line, its last result since the pointer last wrapped to the top (the grip's
   * tint, the row's hover); null not run this pass, and always for a block line. Display only. */
  results: (ResultView | null)[];
  /** (543) Per line, the trouble its last run had (failed, partial or skipped), kept past the
   * wrap until the line runs again: the note shown beside it. Null: none, or it went well. */
  kept: (ResultView | null)[];
  /** (468) Per line, what else this pass did at it: a block line's last check, or `jumped` for
   * a line passed over. The row's hover where `results` has none. */
  passed: (LineOutcome | null)[];
  /** (581) Per line, what it says of itself wherever it shows; null for a note. */
  says: (LineSays | null)[];
  /** The tab's status light, judged on the last day played; null with no processors. */
  status: ProgramStatus | null;
  /** (398) The engine holds that this page has a Text draft of the tab not applied yet
   * (`set_program_draft`): a program's `load` into the tab is held back meanwhile. */
  draft: boolean;
  /** (402) The Library program (its index) the tab came from or was last saved to: a Load,
   * Save or Save-as sets it, deleting that program clears it. Absent: none. */
  source?: number | null;
  /** (667) How many times a program was loaded into it: it then shows from its top. */
  loads: number;
  /** (402) The tab holds unsaved edits (a draft included): the label's "*", the row's yellow. */
  unsaved: boolean;
  /** (410) The tab's lines came from an inline `load {...}` line, with no source: the label's
   * "(inline)". */
  inline: boolean;
  /** (443) While the tab is empty, its latest clear that `undo_clear` can put back (its `at`);
   * null: none. */
  undo_clear: number | null;
  /** (645) The `load` line that failed or was held back on the day just played, where edits have left it,
   * and whether it runs again when play goes on. Absent: none. */
  broke?: { line: number; again: boolean };
}

/** (581) What a program line says (hh-core `view::LineSays`): its hover's sentences, their full
 * stops left out (what it did this pass, and why not what it asks for), and the note beside it. */
export interface LineSays {
  pass: Said[];
  note?: Note;
  /** (614) What an `if`'s, `else if`'s or `while`'s condition read at its last check, a phrase a clause. */
  read?: Said[];
}

/** The note beside a line: `text` in Text's column, `short` in its row's slot (none: the slot
 * keeps what it had); `over_cap`: it needs more than the resource's storage holds. */
export interface Note {
  kind: 'invalid' | 'locked' | 'failed' | 'partial' | 'skipped';
  text: Said;
  short: Said[];
  over_cap?: boolean;
}

/** A program tab's light: green every run was in full, yellow some were short or
 * skipped, red nothing useful ran.
 * `tip` is the hover, its parts in order. */
export interface ProgramStatus {
  light: 'green' | 'yellow' | 'red';
  tip: Said[];
}

/** A repeated line's pass by day: days done, failed, and bit k set when day k (of the first 8) failed. */
export interface Repeat {
  done: number;
  failed: number;
  first_fails: number;
  /** Days skipped (at their cap, or no pad ready), and which of the first eight (bit k: day k); absent: none. */
  skipped?: number;
  first_skips?: number;
  /** (430) Days only some of whose runs went through (several processors), and which of the
   * first eight; absent: none. */
  partial?: number;
  first_partials?: number;
}

/** The program lines run over a span of days: per program, per line in queue order,
 * its outcome the last time it ran in the span (null: not run). */
export interface LinesRun {
  days: number;
  lines: (LineOutcome | null)[][];
  /** Per program, per line: the days an `if` line was true, as bits (bit 0: the span's
   * last day, bit k: k days before it; the span's last 32 days only). */
  if_true: number[][];
  /** (446) Per program: the days of the span its lines now have stood, in this run. */
  stood: number[];
}

/** A text line's status from the engine's parse of the text editor's draft. */
export type TextLineStatus = 'ok' | 'amber' | 'red' | 'note' | 'blank';

/** `parse_program_text`: the draft's entries (a red line as `unparsed`, so they are always
 * a valid `set_program`) and one item per text line; `entry` indexes `entries`. */
export interface ParsedText {
  entries: Entry[];
  /** `requires` (401): an amber line's thing's own wait, its name token's card's Locked line.
   * `warning` (466): what to warn of on a line that reads and runs. `says` (581): as a
   * program's line says it, before any program runs it. */
  lines: { entry: number | null; status: TextLineStatus; reason: string | null; requires: string | null; warning: LineWarning | null; says: LineSays | null }[];
}

/** (387) One colored span of a program text line (`program_highlight::Token`), in the line's
 * string indexes; `resource`: a resource's id, for its own color. */
export interface CodeToken {
  from: number;
  to: number;
  kind: 'control' | 'verb' | 'thing' | 'number' | 'text' | 'variable' | 'comment';
  resource?: string;
}

/** (512) What fills a hover sentence's placeholder (`said::Fill`), by how the panels
 * write that kind of number. */
export type Fill = { text: string } | { stock: Fx } | { stock_percent: Fx } | { amount: Fx } | { percent: Fx } | { demand: Fx } | { rate: Fx }
  | { cost: Fx } | { had: { had: Fx; need: Fx } } | { against: { value: Fill; against: Fill } } | { resource: { id: string; name: string } } | { said: Said };

/** (512) A hover's sentence: a `content/panels.json` row and what fills it. */
export interface Said {
  row: string;
  vars: Record<string, Fill>;
}

/** (512) One hover on a program line (`program_hovers::Hover`), in the line's string indexes:
 * the card it opens, if any, and what it says now. `main`: the line's own thing. */
export interface LineHover {
  from: number;
  to: number;
  role: 'if' | 'clause0' | 'clause1' | 'up_to' | 'all' | 'good' | 'tab' | 'thing' | 'variable';
  card?: { kind: 'building' | 'research' | 'project' | 'track' | 'part' | 'chorus' | 'cmd' | 'res' | 'loadout'; id: string; count: number };
  main?: boolean;
  said: Said[];
}

/** One entry of the Programs view's instruction panel (`program_instructions`, only what can
 * be used now; 334: one per instruction shape): the shape in words (`build <building> up to
 * N`), the line it inserts filled with defaults, the card a hover shows (`command:<id>`,
 * `building:<id>`, `research:<id>`, `project:<id>`, ...), and, for a shape naming a thing,
 * each thing's filled line (the filter's matches). */
export interface Instruction {
  label: string;
  text: string;
  card: string | null;
  choices?: { name: string; text: string; card: string | null; unavailable?: boolean }[];
  /** (376) Names a thing unlocked earlier this career but locked this run: grayed. */
  unavailable?: boolean;
  /** (509) Its longer forms: under it with "Show all forms", always in the filter. */
  forms?: Instruction[];
}

/** (461) What Tab would take in the Text mode: `show`, the gray text after the caret; `insert`
 * goes in place of the `back` characters before the caret (0 unless the name's capitals differ). */
export interface Completion {
  show: string;
  back: number;
  insert: string;
}

/** (615) The click-to-fix of a red text line, or (616) of one with a warning (`program_text::Fix`): `line`
 * puts `text` in place of text line `at` (that line); `var` puts it in, a line of its own, above line `at`. `select`: the part of `text`
 * left selected, for the player to type over. */
export interface LineFix {
  line: number;
  kind: 'line' | 'var';
  at: number;
  text: string;
  select?: [number, number];
}

export interface InstructionGroup {
  name: string;
  items: Instruction[];
}

/** The Mass Driver (271): one launcher, its segments together. */
export interface DriverView {
  /** null: No cargo (it neither loads nor launches). */
  good: string | null;
  /** (513) The good whose cargo is aboard; null when empty. */
  aboard: string | null;
  segments: number;
  cargo: Fx;
  capacity: Fx;
  per_day: Fx;
  /** (513) `per_day`'s math: one Load, each working segment. */
  load_math: LineMath;
  energy: Fx;
  /** (550) `energy`'s math: Rapid Cycling halves it. */
  energy_math: LineMath;
  powered: boolean;
  /** (516) The energy cap is under a launch's pulse. */
  storage_short: boolean;
  /** (516) No segment works: it neither loads nor launches. */
  idle: boolean;
  /** (398) Its cargo is full: it launches at the day's end once `powered`. */
  ready: boolean;
  /** (663) As a pad's `at_reserve`. */
  at_reserve: boolean;
  pays: Fx;
  /** (644) As a pad's `tier`. */
  tier: DemandTier | null;
  /** (513) As a pad's `top_price`, of `pays`. */
  top_price: LineMath | null;
}

export interface PadView {
  /** null: No cargo (Load skips the pad until a good is picked). */
  good: string | null;
  paused: boolean;
  active: boolean;
  /** Switched on, but its Launch Pad's upkeep went unpaid: idle until paid. */
  unpaid: boolean;
  cargo: Fx;
  capacity: Fx;
  /** (501) The capacity's math, for its hover. */
  capacity_math: LineMath;
  cooldown: number;
  fuel: Fx;
  load: Fx;
  /** The credits a launch now pays (252). */
  pays: Fx;
  /** (644) The label of the demand `pays` is at; null while it pays nothing. */
  tier: DemandTier | null;
  /** (503) What a full launch of its good would pay at today's price; 0 with no cargo picked. */
  pays_full: Fx;
  /** As `tier`, of `pays_full`. */
  tier_full: DemandTier | null;
  /** (513) `pays_full`'s math while the run's first full launch sells at Big Launch's demand; else null. */
  top_price: LineMath | null;
  can_launch: boolean;
  /** The shared Propellant pool holds a launch's `fuel`. */
  fueled: boolean;
  /** (405) Energy one launch draws. */
  energy: Fx;
  /** (503) The energy a launch could draw now. */
  energy_on_hand: Fx;
  /** (405) The energy on hand covers a launch's `energy`. */
  powered: boolean;
  /** Full and able to launch now. */
  ready: boolean;
  /** (663) It loads nothing: its good is at the player's reserve. */
  at_reserve: boolean;
  /** (497) Boredom a full launch removes, by the talent; 0 without. */
  boredom_cut: Fx;
  /** Cargo a switch to another good would return (the rest is lost over its cap). */
  switch_returns: Fx;
}

export interface MarketView {
  good: string;
  name: string;
  /** Null before Market Awareness, as `parts` is. */
  demand: Fx | null;
  /** The label of the demand a launch sells at, the speculators counted. */
  tier: DemandTier;
  /** The speculators on it, once a wave has landed this run (null before). */
  speculators: Fx | null;
  parts: DemandParts | null;
  /** (644) `demand` over the last days; null before Market Awareness. */
  chart: DemandChart | null;
  pay: PayView;
}

/** (644) A good's demand day by day: `values` oldest first, today last, fewer than `days` early in a run. */
export interface DemandChart {
  days: number;
  values: Fx[];
  /** (650) The demand level on the same days: shorter only in a run begun before it was kept. */
  levels: Fx[];
  high: DemandMark;
  low: DemandMark;
  /** (650) The demand each label starts at, lowest first, and the demand ceiling: every good's the same. */
  bands: { tier: DemandTier; from: Fx }[];
  max: Fx;
}

export interface DemandMark {
  demand: Fx;
  days_ago: number;
}

/** (489) What one unit launched now pays: `base × demand × kept × bonus = unit`. */
export interface PayView {
  base: Fx;
  /** Demand without the speculators; null before Market Awareness, `tier` its tier. */
  demand: Fx | null;
  tier: DemandTier;
  /** The share of it the speculators leave (1 with none). */
  kept: Fx;
  /** Every bonus together, and each by source. */
  bonus: Fx;
  bonuses: Factor[];
  unit: Fx;
}

/** (483) What makes a market's demand: level × swing × `kept`, the share its speculators leave
 * (1 with none); demand never leaves `min` and `max`. */
export interface DemandParts {
  level: Fx;
  swing: Fx;
  kept: Fx;
  min: Fx;
  max: Fx;
}

/** A project's discount on a research price: the project's name and the price's multiplier. */
export interface ResearchDiscountView {
  project: string;
  mult: Fx;
}

export interface ResearchView {
  id: string;
  name: string;
  description: string;
  category: string;
  cost: Fx;
  /** Its price before the project discounts; `cost` when none. */
  full_cost: Fx;
  /** Each live project discount on its price (386: the Universal Research Archive's). */
  discounts: ResearchDiscountView[];
  requires: string | null;
  done: boolean;
  visible: boolean;
  /** (665) The player has met it: a program row that names it shows its card. */
  met: boolean;
  affordable: boolean;
  /** (398) The science still missing for its price; null once the stock covers it. */
  short: Fx | null;
  /** Resources whose cost exceeds their cap: refused until storage grows (267). */
  over_cap: string[];
  keep: Keep;
  /** What it does, as effect lines (289). */
  effects: EffectGroup[];
}

/** A card's scope icon (`ScopeIcon`): kept when the AI retires, kept through
 * everything, or null for run-only (the engine folds Eternal into Legacy before the reveal). */
export type Keep = 'legacy' | 'eternal' | null;

export interface AxisView {
  axis: string;
  score: Fx;
  rank: number;
  rank_score: Fx;
  next_rank_score: Fx;
  /** What its rank multiplies its boredom tool by now (515). */
  tool: Fx;
  /** Its milestone slots (283), in rank order. */
  milestones: MilestoneView[];
}

/** One milestone slot (hh-core `view::ideology_effects::MilestoneView`): `text` only once
 * revealed (any timeline's rank reached it), else the card shows "??"; `on` while the
 * current rank is at least `rank`. */
export interface MilestoneView {
  rank: number;
  revealed: boolean;
  on: boolean;
  text: string | null;
  /** What the slot gives whether revealed or not, for cheats' reveal (Matt, 289; display
   * only); null for a slot not designed yet. */
  cheat_text: string | null;
  /** The short label under the slot's circle on the card's track (349): a project's name,
   * the passive's effect, "Act 3" or "Act 4"; shown as `text` is ("??" while it is null). */
  label: string;
  /** The circle shows filled (349): a project's once reached this timeline, the passive's
   * only while it holds; never a slot with nothing in it. */
  lit: boolean;
  /** (423) The project the slot opens, by id (its hover is that project's card); null for
   * a passive or a slot with nothing in it. */
  project: string | null;
  /** (437) A project slot's ranks in words: once opened this timeline the hover's whole top
   * line ("Opened at rank 5 this timeline. Funding it needs Humanist rank 2; yours is 0."),
   * before that the sentence after `text` ("Funding it then needs Humanist rank 2."); null
   * for a passive or a slot with nothing in it. */
  gate: string | null;
  /** (437) This timeline has opened the slot's project. */
  opened: boolean;
  /** (437) The circle's lock mark: filled, and its project can't be funded now. */
  locked: boolean;
}

/** A named factor on a per-fund figure (423): "record", or a modifier source's label. */
export interface FundFactor {
  label: string;
  value: Fx;
}

/** Why an axis's score is where it is (423; hh-core `view::AxisFunding`): this run's change
 * by source and what one Fund does now. */
export interface AxisFunding {
  axis: string;
  /** The score the run started with, and the change since. */
  start: Fx;
  change: Fx;
  /** This run's own Fund commands' pushes. */
  gained: Fx;
  /** What funding each other faction took this run (zero or negative), in axis order. */
  losses: { axis: string; moved: Fx }[];
  /** One Fund of this axis adds `gain` = `gain_base` × `gain_factors`. */
  gain: Fx;
  gain_base: Fx;
  gain_factors: FundFactor[];
  /** One Fund of another axis takes `loss` = `loss_base` × `loss_factors` (this axis's
   * timeline-record factor first, when not 1). */
  loss: Fx;
  loss_base: Fx;
  loss_factors: FundFactor[];
}

/** An effect in force from an ideology rank (hh-core `view::IdeologyEffect`; its doc says
 * how each `kind` reads `value`, `rank`, `step` and `factor`). */
export interface IdeologyEffect {
  axis: string | null;
  kind: 'output' | 'land' | 'research' | 'dome' | 'relief' | 'science' | 'passive' | 'concern' | 'fade' | 'fade_talent' | 'carry_min';
  subject: string | null;
  value: Fx;
  rank: number;
  step: Fx;
  factor: Fx;
  /** The limit `value` stands at now, if it does (the land price's least, a tool's). */
  limit: Fx | null;
  /** (522) A boredom tool's amounts now, each with its math; empty for the rest. */
  math: LineMath[];
}

/** `hh_core::view::ColorView` (542): a ship color, its Earth Tech track's id and name. */
export interface ColorView {
  id: string;
  name: string;
}

/** `hh_core::view::FleetMixView` (542, docs/rules/arrival-fleets.md): the fleet by color, Earth's
 * ships and yours, those under construction included. */
export interface FleetMixView {
  /** The strength its colors combine to (0: no ship). */
  strength: Fx;
  /** Ships Earth's yards are building, counted in it. */
  building: number;
  /** Each color: the fleet's strength in it, and Earth's ships' and yours of that. */
  parts: { color: ColorView; strength: Fx; earth: Fx; yours: Fx }[];
  /** A ship of no color is in the fleet, and what one adds to each color, over its own strength. */
  plain: boolean;
  neutral_strength: Fx;
  /** The colors with the least strength; empty when even, or when every color has as much. */
  short: ColorView[];
  /** What Earth's yards build next. */
  next_ship: string | null;
}

/** `hh_core::view::ColorStrength` (555): a fleet's strength in one color. */
export interface ColorStrength {
  color: ColorView;
  strength: Fx;
}

/** `hh_core::modules::arrival::Looks` (555): how a wave looks for a fleet. */
export type Looks = 'clear' | 'close' | 'lost';

/** `hh_core::view::BattleAhead` (555, docs/ui/space.md): today's fleet against the arrival's waves. */
export interface BattleAhead {
  ships: number;
  colors: ColorStrength[];
  strength: Fx;
  /** Ships under construction, not counted. */
  building: number;
  waves: WaveAhead[];
}

export interface WaveAhead {
  wave: number;
  /** `unknown`: never fought in any timeline, everything below null; `beaten`: in this one. */
  state: 'unknown' | 'beaten' | 'ahead';
  /** Its strength at today's intel, and what that is with none (`SwarmView.strength` multiplies it). */
  strength: Fx | null;
  base: Fx | null;
  /** The fleet's strength as it would meet the wave (null: it wouldn't get this far), what it
   * would have left, and how the fight looks. */
  fleet: Fx | null;
  left: Fx | null;
  looks: Looks | null;
}

/** What a Ships-group card says of its ship (542). */
export interface ShipCardView {
  size: 'light' | 'heavy';
  color: ColorView | null;
  /** The swarm types it beats and is weak to, by name, and its damage to each (1: normal). */
  strong: string | null;
  weak: string | null;
  strong_damage: Fx;
  weak_damage: Fx;
}

/** One arrival wave at today's intel (542): its strength, that with no intel, and its types with the color that beats each. */
export interface WaveMakeup {
  wave: number;
  strength: Fx;
  base: Fx;
  units: { kind: string; name: string; count: number; share: Fx; beaten_by: ColorView | null }[];
}

export interface ProjectView {
  id: string;
  name: string;
  description: string;
  /** (665) The player has met it: a program row that names it shows its card. */
  met: boolean;
  /** How long its completions last: this timeline, or forever. */
  scope: 'timeline' | 'forever';
  /** (558) Unfinished, and a timeline's end loses what is paid in: its card says so. */
  one_timeline: boolean;
  /** The screen's group it shows in instead of its scope's (299): `ships`, or null. */
  group: string | null;
  /** A Ships-group row's ship (542), or null. */
  ship: ShipCardView | null;
  keep: Keep;
  /** Fundable now (its unlock holds and it is not done; a repeatable one is never done). */
  unlocked: boolean;
  /** Completed at least once in its scope. */
  completed: boolean;
  completions: number;
  repeatable: boolean;
  /** The next completion's costs. */
  costs: Amounts;
  progress: Amounts;
  rates: Amounts;
  /** The most each rate may be, per resource, per day. */
  max_rates: Amounts;
  /** (499) What multiplies the most it takes a day (War Footing), for the Max button's hover. */
  max_factors: Factor[];
  /** What each set rate actually gets: the last day's take where the stock fell short, else the rate (keys as `rates`). */
  actual_rates: Amounts;
  /** (504) For each set rate the last day's stock fell short of: the percentage of its rate every project not paid off got. */
  short_percents: Amounts;
  /** What excess production gave it of each resource on the last day (299); only those it gave some of. */
  excess_rates: Amounts;
  /** Days to the next completion at the actual rates plus the last day's excess; null while a cost still owed gets nothing. */
  days_to_done: number | null;
  /** A cost still owed whose set rate gets nothing from the stock (297). */
  starved: string | null;
  /** (663) Those of `short_percents` whose reserve kept back some of what the stock could have given. */
  held: string[];
  /** Cost lines paid in full toward the next completion (409): each shows "✓ Funded" in place of its rate and buttons. */
  funded: string[];
  /** What opens it (the engine's text). */
  unlock_text: string;
  /** A rank-opened project's ranks once this timeline has opened it (246; 437: the milestone
   * hover's sentence, with the player's rank while under the funding rank), or null. */
  fund_text: string | null;
  /** What it gives, as effect lines (289): the card's. */
  effects: EffectGroup[];
}

export interface ProgressView {
  now: Fx;
  target: Fx;
}

export interface QuestView {
  id: string;
  /** The condition's type (`building_owned`, `research_count`, ...). */
  kind: string;
  title: string;
  /** Mechanics text (shown in the mechanics style, never in the narrative): the one-line
   * task and what completing it does. */
  goal: string;
  reward: string;
  /** Its story's panels (the engine splits `story` at `--` lines), one modal page each,
   * shown when this quest begins; a panel's paragraphs are split by a blank line. */
  story: string[];
  progress: ProgressView | null;
  sub_objectives: { id: string; label: string; done: boolean; progress: ProgressView | null }[];
  /** (564) A quest done in one hands-free run on the startup program: whether this run counts. */
  run: QuestRunView | null;
  /** (599) Busy Skies: its target with no intel and the swarm's multiplier, once intel raises it. */
  intel: { base: Fx; mult: Fx } | null;
  /** Its number, if it carries one: a chain quest's from the chain (`1.5`), a side quest's from
   * its row (`2.a`). */
  beat: string | null;
  /** The act it belongs to. */
  act: number | null;
  /** A later chain quest exists (false on the last). */
  more: boolean;
  /** Its picture's file stem in `src/assets/quests/` (`questPicture`), null when it has none. */
  picture: string | null;
}

/** (564) Whether this run counts for such a quest, or why it can't. */
export interface QuestRunView {
  standing: 'counts' | 'before_quest' | 'locked' | 'not_yet' | 'no_startup' | 'not_loaded' | 'by_hand';
  /** What the player did by hand, on `by_hand`. */
  ended: HandStep | null;
  /** What it takes besides: on `not_yet` the step that lets this run count (573), else what the
   * next run needs, a startup program or Program A's edits saved. */
  needs: 'save_over' | 'load' | 'mark' | 'mark_load' | 'save_mark' | 'write' | 'startup' | 'save' | null;
}

export interface StoryView {
  id: string;
  title: string;
  /** A one-off event's one line (empty on a quest, and on a one-off without one). */
  summary: string;
  /** A quest's mechanics text: its task and what completing it did (empty on an event). */
  goal: string;
  reward: string;
  /** A one-off event's mechanics text: what it does (empty on a quest). */
  effect: string;
  /** A one-off event's text (empty on a quest, and on a one-off with a `story`). */
  body: string;
  /** A quest's (or a once one-off's) story panels, shown when it began; empty on a quest that
   * completed or was skipped though its turn never came (629). */
  story?: string[];
  /** A quest's payoff panels (chain or side), its completion modal's text (empty: that modal shows
   * its title, goal and reward alone; also on a quest skipped before its turn came, 629). */
  payoff?: string[];
  /** A main-story quest (false for a side quest; absent on event texts). */
  chain?: boolean;
  /** Its number, on quests that carry one (as `QuestView.beat`). */
  beat?: string | null;
  /** A chain quest's act (`content/acts.json`); null for the rest. */
  act?: number | null;
  /** A quest's picture's file stem (`questPicture`), null when it has none. */
  picture?: string | null;
  /** A chain quest a later quest's goal skipped (299): completed, told by no popup of its own but
   * listed in Ahead of Schedule (564). */
  skipped?: boolean;
  /** A new system's card (582, 594): the scene, or the main quest whose completion popup, its
   * own popup comes right after, and only then; null for the rest. */
  after_scene?: string | null;
  after_quest?: string | null;
  /** What the popup's picture shows, on a card that introduces a page (603); null for the rest. */
  shows?: ShowsView | null;
  /** (635) No popup: Events alone lists it. */
  quiet?: boolean;
  /** The day a one-off event fired this run; null on a quest. */
  day?: number | null;
}

/** Where a system card's picture points (603; `ui/CardPicture.tsx`): a nav tile, and on its page an
 * adversary or Earth Tech tracks (`sharp`: the ones the card is about; the rest are blurred). */
export interface ShowsView {
  panel: string;
  adversary: string | null;
  tracks: { id: string; name: string; sharp: boolean }[];
  /** On the Projects page, the ship beside the Ships heading, by its project. */
  ship: { id: string; name: string } | null;
}

/** One project completion this run: its popup and its Events line. */
export interface ProjectDoneView {
  id: string;
  name: string;
  day: number;
  /** Which completion in its scope it was (1 for the first). */
  completion: number;
  /** What that completion cost in total. */
  costs: Amounts;
  /** A ship's (667): what its popup draws and says. */
  ship: ShipDoneView | null;
}

/** A finished ship's popup: its type's id, whether it is built once a timeline (AEGIS: the larger
 * popup), its one sentence of story, and Earth's fleet as it joined: the ships with it, the
 * strength without it and with it, as the Space screen counted them that day. */
export interface ShipDoneView {
  id: string;
  flagship: boolean;
  story: string;
  ships: number;
  before: Fx;
  after: Fx;
}

/** A side quest started (its trigger happened) or completed. */
export interface SideQuestView {
  id: string;
  beat: string | null;
  title: string;
  /** Mechanics text: the one-line task and what completing it does. */
  goal: string;
  reward: string;
  /** Its story's panels, one popup page each. */
  story: string[];
  /** Its payoff's panels once done (its Story card shows them after its story); empty while open. */
  payoff: string[];
  /** The chain quest it branches off (its completion started it). */
  parent: string | null;
  done: boolean;
  progress: ProgressView | null;
  /** Its picture's file stem (`questPicture`), null when it has none. */
  picture: string | null;
  /** Its reward's scope icon; null when it has no reward of its own. */
  keep: Keep;
}

/** An act the story has reached. */
export interface ActView {
  act: number;
  name: string;
}

/** A crop of a scene's painting: its focus point (percent) and zoom (percent, 100 the whole). */
export interface Frame {
  x: number;
  y: number;
  zoom: number;
}

/** One full-screen slide of an act scene (hh-core `content::SlideView`). */
export interface SlideView {
  id: string;
  /** An act's card: its image and `title`, nothing else. */
  card: boolean;
  /** Its panel's file stem (`src/assets/scenes/<stem>.webp`). */
  image: string;
  title: string;
  text: string;
  view: Frame | null;
  /** A slow pan from the first crop to the second. */
  pan: [Frame, Frame] | null;
}

/** A range of counts from 1, `to` inclusive, open-ended when null (hh-core `content::Span`). */
export interface Span {
  from: number;
  to?: number | null;
}

/** When a big beat plays (hh-core `content::SceneTrigger`): the calendar reaching `year` in
 * a timeline numbered within `timelines`, Earth's fall counted within `falls`, a wave of
 * scouts or a scout destroyed counted within `waves` or `kills` in a timeline within `timelines`. */
export type SceneTrigger =
  | { on: 'year'; year: number; timelines: Span }
  | { on: 'fall'; falls: Span }
  /** `once` (357): plays once a career, in the first timeline whose scouts reach `waves`. */
  | { on: 'scouts'; waves: Span; timelines: Span; once?: boolean }
  | { on: 'scout_kills'; kills: Span; timelines: Span }
  /** ATLAS is met (306): once a career. */
  | { on: 'atlas_met' }
  /** An arrival is won (609): once a career, the first timeline that ends `won`. */
  | { on: 'won' };

/** A scene (`content/scenes.json`, texts filled in). An act scene (`act`): its slides, then
 * its objective modal (`quest`'s numbered title, the summary's paragraphs, its goal and
 * picture). A big beat (`trigger`, 215): its slides only (`quest` empty), or one normal
 * modal (`modal`). */
export interface SceneView {
  id: string;
  act: number | null;
  trigger: SceneTrigger | null;
  modal: boolean;
  name: string;
  slides: SlideView[];
  quest: string;
  title: string;
  summary: string[];
  goal: string;
  picture: string | null;
  /** The objective modal shows the arrival's date as a UI line (258). */
  arrival: boolean;
  /** The objective modal's painting, a scene panel's stem, in place of `picture` (261). */
  panel: string | null;
}

/** One entry of the achievements grid (282). */
export interface AchievementView {
  id: string;
  name: string;
  description: string;
  earned: boolean;
  /** Its count now in its scope (today, this run or this timeline); null for one only an event settles. */
  progress: ProgressView | null;
  /** Why it can't be earned now, though it can later ("From Act 2", "Not this run", "Not this timeline"); null when it can. */
  closed: string | null;
}

/** A row of the grid: pays its reward once `needed` entries are earned (all but one). */
export interface AchievementRowView {
  id: string;
  name: string;
  stage: string;
  /** (532) A hands-free row: its entries are done in one hands-free run or timeline. */
  hands_free: 'run' | 'timeline' | null;
  reward: string;
  visible: boolean;
  earned: number;
  needed: number;
  paid: boolean;
  entries: AchievementView[];
}

/** hh-core `state::HandAct`: what the player did by hand that a program line can do. */
export type HandAct =
  | 'program' | 'load' | 'processors' | 'variable' | 'building' | 'running' | 'land' | 'research'
  | 'fund' | 'atlas' | 'cipher' | 'earth_tech' | 'chorus_tech' | 'talents' | 'launch' | 'pads' | 'loading_priority' | 'mass_driver' | 'retire' | 'reserve';

/** hh-core `state::HandStep`: the hand action that ended a hands-free run or timeline. */
export interface HandStep {
  what: HandAct;
  run: number;
  /** The run's day, the first being 1. */
  day: number;
}

/** (532) What the hands-free marker shows. */
export interface HandsFreeView {
  /** The run's days, day 1 to today. */
  days: number;
  /** What ended the run's; null while it is hands-free. */
  run_ended: HandStep | null;
  /** The timeline's shows: the Hands-free timelines row does (566). */
  timeline: boolean;
  timeline_ended: HandStep | null;
}

export interface AchievementsView {
  rows: AchievementRowView[];
  /** (532) The hands-free marker's; null in Act 1. */
  hands_free: HandsFreeView | null;
  missing_allowed: number;
  /** Entries earned in an ordinary row that reveal the next one. */
  reveal_after: number;
  /** The wave achievements (290), apart from the grid; known once the arrival was seen. */
  waves: WaveAchievementView[];
  waves_known: boolean;
}

export interface WaveAchievementView {
  id: string;
  wave: number;
  name: string;
  description: string;
  earned: boolean;
  lines: EffectGroup[];
}

export interface RunStats {
  credits_earned: Fx;
  shipments: number;
  buildings_built: number;
  research_completed: number;
  peak_energy: Fx;
  best_launch: Fx;
  /** Cargo every launch carried this run, by good (absent while none). */
  shipped?: Amounts;
  produced: Amounts;
}

export interface LastRun {
  run: number;
  days: number;
  forced: boolean;
  /** Act 1's end (288): the Telescope retired it; the act scene tells it, no run summary. */
  act1_end?: boolean;
  stats: RunStats;
  /** (532) An ideology ended it below 0, so it went back to 0. */
  ideology_reset?: boolean;
  /** (526) Its last credits, sent to Earth's shipyards (absent: none went). */
  sent?: SentCredits;
}

/** hh-core `state::SentCredits`: credits a retirement sends and the ship points they become. */
export interface SentCredits {
  credits: Fx;
  points: Fx;
}

export interface Activity {
  day: number;
  kind: string;
  id: string;
  amount?: Fx;
  quantity?: Fx;
  /** (644) A launch's: the label of the demand it sold at; absent in a save from before it. */
  tier?: DemandTier;
}

/** The game's four demand labels (the engine's `demand::TIERS`). */
export type DemandTier = 'LOW' | 'MEDIUM' | 'HIGH' | 'VERY HIGH';

export interface CareerView {
  retirements: number;
  best_run_days: number;
  /** (536) The Selene stipend the next run starts with, and its rule. */
  starting_credits: Fx;
  starting_credits_rule: string;
  /** (541) The propellant it gives beside them. */
  starting_propellant: Fx;
  boredom_resistance: Fx;
  max_ideology_ranks: Record<string, number>;
}

/** (535) This timeline's runs so far (hh-core `view::TimelineRunsView`): the best of each figure
 * over its finished runs (null before one ends), and all of them with this one together. */
export interface TimelineRuns {
  best: { credits_earned: Fx; shipments: number; buildings_built: number; research_completed: number; peak_energy: Fx; days: number } | null;
  total: { credits_earned: Fx; shipments: number; buildings_built: number; research_completed: number; days: number };
}

/** (489) One thing the next run starts with (hh-core `view::StartRow`) and its parts by source. */
export interface StartRow {
  kind: 'resource' | 'building' | 'research' | 'ideology' | 'program';
  id: string;
  name: string;
  /** A research item's category (its chip's color); null for the rest. */
  category: string | null;
  amount: Fx;
  parts: { label: string; amount: Fx }[];
}

/** (489, 650) What a retirement now would bring (hh-core `view::NextStart`): what the next run starts with, and
 * the years before it, null without a calendar (Act 1). `days` is 0 when none pass. */
export interface NextStart {
  rows: StartRow[];
  /** Of its processors, those CIPHER holds from the start (666). */
  hacked: number;
  away: { days: number; year: number; tracks: { id: string; name: string; gain: Fx; reached: string[] }[] } | null;
}

/** A completed project's rewards in force: its card's lines, all its completions together. */
export interface LiveReward {
  id: string;
  name: string;
  effects: EffectGroup[];
}

export interface NextRunView {
  best_run_days: number;
  boredom_resistance: Fx;
  /** Where that resistance starts, its most, and what it covers. */
  resistance_hint: string;
  /** (650) The days a run must last to raise that resistance above today's; null at its most. */
  days_to_raise: number | null;
  /** (650) The Selene stipend's credits after this run and its rule then, and the credits a run must earn to raise
   * them above today's; null when no run can. */
  starting_credits: Fx;
  starting_credits_rule: string;
  credits_to_raise: Fx | null;
  /** What this run has earned toward it: a project's fixed credits don't count (666). */
  credits_toward: Fx;
  ideology: AxisView[];
  /** Days would pass before the next run, so the scores fade. */
  ideology_fades: boolean;
  /** (548) The least ideology score a run starts with: one under it starts at 0. */
  ideology_min: string;
  /** (526) What a retirement now would send to Earth's shipyards; null when nothing would go. */
  sent: SentCredits | null;
}

/** A timeline (hh-core `state::Timeline`): the calendar and the swarm's arrival. */
export interface TimelineView {
  number: number;
  /** The calendar day: days since the first day of the start year (every timeline starts at Act 2's year); each retirement's gap counts too. */
  day: number;
  /** The calendar day the swarm arrives. */
  arrival: number;
  /** This timeline's Earth Tech: each track's points, and each upgrade reached with its calendar day. */
  earth_tech: { tracks: Record<string, Fx>; reached: Record<string, number> };
  /** Its runs, chart samples and milestones so far (243). */
  chronicle: Chronicle;
}

/** A scout gone (hh-core `state::ScoutGone`): `destroyed`, or (in a timeline's record)
 * `here` at its end. Days are calendar days. */
export interface ScoutGone {
  number: number;
  kind: string;
  wave: number;
  arrived: number;
  left: number;
  outcome: 'destroyed' | 'here';
}

/** A past timeline (hh-core `state::TimelineEnd`). */
export interface TimelineEnd {
  number: number;
  /** The waves it beat for the first time in any timeline (290: its wave achievements). */
  wave_achievements?: number[];
  /** The calendar day it ended on, and its year. */
  days: number;
  year: number;
  /** Earth Tech made in it: what was sent (funnel, Proving Grounds), not passive. */
  earth_tech_made: Fx;
  /** `fell`, `won` (232: the arrival's last wave beaten). */
  outcome: string;
  /** Credits earned in all its runs (the credit record counts them without its own bonus, hh-core
   * `TimelineEnd::credits_base`), and each axis's positive investment (the ideology records' measure). */
  credits_earned: Fx;
  invested: Record<string, Fx>;
  /** The arrival's waves fought (232; the battle view replays the last), Earth's warships
   * as they met the arrival (at the end if no wave was fought). */
  battles: WaveFight[];
  fleet: string[];
  /** That fleet's strength estimate as it met the arrival (258). */
  fleet_strength: Fx;
  /** Its scouts, in the order they came. */
  scouts: ScoutGone[];
  /** Insight made in it, none it started with (the Insight record's measure, 534). */
  insight: Fx;
  /** Its runs, chart samples and milestones (243). */
  chronicle: Chronicle;
}

/** A moment on a timeline's run bar (hh-core `state::When`, 243): a calendar day, or in
 * timeline 1's Act 1 a day of Act 1's own (runs and gaps; `Chronicle.act1_days` long). */
export interface When {
  day: number;
  act1?: boolean;
}

/** One run on the bar (hh-core `state::RunMark`); `end` null while it plays. */
export interface RunMark {
  run: number;
  start: When;
  end: When | null;
  days: number;
  credits: Fx;
  he3: Fx;
  shipments: number;
  best_launch: Fx;
  peak_energy: Fx;
  buildings: number;
  /** `retired`, `forced_retirement`, `act1_end`, or the timeline's outcome; null while it plays. */
  ended: string | null;
}

/** A chart sample (hh-core `state::Sample`): ideology empty (absent) inside a gap. */
export interface ChartSample {
  day: number;
  earth_tech: Fx;
  fleet: Fx;
  credits: Fx;
  ideology?: Record<string, Fx>;
}

/** A milestone (hh-core `state::PinMark`): its log kind and id. */
export interface PinMarkView {
  at: When;
  kind: string;
  id: string;
}

/** What the Timeline view draws of one timeline (hh-core `state::Chronicle`, 243). */
export interface Chronicle {
  act1_days?: number;
  runs: RunMark[];
  samples: ChartSample[];
  pins: PinMarkView[];
}

/** One timeline record (hh-core `timeline::Record`, 324): its raw measure, the ended timeline
 * it comes from (0: none yet), that timeline's arrival waves won and its wave bonus. */
export interface TimelineRecord {
  value: Fx;
  timeline: number;
  waves: number;
  bonus: Fx;
}

/** The timeline records (hh-core `view::RecordsView`, 216) and what each does now. Each is
 * the ended timeline with the best effect times its wave bonus (324). */
export interface RecordsView {
  credits: TimelineRecord;
  credit_mult: Fx;
  axes: { axis: string; invested: TimelineRecord; rank: number; cross_factor: Fx }[];
  /** The Insight record (223), the share a new timeline starts with, and that start. */
  insight: TimelineRecord;
  insight_carry: Fx;
  /** (532) What raises that share, by name. */
  insight_carry_from: Factor[];
  insight_start: Fx;
  /** The Earth Tech record (246), and the base control (Focus share) it gives. */
  earth_tech: TimelineRecord;
  focus_base: Fx;
  /** `record_wave_bonus`: each wave won adds this to its timeline's wave bonus. */
  wave_step: Fx;
}

/** The timeline summary (hh-core `view::EndSummary`): the last end against the one before. */
export interface EndSummary {
  end: TimelineEnd;
  prior: TimelineEnd | null;
  /** The arrival waves it won, and its wave bonus on the records it holds (324). */
  waves: number;
  wave_bonus: Fx;
  before: RecordsView;
  after: RecordsView;
  /** Each arrival wave it fought, summed up (273), as `end.battles`. */
  battle_summaries: BattleSummary[];
}

/** One part of a "Pick one" Earth Tech upgrade (hh-core `view::TechPartView`). */
export interface EarthTechPartView {
  id: string;
  name: string;
  description: string;
  picked: boolean;
  /** The calendar day it was picked this timeline. */
  picked_day: number | null;
  /** What it does, as effect lines (289). */
  effects: EffectGroup[];
}

/** An Earth Tech upgrade (hh-core `view::UpgradeView`). */
export interface EarthTechUpgradeView {
  id: string;
  /** Its row in the grid every track shares (268: 1 first) and that row's threshold. */
  row: number;
  threshold: Fx;
  name: string;
  description: string;
  /** Its points came this timeline (a branch: it then waits for a pick), and the calendar
   * day they did. */
  reached: boolean;
  reached_day: number | null;
  /** Gives its effects now (a plain upgrade reached, a branch picked). */
  held: boolean;
  /** A branch reached and not picked: it gives nothing until picked, holding up nothing (293). */
  waiting: boolean;
  /** The first timeline it was reached in, if ever. */
  seen_in: number | null;
  /** The track's last row (248): its capstone. */
  capstone: boolean;
  /** Its name shows (270): reached, seen before, its open track's next row, or a row shown
   * from the start. Otherwise "??". */
  known: boolean;
  /** (665) One of Act 3's: drawn in Act 3's own look (ui/Act3.tsx). Not sent until Chorus Tech is open. */
  act3: boolean;
  parts: EarthTechPartView[];
  /** What it does, as effect lines (289; a "Pick one": on its parts), and its add-on's
   * (268: a second, smaller effect held with the row; empty for a row without). */
  effects: EffectGroup[];
  addon_effects: EffectGroup[];
}

/** An Earth Tech track (hh-core `view::TrackView`). */
export interface EarthTechTrackView {
  id: string;
  name: string;
  description: string;
  /** Why it is locked ("Not open yet"), or null. */
  locked: string | null;
  /** A scene opens it and it isn't open yet (Fringe before Dr. Quinn's scene): the view hides it whole (289, P7). */
  hidden: boolean;
  /** It grows on its own (248: Fringe doesn't; ticked, it takes Focus as any track: 444). */
  passive: boolean;
  points: Fx;
  ticked: boolean;
  /** Its gain a day at the next day's projected rates (the sum of the parts after it):
   * passive (what projects, the Cortex and the Rationalist rank add to Earth's own research included, less Focus's share while
   * Focus runs), its share of Focus when checked, and its share of the funnel's and Proving Grounds' when
   * it is a target (both times `active_mult`). */
  rate: Fx;
  from_passive: Fx;
  from_focus: Fx;
  from_funnel: Fx;
  from_proving_grounds: Fx;
  /** What completed projects grant it a day (248: Fringe's branch project). */
  from_project: Fx;
  /** What a Cortex talent adds to it with the day's Fund commands (516). */
  from_funds: Fx;
  /** Its lever (270, the track passive): its text, its rows reached and the factor now. */
  lever_text: string;
  lever_rows: number;
  /** (431) Its Tech level: the nodes reached this timeline by position, an empty slot counted. */
  level: number;
  lever: Fx;
  upgrades: EarthTechUpgradeView[];
}

/** Earth Tech (hh-core `view::EarthTechView`, docs/rules/earth_tech.md): null before Act 2. */
export interface EarthTechView {
  /** The funnel's percent of what is left of each day's new science, and the step it moves in. */
  funnel: number;
  funnel_step: number;
  /** The next day's, projected (234; the day just played's when it ends the run), by source. */
  passive: Fx;
  /** Earth's own research a day by source, after every multiplier (444): the scientists' own
   * first (`source` own), then each project's (its id), the Cortex's (448: cortex) and the
   * Rationalist rank's (515: rationalist). */
  own_sources: { source: string; name: string; per_day: Fx }[];
  /** (548) The Earth Tech each of `tracks` (names) started the timeline with, made by `year`; null where the config starts them with none. */
  start: { points: Fx; year: number; tracks: string[] } | null;
  from_funnel: Fx;
  from_proving_grounds: Fx;
  /** Focus (237; Earth Tech control, 246): its share of passive (the record's base, `focus_record`
   * made giving `focus_base`, plus `focus_projects`), and what it sends a day to the `checked` tracks, × `active_mult` (448;
   * 0 with none checked). */
  focus_record: TimelineRecord;
  focus_base: Fx;
  focus_share: Fx;
  focus: Fx;
  /** What each completed project adds to Focus's share (448). */
  focus_projects: { project: string; name: string; share: Fx }[];
  checked: string[];
  /** Earth's own research through a retirement's gap now (444): `focused` on the ticked open
   * `tracks`, or even over those with passive growth; null when a retirement costs no days. */
  gap: { focused: boolean; tracks: string[] } | null;
  /** Active: the funnel's and Proving Grounds' times a Cortex Theorem's multiplier (its part
   * per positive ideology rank), which is Focus's too (448); 1 without it. */
  active_mult: Fx;
  active: Fx;
  /** What multiplies the tracks' gains now, by source (516; `track` null: every track's),
   * already in the rates shown. */
  gains: { source: string; track: string | null; value: Fx }[];
  /** Earth Tech made this timeline: what was sent (funnel, Proving Grounds), not passive. */
  made: Fx;
  /** The tracks the funnel's and Proving Grounds' output goes to now. */
  targets: string[];
  /** A "Pick one" upgrade waits for a pick. */
  waiting: boolean;
  /** Each row's threshold, row 1 first (268): the rows every track shares, the view's one
   * scale. An upgrade sits in its `row`; a row a track leaves empty is an empty slot. */
  thresholds: Fx[];
  tracks: EarthTechTrackView[];
}

/** A talent's effect (hh-core `view::cortex::EffectView`, content/cortex_effects.json). */
export interface CortexEffectView {
  /** The keys its terms name (none: a grant only). */
  keys: string[];
  /** "Boredom cap +1000". */
  text: string;
  /** What one rank does, as effect lines (289). */
  lines: EffectGroup[];
}

export type CortexNodeKind = 'node' | 'split' | 'end' | 'bridge';
export type CortexNodeState = 'owned' | 'partial' | 'buyable' | 'open' | 'locked';

export interface CortexNodeView {
  id: string;
  sector: string;
  kind: CortexNodeKind;
  /** Its name (a split: "Pick one: A or B"). */
  name: string;
  ranks: number;
  /** Its rank in the build (the queued plan, or the active setup with none queued). */
  rank: number;
  /** What works now: the active setup's rank and pick. */
  active_rank: number;
  active_pick: number | null;
  /** How the build differs from what works now (224): an addition starts the first day it
   * can (a point frees up, a talent joined to it becomes active) or at the next retirement; a
   * removal or switch waits for the next retirement. */
  pending: 'adding' | 'removing' | 'switching' | null;
  /** (376) An open Cortex draft changed its rank or pick: uncommitted until play resumes. */
  draft: boolean;
  /** (516) The draft's addition works from Resume: its point is there. */
  on_resume: boolean;
  /** The lines drawn to it from nearer the core (none: it opens from the core). */
  req: string[];
  /** Every talent a line joins it to: any one at full rank opens it (455). */
  near: string[];
  parts: { name: string; effect: CortexEffectView | null }[];
  pick: number | null;
  state: CortexNodeState;
  effect: CortexEffectView | null;
  remove_blocked: string | null;
}

export interface CortexTheoremView {
  id: string;
  name: string;
  sectors: string[];
  axioms: number;
  /** Learned in the build, and in the active setup (working now). */
  learned: boolean;
  active: boolean;
  /** (376) An open Cortex draft learned or dropped it: uncommitted until play resumes. */
  draft: boolean;
  can_learn: boolean;
  /** (461) Learned and not working yet: a right-click takes it back. */
  can_unlearn: boolean;
  effect: CortexEffectView | null;
}

/** A Cortex setup as the engine holds one (hh-core `state::CortexSetup`): opaque to the
 * page but for `order`, which it never reads for a rule. */
export interface CortexSetup {
  ranks?: Record<string, number>;
  picks?: Record<string, number>;
  theorems?: string[];
  order?: string[];
}

/** (432) One edit of the planner's plan (hh-core `cortex::PlanEdit`). */
export type CortexPlanEdit =
  | { type: 'add'; node: string; part: number | null }
  | { type: 'remove'; node: string }
  | { type: 'learn'; theorem: string }
  | { type: 'unlearn'; theorem: string }
  | { type: 'load'; setup: unknown }
  | { type: 'clear' };

/** (432) A plan as the Cortex draws it over the real tree (hh-core `view::cortex::PlanView`):
 * the tree's rules with the point limit lifted, the plan's own Axioms only. */
export interface CortexPlanView {
  /** Points the plan uses (one a rank) and its entries (ranks and Theorems). */
  points: number;
  talents: number;
  axioms_free: number;
  sectors: { id: string; axioms: number; axioms_free: number }[];
  /** `numbers`: each rank's place in the plan's order, from 1. */
  nodes: { id: string; rank: number; pick: number | null; state: CortexNodeState; remove_blocked: string | null; numbers: number[] }[];
  theorems: { id: string; learned: boolean; can_learn: boolean; number: number | null }[];
}

/** (598) Why the loaded talent setup spends none of the free points (hh-core `PlanWait`). */
export type PlanWait =
  | { kind: 'complete' }
  | { kind: 'choose'; what: string }
  | { kind: 'take'; talent: string }
  | { kind: 'axioms'; theorem: string };

/** The Cortex (hh-core `view::cortex`, docs/rules/cortex.md): null until its unlock. */
export interface CortexView {
  insight: Fx;
  /** Talent points earned and free in the build (the queued plan, or the active
   * setup with none queued). */
  points: number;
  free: number;
  /** (408) Talents (ranks plus Theorems) active now; those the build adds and takes away at
   * the retirement (by rank; a draft's own additions start at Resume), split parts
   * switching, and the points the retirement returns (negative: spends): the header's
   * retirement line. */
  active_talents: number;
  talents_added: number;
  talents_removed: number;
  switches: number;
  points_back: number;
  /** A build is queued for the next retirement (224). */
  pending: boolean;
  /** (458) The build is a respec's: it starts whole at the retirement, no addition before. */
  waits: boolean;
  /** (376) A Cortex draft is open (edits made while paused work nothing until play resumes),
   * and how many nodes and Theorems it changed. */
  draft: boolean;
  draft_changes: number;
  /** Of `points`, those kept for good: Artificial Cognition's first completion (290), quest
   * and achievement rewards. */
  bonus_points: number;
  /** (513) Of `points`, those held Earth Tech rows give this timeline, each by its row's name. */
  earth_tech_points: { name: string; points: number }[];
  /** (664) Of `points`, those Chorus Tech's picks held now give, each by its name. */
  chorus_points: { name: string; points: number }[];
  /** A free point some open talent could take: the nav tile's green dot (290). */
  spendable: boolean;
  /** A loaded setup's list is the plan (290): `waiting` entries not yet taken, the `next` one's name and effect,
   * the `name` of the setup it was loaded from and why free points stay unspent (`wait`; 598). */
  auto: { name: string | null; wait: PlanWait | null; waiting: number; next: string | null } | null;
  next_cost: Fx;
  next_progress: Fx;
  to_next: Fx;
  axioms: number;
  axioms_free: number;
  /** Of `axioms`, those Earth Tech's held Axiom nodes give (268). */
  axioms_earth_tech: number;
  yield_mult: Fx;
  /** Each branch with its Axioms (270: typed by branch): earned, free in the build, and of
   * those earned, Earth Tech's. */
  sectors: { id: string; name: string; axioms: number; axioms_free: number; axioms_earth_tech: number }[];
  nodes: CortexNodeView[];
  theorems: CortexTheoremView[];
  /** The Talents library (360): each saved setup, its talent count, why it can't load now. */
  talents: { setup: number; name: string; points: number; blocked: string | null; load: Action }[];
}

/** The timeline (hh-core `view::SagaView`): calendar, the swarm's arrival, records, past timelines. */
export interface SagaView {
  revealed: boolean;
  timeline: TimelineView | null;
  /** Days left to the swarm (null before the discovery, the Telescope's). */
  days_left: number | null;
  /** The calendar year now and the swarm's arrival year (null before the reveal: Act 1 has no calendar). */
  year: number | null;
  arrival_year: number | null;
  /** The arrival's day in its year, 1-based (258: the Countdown's date line). */
  arrival_day: number | null;
  /** The calendar's first year (calendar day 0; Act 1 spans it to `act2_year`). */
  start_year: number;
  /** The year every timeline starts in. */
  act2_year: number;
  days_per_year: number;
  /** Years a retirement costs. */
  retire_years: Fx;
  /** This timeline so far. */
  credits_earned: Fx;
  invested: Record<string, Fx>;
  records: RecordsView;
  /** The last timeline's end (null before the first). */
  last_end: EndSummary | null;
  ended: number;
  history: TimelineEnd[];
  /** The year a retirement now comes back online in (null: no retirement possible). */
  back_online_year: number | null;
  /** Each chronicle pin's name and what it opened, keyed `kind:id` (243). */
  pins: Record<string, { name: string; opened: string; effects: EffectGroup[] }>;
  /** The chart's figures now: the Timeline view's live point. */
  chart_now: ChartSample | null;
  /** (489) How each record's bonus grows or levels off, for its hover. */
  record_hints: { credits: string; axis: string; earth_tech: string };
}

/** The speculators (hh-core `view::SpeculatorsView`, 483). */
export interface SpeculatorsView {
  /** A wave has landed this run. */
  landed: boolean;
  /** Days until the next wave, and from one to the next. */
  countdown: number;
  every: number;
  /** Each tradeable good's speculators and the share of its demand they take, in the markets' order. */
  markets: CrowdView[];
  /** The share of each market's speculators that leaves a day, and how many the working Arbitrage
   * Engines remove from each. */
  leave: Fx;
  removed: Fx;
  /** Fewer than this left on a market after a morning's leaving: none are (548). */
  crowd_min: Fx;
  /** How many each Promote removes from its good (0 without the talent). */
  promote_removed: Fx;
  /** The next wave as it stands today, with Threat Forecasting this run. */
  forecast: WaveView | null;
}

export interface CrowdView {
  good: string;
  speculators: Fx;
  /** Share of what the good would pay that they take, after demand's floor and ceiling. */
  taken: Fx;
}

/** (483) The next wave as it would land today. */
export interface WaveView {
  size: Fx;
  /** Big enough to land (at least `min`). */
  lands: boolean;
  min: number;
  /** The credits that size it, over how many days they were earned, and how many bring one speculator. */
  credits: Fx;
  credit_days: number;
  per_speculator: Fx;
  /** What the talents leave of it (1: all). */
  mult: Fx;
  /** How many go to each good, in the markets' order. */
  split: { good: string; speculators: Fx }[];
}

/** ATLAS's next action (306). */
export type AtlasAction = 'land_tax' | 'grid_disruption' | 'lunar_fracking';

/** ATLAS (hh-core `view::AtlasView`, 306, 477). */
export interface AtlasView {
  /** His strength at the land owned now, a percent (0 until he has noticed the player). */
  strength: Fx;
  /** (307) He has noticed the player this timeline; the land owned at which he does, the land
   * where his strength starts and where it is full, and the land owned now. */
  noticed: boolean;
  /** (664) The Chorus Tech pick that silenced him until this timeline ends, by name. */
  silenced: string | null;
  notice_land: Fx;
  stir_land: Fx;
  full_land: Fx;
  land_owned: Fx;
  /** Days until his next action. */
  countdown: number | null;
  /** His actions landed with an effect this timeline. */
  acted: number;
  /** Each of his actions, in his cycle's order: its effect's size now (a share), the days until it
   * is gone (0: none under way), and what it took over the last full day, in Credits, Energy or
   * Regolith (609; null: none under way, or no day played yet this run). */
  effects: { action: AtlasAction; size: Fx; days: number; taken: Fx | null }[];
  /** The Insight he wants before his next action (0: nothing), what is paid of it, what is
   * left, and what a day would cover that in time (null: he acts before any more comes in). */
  price: Fx;
  paid: Fx;
  owed: Fx;
  a_day: Fx | null;
  /** How much weaker his next action is for what is paid, and paid in full (shares). */
  cut: Fx;
  full_cut: Fx;
  /** The percent of new Insight that goes to him until his price is met; why the player can't
   * set it now, if so. */
  share: number;
  share_blocked: string | null;
  /** With Threat Forecasting done this run, his next action and his timeline. */
  next_action: AtlasAction | null;
  timeline: { days: number; spikes: AtlasSpike[] } | null;
}

/** CIPHER (hh-core `view::CipherView`, 666). */
export interface CipherView {
  /** He has noticed the player this timeline; the credits earned in it at which he does, those from
   * which his share is largest, and those earned so far. */
  noticed: boolean;
  start_credits: Fx;
  full_credits: Fx;
  credits: Fx;
  /** His share of the processors, whether or not a ransom lifts his hold, what it would be without the
   * player's projects, and the smallest and largest that can be. */
  share: Fx;
  full_share: Fx;
  share_min: Fx;
  share_max: Fx;
  /** The processors he holds, of all there are, the fewest he leaves the player, and those he would take if the
   * ransom running ended now. */
  hacked: number;
  processors: number;
  leaves: number;
  returning: number;
  /** The days left of the ransom running (0: none), and how many one lasts. */
  ransom_left: number;
  ransom_days: number;
  /** The next ransom's price, the one's after it, and whether it can be paid now. */
  price: Fx;
  next_price: Fx;
  can_pay: boolean;
  /** The Autopay switch, and the credits it keeps (the Credits reserve). */
  autopay: boolean;
  kept: Fx;
  /** His hold is ended until this timeline ends. */
  ended: boolean;
  /** The projects that weaken him, in order. */
  projects: { id: string; name: string; done: boolean; open: boolean }[];
}

/** One spike of ATLAS's timeline: it lands `from` days from now (0: under way) at `size` and
 * falls evenly to 0 at `to`; `full`, its size with nothing paid; the heights, both as a share
 * of the most that action can be. */
export interface AtlasSpike {
  action: AtlasAction;
  from: number;
  to: number;
  size: Fx;
  full: Fx;
  height: Fx;
  full_height: Fx;
}

/** A source of cores (hh-core `view::CoreSource`), once a timeline: a project, a research item or an
 * Earth Tech row. */
export interface CoreSource {
  kind: 'project' | 'research' | 'earth_tech';
  id: string;
  name: string;
  /** Cores it gives a timeline. */
  gives: number;
  /** It has given them this timeline. */
  done: boolean;
  /** What opens it, while it is listed and not open yet (666; null: it is open). */
  waits: string | null;
  /** Its price now, by resource (none once done, nor for a row). */
  costs: [string, Fx][];
  /** Where an Earth Tech row is: its track's name, its Tech level and the points still to go. */
  row: { track: string; level: number; left: Fx } | null;
}

/** One of Chorus Tech's picks (hh-core `view::PickView`). */
export interface ChorusPickView {
  id: string;
  name: string;
  cores: number;
  state: 'can_take' | 'taken' | 'short';
  /** Cores it still needs. */
  short: number;
  /** What it does, with the numbers as they are now. */
  says: Said[];
  taken_day: number | null;
  taken_track: string | null;
  /** The open Earth Tech tracks it can be taken on, each with the rows it would reach now (a
   * row's name null while the Earth Tech page shows it as "??"); empty for a pick that takes none. */
  tracks: { id: string; name: string; rows: { row: number; name: string | null }[] }[];
}

/** Chorus Tech (664; hh-core `view::ChorusView`, docs/rules/chorus.md). */
export interface ChorusView {
  /** Cores left to spend, those spent this timeline, and those each timeline starts with. */
  free: number;
  spent: number;
  start: number;
  /** The free cores pay for some pick not taken: the nav tile's dot. */
  spendable: boolean;
  sources: CoreSource[];
  picks: ChorusPickView[];
}

/** hh-core's `View` (crates/hh-core/src/view.rs). */
export interface View {
  tick: number;
  day: number;
  run: number;
  cheated: boolean;
  /** An accelerator (boost or autopilot) was used. */
  accelerated: boolean;
  /** The timelines: the calendar, the arrival and what a career keeps of them. */
  saga: SagaView;
  /** Earth Tech, from Act 2's start (null before). */
  earth_tech: EarthTechView | null;
  /** The swarm's scouts, intel and Earth's warships (225), from the career's first scout or timeline 1's end (658). */
  swarm: SwarmView | null;
  /** (542) Null until the Ships group opens, the first scout comes or timeline 1 ends. */
  fleet_mix: FleetMixView | null;
  /** The Cortex, once the `introspect` flag is set (the first completion of the quest Artificial Cognition, 258). */
  cortex: CortexView | null;
  resources: ResourceView[];
  buildings: BuildingView[];
  land_price: Fx;
  /** (489) `land_price`'s math, as a building's `cost_math`. */
  land_math: LineMath;
  land_per_purchase: Fx;
  can_buy_land: boolean;
  /** (388) Land owned in all, free plus built on (`buy land up to N`'s count). */
  land_owned: Fx;
  commands: CommandView[];
  programs: ProgramView[];
  /** `build`, `buy land` and verb lines may be queued (a career first). */
  program_logic: boolean;
  /** `if` may be queued (Conditional Logic is researched). */
  if_open: boolean;
  /** (328) The program variables, by name: (524) those the programs' `var` lines declare. */
  variables: VariableView[];
  /** (487) The types a new variable may have; empty until variables are open. */
  variable_types: VariableTypeView[];
  /** (563) How long a new variable may last. */
  variable_lives: VariableLife[];
  /** Metaprogramming is open: variables and the startup program (293, 328). */
  meta_open: boolean;
  variable_name_max: number;
  /** The loadout library (career): saved programs, in slot order. */
  library: Loadout[];
  /** (620) Its slots in the order the Library lists them: the startup program, then by name. */
  library_order: number[];
  /** (360) The Talents library as saved (kept in browser storage too, as the library). */
  talents: { name: string; setup: unknown }[];
  /** The startup program's library slot (293). */
  startup: number | null;
  /** (667) Why it isn't in Program A though this run's start was to load it: the tab's unsaved
   * edits, or lines the tab couldn't take. Null: nothing to say. */
  startup_missed: 'unsaved' | 'refused' | null;
  /** (458) The research the career keeps for good, which `research` leaves out: its cards (535). */
  kept_research: ResearchView[];
  /** The longest name a saved program or talent setup takes (360: no cap on either library). */
  loadout_name_max: number;
  readings: ReadingView[];
  /** The verbs an `act` line may use. */
  verbs: VerbView[];
  /** The processors programs can use: not those CIPHER holds (666), which are `processors_hacked`. */
  processors: number;
  processors_free: number;
  processors_hacked: number;
  /** Assigned processors running today (fewer while Data Centers go unpaid). */
  processors_running: number;
  pads: PadView[];
  /** (513) What one Load places in all, and what a pad launch burns, draws and waits in days. */
  pad_math: { load: LineMath; fuel: LineMath; energy: LineMath; returns: LineMath };
  /** The Mass Driver (271), once a segment is owned. */
  mass_driver: DriverView | null;
  /** The goods a pad's cargo picker may offer now, in loading-priority order ("No cargo"
   * is always allowed besides). */
  pad_goods: string[];
  loading_priority: string[];
  markets: MarketView[];
  research: ResearchView[];
  /** (429) The completed projects that keep research across runs, as one phrase ("Blueprint
   * Archive"), for the Research header; null with none. */
  research_kept_by: string | null;
  ideology: AxisView[];
  projects: ProjectView[];
  quest: QuestView | null;
  /** (609) Why there is none: the main story is told, or none is open yet before the arrival. */
  no_quest: 'story_over' | 'swarm_coming' | null;
  completed_quests: string[];
  story: StoryView[];
  /** Side quests started or completed, in content order. */
  side_quests: SideQuestView[];
  /** The acts reached, in order. */
  acts: ActView[];
  event_texts: StoryView[];
  /** This run's project completions, oldest first (each pops up and lists in Events). */
  project_done: ProjectDoneView[];
  /** The achievements grid (282). */
  achievements: AchievementsView;
  /** The speculators (483), once a wave has landed in the career (null before). */
  speculators: SpeculatorsView | null;
  /** ATLAS, Act 2's rival AI (306), once met in the career (null before). */
  atlas: AtlasView | null;
  /** CIPHER, the rogue AI (666), once met in the career (null before). */
  cipher: CipherView | null;
  /** (664) Chorus Tech: null until it opens. */
  chorus: ChorusView | null;
  /** Live overclocks by category, each named by its command (297): what they add together (516),
   * how many runs are in force and the day the last ends. */
  overclocks: { name: string; bonus: Fx; runs: number; until_day: number }[];
  modifiers: Record<string, Fx>;
  /** The modifiers off 1 now, as effect groups in display names (297). */
  active_modifiers: EffectGroup[];
  /** Every effect in force from an ideology rank, and how fast scores fade (242). */
  ideology_effects: IdeologyEffect[];
  ideology_funding: AxisFunding[];
  /** Every live project's rewards, a project a row: its card's lines, amounts summed (521). */
  live_rewards: LiveReward[];
  /** "Send excess production to projects" is on (299). */
  excess_to_projects: boolean;
  /** (663) The Projects page's Reserve panel. */
  reserves: { on: boolean; rows: ReserveRow[] };
  /** (613) What completed projects sell past its cap before that switch sends any, by name (the
   * Power Export Treaty's energy). */
  excess_sales: { project: string; resource: string }[];
  career: CareerView;
  timeline_runs: TimelineRuns;
  next_run: NextRunView;
  last_run: LastRun | null;
  /** Why it ended, the run summary's line (content/messages.json). */
  last_run_why: string | null;
  /** (363) The warnings the last run's forced retirement left unseen: the run summary shows each. */
  last_run_unseen: StoryView[];
  run_stats: RunStats;
  boredom: {
    amount: Fx;
    /** Null in Act 1 (288): no cap, boredom shows as a plain number. */
    cap: Fx | null;
    rate: Fx;
    phase: number;
    phases: number;
    /** Rate multiplier from the yearly escalation after the last phase (1 before it). */
    escalation: Fx;
    /** This run's boredom by source: [source key, its label, amount]. Keys: `growth`,
     * `command:<id>`, `building:<id>`, `cap`, the cheat's, and `other` for what no source
     * tracked; signed, summing to `amount`; largest magnitude first. */
    sources: [string, string, Fx][];
    /** (643) When boredom retires the run at today's pace, for the Retirement page; null while that isn't
     * shown: before the Retirement card, in Act 1, and with the swarm here. */
    forecast: BoredomForecast | null;
  };
  nav: { id: string; name: string; visible: boolean }[];
  /** Each shown resource's help card rows (302), naming only what the player has met. */
  help: ResourceHelp[];
  /** (398) Every game speed, 0 being pause, and (563) the fastest open now (50x and 200x each
   * wait for a research): the speed buttons and keys read them here (speeds.ts). */
  game_speeds: number[];
  speed_max: number;
  can_retire: boolean;
  /** The next day ends this run by a retirement (boredom at its cap, or Act 1's end): the
   * per-day rates read 0.
   * A fall next day is not one (its rates are the day's with the swarm held off, 234). */
  retires_next: boolean;
  activity: Activity[];
  breakdown: BreakdownView[];
  /** Days in the breakdown's rolling average. */
  flow_average_days: number;
  /** Days in a calendar year (dates read "Year 4, day 112"). */
  days_per_year: number;
  names: Record<string, string>;
}

/** `advance_run`'s answer; `record`: a recorder's new lines (none without one). */
export interface Advanced {
  state: string;
  lines: LinesRun;
  stopped: boolean;
  /** It stopped at a big beat's moment (any scene trigger's, hh-core `timeline::beats_met`, 234). */
  beat?: boolean;
  ran: number;
  /** (359) A `set speed` line ran on the last tick (0: `pause`): the chunk stopped there (446:
   * said on a tick that stopped it for another reason too). */
  speed?: number;
  /** (416) A watched `load` line failed on the last tick, and why: the chunk stopped there. */
  load_failed?: { program: number; line: number; why: Said };
  /** (441) A watched `load` line held back on the last tick by the unsaved edits of `tab`, and
   * why: the chunk stopped there. */
  load_held?: { program: number; line: number; tab: number; why: Said };
  /** (416) A `breakpoint` line a pointer passed on the last tick (watched): the chunk stopped there. */
  break_at?: [number, number];
  /** (446) The programs loaded over that day after one of those lines ran: its number names
   * another line now. */
  replaced?: number[];
  record?: RecordLine[];
}

/** A play record line (`hh_sim::playrecord::Line`): `kind` and its fields. */
export type RecordLine = { kind: string } & Record<string, unknown>;

export interface Replayed {
  fingerprint: string;
  warnings: string[];
}

export async function loadEngine(): Promise<void> {
  await init();
  setPanelSource(engine.panelTexts);
}

export const engine = {
  version: (): string => wasm.version(),
  rulesRevision: (): number => wasm.rules_revision(),
  resolveConfig: (config: string): { hash: string; config: unknown } => JSON.parse(wasm.resolve_config(config)),
  scenarios: (): Scenario[] => JSON.parse(wasm.scenarios()),
  /** The act scenes and big beats (content, display only). */
  scenes: (): SceneView[] => JSON.parse(wasm.scenes()),
  /** Every panel's intro and help line (content/panels.json, display only). */
  panelTexts: (): PanelTextRow[] => JSON.parse(wasm.panel_texts()),
  newGame: (config: string, seed: string, scenario = ''): string => wasm.new_game(config, seed, scenario),
  /** A stored game's state from an older build (a slot's, a checkpoint's) on this build's config (290); throws when it can't load. */
  rebaseConfig: (state: string, config: string): string => wasm.rebase_config(state, config),
  /** Plays up to `ticks` days, stopping after a tick that retired the run, changed the
   * active quest, ended the timeline, fought a wave or brought a big beat (`beat`); also returns the program lines run over those ticks. `stopped`: it
   * stopped early; `ran`: the ticks it ran. `watch` (416): `''` watches nothing, else
   * `{"loads": null | [[program, line], ...], "held": [[program, line], ...]}`: a `breakpoint` line
   * passed stops it (`break_at`), and with `loads` a failed `load` line not among those pairs
   * (`load_failed`) or (441) one held back by unsaved edits not among `held`'s (`load_held`). */
  advanceRun: (state: string, ticks: number, watch = ''): Advanced => JSON.parse(wasm.advance_run(state, ticks, watch)),
  /** (612) What the engine's last panic said, once ('' for none): the page's own error is only
   * wasm's "unreachable". */
  lastPanic: (): string => wasm.last_panic(),
  /** The play record a career's log keeps as it plays (`hh_sim::playrecord`): feed it
   * every state reached (its `advance_run` records each tick), log the lines it returns.
   * `resumed`: the career began before it. Free it when done. */
  recorder: (state: string, resumed: boolean): wasm.Recorder => new wasm.Recorder(state, resumed),
  /** A recorder saved with its `to_json`, resumed. */
  restoreRecorder: (json: string): wasm.Recorder => wasm.Recorder.restore(json),
  apply: (state: string, action: Action): string => wasm.apply(state, JSON.stringify(action)),
  /** Whether `state` takes `action`, tried on a copy. Never `apply` for that: its result would take the place of the
   * state the engine keeps, and with it the marks of the day just played that no save holds (a broken `load` line). */
  takes: (state: string, action: Action): boolean => wasm.takes(state, JSON.stringify(action)),
  view: (state: string): View => JSON.parse(wasm.view(state)),
  /** (489) What the next run starts with if this one retired now: it plays a retirement on a
   * copy, so ask only while the Retirement panel shows. */
  nextStart: (state: string): NextStart => JSON.parse(wasm.next_start(state)),
  /** (432) One step of the Cortex's planner mode: `plan` after `edit` (null: as it stands)
   * and its view. The plan is the page's, no part of any state. Throws a refusal's reason. */
  cortexPlan: (plan: CortexSetup, edit: CortexPlanEdit | null): { setup: CortexSetup; view: CortexPlanView } =>
    JSON.parse(wasm.cortex_plan(JSON.stringify(plan), edit ? JSON.stringify(edit) : '')),
  fingerprint: (state: string): string => wasm.fingerprint(state),
  replay: (record: unknown): Replayed => JSON.parse(wasm.replay(JSON.stringify(record))),
  /** A program's lines as the text editor's text (display names, 2-space indent, `# ` notes). */
  programText: (entries: Entry[]): string => wasm.program_text(JSON.stringify(entries)),
  /** (663) `text` as a program line reads a number, short forms too (`1.5k`), written plain; null: none. */
  readNumber: (text: string): string | null => wasm.read_number(text) ?? null,
  /** (663) A whole number from 0 as a program line counts with it, or null when it is none, or too large. */
  readCount: (text: string): number | null => wasm.read_count(text) ?? null,
  /** (663) A number as a program line writes it (`1000000` is `1M`). */
  writtenNumber: (text: string): string => wasm.written_number(text),
  /** (387) The Text mode's colors: each line of `text` as its colored spans. */
  programTokens: (text: string): CodeToken[][] => JSON.parse(wasm.program_tokens(text)),
  /** Parses the text editor's text against the state (for what is unlocked this run), (524) as
   * program `program`'s lines: its `var` lines count (`NO_TAB`: no program's, the game's variables).
   * Throws a string when the text can't be taken at all (too many lines). */
  parseProgramText: (state: string, text: string, program: number): ParsedText => JSON.parse(wasm.parse_program_text(state, text, program)),
  /** The text editor's instruction panel for the state's run; `cursor`: the caret's text
   * line (`else` is listed only where it fits below it). */
  programInstructions: (state: string, text: string, cursor: number, program: number): InstructionGroup[] =>
    JSON.parse(wasm.program_instructions(state, text, cursor, program)),
  /** (461) The Text mode's gray completion of text line `line`, the caret at its end; null:
   * nothing plainly right. */
  programComplete: (state: string, text: string, line: number, program: number): Completion | null => JSON.parse(wasm.program_complete(state, text, line, program)),
  /** (615) The click-to-fix of each red line, and (616) of each with a warning, there is one for. */
  programFixes: (state: string, text: string, program: number): LineFix[] => JSON.parse(wasm.program_fixes(state, text, program)),
  /** (620) A draft's text after `rename`, asked before it is applied; null where it changes nothing. */
  renamedDraft: (state: string, rename: Action, text: string): string | null => JSON.parse(wasm.renamed_draft(state, JSON.stringify(rename), text)),
  /** (512) What each word of text line `line` of a draft of program `program` is, or comes to now. */
  draftLineHovers: (state: string, text: string, line: number, program: number): LineHover[] => JSON.parse(wasm.draft_line_hovers(state, text, line, program)),
  /** (512) The same for line `line` of program `program` as it stands (Blocks). */
  programLineHovers: (state: string, program: number, line: number): LineHover[] => JSON.parse(wasm.program_line_hovers(state, program, line)),
  /** The debug autopilot (an accelerator): a sim player plays the game on toward
   * `target`; `met`: step ids met earlier in the career. Free it when done. */
  autopilot: (state: string, target: AutopilotTarget, agent: string, boost: string, budget: number, met: string[]): wasm.Autopilot =>
    new wasm.Autopilot(state, target, agent, boost, budget, JSON.stringify(met)),
  /** Also the main chain in order (`chain`) and the skilled player's spec (`skilled`), for
   * the debug "Set current quest"; `stall`: the days a driver plays with no step met before
   * the next takes over (hh-sim `autopilot::STALL`). */
  autopilotInfo: (): { agent: string; boost: string; stall: number; steps: { id: string; name: string }[]; chain: { id: string; name: string }[]; skilled: string } =>
    JSON.parse(wasm.autopilot_info()),
  /** The live autoplayer (`hh_sim::live`): a sim player that looks when told, returning
   * its actions for the page to apply and the ticks to its next look. Free it when done. */
  autoplayer: (state: string, params: AutoplayParams): wasm.Autoplayer => new wasm.Autoplayer(state, params.player, params.ideology),
  autoplayerInfo: (): AutoplayerInfo => JSON.parse(wasm.autoplayer_info()),
  /** A space battle (209, hh-core's `battle`) the view steps a tick at a time. Free it when done. */
  battleSession: (config: string, start: BattleStart): wasm.BattleSession => new wasm.BattleSession(config, JSON.stringify(start)),
};

/** `hh_core::battle::BattleStart`. */
export interface BattleStart {
  ships: string[];
  /** Each ship's hull at the start (232: a hurt ship); absent or empty: all whole. */
  hull?: Fx[];
  combat_strength: Fx;
  /** The swarm's strength from its intel (225). */
  swarm_strength: Fx;
  seed: number;
  /** The one wave it plays (232, an arrival wave), 1-based; absent or 0: every wave in turn. */
  wave?: number;
}

/** `hh_core::state::WaveFight` (232): one arrival wave fought, its start (the view replays it). */
export interface WaveFight {
  wave: number;
  day: number;
  start: BattleStart;
  outcome: 'won' | 'lost';
  ships_left: number;
  /** (605) How many times the wave came again; absent when it didn't. */
  came_again?: number;
  ticks: number;
  fingerprint: string;
}

/** One line of a breakdown (250). */
export interface Part {
  label: string;
  amount: Fx;
}

/** `hh_core::state::Keel`: a ship under construction (250). */
export interface Keel {
  kind: string;
  laid: number;
  done: Fx;
}

/** `hh_core::view::KeelView`: a keel with its cost, its draw a day at today's output and
 * its days to finish at that (null while output can't reach it). */
export interface KeelView extends Keel {
  cost: Fx;
  per_day: Fx;
  eta_days: number | null;
  /** (596) It takes longer than its full draw a day would: output is short of the draws. */
  slowed: boolean;
}

/** A point round Earth in the battle field's units, Earth at the origin (241). */
export interface Point {
  x: Fx;
  y: Fx;
}

/** `hh_core::view::SwarmView` (225, docs/rules/scouts.md): places are points round Earth
 * (241); days are calendar days (a unit under way is between `from` and `at`). */
export interface SwarmView {
  day: number;
  days_per_year: number;
  waves: number;
  arrived: number;
  destroyed: number;
  intel: Fx;
  rank: number;
  strength: Fx;
  /** What one intel rank multiplies that strength by. */
  rank_mult: Fx;
  /** The intel the current rank started at (the intel bar's left end). */
  rank_at: Fx;
  next_rank_at: Fx;
  intel_per_day: Fx;
  /** Intel one scout adds a day (`intel_per_day` is it times the scouts here). */
  intel_per_scout: Fx;
  /** The most scouts there can be here at once. */
  scouts_max: number;
  /** (377) The calendar day the timeline's first flight of scouts comes. */
  first_flight_day: number;
  /** The alert level's bar (226; `concern` in code). */
  concern: Fx;
  concern_max: Fx;
  concern_fill: Fx;
  concern_per_day: Fx;
  /** Shipyard output's ship points a year (full), and the output after the alert level. */
  points_per_year: Fx;
  output_per_year: Fx;
  /** The unspent ship points a new keel is laid from. */
  points: Fx;
  /** (526) The ship points retired runs' last credits gave this timeline, and those unspent. */
  sent: { total: Fx; left: Fx } | null;
  next_ship: string | null;
  /** The next ship's draw a day: its keel is laid once the unspent points cover it. */
  next_ship_per_day: Fx;
  /** What concern gains a day, by source (250). */
  concern_parts: Part[];
  /** The alert level now by what built it, largest first (Matt, Dec 14; `Swarm::concern_from`). */
  concern_built: Part[];
  /** Shipyard output by source (255: the base and the years' growth, before the level
   * multipliers); its growth a year now, the growth rows' multiplier and its sources; the
   * level multiplier and its sources. */
  production_parts: Part[];
  production_growth_per_year: Fx;
  production_mult_parts: Part[];
  /** Ships under construction (250), oldest keel first, and the days each open type takes (255). */
  building: KeelView[];
  build_days: Record<string, number>;
  /** Earth ship tech (250): human ships' hull and fire multiplier, and its sources. */
  ship_tech: Fx;
  ship_tech_parts: Part[];
  /** Human ships' combat strength: the battle config's times ship tech. */
  combat_strength: Fx;
  /** Earth's fleet strength estimate at its hull now (258, 344), combined over its colors (555), and
   * the next wave to come (1 until one is beaten; 0 with none left); its strength is `battle.makeup`'s,
   * which leaves out a wave never fought in any timeline. */
  fleet_strength: Fx;
  next_wave: number;
  /** Intel the Swarm Jammer takes a day (0 unless complete). */
  jammer_per_day: Fx;
  /** What intel changes by in a day as things stand (252; the Jammer's take stops at 0). */
  intel_change_per_day: Fx;
  fleet: Record<string, number>;
  /** The types production may build now (232: the start's and those Earth Tech opened). */
  open: string[];
  /** (552) An Earth Tech row not reached yet opens another type. */
  more_to_open: boolean;
  /** The box scouts' points are drawn from (the screen frames it whole) and Earth's clear
   * disc in it, in field units. */
  area: { half_width: number; half_height: number; clear: number };
  scouts: ScoutView[];
  ships: WarshipView[];
  gone: ScoutGone[];
  /** The battle at the arrival (232): begun, the next wave's day, the waves in all, the
   * calendar's repair and the gap, each wave fought. */
  battle: {
    begun: boolean;
    next: number | null;
    waves: number;
    /** (542) Each wave fought in any timeline, at today's intel, the first first. */
    makeup: WaveMakeup[];
    /** (555) Null in timeline 1. */
    ahead: BattleAhead | null;
    repair_days: number;
    gap_days: number;
    fights: WaveFight[];
    /** Each fight's battle summary (273), in the same order. */
    summaries: BattleSummary[];
  };
}

/** A wave's battle summary (273, in points since 528; hh-core `view::BattleSummary`): each
 * side's strength as it began (docs/rules/arrival.md's estimate), as rows of whole points
 * adding up to `total`, and for a loss why and what would have helped. Display only. */
export interface BattleSummary {
  wave: number;
  day: number;
  outcome: 'won' | 'lost';
  earth: {
    strength: Fx;
    total: number;
    /** `ships` (at full hull), `hull` and `mix` (below 0), `ship_tech`. */
    rows: BattleRow[];
    ships: number;
    by_type: Record<string, number>;
    hull_share: Fx;
    /** (542) Its combined strength over its ships' summed, its strength in each color (555), and
     * the colors it had the least of. */
    mix: Fx;
    colors: ColorStrength[];
    short: ColorView[];
    ship_tech: Fx;
    built: {
      ship_tech_parts: Part[];
      points_per_year: Fx;
      shipyard_parts: Part[];
      alert_fill: Fx;
      concern: Fx;
      concern_max: Fx;
    };
  };
  swarm: {
    strength: Fx;
    /** The wave with its intel, and (605) with every reinforcement: `rows` add up to `total`. */
    wave_total: number;
    /** (612) Each group that came, the first (`wave_total`) included: its points, and its strength over the
     * first's; and how many times as strong as the one before it each was. */
    groups: { points: number; times: Fx }[];
    again_growth: Fx;
    total: number;
    /** `wave`, `intel_rank`, `reinforcements`. */
    rows: BattleRow[];
    units: number;
    by_type: Record<string, number>;
    /** How many times the wave came again (605). */
    came_again: number;
    swarm_strength: Fx;
    intel_rank: number | null;
    /** Ways to lower intel the player has met and wasn't using. */
    intel_ways: ('swarm_jammer' | 'vigilance')[];
  };
  /** (555) The strength it was expected to have left, and how the wave looked beforehand; null
   * for timeline 1's second wave. */
  left: Fx;
  looks: Looks | null;
  /** Why a loss was lost, by what decided it (`reinforcements`: the wave came again, timeline 1's second); null for a win. */
  why: 'intel' | 'few' | 'hull' | 'mix' | 'chance' | 'reinforcements' | null;
  even_without_intel: boolean;
  /** Points short of an even fight. */
  short: number;
  /** What would have helped after a loss, most points first. */
  helps: BattleHelp[];
  /** Credits still held after a loss that would have covered a ship's, or null. */
  unspent: Fx | null;
}

/** One row of a side's column; never 0. */
export interface BattleRow {
  key: 'ships' | 'hull' | 'mix' | 'ship_tech' | 'wave' | 'intel_rank' | 'reinforcements';
  points: number;
}

export interface BattleHelp {
  key: 'ships' | 'mix' | 'intel' | 'ship_tech' | 'shipyard_output' | 'alert_level';
  points: number;
  /** `ships`: how many more like the fleet's average. */
  count: number;
}

export interface ScoutView {
  number: number;
  kind: string;
  name: string;
  wave: number;
  hull: Fx;
  max_hull: Fx;
  arrived: number;
  from: Point;
  at: Point;
  depart: number;
  land: number;
  leave: number;
  /** Warships after it, and those fighting it now (their trip to it over). */
  hunters: number;
  ships_here: number;
  damage_per_day: Fx;
}

export interface WarshipView {
  kind: string;
  from: Point;
  at: Point;
  depart: number;
  land: number;
  target: number | null;
  hull: Fx;
  max_hull: Fx;
}

/** `hh_core::battle::BattleResult`. */
export interface BattleResult {
  /** `unfinished` while it is still on. */
  outcome: 'won' | 'lost' | 'unfinished';
  wave: number;
  wave_size: number;
  wave_killed: number;
  ticks: number;
  ships_start: number;
  ships_left: number;
  fingerprint: string;
}

/** `hh_core::battle::Frame`: a unit row is `[id, def, x, y, hp, max_hp, wave, awake]`. */
export interface BattleFrame {
  tick: number;
  wave: number;
  waves: number;
  wave_arrived_at: number;
  wave_size: number;
  wave_killed: number;
  /** (612) How many times timeline 1's second wave has come again. */
  group: number;
  next_wave_at: number | null;
  cleared: boolean;
  outcome: 'won' | 'lost' | null;
  ended_at: number | null;
  units: [number, number, Fx, Fx, Fx, Fx, number, boolean][];
  /** `[from, to, ability]`. */
  shots: [number, number, number][];
  /** `[id, def, x, y]`. */
  deaths: [number, number, Fx, Fx][];
  dealt_human: Fx;
  dealt_enemy: Fx;
  repaired: Fx;
  ships_start: number;
  lost: number[];
}

/** The autoplayer's choices (`autoplayer_info`): more parameters join the list. */
export interface AutoplayerInfo {
  params: { id: keyof AutoplayParams; label: string; options: { id: string; says: string }[] }[];
}

export interface AutoplayParams {
  player: string;
  ideology: string;
}

/** `hh_sim::live::Look`. */
export interface AutoplayLook {
  actions: Action[];
  next: number;
}

/** `current:<quest id>`: until that main quest is the active one (gives up on a stall). */
export type AutopilotTarget = 'milestone' | 'quest' | 'end' | `current:${string}`;

/** `hh_sim::autopilot::Status`. */
export interface AutopilotStatus {
  aim: string[];
  reached: boolean;
  gave_up: boolean;
  ticks_played: number;
  tick: number;
  run: number;
  /** `driver`: the index, from 0, of the driver playing when the step was met. */
  hits: { id: string; name: string; tick: number; run: number; driver: number }[];
  left: string[];
}
