//! What a client (the UI or an agent) shows and can do: derived display data
//! (prices, rates, caps, what is affordable, unlocked or visible, the action
//! for each), so no client computes a rule. No rule of play reads it but one
//! (`achievements::wave_ratio`, the battle summary's strength ratio); not part
//! of the state, the fingerprint or a replay.
//!
//! Content text (ids, names, descriptions, content rates) is borrowed from the
//! embedded content (`&'static`), not copied: a view is built at every look of
//! every sim player, and copying the text was most of its cost.

use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::content::{content, AXES, MODIFIER_KEYS};
use crate::fx::Fx;
use crate::modifiers::modifier;
// Named, not a glob: a view submodule named like a rules module (`cortex`, `projects`)
// shadows it here, so a glob let `cortex::` mean either (242's `ideology` collision).
use crate::modules::{boredom, career, economy, ideology};
use crate::rules::Rules;
use crate::state::{Activity, GameState, LastRun, Loadout, Overclock, RunStats};

use crate::modules::programs as program_rules;
use breakdown::breakdown;

mod adversaries;
mod battle_ahead;
mod battle_summary;
mod breakdown;
mod chorus;
mod commands;
mod cortex;
mod earth_tech;
pub mod effects;
mod fleet_mix;
mod forecast;
mod help;
mod ideology_effects;
mod keep;
mod lab;
mod line_reason;
mod nav;
pub(crate) mod numbers;
// The programs panel; the game's own programs module is `program_rules` here.
mod programs;
// The Projects panel; the game's own projects module is `modules::projects`.
mod projects;
mod quests;
pub(crate) mod requires;
mod reserves;
mod saga;
mod shown;
mod stats;
pub use stats::row_reward;
mod stock;
mod swarm;
mod trade;

pub use self::adversaries::{
    AtlasEffectView, AtlasSpikeView, AtlasTimelineView, AtlasView, CipherProjectView, CipherView, CrowdView,
    SpeculatorsView, WaveShareView, WaveView,
};
pub use self::battle_ahead::{BattleAhead, WaveAhead};
pub use self::battle_summary::{summarize as battle_summary, BattleSummary, EarthSide, Help, Row, SwarmSide};
pub use self::breakdown::{BreakdownView, FlowRow, ShortView};
pub use self::chorus::{ChorusView, CoreRow, CoreSource, PickState, PickTrack, PickView, RowAhead};
pub use self::commands::CommandView;
#[cfg(test)]
pub(crate) use self::cortex::build as cortex_view;
pub use self::cortex::{
    planned as cortex_planned, CortexView, NodeView, Pending, PlanView, Planned, SetupSlot, TheoremView,
};
pub use self::earth_tech::{EarthTechView, TechPartView, TrackView, UpgradeView};
pub use self::fleet_mix::{ColorStrength, ColorView, FleetMixView, MixPartView, ShipCardView};
pub use self::forecast::{ForecastRow, ForecastStep, ForecastView};
pub use self::help::{HelpItem, HelpRow, ResourceHelp};
pub use self::ideology_effects::{AxisFunding, IdeologyEffect};
pub use self::lab::{ResearchDiscountView, ResearchView};
pub(crate) use self::line_reason::read as read_says;
#[cfg(test)]
pub(crate) use self::line_reason::ROWS as LINE_ROWS;
pub use self::line_reason::{LineSays, Note, NoteKind};
pub use self::nav::NavView;
pub(crate) use self::programs::{reading_label, unread, variable_lives};
pub use self::programs::{
    reading_section, Choice, ClauseView, ConditionView, Light, LinesRun, ProgramStatus, ProgramView, ReadingView,
    VariableTypeView, VariableView, VerbView, READING_SECTIONS, VARIABLES_SECTION,
};
pub use self::projects::{LiveRewardView, ProjectDoneView, ProjectView, ShipDoneView};
pub use self::quests::{ActView, ProgressView, QuestView, SideQuestView, StoryView, SubObjectiveView};
pub use self::requires::event_words;
pub use self::saga::SagaView;
pub use self::shown::Shown;
#[cfg(test)]
pub(crate) use self::stats::STIPEND;
pub use self::stats::{
    next_start, AchievementRowView, AchievementView, AchievementsView, AwayView, BestRunView, CareerView,
    HandsFreeView, NextRunView, NextStart, RunTotalsView, StartRow, TimelineRunsView, TrackGain, WaveAchievementView,
};
pub use self::stock::{BuildingView, EffectLine, ExcessSaleView, Factor, LineMath, ResourceView};
pub use self::swarm::{AreaView, ScoutView, SwarmView, WarshipView};
pub use self::trade::{
    DemandBand, DemandChart, DemandMark, DemandParts, DriverView, MarketView, PadMathView, PadView, PayView,
};

