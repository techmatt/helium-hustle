//! **achievements**: the achievements grid (282, Matt's Dec 7 design): rows of entries, each
//! earned once a career; a row pays its reward once all but `row_missing_allowed` of its
//! entries are earned (docs/rules/achievements.md).

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::action::Action;
use crate::config::ModuleConfig;
use crate::content::{
    content, Achievement, AchievementCondition as C, AchievementReward, AchievementRow, HandsFree, WaveAchievement,
    WaveReward, AXES,
};
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::{GameState, HandAct, HandStep};

pub static DEF: ModuleDef = ModuleDef {
    id: "achievements",
    variants: &[VariantDef {
        name: "grid",
        params: &[
            param("row_missing_allowed", K::Int, Some(("0", "100")), "entries a row may miss and still pay its reward"),
            param(
                "reveal_after",
                K::Int,
                Some(("0", "100")),
                "entries earned in an ordinary row that reveal the next ordinary row",
            ),
        ],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub row_missing_allowed: i64,
    pub reveal_after: i64,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        Ok(Params { row_missing_allowed: mc.int("row_missing_allowed"), reveal_after: mc.int("reveal_after") })
    }
}

/// What the player does by hand with `a` that a program line can do (532), if it is such a thing.
/// The rest never break a hands-free run or timeline: no line can do them. Nor does one of these that
/// changes nothing ([`note_hand`], [`forget_idle`]).
pub fn hand_act(g: &GameState, a: &Action) -> Option<HandAct> {
    use HandAct as H;
    Some(match a {
        Action::SetProgram { .. } | Action::EditProgram { .. } | Action::UndoClear { .. } => H::Program,
        Action::LoadLoadout { .. } => H::Load,
        Action::SetProcessors { .. } => H::Processors,
        Action::AddVariable { .. }
        | Action::SetVariable { .. }
        | Action::SetVariableType { .. }
        | Action::SetVariableLife { .. }
        | Action::RemoveVariable { .. } => H::Variable,
        Action::Buy { .. } => H::Building,
        Action::SetActive { .. } => H::Running,
        Action::BuyLand => H::Land,
        Action::Research { .. } => H::Research,
        Action::SetProjectRate { .. } => H::Fund,
        Action::SetAtlasShare { .. } => H::Atlas,
        Action::PayCipher | Action::SetCipherAutopay { .. } => H::Cipher,
        Action::SetReserve { .. } | Action::SetReservesOn { .. } => H::Reserve,
        // A `focus` line names a track or more: none ticked is the player's alone.
        Action::SetEarthTechTrack { track, on: false } if g.saga.earth_tech.ticked.iter().all(|t| t == track) => {
            return None;
        }
        Action::SetEarthTechFunnel { .. } | Action::SetEarthTechTrack { .. } | Action::EarthTechPick { .. } => {
            H::EarthTech
        }
        Action::ChorusPick { .. } => H::ChorusTech,
        Action::CortexAdd { .. }
        | Action::CortexRemove { .. }
        | Action::CortexLearn { .. }
        | Action::CortexUnlearn { .. }
        | Action::CortexRespec
        | Action::LoadTalents { .. } => H::Talents,
        Action::Launch { .. } => H::Launch,
        // 569: No cargo too, which `set pads <good> 0` sets.
        Action::SetPadGood { .. } => H::Pads,
        Action::SetLoadingPriority { .. } => H::LoadingPriority,
        Action::SetMassDriverGood { .. } => H::MassDriver,
        Action::Retire => H::Retire,
        // Nothing a program line can do (Matt, Dec 27: the one test, with no exceptions either way).
        Action::Sell { .. }
        | Action::SetPadPaused { .. }
        | Action::RestartProgram { .. }
        | Action::RetryLine { .. }
        | Action::SetProgramDraft { .. }
        | Action::SaveLoadout { .. }
        | Action::RenameLoadout { .. }
        | Action::DeleteLoadout { .. }
        | Action::ImportLibrary { .. }
        | Action::SetExcessFunding { .. }
        | Action::SetStartup { .. }
        | Action::CortexDraft
        | Action::SaveTalents { .. }
        | Action::RenameTalents { .. }
        | Action::DeleteTalents { .. }
        | Action::ImportTalents { .. }
        | Action::Cheat { .. } => return None,
    })
}

/// Marks what the player action `a`, about to be applied, does to the run and the timeline (532): a
/// [`hand_act`] after the run's first day ends a hands-free run, and one after the first day
/// of the timeline's first run a hands-free timeline. A Retire ends the timeline's any day, the
/// run's never (the run is over). A program left with the lines it had, blank ones aside (492, 665), is no
/// edit. The first one stands.
pub fn note_hand(r: &Rules, g: &mut GameState, a: &Action) {
    let Some(what) = hand_act(g, a) else { return };
    if super::programs::same_program(r, g, a) {
        return;
    }
    let (run, first_day) = (g.career.run_number, g.run.day == 0);
    let step = HandStep { what, run, day: g.run.day + 1 };
    let retire = what == HandAct::Retire;
    if !first_day && !retire {
        g.run.hand.get_or_insert(step);
    }
    if let Some(t) = g.saga.timeline.as_mut() {
        if retire || !(first_day && run == t.first_run) {
            t.hand.get_or_insert(step);
        }
    }
}

/// (665, Matt) After the action: one that left the game as it was (`was`, a rate set to what it already is)
/// did nothing by hand, so the marks [`note_hand`] made go. The order the same talents were taken in, which
/// loading their saved list again resets, is no change, nor is the name that list was saved under (668).
pub fn forget_idle(was: &GameState, g: &mut GameState) {
    let marks = |g: &GameState| (g.run.hand, g.saga.timeline.as_ref().map(|t| t.hand));
    fn put(g: &mut GameState, (run, timeline): (Option<HandStep>, Option<Option<HandStep>>)) {
        g.run.hand = run;
        if let (Some(t), Some(hand)) = (g.saga.timeline.as_mut(), timeline) {
            t.hand = hand;
        }
    }
    let made = marks(g);
    if made == marks(was) {
        return;
    }
    let mut left = g.clone();
    put(&mut left, marks(was));
    left.career.cortex.order.clone_from(&was.career.cortex.order);
    left.career.cortex_auto_name.clone_from(&was.career.cortex_auto_name);
    if let (Some(plan), Some(before)) = (&mut left.career.cortex_plan, &was.career.cortex_plan) {
        plan.order.clone_from(&before.order);
    }
    if left == *was {
        put(g, marks(was));
    }
}

/// The run is still hands-free: nothing done by hand after its first day that a program line can do.
pub fn run_hands_free(g: &GameState) -> bool {
    g.run.hand.is_none()
}

/// The timeline is still hands-free: nothing done by hand after the first day of its first
/// run that a program line can do.
pub fn timeline_hands_free(g: &GameState) -> bool {
    g.saga.timeline.as_ref().is_some_and(|t| t.hand.is_none())
}

/// A hands-free row's scope still holds (always, for an ordinary entry).
pub fn hands_free_holds(g: &GameState, a: &Achievement) -> bool {
    match a.hands_free {
        None => true,
        Some(HandsFree::Run) => run_hands_free(g),
        Some(HandsFree::Timeline) => timeline_hands_free(g),
    }
}

/// A row's entries, in content order.
pub fn entries(row: &str) -> impl Iterator<Item = &'static Achievement> + '_ {
    // Each row's entries in content order, found once (305: `row_paid` is asked by every
    // modifier a row's reward is on).
    type Rows = std::collections::BTreeMap<&'static str, Vec<&'static Achievement>>;
    static ROWS: std::sync::OnceLock<Rows> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        let mut ix = Rows::new();
        for a in &content().achievements {
            ix.entry(a.row.as_str()).or_default().push(a);
        }
        ix
    })
    .get(row)
    .into_iter()
    .flatten()
    .copied()
}

