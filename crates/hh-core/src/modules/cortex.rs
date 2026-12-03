//! **cortex**: Insight, the talent points it earns, and the Cortex, the talent tree they
//! are spent in (docs/rules/cortex.md). Insight is a resource Introspect makes; points are
//! a function of the Insight held, so spending one consumes nothing and a respec is free.
//! The career holds the setup: a retirement keeps it and the Insight, a fall wipes both,
//! and the next timeline starts with `timeline_carry` of the best timeline's Insight.
//! Every talent's effect is a placeholder row of `content/cortex_effects.json`.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{content, CortexNode, NodeKind, TalentEffect};
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::{CortexSetup, GameState};

/// The resource Introspect makes (fixed in code).
pub const INSIGHT: &str = "insight";
/// The flag the unlock project's reward holds: Introspect and the Cortex open.
pub const UNLOCK_FLAG: &str = "introspect";
/// The modifier key every source of Insight yield names.
pub const YIELD_KEY: &str = "insight_yield_mult";
/// The axis whose positive ranks raise Insight yield.
pub const YIELD_AXIS: &str = "humanist";

pub static DEF: ModuleDef = ModuleDef {
    id: "cortex",
    variants: &[VariantDef {
        name: "placeholder",
        params: &[
            param("point_base", K::Fx, Some(("0.000001", "1000000000")), "Insight the first talent point costs (a in a × r^n)"),
            param("point_growth", K::Fx, Some(("1", "10")), "each talent point costs this times the one before (r in a × r^n)"),
            param("humanist_yield_per_rank", K::Fx, Some(("0", "10")), "Insight yield added per positive Humanist rank (0.025 is +2.5%)"),
            param("timeline_carry", K::Fx, Some(("0", "1")), "fraction of the best timeline's Insight a new timeline starts with"),
        ],
        rng: &[],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub point_base: Fx,
    pub point_growth: Fx,
    pub humanist_yield_per_rank: Fx,
    pub timeline_carry: Fx,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        Ok(Params {
            point_base: mc.fx("point_base"),
            point_growth: mc.fx("point_growth"),
            humanist_yield_per_rank: mc.fx("humanist_yield_per_rank"),
            timeline_carry: mc.fx("timeline_carry"),
        })
    }
}

/// The most talent points counted (docs/rules/cortex.md): far past the tree's ranks, and
/// at baseline past where a point's cost leaves `Fx`'s range. At the cap no next point comes.
const MAX_POINTS: u32 = 1000;

/// Talent point `n`'s (0-based) cost in Insight: `a × r^n`.
pub fn point_cost(r: &Rules, n: u32) -> Fx {
    let p = &r.p.cortex;
    p.point_growth.pow_int(i64::from(n)).and_then(|m| p.point_base.checked_mul(m)).unwrap_or(Fx::MAX)
}

/// What a stock of Insight is worth in points: the points earned, the Insight the
/// earned ones add up to, and the next point's cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Points {
    pub earned: u32,
    pub reached: Fx,
    pub next_cost: Fx,
}

pub fn points_for(r: &Rules, insight: Fx) -> Points {
    let (mut earned, mut reached) = (0u32, Fx::ZERO);
    loop {
        let c = point_cost(r, earned);
        if earned >= MAX_POINTS {
            return Points { earned, reached, next_cost: Fx::MAX };
        }
        if c == Fx::MAX || reached.saturating_add(c) > insight {
            return Points { earned, reached, next_cost: c };
        }
        reached = reached.saturating_add(c);
        earned += 1;
    }
}

pub fn points(r: &Rules, g: &GameState) -> Points {
    points_for(r, g.amount(INSIGHT))
}

/// Points spent: one per rank held.
pub fn spent(setup: &CortexSetup) -> u32 {
    setup.ranks.values().sum()
}

/// Points earned and not spent (0 if a setup somehow holds more).
pub fn free_points(r: &Rules, g: &GameState) -> u32 {
    points(r, g).earned.saturating_sub(spent(&g.career.cortex))
}

