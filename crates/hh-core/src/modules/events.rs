//! **events**: the quest chain ("Breadcrumbs"), side quests and one-off events, their
//! triggers, conditions and unlock effects (docs/rules/events.md).

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{content, Condition, Event, Trigger, Unlock};
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::GameState;

/// The flow source of what a quest or event gives or takes.
pub const SOURCE: &str = "event";

pub static DEF: ModuleDef = ModuleDef {
    id: "events",
    variants: &[VariantDef {
        name: "arc1",
        params: &[param(
            "activity_kept",
            K::Int,
            Some(("1", "100000")),
            "lines of the run's activity feed kept (newest; display only)",
        )],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub activity_kept: usize,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        Ok(Params { activity_kept: mc.int("activity_kept") as usize })
    }
}

/// The trigger has happened (a quest ignores a `game_start` run filter: the
/// chain picks up wherever the career left it).
fn triggered(g: &GameState, e: &Event) -> bool {
    match &e.trigger {
        Trigger::GameStart { run_number } => e.is_chain() || run_number.is_none_or(|n| n == g.career.run_number),
        Trigger::QuestComplete { quest } => g.career.completed_quests.contains(quest),
        Trigger::BoredomPhase { phase } => g.run.boredom_phase >= *phase,
        Trigger::Flag { flag, beside } => g.career.flags.contains(flag) && quest_open_or_done(g, beside),
        // A timeline ended, a fall or a won arrival: a timeline 1 won outright moves the
        // chain on too (258's diff review).
        Trigger::Fell { after } => g.career.completed_quests.contains(after) && !g.saga.history.is_empty(),
    }
}

/// Earth's falls this career: timelines ended `fell`.
pub fn falls(g: &GameState) -> usize {
    g.saga.history.iter().filter(|h| h.outcome == "fell").count()
}

/// The active quest: the first quest in file order not yet completed whose
/// trigger has happened. None while the next one's `fell` trigger waits for a timeline to
/// end (Busy Skies in timeline 1).
pub fn active_quest(g: &GameState) -> Option<&'static Event> {
    content().chain().find(|e| !g.career.completed_quests.contains(&e.id) && triggered(g, e))
}

/// Why no chain quest is active (609): `story_over`, the chain's last quest (Silence the Resonator)
/// is done and none will come; `swarm_coming`, on the calendar before the arrival, none is open yet
/// (The Base Runs Itself done, Busy Skies waiting for a fall: 602). `None` while one is active, and in
/// any other gap.
pub fn no_quest(g: &GameState) -> Option<&'static str> {
    if active_quest(g).is_some() {
        return None;
    }
    let last = content().chain().next_back();
    if last.is_some_and(|e| g.career.completed_quests.contains(&e.id)) {
        return Some("story_over");
    }
    g.saga.timeline.as_ref().is_some_and(|t| t.day < t.arrival).then_some("swarm_coming")
}

/// Every chain quest before the last one a scenario starts with completed counts as completed.
/// Called at a scenario's start.
pub fn fill_chain(g: &mut GameState) {
    let chain: Vec<&'static Event> = content().chain().collect();
    if let Some(last) = chain.iter().rposition(|e| g.career.completed_quests.contains(&e.id)) {
        for e in &chain[..last] {
            g.career.completed_quests.insert(e.id.clone());
        }
    }
}

/// A side quest has started: its trigger has happened (it may be completed too), or the career
/// completed it before its trigger moved later (489: 2.b's, from timeline 1 to timeline 2).
pub fn side_started(g: &GameState, e: &Event) -> bool {
    e.is_side() && (triggered(g, e) || g.career.completed_quests.contains(&e.id))
}

/// (629, 633) `q` is about to complete or be skipped: recorded as never opened if its turn never came,
/// that is, its trigger doesn't hold (once held, a quest's trigger holds for good). One whose turn comes
/// and goes the same day opened.
fn note_unopened(g: &mut GameState, q: &Event) {
    if !triggered(g, q) {
        g.career.unopened_quests.insert(q.id.clone());
    }
}

/// The quest is active now or completed (in any run).
pub fn quest_open_or_done(g: &GameState, quest: &str) -> bool {
    g.career.completed_quests.contains(quest) || active_quest(g).is_some_and(|e| e.id == quest)
}

/// The player has retired since Act 2 began, in any timeline.
fn retired_in_act2(g: &GameState) -> bool {
    super::career::flag_set(g, super::career::ACT2_RETIRED_FLAG)
}

/// (635, Matt) The Retirement card comes too late to tell: the player has retired already, so it is listed in
/// Events with no popup.
pub fn told_late(g: &GameState, e: &Event) -> bool {
    matches!(e.condition, Condition::RetirementNear { .. }) && retired_in_act2(g)
}

