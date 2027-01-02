//! The game state: everything a saved game needs to reload to the same future.
//!
//! A game is a [`Career`] (what persists across retirements) and the current
//! [`Run`] (replaced at each retirement, but for what `career::new_run` passes on). Every map is
//! ordered, so its JSON is stable; the seed is a decimal string (too big for JavaScript
//! numbers). It holds no random stream: each draw opens its own (`rng.rs`). Counts (buildings,
//! days, ranks) are integers; every quantity is an `Fx`.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

use crate::config::Config;
use crate::fx::Fx;
use crate::hash::{as_string, fnv1a64, hex};
use crate::said::Said;

mod program;
mod saga;
mod tab;
pub use program::*;
pub use saga::*;
pub use tab::*;

// The serde skip helper for a field at its type's default; keep it the one copy. Other fields
// use the type's own (`BTreeMap::is_empty`, `Option::is_none`, `Not::not`).

/// A value at its type's default (a zero count, an empty record): skipped when serializing.
pub fn is_default<T: Default + PartialEq>(n: &T) -> bool {
    *n == T::default()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameState {
    #[serde(with = "as_string")]
    pub seed: u64,
    /// The resolved config this game plays under. Shared, never changed in
    /// play: the view and `Rules::apply` copy the state often, and a deep copy
    /// of the config was a third of each copy. Its JSON is the config's.
    pub config: Arc<Config>,
    /// Ticks elapsed over the whole career (1 tick = 1 in-game day). Records
    /// stamp actions with it; the run's own day count is `run.day`.
    pub tick: u64,
    pub career: Career,
    pub run: Run,
    /// A cheat action has been applied (`cheat.rs`): the game is marked for
    /// good. Absent from the JSON while false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cheated: bool,
    /// An accelerator (`cheat::accelerates`: the one list) has been used: a play log of this
    /// career is no human's honest pace (`hh-sim vs-human` refuses it).
    /// Absent from the JSON while false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub accelerated: bool,
    /// The debug boost (`Cheat::Boost`), absent while never set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boost: Option<crate::action::Boost>,
    /// Debug cost overrides (`Cheat::ProjectCosts`): a project's costs in place of its
    /// content row's, by project id. Absent from the JSON while empty.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub cost_overrides: BTreeMap<String, BTreeMap<String, Fx>>,
    /// The timelines (docs/rules/timeline.md): what outlives a
    /// career. Absent from the JSON until the swarm is revealed.
    #[serde(default, skip_serializing_if = "is_default")]
    pub saga: Saga,
}

/// Buildings of one type: owned, of which `active` run, `bonus` were granted
/// at run start by projects or achievements (they don't inflate the cost
/// curve) and `free` took no land (starting and bonus copies: selling one
/// refunds none). `unpaid`: of the active ones, how many the last building
/// pass left without their upkeep (`active − floor(active × fraction paid)`):
/// they don't give their effects (grants, stores, pads, speculator decay)
/// until a pass pays them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Holding {
    pub owned: u32,
    pub active: u32,
    pub bonus: u32,
    pub free: u32,
    pub unpaid: u32,
}

impl Holding {
    /// `n` copies owned and active that took no land: a run's starting buildings
    /// or a scenario's.
    pub fn starting(n: u32) -> Holding {
        Holding { owned: n, active: n, bonus: 0, free: n, unpaid: 0 }
    }
}

/// A launch pad (one per Launch Pad owned, in purchase order).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pad {
    /// The good it carries; `None` is No cargo (a new pad's choice until
    /// the player picks one): Load skips it.
    pub good: Option<String>,
    pub paused: bool,
    pub cargo: Fx,
    /// Days it is still returning from its last launch (403): above 0 it neither loads nor
    /// launches (`shipments::returning`).
    pub cooldown: u32,
}

/// The Mass Driver (271): one launcher however many segments, carrying one good.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Driver {
    /// The good it carries; `None` until the player picks one.
    pub good: Option<String>,
    pub cargo: Fx,
    /// (513) On No cargo with cargo aboard, which it keeps: it neither loads nor launches
    /// (`shipments::driver_good`). Never set with nothing aboard: `good` is then `None`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stopped: bool,
}

/// One tradeable good's market.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Market {
    /// Demand now: the level × the swing ÷ the crowd's share (`demand::set`).
    pub demand: Fx,
    /// Noise frequency and lattice key, each run's own (`demand::init`).
    pub noise_freq: Fx,
    #[serde(with = "as_string")]
    pub noise_key: u64,
    /// The day's market swing, a factor around 1.
    pub swing: Fx,
    /// The demand level, 0 to `promote_level_max`: launches lower it, Promote raises it, and it drifts back to
    /// `rest_level`.
    pub level: Fx,
    /// The speculators on this market.
    pub speculators: Fx,
    /// Credits its launches paid since the last speculator wave (how the next one splits).
    pub revenue: Fx,
}

/// The run's speculator waves (speculators.md).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Waves {
    /// Waves landed this run.
    pub landed: u32,
    /// Days until the next.
    pub left: u64,
    /// Credits earned each day of the last `credit_days`, oldest first, today last.
    pub credits: VecDeque<Fx>,
}

/// One run of an Overclock command, live until `until_day`; `bonus` as it was when run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Overclock {
    pub target: String,
    pub bonus: Fx,
    pub until_day: u64,
}

/// Why a building ran short this tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stall {
    /// Ran at partial capacity: an upkeep input was short.
    InputStarved,
    /// Every output was at its cap when its building stage began (it still produced).
    OutputCapped,
}

/// `map[key]`, put in at its default first if missing: `entry(key.to_string())` without
/// copying the key when it is already there (305: most days' flows, totals and stocks are).
pub(crate) fn slot<'m, V: Default>(map: &'m mut BTreeMap<String, V>, key: &str) -> &'m mut V {
    if !map.contains_key(key) {
        map.insert(key.to_string(), V::default());
    }
    map.get_mut(key).expect("just put in")
}