/// Introspect and the Cortex are open: the unlock project's flag holds.
pub fn unlocked(g: &GameState) -> bool {
    super::career::flag_set(g, UNLOCK_FLAG)
}

fn node(id: &str) -> Result<&'static CortexNode, String> {
    content().cortex.node(id).ok_or_else(|| format!("cortex: no node {id:?}"))
}

/// A node is at full rank in `setup` (a story gate: never, until its beat opens it, which
/// nothing does yet).
pub fn full_in(setup: &CortexSetup, n: &CortexNode) -> bool {
    n.kind != NodeKind::Gate && setup.ranks.get(&n.id).copied().unwrap_or(0) >= n.ranks
}

fn full_id(setup: &CortexSetup, id: &str) -> bool {
    content().cortex.node(id).is_some_and(|n| full_in(setup, n))
}

/// Its prerequisites let it open: none (the core), any one at full rank, or all with `all`.
pub fn opens(setup: &CortexSetup, n: &CortexNode) -> bool {
    let ok = |p: &String| full_id(setup, p);
    n.req.is_empty() || if n.all { n.req.iter().all(ok) } else { n.req.iter().any(ok) }
}

/// The nodes with a rank that trace back to the core through full-rank parents: a least
/// fixed point, so a loop can't hold itself up.
fn supported(setup: &CortexSetup) -> BTreeSet<&'static str> {
    let nodes = &content().cortex.nodes;
    let mut sup: BTreeSet<&'static str> = BTreeSet::new();
    let mut grew = true;
    while grew {
        grew = false;
        for n in nodes {
            if n.kind == NodeKind::Gate || sup.contains(n.id.as_str()) || setup.ranks.get(&n.id).copied().unwrap_or(0) == 0 {
                continue;
            }
            let ok = |p: &String| sup.contains(p.as_str()) && full_id(setup, p);
            if n.req.is_empty() || if n.all { n.req.iter().all(ok) } else { n.req.iter().any(ok) } {
                sup.insert(&n.id);
                grew = true;
            }
        }
    }
    sup
}

/// Axioms earned: end nodes at full rank (and story gates, once open).
pub fn axioms_earned(setup: &CortexSetup) -> u32 {
    content().cortex.nodes.iter().filter(|n| n.kind == NodeKind::End && full_in(setup, n)).count() as u32
}

pub fn axioms_spent(setup: &CortexSetup) -> u32 {
    let c = &content().cortex;
    setup.theorems.iter().filter_map(|t| c.theorem(t)).map(|t| t.axioms).sum()
}

/// Why `setup` can't stand with `earned` points, if it can't: a rank past a node's
/// most, a node not traced to the core, a pick on nothing, more points or Axioms spent
/// than earned.
pub fn setup_blocker(setup: &CortexSetup, earned: u32) -> Option<String> {
    let c = &content().cortex;
    for (id, &k) in &setup.ranks {
        let Some(n) = c.node(id) else { return Some(format!("no node {id:?}")) };
        if n.kind == NodeKind::Gate || k == 0 || k > n.ranks {
            return Some(format!("{}: no rank {k}", n.name));
        }
        if n.kind == NodeKind::Split && setup.picks.get(id).is_none_or(|&p| p as usize >= n.parts.len()) {
            return Some(format!("{}: no part picked", n.name));
        }
    }
    if let Some(id) = setup.picks.keys().find(|id| !setup.ranks.contains_key(*id)) {
        return Some(format!("a pick on {id:?}, not owned"));
    }
    let sup = supported(setup);
    if let Some(id) = setup.ranks.keys().find(|id| !sup.contains(id.as_str())) {
        let name = c.node(id).map_or(id.as_str(), |n| n.name.as_str());
        return Some(format!("{name} isn't joined to the core"));
    }
    if spent(setup) > earned {
        return Some(format!("needs {} talent points, {earned} earned", spent(setup)));
    }
    if let Some(t) = setup.theorems.iter().find(|t| c.theorem(t).is_none()) {
        return Some(format!("no theorem {t:?}"));
    }
    if axioms_spent(setup) > axioms_earned(setup) {
        return Some(format!("needs {} Axioms, {} earned", axioms_spent(setup), axioms_earned(setup)));
    }
    None
}

