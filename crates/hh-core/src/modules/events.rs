//! **events**: the quest chain ("Breadcrumbs"), side quests and one-off events, their
//! triggers, conditions and unlock effects (docs/rules/events.md).

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{content, Condition, Event, Trigger, Unlock};
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::GameState;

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
        rng: &[],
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

/// The arrival's wave `wave` was beaten in this timeline or an ended one.
fn wave_won(g: &GameState, wave: u32) -> bool {
    let won = |f: &crate::state::WaveFight| f.wave == wave && f.outcome == "won";
    g.saga.timeline.as_ref().is_some_and(|t| t.battle.fights.iter().any(won))
        || g.saga.history.iter().any(|h| h.battles.iter().any(won))
}

/// The active quest: the first quest in file order not yet completed whose
/// trigger has happened. The last quest never completes, so there always is one.
pub fn active_quest(g: &GameState) -> Option<&'static Event> {
    content()
        .events
        .iter()
        .filter(|e| e.is_chain())
        .find(|e| !g.career.completed_quests.contains(&e.id) && triggered(g, e))
}

/// A chain quest added before one already completed (P2 of 288: Smelting before First
/// Shipment) counts as completed: a save or scenario past it never goes back for it.
/// Called on load and at a scenario's start.
pub fn fill_chain(g: &mut GameState) {
    let chain: Vec<&'static Event> = content().events.iter().filter(|e| e.is_chain()).collect();
    if let Some(last) = chain.iter().rposition(|e| g.career.completed_quests.contains(&e.id)) {
        for e in &chain[..last] {
            g.career.completed_quests.insert(e.id.clone());
        }
    }
}

/// A side quest has started:its trigger has happened (it may be completed too).
pub fn side_started(g: &GameState, e: &Event) -> bool {
    e.is_side() && triggered(g, e)
}

/// The quest is active now or completed (in any run).
pub fn quest_open_or_done(g: &GameState, quest: &str) -> bool {
    g.career.completed_quests.contains(quest) || active_quest(g).is_some_and(|e| e.id == quest)
}

/// Whether a condition holds now. `all_of` reads the latched sub-objectives
/// (see [`latch`]).
pub fn holds(r: &Rules, g: &GameState, quest: &str, c: &Condition) -> bool {
    match c {
        Condition::BuildingOwned { building, count } => g.owned(building) >= *count,
        Condition::ResourceCumulative { resource, amount } => {
            g.run.stats.produced.get(resource).is_some_and(|v| v >= amount)
        }
        Condition::ShipmentCompleted { count } => g.run.stats.shipments >= *count,
        Condition::ResearchCompleted { research } => g.run.research.contains(research),
        Condition::Immediate => true,
        Condition::Never => false,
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
        Condition::ProjectCompletedAny { scope } => {
            content().projects.iter().any(|p| p.scope == *scope && super::projects::completions(g, p) > 0)
        }
        Condition::ProjectEnabled { project } => g.run.enabled_projects.contains(project),
        Condition::QuestActive { quest } => quest_open_or_done(g, quest),
        Condition::FlagSet { flag } => super::career::flag_set(g, flag),
        Condition::EventNotFired { event } => !g.run.events.contains_key(event),
        // Checked before the day count rises: today counts as survived.
        Condition::DaysSurvived { days } => g.run.day + 1 >= *days,
        Condition::CreditsEarned { amount } => g.run.stats.credits_earned >= *amount,
        Condition::Retirements { count } => g.career.retirements >= *count,
        Condition::AdversaryPresent { adversary } => super::attention::present(r, g, adversary),
        Condition::BoredomNearCap => super::boredom::near_cap(r, g),
        Condition::LaunchCredits { amount } => g.run.stats.best_launch >= *amount,
        Condition::TradeCredits { amount } => g.run.stats.trade_credits >= *amount,
        Condition::LaunchCargo { resource, amount } => best_cargo(g, resource) >= *amount,
        Condition::LaunchFull { resource } => best_cargo(g, resource) >= super::shipments::pad_capacity(r, g),
        Condition::ResearchCount { count } => g.run.research.len() >= *count as usize,
        Condition::IdeologyRankEach { rank } => each_axis_best(g) >= *rank,
        Condition::QuietDays { days } => g.run.day + 1 >= g.run.last_order.unwrap_or(0) + *days,
        Condition::EarthTechPoints { amount } => g.saga.timeline.as_ref().is_some_and(|t| t.earth_tech_made >= *amount),
        Condition::EarthTech { tech } => super::earth_tech::held(g, tech),
        Condition::TimelinesEnded { count } => g.saga.ended >= *count,
        Condition::CalendarYear { year } => super::timeline::year(r, g).is_some_and(|y| y >= *year),
        Condition::BattleWon => g.saga.history.iter().any(|h| h.outcome == "won"),
        Condition::SwarmRepelled => g.saga.repelled >= 1,
        Condition::FleetShare { share } => {
            super::scouts::fleet_strength(r, g) >= super::scouts::wave_strength(r, g, 1) * *share
        }
        Condition::WaveWon { wave } => wave_won(g, *wave),
        Condition::VaultHolds { resource, amount } => g.saga.vault.get(resource).is_some_and(|v| v >= amount),
        Condition::SuperTimeline => g.saga.timeline.as_ref().is_some_and(|t| t.super_timeline),
        Condition::ProjectCompleted { project } => super::projects::completed(g, project),
        Condition::Victory => g.saga.victory,
        Condition::AllNow { all } => all.iter().all(|c| holds(r, g, quest, c)),
        Condition::EarthBuilds { ship } => {
            g.saga.timeline.is_some() && super::earth_tech::open_ships(g).iter().any(|s| s == ship)
        }
        Condition::TimelineLaunches { count } => g.saga.timeline.as_ref().is_some_and(|t| t.launches >= *count),
        Condition::TalentsSpent { count } => super::cortex::spent(&g.career.cortex) >= *count,
        Condition::ShipBuilt => super::projects::ships_built(g) > 0,
    }
}

