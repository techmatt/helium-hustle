//! The generalist's project funding: the objective's, the timeline's own that pay and its ships
//! (docs/generalist-ships.md; which ships: `ships.rs`).
//!
//! **Who gets credits, in order.** Each day the programs' buys and commands spend first; projects drain from what
//! is left. At a look, held first: the target building's price and its land, the launches' propellant and the
//! science being saved for (with `table_hold=0` the first project takes even the target's). Then each project,
//! from what those before it leave:
//! 1. the first project (AEGIS, a wanted project, the Foundation Grant, or one that returns `LEAD_AT` percent or
//!    more); while one is open no other project or ship gets credits;
//! 2. the objective's project;
//! 3. the judged projects, best return first;
//! 4. ships: the class picked first, then further classes as credits pile up past `SHIP_PILE`.
//!
//! Before a run's first launch nothing, unless rich. While the run grows, 3 and the best class wait for
//! `EARLY_LAUNCHES` and `EARLY_PILE`, or for `SHIP_PILE`. Fund spends by its processors (`programs.rs`), the next
//! building is `pick.rs`'s, and last, idle credits buy science for Earth Tech.

use super::*;

/// Launches a run makes, and credits past what is held, before a growing run pays the
/// timeline's own projects and the best class
/// (484; strategy).
const EARLY_LAUNCHES: u32 = 3;
const EARLY_PILE: i64 = 300;