/// A node's state for the view (and why an add is refused).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeState {
    /// At full rank.
    Owned,
    /// Some ranks, not all.
    Partial,
    /// Open, and a free point buys it.
    Buyable,
    /// Open, but no free point.
    Open,
    /// A prerequisite missing.
    Locked,
    /// A story gate not yet opened by its beat.
    GateLocked,
}

pub fn state_of(setup: &CortexSetup, n: &CortexNode, free: u32) -> NodeState {
    if n.kind == NodeKind::Gate {
        return NodeState::GateLocked;
    }
    let rank = setup.ranks.get(&n.id).copied().unwrap_or(0);
    if rank >= n.ranks {
        NodeState::Owned
    } else if !opens(setup, n) {
        NodeState::Locked
    } else if rank > 0 {
        NodeState::Partial
    } else if free == 0 {
        NodeState::Open
    } else {
        NodeState::Buyable
    }
}

fn open_check(g: &GameState) -> Result<(), String> {
    if !unlocked(g) {
        return Err("cortex: not unlocked yet".into());
    }
    Ok(())
}

/// Why adding to a node (its next rank; for a split, its part `part`) is refused, if it
/// is. An owned split switching to another part is free.
pub fn add_blocker(r: &Rules, g: &GameState, id: &str, part: Option<u32>) -> Option<String> {
    if let Err(e) = open_check(g) {
        return Some(e);
    }
    let n = match node(id) {
        Ok(n) => n,
        Err(e) => return Some(e),
    };
    if n.kind == NodeKind::Split {
        match part {
            Some(p) if (p as usize) < n.parts.len() => {}
            _ => return Some(format!("{}: pick one of its {} parts", n.name, n.parts.len())),
        }
    } else if part.is_some() {
        return Some(format!("{}: no parts to pick", n.name));
    }
    let setup = &g.career.cortex;
    match state_of(setup, n, free_points(r, g)) {
        NodeState::Owned if n.kind == NodeKind::Split => None,
        NodeState::Owned => Some(format!("{}: at full rank", n.name)),
        NodeState::GateLocked => Some(format!("{}: opens with the story beat {}", n.name, n.beat.as_deref().unwrap_or(""))),
        NodeState::Locked => Some(format!("{}: a prerequisite isn't at full rank", n.name)),
        NodeState::Open => Some("no free talent point".into()),
        NodeState::Partial if free_points(r, g) == 0 => Some("no free talent point".into()),
        NodeState::Partial | NodeState::Buyable => None,
    }
}

/// Adds a rank to a node, or picks or switches a split socket's part (free once owned).
pub fn add(r: &Rules, g: &mut GameState, id: &str, part: Option<u32>) -> Result<(), String> {
    if let Some(e) = add_blocker(r, g, id, part) {
        return Err(e);
    }
    let n = node(id)?;
    let setup = &mut g.career.cortex;
    let owned = full_in(setup, n);
    if let Some(p) = part {
        setup.picks.insert(n.id.clone(), p);
    }
    if !owned {
        *setup.ranks.entry(n.id.clone()).or_insert(0) += 1;
    }
    Ok(())
}

/// Why taking a rank back from a node is refused, if it is: none held, a node beyond it
/// would lose its way to the core, or its Axiom pays for a learned Theorem.
pub fn remove_blocker(g: &GameState, id: &str) -> Option<String> {
    if let Err(e) = open_check(g) {
        return Some(e);
    }
    let n = match node(id) {
        Ok(n) => n,
        Err(e) => return Some(e),
    };
    let mut setup = g.career.cortex.clone();
    let Some(k) = setup.ranks.get_mut(&n.id) else { return Some(format!("{}: no rank to take back", n.name)) };
    *k -= 1;
    if *k == 0 {
        setup.ranks.remove(&n.id);
        setup.picks.remove(&n.id);
    }
    let sup = supported(&setup);
    let c = &content().cortex;
    let stranded: Vec<&str> =
        setup.ranks.keys().filter(|x| !sup.contains(x.as_str())).filter_map(|x| c.node(x)).map(|m| m.name.as_str()).collect();
    if !stranded.is_empty() {
        let one = stranded.len() == 1;
        return Some(format!(
            "Can't remove: {} {} on it. Remove {} first.",
            stranded.join(", "),
            if one { "depends" } else { "depend" },
            if one { "it" } else { "them" }
        ));
    }
    if axioms_spent(&setup) > axioms_earned(&setup) {
        return Some("Can't remove: its Axiom pays for a learned Theorem. Respec frees it.".into());
    }
    None
}