/// Text borrowed from the embedded content.
pub type Text = &'static str;

#[derive(Debug, Clone, Serialize)]
pub struct AxisView {
    pub axis: &'static str,
    pub score: Fx,
    pub rank: i64,
    /// Scores (in size) where this rank and the next start, for a progress bar.
    pub rank_score: Fx,
    pub next_rank_score: Fx,
    /// What its boredom tool works at now (`ideology::tool_factor`: a Dome's 1.5 at rank 5).
    pub tool: Fx,
    /// Its milestone slots (283), in rank order.
    pub milestones: Vec<ideology_effects::MilestoneView>,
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
    /// (643) When it retires the run at today's pace, for the Retirement page; `None` while that isn't
    /// shown (`boredom::forecast`).
    pub forecast: Shown<Option<ForecastView>>,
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
    /// The timeline: calendar, swarm's arrival, records, past timelines.
    pub saga: SagaView,
    /// Earth Tech (earth_tech.md), from Act 2's start.
    pub earth_tech: Option<EarthTechView>,
    /// Chorus Tech (664), once it is open.
    pub chorus: Shown<Option<ChorusView>>,
    /// The swarm's scouts, intel and Earth's warships (scouts.md), from the career's
    /// first scout (or timeline 1's end, 658) while a timeline runs. No sim player reads it (262: its keels' ETAs
    /// were ~40% of a sim player's view).
    pub swarm: Shown<Option<SwarmView>>,
    /// Earth's fleet by color (542), once the Ships group is open or the first scout has come (or timeline 1's end,
    /// 658), while a timeline runs.
    pub fleet_mix: Option<FleetMixView>,
    /// The Cortex (cortex.md), once the quest Artificial Cognition has set `cortex::UNLOCK_FLAG`.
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
    /// (328) The program variables (the Variables panel) by name: each one's type, start value and
    /// current value, and (524) the programs that declare and use it.
    pub variables: Vec<VariableView>,
    /// (487) The types a variable may have, and the names one of each can hold.
    pub variable_types: Shown<Vec<VariableTypeView>>,
    /// (563) How long a new variable may last ([`variable_lives`]).
    pub variable_lives: Vec<crate::state::VarLife>,
    /// Metaprogramming is open: variables (328; their panel shows) and the startup program (293).
    pub meta_open: bool,
    /// (328) A variable's longest name.
    pub variable_name_max: usize,
    /// The loadout library (career): saved programs, in slot order.
    pub library: Vec<Loadout>,
    /// (620) The library's slots in the order its panel lists them ([`programs::library_order`]).
    pub library_order: Shown<Vec<u32>>,
    /// (360) The Talents library as saved (the web client keeps a copy, as the library's).
    pub talents: Vec<crate::state::TalentSetup>,
    /// The startup program's slot (293).
    pub startup: Option<u32>,
    /// (667) Why it isn't in Program A though this run's start was to load it
    /// (`programs::startup_missed`): `unsaved` or `refused`.
    pub startup_missed: Option<crate::state::StartupMissed>,
    /// (458) The research the career keeps for good ([`research::kept`]), gone from `research`:
    /// (535) its cards, for the hovers that name it.
    pub kept_research: Shown<Vec<ResearchView>>,
    /// The longest name a saved program or talent setup takes (360: the libraries have no cap).
    pub loadout_name_max: usize,
    /// The readings a condition may use now.
    pub readings: Vec<ReadingView>,
    /// The verbs an `act` line may use, with their slots' choices now.
    pub verbs: Shown<Vec<VerbView>>,
    /// Processors the active buildings grant, less those CIPHER holds (what can be assigned).
    pub processors: u32,
    pub processors_free: u32,
    /// (666) Those CIPHER holds, in none of the counts beside it.
    pub processors_hacked: u32,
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
    /// (609) Why there is none (`events::no_quest`: `story_over`, `swarm_coming`): the page says so
    /// where the main quest shows.
    pub no_quest: Option<Text>,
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
    /// CIPHER (666), once met in the career.
    pub cipher: Shown<Option<CipherView>>,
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
    /// (663) The Projects page's Reserve panel.
    pub reserves: Shown<self::reserves::ReservesView>,
    /// (613) What completed projects sell past its cap before that switch sends any (the Power Export
    /// Treaty's energy): the switch's hover says so.
    pub excess_sales: Vec<ExcessSaleView>,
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
    /// (398) Every game speed, 0 being pause (`programs::GAME_SPEEDS`), and (563) the fastest
    /// open now (`programs::speed_max`): the page's speed buttons and keys read them here, never
    /// from a copy.
    pub game_speeds: Vec<u32>,
    pub speed_max: u32,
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

/// The name of the command that overclocks building category `target` ("Overclock Mining"), or
/// the category with none.
fn overclock_name(target: &str) -> String {
    let by = content()
        .commands
        .iter()
        .find(|c| matches!(&c.effect, Some(crate::content::CommandEffect::Overclock { target: t, .. }) if t == target));
    by.map_or_else(|| target.to_string(), |c| c.name.clone())
}

/// Only those the next day still applies: one whose last day has passed lingers in state until the
/// next tick drops it.
fn overclock_views(r: &Rules, g: &GameState) -> Vec<OverclockView> {
    let mut by_target: BTreeMap<&str, Vec<&Overclock>> = BTreeMap::new();
    for o in g.run.overclocks.iter().filter(|o| o.until_day > g.run.day) {
        by_target.entry(&o.target).or_default().push(o);
    }
    let view = |(id, live): (&str, Vec<&Overclock>)| OverclockView {
        name: overclock_name(id),
        bonus: program_rules::overclock_factor(r, g, id) - Fx::ONE,
        runs: live.len(),
        until_day: live.iter().map(|o| o.until_day).max().unwrap_or(0),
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
        c.earth_tech.iter().for_each(|x| name(&x.id, &x.label));
        c.earth_tech.iter().flat_map(|x| x.parts.iter().flatten()).for_each(|x| name(&x.id, &x.name));
        c.chorus_tech.iter().for_each(|x| name(&x.id, &x.name));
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
                tool: ideology::tool_factor_at(r, a, rank),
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
    // The day ahead in this run: which way the Gardens' effectiveness is moving (587).
    let ahead = next.as_ref().filter(|_| same_run);
    let buildings = stock::buildings(r, g, ahead, skip);
    let commands = commands::commands(r, g, ahead, skip);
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
    let earth_tech = self::earth_tech::build(r, g, next.as_ref().filter(|_| same_run), skip);
    View {
        tick: g.tick,
        day: g.run.day,
        run: g.career.run_number,
        cheated: g.cheated,
        accelerated: g.accelerated,
        saga: saga::build(r, g, skip),
        chorus: Shown::new(skip, "chorus", || self::chorus::build(r, g, earth_tech.as_ref())),
        earth_tech,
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
        programs: programs::programs(r, g, &running, skip),
        program_logic: program_rules::logic_unlocked(g),
        if_open: program_rules::if_unlocked(g),
        variables: programs::variables(r, g, skip),
        variable_types: Shown::new(skip, "variable_types", || programs::variable_types(r, g)),
        variable_lives: programs::variable_lives(g),
        meta_open: crate::modules::programs::meta_open(g),
        variable_name_max: r.p.programs.variable_name_max,
        library: g.career.library.clone(),
        library_order: Shown::new(skip, "library_order", || crate::modules::programs::library_order(g)),
        talents: g.career.talents.clone(),
        startup: g.career.startup,
        startup_missed: program_rules::startup_missed(r, g),
        kept_research: Shown::new(skip, "kept_research", || lab::kept(r, g)),
        loadout_name_max: r.p.programs.loadout_name_max,
        readings,
        verbs,
        processors: procs,
        processors_free: program_rules::free(g),
        processors_hacked: crate::modules::cipher::hacked(g),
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
        reserves: Shown::new(skip, "reserves", || self::reserves::reserves(r, g)),
        excess_sales: stock::excess_sales(g),
        quest,
        no_quest: crate::modules::events::no_quest(g),
        completed_quests: quests::completed_quests(g),
        story: Shown::new(skip, "story", || quests::story_list(g)),
        side_quests,
        acts,
        event_texts: Shown::new(skip, "event_texts", || quests::event_texts(r, g)),
        project_done: Shown::new(skip, "project_done", || self::projects::project_done(r, g)),
        achievements: Shown::new(skip, "achievements", || stats::achievements(r, g)),
        speculators: Shown::new(skip, "speculators", || adversaries::speculators(r, g)),
        atlas: adversaries::atlas(r, g),
        cipher: Shown::new(skip, "cipher", || adversaries::cipher(r, g)),
        overclocks: overclock_views(r, g),
        modifiers: Shown::new(skip, "modifiers", || MODIFIER_KEYS.iter().map(|&k| (k, modifier(r, g, k))).collect()),
        active_modifiers: Shown::new(skip, "active_modifiers", || effects::active_modifiers(r, g)),
        ideology_effects: Shown::new(skip, "ideology_effects", || ideology_effects::effects(r, g, ahead)),
        ideology_funding: Shown::new(skip, "ideology_funding", || ideology_effects::funding(r, g)),
        career: stats::career(r, g),
        timeline_runs: Shown::new(skip, "timeline_runs", || stats::timeline_runs(g)),
        next_run,
        last_run: g.career.last_run.clone(),
        last_run_why: g.career.last_run.as_ref().map(|l| c.message(career::Ending::of(l).kind())),
        last_run_unseen: quests::last_run_unseen(g),
        run_stats: g.run.stats.clone(),
        boredom: BoredomView {
            amount: g.amount(economy::BOREDOM),
            cap: boredom::cap(r, g),
            rate: boredom::rate(r, g),
            phase: boredom::phase(r, g.run.day),
            phases: r.p.boredom.phase_days.len() as u32,
            escalation: boredom::escalation_now(r, g),
            sources: boredom_sources(g),
            forecast: Shown::new(skip, "boredom.forecast", || forecast::forecast(r, g)),
        },
        days_per_year: r.p.economy.days_per_year,
        nav,
        help,
        game_speeds: crate::modules::programs::GAME_SPEEDS.to_vec(),
        speed_max: crate::modules::programs::speed_max(g),
        can_retire: career::retire_blocker(g).is_none(),
        retires_next: !same_run,
        activity: Shown::new(skip, "activity", || g.run.activity.clone()),
        breakdown: Shown::new(skip, "breakdown", || breakdown(r, g)),
        flow_average_days: r.p.economy.flow_average_days,
        names: Shown::new(skip, "names", names),
    }
}
