//! **achievements**: the achievements grid (282, Matt's Dec 7 design): rows of entries, each
//! earned once a career; a row pays its reward once all but `row_missing_allowed` of its
//! entries are earned (docs/rules/achievements.md).

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{
    content, Achievement, AchievementCondition as C, AchievementReward, AchievementRow, Project, ProjectReward,
    WaveAchievement, WaveReward, AXES,
};
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::GameState;

pub static DEF: ModuleDef = ModuleDef {
    id: "achievements",
    variants: &[VariantDef {
        name: "grid",
        params: &[
            param("row_missing_allowed", K::Int, Some(("0", "100")), "entries a row may miss and still pay its reward"),
            param("reveal_after", K::Int, Some(("0", "100")), "entries earned in a row that reveal the next row"),
        ],
        rng: &[],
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

/// The run's programs stayed fixed (the fixed program challenge): no program edit, loadout
/// load, processor change or (328) variable edit after the run's first day, and no building, research or land
/// bought by hand (`Rules::apply` marks `program_touched`).
pub fn program_fixed(g: &GameState) -> bool {
    !g.run.program_touched
}

/// Whether the player action `a`, applied on the run's day `day`, breaks the fixed program
/// challenge (282): a program edit, loadout load, processor change or (328) variable edit
/// after the first day (day 0), or a hand purchase of a building, research or land, any day.
pub fn touches_program(a: &crate::action::Action, day: u64) -> bool {
    use crate::action::Action as A;
    match a {
        A::Buy { .. } | A::BuyLand | A::Research { .. } => true,
        A::SetProgram { .. }
        | A::EditProgram { .. }
        | A::UndoClear { .. }
        | A::SetProcessors { .. }
        | A::LoadLoadout { .. }
        | A::SetVariable { .. }
        | A::RemoveVariable { .. } => day > 0,
        _ => false,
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
/// earned, or `reveal_after` entries of the row before it earned.
pub fn row_visible(r: &Rules, g: &GameState, row: &AchievementRow) -> bool {
    let rows = &content().achievement_rows;
    let i = rows.iter().position(|x| x.id == row.id).unwrap_or(0);
    crate::visibility::shows(g, &row.reveal)
        || earned_in(g, &row.id) > 0
        || (i > 0 && i64::from(earned_in(g, &rows[i - 1].id)) >= r.p.achievements.reveal_after)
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
        .map(|w| if let WaveReward::FirstRunCredits { amount } = &w.reward { *amount } else { Fx::ZERO })
        .fold(Fx::ZERO, |a, b| a + b)
}

/// Every paid row's reward, in row order.
fn paid_rewards<'a>(r: &'a Rules, g: &'a GameState) -> impl Iterator<Item = &'static AchievementReward> + 'a {
    content().achievement_rows.iter().filter(|row| row_paid(r, g, &row.id)).map(|row| &row.reward)
}

/// Research may be flagged to complete on its own (a paid row's `auto_research`).
pub fn auto_research_open(r: &Rules, g: &GameState) -> bool {
    paid_rewards(r, g).any(|x| matches!(x, AchievementReward::AutoResearch))
}

/// Talent points the paid rows add to those the Insight held earns.
pub fn talent_points(r: &Rules, g: &GameState) -> u32 {
    paid_rewards(r, g).map(|x| if let AchievementReward::TalentPoints { count } = x { *count } else { 0 }).sum()
}

/// Credits the paid rows make a day.
pub fn credits_per_day(r: &Rules, g: &GameState) -> Fx {
    paid_rewards(r, g)
        .map(|x| if let AchievementReward::CreditsPerDay { amount } = x { *amount } else { Fx::ZERO })
        .fold(Fx::ZERO, |a, b| a + b)
}

/// The day's credits from paid rows (the Cortex's step, after the buildings): made as
/// buildings' output is, so the credit multipliers apply and it counts as earned.
pub fn day(r: &Rules, g: &mut GameState) {
    let v = credits_per_day(r, g);
    if v > Fx::ZERO {
        super::attention::produce(r, g, "achievements", super::economy::CREDITS, v);
    }
}

/// Auto-research (step 12, after the events): each flagged item not yet bought this run
/// whose purchase is allowed now (visible, prerequisites held, science and every other
/// cost on hand) is bought, in content order. Not a hand purchase.
pub fn auto_research(r: &Rules, g: &mut GameState) {
    if g.career.auto_research.is_empty() || !auto_research_open(r, g) {
        return;
    }
    for item in &content().research {
        if g.career.auto_research.contains(&item.id)
            && !g.run.research.contains(&item.id)
            && super::research::buyable(r, g, item)
        {
            let _ = super::research::buy(r, g, &item.id);
        }
    }
}

/// The `SetAutoResearch` action: flag (or unflag) a research item. Refused before a row
/// pays auto-research, and for an unknown item.
pub fn set_auto(r: &Rules, g: &mut GameState, research: &str, on: bool) -> Result<(), String> {
    if content().research_item(research).is_none() {
        return Err(format!("unknown research {research:?}"));
    }
    if !auto_research_open(r, g) {
        return Err("auto-research isn't unlocked".into());
    }
    if on {
        g.career.auto_research.insert(research.to_string());
    } else {
        g.career.auto_research.remove(research);
    }
    Ok(())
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

/// The days a run has kept the fixed program challenge (321's hands-off marker): from day 1
/// to the day being run, while it still counts (Act 2 on, programs fixed); `None` otherwise.
pub fn hands_off_days(g: &GameState) -> Option<u64> {
    (open_to_earn(g) && program_fixed(g)).then_some(g.run.day + 1)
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

fn tracks_final(g: &GameState) -> u32 {
    content().earth_tech_tracks.iter().filter(|t| super::earth_tech::final_reached(g, &t.id)).count() as u32
}

/// Completed in this timeline: a super timeline's completions carried in from the one before
/// don't count (322: its ships; 330: Conscience Vote's projects).
fn completed_here(g: &GameState, p: &Project) -> bool {
    let carried = g.saga.timeline.as_ref().and_then(|t| t.projects_carried.get(&p.id).copied()).unwrap_or(0);
    super::projects::completions(g, p) > carried
}

/// The classes Earth's yards build this timeline, and how many of them have a Ships-group
/// ship built this timeline (321); none before a timeline.
pub fn ship_classes(g: &GameState) -> (u32, u32) {
    if g.saga.timeline.is_none() {
        return (0, 0);
    }
    let open = super::earth_tech::open_ships(g);
    let built = open
        .iter()
        .filter(|kind| {
            content().projects.iter().any(|p| {
                p.is_ship()
                    && completed_here(g, p)
                    && p.rewards.iter().any(|x| matches!(x, ProjectReward::Ship { ship } if ship == *kind))
            })
        })
        .count();
    (built as u32, open.len() as u32)
}

/// A condition's standing now: (have, target, strictly above). `None` for one that only an
/// event settles (a launch's pay, a run-year's end, a wave).
pub fn standing(r: &Rules, g: &GameState, c: &C) -> Option<(Fx, Fx, bool)> {
    let whole = |n: i64| Fx::from_int(n);
    let count = |n: u32| whole(i64::from(n));
    Some(match c {
        C::ProgramEnergyInADay { at_least } => (program_energy_today(g), *at_least, false),
        C::ShippedInADay { good, at_least } => (flow(&g.run.today.shipped, good), *at_least, false),
        C::PromotesInRun { at_least } => (count(g.run.stats.promotes), count(*at_least), false),
        C::ResearchByDay { at_least, .. } => (count(g.run.stats.research_completed), count(*at_least), false),
        C::AtlasPaidInTimeline { at_least } => {
            (g.saga.timeline.as_ref().map_or(Fx::ZERO, |t| t.atlas_paid), *at_least, false)
        }
        C::ShipmentsThisRun { at_least } => (count(g.run.stats.shipments), count(*at_least), false),
        C::RunDays { days } => (whole(g.run.day as i64), whole(*days as i64), false),
        C::BuildingsByDay { at_least, .. } => {
            // In u64: a scenario's counts may sit near u32::MAX.
            let owned: u64 = g.run.buildings.values().map(|h| u64::from(h.owned) + u64::from(h.bonus)).sum();
            (whole(i64::try_from(owned).unwrap_or(i64::MAX)), count(*at_least), false)
        }
        C::ProducedInRun { resource, at_least, .. } => (flow(&g.run.stats.produced, resource), *at_least, false),
        C::DreamReliefInRun { at_least } => (g.run.stats.dream_relief, *at_least, false),
        C::DriverCargoInRun { at_least } => (g.run.stats.driver_cargo, *at_least, false),
        C::IdeologyRank { rank, axes } => (whole(kth_rank(r, g, *axes)), whole(*rank), false),
        C::ProjectsCompleted { projects } => {
            // 330: completed in this timeline, not carried into a super timeline.
            let done = projects.iter().filter_map(|id| content().project(id)).filter(|p| completed_here(g, p)).count();
            (whole(done as i64), whole(projects.len() as i64), false)
        }
        C::CreditsInTimeline { at_least } => {
            (g.saga.timeline.as_ref().map_or(Fx::ZERO, |t| t.credits_earned), *at_least, false)
        }
        C::TalentPointsSpent { at_least } => (count(super::cortex::spent(&g.career.cortex)), count(*at_least), false),
        // 327: any `classes` classes (was every open one, at least `classes`).
        C::ShipClassesBuilt { classes } => (count(ship_classes(g).0), count(*classes), false),
        C::EarthTechFinal { tracks } => (count(tracks_final(g)), count(*tracks), false),
        C::EarthTechRowsByYear { rows, .. } => (count(min_rows(g)), count(*rows), false),
        C::ShipmentRevenue { .. }
        | C::SpeculatorShareInYear { .. }
        | C::WaveWonKeepingShips { .. }
        | C::WaveWonAtRatio { .. }
        | C::WaveWonUnderCost { .. } => return None,
    })
}

/// The condition's window is still open now: a `by_day` not passed this run (the day being
/// run is `run.day + 1`, as the status bar shows it: 322), a `by_year` not passed in this
/// timeline (none before the calendar).
pub fn window_open(r: &Rules, g: &GameState, c: &C) -> bool {
    match c {
        C::BuildingsByDay { by_day, .. } | C::ResearchByDay { by_day, .. } => g.run.day < *by_day,
        C::ProducedInRun { by_day: Some(d), .. } => g.run.day < *d,
        C::EarthTechRowsByYear { by_year, .. } => super::timeline::year(r, g).is_some_and(|y| y <= *by_year),
        _ => true,
    }
}

/// Why `a` can't be earned now though it may be later, for the view: `"From Act 2"` (Act 1),
/// `"Not this run"` (a `by_day` passed, or the run broke the fixed program), `"Not this
/// timeline"` (a `by_year` passed); `None` when it still can (before the calendar a
/// `by_year` is still ahead).
pub fn closed(r: &Rules, g: &GameState, a: &Achievement) -> Option<&'static str> {
    if !open_to_earn(g) {
        return Some("From Act 2");
    }
    if let C::EarthTechRowsByYear { by_year, .. } = a.condition {
        if super::timeline::year(r, g).is_some_and(|y| y > by_year) {
            return Some("Not this timeline");
        }
    } else if !window_open(r, g, &a.condition) {
        return Some("Not this run");
    }
    (a.fixed_program && !program_fixed(g)).then_some("Not this run")
}

/// The entry may be earned now, whatever its condition: Act 2 on, and a fixed program
/// challenge only in a run still fixed.
fn may_earn(g: &GameState, a: &Achievement) -> bool {
    open_to_earn(g) && (!a.fixed_program || program_fixed(g))
}

/// A condition the day's end (or a launch) settles holds now.
fn holds(r: &Rules, g: &GameState, a: &Achievement) -> bool {
    // The cheap gates first (305): a standing may read every track.
    if !may_earn(g, a) || !window_open(r, g, &a.condition) {
        return false;
    }
    let Some((have, need, strict)) = standing(r, g, &a.condition) else { return false };
    // The check runs before the day's increment, so the day being run counts (as a quest's
    // `days_survived`): the view's full "365 / 365" bar is earned that day (292).
    let have = if matches!(a.condition, C::RunDays { .. }) { have + Fx::ONE } else { have };
    if strict {
        have > need
    } else {
        have >= need
    }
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
    check_some(r, g);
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

fn check_some(r: &Rules, g: &mut GameState) {
    // Those unearned as each is reached: `earn` adds only its own (305: no list every day).
    for a in &content().achievements {
        if !g.career.achievements.contains(&a.id) && holds(r, g, a) {
            earn(r, g, a);
        }
    }
}

/// At a launch of `good`: its pay, then every other condition a standing settles (a launch moves the
/// day's shipped cargo, the run's shipments and credits).
pub fn on_shipment(r: &Rules, g: &mut GameState, good: &str, revenue: Fx) {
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
    check_some(r, g);
}

/// What a fleet of these ship types cost in ship points (the battle config's `cost`).
pub fn fleet_cost<'a>(kinds: impl IntoIterator<Item = &'a String>) -> Fx {
    let cfg = &crate::battle::shipped().cfg;
    kinds.into_iter().fold(Fx::ZERO, |s, k| s + cfg.ships.iter().find(|x| &x.id == k).map_or(Fx::ZERO, |x| x.cost))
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
/// fight): wave `wave`, `won` or not; `first_fleet` the ships that met wave 1.
pub fn on_wave(r: &Rules, g: &mut GameState, wave: u32, won: bool, first_fleet: &[String]) {
    let Some(f) = g.saga.timeline.as_ref().and_then(|t| t.battle.fights.last()).cloned() else { return };
    let ratio = wave_ratio(r, &f);
    let kept = ships_kept(&f);
    for a in &content().achievements {
        if g.career.achievements.contains(&a.id) || !may_earn(g, a) {
            continue;
        }
        let met = won
            && match &a.condition {
                C::WaveWonUnderCost { wave: w, cost_at_most } => *w == wave && fleet_cost(first_fleet) <= *cost_at_most,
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
