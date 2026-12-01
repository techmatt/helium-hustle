//! Plans (Matt, 2026-11-28; 147): *what to do* as data, apart from *how to play it*.
//! A [`Plan`] is a list of phases, each keyed to a game landmark (a quest done, a
//! research bought, a project finished), never a fixed day, so a later act adds phases
//! and fields, not agent code. The author plays whatever phase is current
//! ([`Plan::apply`] sets its [`Directives`] at each look): the plan-runner. The best
//! plan of each tier comes from `hh-sim search` (`crate::search`) and is committed per
//! rules revision in `configs/sim/plans/` ([`PLANS_PATH`], read at run time).

use std::collections::BTreeMap;

use hh_core::View;
use serde::{Deserialize, Serialize};

use super::author::Directives;

/// The plan file for today's rules revision: each tier's best plan, the search's seeds.
/// Native builds read it at run time ([`plans_text`]: a written plan plays with no
/// rebuild); wasm has no files and builds it in.
pub const PLANS_PATH: &str = "configs/sim/plans/rules63.json";
#[cfg(target_arch = "wasm32")]
const BUILT_IN: &str = include_str!("../../../../configs/sim/plans/rules63.json");

/// The skilled player's plan (`plan=econ_arc`; 189, the skilled tier since 191): the
/// three-run arc, hand-written, built in (native and wasm play the committed file).
pub const ECON_ARC: &str = "econ_arc";
const ECON_ARC_JSON: &str = include_str!("../../../../configs/sim/plans/econ_arc.json");

/// [`ECON_ARC`]'s plan.
pub fn econ_arc() -> Result<Plan, String> {
    serde_json::from_str(ECON_ARC_JSON).map_err(|e| format!("plan={ECON_ARC}: {e}"))
}

/// The plan file's text as it is on disk now (native: from the repo root, else from
/// this crate's checkout, as tests run; wasm: the built-in copy). Uncached: the search
/// rereads it after each write.
pub fn read_plans() -> Result<String, String> {
    #[cfg(target_arch = "wasm32")]
    {
        Ok(BUILT_IN.to_string())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path = plans_file();
        std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
    }
}

/// Where the plan file is on disk (native): [`PLANS_PATH`] from the working directory
/// (the repo root), else from this crate's checkout (tests run in the crate). A search's
/// `--write` writes back to the same path it read. (Wasm reads the built-in copy and
/// writes nothing.)
pub fn plans_file() -> std::path::PathBuf {
    let here = std::path::Path::new(PLANS_PATH);
    if here.exists() {
        here.to_path_buf()
    } else {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(PLANS_PATH)
    }
}

/// The plan file's text, read once a process (the players' plans).
pub fn plans_text() -> Result<&'static str, String> {
    static TEXT: std::sync::OnceLock<Result<String, String>> = std::sync::OnceLock::new();
    TEXT.get_or_init(read_plans).as_deref().map_err(Clone::clone)
}

/// A plan: phases in order; the current phase is the last whose landmark is met.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// An ideology axis played whole career (148): funded, its boredom tool used,
    /// its tagged buildings scored up, as the `commit` knob does; the plan's own
    /// phases replace 131's hard-wired run-1 rule (labs, bank, side-by-side funding).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub axis: Option<String>,
    /// The arc parameters the phases were compiled from (183, `search::arc`): a skilled
    /// axis plan's integers, kept so a later search starts from them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub arc: Vec<i64>,
    pub phases: Vec<Phase>,
}

/// One phase's choices. Every field but `from` is optional: unset, the author's own
/// rule (an empty plan plays as the plain author).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Phase {
    /// The landmark that starts it: `start`, `quest:<id>` (completed, career-wide),
    /// `research:<id>` (bought this run), `project:<id>` (completed, career-wide) or
    /// `building:<id>:<n>` (n owned this run) or `run:<n>` (run n or later, 180).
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
    /// Buying science (148): Buy Science for the next research wanted (the plan's
    /// list, then the Blueprints) from every credit on hand, ahead of the target's
    /// price; unset, only the Blueprints' science, from credits past that price.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub science: Option<bool>,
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
    /// `pause`). (The builder's energy check counts paused buildings as running, 148,
    /// so a pause no longer flips the target.)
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
    /// Retire as soon as the run can (180: Act 1's three-run arc, run 2 retiring at rank 5,
    /// its 1.6 phase's).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub retire: bool,
    /// Skip build-order entries that make no progress instead of stalling on them (183:
    /// the arc plans' targets, `search::arc`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub skip: bool,
    /// An arc plan's run-3 circuits chain (186, `search::arc`): its `research` before
    /// Fund's and the axis tool's (Propellant Synthesis waited behind them to day 700, the
    /// Fabricators without ice), and with `skip` a stalled entry deferred to the order's
    /// end once, then dropped alone, the building's later entries kept.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub chain: bool,
    /// The capstone's share of each resource's surplus, in percent (183).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub share: BTreeMap<String, u32>,
    /// A fixed script (189, the reference opening): only the build order and the research
    /// list are bought, nothing after them; no project is funded and no run retires stale.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub only: bool,
}

