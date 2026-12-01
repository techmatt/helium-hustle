//! The `planner` rung (188; docs/agents.md, *The planner*): a player that models the
//! economy. At each look it reads its goal as a basket (the active quest's condition from
//! `content/events.json`, the open projects it wants), builds a flow model of what it owns
//! from content and the config ([`model`]), and asks what purchase finishes the basket
//! soonest: each candidate (a building, research, or a short chain of them with their
//! inputs' makers) is tried by re-solving the model with it applied, the days to afford it
//! counted first. It buys the best, saves for the next piece, and writes its program to
//! match the solve's split of processor steps.
//!
//! By Matt's ruling (2026-11-30, docs/rulings/sim-players.md) it reads content, the config and the
//! state directly. The ruling also lets it play ahead on a fork; that check is not built.
//!
//! `PLANNER_DEBUG=<career tick>` in the environment prints, to stderr, every candidate
//! chain weighed at that tick with its days (to afford + to the basket after): the read
//! for "why did it buy that". It changes no decision.

pub mod model;
pub mod under;

use std::collections::BTreeMap;

use hh_core::content::{content, CommandEffect, Condition};
use hh_core::state::Entry;
use hh_core::{Action, Fx, Session, View};

use super::{amount, axis_knob, ceil_int, Agent, Knobs, Player};
use model::{Counts, Kind, Model, CARGO, NEVER, PAD, SCORE, TRADE};

pub const KNOBS: &[&str] = &["axis", "max_gap", "stale"];

/// Credits ahead that stand for "grow" when no quest or project gives a basket.
const GROWTH: i64 = 3000;
/// Side projects it funds beside the quest: timeline-scope, at most this many at once and
/// this many units of cost in all (strategy).
const SIDE_PROJECTS: usize = 3;
const SIDE_COST: i64 = 3000;
/// Days a program cycle covers (its launch line runs once a cycle). Short, the small
/// lines first: a program rewritten every few looks restarts, and a long filler ahead of
/// Buy Propellant left pads loaded and never fueled.
const CYCLE: i64 = 2;
/// Days of a shipping program's spend kept on hand as credits before it runs (a launch
/// cycle, about: the pad's cooldown and its loads).
const FLOAT_DAYS: i64 = 12;
/// Credits a unit of launch fuel costs (mirrors content/commands.json Buy Propellant's 10).
const FUEL_PRICE: i64 = 10;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Item {
    Build(String),
    Research(String),
}

impl Item {
    pub fn id(&self) -> &str {
        match self {
            Item::Build(s) | Item::Research(s) => s,
        }
    }
}

/// What it is working toward: a basket of amounts by resource (pseudo-resources for
/// cargo launched, launch credits and ideology score).
#[derive(Debug, Clone, Default)]
struct Goal {
    text: String,
    basket: BTreeMap<String, (Fx, Option<Fx>)>,
    /// The good a launch quest asks for.
    cargo_good: Option<String>,
    cargo_have: Fx,
    /// A building the quest asks to own.
    must: Option<String>,
    projects: Vec<String>,
}

type Basket = Vec<(usize, Fx, Option<Fx>)>;

