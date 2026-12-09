//! **achievements**: the achievements grid (282, Matt's Dec 7 design): rows of entries, each
//! earned once a career; a row pays its reward once all but `row_missing_allowed` of its
//! entries are earned (docs/rules/achievements.md).

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{
    content, Achievement, AchievementCondition as C, AchievementReward, AchievementRow, WaveAchievement, WaveReward,
    AXES,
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
/// load or processor change after the run's first day, and no building, research or land
/// bought by hand (`Rules::apply` marks `program_touched`).
pub fn program_fixed(g: &GameState) -> bool {
    !g.run.program_touched
}

/// Whether the player action `a`, applied on the run's day `day`, breaks the fixed program
/// challenge (282): a program edit, loadout load or processor change after the first day
/// (day 0), or a hand purchase of a building, research or land, any day.
pub fn touches_program(a: &crate::action::Action, day: u64) -> bool {
    use crate::action::Action as A;
    match a {
        A::Buy { .. } | A::BuyLand | A::Research { .. } => true,
        A::SetProgram { .. } | A::EditProgram { .. } | A::SetProcessors { .. } | A::LoadLoadout { .. } => day > 0,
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
pub fn waves_earned(g: &GameState) -> impl Iterator<Item = &'static WaveAchievement> + '_ {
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
            && super::research::blocker(r, g, item).is_none()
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

/// A condition's standing now: (have, target, strictly above). `None` for one that only an
/// event settles (a launch's pay or demand, a wave won under a cost).
pub fn standing(r: &Rules, g: &GameState, c: &C) -> Option<(Fx, Fx, bool)> {
    let whole = |n: i64| Fx::from_int(n);
    Some(match c {
        C::ProducedInADay { resource, at_least } => (flow(&g.run.today.produced, resource), *at_least, false),
        C::ConsumedInADay { resource, more_than } => (flow(&g.run.today.consumed, resource), *more_than, true),
        C::ShippedInADay { good, at_least } => (flow(&g.run.today.shipped, good), *at_least, false),
        C::ShipmentsThisRun { at_least } => {
            (whole(i64::from(g.run.stats.shipments)), whole(i64::from(*at_least)), false)
        }
        C::RunDays { days } => (whole(g.run.day as i64), whole(*days as i64), false),
        C::BuildingsByDay { at_least, .. } => {
            // In u64: a scenario's counts may sit near u32::MAX.
            let owned: u64 = g.run.buildings.values().map(|h| u64::from(h.owned) + u64::from(h.bonus)).sum();
            (whole(i64::try_from(owned).unwrap_or(i64::MAX)), whole(i64::from(*at_least)), false)
        }
        C::Stockpile { resource, at_least, .. } => (g.amount(resource), *at_least, false),
        C::StockpileAll { resources, at_least } => {
            let least = resources.iter().map(|x| g.amount(x)).min().unwrap_or(Fx::ZERO);
            (least, *at_least, false)
        }
        C::ProducedInRun { resource, at_least, .. } => (flow(&g.run.stats.produced, resource), *at_least, false),
        C::DreamReliefInRun { at_least } => (g.run.stats.dream_relief, *at_least, false),
        C::DriverCargoInRun { at_least } => (g.run.stats.driver_cargo, *at_least, false),
        C::IdeologyRank { rank, axes } => (whole(kth_rank(r, g, *axes)), whole(*rank), false),
        C::CreditsInTimeline { at_least } => {
            (g.saga.timeline.as_ref().map_or(Fx::ZERO, |t| t.credits_earned), *at_least, false)
        }
        C::FleetStrength { at_least } | C::WaveMetWithStrength { at_least, .. } => {
            (super::scouts::fleet_strength(r, g), *at_least, false)
        }
        C::ShipyardOutput { at_least } => (super::scouts::points_per_year(r, g), *at_least, false),
        C::EarthTechFinal { tracks } => (whole(i64::from(tracks_final(g))), whole(i64::from(*tracks)), false),
        C::EarthTechRowsByYear { rows, .. } => (whole(i64::from(min_rows(g))), whole(i64::from(*rows)), false),
        C::ShipmentRevenue { .. } | C::ShipmentDemand { .. } | C::WaveWonUnderCost { .. } => return None,
    })
}

/// The condition's window is still open now: a `by_day` not passed this run, a `by_year`
/// not passed in this timeline (none before the calendar).
pub fn window_open(r: &Rules, g: &GameState, c: &C) -> bool {
    match c {
        C::BuildingsByDay { by_day, .. } => g.run.day <= *by_day,
        C::Stockpile { by_day: Some(d), .. } | C::ProducedInRun { by_day: Some(d), .. } => g.run.day <= *d,
        C::EarthTechRowsByYear { by_year, .. } => super::timeline::year(r, g).is_some_and(|y| y <= *by_year),
        _ => true,
    }
}

/// Why `a` can't be earned now though it may be later, for the view: `"Not this run"` (a
/// `by_day` passed, or the run broke the fixed program), `"Not this timeline"` (a `by_year`
/// passed); `None` when it still can (before the calendar a `by_year` is still ahead).
pub fn closed(r: &Rules, g: &GameState, a: &Achievement) -> Option<&'static str> {
    if let C::EarthTechRowsByYear { by_year, .. } = a.condition {
        if super::timeline::year(r, g).is_some_and(|y| y > by_year) {
            return Some("Not this timeline");
        }
    } else if !window_open(r, g, &a.condition) {
        return Some("Not this run");
    }
    (a.fixed_program && !program_fixed(g)).then_some("Not this run")
}

/// A condition the day's end (or a launch) settles holds now.
fn holds(r: &Rules, g: &GameState, a: &Achievement) -> bool {
    // An arrival wave's conditions are settled only at the wave (`on_wave`).
    if matches!(a.condition, C::WaveMetWithStrength { .. }) {
        return false;
    }
    // The cheap gates first (305): a standing may read the fleet or every track.
    if !window_open(r, g, &a.condition) || (a.fixed_program && !program_fixed(g)) {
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

/// End of tick (step 13), and after every launch: every condition a standing settles.
pub fn check(r: &Rules, g: &mut GameState) {
    check_some(r, g, true);
}

/// `check`, with the stock conditions only when `stock`: a launch inside the tick comes
/// before the clamp, while the day's output past a cap is still on hand.
fn check_some(r: &Rules, g: &mut GameState, stock: bool) {
    // Those unearned as each is reached: `earn` adds only its own (305: no list every day).
    for a in &content().achievements {
        if g.career.achievements.contains(&a.id) {
            continue;
        }
        if !stock && matches!(a.condition, C::Stockpile { .. } | C::StockpileAll { .. }) {
            continue;
        }
        if holds(r, g, a) {
            earn(r, g, a);
        }
    }
}

/// At a launch: its pay and the good's demand just before it, then every other condition
/// but the stock ones (a launch moves the day's shipped cargo, the run's shipments and
/// credits; stock waits for the day's end, after the clamp).
pub fn on_shipment(r: &Rules, g: &mut GameState, revenue: Fx, demand: Fx) {
    for a in &content().achievements {
        if g.career.achievements.contains(&a.id) {
            continue;
        }
        let met = match &a.condition {
            C::ShipmentRevenue { at_least } => revenue >= *at_least,
            C::ShipmentDemand { more_than } => demand > *more_than,
            _ => continue,
        };
        if met && (!a.fixed_program || program_fixed(g)) {
            earn(r, g, a);
        }
    }
    check_some(r, g, false);
}

/// What a fleet of these ship types cost in ship points (the battle config's `cost`).
pub fn fleet_cost<'a>(kinds: impl IntoIterator<Item = &'a String>) -> Fx {
    let cfg = &crate::battle::shipped().cfg;
    kinds.into_iter().fold(Fx::ZERO, |s, k| s + cfg.ships.iter().find(|x| &x.id == k).map_or(Fx::ZERO, |x| x.cost))
}

/// After an arrival wave is fought (`arrival::fight`): wave `wave` met by a fleet of
/// strength `strength`, `won` or not; `first_fleet` the ships that met wave 1.
pub fn on_wave(r: &Rules, g: &mut GameState, wave: u32, strength: Fx, won: bool, first_fleet: &[String]) {
    for a in &content().achievements {
        if g.career.achievements.contains(&a.id) {
            continue;
        }
        let met = match &a.condition {
            C::WaveMetWithStrength { wave: w, at_least } => *w == wave && strength >= *at_least,
            C::WaveWonUnderCost { wave: w, cost_at_most } => {
                *w == wave && won && fleet_cost(first_fleet) <= *cost_at_most
            }
            _ => continue,
        };
        if met && (!a.fixed_program || program_fixed(g)) {
            earn(r, g, a);
        }
    }
}
