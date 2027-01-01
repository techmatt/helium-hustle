//! `generalist`: the default sim player (Matt, 2026-12-03; 221). A skilled idle-game
//! player who doesn't know this game: it does okay, not great, and keeps doing okay when
//! the rules move, with no search and nothing to regenerate. How it plays, and why:
//! docs/generalist.md and the pages it links. A look (one every 15 days since 433,
//! `agents::LOOK_GAP`), in order:
//!
//! 0. **Objective:** the main quest's ask (`view.rs`, [`aim`]); in Act 2, with a free one, rank `act2_rank`.
//! 1. **Hands:** each empty pad's good and a hand launch (`steer.rs`), Earth Tech (`earth.rs`).
//! 2. **Research** (`research.rs`): in Act 2 what returns most for its science; in Act 1 cheap
//!    research, then the objective's, the table's and the cheapest.
//! 3. **What to buy next**, the first rule that applies (`pick.rs`): in Act 2 the purchase that pays
//!    back soonest (`growth.rs`, what runs on short energy in `energy.rs`, prices and rates in
//!    `markets.rs`) comes ahead of nearly all of them.
//! 4. **Excess** past what that needs: the objective's project, ships and the timeline's own
//!    projects, those that pay (`fund.rs`, `projects.rs`, `ships.rs`); makers with nowhere to put their goods idle.
//! 5. **Programs** (`programs.rs`): main, Fund, the boredom tool (`tool.rs`, `boredom.rs`), power
//!    bought from Earth and the market tab; Introspect's processors (`insight.rs`); the speculators'
//!    counters (`counters.rs`).
//! 6. **Cortex:** talent points along the table's path (`cases.rs`), then a Theorem; which of ATLAS's
//!    actions are paid for (`insight.rs`).
//! 7. **Retirement:** once nothing has moved for `stale_days`; boredom ends most runs first.
//!
//! It reads the view, the rules' own functions for prices and rates, and content for what rows do. No
//! building, command or research is named outside `cases.rs` (the Mass Driver aside: hh-core's
//! `shipments::MASS_DRIVER`). Integers and `Fx` only, so it plays alike natively and in wasm.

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
mod energy;
mod fund;
mod growth;
mod insight;
mod knobs;
mod markets;
mod numbers;
pub mod objective;
mod pick;
mod programs;
mod projects;
mod research;
mod ships;
mod steer;
mod tool;
mod view;
mod warn;
pub(crate) use boredom::daily_relief;
use boredom::*;
pub use insight::Weighed;
use insight::*;
pub use knobs::{Generalist, KNOBS};
use markets::*;
use numbers::*;
use objective::Objective;
use projects::Ahead;
use research::*;
pub use ships::priced;
use ships::*;
pub use view::unit_price;
use view::*;

/// What the main quest asks for, read from its content condition.
#[derive(Debug, Clone, PartialEq)]
enum Aim {
    Build(String),
    Ship(String),
    Trade,
    /// A rank: Act 1's quest ask, and in Act 2 the run's own goal with nothing else asked (`act2_rank`, whose look swaps
    /// this in for [`Aim::Free`]). What it switches on in Act 2: the rank's processors in the pick (`pick.rs`), science
    /// buying held back and seats on Fund (`programs.rs`), the worth of Fund's research (`research.rs`).
    /// `alert` plays for a rank beside the aim instead, with the
    /// Fund command's research and seats alone (545).
    Rank,
    Project(String),
    Free,
}

impl Generalist {
    /// Act 2 (Earth Tech open): the counters play only there (310; Act 1 is a tutorial with no
    /// balance target, and their research held seed 1's Telescope past Act 1's end).
    fn act2(v: &View) -> bool {
        v.earth_tech.is_some()
    }