/// This run's running totals.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunStats {
    pub credits_earned: Fx,
    /// (666) Those of them paid as a fixed amount (`income::fixed_credits`), which move no record. Absent
    /// while 0.
    #[serde(default, skip_serializing_if = "is_default")]
    pub fixed_credits: Fx,
    pub shipments: u32,
    pub buildings_built: u32,
    pub research_completed: u32,
    /// Most energy buildings made in one day.
    pub peak_energy: Fx,
    /// The most credits one launch paid this run.
    pub best_launch: Fx,
    /// (513) The highest demand a full launch, a pad's or the Mass Driver's, sold at this run,
    /// speculators counted. Absent while 0.
    #[serde(default, skip_serializing_if = "is_default")]
    pub best_demand: Fx,
    /// Credits every launch paid this run, in all (trade).
    pub trade_credits: Fx,
    /// (310) Credits speculators took from this run's launches: each launch's pay at its
    /// good's demand with no speculators (`demand::without_speculators`) less what it paid. A
    /// read only.
    pub speculator_take: Fx,
    /// (310) Promote commands run this run (a read: what Promote cost).
    pub promotes: u32,
    /// (310) Credits each command made this run, by command id. A read only (hh-sim's market
    /// read): no rule reads it.
    pub command_credits: BTreeMap<String, Fx>,
    /// The most cargo one launch carried this run, by good.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub best_cargo: BTreeMap<String, Fx>,
    /// Cargo every launch carried this run, in all, by good (243: the run table's He-3).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub shipped: BTreeMap<String, Fx>,
    /// Everything produced this run, by resource (before caps).
    pub produced: BTreeMap<String, Fx>,
    /// Boredom Dream relieved this run (282: an achievement's count). Absent while 0.
    #[serde(default, skip_serializing_if = "is_default")]
    pub dream_relief: Fx,
    /// (564) Boredom taken off this run by every source that can do it again (Dream, Theorize,
    /// Domes, talents, project effects), as much as it really removed: not a quest's one-time
    /// relief, nor the cheat building's. Absent while 0.
    #[serde(default, skip_serializing_if = "is_default")]
    pub boredom_relief: Fx,
    /// Cargo the Mass Driver launched this run (282). Absent while 0.
    #[serde(default, skip_serializing_if = "is_default")]
    pub driver_cargo: Fx,
    /// (321) The run-year so far (days 1-365, 366-730, ...): credits launches paid in it and
    /// credits speculators took from them, cleared as each run-year ends (an achievement's
    /// count). Absent while 0.
    #[serde(default, skip_serializing_if = "is_default")]
    pub year_pay: Fx,
    #[serde(default, skip_serializing_if = "is_default")]
    pub year_take: Fx,
    /// (532) Full pads launched this run, by good (an achievement's count). Absent while empty.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub full_pads: BTreeMap<String, u32>,
    /// (536) Projects whose completion now being paid for had its first payment in this run.
    /// Absent while empty.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub projects_begun: BTreeSet<String>,
    /// (532) Projects both begun and completed in this run (an achievement's count; 536: no
    /// earlier run paid toward them). Absent while empty.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub projects_done: BTreeSet<String>,
}

/// (532) A kind of thing the player did by hand that a program line can do
/// (`achievements::hand_act`), by what the page says of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HandAct {
    /// A program's lines changed.
    Program,
    /// A saved program loaded into a tab.
    Load,
    Processors,
    Variable,
    Building,
    /// How many of a building run.
    Running,
    Land,
    Research,
    /// A project's funding rate.
    Fund,
    /// The share of Insight that goes to ATLAS.
    Atlas,
    /// (666) CIPHER's ransom, paid, or the Autopay switch.
    Cipher,
    /// The funnel, the focused tracks or a "Pick one" upgrade.
    EarthTech,
    /// (664) A pick of Chorus Tech's.
    ChorusTech,
    /// The Cortex build: a talent, a Theorem, a saved setup.
    Talents,
    Launch,
    /// A pad's good.
    Pads,
    LoadingPriority,
    MassDriver,
    /// (663) A resource's reserve, or the switch for all of them.
    Reserve,
    Retire,
}

/// (663) What a resource's reserve keeps of it: an amount (JSON `{"n": 1000}`), or a percent of its
/// storage as it is when read (`{"percent": 20}`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reserve {
    N(u32),
    Percent(u32),
}

/// (663) The player's reserves (`modules::reserves`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reserves {
    /// The switch is off: none applies, the amounts kept.
    #[serde(default, skip_serializing_if = "is_default")]
    pub off: bool,
    /// Each resource's, those over 0 alone.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub amounts: BTreeMap<String, Reserve>,
}

/// (532) The first thing done by hand that ended a hands-free run or timeline, and when.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HandStep {
    pub what: HandAct,
    /// The timeline's run it was in (`Career::run_number`).
    pub run: u32,
    /// The run's day, as the page counts it: the first is day 1.
    pub day: u64,
}

