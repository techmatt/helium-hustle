//! `generalist`: the default sim player (Matt, 2026-12-03; 221). A skilled idle-game
//! player who doesn't know this game: it does okay, not great, and keeps doing okay when
//! the rules move, with no search and nothing to regenerate. The rules it plays by, at
//! each look, in order (docs/agents.md, *The generalist*):
//!
//! 1. **Hands:** the pads' shared hand (`pick_cargo`, `hand_launch`).
//! 2. **Research** ([`next_research`]): cheap research first (its science worth at most
//!    `RESEARCH_FIRST` credits), then the objective's (a rank's Fund research), then the
//!    table's rows, then the cheapest; it saves for that one rather than buying another.
//! 3. **What to buy next** (its target, [`Generalist::pick`]), the first that applies:
//!    - the building the main quest asks for;
//!    - **starve nothing:** the input whose makers cover the least of what owned buildings
//!      and the programs eat (content rates), worst first, gets its cheapest maker;
//!    - boredom past half its cap: a building that raises the cap (not under a project);
//!    - the objective's line: a cargo quest's pad and its good's maker; a rank's second
//!      processor, labs while its Fund research is locked, a third processor; a project's
//!      second processor;
//!    - the export line (a pad, a maker of what pads carry; none under a rank or a project
//!      when the table says so); an unlocked credit command's missing input maker; a
//!      project objective's cost makers; the table's make-once-shipping rows; an outlet
//!      pad for a good at its cap; a pad's good's maker;
//!    - **a bit of everything:** the useful building of fastest payback (its worth over
//!      a day's gain), waiting while cheap research is bought; under a rank only within
//!      `payback` days; none under a project.
//!
//!    The target gives way to energy when it would eat more than is spare, to a maker when
//!    buying an input not made past what owned buildings eat would cost more than the
//!    maker, and to storage when its price is past a cap. Bought while affordable (land
//!    first); short of a material a command buys, the main program buys it.
//! 4. **Excess to the one objective:** past what the target needs, credits and goods
//!    fund the table's project while it is open (its credits ahead of every building's),
//!    else the main quest's project, and processors run Fund for a rank quest (paused
//!    while saving for a processor or while the table's project is open).
//!    **Glutted makers idle** ([`glutted`], 249): one eating a material into goods all at
//!    their cap, with no pad room and no owned building eating them, is set inactive (and
//!    eats nothing in the starve-nothing count) until one of its goods has somewhere to go.
//! 5. **Programs:** the main program loads and launches pads, buys what is short (a pad
//!    half full or more waiting on fuel: its fuel first, 249), then
//!    runs the best credit command (the table's earner first under a project), then the
//!    table's Introspect once it is open (its share against the earner's steps, rounded
//!    down: 3 beside 10 at 25%); a second runs Fund while a rank is the objective; a third
//!    runs the committed axis's boredom tool when it is a command (Dream for the
//!    Humanist, Theorize for the Rationalist; 245), from `tool_at`% of boredom's cap, on
//!    up to `tool_procs` processors (one for a tool whose step relieves at least a day's
//!    growth), never the last main or Fund seat, and not under a project. Its research
//!    is the rank's second focus, after Fund's; its inputs count as eaten (the starve-
//!    nothing step). The Nationalist's tool is the Dome, a building (step 3).
//! 6. **Cortex:** free talent points go along the table's path, each node to full rank (a
//!    split's first part), after learning the first Grand Theorem its free Axioms buy.
//! 7. **Retirement:** once nothing has moved (buildings, research, project progress,
//!    ideology scores, science on hand) for `stale_days`. Labs and Fund move those most
//!    looks, so in practice boredom ends most runs.
//!
//! It reads the view, and content for what rows do. No building, command or research is
//! named outside `cases.rs`.
//! Integers and `Fx` only, so it plays alike natively and in wasm.

use std::collections::BTreeMap;

use hh_core::content::{content, BuildingEffect, Condition};
use hh_core::state::Entry;
use hh_core::view::BuildingView;
use hh_core::{Action, Fx, View};

use super::buy::try_buy;
use super::{amount, at_cap, axis_knob, cap, command_unlocked, credits_price, roles, Agent, Income, Knobs, Player};

pub mod cases;

pub const KNOBS: &[&str] = &["commit", "min_gap", "max_gap", "stale_days", "patience", "payback", "fund_share", "tool_at", "tool_procs", "acts", "charter"];

/// The main program's slot, the Fund program's and the boredom tool's.
const MAIN: u32 = 0;
const FUND: u32 = 1;
const TOOL: u32 = 2;
/// Repeats of the credit command's line, so a cycle mostly earns.
const EARN_COUNT: u32 = 10;
/// Credits a unit of energy is worth to the payback order (strategy).
const ENERGY_VALUE: i64 = 1;
/// Processors a rank objective buys toward whatever they cost (strategy).
const RANK_PROCESSORS: u32 = 3;
/// The most load steps a program line asks for at once.
const MAX_LOADS: i64 = 40;
/// Research whose missing science costs at most this many credits is bought before any
/// more growth (strategy).
const RESEARCH_FIRST: i64 = 300;
/// A material it makes is valued at this percent of its buy price (strategy).
const MADE_SHARE: i64 = 25;
/// What a resource no command buys is valued at, in credits a unit, when pricing a
/// building in credits (strategy).
const UNPRICED: i64 = 20;
/// Of an input's makers, the percent of its use they must cover before the input is
/// not a bottleneck (strategy).
const COVER: i64 = 100;

/// What the main quest asks for, read from its content condition.
#[derive(Debug, Clone, PartialEq)]
enum Aim {
    Build(String),
    Ship(String),
    Trade,
    Rank,
    Project(String),
    Free,
}

pub struct Generalist {
    axis: &'static str,
    min_gap: u64,
    max_gap: u64,
    stale_days: u64,
    patience: u64,
    payback: u64,
    fund_share: i64,
    /// Boredom, in percent of its cap, from which the axis's tool command runs.
    tool_at: i64,
    /// The most processors the tool command takes.
    tool_procs: u32,
    /// Saves science for the Proving Grounds Charter first (`charter=1`, 248).
    charter: bool,
    income: Income,
    run: u32,
    /// The run day the progress signature last changed, and the signature.
    moved: (u64, Vec<i64>),
    /// The building saved for.
    target: Option<String>,
    /// The main quest's ask at this look.
    aim: Aim,
    gap: u64,
    note: String,
    /// What the pads sell each good for, a unit (the config's base values, read once).
    prices: BTreeMap<String, Fx>,
}