/// Whether a condition holds now. `all_of` reads the latched sub-objectives
/// (see [`latch`]).
pub fn holds(r: &Rules, g: &GameState, quest: &str, c: &Condition) -> bool {
    match c {
        Condition::BuildingOwned { building, count } => g.owned(building) >= *count,
        Condition::ShipmentCompleted { count } => g.run.stats.shipments >= *count,
        Condition::ResearchCompleted { research } => g.run.research.contains(research),
        Condition::Immediate => true,
        Condition::AllOf { sub_objectives } => {
            sub_objectives.iter().all(|s| g.career.completed_sub_objectives.contains(&sub_key(quest, &s.id)))
        }
        Condition::IdeologyRankAny { rank } => {
            crate::content::AXES.iter().any(|a| super::ideology::rank(r, g, a) >= *rank)
        }
        // 288: never in Act 1, which has no timeline to hold a best: the rank-5 projects
        // open together from Act 2's first run.
        Condition::IdeologyRank { axis, rank } => {
            !super::career::act1(g)
                && best_rank(g, axis) >= *rank
                && super::ideology::rank(r, g, axis) >= rank_to_fund(r, *rank)
        }
        Condition::ProjectEnabled { project } => g.run.enabled_projects.contains(project),
        Condition::QuestActive { quest } => quest_open_or_done(g, quest),
        Condition::FlagSet { flag } => super::career::flag_set(g, flag),
        Condition::Retirements { count } => g.career.retirements >= *count,
        Condition::AdversaryPresent { adversary } => super::adversaries::present(g, adversary),
        Condition::AdversaryHere { adversary, after } => {
            super::adversaries::here(g, adversary) && after.as_deref().is_none_or(|p| super::projects::completed(g, p))
        }
        Condition::BoredomNearCap => super::boredom::near_cap(r, g),
        Condition::RetirementNear { boredom_share } => {
            super::boredom::reached(r, g, *boredom_share) || retired_in_act2(g)
        }
        Condition::LaunchDemand { at_least } => g.run.stats.best_demand >= *at_least,
        Condition::TradeCredits { amount } => g.run.stats.trade_credits >= *amount,
        Condition::LaunchCargo { resource, amount } => best_cargo(g, resource) >= *amount,
        Condition::LaunchFull { resource } => best_cargo(g, resource) >= super::shipments::pad_capacity(r, g),
        Condition::ResearchCount { count } => g.run.research.len() >= *count as usize,
        Condition::IdeologyRankEach { rank } => each_axis_best(g) >= *rank,
        Condition::IdeologyRanksNow { rank } => lowest_rank(r, g) >= *rank,
        Condition::LandOwned { amount } => super::economy::land_owned(g) >= *amount,
        Condition::ResourceHeld { resource, amount } => g.amount(resource) >= *amount,
        Condition::EarthTech { tech } => super::earth_tech::held(g, tech),
        Condition::CalendarYear { year } => super::timeline::year(r, g).is_some_and(|y| y >= *year),
        Condition::SceneCome { scene } => super::timeline::scene_come(r, g, scene),
        Condition::BattleWon => g.saga.history.iter().any(|h| h.outcome == "won"),
        Condition::FleetShare { share } => {
            super::scouts::fleet_strength(r, g) >= super::scouts::wave_strength(r, g, 1) * *share
        }
        Condition::WaveWon { wave } => super::arrival::beaten(g, *wave),
        Condition::ProjectCompleted { project } => super::projects::completed(g, project),
        Condition::EarthBuilds { ship } => {
            g.saga.timeline.is_some() && super::earth_tech::open_ships(g).iter().any(|s| s == ship)
        }
        Condition::QuestLaunches { count } => g.saga.timeline.as_ref().is_some_and(|t| t.quest_launches >= *count),
        Condition::TalentsSpent { count } => super::cortex::spent(&g.career.cortex) >= *count,
        Condition::ShipBuilt => super::projects::ships_built(g) > 0,
        Condition::ShipsOpen => super::projects::ships_open(r, g),
        Condition::ProgramsSameDay { count, data_centers: centers } => {
            programs_today(g) >= *count && data_centers(g) >= u64::from(*centers)
        }
        Condition::HandsFreeRun { parts } => {
            run_standing(g, quest) == RunStanding::Counts && parts.iter().all(|s| holds(r, g, quest, &s.condition))
        }
        Condition::BoredomRelieved { amount } => g.run.stats.boredom_relief >= *amount,
        Condition::CreditsMade { amount } => g.run.stats.credits_earned >= *amount,
        Condition::BuildingsTotal { count } => buildings_total(g) >= u64::from(*count),
        Condition::FullPads { count } => full_pads(g) >= u64::from(*count),
        Condition::ResearchDone { count } => g.run.stats.research_completed >= *count,
    }
}