impl Generalist {
    /// Funds the objective's project from what is past the target's needs: a share of the
    /// excess each day over the next gap. The timeline's own projects that pay ([`Self::judge`]), are
    /// funded the same way beside it, from what the objective's project doesn't still need, then a ship
    /// class; under the growth rule (484) the best class first of the ships, with further classes while
    /// credits pile up, and nothing before the run's first launch.
    pub(super) fn fund_project(&mut self, p: &mut Player, aim: &Aim, target: Option<&str>) {
        // `ship_reach` (378).
        let (v, r, g) = p.view_rules_state();
        let cal = Calendar::read(r, g).unwrap_or_default();
        let earned = g.saga.timeline.as_ref().map_or(Fx::ZERO, |t| t.credits_earned);
        // (606: with all the day's unspent new science going to Earth, no research waits, and what a
        // project takes of it costs nothing saved: science made a day lately, 0 while the slider is
        // not open.)
        let sending = self.et && v.earth_tech.as_ref().is_some_and(|e| e.funnel == 100);
        let new_science = g.run.flow_average.get("science").filter(|_| sending).map_or(Fx::ZERO, |by| {
            // (A grant is no day's make.)
            let made = by.iter().filter(|(source, _)| *source != hh_core::modules::events::SOURCE);
            made.fold(Fx::ZERO, |a, (_, f)| a.saturating_add(f.produced))
        });
        let reachable = self.ship_reachable(v, cal, earned);
        // `ship_only` (385): no other class counts as open (with `ship_pref`, once that one
        // is open).
        let only = self.ship_only.filter(|o| !self.ship_pref || v.projects.iter().any(|x| x.id == *o && x.unlocked));
        // (`ships=0`, 659: none does.)
        let flies = self.ships;
        let reach = move |x: &hh_core::view::ProjectView| flies && only.is_none_or(|o| o == x.id) && reachable(x);
        // What the objective's project still needs: the timeline's own projects and the ships wait for those.
        let objective_needs: Vec<&String> = v
            .projects
            .iter()
            .filter(|x| crate::agents::fundable(x) && aimed_at(aim, x.id))
            .flat_map(|x| x.costs.iter().filter(|(r, n)| x.progress.get(*r).copied().unwrap_or(Fx::ZERO) < **n))
            .map(|(r, _)| r)
            .collect();
        let mut want: BTreeMap<String, Fx> =
            target.and_then(|t| v.building(t)).map(|b| b.cost.clone()).unwrap_or_default();
        // The table's project, while open, or one that returns many times its price (537), comes first:
        // the objective's waits for it.
        let first = self.first_project(v);
        // 299: once the Ships group is open, a ship (542: of the shortest color,
        // `ship_project`) is funded beside the rest, from what the objective's project
        // doesn't still need (none while the table's runs).
        let ship = if first.is_none() { ship_project(v, &reach) } else { None };
        // `ship_finish` (335): a class already paid into is finished first. Otherwise the pick
        // moved on as classes opened (each class once first) and left the
        // others part paid for good: on seed 4908's timeline 2 a Cutter sat with all its
        // credits and 1,093 of its 1,200 titanium while the credits went to a Dreadnought,
        // then a Carrier, and the timeline built no ship of the player's.
        let ship = match ship.filter(|_| self.ship_finish).and(started_ship(v, &reach)) {
            Some(id) => Some(id),
            None => ship,
        };
        let picks: Vec<&'static str> =
            if first.is_none() { self.judged.iter().map(|j| j.id).collect() } else { Vec::new() };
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
            let least = v.research.iter().filter(|r| self.researchable(r)).map(|r| r.cost).min();
            if Self::act2(v) {
                // (498: what its next research costs.)
                self.next_research(v).map_or(Fx::ZERO, |x| x.1)
            } else {
                least.unwrap_or(Fx::ZERO)
            }
        };
        // (484) The pads' own fuel is not the ship's: a launch for each active pad stays.
        if Self::act2(v) {
            want.insert(FUEL.to_string(), self.fuel_stock(v));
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
        let (fleet, lead, piled) = self.fleet_of(v, target, ship, first.is_some(), &reach);
        // (484: the best class is paid even while the run grows, from what the next purchase and the
        // launches leave, once a few launches have paid.)
        let early = v.run_stats.shipments >= EARLY_LAUNCHES && self.idle_credits(v, target) > Fx::from_int(EARLY_PILE);
        let mut acts = Vec::new();
        let mut funded: Vec<&str> = Vec::new();
        // A repeatable row (the Ships group's classes, 299; the grant, 448) stays open after a completion.
        // (The first in line first: each takes its rate from what those before it leave.)
        let mut line: Vec<&hh_core::view::ProjectView> = v
            .projects
            .iter()
            .filter(|x| crate::agents::fundable(x) && !(cases::shunned(x.id) && !aimed_at(aim, x.id)))
            .collect();
        line.sort_by_key(|x| {
            let aimed = first.map_or(aimed_at(aim, x.id), |id| id == x.id);
            match (aimed, picks.iter().position(|id| *id == x.id), fleet.iter().position(|id| *id == x.id)) {
                (true, _, _) => 0,
                (_, Some(i), _) => 1 + i,
                (_, _, Some(i)) => 1 + picks.len() + i,
                _ => usize::MAX,
            }
        });
        let mut given: BTreeMap<&str, Fx> = BTreeMap::new();
        for x in line {
            let ours = match first {
                Some(id) => id == x.id,
                None => aimed_at(aim, x.id),
            };
            // (A run that still grows pays them as the best class, once a few launches have paid.)
            let side = picks.contains(&x.id) && (!self.growing || piled || early);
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
                let spoken = given.get(res.as_str()).copied().unwrap_or(Fx::ZERO);
                let excess = if res == "science" && new_science > Fx::ZERO {
                    let made = new_science.mul_int(self.gap.max(1) as i64);
                    (amount(v, res) - hold).max(Fx::ZERO) + made - spoken
                } else {
                    amount(v, res) - hold - spoken
                };
                let mut rate = if ours && paid < *need && excess > Fx::ZERO {
                    (excess / Fx::from_int(self.gap.max(1) as i64)).min(most)
                } else {
                    Fx::ZERO
                };
                // (484: what stands at its cap is free: the timeline's open projects take it.)
                if Self::act2(v) && x.group != Some("ships") && res != "credits" && paid < *need && at_cap(v, res) {
                    let room = (amount(v, res) - hold - spoken).max(Fx::ZERO) / Fx::from_int(self.gap.max(1) as i64);
                    rate = rate.max(room.min(most));
                }
                // (484: before the first launch every credit and good goes to the export line:
                // at casual's looks the projects took between looks what its Refinery cost.)
                if self.opening(v) && !self.rich(v) {
                    rate = Fx::ZERO;
                }
                *given.entry(res.as_str()).or_default() += rate.mul_int(self.gap.max(1) as i64);
                if (side || first == Some(x.id)) && rate > Fx::ZERO && res == "credits" {
                    funded.push(x.id);
                }
                if x.rates.get(res).copied().unwrap_or(Fx::ZERO) != rate {
                    acts.push(Action::SetProjectRate { project: x.id.to_string(), resource: res.clone(), rate });
                }
            }
        }
        let ships = |id: &&&str| v.projects.iter().any(|x| x.id == **id && x.group == Some("ships"));
        let fleet: Vec<&'static str> =
            fleet.iter().filter(ships).filter_map(|id| content().project(id)).map(|p| p.id.as_str()).collect();
        // (551: and everything already paid into: medium and casual paid a ship's credits, and a project's, and
        // sold the goods it still owed.)
        let begun = |id: &str| v.projects.iter().any(|x| x.id == id && x.progress.values().any(|n| *n > Fx::ZERO));
        let mut goods_first: Vec<&str> = lead.into_iter().filter(|_| self.lead).collect();
        if self.owed && !self.opening(v) {
            let line = first.into_iter().chain(picks.iter().copied()).chain(fleet.iter().copied());
            goods_first.extend(line.filter(|id| Some(*id) != lead && begun(id)));
        }
        let goods_first =
            goods_first.into_iter().filter_map(|id| content().project(id)).map(|p| p.id.as_str()).collect();
        drop(reach);
        self.fleet = fleet;
        self.goods_first = goods_first;
        self.granting = first.or(picks.first().copied());
        self.side_note = self
            .judged
            .iter()
            .filter(|j| funded.contains(&j.id))
            .map(|j| format!("; funding {} (returns {} for {})", j.id, j.worth.floor_int(), j.price.floor_int()))
            .collect();
        for a in acts {
            let _ = p.apply(&a);
        }
    }
}

/// The objective is project `id`.
fn aimed_at(aim: &Aim, id: &str) -> bool {
    matches!(aim, Aim::Project(x) if x == id)
}
