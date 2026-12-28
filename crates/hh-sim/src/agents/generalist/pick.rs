//! What the generalist buys: the building it works toward, what a building is worth and
//! makes, the Mass Driver's good and the makers it idles.

use super::*;

impl Generalist {
    /// Credits a building's next copy is worth: credits, plus each other cost at its buy
    /// command's price a unit ([`MADE_SHARE`] of it when a building it owns makes it).
    pub(super) fn worth(v: &View, b: &BuildingView) -> Fx {
        b.cost.iter().fold(Fx::ZERO, |a, (r, n)| a + credit_worth(v, r, *n))
    }

    /// What a day of one more `b` makes, in credits: each product at the pads' price
    /// when a pad carries it, else at [`MADE_SHARE`] of its buy price (energy at
    /// [`ENERGY_VALUE`]); a processor at the credit command's credits a step.
    pub(super) fn gain(&self, v: &View, b: &BuildingView) -> Fx {
        let pads = v.pads.iter().any(|x| x.active);
        let mut g = Fx::ZERO;
        for (r, x) in b.produces {
            let unit = match self.prices.get(r) {
                Some(price) if pads => *price,
                _ if r == "energy" => Fx::from_int(ENERGY_VALUE),
                _ => unit_price(r).mul_int(MADE_SHARE) / Fx::from_int(100),
            };
            g += *x * unit;
        }
        // A Mass Driver segment (272): its cargo a day of the good it carries, at the pads'
        // price, once a good it could carry is made.
        // (Its full cargo, not only the good's surplus: a segment counts as eating its cargo,
        // so the starve-nothing rule buys the makers that fill it. 277 valued only the surplus:
        // t2 credits -14% on seeds 1-8.)
        if b.id == MASS_DRIVER {
            if let Some(good) = self.driver_good(v) {
                g += self.markets.load * self.prices.get(&good).copied().unwrap_or(Fx::ZERO);
            }
        }
        // A Meditation Garden (277): its relief on each Dream a day, boredom priced.
        let relief = dream_relief(b.id);
        if relief > Fx::ZERO {
            g += relief * dreams_a_day(v) * boredom_price(v);
        }
        // A Recreation Dome's daily cut (361), boredom priced.
        g += daily_relief(v, b.id) * boredom_price(v);
        if grants(b.id) {
            // A step a processor it grants (272: the Cryo Data Center's 3 were
            // valued as one).
            let step = earner_cmd(v).map_or(Fx::ZERO, |c| step_credits(v, c));
            g += step * granted(b.id);
        }
        g
    }

    /// The good the Mass Driver should carry (272): of the goods a pad may take now, the one
    /// its owned buildings make most of a day, in credits at the pads' price (idle copies
    /// count: a glutted maker's good is what the driver is for).
    pub(super) fn driver_good(&self, v: &View) -> Option<String> {
        let goods = if self.grows(v) { self.goods(v) } else { v.pad_goods.as_slice() };
        goods
            .iter()
            .map(|g| (g, could_make_a_day(v, g) * self.prices.get(g).copied().unwrap_or(Fx::ZERO)))
            .filter(|(_, x)| *x > Fx::ZERO)
            .max_by_key(|(_, x)| *x)
            .map(|(g, _)| g.clone())
    }

    /// Points the Mass Driver at [`Self::driver_good`] when it carries none or a good no
    /// longer made (272).
    pub(super) fn steer_driver(&self, p: &mut Player) {
        let v = p.view();
        let Some(d) = &v.mass_driver else { return };
        let Some(best) = self.driver_good(v) else { return };
        let keep =
            d.good.as_deref().is_some_and(|g| v.pad_goods.iter().any(|x| x == g) && could_make_a_day(v, g) > Fx::ZERO);
        if !keep {
            let _ = p.apply(&Action::SetMassDriverGood { good: Some(best) });
        }
    }

