//! The generalist's project funding: the objective's, its axis's rank-5 project and its ships
//! (docs/generalist-ships.md).

use super::*;

/// Credits piled up past what is held for each further project funded beside the first (484;
/// strategy).
const SHIP_PILE: i64 = 1500;
/// A class worth less than this percent of the best open one at its price is not funded beside it
/// (484; strategy).
const BESIDE_BAND: i64 = 33;
/// Launches a run makes, and credits past what is held, before a growing run pays the best class
/// (484; strategy).
const EARLY_LAUNCHES: u32 = 3;
const EARLY_PILE: i64 = 300;

impl Generalist {
    /// Its axis's rank-5 project (291), when it pays: in Act 2, open and not done, the
    /// rest of its cost at buy prices ([`Self::worth`]'s way) over what its rewards are worth
    /// a day ([`reward_gain`]) within [`LASTING_PAYBACK`] `payback`s, the bit of everything's
    /// bar for a building stretched to a timeline's life (with `rank_force`, whenever open).
    /// With the days it would take, for the note.
    pub(super) fn rank_project(&self, v: &View) -> Option<(&'static str, i64)> {
        v.earth_tech.as_ref()?;
        if self.rank_force < 0 {
            return None;
        }
        let p = content().project(roles::rank_project(self.axis)?)?;
        let x = v.projects.iter().find(|x| x.id == p.id && x.unlocked && !x.completed)?;
        let gain = p.rewards.iter().fold(Fx::ZERO, |a, r| a + reward_gain(v, r));
        // Once paid into, it stays funded while its rewards are worth anything: the gains
        // read off one day (a full store's overflow, a day's Insight) come and go.
        let started = x.progress.values().any(|n| *n > Fx::ZERO);
        if self.rank_force > 0 {
            return Some((p.id.as_str(), i64::MAX));
        }
        if gain <= Fx::ZERO {
            return started.then_some((p.id.as_str(), i64::MAX));
        }
        let left = x.costs.iter().fold(Fx::ZERO, |a, (r, n)| {
            let rest = (*n - x.progress.get(r).copied().unwrap_or(Fx::ZERO)).max(Fx::ZERO);
            a + credit_worth(v, r, rest)
        });
        let days = (left / gain).ceil_int();
        (started || days <= self.payback as i64 * LASTING_PAYBACK).then_some((p.id.as_str(), days))
    }