fn goal(s: &Session, v: &View, axis: Option<&str>) -> Goal {
    let c = content();
    let mut g = Goal::default();
    let quest = v.quest.as_ref().and_then(|q| c.events.iter().find(|e| e.id.as_str() == &*q.id).map(|e| (q, e)));
    let mut early = false;
    if let Some((q, e)) = quest {
        let left = |all: Fx| q.progress.as_ref().map_or(all, |p| (p.target - p.now).max(Fx::ZERO));
        g.text = e.id.clone();
        match &e.condition {
            Condition::BuildingOwned { building, count } => {
                if v.buildings.iter().any(|b| b.id == building.as_str() && b.owned < *count) {
                    g.must = Some(building.clone());
                }
                early = true;
            }
            Condition::LaunchCargo { resource, amount } => {
                g.cargo_good = Some(resource.clone());
                g.basket.insert(CARGO.into(), (*amount, None));
                early = true;
            }
            Condition::LaunchFull { resource } => {
                let cap = s.rules.config.module("shipments").expect("shipments module").fx("pad_cargo_capacity") * hh_core::modifiers::modifier(&s.rules, &s.state, "cargo_capacity_mult");
                g.cargo_good = Some(resource.clone());
                g.basket.insert(CARGO.into(), (cap, None));
                early = true;
            }
            Condition::TradeCredits { amount } => {
                g.basket.insert(TRADE.into(), (left(*amount), None));
            }
            Condition::IdeologyRankAny { rank } => {
                if let Some(a) = axis {
                    let need = hh_core::modules::ideology::score_for_rank(&s.rules, *rank) - hh_core::modules::ideology::score(&s.state, a);
                    g.basket.insert(SCORE.into(), (need.max(Fx::ZERO), None));
                }
            }
            Condition::ProjectCompleted { project } => g.projects.push(project.clone()),
            _ => {}
        }
    }
    if let Some(good) = &g.cargo_good {
        g.cargo_have = v.pads.iter().filter(|p| p.good.as_deref() == Some(good.as_str())).map(|p| p.cargo).max().unwrap_or(Fx::ZERO);
    }
    if !early {
        let mut side: Vec<(Fx, &str)> = v
            .projects
            .iter()
            .filter(|p| p.unlocked && !p.completed && !p.repeatable && p.scope == "timeline" && !g.projects.iter().any(|x| x.as_str() == p.id))
            .map(|p| (p.costs.values().copied().sum::<Fx>(), p.id))
            .filter(|(cost, _)| *cost <= Fx::from_int(SIDE_COST))
            .collect();
        side.sort();
        for (_, id) in side {
            if g.projects.len() < SIDE_PROJECTS {
                g.projects.push(id.to_string());
            }
        }
    }
    for id in &g.projects {
        let Some(p) = v.projects.iter().find(|p| p.id == id.as_str() && p.unlocked && !p.completed) else { continue };
        for (res, cost) in &p.costs {
            let left = *cost - p.progress.get(res).copied().unwrap_or(Fx::ZERO);
            if left > Fx::ZERO {
                let most = p.max_rates.get(res).copied().unwrap_or(Fx::ZERO);
                let e = g.basket.entry(res.clone()).or_insert((Fx::ZERO, Some(Fx::ZERO)));
                e.0 += left;
                e.1 = e.1.map(|m| m + most);
            }
        }
    }
    if g.basket.is_empty() && g.must.is_none() {
        g.text = format!("{} grow", g.text).trim().to_string();
        g.basket.insert("credits".into(), (amount(v, "credits") + Fx::from_int(GROWTH), None));
    } else if !g.projects.is_empty() {
        g.text = format!("{} +{}", g.text, g.projects.join("+"));
    }
    g
}

/// `x` to two decimals, for a note (integers: agents format no floats).
fn hundredths(x: Fx) -> String {
    let h = x.mul_int(100).floor_int();
    format!("{}.{:02}", h / 100, h % 100)
}

/// A purchase chain tried on the model: buys in order, each waited for at the rates of
/// what stands before it.
pub(super) struct Sim<'a> {
    s: &'a Session,
    v: &'a View,
    pub(super) m: Model,
    pub(super) n: Counts,
    pub(super) st: Vec<Fx>,
    pub(super) caps: Vec<Option<Fx>>,
    free_land: i64,
    land_bought: i64,
    added: BTreeMap<String, i64>,
    /// Days spent waiting to afford the chain so far.
    t1: Fx,
}

