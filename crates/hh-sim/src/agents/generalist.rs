//! `generalist`: the default sim player (Matt, 2026-12-03; 221). A skilled idle-game
//! player who doesn't know this game: it does okay, not great, and keeps doing okay when
//! the rules move, with no search and nothing to regenerate. The rules it plays by, at
//! each look (one every 15 days since 433, `agents::LOOK_GAP`), in order (docs/generalist.md):
//!
//! 0. **Objective:** the main quest's ask ([`aim`]); in Act 2, with a free one, rank
//!    `ACT2_RANK` on the committed axis (272: a Nationalist rank adds Earth concern a day).
//! 1. **Hands:** the pads' shared hand (`pick_cargo`, `hand_launch`; under `grow` with
//!    `steer`, `steer_pads` picks each empty pad's good, 484); **Earth Tech**
//!    ([`Generalist::earth_tech`], 272): the table's picks, the tracks ticked and the funnel.
//! 2. **Research** ([`next_research`]): cheap research first (its science worth at most
//!    `RESEARCH_FIRST` credits), then the objective's (a rank's Fund research; the quest
//!    building's, 272), then the table's rows, then the cheapest; it saves for that one
//!    rather than buying another. With `charter` (on by default), the Proving Grounds
//!    Charter first once a lab is owned.
//! 3. **What to buy next** (its target, [`Generalist::pick`]), the first that applies:
//!    - the building the main quest asks for, or a science maker while it waits on research;
//!    - energy storage while the Mass Driver's pulse is past the energy cap (272);
//!    - in Act 2 (484, `grow`) the purchase that pays back soonest, within `grow` days
//!      (`growth.rs`; docs/generalist-growth.md), ahead of all below but a bottleneck's maker it
//!      can pay for. The quest's building waits for its credits, energy is no bottleneck but a
//!      purchase like another, and the export line and outlet pads below are off;
//!    - **starve nothing:** the input whose makers cover the least of what owned buildings,
//!      the Mass Driver and the programs eat (content rates), worst first, gets its cheapest
//!      maker, unless buying it beats making it ([`buy_instead`], 272);
//!    - in Act 2, with the boredom tool running, processors up to `dream_procs` (378, 8);
//!    - boredom at `cap_at`% of its cap (20 since 365): a building that raises the cap (not
//!      under a project). Once the Dome is researched (no copy limit) this always
//!      returns from `cap_at` on, so a rule placed after it is skipped while boredom is that high;
//!    - the objective's line: a cargo quest's pad and its good's maker; a rank's second
//!      processor, labs while its Fund research is locked, a third processor; a project's
//!      second processor (processors: the granting building cheapest per processor);
//!    - the export line (a pad, a maker of what pads carry; none under a rank or a project
//!      in Act 1 when the table says so; in Act 2 under every aim, 310, and with `shipper`,
//!      335, right after a bottleneck's maker once the pad's materials are made); in Act 2 the
//!      table's `Build` counts up to `pg_run` (332; none since 484, a
//!      project aim too); an unlocked credit command's missing input maker; a
//!      project objective's cost makers; the table's make-once-shipping rows; an outlet
//!      pad for a good at its cap; a pad's good's maker;
//!    - the table's `Build` counts (297: up to 12 Proving Grounds once open, under `grow` at
//!      most `pg_run`; none under a project);
//!    - under `grow`, a slower purchase (`slow_payback`) and nothing after it; else
//!    - **a bit of everything:** the useful building of fastest payback (its worth over
//!      a day's gain; a Mass Driver segment's day is its cargo at the pads' price, 272),
//!      waiting while cheap research is bought; under a rank only within `payback` days;
//!      none under a project.
//!
//!    The target gives way to energy when it would eat more than is spare, to a maker when
//!    buying an input not made past what owned buildings eat would cost more than the
//!    maker, and to storage when its price is past a cap (storage that fits under the caps:
//!    the Lava-Tube Vault past the Depot ceiling, 272). Bought while affordable (land
//!    first); short of a material a command buys, the main program buys it.
//! 4. **Excess to the one objective:** past what the target needs, credits and goods
//!    fund the table's project while it is open (its credits ahead of every building's),
//!    else the main quest's project, and processors run Fund for a rank quest (paused
//!    while saving for a processor or while the table's project is open). In Act 2 a ship
//!    class is funded beside it, only one it can finish by the arrival (`ship_reach`, 378). (484:
//!    skilled pays the class worth most at its price first, and while credits pile up the
//!    timeline's own projects and further classes too; no project before a run's first launch.)
//!    **Glutted makers idle** ([`glutted`], 249): one eating a material into goods all at
//!    their cap, with no pad or Mass Driver room and no owned building eating them, is set
//!    inactive (and eats nothing in the starve-nothing count) until one of its goods has
//!    somewhere to go. The Mass Driver carries the good made most in credits (272).
//! 5. **Programs:** the main program loads and launches pads, buys what is short (a pad
//!    half full or more waiting on fuel: its fuel first, 249; an input cheaper bought, 272;
//!    with the funnel all to Earth, idle credits' science, 272; with `idle_ships`, on by
//!    default since 332, none while a ship class is open, 330; with `energy_hold`, 335, in
//!    Act 2 no energy-eating line while the target's energy gathers), then
//!    runs the best credit command (the table's earner first under a project), then the
//!    table's Introspect once it is open (its share against the earner's days, rounded
//!    down: 4 beside 10 at 33%). A line runs once per processor on its tab a day and its
//!    count is days (430): unit counts and the earner's 10 runs are divided by main's
//!    processors, rounded up (science down, so it never dips into the target's credits);
//!    while looks come sooner than a pass ends, each look edits the
//!    lines in place. A second runs Fund while a rank is the objective (433: for Act 2's
//!    own rank its line is `fund <axis> up to rank K`, `rank_line`); a third
//!    runs the boredom tool when it is a command (Theorize for the Rationalist, 245; Dream
//!    for the Humanist, and with `dream_tool`, on for the Humanist since 367, on enough seats
//!    to meet the day's growth, a buyable Meditation Garden instead of the Dome), from `tool_at`% of boredom's cap, on
//!    up to `tool_procs` processors (one for a tool whose step relieves at least a day's
//!    growth), never the last main or Fund seat, and not under a project. Its research
//!    is the rank's second focus, after Fund's; its inputs count as eaten (the starve-
//!    nothing step). The Nationalist's other tool is the Dome, a building (step 3). With
//!    `theorems` (on since 367) the Abstract Theorems' tiers up to `THEOREM_MAX` are the focus
//!    research in Act 2 once the table's research rows are bought.
//!    Another (slot 4) promotes the goods shipped in Act 2 (`promote`, 484).
//! 6. **Cortex:** free talent points go along the table's path, each open node to full rank
//!    (a split's part named after `#`, else its first), after learning the first Grand
//!    Theorem its free Axioms buy. **ATLAS** (307): once his share can be set, `appease`% of
//!    new Insight goes to him until his price is met (100, the engine's own default).
//! 7. **Retirement:** once nothing has moved (buildings, research, project progress,
//!    ideology scores, science on hand, Earth Tech sent) for `stale_days`. Labs and Fund
//!    move those most looks, so in practice boredom ends most runs.
//!
//! It reads the view, and content for what rows do. No building, command or research is
//! named outside `cases.rs` (the Mass Driver aside: hh-core's `shipments::MASS_DRIVER`).
//! Integers and `Fx` only, so it plays alike natively and in wasm.

