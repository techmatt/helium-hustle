//! The builder: a scored build order (roughly the Godot optimizer's greedy
//! over purchase orderings), shared by `greedy` and `author`, and the `greedy`
//! agent itself.
//!
//! **What lives where.** *What* to buy at a look is the author's (`author.rs`:
//! `Author::build`, `reachable_target`, `maker_first`; under the planner,
//! `planner/under/`). This file is *how*: the scores ([`Builder::ranked`]), what a
//! target gives way to ([`Builder::resolve`]) and the purchase itself
//! ([`Builder::try_buy`], [`Builder::buy_land_for`]). It also holds the fixtures'
//! research lists ([`NEVER_BUY`], [`BLUEPRINTS`], [`science_short`]), kept here so
//! `agents/mod.rs` names no content id (197).
//!
//! **Scoring.** Each unlocked building scores its base weight ([`WEIGHTS`])
//! times its keep percent per copy owned (`decay` sets one for all), with
//! needs read from the view:
//! - a building whose every product sits at its cap scores 0 (no more of a
//!   capped pile);
//! - an input a building is starved of, or a pad's cargo nothing running
//!   makes, raises its maker by `starved`%;
//! - an energy user that would leave less than `reserve` spare energy a day
//!   gives way to a Solar Panel, unless (at sparse looks) the panel waits on what that user
//!   makes and the user still runs (spare stays at or above 0).
//!
//! A target priced past a cap gives way to a Storage Depot (a Battery for
//! energy); one short of land buys land first when credits allow (at sparse
//! looks, 171: once they cover the land alone, [`Builder::buy_land_for`]).
//!
//! **`greedy`** buys the best-scored affordable building, up to `buys` a look,
//! never saving for a dearer one, buys the cheapest affordable research, and
//! runs one command on the first program with every processor, chosen afresh
//! each look ([`hand_command`]). It funds no project and never retires.

use hh_core::state::Entry;
use hh_core::{Action, Fx, View};

use super::{amount, command_cost, command_unlocked, credits_price, Agent, Knobs, Player};

pub const KNOBS: &[&str] = &["decay", "starved", "reserve", "buys", "min_gap", "max_gap"];

/// Base weights (points) and the percent kept per copy owned, by building id.
/// A building not listed scores 0. Strategy, hand-tuned: they mirror no game value.
pub const WEIGHTS: &[(&str, i64, i64)] = &[
    ("data_center", 90, 85),
    ("refinery", 70, 70),
    ("launch_pad", 65, 40),
    ("excavator", 60, 70),
    ("smelter", 50, 60),
    ("research_lab", 60, 80),
    ("solar_panel", 40, 75),
    ("electrolysis", 35, 60),
    ("fabricator", 35, 50),
    ("ice_extractor", 30, 60),
    ("recreation_dome", 30, 75),
    ("fuel_cell", 25, 75),
    ("arbitrage_engine", 20, 50),
    ("microwave_receiver", 20, 50),
    ("storage_depot", 0, 70),
    ("battery", 0, 50),
];

/// The building that makes a starved input (mirrors content/buildings.json
/// `produces`).
const MAKERS: &[(&str, &str)] = &[
    ("energy", "solar_panel"),
    ("regolith", "excavator"),
    ("ice", "ice_extractor"),
    ("titanium", "smelter"),
    ("he3", "refinery"),
    ("circuits", "fabricator"),
    ("propellant", "electrolysis"),
];

/// Research no sim player buys: Programming opens only the UI's Programs view
/// (the editors), which no sim player uses (docs/rulings/programs.md).
pub const NEVER_BUY: &[&str] = &["programming"];

/// Research a sim player may buy (not in [`NEVER_BUY`]).
pub fn buys_research(id: &str) -> bool {
    !NEVER_BUY.contains(&id)
}

/// The Blueprints (Act 1's research of buildings), bought first.
pub const BLUEPRINTS: &[&str] = &["basic_blueprints", "advanced_blueprints"];

/// Science still short of the next Blueprints on sale (whole units, rounded
/// up), if one is: what a player buys with Buy Science.
pub fn science_short(v: &View) -> Option<u32> {
    let science = amount(v, "science");
    let r = v.research.iter().find(|r| BLUEPRINTS.contains(&r.id) && r.visible && !r.done)?;
    let short = super::ceil_int(r.cost - science);
    (short > 0 && command_unlocked(v, "buy_science")).then_some(short as u32)
}