impl<'a> Sim<'a> {
    pub(super) fn new(s: &'a Session, v: &'a View, m: &Model, st: &[Fx]) -> Sim<'a> {
        Sim { s, v, m: m.clone(), n: m.owned(v), st: st.to_vec(), caps: m.cap.clone(), free_land: amount(v, "land").floor_int(), land_bought: 0, added: BTreeMap::new(), t1: Fx::ZERO }
    }

    /// The item's price now: the view's next price scaled by the copies the chain already
    /// added, plus the land it lacks.
    pub(super) fn cost(&self, item: &Item) -> Vec<(usize, Fx)> {
        let mut cost: BTreeMap<usize, Fx> = BTreeMap::new();
        match item {
            Item::Research(id) => {
                if let Some(r) = self.v.research.iter().find(|r| r.id == id.as_str()) {
                    cost.insert(self.m.idx("science"), r.cost);
                }
            }
            Item::Build(id) => {
                let (Some(bv), Some(b)) = (self.v.buildings.iter().find(|b| b.id == id.as_str()), content().building(id)) else { return Vec::new() };
                let k = self.added.get(id).copied().unwrap_or(0);
                let scale = b.cost_scaling.pow_int(k).unwrap_or(Fx::MAX);
                for (res, x) in &bv.cost {
                    cost.insert(self.m.idx(res), (*x * scale).round_whole());
                }
                let per = self.v.land_per_purchase.floor_int().max(1);
                let short = i64::from(b.land) - self.free_land;
                if short > 0 {
                    let ls = self.s.rules.config.module("economy").expect("economy module").fx("land_cost_scaling");
                    for q in 0..(short + per - 1) / per {
                        let price = self.v.land_price * ls.pow_int(self.land_bought + q).unwrap_or(Fx::MAX);
                        *cost.entry(self.m.idx("credits")).or_insert(Fx::ZERO) += price;
                    }
                }
            }
        }
        cost.into_iter().collect()
    }

    /// A capped resource the item's price asks more of than the cap holds.
    pub(super) fn over_cap(&self, cost: &[(usize, Fx)]) -> Option<usize> {
        cost.iter().find(|(i, x)| self.caps[*i].is_some_and(|c| *x > c)).map(|x| x.0)
    }

    /// Buys the item on the model: waits for its price if short, then applies it.
    fn buy(&mut self, item: &Item) {
        let cost = self.cost(item);
        if self.over_cap(&cost).is_some() {
            self.t1 += Fx::from_int(NEVER);
        }
        if cost.iter().any(|(i, x)| self.st[*i] < *x) {
            let basket: Basket = cost.iter().map(|(i, x)| (*i, *x, None)).collect();
            let (_, t, rates) = self.m.split(&self.n, &basket, &self.st);
            self.t1 += t;
            let t = t.min(Fx::from_int(NEVER));
            for i in 0..self.st.len() {
                let x = self.st[i] + rates[i] * t;
                self.st[i] = self.caps[i].map_or(x, |c| x.min(c.max(self.st[i]))).max(Fx::ZERO);
            }
        }
        for (i, x) in &cost {
            self.st[*i] = (self.st[*i] - *x).max(Fx::ZERO);
        }
        self.take(item);
    }

    /// Applies the item to the model (its price already paid): research opens and scales
    /// recipes, a building adds a copy, its land and its storage.
    pub(super) fn take(&mut self, item: &Item) {
        match item {
            Item::Research(id) => self.m = self.m.with_research(id),
            Item::Build(id) => {
                let Some(j) = self.m.recipe(id) else { return };
                self.n[j] += Fx::ONE;
                *self.added.entry(id.clone()).or_insert(0) += 1;
                let per = self.v.land_per_purchase.floor_int().max(1);
                let land = i64::from(self.m.recipes[j].land);
                while self.free_land < land {
                    self.free_land += per;
                    self.land_bought += 1;
                }
                self.free_land -= land;
                for &(i, x) in &self.m.recipes[j].stores {
                    self.caps[i] = self.caps[i].map(|c| c + x);
                }
            }
        }
    }
}

/// A chain's buying order: what was added last (the makers of inputs) first, each
/// building's research before it, storage before a price past a cap.
fn ordered(s: &Session, v: &View, m: &Model, st: &[Fx], picks: &[String]) -> Vec<Item> {
    let mut out: Vec<Item> = Vec::new();
    let mut sim = Sim::new(s, v, m, st);
    for id in picks.iter().rev() {
        if let Some(r) = m.recipe(id).and_then(|j| m.recipes[j].needs.clone()) {
            let it = Item::Research(r);
            if !out.contains(&it) {
                sim.buy(&it);
                out.push(it);
            }
        }
        // Storage for a price past its cap (a few copies at most).
        for _ in 0..3 {
            let cost = sim.cost(&Item::Build(id.clone()));
            let Some(i) = sim.over_cap(&cost) else { break };
            let Some(store) = m.recipes.iter().find(|r| r.kind == Kind::Building && r.open && r.stores.iter().any(|x| x.0 == i)) else { break };
            let it = Item::Build(store.id.clone());
            sim.buy(&it);
            out.push(it);
        }
        let it = Item::Build(id.clone());
        sim.buy(&it);
        out.push(it);
    }
    out
}