/// (564) What a run that doesn't count for `quest` needs, beyond its own reason: nothing where it
/// began before the quest opened (595), Matt's sentence standing alone; (573) on its first day the step
/// that lets it count (`programs::first_day_step`); once it can't, what stands before the next run,
/// no startup program (`startup`) or edits in Program A it won't load over (`save`).
pub fn run_needs(r: &Rules, g: &GameState, quest: &str) -> Option<&'static str> {
    use RunStanding as S;
    let standing = run_standing(g, quest);
    if matches!(standing, S::Counts | S::BeforeQuest | S::Locked) {
        None
    } else if standing == S::NotYet {
        Some(super::programs::first_day_step(r, g))
    } else if g.career.startup.is_none() && standing != S::NoStartup {
        Some("startup")
    } else {
        super::programs::startup_blocked(r, g).then_some("save")
    }
}

/// (564) The programs that each ran, today, a line that takes its program's day: a free line
/// (a note, a locked line, an `else`) never enters the tally, a line that fails does.
fn programs_today(g: &GameState) -> u32 {
    g.run.today.steps.values().filter(|t| t.taken > 0).count() as u32
}

/// (630) The Data Centers owned now: the buildings that grant processors, Cryo ones too.
fn data_centers(g: &GameState) -> u64 {
    let gives = |b: &crate::content::Building| {
        b.effects.iter().any(
            |e| matches!(e, crate::content::BuildingEffect::Grant { resource, .. } if resource == super::economy::PROCESSORS),
        )
    };
    content().buildings.iter().filter(|b| gives(b)).map(|b| u64::from(g.owned(&b.id))).sum()
}

/// Every building owned now, granted ones included (in u64: a scenario's counts may sit near
/// `u32::MAX`).
pub(super) fn buildings_total(g: &GameState) -> u64 {
    g.run.buildings.values().map(|h| u64::from(h.owned)).sum()
}

/// Pads launched full this run, every good's.
fn full_pads(g: &GameState) -> u64 {
    g.run.stats.full_pads.values().map(|&n| u64::from(n)).sum()
}

/// (564) Whether this run counts for a `hands_free_run` quest and, when it can't, why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunStanding {
    Counts,
    /// (595) The run began before the quest opened, whatever it has done.
    BeforeQuest,
    /// Metaprogramming, which opens the startup program, isn't owned.
    Locked,
    /// On the run's first day, with Program A not holding the saved startup program: it still can.
    NotYet,
    /// No saved program is marked as the startup program.
    NoStartup,
    /// The run didn't begin on the startup program.
    NotLoaded,
    /// What the player did by hand after the run's first day.
    ByHand(crate::state::HandStep),
}

/// The run's [`RunStanding`] for `quest`: it counts while it began with the quest already open
/// (595, `Run::quest_at_start`) and on the startup program (`Run::startup_loaded`), and is still
/// hands-free (`achievements::run_hands_free`).
pub fn run_standing(g: &GameState, quest: &str) -> RunStanding {
    if g.run.quest_at_start.as_deref() != Some(quest) {
        RunStanding::BeforeQuest
    } else if g.run.startup_loaded {
        g.run.hand.map_or(RunStanding::Counts, RunStanding::ByHand)
    } else if !super::programs::meta_open(g) {
        RunStanding::Locked
    } else if g.run.day == 0 {
        RunStanding::NotYet
    } else if g.career.startup.is_none() {
        RunStanding::NoStartup
    } else {
        RunStanding::NotLoaded
    }
}

/// (595) As a run starts: the `hands_free_run` quest open then, the only one the run can count for.
pub(super) fn run_start(g: &mut GameState) {
    g.run.quest_at_start =
        active_quest(g).filter(|q| matches!(q.condition, Condition::HandsFreeRun { .. })).map(|q| q.id.clone());
}

