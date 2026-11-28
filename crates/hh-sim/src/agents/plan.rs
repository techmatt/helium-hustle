//! Plans (Matt, 2026-11-28; 147): *what to do* as data, apart from *how to play it*.
//! A [`Plan`] is a list of phases, each keyed to a game landmark (a quest done, a
//! research bought, a project finished), never a fixed day, so a later act adds phases
//! and fields, not agent code. The author plays whatever phase is current
//! ([`Plan::apply`] sets its [`Directives`] at each look): the plan-runner. The best
//! plan of each tier comes from `hh-sim search` (`crate::search`) and is committed per
//! rules revision in `configs/sim/plans/` ([`PLANS`]).

use std::collections::BTreeMap;

use hh_core::View;
use serde::{Deserialize, Serialize};

use super::author::Directives;

/// The plan file for today's rules revision: each tier's best plan, the search's seeds.
pub const PLANS: &str = include_str!("../../../../configs/sim/plans/rules52.json");
pub const PLANS_PATH: &str = "configs/sim/plans/rules52.json";

/// A plan: phases in order; the current phase is the last whose landmark is met.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    pub phases: Vec<Phase>,
}

/// One phase's choices. Every field but `from` is optional: unset, the author's own
/// rule (an empty plan plays as the plain author).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Phase {
    /// The landmark that starts it: `start`, `quest:<id>` (completed, career-wide),
    /// `research:<id>` (bought this run) or `project:<id>` (completed, career-wide).
    pub from: String,
    /// Research Labs owned before anything else is bought (when to start science).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub labs: u32,
    /// The opening build order: buildings owned before anything else is bought,
    /// `[id, count]` in order (the first short one is the target), after the labs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub build: Vec<(String, u32)>,
    /// Research priority: bought in this order before the author's own list.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub research: Vec<String>,
    /// Banking targets: these projects' unpaid credits and regolith are kept on hand
    /// (nothing bought below them) until one of them opens.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bank: Vec<String>,
    /// Project choice and order: funded side by side at the caps while open.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fund: Vec<String>,
    /// Funding rate: credits kept back from the side-by-side projects (none: all on
    /// hand, at the caps).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reserve: Option<u32>,
    /// Pad and market allocation: extra pads on distinct goods, the market program from
    /// two free processors, the main program last.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diversify: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub market: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub main_last: Option<bool>,
    /// Pausing the buildings that eat what the target is short of (the author's
    /// `pause`): pausing frees energy, which flips the builder's energy check, so a
    /// paused look and the next can each pick another target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pause: Option<bool>,
    /// Hold boredom down with Dream.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sustain: Option<bool>,
    /// The retirement trigger: `hold` plays the run on (no stale retirement);
    /// `stale_days`, the days with nothing bought before a chosen retirement.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hold: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stale_days: Option<u64>,
}

fn is_zero(x: &u32) -> bool {
    *x == 0
}

/// Whether a landmark is met in the view.
pub fn met(v: &View, landmark: &str) -> bool {
    match landmark.split_once(':') {
        None => landmark == "start",
        Some(("quest", id)) => v.completed_quests.contains(&id),
        Some(("research", id)) => v.research.iter().any(|r| r.id == id && r.done),
        Some(("project", id)) => v.projects.iter().any(|p| p.id == id && p.completed),
        Some(_) => false,
    }
}

impl Plan {
    /// The current phase's index (none for an empty plan).
    pub fn phase(&self, v: &View) -> Option<usize> {
        (0..self.phases.len()).rev().find(|&i| met(v, &self.phases[i].from))
    }

    /// Sets the phase's fields on `dir`; returns the stale-run days it sets. Switches
    /// the phase leaves unset keep `dir`'s (the author's own, or the oracle's).
    pub fn apply(&self, v: &View, dir: &mut Directives) -> Option<u64> {
        let i = self.phase(v)?;
        let ph = &self.phases[i];
        dir.labs = ph.labs;
        dir.build = ph.build.clone();
        dir.reserve = ph.reserve;
        dir.first_research = ph.research.clone();
        dir.bank_for = ph.bank.clone();
        dir.side_by_side = ph.fund.clone();
        // A searched plan is a run-1 plan (the search scores run 1): its hold keeps run 1
        // alone, and later runs retire by the author's own rule.
        dir.hold = ph.hold && v.run == 1;
        dir.diversify = ph.diversify.unwrap_or(dir.diversify);
        dir.market = ph.market.unwrap_or(dir.market);
        dir.main_last = ph.main_last.unwrap_or(dir.main_last);
        dir.sustain = ph.sustain.unwrap_or(dir.sustain);
        dir.pause = ph.pause;
        ph.stale_days
    }

    /// A one-line label, for notes.
    pub fn label(&self, v: &View) -> String {
        self.phase(v).map_or("-".into(), |i| format!("phase {i} ({})", self.phases[i].from))
    }
}

/// A plan file: the rules revision it was searched on, each tier's plan, and the
/// starting points the search was seeded with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanFile {
    pub rules_revision: u32,
    #[serde(default)]
    pub note: String,
    /// How the tiers' plans were found (`hh-sim search`'s settings and scores).
    #[serde(default)]
    pub search: serde_json::Value,
    pub tiers: BTreeMap<String, Plan>,
    /// Starting points: `matt146` (from Matt's first career, an existence proof) and
    /// `hand` (the hand-tuned committed behaviour, 131).
    #[serde(default)]
    pub seeds: BTreeMap<String, Plan>,
}

impl PlanFile {
    pub fn parse(text: &str) -> Result<PlanFile, String> {
        serde_json::from_str(text).map_err(|e| format!("plan file: {e}"))
    }

    /// The built-in file's plan named `name`: a tier, else a seed.
    pub fn named(name: &str) -> Result<Plan, String> {
        let f = PlanFile::parse(PLANS)?;
        f.tiers
            .get(name)
            .or_else(|| f.seeds.get(name))
            .cloned()
            .ok_or_else(|| format!("plan {name:?} not in {PLANS_PATH} (tiers: {})", f.tiers.keys().cloned().collect::<Vec<_>>().join(", ")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The committed plan file parses and names the tiers the players load.
    #[test]
    fn the_plan_file_parses() {
        let f = PlanFile::parse(PLANS).unwrap();
        for t in ["skilled", "medium"] {
            assert!(f.tiers.contains_key(t), "tier {t}");
        }
        for p in f.tiers.values().chain(f.seeds.values()) {
            for ph in &p.phases {
                let ok = ph.from == "start" || ["quest:", "research:", "project:"].iter().any(|k| ph.from.starts_with(k));
                assert!(ok, "landmark {:?}", ph.from);
            }
        }
    }
}
