//! The planner's flow model (docs/agents.md, *The planner*): every content building and
//! command as a recipe (inputs and outputs a day per copy, or per processor step), launch
//! pads as a converter, built from `content/` and the config with no per-building code.
//! A steady-state solve gives each resource's net rate for a set of buildings and a split
//! of processor steps; [`Model::days`] turns rates and stocks into days to finish a basket.
//!
//! `Fx` only (no floats): a decision can't differ between native and wasm.

use hh_core::content::{content, BuildingEffect, CommandEffect, Requirement, ResearchEffect};
use hh_core::{Fx, Session, View};

/// Days that stand for "never" (a needed resource nothing makes), per such resource.
pub const NEVER: i64 = 100_000;

/// Days a flow resource's stock on hand is spread over as supply in the solve.
const STOCK_DAYS: i64 = 40;

/// The pads' fuel, a resource: a fixed id in the engine (`shipments.rs`). The pad
/// building itself is asked of content (`roles::pad`).
pub const FUEL: &str = "propellant";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Building,
    Command,
    /// Load Launch Pads on a good, with the launch folded in: cargo in, credits out.
    Ship,
}

#[derive(Debug, Clone)]
pub struct Recipe {
    pub id: String,
    pub kind: Kind,
    /// The command a step of it runs (a `Ship`'s is the load command).
    pub command: String,
    /// A `Ship`'s good.
    pub good: Option<String>,
    pub ins: Vec<(usize, Fx)>,
    pub outs: Vec<(usize, Fx)>,
    /// Processors each copy grants.
    pub grant: Fx,
    /// Land a copy takes.
    pub land: u32,
    /// Storage each copy adds, by resource index.
    pub stores: Vec<(usize, Fx)>,
    /// Buyable or runnable now.
    pub open: bool,
    /// A command gated on owning buildings (Load Launch Pads: a Launch Pad): open once
    /// the counts hold that many.
    pub gate: Option<(String, u32)>,
    /// Research that would open it (visible, not bought), when that is all it lacks.
    pub needs: Option<String>,
    /// Content modifier keys scaling its output.
    pub mods: Vec<String>,
    /// A `Ship`'s most steps a day (per pad: the pads' cargo over the cooldown).
    pub max: Option<Fx>,
}

/// What is owned and run: copies of each building recipe, steps a day of each command.
pub type Counts = Vec<Fx>;

#[derive(Debug, Clone)]
pub struct Model {
    /// Resource ids, then the pseudo-resources a goal counts (`CARGO`, `TRADE`, `SCORE`).
    pub res: Vec<String>,
    pub recipes: Vec<Recipe>,
    /// Resources that pile up without a cap and are spent from stock (credits, science).
    pub stock_only: Vec<bool>,
    pub cap: Vec<Option<Fx>>,
    /// Research not shown yet that the first copy of a building would show (its group's
    /// reveal: content), by research id: a chain buys that building first (197).
    pub reveal: std::collections::BTreeMap<String, String>,
}

pub const CARGO: &str = "~cargo";
pub const TRADE: &str = "~trade";
pub const SCORE: &str = "~score";

impl Model {
    pub fn idx(&self, id: &str) -> usize {
        self.res.iter().position(|r| r == id).unwrap_or_else(|| panic!("planner model: no resource {id}"))
    }

    pub fn recipe(&self, id: &str) -> Option<usize> {
        self.recipes.iter().position(|r| r.id == id)
    }

