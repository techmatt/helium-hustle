//! The planner (432, Matt, Dec 20; docs/rules/cortex-setups.md, *Planner*).
//!
//! A plan is a setup the client holds as display state: nothing of it is in the game's
//! state. These functions take no game: the tree's rules (its lines, pick-one sockets,
//! bridges, what a removal strands, a Theorem's Axioms) with the point limit lifted, and
//! only the plan's own Axioms (Earth Tech's go with a timeline; a plan is for any).

use super::*;

/// One edit of a plan.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum PlanEdit {
    /// A rank in a node, or a split socket's part (picked, or switched once planned).
    Add { node: String, part: Option<u32> },
    /// Takes a rank back.
    Remove { node: String },
    /// Learns a Grand Theorem with the plan's Axioms.
    Learn { theorem: String },
    /// Drops a learned Theorem (on the real tree only one not working yet, [`unlearn`]).
    Unlearn { theorem: String },
    /// Replaces the plan with a saved setup, to edit ([`plan_from`]).
    Load { setup: CortexSetup },
    /// Empties the plan.
    Clear,
}

/// A setup as a plan: its entries in its order, each taken when the talents
/// before it allow, with no point limit; one that can't be yet is tried again after each
/// take, and one that never can (not this tree's, no neighbor held) is left out. So
/// every entry of the result can be taken once those before it are: loaded with fewer
/// points than it lists, its nodes are taken in its order ([`fill`]; a Theorem costs no
/// point, so `fill` learns one as soon as its Axioms are free, ahead of nodes still waiting
/// for points).
pub fn plan_from(setup: &CortexSetup) -> CortexSetup {
    let mut plan = CortexSetup::default();
    while let Some(e) = first_unmet(&setup.order, &plan, |e| can_take(None, &plan, e, 1)) {
        take(&mut plan, &e);
    }
    plan
}

/// A plan as sent with a save: itself when it is a legal tree in its own order (what
/// [`plan_from`] makes of it), else refused.
pub(super) fn plan_checked(plan: &CortexSetup) -> Result<CortexSetup, String> {
    let legal = plan_from(plan);
    if legal != *plan {
        return Err("That plan is not a tree the Cortex allows. Place its talents again.".into());
    }
    Ok(legal)
}

/// Applies `edit` to `plan`, by the tree's rules with no point limit. The plan given is
/// read as [`plan_from`] reads it, so the result is always a legal tree in its own order;
/// after a removal the order is settled again (a talent that opened from the removed one
/// moves behind the one that holds it up now).
pub fn plan_edit(plan: &CortexSetup, edit: &PlanEdit) -> Result<CortexSetup, String> {
    let mut p = plan_from(plan);
    let c = &content().cortex;
    match edit {
        PlanEdit::Add { node: id, part } => {
            let n = node(id)?;
            // One point free: the limit lifted.
            if let Some(e) = add_blocker_in(&p, n, *part, 1) {
                return Err(e);
            }
            add_in(&mut p, n, *part);
        }
        PlanEdit::Remove { node: id } => {
            let n = node(id)?;
            if let Some(e) = remove_blocker_in(None, &p, n) {
                return Err(e);
            }
            take_rank(&mut p, &n.id);
            p = plan_from(&p);
        }
        PlanEdit::Learn { theorem } => {
            let t = c.theorem(theorem).ok_or_else(|| format!("cortex: no theorem {theorem:?}"))?;
            if let Some(e) = learn_blocker_in(None, &p, t) {
                return Err(e);
            }
            take(&mut p, &t.id);
        }
        PlanEdit::Unlearn { theorem } => {
            if !p.theorems.remove(theorem) {
                return Err("That Theorem is not in the plan.".into());
            }
            p.order.retain(|e| e != theorem);
        }
        PlanEdit::Load { setup } => p = plan_from(setup),
        PlanEdit::Clear => p = CortexSetup::default(),
    }
    Ok(p)
}

/// What a plan shows of a node: its rank and part, its state with the point limit lifted,
/// why a rank can't be taken back, and each rank's number in the plan's order (1-based).
#[derive(Debug, Clone, serde::Serialize)]
pub struct PlanNode {
    pub id: &'static str,
    pub rank: u32,
    pub pick: Option<u32>,
    pub state: NodeState,
    pub remove_blocked: Option<String>,
    pub numbers: Vec<u32>,
}

/// The plan's nodes, in content order ([`PlanNode`]).
pub fn plan_nodes(plan: &CortexSetup) -> Vec<PlanNode> {
    content()
        .cortex
        .nodes
        .iter()
        .map(|n| {
            let rank = plan.rank(&n.id);
            PlanNode {
                id: &n.id,
                rank,
                pick: if rank > 0 { plan.picks.get(&n.id).copied() } else { None },
                state: state_of(plan, n, 1),
                remove_blocked: if rank > 0 { remove_blocker_in(None, plan, n) } else { None },
                numbers: plan_numbers(plan, &n.id),
            }
        })
        .collect()
}

/// The 1-based places in the plan's order of node (or Theorem) `id`'s entries.
pub fn plan_numbers(plan: &CortexSetup, id: &str) -> Vec<u32> {
    plan.order.iter().enumerate().filter(|(_, e)| entry_node(e) == id).map(|(i, _)| i as u32 + 1).collect()
}

/// Whether the plan's own Axioms can learn Theorem `id` now.
pub fn plan_can_learn(plan: &CortexSetup, id: &str) -> bool {
    content().cortex.theorem(id).is_some_and(|t| learn_blocker_in(None, plan, t).is_none())
}

/// The plan's own Axioms by sector, earned and free (no Earth Tech's: [`earned_with`]).
pub fn plan_axioms(plan: &CortexSetup) -> (Axioms, Axioms) {
    (earned_with(None, plan), free_with(None, plan))
}
