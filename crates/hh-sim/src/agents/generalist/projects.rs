//! Which of the timeline's own projects the generalist pays for (537; docs/generalist-projects.md):
//! each open one is worth what its rewards return over the days the timeline has left once it could be
//! paid, against what it still costs. One that returns less gets no credits (only goods standing at their caps),
//! but for the Foundation Grant ([`ALWAYS`]).

use super::*;

/// Percent of its price a project's return must reach to be paid for (strategy: at 100 skilled's fleet read
/// 30 less, SE 16).
pub(super) const PAYS_AT: i64 = 150;
/// The project every tier pays for first once it is open, whatever it returns, until its goods are paid too (Matt,
/// 538, 540: everyone is meant to take it; docs/rulings/projects.md).
const ALWAYS: &str = "foundation_grant";
/// The run length counted on before a career has one to go by (strategy).
const FIRST_RUN: i64 = 1600;
/// Percent of its price a project's return must reach to come ahead of the run's own growth (strategy: 200
/// read level, 800 a quarter less credits in timeline 1).
const LEAD_AT: i64 = 400;
/// Percent of the research a run ends on that a later run buys again (strategy).
const REBOUGHT: i64 = 80;
/// A cheaper Buy Energy saves at most one credit in this many earned (strategy: never paying for the
/// Microwave Receiver read +53 fleet, SE 20, while its saving was taken as programmed).
const POWER_SHARE: i64 = 40;
/// Battle strength, before the display scale, that each `flag` reward adds to the fleet when it holds a whole timeline
/// (strategy): the swarm's intel stripped or Earth alerted.
const FLAG_STRENGTH: i64 = 30;
/// The days a timeline lasted when [`FLAG_STRENGTH`] and [`ROW_STRENGTH`] were read, from 2100 to 2200: each is so
/// much a day of a timeline, whatever one lasts now (598).
const MEASURED_DAYS: i64 = 36_500;

/// What the timeline has left, as a player counts it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Ahead {
    /// Days to play before the arrival, the gaps between runs left out.
    pub days: Fx,
    /// Days of them in this run.
    pub here: Fx,
    /// Days a run lasts.
    pub run: Fx,
    /// Runs still to start.
    pub runs: Fx,
    /// The share of days played, a gap to each run.
    pub played: Fx,
    /// Credits a day: the timeline's days so far, or this run's if more.
    pub credits: Fx,
}

/// An open project with what it returns and what it still costs, in credits.
#[derive(Debug, Clone, Copy)]
pub(super) struct Judged {
    pub id: &'static str,
    pub worth: Fx,
    pub price: Fx,
}

impl Judged {
    fn percent(&self) -> i64 {
        self.worth.mul_int(100).checked_div(self.price.max(Fx::ONE)).unwrap_or(Fx::MAX).floor_int()
    }
}

impl Ahead {
    /// Runs started within `wait` days from now.
    fn gone(&self, wait: Fx) -> i64 {
        if wait <= self.here {
            0
        } else {
            ((wait - self.here) / self.run.max(Fx::ONE)).floor_int() + 1
        }
    }

    /// `end`: the days this run has left ([`Generalist::days_left`]).
    pub(super) fn read(v: &View, r: &Rules, g: &hh_core::GameState, end: Fx) -> Option<Ahead> {
        let t = g.saga.timeline.as_ref()?;
        let left = Calendar::read(r, g)?.left as i64;
        let gap = (v.saga.retire_years * Fx::from_int(v.saga.days_per_year)).floor_int().max(0);
        let whole = |runs: &[hh_core::state::RunMark]| {
            let n = runs.iter().filter(|x| x.end.is_some() && x.days > 0).count() as i64;
            let days: u64 = runs.iter().filter(|x| x.end.is_some()).map(|x| x.days).sum();
            (n > 0).then(|| days as i64 / n)
        };
        // A run's length: this timeline's so far, the last timeline's, or a guess.
        let last = g.saga.history.last().and_then(|h| whole(&h.chronicle.runs));
        let run = whole(&t.chronicle.runs).or(last).unwrap_or(FIRST_RUN).max(v.day as i64).max(1);
        let here = (run - v.day as i64).max(end.floor_int().min(run)).min(left);
        let after = (left - here).max(0);
        let runs = Fx::from_int(after) / Fx::from_int(run + gap);
        let played: i64 = t.chronicle.runs.iter().filter(|x| x.end.is_some()).map(|x| x.days as i64).sum();
        let mean = t.credits_earned / Fx::from_int((played + v.day as i64).max(1));
        Some(Ahead {
            days: Fx::from_int(here) + runs * Fx::from_int(run),
            here: Fx::from_int(here),
            run: Fx::from_int(run),
            runs,
            played: Fx::ONE.mul_ratio(run, run + gap),
            credits: mean.max(Pace::read(v).credits),
        })
    }
}

