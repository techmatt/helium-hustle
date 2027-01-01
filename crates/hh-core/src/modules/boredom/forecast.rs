//! When boredom will retire the run at today's pace (643; docs/rules/boredom.md, *The forecast*), and the
//! two display tallies it and its chart read: the last days' boredom by source and the run's boredom
//! line. Display only: no rule reads any of it, and the state's fingerprint leaves both tallies out.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::{clock, escalation, escalation_per_year, grown, multiplier, phase, started};
use crate::fx::Fx;
use crate::modules::economy::BOREDOM;
use crate::modules::{career, events};
use crate::rules::Rules;
use crate::state::GameState;

/// The one-off event whose coming opens the forecast (635: the Retirement card).
const CARD: &str = "retirement_card";

/// The most points [`Line`] holds.
pub(crate) const LINE_POINTS: usize = 128;

/// What one source did to boredom on one day, signed (negative: relief).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Moved {
    /// What it offered: relief counts in full, also where boredom was too low to take it all.
    #[serde(rename = "o")]
    pub offered: Fx,
    /// What boredom really moved by.
    #[serde(rename = "t")]
    pub taken: Fx,
}

/// The run's last days of boredom by source, growth, one-time relief and the cap's cut left out: at most
/// twice the economy's `flow_average_days`, as a cycle shows only over two of it ([`window`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recent {
    /// The days held.
    pub days: u64,
    /// Source -> its days, oldest first, `days` of them. A source with nothing in them has no entry.
    pub by: BTreeMap<String, Vec<Moved>>,
}

impl Recent {
    /// Starts a day, dropping the oldest past `most`.
    fn open_day(&mut self, most: u64) {
        let full = self.days >= most;
        for v in self.by.values_mut() {
            if full {
                v.remove(0);
            }
            v.push(Moved::default());
        }
        self.by.retain(|_, v| v.iter().any(|m| *m != Moved::default()));
        self.days = (self.days + 1).min(most);
    }

    pub(crate) fn note(&mut self, source: &str, offered: Fx, taken: Fx) {
        if offered == Fx::ZERO || source == events::SOURCE {
            return;
        }
        // Before the run's first day is played, an action's (a launch by hand) counts in that day.
        self.days = self.days.max(1);
        if !self.by.contains_key(source) {
            self.by.insert(source.to_string(), vec![Moved::default(); self.days as usize]);
        }
        if let Some(m) = self.by.get_mut(source).and_then(|v| v.last_mut()) {
            m.offered = m.offered.saturating_add(offered);
            m.taken = m.taken.saturating_add(taken);
        }
    }
}

/// The run's boredom so far, thinned to at most [`LINE_POINTS`]: a point every `step` days from day
/// `from`. Empty in a game saved before it, until its next day.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub from: u64,
    pub step: u64,
    pub points: Vec<Fx>,
}

impl Line {
    fn note(&mut self, day: u64, boredom: Fx) {
        if self.points.is_empty() {
            (self.from, self.step) = (day, 1);
        }
        if !(day - self.from).is_multiple_of(self.step) {
            return;
        }
        self.points.push(boredom);
        if self.points.len() == LINE_POINTS {
            let mut i = 0;
            self.points.retain(|_| {
                i += 1;
                i % 2 == 1
            });
            self.step *= 2;
        }
    }
}

/// As a day starts, before boredom grows: the line takes the day's point, and the last days make room
/// for it (not in Sandbox, where boredom stands still). Nothing in Act 1, which has no forecast.
pub fn open_day(r: &Rules, g: &mut GameState) {
    if career::act1(g) {
        return;
    }
    let (day, boredom) = (g.run.day, g.amount(BOREDOM));
    g.run.boredom_line.note(day, boredom);
    // What was done before the first day counts in it: its day is open already.
    let opened = day == 0 && g.run.boredom_recent.days > 0;
    if !g.run.sandbox && !opened {
        g.run.boredom_recent.open_day(2 * r.p.economy.flow_average_days as u64);
    }
}

/// A source's part of [`Forecast`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub source: String,
    /// Its boredom a day as the forecast counts it, signed: growth as of the next day, any other its mean
    /// over the last days.
    pub per_day: Fx,
    /// What boredom really moved by a day over those days: nearer 0 than `per_day` where there was too
    /// little boredom left to take off.
    pub taken: Fx,
}

/// The next step up of boredom's growth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    /// The run day it comes on.
    pub day: u64,
    /// The growth a day from then on.
    pub rate: Fx,
    /// What each full year after it multiplies the growth by, once the yearly escalation is next.
    pub per_year: Option<Fx>,
}

/// Boredom played on from now at today's pace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Forecast {
    /// The days until boredom reaches its cap; `None` when the swarm arrives first.
    pub days: Option<u64>,
    /// Growth first, then the other sources by id.
    pub sources: Vec<Source>,
    /// The sum of `sources`.
    pub net: Fx,
    /// The net a day on the last day of `ahead`.
    pub net_at_end: Fx,
    /// (run day, boredom) where the line bends, from now to its last day.
    pub ahead: Vec<(u64, Fx)>,
    /// `None` when growth steps up no more before the swarm arrives.
    pub next: Option<Step>,
}