/// How far along a countable condition is: `(now, target)` (display only;
/// `None` for one with nothing to count).
pub fn progress(r: &Rules, g: &GameState, c: &Condition) -> Option<(Fx, Fx)> {
    let n = |v: u64| Fx::from_int(i64::try_from(v).unwrap_or(i64::MAX));
    match c {
        Condition::BuildingOwned { building, count } => Some((n(g.owned(building).into()), n((*count).into()))),
        Condition::ResourceCumulative { resource, amount } => {
            Some((g.run.stats.produced.get(resource).copied().unwrap_or(Fx::ZERO), *amount))
        }
        Condition::ShipmentCompleted { count } => Some((n(g.run.stats.shipments.into()), n((*count).into()))),
        Condition::IdeologyRankAny { rank } => {
            let best = crate::content::AXES.iter().map(|a| super::ideology::rank(r, g, a)).max().unwrap_or(0);
            Some((Fx::from_int(best), Fx::from_int(*rank)))
        }
        // The career's best rank on the axis: opening it (the fund floor is the card's text).
        Condition::IdeologyRank { axis, rank } => Some((Fx::from_int(best_rank(g, axis)), Fx::from_int(*rank))),
        Condition::DaysSurvived { days } => Some((n(g.run.day), n(*days))),
        Condition::CreditsEarned { amount } => Some((g.run.stats.credits_earned, *amount)),
        Condition::Retirements { count } => Some((n(g.career.retirements.into()), n((*count).into()))),
        Condition::AdversaryPresent { adversary } => {
            Some((Fx::from_int(i64::from(super::attention::count(g, adversary))), Fx::ONE))
        }
        Condition::LaunchCredits { amount } => Some((g.run.stats.best_launch, *amount)),
        Condition::TradeCredits { amount } => Some((g.run.stats.trade_credits, *amount)),
        Condition::ResearchCount { count } => Some((n(g.run.research.len() as u64), n((*count).into()))),
        Condition::IdeologyRankEach { rank } => Some((Fx::from_int(each_axis_best(g)), Fx::from_int(*rank))),
        Condition::LaunchCargo { resource, amount } => Some((best_cargo(g, resource), *amount)),
        Condition::LaunchFull { resource } => Some((best_cargo(g, resource), super::shipments::pad_capacity(r, g))),
        Condition::QuietDays { days } => {
            Some((n((g.run.day + 1).saturating_sub(g.run.last_order.unwrap_or(0))), n(*days)))
        }
        Condition::EarthTechPoints { amount } => {
            Some((g.saga.timeline.as_ref().map_or(Fx::ZERO, |t| t.earth_tech_made), *amount))
        }
        Condition::TimelinesEnded { count } => Some((n(g.saga.ended.into()), n((*count).into()))),
        Condition::CalendarYear { year } => super::timeline::year(r, g).map(|y| (Fx::from_int(y), Fx::from_int(*year))),
        Condition::VaultHolds { resource, amount } => {
            Some((g.saga.vault.get(resource).copied().unwrap_or(Fx::ZERO), *amount))
        }
        // Whole numbers (281: the estimates are unrounded), the fleet down and the target up,
        // so the bar never reads full before the condition holds.
        Condition::FleetShare { share } => {
            let target = super::scouts::wave_strength(r, g, 1) * *share;
            Some((
                Fx::from_int(super::scouts::fleet_strength(r, g).floor_int()),
                Fx::from_int(-(Fx::ZERO - target).floor_int()),
            ))
        }
        // Whole launches, down (a launch weighted by a part-full pad counts its share).
        Condition::TimelineLaunches { count } => {
            let l = g.saga.timeline.as_ref().map_or(Fx::ZERO, |t| t.launches);
            Some((Fx::from_int(l.floor_int()), *count))
        }
        Condition::TalentsSpent { count } => {
            Some((n(super::cortex::spent(&g.career.cortex).into()), n((*count).into())))
        }
        _ => None,
    }
}

