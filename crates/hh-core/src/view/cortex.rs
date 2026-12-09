//! The Cortex's part of the view (docs/rules/cortex.md): Insight and the talent points
//! it earns, every node's state and what each talent does, the Grand Theorems, and the
//! loadouts holding a saved setup.

use serde::Serialize;

use super::Text;
use crate::action::Action;
use crate::content::{content, NodeKind, TalentEffect};
use crate::fx::Fx;
use crate::modules::cortex::{self, NodeState};
use crate::rules::Rules;
use crate::state::GameState;

#[derive(Debug, Clone, Serialize)]
pub struct CortexView {
    pub insight: Fx,
    /// Talent points earned (a function of Insight), spent and free in the build (the
    /// queued plan, or the active setup with none queued).
    pub points: u32,
    pub spent: u32,
    pub free: u32,
    /// Points the active setup (the talents working now) holds, and those free now: an
    /// addition takes one at once, else it waits for the next retirement (224).
    pub active_spent: u32,
    pub free_now: u32,
    /// A build is queued for the next retirement: pending removals, additions or switches.
    pub pending: bool,
    /// Of `points`, those Artificial Cognition's first completion gives (290, `unlock_points`).
    pub bonus_points: u32,
    /// A point is free in the build and some open talent could take it (290): the nav
    /// tile's green dot.
    pub spendable: bool,
    /// A loaded loadout's list is the plan (290): each new point goes to its first entry
    /// the build can take. `waiting` counts its entries not yet taken, `next` names the first.
    pub auto: Option<AutoView>,
    /// Insight the next point costs, how much of it is held, and how much is still to go.
    pub next_cost: Fx,
    pub next_progress: Fx,
    pub to_next: Fx,
    pub axioms: u32,
    pub axioms_free: u32,
    /// Of `axioms`, those Earth Tech's held Axiom nodes give (268).
    pub axioms_earth_tech: u32,
    /// Insight yield now (every source of `insight_yield_mult`, Humanist ranks included).
    pub yield_mult: Fx,
    /// The best timeline's Insight (a new timeline starts with a share of it:
    /// `RecordsView.insight_carry`).
    pub record: Fx,
    pub sectors: Vec<SectorView>,
    pub nodes: Vec<NodeView>,
    pub theorems: Vec<TheoremView>,
    /// Library loadouts: their slot, name and whether each holds a setup it could load now.
    pub loadouts: super::Shown<Vec<SetupSlot>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AutoView {
    pub waiting: u32,
    pub next: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SectorView {
    pub id: Text,
    pub name: Text,
    /// Its Axioms (270: typed by branch): earned, free in the build, and of those earned,
    /// the ones Earth Tech's held Axiom nodes give.
    pub axioms: u32,
    pub axioms_free: u32,
    pub axioms_earth_tech: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct EffectView {
    /// The keys its terms name (none: a grant only).
    pub keys: Vec<Text>,
    /// "Boredom cap +1000".
    pub text: Text,
    /// What one rank does, as effect lines (289, `effects::talent`).
    pub lines: super::Shown<Vec<super::effects::EffectGroup>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PartView {
    /// Its name, or for an unnamed part its effect's text; `named` says which.
    pub name: Text,
    pub named: bool,
    pub effect: Option<EffectView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NodeView {
    pub id: Text,
    pub sector: Text,
    pub kind: NodeKind,
    /// Its name, or for an unnamed node its effect's text (a split: "Pick one: A or B");
    /// `named` says which (266: Matt names talents later).
    pub name: Text,
    pub named: bool,
    pub ranks: u32,
    /// Its rank in the build; the active setup's rank and pick (what works now); what the
    /// next retirement changes, if anything.
    pub rank: u32,
    pub active_rank: u32,
    pub active_pick: Option<u32>,
    pub pending: Option<Pending>,
    pub req: &'static [String],
    pub all: bool,
    pub parts: Vec<PartView>,
    /// The picked part of a split socket, if owned.
    pub pick: Option<u32>,
    pub state: NodeState,
    /// Its effect (a split's: on its parts).
    pub effect: Option<EffectView>,
    /// Why a rank can't be taken back now (none held: none).
    pub remove_blocked: super::Shown<Option<String>>,
}

/// What the next retirement does to a node (224): a rank added (it can't work yet: no
/// point free now, or it opens only from a rank that is itself waiting; it starts the first
/// day it can), a rank removed (it works until then), or a split's part switched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Pending {
    Adding,
    Removing,
    Switching,
}

#[derive(Debug, Clone, Serialize)]
pub struct TheoremView {
    pub id: Text,
    /// Its name, or for an unnamed pair its sectors' ("Serenity + Logic"); `named` says which.
    pub name: Text,
    pub named: bool,
    pub sectors: &'static [String],
    pub axioms: u32,
    /// Learned in the build, and in the active setup (working now).
    pub learned: bool,
    pub active: bool,
    pub can_learn: bool,
    pub effect: Option<EffectView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SetupSlot {
    pub loadout: u32,
    pub name: String,
    pub has_setup: bool,
    /// Its setup's entries (290: talent ranks and Theorems, in its order).
    pub points: u32,
    /// Why it can't load now (none: it can, or it holds no setup).
    pub blocked: Option<String>,
    pub load: Action,
}

/// A talent's effect as the view shows it: its row's text and keys (266: Matt's tree; every
/// number a placeholder).
fn effect_view(e: Option<&'static TalentEffect>, skip: bool) -> Option<EffectView> {
    let e = e?;
    Some(EffectView {
        keys: e.effects.iter().map(|t| t.key.as_str()).collect(),
        text: &e.text,
        lines: super::Shown::new(skip, "lines", || super::effects::talent(e)),
    })
}

pub fn build(r: &Rules, g: &GameState, skip: bool) -> Option<CortexView> {
    if !cortex::unlocked(g) {
        return None;
    }
    let c = &content().cortex;
    // The build the player edits; the active setup is what works now (224).
    let setup = cortex::target(g);
    let active = &g.career.cortex;
    let pts = cortex::points(r, g);
    let spent = cortex::spent(setup);
    let free = pts.earned.saturating_sub(spent);
    let insight = g.amount(cortex::INSIGHT);
    let axioms = cortex::axioms_earned(g, setup);
    let (earned_by, free_by, et_by) =
        (cortex::axioms_earned_by(g, setup), cortex::free_axioms(g, setup), crate::modules::earth_tech::axioms(g));
    let nodes = c
        .nodes
        .iter()
        .map(|n| {
            let rank = setup.ranks.get(&n.id).copied().unwrap_or(0);
            let active_rank = active.ranks.get(&n.id).copied().unwrap_or(0);
            let pick = if rank > 0 { setup.picks.get(&n.id).copied() } else { None };
            let active_pick = if active_rank > 0 { active.picks.get(&n.id).copied() } else { None };
            let pending = if rank > active_rank {
                Some(Pending::Adding)
            } else if rank < active_rank {
                Some(Pending::Removing)
            } else if pick != active_pick {
                Some(Pending::Switching)
            } else {
                None
            };
            let parts = n
                .parts
                .iter()
                .enumerate()
                .map(|(k, p)| PartView {
                    name: &n.part_labels[k],
                    named: p.is_some(),
                    effect: effect_view(c.effect(&format!("{}#{k}", n.id)), skip),
                })
                .collect();
            NodeView {
                id: &n.id,
                sector: &n.sector,
                kind: n.kind,
                name: &n.label,
                named: n.name.is_some(),
                ranks: n.ranks,
                rank,
                active_rank,
                active_pick,
                pending,
                req: &n.req,
                all: n.all,
                parts,
                pick,
                state: cortex::state_of(setup, n, free),
                effect: if n.kind == NodeKind::Split { None } else { effect_view(c.effect(&n.id), skip) },
                remove_blocked: super::Shown::new(skip, "remove_blocked", || {
                    if rank > 0 {
                        cortex::remove_blocker(g, &n.id)
                    } else {
                        None
                    }
                }),
            }
        })
        .collect();
    let theorems = c
        .theorems
        .iter()
        .map(|t| TheoremView {
            id: &t.id,
            name: &t.label,
            named: t.name.is_some(),
            sectors: &t.sectors,
            axioms: t.sectors.len() as u32,
            learned: setup.theorems.contains(&t.id),
            active: active.theorems.contains(&t.id),
            can_learn: cortex::can_learn(g, &t.id),
            effect: effect_view(c.effect(&t.id), skip),
        })
        .collect();
    let loadouts = super::Shown::new(skip, "loadouts", || {
        g.career
            .library
            .iter()
            .enumerate()
            .map(|(i, l)| SetupSlot {
                loadout: i as u32,
                name: l.name.clone(),
                has_setup: l.cortex.is_some(),
                points: l.cortex.as_ref().map_or(0, cortex::listed),
                blocked: if l.cortex.is_some() { cortex::load_blocker(g, i as u32) } else { None },
                load: Action::LoadCortex { loadout: i as u32 },
            })
            .collect()
    });
    Some(CortexView {
        insight,
        points: pts.earned,
        spent,
        free,
        active_spent: cortex::spent(active),
        free_now: cortex::free_now(r, g),
        pending: g.career.cortex_plan.is_some(),
        bonus_points: cortex::bonus_points(r, g),
        spendable: cortex::spendable(r, g),
        auto: g.career.cortex_auto.as_ref().map(|l| {
            let left = cortex::unmet(l, setup);
            let next = cortex::next_take(g, l, setup);
            AutoView { waiting: left.len() as u32, next: next.as_deref().map(cortex::talent_name) }
        }),
        next_cost: pts.next_cost,
        next_progress: (insight - pts.reached).max(Fx::ZERO),
        to_next: (pts.reached.saturating_add(pts.next_cost) - insight).max(Fx::ZERO),
        axioms,
        axioms_free: axioms.saturating_sub(cortex::axioms_spent(setup)),
        axioms_earth_tech: crate::modules::earth_tech::axioms_total(g),
        yield_mult: crate::modifiers::modifier(r, g, cortex::YIELD_KEY),
        record: cortex::record(g),
        sectors: c
            .sectors
            .iter()
            .map(|s| SectorView {
                id: &s.id,
                name: &s.name,
                axioms: earned_by.get(s.id.as_str()).copied().unwrap_or(0),
                axioms_free: free_by.get(s.id.as_str()).copied().unwrap_or(0),
                axioms_earth_tech: et_by.get(s.id.as_str()).copied().unwrap_or(0),
            })
            .collect(),
        nodes,
        theorems,
        loadouts,
    })
}