/// The current day's flows, cleared at the start of each tick.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Today {
    /// What passed through [`GameState::produce`] / [`GameState::consume`]
    /// today, and nothing else: writers that call `add` directly (e.g. boredom
    /// growth and command boredom, Dream, land and sell refunds, pad switch returns,
    /// starting credits, event and timeline grants) are not here. Everything the tick did to a stock is the
    /// rate's snapshot (`programs::note_day_net`, `Run.day_net`).
    pub produced: BTreeMap<String, Fx>,
    pub consumed: BTreeMap<String, Fx>,
    /// Cargo launched today by good, pads and the Mass Driver (282: an achievement's count;
    /// a launch between days counts toward the day just played).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub shipped: BTreeMap<String, Fx>,
    /// What a cap threw away today: the day's production past it and boredom past its cap
    /// (the end-of-tick clamp), and sell refunds past it (`add_upto`).
    pub overflow: BTreeMap<String, Fx>,
    /// Demand the day's tick left unmet, by resource: what buildings, program
    /// commands and projects wanted of an input they ran short of, less what
    /// they got ([`GameState::unmet`]; the day's rate).
    pub unmet: BTreeMap<String, Fx>,
    pub stalls: BTreeMap<String, Stall>,
    /// What each program line did the last time a processor ran it today:
    /// program -> line -> outcome.
    pub lines: BTreeMap<u32, BTreeMap<u32, LineOutcome>>,
    /// (416) The `breakpoint` lines a pointer passed today (`LinesPassed`): display only, never
    /// saved, equal to any other, so play, saves and fingerprints never see it.
    #[serde(skip)]
    pub breakpoints: LinesPassed,
    /// (441) The `load` lines held back today by the unsaved edits of the tab they name (their
    /// outcome is done), each with that tab, as `breakpoints`: display only, never saved.
    #[serde(skip)]
    pub held_loads: LinesPassed<(u32, u32, u32)>,
    /// (446) The `load` lines that ran and failed today, each with why, as `breakpoints`: noted as
    /// they fail, since a later line may load over their tab the same day.
    #[serde(skip)]
    pub failed_loads: LinesPassed<(u32, u32, Option<Said>)>,
    /// (645) The `load` lines that failed or were held back today, each where the edits since have
    /// left it and as it was then (`programs::broken_line`), as `breakpoints`: gone once deleted, replaced
    /// or restarted.
    #[serde(skip)]
    pub broke: LinesPassed<(u32, u32, Entry)>,
    /// (576) The commands that ran today, by id, once a run: as `breakpoints`, a read only (hh-sim's
    /// market read counts them), never saved.
    #[serde(skip)]
    pub ran: LinesPassed<String>,
    /// (576) Each launch today: its good's level and the market's demand as it launched. As `ran`.
    #[serde(skip)]
    pub sold_at: LinesPassed<(Fx, Fx)>,
    /// (585) Each overclocked category's multiplier in today's building pass, for a view of the day's
    /// flows. As `ran`: a loaded game has none until a day passes.
    #[serde(skip)]
    pub overclocked: LinesPassed<(String, Fx)>,
    /// (614) While programs run, the energy the upkeep-free buildings made this morning, less what
    /// Grid disruption took of it: a program can spend it, and its `energy` leaves it out
    /// (`economy::read_by_programs`). Zero at any other time, so never saved.
    #[serde(skip)]
    pub morning_energy: Fx,
    /// (446) The `set speed` lines that ran today, each with its speed, as `failed_loads`.
    #[serde(skip)]
    pub speeds: LinesPassed<(u32, u32, u32)>,
    /// (446) The programs loaded over today after a line of theirs was noted in `breakpoints`,
    /// `held_loads` or `failed_loads`: the line's number names another line now.
    #[serde(skip)]
    pub replaced: LinesPassed<u32>,
    /// Per program, the runs its processors made today (one line a day, a run per processor) and
    /// how they went: a program tab's light, and (564) which programs ran at all, which Double
    /// Duty's and Parallel Processing's goals read.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub steps: BTreeMap<u32, StepTally>,
    /// (658) The alert level Warn Earth's runs gave today, before the growth multipliers and
    /// whatever the full bar cut: a part of the day's rise in the view.
    #[serde(default, skip_serializing_if = "is_default")]
    pub warned: Fx,
    /// Every flow by resource, then by source: the resource breakdown, and
    /// `achievements::program_energy_today`. Sources: `building:<id>`, `program:<n>` (0-based), `command:<id>` (a
    /// command's boredom, Dream's relief included), and one key a system; `source_label`
    /// (`view/breakdown.rs`) names every one.
    /// Player actions after the day's tick count in it too.
    pub flows: BTreeMap<String, BTreeMap<String, Flow>>,
    /// Who ran short, by source (`building:<id>`, `program:<n>:<line>`): the
    /// input that limited it, the last time it ran today.
    pub shorts: BTreeMap<String, Short>,
    /// (516) What the day's drain took for each project it completed (project -> resource ->
    /// take), whose rates may have ended with it: excess production counts it toward the
    /// project's most a day (`projects::fund_excess`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub project_took: BTreeMap<String, BTreeMap<String, Fx>>,
    /// (516) The Earth Tech a talent added to a track with each Fund (`earth_tech::add_to`), as
    /// it landed: a part of the track's rate a day in the view.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fund_earth_tech: BTreeMap<String, Fx>,
}

/// A program's runs one day (430: its line runs once per running processor; an `if`, `while`
/// or `until done:` check counts once): taken, run in full (ran, done, or an `if`
/// read, not short of anything; a verb with nothing to act on is not), and
/// failed outright.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepTally {
    pub taken: u32,
    pub full: u32,
    pub failed: u32,
    /// (311) The last loop line (`while`, `until done`) that went round again today (display: the
    /// hover of the tab's light says it is looping).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub looped: Option<u32>,
}

/// One source's share of a resource's flow.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flow {
    pub produced: Fx,
    pub consumed: Fx,
}

/// A building or command that ran short: its scarcest input, what a full run
/// needed of it and what there was, and the fraction it ran at (0: not at all).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Short {
    pub resource: String,
    pub need: Fx,
    pub had: Fx,
    pub ran: Fx,
}

/// What a program line did when a processor reached it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineOutcome {
    Ran,
    /// An output would pass its cap (held + output > cap): nothing paid, nothing made. Also a
    /// `pick` whose row isn't reached (293) and a `fund` whose project isn't open (405).
    Skipped,
    /// Locked, or short of its costs.
    Failed,
    /// An `if`, `else if` or `while` whose condition held.
    True,
    /// One whose condition didn't hold: its body was jumped.
    False,
    /// A line the pointer jumped over with its block (and not run earlier today).
    Jumped,
    /// Nothing to do (a `build ... up to N` with N owned, a verb with nothing
    /// to act on): the day taken, nothing else (later runs that day stop; 417: a `buy`
    /// found full is done too, and its runs go on).
    Done,
}

/// One line of the run's activity feed (the UI's Recent Activity): what
/// happened on which day. Kept to the events module's `activity_kept` newest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Activity {
    pub day: u64,
    /// `shipment` (id: the good, quantity: cargo, amount: credits),
    /// `speculator_wave` (id: the good hit most, amount: the wave's speculators, quantity: how
    /// many of them went to that good),
    /// ATLAS's `atlas_met` (he noticed the player, each timeline: amount, the land owned;
    /// the first in a career brings his story card), `atlas_land_tax`,
    /// `atlas_grid_disruption` and `atlas_lunar_fracking` (amount: the effect's size as it
    /// landed, a share; quantity: its days), CIPHER's `cipher_met` (amount: the credits that brought
    /// him), `cipher_takes` and `cipher_gives` (amount: the processors moved, quantity: those he holds
    /// now) and `cipher_paid` (amount: the price, quantity: its days), `event` (a one-off event), and the
    /// career log's kinds but the retirements ([`LogEntry::kind`]; `unlock`: a
    /// career first, id the flag it set).
    pub kind: String,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<Fx>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<Fx>,
    /// (644) A launch's: the label (`demand::TIERS`) of the demand it sold at, its credits' color.
    /// Display only, left out of [`GameState::fingerprint`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<String>,
}

