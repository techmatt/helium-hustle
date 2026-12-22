//! The planner's flow model (docs/planner.md, *The model*): every content building and
//! command as a recipe (inputs and outputs a day per copy, or per processor step), launch
//! pads as a converter, built from `content/` and the config with no per-building code.
//! A steady-state solve gives each resource's net rate for a set of buildings and a split
//! of processor steps ([`Model::solve`]); what the steps earn on top of it is `econ.rs`'s,
//! the decisions `under.rs`'s.
//!
//! `Fx` only (no floats): a decision can't differ between native and wasm.

use hh_core::content::{content, BuildingEffect, CommandEffect, Requirement, ResearchEffect};
use hh_core::{Fx, Session, View};

/// Days a flow resource's stock on hand is spread over as supply in the solve.
const STOCK_DAYS: i64 = 40;

/// The pads' fuel, a resource: a fixed id in the engine (`shipments.rs`). The pad
/// building itself is asked of content (`roles::pad`).
pub const FUEL: &str = "propellant";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Building,
    Command,
    /// Load Pads on a good, with the launch folded in: cargo in, credits out.
    Ship,
}

#[derive(Debug, Clone)]
pub struct Recipe {
    pub id: String,
    pub kind: Kind,
    /// The command a step of it runs (a `Ship`'s is the load command).
    pub command: String,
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
    /// A command gated on owning buildings (Load Pads: a Launch Pad): open once
    /// the counts hold that many.
    pub gate: Option<(String, u32)>,
    /// Research that would open it (visible, not bought), when that is all it lacks.
    pub needs: Option<String>,
    /// Content modifier keys scaling its output.
    pub mods: Vec<String>,
    /// A `Ship`'s most steps a day (per pad: the pads' cargo over the return timer and a day;
    /// 403: an upper bound, as a pad loads only once back).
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
        let cap: Vec<Option<Fx>> =
            res.iter().map(|id| v.resources.iter().find(|r| r.id == id.as_str()).and_then(|r| r.cap)).collect();
        let stock_only: Vec<bool> = res
            .iter()
            .zip(&cap)
            .map(|(id, c)| c.is_none() && !id.starts_with('~') && id != "land" && id != "processors")
            .collect();
        let mut reveal = std::collections::BTreeMap::new();
        for item in c
            .research
            .iter()
            .filter(|x| !crate::agents::roles::only_a_flag(&x.id) && !s.state.run.research.contains(&x.id))
        {
            if let Some(b) = hh_core::modules::research::revealed_by(&s.state, item) {
                reveal.insert(item.id.clone(), b.to_string());
            }
        }
        let research_open = |r: &Requirement| match r {
            Requirement::Research { research } => v
                .research
                .iter()
                .find(|x| {
                    x.id == research.as_str()
                        && (x.visible || reveal.contains_key(research))
                        && !x.done
                        && !crate::agents::roles::only_a_flag(x.id)
                })
                .map(|x| x.id.to_string()),
            _ => None,
        };
        let amounts = |m: &hh_core::content::Amounts, f: Fx| -> Vec<(usize, Fx)> {
            m.iter().filter(|(k, _)| k.as_str() != "boredom").map(|(k, x)| (ix(k), *x * f)).collect()
        };
        let adds = hh_core::modules::economy::base_changes(&s.state);
        let mut recipes = Vec::new();
        for b in &c.buildings {
            let bv = v.buildings.iter().find(|x| x.id == b.id.as_str());
            let open = bv.is_some_and(|x| x.unlocked && !x.at_limit);
            let factor =
                b.output_modifiers.iter().fold(Fx::ONE, |f, k| f * hh_core::modifiers::modifier(&s.rules, &s.state, k));
            let grant = b
                .effects
                .iter()
                .map(|e| if let BuildingEffect::Grant { amount, .. } = e { *amount } else { Fx::ZERO })
                .sum();
            recipes.push(Recipe {
                id: b.id.clone(),
                kind: Kind::Building,
                command: String::new(),
                ins: amounts(
                    &b.upkeep
                        .iter()
                        .map(|(k, x)| (k.clone(), hh_core::modules::economy::base_upkeep(&adds, b, k, *x)))
                        .collect(),
                    Fx::ONE,
                ),
                outs: amounts(
                    &adds
                        .made(b)
                        .map(|(k, x)| (k.to_string(), hh_core::modules::economy::base_output(&adds, b, k, x)))
                        .collect(),
                    factor,
                ),
                grant,
                land: b.land,
                stores: b
                    .effects
                    .iter()
                    .filter_map(|e| {
                        if let BuildingEffect::Store { resource, amount } = e {
                            res.iter().position(|r| r == resource).map(|i| (i, *amount))
                        } else {
                            None
                        }
                    })
                    .collect(),
                open,
                gate: None,
                needs: if open { None } else { research_open(&b.requires) },
                mods: b.output_modifiers.clone(),
                max: None,
            });
        }
        // The pad converter's numbers, from the config's shipments module.
        let sp = s.rules.config.module("shipments").expect("shipments module");
        let (base_values, pad_cap, fuel, cooldown) =
            (sp.fx_map("base_values"), sp.fx("pad_cargo_capacity"), sp.fx("fuel_per_pad"), sp.int("launch_cooldown"));
        let load = hh_core::modules::shipments::load_amount(&s.rules, &s.state);
        // (317: the act's factor too, the engine's `shipments::act_pay_mult`: 310's Act 2 launch pay.)
        let pay = hh_core::modifiers::modifier(&s.rules, &s.state, "shipment_credit_mult")
            * hh_core::modules::shipments::act_pay_mult(&s.rules, &s.state);
        // What a command's credits pay now (317: the engine's `interpreter::sales_factor`, 310's
        // fade of a run's command credits in Act 2; 1 in Act 1).
        let sales = hh_core::modules::programs::sales_factor(&s.rules, &s.state);
        for cmd in &c.commands {
            let cv = v.commands.iter().find(|x| x.id == cmd.id.as_str());
            let open = cv.is_some_and(|x| x.unlocked);
            let needs = if open { None } else { research_open(&cmd.requires) };
            let gate = match &cmd.requires {
                Requirement::Building { building, count } => Some((building.clone(), *count)),
                _ => None,
            };
            // The view's costs carry a research override (Efficient Dreaming).
            let ins: Vec<(usize, Fx)> = cmd
                .costs
                .iter()
                .map(|(r, x)| (ix(r), cv.and_then(|c| c.costs.get(r).copied()).unwrap_or(*x)))
                .collect();
            match &cmd.effect {
                Some(CommandEffect::LoadPads) => {
                    for (good, value) in &base_values {
                        if !v.pad_goods.iter().any(|g| g == good) || cargo_good.is_some_and(|g| g != good) {
                            continue;
                        }
                        let demand =
                            v.markets.iter().find(|m| &m.good == good).and_then(|m| m.demand).unwrap_or(Fx::ONE);
                        let mut i = ins.clone();
                        i.push((ix(good), load));
                        i.push((ix(FUEL), load * fuel / pad_cap));
                        let credits = load * *value * demand * pay;
                        recipes.push(Recipe {
                            id: format!("ship:{good}"),
                            kind: Kind::Ship,
                            command: cmd.id.clone(),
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
                    let scale = cmd
                        .scale_modifier
                        .as_deref()
                        .map_or(Fx::ONE, |k| hh_core::modifiers::modifier(&s.rules, &s.state, k));
                    recipes.push(Recipe {
                        id: cmd.id.clone(),
                        kind: Kind::Command,
                        command: cmd.id.clone(),
                        ins,
                        outs: amounts(&cmd.produces, scale)
                            .into_iter()
                            .map(|(i, x)| if i == ix("credits") { (i, x * sales) } else { (i, x) })
                            .collect(),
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
        // A scale on a building's base rates (386: Rich Fuel Mix): its recipe's ins and outs
        // all × value.
        if let Some(ResearchEffect::BuildingScale { building, value }) = effect {
            for r in m.recipes.iter_mut().filter(|r| r.kind == Kind::Building && r.id == *building) {
                for x in r.ins.iter_mut().chain(r.outs.iter_mut()) {
                    x.1 = x.1 * *value;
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

    /// Whether a command recipe can run with these buildings: open now, or gated on
    /// buildings the counts hold.
    pub fn runs(&self, j: usize, n: &Counts) -> bool {
        let r = &self.recipes[j];
        r.open
            || (r.needs.is_none()
                && r.gate
                    .as_ref()
                    .is_some_and(|(b, c)| self.recipe(b).is_some_and(|i| n[i] >= Fx::from_int(i64::from(*c)))))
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
        let held: Vec<Fx> = (0..k)
            .map(|i| {
                stock
                    .filter(|_| !self.stock_only[i] && self.cap[i].is_some())
                    .map_or(Fx::ZERO, |s| s[i].max(Fx::ZERO).mul_ratio(1, STOCK_DAYS))
            })
            .collect();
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

    /// The flow resource most over-asked by what runs (supply over demand lowest), stock
    /// on hand counted as in [`Model::solve`]: what a chain's next maker should make.
    pub fn shortest(&self, n: &Counts, stock: &[Fx]) -> Option<usize> {
        let k = self.res.len();
        let mut supply: Vec<Fx> = (0..k)
            .map(|i| {
                if !self.stock_only[i] && self.cap[i].is_some() {
                    stock[i].max(Fx::ZERO).mul_ratio(1, STOCK_DAYS)
                } else {
                    Fx::ZERO
                }
            })
            .collect();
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
        (0..k)
            .filter(|&i| !self.stock_only[i] && demand[i] > supply[i] + Fx::EPSILON.mul_int(100))
            .min_by_key(|&i| supply[i] * Fx::from_int(1000) / demand[i])
    }
}