/// How far along a countable condition is: `(now, target)` (display only;
/// `None` for one with nothing to count).
pub fn progress(r: &Rules, g: &GameState, c: &Condition) -> Option<(Fx, Fx)> {
    let n = |v: u64| Fx::from_int(i64::try_from(v).unwrap_or(i64::MAX));
    match c {
        Condition::BuildingOwned { building, count } => Some((n(g.owned(building).into()), n((*count).into()))),
        Condition::ShipmentCompleted { count } => Some((n(g.run.stats.shipments.into()), n((*count).into()))),
        Condition::IdeologyRankAny { rank } => {
            let best = crate::content::AXES.iter().map(|a| super::ideology::rank(r, g, a)).max().unwrap_or(0);
            Some((Fx::from_int(best), Fx::from_int(*rank)))
        }
        // The career's best rank on the axis: opening it (the funding rank is the card's text).
        Condition::IdeologyRank { axis, rank } => Some((Fx::from_int(best_rank(g, axis)), Fx::from_int(*rank))),
        Condition::Retirements { count } => Some((n(g.career.retirements.into()), n((*count).into()))),
        Condition::AdversaryPresent { adversary } => {
            Some((Fx::from_int(i64::from(super::adversaries::present(g, adversary))), Fx::ONE))
        }
        // Whole percents, down, so the bar never reads met before the condition holds.
        Condition::LaunchDemand { at_least } => {
            Some((g.run.stats.best_demand.mul_int(100).floor_whole(), at_least.mul_int(100)))
        }
        Condition::TradeCredits { amount } => Some((g.run.stats.trade_credits, *amount)),
        Condition::ResearchCount { count } => Some((n(g.run.research.len() as u64), n((*count).into()))),
        Condition::IdeologyRankEach { rank } => Some((Fx::from_int(each_axis_best(g)), Fx::from_int(*rank))),
        Condition::IdeologyRanksNow { rank } => Some((Fx::from_int(lowest_rank(r, g)), Fx::from_int(*rank))),
        Condition::LandOwned { amount } => Some((super::economy::land_owned(g), *amount)),
        Condition::ResourceHeld { resource, amount } => Some((g.amount(resource), *amount)),
        Condition::LaunchCargo { resource, amount } => Some((best_cargo(g, resource), *amount)),
        Condition::LaunchFull { resource } => Some((best_cargo(g, resource), super::shipments::pad_capacity(r, g))),
        Condition::CalendarYear { year } => super::timeline::year(r, g).map(|y| (Fx::from_int(y), Fx::from_int(*year))),
        // Whole numbers (281: the estimates are unrounded), each to the nearest as Space shows it (570),
        // the fleet held under the target so the bar never reads full before the condition holds.
        Condition::FleetShare { share } => {
            let target = super::scouts::wave_strength(r, g, 1) * *share;
            let fleet = super::scouts::fleet_strength(r, g);
            let shown = target.round_whole();
            Some((
                if fleet >= target { fleet.round_whole().max(shown) } else { fleet.round_whole().min(shown - Fx::ONE) },
                shown,
            ))
        }
        // Whole launches, down (a launch weighted by a part-full pad counts its share).
        Condition::QuestLaunches { count } => {
            let l = g.saga.timeline.as_ref().map_or(Fx::ZERO, |t| t.quest_launches);
            Some((l.floor_whole(), *count))
        }
        Condition::TalentsSpent { count } => {
            Some((n(super::cortex::spent(&g.career.cortex).into()), n((*count).into())))
        }
        // The programs, held under the target so the bar never reads full before the condition holds.
        Condition::ProgramsSameDay { count, .. } => {
            let most = if holds(r, g, "", c) { u32::MAX } else { count.saturating_sub(1) };
            Some((n(programs_today(g).min(most).into()), n((*count).into())))
        }
        Condition::BoredomRelieved { amount } => Some((g.run.stats.boredom_relief, *amount)),
        Condition::CreditsMade { amount } => Some((g.run.stats.credits_earned, *amount)),
        Condition::BuildingsTotal { count } => Some((n(buildings_total(g)), n((*count).into()))),
        Condition::FullPads { count } => Some((n(full_pads(g)), n((*count).into()))),
        Condition::ResearchDone { count } => Some((n(g.run.stats.research_completed.into()), n((*count).into()))),
        _ => None,
    }
}

/// A condition's type name, as in the content's `type`.
pub fn kind(c: &Condition) -> &'static str {
    match c {
        Condition::BuildingOwned { .. } => "building_owned",
        Condition::ShipmentCompleted { .. } => "shipment_completed",
        Condition::ResearchCompleted { .. } => "research_completed",
        Condition::Immediate => "immediate",
        Condition::AllOf { .. } => "all_of",
        Condition::IdeologyRankAny { .. } => "ideology_rank_any",
        Condition::IdeologyRank { .. } => "ideology_rank",
        Condition::ProjectEnabled { .. } => "project_enabled",
        Condition::QuestActive { .. } => "quest_active",
        Condition::FlagSet { .. } => "flag_set",
        Condition::Retirements { .. } => "retirements",
        Condition::AdversaryPresent { .. } => "adversary_present",
        Condition::AdversaryHere { .. } => "adversary_here",
        Condition::BoredomNearCap => "boredom_near_cap",
        Condition::RetirementNear { .. } => "retirement_near",
        Condition::LaunchDemand { .. } => "launch_demand",
        Condition::TradeCredits { .. } => "trade_credits",
        Condition::LaunchCargo { .. } => "launch_cargo",
        Condition::LaunchFull { .. } => "launch_full",
        Condition::ResearchCount { .. } => "research_count",
        Condition::IdeologyRankEach { .. } => "ideology_rank_each",
        Condition::IdeologyRanksNow { .. } => "ideology_ranks_now",
        Condition::LandOwned { .. } => "land_owned",
        Condition::ResourceHeld { .. } => "resource_held",
        Condition::EarthTech { .. } => "earth_tech",
        Condition::CalendarYear { .. } => "calendar_year",
        Condition::SceneCome { .. } => "scene_come",
        Condition::BattleWon => "battle_won",
        Condition::FleetShare { .. } => "fleet_share",
        Condition::WaveWon { .. } => "wave_won",
        Condition::ProjectCompleted { .. } => "project_completed",
        Condition::EarthBuilds { .. } => "earth_builds",
        Condition::QuestLaunches { .. } => "quest_launches",
        Condition::TalentsSpent { .. } => "talents_spent",
        Condition::ShipBuilt => "ship_built",
        Condition::ShipsOpen => "ships_open",
        Condition::ProgramsSameDay { .. } => "programs_same_day",
        Condition::HandsFreeRun { .. } => "hands_free_run",
        Condition::BoredomRelieved { .. } => "boredom_relieved",
        Condition::CreditsMade { .. } => "credits_made",
        Condition::BuildingsTotal { .. } => "buildings_total",
        Condition::FullPads { .. } => "full_pads",
        Condition::ResearchDone { .. } => "research_done",
    }
}