use std::collections::BTreeMap;

use hh_core::content::{content, BuildingEffect, Condition, ProjectReward};
use hh_core::modules::shipments::MASS_DRIVER;
use hh_core::state::{Entry, Op};
use hh_core::view::BuildingView;
use hh_core::{Action, Fx, Rules, View};

use super::buy::try_buy;
use super::{amount, at_cap, axis_knob, cap, command_unlocked, credits_price, roles, Agent, Income, Knobs, Player};

mod boredom;
pub mod cases;
mod counters;
mod earth;
mod fund;
mod growth;
mod knobs;
mod pick;
mod programs;
mod ships;
mod view;
pub(crate) use boredom::daily_relief;
use boredom::*;
use fund::*;
use knobs::Driver;
pub use knobs::{Generalist, KNOBS};
pub use ships::priced;
use ships::*;
pub use view::unit_price;
use view::*;

/// The tracks a ship-focused timeline ticks (`ships`, 278): shipyard output's and ship tech's.
const SHIP_TRACKS: [&str; 2] = ["industry", "space"];

/// The main program's slot, the Fund program's and the boredom tool's.
const MAIN: u32 = 0;
const FUND: u32 = 1;
const TOOL: u32 = 2;
/// Percent of boredom's cap past which a growing run buys nothing more for itself (484; strategy).
const LATE_AT: i64 = 85;
/// The Promote program's slot (484).
const MARKET: u32 = 4;
/// Repeats of the credit command's line, so a cycle mostly earns.
const EARN_COUNT: u32 = 10;
/// Credits a unit of energy is worth to the payback order (strategy).
const ENERGY_VALUE: i64 = 1;
/// Processors a rank objective buys toward whatever they cost (strategy; the `rank_procs`
/// knob's default since 378).
const RANK_PROCESSORS: u32 = 3;
/// The most load steps a program line asks for at once.
const MAX_LOADS: i64 = 40;
/// Research whose missing science costs at most this many credits is bought before any
/// more growth (strategy).
const RESEARCH_FIRST: i64 = 300;
/// The dearest Abstract Theorems tier `theorems` makes the focus (367), by its price now:
/// Class A and S only once Rationalist rank and discounts bring them under this (462, 497).
const THEOREM_MAX: i64 = 10_000; // the `theorem_max` knob's default since 378
/// A material it makes is valued at this percent of its buy price (strategy).
const MADE_SHARE: i64 = 25;
/// What a resource no command buys is valued at, in credits a unit, when pricing a
/// building in credits (strategy).
const UNPRICED: i64 = 20;
/// Of an input's makers, the percent of its use they must cover before the input is
/// not a bottleneck (strategy).
const COVER: i64 = 100;
/// An input whose next maker is worth more than this many days of buying what it makes is
/// bought, not made (strategy, 272).
const BUY_DAYS: i64 = 150;
/// Days of an input's shortfall a buy line covers at once (strategy, 272).
const BUY_COVER_DAYS: i64 = 10;
/// Credits kept on hand before idle credits buy science for Earth Tech, and the most
/// science one look's line buys (strategy, 272).
const IDLE_RESERVE: i64 = 1000; // the `idle_reserve` knob's default since 378
const MAX_SEND: i64 = 200;
/// The rank on the committed axis an Act 2 run plays for when the main quest asks nothing
/// it can work on (strategy, 272: a Nationalist rank raises Earth concern a day). 3 since
/// 327 (5 before): at its prices, Alert and wave scale, 3 and 5 tie on the first fall, both
/// well ahead of 0, and 3 still builds ships of its own (327's write-up).
const ACT2_RANK: i64 = 3;
/// The first timeline whose Earth Tech ticks Industry alone (strategy, 330: the hands-free
/// set's focus then; since 331 it turns to Aerospace past the capstone): shipyard output's track, where every track's rows split what is sent. 330's
/// read (seeds 4907-4930, scale 2.0): the first mothership fall −1.46 (SE 0.53) timelines
/// against the nearest-row ticks, about 5 more ships at the arrival.
const INDUSTRY_FROM: i64 = 2;
/// Credits an Insight is worth to the rank-5 project test (strategy, 291): unpriced, as
/// a resource no command buys is ([`UNPRICED`]).
const INSIGHT_VALUE: i64 = UNPRICED;
/// The fewest run days a `research_discount`'s worth is spread over (strategy, 291): early in a
/// run, the research done so far over a few days would read as a fortune a day; about half
/// an Act 2 run (1,000-1,500 days in the reads).
const RUN_DAYS_FLOOR: i64 = 600;
/// A timeline project's payback bar, in buildings' `payback`s (strategy, 291): a building
/// lasts its run (about 1,000-1,500 days in the reads) and must pay back in 100 days, about a
/// twelfth of that; a timeline project lasts the timeline's runs (10-11 runs, 12,000-18,000
/// days), so the same share is about 15 times the days.
const LASTING_PAYBACK: i64 = 15;
/// Days an Act 1 project's slowest material may take, at what its makers spare, before its
/// credits paid buy another maker of it (strategy, 430).
const SLOW_COST_DAYS: i64 = 100;
/// Days of a maker's upkeep counted in its price when makers of one resource are compared
/// (strategy, 277).
const UPKEEP_DAYS: i64 = 100;
/// Research whose science is past what is on hand plus this many days of the labs' output
/// leaves the funnel open to Earth Tech (strategy, 272).
const RESEARCH_REACH_DAYS: i64 = 100;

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