impl Generalist {
    pub fn new(k: &Knobs) -> Generalist {
        let min_gap = k.get("min_gap", 1).max(1) as u64;
        Generalist {
            axis: axis_knob(k.get("commit", 1)).unwrap_or(hh_core::content::AXES[0]),
            min_gap,
            max_gap: (k.get("max_gap", 10).max(1) as u64).max(min_gap),
            stale_days: k.get("stale_days", 400).max(1) as u64,
            patience: k.get("patience", 40).max(1) as u64,
            payback: k.get("payback", 100).max(1) as u64,
            fund_share: k.get("fund_share", 50).clamp(0, 100),
            tool_at: k.get("tool_at", 33).clamp(0, 100),
            tool_procs: k.get("tool_procs", 1).clamp(0, 64) as u32,
            charter: k.get("charter", 0) > 0,
            income: Income::default(),
            run: 0,
            moved: (0, Vec::new()),
            target: None,
            aim: Aim::Free,
            gap: 1,
            note: String::new(),
            prices: BTreeMap::new(),
        }
    }

    /// The research the objective needs: a rank's Fund command's, then (once that is done)
    /// its axis's tool command's (245).
    fn focus(&self, v: &View) -> Option<&'static str> {
        if self.aim != Aim::Rank {
            return None;
        }
        let done = |id: &str| v.research.iter().any(|r| r.id == id && r.done);
        let fund = roles::research_of(roles::fund(self.axis));
        match fund {
            Some(f) if !done(f) => Some(f),
            _ => self.tool().and_then(roles::research_of).filter(|t| !done(t)).or(fund),
        }
    }

    /// The committed axis's boredom tool when it is a command (Dream, Theorize; the
    /// Nationalist's is a building, the Dome).
    fn tool(&self) -> Option<&'static str> {
        roles::tool_command(self.axis)
    }

    /// Processors the axis's tool command takes now (at most `spare`): none unless it is
    /// open, boredom is at `tool_at`% of its cap or past, and no project is the objective;
    /// one when a step relieves at least a day's growth (or relieves by an effect, as Dream),
    /// else up to `tool_procs`.
    fn tool_seats(&self, v: &View, aim: &Aim, spare: u32) -> u32 {
        let Some(tool) = self.tool().filter(|t| command_unlocked(v, t)) else { return 0 };
        if matches!(aim, Aim::Project(_)) || v.boredom.amount.mul_int(100) < v.boredom.cap.mul_int(self.tool_at) {
            return 0;
        }
        // A step it can't pay for fails: no seat until its inputs are on hand.
        if tool_inputs(v, tool).any(|(r, q)| amount(v, r) < q) {
            return 0;
        }
        let relief = v.commands.iter().find(|c| c.id == tool).map_or(Fx::ZERO, |c| -c.boredom);
        let want = if relief <= Fx::ZERO || relief >= v.boredom.rate { 1 } else { self.tool_procs };
        want.min(spare)
    }

    /// Buys the next research ([`next_research`]) while it can; with `charter` (248: `hh-sim
    /// timelines --earth-tech`'s player, who keeps Proving Grounds; strategy, not a rule),
    /// the Earth Tech maker's charter first while it shows and a science maker is owned,
    /// saving for it (before one, saving starves the science that pays for it).
    fn research(p: &mut Player, focus: Option<&str>, charter: bool) -> bool {
        let mut any = false;
        let (lab, wanted) = (roles::maker("science"), roles::earth_tech_charter());
        loop {
            let v = p.view();
            let labs = v.building(lab).is_some_and(|b| b.owned > 0);
            let first = if charter && labs { v.research.iter().find(|r| r.id == wanted && r.visible && !r.done).map(|r| (r.id, r.cost)) } else { None };
            let pick = first.or_else(|| next_research(v, focus)).filter(|(_, c)| amount(v, "science") >= *c).map(|(id, _)| id.to_string());
            let Some(research) = pick else { return any };
            if p.apply(&Action::Research { research }).is_err() {
                return any;
            }
            any = true;
        }
    }

    /// Credits a building's next copy is worth: credits, plus each other cost at its buy
    /// command's price a unit ([`MADE_SHARE`] of it when a building it owns makes it).
    fn worth(v: &View, b: &BuildingView) -> Fx {
        b.cost
            .iter()
            .map(|(r, n)| match r.as_str() {
                "credits" => *n,
                _ if owns_maker(v, r) => (*n * unit_price(r)).mul_int(MADE_SHARE) / Fx::from_int(100),
                _ => *n * unit_price(r),
            })
            .fold(Fx::ZERO, |a, x| a + x)
    }

    /// What a day of one more `b` makes, in credits: each product at the pads' price
    /// when a pad carries it, else at [`MADE_SHARE`] of its buy price (energy at
    /// [`ENERGY_VALUE`]); a processor at the credit command's credits a step.
    fn gain(&self, v: &View, b: &BuildingView) -> Fx {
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
        if grants(b.id) {
            g += earner(v).and_then(|e| content().command(e)).and_then(|c| c.produces.get("credits").copied()).unwrap_or(Fx::ZERO);
        }
        g
    }

    /// What grants processors (or the maker of what it lacks): while fewer than `upto`
    /// whatever it costs, past that only within patience.
    fn rank_processors(&self, v: &View, upto: u32) -> Option<(String, &'static str)> {
        let b = v.buildings.iter().filter(|b| b.unlocked && !b.at_limit && grants(b.id)).min_by_key(|b| Self::worth(v, b))?;
        let reach = self.income.rate.mul_int(self.patience as i64) + amount(v, "credits");
        if v.processors >= upto && (upto < RANK_PROCESSORS || Self::worth(v, b) > reach) {
            return None;
        }
        if reachable(v, b) {
            return Some((b.id.to_string(), "the rank's processors"));
        }
        let missing = b.cost.keys().find(|r| *r != "credits" && amount(v, r) < b.cost[*r] && !owns_maker(v, r));
        missing.and_then(|r| chain_maker(v, r)).map(|m| (m, "the rank's processors"))
    }

    /// The building to work toward now (before resolving), with why.
    fn pick(&self, v: &View, aim: &Aim) -> Option<(String, &'static str)> {
        let owned = |id: &str| v.building(id).map_or(0, |b| b.owned);
        if let Aim::Build(id) = aim {
            if v.building(id).is_some_and(|b| b.unlocked && !b.at_limit) {
                return Some((id.clone(), "the quest's building"));
            }
        }
        if let Some(res) = bottleneck(v) {
            if let Some(m) = cheapest_maker(v, &res) {
                return Some((m, "a bottleneck's maker"));
            }
        }
        // The axis's tool command, once open (not under a project, as [`Self::tool_seats`]):
        // a maker of each input it lacks (245: Dream's He-3), ahead of the cap's building
        // (after it, the Humanist never got its refinery: 0 of 24 seeds reached rank 5).
        if let Some(tool) = self.tool().filter(|t| command_unlocked(v, t) && !matches!(aim, Aim::Project(_))) {
            let lacks: Vec<&str> = tool_inputs(v, tool).map(|(r, _)| r).filter(|r| !owns_maker(v, r)).collect();
            if let Some(m) = lacks.into_iter().find_map(|r| chain_maker(v, r)) {
                return Some((m, "the tool's input"));
            }
        }
        // Boredom past half its cap: a building that raises the cap (the run's own clock).
        if !matches!(aim, Aim::Project(_)) && cap(v, "boredom").is_some_and(|c| amount(v, "boredom").mul_int(2) >= c) {
            let dome = v.buildings.iter().filter(|b| b.unlocked && !b.at_limit && stores(b.id, "boredom")).min_by_key(|b| Self::worth(v, b));
            if let Some(b) = dome {
                return Some((b.id.to_string(), "boredom's cap"));
            }
        }
        let pad = roles::pad();
        match aim {
            Aim::Ship(_) | Aim::Trade if owned(pad) == 0 && v.building(pad).is_some_and(|b| b.unlocked) => return Some((pad.to_string(), "the quest's pad")),
            Aim::Ship(res) if !owns_maker(v, res) => {
                if let Some(m) = chain_maker(v, res) {
                    return Some((m, "the quest's good"));
                }
            }
            // A rank: a second processor first (the objective's engine), then its Fund
            // command's research (science made, more makers while one is earned within
            // patience), then processors up to `RANK_PROCESSORS` and on within patience.
            Aim::Rank => {
                if let Some(x) = self.rank_processors(v, 2) {
                    return Some(x);
                }
                if !command_unlocked(v, roles::fund(self.axis)) {
                    if let Some(m) = chain_maker(v, "science") {
                        let reach = self.income.rate.mul_int(self.patience as i64) + amount(v, "credits");
                        if !owns_maker(v, "science") || v.building(&m).is_some_and(|b| Self::worth(v, b) <= reach) {
                            return Some((m, "the rank's research"));
                        }
                    }
                }
                if let Some(x) = self.rank_processors(v, RANK_PROCESSORS) {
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
        let ships = shipping(aim);
        if ships && owned(pad) == 0 && v.building(pad).is_some_and(|b| b.unlocked && reachable(v, b)) && v.pad_goods.first().is_some_and(|g| owns_maker(v, g) || chain_maker(v, g).is_some()) {
            return Some((pad.to_string(), "the export line"));
        }
        if ships && owned(pad) > 0 {
            if let Some(m) = v.pad_goods.first().filter(|g| !owns_maker(v, g)).and_then(|g| chain_maker(v, g)) {
                return Some((m, "the export line"));
            }
        }
        // An earner it has unlocked but can't run for want of an input's maker: that maker.
        if let Some(m) = earner_input(v) {
            return Some((m, "an earner's input"));
        }
        // A project's costs: each made.
        if let Aim::Project(id) = aim {
            let costs = v.projects.iter().find(|x| x.id == id).map(|x| x.costs.keys().cloned().collect::<Vec<_>>()).unwrap_or_default();
            for r in costs.iter().filter(|r| *r != "credits" && !owns_maker(v, r)) {
                if let Some(m) = chain_maker(v, r) {
                    return Some((m, "the project's costs"));
                }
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
        // A good piling at its cap that the pads carry, with no pad on it short of full:
        // another pad, its outlet.
        if ships && v.building(pad).is_some_and(|b| b.unlocked && reachable(v, b)) {
            let piling = v.pad_goods.first().into_iter().any(|g| at_cap(v, g) && !v.pads.iter().any(|x| x.active && x.good.as_deref() == Some(g.as_str()) && x.cargo < x.capacity));
            if piling {
                return Some((pad.to_string(), "an outlet for a full store"));
            }
        }
        // A pad with nothing to carry: a maker of its good.
        if let Some(g) = v.pads.iter().filter(|x| ships && x.active).find_map(|x| x.good.as_deref().filter(|g| !owns_maker(v, g) && amount(v, g) <= Fx::ZERO)) {
            if let Some(m) = chain_maker(v, g) {
                return Some((m, "a pad's good"));
            }
        }
        // A bit of everything: the useful building of fastest payback (its worth over what a
        // day of it makes, [`Self::gain`]). Under a rank only one that pays itself back
        // within `payback` days; under a project none (it held the project's credits and
        // goods for buildings the run then never needed).
        if matches!(aim, Aim::Project(_)) {
            return None;
        }
        let payback = |b: &BuildingView| Self::worth(v, b) / self.gain(v, b).max(Fx::ONE / Fx::from_int(100));
        let best = v.buildings.iter().filter(|b| useful(v, b) && (ships || b.id != pad)).min_by_key(|b| payback(b))?;
        // Cheap research comes first: growth waits while its science is being bought (not
        // while a rank is funded: then no science is bought, [`Self::programs`]).
        let funded_rank = *aim == Aim::Rank && command_unlocked(v, roles::fund(self.axis));
        if research_first(v, self.focus(v)).is_some() && !funded_rank {
            return None;
        }
        if *aim != Aim::Rank || payback(best) <= Fx::from_int(self.payback as i64) {
            return Some((best.id.to_string(), "a bit of everything"));
        }
        None
    }

    /// Buys toward its target while it can; returns the target it is left saving for.
    fn build(&mut self, p: &mut Player, aim: &Aim) -> Option<String> {
        for _ in 0..8 {
            let v = p.view();
            let (id, why) = self.pick(v, aim)?;
            // Resolved a few steps (an energy maker may itself need storage).
            let mut id = id;
            for _ in 0..3 {
                id = resolve(v, &id).to_string();
            }
            self.note = format!("{why}: {id}");
            if !try_buy(p, &id) {
                return Some(id);
            }
        }
        None
    }

    /// Funds the objective's project from what is past the target's needs: a share of the
    /// excess each day over the next gap.
    fn fund_project(&self, p: &mut Player, aim: &Aim, target: Option<&str>) {
        let v = p.view();
        let mut want: BTreeMap<String, Fx> = target.and_then(|t| v.building(t)).map(|b| b.cost.clone()).unwrap_or_default();
        // The table's project, while open, comes first: the objective's waits for it.
        let first = table_project(v);
        // (The objective's project leaves the target's credits: under a project the target
        // is something the run needs (a processor, a bottleneck's maker, a cost's maker), and
        // taking its credits once stalled a run short of its pad. The table's project comes
        // before every building: it is short and the next runs open on it.)
        want.insert("credits".to_string(), if first.is_some() { Fx::ZERO } else { held_credits(v, target) });
        let science_hold = if first.is_some() { Fx::ZERO } else { v.research.iter().filter(|r| r.visible && !r.done && super::buys_research(r.id) && !roles::only_a_flag(r.id)).map(|r| r.cost).min().unwrap_or(Fx::ZERO) };
        let mut acts = Vec::new();
        for x in v.projects.iter().filter(|x| x.unlocked && !x.completed) {
            let ours = match first {
                Some(id) => id == x.id,
                None => matches!(aim, Aim::Project(id) if id == x.id),
            };
            for (res, need) in &x.costs {
                let paid = x.progress.get(res).copied().unwrap_or(Fx::ZERO);
                let most = x.max_rates.get(res).copied().unwrap_or(Fx::ZERO);
                let mut hold = want.get(res).copied().unwrap_or(Fx::ZERO);
                if res == "science" {
                    hold = hold.max(science_hold);
                }
                let excess = amount(v, res) - hold;
                let rate = if ours && paid < *need && excess > Fx::ZERO { (excess / Fx::from_int(self.gap.max(1) as i64)).min(most) } else { Fx::ZERO };
                if x.rates.get(res).copied().unwrap_or(Fx::ZERO) != rate {
                    acts.push(Action::SetProjectRate { project: x.id.to_string(), resource: res.clone(), rate });
                }
            }
        }
        for a in acts {
            let _ = p.apply(&a);
        }
    }

    /// Writes the main program and, for a rank, the Fund program; seats processors.
    fn programs(&self, p: &mut Player, aim: &Aim, target: Option<&str>) {
        let v = p.view();
        let mut lines: Vec<Entry> = Vec::new();
        // Use what it makes: as many loads as the goods on hand fill the pads' room, then a
        // launch.
        let loads: i64 = v
            .pads
            .iter()
            .filter(|x| x.active && x.load > Fx::ZERO)
            .filter_map(|x| x.good.as_deref().map(|g| (x, g)))
            .map(|(x, g)| super::ceil_int((x.capacity - x.cargo).min(amount(v, g)) / x.load))
            .sum();
        if loads > 0 && command_unlocked(v, roles::load()) {
            lines.push(Entry::command(roles::load(), loads.min(MAX_LOADS) as u32));
        }
        if v.pads.iter().any(|x| x.active) && command_unlocked(v, roles::launch()) {
            lines.push(Entry::command(roles::launch(), 1));
        }
        // What is short, by how much: each bought in one line of that many steps.
        let mut short: BTreeMap<&'static str, Fx> = BTreeMap::new();
        let mut want = |res: &str, need: Fx| {
            let gap = need - amount(v, res);
            if gap > Fx::ZERO {
                let e = short.entry(intern(res)).or_default();
                *e = (*e).max(gap);
            }
        };
        // The target's materials.
        if let Some(b) = target.and_then(|t| v.building(t)) {
            for (res, need) in &b.cost {
                if res != "credits" {
                    want(res, *need);
                }
            }
        }
        // Inputs owned buildings eat that nothing makes and no building it could buy
        // would (ten days' worth), and the table's stocks.
        for b in v.buildings.iter().filter(|b| b.owned > 0) {
            for (res, x) in b.upkeep {
                if res != "energy" && !owns_maker(v, res) && chain_maker(v, res).is_none() {
                    want(res, x.mul_int(i64::from(b.owned) * 10));
                }
            }
        }
        for (res, n) in cases::stocks() {
            let asked = v.buildings.iter().any(|b| b.unlocked && b.cost.contains_key(res));
            if asked && !owns_maker(v, res) {
                want(res, Fx::from_int(n));
            }
        }
        // The pads' fuel, when a pad half full or more waits on it.
        let fuel = super::planner::model::FUEL;
        let waiting = v.pads.iter().find(|x| x.active && x.cargo.mul_int(2) >= x.capacity);
        if let Some(x) = waiting {
            want(fuel, x.fuel);
        }
        // Science for the cheapest research waiting on it.
        // (Cheap research always; dearer only when what is short costs at most a quarter of
        // the credits on hand.)
        // (None bought while a rank is being funded: Fund's credits come first.)
        let funding_rank = *aim == Aim::Rank && command_unlocked(v, roles::fund(self.axis));
        let focus = self.focus(v);
        if let Some(c) = cheapest_research(v, focus).filter(|_| !funding_rank) {
            let focused = next_research(v, focus).is_some_and(|(id, _)| Some(id) == focus);
            if focused || research_first(v, focus).is_some() || (c - amount(v, "science")).mul_int(4) * unit_price("science") <= amount(v, "credits") {
                want("science", c);
            }
        }
        // Bought while credits cover the shortfall, within the store's cap.
        // (From what is past the target's own credits.)
        let held = held_credits(v, target);
        let mut credits = amount(v, "credits");
        // A waiting pad's fuel first (249: it pays a launch, many times its price; behind a
        // Storage Depot's regolith, which the refineries ate as fast as it was bought, run 6
        // of seed 0 never launched again and went stale with no research), then the target's
        // own materials, science last.
        let first = |r: &str| target.and_then(|t| v.building(t)).is_some_and(|b| b.cost.contains_key(r));
        let mut short: Vec<(&str, Fx)> = short.into_iter().collect();
        short.sort_by_key(|(r, _)| (!(waiting.is_some() && *r == fuel), !first(r), *r == "science"));
        for (res, gap) in short {
            let cmd = roles::buy(res);
            if cmd.is_empty() || !command_unlocked(v, cmd) {
                continue;
            }
            let room = cap(v, res).map_or(gap, |c| gap.min(c - amount(v, res)));
            // Science is bought only from what is past the target's own credits.
            let budget = if res == "science" { credits - held } else { credits };
            let n = super::ceil_int(room).min(budget.floor_int() / unit_price(res).floor_int().max(1));
            if n > 0 {
                credits -= unit_price(res).mul_int(n);
                lines.push(Entry::command(cmd, n as u32));
            }
        }
        if let Some(e) = earner(v) {
            lines.push(Entry::command(e, EARN_COUNT));
        }
        // The table's Introspect share against the earner's steps (rounded down).
        if let Some((cmd, share)) = cases::introspect().filter(|(c, _)| command_unlocked(v, c)) {
            let n = (i64::from(EARN_COUNT) * share / (100 - share).max(1)).max(1) as u32;
            lines.push(Entry::command(cmd, n));
        }
        let fund = roles::fund(self.axis);
        // Fund takes its share of the processors; with one processor only the excess past
        // the target's own credits (so the one processor still earns toward a second).
        // (Saving for a processor pauses it: the rank's engine first.)
        let saving = target.is_some_and(grants) && amount(v, "credits") <= held;
        // (Nor while the table's project is open: it comes first.)
        let funding = *aim == Aim::Rank && command_unlocked(v, fund) && !saving && table_project(v).is_none() && (v.processors >= 2 || amount(v, "credits") > held);
        let total = v.processors;
        let on_fund = if funding && total >= 2 { (i64::from(total) * self.fund_share / 100).clamp(1, i64::from(total) - 1) as u32 } else { 0 };
        // One processor: Fund shares the main program, at `fund_share` of its earning steps.
        if funding && total < 2 {
            let n = (i64::from(EARN_COUNT) * self.fund_share / (100 - self.fund_share).max(1)).max(1) as u32;
            lines.push(Entry::command(fund, n));
        }
        // The axis's tool command (245), on seats past one for main and Fund's.
        let on_tool = self.tool_seats(v, aim, total.saturating_sub(on_fund + 1));
        // Rewritten when its commands change, or for new counts once the pointer is on its
        // last line: a rewrite sends the pointer back to the top, so rewriting at every look
        // would run only the first lines.
        let cmds = |e: &[Entry]| e.iter().map(|x| x.command_id().map(str::to_string)).collect::<Vec<_>>();
        let rewrite = |x: &hh_core::view::ProgramView| cmds(&x.entries) != cmds(&lines) || (x.entries != lines && x.entry as usize + 1 >= x.entries.len());
        if v.programs.first().is_some_and(rewrite) {
            p.put_program(MAIN, lines, None);
        }
        let v = p.view();
        let fund_lines = if on_fund > 0 { vec![Entry::command(fund, 1)] } else { Vec::new() };
        if v.programs.get(FUND as usize).is_some_and(|x| x.entries != fund_lines) {
            p.put_program(FUND, fund_lines, None);
        }
        let v = p.view();
        let tool_lines = match self.tool() {
            Some(t) if on_tool > 0 => vec![Entry::command(t, 1)],
            _ => Vec::new(),
        };
        if v.programs.get(TOOL as usize).is_some_and(|x| x.entries != tool_lines) {
            p.put_program(TOOL, tool_lines, None);
        }
        // Seats: Fund's and the tool's first down, then main takes the rest, then theirs up.
        let v = p.view();
        let seats = |p: &mut Player, prog: u32, n: u32| {
            if p.view().programs.get(prog as usize).is_some_and(|x| x.processors != n) {
                let _ = p.apply(&Action::SetProcessors { program: prog, processors: n });
            }
        };
        let fund_now = v.programs.get(FUND as usize).map_or(0, |x| x.processors);
        let tool_now = v.programs.get(TOOL as usize).map_or(0, |x| x.processors);
        if fund_now > on_fund {
            seats(p, FUND, on_fund);
        }
        if tool_now > on_tool {
            seats(p, TOOL, on_tool);
        }
        seats(p, MAIN, total - on_fund - on_tool);
        seats(p, FUND, on_fund);
        seats(p, TOOL, on_tool);
        // Any other program's seats come back to main.
        let others: Vec<u32> = p.view().programs.iter().enumerate().filter(|(i, x)| ![MAIN, FUND, TOOL].contains(&(*i as u32)) && x.processors > 0).map(|(i, _)| i as u32).collect();
        for i in others {
            seats(p, i, 0);
        }
        if !p.view().programs.is_empty() {
            let free = p.view().processors_free;
            let main = p.view().programs[MAIN as usize].processors;
            if free > 0 {
                seats(p, MAIN, main + free);
            }
        }
    }

    /// Idles a [`glutted`] maker, and runs it again once it isn't. (249: in seed 0's Act 2
    /// runs refineries and the smelter ate the regolith a Storage Depot needed as fast as it
    /// came, into capped He-3 and titanium, until the run went stale.)
    fn idle_makers(p: &mut Player) {
        let v = p.view();
        let sets: Vec<Action> = v
            .buildings
            .iter()
            .filter(|b| b.owned > 0)
            .filter_map(|b| {
                let want = if glutted(v, b) { 0 } else { b.owned };
                (b.active != want).then(|| Action::SetActive { building: b.id.to_string(), active: want })
            })
            .collect();
        for a in sets {
            let _ = p.apply(&a);
        }
    }

    /// Free talent points along the table's path ([`cases::cortex_path`]), then the first
    /// Grand Theorem its free Axioms pay for.
    fn cortex(p: &mut Player) {
        let learn = p.view().cortex.as_ref().and_then(|cx| cx.theorems.iter().find(|t| t.can_learn).map(|t| t.id.to_string()));
        if let Some(theorem) = learn {
            let _ = p.apply(&Action::CortexLearn { theorem });
        }
        for _ in 0..cases::cortex_path().len() * 3 {
            let Some(cx) = &p.view().cortex else { return };
            if cx.free == 0 {
                return;
            }
            let next = cases::cortex_path().iter().filter_map(|id| cx.nodes.iter().find(|n| n.id == *id)).find(|n| n.rank < n.ranks);
            let Some((node, part)) = next.map(|n| (n.id.to_string(), (!n.parts.is_empty()).then_some(0))) else { return };
            if p.apply(&Action::CortexAdd { node, part }).is_err() {
                return;
            }
        }
    }

    /// What says the run is moving: buildings owned, research done, the objective's
    /// progress.
    fn signature(v: &View) -> Vec<i64> {
        let mut s = vec![v.buildings.iter().map(|b| i64::from(b.owned)).sum(), v.research.iter().filter(|r| r.done).count() as i64];
        s.extend(v.projects.iter().map(|x| x.progress.values().map(|f| f.floor_int()).sum::<i64>()));
        s.extend(v.ideology.iter().map(|a| a.score.floor_int()));
        s.push(amount(v, "science").floor_int() / 10);
        s
    }
}

impl Agent for Generalist {
    fn act(&mut self, p: &mut Player) {
        if self.prices.is_empty() {
            self.prices = p.session().rules.config.module("shipments").map(|m| m.fx_map("base_values")).unwrap_or_default();
        }
        let v = p.view();
        self.income.read(v);
        if v.run != self.run {
            self.run = v.run;
            self.moved = (v.day, Vec::new());
        }
        super::pick_cargo(p);
        super::hand_launch(p);
        self.aim = aim(p.view());
        let aim = self.aim.clone();
        let focus = self.focus(p.view());
        Self::research(p, focus, self.charter);
        let target = self.build(p, &aim);
        if target.is_none() && !matches!(aim, Aim::Build(_)) {
            self.note = format!("{aim:?}: funding");
        }
        super::pick_cargo(p);
        Self::idle_makers(p);
        self.fund_project(p, &aim, target.as_deref());
        self.programs(p, &aim, target.as_deref());
        Self::cortex(p);
        self.target = target;
        // Retirement: nothing has moved for `stale_days`.
        let v = p.view();
        let sig = Self::signature(v);
        if sig != self.moved.1 {
            self.moved = (v.day, sig);
        } else if v.can_retire && v.day.saturating_sub(self.moved.0) >= self.stale_days {
            let _ = p.apply(&Action::Retire);
        }
    }

    fn next_look(&mut self, p: &mut Player) -> u64 {
        let v = p.view();
        let soon = self
            .target
            .as_deref()
            .and_then(|t| v.building(t))
            .and_then(|b| super::ticks_to_afford(v, &b.cost, self.income.rate))
            .filter(|&t| t > 0)
            .unwrap_or(u64::MAX);
        self.gap = soon.clamp(self.min_gap, self.max_gap);
        self.gap
    }

    fn note(&self) -> String {
        self.note.clone()
    }
}

/// The main quest's ask, from its content condition.
fn aim(v: &View) -> Aim {
    let Some(q) = &v.quest else { return Aim::Free };
    match content().event(q.id).map(|e| &e.condition) {
        Some(Condition::BuildingOwned { building, .. }) => Aim::Build(building.clone()),
        Some(Condition::LaunchCargo { resource, .. } | Condition::LaunchFull { resource }) => Aim::Ship(resource.clone()),
        Some(Condition::TradeCredits { .. } | Condition::LaunchCredits { .. }) => Aim::Trade,
        Some(Condition::IdeologyRankAny { .. } | Condition::IdeologyRank { .. }) => Aim::Rank,
        Some(Condition::ProjectCompleted { project }) => Aim::Project(project.clone()),
        _ => Aim::Free,
    }
}

/// The research to buy next, with its science: the one the objective needs (`focus`)
/// while it is open, then the table's ([`cases::research`]), else the cheapest.
fn next_research<'v>(v: &'v View, focus: Option<&str>) -> Option<(&'v str, Fx)> {
    let open = || v.research.iter().filter(|r| r.visible && !r.done && super::buys_research(r.id) && !roles::only_a_flag(r.id));
    let cheapest = open().min_by_key(|r| r.cost)?;
    // Cheap research (its science worth at most `RESEARCH_FIRST` credits) still comes first.
    if cheapest.cost * unit_price("science") <= Fx::from_int(RESEARCH_FIRST) {
        return Some((cheapest.id, cheapest.cost));
    }
    open().find(|r| Some(r.id) == focus).or_else(|| open().find(|r| cases::research().any(|x| x == r.id))).or(Some(cheapest)).map(|r| (r.id, r.cost))
}

/// Whether the run builds an export line under `aim` ([`cases::Rule::NoExportForRankOrProject`]).
fn shipping(aim: &Aim) -> bool {
    !(cases::rule(cases::Rule::NoExportForRankOrProject) && matches!(aim, Aim::Rank | Aim::Project(_)))
}

/// The table's project ([`cases::projects`]) that is open and not completed, if any.
fn table_project(v: &View) -> Option<&'static str> {
    cases::projects().find(|id| v.projects.iter().any(|x| x.id == *id && x.unlocked && !x.completed))
}

/// Credits held back for the target: its price, and the land's when it is short of land.
fn held_credits(v: &View, target: Option<&str>) -> Fx {
    target.and_then(|t| v.building(t)).map_or(Fx::ZERO, |b| credits_price(b) + if amount(v, "land") < Fx::from_int(i64::from(b.land)) { v.land_price } else { Fx::ZERO })
}

/// The science the next research costs.
fn cheapest_research(v: &View, focus: Option<&str>) -> Option<Fx> {
    next_research(v, focus).map(|x| x.1)
}

/// Credits the science short of the next research costs, when that is at most
/// [`RESEARCH_FIRST`] and a command buys science.
fn research_first(v: &View, focus: Option<&str>) -> Option<Fx> {
    let c = cheapest_research(v, focus)?;
    let cmd = roles::buy("science");
    let price = (c - amount(v, "science")) * unit_price("science");
    (price > Fx::ZERO && price <= Fx::from_int(RESEARCH_FIRST) && !cmd.is_empty() && command_unlocked(v, cmd)).then_some(price)
}

/// A command's inputs other than energy and credits, as the view prices it now (Dream's
/// He-3, none at the Humanist's major rank; Theorize's science).
fn tool_inputs<'v>(v: &'v View, tool: &'v str) -> impl Iterator<Item = (&'v str, Fx)> {
    v.commands.iter().filter(move |c| c.id == tool).flat_map(|c| c.costs.iter()).filter(|(r, _)| *r != "energy" && *r != "credits").map(|(r, q)| (r.as_str(), *q))
}

/// A resource id as `'static` (content's), for the buy-command lookup.
fn intern(res: &str) -> &'static str {
    content().resources.iter().find(|r| r.id == res).map_or("", |r| r.id.as_str())
}