    /// The model of the game now: recipes from content, open or one research away as the
    /// view says, pads from the shipments config. `axis`: the Fund command that counts as score.
    pub fn build(s: &Session, v: &View, axis: Option<&str>, cargo_good: Option<&str>) -> Model {
        let c = content();
        let mut res: Vec<String> = c.resources.iter().map(|r| r.id.clone()).collect();
        for p in [CARGO, TRADE, SCORE] {
            res.push(p.to_string());
        }
        let ix = |id: &str| res.iter().position(|r| r == id).expect("content resource");
        let cap: Vec<Option<Fx>> = res.iter().map(|id| v.resources.iter().find(|r| r.id == id.as_str()).and_then(|r| r.cap)).collect();
        let stock_only: Vec<bool> = res.iter().zip(&cap).map(|(id, c)| c.is_none() && !id.starts_with('~') && id != "land" && id != "processors").collect();
        let mut reveal = std::collections::BTreeMap::new();
        for item in c.research.iter().filter(|x| !crate::agents::roles::only_a_flag(&x.id) && !s.state.run.research.contains(&x.id)) {
            if let Some(b) = hh_core::modules::research::revealed_by(&s.state, item) {
                reveal.insert(item.id.clone(), b.to_string());
            }
        }
        let research_open = |r: &Requirement| match r {
            Requirement::Research { research } => {
                v.research.iter().find(|x| x.id == research.as_str() && (x.visible || reveal.contains_key(research)) && !x.done && !crate::agents::roles::only_a_flag(x.id)).map(|x| x.id.to_string())
            }
            _ => None,
        };
        let amounts = |m: &hh_core::content::Amounts, f: Fx| -> Vec<(usize, Fx)> { m.iter().filter(|(k, _)| k.as_str() != "boredom").map(|(k, x)| (ix(k), *x * f)).collect() };
        let adds = hh_core::modules::economy::output_adds(&s.state);
        let mut recipes = Vec::new();
        for b in &c.buildings {
            let bv = v.buildings.iter().find(|x| x.id == b.id.as_str());
            let open = bv.is_some_and(|x| x.unlocked && !x.at_limit);
            let factor = b.output_modifiers.iter().fold(Fx::ONE, |f, k| f * hh_core::modifiers::modifier(&s.rules, &s.state, k));
            let grant = b.effects.iter().map(|e| if let BuildingEffect::Grant { amount, .. } = e { *amount } else { Fx::ZERO }).sum();
            recipes.push(Recipe {
                id: b.id.clone(),
                kind: Kind::Building,
                command: String::new(),
                good: None,
                ins: amounts(&b.upkeep, Fx::ONE),
                outs: amounts(&b.produces.iter().map(|(k, x)| (k.clone(), hh_core::modules::economy::base_output(&adds, b, k, *x))).collect(), factor),
                grant,
                land: b.land,
                stores: b.effects.iter().filter_map(|e| if let BuildingEffect::Store { resource, amount } = e { res.iter().position(|r| r == resource).map(|i| (i, *amount)) } else { None }).collect(),
                open,
                gate: None,
                needs: if open { None } else { research_open(&b.requires) },
                mods: b.output_modifiers.clone(),
                max: None,
            });
        }
        // The pad converter's numbers, from the config's shipments module.
        let sp = s.rules.config.module("shipments").expect("shipments module");
        let (base_values, pad_cap, fuel, cooldown) = (sp.fx_map("base_values"), sp.fx("pad_cargo_capacity"), sp.fx("fuel_per_pad"), sp.int("launch_cooldown"));
        let load = hh_core::modules::shipments::load_amount(&s.rules, &s.state);
        let pay = hh_core::modifiers::modifier(&s.rules, &s.state, "shipment_credit_mult");
        for cmd in &c.commands {
            let cv = v.commands.iter().find(|x| x.id == cmd.id.as_str());
            let open = cv.is_some_and(|x| x.unlocked);
            let needs = if open { None } else { research_open(&cmd.requires) };
            let gate = match &cmd.requires {
                Requirement::Building { building, count } => Some((building.clone(), *count)),
                _ => None,
            };
            // The view's costs carry a research override (Efficient Dreaming).
            let ins: Vec<(usize, Fx)> = cmd.costs.iter().map(|(r, x)| (ix(r), cv.and_then(|c| c.costs.get(r).copied()).unwrap_or(*x))).collect();
            match &cmd.effect {
                Some(CommandEffect::LoadPads) => {
                    for (good, value) in &base_values {
                        if !v.pad_goods.iter().any(|g| g == good) || cargo_good.is_some_and(|g| g != good) {
                            continue;
                        }
                        let demand = v.markets.iter().find(|m| &m.good == good).and_then(|m| m.demand).unwrap_or(Fx::ONE);
                        let mut i = ins.clone();
                        i.push((ix(good), load));
                        i.push((ix(FUEL), load * fuel / pad_cap));
                        let credits = load * *value * demand * pay;
                        recipes.push(Recipe {
                            id: format!("ship:{good}"),
                            kind: Kind::Ship,
                            command: cmd.id.clone(),
                            good: Some(good.to_string()),
                            ins: i,
                            outs: vec![(ix("credits"), credits), (ix(TRADE), credits), (ix(CARGO), load)],
                            grant: Fx::ZERO,
                            land: 0,
                    stores: Vec::new(),
                            open,
                            gate: gate.clone(),
                            needs: needs.clone(),
                            mods: Vec::new(),
                            max: Some(pad_cap / load / Fx::from_int(cooldown + 1)),
                        });
                    }
                }
                Some(CommandEffect::Fund { axis: a }) if axis == Some(a.as_str()) => recipes.push(Recipe {
                    id: cmd.id.clone(),
                    kind: Kind::Command,
                    command: cmd.id.clone(),
                    good: None,
                    ins,
                    outs: vec![(ix(SCORE), Fx::ONE)],
                    grant: Fx::ZERO,
                    land: 0,
                    stores: Vec::new(),
                    open,
                    gate,
                    needs,
                    mods: Vec::new(),
                    max: None,
                }),
                // A plain converter: what it costs to what it makes (other effect commands
                // move nothing the model counts).
                None if !cmd.produces.is_empty() => {
                    let scale = cmd.scale_modifier.as_deref().map_or(Fx::ONE, |k| hh_core::modifiers::modifier(&s.rules, &s.state, k));
                    recipes.push(Recipe {
                        id: cmd.id.clone(),
                        kind: Kind::Command,
                        command: cmd.id.clone(),
                        good: None,
                        ins,
                        outs: amounts(&cmd.produces, scale),
                        grant: Fx::ZERO,
                        land: 0,
                    stores: Vec::new(),
                        open,
                        gate,
                        needs,
                        mods: Vec::new(),
                        max: None,
                    })
                }
                _ => {}
            }
        }
        Model { res, recipes, stock_only, cap, reveal }
    }

