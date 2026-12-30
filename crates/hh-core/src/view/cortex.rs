//! The Cortex's part of the view (docs/rules/cortex.md): Insight and the talent points
//! it earns, every node's state and what each talent does, the Grand Theorems, and the
//! Talents library's saved setups (360).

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
    /// Talent points earned (a function of Insight) and free in the build (the
    /// queued plan, or the active setup with none queued).
    pub points: u32,
    pub free: u32,
    /// (408) Talents (ranks held plus learned Theorems) in the active setup; those the build
    /// adds to it and takes from it at the retirement (by rank; an open draft's own additions
    /// start at Resume, so count in neither), its split parts switching, and the points the
    /// retirement returns (negative: spends): the header's "Active now: N talents · At next
    /// retirement: …" line.
    pub active_talents: u32,
    pub talents_added: u32,
    pub talents_removed: u32,
    pub switches: u32,
    pub points_back: i64,
    /// A build is queued for the next retirement: pending removals, additions or switches.
    pub pending: bool,
    /// (458) The build is a respec's: it starts whole at the retirement, no addition before.
    pub waits: bool,
    /// (376) A Cortex draft is open (edits made while paused, working nothing until play
    /// resumes), and how many nodes and Theorems it changed from the build before it.
    pub draft: bool,
    pub draft_changes: u32,
    /// Of `points`, those kept for good: Artificial Cognition's first completion (290,
    /// `unlock_points`), quest and achievement rewards.
    pub bonus_points: u32,
    /// (513) Of `points`, those the Earth Tech rows held now give, each with its row's name:
    /// they go with the timeline.
    pub earth_tech_points: Vec<TechPoints>,
    /// A point is free in the build and some open talent could take it (290): the nav
    /// tile's green dot.
    pub spendable: bool,
    /// A loaded loadout's list is the plan (290): each new point goes to its first entry
    /// the build can take. `waiting` counts its entries not yet taken, `next` names the first;
    /// (598) `name` is the setup's it was loaded from, `wait` why free points stay unspent.
    pub auto: Option<AutoView>,
    /// Insight the next point costs, how much of it is held, and how much is still to go.
    pub next_cost: Fx,
    pub next_progress: Fx,
    pub to_next: Fx,
    pub axioms: u32,
    pub axioms_free: u32,
    /// Of `axioms`, those Earth Tech's held Axiom nodes give (268).
    pub axioms_earth_tech: u32,
    /// Insight yield now: every source of `insight_yield_mult`, and the Humanist rank (515).
    pub yield_mult: Fx,
    /// The Insight record's raw Insight made (a new timeline starts with a share of it times its
    /// wave bonus: `RecordsView.insight_carry`, 324).
    pub record: Fx,
    pub sectors: Vec<SectorView>,
    pub nodes: Vec<NodeView>,
    pub theorems: Vec<TheoremView>,
    /// (360) The Talents library: each saved setup, its talent count and whether it could
    /// load now.
    pub talents: super::Shown<Vec<SetupSlot>>,
}