/// Credits a unit of `res`: its buy command's price, else [`UNPRICED`].
fn unit_price(res: &str) -> Fx {
    let cmd = roles::buy(res);
    content().command(cmd).and_then(|c| c.costs.get("credits").copied()).unwrap_or(Fx::from_int(UNPRICED))
}

/// Whether an owned building makes `res`.
fn owns_maker(v: &View, res: &str) -> bool {
    v.buildings.iter().any(|b| b.owned > 0 && b.produces.get(res).is_some_and(|x| *x > Fx::ZERO))
}

/// Whether owned buildings make `res` past what they eat of it (content rates).
fn net_made(v: &View, res: &str) -> bool {
    match flows(v).get(res) {
        Some((supply, used)) => supply > used,
        None => owns_maker(v, res),
    }
}

/// Whether every cost of `b` can be met: on hand, made by a building it owns, or bought
/// by an open command.
fn reachable(v: &View, b: &BuildingView) -> bool {
    b.cost.iter().all(|(r, n)| r == "credits" || amount(v, r) >= *n || owns_maker(v, r) || (!roles::buy(r).is_empty() && command_unlocked(v, roles::buy(r))))
}

/// The unlocked maker of `res` cheapest in credits' worth.
fn cheapest_maker(v: &View, res: &str) -> Option<String> {
    v.buildings
        .iter()
        .filter(|b| b.unlocked && !b.at_limit && !cases::never(b.id) && reachable(v, b) && b.produces.get(res).is_some_and(|x| *x > Fx::ZERO))
        .min_by_key(|b| Generalist::worth(v, b))
        .map(|b| b.id.to_string())
}

