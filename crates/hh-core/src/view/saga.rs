//! The later acts' part of the view (docs/rules/timeline.md): the calendar
//! and the swarm's arrival, the timeline records and the last fall's summary,
//! the vault and the ending (Earth Tech: `view::earth_tech`).

use serde::Serialize;
use std::collections::BTreeMap;

use crate::content::AXES;
use crate::fx::Fx;
use crate::modules::timeline::Record;
use crate::modules::{career, timeline};
use crate::rules::Rules;
use crate::state::{GameState, Timeline, TimelineEnd};
use crate::view::Shown;

#[derive(Debug, Clone, Serialize)]
pub struct SagaView {
    /// The swarm is revealed: the calendar shows.
    pub revealed: bool,
    pub timeline: Shown<Option<Timeline>>,
    /// Calendar days left to the swarm (`None` before the discovery, the Telescope's).
    pub days_left: Option<u64>,
    /// The calendar year now, and the swarm's arrival year (`None` before the reveal).
    pub year: Option<i64>,
    pub arrival_year: Option<i64>,
    /// The arrival's day in its year, 1-based (258: the Countdown's date line).
    pub arrival_day: Option<u64>,
    /// The calendar's first year (calendar day 0; Act 1 spans it to `act2_year`).
    pub start_year: i64,
    /// The year every timeline starts in (Act 1, uncounted, spans the years before).
    pub act2_year: i64,
    /// Days in a calendar year.
    pub days_per_year: i64,
    /// Calendar years a retirement costs (its gap).
    pub retire_years: Fx,
    /// This timeline so far (from its start; timeline 1's, the reveal): credits earned
    /// and each axis's investment.
    pub credits_earned: Fx,
    pub invested: BTreeMap<String, Fx>,
    /// The timeline records passed down (all zero, effects 1, before the first end).
    pub records: Shown<RecordsView>,
    /// The last timeline's end against the one before it (`None` before the first end).
    pub last_end: Shown<Option<EndSummary>>,
    pub ended: u32,
    pub victory: bool,
    pub history: Shown<Vec<TimelineEnd>>,
    pub vault_open: bool,
    pub vault: BTreeMap<String, Fx>,
    /// Tachyon on hand this run (what Deposit would move).
    pub tachyon_here: Fx,
    /// Why Deposit can't apply now (`None`: it can).
    pub deposit_blocker: Option<String>,
    pub super_tachyon: Fx,
    /// Why Begin Super Timeline can't apply now (`None`: it can).
    pub super_blocker: Option<String>,
    /// The calendar year a retirement now would come back online in (its gap stops on the
    /// arrival's eve; `None` when no retirement is possible or before the reveal).
    pub back_online_year: Option<i64>,
    /// Each chronicle pin's name and what it opened (243), keyed `kind:id`, for this
    /// timeline's and every past one's.
    pub pins: Shown<BTreeMap<String, PinInfo>>,
    /// The chart's figures now (243): the Timeline view's live point.
    pub chart_now: Shown<Option<crate::state::Sample>>,
    /// (489) How each record's bonus grows or levels off, for its hover.
    pub record_hints: Shown<RecordHints>,
}

/// (489) How each timeline record's bonus grows, from the params (docs/rules/timeline-records.md):
/// the credits' without end (550), the rest leveling off. The Insight record's share is a plain one.
#[derive(Debug, Clone, Serialize)]
pub struct RecordHints {
    pub credits: String,
    pub axis: String,
    pub earth_tech: String,
}

fn record_hints(r: &Rules) -> RecordHints {
    use super::numbers::{grouped, hundredths as two};
    let p = &r.p.timeline;
    let percent = |x: Fx| two(x.mul_int(100));
    let half = Fx::ONE.mul_ratio(1, 2);
    // The cut as the page shows a record's (528): a whole percent less.
    let cut = |rank: i64| {
        let factor = Fx::ONE / (Fx::ONE + p.record_cross_per_rank.mul_int(rank));
        (Fx::ONE - factor).mul_int(100).round_whole().floor_int()
    };
    RecordHints {
        credits: {
            let at = |times: i64| {
                let value = p.record_credit_scale.mul_int(times);
                let mult = timeline::credit_mult_for(r, &Record { value, ..Default::default() });
                (grouped(value.floor_int()), two(mult))
            };
            let ((few, low), (many, high)) = (at(1), at(10));
            format!(
                "This bonus never levels off, but each credit adds a little less than the one before. Before the bonus for waves won, {few} credits made in a timeline give ×{low}, and {many} give ×{high}. The credits counted leave out this bonus itself, so playing the same timeline again doesn't raise it."
            )
        },
        axis: format!(
            "This bonus levels off. Before the bonus for waves won, a rank 5 record gives {}% less, a rank 10 one {}% less, and each further rank helps less.",
            cut(5),
            cut(10),
        ),
        earth_tech: format!(
            "This bonus levels off. Before the bonus for waves won, {} Earth Tech made in a timeline gives {}%, and no amount gives more than {}%.",
            grouped(p.record_focus_half.floor_int()),
            percent(p.record_focus_max * half),
            percent(p.record_focus_max),
        ),
    }
}

