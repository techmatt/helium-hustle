//! The later acts' part of the view (docs/rules/timeline.md): the calendar
//! and the swarm's arrival, the timeline records and the last fall's summary,
//! Earth techs, the reset plan, the vault and the ending.

use serde::Serialize;
use std::collections::BTreeMap;

use crate::content::{content, AXES};
use crate::fx::Fx;
use crate::modules::timeline;
use crate::rules::Rules;
use crate::state::{GameState, Timeline, TimelineEnd};

#[derive(Debug, Clone, Serialize)]
pub struct SagaView {
    /// The swarm is revealed: the calendar shows.
    pub revealed: bool,
    pub timeline: Option<Timeline>,
    /// Calendar days left to the swarm (`None` before the discovery, 1.6).
    pub days_left: Option<u64>,
    /// The calendar year now, and the swarm's arrival year (`None` before the reveal).
    pub year: Option<i64>,
    pub arrival_year: Option<i64>,
    /// The calendar's first year (every later timeline starts on its first
    /// day) and Act 2's in timeline 1 (Act 1 fills the years before it).
    pub start_year: i64,
    pub act2_year: i64,
    /// Days in a calendar year.
    pub days_per_year: i64,
    /// Calendar years a retirement costs (its gap).
    pub retire_years: Fx,
    /// This timeline so far: credits earned and each axis's investment.
    pub credits_earned: Fx,
    pub invested: BTreeMap<String, Fx>,
    /// The timeline records passed down (all zero, effects 1, before the first end).
    pub records: RecordsView,
    /// The last timeline's end against the one before it (`None` before the first end).
    pub last_end: Option<EndSummary>,
    /// Earth Tech to spend.
    pub science: Fx,
    pub ended: u32,
    pub repelled: u32,
    pub entangled: bool,
    pub victory: bool,
    pub techs: Vec<TechView>,
    pub history: Vec<TimelineEnd>,
    pub reset_plan_open: bool,
    /// Program tab -> loadout slot.
    pub reset_plan: BTreeMap<u32, u32>,
    pub vault_open: bool,
    pub vault: BTreeMap<String, Fx>,
    /// Tachyon on hand this run (what Deposit would move).
    pub tachyon_here: Fx,
    /// Why Deposit can't apply now (`None`: it can).
    pub deposit_blocker: Option<String>,
    pub super_tachyon: Fx,
    /// Why Begin Super Timeline can't apply now (`None`: it can).
    pub super_blocker: Option<String>,
}

/// The timeline records and what each does now.
#[derive(Debug, Clone, Serialize)]
pub struct RecordsView {
    /// The best timeline's credits earned, and the multiplier on every credit.
    pub credits: Fx,
    pub credit_mult: Fx,
    /// The credit multiplier's ceiling (1 + `record_credit_bonus`).
    pub credit_mult_max: Fx,
    pub axes: Vec<AxisRecord>,
    pub rank_max: i64,
    /// The most Insight one timeline ended with, and what a new timeline starts with
    /// (`insight_carry` of it; cortex.md).
    pub insight: Fx,
    pub insight_carry: Fx,
    pub insight_start: Fx,
}

#[derive(Debug, Clone, Serialize)]
pub struct AxisRecord {
    pub axis: &'static str,
    /// The most positive investment in the axis in one timeline, as a rank.
    pub invested: Fx,
    pub rank: i64,
    /// The factor on the Fund cross-penalty this axis takes.
    pub cross_factor: Fx,
}

/// The timeline summary (216): the last ended timeline against the one before
/// it, and the records before and after its end.
#[derive(Debug, Clone, Serialize)]
pub struct EndSummary {
    pub end: TimelineEnd,
    /// The timeline before it (`None` for the first).
    pub prior: Option<TimelineEnd>,
    pub before: RecordsView,
    pub after: RecordsView,
}