    /// What grants processors (or the maker of what it lacks): while fewer than `upto`
    /// whatever it costs, past that only within patience.
    pub(super) fn rank_processors(&self, v: &View, upto: u32) -> Option<(String, &'static str)> {
        let b = v
            .buildings
            .iter()
            .filter(|b| b.unlocked && !b.at_limit && grants(b.id) && !cases::never(b.id))
            // (Per processor granted, 272: the Cryo Data Center's 3.)
            .min_by_key(|b| Self::worth(v, b) / granted(b.id).max(Fx::ONE))?;
        let reach = self.income.rate.mul_int(self.patience as i64) + amount(v, "credits");
        if v.processors >= upto && (upto < self.rank_procs || Self::worth(v, b) > reach) {
            return None;
        }
        // (484: past the first few, none a growing run has no energy for: one stood at 0 energy
        // for two thousand days with a Data Center to every Solar Panel or so. A grown run buys
        // on: a rank's Fund research is paid for in processors.)
        let eats = b.upkeep.get("energy").copied().unwrap_or(Fx::ZERO);
        if self.growing && v.processors >= self.rank_procs && self.spare_after_sales(v) < eats {
            return None;
        }
        if reachable(v, b) {
            return Some((b.id.to_string(), "the rank's processors"));
        }
        let missing = b.cost.keys().find(|r| *r != "credits" && amount(v, r) < b.cost[*r] && !owns_maker(v, r));
        missing.and_then(|r| chain_maker(v, r)).map(|m| (m, "the rank's processors"))
    }

    /// `pg_run`'s pick: in Act 2 the table's `Build` rows up to that many (332).
    pub(super) fn pg_each_run(&self, v: &View) -> Option<(String, &'static str)> {
        if !Self::act2(v) {
            return None;
        }
        let owned = |id: &str| v.building(id).map_or(0, |b| b.owned);
        cases::builds()
            .find(|(b, upto)| {
                owned(b) < self.pg_run.min(*upto)
                    && v.building(b).is_some_and(|x| x.unlocked && !x.at_limit && reachable(v, x))
            })
            .map(|(b, _)| (b.to_string(), "a special case, each run"))
    }

    /// (544) While the quest's building, or before a run's first launch every maker of what the pads
    /// sell, waits on its research: a first open maker of what one of them is built of or eats, paid for
    /// and powered now. (An Excavator needs no research; the player stood by until Basic Blueprints.)
    fn ahead_of_research(&self, v: &View, aim: &Aim) -> Option<String> {
        let waits = |b: &&BuildingView| !b.unlocked && building_research(v, b.id).is_some();
        let sold = |b: &&BuildingView| b.produces.keys().any(|r| self.goods(v).contains(r));
        let next: Vec<&BuildingView> = match aim {
            Aim::Build(id) if !self.grows(v) => v.building(id).into_iter().filter(waits).collect(),
            _ if self.opening(v) && !v.buildings.iter().any(|b| sold(&b) && b.unlocked) => {
                v.buildings.iter().filter(sold).filter(waits).collect()
            }
            _ => return None,
        };
        let spare = flows(v).get("energy").map_or(Fx::ZERO, |(made, used)| *made - *used);
        let ready = |m: &String| {
            v.building(m).is_some_and(|b| {
                b.cost.iter().all(|(r, n)| amount(v, r) >= *n) && b.upkeep.get("energy").is_none_or(|e| *e <= spare)
            })
        };
        next.iter()
            .flat_map(|b| b.cost.keys().chain(b.upkeep.keys()))
            .filter(|r| !matches!(r.as_str(), "credits" | "energy") && !owns_maker(v, r))
            .find_map(|r| cheapest_maker(v, r).filter(ready))
    }

