//! The timeline's calendar as the player counts it, what an Insight is worth, the processors on
//! Introspect and which of ATLAS's actions are paid for (601; docs/generalist-insight.md).

use super::*;
use hh_core::modules::{atlas, cortex, timeline};
use hh_core::state::AtlasMove;

/// Percent of what a timeline earns that one more talent point returns (strategy: read off 601's
/// careers with points made cheaper: 3 to 4 for casual and medium, 9 for skilled, between about 6 points and 10).
const POINT_RETURNS: i64 = 6;

/// The timeline's days as every rule of the player's counts them: from its first day, not the calendar's
/// (598: a timeline starts in 2120).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Calendar {
    /// Days this timeline has run, gaps in.
    pub ran: u64,
    /// Days to the arrival.
    pub left: u64,
    /// Days it lasts in all.
    pub whole: u64,
}

impl Calendar {
    pub(super) fn read(r: &Rules, g: &hh_core::GameState) -> Option<Calendar> {
        let t = g.saga.timeline.as_ref()?;
        let first = timeline::first_day(r);
        Some(Calendar {
            ran: t.day.saturating_sub(first),
            left: t.arrival.saturating_sub(t.day),
            whole: t.arrival.saturating_sub(first),
        })
    }
}

/// What ATLAS's next action would cost with nothing paid and what it asks, both in credits.
#[derive(Clone, Debug)]
pub struct Weighed {
    pub action: String,
    /// Days until it lands.
    pub until: u64,
    pub cost: Fx,
    pub price: Fx,
    /// Paying in full would save more than the price.
    pub worth: bool,
    pub pays: bool,
}

/// Credits an Insight is worth now: the next talent point's return over the days left to play, and over
/// the next timeline for the share that is carried there, spread over the Insight that point asks.
pub(super) fn insight_worth(r: &Rules, g: &hh_core::GameState, ahead: &Ahead) -> Fx {
    let Some(cal) = Calendar::read(r, g) else { return Fx::ZERO };
    // (A timeline's first years earn little: the last one's pace, if more.)
    let last = g.saga.history.last().map_or(Fx::ZERO, |h| {
        let played: u64 = h.chronicle.runs.iter().map(|x| x.days).sum();
        h.credits_earned / Fx::from_int(played.max(1) as i64)
    });
    let next = Fx::from_int(cal.whole as i64) * ahead.played;
    let days = ahead.days + next * cortex::carry_share(r, g);
    let returns = (ahead.credits.max(last) * days).mul_ratio(POINT_RETURNS, 100);
    returns.checked_div(cortex::points(r, g).next_cost).unwrap_or(Fx::ZERO)
}

/// The Insight one run of Introspect makes now.
fn introspected(v: &View, cmd: &str) -> Fx {
    v.commands.iter().find(|c| c.id == cmd).and_then(|c| c.produces.get("insight").copied()).unwrap_or(Fx::ZERO)
}

/// The Insight a day the player's Introspect lines make.
pub(super) fn insight_a_day(v: &View) -> Fx {
    cases::introspect().map_or(Fx::ZERO, |c| programmed(v, c) * introspected(v, c))
}

impl Generalist {
    /// Processors on Introspect now, at most `spare`: one fewer than the tier's most (`insight_procs`; at least
    /// one), and that last one while a step of it is worth more than the credit command's.
    pub(super) fn introspect_seats(&self, v: &View, spare: u32) -> u32 {
        let Some(cmd) = cases::introspect().filter(|c| self.insight_procs > 0 && command_unlocked(v, c)) else {
            return 0;
        };
        if self.broke(v) {
            return 0;
        }
        let worth = introspected(v, cmd) * self.insight_worth - step_cost(v, cmd);
        let earns = earner_cmd(v).map_or(Fx::ZERO, |c| step_worth(v, c, boredom_price(v)));
        let least = (self.insight_procs - 1).max(1);
        (if worth > earns { self.insight_procs } else { least }).min(spare)
    }

    /// What ATLAS's action `m` would take from this run with nothing paid, in credits: its size over the days
    /// the run still plays under it, on what the run earns (the Land tax), the energy it makes or the regolith
    /// it digs, each at its price and less what a full store throws away already.
    fn atlas_costs(&self, v: &View, m: &AtlasMove) -> Fx {
        // (A retirement's gap outlasts any effect, so what is felt ends with the run.)
        let days = m.days as i64;
        let felt = (self.days_left(v).floor_int() - m.until as i64).clamp(0, days);
        if felt == 0 {
            return Fx::ZERO;
        }
        // It falls evenly to nothing over its days.
        let sum = m.peak * (Fx::from_int(felt) - Fx::from_int(felt).mul_ratio(felt, 2 * days));
        let lost = |res: &str, made: Fx| {
            let wasted = v.resources.iter().find(|x| x.id == res).map_or(Fx::ZERO, |x| x.overflow);
            (sum * made - wasted.mul_int(felt)).max(Fx::ZERO)
        };
        match m.action.as_str() {
            atlas::LAND_TAX => sum * self.credits_now(v),
            atlas::GRID_DISRUPTION => lost("energy", self.energy_gross(v)).mul_int(ENERGY_PRICE),
            atlas::LUNAR_FRACKING => credit_worth(v, "regolith", lost("regolith", made_a_day(v, "regolith"))),
            _ => Fx::ZERO,
        }
    }

    /// Credits a day now: the run's average, or what came in since the last look if more, at most twice it.
    fn credits_now(&self, v: &View) -> Fx {
        let mean = Pace::read(v).credits;
        self.income.rate.max(mean).min(mean.mul_int(2))
    }

