//! The Cortex's part of the view (docs/rules/cortex.md): Insight and the talent points
//! it earns, every node's state and what each talent does (its placeholder effect), the
//! Grand Theorems, and the loadouts holding a saved setup.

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
    /// Insight the next point costs, how much of it is held, and how much is still to go.
    pub next_cost: Fx,
    pub next_progress: Fx,
    pub to_next: Fx,
    pub axioms: u32,
    pub axioms_free: u32,
    /// Insight yield now (every source of `insight_yield_mult`, Humanist ranks included).
    pub yield_mult: Fx,
    /// Fraction of the best timeline's Insight a new timeline starts with, and that record.
    pub timeline_carry: Fx,
    pub record: Fx,
    pub sectors: Vec<SectorView>,
    pub nodes: Vec<NodeView>,
    pub theorems: Vec<TheoremView>,
    /// Library loadouts: their slot, name and whether each holds a setup it could load now.
    pub loadouts: Vec<SetupSlot>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SectorView {
    pub id: Text,
    pub name: Text,
}

#[derive(Debug, Clone, Serialize)]
pub struct EffectView {
    pub key: Text,
    /// Per rank, signed (0.05: +5%).
    pub per_rank: Fx,
    /// "+5% Insight per rank (placeholder)".
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PartView {
    pub name: Text,
    pub effect: Option<EffectView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NodeView {
    pub id: Text,
    pub sector: Text,
    pub kind: NodeKind,
    pub name: Text,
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
    pub beat: Option<Text>,
    pub state: NodeState,
    /// Its effect (a split's: on its parts).
    pub effect: Option<EffectView>,
    /// Why a rank can't be taken back now (none held: none).
    pub remove_blocked: Option<String>,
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
    pub name: Text,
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
    /// Its setup's points.
    pub points: u32,
    /// Why it can't load now (none: it can, or it holds no setup).
    pub blocked: Option<String>,
    pub load: Action,
}

/// What a key's placeholder effect reads as.
fn stat(key: &str) -> &'static str {
    match key {
        "insight_yield_mult" => "Insight",
        "boredom_growth_mult" => "boredom growth",
        "solar_output_mult" => "Solar Panel energy",
        "science_output_mult" => "Research Lab science",
        "shipment_credit_mult" => "launch pay",
        _ => "a multiplier",
    }
}

fn effect_view(e: Option<&'static TalentEffect>, ranks: u32) -> Option<EffectView> {
    let e = e?;
    let pct = e.per_rank.mul_int(100);
    let sign = if pct.is_negative() { "" } else { "+" };
    let per = if ranks > 1 { " per rank" } else { "" };
    let num = pct.to_string();
    let num = num.trim_end_matches('0').trim_end_matches('.');
    // A start-of-run talent's grant (224): "+50 Credits, ... now and at every run's start".
    let grant = if e.grant.is_empty() {
        String::new()
    } else {
        let c = content();
        let items: Vec<String> = e
            .grant
            .iter()
            .map(|(res, v)| format!("+{} {}", super::projects::two_places(*v), c.resource(res).map_or(res.as_str(), |x| x.name.as_str())))
            .collect();
        format!("; {}{per}, now and at every run's start", items.join(", "))
    };
    Some(EffectView {
        key: &e.key,
        per_rank: e.per_rank,
        text: format!("{sign}{num}% {}{per}{grant} (placeholder)", stat(&e.key)),
    })
}

pub fn build(r: &Rules, g: &GameState) -> Option<CortexView> {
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
    let axioms = cortex::axioms_earned(setup);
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
                .map(|(k, p)| PartView { name: p, effect: effect_view(c.effect(&format!("{}#{k}", n.id)), 1) })
                .collect();
            NodeView {
                id: &n.id,
                sector: &n.sector,
                kind: n.kind,
                name: &n.name,
                ranks: n.ranks,
                rank,
                active_rank,
                active_pick,
                pending,
                req: &n.req,
                all: n.all,
                parts,
                pick,
                beat: n.beat.as_deref(),
                state: cortex::state_of(setup, n, free),
                effect: if n.kind == NodeKind::Split { None } else { effect_view(c.effect(&n.id), n.ranks) },
                remove_blocked: if rank > 0 { cortex::remove_blocker(g, &n.id) } else { None },
            }
        })
        .collect();
    let theorems = c
        .theorems
        .iter()
        .map(|t| TheoremView {
            id: &t.id,
            name: &t.name,
            sectors: &t.sectors,
            axioms: t.axioms,
            learned: setup.theorems.contains(&t.id),
            active: active.theorems.contains(&t.id),
            can_learn: cortex::learn_blocker(g, &t.id).is_none(),
            effect: effect_view(c.effect(&t.id), 1),
        })
        .collect();
    let loadouts = g
        .career
        .library
        .iter()
        .enumerate()
        .map(|(i, l)| SetupSlot {
            loadout: i as u32,
            name: l.name.clone(),
            has_setup: l.cortex.is_some(),
            points: l.cortex.as_ref().map_or(0, cortex::spent),
            blocked: if l.cortex.is_some() { cortex::load_blocker(r, g, i as u32) } else { None },
            load: Action::LoadCortex { loadout: i as u32 },
        })
        .collect();
    Some(CortexView {
        insight,
        points: pts.earned,
        spent,
        free,
        active_spent: cortex::spent(active),
        free_now: cortex::free_now(r, g),
        pending: g.career.cortex_plan.is_some(),
        next_cost: pts.next_cost,
        next_progress: (insight - pts.reached).max(Fx::ZERO),
        to_next: (pts.reached.saturating_add(pts.next_cost) - insight).max(Fx::ZERO),
        axioms,
        axioms_free: axioms.saturating_sub(cortex::axioms_spent(setup)),
        yield_mult: crate::modifiers::modifier(r, g, cortex::YIELD_KEY),
        timeline_carry: r.p.cortex.timeline_carry,
        record: cortex::record(g),
        sectors: c.sectors.iter().map(|s| SectorView { id: &s.id, name: &s.name }).collect(),
        nodes,
        theorems,
        loadouts,
    })
}
