//! One stage of the day's building pass ([`resolve_stage`]; docs/rules/economy.md, *Daily
//! resolution*): who is paid its upkeep, in what order, and what each building ran at (604).

use std::collections::BTreeMap;

use super::{
    base_changes, base_output, base_upkeep, cap_in, output_factor_in, resource_factor_in, upkeep_factor_in,
    upkeep_overclock, ENERGY,
};
use crate::content::content;
use crate::fx::Fx;
use crate::modifiers::Memo;
use crate::rules::Rules;
use crate::state::{GameState, Short, Stall};

/// Amounts by resource, in the building's maps' (id) order.
type Flows = Vec<(&'static str, Fx)>;

/// A building type's day: what its active copies would make and use, and how far it got.
struct Run {
    id: &'static str,
    src: &'static str,
    /// Its full day's upkeep.
    need: Flows,
    /// What it has still to pay, and to make: a type paid in several goes ends on its exact totals.
    unpaid: Flows,
    unmade: Flows,
    /// The fraction it has run at.
    ran: Fx,
    done: bool,
    /// How its last go that moved anything (or its first) left it.
    short: Option<Shortfall>,
}

/// What a type lacked at a go it couldn't pay in full.
struct Shortfall {
    /// Its scarcest input, the first in id order: `had` counts what it had paid already.
    short: Option<Short>,
    /// What the go left unpaid of each input held short of it ([`super::note_unmet`]).
    unmet: Flows,
}

/// A building's place in the pay order (`content/upkeep_order.json`): its row, then its place in
/// the row. None for one with no upkeep.
pub(crate) fn pay_position(building: &str) -> Option<(usize, usize)> {
    let rows = content().upkeep_order.iter().enumerate();
    rows.flat_map(|(i, x)| x.buildings.iter().enumerate().map(move |(j, b)| (b, (i, j))))
        .find(|(b, _)| *b == building)
        .map(|(_, at)| at)
}

/// Tests only: the orders the rows are compared with, for the thread's games.
#[cfg(test)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Order {
    /// The shipped rows.
    Rows,
    /// The rule before 604: full passes in content order, then one partial go each.
    Passes,
    /// The rows with the Ice Extractor first in the first.
    IceFirst,
}

#[cfg(test)]
thread_local! {
    pub(crate) static ORDER: std::cell::Cell<Order> = const { std::cell::Cell::new(Order::Rows) };
}

/// One stage of the building pass: the upkeep-free buildings (`free`) or the rest. Returns the
/// energy made.
///
/// A day that can pay everyone in full, by passes in content order, does just that. A short one is
/// settled row by row ([`settle`]).
pub(super) fn resolve_stage(r: &Rules, g: &mut GameState, free: bool) -> Fx {
    let mut runs = day_runs(r, g, free);
    let mut made = Fx::ZERO;
    if all_paid(r, g, &runs) {
        while full_pass(r, g, runs.iter_mut(), &mut made) {}
    }
    #[cfg(test)]
    if ORDER.get() == Order::Passes {
        while full_pass(r, g, runs.iter_mut(), &mut made) {}
        for x in runs.iter_mut().filter(|x| !x.done) {
            partial(r, g, x, &mut made);
            x.done = x.ran == Fx::ONE;
        }
        runs.into_iter().filter(|x| !x.done).for_each(|x| note(g, x));
        return made;
    }
    if runs.iter().any(|x| !x.done) {
        settle(r, g, &mut runs, &mut made);
    }
    for x in runs.into_iter().filter(|x| !x.done) {
        note(g, x);
    }
    made
}

