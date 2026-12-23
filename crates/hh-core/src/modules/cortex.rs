//! **cortex**: Insight, the talent points it earns, and the Cortex, the talent tree they
//! are spent in (docs/rules/cortex.md). Insight is a resource Introspect makes; points are
//! a function of the Insight held, so spending one consumes nothing and a respec is free.
//! The career holds the setup: a retirement keeps it and the Insight, a fall wipes both,
//! and the next timeline starts with `timeline_carry` of the Insight record × its wave bonus.
//! Every talent's effect is a row of `content/cortex_effects.json` (Matt's tree, 266):
//! modifier keys join `modifier`'s product through [`sources_in`], and
//! talent keys ([`TALENT_KEYS`]) are sums the rule naming each reads through [`bonus`].

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{content, CortexNode, EffectTerm, NodeKind};
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::{CortexSetup, GameState, TalentSetup};

/// The resource Introspect makes (fixed in code).
pub const INSIGHT: &str = "insight";
/// The career flag quest 2.2 Artificial Cognition sets on completion (258,
/// `content/events.json`): Introspect and the Cortex open, for good.
pub const UNLOCK_FLAG: &str = "introspect";
/// The modifier key every source of Insight yield names.
pub const YIELD_KEY: &str = "insight_yield_mult";
/// The axis whose positive ranks raise Insight yield.
pub const YIELD_AXIS: &str = crate::content::HUMANIST;

/// The talent keys: sums of `per_rank` × rank over held talents, each read by the one rule
/// it names (docs/rules/modifiers.md, *Talent keys*). A talent may also name a modifier key
/// (`content::MODIFIER_KEYS`), which joins `modifier`'s product instead.
pub const TALENT_KEYS: &[&str] = &[
    // Boredom (boredom.rs, programs/interpreter.rs).
    "boredom_cap_add",
    // A command's extra output each execution (programs/interpreter.rs, `flows`).
    "dream_insight_add",
    "introspect_science_add",
    "run_simulations_insight_add",
    // Retirement (career.rs): years off its gap; Attention cleared at it (any value above 0).
    "retirement_years_cut",
    "attention_clear_at_retirement",
    // Processors added (economy.rs, programs.rs).
    "processors_add",
    // Income a day (rules.rs, `cortex::day`); the last per positive ideology rank.
    "science_per_day",
    "credits_per_day",
    "insight_per_day_per_rank",
    // Each Fund execution (ideology.rs).
    "fund_society_add",
    "fund_nationalist_concern_add",
    // Days added to an overclock (programs.rs).
    "overclock_days_add",
    // Attention growth cut a positive Nationalist rank (attention.rs).
    "attention_cut_per_nationalist_rank",
    // Added a positive ideology rank to the multiplier on what is sent and on Focus's points
    // (earth_tech.rs, `active_mult`).
    "active_per_rank_add",
    // Earth's own research added a day, in all (448; earth_tech.rs, `research_added`).
    "earth_research_add",
    // One copy's own rates, named by the building's `talent_rates` (449; economy.rs,
    // `base_changes`): Energy a Battery makes, Energy off a Fabricator's upkeep.
    "battery_energy_add",
    "fabricator_energy_cut",
];

