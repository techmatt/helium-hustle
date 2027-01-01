//! The view's boredom forecast (643): `boredom::forecast` with its labels, its year and the chart's past.

use serde::Serialize;

use crate::fx::Fx;
use crate::modules::{boredom, economy, timeline};
use crate::rules::Rules;
use crate::state::GameState;

/// One source's row in the forecast's table.
#[derive(Debug, Clone, Serialize)]
pub struct ForecastRow {
    /// A breakdown's source key (`growth`, `command:<id>`, ...).
    pub source: String,
    pub label: String,
    /// Boredom a day as the forecast counts it, signed: growth as of the next day, the rest their mean
    /// over the last days.
    pub per_day: Fx,
    /// What it really took off a day, when boredom was too low for all of it; `None` otherwise.
    pub taken: Option<Fx>,
}

/// The next step up of boredom's growth.
#[derive(Debug, Clone, Serialize)]
pub struct ForecastStep {
    pub day: u64,
    pub rate: Fx,
    /// Each later year's factor on the growth, when what comes after it is the yearly escalation.
    pub per_year: Option<Fx>,
}

/// When boredom retires this run at today's pace (`boredom::forecast`).
#[derive(Debug, Clone, Serialize)]
pub struct ForecastView {
    /// The days until it does, and the calendar year then; `None` when the swarm arrives first.
    pub days: Option<u64>,
    pub year: Option<i64>,
    pub cap: Fx,
    /// What is left to the cap.
    pub left: Fx,
    /// Largest first, what adds before what removes.
    pub rows: Vec<ForecastRow>,
    pub net: Fx,
    pub net_at_end: Fx,
    /// (run day, boredom) of the run so far, to now.
    pub past: Vec<(u64, Fx)>,
    /// (run day, boredom) where the line ahead bends, from now to its last day.
    pub ahead: Vec<(u64, Fx)>,
    pub next: Option<ForecastStep>,
}

pub(super) fn forecast(r: &Rules, g: &GameState) -> Option<ForecastView> {
    let f = boredom::forecast(r, g)?;
    let now = g.amount(economy::BOREDOM);
    let cap = boredom::cap(r, g)?;
    let today = g.saga.timeline.as_ref()?.day;
    let mut rows: Vec<ForecastRow> = f
        .sources
        .into_iter()
        .filter(|s| s.per_day != Fx::ZERO)
        .map(|s| ForecastRow {
            label: super::breakdown::source_label(g, &s.source),
            taken: (s.taken != s.per_day).then_some(s.taken),
            source: s.source,
            per_day: s.per_day,
        })
        .collect();
    rows.sort_by_key(|x| (x.per_day < Fx::ZERO, std::cmp::Reverse(x.per_day.max(-x.per_day))));
    let line = &g.run.boredom_line;
    let mut past: Vec<(u64, Fx)> =
        line.points.iter().enumerate().map(|(i, &b)| (line.from + i as u64 * line.step, b)).collect();
    past.push((g.run.day, now));
    Some(ForecastView {
        days: f.days,
        year: f.days.map(|d| timeline::year_of(r, today + d)),
        cap,
        left: cap.saturating_sub(now).max(Fx::ZERO),
        rows,
        net: f.net,
        net_at_end: f.net_at_end,
        past,
        ahead: f.ahead,
        next: f.next.map(|s| ForecastStep { day: s.day, rate: s.rate, per_year: s.per_year }),
    })
}