/// Entries of `row` earned.
pub fn earned_in(g: &GameState, row: &str) -> u32 {
    entries(row).filter(|a| g.career.achievements.contains(&a.id)).count() as u32
}

/// Entries `row` needs earned to pay: all but `row_missing_allowed` (at least 1).
pub fn needed(r: &Rules, row: &str) -> u32 {
    let n = entries(row).count() as i64;
    (n - r.p.achievements.row_missing_allowed).max(1) as u32
}

/// The row pays its reward: at most `row_missing_allowed` of its entries missing.
pub fn row_paid(r: &Rules, g: &GameState, row: &str) -> bool {
    earned_in(g, row) >= needed(r, row)
}

/// The row shows on the Achievements view: its stage reached (`reveal`), any entry of it
/// earned, or, among the ordinary rows alone (532), `reveal_after` entries of the one before
/// it earned.
pub fn row_visible(r: &Rules, g: &GameState, row: &AchievementRow) -> bool {
    let before = || {
        let ordinary = content().achievement_rows.iter().filter(|x| x.hands_free.is_none());
        ordinary.take_while(|x| x.id != row.id).last()
    };
    crate::visibility::shows(g, &row.reveal)
        || earned_in(g, &row.id) > 0
        || (row.hands_free.is_none()
            && before().is_some_and(|x| i64::from(earned_in(g, &x.id)) >= r.p.achievements.reveal_after))
}

