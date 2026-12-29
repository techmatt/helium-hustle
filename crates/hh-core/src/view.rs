//! What a client (the UI or an agent) shows and can do: derived display data
//! (prices, rates, caps, what is affordable, unlocked or visible, the action
//! for each), so no client computes a rule. Never read by the rules, not part
//! of the state, the fingerprint or a replay.
//!
//! Content text (ids, names, descriptions, content rates) is borrowed from the
//! embedded content (`&'static`), not copied: a view is built at every look of
//! every sim player, and copying the text was most of its cost.

use serde::Serialize;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::action::Action;
use crate::content::{content, Amounts, Requirement, AXES, MODIFIER_KEYS};
use crate::fx::Fx;
use crate::modifiers::modifier;
// Named, not a glob: a view submodule named like a rules module (`cortex`, `projects`)
// shadows it here, so a glob let `cortex::` mean either (242's `ideology` collision).
use crate::modules::{boredom, career, economy, ideology};
use crate::rules::Rules;
use crate::state::{Activity, GameState, LastRun, Loadout, Overclock, RunStats, SentCredits, Stall};

use crate::modules::programs as program_rules;
use breakdown::breakdown;

/// The career flag that opens the 50x and 200x game speeds (Accelerated Scheduling's
/// `career_flag`, `content/research.json`).
pub const FAST_SPEEDS_FLAG: &str = "fast_speeds";

mod adversaries;
mod battle_summary;
mod breakdown;
mod commands;
mod cortex;
mod earth_tech;
pub mod effects;
mod fleet_mix;
mod help;
mod ideology_effects;
mod keep;
mod lab;
mod nav;
pub(crate) mod numbers;
// The programs panel; the game's own programs module is `program_rules` here.
mod programs;
// The Projects panel; the game's own projects module is `modules::projects`.
mod projects;
mod quests;
pub(crate) mod requires;
mod saga;
mod shown;
mod stats;
pub use stats::row_reward;
mod stock;
mod swarm;
mod trade;

pub(crate) use self::adversaries::speculators_met;
pub use self::battle_summary::{summarize as battle_summary, BattleSummary, EarthSide, Help, Row, SwarmSide};
pub use self::breakdown::{BreakdownView, FlowRow, ShortView};
#[cfg(test)]
pub(crate) use self::cortex::build as cortex_view;
pub use self::cortex::{
    planned as cortex_planned, CortexView, NodeView, Pending, PlanView, Planned, SetupSlot, TheoremView,
};
pub use self::earth_tech::{EarthTechView, TechPartView, TrackView, UpgradeView};
pub use self::fleet_mix::{ColorView, FleetMixView, MixPartView, ShipCardView};
pub use self::help::{HelpItem, HelpRow, ResourceHelp};
pub use self::ideology_effects::{AxisFunding, IdeologyEffect};
pub(crate) use self::programs::{reading_label, unread};
pub use self::programs::{
    reading_section, Choice, ClauseView, ConditionView, Light, LinesRun, ProgramStatus, ProgramView, ReadingView,
    VariableTypeView, VariableView, VerbView, READING_SECTIONS, VARIABLES_SECTION,
};
pub use self::projects::{LiveRewardView, ProjectDoneView, ProjectView};
pub use self::requires::event_words;
pub use self::saga::SagaView;
pub use self::shown::Shown;
pub use self::stats::{next_start, StartRow};
pub use self::swarm::{AreaView, ScoutView, SwarmView, WarshipView};

/// Text borrowed from the embedded content.
pub type Text = &'static str;

#[derive(Debug, Clone, Serialize)]
pub struct ResourceView {
    pub id: Text,
    pub name: Text,
    pub amount: Fx,
    /// Most that can be held, if capped.
    pub cap: Option<Fx>,
    /// The next day's rate if nothing else is done (`programs::note_day_net`),
    /// before the cap's cut and with unmet demand counted.
    pub per_day: Fx,
    /// The stock's actual change over that day (after the cap, demand met
    /// only as far as it was): what an ETA wants.
    pub change_per_day: Fx,
    /// What the cap throws away that day (`per_day` reads this far past the change).
    pub overflow: Fx,
    /// What the day's surplus over the cap gives projects ("Send excess production to
    /// projects", `projects::fund_excess`): at its cap and not lost (329: it read a plain
    /// "+12/day" while it sat at 500/500).
    pub to_projects: Fx,
    /// (489) What the day's surplus over the cap sold for credits (`projects::sell_excess`: the
    /// Power Export Treaty's energy): not lost.
    pub sold: Fx,
    /// That day's demand left unmet (`per_day` reads this far below the change, the cap aside).
    pub unmet: Fx,
    pub visible: bool,
    /// (376) Shown now or at any point this career (`Career.unlocked`): the Programs
    /// editor's reading lists name it.
    pub known: bool,
}

/// One factor in a card line's math: `× value` (`+` when `add`: a flat
/// addition, applied where it is listed: to the base before the multipliers, or a price's
/// research surcharge last, 289), named by its source
/// ("Regolith Processing", "Nationalist rank 2", "1.5 per copy, 3 counted").
#[derive(Debug, Clone, Serialize)]
pub struct Factor {
    pub label: String,
    pub value: Fx,
    pub add: bool,
}

/// A card value and its math: `base`, each lasting factor in turn, = `value` (the
/// engine's own number, so it can't drift from the rules). No factors: unmodified.
#[derive(Debug, Clone, Serialize)]
pub struct LineMath {
    pub base: Fx,
    pub factors: Vec<Factor>,
    pub value: Fx,
}

/// One effect line of a building card, per working copy, with every lasting modifier
/// (research, achievements, projects, quests, Earth techs, its axis's rank) in and the
/// day's transient states (overclocks, shortages, caps) out.
#[derive(Debug, Clone, Serialize)]
pub struct EffectLine {
    /// `produces`, `upkeep`, `stores` (a cap), or `grants`.
    pub kind: Text,
    pub resource: Text,
    #[serde(flatten)]
    pub math: LineMath,
}