/// A condition's type name, as in the content's `type`.
pub fn kind(c: &Condition) -> &'static str {
    match c {
        Condition::BuildingOwned { .. } => "building_owned",
        Condition::ResourceCumulative { .. } => "resource_cumulative",
        Condition::ShipmentCompleted { .. } => "shipment_completed",
        Condition::ResearchCompleted { .. } => "research_completed",
        Condition::Immediate => "immediate",
        Condition::Never => "never",
        Condition::AllOf { .. } => "all_of",
        Condition::IdeologyRankAny { .. } => "ideology_rank_any",
        Condition::IdeologyRank { .. } => "ideology_rank",
        Condition::ProjectCompletedAny { .. } => "project_completed_any",
        Condition::ProjectEnabled { .. } => "project_enabled",
        Condition::QuestActive { .. } => "quest_active",
        Condition::FlagSet { .. } => "flag_set",
        Condition::EventNotFired { .. } => "event_not_fired",
        Condition::DaysSurvived { .. } => "days_survived",
        Condition::CreditsEarned { .. } => "credits_earned",
        Condition::Retirements { .. } => "retirements",
        Condition::AdversaryPresent { .. } => "adversary_present",
        Condition::BoredomNearCap => "boredom_near_cap",
        Condition::LaunchCredits { .. } => "launch_credits",
        Condition::TradeCredits { .. } => "trade_credits",
        Condition::LaunchCargo { .. } => "launch_cargo",
        Condition::LaunchFull { .. } => "launch_full",
        Condition::ResearchCount { .. } => "research_count",
        Condition::IdeologyRankEach { .. } => "ideology_rank_each",
        Condition::QuietDays { .. } => "quiet_days",
        Condition::EarthTechPoints { .. } => "earth_tech_points",
        Condition::EarthTech { .. } => "earth_tech",
        Condition::TimelinesEnded { .. } => "timelines_ended",
        Condition::CalendarYear { .. } => "calendar_year",
        Condition::BattleWon => "battle_won",
        Condition::SwarmRepelled => "swarm_repelled",
        Condition::FleetShare { .. } => "fleet_share",
        Condition::WaveWon { .. } => "wave_won",
        Condition::VaultHolds { .. } => "vault_holds",
        Condition::SuperTimeline => "super_timeline",
        Condition::ProjectCompleted { .. } => "project_completed",
        Condition::Victory => "victory",
        Condition::AllNow { .. } => "all_now",
        Condition::EarthBuilds { .. } => "earth_builds",
        Condition::TimelineLaunches { .. } => "timeline_launches",
        Condition::TalentsSpent { .. } => "talents_spent",
        Condition::ShipBuilt => "ship_built",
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
    g.track("event", resource, amount, Fx::ZERO);
}