/// The most of `good` one launch carried this run.
fn best_cargo(g: &GameState, good: &str) -> Fx {
    g.run.stats.best_cargo.get(good).copied().unwrap_or(Fx::ZERO)
}

/// The rank an `ideology_rank` condition's project needs now, once opened at `rank` in the
/// timeline: `rank / rank_fund_divisor` rounded down (Matt, 246: half).
pub fn rank_to_fund(r: &Rules, rank: i64) -> i64 {
    rank.div_euclid(r.p.projects.rank_fund_divisor)
}

/// The career's best rank on `axis`.
fn best_rank(g: &GameState, axis: &str) -> i64 {
    g.career.max_ideology_ranks.get(axis).copied().unwrap_or(0)
}

/// A one-off event already fired this run, or (`once`) ever in the career.
fn one_off_done(g: &GameState, e: &Event) -> bool {
    g.run.events.contains_key(&e.id) || (e.once && g.career.seen_events.contains(&e.id))
}

/// An event's grant of `amount` of `resource` (its flow tracked as the event's).
fn grant(g: &mut GameState, resource: &str, amount: Fx) {
    g.add(resource, amount);
    g.track(SOURCE, resource, amount, Fx::ZERO);
}

/// The lowest of the career's best ranks over the axes.
fn each_axis_best(g: &GameState) -> i64 {
    crate::content::AXES.iter().map(|a| best_rank(g, a)).min().unwrap_or(0)
}

/// The lowest of the run's ranks now over the axes.
fn lowest_rank(r: &Rules, g: &GameState) -> i64 {
    crate::content::AXES.iter().map(|a| super::ideology::rank(r, g, a)).min().unwrap_or(0)
}

pub fn sub_key(quest: &str, sub: &str) -> String {
    format!("{quest}:{sub}")
}

/// Latches each `all_of` sub-objective of the active quest that holds now.
fn latch(r: &Rules, g: &mut GameState, quest: &Event) {
    if let Condition::AllOf { sub_objectives } = &quest.condition {
        for s in sub_objectives {
            if holds(r, g, &quest.id, &s.condition) {
                g.career.completed_sub_objectives.insert(sub_key(&quest.id, &s.id));
            }
        }
    }
}

/// Applies an event's unlock effects to this run (and flags to the career).
pub fn apply_unlocks(g: &mut GameState, e: &Event) {
    for u in &e.unlocks {
        match u {
            Unlock::EnableNavPanel { panel } => {
                g.run.enabled_panels.insert(panel.clone());
            }
            Unlock::EnableProject { project } => {
                g.run.enabled_projects.insert(project.clone());
            }
            Unlock::SetFlag { flag } => {
                g.career.flags.insert(flag.clone());
            }
            Unlock::Grant { resource, amount } => {
                grant(g, resource, *amount);
            }
            Unlock::KeepResearch { research } => super::projects::grant_research(g, research),
            // Read live while the quest is completed (modifiers.rs; `talent_points`; `boredom_cap_add`).
            Unlock::Modifier { .. } | Unlock::TalentPoints { .. } | Unlock::BoredomCap { .. } => {}
            // A run's start's alone ([`reapply`]).
            Unlock::StartWith { .. } | Unlock::FirstFullLaunch { .. } => {}
            // An `on_complete`'s, once ([`complete`]).
            Unlock::RelieveBoredom { .. } => {}
        }
    }
}

/// Marks `e` fired this run and seen in the career, and applies its unlocks (a
/// scenario's starting events too).
pub(crate) fn fire(g: &mut GameState, e: &Event) {
    g.run.events.insert(e.id.clone(), g.run.day);
    g.career.seen_events.insert(e.id.clone());
    apply_unlocks(g, e);
}

/// A quest completing in play: it fires, and its `on_complete` grants are paid (once: a
/// quest completes once a career, and a new run re-applies only `unlocks`). A scenario's
/// starting quests only fire: its resources are as its file gives them, plus any `grant`
/// in a starting event's `unlocks` (qfull_cluster's science), as at a new run's start.
fn complete(g: &mut GameState, q: &Event) {
    complete_quietly(g, q);
    g.note("quest", &q.id);
}