fn is_zero(x: &u32) -> bool {
    *x == 0
}

/// Whether a landmark is met in the view.
pub fn met(v: &View, landmark: &str) -> bool {
    // `a+b` (183): both met (an arc plan's run-2 phase, `run:2+<run 1's last landmark>`,
    // starts once run 2's opening has reached where run 1's last phase began).
    if let Some((a, b)) = landmark.split_once('+') {
        return met(v, a) && met(v, b);
    }
    match landmark.split_once(':') {
        None => landmark == "start",
        Some(("quest", id)) => v.completed_quests.contains(&id),
        Some(("research", id)) => v.research.iter().any(|r| r.id == id && r.done),
        Some(("project", id)) => v.projects.iter().any(|p| p.id == id && p.completed),
        // `building:<id>:<n>`: `n` owned this run (148: an opening's steps).
        Some(("building", rest)) => rest.rsplit_once(':').is_some_and(|(id, n)| {
            n.parse::<u32>().is_ok_and(|n| v.buildings.iter().any(|b| b.id == id && b.owned >= n))
        }),
        // `run:<n>`: this is run `n` or a later one (180: run 2's build-up before rank 5 and
        // run 3's Telescope, the three-run arc, docs/rulings/sim.md).
        Some(("run", n)) => n.parse::<u32>().is_ok_and(|n| v.run >= n),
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
        if let Some(axis) = &self.axis {
            dir.commit = Some(axis.clone());
            dir.axis = Some(axis.clone());
            if dir.fund_procs == 0 {
                dir.fund_procs = 2;
            }
        }
        dir.planned = true;
        let i = self.phase(v)?;
        let ph = &self.phases[i];
        dir.labs = ph.labs;
        dir.build = ph.build.clone();
        dir.reserve = ph.reserve;
        dir.first_research = ph.research.clone();
        dir.bank_for = ph.bank.clone();
        dir.side_by_side = ph.fund.clone();
        // `hold` keeps run 1 alone (most tiers' searches score run 1; 180's arc retires run
        // 2 by a phase's `retire`); later runs retire by the author's own rule.
        dir.hold = (ph.hold && v.run == 1) || ph.only;
        dir.only = ph.only;
        dir.diversify = ph.diversify.unwrap_or(dir.diversify);
        dir.market = ph.market.unwrap_or(dir.market);
        dir.main_last = ph.main_last.unwrap_or(dir.main_last);
        dir.sustain = ph.sustain.unwrap_or(dir.sustain);
        dir.retire_now = ph.retire;
        dir.pause = ph.pause;
        dir.buy_science = ph.science.unwrap_or(false);
        dir.skip = ph.skip;
        dir.chain = ph.chain;
        dir.capstone_share = ph.share.clone();
        // Run 1 alone, as `hold` (148): later runs retire by the player's own rule.
        ph.stale_days.filter(|_| v.run == 1)
    }

    /// The plan without phases a later phase of the same landmark shadows (never current:
    /// the last met wins), so two plans that play alike compare equal.
    pub fn normalized(mut self) -> Plan {
        let froms: Vec<String> = self.phases.iter().map(|p| p.from.clone()).collect();
        let mut i = 0;
        self.phases.retain(|p| {
            i += 1;
            !froms[i..].contains(&p.from)
        });
        self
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
    /// Starting points the search was seeded with (e.g. `matt146`, from Matt's first
    /// career, and `hand`, 131's committed behaviour); the file lists them all.
    #[serde(default)]
    pub seeds: BTreeMap<String, Plan>,
}

impl PlanFile {
    pub fn parse(text: &str) -> Result<PlanFile, String> {
        serde_json::from_str(text).map_err(|e| format!("plan file: {e}"))
    }

    /// The plan named `name`: a tier, else a seed.
    pub fn get(&self, name: &str) -> Option<&Plan> {
        self.tiers.get(name).or_else(|| self.seeds.get(name))
    }

    /// The plan file's plan named `name`: a tier, else a seed.
    pub fn named(name: &str) -> Result<Plan, String> {
        let f = PlanFile::parse(plans_text()?)?;
        f.get(name)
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
        let f = PlanFile::parse(plans_text().unwrap()).unwrap();
        for t in ["skilled", "medium"] {
            assert!(f.tiers.contains_key(t), "tier {t}");
        }
        for p in f.tiers.values().chain(f.seeds.values()) {
            assert_eq!(*p, p.clone().normalized(), "a shadowed phase in {:?}", p.note);
            for ph in &p.phases {
                let ok = ph.from == "start" || ["quest:", "research:", "project:", "building:", "run:"].iter().any(|k| ph.from.starts_with(k));
                assert!(ok, "landmark {:?}", ph.from);
            }
        }
    }
}