impl Generalist {
    /// The timeline's own projects worth paying for, the best return for the price first, at most
    /// `projects` of them. First, whatever they return and beside that count, come the `want_project` knob's, from
    /// its year on (the Grant too, asked for by it), then [`ALWAYS`].
    pub(super) fn judge(&self, v: &View, r: &Rules, g: &hh_core::GameState) -> Vec<Judged> {
        if !Self::act2(v) {
            // (Act 1's own, Lunar Cartography, only when the read's arm asks.)
            let asked = v.projects.iter().filter(|x| crate::agents::fundable(x) && self.wants(v, x.id));
            let id = asked.filter_map(|x| content().project(x.id)).map(|p| p.id.as_str());
            return id.map(|id| Judged { id, worth: Fx::ONE, price: Fx::ONE }).collect();
        }
        let Some(ahead) = self.ahead else { return Vec::new() };
        let day = Calendar::read(r, g).map_or(0, |c| c.ran);
        let want_from = self.want_year * v.saga.days_per_year.max(0) as u64;
        let mut out: Vec<Judged> = v
            .projects
            .iter()
            .filter(|x| crate::agents::fundable(x) && x.group != Some("ships") && !cases::shunned(x.id))
            .filter(|x| !matches!(&self.aim, Aim::Project(id) if id == x.id) && obtainable(v, x))
            .filter_map(|x| self.judged(v, r, g, &ahead, x))
            .filter(|j| if self.asked(v, j.id) { day >= want_from } else { j.id == ALWAYS || self.pays(j) })
            .collect();
        // (Of equals, the content's order.)
        out.sort_by_key(|j| (!self.asked(v, j.id), j.id != ALWAYS, std::cmp::Reverse(j.percent())));
        let most = self.projects + out.iter().filter(|j| self.wants(v, j.id)).count();
        out.truncate(most);
        out
    }

    /// Whether a project returns enough of its price to be paid for: [`PAYS_AT`], or the `yards` knob's for one
    /// raising shipyard output.
    fn pays(&self, j: &Judged) -> bool {
        let yard = content().project(j.id).is_some_and(|p| yard_gain(p).is_some());
        let least = if yard { self.yards } else { PAYS_AT };
        least > 0 && j.percent() >= least
    }

    /// Whether the `want_project` knob asks for project `id`: once, where it repeats.
    fn asked(&self, v: &View, id: &str) -> bool {
        self.want_project == Some(id) && v.projects.iter().any(|x| x.id == id && x.completions == 0)
    }

    /// Whether project `id` is paid for first whatever it returns: [`ALWAYS`], or the knob's.
    fn wants(&self, v: &View, id: &str) -> bool {
        id == ALWAYS || self.asked(v, id)
    }