/// Whether the forecast is shown: once the Retirement card has come in the career, while boredom can
/// still retire the run (not in Act 1 or Sandbox, nor once the swarm is here).
fn open(g: &GameState) -> bool {
    !career::act1(g)
        && !g.run.sandbox
        && started(g)
        && g.career.seen_events.contains(CARD)
        && g.saga.timeline.as_ref().is_some_and(|t| !t.battle.begun)
}

/// The first day after `day` (boredom's clock) whose growth can differ: the next phase's, or in the last
/// phase its next full year's.
fn next_change(r: &Rules, day: u64) -> u64 {
    let phases = &r.p.boredom.phase_days;
    if let Some(&d) = phases.iter().find(|&&d| d > day) {
        return d;
    }
    let last = phases.last().copied().unwrap_or(0);
    let year = r.p.economy.days_per_year as u64;
    last + ((day - last) / year + 1) * year
}

/// How many of a source's last days its mean takes: the last `most` (all there are, before that many), or,
/// where they repeat a cycle of at most that length, as a program's lines do, as many whole cycles as fit:
/// a part of one would move the mean every day at a steady pace. A cycle must have come twice.
fn window(days: &[Moved], most: usize) -> usize {
    let len = days.len();
    let cycle = (1..=most.min(len / 2)).find(|&p| {
        let seen = &days[len - len.min(most.max(2 * p))..];
        seen.iter().zip(&seen[p..]).all(|(a, b)| a.offered == b.offered)
    });
    let all = most.min(len);
    cycle.map_or(all, |p| all / p * p)
}

/// The fewest days of `net` (above 0) that make up `need`.
fn days_to(need: Fx, net: Fx) -> u64 {
    let mut d = (need / net).ceil_int().max(1);
    while net.mul_int(d) < need {
        d += 1;
    }
    while d > 1 && net.mul_int(d - 1) >= need {
        d -= 1;
    }
    d as u64
}

/// The forecast now, `None` while it isn't shown ([`open`]). Each coming day takes the growth the rules
/// give it under today's modifiers and every other source's mean over the last days, never below 0,
/// against today's cap. The net is the same every day between two of growth's changes, so each such
/// stretch is one step.
pub fn forecast(r: &Rules, g: &GameState) -> Option<Forecast> {
    if !open(g) {
        return None;
    }
    let cap = super::cap(r, g)?;
    let t = g.saga.timeline.as_ref()?;
    let horizon = t.arrival.saturating_sub(t.day);
    let (now, mult, per_year) = (clock(g), multiplier(r, g), escalation_per_year(r, g));
    // The growth on a coming day of boredom's clock.
    let growth = |day: u64| grown(r, phase(r, day) as usize - 1, mult, escalation(r, per_year, day));

    let today = growth(now);
    let mut sources = vec![Source { source: "growth".into(), per_day: today, taken: today }];
    let mut others = Fx::ZERO;
    for (source, days) in &g.run.boredom_recent.by {
        let n = window(days, r.p.economy.flow_average_days as usize);
        let mean = |of: fn(&Moved) -> Fx| {
            let sum = days[days.len() - n..].iter().fold(Fx::ZERO, |t, m| t.saturating_add(of(m)));
            sum.mul_ratio(1, n.max(1) as i64)
        };
        let per_day = mean(|m| m.offered);
        others = others.saturating_add(per_day);
        sources.push(Source { source: source.clone(), per_day, taken: mean(|m| m.taken) });
    }
    let net_on = |day: u64| growth(day).saturating_add(others);

    let mut b = g.amount(BOREDOM);
    let mut ahead = vec![(g.run.day, g.amount(BOREDOM))];
    let (mut done, mut days, mut net) = (0u64, None, net_on(now));
    while done < horizon && days.is_none() {
        let day = now + done;
        net = net_on(day);
        let len = (next_change(r, day) - day).min(horizon - done);
        // The stretch ends where boredom reaches the cap or 0, if it does.
        let reaches = if b.saturating_add(net) >= cap {
            Some(1)
        } else {
            (net > Fx::ZERO).then(|| days_to(cap - b, net)).filter(|&d| d <= len)
        };
        let len = match reaches {
            Some(d) => {
                days = Some(done + d);
                d
            }
            None if net < Fx::ZERO && b > Fx::ZERO => days_to(b, -net).min(len),
            None => len,
        };
        b = b.saturating_add(net.mul_int(len as i64)).max(Fx::ZERO).min(cap);
        done += len;
        ahead.push((g.run.day + done, b));
    }

    let change = next_change(r, now);
    let last = r.p.boredom.phase_days.last().copied().unwrap_or(0);
    let next = (growth(change) != today && change - now < horizon).then(|| Step {
        day: g.run.day + (change - now),
        rate: growth(change),
        per_year: (change >= last && per_year > Fx::ONE).then_some(per_year),
    });
    Some(Forecast { days, sources, net: net_on(now), net_at_end: net, ahead, next })
}