/// A quest's completion without its note ([`complete`]'s, and a skipped quest's whole:
/// `skip_to`): it fires and its `on_complete` is applied.
fn complete_quietly(g: &mut GameState, q: &Event) {
    g.career.completed_quests.insert(q.id.clone());
    fire(g, q);
    for u in &q.on_complete {
        match u {
            Unlock::Grant { resource, amount } => grant(g, resource, *amount),
            // A quest's one-time relief (548, The Lunar Frontier's).
            Unlock::RelieveBoredom { amount } => {
                g.relieve_boredom(SOURCE, *amount);
            }
            _ => {}
        }
    }
}

/// The talent points completed quests' `talent_points` unlocks give (299: Know Thyself), for
/// good: a completed quest stays completed through every fall.
pub fn talent_points(g: &GameState) -> u32 {
    // The quests that give points, and how many, found once (305: the Cortex asks daily).
    static GIVE: std::sync::OnceLock<Vec<(&'static str, u32)>> = std::sync::OnceLock::new();
    let give = GIVE.get_or_init(|| {
        content()
            .events
            .iter()
            .map(|e| {
                let n = e.unlocks.iter().map(|u| if let Unlock::TalentPoints { count } = u { *count } else { 0 }).sum();
                (e.id.as_str(), n)
            })
            .filter(|&(_, n)| n > 0)
            .collect()
    });
    give.iter().filter(|(id, _)| g.career.completed_quests.contains(*id)).map(|&(_, n)| n).sum()
}

/// What completed quests' `boredom_cap` unlocks add to the boredom cap (564: Electric Sheep), for
/// good, as [`talent_points`].
pub fn boredom_cap_add(g: &GameState) -> Fx {
    // Found once: the cap is asked several times a day.
    static GIVE: std::sync::OnceLock<Vec<(&'static str, Fx)>> = std::sync::OnceLock::new();
    let give = GIVE.get_or_init(|| {
        let of = |e: &'static Event| {
            e.unlocks.iter().filter_map(move |u| match u {
                Unlock::BoredomCap { amount } => Some((e.id.as_str(), *amount)),
                _ => None,
            })
        };
        content().events.iter().flat_map(of).collect()
    });
    let held = give.iter().filter(|(id, _)| g.career.completed_quests.contains(*id));
    held.fold(Fx::ZERO, |sum, &(_, n)| sum + n)
}

/// The quest whose reward sets what a run's first full launch sells at, and that demand (513:
/// Big Launch).
pub fn first_full_launch() -> Option<(&'static Event, Fx)> {
    content().events.iter().find_map(|e| {
        e.unlocks.iter().find_map(|u| match u {
            Unlock::FirstFullLaunch { demand } => Some((e, *demand)),
            _ => None,
        })
    })
}

/// A completed quest keeps research `id` for good (501, `keep_research`).
pub fn keeps_research(g: &GameState, id: &str) -> bool {
    static KEEP: std::sync::OnceLock<Vec<(&'static str, &'static str)>> = std::sync::OnceLock::new();
    let keep = KEEP.get_or_init(|| {
        let of = |e: &'static Event| {
            e.unlocks.iter().filter_map(move |u| match u {
                Unlock::KeepResearch { research } => Some((e.id.as_str(), research.as_str())),
                _ => None,
            })
        };
        content().events.iter().flat_map(of).collect()
    });
    keep.iter().any(|(quest, research)| *research == id && g.career.completed_quests.contains(*quest))
}

/// (501, `Cheat::SideQuest`) Side quest `id` counts as completed in an earlier run: its lasting
/// `unlocks` hold from now, as at a run's start; its `on_complete` (a ship) is not given, and
/// nothing is noted. One already completed is left as it is.
pub(crate) fn grant_side_quest(g: &mut GameState, id: &str) -> Result<(), String> {
    let Some(e) = content().event(id).filter(|e| e.is_side()) else {
        return Err(format!("cheat: {id:?} is no side quest"));
    };
    if g.career.completed_quests.insert(e.id.clone()) {
        g.career.seen_events.insert(e.id.clone());
        apply_unlocks(g, e);
        if e.unlocks.iter().any(|u| matches!(u, Unlock::FirstFullLaunch { .. })) {
            g.run.top_price = true;
        }
    }
    Ok(())
}