    /// The building to work toward now (before resolving), with why.
    pub(super) fn pick(&self, v: &View, r: &Rules, aim: &Aim) -> Option<(String, &'static str)> {
        let owned = |id: &str| v.building(id).map_or(0, |b| b.owned);
        // (484: under the growth rule the quest waits until its credits are on hand, or nothing
        // pays back soon: saved for from a run's first days, it kept the run from its first launch.)
        let grows = self.grows(v);
        let asked = match aim {
            Aim::Build(id) => v.building(id).filter(|b| b.unlocked && !b.at_limit),
            _ => None,
        };
        let quest = |b: &BuildingView| Some((b.id.to_string(), "the quest's building"));
        if let Some(b) = asked.filter(|b| !grows || credits_price(b) <= amount(v, "credits")) {
            return quest(b);
        }
        if let Aim::Build(id) = aim {
            if let Some(b) = asked.filter(|_| !grows) {
                return quest(b);
            }
            // Behind research (272): a science maker first, as a rank's research.
            if !grows && building_research(v, id).is_some() && !owns_maker(v, "science") {
                if let Some(m) = chain_maker(v, "science") {
                    return Some((m, "the quest's research"));
                }
            }
        }
        if let Some(m) = self.ahead_of_research(v, aim) {
            return Some((m, "ahead of the research"));
        }
        // The Mass Driver's pulse (272): an energy cap under it never launches, so energy
        // storage comes first (Batteries).
        if let Some(d) = &v.mass_driver {
            if cap(v, "energy").is_some_and(|c| c < d.energy) {
                if let Some(s) = cheapest_store(v, "energy") {
                    return Some((s, "the Mass Driver's pulse"));
                }
            }
        }
        // (484: under the growth rule energy is a purchase like another, priced there.)
        // (And a maker is bought here only while it can be paid for: waited for, one priced past
        // the ice on hand held every purchase back for years.)
        let scarce =
            bottleneck(v).filter(|r| !self.late && !(grows && r == "energy")).and_then(|res| cheapest_maker(v, &res));
        let payable = |id: &str| v.building(id).is_some_and(|b| b.cost.iter().all(|(r, n)| amount(v, r) >= *n));
        if let Some(m) = scarce.clone().filter(|m| !grows || payable(m)) {
            return Some((m, "a bottleneck's maker"));
        }
        // (484: no lab, and most research stays hidden.)
        if let Some(id) = self.first_lab(v).filter(|_| !self.late) {
            return Some((id.to_string(), "the first lab"));
        }
        // (498: a project whose credits are all paid waits on goods alone: a maker of the slowest.)
        if let Aim::Project(id) = aim {
            let paid = |x: &hh_core::view::ProjectView| x.id == id && owed(x, "credits") <= Fx::ZERO;
            if self.goal_goods && self.by_return(v) && !self.late && v.projects.iter().any(paid) {
                if let Some(m) = self.slowest_cost_maker(v, id).filter(|m| payable(m)) {
                    return Some((m, "the project's slowest cost"));
                }
            }
        }
        // `grow` (484): what pays back soonest, while that is soon.
        let growth = if grows && !self.late { self.growth(v) } else { None };
        // `by_return` (498): research that pays its science back sooner goes first: its credits gather.
        if self.research_credits(v) > Fx::ZERO {
            let sooner = |c: Choice| growth.as_ref().is_none_or(|x| c.days < x.days);
            // (A purchase the credits past the research's cover goes ahead.)
            let spare = amount(v, "credits") - self.research_credits(v);
            let covered = growth.as_ref().and_then(|x| v.building(&x.id)).is_some_and(|b| credits_price(b) <= spare);
            if !covered && (self.cheap_first(v).is_some() || self.saving_for(v).is_some_and(sooner)) {
                return None;
            }
        }
        if let Some(x) = growth.as_ref().filter(|x| self.opening(v) || self.pays_soon(x)) {
            return Some((x.id.clone(), "growth"));
        }
        if let Some(m) = scarce {
            return Some((m, "a bottleneck's maker"));
        }
        if let Some(b) = asked {
            return quest(b);
        }
        if let Aim::Build(id) = aim {
            if grows && building_research(v, id).is_some() && !owns_maker(v, "science") {
                if let Some(m) = chain_maker(v, "science") {
                    return Some((m, "the quest's research"));
                }
            }
        }
        // `shipper` (335): in Act 2 the export line right after a bottleneck's maker, ahead of
        // the boredom cap and a rank's or project's processors and labs: the hands-free set's
        // economy builds its He-3 pad in a run's first days.
        // (Once the pad's own materials are made: before the Smelter, a pad and its Refinery
        // ate the energy its titanium's buys needed, and seed 4908's runs stalled.)
        let pad_made = v
            .building(roles::pad())
            .is_some_and(|b| b.cost.keys().filter(|r| *r != "credits" && *r != "energy").all(|r| owns_maker(v, r)));
        if let Some(x) = export_line(v).filter(|_| self.shipper && Self::act2(v) && pad_made && !grows) {
            return Some(x);
        }
        // The axis's tool command, once open (not under a project, as [`Self::tool_seats`]):
        // a maker of each input it lacks (245: Dream's He-3), ahead of the cap's building
        // (after it, the Humanist never got its refinery: 0 of 24 seeds reached rank 5).
        if let Some(tool) = self.boredom_tool(v).filter(|t| command_unlocked(v, t) && !matches!(aim, Aim::Project(_))) {
            let lacks: Vec<&str> = tool_inputs(v, tool).map(|(r, _)| r).filter(|r| !owns_maker(v, r)).collect();
            if let Some(m) = lacks.into_iter().find_map(|r| chain_maker(v, r)) {
                return Some((m, "the tool's input"));
            }
        }
        // `dream_procs` (378): with the boredom tool running, processors up to that many, so
        // the tool's seats (Dream's: enough to meet the day's growth) leave main's and Fund's.
        // Ahead of the cap's building: after it, a Dome was always there to buy first.
        if self.dream_procs > v.processors && Self::act2(v) && !matches!(aim, Aim::Project(_)) {
            let running = self.boredom_tool(v).is_some_and(|t| command_unlocked(v, t))
                && v.boredom.cap.is_some_and(|c| v.boredom.amount.mul_int(100) >= c.mul_int(self.tool_at));
            if running {
                if let Some(x) = self.rank_processors(v, self.dream_procs) {
                    return Some((x.0, "the tool's processors"));
                }
            }
        }
        // Boredom at `cap_at`% of its cap or past: a building that raises the cap (the run's own clock).
        if !matches!(aim, Aim::Project(_))
            && cap(v, "boredom").is_some_and(|c| amount(v, "boredom").mul_int(100) >= c.mul_int(self.cap_at))
        {
            // `dream_tool` (366; on since 367): a Dream's relief building (the Meditation Garden) first,
            // once Dream itself is open (before, a Garden relieves nothing).
            let dreams = self.dream && self.tool().is_some_and(|t| command_unlocked(v, t));
            let garden = v
                .buildings
                .iter()
                .filter(|b| dreams && b.unlocked && !b.at_limit && dream_relief(b.id) > Fx::ZERO)
                .min_by_key(|b| Self::worth(v, b));
            // (484: under the growth rule either only while the days it adds earn its price back.)
            let pays = |b: &&BuildingView| !grows || Self::worth(v, b) <= self.dome_worth(v, b);
            if let Some(b) = garden.filter(pays) {
                return Some((b.id.to_string(), "the Dream's garden"));
            }
            let dome = v
                .buildings
                .iter()
                .filter(|b| b.unlocked && !b.at_limit && !cases::never(b.id) && stores(b.id, "boredom"))
                .min_by_key(|b| Self::worth(v, b));
            if let Some(b) = dome.filter(pays) {
                return Some((b.id.to_string(), "boredom's cap"));
            }
        }
        // `ship_day` (340): past that run day, with a ship class open, nothing after the
        // boredom cap's building but `pg_run`'s Proving Grounds (Earth Tech's, not the run's):
        // the run's last days pay a new copy back too little.
        if self.late {
            return self.pg_each_run(v);
        }
        let pad = roles::pad();
        match aim {
            Aim::Ship(_) | Aim::Trade if owned(pad) == 0 && v.building(pad).is_some_and(|b| b.unlocked) => {
                return Some((pad.to_string(), "the quest's pad"))
            }
            Aim::Ship(res) if !owns_maker(v, res) => {
                if let Some(m) = chain_maker(v, res) {
                    return Some((m, "the quest's good"));
                }
            }
            // A rank: a second processor first (the objective's engine), then its Fund
            // command's research (science made, more makers while one is earned within
            // patience), then processors up to `rank_procs` and on within patience.
            Aim::Rank => {
                if let Some(x) = self.rank_processors(v, 2) {
                    return Some(x);
                }
                if !self.by_return(v) && !command_unlocked(v, roles::fund(self.axis)) {
                    if let Some(m) = chain_maker(v, "science") {
                        let reach = self.income.rate.mul_int(self.patience as i64) + amount(v, "credits");
                        let enough = grows && v.building(&m).is_some_and(|b| b.owned >= growth::LABS);
                        if enough {
                            // (484: a few labs do; the rest is bought.)
                        } else if !owns_maker(v, "science")
                            || v.building(&m).is_some_and(|b| Self::worth(v, b) <= reach)
                        {
                            return Some((m, "the rank's research"));
                        }
                    }
                }
                if let Some(x) = self.rank_processors(v, self.rank_procs) {
                    return Some(x);
                }
            }
            // A project: its credit engine first, a second processor (the expert's).
            Aim::Project(_) => {
                if let Some(x) = self.rank_processors(v, 2) {
                    return Some((x.0, "the project's processors"));
                }
            }
            _ => {}
        }
        // The export line, the run's credit engine: a pad, and a maker of what pads carry.
        // (Not under a rank or a project when the table says so: the processors earn.)
        let ships = shipping(aim, Self::act2(v));
        if let Some(x) = export_line(v).filter(|_| ships && !grows) {
            return Some(x);
        }
        // `pg_run` (332): in Act 2 the table's `Build` rows up to that many, under any aim that
        // reaches this far, after the export line's rows in this order (not gated on a pad
        // owned): the hands-free set's Proving Grounds in every run, behind the growth.
        if let Some(x) = self.pg_each_run(v) {
            return Some(x);
        }
        // An earner it has unlocked but can't run for want of an input's maker: that maker.
        if let Some(m) = earner_input(v) {
            return Some((m, "an earner's input"));
        }
        // A project's costs: each made.
        if let Aim::Project(id) = aim {
            let costs = v
                .projects
                .iter()
                .find(|x| x.id == id)
                .map(|x| x.costs.keys().cloned().collect::<Vec<_>>())
                .unwrap_or_default();
            for r in costs.iter().filter(|r| *r != "credits" && !owns_maker(v, r)) {
                if let Some(m) = chain_maker(v, r) {
                    return Some((m, "the project's costs"));
                }
            }
            if let Some(m) = self.slowest_cost_maker(v, id) {
                return Some((m, "the project's slowest cost"));
            }
        }
        if ships && owned(pad) > 0 {
            for res in cases::make_once_shipping() {
                if !owns_maker(v, res) {
                    if let Some(m) = cheapest_maker(v, res) {
                        return Some((m, "a special case"));
                    }
                }
            }
        }
        // A good piling at its cap that the pads carry, with no pad on it short of full and
        // loading (403: a returning pad takes nothing): another pad, its outlet. (406) Not while
        // a full pad on it is back but held by its launch's energy (405) or propellant: another
        // pad would only fill and wait too (the energy maker or the fuel buy is the fix).
        if ships && !grows && v.building(pad).is_some_and(|b| b.unlocked && reachable(v, b)) {
            let held = |g: &str| {
                v.pads.iter().any(|x| {
                    x.active
                        && x.good.as_deref() == Some(g)
                        && x.cooldown == 0
                        && x.cargo >= x.capacity
                        && (!x.powered || !x.fueled)
                })
            };
            let piling = v
                .pad_goods
                .first()
                .into_iter()
                .any(|g| at_cap(v, g) && !crate::agents::pad_takes(v, g) && !(self.outlet_hold && held(g)));
            if piling {
                return Some((pad.to_string(), "an outlet for a full store"));
            }
        }
        // A pad with nothing to carry: a maker of its good.
        if let Some(g) = v
            .pads
            .iter()
            .filter(|x| ships && x.active)
            .find_map(|x| x.good.as_deref().filter(|g| !owns_maker(v, g) && amount(v, g) <= Fx::ZERO))
        {
            if let Some(m) = chain_maker(v, g) {
                return Some((m, "a pad's good"));
            }
        }
        // A bit of everything: the useful building of fastest payback (its worth over what a
        // day of it makes, [`Self::gain`]). Under a rank only one that pays itself back
        // within `payback` days; under a project none (it held the project's credits and
        // goods for buildings the run then never needed; 272 tried a maker of the project's
        // slowest material, and Artificial Cognition came later and timeline 2 earned less).
        // The speculators' engines (310), under any aim: they guard the launches' credits.
        if let Some(x) = self.engine(v, r) {
            return Some(x);
        }
        let project = matches!(aim, Aim::Project(_));
        // (484: a project takes only its funding cap a day, so the run grows beside it.)
        if project && grows {
            let slow = growth.filter(|x| x.days <= Fx::from_int(self.slow_payback(v)));
            return slow.map(|x| (x.id, "slow growth beside the project"));
        }
        if project {
            return None;
        }
        // The table's own counts (297): ahead of the bit of everything.
        if let Some((b, _)) = cases::builds().find(|(b, upto)| {
            owned(b) < (if grows { self.pg_run.min(*upto) } else { *upto })
                && v.building(b).is_some_and(|x| x.unlocked && !x.at_limit && reachable(v, x))
        }) {
            return Some((b.to_string(), "a special case"));
        }
        if grows {
            return growth.filter(|x| x.days <= Fx::from_int(self.slow_payback(v))).map(|x| (x.id, "slow growth"));
        }
        let payback = |b: &BuildingView| Self::worth(v, b) / self.gain(v, b).max(Fx::ONE / Fx::from_int(100));
        let best = v.buildings.iter().filter(|b| useful(v, b) && (ships || b.id != pad)).min_by_key(|b| payback(b))?;
        // Cheap research comes first: growth waits while its science is being bought (not
        // while a rank is funded: then no science is bought, [`Self::programs`]).
        let funded_rank = *aim == Aim::Rank && command_unlocked(v, roles::fund(self.axis));
        if self.research_first(v).is_some() && !funded_rank {
            return None;
        }
        if *aim != Aim::Rank || payback(best) <= Fx::from_int(self.payback as i64) {
            return Some((best.id.to_string(), "a bit of everything"));
        }
        None
    }

