//! The Projects page's Reserve panel (663): the switch, and each resource's reserve with its slider's stops.

use serde::Serialize;

use super::Text;
use crate::fx::Fx;
use crate::modules::reserves::{self, WHOLE};
use crate::rules::Rules;
use crate::state::{GameState, Reserve};

#[derive(Debug, Clone, Serialize)]
pub struct ReservesView {
    /// The switch: off, no reserve applies.
    pub on: bool,
    /// Every resource shown that can have one, and any other with one set (`reserves::listed`).
    pub rows: Vec<ReserveView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReserveView {
    pub id: Text,
    pub name: Text,
    /// What is set, whether or not the switch is on (`{"n": 0}`: nothing).
    pub set: Reserve,
    /// What that comes to now.
    pub amount: Fx,
    /// The slider's stops, lowest first.
    pub stops: Vec<Reserve>,
    /// Where `set` stands among them: 1.5 is halfway from the second to the third.
    pub at: Fx,
}

/// What a stop is worth, in the slider's own unit.
fn worth(x: &Reserve) -> Fx {
    let (Reserve::N(n) | Reserve::Percent(n)) = x;
    Fx::from_int(i64::from(*n))
}

pub(super) fn reserves(r: &Rules, g: &GameState) -> ReservesView {
    let rows = reserves::all()
        .filter(|x| reserves::listed(g, x))
        .map(|x| {
            let set = reserves::set_on(g, &x.id);
            let amount = reserves::amount(r, g, &x.id, set);
            let count = |n: &i64| u32::try_from(*n).unwrap_or(u32::MAX);
            let cap = crate::modules::economy::cap(r, g, &x.id);
            let stops: Vec<Reserve> = match cap {
                None => r.p.projects.reserve_stops.iter().map(|n| Reserve::N(count(n))).collect(),
                Some(_) => {
                    let step = count(&r.p.projects.reserve_step).max(1);
                    (0..=WHOLE / step).map(|k| Reserve::Percent(k * step)).collect()
                }
            };
            // An amount set on a percent slider stands at the share of storage it is.
            let here = match (set, cap) {
                (Reserve::N(_), Some(cap)) if cap > Fx::ZERO => {
                    amount.min(cap).mul_div(Fx::from_int(i64::from(WHOLE)), cap)
                }
                _ => worth(&set),
            };
            let under = stops.iter().rposition(|s| worth(s) <= here).unwrap_or(0);
            let at = Fx::from_int(under as i64)
                + stops.get(under + 1).map_or(Fx::ZERO, |next| {
                    let from = worth(&stops[under]);
                    (here - from).mul_div(Fx::ONE, worth(next) - from)
                });
            ReserveView { id: &x.id, name: &x.name, set, amount, stops, at }
        })
        .collect();
    ReservesView { on: !g.career.reserves.off, rows }
}
