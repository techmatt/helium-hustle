//! The good each pad carries (`steer`) and the goods kept off the pads for the next building
//! (docs/generalist-growth.md, *What the pads carry*).

use super::*;

/// (501) A loading pad this many days or more from full, at what the run makes of its good,
/// picks its good again (`resteer`).
pub(super) const SLOW_FILL: i64 = 100;
/// Days a pad's good is kept for the next building (strategy).
const KEEP_DAYS: i64 = 30;
/// Percent of its price the best ship's goods are paid ahead of its credits (strategy).
const LEAD_AHEAD: i64 = 10;

impl Generalist {
    /// The pad goods `target` costs more of than is on hand, made within [`KEEP_DAYS`]. (Not one
    /// a pad has begun to load: half full of titanium the next building also wanted, a run's
    /// one pad launched nothing for 300 days.)
    pub(super) fn kept_goods<'v>(&self, v: &'v View, target: Option<&str>) -> Vec<&'v str> {
        let mut kept = self.lead_goods(v);
        let Some(b) = target.and_then(|t| v.building(t)) else { return kept };
        let bal = self.balance(v);
        let ours: Vec<&str> = self
            .goods(v)
            .iter()
            .map(String::as_str)
            .filter(|g| !kept.contains(g))
            .filter(|g| {
                let begun = v.pads.iter().any(|x| x.active && x.cargo > Fx::ZERO && x.good.as_deref() == Some(*g));
                if begun {
                    return false;
                }
                let short = b.cost.get(*g).copied().unwrap_or(Fx::ZERO) - amount(v, g);
                let made = bal.get(g).copied().unwrap_or(Fx::ZERO).max(Fx::ZERO);
                short > Fx::ZERO && (!roles::buy(g).is_empty() || short <= made.mul_int(KEEP_DAYS))
            })
            .collect();
        kept.extend(ours);
        kept
    }

    /// (519, `lead`) The pad goods a project of `goods_first` (the best class of ship; since 551 all that is
    /// begun) owes a larger share of than of its credits. A project takes so much a day and no more, so a Ranger whose credits are paid waits on Circuit
    /// Boards the pads sold for a fifth of what its strength is worth.
    pub(super) fn lead_goods<'v>(&self, v: &'v View) -> Vec<&'v str> {
        let ahead = Fx::from_int(LEAD_AHEAD) / Fx::from_int(100);
        let line: Vec<_> = v.projects.iter().filter(|x| self.goods_first.contains(&x.id)).collect();
        v.pad_goods
            .iter()
            .map(String::as_str)
            .filter(|g| roles::buy(g).is_empty() || *g == "titanium")
            .filter(|g| line.iter().any(|x| paid_share(x, g) < (paid_share(x, "credits") + ahead).min(Fx::ONE)))
            .collect()
    }

    /// Whether project `x` is one being paid whose `res` lags its credits (`owed`, 551): bought, not left for the end,
    /// as a project takes only so much of each a day.
    pub(super) fn lags(&self, x: &hh_core::view::ProjectView, res: &str) -> bool {
        self.owed && self.goods_first.contains(&x.id) && paid_share(x, res) < paid_share(x, "credits")
    }

    /// Each empty pad's good (`steer`): the one that pays most now for the days the pad would
    /// wait on it, its own return and the filling. So does a pad loading a good hardly made
    /// (`resteer`): switching puts its cargo back in the store. A good a target costs more of than is on
    /// hand is left alone.
    pub(super) fn steer_pads(&self, p: &mut Player) {
        let v = p.view();
        if v.pads.is_empty() || v.pad_goods.is_empty() {
            return;
        }
        let bal = self.balance(v);
        let need = |g: &str| {
            self.target.as_deref().and_then(|t| v.building(t)).and_then(|b| b.cost.get(g).copied()).unwrap_or(Fx::ZERO)
        };
        let free = |x: &hh_core::view::PadView| {
            let slow = |g: &str| {
                let short = x.capacity - x.cargo - amount(v, g);
                let made = bal.get(g).copied().unwrap_or(Fx::ZERO);
                short > made.max(Fx::ZERO).mul_int(SLOW_FILL)
            };
            x.active && (x.cargo == Fx::ZERO || (self.resteer && x.good.as_deref().is_some_and(slow)))
        };
        // What is on hand of each good past what the pads loading it still take.
        let mut left: BTreeMap<&str, Fx> = v.pad_goods.iter().map(|g| (g.as_str(), amount(v, g))).collect();
        let mut taken: BTreeMap<&str, i64> = BTreeMap::new();
        for x in v.pads.iter().filter(|x| x.active && !free(x)) {
            if let Some(g) = x.good.as_deref() {
                if let Some(l) = left.get_mut(g) {
                    *l -= x.capacity - x.cargo;
                }
                *taken.entry(intern(g)).or_default() += 1;
            }
        }
        let mut acts = Vec::new();
        for (i, x) in v.pads.iter().enumerate().filter(|(_, x)| free(x)) {
            let score = |g: &str| {
                let aboard = if x.good.as_deref() == Some(g) { x.cargo } else { Fx::ZERO };
                let on = left.get(g).copied().unwrap_or(Fx::ZERO) + aboard;
                let made = bal.get(g).copied().unwrap_or(Fx::ZERO);
                // (A good the programs buy ships only from a pile past what is saved for:
                // half loaded, the pad took every unit bought for a building.)
                let bought = !roles::buy(g).is_empty();
                // (One made here and standing at its cap ships too.)
                let full = made > Fx::ZERO && at_cap(v, g);
                if (bought && !full && on < x.capacity + need(g)) || need(g) > on.max(Fx::ZERO) {
                    return None;
                }
                let short = (x.capacity - on).max(Fx::ZERO);
                let fill = if short <= Fx::ZERO {
                    Fx::ZERO
                } else if made <= Fx::ZERO {
                    return None;
                } else {
                    short / made
                };
                let mut pay = self.prices.get(g).copied().unwrap_or(Fx::ZERO) * x.capacity;
                for _ in 0..taken.get(g).copied().unwrap_or(0) {
                    pay = pay * (Fx::ONE - self.markets.dip);
                }
                let days = fill.max(Fx::from_int(i64::from(x.cooldown))) + self.markets.pad_days;
                Some(pay / days)
            };
            let best = v.pad_goods.iter().filter_map(|g| score(g).map(|s| (s, g))).max_by_key(|(s, _)| *s);
            let Some((_, g)) = best else {
                if x.good.is_none() {
                    acts.push(Action::SetPadGood { pad: i as u32, good: v.pad_goods.first().cloned() });
                }
                continue;
            };
            if let Some(l) = left.get_mut(g.as_str()) {
                *l -= x.capacity - if x.good.as_deref() == Some(g.as_str()) { x.cargo } else { Fx::ZERO };
            }
            *taken.entry(intern(g)).or_default() += 1;
            if x.good.as_deref() != Some(g.as_str()) {
                acts.push(Action::SetPadGood { pad: i as u32, good: Some(g.clone()) });
            }
        }
        let mut any = false;
        for a in acts {
            any |= p.apply(&a).is_ok();
        }
        if any {
            p.refresh();
        }
    }
}