    /// In Act 1 (430), while the credits on hand cover what the project still owes of them, a
    /// maker of the material that would take longest to finish at what owned makers spare of
    /// it, while that is past [`SLOW_COST_DAYS`]. (With one Fabricator, the Telescope's last
    /// circuits came at a tenth a day for ~1,500 days while credits piled up past 30,000; a
    /// second was bought, or not, by chance before the project opened.) The maker's price may
    /// still dip into the credits the project owes. In Act 2 once the project's credits are all paid
    /// (498: casual's Artificial Cognition waited three timelines on one Fabricator's circuits) or
    /// credits pile up.
    pub(super) fn slowest_cost_maker(&self, v: &View, id: &str) -> Option<String> {
        let x = v.projects.iter().find(|x| x.id == id)?;
        let paid = self.goal_goods && self.by_return(v) && owed(x, "credits") <= Fx::ZERO;
        if Self::act2(v) && !self.rich(v) && !paid {
            return None;
        }
        if owed(x, "credits") > amount(v, "credits") {
            return None;
        }
        let (r, d) = slowest_cost(v, x)?;
        (d > Fx::from_int(SLOW_COST_DAYS)).then(|| cheapest_maker(v, r)).flatten()
    }

    /// Buys toward its target while it can; returns the target it is left saving for.
    pub(super) fn build(&mut self, p: &mut Player, aim: &Aim) -> Option<String> {
        for _ in 0..8 {
            let (v, r, _) = p.view_rules_state();
            let (id, why) = self.pick(v, r, aim)?;
            // Resolved a few steps (an energy maker may itself need storage).
            let mut id = id;
            for _ in 0..3 {
                id = resolve(v, &id).to_string();
            }
            self.note = format!("{why}: {id}");
            // (484) The launches' propellant is paid for first.
            let due = self.fuel_due(v);
            let price = v.building(&id).map_or(Fx::ZERO, credits_price);
            if due > Fx::ZERO && amount(v, "credits") - price < due {
                return Some(id);
            }
            if !try_buy(p, &id) {
                return Some(id);
            }
            // `one_view`: the next pick reads this copy and what it cost.
            p.refresh();
        }
        None
    }

