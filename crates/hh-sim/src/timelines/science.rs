//! 498's read for `hh-sim timelines`: where a timeline's science comes from and goes to, what
//! each run researches and when, and the full pad launches with the boredom they remove.
//!
//! Science is read off the day's flows, by source: buildings, programs (Theorize, told by the
//! boredom it relieved; the rest is Buy Science, and what a talent adds to Introspect), and the rest (the core's own, projects, scouts). The funnel's share
//! is in what was made and again in `sent`. A run's days are noted at the look after them, so
//! research bought between two days carries the day it was first held on.

use std::collections::{BTreeMap, BTreeSet};

use hh_core::content::content;
use hh_core::modules::{cortex, earth_tech, programs, research, shipments};
use hh_core::state::GameState;
use hh_core::{Fx, Rules};
use serde::Serialize;

#[derive(Debug, Clone, Default, Serialize)]
pub struct ScienceRead {
    /// Science made by buildings, by Theorize, by the other commands (Buy Science) and by every other source.
    pub labs: Fx,
    pub theorized: Fx,
    pub bought: Fx,
    pub other: Fx,
    /// Of it, what the funnel sent to Earth Tech.
    pub sent: Fx,
    /// Science paid for research, at each item's price when it was first held.
    pub researched: Fx,
    /// Per item: the runs that bought it and the run days they first held it on, summed.
    pub items: BTreeMap<String, (u32, u64)>,
    /// Runs begun in the timeline (each counted on its first day read).
    pub runs: u32,
    /// Full pad launches that removed boredom (the talent's), and the boredom they removed.
    pub eased: u32,
    pub eased_boredom: Fx,
    /// Boredom Dream and Theorize removed (575).
    pub relieved: Fx,
    /// The most Research Labs owned at once.
    pub labs_peak: u32,
}

#[derive(Default)]
pub struct Tracker {
    read: ScienceRead,
    run: Option<(u32, Option<u32>)>,
    had: BTreeSet<String>,
    paid: u32,
}

impl Tracker {
    /// After a tick. `counted`: the tick is in a timeline the read counts.
    pub fn day(&mut self, r: &Rules, g: &GameState, counted: bool) {
        let run = (g.career.run_number, g.saga.timeline.as_ref().map(|t| t.number));
        let new_run = self.run.replace(run) != Some(run);
        if new_run {
            // What a run starts with (a project's gift) is not bought.
            self.had = g.run.research.iter().cloned().collect();
        }
        if !counted {
            return;
        }
        let paid = std::mem::replace(&mut self.paid, g.run.stats.research_completed) != g.run.stats.research_completed;
        let s = &mut self.read;
        s.runs += u32::from(new_run);
        let mut today = Fx::ZERO;
        if let Some(by) = g.run.today.flows.get("science") {
            for (src, f) in by {
                if src == earth_tech::FUNNEL_SOURCE {
                    s.sent += f.consumed;
                } else if src.starts_with("building:") {
                    s.labs += f.produced;
                } else if src.starts_with("program:") {
                    s.bought += f.produced;
                    today += f.produced;
                } else {
                    s.other += f.produced;
                }
            }
        }
        if let Some(by) = g.run.today.flows.get("boredom") {
            for f in ["command:dream", "command:theorize"].iter().filter_map(|c| by.get(*c)) {
                s.relieved += f.consumed;
            }
        }
        // (Steps are the day's relief over a step's; a step that found less boredom than it relieves goes
        // uncounted, and is in `bought`.)
        if let Some(c) = content().command("theorize") {
            let each = -programs::boredom_effect(r, g, c);
            let relieved = g.run.today.flows.get("boredom").and_then(|by| by.get("command:theorize"));
            // (499: a run's science with its bonuses, as the day ends.)
            let a_run = programs::flows(r, g, c).1.get("science").copied();
            if let (Some(f), Some(n)) = (relieved.filter(|_| each > Fx::ZERO), a_run) {
                let made = (f.consumed / each * n).min(today);
                s.bought -= made;
                s.theorized += made;
            }
        }
        if let Some(f) = g.run.today.flows.get("boredom").and_then(|by| by.get(shipments::FULL_LAUNCH_SOURCE)) {
            // (The day's launches together; one that found less boredom than its cut counts whole.)
            let cut = cortex::bonus(g, "pad_launch_boredom_cut").max(Fx::ONE);
            s.eased += u32::try_from((f.consumed / cut).ceil_int()).unwrap_or(0);
            s.eased_boredom += f.consumed;
        }
        s.labs_peak = s.labs_peak.max(g.run.buildings.get("research_lab").map_or(0, |b| b.owned));
        if self.had.len() != g.run.research.len() {
            for id in &g.run.research {
                // (A project's gift is not bought.)
                if !paid || self.had.contains(id) {
                    continue;
                }
                if let Some(item) = content().research.iter().find(|x| x.id == *id) {
                    s.researched += research::price(r, g, item);
                }
                let e = s.items.entry(id.clone()).or_default();
                e.0 += 1;
                e.1 += g.run.day;
            }
            self.had = g.run.research.iter().cloned().collect();
        }
    }

    /// The timeline's read so far, cleared for the next.
    pub fn take(&mut self) -> ScienceRead {
        std::mem::take(&mut self.read)
    }

    /// Drops what was read so far (timeline 1 starts at the reveal).
    pub fn clear(&mut self) {
        self.read = ScienceRead::default();
    }
}