/// A later chain quest of `q`'s act that skips the quests before it (299, `skips_earlier`):
/// not completed, its trigger met (a `fell` trigger's by any fall, its `after` aside: that
/// quest is among the skipped) and its goal met now. The first such, in chain order.
fn skipper(r: &Rules, g: &GameState, q: &Event) -> Option<&'static Event> {
    let c = content();
    let act = c.act_of(&q.id)?;
    c.chain()
        .skip_while(|e| e.id != q.id)
        .skip(1)
        .take_while(|e| c.act_of(&e.id) == Some(act))
        .filter(|e| e.skips_earlier && !g.career.completed_quests.contains(&e.id))
        .find(|e| {
            let woke = match &e.trigger {
                Trigger::Fell { .. } => !g.saga.history.is_empty(),
                _ => true,
            };
            woke && holds(r, g, &e.id, &e.condition)
        })
}

/// Every unfinished chain quest before `s` completes (299): completed with its rewards and
/// unlocks, but no note, so no popup or scene of its own and no Events line; each is marked
/// skipped for the view, whose page lists them in one popup (564: Ahead of Schedule). `s` then
/// completes in play as usual.
fn skip_to(r: &Rules, g: &mut GameState, s: &Event) {
    let chain = || content().chain();
    let skipped: Vec<&Event> =
        chain().take_while(|e| e.id != s.id).filter(|e| !g.career.completed_quests.contains(&e.id)).collect();
    // 633: before any completes, as each one's completion sets off the next one's trigger, `s`'s too.
    for e in skipped.iter().copied().chain([s]) {
        note_unopened(g, e);
    }
    for e in skipped {
        latch(r, g, e);
        g.career.skipped_quests.insert(e.id.clone());
        complete_quietly(g, e);
    }
}

/// The complete-quest cheat (`cheat.rs`): the active main quest starts (if it hadn't) and
/// completes as in play, whether or not its condition holds; its sub-objectives latch as
/// done. Refused past the chain's end. With none active while a `fell`
/// quest waits for Earth's first fall (Busy Skies), that one completes: the cheat
/// skips the wait.
pub(crate) fn force_complete(r: &Rules, g: &mut GameState) -> Result<(), String> {
    let waiting = || {
        content().chain().find(|e| {
            !g.career.completed_quests.contains(&e.id)
                && matches!(&e.trigger, Trigger::Fell { after } if g.career.completed_quests.contains(after))
        })
    };
    let Some(q) = active_quest(g).or_else(waiting) else {
        return Err("cheat: no active quest".into());
    };
    note_unopened(g, q);
    latch(r, g, q);
    if let Condition::AllOf { sub_objectives } = &q.condition {
        for s in sub_objectives {
            g.career.completed_sub_objectives.insert(sub_key(&q.id, &s.id));
        }
    }
    let act1 = super::career::act1(g);
    complete(g, q);
    if act1 && !super::career::act1(g) {
        // The Telescope's completion ends Act 1's run here too (288), and timeline 1 starts
        // as the tick's last step starts it in play, so the new run's day 0 reads 2120, day 1.
        super::career::retire_as(r, g, super::career::Ending::Act1End);
        super::timeline::tick(r, g);
    }
    Ok(())
}

/// (564, `Cheat::SimQuest`) The active main quest completes if it is one the sim players don't
/// play for: a `programs_same_day` or `hands_free_run` goal. Refused on any other.
pub(crate) fn complete_for_sim(g: &mut GameState) -> Result<(), String> {
    match active_quest(g).filter(|q| sim_completes(q)) {
        Some(q) => {
            complete(g, q);
            Ok(())
        }
        None => Err("cheat: the main quest is none a sim player skips".into()),
    }
}

/// A quest [`complete_for_sim`] completes: one that teaches a person to run the base by program.
pub fn sim_completes(q: &Event) -> bool {
    matches!(q.condition, Condition::ProgramsSameDay { .. } | Condition::HandsFreeRun { .. })
}

/// End of tick: the active quest completes if its condition holds (and the
/// next may too, the same day); then each one-off event not yet fired this
/// run fires if triggered and its condition holds; then each side quest not
/// yet completed completes if triggered and its condition holds.
pub fn check(r: &Rules, g: &mut GameState) {
    check_chain(r, g);
    // One-off events before side quests, so a flag one sets starts a side
    // quest the same day.
    fire_one_offs(r, g);
    check_side(r, g);
}

/// (521) [`check`] without the one-off events: a quest's goal and the side quests', once more
/// as the player retires (`career::last_goals`).
pub(super) fn check_goals(r: &Rules, g: &mut GameState) {
    check_chain(r, g);
    check_side(r, g);
}

/// The active quest, and each after it that completes the same day. With none active (Busy Skies
/// waiting for a timeline's end), the next one unfinished may still be skipped: timeline 1's first
/// wave beaten (625).
fn check_chain(r: &Rules, g: &mut GameState) {
    let next = |g: &GameState| content().chain().find(|e| !g.career.completed_quests.contains(&e.id));
    while let Some(q) = active_quest(g).or_else(|| next(g)) {
        let active = triggered(g, q);
        if active {
            latch(r, g, q);
        }
        if active && holds(r, g, &q.id, &q.condition) {
            complete(g, q);
        } else if let Some(s) = skipper(r, g, q) {
            // 299: a later quest's goal met skips the quests before it; it completes next.
            skip_to(r, g, s);
        } else {
            break;
        }
    }
}

