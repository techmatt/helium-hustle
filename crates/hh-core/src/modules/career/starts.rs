//! What a new run starts with, and where each part comes from (489, the Retirement page's
//! "Your next base will start with…"). `career::new_run_noted` writes a [`Ledger`] as it sets
//! the run up, each step's additions read off the state, so the list can't drift from what the
//! run gets. Display only: play keeps no ledger, and no rule reads one.

use std::collections::{BTreeMap, BTreeSet};

use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::GameState;

/// What a part is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Resource,
    /// Copies of a building.
    Building,
    /// A research item bought (amount 1).
    Research,
    /// An ideology axis's score.
    Ideology,
    /// A saved program loaded on Program A (amount 1).
    Program,
}

/// Where a part comes from.
#[derive(Debug, Clone, PartialEq)]
pub enum Origin {
    /// The config's: every run has it.
    EveryRun,
    /// The ended run's own, kept.
    Kept,
    /// The career's best run's credits.
    BestRun,
    /// The credits Act 1's end counts as a best run (`act1_best_run_credits`), while no run has
    /// beaten them.
    Act1End,
    /// A completed project.
    Project(&'static str),
    /// A completed quest, or another event seen.
    Event(&'static str),
    /// A wave achievement (a later timeline's first run).
    Wave,
    /// A modifier's live sources, by its key.
    Modifier(&'static str),
    /// A start-of-run talent, by its id.
    Talent(String),
    /// Talents queued for the retirement, starting with the run.
    QueuedTalents,
    /// Processors, from the buildings the run starts with.
    Buildings,
    /// What a super timeline carries over.
    SuperTimeline,
    /// The startup program setting.
    Startup,
    /// Research bought for good (`research::flag_held`): every run has it.
    ForGood,
}

/// `amount` of `id`, from `origin`.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub kind: Kind,
    pub id: String,
    pub amount: Fx,
    pub origin: Origin,
}

/// The run as a step left it.
#[derive(Default)]
struct Seen {
    resources: BTreeMap<String, Fx>,
    buildings: BTreeMap<String, u32>,
    research: BTreeSet<String>,
    ideology: BTreeMap<String, Fx>,
}

impl Seen {
    fn of(g: &GameState) -> Seen {
        Seen {
            resources: g.run.resources.clone(),
            buildings: g.run.buildings.iter().map(|(id, h)| (id.clone(), h.owned)).collect(),
            research: g.run.research.iter().cloned().collect(),
            ideology: g.run.ideology.clone(),
        }
    }
}

/// The parts of a new run, in the order it gets them.
#[derive(Default)]
pub struct Ledger {
    pub parts: Vec<Part>,
    seen: Seen,
}

impl Ledger {
    /// Everything the run has gained since the last note came from `origin`.
    pub(super) fn note(&mut self, g: &GameState, origin: Origin) {
        let now = Seen::of(g);
        let was = std::mem::take(&mut self.seen);
        let mut put = |kind, id: &str, amount: Fx| {
            if amount != Fx::ZERO {
                self.parts.push(Part { kind, id: id.to_string(), amount, origin: origin.clone() });
            }
        };
        for (id, &v) in &now.resources {
            put(Kind::Resource, id, v - was.resources.get(id).copied().unwrap_or(Fx::ZERO));
        }
        for (id, &n) in &now.buildings {
            let had = was.buildings.get(id).copied().unwrap_or(0);
            put(Kind::Building, id, Fx::from_int(i64::from(n) - i64::from(had)));
        }
        for id in now.research.difference(&was.research) {
            put(Kind::Research, id, Fx::ONE);
        }
        for (id, &v) in &now.ideology {
            put(Kind::Ideology, id, v - was.ideology.get(id).copied().unwrap_or(Fx::ZERO));
        }
        self.seen = now;
    }

    /// `economy::refresh` has set the processors: each talent's (`processors_add`), and the
    /// starting buildings' for the rest.
    pub(super) fn note_processors(&mut self, g: &GameState) {
        let id = crate::modules::economy::PROCESSORS;
        crate::modules::cortex::parts(g, "processors_add", |talent, amount| {
            let had = crate::state::slot(&mut self.seen.resources, id);
            *had += amount;
            let origin = Origin::Talent(talent.to_string());
            self.parts.push(Part { kind: Kind::Resource, id: id.to_string(), amount, origin });
        });
        self.note(g, Origin::Buildings);
    }

    /// The startup program, once loaded: its loadout's name.
    pub(super) fn note_program(&mut self, name: &str) {
        self.parts.push(Part { kind: Kind::Program, id: name.to_string(), amount: Fx::ONE, origin: Origin::Startup });
    }
}

/// What the next run would start with if this one retired now: the real retirement
/// (`career::retire_as`, its gap played), on a copy.
pub fn next(r: &Rules, g: &GameState) -> Vec<Part> {
    let mut h = g.clone();
    let mut ledger = Ledger::default();
    super::retire_noted(r, &mut h, super::Ending::Chosen, Some(&mut ledger));
    // Research bought for good is the career's, never the run's.
    let kept = crate::content::content().research.iter();
    ledger.parts.extend(
        kept.filter(|x| crate::modules::research::flag_held(&h, x) && !h.run.research.contains(&x.id)).map(|x| Part {
            kind: Kind::Research,
            id: x.id.clone(),
            amount: Fx::ONE,
            origin: Origin::ForGood,
        }),
    );
    ledger.parts
}
