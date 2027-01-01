//! Warn Earth (659; docs/generalist-plans.md, *Warn Earth*): how many processors it is worth, judged by what the
//! alert adds to Earth's yards over the rest of the timeline against what the processor and the cost would
//! earn on the credit command.

use super::*;
use hh_core::content::CommandEffect;
use hh_core::modules::scouts;

/// Scouts counted on to be here from the first flight on (strategy: they too fill the bar).
const SCOUTS: i64 = 2;
/// Days between two points of the bar's forecast.
const STEP: i64 = 30;

/// The command that raises the alert level, with what a run of it adds before multipliers.
pub(super) fn warn_command() -> Option<(&'static str, Fx)> {
    content().commands.iter().find_map(|c| match &c.effect {
        Some(CommandEffect::WarnEarth { alert }) => Some((c.id.as_str(), *alert)),
        _ => None,
    })
}

/// The bar's forecast: `now` of `max`, rising `day` a day, and `more` besides from `scouts_in` days on.
#[derive(Clone, Copy)]
struct Bar {
    now: Fx,
    max: Fx,
    day: Fx,
    more: Fx,
    scouts_in: i64,
}

impl Bar {
    /// With `add` more a day: the days until it is full (at most `left`), and the days of full output the yards
    /// lose until then to what it still lacks.
    fn fills(&self, add: Fx, left: i64) -> (i64, Fx) {
        let (mut at, mut day, mut lost) = (self.now, 0, Fx::ZERO);
        while day < left && at < self.max {
            let step = STEP.min(left - day);
            lost += (Fx::ONE - at / self.max).mul_int(step);
            at += (self.day + add + if day >= self.scouts_in { self.more } else { Fx::ZERO }).mul_int(step);
            day += step;
        }
        (day, lost)
    }
}

/// The battle strength 1,000 credits of a ship class buys at best, whether or not one is open yet: what strength
/// is worth before Earth Tech opens the first.
fn strength_price() -> Option<Fx> {
    let ships = content().projects.iter().filter(|p| p.is_ship() && p.repeat.is_some());
    let each = ships.filter_map(|p| {
        let strength = hh_core::battle::unit_strength(hh_core::battle::shipped(), p.id.strip_prefix("ship_")?);
        (strength.mul_int(1000)).checked_div(priced(&p.costs))
    });
    each.max().filter(|x| *x > Fx::ZERO)
}

/// Ship points' battle strength: the open classes', or before any is, the cheapest lights'.
fn point_strength(g: &hh_core::GameState) -> Fx {
    let open = hh_core::modules::earth_tech::open_ships(g);
    let now = scouts::strength_per_point(&open);
    if now > Fx::ZERO {
        return now;
    }
    let all: Vec<String> =
        content().projects.iter().filter_map(|p| p.id.strip_prefix("ship_").map(str::to_string)).collect();
    scouts::strength_per_point(&all)
}

impl Generalist {
    /// Processors on Warn Earth now: each while a day of it is worth more than a day on the credit command, at
    /// most `warn` and at least `warn_least` of them; none once the bar is full.
    pub(super) fn warns(&self, v: &View, r: &Rules, g: &hh_core::GameState) -> u32 {
        let (Some((cmd, alert)), Some(t), Some(cal)) = (warn_command(), g.saga.timeline.as_ref(), Calendar::read(r, g))
        else {
            return 0;
        };
        if self.warn == 0 || !command_unlocked(v, cmd) || scouts::alert_full(r, g) || cal.left == 0 {
            return 0;
        }
        if self.opening(v) || self.broke(v) {
            return 0;
        }
        let Some(per) = strength_price() else { return 0 };
        let Some(p) = r.config.module("scouts") else { return 0 };
        let year = v.saga.days_per_year;
        let now = hh_core::modules::timeline::year(r, g).unwrap_or(0);
        // (Those here now are in the day's rise already.)
        let missing = (SCOUTS - t.swarm.scouts.len() as i64).max(0);
        // (The rank `alert` is on its way to, on the days played: a Nationalist's own alert.)
        let coming = self.alerting.map_or(Fx::ZERO, |goal| {
            let rank = v.ideology.iter().find(|a| a.axis == self.axis).map_or(0, |a| a.rank).max(0);
            let each = p.fx_map("concern_per_rank").get(self.axis).copied().unwrap_or(Fx::ZERO);
            scouts::warn_gain(r, g, each.mul_int((goal - rank).max(0)))
        });
        let played = self.ahead.as_ref().map_or(Fx::ONE, |a| a.played);
        let bar = Bar {
            now: t.swarm.concern,
            max: p.fx("concern_max"),
            // (Ranks raise it on the days played only, the rest in a retirement's gap too.)
            day: scouts::concern_per_day(r, g, &t.swarm, true) * (Fx::ONE - played)
                + (scouts::concern_per_day(r, g, &t.swarm, false) + coming) * played,
            more: scouts::warn_gain(r, g, p.fx("concern_per_scout_day").mul_int(missing)),
            scouts_in: (p.id_lists("flights").keys().next().map_or(i64::MAX / year, |y| *y) - now).max(0) * year,
        };
        let gain = scouts::warn_gain(r, g, alert) * played;
        // A full-output day of the yards, in credits.
        let day = scouts::points_per_year(r, g).mul_ratio(1, year) * point_strength(g) * Fx::from_int(1000) / per;
        let earns = earner_cmd(v).map_or(Fx::ZERO, |c| step_worth(v, c, boredom_price(v)));
        let bars = earns.max(Fx::ZERO) + step_cost(v, cmd);
        let left = cal.left as i64;
        let mut seats = 0;
        let mut without = bar.fills(Fx::ZERO, left).1;
        while seats < self.warn {
            let (days, lost) = bar.fills(gain.mul_int(i64::from(seats) + 1), left);
            let steps = Fx::from_int(days.max(1)) * played;
            if seats >= self.warn_least && ((without - lost) * day).mul_int(100) <= (bars * steps).mul_int(self.warn_at)
            {
                break;
            }
            (seats, without) = (seats + 1, lost);
        }
        seats
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_fills_sooner_and_loses_less_with_more_a_day() {
        let n = Fx::from_int;
        let bar = Bar { now: Fx::ZERO, max: n(3000), day: n(1), more: n(9), scouts_in: 600 };
        let (days, lost) = bar.fills(Fx::ZERO, 10_000);
        assert_eq!(days, 840, "600 by itself, then 10 a day");
        let (fast, less) = bar.fills(n(4), 10_000);
        assert!(fast == 600 && less < lost);
        assert_eq!(bar.fills(Fx::ZERO, 90).0, 90, "no further than the arrival");
    }
}