/// The current run: replaced at each retirement, but for the program tabs (549) and the variables
/// that outlast a run (527), which `career::new_run` passes on.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Run {
    /// Days into this run (the boredom curve reads it).
    pub day: u64,
    /// Every content resource, by id.
    pub resources: BTreeMap<String, Fx>,
    /// By content id; absent is none.
    pub buildings: BTreeMap<String, Holding>,
    /// Per building type, the total price paid (by resource) for the bought
    /// copies still owned: selling one refunds a share of the average
    /// (`economy::sell`). Not shown.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub paid: BTreeMap<String, BTreeMap<String, Fx>>,
    pub land_bought: u32,
    /// (587) What the Meditation Gardens' shared effectiveness has lost of 100%
    /// (`dream::effectiveness`): 0 as a run starts. Absent while 0.
    #[serde(default, skip_serializing_if = "is_default")]
    pub garden_lost: Fx,
    pub programs: Vec<Program>,
    /// (328) The program variables' current values, shared by every tab: each takes its start value
    /// when it first appears (524), and an `X = value` line changes it. One no program declares any
    /// more stays, for any program to name, (527) until its lifetime ends (`Run.kept`): a
    /// timeline's and a forever one pass into the next run.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub variables: BTreeMap<String, VarValue>,
    /// (524) The program variables there are, by name, read from the programs' `var` lines
    /// (`programs::variables::refresh`): nothing here that those lines don't say.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub declared: BTreeMap<String, Declared>,
    /// (527) How long each value in `variables` lasts, and the line that said so last. A value with
    /// no row here is the run's.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kept: BTreeMap<String, Kept>,
    pub pads: Vec<Pad>,
    /// The Mass Driver's good and cargo (271; a run's, like the pads).
    #[serde(default, skip_serializing_if = "is_default")]
    pub driver: Driver,
    /// (513, Big Launch) This run's first full launch, a pad's or the Mass Driver's, is still to
    /// come and sells at `shipments::top_demand`. Absent when not.
    #[serde(default, skip_serializing_if = "is_default")]
    pub top_price: bool,
    /// The tradeable goods in loading priority.
    pub loading_priority: Vec<String>,
    pub markets: BTreeMap<String, Market>,
    /// (644) Each good's demand on the days before today, oldest first (`demand::update`): its chart in Launch
    /// Pads' Markets. Display only, left out of [`GameState::fingerprint`]. Absent while empty.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub demand_history: BTreeMap<String, VecDeque<Fx>>,
    /// (650) Each good's demand level on the same days, the chart's paler line: kept, and left out of the
    /// fingerprint, as `demand_history` is.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub level_history: BTreeMap<String, VecDeque<Fx>>,
    /// The speculators' waves.
    pub waves: Waves,
    pub overclocks: Vec<Overclock>,
    pub research: BTreeSet<String>,
    /// Ideology scores by axis.
    pub ideology: BTreeMap<String, Fx>,
    /// (423) What this run's Fund commands did to each score, by source: axis -> the axis
    /// funded -> the score added (its own funding) or taken (another's, negative). Display
    /// only (the Ideologies panel's columns): no rule reads it. Saved, so a reload keeps the
    /// run's split, and left out of [`GameState::fingerprint`]. Absent while empty.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ideology_moves: BTreeMap<String, BTreeMap<String, Fx>>,
    /// Project funding rates per day: project -> resource -> rate.
    pub project_rates: BTreeMap<String, BTreeMap<String, Fx>>,
    /// (466) The rates a `fund ... up to N` line set: project -> resource -> the N whose
    /// completion ends the rate, each resource's its own. A rate set since any other way has no
    /// entry. (470) An entry stays past its rate's end, so a one-resource line starts no funding an
    /// `up to N` ended, and past a rate of 0. Absent while empty.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub project_until: BTreeMap<String, BTreeMap<String, u32>>,
    /// The last drain's take of each funded resource the stock couldn't fully
    /// cover (project -> resource -> take): the actual rate the Projects view
    /// and `days_to_done` show. A resource met in full has no entry.
    pub project_short: BTreeMap<String, BTreeMap<String, Fx>>,
    /// (504) The share of their rates that the last drain paid projects of each resource it ran
    /// short of (resource -> share, under 1; the same for every project it didn't pay off).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub project_share: BTreeMap<String, Fx>,
    /// (663) The resources whose reserve kept the last drain from giving more: what the cards say
    /// holds their projects back. Absent while empty.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub project_held: BTreeSet<String>,
    /// (299) The last day's excess production each project took (project -> resource ->
    /// take; `projects::fund_excess`): the card's "from excess" line and part of its rate.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub project_excess: BTreeMap<String, BTreeMap<String, Fx>>,
    /// Events fired this run, each with the run day it fired on (display only:
    /// Story's order; rules read only which fired).
    pub events: BTreeMap<String, u64>,
    /// Unlocked by event effects this run (re-applied from seen events at start).
    pub enabled_panels: BTreeSet<String>,
    pub enabled_projects: BTreeSet<String>,
    /// 1-based boredom phase.
    pub boredom_phase: u32,
    /// This run's boredom by source (the flow sources, signed: what it added
    /// less what it took), summing to the run's boredom (display only: the
    /// Stats view's Boredom section).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub boredom_sources: BTreeMap<String, Fx>,
    /// (643) The last days' boredom by source, and the run's boredom line: what the Retirement page's
    /// forecast and its chart read (`boredom::forecast`). Display only, left out of
    /// [`GameState::fingerprint`]. Absent while empty, as in Act 1.
    #[serde(default, skip_serializing_if = "is_default")]
    pub boredom_recent: crate::modules::boredom::Recent,
    #[serde(default, skip_serializing_if = "is_default")]
    pub boredom_line: crate::modules::boredom::Line,
    pub stats: RunStats,
    pub today: Today,
    /// Each day's `today.flows` folded into a rolling average over the
    /// economy's `flow_average_days` (display only: no rule reads it).
    pub flow_average: BTreeMap<String, BTreeMap<String, Flow>>,
    /// Days folded into `flow_average` this run, at most `flow_average_days`
    /// (`economy::fold_flow_average`; display only).
    pub flow_days: u64,
    /// Per resource, the last full day's rate (`programs::note_day_net`):
    /// what its tick did to the stock before the cap's cut, less the demand it
    /// left unmet. On the view's next day, the Resources panel's per-day
    /// number.
    pub day_net: BTreeMap<String, Fx>,
    /// (606) Science made less science spent since Earth Tech's last daily send, below 0 when more
    /// was spent: what the day's share is taken of (`earth_tech::send_science`, which sets it back
    /// to 0). Science spent by hand after a day's send counts in the next day's. Grants are in
    /// neither. Absent from the JSON at 0.
    #[serde(default, skip_serializing_if = "is_default")]
    pub new_science: Fx,
    /// The run's activity feed, oldest first (display only: no rule reads it).
    pub activity: Vec<Activity>,
    /// A program's `retire` ran today: the run retires at the day's end.
    pub retire_asked: bool,
    /// Cheat buildings bought this run (`Cheat::CheatBuilding`, `cheat.rs`);
    /// absent from the JSON while none.
    #[serde(default, skip_serializing_if = "is_default")]
    pub cheat_buildings: u32,
    /// Start-of-run Cortex talents paid this run: talent -> ranks paid (cortex.md: at
    /// most once a run). Absent while empty.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub cortex_paid: BTreeMap<String, u32>,
    /// (532) What the player first did by hand after the run's first day that a program line can
    /// do: the run is no longer hands-free (`achievements::run_hands_free`). Absent while it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hand: Option<HandStep>,
    /// (564) The run began on the startup program: it loaded into Program A at the run's start, or
    /// the player left it there on the first day (`programs::settle_start`). Absent while not.
    #[serde(default, skip_serializing_if = "is_default")]
    pub startup_loaded: bool,
    /// (667) Display only: why the startup program did not go into Program A at the run's start
    /// (`programs::load_startup`), until something is loaded there or another program is marked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub startup_missed: Option<StartupMissed>,
    /// (595) The `hands_free_run` quest that was open as the run began: the run can count for no
    /// other (`events::run_standing`). Absent when none was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quest_at_start: Option<String>,
    /// (666) The processors CIPHER holds: a run's, so a new one starts with its own share taken.
    /// Absent while he holds none.
    #[serde(default, skip_serializing_if = "is_default")]
    pub hacked: Hacked,
}