/// Side quests: each completes once a career, once triggered and its condition holds, beside
/// the chain (it never waits on them).
fn check_side(r: &Rules, g: &mut GameState) {
    for e in content().events.iter().filter(|e| e.is_side()) {
        if !g.career.completed_quests.contains(&e.id) && triggered(g, e) && holds(r, g, &e.id, &e.condition) {
            complete(g, e);
        }
    }
}

/// Each one-off event not yet fired this run fires if triggered and its condition holds
/// ([`check`]'s middle step; also Act 1's end, so what its retirement opens is there on
/// Act 2's first day, 297).
pub fn fire_one_offs(r: &Rules, g: &mut GameState) {
    fire_where(r, g, |_| true);
}

/// (582, 594) The new systems' cards, right as the calendar and the scouts move (a day's last step;
/// a retirement's gap, on the new run): the day's [`check`] has passed by then, and the popup belongs
/// right after its scene, not a day later.
pub(crate) fn fire_cards(r: &Rules, g: &mut GameState) {
    fire_where(r, g, Event::is_card);
}

/// (658) The one-off events a timeline's end triggers, as the next one starts: what they open (Warn
/// Earth, by `later_timeline`) is open on its first day, not after it.
pub(super) fn fire_fell(r: &Rules, g: &mut GameState) {
    fire_where(r, g, |e| matches!(e.trigger, Trigger::Fell { .. }));
}

/// (594) A card fired on the very day that ends its run, so not seen yet, goes with the new run, where
/// [`fire_cards`] fires it again: the page draws the new run alone, its scene with it (Earth Tech's, on Act
/// 1's last day). One fired as the day before closed (the scouts' first wave) was seen, but reads the same
/// here: the new run's Events lists it again, with no second popup.
pub(super) fn recall_cards(g: &mut GameState) {
    for e in content().events.iter().filter(|e| e.is_card()) {
        if g.run.events.get(&e.id).is_some_and(|&d| d + 1 >= g.run.day) {
            g.career.seen_events.remove(&e.id);
        }
    }
}

fn fire_where(r: &Rules, g: &mut GameState, which: impl Fn(&Event) -> bool) {
    for e in content().events.iter().filter(|e| e.is_one_off() && which(e)) {
        let done = one_off_done(g, e);
        if !done && triggered(g, e) && holds(r, g, &e.id, &e.condition) {
            fire(g, e);
            if !e.silent {
                g.activity("event", &e.id, None, None);
            }
        }
    }
}

/// The nav panels a one-off event would enable at this tick's end, read now
/// (display only: the view shows a panel a purchase opens at once, paused
/// included, rather than a day later; the event itself still fires in
/// [`check`]). A panel whose actions check the enabled set (Research,
/// Retirement) is left out: it would show before its buttons work.
pub fn pending_panels(r: &Rules, g: &GameState) -> Vec<&'static str> {
    const GATED: &[&str] = &[super::research::RESEARCH_PANEL, super::career::RETIREMENT_PANEL];
    let mut out = Vec::new();
    for e in content().events.iter().filter(|e| e.is_one_off()) {
        let done = one_off_done(g, e);
        if done || !e.unlocks.iter().any(|u| matches!(u, Unlock::EnableNavPanel { .. })) {
            continue;
        }
        if triggered(g, e) && holds(r, g, &e.id, &e.condition) {
            for u in &e.unlocks {
                if let Unlock::EnableNavPanel { panel } = u {
                    if !GATED.contains(&panel.as_str()) {
                        out.push(panel.as_str());
                    }
                }
            }
        }
    }
    out
}

/// Drops the activity feed's oldest lines beyond `activity_kept` (end of each
/// tick and after each action).
pub fn trim_activity(r: &Rules, g: &mut GameState) {
    let over = g.run.activity.len().saturating_sub(r.p.events.activity_kept);
    g.run.activity.drain(..over);
}

/// Run start: every event the career has seen re-applies its unlocks, a `start_with` too (the
/// rest of its amount over the config's) and a `first_full_launch`; `after` hears of each.
pub fn reapply(r: &Rules, g: &mut GameState, mut after: impl FnMut(&GameState, &'static Event)) {
    for e in &content().events {
        if g.career.seen_events.contains(&e.id) {
            apply_unlocks(g, e);
            for u in &e.unlocks {
                match u {
                    Unlock::StartWith { resource, amount } => {
                        let has = r.p.economy.starting_resources.get(resource).copied().unwrap_or(Fx::ZERO);
                        g.add(resource, (*amount - has).max(Fx::ZERO));
                    }
                    Unlock::FirstFullLaunch { .. } => g.run.top_price = true,
                    _ => {}
                }
            }
            after(g, e);
        }
    }
}