#[derive(Debug, Clone, Serialize)]
pub struct BuildingView {
    pub id: Text,
    pub name: Text,
    pub description: Text,
    pub category: Text,
    /// The ideology axis whose boredom tool it is (the Recreation Dome), if any.
    pub ideology: Option<Text>,
    pub owned: u32,
    /// Switched on (the player's setting).
    pub active: u32,
    /// Active copies whose upkeep the last pass paid: the ones giving effects.
    pub working: u32,
    pub bonus: u32,
    pub max_count: Option<u32>,
    /// Price of the next one (`Fx::MAX` past the number range).
    pub cost: BTreeMap<String, Fx>,
    /// Each copy's price step now (`economy::cost_step`: `cost_scaling` after research's
    /// and the talents' growth cuts).
    pub cost_step: Fx,
    /// Each price's math: its base, the per-copy scaling, its axis's discount.
    pub cost_math: Shown<BTreeMap<String, LineMath>>,
    pub land: u32,
    /// What the next one needs that there isn't enough of now: cost
    /// resources, and `land`.
    pub short: Vec<String>,
    /// What one active copy makes and uses per day (content rates, before
    /// modifiers and overclocks).
    pub produces: &'static Amounts,
    pub upkeep: &'static Amounts,
    /// The caps it raises: content amounts, before `storage_cap_mult`; boredom's alone has
    /// its axis's rank in. `lines` has each as it counts.
    pub stores: BTreeMap<Text, Fx>,
    /// Resources one active copy grants (processors).
    pub grants: BTreeMap<Text, Fx>,
    /// The card's effect lines at what one copy gives this run, with their math:
    /// produces, upkeep, stores, then grants, each in resource order.
    pub lines: Shown<Vec<EffectLine>>,
    /// What one copy does beyond those lines, as effect lines (289, `effects::building`): a
    /// command it upgrades (the Meditation Garden's Dream), a system, what owning one opens.
    pub effects: Shown<Vec<effects::EffectGroup>>,
    /// What unlocks it (content).
    pub requires: &'static Requirement,
    /// Buyable now (unlocked, land, price, limit, no cost over a cap).
    pub affordable: bool,
    /// Resources whose price exceeds their cap: refused until storage grows (267).
    pub over_cap: Vec<String>,
    /// It owns as many as its limit allows.
    pub at_limit: bool,
    /// It can be switched off (it has upkeep, 269): the card's run-fewer/run-more buttons.
    pub pausable: bool,
    /// How many can be sold now (owned above its `min_count`).
    pub sellable: u32,
    /// Why none can be sold, the Sell buttons' hover (`economy::sell_blocker`), if owned
    /// and at its floor ("Your last Solar Panel can't be sold."); none while any can.
    pub sell_blocked: Shown<Option<String>>,
    pub unlocked: bool,
    /// Locked: what it still needs, named ("Needs research: Advanced Blueprints"; 329: a
    /// building owned but locked, Foundation Grant's copies, said "Locked" with no why).
    pub lock_reason: Option<String>,
    pub visible: bool,
    /// (376) Unlocked now or at any point this career (`Career.unlocked`): the Programs
    /// editor lists it, grayed while not `unlocked`.
    pub known: bool,
    /// Its stall today, if any.
    pub stall: Option<Stall>,
    /// Ran below full capacity today: the input it was short of and the
    /// fraction it ran at.
    pub starved: Option<ShortView>,
    /// The action that buys one.
    pub buy: Action,
}