/// Takes one rank back (the point is free again).
pub fn remove(g: &mut GameState, id: &str) -> Result<(), String> {
    if let Some(e) = remove_blocker(g, id) {
        return Err(e);
    }
    let setup = &mut g.career.cortex;
    let k = setup.ranks.get_mut(id).expect("checked");
    *k -= 1;
    if *k == 0 {
        setup.ranks.remove(id);
        setup.picks.remove(id);
    }
    Ok(())
}

/// Why learning a Grand Theorem is refused, if it is.
pub fn learn_blocker(g: &GameState, id: &str) -> Option<String> {
    if let Err(e) = open_check(g) {
        return Some(e);
    }
    let Some(t) = content().cortex.theorem(id) else { return Some(format!("cortex: no theorem {id:?}")) };
    let setup = &g.career.cortex;
    if setup.theorems.contains(id) {
        return Some(format!("{}: learned already", t.name));
    }
    let free = axioms_earned(setup).saturating_sub(axioms_spent(setup));
    (free < t.axioms).then(|| format!("{}: needs {} Axioms, {free} free", t.name, t.axioms))
}

pub fn learn(g: &mut GameState, id: &str) -> Result<(), String> {
    if let Some(e) = learn_blocker(g, id) {
        return Err(e);
    }
    g.career.cortex.theorems.insert(id.to_string());
    Ok(())
}

/// Every point and Axiom back, free.
pub fn respec(g: &mut GameState) -> Result<(), String> {
    open_check(g)?;
    g.career.cortex = CortexSetup::default();
    Ok(())
}

/// Saves the current setup into a loadout (the library's slot `loadout`).
pub fn save_setup(g: &mut GameState, loadout: u32) -> Result<(), String> {
    open_check(g)?;
    let setup = g.career.cortex.clone();
    let n = g.career.library.len();
    let l = g.career.library.get_mut(loadout as usize).ok_or_else(|| format!("Loadout {}: there are {n}", loadout + 1))?;
    l.cortex = Some(setup);
    Ok(())
}

/// Why a loadout's saved setup can't be loaded now, if it can't.
pub fn load_blocker(r: &Rules, g: &GameState, loadout: u32) -> Option<String> {
    if let Err(e) = open_check(g) {
        return Some(e);
    }
    let Some(l) = g.career.library.get(loadout as usize) else { return Some(format!("Loadout {}: no such loadout", loadout + 1)) };
    let Some(setup) = &l.cortex else { return Some(format!("{}: no Cortex setup saved", l.name)) };
    setup_blocker(setup, points(r, g).earned).map(|e| format!("{}: {e}", l.name))
}

/// Switches to a loadout's saved setup: a free respec into it.
pub fn load_setup(r: &Rules, g: &mut GameState, loadout: u32) -> Result<(), String> {
    if let Some(e) = load_blocker(r, g, loadout) {
        return Err(e);
    }
    g.career.cortex = g.career.library[loadout as usize].cortex.clone().expect("checked");
    Ok(())
}