    /// Whether a Ships-group class can be finished by the arrival (`ship_reach`, 378): the
    /// credits it still owes within `ship_reach`% of what the timeline's earning pace brings by
    /// the arrival (its credits earned so far over its calendar days, gaps counted: timeline
    /// 1's from the reveal over days counted from 2100, so it reads low there), plus the credits
    /// on hand. Every class passes with the knob at 0, before the timeline has earned anything,
    /// or with no timeline. (A first form read the pace off the credits paid into ships: one
    /// slow start held every class shut, and the ships' pace stayed at nothing.)
    pub(super) fn ship_reachable<'v>(
        &self,
        v: &'v View,
        tday: u64,
        tleft: u64,
        earned: Fx,
    ) -> impl Fn(&hh_core::view::ProjectView) -> bool + 'v {
        let credits = |m: &BTreeMap<String, Fx>| m.get("credits").copied().unwrap_or(Fx::ZERO);
        let on = self.ship_reach > 0 && earned > Fx::ZERO && tday > 0;
        let budget = if on {
            // One i128 step (`mul_ratio`): earned × days left × percent overflows an i64 product.
            earned.mul_ratio(tleft as i64 * self.ship_reach, tday as i64 * 100).saturating_add(amount(v, "credits"))
        } else {
            Fx::MAX
        };
        move |x: &hh_core::view::ProjectView| !on || (credits(&x.costs) - credits(&x.progress)) <= budget
    }

    /// Funds the objective's project from what is past the target's needs: a share of the
    /// excess each day over the next gap. Its axis's rank-5 project, when it pays
    /// ([`Self::rank_project`]), is funded the same way beside it, from what the objective's
    /// project doesn't still need. A ship class too; under the growth rule (484) the best class
    /// first, with the timeline's own projects and further classes while credits pile up, and
    /// nothing before the run's first launch.
    pub(super) fn fund_project(&mut self, p: &mut Player, aim: &Aim, target: Option<&str>) {
        let side_days = self.rank_project(p.view());
        let side = side_days.map(|s| s.0);
        let mut side_funded = false;
        // 326 (`telescope`): the rebuild row open now, with its worth (Alert as
        // strength, science as credits), a candidate for the ship's place.
        let worth = if self.telescope {
            let (v, r, g) = p.view_rules_state();
            cases::rebuilds()
                .find(|id| Self::act2(v) && v.projects.iter().any(|x| x.id == *id && x.unlocked && !x.completed))
                .map(|id| (id, rebuild_strength(r, g), rebuild_credits(r, g, v, id)))
        } else {
            None
        };
        // `grant` (448): the grant open now, with its worth to the fleet as battle strength.
        let grant = if self.grant > 0 {
            let (v, r, g) = p.view_rules_state();
            grant_project(v)
                .filter(|_| Self::act2(v))
                .map(|id| (id, grant_strength(r, g, id).mul_ratio(self.grant, 100)))
        } else {
            None
        };
        // 326: each class once first, only once the career has felled the mothership and
        // until it holds the entry for building every class (Full Roster).
        let roster = !self.simple_ships && !roster_earned(&p.session().state) && p.session().state.saga.repelled != 0;
        // `ship_reach` (378): the timeline's calendar day and the days to its arrival.
        let (tday, tleft, earned) = p
            .session()
            .state
            .saga
            .timeline
            .as_ref()
            .map_or((0, 0, Fx::ZERO), |t| (t.day, t.arrival.saturating_sub(t.day), t.credits_earned));
        let year = p.session().rules.config.module("economy").map_or(365, |e| e.int("days_per_year")).max(1) as u64;
        let v = p.view();
        let reachable = self.ship_reachable(v, tday, tleft, earned);
        // `ship_only` (385): no other class counts as open (with `ship_pref`, once that one
        // is open).
        let only = self.ship_only.filter(|o| !self.ship_pref || v.projects.iter().any(|x| x.id == *o && x.unlocked));
        let reach = move |x: &hh_core::view::ProjectView| only.is_none_or(|o| o == x.id) && reachable(x);
        // What the objective's project still needs: the rank-5 one waits for those.
        let objective_needs: Vec<&String> = v
            .projects
            .iter()
            .filter(|x| crate::agents::fundable(x) && matches!(aim, Aim::Project(id) if id == x.id))
            .flat_map(|x| x.costs.iter().filter(|(r, n)| x.progress.get(*r).copied().unwrap_or(Fx::ZERO) < **n))
            .map(|(r, _)| r)
            .collect();
        let mut want: BTreeMap<String, Fx> =
            target.and_then(|t| v.building(t)).map(|b| b.cost.clone()).unwrap_or_default();
        // The table's project, while open, comes first: the objective's waits for it.
        let first = table_project(v);
        // 299: once the Ships group is open, a class (319: by strength per price,
        // `ship_project`) is funded beside the rest, from what the objective's project
        // doesn't still need (none while the table's runs).
        let ship = if first.is_none() {
            ship_project(v, worth, roster.then_some(self.roster_band), &reach, self.ship_band)
        } else {
            None
        };
        // `research_projects` (447): one that raises Earth's own research, while enough of the
        // calendar is left, in the ship's place (not one the objective already funds).
        let raises = if self.research_projects > 0 && Self::act2(v) && tleft >= self.research_projects * year {
            research_project(v).filter(|id| first.is_none() && !matches!(aim, Aim::Project(a) if a == id))
        } else {
            None
        };
        // `ship_finish` (335): a class already paid into is finished first. Otherwise the pick
        // moved on as classes opened (each class once first) and left the
        // others part paid for good: on seed 4908's timeline 2 a Cutter sat with all its
        // credits and 1,093 of its 1,200 titanium while the credits went to a Dreadnought,
        // then a Carrier, and the timeline built no ship of the player's.
        // (Not over a rebuild the pick put first, `telescope`.)
        let ship = match ship.filter(|id| self.ship_finish && !cases::is_rebuild(id)).and(started_ship(v, &reach)) {
            Some(id) => Some(id),
            None => ship,
        };
        // `grant` (448): in the ship's place while it is worth more at its price (none while the
        // table's project runs, as a ship).
        let grant = grant.filter(|_| first.is_none()).and_then(|(id, worth)| grant_beats(v, id, worth, &reach));
        let ship = grant.or(raises).or(ship);
        // (The objective's project leaves the target's credits: under a project the target
        // is something the run needs (a processor, a bottleneck's maker, a cost's maker), and
        // taking its credits once stalled a run short of its pad. The table's project comes
        // before every building: it is short and the next runs open on it.)
        // (`table_hold`, 354: the table's project too leaves the target's credits and the next
        // research's science, so the run grows while it is funded from the excess. Without it
        // Act 2's first run, one processor and the Blueprint Archive open, built next to
        // nothing while it funded the Archive.)
        let first_takes_all = first.is_some() && !self.table_hold;
        want.insert(
            "credits".to_string(),
            if first_takes_all { Fx::ZERO } else { held_credits(v, target) }
                + self.fuel_due(v)
                + self.research_credits(v),
        );
        let science_hold = if first_takes_all || self.starved(v, aim).is_some() {
            Fx::ZERO
        } else {
            // (484: under the growth rule, what its next research costs.)
            let grown = self.grow_focus(v).and_then(|id| v.research.iter().find(|r| r.id == id)).map(|r| r.cost);
            let least = v.research.iter().filter(|r| researchable(r)).map(|r| r.cost).min();
            if self.by_return(v) {
                // (498: what its next research costs.)
                self.next_research(v).map_or(Fx::ZERO, |x| x.1)
            } else {
                grown.or(least).unwrap_or(Fx::ZERO)
            }
        };
        // (484) The pads' own fuel is not the ship's: a launch for each active pad stays.
        if self.grows(v) {
            want.insert(crate::agents::planner::model::FUEL.to_string(), self.fuel_stock(v));
            // (And a pad's cargo of each good it ships: projects take what is past one.)
            // (Not of one the store can't hold a cargo of: a hold past the cap is dropped below.)
            let fits = |g: &str| cap(v, g).is_none_or(|c| c >= self.markets.cargo);
            // (519: but of what the best ship is behind in.)
            let lead = self.lead_goods(v);
            for g in v.pad_goods.iter().filter(|g| roles::buy(g).is_empty() && fits(g) && !lead.contains(&g.as_str())) {
                let e = want.entry(g.clone()).or_default();
                *e = (*e).max(self.markets.cargo);
            }
        }
        let (fleet, lead, piled) = self.fleet_of(v, target, ship, first.is_some(), tday, tleft, &reach);
        // (484: the best class is paid even while the run grows, from what the next purchase and the
        // launches leave, once a few launches have paid.)
        let early = v.run_stats.shipments >= EARLY_LAUNCHES && self.idle_credits(v, target) > Fx::from_int(EARLY_PILE);
        let mut acts = Vec::new();
        // A repeatable row (the Ships group's classes, 299; the grant, 448) stays open after a completion.
        // (The first in line first: each takes its rate from what those before it leave.)
        let mut line: Vec<&hh_core::view::ProjectView> =
            v.projects.iter().filter(|x| crate::agents::fundable(x)).collect();
        line.sort_by_key(|x| {
            let aimed = first.map_or(matches!(aim, Aim::Project(id) if id == x.id), |id| id == x.id);
            match (aimed, side == Some(x.id), fleet.iter().position(|id| *id == x.id)) {
                (true, _, _) => 0,
                (_, true, _) => 1,
                (_, _, Some(i)) => 2 + i,
                _ => usize::MAX,
            }
        });
        let mut given: BTreeMap<&str, Fx> = BTreeMap::new();
        for x in line {
            let ours = match first {
                Some(id) => id == x.id,
                None => matches!(aim, Aim::Project(id) if id == x.id),
            };
            let side = first.is_none() && side == Some(x.id) && !self.growing;
            // (484: while the run still grows, no ship but the best class.)
            let shipping = fleet.contains(&x.id) && (!self.growing || piled || (early && lead == Some(x.id)));
            for (res, need) in &x.costs {
                let ours = ours || ((side || shipping) && !objective_needs.contains(&res));
                let paid = x.progress.get(res).copied().unwrap_or(Fx::ZERO);
                let most = x.max_rates.get(res).copied().unwrap_or(Fx::ZERO);
                let mut hold = want.get(res).copied().unwrap_or(Fx::ZERO);
                // A target costing more than the resource's cap can't be bought from it:
                // nothing is held for it (288: Act 1's one long run priced a Solar Panel past
                // titanium's cap, and the Telescope waited on it for good).
                if cap(v, res).is_some_and(|c| hold > c) {
                    hold = Fx::ZERO;
                }
                if res == "science" {
                    hold = hold.max(science_hold);
                }
                hold += given.get(res.as_str()).copied().unwrap_or(Fx::ZERO);
                let excess = amount(v, res) - hold;
                let mut rate = if ours && paid < *need && excess > Fx::ZERO {
                    (excess / Fx::from_int(self.gap.max(1) as i64)).min(most)
                } else {
                    Fx::ZERO
                };
                // (484: what stands at its cap is free: the timeline's open projects take it.)
                if self.grows(v) && x.group != Some("ships") && res != "credits" && paid < *need && at_cap(v, res) {
                    let room = (amount(v, res) - hold).max(Fx::ZERO) / Fx::from_int(self.gap.max(1) as i64);
                    rate = rate.max(room.min(most));
                }
                // (484: before the first launch every credit and good goes to the export line:
                // at casual's looks the projects took between looks what its Refinery cost.)
                if self.opening(v) && !self.rich(v) {
                    rate = Fx::ZERO;
                }
                *given.entry(res.as_str()).or_default() += rate.mul_int(self.gap.max(1) as i64);
                side_funded |= side && rate > Fx::ZERO;
                if x.rates.get(res).copied().unwrap_or(Fx::ZERO) != rate {
                    acts.push(Action::SetProjectRate { project: x.id.to_string(), resource: res.clone(), rate });
                }
            }
        }
        let ships = |id: &&&str| v.projects.iter().any(|x| x.id == **id && x.group == Some("ships"));
        let fleet: Vec<&'static str> =
            fleet.iter().filter(ships).filter_map(|id| content().project(id)).map(|p| p.id.as_str()).collect();
        self.leading = lead.and_then(|id| content().project(id)).map(|p| p.id.as_str());
        drop(reach);
        self.fleet = fleet;
        self.granting = grant;
        self.side_note = match side_days {
            // i64::MAX days: paid into, worth nothing today (no excess energy to sell).
            Some((id, i64::MAX)) if side_funded => format!("; funding {id} (paid into)"),
            Some((id, days)) if side_funded => format!("; funding {id} (pays back in {days} days)"),
            _ => String::new(),
        };
        for a in acts {
            let _ = p.apply(&a);
        }
    }

    /// The projects paid beside the objective's, first first: the class worth most (`lead`), `ship`, and
    /// while credits pile up (`piled`) the timeline's own projects and further classes. `tabled`: the
    /// table's project is open.
    #[allow(clippy::too_many_arguments)]
    fn fleet_of<'v>(
        &self,
        v: &'v View,
        target: Option<&str>,
        ship: Option<&'v str>,
        tabled: bool,
        tday: u64,
        tleft: u64,
        reach: &dyn Fn(&hh_core::view::ProjectView) -> bool,
    ) -> (Vec<&'v str>, Option<&'v str>, bool) {
        // (484: a project takes only so much a day; while credits pile up, the next classes too.)
        let mut fleet: Vec<&str> = ship.into_iter().collect();
        // (484: the best class first, as it takes longest: at most so much a day; and none worth less
        // than a third of it at its price, whose goods are the pads' and the best class's.)
        let lone = self.grows(v) && !tabled && !self.simple_ships;
        let classes = if lone { ships_worth(v, reach) } else { Vec::new() };
        let best = classes.iter().max_by_key(|o| o.0).copied();
        let floor = best.map_or(Fx::ZERO, |o| o.0.mul_ratio(BESIDE_BAND, 100));
        let poor: Vec<&str> = classes.iter().filter(|o| o.0 < floor).map(|o| o.1).collect();
        if let Some((_, id)) = best {
            fleet.retain(|x| *x != id && !poor.contains(x));
            fleet.insert(0, id);
        }
        // (While the run grows, a ship takes only what is piled up past the next purchase.)
        let piled = self.idle_credits(v, target) > Fx::from_int(SHIP_PILE);
        if lone && (!self.growing || piled) {
            let mut spare = self.idle_credits(v, target) - Fx::from_int(SHIP_PILE);
            // The timeline's own projects first, cheapest first: they pay for longest. (The grant
            // only in the timeline's first half: later its points come too late to pay for the
            // Carrier its credits would build.)
            let mut rows: Vec<(Fx, &str)> = v
                .projects
                .iter()
                .filter(|x| crate::agents::fundable(x) && x.group != Some("ships") && !fleet.contains(&x.id))
                .filter(|x| !x.repeatable || (self.grant > 0 && tleft > tday))
                .filter(|x| {
                    x.costs.iter().all(|(r, n)| {
                        x.progress.get(r).is_some_and(|p| p >= n)
                            || amount(v, r) >= *n
                            || owns_maker(v, r)
                            || buyable(v, r)
                    })
                })
                .map(|x| (priced(&x.costs), x.id))
                .collect();
            rows.sort();
            for (_, id) in rows {
                if spare > Fx::ZERO {
                    fleet.push(id);
                    spare -= Fx::from_int(SHIP_PILE);
                }
            }
            while spare > Fx::ZERO {
                let next = {
                    let open =
                        |x: &hh_core::view::ProjectView| !fleet.contains(&x.id) && !poor.contains(&x.id) && reach(x);
                    started_ship(v, &open).or_else(|| ship_project(v, None, None, &open, self.ship_band))
                };
                let Some(id) = next else { break };
                fleet.push(id);
                spare -= Fx::from_int(SHIP_PILE);
            }
        }
        if self.simple_ships && self.grows(v) && !tabled && piled {
            for _ in 0..self.beside {
                let next = {
                    let open = |x: &hh_core::view::ProjectView| !fleet.contains(&x.id) && reach(x);
                    started_ship(v, &open).or_else(|| ship_project(v, None, None, &open, self.ship_band))
                };
                fleet.extend(next);
            }
        }
        (fleet, best.map(|o| o.1), piled)
    }
}

/// A Ships-group class is open (299).
pub(super) fn ships_open(v: &View) -> bool {
    v.projects.iter().any(|x| x.group == Some("ships") && x.repeatable && x.unlocked)
}

/// Whether the career holds an achievement for ships of several classes (Full Roster, 321), read
/// off content by its condition (no entry named).
pub(super) fn roster_earned(g: &hh_core::GameState) -> bool {
    content().achievements.iter().any(|a| {
        matches!(a.condition, hh_core::content::AchievementCondition::ShipClassesBuilt { .. })
            && g.career.achievements.contains(&a.id)
    })
}