/// Commands that bridge a missing resource, by resource: [`INPUT_BRIDGES`], then
/// propellant (pads' fuel). Mirrors content/commands.json's `buy_*` commands.
pub const BRIDGES: &[(&str, &str)] = &[
    ("titanium", "buy_titanium"),
    ("regolith", "buy_regolith"),
    ("ice", "buy_ice"),
    ("propellant", "buy_propellant"),
];

/// The bridges for a building's missing inputs (not propellant: pads burn it).
pub const INPUT_BRIDGES: &[(&str, &str)] = BRIDGES.split_at(3).0;

#[derive(Debug, Clone)]
pub struct Builder {
    /// Percent of the weight kept per copy owned, for every building
    /// (the knob); else each building's own ([`WEIGHTS`]).
    pub decay: Option<i64>,
    /// Percent added to a starved input's maker.
    pub starved: i64,
    /// Spare energy a day an energy user must leave.
    pub reserve: Fx,
    /// Ticks to the next look when looks are sparse (the author sets it past
    /// its `hand_gap`; greedy never does), else 0: a pad its makers can't fill
    /// by then raises them. Sparse looks ([`Builder::sparse`]) also switch rules
    /// in [`Builder::ranked`], `resolve_once` and the author's `maker_first` and
    /// launch-first.
    pub horizon: u64,
}

impl Builder {
    /// Whether looks are sparse (`horizon > 0`).
    pub fn sparse(&self) -> bool {
        self.horizon > 0
    }

    pub fn new(k: &Knobs) -> Self {
        Builder {
            decay: k.0.get("decay").map(|d| (*d).clamp(1, 100)),
            starved: k.get("starved", 100).max(0),
            reserve: Fx::from_int(k.get("reserve", 3).max(0)),
            horizon: 0,
        }
    }

    /// Unlocked buildings by score, best first (ties in content order);
    /// zero scores dropped.
    pub fn ranked(&self, v: &View) -> Vec<(String, i64)> {
        let mut starved = super::starved_inputs(v);
        // At sparse looks (`horizon`, the ticks to the next look; 154: at casual's
        // looks nothing else brought the Refinery), a pad's cargo nothing running
        // makes is starved too: the pad waits on it. So is He-3 while 1.3 Full Load
        // asks for a full pad of it (its goal text; mirrors content/events.json
        // `qfull_load`'s condition). Once programs launch full pads, so is a pad's
        // good its makers can't make two pads of before the next look (earlier, it
        // took 1.3's Refinery a look later).
        let sparse = self.sparse();
        let launches = super::command_unlocked(v, "launch_pads");
        for pad in v.pads.iter().filter(|p| sparse && p.active) {
            let Some(g) = pad.good.as_deref() else { continue };
            // What its owned makers make at full (a starved maker's net rate of 0
            // would keep raising more starved makers).
            let rate: Fx = v.buildings.iter().map(|b| b.produces.get(g).copied().unwrap_or(Fx::ZERO).mul_int(b.owned as i64)).fold(Fx::ZERO, |a, x| a + x);
            let slow = launches && rate.mul_int(self.horizon as i64) < pad.capacity.mul_int(2);
            if !super::made(v, g) || slow {
                starved.insert(g);
            }
        }
        if sparse && v.quest.as_ref().is_some_and(|q| q.kind == "launch_full") && !super::made(v, "he3") {
            starved.insert("he3");
        }
        let glut = v.markets.iter().any(|m| super::at_cap(v, &m.good));
        let mut out: Vec<(String, i64)> = Vec::new();
        for b in v.buildings.iter().filter(|b| b.unlocked) {
            let (base, keep) = WEIGHTS.iter().find(|w| w.0 == b.id).map_or((0, 100), |w| (w.1, w.2));
            let keep = self.decay.unwrap_or(keep);
            let mut s = base * 1000;
            for _ in 0..b.owned.min(64) {
                s = s * keep / 100;
            }
            // At sparse looks a pad with room for the good takes from the pile (154:
            // He-3 at its cap the look a full pad launched scored the Refinery 0).
            let shipped = |res: &str| sparse && super::pad_takes(v, res);
            let capped = !b.produces.is_empty() && b.produces.keys().all(|res| super::at_cap(v, res) && !shipped(res));
            if capped {
                s = 0;
            }
            if MAKERS.iter().any(|(res, maker)| *maker == b.id && starved.contains(res)) {
                s += s * self.starved / 100;
            }
            // A good piling up at its cap with no pad to ship it.
            if b.id == "launch_pad" && b.owned == 0 && glut {
                s += s * self.starved / 100;
            }
            if s > 0 {
                out.push((b.id.to_string(), s));
            }
        }
        out.sort_by_key(|x| std::cmp::Reverse(x.1));
        out
    }