pub struct Planner {
    axis: Option<&'static str>,
    max_gap: u64,
    stale: u64,
    gap: u64,
    note: String,
    /// Run and day of the last purchase (a stalled run retires).
    bought: (u32, u64),
    /// The chain it is buying (run, what is left of it).
    kept: Option<(u32, Vec<Item>)>,
}

/// One look's choice: the chain to buy (in order), the days with it and without.
struct Choice {
    chain: Vec<Item>,
    with: Fx,
    without: Fx,
}

impl Planner {
    pub fn new(k: &Knobs) -> Planner {
        Planner { axis: axis_knob(k.get("axis", 0)), max_gap: k.get("max_gap", 8).max(1) as u64, stale: k.get("stale", 400).max(1) as u64, gap: 1, note: String::new(), bought: (0, 0), kept: None }
    }

    fn stock(m: &Model, v: &View, g: &Goal) -> Vec<Fx> {
        let mut st: Vec<Fx> = m.res.iter().map(|id| if id.starts_with('~') { Fx::ZERO } else { amount(v, id) }).collect();
        st[m.idx(CARGO)] = g.cargo_have;
        st
    }

    fn basket(m: &Model, g: &Goal) -> Basket {
        g.basket.iter().map(|(res, (x, most))| (m.idx(res), *x, *most)).collect()
    }

    /// The candidate chains: each buildable building alone, with the makers of what it
    /// would run short of, and with a pad for a good it makes; each research that opens a
    /// command or scales a recipe.
    fn candidates(m: &Model, v: &View, st: &[Fx]) -> Vec<Vec<String>> {
        let n0 = m.owned(v);
        let buildable = |r: &model::Recipe| r.kind == Kind::Building && (r.open || r.needs.is_some());
        // Energy a processor step takes, as the best open earner's (the filler's).
        let credits = m.idx("credits");
        let energy = m.idx("energy");
        let step_energy = m
            .recipes
            .iter()
            .filter(|r| r.kind == Kind::Command && r.open)
            .max_by_key(|r| r.outs.iter().find(|o| o.0 == credits).map_or(Fx::ZERO, |o| o.1))
            .and_then(|r| r.ins.iter().find(|i| i.0 == energy).map(|i| i.1))
            .unwrap_or(Fx::ZERO);
        let maker = |i: usize, not: &[String]| -> Option<String> {
            m.recipes
                .iter()
                .filter(|r| buildable(r) && !not.contains(&r.id))
                .filter_map(|r| r.outs.iter().find(|o| o.0 == i && o.1 > Fx::ZERO).map(|o| (o.1, r)))
                .max_by_key(|(out, r)| {
                    let price = v.buildings.iter().find(|b| b.id == r.id.as_str()).map_or(Fx::ONE, |b| b.cost.values().copied().sum::<Fx>().max(Fx::ONE));
                    *out * Fx::from_int(1000) / price
                })
                .map(|(_, r)| r.id.clone())
        };
        let made_by_command = |i: usize| m.recipes.iter().any(|r| r.kind == Kind::Command && r.open && r.outs.iter().any(|o| o.0 == i));
        // `make`: a price resource short on hand gets a maker even where a command buys it
        // (a Smelter for a panel's titanium: making beats Buy Titanium's price).
        let close = |start: Vec<String>, make: bool| -> Vec<String> {
            let mut picks = start;
            for _ in 0..6 {
                let mut n = n0.clone();
                for id in &picks {
                    if let Some(j) = m.recipe(id) {
                        n[j] += Fx::ONE;
                    }
                }
                let (rates, _) = m.solve(&n, Some(st));
                // A flow what runs asks more of than is made, the worst first; then energy
                // for the steps.
                let mut short: Option<(Fx, usize)> = m.shortest(&n, st).map(|i| (Fx::ZERO, i));
                if short.is_none() && rates[energy] < step_energy.mul_int(m.processors(&n)) {
                    short = Some((Fx::ZERO, energy));
                }
                // A price resource nothing makes and no command buys.
                if short.is_none() {
                    for id in &picks {
                        let Some(bv) = v.buildings.iter().find(|b| b.id == id.as_str()) else { continue };
                        for (res, x) in &bv.cost {
                            let i = m.idx(res);
                            if st[i] < *x && rates[i] <= Fx::ZERO && !m.stock_only[i] && (make || !made_by_command(i)) && short.is_none() {
                                short = Some((Fx::ZERO, i));
                            }
                        }
                    }
                }
                let Some((_, i)) = short else { break };
                // The same maker again is fine (two Excavators for a Refinery).
                let Some(mk) = maker(i, &[]) else { break };
                picks.push(mk);
            }
            picks
        };
        let mut out: Vec<Vec<String>> = Vec::new();
        let pad = m.recipe(PAD).filter(|&j| buildable(&m.recipes[j]));
        let goods: Vec<usize> = m.recipes.iter().filter(|r| r.kind == Kind::Ship).filter_map(|r| r.good.as_deref().map(|g| m.idx(g))).collect();
        for r in m.recipes.iter().filter(|r| buildable(r)) {
            out.push(vec![r.id.clone()]);
            out.push(close(vec![r.id.clone()], false));
            out.push(close(vec![r.id.clone()], true));
            if pad.is_some() && r.outs.iter().any(|o| goods.contains(&o.0)) {
                out.push(close(vec![PAD.to_string(), r.id.clone()], false));
                out.push(close(vec![PAD.to_string(), r.id.clone()], true));
                out.push(close(vec![r.id.clone(), r.id.clone()], false));
            }
        }
        out.sort();
        out.dedup();
        out
    }