    /// The rank the `alert` knob plays for now (545): from timeline 2, once the run has launched, while the axis's
    /// ranks raise the alert level, the bar isn't full and the rank isn't reached.
    fn alert_rank(&self, p: &mut Player) -> Option<i64> {
        let (v, r, g) = p.view_rules_state();
        let t = g.saga.timeline.as_ref().filter(|t| self.alert > 0 && t.number >= 2)?;
        let raises = r
            .config
            .module("scouts")
            .is_some_and(|m| m.fx_map("concern_per_rank").get(self.axis).is_some_and(|n| *n > Fx::ZERO));
        let full = hh_core::modules::scouts::fill(r, &t.swarm) >= Fx::ONE;
        let rank = v.ideology.iter().find(|a| a.axis == self.axis).map_or(0, |a| a.rank);
        (raises && !self.opening(v) && !full && rank < self.alert).then_some(self.alert)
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
        // (659: a timeline's objective, before anything reads a knob.)
        self.take_up(p.state().saga.timeline.as_ref().map(|t| t.number));
        // (Again here: a loop that never called `seat`.)
        p.set_seat(self.one_view, self.no_peek);
        cases::set_barred(self.bar);
        cases::set_shunned(self.no_project);
        set_boredom_value(self.boredom_value);
        if self.prices.is_empty() {
            // The pad goods, from the config's base values (each priced below).
            self.prices =
                p.session().rules.config.module("shipments").map(|m| m.fx_map("base_values")).unwrap_or_default();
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
            self.markets = Markets::read(r, g);
        }
        let grows = Self::act2(p.view());
        set_fed_steps(if grows { growth::FED_STEPS } else { u32::MAX });
        if self.broke(p.view()) {
            set_boredom_value(0);
        }
        let v = p.view();
        self.income.read(v);
        self.read_end(v, v.run != self.run);
        if v.run != self.run {
            self.run = v.run;
            self.moved = (v.day, Vec::new());
            self.buying.clear();
        }
        if self.save {
            self.read_buying(v);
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
                // (More than a Fund line: [`Aim::Rank`] lists what the swap switches on.)
                self.aim = Aim::Rank;
                // `rank_line` (433): the run's own goal, so its Fund line may stop there.
                self.rank_goal = i32::try_from(self.act2_rank).ok().filter(|_| self.rank_line && !self.plain);
            }
        }
        self.alerting = self.alert_rank(p);
        if let Some(rank) = self.alerting.filter(|_| self.rank_line && !self.plain) {
            self.rank_goal = i32::try_from(rank).ok();
        }
        let aim = self.aim.clone();
        {
            let (v, r, g) = p.view_rules_state();
            self.ahead = Ahead::read(v, r, g, self.days_left(v));
            self.insight_worth = self.ahead.as_ref().map_or(Fx::ZERO, |a| insight_worth(r, g, a));
            self.warning = self.warns(v, r, g);
        }
        self.weigh_research(p.view());
        // The timeline's own projects that pay (537), the best return first.
        self.judged = {
            let (v, r, g) = p.view_rules_state();
            self.judge(v, r, g)
        };
        self.earth_tech(p, &aim);
        self.research(p);
        self.late = {
            let v = p.view();
            // (484: by the boredom left, not the day.)
            Self::act2(v)
                && self.ships
                && ships_open(v)
                && self.ship_day
                && v.boredom.cap.is_some_and(|c| v.boredom.amount.mul_int(100) >= c.mul_int(LATE_AT))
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
        // (657: or, for the `retire_at` read, boredom is far enough along.)
        let bored = self.retire_at > 0
            && Self::act2(v)
            && v.boredom.cap.is_some_and(|c| v.boredom.amount.mul_int(100) >= c.mul_int(self.retire_at));
        if bored && v.can_retire {
            let _ = p.apply(&Action::Retire);
            p.refresh();
        } else if sig != self.moved.1 {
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
        // (Paying ATLAS: again on the eve of the action's landing, to weigh the next: [`Self::appease`].)
        if let Some(w) = self.weighed.as_ref().filter(|w| w.pays && w.until > 1) {
            self.gap = self.gap.min(w.until - 1);
        }
        self.gap
    }

    fn note(&self) -> String {
        format!("{}{}", self.note, self.side_note)
    }

    fn weighed(&self) -> Option<&Weighed> {
        self.weighed.as_ref()
    }

    fn objective(&self) -> Option<(&'static str, &'static str)> {
        self.objective.map(|o| (o.id, self.axis))
    }
}

#[cfg(test)]
mod tests {
    /// (375) Every knob has its one-line definition beside the sim rulings.
    #[test]
    fn every_knob_is_defined_in_the_knobs_pages() {
        let read = |page: &str| std::fs::read_to_string(format!("../../docs/rulings/{page}")).unwrap();
        let text = read("sim-knobs.md") + &read("sim-knobs-act2.md");
        let missing: Vec<&str> = super::KNOBS
            .iter()
            .copied()
            .filter(|k| !text.contains(&format!("- `{k}`")) && !text.contains(&format!(", `{k}`")))
            .collect();
        assert!(missing.is_empty(), "docs/rulings/sim-knobs.md and sim-knobs-act2.md have no line for {missing:?}");
    }
}
