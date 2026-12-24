//! The generalist against the adversaries: the speculators' counters (their research, the
//! Arbitrage Engines) and ATLAS's share. Its Promote lines are in `programs.rs`.

use super::*;

impl Generalist {
    /// The next research its speculator counters need (310), open now: the engine's
    /// (Market Awareness) with `engines`; Promote's (Trade Promotion, after Market Awareness
    /// shows it) with `promote`; then, with `engines`, Speculator Analysis (its engines remove
    /// more). Only once a wave has landed this run (the markets show their speculators) and a
    /// good ships: each run buys them again.
    pub(super) fn counter_research(&self, v: &View) -> Option<&'static str> {
        let met = v.markets.iter().any(|m| m.speculators.is_some());
        if !Self::act2(v) || !met || Self::shipped(v).is_empty() {
            return None;
        }
        let promote = roles::research_of(roles::promote(Self::shipped(v)[0]));
        let mut want: Vec<&'static str> = Vec::new();
        if self.engines {
            want.extend(Self::engine_research());
        }
        if self.promote {
            want.extend(promote);
        }
        if self.engines {
            want.extend(roles::engine_booster());
        }
        want.into_iter().find(|id| v.research.iter().any(|r| r.id == *id && researchable(r)))
    }

    /// The research that opens the speculators' engine (Market Awareness).
    pub(super) fn engine_research() -> Option<&'static str> {
        content()
            .buildings
            .iter()
            .find(|b| b.effects.iter().any(|e| matches!(e, BuildingEffect::RemoveSpeculators)))
            .and_then(|b| roles::research_of_building(&b.id))
    }

    /// The goods shipped now: the active pads' and the Mass Driver's.
    pub(super) fn shipped(v: &View) -> Vec<&str> {
        let mut out: Vec<&str> = v.pads.iter().filter(|x| x.active).filter_map(|x| x.good.as_deref()).collect();
        if let Some(g) = v.mass_driver.as_ref().and_then(|d| d.good.as_deref()) {
            out.push(g);
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// What one more Arbitrage Engine than the `owned` wins back a day, in credits (310;
    /// strategy): the run's launch credits a day, shared evenly over the goods shipped, times
    /// how much more of its demand each good would keep, on average over the next
    /// `engine_days` with no new wave. (484: weighed against the waves to come it bought more
    /// engines and held a weaker fleet.)
    pub(super) fn engine_gain(&self, v: &View, r: &Rules, owned: u32) -> Fx {
        use hh_core::modules::speculators;
        // The mean share of demand kept as `engines` clear a market of `n`.
        let mean_kept = |mut n: Fx, engines: u32| {
            let mut sum = Fx::ZERO;
            for _ in 0..self.engine_days {
                n = speculators::after_a_day(r, n, self.engine_removal.mul_int(engines.into()));
                sum += speculators::kept(r, n);
            }
            sum / Fx::from_int(self.engine_days)
        };
        let goods = Self::shipped(v);
        if goods.is_empty() || v.day == 0 {
            return Fx::ZERO;
        }
        let per_good = v.run_stats.trade_credits / Fx::from_int(v.day as i64) / Fx::from_int(goods.len() as i64);
        let mut gain = Fx::ZERO;
        for m in v.markets.iter().filter(|m| goods.contains(&m.good.as_str())) {
            let n = m.speculators.unwrap_or(Fx::ZERO);
            let now = mean_kept(n, owned);
            gain += per_good * ((mean_kept(n, owned + 1) - now) / now);
        }
        gain
    }

    /// The speculators' engine to buy now (310): an Arbitrage Engine that pays itself back,
    /// [`Self::engine_gain`] less its upkeep's energy, within `payback` days.
    pub(super) fn engine(&self, v: &View, r: &Rules) -> Option<(String, &'static str)> {
        if !self.engines || !Self::act2(v) {
            return None;
        }
        let b = v.buildings.iter().find(|b| {
            b.unlocked
                && !b.at_limit
                && reachable(v, b)
                && content().building(b.id).is_some_and(|c| {
                    c.effects.iter().any(|e| matches!(e, hh_core::content::BuildingEffect::RemoveSpeculators))
                })
        })?;
        let upkeep = b.upkeep.get("energy").copied().unwrap_or(Fx::ZERO).mul_int(ENERGY_VALUE);
        let net = self.engine_gain(v, r, b.active) - upkeep;
        if net <= Fx::ZERO || Self::worth(v, b) / net > Fx::from_int(self.payback as i64) {
            return None;
        }
        Some((b.id.to_string(), "the speculators' engines"))
    }

    /// ATLAS's share of new Insight (477): `appease`% goes to him until his price is met.
    pub(super) fn appease(&mut self, p: &mut Player) {
        crate::agents::appease_atlas(p, self.appease);
    }
}