/// The energy a step of the programs costs, at most (the credit command's).
fn step_energy(v: &View) -> Fx {
    earner(v).and_then(|e| content().command(e)).and_then(|c| c.costs.get("energy").copied()).unwrap_or(Fx::ZERO)
}

/// Each input's supply and use a day (content rates of owned buildings; energy also
/// the processors' steps).
fn flows(v: &View) -> BTreeMap<&str, (Fx, Fx)> {
    let mut f: BTreeMap<&str, (Fx, Fx)> = BTreeMap::new();
    // (A glutted maker, idle, eats nothing: 249, else its input reads as a bottleneck and
    // the run buys makers of it for goods with nowhere to go.)
    for b in v.buildings.iter().filter(|b| b.owned > 0 && !glutted(v, b)) {
        let n = i64::from(b.owned);
        for (r, x) in b.upkeep {
            f.entry(r.as_str()).or_default().1 += x.mul_int(n);
        }
    }
    let e = f.entry("energy").or_default();
    e.1 += step_energy(v).mul_int(i64::from(v.processors));
    // The credit command's other inputs, a step a processor a day. (Every processor, Fund's
    // too: an overcount once an earner has a non-energy input; none has today, 222.)
    for (r, x) in earner(v).and_then(|e| content().command(e)).map(|c| c.costs.iter().filter(|(r, _)| *r != "energy" && *r != "credits").collect::<Vec<_>>()).unwrap_or_default() {
        f.entry(r.as_str()).or_default().1 += x.mul_int(i64::from(v.processors));
    }
    // The tool program's command (245): its inputs a step a seat a day, as the view prices
    // them now (Dream's He-3 waived at the Humanist's major rank); its energy in place of
    // the credit command's step counted above for that seat.
    if let Some(x) = v.programs.get(TOOL as usize).filter(|x| x.processors > 0) {
        let n = i64::from(x.processors);
        for id in x.entries.iter().filter_map(|e| e.command_id()) {
            let energy = v.commands.iter().find(|c| c.id == id).and_then(|c| c.costs.get("energy").copied()).unwrap_or(Fx::ZERO);
            f.entry("energy").or_default().1 += (energy - step_energy(v)).mul_int(n);
            for (r, q) in tool_inputs(v, id) {
                f.entry(r).or_default().1 += q.mul_int(n);
            }
        }
    }
    let keys: Vec<&str> = f.keys().copied().collect();
    for b in v.buildings.iter().filter(|b| b.owned > 0) {
        let n = i64::from(b.owned);
        for r in &keys {
            if let Some(x) = b.produces.get(*r) {
                f.get_mut(r).expect("a key").0 += x.mul_int(n);
            }
        }
    }
    f
}

