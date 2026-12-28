//! `playlog`'s table of runs (528): what each run earned, what it had left when it ended, what it
//! launched and the credit record it played under, for tuning prices against a human's career.
//! It reads only state every recent rules revision has, so `scripts/baseline.py REV --playlog`
//! can lay it over the build an older log was made on.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use hh_core::modules::{economy, shipments, timeline};
use hh_core::Session;
use serde::Serialize;
use serde_json::Value;

use super::Log;

/// One run of the career.
#[derive(Debug, Clone, Serialize)]
pub struct RunRow {
    /// Its timeline (0: Act 1, before the calendar) and its number there.
    pub timeline: u32,
    pub run: u32,
    /// The calendar years it began and was last seen in (none in Act 1), and its days.
    pub from: Option<i64>,
    pub to: Option<i64>,
    pub days: u64,
    /// The career tick it was last seen at.
    pub tick: u64,
    pub credits_earned: f64,
    /// Held when it ended: as its last day began for a run the day ended (forced, a program's
    /// `retire` or a fall), at the moment of a retirement by hand.
    pub credits: f64,
    pub science: f64,
    pub insight: f64,
    /// Launches, a pad's or the Mass Driver's, and by good (none from the log's own lines).
    pub shipments: u32,
    pub launches: BTreeMap<String, u32>,
    pub engines: u32,
    /// The credit record's multiplier on every credit (`None` from the log's own lines).
    pub credit_mult: Option<f64>,
    /// The log ends with it still going.
    pub going: bool,
    /// From the page's own lines, not the replay ([`with_logged`]).
    pub logged: bool,
}

/// A finished run as the page logged it: its `run_end` line and the last `snapshot` before it
/// (one every 10 days or so).
#[derive(Debug, Clone, Default)]
pub struct Logged {
    run: u32,
    tick: u64,
    days: u64,
    earned: f64,
    shipments: u32,
    credits: f64,
    science: f64,
    insight: f64,
    engines: u32,
}

impl Logged {
    pub fn new(end: &Value, held: &Value) -> Logged {
        let n = |v: &Value, at: &str| v.pointer(at).and_then(Value::as_f64).unwrap_or(0.0);
        Logged {
            run: n(end, "/run") as u32,
            tick: n(end, "/tick") as u64,
            days: n(end, "/day") as u64,
            earned: n(end, "/earned"),
            shipments: n(end, "/summary/shipments") as u32,
            credits: n(held, "/resources/credits"),
            science: n(held, "/resources/science"),
            insight: n(held, "/resources/insight"),
            engines: n(held, "/buildings/arbitrage_engine") as u32,
        }
    }
}

/// The replay's rows, but for the runs that ended after the page changed rules
/// (`Log::rebased`): those the replay plays on the wrong ones, so they are the log's own
/// lines. The run the page was in then began in the replay too, which gives its timeline and
/// first year; a later one's timeline is the last one's, or the next when its number starts over.
pub fn with_logged(mut rows: Vec<RunRow>, log: &Log) -> Vec<RunRow> {
    let Some(at) = log.rebased.as_ref().map(|x| x.tick) else { return rows };
    let kept = rows.iter().take_while(|r| !r.going && r.tick < at).count();
    let mut next = rows.split_off(kept).into_iter().next();
    let mut timeline = next.as_ref().map_or(0, |r| r.timeline);
    let mut last = 0;
    for l in log.ended.iter().filter(|l| l.tick > at) {
        timeline += u32::from(l.run <= last);
        last = l.run;
        rows.push(RunRow {
            timeline,
            run: l.run,
            from: next.take().and_then(|r| r.from),
            to: None,
            days: l.days,
            tick: l.tick,
            credits_earned: l.earned,
            credits: l.credits,
            science: l.science,
            insight: l.insight,
            shipments: l.shipments,
            launches: BTreeMap::new(),
            engines: l.engines,
            credit_mult: None,
            going: false,
            logged: true,
        });
    }
    rows
}

/// Watches a replay and keeps a row a run.
pub struct RunWatch {
    rows: Vec<RunRow>,
    now: RunRow,
    /// The cargo launched and the launches counted at the last look, for the launches by good.
    shipped: BTreeMap<String, f64>,
    shipments: u32,
}

fn key(s: &Session) -> (u32, u32) {
    (s.state.saga.timeline.as_ref().map_or(0, |t| t.number), s.state.career.run_number)
}

fn year(s: &Session) -> Option<i64> {
    s.state.saga.timeline.as_ref().map(|t| timeline::year_of(&s.rules, t.day))
}

impl RunWatch {
    pub fn new(s: &Session) -> RunWatch {
        let mut w = RunWatch { rows: Vec::new(), now: RunWatch::begin(s), shipped: BTreeMap::new(), shipments: 0 };
        w.read(s);
        w
    }

    fn begin(s: &Session) -> RunRow {
        let (timeline, run) = key(s);
        RunRow {
            timeline,
            run,
            from: year(s),
            to: None,
            days: 0,
            tick: 0,
            credits_earned: 0.0,
            credits: 0.0,
            science: 0.0,
            insight: 0.0,
            shipments: 0,
            launches: BTreeMap::new(),
            engines: 0,
            credit_mult: None,
            going: false,
            logged: false,
        }
    }