    /// The model after buying research `id`: what it opens is open, a modifier it carries
    /// scales the recipes that read it.
    pub fn with_research(&self, id: &str) -> Model {
        let mut m = self.clone();
        for r in &mut m.recipes {
            if r.needs.as_deref() == Some(id) {
                r.needs = None;
                r.open = true;
            }
        }
        let effect = content().research.iter().find(|r| r.id == id).and_then(|r| r.effect.as_ref());
        // A flat addition to a building's base output: its recipe's output grows by
        // (base + value) / base, whatever factor already scales it.
        if let Some(ResearchEffect::BuildingOutputAdd { building, resource, value }) = effect {
            let base = content().building(building).and_then(|b| b.produces.get(resource)).copied();
            let at = m.res.iter().position(|r| r == resource);
            if let (Some(base), Some(at)) = (base.filter(|b| *b > Fx::ZERO), at) {
                for r in m.recipes.iter_mut().filter(|r| r.kind == Kind::Building && r.id == *building) {
                    for o in r.outs.iter_mut().filter(|o| o.0 == at) {
                        o.1 = o.1 * (base + *value) / base;
                    }
                }
            }
        }
        if let Some(ResearchEffect::Modifier { key, value }) = effect {
            for r in &mut m.recipes {
                if r.mods.iter().any(|k| k == key) {
                    for o in &mut r.outs {
                        o.1 = o.1 * *value;
                    }
                }
            }
        }
        m
    }