#[derive(Debug, Clone, Serialize)]
pub struct CommandView {
    pub id: Text,
    pub name: Text,
    /// Owned only when a placeholder was filled in: an overclock's `{days}`, a Fund command's
    /// `{gain}` and `{losses}`, a Promote's `{gain}`, Load Pads' `{load}` (the last three left as they stand in the sim
    /// players' view).
    pub description: Cow<'static, str>,
    pub unlocked: bool,
    pub visible: bool,
    /// (376) Unlocked now or at any point this career (`Career.unlocked`): the Programs
    /// editor lists it, grayed while not `unlocked`.
    pub known: bool,
    pub costs: BTreeMap<String, Fx>,
    pub produces: BTreeMap<String, Fx>,
    /// What one run does to boredom now, signed (negative: it relieves),
    /// Dream's relief at the Humanist rank.
    pub boredom: Fx,
    /// A boredom tool's `boredom` as its math (289; Theorize's 499): the base relief, each
    /// upgrade (Dream's Meditation Gardens and the Humanist rank, the talents on it), = the
    /// total. None for every other command.
    pub boredom_math: Shown<Option<LineMath>>,
    /// (489) The credits one run pays as the card shows them: `produces`' credits × the factor
    /// every credit takes (`income::credit_factor`), with the math. None for a command that
    /// makes no credits.
    pub pays: Shown<Option<LineMath>>,
    /// (499) The science one run makes (`produces`' own figure) as its math: its content amount,
    /// what talents add, Theorize's rank (522), then the production bonuses, the Rationalist rank's last. None for Buy Science
    /// and every command that makes none.
    pub science_math: Shown<Option<LineMath>>,
    /// (489) What one Promote adds to its good's demand today, in percentage points, with the
    /// math; none before Market Awareness and for every other command.
    pub promote_math: Shown<Option<LineMath>>,
    /// (513) Buy Power's credits and energy a run, each with its math; (515) the Insight any
    /// command makes, with the Humanist rank on it. Empty for every other.
    pub flow_math: Shown<BTreeMap<String, LineMath>>,
    /// The axis whose boredom tool it is, if any.
    pub ideology: Option<Text>,
    /// (522) What that axis's rank scales here (`programs::tool_scales`): `boredom` for Dream,
    /// `science` for Theorize. None with no `ideology`.
    pub tool_scales: Option<Text>,
    /// A per-target command folded into one card (docs/rulings/programs.md, the flat
    /// template): its verb (`Buy`, `Promote`, `Fund`, `Overclock`) and its
    /// target's label (the name past the verb). `None` for the rest.
    pub verb: Option<Text>,
    pub target: Option<Text>,
    /// (351) A parameterized command's row (Buy, Promote): its group and target, what a
    /// program line names (`{"command": "buy", "target": "ice"}`). `None` for the rest.
    pub group: Option<Text>,
    pub target_id: Option<Text>,
    /// (393) A pad command (Load Pads, Launch Pads): its program line may name one traded
    /// good (`{"command": "load_pads", "target": "he3"}`), none for every pad.
    pub pads: bool,
    /// (431) A Fund command: its program line may carry `up to rank K`
    /// (`{"command": "fund_humanist", "count": 1, "up_to_rank": 2}`).
    pub rank_target: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct PadView {
    /// `None`: No cargo (idle until a good is picked).
    pub good: Option<String>,
    pub paused: bool,
    pub active: bool,
    /// Switched on, but its Launch Pad's upkeep went unpaid: idle until paid.
    pub unpaid: bool,
    pub cargo: Fx,
    pub capacity: Fx,
    /// (501) `capacity`'s math: the config's, the talents'.
    pub capacity_math: LineMath,
    pub cooldown: u32,
    /// Propellant a launch burns.
    pub fuel: Fx,
    /// Cargo one Load places in all (513), so the most it adds to this pad.
    pub load: Fx,
    /// The credits it would pay launched now: its worth (`shipments::payout`) times the credit
    /// record's multiplier and `credit_income_mult` (252: the screen showed the worth, short of
    /// what is paid);
    /// what a best launch counts (297, `run.stats.best_launch`).
    pub pays: Fx,
    /// (503) The credits it would pay full now; 0 with No cargo.
    pub pays_full: Fx,
    /// (513) `pays_full`'s math while the run's first full launch is to come and sells at 100%
    /// demand (Big Launch); none otherwise, or with No cargo.
    pub top_price: Option<LineMath>,
    pub can_launch: bool,
    /// The shared Propellant pool holds a launch's `fuel`.
    pub fueled: bool,
    /// (405) Energy one launch draws (`shipments::launch_energy`).
    pub energy: Fx,
    /// (503) The energy a launch could draw now (`shipments::energy_on_hand`).
    pub energy_on_hand: Fx,
    /// (405) The energy on hand covers a launch's `energy` (`shipments::powered`).
    pub powered: bool,
    /// Full and able to launch now.
    pub ready: bool,
    /// (497) Boredom a full launch removes (the talents' `pad_launch_boredom_cut`; 0: none).
    pub boredom_cut: Fx,
    /// Cargo a switch to another good would return to the stockpile (the
    /// rest is lost over its cap).
    pub switch_returns: Fx,
}

/// (513) What one Load places in all, and what a pad launch burns, draws and waits (its days
/// returning), each with its math.
#[derive(Debug, Clone, Serialize)]
pub struct PadMathView {
    pub load: LineMath,
    pub fuel: LineMath,
    pub energy: LineMath,
    pub returns: LineMath,
}

/// The Mass Driver (271), while at least one segment is owned.
#[derive(Debug, Clone, Serialize)]
pub struct DriverView {
    /// `None`: No cargo (it neither loads nor launches).
    pub good: Option<String>,
    /// (513) The good of the cargo aboard, on No cargo too; none with nothing aboard.
    pub aboard: Option<String>,
    pub segments: u32,
    pub cargo: Fx,
    /// What it launches at once, when full.
    pub capacity: Fx,
    /// Cargo it loads a day, its working segments together.
    pub per_day: Fx,
    /// (513) `per_day`'s math: one Load, each working segment.
    pub load_math: LineMath,
    /// Energy one launch draws.
    pub energy: Fx,
    /// (550) `energy`'s math: Rapid Cycling halves it.
    pub energy_math: LineMath,
    /// The energy on hand covers a launch's pulse now.
    pub powered: bool,
    /// (516) The energy cap is under a launch's pulse: it can't launch until there is storage.
    pub storage_short: bool,
    /// (516) No segment works (all switched off): it neither loads nor launches.
    pub idle: bool,
    /// (398) Its cargo is full: it launches at the day's end once `powered`
    /// (`shipments::driver_ready`).
    pub ready: bool,
    /// The credits a full launch would pay now (the credit multipliers included).
    pub pays: Fx,
    /// (513) As a pad's `top_price`, of `pays`.
    pub top_price: Option<LineMath>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MarketView {
    pub good: String,
    pub name: String,
    /// Exact demand, once Market Awareness is researched.
    pub demand: Option<Fx>,
    /// LOW, MEDIUM, HIGH or VERY HIGH.
    pub tier: &'static str,
    /// The speculators on it, once a wave has landed this run.
    pub speculators: Option<Fx>,
    /// The parts that make `demand`, shown with it.
    pub parts: Option<DemandParts>,
    /// (489) What one unit launched now pays, and what makes it.
    pub pay: Shown<PayView>,
}

/// (489) What one unit of a good launched now pays, as the Launch Pads table multiplies it out:
/// `base × demand × kept × bonus = unit` (`shipments::pay` × `income::credit_factor`).
#[derive(Debug, Clone, Serialize)]
pub struct PayView {
    pub base: Fx,
    /// The good's demand without its speculators, once Market Awareness is researched.
    pub demand: Option<Fx>,
    /// That demand's tier, shown until then.
    pub tier: Text,
    /// The share of that demand the speculators leave (1 with none).
    pub kept: Fx,
    /// Every bonus together, and each by source.
    pub bonus: Fx,
    pub bonuses: Vec<Factor>,
    /// The credits paid.
    pub unit: Fx,
}

/// (483) What makes a market's demand: level × swing × the share its speculators leave.
#[derive(Debug, Clone, Serialize)]
pub struct DemandParts {
    pub level: Fx,
    pub swing: Fx,
    /// 1 with no speculators.
    pub kept: Fx,
    /// Demand never leaves these.
    pub min: Fx,
    pub max: Fx,
}

/// A project's discount on a research price: the project's name and the price's multiplier.
#[derive(Debug, Clone, Serialize)]
pub struct ResearchDiscountView {
    pub project: Text,
    pub mult: Fx,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResearchView {
    pub id: Text,
    pub name: Text,
    pub description: Text,
    pub category: Text,
    pub cost: Fx,
    /// Its price before the project discounts (`research::full_price`); `cost` when none.
    pub full_cost: Fx,
    /// Each live project discount on its price, in the order applied (386: the Universal
    /// Research Archive's, Blueprint Archive's; `research::discounts`).
    pub discounts: Vec<ResearchDiscountView>,
    /// Research it needs first, if any.
    pub requires: Option<Text>,
    pub done: bool,
    pub visible: bool,
    pub affordable: bool,
    /// (398) The science still missing for its price, none once the stock covers it
    /// (`research::short_of`).
    pub short: Option<Fx>,
    /// Resources whose cost exceeds their cap: refused until storage grows (267).
    pub over_cap: Vec<String>,
    /// Its scope icon: `legacy`, `eternal` or none (run-only; `keep.rs`).
    pub keep: Option<Text>,
    /// (431) It is the research that opens the 50x and 200x game speeds (its effect sets
    /// [`FAST_SPEEDS_FLAG`]): the page's Cheats can show those speeds unbought, and its card
    /// says so.
    pub opens_fast_speeds: bool,
    /// What it does, as effect lines (289, `effects::research_card`).
    pub effects: Shown<Vec<effects::EffectGroup>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AxisView {
    pub axis: &'static str,
    pub score: Fx,
    pub rank: i64,
    /// Scores (in size) where this rank and the next start, for a progress bar.
    pub rank_score: Fx,
    pub next_rank_score: Fx,
    /// What its boredom tool works at now (`ideology::tool_factor`: 1.5 at rank 5).
    pub tool: Fx,
    /// Its milestone slots (283), in rank order.
    pub milestones: Vec<ideology_effects::MilestoneView>,
}

/// A countable condition's progress.
#[derive(Debug, Clone, Serialize)]
pub struct ProgressView {
    pub now: Fx,
    pub target: Fx,
}

#[derive(Debug, Clone, Serialize)]
pub struct SubObjectiveView {
    pub id: Text,
    pub label: Text,
    pub done: bool,
    pub progress: Option<ProgressView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct QuestView {
    pub id: Text,
    /// The condition's type (`building_owned`, `research_count`, ...).
    pub kind: &'static str,
    pub title: Text,
    /// Its mechanics text: the task line and what completing it does.
    pub goal: Text,
    pub reward: Text,
    /// (357) Its reward lasts the whole career (`Event::reward_permanent`): labeled
    /// "Reward (permanent):".
    pub reward_permanent: bool,
    /// Its story's panels (`content::panels`), one modal page each, shown as it becomes active.
    pub story: Vec<Text>,
    pub progress: Option<ProgressView>,
    pub sub_objectives: Vec<SubObjectiveView>,
    /// Its number (`1.5`, from the chain), if it carries one.
    pub beat: Option<Text>,
    /// The act it belongs to (`content/acts.json`).
    pub act: Option<u32>,
    /// A later chain quest exists (false on the last, which never completes).
    pub more: bool,
    /// Its picture's file stem (display only; the UI's `src/assets/quests/`), if it has one.
    pub picture: Option<Text>,
}

/// A side quest started (its trigger happened) or completed, for Story's timeline.
#[derive(Debug, Clone, Serialize)]
pub struct SideQuestView {
    pub id: Text,
    pub beat: Option<Text>,
    pub title: Text,
    /// Its mechanics text: the task line and what completing it does.
    pub goal: Text,
    pub reward: Text,
    /// (357) Its reward lasts the whole career (`Event::reward_permanent`): labeled
    /// "Reward (permanent):".
    pub reward_permanent: bool,
    /// Its story's panels (`content::panels`), one popup page each.
    pub story: Vec<Text>,
    /// Its payoff's panels once done (its Story card shows them after its story; its
    /// completion modal reads the completed quest's `story` entry); empty while open.
    pub payoff: Vec<Text>,
    /// The chain quest whose completion started it (it branches off that beat).
    pub parent: Option<Text>,
    pub done: bool,
    /// Its condition's progress, while not done.
    pub progress: Option<ProgressView>,
    /// Its picture's file stem (display only; the UI's `src/assets/quests/`), if it has one.
    pub picture: Option<Text>,
    /// Its reward's scope icon: `legacy`, `eternal` or none (no reward; `keep.rs`).
    pub keep: Option<Text>,
}

/// An act the story has reached (its first quest is active or completed).
#[derive(Debug, Clone, Serialize)]
pub struct ActView {
    pub act: u32,
    pub name: Text,
}

/// An event's text (a completed quest or a fired one-off event).
#[derive(Debug, Clone, Serialize)]
pub struct StoryView {
    pub id: Text,
    pub title: Text,
    /// A one-off event's one line (empty on a quest, and on a one-off without one).
    pub summary: Text,
    /// A quest's mechanics text (empty on a one-off event).
    pub goal: Text,
    pub reward: Text,
    /// (357) Its reward lasts the whole career (`Event::reward_permanent`): labeled
    /// "Reward (permanent):".
    pub reward_permanent: bool,
    /// A one-off event's mechanics text (may hold `{rate}`; empty on a quest).
    pub effect: Text,
    /// A one-off event's text (empty on a quest, and on a one-off with a `story`).
    pub body: Text,
    /// A boredom-phase event's boredom per day, for the UI to fill `{rate}` in
    /// `effect` with (the Stats panel's formatting); `None` for the rest.
    pub rate: Option<Fx>,
    /// A chain quest (not a side quest or one-off event): its transition is
    /// a story modal in the UI.
    pub chain: bool,
    /// A quest's (or `once` one-off's) story (shown as it became active) and a
    /// quest's payoff (shown as it completed): their panels, one modal page each.
    pub story: Vec<Text>,
    pub payoff: Vec<Text>,
    /// The design doc's beat id, on quests that carry one.
    pub beat: Option<Text>,
    /// A chain quest's act (`content/acts.json`); `None` for the rest.
    pub act: Option<u32>,
    /// Its picture's file stem (display only; the UI's `src/assets/quests/`), if it has one.
    pub picture: Option<Text>,
    /// (299) A chain quest a later one's goal skipped (`events::skip_to`): completed with
    /// its rewards, but told by no popup or scene.
    pub skipped: bool,
    /// The day a one-off event fired this run (the Events list's order beside the
    /// project completions); `None` on a quest.
    pub day: Option<u64>,
}

/// One entry of the achievements grid (282).
#[derive(Debug, Clone, Serialize)]
pub struct AchievementView {
    pub id: Text,
    pub name: Text,
    pub description: Text,
    pub earned: bool,
    /// Its count now in its scope (today, this run or this timeline), against its target;
    /// `None` for one only an event settles (a launch's pay or demand, a wave won).
    pub progress: Option<ProgressView>,
    /// Why it can't be earned now, though it can later (`achievements::closed`): "Not this
    /// run" (a day limit passed, or the run is no longer hands-free), "Not this timeline" (a
    /// year limit passed, or the timeline is no longer hands-free).
    pub closed: Option<&'static str>,
}

/// One row of the achievements grid (282): it pays its reward once `needed` of its
/// entries are earned (all but one at baseline).
#[derive(Debug, Clone, Serialize)]
pub struct AchievementRowView {
    pub id: Text,
    pub name: Text,
    /// Its stage ("Act 1").
    pub stage: Text,
    /// (532) A hands-free row, its entries done in one hands-free `run` or `timeline`.
    pub hands_free: Option<crate::content::HandsFree>,
    pub reward: Cow<'static, str>,
    /// Shown: its stage reached, an entry of it earned, or enough of the row before it.
    pub visible: bool,
    pub earned: u32,
    pub needed: u32,
    /// The reward is live (`earned >= needed`).
    pub paid: bool,
    pub entries: Vec<AchievementView>,
}

/// (532) What the hands-free marker shows: the run's state, and the timeline's once
/// Metaprogramming is owned.
#[derive(Debug, Clone, Serialize)]
pub struct HandsFreeView {
    /// The run's days so far, day 1 to the day being run.
    pub days: u64,
    /// What ended the run's, and when; `None` while it is hands-free.
    pub run_ended: Option<crate::state::HandStep>,
    /// The timeline's shows (Metaprogramming owned).
    pub timeline: bool,
    /// What ended the timeline's, and when; `None` while it is hands-free.
    pub timeline_ended: Option<crate::state::HandStep>,
}

/// The Achievements view (282): the grid, and whether this run and timeline are still
/// hands-free.
#[derive(Debug, Clone, Serialize)]
pub struct AchievementsView {
    pub rows: Vec<AchievementRowView>,
    /// (532) The hands-free marker, from Act 2 on.
    pub hands_free: Option<HandsFreeView>,
    /// Entries a row may miss and still pay.
    pub missing_allowed: u32,
    /// Entries earned in an ordinary row that reveal the next.
    pub reveal_after: u32,
    /// The wave achievements (290), apart from the grid; `waves_known` once the arrival
    /// has been seen (before it the client shows "??", Cheats on shows them).
    pub waves: Vec<WaveAchievementView>,
    pub waves_known: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct WaveAchievementView {
    pub id: Text,
    pub wave: u32,
    pub name: Text,
    pub description: Text,
    pub earned: bool,
    /// Its reward as effect lines (289, `effects::wave`).
    pub lines: Vec<self::effects::EffectGroup>,
}

/// The speculators (483, speculators.md), once a wave has landed in the career.
#[derive(Debug, Clone, Serialize)]
pub struct SpeculatorsView {
    /// A wave has landed this run.
    pub landed: bool,
    /// Days until the next wave, and from one to the next.
    pub countdown: u64,
    pub every: u64,
    /// Each tradeable good's crowd and the share of its demand they take now, in the markets'
    /// order.
    pub markets: Vec<CrowdView>,
    /// The share of every crowd that leaves each day, and what the working Arbitrage Engines
    /// remove from each.
    pub leave: Fx,
    pub removed: Fx,
    /// A crowd under this after a morning's leaving is gone (548).
    pub crowd_min: Fx,
    /// What each Promote removes from its good's (0 without the talent).
    pub promote_removed: Fx,
    /// The next wave as it stands today, with Threat Forecasting this run.
    pub forecast: Option<WaveView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CrowdView {
    pub good: String,
    pub speculators: Fx,
    /// Share of the good's demand they take (0 with none).
    pub taken: Fx,
}

/// (483) The next wave as it would land today.
#[derive(Debug, Clone, Serialize)]
pub struct WaveView {
    pub size: Fx,
    /// Big enough to land, and the fewest that are.
    pub lands: bool,
    pub min: u32,
    /// The credits earned that size it, over how many days, and how many bring one speculator.
    pub credits: Fx,
    pub credit_days: u64,
    pub per_speculator: Fx,
    /// What the talents leave of it (1: all).
    pub mult: Fx,
    /// How many go to each good, in the markets' order.
    pub split: Vec<WaveShareView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WaveShareView {
    pub good: String,
    pub speculators: Fx,
}

/// ATLAS, Act 2's rival AI (306, 477, atlas.md), once met in the career.
#[derive(Debug, Clone, Serialize)]
pub struct AtlasView {
    /// His strength at the land owned now, as a percent (0 until he has noticed the player this
    /// timeline).
    pub strength: Fx,
    /// (307) He has noticed the player this timeline; the land owned at which he does, the
    /// land where his strength starts and where it is full, and the land owned now.
    pub noticed: bool,
    pub notice_land: Fx,
    pub stir_land: Fx,
    pub full_land: Fx,
    pub land_owned: Fx,
    /// Days until his next action.
    pub countdown: Option<u64>,
    /// His actions landed with an effect this timeline.
    pub acted: u32,
    /// Each of his actions, in his cycle's order, with its effect now.
    pub effects: Vec<AtlasEffectView>,
    /// The Insight he wants before his next action (0: he asks nothing), what he has been paid
    /// of it, what is left, and what a day would cover that in time (none: he acts before
    /// any more comes in).
    pub price: Fx,
    pub paid: Fx,
    pub owed: Fx,
    pub a_day: Option<Fx>,
    /// How much weaker his next action is for what has been paid, and paid in full (shares).
    pub cut: Fx,
    pub full_cut: Fx,
    /// The percent of new Insight that goes to him until his price is met, and why the player
    /// can't set it now ("Complete Artificial Cognition ..."), if so.
    pub share: u32,
    pub share_blocked: Option<Text>,
    /// With Threat Forecasting done this run, his next action (`land_rush`,
    /// `grid_disruption`, `lunar_fracking`) and his timeline.
    pub next_action: Option<Text>,
    pub timeline: Option<AtlasTimelineView>,
}

/// One of ATLAS's actions: the size of its effect now (a share; 0 when none is under way) and
/// the days until it is gone.
#[derive(Debug, Clone, Serialize)]
pub struct AtlasEffectView {
    pub action: Text,
    pub size: Fx,
    pub days: u64,
}

/// (477) ATLAS's effects and actions over the `days` ahead, soonest first
/// (`atlas::timeline`).
#[derive(Debug, Clone, Serialize)]
pub struct AtlasTimelineView {
    pub days: u64,
    pub spikes: Vec<AtlasSpikeView>,
}

/// One spike: it lands `from` days from now (0: under way) at `size` and falls evenly to 0 at
/// `to`; `full`, its size with nothing paid. The heights are both as a share of the most the
/// action can be.
#[derive(Debug, Clone, Serialize)]
pub struct AtlasSpikeView {
    pub action: Text,
    pub from: u64,
    pub to: u64,
    pub size: Fx,
    pub full: Fx,
    pub height: Fx,
    pub full_height: Fx,
}

#[derive(Debug, Clone, Serialize)]
pub struct NavView {
    pub id: Text,
    pub name: Text,
    pub visible: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct BoredomView {
    pub amount: Fx,
    /// `None` in Act 1 (288): no cap, boredom is a plain number.
    pub cap: Option<Fx>,
    /// Growth per day now (before command boredom and Dream).
    pub rate: Fx,
    pub phase: u32,
    /// How many phases there are.
    pub phases: u32,
    /// Rate multiplier from the yearly escalation after the last phase (1 before it).
    pub escalation: Fx,
    /// This run's boredom by source: (flow source, its label, amount). Sources:
    /// `growth`, `command:<id>`, `building:<id>`, `cap`, the cheat's, and `other`
    /// for what no source tracked (a cheat's set); signed, summing to `amount`;
    /// largest first.
    pub sources: Vec<(String, String, Fx)>,
}

/// The career at a glance: bests and what the next run starts with.
#[derive(Debug, Clone, Serialize)]
pub struct CareerView {
    pub retirements: u32,
    pub best_run_days: u64,
    /// The Selene stipend (536) the next run starts with (from the bests so far, this run excluded).
    pub starting_credits: Fx,
    /// Its rule, for its hover.
    pub starting_credits_rule: String,
    /// (541) The propellant the stipend gives beside them.
    pub starting_propellant: Fx,
    /// The boredom growth multiplier from the career's longest run (371: boredom resistance).
    pub boredom_resistance: Fx,
    /// (458) Over every timeline (`Saga::ideology_record`), not the timeline's bests of that name.
    pub max_ideology_ranks: BTreeMap<String, i64>,
}

/// (535) Stats' Runs compared: this timeline's runs so far. All of it starts again with a new
/// timeline; the career's longest run ([`CareerView::best_run_days`]) alone is kept.
#[derive(Debug, Clone, Serialize)]
pub struct TimelineRunsView {
    /// The best of each figure over the timeline's finished runs (each from whichever run did
    /// best), Act 1's run and any with more than one Sandbox day left out; none before one ends.
    pub best: Option<BestRunView>,
    /// Every run of the timeline together, this one so far included.
    pub total: RunTotalsView,
}

#[derive(Debug, Clone, Serialize)]
pub struct BestRunView {
    pub credits_earned: Fx,
    pub shipments: u32,
    pub buildings_built: u32,
    pub research_completed: u32,
    pub peak_energy: Fx,
    pub days: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct RunTotalsView {
    pub credits_earned: Fx,
    pub shipments: u32,
    pub buildings_built: u32,
    pub research_completed: u32,
    pub days: u64,
}

/// What the next run would start with if this one retired now (forced or not).
#[derive(Debug, Clone, Serialize)]
pub struct NextRunView {
    /// The career's longest run after this one (371: what boredom resistance reads).
    pub best_run_days: u64,
    pub boredom_resistance: Fx,
    /// (489) Where that resistance starts, its most, and what it covers, for its hover.
    pub resistance_hint: String,
    /// Each axis's starting score and rank (carried through the gap).
    pub ideology: Vec<AxisView>,
    /// (521) Days would pass before the next run, so the scores fade: false on the arrival's
    /// eve and from the arrival on (`career::gap_passes`).
    pub ideology_fades: bool,
    /// (548) The least ideology score a run starts with: one under it starts at 0 (`ideology.carry_min`).
    pub ideology_min: Fx,
    /// (526) The credits a retirement now would send to Earth's shipyards and the ship points
    /// they become; none when nothing would go or the run can't retire.
    pub sent: Option<SentCredits>,
}

/// Readers the play policies share (`driver.rs`, `hh-sim`'s agents).
impl View {
    /// A resource's amount (zero for an unknown id).
    pub fn amount(&self, id: &str) -> Fx {
        self.resources.iter().find(|r| r.id == id).map_or(Fx::ZERO, |r| r.amount)
    }

    /// A building's card (`None` for an unknown id).
    pub fn building(&self, id: &str) -> Option<&BuildingView> {
        self.buildings.iter().find(|b| b.id == id)
    }

    /// How many of a building are owned (zero for an unknown id).
    pub fn owned(&self, id: &str) -> u32 {
        self.building(id).map_or(0, |b| b.owned)
    }

    /// What one run of a command costs in `res` (zero if nothing).
    pub fn command_cost(&self, id: &str, res: &str) -> Fx {
        self.commands.iter().find(|c| c.id == id).and_then(|c| c.costs.get(res).copied()).unwrap_or(Fx::ZERO)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct View {
    pub tick: u64,
    pub day: u64,
    pub run: u32,
    /// A cheat was used in this game.
    pub cheated: bool,
    /// An accelerator was used (`GameState::accelerated`).
    pub accelerated: bool,
    /// Every programming unlock is owned (293: while Cheats are on, the client sends
    /// `Cheat::ProgrammingUnlocks` until it is).
    pub programming_unlocks_owned: bool,
    /// The debug boost now, if set.
    pub boost: Option<crate::action::Boost>,
    /// Sandbox is on (`Cheat::Sandbox`): the bottom bar's SANDBOX tag, with Cheats on or off.
    pub sandbox: bool,
    /// The later acts (draft): calendar, swarm, vault, ending.
    pub saga: SagaView,
    /// Earth Tech (earth_tech.md), from Act 2's start.
    pub earth_tech: Option<EarthTechView>,
    /// The swarm's scouts, intel and Earth's warships (scouts.md), from the career's
    /// first scout while a timeline runs. No sim player reads it (262: its keels' ETAs
    /// were ~40% of a sim player's view).
    pub swarm: Shown<Option<SwarmView>>,
    /// Earth's fleet by color (542), once the Ships group is open or the first scout has come.
    pub fleet_mix: Option<FleetMixView>,
    /// The Cortex (cortex.md), once the unlock project is done.
    pub cortex: Option<CortexView>,
    pub resources: Vec<ResourceView>,
    pub buildings: Vec<BuildingView>,
    pub land_price: Fx,
    /// (489) `land_price`'s math, as a building's `cost_math`.
    pub land_math: Shown<LineMath>,
    /// Each later land purchase's price step: `land_cost_scaling` at its talents'
    /// `land_cost_growth_mult` (281: what sim players price land ahead with).
    pub land_step: Fx,
    /// Land one Buy Land adds, and whether Buy Land applies now.
    pub land_per_purchase: Fx,
    pub can_buy_land: bool,
    /// (388) Land owned in all, free plus built on (`buy land up to N`'s count).
    pub land_owned: Fx,
    pub commands: Vec<CommandView>,
    pub programs: Vec<ProgramView>,
    /// `build`, `buy land` and verb lines may be queued (a career first: the
    /// first day `logic_unlock_processors` processors work, or Conditional Logic); `if` also
    /// needs `if_open`.
    pub program_logic: bool,
    /// `if` may be queued (Conditional Logic).
    pub if_open: bool,
    /// Most lines in one program (`max_entries`).
    pub max_program_lines: usize,
    /// (328) The program variables (the Variables panel) by name: each one's type, start value and
    /// current value, and (524) the programs that declare and use it.
    pub variables: Vec<VariableView>,
    /// (487) The types a variable may have, and the names one of each can hold.
    pub variable_types: Shown<Vec<VariableTypeView>>,
    /// Metaprogramming is open: variables (328; their panel shows) and the startup program (293).
    pub meta_open: bool,
    /// (328) A variable's longest name.
    pub variable_name_max: usize,
    /// The loadout library (career): saved programs, in slot order.
    pub library: Vec<Loadout>,
    /// (360) The Talents library as saved (the web client keeps a copy, as the library's).
    pub talents: Vec<crate::state::TalentSetup>,
    /// The startup program's slot (293).
    pub startup: Option<u32>,
    /// (458) The research the career keeps for good ([`research::kept`]), gone from `research`:
    /// (535) its cards, for the hovers that name it.
    pub kept_research: Shown<Vec<ResearchView>>,
    /// The longest name a saved program or talent setup takes (360: the libraries have no cap).
    pub loadout_name_max: usize,
    /// The readings a condition may use now.
    pub readings: Vec<ReadingView>,
    /// The verbs an `act` line may use, with their slots' choices now.
    pub verbs: Shown<Vec<VerbView>>,
    /// Processors the active buildings grant (what can be assigned).
    pub processors: u32,
    pub processors_free: u32,
    /// Assigned processors running today: fewer than assigned while Data
    /// Centers go unpaid (the shortfall off the last programs first).
    pub processors_running: u32,
    pub pads: Vec<PadView>,
    pub pad_math: Shown<PadMathView>,
    /// The Mass Driver (271), once a segment is owned.
    pub mass_driver: Option<DriverView>,
    pub loading_priority: Vec<String>,
    /// The goods a pad's cargo picker offers now, in loading-priority order
    /// (No cargo is always offered): the active quest may hold pads to a few.
    pub pad_goods: Vec<String>,
    pub markets: Vec<MarketView>,
    pub research: Vec<ResearchView>,
    /// (429) The completed projects that keep research across runs, named in one phrase
    /// ("Blueprint Archive") for the Research header; `None` with none
    /// (`projects::research_keepers`).
    pub research_kept_by: Option<String>,
    pub ideology: Vec<AxisView>,
    pub projects: Vec<ProjectView>,
    pub quest: Option<QuestView>,
    pub completed_quests: Vec<Text>,
    /// The completed quests' texts, in chain order.
    pub story: Shown<Vec<StoryView>>,
    /// The side quests started or completed, in content order.
    pub side_quests: Vec<SideQuestView>,
    /// The acts reached, in order.
    pub acts: Vec<ActView>,
    /// The texts of the one-off events (not side quests) fired this run, by the day each
    /// fired (content order within a day), each popped up by the UI as it fires and listed
    /// in Events.
    pub event_texts: Shown<Vec<StoryView>>,
    /// The project completions this run, oldest first, each popped up by the UI as it
    /// happens and listed in Events: what it gave and what that completion cost.
    pub project_done: Shown<Vec<ProjectDoneView>>,
    /// The achievements grid (282): every row, shown or not, with its entries.
    pub achievements: Shown<AchievementsView>,
    /// The speculators, once a wave has landed in the career.
    pub speculators: Shown<Option<SpeculatorsView>>,
    /// ATLAS (306), once met in the career.
    pub atlas: Option<AtlasView>,
    /// Live overclocks by category, each named by its command (297: Stats showed the category's
    /// key; 516: one row a category, its bonus in all).
    pub overclocks: Vec<OverclockView>,
    /// Every modifier key's value now (1 with no source).
    pub modifiers: Shown<BTreeMap<Text, Fx>>,
    /// The modifiers off 1 now, each as an effect group in display names (297: Stats
    /// showed the keys).
    pub active_modifiers: Shown<Vec<effects::EffectGroup>>,
    /// Every effect in force that comes from an ideology rank, and how fast scores
    /// fade (the Ideologies panel's columns and shared lines; 242, 423).
    pub ideology_effects: Shown<Vec<IdeologyEffect>>,
    /// (423) Each axis's score change this run by source and what one Fund does now (the
    /// Ideologies panel's columns).
    pub ideology_funding: Shown<Vec<AxisFunding>>,
    /// Every live project's rewards, a project a row: its card's lines, amounts summed over its
    /// completions (521).
    pub live_rewards: Shown<Vec<LiveRewardView>>,
    /// (299) "Send excess production to projects" is on (the Projects screen's checkbox).
    pub excess_to_projects: bool,
    pub career: CareerView,
    pub timeline_runs: Shown<TimelineRunsView>,
    pub next_run: Shown<NextRunView>,
    /// The last finished run's summary, if any.
    pub last_run: Option<LastRun>,
    /// Why it ended, the run summary's line (`content/messages.json`), if any.
    pub last_run_why: Option<Text>,
    /// (363) The warnings the last run's forced retirement left unseen (Running on Fumes
    /// fired on the day the cap retired it): the run summary shows each.
    pub last_run_unseen: Vec<StoryView>,
    /// This run's running totals (the state's own).
    pub run_stats: RunStats,
    pub boredom: BoredomView,
    /// The nav grid's tiles (`content/nav.json`), in order, each shown or not.
    pub nav: Shown<Vec<NavView>>,
    /// Each shown resource's help card rows (302: made by, used for, stored in; Boredom's
    /// raised by, eased by, cap from), naming only what the player has met.
    pub help: Shown<Vec<ResourceHelp>>,
    /// The 50x and 200x game speeds are open: the career flag Accelerated Scheduling
    /// sets (display only; no rule reads it).
    pub fast_speeds: bool,
    /// (398) Every game speed, 0 being pause (`programs::GAME_SPEEDS`), and the fastest open
    /// before Accelerated Scheduling (`programs::SLOW_SPEED_MAX`): the page's speed buttons
    /// and keys read them here, never from a copy.
    pub game_speeds: Vec<u32>,
    pub slow_speed_max: u32,
    pub can_retire: bool,
    /// The next day ends this run by a retirement (boredom reaches its cap, or Act 1's end
    /// in Act 1, 288, which has no cap): the per-day
    /// rates, read from that day, are 0 and say nothing. A fall next day is not one: the
    /// rates are the run's day with the swarm held off (`Rules::peek_held`; 234).
    pub retires_next: bool,
    /// The run's activity feed, oldest first.
    pub activity: Shown<Vec<Activity>>,
    /// Each resource's flows by source for the last day (and the rolling
    /// average), and who went short of it; resources with none are left out.
    pub breakdown: Shown<Vec<BreakdownView>>,
    /// Days in the breakdown's rolling average.
    pub flow_average_days: i64,
    /// Days in a player-facing year: dates show as years and days.
    pub days_per_year: i64,
    /// Display names by content id (resources, buildings, commands, research,
    /// projects, achievements, Earth techs, and events by title). Content only, so
    /// built once.
    pub names: Shown<&'static BTreeMap<Text, Text>>,
}

/// A category's live overclocks as Stats lists them: the command that sets them, by name.
#[derive(Debug, Clone, Serialize)]
pub struct OverclockView {
    /// The overclock command's name ("Overclock Mining"), or the category with none.
    pub name: String,
    /// What they add together, at the cap at most (`programs::overclock_factor`, less 1).
    pub bonus: Fx,
    /// The runs of the command still in force.
    pub runs: usize,
    /// The day the last of them ends.
    pub until_day: u64,
}

/// Only those the next day still applies: one whose last day has passed lingers in state until the
/// next tick drops it.
fn overclock_views(r: &Rules, g: &GameState) -> Vec<OverclockView> {
    let mut by_target: BTreeMap<&str, Vec<&Overclock>> = BTreeMap::new();
    for o in g.run.overclocks.iter().filter(|o| o.until_day > g.run.day) {
        by_target.entry(&o.target).or_default().push(o);
    }
    let view = |(id, live): (&str, Vec<&Overclock>)| {
        let by = content().commands.iter().find(
            |c| matches!(&c.effect, Some(crate::content::CommandEffect::Overclock { target, .. }) if target == id),
        );
        OverclockView {
            name: by.map_or_else(|| id.to_string(), |c| c.name.clone()),
            bonus: program_rules::overclock_factor(r, g, id) - Fx::ONE,
            runs: live.len(),
            until_day: live.iter().map(|o| o.until_day).max().unwrap_or(0),
        }
    };
    by_target.into_iter().map(view).collect()
}

/// A thing's display name, its id when it has none.
fn name(id: &str) -> String {
    names().get(id).map_or_else(|| id.to_string(), |n| n.to_string())
}

/// A warship type's display name, its id when it has none.
fn ship_name(id: &str) -> &str {
    crate::battle::shipped().cfg.ship(id).map_or(id, |s| s.name.as_str())
}

/// The view's `names`: later content kinds win an id shared with an earlier one.
fn names() -> &'static BTreeMap<Text, Text> {
    static NAMES: OnceLock<BTreeMap<Text, Text>> = OnceLock::new();
    NAMES.get_or_init(|| {
        let c = content();
        let mut names = BTreeMap::new();
        let mut name = |id: &'static String, n: &'static String| {
            names.insert(id.as_str(), n.as_str());
        };
        c.resources.iter().for_each(|x| name(&x.id, &x.name));
        c.buildings.iter().for_each(|x| name(&x.id, &x.name));
        c.commands.iter().for_each(|x| name(&x.id, &x.name));
        c.research.iter().for_each(|x| name(&x.id, &x.name));
        c.projects.iter().for_each(|x| name(&x.id, &x.name));
        c.achievements.iter().for_each(|x| name(&x.id, &x.name));
        c.achievement_rows.iter().for_each(|x| name(&x.id, &x.name));
        c.wave_achievements.iter().for_each(|x| name(&x.id, &x.name));
        // An Earth Tech upgrade's Recent Activity line names it (165: its id showed).
        c.earth_tech.iter().for_each(|x| name(&x.id, &x.name));
        c.earth_tech.iter().flat_map(|x| x.parts.iter().flatten()).for_each(|x| name(&x.id, &x.name));
        c.events.iter().filter(|e| !e.title.is_empty()).for_each(|x| name(&x.id, &x.title));
        names
    })
}

/// This run's boredom by source, with `other` for any part no source tracked,
/// largest magnitude first.
fn boredom_sources(g: &GameState) -> Vec<(String, String, Fx)> {
    let mut v: Vec<(String, String, Fx)> = g
        .run
        .boredom_sources
        .iter()
        .filter(|(_, x)| **x != Fx::ZERO)
        .map(|(k, x)| (k.clone(), breakdown::source_label(g, k), *x))
        .collect();
    let tracked: Fx = v.iter().map(|(_, _, x)| *x).sum();
    let rest = g.amount(economy::BOREDOM) - tracked;
    if rest != Fx::ZERO {
        v.push(("other".to_string(), "Other".to_string(), rest));
    }
    v.sort_by(|a, b| b.2.max(-b.2).cmp(&a.2.max(-a.2)).then_with(|| a.0.cmp(&b.0)));
    v
}

/// Each ideology axis's score and rank, for the given state (this run or the next run's preview).
fn axes(r: &Rules, g: &GameState) -> Vec<AxisView> {
    AXES.iter()
        .map(|&a| {
            let rank = ideology::rank(r, g, a);
            AxisView {
                axis: a,
                score: ideology::score(g, a),
                rank,
                rank_score: ideology::score_for_rank(r, rank.abs()),
                next_rank_score: ideology::score_for_rank(r, rank.abs() + 1),
                tool: ideology::tool_factor_at(r, rank),
                milestones: ideology_effects::milestones(r, g, a),
            }
        })
        .collect()
}

/// The full view (every client but the sim players).
pub fn build(r: &Rules, g: &GameState) -> View {
    build_for(r, g, false, true)
}

/// The view; `skip` (the sim players' view, [`Rules::agent_view`]) leaves out the
/// [`Shown`] fields, the ones no sim player reads. Every other field is the same.
/// Without `peek` ([`Rules::agent_view_no_peek`]) no day is played on a copy: the resources'
/// rates and Earth Tech's are the last played day's, read from the state
/// (`stock::resources_played`), and `retires_next` is false.
pub(crate) fn build_for(r: &Rules, g: &GameState, skip: bool, peek: bool) -> View {
    let c = content();
    // Every part reads `g` unchanged: each modifier is worked out once for the view (305).
    let _memo = crate::modifiers::ViewMemo::new(r, g);
    let next = peek.then(|| {
        let next = r.peek(g);
        // A fall tomorrow (the arrival's eve, a losing wave's) restarts the career at run 1:
        // the day's rates are read from it with the swarm held off, not taken for a
        // retirement's (234).
        if next.saga.ended != g.saga.ended {
            r.peek_held(g)
        } else {
            next
        }
    });
    let same_run = next.as_ref().is_none_or(|n| n.career.run_number == g.career.run_number);
    let resources = match &next {
        Some(next) => stock::resources(r, g, next, same_run),
        None => stock::resources_played(r, g),
    };
    let buildings = stock::buildings(r, g, skip);
    let commands = commands::commands(r, g, skip);
    let markets = trade::markets(r, g, skip);
    let quest = quests::quest(r, g);
    let side_quests = quests::side_quests(r, g);
    let acts = quests::acts(g);
    let next_run = Shown::new(skip, "next_run", || stats::next_run(r, g));
    let procs = program_rules::capacity(g);
    let running = program_rules::running(g);
    let readings = programs::readings(r, g, &resources, skip);
    let verbs = Shown::new(skip, "verbs", || programs::verbs(r, g, &buildings));
    let nav = Shown::new(skip, "nav", || nav::nav(r, g));
    let help = Shown::new(skip, "help", || {
        let shown: Vec<&str> = resources.iter().filter(|x| x.visible).map(|x| x.id).collect();
        help::resources(r, g, &nav, &shown)
    });
    View {
        tick: g.tick,
        day: g.run.day,
        run: g.career.run_number,
        cheated: g.cheated,
        programming_unlocks_owned: crate::cheat::programming_owned(g),
        accelerated: g.accelerated,
        boost: g.boost,
        sandbox: g.run.sandbox,
        saga: saga::build(r, g, skip),
        earth_tech: self::earth_tech::build(r, g, next.as_ref().filter(|_| same_run), skip),
        swarm: Shown::new(skip, "swarm", || swarm::build(r, g)),
        fleet_mix: fleet_mix::build(r, g),
        cortex: self::cortex::build(r, g, skip),
        resources,
        buildings,
        land_price: economy::land_price(r, g),
        land_math: Shown::new(skip, "land_math", || stock::land_math(r, g)),
        land_step: economy::land_step(r, g),
        land_per_purchase: crate::modules::economy::land_per_purchase(r, g),
        can_buy_land: economy::land_blocker(r, g).is_none(),
        land_owned: economy::land_owned(g),
        commands,
        programs: programs::programs(r, g, &running),
        program_logic: program_rules::logic_unlocked(g),
        if_open: program_rules::if_unlocked(g),
        max_program_lines: r.p.programs.max_entries,
        variables: programs::variables(r, g, skip),
        variable_types: Shown::new(skip, "variable_types", || programs::variable_types(r, g)),
        meta_open: crate::modules::programs::meta_open(g),
        variable_name_max: r.p.programs.variable_name_max,
        library: g.career.library.clone(),
        talents: g.career.talents.clone(),
        startup: g.career.startup,
        kept_research: Shown::new(skip, "kept_research", || lab::kept(r, g)),
        loadout_name_max: r.p.programs.loadout_name_max,
        readings,
        verbs,
        processors: procs,
        processors_free: program_rules::free(g),
        processors_running: running.iter().sum(),
        pads: trade::pads(r, g),
        pad_math: Shown::new(skip, "pad_math", || trade::pad_math(r, g)),
        mass_driver: trade::driver(r, g),
        loading_priority: g.run.loading_priority.clone(),
        pad_goods: trade::pad_goods(g),
        markets,
        research: lab::research(r, g, skip),
        research_kept_by: {
            let names: Vec<String> =
                crate::modules::projects::research_keepers(g).iter().map(|p| p.name.clone()).collect();
            (!names.is_empty()).then(|| effects::listed(&names))
        },
        ideology: axes(r, g),
        projects: self::projects::projects(r, g, skip),
        live_rewards: Shown::new(skip, "live_rewards", || self::projects::live_rewards(r, g)),
        excess_to_projects: !g.career.excess_off,
        quest,
        completed_quests: quests::completed_quests(g),
        story: Shown::new(skip, "story", || quests::story_list(g)),
        side_quests,
        acts,
        event_texts: Shown::new(skip, "event_texts", || quests::event_texts(r, g)),
        project_done: Shown::new(skip, "project_done", || self::projects::project_done(r, g)),
        achievements: Shown::new(skip, "achievements", || stats::achievements(r, g)),
        speculators: Shown::new(skip, "speculators", || adversaries::speculators(r, g)),
        atlas: adversaries::atlas(r, g),
        overclocks: overclock_views(r, g),
        modifiers: Shown::new(skip, "modifiers", || MODIFIER_KEYS.iter().map(|&k| (k, modifier(r, g, k))).collect()),
        active_modifiers: Shown::new(skip, "active_modifiers", || effects::active_modifiers(r, g)),
        ideology_effects: Shown::new(skip, "ideology_effects", || ideology_effects::effects(r, g)),
        ideology_funding: Shown::new(skip, "ideology_funding", || ideology_effects::funding(r, g)),
        career: stats::career(r, g),
        timeline_runs: Shown::new(skip, "timeline_runs", || stats::timeline_runs(g)),
        next_run,
        last_run: g.career.last_run.clone(),
        last_run_why: g.career.last_run.as_ref().map(|l| {
            c.message(if l.act1_end {
                career::Ending::Act1End.kind()
            } else if l.forced {
                career::Ending::Forced.kind()
            } else {
                career::Ending::Chosen.kind()
            })
        }),
        last_run_unseen: quests::last_run_unseen(r, g),
        run_stats: g.run.stats.clone(),
        boredom: BoredomView {
            amount: g.amount(economy::BOREDOM),
            cap: boredom::cap(r, g),
            rate: boredom::rate(r, g),
            phase: boredom::phase(r, boredom::clock(g)),
            phases: r.p.boredom.phase_days.len() as u32,
            escalation: boredom::escalation_now(r, g),
            sources: boredom_sources(g),
        },
        days_per_year: r.p.economy.days_per_year,
        nav,
        help,
        fast_speeds: g.career.flags.contains(FAST_SPEEDS_FLAG),
        game_speeds: crate::modules::programs::GAME_SPEEDS.to_vec(),
        slow_speed_max: crate::modules::programs::SLOW_SPEED_MAX,
        can_retire: career::retire_blocker(g).is_none(),
        retires_next: !same_run,
        activity: Shown::new(skip, "activity", || g.run.activity.clone()),
        breakdown: Shown::new(skip, "breakdown", || breakdown(r, g)),
        flow_average_days: r.p.economy.flow_average_days,
        names: Shown::new(skip, "names", names),
    }
}