/// One scope's projects: progress toward the next completion, and how many
/// times each completed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectBook {
    /// project -> resource -> paid toward the next completion.
    pub progress: BTreeMap<String, BTreeMap<String, Fx>>,
    /// project -> completions (absent: none).
    pub completions: BTreeMap<String, u32>,
}

/// Career-wide totals over every finished run.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LifetimeTotals {
    pub credits_earned: Fx,
    pub shipments: u32,
    pub days: u64,
    pub buildings_built: u32,
    pub research_completed: u32,
    /// Launch pay (`RunStats::trade_credits`) over every finished run.
    pub trade_credits: Fx,
}

/// A milestone, for the log the simulator and UI read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LogEntry {
    pub tick: u64,
    pub run: u32,
    pub day: u64,
    /// `quest`, `achievement`, `achievement_row`, `project`, `research`, `unlock`, the
    /// endings (`career::Ending`: `retired`, `forced_retirement`, `act1_end`), and the
    /// timeline's: `timeline` (id `timeline_N`), `timeline_end` (the outcome), `earth_tech` (the
    /// tech's id), `chorus` (the pick's id), `wave_achievement`, `warships` (`launched_<type>`); the swarm's `scouts`
    /// (`wave_W_N`, `destroyed_N`, `cleared_W`) and the arrival's `battle`
    /// (`arrived`, `won_W`, `lost_W`).
    pub kind: String,
    pub id: String,
    /// (667) A `project` entry's whose completion added a warship: the fleet it joined (display only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joined: Option<FleetJoined>,
}

/// Why a run started without its startup program (667): the first tab's unsaved edits, or lines it
/// couldn't take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartupMissed {
    Unsaved,
    Refused,
}

/// Earth's fleet as a ship the player built joined it, as the Space screen counts it
/// (`scouts::fleet_strength`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FleetJoined {
    /// The ships in the fleet, the new one among them.
    pub ships: u32,
    /// The fleet's strength without it and with it.
    pub before: Fx,
    pub after: Fx,
}