/// Each running building's day at its active count, all read from the day's state before any
/// building runs (its modifiers remembered: 305), in content order. Marks the `output_capped`.
fn day_runs(r: &Rules, g: &mut GameState, free: bool) -> Vec<Run> {
    let adds = base_changes(g);
    let mut runs = Vec::new();
    let mut capped: Vec<&'static str> = Vec::new();
    {
        let mut m = Memo::new(r, g);
        // Per resource, found once a pass: its output factor (`resource_factor_in`) and its upkeep factor.
        let mut res_f: BTreeMap<&str, Fx> = BTreeMap::new();
        let mut upk_f: BTreeMap<&str, Fx> = BTreeMap::new();
        for (b, src) in content().buildings.iter().zip(super::building_sources()) {
            let n = g.active(&b.id) as i64;
            if n == 0 || b.upkeep.is_empty() != free {
                continue;
            }
            let f = output_factor_in(&mut m, b);
            let prod: Flows = adds
                .made(b)
                .map(|(res, v)| {
                    let rf = *res_f.entry(res).or_insert_with(|| resource_factor_in(&mut m, res));
                    (res, base_output(&adds, b, res, v).mul_int(n) * f * rf)
                })
                .collect();
            let need: Flows = b
                .upkeep
                .iter()
                .map(|(res, &v)| {
                    let uf = *upk_f.entry(res.as_str()).or_insert_with(|| upkeep_factor_in(&mut m, res));
                    (res.as_str(), base_upkeep(&adds, b, res, v).mul_int(n) * uf * upkeep_overclock(r, g, b, res))
                })
                .collect();
            if !prod.is_empty() && prod.iter().all(|&(res, _)| cap_in(&mut m, res).is_some_and(|c| g.amount(res) >= c))
            {
                capped.push(&b.id);
            }
            let unpaid = need.clone();
            runs.push(Run { id: &b.id, src, need, unpaid, unmade: prod, ran: Fx::ZERO, done: false, short: None });
        }
    }
    for id in capped {
        g.run.today.stalls.insert(id.to_string(), Stall::OutputCapped);
    }
    runs
}

/// Whether full passes in content order pay every one of `runs`: tried on the amounts alone.
/// It keeps a day with enough as it is, whatever the rows say: without it, buildings of the first
/// rows could spend what a later row's needed to make another's input that same day.
fn all_paid(r: &Rules, g: &GameState, runs: &[Run]) -> bool {
    let eps = r.p.economy.upkeep_epsilon;
    let mut held: BTreeMap<&str, Fx> =
        runs.iter().flat_map(|x| &x.need).map(|&(res, _)| (res, g.amount(res))).collect();
    let mut left: Vec<&Run> = runs.iter().collect();
    loop {
        let before = left.len();
        left.retain(|x| {
            let pays = x.need.iter().all(|&(res, v)| held[res] >= v - eps);
            if pays {
                for (res, v) in &x.need {
                    *held.get_mut(res).expect("listed") -= *v;
                }
                for (res, v) in &x.unmade {
                    if let Some(h) = held.get_mut(res) {
                        *h += *v;
                    }
                }
            }
            !pays
        });
        if left.is_empty() || left.len() == before {
            return left.is_empty();
        }
    }
}

/// A short day (604, Matt): `content/upkeep_order.json`'s rows from the top, each settled before
/// the next is paid. A row takes full passes, then partial goes in order, asked again from its
/// first type after each that moved something: what it makes may feed a type still short. Once it
/// is settled, the rows so far are asked again from the first, highest first, until none can take
/// more: a type held up by a later row's output gets it before the row after that is paid.
fn settle(r: &Rules, g: &mut GameState, runs: &mut [Run], made: &mut Fx) {
    // Upkeep-free types always pay in full: every one here has a place.
    let place = |x: &Run| {
        #[cfg(test)]
        if ORDER.get() == Order::IceFirst && x.id == "ice_extractor" {
            return (0, 0);
        }
        pay_position(x.id).expect("content's check: every building with upkeep is in the order")
    };
    runs.sort_by_key(place);
    let mut rows: Vec<&mut [Run]> = runs.chunk_by_mut(|a, b| place(a).0 == place(b).0).collect();
    let mut go = |row: &mut [Run]| {
        full_pass(r, g, row.iter_mut(), made) || row.iter_mut().any(|x| !x.done && partial(r, g, x, made))
    };
    for open in 0..rows.len() {
        while go(rows[open]) {}
        while rows[..=open].iter_mut().any(|row| go(row)) {}
    }
}