/// Whether `b` would only burn a material into goods with nowhere to go (249): it eats
/// something other than energy, and every product is at its cap with nothing to take it:
/// no pad with room for it, and nothing eating it ([`eaten`]). [`Generalist::idle_makers`]
/// idles it.
fn glutted(v: &View, b: &BuildingView) -> bool {
    !b.produces.is_empty() && b.upkeep.keys().any(|r| r != "energy") && b.produces.keys().all(|r| at_cap(v, r) && !super::pad_takes(v, r) && !eaten(v, r))
}

/// Whether something draws on `res` as it runs: an owned building's upkeep, a command a
/// seated program runs (Dream's He-3, Theorize's science), an open project's funding rate,
/// the pads' fuel while a pad runs, or science (research).
fn eaten(v: &View, res: &str) -> bool {
    res == "science"
        || (res == super::planner::model::FUEL && v.pads.iter().any(|x| x.active))
        || v.buildings.iter().any(|x| x.owned > 0 && x.upkeep.contains_key(res))
        || v.projects.iter().any(|x| x.unlocked && !x.completed && x.rates.get(res).is_some_and(|q| *q > Fx::ZERO))
        || v.programs.iter().filter(|x| x.processors > 0).flat_map(|x| x.entries.iter().filter_map(|e| e.command_id())).any(|id| v.commands.iter().any(|c| c.id == id && c.costs.contains_key(res)))
}