    /// Energy owned buildings make a day minus what they use (content rates).
    /// Paused buildings count as running (148): the author's pause freed their energy,
    /// which flipped this check and its target look to look (147, seed 0 days 463-700).
    pub fn energy_spare(v: &View) -> Fx {
        let mut net = Fx::ZERO;
        for b in &v.buildings {
            let n = b.owned as i64;
            net += b.produces.get("energy").copied().unwrap_or(Fx::ZERO).mul_int(n);
            net -= b.upkeep.get("energy").copied().unwrap_or(Fx::ZERO).mul_int(n);
        }
        net
    }

    /// What to build for `id` now: itself, or what it needs first (a Solar
    /// Panel for energy, storage for a price past a cap), followed a few steps.
    pub fn resolve<'v>(&self, v: &'v View, id: &'v str) -> &'v str {
        let mut at = id;
        for _ in 0..4 {
            let next = self.resolve_once(v, at);
            if next == at {
                break;
            }
            at = next;
        }
        at
    }

    fn resolve_once<'v>(&self, v: &'v View, id: &'v str) -> &'v str {
        let Some(b) = v.building(id) else { return id };
        let uses = b.upkeep.get("energy").copied().unwrap_or(Fx::ZERO);
        let spare = Self::energy_spare(v) - uses;
        // Not when the panel waits on what this building makes and it runs
        // without the reserve (a Smelter for the panel's titanium; 154).
        let waits_on_it = self.sparse()
            && v.building("solar_panel").is_some_and(|s| s.cost.iter().any(|(res, &need)| b.produces.contains_key(res) && super::amount(v, res) < need));
        if uses > Fx::ZERO && spare < self.reserve && unlocked(v, "solar_panel") && !(waits_on_it && spare >= Fx::ZERO) {
            return "solar_panel";
        }
        for (res, &price) in &b.cost {
            if super::cap(v, res).is_some_and(|c| price > c) {
                let store = if res == "energy" { "battery" } else { "storage_depot" };
                if unlocked(v, store) && store != id {
                    return store;
                }
            }
        }
        id
    }

    /// The building to work toward: the best-scored one, resolved.
    pub fn target(&self, v: &View) -> Option<String> {
        let best = self.ranked(v).into_iter().next()?;
        Some(self.resolve(v, &best.0).to_string())
    }

    /// Buys `id` if it can (land first when short and credits allow).
    /// Returns whether a building was bought.
    pub fn try_buy(p: &mut Player, id: &str) -> bool {
        let v = p.view();
        let Some(b) = v.building(id) else { return false };
        if amount(v, "land") < Fx::from_int(b.land as i64) {
            let price_credits = credits_price(b);
            if amount(v, "credits") >= v.land_price + price_credits {
                let _ = p.apply(&Action::BuyLand);
            }
        }
        let v = p.view();
        let Some(b) = v.building(id) else { return false };
        if b.affordable {
            let a = b.buy.clone();
            return p.apply(&a).is_ok();
        }
        false
    }

    /// Land as a step of the purchase chain, for sparse looks (Matt, 2026-11-29; 171:
    /// casual's sparse-look purchases include land, as a human glancing in would): buys
    /// land when `id` is short of it and credits cover the land alone, not only the land
    /// and the price ([`Builder::try_buy`]), so the next look's buy doesn't wait on it.
    /// Returns whether it bought.
    pub fn buy_land_for(p: &mut Player, id: &str) -> bool {
        let v = p.view();
        let Some(b) = v.building(id) else { return false };
        amount(v, "land") < Fx::from_int(i64::from(b.land)) && amount(v, "credits") >= v.land_price && p.apply(&Action::BuyLand).is_ok()
    }
}

fn unlocked(v: &View, id: &str) -> bool {
    v.buildings.iter().any(|b| b.id == id && b.unlocked)
}