/// The lowest of the career's best ranks over the axes.
fn each_axis_best(g: &GameState) -> i64 {
    crate::content::AXES.iter().map(|a| best_rank(g, a)).min().unwrap_or(0)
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
            Unlock::EnableBuilding { building } => {
                g.run.enabled_buildings.insert(building.clone());
            }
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
            // Read live while the quest is completed (modifiers.rs; `talent_points`).
            Unlock::Modifier { .. } | Unlock::TalentPoints { .. } => {}
            // An `on_complete`'s, once ([`complete`]).
            Unlock::BonusShip => {}
        }
    }
}

/// A chain quest becoming active for the first time in the career applies
/// its `on_start` grants (once: a retirement doesn't repeat them).
fn start(g: &mut GameState, q: &Event) {
    if g.career.started_quests.insert(q.id.clone()) {
        for u in &q.on_start {
            if let Unlock::Grant { resource, amount } = u {
                grant(g, resource, *amount);
            }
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
            Unlock::BonusShip => super::projects::bonus_ship(g),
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

/// A later chain quest of `q`'s act that skips the quests before it (299, `skips_earlier`):
/// not completed, its trigger met (a `fell` trigger's by any fall, its `after` aside: that
/// quest is among the skipped) and its goal met now. The first such, in chain order.
fn skipper(r: &Rules, g: &GameState, q: &Event) -> Option<&'static Event> {
    let c = content();
    let act = c.act_of(&q.id)?;
    c.events
        .iter()
        .filter(|e| e.is_chain())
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

/// Every unfinished chain quest before `s` completes silently (299): started (its `on_start`)
/// and completed with its rewards and unlocks, but no note, so no popup, scene or Events line;
/// each is marked skipped for the view. `s` then completes in play as usual.
fn skip_to(r: &Rules, g: &mut GameState, s: &Event) {
    for e in content().events.iter().filter(|e| e.is_chain()).take_while(|e| e.id != s.id) {
        if g.career.completed_quests.contains(&e.id) {
            continue;
        }
        start(g, e);
        latch(r, g, e);
        g.career.skipped_quests.insert(e.id.clone());
        complete_quietly(g, e);
    }
}

/// The complete-quest cheat (`cheat.rs`): the active main quest starts (if it hadn't) and
/// completes as in play, whether or not its condition holds; its sub-objectives latch as
/// done. A `never` quest (the chain's end) is refused. With none active while a `fell`
/// quest waits for Earth's first fall (258: First Encounter), that one completes: the cheat
/// skips the wait.
pub(crate) fn force_complete(r: &Rules, g: &mut GameState) -> Result<(), String> {
    let waiting = || {
        content().events.iter().filter(|e| e.is_chain()).find(|e| {
            !g.career.completed_quests.contains(&e.id)
                && matches!(&e.trigger, Trigger::Fell { after } if g.career.completed_quests.contains(after))
        })
    };
    let Some(q) = active_quest(g).or_else(waiting) else {
        return Err("cheat: no active quest".into());
    };
    if matches!(q.condition, Condition::Never) {
        return Err(format!("cheat: {} never completes", q.id));
    }
    start(g, q);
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

/// End of tick: the active quest completes if its condition holds (and the
/// next may too, the same day); then each one-off event not yet fired this
/// run fires if triggered and its condition holds; then each side quest not
/// yet completed completes if triggered and its condition holds.
pub fn check(r: &Rules, g: &mut GameState) {
    while let Some(q) = active_quest(g) {
        start(g, q);
        latch(r, g, q);
        if holds(r, g, &q.id, &q.condition) {
            complete(g, q);
        } else if let Some(s) = skipper(r, g, q) {
            // 299: a later quest's goal met skips the quests before it; it completes next.
            skip_to(r, g, s);
        } else {
            break;
        }
    }
    // One-off events before side quests, so a flag one sets starts a side
    // quest the same day.
    fire_one_offs(r, g);
    // Side quests: each completes once a career, once triggered and its
    // condition holds, beside the chain (it never waits on them).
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
    for e in content().events.iter().filter(|e| e.is_one_off()) {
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

/// Run start: every event the career has seen re-applies its unlocks.
pub fn reapply(g: &mut GameState) {
    for e in &content().events {
        if g.career.seen_events.contains(&e.id) {
            apply_unlocks(g, e);
        }
    }
}