    /// Counts of what the view owns and runs (commands at zero steps).
    pub fn owned(&self, v: &View) -> Counts {
        self.recipes
            .iter()
            .map(|r| match r.kind {
                Kind::Building => v.buildings.iter().find(|b| b.id == r.id.as_str()).map_or(Fx::ZERO, |b| Fx::from_int(i64::from(b.active))),
                _ => Fx::ZERO,
            })
            .collect()
    }

    /// Whether a command recipe can run with these buildings: open now, or gated on
    /// buildings the counts hold.
    pub fn runs(&self, j: usize, n: &Counts) -> bool {
        let r = &self.recipes[j];
        r.open || (r.needs.is_none() && r.gate.as_ref().is_some_and(|(b, c)| self.recipe(b).is_some_and(|i| n[i] >= Fx::from_int(i64::from(*c)))))
    }

    pub fn processors(&self, n: &Counts) -> i64 {
        self.recipes.iter().zip(n).map(|(r, x)| r.grant * *x).sum::<Fx>().floor_int()
    }

    fn pads(&self, n: &Counts) -> Fx {
        self.recipe(crate::agents::roles::pad()).map_or(Fx::ZERO, |i| n[i])
    }

    /// A `Ship` recipe's flows scale with the pads carrying it; anything else by 1.
    fn scale(&self, r: &Recipe, n: &Counts) -> Fx {
        if r.kind == Kind::Ship {
            self.pads(n)
        } else {
            Fx::ONE
        }
    }