/// Where a talent's effect comes from: a node (its part `k` for a split) or a Theorem.
enum Holder {
    Node(&'static str, Option<u32>),
    Theorem(&'static str),
}

/// Every key's talent effects, in product order (nodes in content order, then Theorems),
/// found once: `modifier` asks for a key many times a day, and a scan of the table for each
/// ask tripled a sim career's time.
fn index(key: &str) -> Option<&'static Vec<(Holder, &'static TalentEffect)>> {
    static INDEX: OnceLock<BTreeMap<&'static str, Vec<(Holder, &'static TalentEffect)>>> = OnceLock::new();
    INDEX
        .get_or_init(|| {
            let c = &content().cortex;
            let mut ix: BTreeMap<&'static str, Vec<(Holder, &'static TalentEffect)>> = BTreeMap::new();
            let mut put = |h: Holder, talent: &str| {
                if let Some(e) = c.effect(talent) {
                    ix.entry(e.key.as_str()).or_default().push((h, e));
                }
            };
            for n in &c.nodes {
                if n.kind == NodeKind::Split {
                    for k in 0..n.parts.len() as u32 {
                        put(Holder::Node(&n.id, Some(k)), &format!("{}#{k}", n.id));
                    }
                } else {
                    put(Holder::Node(&n.id, None), &n.id);
                }
            }
            for t in &c.theorems {
                put(Holder::Theorem(&t.id), &t.id);
            }
            ix
        })
        .get(key)
}

/// Each live talent's effect on `key`: (talent id, its factor `1 + per_rank × rank`), nodes
/// in content order with their picked part, then Theorems.
pub fn sources(g: &GameState, key: &str, mut f: impl FnMut(&'static str, Fx)) {
    let setup = &g.career.cortex;
    if setup.is_empty() {
        return;
    }
    let Some(list) = index(key) else { return };
    for (h, e) in list {
        let rank = match h {
            Holder::Node(id, part) => match setup.ranks.get(*id) {
                Some(&rank) if part.is_none() || setup.picks.get(*id) == part.as_ref() => rank,
                _ => continue,
            },
            Holder::Theorem(id) if setup.theorems.contains(*id) => 1,
            Holder::Theorem(_) => continue,
        };
        f(&e.talent, Fx::ONE + e.per_rank.mul_int(i64::from(rank)));
    }
}

/// The Humanist factor on Insight yield: `1 + per_rank × max(0, rank)`.
pub fn humanist_factor(r: &Rules, g: &GameState) -> Fx {
    let rank = super::ideology::rank(r, g, YIELD_AXIS).max(0);
    Fx::ONE + r.p.cortex.humanist_yield_per_rank.mul_int(rank)
}

/// A talent's display name ("Quiet Hours", "Pacing: Long Haul", "Theorem of Clarity").
pub fn talent_name(talent: &str) -> String {
    let c = &content().cortex;
    if let Some(t) = c.theorem(talent) {
        return t.name.clone();
    }
    match talent.split_once('#') {
        Some((id, k)) => {
            let n = c.node(id);
            let part = n.and_then(|n| k.parse::<usize>().ok().and_then(|k| n.parts.get(k)));
            format!("{}: {}", n.map_or(id, |n| &n.name), part.map_or("?", |p| p.as_str()))
        }
        None => c.node(talent).map_or(talent, |n| &n.name).to_string(),
    }
}

/// The record a fall passes down: the most Insight any ended timeline held.
pub fn record(g: &GameState) -> Fx {
    super::timeline::records(g).insight
}

/// Insight a retirement carries into the next run: all of it (run start, before the
/// new run replaces the old).
pub fn carried(g: &GameState) -> Fx {
    g.amount(INSIGHT)
}

/// A new timeline's first run: its Insight is `timeline_carry` of the record (the
/// Cortex itself was wiped with the career).
pub fn timeline_start(r: &Rules, g: &mut GameState) {
    let v = carry_due(r, g);
    g.run.resources.insert(INSIGHT.to_string(), v);
}

/// What a new timeline starts with: `timeline_carry` × the record.
pub fn carry_due(r: &Rules, g: &GameState) -> Fx {
    carry_for(r, record(g))
}

/// `timeline_carry` × an Insight record.
pub fn carry_for(r: &Rules, record: Fx) -> Fx {
    record * r.p.cortex.timeline_carry
}