/// A wave beaten (290): the first time in any timeline earns its wave achievement, told
/// in the feed and kept in the timeline's summary.
pub fn on_wave_won(g: &mut GameState, wave: u32) {
    if !g.saga.waves_beaten.insert(wave) {
        return;
    }
    if let Some(w) = content().wave_achievements.iter().find(|w| w.wave == wave) {
        g.note("wave_achievement", &w.id);
    }
    if let Some(t) = g.saga.timeline.as_mut() {
        t.battle.firsts.push(wave);
    }
}

/// The wave achievements earned, in wave order.
fn waves_earned(g: &GameState) -> impl Iterator<Item = &'static WaveAchievement> + '_ {
    content().wave_achievements.iter().filter(|w| g.saga.waves_beaten.contains(&w.wave))
}

/// Credits the first run of a later timeline starts with from the wave achievements (290):
/// 0 in any other run.
pub fn first_run_credits(g: &GameState) -> Fx {
    if g.career.run_number != 1 || g.saga.ended == 0 {
        return Fx::ZERO;
    }
    waves_earned(g)
        .map(|w| if let Some(WaveReward::FirstRunCredits { amount }) = &w.reward { *amount } else { Fx::ZERO })
        .fold(Fx::ZERO, |a, b| a + b)
}

/// Every paid row's reward, in row order.
fn paid_rewards<'a>(r: &'a Rules, g: &'a GameState) -> impl Iterator<Item = &'static AchievementReward> + 'a {
    content().achievement_rows.iter().filter(|row| row_paid(r, g, &row.id)).map(|row| &row.reward)
}

/// Talent points the paid rows add to those the Insight held earns.
pub fn talent_points(r: &Rules, g: &GameState) -> u32 {
    paid_rewards(r, g).map(|x| if let AchievementReward::TalentPoints { count } = x { *count } else { 0 }).sum()
}

/// What the paid rows add to the boredom cap (`boredom::cap_value`).
pub fn boredom_cap_add(r: &Rules, g: &GameState) -> Fx {
    paid_rewards(r, g)
        .map(|x| if let AchievementReward::BoredomCap { amount } = x { *amount } else { Fx::ZERO })
        .fold(Fx::ZERO, |a, b| a + b)
}

fn flow(map: &std::collections::BTreeMap<String, Fx>, r: &str) -> Fx {
    map.get(r).copied().unwrap_or(Fx::ZERO)
}

/// Entries are earned only from Act 2 on (321): in Act 1 none is, nor on Act 1's last day
/// (the Telescope's: Act 2's flag is set but its run is Act 1's, retired at the day's end,
/// and timeline 1 starts on the next run's first day).
pub fn open_to_earn(g: &GameState) -> bool {
    !super::career::act1(g) && g.saga.timeline.is_some()
}

/// Energy program commands used today (321: `program:<n>` flows; a building purchase's
/// energy is no command's).
pub fn program_energy_today(g: &GameState) -> Fx {
    g.run
        .today
        .flows
        .get(super::economy::ENERGY)
        .map(|m| m.iter().filter(|(k, _)| k.starts_with("program:")).fold(Fx::ZERO, |s, (_, f)| s + f.consumed))
        .unwrap_or(Fx::ZERO)
}