pub static DEF: ModuleDef = ModuleDef {
    id: "cortex",
    variants: &[VariantDef {
        name: "placeholder",
        params: &[
            param(
                "point_base",
                K::Fx,
                Some(("0.000001", "1000000000")),
                "Insight the first talent point costs (a in a × r^n)",
            ),
            param(
                "point_growth",
                K::Fx,
                Some(("1", "10")),
                "each talent point costs this times the one before (r in a × r^n)",
            ),
            param(
                "unlock_points",
                K::Int,
                Some(("0", "100")),
                "talent points Artificial Cognition's first completion gives, kept for good (every later timeline has them from its start)",
            ),
            param(
                "humanist_yield_per_rank",
                K::Fx,
                Some(("0", "10")),
                "Insight yield added per positive Humanist rank (0.025 is +2.5%)",
            ),
            param(
                "timeline_carry",
                K::Fx,
                Some(("0", "1")),
                "fraction of the Insight record (times its timeline's wave bonus) a new timeline starts with",
            ),
        ],
        rng: &[],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub point_base: Fx,
    pub point_growth: Fx,
    pub unlock_points: u32,
    pub humanist_yield_per_rank: Fx,
    pub timeline_carry: Fx,
    /// [`point_cost`] for points 0 up to the first past `Fx`'s range (or `MAX_POINTS`),
    /// worked out once (305: `points` is asked every day, and stepped every point's power).
    point_costs: Vec<Fx>,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        let mut p = Params {
            point_base: mc.fx("point_base"),
            point_growth: mc.fx("point_growth"),
            unlock_points: mc.int("unlock_points") as u32,
            humanist_yield_per_rank: mc.fx("humanist_yield_per_rank"),
            timeline_carry: mc.fx("timeline_carry"),
            point_costs: Vec::new(),
        };
        for n in 0..=MAX_POINTS {
            let c = point_cost_of(&p, n);
            p.point_costs.push(c);
            if c == Fx::MAX {
                break;
            }
        }
        Ok(p)
    }
}

/// The most talent points counted (docs/rules/cortex.md): far past the tree's ranks, and
/// at baseline past where a point's cost leaves `Fx`'s range. At the cap no next point comes.
const MAX_POINTS: u32 = 1000;

/// Talent point `n`'s (0-based) cost in Insight: `a × r^n`.
pub fn point_cost(r: &Rules, n: u32) -> Fx {
    let p = &r.p.cortex;
    match p.point_costs.get(n as usize) {
        Some(&c) => c,
        // Past a cost out of range every later one is too (`point_growth` >= 1).
        None if p.point_costs.last() == Some(&Fx::MAX) && p.point_growth >= Fx::ONE => Fx::MAX,
        None => point_cost_of(p, n),
    }
}

/// [`point_cost`] from the params (the table's maker).
fn point_cost_of(p: &Params, n: u32) -> Fx {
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

/// The points the Insight held earns, plus the achievements grid's (282: a paid row's
/// `talent_points`, in every timeline) and `unlock_points` once the Cortex is open (290:
/// Artificial Cognition's first completion, kept for good).
pub fn points(r: &Rules, g: &GameState) -> Points {
    let mut p = points_for(r, g.amount(INSIGHT));
    p.earned += super::achievements::talent_points(r, g) + bonus_points(r, g);
    p
}

/// The points beyond Insight's that the Cortex's unlock gives (290), and (299) completed
/// quests' `talent_points` (Know Thyself's one), each for good.
pub fn bonus_points(r: &Rules, g: &GameState) -> u32 {
    let quests = super::events::talent_points(g);
    if unlocked(g) {
        r.p.cortex.unlock_points + quests
    } else {
        quests
    }
}

/// Points spent: one per rank held.
pub fn spent(setup: &CortexSetup) -> u32 {
    setup.ranks.values().sum()
}

/// The build the player sees and edits: the queued plan, or the active setup when none
/// is queued (224: removals wait for the next retirement).
pub fn target(g: &GameState) -> &CortexSetup {
    g.career.cortex_plan.as_ref().unwrap_or(&g.career.cortex)
}

fn target_mut(g: &mut GameState) -> &mut CortexSetup {
    let active = g.career.cortex.clone();
    g.career.cortex_plan.get_or_insert(active)
}

/// The same talents, whatever the order they were taken in.
fn same_build(a: &CortexSetup, b: &CortexSetup) -> bool {
    a.ranks == b.ranks && a.picks == b.picks && a.theorems == b.theorems
}

/// Whether `plan` keeps all the active setup holds: every rank and pick, every Theorem.
fn keeps_all(plan: &CortexSetup, active: &CortexSetup) -> bool {
    active.ranks.iter().all(|(id, &n)| plan.rank(id) >= n)
        && active.picks.iter().all(|(id, k)| plan.picks.get(id) == Some(k))
        && active.theorems.is_subset(&plan.theorems)
}

/// A plan with the active setup's talents is no plan (its order becomes the active one's);
/// (458) a respec's that takes nothing back any more waits for nothing.
fn settle(g: &mut GameState) {
    if let Some(p) = g.career.cortex_plan.take_if(|p| same_build(p, &g.career.cortex)) {
        g.career.cortex.order = p.order;
    }
    if g.career.cortex_plan.as_ref().is_none_or(|p| keeps_all(p, &g.career.cortex)) {
        g.career.cortex_plan_waits = false;
    }
}

/// Points earned and not spent in the build (0 if it somehow holds more): what an
/// addition may spend, now or at the next retirement.
pub fn free_points(r: &Rules, g: &GameState) -> u32 {
    points(r, g).earned.saturating_sub(spent(target(g)))
}

/// A point is free in the build and some open talent could take it (290: the Cortex nav
/// tile's green dot): a node buyable now or partly ranked.
pub fn spendable(r: &Rules, g: &GameState) -> bool {
    let free = free_points(r, g);
    let t = target(g);
    unlocked(g)
        && free > 0
        && content()
            .cortex
            .nodes
            .iter()
            .any(|n| matches!(state_of(t, n, free), NodeState::Buyable | NodeState::Partial))
}

/// Points earned and not held by the active setup: an addition takes one at once.
pub fn free_now(r: &Rules, g: &GameState) -> u32 {
    points(r, g).earned.saturating_sub(spent(&g.career.cortex))
}

/// The retirement applies the queued plan: removals end and their points return,
/// waiting additions start (run start, before the run's grants).
pub fn apply_plan(g: &mut GameState) {
    if let Some(p) = g.career.cortex_plan.take() {
        g.career.cortex = p;
    }
    g.career.cortex_plan_waits = false;
    // 376: a retirement while paused takes a draft's build with the rest.
    g.career.cortex_draft = None;
}

/// (376) Opens a Cortex draft: Cortex edits made while the game is paused. Until the next
/// day played ([`commit_draft`]), an edit changes only the build: nothing new works, no
/// grant pays, no once-a-run limit is spent, and taking back a rank added in the draft
/// frees its point at once (it is only a build entry). Removing a talent that was active
/// before is pending, as ever (*Switching*). Keeps the build as it stood, for the view.
pub fn open_draft(g: &mut GameState) -> Result<(), String> {
    open_check(g)?;
    if g.career.cortex_draft.is_none() {
        g.career.cortex_draft = Some(target(g).clone());
    }
    Ok(())
}

/// (376) Commits an open draft (the game plays on): what the build added starts as
/// *Switching* says ([`promote`]), a start-of-run talent paying then. Nothing with none
/// open.
pub fn commit_draft(r: &Rules, g: &mut GameState) {
    if g.career.cortex_draft.take().is_some() {
        promote(r, g);
    }
}

/// Pays a start-of-run talent's grant for its active ranks not yet paid this run.
fn pay(g: &mut GameState, talent: &str, rank: u32) {
    let Some(e) = content().cortex.effect(talent) else { return };
    if e.grant.is_empty() {
        return;
    }
    let paid = g.run.cortex_paid.get(talent).copied().unwrap_or(0);
    if rank <= paid {
        return;
    }
    // Granted as starting credits are (234): added, not produced, so it counts as no
    // credits earned (best run, credit quests, the timeline record) nor as production.
    for (res, v) in &e.grant {
        g.add(res, v.mul_int(i64::from(rank - paid)));
    }
    g.run.cortex_paid.insert(talent.to_string(), rank);
}

/// The talent id a node's effect row goes by: the node's, or its picked part's (`node#k`).
fn talent_of(setup: &CortexSetup, n: &CortexNode) -> Option<String> {
    match n.kind {
        NodeKind::Split => setup.picks.get(&n.id).map(|k| format!("{}#{k}", n.id)),
        _ => Some(n.id.clone()),
    }
}

/// Run start (end of `career::new_run`): every active start-of-run talent pays.
pub fn run_start(g: &mut GameState) {
    let setup = g.career.cortex.clone();
    for n in &content().cortex.nodes {
        let rank = setup.rank(&n.id);
        if let (true, Some(t)) = (rank > 0, talent_of(&setup, n)) {
            pay(g, &t, rank);
        }
    }
    for t in &setup.theorems {
        pay(g, t, 1);
    }
}

/// Introspect and the Cortex are open: the career flag 2.2 Artificial Cognition sets holds.
pub fn unlocked(g: &GameState) -> bool {
    super::career::flag_set(g, UNLOCK_FLAG)
}

fn node(id: &str) -> Result<&'static CortexNode, String> {
    content().cortex.node(id).ok_or_else(|| format!("cortex: no node {id:?}"))
}

/// A node is at full rank in `setup`.
pub fn full_in(setup: &CortexSetup, n: &CortexNode) -> bool {
    setup.rank(&n.id) >= n.ranks
}

fn full_id(setup: &CortexSetup, id: &str) -> bool {
    content().cortex.node(id).is_some_and(|n| full_in(setup, n))
}

/// It can open: from the core (an entrance), or from any talent a line joins it to at full rank.
pub fn opens(setup: &CortexSetup, n: &CortexNode) -> bool {
    opens_from(n, |p| full_id(setup, p))
}

/// The one rule of the lines (455: each works both ways): an entrance (no `req`), or any
/// neighbor `ok`.
pub fn opens_from(n: &CortexNode, ok: impl Fn(&str) -> bool) -> bool {
    n.req.is_empty() || n.near.iter().any(|p| ok(p))
}

/// Takes one rank back from `id` in `setup` (its pick goes with its last rank); false when
/// it holds none.
fn take_rank(setup: &mut CortexSetup, id: &str) -> bool {
    ensure_order(setup);
    let Some(k) = setup.ranks.get_mut(id) else { return false };
    *k -= 1;
    if *k == 0 {
        setup.ranks.remove(id);
        setup.picks.remove(id);
    }
    drop_last(&mut setup.order, id);
    true
}

/// Drops a loaded list's entry for the held rank `held` (1-based) of node `id`, the one a
/// removal takes back; the last of the node's entries when the list has fewer.
fn drop_held(list: &mut Vec<String>, id: &str, held: usize) {
    let at: Vec<usize> = list.iter().enumerate().filter(|(_, e)| entry_node(e) == id).map(|(i, _)| i).collect();
    if let Some(&i) = at.get(held.saturating_sub(1)).or(at.last()) {
        list.remove(i);
    }
}

/// Drops the last entry of node `id` from an ordered list, if any.
fn drop_last(list: &mut Vec<String>, id: &str) {
    if let Some(i) = list.iter().rposition(|e| entry_node(e) == id) {
        list.remove(i);
    }
}

/// One rank's entry for node `n` (290): a split's names its part, `node#k`.
fn entry(n: &CortexNode, part: Option<u32>) -> String {
    match (n.kind, part) {
        (NodeKind::Split, Some(k)) => format!("{}#{k}", n.id),
        _ => n.id.clone(),
    }
}

/// An entry's node id (a Theorem's: its own id) and part.
fn parse_entry(e: &str) -> (&str, Option<u32>) {
    match e.split_once('#') {
        Some((id, k)) => (id, k.parse().ok()),
        None => (e, None),
    }
}

fn entry_node(e: &str) -> &str {
    parse_entry(e).0
}

/// A setup's order (290): the order its talents were taken. One saved without an order
/// gets one from the tree, core outward: each node the talents so far open takes its ranks, in content order, until none moves; any left (not joined to the
/// core) follow in content order, then the Theorems.
pub fn order_of(setup: &CortexSetup) -> Vec<String> {
    if !setup.order.is_empty() || setup.is_empty() {
        return setup.order.clone();
    }
    let c = &content().cortex;
    let mut built = CortexSetup::default();
    let mut out = Vec::new();
    let put = |built: &mut CortexSetup, out: &mut Vec<String>, n: &CortexNode| {
        let want = setup.rank(&n.id);
        let have = built.rank(&n.id);
        let pick = setup.picks.get(&n.id).copied();
        for _ in have..want {
            out.push(entry(n, pick));
        }
        built.ranks.insert(n.id.clone(), want);
    };
    loop {
        let mut moved = false;
        for n in &c.nodes {
            let (want, have) = (setup.rank(&n.id), built.rank(&n.id));
            if want > have && opens(&built, n) {
                put(&mut built, &mut out, n);
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    for n in &c.nodes {
        if setup.rank(&n.id) > built.rank(&n.id) {
            put(&mut built, &mut out, n);
        }
    }
    out.extend(c.theorems.iter().filter(|t| setup.theorems.contains(&t.id)).map(|t| t.id.clone()));
    out.extend(setup.theorems.iter().filter(|t| c.theorem(t).is_none()).cloned());
    out
}

/// Gives a setup saved before 290 its order, so an edit keeps it.
fn ensure_order(setup: &mut CortexSetup) {
    if setup.order.is_empty() {
        setup.order = order_of(setup);
    }
}

/// The entries of `list` that `setup` doesn't hold, in order: a node's `k`th entry is held
/// while the setup has `k` of its ranks; a Theorem's while it is learned.
pub fn unmet(list: &[String], setup: &CortexSetup) -> Vec<String> {
    let mut out = Vec::new();
    each_unmet(list, setup, |e| {
        out.push(e.to_string());
        false
    });
    out
}

/// The first of [`unmet`] that `pick` takes, found without listing the rest (305: `fill`
/// and `promote` ask daily).
fn first_unmet(list: &[String], setup: &CortexSetup, mut pick: impl FnMut(&str) -> bool) -> Option<String> {
    let mut found = None;
    each_unmet(list, setup, |e| {
        if pick(e) {
            found = Some(e.to_string());
        }
        found.is_some()
    });
    found
}

/// Calls `f` with each of [`unmet`] in order until it returns true.
fn each_unmet(list: &[String], setup: &CortexSetup, mut f: impl FnMut(&str) -> bool) {
    let mut seen: BTreeMap<&str, u32> = BTreeMap::new();
    for e in list {
        if content().cortex.theorem(e).is_some() {
            if !setup.theorems.contains(e) && f(e) {
                return;
            }
            continue;
        }
        let id = entry_node(e);
        let k = seen.entry(id).or_default();
        *k += 1;
        if setup.rank(id) < *k && f(e) {
            return;
        }
    }
}

/// The entry of `list` the next point goes to, as `fill` picks it: the first `setup`
/// doesn't hold and could take with a point (292: the plan chip named a stuck entry).
pub fn next_take(g: &GameState, list: &[String], setup: &CortexSetup) -> Option<String> {
    first_unmet(list, setup, |e| can_take(Some(g), setup, e, 1))
}

/// Whether `setup` can take entry `e` as its node's next rank (or learn its Theorem) with
/// `free` points: below full rank, open, a valid part matching any rank held (a split), the
/// Axioms free (a Theorem). `g` none: a plan's own Axioms only ([`earned_with`]).
fn can_take(g: Option<&GameState>, setup: &CortexSetup, e: &str, free: u32) -> bool {
    let c = &content().cortex;
    if let Some(t) = c.theorem(e) {
        return !setup.theorems.contains(e) && missing_axioms(g, setup, t).is_empty();
    }
    // A node's rank takes a point: with none free, nothing more to look up (305).
    if free == 0 {
        return false;
    }
    let (id, part) = parse_entry(e);
    let Some(n) = c.node(id) else { return false };
    let have = setup.rank(id);
    let part_ok = match n.kind {
        NodeKind::Split => {
            part.is_some_and(|p| (p as usize) < n.parts.len() && (have == 0 || setup.picks.get(id) == Some(&p)))
        }
        _ => part.is_none(),
    };
    free >= 1 && have < n.ranks && part_ok && opens(setup, n)
}

/// Takes entry `e` in `setup` (unchecked: [`can_take`]), appending it to the order.
fn take(setup: &mut CortexSetup, e: &str) {
    ensure_order(setup);
    if content().cortex.theorem(e).is_some() {
        setup.theorems.insert(e.to_string());
    } else {
        let (id, part) = parse_entry(e);
        *crate::state::slot(&mut setup.ranks, id) += 1;
        if let Some(p) = part {
            setup.picks.insert(id.to_string(), p);
        }
    }
    setup.order.push(e.to_string());
}

/// A loaded list's auto-spending (290): while a loadout's list is the plan
/// (`cortex_auto`), each point (or Axiom) free in the build goes to the list's first entry
/// the build can take, entries skipped earlier tried again each time, until none can.
pub fn fill(r: &Rules, g: &mut GameState) {
    while let Some(list) = g.career.cortex_auto.as_ref() {
        let t = target(g);
        // Nothing unmet, nothing to take: no points to work out (305: every day).
        if first_unmet(list, t, |_| true).is_none() {
            break;
        }
        let free = points(r, g).earned.saturating_sub(spent(t));
        let Some(e) = first_unmet(list, t, |e| can_take(Some(g), t, e, free)) else { break };
        take(target_mut(g), &e);
    }
}

/// After a hand edit of the build while a list is loaded: what the build holds beyond the
/// list (a hand take) is appended to it, in the build's order (290's default: a hand take
/// appends).
fn relist(g: &mut GameState) {
    let Some(mut list) = g.career.cortex_auto.take() else { return };
    let mut listed: BTreeMap<String, usize> = BTreeMap::new();
    for e in &list {
        *listed.entry(e.clone()).or_insert(0) += 1;
    }
    for e in order_of(target(g)) {
        match listed.get_mut(&e) {
            Some(n) if *n > 0 => *n -= 1,
            _ => list.push(e),
        }
    }
    g.career.cortex_auto = Some(list);
}

/// Axioms by Cortex sector (270: an Axiom is typed by the branch that gives it).
pub type Axioms = BTreeMap<&'static str, u32>;

/// Axioms earned and not spent on Theorems, by sector.
pub fn free_axioms(g: &GameState, setup: &CortexSetup) -> Axioms {
    free_with(Some(g), setup)
}

/// [`free_axioms`] of what [`earned_with`] counts.
fn free_with(g: Option<&GameState>, setup: &CortexSetup) -> Axioms {
    let spent = axioms_spent_by(setup);
    earned_with(g, setup).into_iter().map(|(s, n)| (s, n.saturating_sub(spent.get(s).copied().unwrap_or(0)))).collect()
}

/// A sector's display name ("Logic"; content's check holds every sector named real).
pub fn sector_name(id: &str) -> &'static str {
    content().cortex.sectors.iter().find(|s| s.id == id).map_or("?", |s| s.name.as_str())
}

/// The sectors of Theorem `t` whose Axiom isn't free in `setup` (270: it costs one of each),
/// by name; empty when it can be learned.
fn missing_axioms(g: Option<&GameState>, setup: &CortexSetup, t: &crate::content::Theorem) -> Vec<&'static str> {
    let free = free_with(g, setup);
    t.sectors.iter().filter(|s| free.get(s.as_str()).copied().unwrap_or(0) == 0).map(|s| sector_name(s)).collect()
}

/// The first sector whose Axioms spent pass those earned, with both counts, if any.
fn overspent(g: Option<&GameState>, setup: &CortexSetup) -> Option<(&'static str, u32, u32)> {
    let earned = earned_with(g, setup);
    axioms_spent_by(setup)
        .into_iter()
        .map(|(s, n)| (s, n, earned.get(s).copied().unwrap_or(0)))
        .find(|&(_, n, e)| n > e)
}

/// The nodes with a rank that trace back to the core through full-rank neighbors: a least
/// fixed point, so two talents (or a loop) can't hold each other up.
fn supported(setup: &CortexSetup) -> BTreeSet<&'static str> {
    let nodes = &content().cortex.nodes;
    let mut sup: BTreeSet<&'static str> = BTreeSet::new();
    let mut grew = true;
    while grew {
        grew = false;
        for n in nodes {
            if sup.contains(n.id.as_str()) || setup.rank(&n.id) == 0 {
                continue;
            }
            if opens_from(n, |p| sup.contains(p) && full_id(setup, p)) {
                sup.insert(&n.id);
                grew = true;
            }
        }
    }
    sup
}

/// Axioms earned, all sectors: the tree's and Earth Tech's held Axiom nodes' (268).
pub fn axioms_earned(g: &GameState, setup: &CortexSetup) -> u32 {
    axioms_earned_by(g, setup).values().sum()
}

/// Axioms earned by sector (270): the tree's, each end node at full rank giving one of its
/// own sector, and Earth Tech's held Axiom nodes', each
/// one of the sector it names (`earth_tech::axioms`).
pub fn axioms_earned_by(g: &GameState, setup: &CortexSetup) -> Axioms {
    earned_with(Some(g), setup)
}

/// [`axioms_earned_by`]; with no game (432: a planner's plan), the tree's alone, so a plan
/// is legal whatever Earth Tech a timeline holds.
fn earned_with(g: Option<&GameState>, setup: &CortexSetup) -> Axioms {
    let mut m = Axioms::new();
    for n in content().cortex.nodes.iter().filter(|n| n.kind == NodeKind::End && full_in(setup, n)) {
        *m.entry(n.sector.as_str()).or_default() += 1;
    }
    if let Some(g) = g {
        for (s, k) in super::earth_tech::axioms(g) {
            *m.entry(s).or_default() += k;
        }
    }
    m
}

/// Axioms spent, all sectors.
pub fn axioms_spent(setup: &CortexSetup) -> u32 {
    axioms_spent_by(setup).values().sum()
}

/// Axioms spent by sector: each learned Theorem takes one of each of its sectors (270).
pub fn axioms_spent_by(setup: &CortexSetup) -> Axioms {
    let c = &content().cortex;
    let mut m = Axioms::new();
    for s in setup.theorems.iter().filter_map(|t| c.theorem(t)).flat_map(|t| t.sectors.iter()) {
        *m.entry(s.as_str()).or_default() += 1;
    }
    m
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
    /// Neither an entrance nor joined to a talent at full rank.
    Locked,
}

pub fn state_of(setup: &CortexSetup, n: &CortexNode, free: u32) -> NodeState {
    let rank = setup.rank(&n.id);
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
fn add_blocker(r: &Rules, g: &GameState, id: &str, part: Option<u32>) -> Option<String> {
    if let Err(e) = open_check(g) {
        return Some(e);
    }
    let n = match node(id) {
        Ok(n) => n,
        Err(e) => return Some(e),
    };
    add_blocker_in(target(g), n, part, free_points(r, g))
}

/// [`add_blocker`] for node `n` in `setup` with `free` points to spend.
fn add_blocker_in(setup: &CortexSetup, n: &CortexNode, part: Option<u32>, free: u32) -> Option<String> {
    if n.kind == NodeKind::Split {
        match part {
            Some(p) if (p as usize) < n.parts.len() => {}
            _ => return Some(format!("{}: pick one of its {} parts", n.label, n.parts.len())),
        }
    } else if part.is_some() {
        return Some(format!("{}: no parts to pick", n.label));
    }
    match state_of(setup, n, free) {
        NodeState::Owned if n.kind == NodeKind::Split => None,
        NodeState::Owned => Some(format!("{}: at full rank", n.label)),
        NodeState::Locked => Some(format!("{}: no talent joined to it is at full rank", n.label)),
        NodeState::Open => Some("no free talent point".into()),
        NodeState::Partial if free == 0 => Some("no free talent point".into()),
        NodeState::Partial | NodeState::Buyable => None,
    }
}

/// Adds a rank of `n` to `setup`, or picks or switches its part (unchecked:
/// [`add_blocker_in`]). A switch of part changes its entries in place (290); it returns the
/// entry changed and what it became, for a loaded list to follow.
fn add_in(t: &mut CortexSetup, n: &CortexNode, part: Option<u32>) -> Option<(String, String)> {
    ensure_order(t);
    let owned = full_in(t, n);
    let old = part.and_then(|p| t.picks.insert(n.id.clone(), p).filter(|&o| o != p));
    let swap = match (old, part) {
        (Some(old), Some(p)) => Some((entry(n, Some(old)), entry(n, Some(p)))),
        _ => None,
    };
    if let Some((from, to)) = &swap {
        swap_entries(&mut t.order, from, to);
    }
    if !owned {
        *t.ranks.entry(n.id.clone()).or_insert(0) += 1;
        t.order.push(entry(n, part));
    }
    swap
}

fn swap_entries(list: &mut [String], from: &str, to: &str) {
    list.iter_mut().filter(|e| *e == from).for_each(|e| *e = to.to_string());
}

/// Adds a rank to a node in the build, or picks or switches a split socket's part (free
/// once owned). A rank beyond the active one works as soon as it can ([`promote`]: now, or
/// the first day a point frees); else it waits for the next retirement, funded by the
/// points pending removals free. Re-adding a pending removal cancels it. A switch of an
/// owned split's part waits for the retirement.
pub fn add(r: &Rules, g: &mut GameState, id: &str, part: Option<u32>) -> Result<(), String> {
    if let Some(e) = add_blocker(r, g, id, part) {
        return Err(e);
    }
    let n = node(id)?;
    // A switch of part changes its entries in place (290), in the build and the list.
    if let (Some((from, to)), Some(l)) = (add_in(target_mut(g), n, part), g.career.cortex_auto.as_mut()) {
        swap_entries(l, &from, &to);
    }
    relist(g);
    promote(r, g);
    Ok(())
}

/// Every queued addition that can work now does, in the build's order (290): an entry's
/// rank when a point is free now, the node opens in the active setup and, for a split, its
/// part is the active one or none is active; a Theorem when the active setup has its Axioms
/// free; repeated until none moves. A start-of-run talent pays then, once a run. A loaded
/// list first fills the build ([`fill`]). After an edit, and each day (Insight may have
/// freed a point: docs/rules/day.md). A respec's empty build waits whole for
/// the retirement (`cortex_plan_waits`).
pub fn promote(r: &Rules, g: &mut GameState) {
    fill(r, g);
    // (458) A respec undone by hand holds later additions back no more.
    if g.career.cortex_plan_waits {
        settle(g);
    }
    // 376: a draft (edits while paused) starts nothing until it is committed.
    if g.career.cortex_plan_waits || g.career.cortex_draft.is_some() {
        return;
    }
    let Some(plan) = g.career.cortex_plan.as_ref() else { return };
    // A plan in its own order with nothing unmet takes nothing: read without copying it
    // (305: every day).
    let none_unmet = !plan.order.is_empty() && first_unmet(&plan.order, &g.career.cortex, |_| true).is_none();
    let want = if none_unmet { Vec::new() } else { order_of(plan) };
    let mut any = false;
    loop {
        let active = &g.career.cortex;
        // Nothing unmet, nothing to take: no points to work out.
        if first_unmet(&want, active, |_| true).is_none() {
            break;
        }
        let free = free_now(r, g);
        let Some(e) = first_unmet(&want, active, |e| can_take(Some(g), active, e, free)) else { break };
        take(&mut g.career.cortex, &e);
        let (id, _) = parse_entry(&e);
        if let Some(n) = content().cortex.node(id) {
            let rank = g.career.cortex.rank(id);
            if let Some(talent) = talent_of(&g.career.cortex, n) {
                pay(g, &talent, rank);
            }
        } else {
            pay(g, &e, 1);
        }
        any = true;
    }
    // A talent may add processors (`processors_add`).
    if any {
        super::economy::refresh(g);
    }
    settle(g);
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
    remove_blocker_in(Some(g), target(g), n)
}

/// [`remove_blocker`] for node `n` in `setup` (`g` none: a plan's own Axioms, [`earned_with`]).
fn remove_blocker_in(g: Option<&GameState>, setup: &CortexSetup, n: &CortexNode) -> Option<String> {
    let mut setup = setup.clone();
    // What a rebuilt tree had already cut off hangs on no talent (458).
    let reached = supported(&setup);
    if !take_rank(&mut setup, &n.id) {
        return Some(format!("{}: no rank to take back", n.label));
    }
    let sup = supported(&setup);
    let c = &content().cortex;
    let stranded: Vec<&str> = setup
        .ranks
        .keys()
        .filter(|x| !sup.contains(x.as_str()) && reached.contains(x.as_str()))
        .filter_map(|x| c.node(x))
        .map(|m| m.label.as_str())
        .collect();
    if !stranded.is_empty() {
        let one = stranded.len() == 1;
        return Some(format!(
            "Can't remove: {} {} on it. Remove {} first.",
            stranded.join(", "),
            if one { "depends" } else { "depend" },
            if one { "it" } else { "them" }
        ));
    }
    if overspent(g, &setup).is_some() {
        return Some(match g {
            // 461: a Theorem not working yet comes out by itself too ([`unlearn`]).
            Some(g)
                if setup
                    .theorems
                    .iter()
                    .any(|t| can_unlearn(g, t) && c.theorem(t).is_some_and(|t| t.sectors.contains(&n.sector))) =>
            {
                "Can't remove: its Axiom pays for a learned Theorem. Take the Theorem back first.".into()
            }
            Some(_) => "Can't remove: its Axiom pays for a learned Theorem. Respec frees it.".into(),
            // 432: a plan's Theorem comes out by itself (`PlanEdit::Unlearn`).
            None => "Can't remove: its Axiom pays for a planned Theorem. Remove the Theorem first.".into(),
        });
    }
    None
}

/// Takes one rank back from the build. A rank the active setup holds is pending: it
/// works until the next retirement, and its point returns only then. A rank only the
/// build held (a waiting addition) simply goes. A loaded list drops its entry (290), and
/// the point freed in the build goes to the list's next entry it can take.
pub fn remove(r: &Rules, g: &mut GameState, id: &str) -> Result<(), String> {
    if let Some(e) = remove_blocker(g, id) {
        return Err(e);
    }
    let held = target(g).rank(id) as usize;
    let took = take_rank(target_mut(g), id);
    assert!(took, "checked");
    if let Some(l) = g.career.cortex_auto.as_mut() {
        drop_held(l, id, held);
    }
    relist(g);
    settle(g);
    promote(r, g);
    Ok(())
}

/// Why learning a Grand Theorem is refused, if it is.
pub fn learn_blocker(g: &GameState, id: &str) -> Option<String> {
    if let Err(e) = open_check(g) {
        return Some(e);
    }
    let Some(t) = content().cortex.theorem(id) else { return Some(format!("cortex: no theorem {id:?}")) };
    learn_blocker_in(Some(g), target(g), t)
}

/// [`learn_blocker`] for Theorem `t` in `setup` (`g` none: a plan's own Axioms).
fn learn_blocker_in(g: Option<&GameState>, setup: &CortexSetup, t: &crate::content::Theorem) -> Option<String> {
    if setup.theorems.contains(&t.id) {
        return Some(format!("{}: learned already", t.label));
    }
    let missing = missing_axioms(g, setup, t);
    (!missing.is_empty()).then(|| {
        let names = match missing.as_slice() {
            [one] => one.to_string(),
            [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
            [] => unreachable!(),
        };
        format!("{}: needs a free {names} Axiom (one of each of its branches)", t.label)
    })
}

/// [`learn_blocker`] is none: the Theorem can be learned now (305: the view asks for every
/// Theorem, and `learn_blocker` writes a refusal for each it blocks).
pub fn can_learn(g: &GameState, id: &str) -> bool {
    let Some(t) = content().cortex.theorem(id) else { return false };
    let setup = target(g);
    unlocked(g) && !setup.theorems.contains(id) && missing_axioms(Some(g), setup, t).is_empty()
}

/// Learns a Theorem in the build: at once when the active setup has the Axioms free,
/// else at the next retirement.
pub fn learn(r: &Rules, g: &mut GameState, id: &str) -> Result<(), String> {
    if let Some(e) = learn_blocker(g, id) {
        return Err(e);
    }
    take(target_mut(g), id);
    relist(g);
    promote(r, g);
    Ok(())
}

/// (461) Whether Theorem `id` can be taken back: learned in the build, and either not in the
/// active setup or (learned again after a respec) learned in the open draft. One that works
/// takes a respec, as before.
pub fn can_unlearn(g: &GameState, id: &str) -> bool {
    let drafted = g.career.cortex_draft.as_ref().is_some_and(|b| !b.theorems.contains(id));
    unlocked(g) && target(g).theorems.contains(id) && (drafted || !g.career.cortex.theorems.contains(id))
}

/// (461) Takes back a Theorem [`can_unlearn`] allows: its Axioms are free in the build again at
/// once, as a talent's point is ([`remove`]). A loaded list drops its entry.
pub fn unlearn(r: &Rules, g: &mut GameState, id: &str) -> Result<(), String> {
    open_check(g)?;
    let t = content().cortex.theorem(id).ok_or_else(|| format!("cortex: no theorem {id:?}"))?;
    if !target(g).theorems.contains(id) {
        return Err(format!("{}: not learned", t.label));
    }
    if !can_unlearn(g, id) {
        return Err(format!("{}: it works already. Respec frees it.", t.label));
    }
    let build = target_mut(g);
    ensure_order(build);
    build.theorems.remove(id);
    build.order.retain(|e| e != id);
    if let Some(l) = g.career.cortex_auto.as_mut() {
        l.retain(|e| e != id);
    }
    relist(g);
    settle(g);
    promote(r, g);
    Ok(())
}

/// Queues an empty build: every point and Axiom back at the next retirement, free. A
/// loaded list goes with it (290): the player places points until another load.
pub fn respec(g: &mut GameState) -> Result<(), String> {
    open_check(g)?;
    *target_mut(g) = CortexSetup::default();
    g.career.cortex_plan_waits = true;
    g.career.cortex_auto = None;
    settle(g);
    Ok(())
}

/// What saving talents writes (290): the build with its order, or while a list is loaded,
/// the whole list (entries not yet taken too).
pub fn saved_setup(g: &GameState) -> CortexSetup {
    let mut setup = target(g).clone();
    setup.order = match &g.career.cortex_auto {
        Some(l) => l.clone(),
        None => order_of(&setup),
    };
    setup
}

/// A talent setup's name as kept (360): as a saved program's (trimmed, not empty, at most
/// `loadout_name_max` characters).
fn setup_name(r: &Rules, name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("A talent setup needs a name".to_string());
    }
    let max = r.p.programs.loadout_name_max;
    if name.chars().count() > max {
        return Err(format!("A talent setup's name is at most {max} characters"));
    }
    Ok(name.to_string())
}

fn saved_mut(g: &mut GameState, at: u32) -> Result<&mut TalentSetup, String> {
    let n = g.career.talents.len();
    g.career.talents.get_mut(at as usize).ok_or_else(|| format!("Talent setup {}: there are {n}", at + 1))
}

/// Saves the build into the Talents library (360): a new setup (`slot` `None`; the library
/// has no cap) or over setup `slot`, named `name`: [`saved_setup`].
/// (432) With `plan`, the planner's plan is saved instead, the build untouched: it must be
/// a legal tree in its own order ([`plan_checked`]), of any size.
pub fn save_setup(
    r: &Rules,
    g: &mut GameState,
    slot: Option<u32>,
    name: &str,
    plan: Option<&CortexSetup>,
) -> Result<(), String> {
    open_check(g)?;
    let name = setup_name(r, name)?;
    let setup = match plan {
        Some(p) => plan_checked(p)?,
        None => saved_setup(g),
    };
    // 389: a new save under a name the library holds replaces the first setup of that name.
    let slot = slot.or_else(|| setup_named(g, Some(&name)));
    match slot {
        None => g.career.talents.push(TalentSetup { name, setup }),
        Some(i) => *saved_mut(g, i)? = TalentSetup { name, setup },
    }
    Ok(())
}

pub fn rename_setup(r: &Rules, g: &mut GameState, at: u32, name: &str) -> Result<(), String> {
    let name = setup_name(r, name)?;
    saved_mut(g, at)?.name = name;
    Ok(())
}

/// Removes a saved setup; later ones move up. A plan loaded from it goes on (it is the
/// career's own list since the load).
pub fn delete_setup(g: &mut GameState, at: u32) -> Result<(), String> {
    saved_mut(g, at)?;
    g.career.talents.remove(at as usize);
    Ok(())
}

/// The first saved talent setup named `name` (360: `load talents "<name>"`).
pub fn setup_named(g: &GameState, name: Option<&str>) -> Option<u32> {
    let name = name?.trim();
    g.career.talents.iter().position(|t| t.name == name).map(|i| i as u32)
}

/// Replaces the whole Talents library with `talents` (360: the web client's copy kept
/// outside the save, as the program library's, 344). Each name is checked as a save's.
pub fn import_setups(r: &Rules, g: &mut GameState, talents: &[TalentSetup]) -> Result<(), String> {
    let mut kept = Vec::with_capacity(talents.len());
    for t in talents {
        kept.push(TalentSetup { name: setup_name(r, &t.name)?, setup: t.setup.clone() });
    }
    g.career.talents = kept;
    Ok(())
}

/// Why saved setup `at` can't be loaded now, if it can't: the Cortex not open, or no such
/// setup. Too few points or Axioms never refuse it (290).
pub fn load_blocker(g: &GameState, at: u32) -> Option<String> {
    if let Err(e) = open_check(g) {
        return Some(e);
    }
    g.career.talents.get(at as usize).is_none().then(|| format!("Talent setup {}: no such setup", at + 1))
}

/// Saved setup `at` is already the plan being followed (293: `load talents` is then
/// done): its list is the auto-spending's.
pub fn following(g: &GameState, at: u32) -> bool {
    match (g.career.talents.get(at as usize), &g.career.cortex_auto) {
        (Some(saved), Some(list)) => *list == order_of(&saved.setup),
        _ => false,
    }
}

/// The entries a saved setup lists (290): its talent ranks and Theorems, in its order.
pub fn listed(setup: &CortexSetup) -> u32 {
    order_of(setup).len() as u32
}

/// Loads a saved talent setup (290; 360: from the Talents library): a free respec into it.
/// Its ordered list becomes the plan (`cortex_auto`)
/// and the build is filled from it with the points earned, in order ([`fill`]). What the
/// active setup holds now and can take now does; a removal still waits for the retirement,
/// so a different build fills open slots now and swaps the rest then. From then on each
/// new point or Axiom goes to the list's first entry the build can take.
pub fn load_setup(r: &Rules, g: &mut GameState, at: u32) -> Result<(), String> {
    if let Some(e) = load_blocker(g, at) {
        return Err(e);
    }
    let saved = &g.career.talents[at as usize].setup;
    g.career.cortex_auto = Some(order_of(saved));
    g.career.cortex_plan = Some(CortexSetup::default());
    g.career.cortex_plan_waits = false;
    promote(r, g);
    settle(g);
    Ok(())
}

// ---- The planner (432, Matt, Dec 20; docs/rules/cortex.md, *Planner*) ----
//
// A plan is a setup the client holds as display state: nothing of it is in the game's
// state. These functions take no game: the tree's rules (its lines, pick-one sockets,
// bridges, what a removal strands, a Theorem's Axioms) with the point limit lifted, and
// only the plan's own Axioms (Earth Tech's go with a timeline; a plan is for any).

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

/// A setup as a plan: its entries in its order ([`order_of`]), each taken when the talents
/// before it allow, with no point limit; one that can't be yet is tried again after each
/// take, and one that never can (not this tree's, no neighbor held) is left out. So
/// every entry of the result can be taken once those before it are: loaded with fewer
/// points than it lists, its nodes are taken in its order ([`fill`]; a Theorem costs no
/// point, so `fill` learns one as soon as its Axioms are free, ahead of nodes still waiting
/// for points).
pub fn plan_from(setup: &CortexSetup) -> CortexSetup {
    let list = order_of(setup);
    let mut plan = CortexSetup::default();
    while let Some(e) = first_unmet(&list, &plan, |e| can_take(None, &plan, e, 1)) {
        take(&mut plan, &e);
    }
    plan
}

/// A plan as sent with a save: itself when it is a legal tree in its own order (what
/// [`plan_from`] makes of it), else refused.
fn plan_checked(plan: &CortexSetup) -> Result<CortexSetup, String> {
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

/// Where a talent's effect comes from: a node (its part `k` for a split) or a Theorem.
#[derive(Clone)]
pub(crate) enum Holder {
    Node(&'static str, Option<u32>),
    Theorem(&'static str),
}

/// Every key's talent terms, in product order (nodes in content order, then Theorems),
/// found once: `modifier` asks for a key many times a day, and a scan of the table for each
/// ask tripled a sim career's time.
pub(crate) type Terms = Vec<(Holder, &'static str, &'static EffectTerm)>;

pub(crate) fn index(key: &str) -> Option<&'static Terms> {
    type Ix = BTreeMap<&'static str, Terms>;
    static INDEX: OnceLock<Ix> = OnceLock::new();
    INDEX
        .get_or_init(|| {
            let c = &content().cortex;
            let mut ix: Ix = BTreeMap::new();
            let mut put = |h: Holder, talent: &str| {
                if let Some(e) = c.effect(talent) {
                    for t in &e.effects {
                        ix.entry(t.key.as_str()).or_default().push((h.clone(), e.talent.as_str(), t));
                    }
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

/// Each live talent term naming `key`: (talent id, the term, its rank), nodes in content
/// order with their picked part, then Theorems.
fn live(g: &GameState, key: &str, f: impl FnMut(&'static str, &'static EffectTerm, u32)) {
    if g.career.cortex.is_empty() {
        return;
    }
    live_in(g, index(key), f);
}

/// [`live`] over `list`, the key's terms ([`index`]).
fn live_in(g: &GameState, list: Option<&'static Terms>, mut f: impl FnMut(&'static str, &'static EffectTerm, u32)) {
    let setup = &g.career.cortex;
    if setup.is_empty() {
        return;
    }
    let Some(list) = list else { return };
    for (h, talent, t) in list {
        let rank = match h {
            Holder::Node(id, part) => match setup.ranks.get(*id) {
                Some(&rank) if part.is_none() || setup.picks.get(*id) == part.as_ref() => rank,
                _ => continue,
            },
            Holder::Theorem(id) if setup.theorems.contains(*id) => 1,
            Holder::Theorem(_) => continue,
        };
        f(talent, t, rank);
    }
}

/// Each live talent's factor on a modifier key whose terms are `list` ([`index`]): (talent
/// id, `1 + per_rank × rank`), nodes in content order with their picked part, then Theorems.
/// A decaying term (Epiphany) adds `per_rank × rank × decay^years`, years into the run, once
/// the career has retired (nothing before its first retirement).
pub(crate) fn sources_in(r: &Rules, g: &GameState, list: Option<&'static Terms>, mut f: impl FnMut(&'static str, Fx)) {
    live_in(g, list, |talent, t, rank| {
        let mut add = t.per_rank.mul_int(i64::from(rank));
        if let Some(decay) = t.decay_per_year {
            if g.career.retirements == 0 {
                return;
            }
            let years = crate::modules::timeline::years(r, g.run.day);
            add = add * crate::math::pow_frac(decay, years).unwrap_or(Fx::ZERO);
        }
        f(talent, Fx::ONE + add);
    });
}

/// A talent key's sum over the held talents: Σ `per_rank` × rank (0 with none).
pub fn bonus(g: &GameState, key: &str) -> Fx {
    let mut sum = Fx::ZERO;
    parts(g, key, |_, v| sum += v);
    sum
}

/// Each held talent's part of a talent key's sum ([`bonus`]): (talent id, `per_rank` × rank).
pub fn parts(g: &GameState, key: &str, mut f: impl FnMut(&'static str, Fx)) {
    debug_assert!(TALENT_KEYS.contains(&key), "unknown talent key {key:?}");
    live(g, key, |talent, t, rank| f(talent, t.per_rank.mul_int(i64::from(rank))));
}

/// Income a day from talents (`science_per_day`, `credits_per_day`, and
/// `insight_per_day_per_rank` × the positive ideology ranks summed): produced as buildings'
/// output is, so it counts as earned (day step after the buildings). The Insight is flat
/// (455): no `insight_yield_mult` source multiplies it, and a retirement's gap, which plays no
/// days, pays none.
pub fn day(r: &Rules, g: &mut GameState) {
    if g.career.cortex.is_empty() {
        return;
    }
    let science = bonus(g, "science_per_day");
    let credits = bonus(g, "credits_per_day");
    let insight = bonus(g, "insight_per_day_per_rank").mul_int(super::ideology::positive_ranks(r, g));
    if science > Fx::ZERO {
        super::attention::produce(r, g, "cortex", "science", science);
    }
    if credits > Fx::ZERO {
        super::attention::produce(r, g, "cortex", "credits", credits);
    }
    if insight > Fx::ZERO {
        super::attention::produce(r, g, "cortex", INSIGHT, insight);
    }
}

/// The Humanist factor on Insight yield: `1 + per_rank × max(0, rank)`.
pub fn humanist_factor(r: &Rules, g: &GameState) -> Fx {
    let rank = super::ideology::rank(r, g, YIELD_AXIS).max(0);
    Fx::ONE + r.p.cortex.humanist_yield_per_rank.mul_int(rank)
}

/// A talent's display name: its name ("Head start", "Epiphany"), a part's ("Overclock"), or for
/// an unnamed one its effect's text ("Boredom cap +1000") or a pair's sectors ("Serenity + Logic").
pub fn talent_name(talent: &str) -> String {
    let c = &content().cortex;
    if let Some(t) = c.theorem(talent) {
        return t.label.clone();
    }
    match talent.split_once('#') {
        Some((id, k)) => {
            let n = c.node(id);
            let part = n.and_then(|n| k.parse::<usize>().ok().and_then(|k| n.part_labels.get(k)));
            part.map_or_else(|| talent.to_string(), |p| p.clone())
        }
        None => c.node(talent).map_or(talent, |n| &n.label).to_string(),
    }
}

/// The record a fall passes down: the ended timeline whose Insight times its wave bonus is
/// the best (324).
pub fn record(r: &Rules, g: &GameState) -> super::timeline::Record {
    super::timeline::records(r, g).insight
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

/// What a new timeline starts with: `timeline_carry` × the record × its wave bonus.
pub fn carry_due(r: &Rules, g: &GameState) -> Fx {
    carry_for(r, &record(r, g))
}

/// `timeline_carry` × an Insight record × its wave bonus (324).
pub fn carry_for(r: &Rules, record: &super::timeline::Record) -> Fx {
    record.value * r.p.cortex.timeline_carry * record.bonus
}