    /// The project paid ahead of the run's growth and the objective: the table's while open, else the
    /// first of the timeline's own judged, while it returns [`LEAD_AT`] of its price or is one always paid for.
    pub(super) fn first_project(&self, v: &View) -> Option<&'static str> {
        let lead = self.judged.first().filter(|j| j.percent() >= LEAD_AT || self.wants(v, j.id));
        table_project(v).or_else(|| {
            // (Once its credits are paid it waits on goods alone, and the ships' credits flow again; but the Grant
            // stays first until its goods are in too, 540: casual turned to the Archive and left them owed.)
            let owes = |x: &hh_core::view::ProjectView, res: &str| {
                (x.id == ALWAYS || res == "credits") && owed(x, res) > Fx::ZERO
            };
            let open =
                |x: &hh_core::view::ProjectView| crate::agents::fundable(x) && x.costs.keys().any(|r| owes(x, r));
            lead.filter(|j| v.projects.iter().any(|x| x.id == j.id && open(x))).map(|j| j.id)
        })
    }

    /// One open project's return and price now.
    pub(super) fn judged(
        &self,
        v: &View,
        r: &Rules,
        g: &hh_core::GameState,
        ahead: &Ahead,
        x: &hh_core::view::ProjectView,
    ) -> Option<Judged> {
        let p = content().project(x.id)?;
        // The days it takes to pay at the most a day; its rewards run from then.
        let wait = x.costs.keys().fold(Fx::ZERO, |a, res| {
            let most = x.max_rates.get(res).copied().unwrap_or(Fx::ONE).max(Fx::EPSILON);
            a.max(owed(x, res) / most)
        });
        let days = (ahead.days - wait).max(Fx::ZERO);
        if days <= Fx::ZERO {
            return None;
        }
        // (A run that starts before it is paid gets none of it.)
        let after = Fx::from_int(ahead.gone(wait)).min(ahead.runs);
        let runs = ahead.runs - after;
        let here = (ahead.here - wait).max(Fx::ZERO);
        let mut worth = p
            .rewards
            .iter()
            .fold(Fx::ZERO, |a, w| a.saturating_add(self.reward_worth(v, ahead, w, (here, days, runs))));
        // Points for Earth Tech come back as ships: at what the best open class's strength costs, nothing
        // while none is open (625: until Earth Tech opens a class).
        let points = grant_strength(r, g, x.id, wait)
            + flag_strength(r, g, p, wait)
            + yard_strength(r, g, p, wait, v.saga.days_per_year);
        if let Some(per) = best_strength(v).filter(|_| points > Fx::ZERO) {
            worth = worth.saturating_add((points * Fx::from_int(1000)).checked_div(per).unwrap_or(Fx::ZERO));
        }
        let price = x.costs.keys().fold(Fx::ZERO, |a, res| a + self.gives_up(v, res, owed(x, res)));
        Some(Judged { id: p.id.as_str(), worth, price })
    }

    /// What `n` of `res` paid into a project would have fetched: a good the pads sell at its launch price
    /// now, another it makes at its share of the buy price, and nothing for what stands at its cap.
    fn gives_up(&self, v: &View, res: &str, n: Fx) -> Fx {
        if res == "credits" {
            return n;
        }
        if at_cap(v, res) {
            return Fx::ZERO;
        }
        match self.prices.get(res).filter(|_| self.goods(v).iter().any(|g| g == res) && owns_maker(v, res)) {
            Some(price) => n * (*price).min(unit_price(res)),
            None if res == "energy" => n.mul_int(ENERGY_PRICE),
            None => credit_worth(v, res, n),
        }
    }

    /// Credits one reward returns over the days played with it: this run's, all of them and the runs started.
    fn reward_worth(&self, v: &View, ahead: &Ahead, reward: &ProjectReward, (here, days, runs): (Fx, Fx, Fx)) -> Fx {
        let Pace { pay, credits, take, .. } = Pace::read(v);
        // A run's first days stand low against what the timeline makes: its launches scaled up to it.
        let scale =
            if credits > Fx::ZERO { (ahead.credits / credits).max(Fx::ONE).min(Fx::from_int(10)) } else { Fx::ONE };
        let science = |n: Fx| n * science_price(v);
        let research = |category: &Option<String>| {
            v.research
                .iter()
                .filter(|r| r.done && r.keep.is_none() && category.as_ref().is_none_or(|c| *c == r.category))
                .fold(Fx::ZERO, |a, r| a + r.cost)
        };
        // What this run spent on land, each purchase the step dearer than the last: the runs to come
        // spend more than a run still under way has, so they count for one more; the last run, for as much a
        // day as it has spent.
        let spent = v.land_price / (v.land_step - Fx::ONE).max(Fx::ONE.mul_ratio(1, 10));
        let rest = if runs >= Fx::ONE { Fx::ONE } else { (here / Fx::from_int((v.day as i64).max(1))).min(Fx::ONE) };
        let land = spent * (runs + rest);
        match reward {
            ProjectReward::StartingBuildings { buildings } => {
                let first = buildings.iter().fold(Fx::ZERO, |a, (id, n)| {
                    let row = content().building(id).map_or(Fx::ZERO, |b| priced(&b.cost));
                    a + row.mul_int(i64::from(*n))
                });
                head_start(first, ahead) * runs
            }
            ProjectReward::StartingResearch { research } => {
                let cost =
                    research.iter().filter_map(|id| content().research_item(id)).fold(Fx::ZERO, |a, x| a + x.cost);
                head_start(science(cost), ahead) * runs
            }
            ProjectReward::ResearchDiscount { mult, category } => {
                science(research(category) * (Fx::ONE - *mult)).mul_ratio(REBOUGHT, 100) * runs
            }
            ProjectReward::Modifier { key, value } => match key.as_str() {
                "land_cost_mult" => land * (Fx::ONE - *value),
                "land_gain_mult" => land * (*value - Fx::ONE),
                // (538: what the Excavators at work would dig more, at what Regolith paid into a project is
                // counted at: nothing while it stands at its cap.)
                "excavator_output_mult" => {
                    self.gives_up(v, "regolith", made_a_day(v, "regolith") * (*value - Fx::ONE)) * days
                }
                "science_output_mult" => science(made_a_day(v, "science") * (*value - Fx::ONE)) * days,
                "speculator_wave_interval_mult" => {
                    take * scale * (Fx::ONE - Fx::ONE.checked_div(*value).unwrap_or(Fx::ONE)) * days
                }
                "promote_effectiveness_mult" => self.promote_worth(v, *value) * days,
                "fund_cost_mult" => self.fund_credits(v) * (Fx::ONE - *value) * days,
                _ => self.command_worth(v, key, *value) * days + reward_gain(v, self.insight_worth, reward) * days,
            },
            ProjectReward::DemandMult { good, value } => {
                let shipped = Self::shipped(v);
                let share = Fx::ONE.mul_ratio(1, shipped.len().max(1) as i64);
                if shipped.contains(&good.as_str()) {
                    pay * scale * share * (*value - Fx::ONE) * days
                } else {
                    Fx::ZERO
                }
            }
            ProjectReward::DemandNudge { amount } => {
                // A good's level settles where the drift, the nudge and its Promotes make up the launches.
                let m = &self.markets;
                let shipped = Self::shipped(v);
                let lift = shipped.iter().fold(Fx::ZERO, |a, good| {
                    let push = m.drift * m.rest + m.promote * m.promote_to * programmed(v, roles::promote(good));
                    a + (*amount).checked_div(push.max(Fx::EPSILON)).unwrap_or(Fx::ZERO).min(Fx::ONE)
                });
                pay * scale * lift.mul_ratio(1, shipped.len().max(1) as i64) * days
            }
            ProjectReward::LandOwnedAdd { share } if here > Fx::ZERO => spent * *share,
            ProjectReward::StartingResources { resources } => priced(resources) * runs,
            // (Power is a small part of what a run spends, and what is programmed isn't all bought: the store
            // fills.)
            ProjectReward::ReplaceCommand { .. } => {
                reward_gain(v, self.insight_worth, reward).min(ahead.credits / Fx::from_int(POWER_SHARE)) * days
            }
            _ => reward_gain(v, self.insight_worth, reward) * days,
        }
    }

    /// Credits a day the launches gain from Promotes `mult` times as strong, at one Promote a day in all
    /// (strategy: read off the programs' lines, Market Cornering went unpaid and timeline 2 made 39,000
    /// credits less, SE 14,000).
    fn promote_worth(&self, v: &View, mult: Fx) -> Fx {
        let shipped = Self::shipped(v);
        if !self.promote || shipped.is_empty() {
            return Fx::ZERO;
        }
        let bal = self.balance(v);
        let each = Fx::ONE.mul_ratio(1, shipped.len() as i64);
        shipped.iter().fold(Fx::ZERO, |a, good| {
            let made = bal.get(good).copied().unwrap_or(Fx::ZERO).max(Fx::ZERO);
            a + self.markets.sale_capped(good, made, each * mult) - self.markets.sale_capped(good, made, each)
        })
    }

    /// Credits a day the Fund lines spend.
    fn fund_credits(&self, v: &View) -> Fx {
        let fund = roles::fund(self.axis);
        let cost = content().command(fund).and_then(|c| c.costs.get("credits")).copied().unwrap_or(Fx::ZERO);
        cost * programmed(v, fund)
    }

    /// Credits a day the credit command makes more with modifier `key` at `mult`, by its programmed steps.
    fn command_worth(&self, v: &View, key: &str, mult: Fx) -> Fx {
        let earner = earner_cmd(v).filter(|c| c.factors.iter().any(|f| f.key == key));
        earner.map_or(Fx::ZERO, |c| step_credits(v, c) * (mult - Fx::ONE) * programmed(v, &c.id))
    }
}