impl Generalist {
    /// The research the objective needs: a rank's Fund command's, then (once that is done)
    /// its axis's tool command's (245).
    fn focus(&self, v: &View) -> Option<&'static str> {
        // The quest's building behind research (272: 2.1's Proving Grounds behind its
        // Charter): that research.
        if let Aim::Build(id) = &self.aim {
            return building_research(v, id);
        }
        // `lean` (385): the lean building's research, once it can be bought.
        if let Some(r) = self
            .lean
            .and_then(|b| building_research(v, b))
            .filter(|id| v.research.iter().any(|r| r.id == *id && researchable(r)))
        {
            return Some(r);
        }
        // `grow` (484): once the run ships, the table's growth research.
        if let Some(r) = self.grow_focus(v) {
            return Some(r);
        }
        // `theorems` (366; on since 367): the escalation research first, once open and once the
        // table's rows (the Dome's blueprints among them) are bought: ahead of those, the
        // Rationalist's runs lost the Dome and ran ~300 days shorter. No tier past `THEOREM_MAX`.
        let table_open = || cases::research().any(|x| v.research.iter().any(|r| r.id == x && researchable(r)));
        if self.theorems && Self::act2(v) && !table_open() {
            let tier = |id: &str| {
                v.research.iter().any(|r| r.id == id && researchable(r) && r.cost <= Fx::from_int(self.theorem_max))
            };
            if let Some(r) = roles::escalation_research().find(|id| tier(id)) {
                return Some(r);
            }
        }
        // The speculators' counters' research (310), once they are met and a good ships. (484: past
        // the engine's own, only once the table's rows are bought: Promote's, twice the price of the
        // Dome's blueprints, left most runs of timeline 2 without a Dome.)
        let engine = |r: &&'static str| Self::engine_research() == Some(*r);
        if let Some(r) = self.counter_research(v).filter(|r| engine(r) || !table_open()) {
            return Some(r);
        }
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