    fn choose(&self, s: &Session, v: &View, m: &Model, g: &Goal, kept: Option<&[Item]>) -> Choice {
        let st = Self::stock(m, v, g);
        let basket = Self::basket(m, g);
        if let Some(b) = &g.must {
            return Choice { chain: ordered(s, v, m, &st, std::slice::from_ref(b)), with: Fx::ZERO, without: Fx::from_int(NEVER) };
        }
        let (_, without, _) = m.split(&m.owned(v), &basket, &st);
        let mut chains: Vec<Vec<Item>> = Self::candidates(m, v, &st).iter().map(|c| ordered(s, v, m, &st, c)).collect();
        // Research that opens a command or scales a recipe, on its own.
        for r in v.research.iter().filter(|r| r.visible && !r.done && super::buys_research(r.id)) {
            let opens = m.recipes.iter().any(|x| x.kind != Kind::Building && x.needs.as_deref() == Some(&*r.id));
            let scales = content().research.iter().any(|x| x.id.as_str() == &*r.id && matches!(x.effect, Some(hh_core::content::ResearchEffect::Modifier { .. })));
            if opens || scales {
                chains.push(vec![Item::Research(r.id.to_string())]);
            }
        }
        // Days left in the run: a chain it can't afford before boredom ends it is no use.
        let left = if v.boredom.rate > Fx::ZERO { (v.boredom.cap - v.boredom.amount) / v.boredom.rate } else { Fx::from_int(NEVER) };
        let debug = std::env::var("PLANNER_DEBUG").is_ok_and(|d| d.parse::<u64>().is_ok_and(|d| d == v.tick));
        let eval = |chain: &[Item]| -> Option<Fx> {
            let mut sim = Sim::new(s, v, m, &st);
            for it in chain {
                sim.buy(it);
            }
            if sim.t1 > left {
                return None;
            }
            let (_, t2, _) = sim.m.split(&sim.n, &basket, &sim.st);
            if debug {
                eprintln!("  cand {:>8} = {:>7} + {:>7}  {:?}", (sim.t1 + t2).floor_int(), sim.t1.floor_int(), t2.floor_int(), chain.iter().map(Item::id).collect::<Vec<_>>());
            }
            Some(sim.t1 + t2)
        };
        let never = Fx::from_int(NEVER);
        // With the goal out of reach as things stand, the research that opens it (the
        // best one alone) is assumed after any chain that doesn't reach it itself: so a
        // Data Center is weighed before the science for Fund, not after.
        let opener: Option<Vec<Item>> = if without >= never {
            chains.iter().filter(|c| c.iter().all(|it| matches!(it, Item::Research(_)))).filter_map(|c| eval(c).map(|t| (t, c.clone()))).filter(|x| x.0 < never).min().map(|x| x.1)
        } else {
            None
        };
        let mut best: Option<(Fx, Vec<Item>)> = None;
        for mut chain in chains {
            let Some(mut t) = eval(&chain) else { continue };
            if let Some(open) = opener.as_ref().filter(|_| t >= never) {
                let mut longer = chain.clone();
                longer.extend(open.iter().filter(|it| !chain.contains(it)).cloned());
                if let Some(t2) = eval(&longer).filter(|t2| *t2 < t) {
                    t = t2;
                    chain = longer;
                }
            }
            if best.as_ref().is_none_or(|(b, c)| t < *b || (t == *b && chain.len() < c.len())) {
                best = Some((t, chain));
            }
        }
        // The chain it was already buying stands unless another beats it by a tenth: the
        // estimates shift a little every look, and switching chains bought none.
        if let (Some(k), Some((b, _))) = (kept.filter(|k| !k.is_empty()), best.as_ref()) {
            if let Some(t) = eval(k).filter(|t| *t <= b.mul_ratio(11, 10)) {
                best = Some((t, k.to_vec()));
            }
        }
        match best {
            // Worth it when it cuts the days by more than a rounding hair.
            Some((t, chain)) if t + Fx::ONE.mul_ratio(1, 10) < without => Choice { chain, with: t, without },
            _ => Choice { chain: Vec::new(), with: without, without },
        }
    }