/// The `k`-th highest rank among the axes (1-based), for "rank R on k axes", on what this
/// run gained: each score less the one it carried in (the career's, unchanged through a run:
/// `ideology::carry_in`).
fn kth_rank(r: &Rules, g: &GameState, k: u32) -> i64 {
    let gained = |a: &str| super::ideology::score(g, a) - flow(&g.career.ideology, a);
    let mut ranks: Vec<i64> = AXES.iter().map(|a| super::ideology::rank_for_score(r, gained(a))).collect();
    ranks.sort_unstable_by(|a, b| b.cmp(a));
    ranks.get(k.saturating_sub(1) as usize).copied().unwrap_or(0)
}

/// Rows of the track with the fewest reached (every track's content order).
fn min_rows(g: &GameState) -> u32 {
    content().earth_tech_tracks.iter().map(|t| super::earth_tech::rows_reached(g, &t.id)).min().unwrap_or(0)
}

/// Upgrades reached on the `k`-th furthest track (1-based), for "`rows` upgrades on `k` tracks".
fn kth_rows(g: &GameState, k: u32) -> u32 {
    let mut rows: Vec<u32> =
        content().earth_tech_tracks.iter().map(|t| super::earth_tech::rows_reached(g, &t.id)).collect();
    rows.sort_unstable_by(|a, b| b.cmp(a));
    rows.get(k.saturating_sub(1) as usize).copied().unwrap_or(0)
}

/// The classes with a Ships-group ship built this timeline (321), AEGIS aside (the group's one
/// project built once); none before a timeline.
pub fn ship_classes(g: &GameState) -> u32 {
    if g.saga.timeline.is_none() {
        return 0;
    }
    content()
        .projects
        .iter()
        .filter(|p| p.is_ship() && p.repeat.is_some() && super::projects::completions(g, p) > 0)
        .count() as u32
}

/// A condition's standing now: (have, target). `None` for one that only an
/// event settles (a launch's pay, a run-year's end, a wave).
pub fn standing(r: &Rules, g: &GameState, c: &C) -> Option<(Fx, Fx)> {
    let whole = |n: i64| Fx::from_int(n);
    let count = |n: u32| whole(i64::from(n));
    Some(match c {
        C::ProgramEnergyInADay { at_least } => (program_energy_today(g), *at_least),
        C::ShippedInADay { good, at_least } => (flow(&g.run.today.shipped, good), *at_least),
        C::PromotesInRun { at_least } => (count(g.run.stats.promotes), count(*at_least)),
        C::ResearchInRun { at_least, .. } => (count(g.run.stats.research_completed), count(*at_least)),
        C::AtlasPaidInTimeline { at_least } => (g.saga.timeline.as_ref().map_or(Fx::ZERO, |t| t.atlas_paid), *at_least),
        C::ShipmentsThisRun { at_least } => (count(g.run.stats.shipments), count(*at_least)),
        C::FullPadsOfEachGoodInRun { at_least } => {
            let least = super::shipments::goods(r)
                .iter()
                .map(|good| g.run.stats.full_pads.get(good).copied().unwrap_or(0))
                .min()
                .unwrap_or(0);
            (count(least), count(*at_least))
        }
        C::ProjectInRun { projects } => {
            (whole(i64::from(projects.iter().any(|p| g.run.stats.projects_done.contains(p)))), Fx::ONE)
        }
        C::RunDays { days } => (whole(g.run.day as i64), whole(*days as i64)),
        C::BuildingsByDay { at_least, .. } => {
            let owned = super::events::buildings_total(g);
            (whole(i64::try_from(owned).unwrap_or(i64::MAX)), count(*at_least))
        }
        C::ProducedInRun { resource, at_least, .. } => (flow(&g.run.stats.produced, resource), *at_least),
        C::DreamReliefInRun { at_least } => (g.run.stats.dream_relief, *at_least),
        C::DriverCargoInRun { at_least } => (g.run.stats.driver_cargo, *at_least),
        C::IdeologyRank { rank, axes } => (whole(kth_rank(r, g, *axes)), whole(*rank)),
        C::IdeologyRanksHeld { rank } => {
            let least = AXES.iter().map(|a| super::ideology::rank(r, g, a)).min().unwrap_or(0);
            (whole(least), whole(*rank))
        }
        C::ProjectsCompleted { projects, .. } => {
            let done = projects.iter().filter(|p| super::projects::completed(g, p)).count();
            (whole(done as i64), whole(projects.len() as i64))
        }
        C::CreditsInTimeline { at_least } => {
            (g.saga.timeline.as_ref().map_or(Fx::ZERO, |t| t.credits_earned), *at_least)
        }
        C::InsightInTimeline { at_least } => (g.saga.timeline.as_ref().map_or(Fx::ZERO, |t| t.insight_made), *at_least),
        C::TalentPointsSpent { at_least } => (count(super::cortex::spent(&g.career.cortex)), count(*at_least)),
        // 327: any `classes` classes.
        C::ShipClassesBuilt { classes } => (count(ship_classes(g)), count(*classes)),
        C::EarthTechRows { rows, tracks } => (count(kth_rows(g, *tracks)), count(*rows)),
        C::EarthTechRowsByYear { rows, .. } => (count(min_rows(g)), count(*rows)),
        C::ShipmentRevenue { .. }
        | C::SpeculatorShareInYear { .. }
        | C::WaveWonKeepingShips { .. }
        | C::WaveWonAtRatio { .. }
        | C::WaveWon {} => return None,
    })
}