/// One pass over `runs`: each that can pay all it still owes (within `upkeep_epsilon`) does, and
/// makes the rest of its day. Whether any did.
fn full_pass<'a>(r: &Rules, g: &mut GameState, runs: impl Iterator<Item = &'a mut Run>, made: &mut Fx) -> bool {
    let eps = r.p.economy.upkeep_epsilon;
    let mut any = false;
    for x in runs.filter(|x| !x.done) {
        if x.unpaid.iter().all(|&(res, v)| g.amount(res) >= v - eps) {
            x.done = true;
            pay(r, g, x, Fx::ONE, made);
            any = true;
        }
    }
    any
}

/// Runs `x` at what its scarcest input allows of the day it has left; whether it moved. After its
/// first go it takes another only for more than `upkeep_epsilon` of every input it owes, so the
/// goes end. One refused for another input than its last go lacked is short of that one now.
fn partial(r: &Rules, g: &mut GameState, x: &mut Run, made: &mut Fx) -> bool {
    let eps = r.p.economy.upkeep_epsilon;
    let held = |res: &str| g.amount(res).max(Fx::ZERO);
    let owed = || x.unpaid.iter().filter(|(_, v)| *v > Fx::ZERO);
    let refused = x.short.is_some() && owed().any(|&(res, _)| held(res) <= eps);
    let lacked = x.short.as_ref().and_then(|s| s.short.as_ref());
    if refused && lacked.is_none_or(|s| held(&s.resource) <= eps) {
        return false;
    }
    let frac = if refused { Fx::ZERO } else { owed().fold(Fx::ONE, |f, &(res, v)| f.min(held(res) / v)) };
    // Its scarcest input over the whole day, what it paid before counted as had.
    let mut scarcest: Option<(Fx, Short)> = None;
    let mut unmet = Vec::new();
    for (&(res, need), &(_, left)) in x.need.iter().zip(&x.unpaid) {
        let had = held(res) + (need - left);
        if left > Fx::ZERO && had < need {
            unmet.push((res, left - left * frac));
            let share = had / need;
            if scarcest.as_ref().is_none_or(|(s, _)| share < *s) {
                scarcest = Some((share, Short { resource: res.to_string(), need, had, ran: Fx::ZERO }));
            }
        }
    }
    x.short = Some(Shortfall { short: scarcest.map(|(_, s)| s), unmet });
    if frac <= Fx::ZERO {
        return false;
    }
    pay(r, g, x, frac, made);
    true
}

/// Pays `frac` of what `x` still owes and makes as much of what it has still to make.
fn pay(r: &Rules, g: &mut GameState, x: &mut Run, frac: Fx, made: &mut Fx) {
    for (res, left) in &mut x.unpaid {
        let v = *left * frac;
        g.consume(x.src, res, v);
        *left -= v;
    }
    for (res, left) in &mut x.unmade {
        let v = *left * frac;
        super::super::income::produce(r, g, x.src, res, v);
        *left -= v;
        if *res == ENERGY {
            *made += v;
        }
    }
    x.ran += (Fx::ONE - x.ran) * frac;
}

/// Records a type that didn't run in full: its shortfall, the copies left unpaid (whole copies
/// short of the fraction paid) and what it wanted and didn't get.
fn note(g: &mut GameState, x: Run) {
    let Shortfall { short, unmet } = x.short.expect("a type that isn't done had a go");
    if let Some(s) = short {
        g.run.today.shorts.insert(x.src.to_string(), Short { ran: x.ran, ..s });
    }
    if let Some(h) = g.run.buildings.get_mut(x.id) {
        let paid = x.ran.mul_int(i64::from(h.active)).floor_int().clamp(0, i64::from(h.active));
        h.unpaid = h.active - paid as u32;
    }
    g.run.today.stalls.insert(x.id.to_string(), Stall::InputStarved);
    for (res, v) in unmet.into_iter().filter(|(_, v)| *v > Fx::ZERO) {
        let u = g.run.today.unmet.entry(res.to_string()).or_insert(Fx::ZERO);
        *u = u.saturating_add(v);
    }
}