/// Everything that persists across retirements.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Career {
    pub run_number: u32,
    pub retirements: u32,
    pub lifetime: LifetimeTotals,
    pub best_run_days: u64,
    pub best_run_credits: Fx,
    pub best_run_shipments: u32,
    pub max_ideology_ranks: BTreeMap<String, i64>,
    pub max_ideology_scores: BTreeMap<String, Fx>,
    /// Most energy buildings made in one day in any finished run (folded in at retirement;
    /// display only: the Stats page).
    pub peak_power: Fx,
    pub flags: BTreeSet<String>,
    pub researched: BTreeSet<String>,
    pub owned_buildings: BTreeSet<String>,
    pub used_commands: BTreeSet<String>,
    pub seen_events: BTreeSet<String>,
    pub completed_quests: BTreeSet<String>,
    /// (299) Chain quests completed by a later quest's skip (`events::skip_to`): their rewards
    /// given, one popup for all of them (564). Display only.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub skipped_quests: BTreeSet<String>,
    /// (629, 633) Quests completed or skipped though their turn never came, their trigger never
    /// having held (`events::note_unopened`): their story is never told. Display only.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub unopened_quests: BTreeSet<String>,
    /// (299) The player turned "Send excess production to projects" off (on by default; kept
    /// through retirements and falls).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub excess_off: bool,
    /// (663) What the player keeps of each resource (`modules::reserves`; kept through retirements,
    /// falls and wins). Absent while none was ever set and the switch is on.
    #[serde(default, skip_serializing_if = "is_default")]
    pub reserves: Reserves,
    /// `quest:sub_objective`, latched.
    pub completed_sub_objectives: BTreeSet<String>,
    /// `timeline`-scoped projects' progress and completions (a timeline's end
    /// clears them).
    pub projects: ProjectBook,
    /// `forever`-scoped projects': completions kept through every timeline end, progress never (558).
    pub forever_projects: ProjectBook,
    /// Achievement entries earned (282's grid; an id not in the content counts for nothing).
    pub achievements: BTreeSet<String>,
    /// Shared, copied only when changed (305).
    pub log: Arc<Vec<LogEntry>>,
    /// The last finished run, as it stood when it retired (display: the UI's
    /// retirement summary). No rule reads it.
    pub last_run: Option<LastRun>,
    /// Saved programs (the loadout library), kept across retirements, as many as the player
    /// saves (360).
    pub library: Vec<Loadout>,
    /// (360) Saved Cortex talent setups (the Cortex's Talents library), apart from the
    /// programs: kept across retirements and falls, as many as the player saves. Absent
    /// while empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub talents: Vec<TalentSetup>,
    /// The startup program (293; Metaprogramming's): the library slot that loads into the first
    /// tab at every run's start, unless the tab has unsaved edits (549). Kept across retirements and timelines; absent while none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub startup: Option<u32>,
    /// Ideology scores carried into the next run: a retirement keeps them,
    /// decayed through the gap (career.md).
    pub ideology: BTreeMap<String, Fx>,
    /// Days spent in retirement gaps over the career (unseen in Act 1).
    pub gap_days: u64,
    /// The Cortex's active setup (cortex.md): the talents working now. Kept across
    /// retirements, wiped by a fall. Absent while empty.
    #[serde(default, skip_serializing_if = "is_default")]
    pub cortex: CortexSetup,
    /// Act 1's runs and milestones before the calendar (243, display only): timeline 1's
    /// chronicle takes them at the reveal. Absent while empty.
    #[serde(default, skip_serializing_if = "is_default")]
    pub act1: Chronicle,
    /// The build queued for the next retirement (Matt, Dec 3; 224): removals stay active
    /// until then, additions with no point free now wait for it. Absent while none is
    /// queued (it equals the active setup).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cortex_plan: Option<CortexSetup>,
    /// The queued build came from a respec: it waits whole for the
    /// retirement (nothing in it starts early: `cortex::promote`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cortex_plan_waits: bool,
    /// A loaded talent setup's ordered list (290, `load_talents`): each new talent point or Axiom
    /// goes to its first entry that can be taken (`cortex::fill`). Kept across retirements,
    /// cleared by a fall or a respec; absent while the player places points.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cortex_auto: Option<Vec<String>>,
    /// (598) The name of the saved setup `cortex_auto` was loaded from, for the view. Absent with no
    /// list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cortex_auto_name: Option<String>,
    /// (376) A Cortex draft is open: Cortex edits made while the game is paused (the
    /// `cortex_draft` action opens it) change only the build and work nothing until the next day played commits
    /// them (`cortex::commit_draft`). Holds the build as it stood when the draft opened, so
    /// the view can mark the draft's changes. Absent while no draft is open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cortex_draft: Option<CortexSetup>,
    /// (376) Everything unlocked at any point this career: the Programs editor lists these
    /// (`career::note_unlocked`). Kept through retirements and falls. Display only: no rule
    /// reads it.
    #[serde(default, skip_serializing_if = "is_default")]
    pub unlocked: Unlocked,
    /// ATLAS, Act 2's rival AI (306, 477, atlas.md): his next action, its price, his effects
    /// and the player's share of new Insight for him. Kept across retirements, cleared by a fall. Absent while
    /// untouched.
    #[serde(default, skip_serializing_if = "is_default")]
    pub atlas: Atlas,
    /// CIPHER, the third adversary (666, cipher.md): whether he has noticed the player, and his ransom. Kept across
    /// retirements, cleared as a timeline ends. Absent until he does.
    #[serde(default, skip_serializing_if = "is_default")]
    pub cipher: Cipher,
}

/// (376) What has been unlocked at any point this career, by kind (content ids), noted each
/// day and at each retirement (`career::note_unlocked`): the Programs editor's option lists.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unlocked {
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub buildings: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub commands: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub research: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub projects: BTreeSet<String>,
    /// Earth Tech tracks.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub tracks: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub resources: BTreeSet<String>,
}

/// CIPHER's state (666, docs/rules/cipher.md), all of it the timeline's; the processors he holds are the
/// run's ([`Hacked`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cipher {
    /// The timeline day he noticed the player; absent before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noticed: Option<u64>,
    /// The days left of the ransom running (0: none).
    #[serde(default, skip_serializing_if = "is_default")]
    pub ransom: u64,
    /// The ransoms paid this timeline, each making the next one dearer.
    #[serde(default, skip_serializing_if = "is_default")]
    pub paid: u32,
    /// The player's Autopay switch.
    #[serde(default, skip_serializing_if = "is_default")]
    pub autopay: bool,
}

/// The processors CIPHER holds, each to go back where it was.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hacked {
    /// Program -> the processors taken out of it.
    pub taken: BTreeMap<u32, u32>,
    /// Those taken that no program held.
    pub free: u32,
    /// The processors there were as they were last counted: more now are new ones (`cipher::recount`).
    pub of: u32,
    /// His share before his projects' cut, as of the last day's end (0: he isn't holding any).
    pub share: Fx,
    /// Those he leaves the player, whatever his share (`cipher_leaves` as he took it).
    pub leaves: u32,
}

impl Hacked {
    /// The processors he holds.
    pub fn count(&self) -> u32 {
        self.taken.values().fold(self.free, |a, n| a.saturating_add(*n))
    }
}

/// ATLAS's state (477, docs/rules/atlas.md).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Atlas {
    /// (307) The timeline day he noticed the player (its land owned passed the notice
    /// mark); absent before. His cycle runs only once he has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noticed: Option<u64>,
    /// His next action, announced as the last one landed; absent before he has noticed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<AtlasMove>,
    /// His effects under way, by action: one of each at most.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub effects: BTreeMap<String, AtlasEffect>,
    /// The percent of new Insight the player gives him until his price is met; absent: none
    /// (the default, 594).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub share: Option<u32>,
    /// The share of the last price that was paid (his timeline's later actions).
    pub last_share: Fx,
    /// His actions landed with an effect this timeline, and the Insight he asked and was paid
    /// (display and reads).
    pub landed: u32,
    pub asked_total: Fx,
    pub paid_total: Fx,
}

/// ATLAS's next action, all but `until` and `paid` fixed when it was announced. Price, peak
/// and days are 0 when it was announced with too little land: his turn will pass.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AtlasMove {
    pub action: String,
    /// Days until it lands.
    pub until: u64,
    /// The Insight he wants before it lands, and what he has been paid of it.
    pub price: Fx,
    pub paid: Fx,
    /// Its size with nothing paid, a share, and the days its effect lasts.
    pub peak: Fx,
    pub days: u64,
}

/// One effect of ATLAS's under way: `peak × left / days` now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AtlasEffect {
    /// Its size as it landed, and what that would have been with nothing paid.
    pub peak: Fx,
    pub full: Fx,
    /// The days it has left, of the days it lasts.
    pub left: u64,
    pub days: u64,
}