/// What `worth` credits of buildings or research owned from day 0 add to a run. A run that makes C credits
/// in T days at a pace that climbs evenly has bought P credits' worth by day T × √(P / C); starting there
/// adds those days at its last pace, 2 × C / T: 2 × √(P × C) (a player's estimate, not a rule).
fn head_start(worth: Fx, ahead: &Ahead) -> Fx {
    hh_core::math::pow_frac(worth * ahead.credits * ahead.run, Fx::ONE.mul_ratio(1, 2)).unwrap_or(Fx::ZERO).mul_int(2)
}

/// The most battle strength 1,000 credits of an open ship class buys, if one is open.
fn best_strength(v: &View) -> Option<Fx> {
    let open = v.projects.iter().filter(|x| x.group == Some("ships") && x.repeatable && x.unlocked);
    open.filter_map(strength_per_1000).max().filter(|s| *s > Fx::ZERO)
}

/// What one more completion of a project raising shipyard output (550: Orbital Drydock) adds to the
/// fleet by the arrival: its share more of the ship points Earth's yards still make ([`points_ahead`]).
fn yard_strength(r: &Rules, g: &hh_core::GameState, p: &hh_core::content::Project, wait: Fx, year: i64) -> Fx {
    use hh_core::modules::{earth_tech, projects, scouts};
    let Some(value) = yard_gain(p) else { return Fx::ZERO };
    let done = projects::completions(g, p);
    let more = projects::stacked(value, done + 1) / projects::stacked(value, done) - Fx::ONE;
    points_ahead(r, g, wait, year) * more * scouts::strength_per_point(&earth_tech::open_ships(g))
}