    /// Buys the next research ([`next_research`]) while it can; with `charter` (248: `hh-sim
    /// timelines --earth-tech`'s player; on by default since 272; strategy, not a rule),
    /// the Earth Tech maker's charter first while it shows and a science maker is owned,
    /// saving for it (before one, saving starves the science that pays for it).
    fn research(p: &mut Player, focus: Option<&str>, charter: bool) -> bool {
        let mut any = false;
        let (lab, wanted) = (roles::maker("science"), roles::earth_tech_charter());
        loop {
            let v = p.view();
            let labs = v.building(lab).is_some_and(|b| b.owned > 0);
            let first = if charter && labs {
                v.research.iter().find(|r| r.id == wanted && r.visible && !r.done).map(|r| (r.id, r.cost))
            } else {
                None
            };
            let pick = first
                .or_else(|| next_research(v, focus))
                .filter(|(_, c)| amount(v, "science") >= *c)
                .map(|(id, _)| id.to_string());
            let Some(research) = pick else { return any };
            if p.apply(&Action::Research { research }).is_err() {
                return any;
            }
            // `one_view`: the next pick reads what this one bought.
            p.refresh();
            any = true;
        }
    }

    /// Act 2 (Earth Tech open): the counters play only there (310; Act 1 is a tutorial with no
    /// balance target, and their research held seed 1's Telescope past Act 1's end).
    fn act2(v: &View) -> bool {
        v.earth_tech.is_some()
    }

    /// What says the run is moving: buildings owned, research done, the objective's
    /// progress.
    fn signature(v: &View) -> Vec<i64> {
        let mut s = vec![
            v.buildings.iter().map(|b| i64::from(b.owned)).sum(),
            v.research.iter().filter(|r| r.done).count() as i64,
        ];
        s.extend(v.projects.iter().map(|x| x.progress.values().map(|f| f.floor_int()).sum::<i64>()));
        s.extend(v.ideology.iter().map(|a| a.score.floor_int()));
        s.push(amount(v, "science").floor_int() / 10);
        // (Science sent to Earth moves the run as science on hand did: 272's funnel.)
        s.push(v.earth_tech.as_ref().map_or(0, |e| e.made.floor_int() / 10));
        s
    }
}

impl Agent for Generalist {
    fn seat(&self, p: &mut Player) {
        p.set_seat(self.one_view, self.no_peek);
    }