/// A milestone pin's display (243): its name and what it opened.
#[derive(Debug, Clone, Serialize)]
pub struct PinInfo {
    pub name: String,
    pub opened: String,
    /// What it does, as the card's effect lines (292: 289 cut the prose to what the lines
    /// can't say, so `opened` alone said little or nothing).
    pub effects: Vec<super::effects::EffectGroup>,
}

/// A pin's name and what it opened, from its log kind and id.
fn pin_info(r: &Rules, g: &GameState, kind: &str, id: &str) -> PinInfo {
    use super::effects as fx_lines;
    let c = crate::content::content();
    let none = || (id.to_string(), String::new(), Vec::new());
    let (name, opened, effects) = match kind {
        "earth_tech" => match c.earth_tech_any(id) {
            Some((_, Some(part))) => {
                (part.name.clone(), part.description.clone(), fx_lines::tech_now(r, g, &part.effects, Some(&part.id)))
            }
            // A "Pick one" row's pin: its pick has a pin of its own.
            Some((t, None)) if t.parts.is_some() => (t.name.clone(), String::new(), Vec::new()),
            Some((t, None)) => {
                (t.name.clone(), t.description.clone(), fx_lines::tech_now(r, g, &t.effects, Some(&t.id)))
            }
            None => none(),
        },
        "quest" => c.event(id).map_or_else(none, |e| (e.title.clone(), e.goal.clone(), Vec::new())),
        "research" => {
            c.research_item(id).map_or_else(none, |x| (x.name.clone(), x.description.clone(), fx_lines::research(x)))
        }
        "project" => c
            .project(id)
            .map_or_else(none, |x| (x.name.clone(), x.description.clone(), fx_lines::project_now(r, g, x, 1))),
        "scouts" => {
            // `wave_W_N`: flight W brought N scouts (355: "flight" in the text, the id unchanged).
            let mut it = id.trim_start_matches("wave_").split('_');
            let w = it.next().unwrap_or("?");
            let n = it.next().unwrap_or("?");
            (format!("Scout flight {w}"), format!("{n} scout{}", if n == "1" { "" } else { "s" }), Vec::new())
        }
        _ => none(),
    };
    PinInfo { name, opened, effects }
}

/// The timeline records and what each does now. Each record (`timeline::Record`) carries its
/// raw measure, the timeline it comes from, that timeline's waves won and wave bonus (324).
#[derive(Debug, Clone, Serialize)]
pub struct RecordsView {
    /// The credits record, and the multiplier on every credit.
    pub credits: Record,
    pub credit_mult: Fx,
    pub axes: Vec<AxisRecord>,
    /// The Insight record, and what a new timeline starts with (`insight_carry` of it, times
    /// its wave bonus; cortex.md).
    pub insight: Record,
    pub insight_carry: Fx,
    /// (532) What raises that share, by name: `insight_carry_mult`'s live sources.
    pub insight_carry_from: Vec<super::Factor>,
    pub insight_start: Fx,
    /// The Earth Tech record, and the base control (Focus share) it gives every later
    /// timeline (246, earth_tech.md).
    pub earth_tech: Record,
    pub focus_base: Fx,
    /// `record_wave_bonus`: each wave won adds this to its timeline's wave bonus (324).
    pub wave_step: Fx,
}

#[derive(Debug, Clone, Serialize)]
pub struct AxisRecord {
    pub axis: &'static str,
    /// The axis's investment record (positive investment in one timeline), as a rank.
    pub invested: Record,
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
    /// The arrival waves it won, and its wave bonus on each record it holds (324).
    pub waves: u32,
    pub wave_bonus: Fx,
    pub before: RecordsView,
    pub after: RecordsView,
    /// Each arrival wave it fought, summed up (273, `battle_summary`), as `end.battles`.
    pub battle_summaries: Vec<super::BattleSummary>,
}