    /// The goods the objective project still lacks, while the energy is out and its credits are paid
    /// (498; not under the growth rule, which plans energy). Then only their makers get the energy: some
    /// careers never left Act 1, the Telescope owed its last science for good, as Run Simulations or
    /// makers of goods at their caps ate what its labs needed, every store too small for the next panel.
    pub(super) fn starved(&self, v: &View, aim: &Aim) -> Option<Vec<String>> {
        let Aim::Project(id) = aim else { return None };
        if self.grows(v) || amount(v, "energy") >= Fx::from_int(i64::from(v.processors)) {
            return None;
        }
        let x = v.projects.iter().find(|x| x.id == *id && !x.completed && owed(x, "credits") <= Fx::ZERO)?;
        let lacks = x.costs.keys().filter(|r| owed(x, r) > amount(v, r)).cloned().collect();
        Some(lacks)
    }

    /// Idles a [`glutted`] maker, and runs it again once it isn't. (249: in seed 0's Act 2
    /// runs refineries and the smelter ate the regolith a Storage Depot needed as fast as it
    /// came, into capped He-3 and titanium, until the run went stale.)
    /// (405) While a pad's launch waits on the energy it draws (`launch_waits_on_energy`), a
    /// maker with energy upkeep idles too, so the launch's energy gathers (Act 1's first launch
    /// on two Solar Panels otherwise waited for a third: ~60 days on seed 1).
    /// (406) A pad returning within `max_gap` days counts as taking its good (`glutted`'s
    /// horizon): idled while it returns (403), the makers stayed off until the next look,
    /// up to `max_gap` days, and the pad came back to a store too small to fill it.
    pub(super) fn idle_makers(&mut self, p: &mut Player) {
        let horizon = if self.return_room { u32::try_from(self.max_gap).unwrap_or(u32::MAX) } else { 0 };
        let v = p.view();
        let waits = crate::agents::launch_waits_on_energy(v) || self.launch_due(v);
        let starved = self.starved(v, &self.aim);
        let spared = |b: &hh_core::view::BuildingView| {
            starved.as_ref().is_some_and(|lacks| !lacks.iter().any(|r| b.produces.contains_key(r)))
        };
        let eats_energy = |b: &hh_core::view::BuildingView| {
            !b.produces.is_empty() && !b.produces.contains_key("energy") && b.upkeep.contains_key("energy")
        };
        // `grow` (484): short of energy, what earns least for it goes off.
        let (off, bought) = if self.grows(v) { self.energy_plan(v) } else { (BTreeMap::new(), Fx::ZERO) };
        let sets: Vec<Action> = v
            .buildings
            .iter()
            .filter(|b| b.owned > 0)
            .filter_map(|b| {
                let want = if glutted(v, b, horizon) || ((waits || spared(b)) && eats_energy(b)) {
                    0
                } else {
                    b.owned - off.get(b.id).copied().unwrap_or(0).min(b.owned)
                };
                (b.active != want).then(|| Action::SetActive { building: b.id.to_string(), active: want })
            })
            .collect();
        self.bought = bought;
        for a in sets {
            let _ = p.apply(&a);
        }
    }
}