    /// The steady state: each recipe's run fraction and each resource's net rate a day.
    /// A flow resource short of supply scales its consumers down together (the engine's
    /// partial pass, without its order); stock resources (credits, science) never limit here,
    /// their rate just goes negative. `stock` on hand counts as supply spread over
    /// [`STOCK_DAYS`] (the propellant a quest granted feeds a first launch).
    pub fn solve(&self, n: &Counts, stock: Option<&[Fx]>) -> (Vec<Fx>, Vec<Fx>) {
        let k = self.res.len();
        let mut frac = vec![Fx::ONE; self.recipes.len()];
        let mut supply = vec![Fx::ZERO; k];
        let mut demand = vec![Fx::ZERO; k];
        let held: Vec<Fx> = (0..k).map(|i| stock.filter(|_| !self.stock_only[i] && self.cap[i].is_some()).map_or(Fx::ZERO, |s| s[i].max(Fx::ZERO).mul_ratio(1, STOCK_DAYS))).collect();
        for _ in 0..8 {
            supply.copy_from_slice(&held);
            demand.iter_mut().for_each(|x| *x = Fx::ZERO);
            for (j, r) in self.recipes.iter().enumerate() {
                if n[j] <= Fx::ZERO {
                    continue;
                }
                let x = n[j] * frac[j] * self.scale(r, n);
                for &(i, a) in &r.outs {
                    supply[i] += a * x;
                }
                for &(i, a) in &r.ins {
                    demand[i] += a * x;
                }
            }
            let mut moved = false;
            for (j, r) in self.recipes.iter().enumerate() {
                if n[j] <= Fx::ZERO {
                    continue;
                }
                let mut f = frac[j];
                for &(i, _) in &r.ins {
                    if !self.stock_only[i] && demand[i] > supply[i] + Fx::EPSILON.mul_int(100) {
                        f = f.min(frac[j] * supply[i] / demand[i]);
                    }
                }
                if f < frac[j] {
                    frac[j] = f;
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
        // Net of what is made and used: the stock that fed the steps isn't a rate.
        let rates = (0..k).map(|i| supply[i] - held[i] - demand[i]).collect();
        (rates, frac)
    }

    /// The most a stock resource (credits, science) could grow a day with every step on
    /// what makes it ([`Model::most_of`]): what a plan that spends more of it than is held
    /// earns it back at. Only for the stocks some command spends or the basket asks for.
    fn earn(&self, base: &Counts, cmds: &[usize], basket: &[(usize, Fx, Option<Fx>)], stock: &[Fx]) -> Vec<Fx> {
        (0..self.res.len())
            .map(|i| {
                let asked = basket.iter().any(|b| b.0 == i) || cmds.iter().any(|&j| self.recipes[j].ins.iter().any(|x| x.0 == i));
                if self.stock_only[i] && asked {
                    self.most_of(base, i, stock, true).1.max(Fx::ZERO)
                } else {
                    Fx::ZERO
                }
            })
            .collect()
    }

    /// Days to hold every amount of `basket` (resource index, amount, most paid a day if
    /// capped: a project's rate) from `stock` at `rates`. A stock resource the plan spends
    /// faster than it earns is earned back first, at `earn`. A needed resource nothing
    /// makes counts [`NEVER`].
    pub fn days(&self, basket: &[(usize, Fx, Option<Fx>)], stock: &[Fx], rates: &[Fx], earn: &[Fx]) -> Fx {
        let grows = Fx::EPSILON.mul_int(1000);
        let mut t = Fx::ZERO;
        let mut never = 0i64;
        for &(i, need, most) in basket {
            if let Some(m) = most.filter(|m| *m > Fx::ZERO) {
                t = t.max(need / m);
            }
            let short = need - stock[i].max(Fx::ZERO);
            if short <= Fx::ZERO || (self.stock_only[i] && rates[i] <= grows) {
                continue;
            }
            if rates[i] > grows {
                t = t.max(short / rates[i]);
            } else {
                never += 1;
            }
        }
        // What the plan spends from a stock it doesn't refill is earned first.
        let mut first = Fx::ZERO;
        for i in 0..rates.len() {
            if self.stock_only[i] && rates[i] <= grows {
                let need: Fx = basket.iter().filter(|b| b.0 == i).map(|b| b.1).sum();
                let owed = need + (Fx::ZERO - rates[i]) * t.min(Fx::from_int(NEVER)) - stock[i].max(Fx::ZERO);
                if owed > Fx::ZERO {
                    if earn[i] > grows {
                        // A quarter over: earning it back is a second phase.
                        first += (owed / earn[i]).mul_ratio(5, 4);
                    } else {
                        never += 1;
                    }
                }
            }
        }
        t + first + Fx::from_int(never * NEVER)
    }

    /// [`Model::days`] without the earning back: the days the flows alone take.
    pub fn flow_days(&self, basket: &[(usize, Fx, Option<Fx>)], stock: &[Fx], rates: &[Fx]) -> Fx {
        self.days(basket, stock, rates, &vec![Fx::from_int(1_000_000_000); rates.len()])
    }

    /// A step of command `j` with the steps that feed it: for each flow input the spare
    /// supply doesn't cover, the open command making the most of it a step (Buy Titanium for
    /// a titanium load), two levels deep. Shares of one step, summing to 1.
    fn bundle(&self, j: usize, n: &Counts, rates: &[Fx], stock: &[Fx], cmds: &[usize]) -> Vec<(usize, Fx)> {
        let mut b: Vec<(usize, Fx)> = vec![(j, Fx::ONE)];
        // What is spare: the net flow, and the stock on hand as the solve spreads it.
        let mut spare: Vec<Fx> = (0..rates.len()).map(|i| rates[i] + if !self.stock_only[i] && self.cap[i].is_some() { stock[i].max(Fx::ZERO).mul_ratio(1, STOCK_DAYS) } else { Fx::ZERO }).collect();
        let mut queue = vec![(j, Fx::ONE, 0u8)];
        while let Some((q, x, depth)) = queue.pop() {
            let r = &self.recipes[q];
            for &(i, a) in &r.ins {
                if self.stock_only[i] {
                    continue;
                }
                let need = a * x * self.scale(r, n);
                let have = spare[i].max(Fx::ZERO).min(need);
                spare[i] -= have;
                let rest = need - have;
                if rest <= Fx::ZERO || depth >= 2 {
                    continue;
                }
                let feeder = cmds.iter().filter(|&&c| c != q && self.recipes[c].kind == Kind::Command).filter_map(|&c| self.recipes[c].outs.iter().find(|o| o.0 == i && o.1 > Fx::ZERO).map(|o| (o.1, c))).max();
                if let Some((out, f)) = feeder {
                    let steps = rest / out;
                    b.push((f, steps));
                    queue.push((f, steps, depth + 1));
                }
            }
        }
        let total: Fx = b.iter().map(|x| x.1).sum();
        b.iter().map(|(q, x)| (*q, *x / total)).collect()
    }

    /// The split of processor steps that finishes `basket` soonest, a part of a step at a
    /// time: each goes to the open command (with the steps that feed it, [`Model::bundle`])
    /// that cuts the days most (ties: more credits a day). Returns the counts with steps
    /// set, the days, and the rates.
    pub fn split(&self, base: &Counts, basket: &[(usize, Fx, Option<Fx>)], stock: &[Fx]) -> (Counts, Fx, Vec<Fx>) {
        let mut n = base.clone();
        let credits = self.idx("credits");
        let cmds: Vec<usize> = (0..self.recipes.len()).filter(|&j| self.recipes[j].kind != Kind::Building && self.runs(j, base)).collect();
        for (j, r) in self.recipes.iter().enumerate() {
            if r.kind != Kind::Building {
                n[j] = Fx::ZERO;
            }
        }
        // Steps are split in parts while processors are few (one processor earns, then
        // buys: a mix no whole step says).
        let procs = self.processors(base);
        let parts = if procs <= 3 { 4 } else if procs <= 8 { 2 } else { 1 };
        let unit = Fx::ONE.mul_ratio(1, parts);
        let (mut rates, _) = self.solve(&n, Some(stock));
        let earn = self.earn(base, &cmds, basket, stock);
        let best_t = self.days(basket, stock, &rates, &earn);
        // No steps at all is the answer only when nothing is left to do: its days count
        // what it would earn back at the full rate, which no part of a step matches.
        // (Far past [`NEVER`], but small enough to add to: with no processor or no command
        // to run, no step is placed and this is what comes back.)
        let mut best = (n.clone(), if best_t > Fx::ZERO { Fx::from_int(NEVER * 100) } else { best_t }, rates.clone());
        let total = procs * parts;
        for placed in 0..total {
            // Each command is judged with every step left on it (a part of a step alone
            // undersells it), then gets one part.
            let left = total - placed;
            let mut pick: Option<(Counts, Fx, Fx)> = None;
            for &j in &cmds {
                if self.recipes[j].max.is_some_and(|m| n[j] >= m) {
                    continue;
                }
                let b = self.bundle(j, &n, &rates, stock, &cmds);
                let mut full = n.clone();
                for (q, x) in &b {
                    full[*q] += *x * unit.mul_int(left);
                }
                let (rt, _) = self.solve(&full, Some(stock));
                let t = self.days(basket, stock, &rt, &earn);
                if pick.as_ref().is_none_or(|(_, bt, bc)| t < *bt || (t == *bt && rt[credits] > *bc)) {
                    let mut one = n.clone();
                    for (q, x) in &b {
                        one[*q] += *x * unit;
                    }
                    pick = Some((one, t, rt[credits]));
                }
            }
            let Some((one, _, _)) = pick else { break };
            n = one;
            rates = self.solve(&n, Some(stock)).0;
            // Every step is placed, the best prefix kept.
            let t = self.days(basket, stock, &rates, &earn);
            if t < best.1 || (t == best.1 && rates[credits] > best.2[credits]) {
                best = (n.clone(), t, rates.clone());
            }
        }
        best
    }

    /// The flow resource most over-asked by what runs (supply over demand lowest), stock
    /// on hand counted as in [`Model::solve`]: what a chain's next maker should make.
    pub fn shortest(&self, n: &Counts, stock: &[Fx]) -> Option<usize> {
        let k = self.res.len();
        let mut supply: Vec<Fx> = (0..k).map(|i| if !self.stock_only[i] && self.cap[i].is_some() { stock[i].max(Fx::ZERO).mul_ratio(1, STOCK_DAYS) } else { Fx::ZERO }).collect();
        let mut demand = vec![Fx::ZERO; k];
        for (j, r) in self.recipes.iter().enumerate() {
            if n[j] > Fx::ZERO {
                let x = n[j] * self.scale(r, n);
                for &(i, a) in &r.outs {
                    supply[i] += a * x;
                }
                for &(i, a) in &r.ins {
                    demand[i] += a * x;
                }
            }
        }
        (0..k).filter(|&i| !self.stock_only[i] && demand[i] > supply[i] + Fx::EPSILON.mul_int(100)).min_by_key(|&i| supply[i] * Fx::from_int(1000) / demand[i])
    }

    /// Every step on what makes the most of resource `i` a day (the earning phase before a
    /// spend): the counts and that rate.
    /// `ships`: launches count (a float to start shipping is earned without them: their
    /// pay comes in a lump, after the fuel is bought).
    pub fn most_of(&self, base: &Counts, i: usize, stock: &[Fx], ships: bool) -> (Counts, Fx) {
        let mut n = base.clone();
        let cmds: Vec<usize> = (0..self.recipes.len()).filter(|&j| self.recipes[j].kind != Kind::Building && (ships || self.recipes[j].kind != Kind::Ship) && self.runs(j, base)).collect();
        for (j, r) in self.recipes.iter().enumerate() {
            if r.kind != Kind::Building {
                n[j] = Fx::ZERO;
            }
        }
        let (mut rates, _) = self.solve(&n, Some(stock));
        for _ in 0..self.processors(base) {
            let mut pick: Option<(Counts, Vec<Fx>)> = None;
            for &j in &cmds {
                if self.recipes[j].max.is_some_and(|m| n[j] >= m) {
                    continue;
                }
                let mut tryn = n.clone();
                for (q, x) in self.bundle(j, &n, &rates, stock, &cmds) {
                    tryn[q] += x;
                }
                let (rt, _) = self.solve(&tryn, Some(stock));
                if pick.as_ref().is_none_or(|p| rt[i] > p.1[i]) {
                    pick = Some((tryn, rt));
                }
            }
            match pick {
                Some((tryn, rt)) if rt[i] > rates[i] => {
                    n = tryn;
                    rates = rt;
                }
                _ => break,
            }
        }
        (n, rates[i])
    }

    /// The flow resource whose shortage holds a running recipe back the most (the binding
    /// one), if any.
    pub fn binding(&self, n: &Counts) -> Option<String> {
        let (_, frac) = self.solve(n, None);
        let (j, f) = frac.iter().enumerate().filter(|(j, _)| n[*j] > Fx::ZERO).min_by_key(|(_, f)| **f)?;
        if *f >= Fx::ONE {
            return None;
        }
        // Its scarcest input: the one most over-asked.
        let mut supply = vec![Fx::ZERO; self.res.len()];
        let mut demand = vec![Fx::ZERO; self.res.len()];
        for (q, r) in self.recipes.iter().enumerate() {
            let x = n[q] * self.scale(r, n);
            for &(i, a) in &r.outs {
                supply[i] += a * x;
            }
            for &(i, a) in &r.ins {
                demand[i] += a * x;
            }
        }
        self.recipes[j].ins.iter().filter(|(i, _)| !self.stock_only[*i] && demand[*i] > supply[*i]).max_by_key(|(i, _)| demand[*i] - supply[*i]).map(|(i, _)| self.res[*i].clone())
    }
}