    /// Buys the item on the game (land first when short). Whether it was bought.
    fn buy(p: &mut Player, item: &Item) -> bool {
        match item {
            Item::Research(id) => p.apply(&Action::Research { research: id.clone() }).is_ok(),
            Item::Build(id) => {
                for _ in 0..4 {
                    let v = p.view();
                    let short = v.buildings.iter().find(|b| b.id == id.as_str()).is_some_and(|b| Fx::from_int(i64::from(b.land)) > amount(v, "land"));
                    if !short || p.apply(&Action::BuyLand).is_err() {
                        break;
                    }
                }
                p.apply(&Action::Buy { building: id.clone() }).is_ok()
            }
        }
    }

    /// Writes the main program as a cycle matching the split's steps, every processor on it.
    fn program(p: &mut Player, m: &Model, n: &Counts) {
        let c = content();
        let launch = c.commands.iter().find(|x| matches!(x.effect, Some(CommandEffect::LaunchFullPads))).map(|x| x.id.as_str());
        let mut lines = Vec::new();
        for kind in [Kind::Ship, Kind::Command] {
            for (j, r) in m.recipes.iter().enumerate() {
                // Parts of a step to whole line counts, rounded up: a small share (a
                // feeder's) still gets its line.
                if r.kind != kind || n[j] <= Fx::ZERO {
                    continue;
                }
                let steps = ceil_int(n[j].mul_int(4 * CYCLE)).max(1);
                lines.push(Entry::command(&r.command, steps as u32));
                if kind == Kind::Ship {
                    if let Some(l) = launch.filter(|l| super::command_unlocked(p.view(), l)) {
                        lines.push(Entry::command(l, 1));
                    }
                }
            }
        }
        lines.sort_by_key(|e| match &e.op {
            hh_core::state::Op::Command { count, .. } => *count,
            _ => 0,
        });
        let v = p.view();
        if v.programs.first().is_some_and(|x| x.entries != lines) {
            let _ = p.apply(&Action::SetProgram { program: 0, entries: lines });
        }
        let v = p.view();
        let all = v.processors;
        if v.programs.first().is_some_and(|x| x.processors != all) {
            let _ = p.apply(&Action::SetProcessors { program: 0, processors: all });
        }
    }

    /// Points every idle pad at the good the split ships most (the quest's, when it names one).
    fn pads(p: &mut Player, m: &Model, n: &Counts, g: &Goal) {
        let shipped = m.recipes.iter().enumerate().filter(|(j, r)| r.kind == Kind::Ship && n[*j] > Fx::ZERO).max_by_key(|(j, _)| n[*j]).and_then(|(_, r)| r.good.clone());
        let Some(good) = g.cargo_good.clone().or(shipped).or_else(|| p.view().pad_goods.first().cloned()) else { return };
        let v = p.view();
        let moves: Vec<u32> = (0..v.pads.len()).filter(|&i| v.pads[i].good.as_deref() != Some(good.as_str()) && (v.pads[i].good.is_none() || v.pads[i].cargo == Fx::ZERO)).map(|i| i as u32).collect();
        for pad in moves {
            let _ = p.apply(&Action::SetPadGood { pad, good: Some(good.clone()) });
        }
    }