/// The input whose makers cover the least of its use, under [`COVER`] percent, that an
/// unlocked building makes.
fn bottleneck(v: &View) -> Option<String> {
    flows(v)
        .into_iter()
        .filter(|(_, (supply, used))| *used > Fx::ZERO && supply.mul_int(100) < used.mul_int(COVER))
        .filter(|(r, _)| cheapest_maker(v, r).is_some())
        .min_by_key(|(_, (supply, used))| supply.mul_int(1000) / *used)
        .map(|(r, _)| r.to_string())
}

/// Spare energy a day (content rates of owned buildings, less the steps').
fn spare_energy(v: &View) -> Fx {
    flows(v).get("energy").map_or(Fx::ZERO, |(s, u)| *s - *u)
}

/// What `id` needs bought first: an energy maker when it would eat more energy than is
/// spare, storage when its price is past a cap.
fn resolve<'a>(v: &'a View, id: &'a str) -> &'a str {
    let Some(b) = v.building(id) else { return id };
    let uses = b.upkeep.get("energy").copied().unwrap_or(Fx::ZERO);
    // (Energy sitting at its cap is spare enough, whatever the content rates say.)
    if uses > Fx::ZERO && spare_energy(v) < uses && !at_cap(v, "energy") {
        if let Some(m) = v.buildings.iter().filter(|x| x.unlocked && !x.at_limit && !cases::never(x.id) && x.produces.get("energy").is_some_and(|e| *e > Fx::ZERO) && x.upkeep.keys().all(|r| r == "energy" || owns_maker(v, r))).min_by_key(|x| Generalist::worth(v, x)) {
            if m.id != id {
                return m.id;
            }
        }
    }
    // Make, don't buy, when making is cheaper: a material short by more than its cheapest
    // maker is worth, and not made past what owned buildings eat, gets that maker first.
    for (res, price) in &b.cost {
        let gap = *price - amount(v, res);
        if res != "credits" && gap > Fx::ZERO && !net_made(v, res) {
            if let Some(m) = v.buildings.iter().filter(|x| x.unlocked && !x.at_limit && reachable(v, x) && x.produces.get(res.as_str()).is_some_and(|e| *e > Fx::ZERO)).min_by_key(|x| Generalist::worth(v, x)) {
                if m.id != id && gap * unit_price(res) > Generalist::worth(v, m) {
                    return m.id;
                }
            }
        }
    }
    for (res, price) in &b.cost {
        if cap(v, res).is_some_and(|c| *price > c) {
            if let Some(s) = v.buildings.iter().filter(|x| x.unlocked && !x.at_limit && stores(x.id, res)).min_by_key(|x| Generalist::worth(v, x)) {
                if s.id != id {
                    return s.id;
                }
            }
        }
    }
    id
}