/// The one command a hand-player runs, chosen from the view: launch a full
/// fueled pad; fuel a full pad; load when goods wait; buy science for the
/// next Blueprints on sale; bridge the target's missing titanium, regolith or
/// ice; else Cloud Compute (Idle without energy).
pub fn hand_command(v: &View, target: Option<&str>) -> &'static str {
    let credits = amount(v, "credits");
    if let Some(pad) = v.pads.iter().find(|p| p.active) {
        let full = pad.cargo >= pad.capacity;
        if full && pad.can_launch && command_unlocked(v, "launch_pads") {
            return "launch_pads";
        }
        let fuel = command_cost(v, "buy_propellant", "credits");
        if full && amount(v, "propellant") < pad.fuel && credits >= fuel {
            return "buy_propellant";
        }
        if !full && pad.good.as_deref().is_some_and(|g| amount(v, g) >= pad.load) && command_unlocked(v, "load_pads") {
            return "load_pads";
        }
    }
    if science_short(v).is_some()
        && credits >= command_cost(v, "buy_science", "credits")
        && amount(v, "energy") >= command_cost(v, "buy_science", "energy")
    {
        return "buy_science";
    }
    if let Some(id) = target {
        if let Some(b) = v.building(id) {
            let price_credits = credits_price(b);
            for &(res, cmd) in INPUT_BRIDGES {
                let need = b.cost.get(res).copied().unwrap_or(Fx::ZERO);
                if amount(v, res) < need && credits - price_credits >= command_cost(v, cmd, "credits") {
                    return cmd;
                }
            }
        }
    }
    if amount(v, "energy") >= command_cost(v, "cloud_compute", "energy") {
        "cloud_compute"
    } else {
        "idle"
    }
}

/// Puts every processor on the first program.
pub fn all_on_first(p: &mut Player) {
    let v = p.view();
    if v.processors_free > 0 {
        let n = v.programs[0].processors + v.processors_free;
        let _ = p.apply(&Action::SetProcessors { program: 0, processors: n });
    }
}

pub struct Greedy {
    b: Builder,
    buys: u32,
    min_gap: u64,
    max_gap: u64,
    income: super::Income,
}

/// Affordable now, or short only of land that credits can buy along with it
/// (the view's `affordable` includes the land check).
fn buyable_with_land(v: &View, b: &hh_core::view::BuildingView) -> bool {
    if b.affordable {
        return true;
    }
    let short_land = amount(v, "land") < Fx::from_int(b.land as i64);
    let credits = credits_price(b);
    short_land
        && b.unlocked
        && amount(v, "credits") >= v.land_price + credits
        && b.cost.iter().all(|(res, need)| amount(v, res) >= *need)
}

impl Greedy {
    pub fn new(k: &Knobs) -> Self {
        let min_gap = k.get("min_gap", 1).max(1) as u64;
        Greedy {
            b: Builder::new(k),
            buys: k.get("buys", 3).max(1) as u32,
            min_gap,
            max_gap: (k.get("max_gap", 10).max(1) as u64).max(min_gap),
            income: super::Income::default(),
        }
    }
}

impl Agent for Greedy {
    /// Its hand command is chosen afresh each look, so it looks at least
    /// every `max_gap` ticks; sooner when its target comes within reach.
    fn next_look(&mut self, p: &mut Player) -> u64 {
        let v = p.view();
        self.income.read(v);
        let soon = self
            .b
            .target(v)
            .and_then(|t| v.building(&t))
            .and_then(|b| super::ticks_to_afford(v, &b.cost, self.income.rate))
            .filter(|&t| t > 0)
            .unwrap_or(u64::MAX);
        soon.clamp(self.min_gap, self.max_gap)
    }

    fn act(&mut self, p: &mut Player) {
        all_on_first(p);
        for _ in 0..self.buys {
            let v = p.view();
            let pick = self
                .b
                .ranked(v)
                .into_iter()
                .map(|(id, _)| self.b.resolve(v, &id).to_string())
                .find(|id| v.buildings.iter().any(|b| b.id == *id && buyable_with_land(v, b)));
            match pick {
                Some(id) if Builder::try_buy(p, &id) => {}
                _ => break,
            }
        }
        // After the buys, so a pad bought this look gets its cargo now.
        super::pick_cargo(p);
        super::hand_launch(p);
        // The cheapest affordable research.
        let v = p.view();
        let cheapest = v.research.iter().filter(|r| r.affordable && super::buys_research(r.id)).min_by_key(|r| r.cost).map(|r| r.id);
        if let Some(id) = cheapest {
            let _ = p.apply(&Action::Research { research: id.to_string() });
        }
        let v = p.view();
        let target = self.b.target(v);
        let cmd = hand_command(v, target.as_deref());
        let want = vec![Entry::command(cmd, 1)];
        if v.programs[0].entries != want {
            let name = format!("builder: {cmd}");
            p.put_program(0, want, Some(&name));
        }
    }
}
