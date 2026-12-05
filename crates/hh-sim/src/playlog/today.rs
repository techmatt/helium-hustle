//! `playlog LOG --today` (split from `playlog.rs`): the log's actions played best-effort on
//! today's rules, skipping what today's game refuses, and the report of where they stop.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use hh_core::{Action, Session, RULES_REVISION};
use serde::Serialize;
use serde_json::Value;

use super::Log;

/// An action the best-effort replay couldn't apply.
#[derive(Debug, Clone, Serialize)]
pub struct Skip {
    pub tick: u64,
    pub run: u32,
    pub day: u64,
    pub action: String,
    pub why: String,
}

/// The log's actions played on today's rules ([`replay_today`]).
#[derive(Debug, Clone, Serialize)]
pub struct Today {
    pub applied: u64,
    pub skips: Vec<Skip>,
    /// Where the best-effort career ended: tick, run, retirements.
    pub end: (u64, u32, u32),
}

/// An action as a player reads it: `Buy Smelter`, `Retire`, `Set program ...`.
fn describe(a: &Action) -> String {
    let c = hh_core::content();
    let v = serde_json::to_value(a).unwrap_or(Value::Null);
    let ty = v.get("type").and_then(Value::as_str).unwrap_or("action");
    let mut ty = ty.replace('_', " ");
    if let Some(f) = ty.get_mut(0..1) {
        f.make_ascii_uppercase();
    }
    let arg = v.as_object().and_then(|o| o.iter().find(|(k, _)| *k != "type").map(|(_, x)| x.clone()));
    match (a, arg) {
        (Action::Buy { building }, _) => {
            format!(
                "Buy {}",
                c.buildings.iter().find(|b| b.id == *building).map_or(building.as_str(), |b| b.name.as_str())
            )
        }
        (Action::Research { research }, _) => {
            format!(
                "Research {}",
                c.research.iter().find(|r| r.id == *research).map_or(research.as_str(), |r| r.name.as_str())
            )
        }
        (_, Some(Value::String(s))) => format!("{ty} {s}"),
        _ => ty,
    }
}

/// Why `a` was refused, with a purchase's shortfall (`22 credits short`) where the
/// refusal was its price.
fn why(s: &Session, a: &Action, e: &str) -> String {
    let credits = |price: hh_core::Fx| {
        let have = s.state.amount(hh_core::modules::economy::CREDITS);
        format!("{} credits short", (price - have).to_f64().ceil())
    };
    if let (Action::BuyLand, true) = (a, e.ends_with("can't afford it")) {
        return credits(hh_core::modules::economy::land_price(&s.rules, &s.state));
    }
    if let (Action::Buy { building }, true) = (a, e.ends_with("can't afford it")) {
        if let Some(b) = hh_core::content().buildings.iter().find(|b| b.id == *building) {
            let short: Vec<String> = hh_core::modules::economy::price(&s.rules, &s.state, b)
                .iter()
                .filter(|(r, c)| s.state.amount(r) < **c)
                .map(|(r, c)| format!("{} {r} short", (*c - s.state.amount(r)).to_f64().ceil()))
                .collect();
            if !short.is_empty() {
                return short.join(", ");
            }
        }
    }
    e.to_string()
}

/// Best-effort replay (Matt, 2026-11-27): the log's actions on today's rules and its
/// (tolerantly loaded) config, each at its logged tick; an action today's game refuses
/// (or this build can't read) is skipped and noted, and play goes on. The first skip is
/// where the log stops working on today's rules. Exact replay at the log's own revision
/// is `scripts/baseline.py`'s.
pub fn replay_today(log: &Log) -> Result<Today, String> {
    let mut s = Session::new(&log.config, log.seed, log.scenario.as_ref())?;
    let mut skips: Vec<Skip> = Vec::new();
    let mut unread = log.unreadable.iter().peekable();
    let mut applied = 0u64;
    let note = |s: &Session, skips: &mut Vec<Skip>, action: String, why: String| {
        let g = &s.state;
        skips.push(Skip { tick: g.tick, run: g.career.run_number, day: g.run.day, action, why });
    };
    for st in &log.actions {
        if st.tick > s.state.tick {
            while let Some((t, e)) = unread.peek().filter(|(t, _)| *t <= st.tick).cloned() {
                s.advance(t - s.state.tick);
                note(&s, &mut skips, "an action".into(), format!("unreadable on this build ({e})"));
                unread.next();
            }
            s.advance(st.tick - s.state.tick);
        }
        match s.apply(&st.action) {
            Ok(()) => applied += 1,
            Err(e) => {
                let w = why(&s, &st.action, &e);
                note(&s, &mut skips, describe(&st.action), w);
            }
        }
    }
    for (t, e) in unread {
        s.advance(t.saturating_sub(s.state.tick));
        note(&s, &mut skips, "an action".into(), format!("unreadable on this build ({e})"));
    }
    s.advance(log.last_tick.saturating_sub(s.state.tick));
    Ok(Today { applied, skips, end: (s.state.tick, s.state.career.run_number, s.state.career.retirements) })
}

/// The best-effort replay's report: the first point the log stops working, then the
/// skips by action.
pub fn today_report(path: &str, log: &Log, r: &Today) -> String {
    let mut t = String::new();
    let _ = writeln!(
        t,
        "{path}: best-effort replay on today's rules (revision {RULES_REVISION}; the log's {}), {} of {} actions applied",
        log.rules_revision,
        r.applied,
        log.actions.len() + log.unreadable.len()
    );
    match r.skips.first() {
        None => {
            let _ = writeln!(t, "Every action applied: the log still plays on today's rules.");
        }
        Some(k) => {
            let _ = writeln!(
                t,
                "First stops working: run {} day {} (tick {}): {} skipped, {}",
                k.run, k.day, k.tick, k.action, k.why
            );
            let mut by: BTreeMap<&str, u64> = BTreeMap::new();
            for k in &r.skips {
                *by.entry(k.action.as_str()).or_default() += 1;
            }
            let _ = writeln!(
                t,
                "{} skipped in all: {}",
                r.skips.len(),
                by.iter().map(|(a, n)| format!("{a} {n}")).collect::<Vec<_>>().join(", ")
            );
            for k in r.skips.iter().skip(1).take(9) {
                let _ = writeln!(t, "- run {} day {}: {} skipped, {}", k.run, k.day, k.action, k.why);
            }
        }
    }
    let (tick, run, ret) = r.end;
    let _ = writeln!(t, "Ended at tick {tick}: run {run}, {ret} retirements (the log's own: tick {}).", log.last_tick);
    if !log.warnings.is_empty() {
        let _ = writeln!(t, "\nThe log's config, laid over today's ({} keys):", log.warnings.len());
        for w in &log.warnings {
            let _ = writeln!(t, "warning: {w}");
        }
    }
    t
}