/// The multiplier one completion of `p` puts on shipyard output, if it raises it.
fn yard_gain(p: &hh_core::content::Project) -> Option<Fx> {
    p.rewards.iter().find_map(|w| match w {
        ProjectReward::Modifier { key, value } if key == hh_core::modules::scouts::LAUNCH_KEY => Some(*value),
        _ => None,
    })
}

/// The ship points Earth's yards still make by the arrival, from `wait` days on: at today's output with the alert
/// level full, as every tier fills it, or what the last timeline made in all less what this one has, if more (551:
/// the yards make most of theirs late, so today's own output read an early Drydock too low).
fn points_ahead(r: &Rules, g: &hh_core::GameState, wait: Fx, year: i64) -> Fx {
    let Some(t) = g.saga.timeline.as_ref() else { return Fx::ZERO };
    let to_come = Calendar::read(r, g).map_or(0, |c| c.left as i64);
    let left = (to_come - wait.floor_int()).max(0);
    let now = hh_core::modules::scouts::points_per_year(r, g);
    let day = |h: &hh_core::state::TimelineEnd| Some(h.battles.first()?.levers.as_ref()?.day.made);
    let last = g.saga.history.last().and_then(day).unwrap_or(Fx::ZERO);
    let waited = now.mul_ratio(to_come - left, year);
    now.mul_ratio(left, year).max((last - t.swarm.made - waited).max(Fx::ZERO))
}

/// What project `p`'s flags add to the fleet by the arrival, by the share of the calendar left `wait` days on.
fn flag_strength(r: &Rules, g: &hh_core::GameState, p: &hh_core::content::Project, wait: Fx) -> Fx {
    let n = p.rewards.iter().filter(|w| matches!(w, ProjectReward::Flag { .. })).count() as i64;
    let Some(cal) = Calendar::read(r, g).filter(|_| n > 0) else { return Fx::ZERO };
    let left = (cal.left as i64 - wait.floor_int()).max(0);
    hh_core::battle::shipped().cfg.waves.strength_scale.mul_int(FLAG_STRENGTH * n).mul_ratio(left, MEASURED_DAYS)
}