    /// ATLAS's next action weighed: what paying in full would save against its price in Insight.
    fn weigh_atlas(&self, v: &View, r: &Rules, g: &hh_core::GameState) -> Option<Weighed> {
        let m = g.career.atlas.next.as_ref().filter(|m| m.price > Fx::ZERO)?;
        let cost = self.atlas_costs(v, m);
        let price = m.price * self.insight_worth;
        let cut = r.config.module("atlas").map_or(Fx::ONE, |x| x.fx("atlas_pay_cut"));
        let worth = cost * cut > price;
        let pays = match self.appease {
            0 => false,
            1 => worth,
            2 => true,
            // (A read's arms: one kind alone, in the cycle's order.)
            k => atlas::ACTIONS.get(k as usize - 3) == Some(&m.action.as_str()),
        };
        Some(Weighed { action: m.action.clone(), until: m.until, cost, price, worth, pays })
    }

    /// Sets ATLAS's share of new Insight (601): all of it while his next action is worth paying for, else none. None
    /// either on the eve of its landing (a look comes then, [`Self::next_look`]): the next one is another choice.
    pub(super) fn appease(&mut self, p: &mut Player) {
        self.weighed = {
            let (v, r, g) = p.view_rules_state();
            self.weigh_atlas(v, r, g)
        };
        let pays = self.weighed.as_ref().is_some_and(|w| w.pays && w.until > 1);
        crate::agents::appease_atlas(p, if pays { atlas::WHOLE } else { 0 });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::{self, Agent};
    use hh_core::Session;

    /// The Mid-Act 2 checkpoint's game, and a player of this tier who has played it on for `days` of its run.
    fn played(tier: &str, days: u64) -> (Session, Generalist) {
        let cp = crate::checkpoints::load(&format!("../../{}", crate::checkpoints::DIR), "mid_act2").unwrap();
        let mut s = Session::resume(hh_core::GameState::from_json(&cp.state).unwrap()).unwrap();
        let spec = agents::tier(tier).unwrap()(None);
        let knobs = spec.split_once(':').unwrap().1.split(',').filter_map(|kv| kv.split_once('='));
        let mut a = Generalist::new(&Knobs(knobs.map(|(k, v)| (k.to_string(), v.parse().unwrap())).collect()));
        for _ in 0..=days / 15 {
            let mut p = Player::new(&mut s);
            a.seat(&mut p);
            a.act(&mut p);
            s.advance(15);
        }
        (s, a)
    }

    /// (598, 601) The player's days run from the timeline's first, not the calendar's.
    #[test]
    fn the_calendar_counts_from_the_timelines_first_day() {
        let (mut s, _) = played("skilled", 0);
        let first = timeline::first_day(&s.rules);
        assert!(first > 0, "a timeline starts after the calendar does");
        let t = s.state.saga.timeline.as_mut().unwrap();
        (t.day, t.arrival) = (first + 100, first + 1000);
        assert_eq!(Calendar::read(&s.rules, &s.state), Some(Calendar { ran: 100, left: 900, whole: 1000 }));
    }

    /// (601, Matt) Skilled keeps 2 or 3 processors on Introspect, medium 1 or 2, casual 1; fewer only when fewer
    /// are spare.
    #[test]
    fn each_tier_keeps_its_processors_on_introspect() {
        for (tier, least, most) in [("skilled", 2, 3), ("medium", 1, 2), ("casual", 1, 1)] {
            let (mut s, mut a) = played(tier, 600);
            *s.state.run.resources.get_mut("credits").unwrap() = Fx::from_int(100_000);
            let mut p = Player::new(&mut s);
            let v = p.view();
            a.insight_worth = Fx::ZERO;
            assert_eq!(a.introspect_seats(v, 9), least, "{tier}: an Insight worth nothing");
            a.insight_worth = Fx::from_int(1_000);
            assert_eq!(a.introspect_seats(v, 9), most, "{tier}: one worth more than any command");
            assert_eq!(a.introspect_seats(v, 1), 1, "{tier}: one spare processor");
        }
    }

    /// (601, Matt) ATLAS is paid for an action that would cost more than its price in Insight, not for another.
    #[test]
    fn atlas_is_paid_only_for_an_action_that_costs_more_than_its_price() {
        let (mut s, mut a) = played("skilled", 600);
        let next = |price: i64| AtlasMove {
            action: atlas::LAND_TAX.to_string(),
            until: 90,
            price: Fx::from_int(price),
            paid: Fx::ZERO,
            peak: Fx::ONE / Fx::from_int(2),
            days: 180,
        };
        let mut weigh = |a: &Generalist, m: AtlasMove| {
            s.state.career.atlas.next = Some(m);
            let mut p = Player::new(&mut s);
            let (v, r, g) = p.view_rules_state();
            a.weigh_atlas(v, r, g)
        };
        a.insight_worth = Fx::ONE;
        a.run_end = Fx::from_int(1_000_000);
        let cheap = weigh(&a, next(1)).unwrap();
        assert!(cheap.pays && cheap.cost > cheap.price, "{cheap:?}");
        let dear = weigh(&a, next(1_000_000)).unwrap();
        assert!(!dear.pays && dear.cost < dear.price, "{dear:?}");
        assert!(weigh(&a, next(0)).is_none(), "one that asks for nothing is no choice");
        // Casual doesn't know paying.
        a.appease = 0;
        assert!(!weigh(&a, next(1)).unwrap().pays);
        a.appease = 1;
        a.run_end = Fx::ZERO;
        let over = weigh(&a, next(1)).unwrap();
        assert!(!over.pays && over.cost == Fx::ZERO, "the run ends before it lands: {over:?}");
    }
}