/// Whether building `id` raises the cap of `res` (content: the sim players' view leaves
/// the cards' `stores` out).
fn stores(id: &str, res: &str) -> bool {
    content().building(id).is_some_and(|b| b.effects.iter().any(|e| matches!(e, BuildingEffect::Store { resource, .. } if resource == res)))
}

/// Whether the bit of everything would buy `b`: unlocked, and it makes something not at
/// its cap or grants something (processors), or it is a pad while a good it carries is
/// made. Not storage alone (that comes by [`resolve`]), not a special case's skip.
fn useful(v: &View, b: &BuildingView) -> bool {
    if !b.unlocked || b.at_limit || cases::skipped(b.id) || !reachable(v, b) {
        return false;
    }
    if b.id == roles::pad() {
        return v.pad_goods.iter().any(|g| owns_maker(v, g));
    }
    // Every input must have a maker it could have (else it starves at once).
    if b.upkeep.keys().any(|r| r != "energy" && !owns_maker(v, r) && cheapest_maker(v, r).is_none() && amount(v, r) <= Fx::ZERO) {
        return false;
    }
    grants(b.id) || b.produces.iter().any(|(r, x)| *x > Fx::ZERO && !at_cap(v, r))
}

/// Whether building `id` grants something (processors): content, as [`stores`].
fn grants(id: &str) -> bool {
    content().building(id).is_some_and(|b| b.effects.iter().any(|e| matches!(e, BuildingEffect::Grant { .. })))
}