    fn act(&mut self, p: &mut Player) {
        // (Again here: a loop that never called `seat`.)
        p.set_seat(self.one_view, self.no_peek);
        cases::set_barred(self.bar);
        set_boredom_value(self.boredom_value);
        set_no_promote(!self.promote);
        if self.prices.is_empty() {
            // The pad goods, from the config's base values (each priced below).
            self.prices =
                p.session().rules.config.module("shipments").map(|m| m.fx_map("base_values")).unwrap_or_default();
            if let Some(m) = p.session().rules.config.module("shipments") {
                self.driver = Driver { per_segment: m.fx("driver_cargo_per_segment") };
            }
        }
        // The boredom phases (430: the boredom price forecasts the growth at the run's end).
        if let Some(m) = p.session().rules.config.module("boredom") {
            let days = m.int_list("phase_days").into_iter().map(|d| u64::try_from(d).unwrap_or(0));
            set_boredom_phases(days.zip(m.fx_list("phase_rates")).collect());
        }
        {
            // What a unit of each pad good fetches launched now (317: the engine's figure,
            // `shipments::pay`, the good's demand in it).
            let (r, g) = (&p.session().rules, &p.session().state);
            for (good, price) in self.prices.iter_mut() {
                *price = hh_core::modules::shipments::pay(r, g, good, Fx::ONE);
            }
            self.engine_removal = hh_core::modules::speculators::engine_removal(r, g);
            self.markets = growth::Markets::read(r, g);
        }
        let grows = self.grows(p.view());
        set_fed_steps(if grows { growth::FED_STEPS } else { u32::MAX });
        if self.broke(p.view()) {
            set_boredom_value(0);
        }
        let v = p.view();
        self.income.read(v);
        if v.run != self.run {
            self.run = v.run;
            self.moved = (v.day, Vec::new());
        }
        if grows && self.steer {
            self.steer_pads(p);
        } else {
            super::pick_cargo(p);
        }
        super::hand_launch(p);
        self.aim = aim(p.view());
        self.rank_goal = None;
        {
            let v = p.view();
            let rank = v.ideology.iter().find(|a| a.axis == self.axis).map_or(0, |a| a.rank);
            if self.aim == Aim::Free && v.earth_tech.is_some() && rank < self.act2_rank {
                self.aim = Aim::Rank;
                // `rank_line` (433): the run's own goal, so its Fund line may stop there.
                self.rank_goal = i32::try_from(self.act2_rank).ok().filter(|_| self.rank_line && !self.plain);
            }
        }
        let aim = self.aim.clone();
        self.earth_tech(p, &aim);
        let focus = self.focus(p.view());
        // (484: the Charter waits for growth's research, and for the first launch.)
        let charter = self.charter && !self.opening(p.view()) && self.grow_focus(p.view()).is_none();
        Self::research(p, focus, charter);
        self.late = {
            let v = p.view();
            // (484: under the growth rule by the boredom left, not the day.)
            let end = if self.grows(v) {
                v.boredom.cap.is_some_and(|c| v.boredom.amount.mul_int(100) >= c.mul_int(LATE_AT))
            } else {
                v.day >= self.ship_day
            };
            Self::act2(v) && ships_open(v) && self.ship_day > 0 && end
        };
        self.growing = {
            let v = p.view();
            grows && (self.opening(v) || self.growth(v).is_some_and(|g| self.pays_soon(&g)))
        };
        let target = self.build(p, &aim);
        self.target = target.clone();
        if target.is_none() && !matches!(aim, Aim::Build(_)) {
            self.note = format!("{aim:?}: funding");
        }
        if !(grows && self.steer) {
            super::pick_cargo(p);
        }
        self.steer_driver(p);
        self.idle_makers(p);
        self.fund_project(p, &aim, target.as_deref());
        self.programs(p, &aim, target.as_deref());
        self.cortex(p);
        self.appease(p);
        // Retirement: nothing has moved for `stale_days`.
        let v = p.view();
        let sig = Self::signature(v);
        if sig != self.moved.1 {
            self.moved = (v.day, sig);
        } else if v.can_retire && v.day.saturating_sub(self.moved.0) >= self.stale_days {
            let _ = p.apply(&Action::Retire);
            // `one_view`: the next look's gap reads the new run.
            p.refresh();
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
        format!("{}{}", self.note, self.side_note)
    }
}

#[cfg(test)]
mod tests {
    /// (375) Every knob has its one-line definition beside the sim rulings.
    #[test]
    fn every_knob_is_defined_in_the_knobs_page() {
        let page = std::path::PathBuf::from("../../docs/rulings/sim-knobs.md");
        let text = std::fs::read_to_string(&page).unwrap();
        let missing: Vec<&str> = super::KNOBS
            .iter()
            .copied()
            .filter(|k| !text.contains(&format!("- `{k}`")) && !text.contains(&format!(", `{k}`")))
            .collect();
        assert!(missing.is_empty(), "docs/rulings/sim-knobs.md has no line for {missing:?}");
    }
}