/// The condition's window is still open now: a `by_day` not passed this run (the day being
/// run is `run.day + 1`, the first being day 1: 322), a `by_year` not passed in this
/// timeline (none before the calendar).
pub fn window_open(r: &Rules, g: &GameState, c: &C) -> bool {
    match c {
        C::BuildingsByDay { by_day, .. } => g.run.day < *by_day,
        C::ProducedInRun { by_day: Some(d), .. } | C::ResearchInRun { by_day: Some(d), .. } => g.run.day < *d,
        C::EarthTechRowsByYear { by_year, .. } | C::ProjectsCompleted { by_year: Some(by_year), .. } => {
            super::timeline::year(r, g).is_some_and(|y| y <= *by_year)
        }
        _ => true,
    }
}

/// Why `a` can't be earned now though it may be later, for the view: `"From Act 2"` (Act 1),
/// `"Not this run"` (a `by_day` passed, or the run is no longer hands-free), `"Not this
/// timeline"` (a `by_year` passed, or the timeline is no longer hands-free); `None` when it still can (before the calendar a
/// `by_year` is still ahead).
pub fn closed(r: &Rules, g: &GameState, a: &Achievement) -> Option<&'static str> {
    if !open_to_earn(g) {
        return Some("From Act 2");
    }
    const RUN: &str = "Not this run";
    const TIMELINE: &str = "Not this timeline";
    if let C::EarthTechRowsByYear { by_year, .. } | C::ProjectsCompleted { by_year: Some(by_year), .. } = a.condition {
        if super::timeline::year(r, g).is_some_and(|y| y > by_year) {
            return Some(TIMELINE);
        }
    } else if !window_open(r, g, &a.condition) {
        return Some(RUN);
    }
    (!hands_free_holds(g, a)).then_some(if a.hands_free == Some(HandsFree::Timeline) { TIMELINE } else { RUN })
}

/// The entry may be earned now, whatever its condition: Act 2 on, and a hands-free row's only
/// while its scope holds.
fn may_earn(g: &GameState, a: &Achievement) -> bool {
    open_to_earn(g) && hands_free_holds(g, a)
}

/// A condition the day's end (or a launch) settles holds now; `running`: a day is being
/// played, so it counts toward `run_days`.
fn holds(r: &Rules, g: &GameState, a: &Achievement, running: bool) -> bool {
    // The cheap gates first (305): a standing may read every track.
    if !may_earn(g, a) || !window_open(r, g, &a.condition) {
        return false;
    }
    let Some((have, need)) = standing(r, g, &a.condition) else { return false };
    // The check runs before the day's increment, so the day being run counts: the view's
    // full "365 / 365" bar is earned that day (292).
    let have = if running && matches!(a.condition, C::RunDays { .. }) { have + Fx::ONE } else { have };
    have >= need
}

/// Records `a` earned (once a career) and, the first time its row pays, the row.
fn earn(r: &Rules, g: &mut GameState, a: &Achievement) {
    let was = row_paid(r, g, &a.row);
    if g.career.achievements.insert(a.id.clone()) {
        g.note("achievement", &a.id);
        if !was && row_paid(r, g, &a.row) {
            g.note("achievement_row", &a.row);
        }
    }
}