    /// Funds the goal's projects at the most a day. While a purchase is being saved for
    /// (`saving`), not from what its price asks, nor from credits or science at all: the
    /// steps turn those into the price's other parts (Buy Titanium), and a project
    /// taking them stalled every purchase.
    fn fund(p: &mut Player, g: &Goal, keep: &BTreeMap<String, Fx>, saving: bool) {
        let v = p.view();
        let mut acts = Vec::new();
        for pr in v.projects.iter().filter(|x| x.unlocked && !x.completed) {
            let wanted = g.projects.iter().any(|id| id.as_str() == &*pr.id);
            for res in pr.costs.keys() {
                let stock = v.resources.iter().any(|r| r.id == res.as_str() && r.cap.is_none());
                let held = saving && (stock || keep.contains_key(res));
                let rate = if wanted && !held { pr.max_rates.get(res).copied().unwrap_or(Fx::ZERO) } else { Fx::ZERO };
                if pr.rates.get(res).copied().unwrap_or(Fx::ZERO) != rate {
                    acts.push(Action::SetProjectRate { project: pr.id.to_string(), resource: res.clone(), rate });
                }
            }
        }
        for a in acts {
            let _ = p.apply(&a);
        }
    }
}

impl Agent for Planner {
    fn act(&mut self, p: &mut Player) {
        super::hand_launch(p);
        {
            let v = p.view();
            if v.run != self.bought.0 {
                self.bought = (v.run, v.day);
            }
        }
        let mut bought: Vec<String> = Vec::new();
        let mut note = String::new();
        let mut gap = self.max_gap;
        for round in 0..8 {
            let v = p.view().clone();
            let s = p.session();
            let g = goal(s, &v, self.axis);
            let m = Model::build(s, &v, self.axis, g.cargo_good.as_deref());
            let st = Self::stock(&m, &v, &g);
            let basket = Self::basket(&m, &g);
            let kept = self.kept.as_ref().filter(|k| k.0 == v.run).map(|k| k.1.clone());
            let choice = self.choose(s, &v, &m, &g, kept.as_deref());
            self.kept = Some((v.run, choice.chain.clone()));
            // The first piece: bought now, or saved for.
            let mut pending: Option<(Item, Vec<(usize, Fx)>)> = None;
            let mut got = false;
            if let Some(first) = choice.chain.first() {
                let sim = Sim::new(s, &v, &m, &st);
                let cost = sim.cost(first);
                if cost.iter().all(|(i, x)| st[*i] >= *x) && Self::buy(p, first) {
                    bought.push(first.id().to_string());
                    if let Some(k) = &mut self.kept {
                        k.1.remove(0);
                    }
                    let v = p.view();
                    self.bought = (v.run, v.day);
                    got = true;
                } else {
                    pending = Some((first.clone(), cost));
                }
            }
            if got && round < 7 {
                continue;
            }
            // Nothing (more) to buy now: the steps go to the pending piece's price, else the goal.
            let n0 = m.owned(&v);
            let target: Basket = match &pending {
                Some((_, cost)) => cost.iter().map(|(i, x)| (*i, *x, None)).collect(),
                None => basket.clone(),
            };
            let (mut n, mut days, mut rates) = m.split(&n0, &target, &st);
            // Launches may earn once a launch's fuel is on hand or affordable (their pay comes
            // in a lump after the fuel is bought: a broke player bought no propellant, so
            // never launched, so stayed broke). Strategy numbers, about a launch's fuel.
            let fuel_short = (v.pads.first().map_or(Fx::ZERO, |x| x.fuel) - amount(&v, model::FUEL)).max(Fx::ZERO);
            let ships = amount(&v, "credits") >= fuel_short.mul_int(FUEL_PRICE);
            let mut phase: Option<String> = None;
            // A stock the target asks for that the split leaves to "earn it later" is made now
            // (science for research: Buy Science on every step).
            if let Some(&(i, need, _)) = target.iter().find(|b| m.stock_only[b.0] && st[b.0] < b.1 && rates[b.0] <= Fx::ZERO) {
                let (n2, rate) = m.most_of(&n0, i, &st, ships);
                if rate > Fx::ZERO {
                    rates = m.solve(&n2, Some(&st)).0;
                    n = n2;
                    days = (need - st[i]) / rate;
                    phase = Some(format!("making {}", m.res[i]));
                }
            }
            // A stock the steps spend faster than it comes in is earned first (credits, then
            // Buy Titanium): spent down to a look's worth, earned back to a launch cycle's.
            let (_, frac) = m.solve(&n, Some(&st));
            let lump = |i: usize| -> Fx { m.recipes.iter().enumerate().filter(|(_, r)| r.kind == Kind::Ship).map(|(j, r)| r.outs.iter().filter(|o| o.0 == i).map(|o| o.1).sum::<Fx>() * n[j] * frac[j] * n[m.recipe(PAD).unwrap_or(j)]).sum() };
            let flow = m.flow_days(&target, &st, &rates);
            let soon = flow.min(Fx::from_int(self.max_gap.min(4) as i64));
            let short = (0..m.res.len()).find(|&i| m.stock_only[i] && rates[i] - lump(i) < Fx::ZERO && st[i] < (lump(i) - rates[i]) * soon);
            let (n, days, earning) = match short {
                Some(i) => {
                    let need: Fx = target.iter().filter(|b| b.0 == i).map(|b| b.1).sum();
                    let all = need + (lump(i) - rates[i]) * flow.min(Fx::from_int(FLOAT_DAYS));
                    let (n2, rate) = m.most_of(&n0, i, &st, ships);
                    let t2 = if rate > Fx::ZERO { (all - st[i]).max(Fx::ZERO) / rate } else { Fx::from_int(NEVER) };
                    (n2, t2, Some(format!("earning {}", m.res[i])))
                }
                None => (n, days, phase),
            };
            let keep: BTreeMap<String, Fx> = pending.iter().flat_map(|(_, c)| c.iter().map(|(i, x)| (m.res[*i].clone(), *x))).collect();
            let binding = m.binding(&n).unwrap_or_else(|| {
                // No flow is short: the basket's slowest amount binds.
                let (_, _, rates) = m.split(&n0, &basket, &st);
                basket
                    .iter()
                    .filter(|b| b.1 > st[b.0])
                    .max_by_key(|b| if rates[b.0] > Fx::ZERO { (b.1 - st[b.0]) / rates[b.0] } else { Fx::from_int(NEVER) })
                    .map_or("-".to_string(), |b| m.res[b.0].clone())
            });
            let steps: Vec<String> = m.recipes.iter().enumerate().filter(|(j, r)| r.kind != Kind::Building && n[*j] > Fx::ZERO).map(|(j, r)| format!("{}x{}", r.id, hundredths(n[j]))).collect();
            note = format!(
                "goal {}: {} days{}; binding {binding}; {}{}steps {}",
                g.text,
                choice.without.floor_int().min(NEVER),
                if choice.chain.is_empty() { String::new() } else { format!(" -> {} with [{}]", choice.with.floor_int().min(NEVER), choice.chain.iter().map(Item::id).collect::<Vec<_>>().join(" ")) },
                match &pending {
                    Some((it, _)) => format!("saving for {} ({} days); ", it.id(), ceil_int(days).min(NEVER)),
                    None => String::new(),
                },
                earning.as_ref().map_or(String::new(), |r| format!("first {r} ({} days); ", ceil_int(days).min(NEVER))),
                steps.join(" ")
            );
            if pending.is_some() || earning.is_some() {
                gap = (ceil_int(days).max(1) as u64).min(self.max_gap);
            }
            Self::fund(p, &g, &keep, pending.is_some());
            Self::pads(p, &m, &n, &g);
            Self::program(p, &m, &n);
            // A stalled run (nothing bought for long, the goal out of reach) retires.
            let v = p.view();
            if v.can_retire && v.run == self.bought.0 && v.day.saturating_sub(self.bought.1) >= self.stale && choice.without >= Fx::from_int(NEVER) && choice.chain.is_empty() {
                let _ = p.apply(&Action::Retire);
            }
            break;
        }
        // Before Launch Full Pads opens a pad launches by hand: look often enough to do it.
        let launch = content().commands.iter().find(|x| matches!(x.effect, Some(CommandEffect::LaunchFullPads))).map(|x| x.id.as_str());
        if !p.view().pads.is_empty() && launch.is_some_and(|l| !super::command_unlocked(p.view(), l)) {
            gap = gap.min(4);
        }
        self.gap = gap.max(1);
        self.note = if bought.is_empty() { note } else { format!("bought [{}]; {note}", bought.join(" ")) };
    }

    fn next_look(&mut self, _p: &mut Player) -> u64 {
        self.gap
    }

    fn note(&self) -> String {
        self.note.clone()
    }
}
