//! The timeline chronicle (243): what the Timeline view draws of each timeline, its runs
//! and gaps, its chart's samples and its milestones. Display only: no rule reads it, and
//! nothing here draws on a random stream or changes play. Timeline 1's Act 1 has no
//! calendar, so its runs and pins are dated in the career's own days (runs and gaps) and
//! kept in `Career::act1` until the reveal hands them to timeline 1.

use crate::battle;
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::{Chronicle, GameState, PinMark, RunMark, Sample, When};

/// The log kinds that pin a milestone (a scout pins only its wave's arrival).
fn pins(kind: &str, id: &str) -> bool {
    matches!(kind, "earth_tech" | "quest" | "research" | "project") || (kind == "scouts" && id.starts_with("wave_"))
}

/// Now on the bar: the calendar day, or before the reveal Act 1's day (the career's days
/// in runs and gaps so far).
pub fn now(g: &GameState) -> When {
    match &g.saga.timeline {
        Some(t) => When { day: t.day, act1: false },
        None => When { day: g.career.lifetime.days + g.career.gap_days + g.run.day, act1: true },
    }
}

fn book(g: &mut GameState) -> &mut Chronicle {
    match g.saga.timeline.as_mut() {
        Some(t) => &mut t.chronicle,
        None => &mut g.career.act1,
    }
}

/// A log entry (`GameState::note`): a milestone kind pins it.
pub fn note(g: &mut GameState, kind: &str, id: &str) {
    if pins(kind, id) {
        let at = now(g);
        book(g).pins.push(PinMark { at, kind: kind.to_string(), id: id.to_string() });
    }
}

/// A chart sample now (a timeline only: Act 1 has no chart). `ideology`: the run's
/// scores (false inside a gap, where no run plays).
fn sample(g: &mut GameState, ideology: bool) {
    let Some(s) = sample_now(g, ideology) else { return };
    let book = &mut g.saga.timeline.as_mut().expect("checked above").chronicle;
    // One sample a day at most: a later one the same day replaces it.
    if book.samples.last().is_some_and(|l| l.day == s.day) {
        book.samples.pop();
    }
    book.samples.push(s);
}

/// The chart's figures now (`None` before the reveal); the view's live point too.
pub fn sample_now(g: &GameState, ideology: bool) -> Option<Sample> {
    let t = g.saga.timeline.as_ref()?;
    let cfg = &battle::shipped().cfg;
    Some(Sample {
        day: t.day,
        earth_tech: t.earth_tech.tracks.values().fold(Fx::ZERO, |a, v| a.saturating_add(*v)),
        fleet: t
            .swarm
            .ships
            .iter()
            .filter_map(|w| cfg.ship(&w.kind).map(|s| s.cost))
            .fold(Fx::ZERO, |a, v| a.saturating_add(v)),
        credits: t.credits_earned,
        ideology: if ideology { g.run.ideology.clone() } else { Default::default() },
    })
}

/// The calendar has moved a day (a played day, or a gap's): a sample on each year's
/// first day.
pub fn day(r: &Rules, g: &mut GameState, in_gap: bool) {
    let Some(t) = g.saga.timeline.as_ref() else { return };
    if t.day % r.p.economy.days_per_year as u64 == 0 {
        sample(g, !in_gap);
    }
}

/// A run starts (the end of `career::new_run`): its mark opens, and a sample shows the
/// carried scores after the gap.
pub fn run_start(g: &mut GameState) {
    let start = now(g);
    let run = g.career.run_number;
    book(g).runs.push(RunMark { run, start, ..Default::default() });
    sample(g, true);
}

/// The run ends (a retirement, before its gap, or a timeline's end): its mark closes with
/// its figures and `why`, and a sample shows the scores it ended with.
pub fn run_end(g: &mut GameState, why: &str) {
    let end = now(g);
    let s = g.run.stats.clone();
    let days = g.run.day;
    let run = g.career.run_number;
    sample(g, true);
    let book = book(g);
    if !book.runs.last().is_some_and(|m| m.end.is_none() && m.run == run) {
        // A run begun before its timeline kept a chronicle (a scenario's start).
        book.runs.push(RunMark {
            run,
            start: When { day: end.day.saturating_sub(days), act1: end.act1 },
            ..Default::default()
        });
    }
    let m = book.runs.last_mut().expect("pushed above");
    m.end = Some(end);
    m.days = days;
    m.credits = s.credits_earned;
    m.he3 = s.shipped.get("he3").copied().unwrap_or(Fx::ZERO);
    m.shipments = s.shipments;
    m.best_launch = s.best_launch;
    m.peak_energy = s.peak_energy;
    m.buildings = s.buildings_built;
    m.ended = Some(why.to_string());
}

/// The reveal, before timeline 1 is in place: Act 1's runs and pins for its chronicle,
/// Act 1's length its days so far.
pub fn act1_handover(g: &mut GameState) -> Chronicle {
    let act1_days = now(g).day;
    let mut c = std::mem::take(&mut g.career.act1);
    c.act1_days = act1_days.max(1);
    c
}

/// A timeline has begun: its first sample.
pub fn timeline_start(g: &mut GameState) {
    sample(g, true);
}