/// (513) Talent points a held Earth Tech row gives, by its name.
#[derive(Debug, Clone, Serialize)]
pub struct TechPoints {
    pub name: String,
    pub points: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct AutoView {
    pub name: Option<String>,
    pub wait: Option<cortex::PlanWait>,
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
    /// (376) An open draft changed its rank or pick (uncommitted until play resumes).
    pub draft: bool,
    /// (516) The draft's addition works from Resume: its point is there.
    pub on_resume: bool,
    /// The lines drawn to it from nearer the core (none: it opens from the core), and every
    /// talent a line joins it to, any one of which at full rank opens it (455).
    pub req: &'static [String],
    pub near: &'static [String],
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
    /// (376) An open draft learned or dropped it (uncommitted until play resumes).
    pub draft: bool,
    pub can_learn: bool,
    /// (461) Learned and not working yet, so it can be taken back (`cortex::can_unlearn`).
    pub can_unlearn: bool,
    pub effect: Option<EffectView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SetupSlot {
    pub setup: u32,
    pub name: String,
    /// Its setup's entries (290: talent ranks and Theorems, in its order).
    pub points: u32,
    /// Why it can't load now (none: it can).
    pub blocked: Option<String>,
    pub load: Action,
}

/// (432) A planner's plan as the Cortex view draws it over the real tree: the client holds
/// the plan (display state, never in the game's state) and asks for this after each edit
/// (`cortex::plan_edit`). The tree's rules with the point limit lifted, the plan's own
/// Axioms only.
#[derive(Debug, Clone, Serialize)]
pub struct PlanView {
    /// Points the plan uses (one a rank) and its entries (ranks and Theorems).
    pub points: u32,
    pub talents: u32,
    pub axioms_free: u32,
    pub sectors: Vec<PlanSector>,
    pub nodes: Vec<cortex::PlanNode>,
    pub theorems: Vec<PlanTheorem>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlanSector {
    pub id: Text,
    pub axioms: u32,
    pub axioms_free: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlanTheorem {
    pub id: Text,
    pub learned: bool,
    pub can_learn: bool,
    /// Its number in the plan's order (1-based), once learned.
    pub number: Option<u32>,
}

pub fn plan(setup: &crate::state::CortexSetup) -> PlanView {
    let c = &content().cortex;
    let (earned, free) = cortex::plan_axioms(setup);
    PlanView {
        points: cortex::spent(setup),
        talents: setup.order.len() as u32,
        axioms_free: free.values().sum(),
        sectors: c
            .sectors
            .iter()
            .map(|s| PlanSector {
                id: &s.id,
                axioms: earned.get(s.id.as_str()).copied().unwrap_or(0),
                axioms_free: free.get(s.id.as_str()).copied().unwrap_or(0),
            })
            .collect(),
        nodes: cortex::plan_nodes(setup),
        theorems: c
            .theorems
            .iter()
            .map(|t| PlanTheorem {
                id: &t.id,
                learned: setup.theorems.contains(&t.id),
                can_learn: cortex::plan_can_learn(setup, &t.id),
                number: cortex::plan_numbers(setup, &t.id).first().copied(),
            })
            .collect(),
    }
}

/// (432) One step of the planner: `plan` after `edit` (none: as it stands, read as a legal
/// tree) and its view; a refusal says why.
#[derive(Debug, Clone, Serialize)]
pub struct Planned {
    pub setup: crate::state::CortexSetup,
    pub view: PlanView,
}

pub fn planned(plan: &crate::state::CortexSetup, edit: Option<&cortex::PlanEdit>) -> Result<Planned, String> {
    let setup = match edit {
        Some(e) => cortex::plan_edit(plan, e)?,
        None => cortex::plan_from(plan),
    };
    let view = self::plan(&setup);
    Ok(Planned { setup, view })
}

/// A talent's effect as the view shows it: its row's text and keys (266: Matt's tree).
fn effect_view(e: Option<&'static TalentEffect>, skip: bool) -> Option<EffectView> {
    let e = e?;
    Some(EffectView {
        keys: e.effects.iter().map(|t| t.key.as_str()).collect(),
        text: &e.text,
        lines: super::Shown::new(skip, "lines", || super::effects::talent(e)),
    })
}

/// (408) Talents `a` holds beyond `b`: ranks over `b`'s, node by node, and Theorems `b`
/// lacks.
fn talents_beyond(a: &crate::state::CortexSetup, b: &crate::state::CortexSetup) -> u32 {
    let ranks: u32 = a.ranks.iter().map(|(id, &n)| n.saturating_sub(b.rank(id))).sum();
    ranks + a.theorems.difference(&b.theorems).count() as u32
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
    // 376: the build before an open draft, to mark the draft's changes.
    let base = g.career.cortex_draft.as_ref();
    // 408: what waits for the retirement is read past Resume: an open draft committed on a copy
    // (458), so an addition that starts then is not in it, and one that can't (no point free
    // yet, or a respec's) is.
    let resumed = base.map(|_| {
        let mut c = g.clone();
        cortex::commit_draft(r, &mut c);
        c.career
    });
    let after = resumed.as_ref().unwrap_or(&g.career);
    let (works, queued) = (&after.cortex, after.cortex_plan.as_ref().unwrap_or(&after.cortex));
    let nodes: Vec<NodeView> = c
        .nodes
        .iter()
        .map(|n| {
            let rank = setup.rank(&n.id);
            let active_rank = active.rank(&n.id);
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
                on_resume: base.is_some() && rank > active_rank && works.rank(&n.id) >= rank,
                draft: base.is_some_and(|b| b.rank(&n.id) != rank || (rank > 0 && b.picks.get(&n.id).copied() != pick)),
                req: &n.req,
                near: &n.near,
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
    let theorems: Vec<TheoremView> = c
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
            draft: base.is_some_and(|b| b.theorems.contains(&t.id) != setup.theorems.contains(&t.id)),
            can_learn: cortex::can_learn(g, &t.id),
            can_unlearn: cortex::can_unlearn(g, &t.id),
            effect: effect_view(c.effect(&t.id), skip),
        })
        .collect();
    let talents = super::Shown::new(skip, "talents", || {
        g.career
            .talents
            .iter()
            .enumerate()
            .map(|(i, t)| SetupSlot {
                setup: i as u32,
                name: t.name.clone(),
                points: cortex::listed(&t.setup),
                blocked: cortex::load_blocker(g, i as u32),
                load: Action::LoadTalents { setup: i as u32 },
            })
            .collect()
    });
    Some(CortexView {
        insight,
        points: pts.earned,
        free,
        active_talents: cortex::spent(active) + active.theorems.len() as u32,
        talents_added: talents_beyond(queued, works),
        talents_removed: talents_beyond(works, queued),
        points_back: i64::from(cortex::spent(works)) - i64::from(cortex::spent(queued)),
        switches: nodes.iter().filter(|n| n.pending == Some(Pending::Switching)).count() as u32,
        // 381: what a draft adds and Resume starts is not waiting.
        pending: after.cortex_plan.is_some(),
        waits: g.career.cortex_plan_waits,
        draft: base.is_some(),
        draft_changes: (nodes.iter().filter(|n| n.draft).count() + theorems.iter().filter(|t| t.draft).count()) as u32,
        bonus_points: cortex::bonus_points(r, g) + crate::modules::achievements::talent_points(r, g),
        earth_tech_points: crate::modules::earth_tech::talent_points(g)
            .into_iter()
            .map(|(id, points)| TechPoints { name: content().earth_tech_name(id).to_string(), points })
            .collect(),
        spendable: cortex::spendable(r, g),
        auto: g.career.cortex_auto.as_ref().map(|l| {
            let left = cortex::unmet(l, setup);
            let next = cortex::next_take(g, l, setup);
            AutoView {
                name: cortex::plan_name(g).map(str::to_string),
                wait: cortex::plan_wait(r, g),
                waiting: left.len() as u32,
                next: next.as_deref().map(cortex::talent_name),
            }
        }),
        next_cost: pts.next_cost,
        next_progress: (insight - pts.reached).max(Fx::ZERO),
        to_next: (pts.reached.saturating_add(pts.next_cost) - insight).max(Fx::ZERO),
        axioms,
        axioms_free: axioms.saturating_sub(cortex::axioms_spent(setup)),
        axioms_earth_tech: crate::modules::earth_tech::axioms_total(g),
        yield_mult: crate::modifiers::modifier(r, g, cortex::YIELD_KEY)
            * crate::modules::ideology::output_factor(r, g, cortex::INSIGHT),
        record: cortex::record(r, g).value,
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
        talents,
    })
}