/// What to buy toward a maker of `res`: its cheapest reachable maker, else the maker of
/// what the cheapest unlocked maker can't get (one level down).
fn chain_maker(v: &View, res: &str) -> Option<String> {
    if let Some(m) = cheapest_maker(v, res) {
        return Some(m);
    }
    let m = v.buildings.iter().filter(|b| b.unlocked && !b.at_limit && !cases::never(b.id) && b.produces.get(res).is_some_and(|x| *x > Fx::ZERO)).min_by_key(|b| Generalist::worth(v, b))?;
    m.cost.keys().filter(|r| *r != "credits").find_map(|r| cheapest_maker(v, r).filter(|_| !owns_maker(v, r)))
}

/// The best credit command it can run: makes credits alone, no effect; the most credits
/// a step less its non-energy costs at their prices.
fn earner(v: &View) -> Option<&'static str> {
    let open = |c: &&hh_core::content::Command| c.effect.is_none() && c.produces.len() == 1 && c.produces.get("credits").is_some_and(|x| *x > Fx::ZERO) && command_unlocked(v, &c.id) && c.costs.keys().all(|r| r == "energy" || owns_maker(v, r));
    // The table's earner first, once it runs, while the objective is a project.
    if matches!(aim(v), Aim::Project(_)) {
        if let Some(c) = cases::earners().filter_map(|id| content().command(id)).find(|c| open(c)) {
            return Some(c.id.as_str());
        }
    }
    content()
        .commands
        .iter()
        .filter(open)
        .max_by_key(|c| c.produces["credits"] - c.costs.iter().filter(|(r, _)| *r != "energy").map(|(r, n)| *n * unit_price(r)).fold(Fx::ZERO, |a, x| a + x))
        .map(|c| c.id.as_str())
}

/// The maker of an input an unlocked credit command (as [`earner`] reads one) lacks.
fn earner_input(v: &View) -> Option<String> {
    content()
        .commands
        .iter()
        .filter(|c| c.effect.is_none() && c.produces.len() == 1 && c.produces.contains_key("credits") && command_unlocked(v, &c.id))
        // (The table's earner only where [`earner`] would run it: under a project.)
        .filter(|c| matches!(aim(v), Aim::Project(_)) || !cases::earners().any(|e| e == c.id))
        .flat_map(|c| c.costs.keys())
        .filter(|r| *r != "energy" && !owns_maker(v, r))
        .find_map(|r| cheapest_maker(v, r))
}