fn records_view(r: &Rules, g: &GameState, rec: &timeline::Records) -> RecordsView {
    let axes = AXES
        .iter()
        .map(|&a| {
            let invested = rec.invested.get(a).cloned().unwrap_or_default();
            let rank = timeline::record_rank_for(r, invested.value);
            let cross_factor = timeline::cross_factor_for(r, &invested);
            AxisRecord { axis: a, invested, rank, cross_factor }
        })
        .collect();
    RecordsView {
        credit_mult: timeline::credit_mult_for(r, &rec.credits),
        credits: rec.credits.clone(),
        axes,
        insight_carry: crate::modules::cortex::carry_share(r, g),
        insight_carry_from: crate::modifiers::modifier_sources(r, g, crate::modules::cortex::CARRY_KEY)
            .into_iter()
            .map(|(s, value)| super::Factor { label: s.label(), value, add: false })
            .collect(),
        insight_start: crate::modules::cortex::carry_for(r, g, &rec.insight),
        insight: rec.insight.clone(),
        focus_base: timeline::focus_base_for(r, &rec.earth_tech),
        earth_tech: rec.earth_tech.clone(),
        wave_step: r.p.timeline.record_wave_bonus,
    }
}

/// `skip`: the sim players' view (`view::Shown`), without the copies no sim player reads.
pub fn build(r: &Rules, g: &GameState, skip: bool) -> SagaView {
    let s = &g.saga;
    let n = s.history.len();
    let last_end = Shown::new(skip, "saga.last_end", || {
        s.history.last().map(|end| EndSummary {
            end: end.clone(),
            prior: n.checked_sub(2).map(|i| s.history[i].clone()),
            waves: timeline::waves_won(end),
            wave_bonus: timeline::wave_bonus(r, timeline::waves_won(end)),
            // What it did start with: the carry's share may have risen since (532).
            before: RecordsView {
                insight_start: end.insight_start,
                ..records_view(r, g, &timeline::records_of(r, g, n - 1))
            },
            after: records_view(r, g, &timeline::records(r, g)),
            battle_summaries: end.battles.iter().map(|f| super::battle_summary(r, f)).collect(),
        })
    });
    let dpy = r.p.economy.days_per_year;
    SagaView {
        revealed: s.timeline.is_some(),
        timeline: Shown::new(skip, "saga.timeline", || s.timeline.clone()),
        days_left: s.timeline.as_ref().map(|t| t.arrival.saturating_sub(t.day)),
        year: timeline::year(r, g),
        arrival_year: s.timeline.as_ref().map(|t| timeline::year_of(r, t.arrival)),
        arrival_day: s
            .timeline
            .as_ref()
            .map(|t| t.arrival - timeline::day_of_year(r, timeline::year_of(r, t.arrival)) + 1),
        start_year: r.p.timeline.start_year,
        act2_year: r.p.timeline.act2_year,
        days_per_year: dpy,
        retire_years: Fx::from_int(career::gap_len(r, g) as i64) / Fx::from_int(dpy),
        credits_earned: s.timeline.as_ref().map_or(Fx::ZERO, |t| t.credits_earned),
        invested: s.timeline.as_ref().map(|t| t.invested.clone()).unwrap_or_default(),
        records: Shown::new(skip, "saga.records", || records_view(r, g, &timeline::records(r, g))),
        last_end,
        ended: s.ended,
        victory: s.victory,
        history: Shown::new(skip, "saga.history", || (*s.history).clone()),
        vault_open: timeline::vault_open(g),
        vault: s.vault.clone(),
        tachyon_here: g.amount(timeline::TACHYON),
        deposit_blocker: timeline::deposit_blocker(g, timeline::TACHYON),
        super_tachyon: r.p.timeline.super_tachyon,
        super_blocker: timeline::super_blocker(r, g),
        back_online_year: s
            .timeline
            .as_ref()
            .filter(|_| crate::modules::career::retire_blocker(g).is_none())
            .map(|t| timeline::year_of(r, t.day + career::gap_passes(r, g))),
        pins: Shown::new(skip, "saga.pins", || {
            s.timeline
                .iter()
                .map(|t| &t.chronicle)
                .chain(s.history.iter().map(|h| &h.chronicle))
                .flat_map(|c| c.pins.iter())
                .map(|p| (format!("{}:{}", p.kind, p.id), pin_info(r, g, &p.kind, &p.id)))
                .collect()
        }),
        chart_now: Shown::new(skip, "saga.chart_now", || crate::chronicle::sample_now(r, g, true)),
        record_hints: Shown::new(skip, "saga.record_hints", || record_hints(r)),
    }
}