/// The day being run is a run-year's last (`days_per_year` days a run-year: 321's speculator
/// share).
fn run_year_ends(r: &Rules, g: &GameState) -> bool {
    (g.run.day + 1).is_multiple_of(run_year_days(r))
}

/// Days in a run-year: `days_per_year` (at least 1).
pub fn run_year_days(r: &Rules) -> u64 {
    u64::try_from(r.p.economy.days_per_year).unwrap_or(0).max(1)
}

/// End of tick (step 13): every condition a standing settles (a launch checks them too,
/// `on_shipment`). On a
/// run-year's last day, also the run-year's speculator share, then the run-year's counts
/// start over.
pub fn check(r: &Rules, g: &mut GameState) {
    check_some(r, g, true);
    if !run_year_ends(r, g) {
        return;
    }
    let (pay, take) = (g.run.stats.year_pay, g.run.stats.year_take);
    for a in &content().achievements {
        if g.career.achievements.contains(&a.id) || !may_earn(g, a) {
            continue;
        }
        if let C::SpeculatorShareInYear { share_under, pay_at_least } = &a.condition {
            // Under the share of what launches would have paid with no speculators.
            if pay >= *pay_at_least && pay > Fx::ZERO && take < (pay + take) * *share_under {
                earn(r, g, a);
            }
        }
    }
    g.run.stats.year_pay = Fx::ZERO;
    g.run.stats.year_take = Fx::ZERO;
}

/// (521) Every condition a standing settles, once more as the player retires between days
/// (`career::last_goals`): no day is being run, so none is counted.
pub(super) fn check_between_days(r: &Rules, g: &mut GameState) {
    check_some(r, g, false);
}

fn check_some(r: &Rules, g: &mut GameState, running: bool) {
    // Those unearned as each is reached: `earn` adds only its own (305: no list every day).
    for a in &content().achievements {
        if !g.career.achievements.contains(&a.id) && holds(r, g, a, running) {
            earn(r, g, a);
        }
    }
}

/// At a launch of `good`: its pay, then every other condition a standing settles (a launch moves the
/// day's shipped cargo, the run's shipments and credits). `running`: a day is being played; at a
/// launch by hand between days none is (580).
pub fn on_shipment(r: &Rules, g: &mut GameState, good: &str, revenue: Fx, running: bool) {
    for a in &content().achievements {
        if g.career.achievements.contains(&a.id) || !may_earn(g, a) {
            continue;
        }
        if let C::ShipmentRevenue { at_least, good: only } = &a.condition {
            if revenue >= *at_least && only.as_deref().is_none_or(|x| x == good) {
                earn(r, g, a);
            }
        }
    }
    check_some(r, g, running);
}

/// The share of the ships that met a wave still alive after it (0 for no fleet).
pub fn ships_kept(f: &crate::state::WaveFight) -> Fx {
    let met = f.start.ships.len() as i64;
    if met == 0 {
        Fx::ZERO
    } else {
        Fx::from_int(i64::from(f.ships_left)) / Fx::from_int(met)
    }
}

/// A wave's strength ratio as it began (Earth's estimate over the swarm's): the battle
/// summary's, shown to the player, from the fight's record alone.
pub fn wave_ratio(r: &Rules, f: &crate::state::WaveFight) -> Fx {
    crate::view::battle_summary(r, f).ratio
}

/// After an arrival wave is fought (`arrival::fight`, its record the timeline's last
/// fight): wave `wave`, `won` or not.
pub fn on_wave(r: &Rules, g: &mut GameState, wave: u32, won: bool) {
    let Some(f) = g.saga.timeline.as_ref().and_then(|t| t.battle.fights.last()).cloned() else { return };
    let ratio = wave_ratio(r, &f);
    let kept = ships_kept(&f);
    for a in &content().achievements {
        if g.career.achievements.contains(&a.id) || !may_earn(g, a) {
            continue;
        }
        let met = won
            && match &a.condition {
                C::WaveWon {} => true,
                C::WaveWonKeepingShips { share_at_least, wave: w } => {
                    w.is_none_or(|w| w == wave) && kept >= *share_at_least
                }
                C::WaveWonAtRatio { ratio_at_least } => ratio >= *ratio_at_least,
                _ => continue,
            };
        if met {
            earn(r, g, a);
        }
    }
}