/// Battle strength (before the display scale, `waves.strength_scale`: √(hull × fire)) a row on a
/// ticked track is worth to the fleet when it comes at a
/// timeline's start (448; strategy): 444 took about 13 rows from the two tracks skilled ticks
/// and about 1,950 from its fleet (447's fresh read).
const ROW_STRENGTH: i64 = 150;

/// What one more completion of project `id` that adds Earth Tech, `wait` days on, is worth to the fleet, as battle strength (448;
/// strategy): its [`grant_points`] in rows, at [`ROW_STRENGTH`] × the share of the calendar left
/// (a row late in a timeline has few years to build ships in). 0 with no timeline.
fn grant_strength(r: &Rules, g: &hh_core::GameState, id: &str, wait: Fx) -> Fx {
    let row = hh_core::modules::earth_tech::threshold(r, 1);
    let Some(cal) = Calendar::read(r, g).filter(|_| row > Fx::ZERO) else { return Fx::ZERO };
    let left = (cal.left as i64 - wait.floor_int()).max(0);
    let a_row = hh_core::battle::shipped().cfg.waves.strength_scale.mul_int(ROW_STRENGTH);
    (grant_points(r, g, id, left) / row * a_row).mul_ratio(left, MEASURED_DAYS)
}

/// The points one more completion of project `id` adds to the tracks by the arrival (448;
/// strategy): a day's on the ticked tracks, those on the others at half (both its own research
/// and what its Focus moves over, × a Theorem's part), over `left` days. 0 with no
/// timeline.
fn grant_points(r: &Rules, g: &hh_core::GameState, id: &str, left: i64) -> Fx {
    use hh_core::modules::earth_tech as et;
    let (Some(_), Some(p)) = (g.saga.timeline.as_ref(), content().project(id)) else { return Fx::ZERO };
    let (mut own, mut share, mut direct) = (Fx::ZERO, Fx::ZERO, Fx::ZERO);
    for reward in &p.rewards {
        match reward {
            ProjectReward::EarthResearchPerDay { amount } => own += *amount,
            ProjectReward::FocusAdd { amount } => share += *amount,
            ProjectReward::EarthTechPerDay { track, amount } => {
                let on = et::checked(r, g).contains(&track.as_str());
                direct += if on { *amount } else { amount.mul_ratio(1, 2) };
            }
            _ => {}
        }
    }
    let focus = et::focus_now(r, g);
    let (grow, ticked) = (et::passive_tracks(r, g), et::checked(r, g));
    let n = (grow.len() as i64).max(1);
    let k = grow.iter().filter(|t| ticked.contains(t)).count() as i64;
    // Points a day, the unticked tracks' at half, with Earth making `e` and Focus's share `s`.
    let day = |e: Fx, s: Fx| {
        if ticked.is_empty() {
            return e;
        }
        let s = s.min(Fx::ONE);
        let kept = e * (Fx::ONE - s);
        kept.mul_ratio(k, n) + kept.mul_ratio(n - k, 2 * n) + e * s * focus.mult
    };
    let earth = et::passive_split(r, g, et::Focus::NONE).iter().fold(Fx::ZERO, |a, x| a + x.1);
    let gain = day(earth + own, focus.share + share) - day(earth, focus.share) + direct;
    gain.mul_int(left)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// (602) What strengthens the fleet is priced by the ships on sale, so by none before Earth Tech opens a class.
    #[test]
    fn strength_has_no_price_while_no_ship_is_open() {
        let cp = crate::checkpoints::load(&format!("../../{}", crate::checkpoints::DIR), "act2_start").unwrap();
        let mut s = hh_core::Session::resume(hh_core::GameState::from_json(&cp.state).unwrap()).unwrap();
        assert_eq!(best_strength(&s.rules.view(&s.state)), None, "no class open yet");
        let cheat = hh_core::action::Cheat::EarthTechRow { upgrade: "cutter_yards".into() };
        s.rules.apply(&mut s.state, &hh_core::Action::Cheat { cheat }).unwrap();
        assert!(best_strength(&s.rules.view(&s.state)).is_some(), "the Cutter's opened");
    }
}