    /// After a tick or an action: the run as it stands, or the one before it closed.
    pub fn see(&mut self, s: &Session) {
        if key(s) != (self.now.timeline, self.now.run) {
            // A retirement's last day counts: the career keeps that run's totals.
            if let Some(last) =
                s.state.career.last_run.as_ref().filter(|l| l.run == self.now.run && l.days >= self.now.days)
            {
                self.now.credits_earned = last.stats.credits_earned.to_f64();
                self.now.days = last.days;
                let shipped = last.stats.shipped.iter().map(|(k, v)| (k.clone(), v.to_f64())).collect();
                self.launched(s, shipped, last.stats.shipments);
            }
            let next = RunWatch::begin(s);
            self.rows.push(std::mem::replace(&mut self.now, next));
            (self.shipped, self.shipments) = (BTreeMap::new(), 0);
        }
        self.read(s);
    }

    fn read(&mut self, s: &Session) {
        let g = &s.state;
        let shipped = g.run.stats.shipped.iter().map(|(k, v)| (k.clone(), v.to_f64())).collect();
        self.launched(s, shipped, g.run.stats.shipments);
        let n = &mut self.now;
        n.to = year(s);
        n.days = g.run.day;
        n.tick = g.tick;
        n.credits_earned = g.run.stats.credits_earned.to_f64();
        n.credits = g.amount(economy::CREDITS).to_f64();
        n.science = g.amount(economy::SCIENCE).to_f64();
        n.insight = g.amount("insight").to_f64();
        n.engines = g.owned("arbitrage_engine");
        n.credit_mult = Some(timeline::credit_mult(&s.rules, g).to_f64());
    }

    /// Launches since the last look, by good: the state counts them together and the cargo by
    /// good. Each good that moved had one; more go where the most full loads went.
    fn launched(&mut self, s: &Session, shipped: BTreeMap<String, f64>, shipments: u32) {
        let mut left = shipments.saturating_sub(self.shipments);
        self.now.shipments += left;
        if left > 0 {
            let cap = shipments::pad_capacity(&s.rules, &s.state).to_f64().max(1.0);
            let mut moved: Vec<(String, f64)> = shipped
                .iter()
                .map(|(k, v)| (k.clone(), v - self.shipped.get(k).copied().unwrap_or(0.0)))
                .filter(|(_, d)| *d > 0.0)
                .collect();
            while left > 0 && !moved.is_empty() {
                // A good's first launch before any good's second.
                let first = moved.iter().position(|(k, d)| *d > 0.0 && self.shipped.get(k) != shipped.get(k));
                let i = first.unwrap_or_else(|| {
                    (0..moved.len()).max_by(|&a, &b| moved[a].1.total_cmp(&moved[b].1)).expect("not empty")
                });
                let k = moved[i].0.clone();
                *self.now.launches.entry(k.clone()).or_default() += 1;
                moved[i].1 -= cap;
                self.shipped.insert(k.clone(), shipped[&k]);
                left -= 1;
            }
        }
        (self.shipped, self.shipments) = (shipped, shipments);
    }

    pub fn finish(mut self) -> Vec<RunRow> {
        self.now.going = true;
        self.rows.push(self.now);
        self.rows
    }
}

/// The table. `human_from`: the tick the human's play starts at (an autoplayer's or a
/// checkpoint's runs before it are marked).
pub fn table(rows: &[RunRow], human_from: u64) -> String {
    let c = hh_core::content();
    let name = |id: &str| c.resources.iter().find(|r| r.id == id).map_or(id.to_string(), |r| r.name.clone());
    let whole = |x: f64| {
        let digits = format!("{:.0}", x.abs().floor());
        let mut out = String::new();
        for (i, d) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i).is_multiple_of(3) {
                out.push(',');
            }
            out.push(d);
        }
        out
    };
    let mut t = String::from("## Runs\n\n");
    t.push_str("| Timeline | Run | Years | Days | Credits earned | Credits left | Science left | Insight left | Launches | Engines | Credit record |\n");
    t.push_str("|---|---:|---|---:|---:|---:|---:|---:|---|---:|---:|\n");
    let mut played = false;
    for r in rows {
        let before = r.tick < human_from && human_from > 0;
        played |= before;
        let launches = if r.launches.is_empty() {
            if r.shipments == 0 {
                "-".to_string()
            } else {
                r.shipments.to_string()
            }
        } else {
            let by: Vec<String> = r.launches.iter().map(|(k, n)| format!("{} {n}", name(k))).collect();
            format!("{}: {}", r.shipments, by.join(", "))
        };
        let _ = writeln!(
            t,
            "| {}{} | {} | {} | {}{} | {} | {} | {} | {} | {launches} | {} | {} |",
            if r.timeline == 0 { "Act 1".to_string() } else { r.timeline.to_string() },
            if before {
                "*"
            } else if r.logged {
                "†"
            } else {
                ""
            },
            r.run,
            match (r.from, r.to) {
                (Some(a), Some(b)) if a != b => format!("{a}-{b}"),
                (Some(a), None) => format!("{a}-"),
                (Some(a), _) => a.to_string(),
                _ => "-".into(),
            },
            whole(r.days as f64),
            if r.going { ", going" } else { "" },
            whole(r.credits_earned),
            whole(r.credits),
            whole(r.science),
            whole(r.insight),
            r.engines,
            r.credit_mult.map_or("-".into(), |m| format!("×{m:.2}"))
        );
    }
    t.push_str("\nLeft: held as the run ended, or as its last day began when the day itself ended it.\n");
    if rows.iter().any(|r| r.logged) {
        t.push_str("†: played after the page moved to newer rules, so read from the log's own lines: what was left is its last snapshot's (one about every 10 days), and launches aren't split by good.\n");
    }
    if played {
        t.push_str("*: played before the human took over (the autoplayer, or the checkpoint the log starts from).\n");
    }
    t
}