#[derive(Debug, Clone, Serialize)]
pub struct TechView {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub cost: Fx,
    pub scope: &'static str,
    pub requires: Option<&'static str>,
    pub held: bool,
    /// Timeline ends it still survives (`None` if not held or kept for good).
    pub ends_left: Option<u32>,
    /// Why it can't be bought now (`None`: buyable).
    pub blocker: Option<String>,
}

fn records_view(r: &Rules, rec: &timeline::Records) -> RecordsView {
    let p = &r.p.timeline;
    let axes = AXES
        .iter()
        .map(|&a| {
            let invested = rec.invested.get(a).copied().unwrap_or(Fx::ZERO);
            let rank = timeline::record_rank_for(r, invested);
            AxisRecord { axis: a, invested, rank, cross_factor: timeline::cross_factor_at(r, rank) }
        })
        .collect();
    RecordsView {
        credits: rec.credits,
        credit_mult: timeline::credit_mult_for(r, rec.credits),
        credit_mult_max: Fx::ONE + p.record_credit_bonus,
        axes,
        rank_max: p.record_rank_max,
        insight: rec.insight,
        insight_carry: r.p.cortex.timeline_carry,
        insight_start: crate::modules::cortex::carry_for(r, rec.insight),
    }
}

pub fn build(r: &Rules, g: &GameState) -> SagaView {
    let s = &g.saga;
    let n = s.history.len();
    let last_end = s.history.last().map(|end| EndSummary {
        end: end.clone(),
        prior: n.checked_sub(2).map(|i| s.history[i].clone()),
        before: records_view(r, &timeline::records_of(g, n - 1)),
        after: records_view(r, &timeline::records(g)),
    });
    let dpy = r.p.economy.days_per_year;
    // A tech shows once its quest is done (or held): nothing upcoming is
    // telegraphed, so Act 3's draft techs stay out of Act 2's Earth Lab (219).
    let techs = content()
        .earth_tech
        .iter()
        .filter(|t| s.techs.contains_key(&t.id) || t.requires.as_ref().is_none_or(|q| g.career.completed_quests.contains(q)))
        .map(|t| {
            let left = s.techs.get(&t.id).copied();
            TechView {
                id: &t.id,
                name: &t.name,
                description: &t.description,
                cost: t.cost,
                scope: &t.scope,
                requires: t.requires.as_deref(),
                held: left.is_some(),
                ends_left: left.filter(|&l| l != u32::MAX),
                blocker: timeline::tech_blocker(g, &t.id),
            }
        })
        .collect();
    SagaView {
        revealed: s.timeline.is_some(),
        timeline: s.timeline.clone(),
        days_left: s.timeline.as_ref().map(|t| t.arrival.saturating_sub(t.day)),
        year: timeline::year(r, g),
        arrival_year: s.timeline.as_ref().map(|t| timeline::year_of(r, t.arrival)),
        start_year: r.p.timeline.start_year,
        act2_year: r.p.timeline.act2_year,
        days_per_year: dpy,
        retire_years: Fx::from_int(r.p.career.gap_days as i64) / Fx::from_int(dpy),
        credits_earned: g.career.lifetime.credits_earned.saturating_add(g.run.stats.credits_earned),
        invested: g.career.invested.clone(),
        records: records_view(r, &timeline::records(g)),
        last_end,
        science: s.science,
        ended: s.ended,
        repelled: s.repelled,
        entangled: s.entangled,
        victory: s.victory,
        techs,
        history: s.history.clone(),
        reset_plan_open: timeline::has_feature(g, "reset_plan"),
        reset_plan: s.reset_plan.clone(),
        vault_open: timeline::has_feature(g, "vault"),
        vault: s.vault.clone(),
        tachyon_here: g.amount(timeline::TACHYON),
        deposit_blocker: timeline::deposit_blocker(g, timeline::TACHYON),
        super_tachyon: r.p.timeline.super_tachyon,
        super_blocker: if s.timeline.is_some() {
            timeline::super_blocker(r, g)
        } else {
            Some("super timeline: the swarm is not revealed yet".into())
        },
    }
}