/// A Cortex setup: each node's ranks, each owned split socket's picked part, the Grand
/// Theorems learned. The career's, and a saved talent setup's ([`TalentSetup`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CortexSetup {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ranks: BTreeMap<String, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub picks: BTreeMap<String, u32>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub theorems: BTreeSet<String>,
    /// The order the talents were taken (290): one entry per rank (`node`, a split's
    /// `node#part`) and per Grand Theorem (its id).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub order: Vec<String>,
}

impl CortexSetup {
    /// No rank, pick or theorem.
    pub fn is_empty(&self) -> bool {
        // Field by field (305: `is_default` built and dropped a setup per ask).
        let CortexSetup { ranks, picks, theorems, order } = self;
        ranks.is_empty() && picks.is_empty() && theorems.is_empty() && order.is_empty()
    }

    /// The ranks taken in `node` (0 when none).
    pub fn rank(&self, node: &str) -> u32 {
        self.ranks.get(node).copied().unwrap_or(0)
    }
}

/// A saved program: a display name (not an id; duplicates are fine) and its lines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Loadout {
    pub name: String,
    #[serde(deserialize_with = "program::stored")]
    pub entries: Vec<Entry>,
}

impl Loadout {
    pub fn new(name: impl Into<String>, entries: Vec<Entry>) -> Loadout {
        Loadout { name: name.into(), entries }
    }
}

/// A saved Cortex talent setup (360): a display name (duplicates are fine) and the setup,
/// its talents in the order taken.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TalentSetup {
    pub name: String,
    pub setup: CortexSetup,
}

/// A finished run's summary.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LastRun {
    pub run: u32,
    pub days: u64,
    pub forced: bool,
    /// Act 1's end (288): the Deep Space Telescope's completion retired it, no choice
    /// (`forced` is set too). The act scene tells it, not a run summary.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub act1_end: bool,
    /// (493) A program's `retire` line ended it, inside the day: what that day completed is
    /// still to be told.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub by_program: bool,
    /// (363) A forced retirement's warnings the player never saw: the one-off events with
    /// condition `boredom_near_cap` (Running on Fumes) fired on the run's last day, the
    /// day the cap retired it, so the run summary shows them. Absent while empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unseen: Vec<String>,
    pub stats: RunStats,
    /// Each axis's rank when it ended.
    pub ideology_ranks: BTreeMap<String, i64>,
    /// (532) An ideology's score was below 0 when it ended, so it went back to 0.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ideology_reset: bool,
    /// (526) Its last credits, sent to Earth's shipyards; absent when none went.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent: Option<SentCredits>,
}

/// (526) Credits a retirement sent to Earth's shipyards and the ship points they became.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SentCredits {
    pub credits: Fx,
    pub points: Fx,
}

impl GameState {
    /// Launches made this career: the ended runs' and this run's.
    pub fn career_shipments(&self) -> u32 {
        self.career.lifetime.shipments + self.run.stats.shipments
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("state serializes")
    }

    pub fn from_json(json: &str) -> Result<GameState, String> {
        serde_json::from_str(json).map_err(|e| format!("bad state JSON: {e}"))
    }

    /// FNV-1a of the JSON form less the config, as 16 hex digits: equal
    /// fingerprints, equal play (the replay and native = wasm checks). The
    /// config is pinned apart (`Config::hash`, the golden's config hash), so
    /// a config key that changes no play moves no fingerprint. The run's
    /// `ideology_moves` (423: a display tally no rule reads, what its Fund commands
    /// already did to the scores) is left out too, and so are `boredom_recent` and `boredom_line` (643:
    /// what the Retirement page's forecast reads) and the activity feed's `tier` (644: a launch's color),
    /// and `demand_history` and `level_history` (644, 650: the Markets charts).
    pub fn fingerprint(&self) -> String {
        let mut v = serde_json::to_value(self).expect("state serializes");
        v.as_object_mut().expect("state is an object").remove("config");
        if let Some(run) = v.get_mut("run").and_then(|x| x.as_object_mut()) {
            for display in ["ideology_moves", "boredom_recent", "boredom_line", "demand_history", "level_history"] {
                run.remove(display);
            }
            for line in run.get_mut("activity").and_then(|x| x.as_array_mut()).into_iter().flatten() {
                line.as_object_mut().expect("an activity line is an object").remove("tier");
            }
        }
        hex(fnv1a64(v.to_string().as_bytes()))
    }

    pub fn amount(&self, resource: &str) -> Fx {
        self.run.resources.get(resource).copied().unwrap_or(Fx::ZERO)
    }

    pub fn owned(&self, building: &str) -> u32 {
        self.run.buildings.get(building).map_or(0, |h| h.owned)
    }

    /// Copies switched on.
    pub fn active(&self, building: &str) -> u32 {
        self.run.buildings.get(building).map_or(0, |h| h.active)
    }

    /// Active copies whose upkeep the last building pass paid: the count a
    /// building's effects (not its production, which the pass scales) come from. (A Meditation
    /// Garden's follows `dream::effectiveness` instead, 587.)
    pub fn working(&self, building: &str) -> u32 {
        self.run.buildings.get(building).map_or(0, |h| h.active.saturating_sub(h.unpaid))
    }

    /// Adds to a resource (`Fx` saturates rather than overflow in a very long game).
    pub(crate) fn add(&mut self, resource: &str, v: Fx) {
        let a = slot(&mut self.run.resources, resource);
        *a = a.saturating_add(v);
    }

    /// Adds `v` of a resource only as far as `room` (what its cap leaves; `None`
    /// uncapped): the rest is the day's overflow, in the breakdown as the `cap` source's
    /// cut. The caller tracks `v` under its own source. A sold building's refund (267);
    /// production is cut at the day's clamp instead, one-off transfers never.
    pub(crate) fn add_upto(&mut self, resource: &str, v: Fx, room: Option<Fx>) {
        let kept = room.map_or(v, |room| v.min(room.max(Fx::ZERO)));
        self.add(resource, kept);
        let over = v - kept;
        if over > Fx::ZERO {
            self.overflow(resource, over);
        }
    }

    /// Tallies `over` of a resource as cut at its cap: the day's overflow and the `cap`
    /// source's line in the breakdown (a refund's [`add_upto`](Self::add_upto), the day's clamp).
    pub(crate) fn overflow(&mut self, resource: &str, over: Fx) {
        let o = slot(&mut self.run.today.overflow, resource);
        *o = o.saturating_add(over);
        self.track("cap", resource, Fx::ZERO, over);
    }

    /// Counts `v` of a resource wanted today and not had, for the day's rate.
    pub(crate) fn unmet(&mut self, resource: &str, v: Fx) {
        let u = slot(&mut self.run.today.unmet, resource);
        *u = u.saturating_add(v);
    }

    /// Counts a flow in today's breakdown under `source`. Rules read two of them: boredom taken off
    /// adds to `RunStats::boredom_relief`, a quest's condition, and the `program:` energy flows are
    /// an achievement's (`achievements::program_energy_today`).
    pub(crate) fn track(&mut self, source: &str, resource: &str, produced: Fx, consumed: Fx) {
        if produced == Fx::ZERO && consumed == Fx::ZERO {
            return;
        }
        let f = slot(slot(&mut self.run.today.flows, resource), source);
        f.produced = f.produced.saturating_add(produced);
        f.consumed = f.consumed.saturating_add(consumed);
        if resource == crate::modules::economy::BOREDOM {
            let t = slot(&mut self.run.boredom_sources, source);
            *t = t.saturating_add(produced).saturating_add(-consumed);
            if ![crate::modules::events::SOURCE, crate::cheat::CHEAT_SOURCE].contains(&source) {
                let relief = &mut self.run.stats.boredom_relief;
                *relief = relief.saturating_add(consumed);
            }
        }
    }

    /// Adds production, times the debug boost: the resource, today's flow (by source) and the run's
    /// total. Science made here is the day's new Science (`Run.new_science`), which Earth's share is
    /// taken from.
    /// Call `income::produce`, not this: credits made here directly don't count toward the
    /// speculators' waves.
    /// Production may pass a cap within the day; the day's clamp takes it back to the cap
    /// (`economy::clamp`, 267: never below what the stock held without it).
    pub(crate) fn produce(&mut self, source: &str, resource: &str, v: Fx) {
        let v = crate::cheat::boosted(self, resource, v);
        self.produce_unboosted(source, resource, v);
        if resource == crate::modules::economy::SCIENCE {
            self.run.new_science = self.run.new_science.saturating_add(v.max(Fx::ZERO));
        }
    }

    /// [`produce`](Self::produce) without the debug boost and without counting new Science: the cheat
    /// building's flat amount, a project's fixed credits (`income::fixed_credits`), and the Science sent to
    /// Earth (`earth_tech::send_science`), boosted when it was made.
    pub(crate) fn produce_unboosted(&mut self, source: &str, resource: &str, v: Fx) {
        if v <= Fx::ZERO {
            return;
        }
        self.track(source, resource, v, Fx::ZERO);
        self.add(resource, v);
        let t = slot(&mut self.run.today.produced, resource);
        *t = t.saturating_add(v);
        let s = slot(&mut self.run.stats.produced, resource);
        *s = s.saturating_add(v);
        if resource == crate::modules::economy::CREDITS {
            self.run.stats.credits_earned = self.run.stats.credits_earned.saturating_add(v);
            if let Some(t) = self.saga.timeline.as_mut() {
                t.credits_earned = t.credits_earned.saturating_add(v);
            }
        } else if resource == crate::modules::cortex::INSIGHT {
            if let Some(t) = self.saga.timeline.as_mut() {
                t.insight_made = t.insight_made.saturating_add(v);
            }
        }
    }

    /// (550) Credits made, as they were before the credit record's multiplier: what that record
    /// counts. Nothing with no timeline.
    pub(crate) fn count_base_credits(&mut self, v: Fx) {
        if let Some(t) = self.saga.timeline.as_mut().filter(|_| v > Fx::ZERO) {
            t.credits_base = t.credits_base.saturating_add(v);
        }
    }

    /// Takes a resource (it may dip a hair below zero within the upkeep
    /// tolerance; the end-of-tick clamp lifts it) and counts today's use.
    pub(crate) fn consume(&mut self, source: &str, resource: &str, v: Fx) {
        if v <= Fx::ZERO {
            return;
        }
        self.track(source, resource, Fx::ZERO, v);
        let a = slot(&mut self.run.resources, resource);
        *a -= v;
        let t = slot(&mut self.run.today.consumed, resource);
        *t = t.saturating_add(v);
        if resource == crate::modules::economy::SCIENCE {
            self.run.new_science = self.run.new_science.saturating_add(-v);
        }
    }

    /// Takes up to `v` off boredom, never below zero, its flow tracked under `source`; what it took.
    pub(crate) fn relieve_boredom(&mut self, source: &str, v: Fx) -> Fx {
        use crate::modules::economy::BOREDOM;
        let off = v.min(self.amount(BOREDOM)).max(Fx::ZERO);
        self.add(BOREDOM, -off);
        self.track(source, BOREDOM, Fx::ZERO, off);
        self.note_boredom(source, -v, -off);
        off
    }

    /// Counts a source's boredom in the last days the forecast averages (`boredom::Recent`; display only):
    /// what it offered and what boredom moved by, signed. None in Act 1.
    pub(crate) fn note_boredom(&mut self, source: &str, offered: Fx, taken: Fx) {
        if !crate::modules::career::act1(self) {
            self.run.boredom_recent.note(source, offered, taken);
        }
    }

    /// Adds a milestone to the career log (and, but for retirements, which
    /// start a fresh run, to the run's activity feed).
    pub(crate) fn note(&mut self, kind: &str, id: &str) {
        let e = LogEntry {
            tick: self.tick,
            run: self.career.run_number,
            day: self.run.day,
            kind: kind.to_string(),
            id: id.to_string(),
            joined: None,
        };
        Arc::make_mut(&mut self.career.log).push(e);
        crate::chronicle::note(self, kind, id);
        if !crate::modules::career::Ending::is_retirement(kind) {
            self.activity(kind, id, None, None);
        }
    }

    /// Adds a line to the run's activity feed (the events module trims it).
    pub(crate) fn activity(&mut self, kind: &str, id: &str, amount: Option<Fx>, quantity: Option<Fx>) {
        self.activity_sold(kind, id, amount, quantity, None);
    }

    /// [`GameState::activity`] with the label of the demand a launch sold at.
    pub(crate) fn activity_sold(
        &mut self,
        kind: &str,
        id: &str,
        amount: Option<Fx>,
        quantity: Option<Fx>,
        tier: Option<&str>,
    ) {
        self.run.activity.push(Activity {
            day: self.run.day,
            kind: kind.to_string(),
            id: id.to_string(),
            amount,
            quantity,
            tier: tier.map(str::to_string),
        });
    }
}
