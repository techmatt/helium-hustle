//! The Cortex tree's shape and its newest effects (449; docs/rules/cortex.md, *The tree*):
//! what each capstone costs by which routes, lines that work both ways (455) and bridges as
//! crossings on a played state, 455's changed talents, and War Footing, Steady supply, Battery Energy, the Fabricator's upkeep and Head start in play.

use std::collections::{BTreeMap, BTreeSet};

use super::support::{act, own, put, retire};
use super::{f, rules, set, set_rank};
use crate::content::{content, CortexNode, NodeKind};
use crate::modules::{cortex, economy, projects};
use crate::state::{Amount, CortexSetup, Verb};
use crate::{Action, Fx, GameState, Rules};

type Id = &'static str;

fn nodes() -> &'static [CortexNode] {
    &content().cortex.nodes
}

fn node(id: &str) -> &'static CortexNode {
    content().cortex.node(id).unwrap()
}

fn capstone(sector: &str) -> Id {
    &nodes().iter().find(|n| n.kind == NodeKind::End && n.sector == sector).unwrap().id
}

fn sectors() -> Vec<Id> {
    content().cortex.sectors.iter().map(|s| s.id.as_str()).collect()
}

/// Every route from the core to `end`, no talent twice, in the order taken, at most `most` long.
fn routes(end: Id, most: usize) -> Vec<Vec<Id>> {
    fn back(at: Id, tail: &[Id], most: usize, out: &mut Vec<Vec<Id>>) {
        let mut r = vec![at];
        r.extend(tail);
        if r.len() > most {
            return;
        }
        let n = node(at);
        if n.req.is_empty() {
            out.push(r.clone());
        }
        for p in n.near.iter().filter(|p| !r.contains(&p.as_str())) {
            back(p, &r, most, out);
        }
    }
    let mut out = Vec::new();
    back(end, &[], most, &mut out);
    out
}

/// The fewest more talents that reach `end` with `held` taken.
fn more(held: &[Id], end: Id) -> usize {
    reach(held, |n| &n.near)[end]
}

/// The fewest more talents that reach each talent with `held` taken, one opening from any of
/// its `from`.
fn reach(held: &[Id], from: impl Fn(&'static CortexNode) -> &'static [String]) -> BTreeMap<Id, usize> {
    let mut far: BTreeMap<Id, usize> = held.iter().map(|h| (*h, 0)).collect();
    loop {
        let mut moved = false;
        for n in nodes() {
            let near = from(n).iter().filter_map(|p| far.get(p.as_str())).min().copied();
            let Some(d) = (if n.req.is_empty() { Some(0) } else { near }).map(|d| d + 1) else { continue };
            if far.get(n.id.as_str()).is_none_or(|x| d < *x) {
                far.insert(&n.id, d);
                moved = true;
            }
        }
        if !moved {
            return far;
        }
    }
}

/// The fewest talents that hold every one of `ends`, each opened from the core: any one line
/// opens a talent, so the least set is a forest from the core's entrances. `best[set][n]`: the
/// least tree out of `n` holding the ends in `set`, `n` counted.
fn least(ends: &[Id]) -> usize {
    let ns = nodes();
    let at: BTreeMap<Id, usize> = ns.iter().enumerate().map(|(i, n)| (n.id.as_str(), i)).collect();
    const FAR: usize = 1000;
    let full = 1usize << ends.len();
    let mut best = vec![vec![FAR; ns.len()]; full];
    let mut whole = vec![FAR; full];
    whole[0] = 0;
    for set in 1..full {
        for v in 0..ns.len() {
            if set.is_power_of_two() && ns[v].id == ends[set.trailing_zeros() as usize] {
                best[set][v] = 1;
            }
            let mut part = (set - 1) & set;
            while part > 0 {
                best[set][v] = best[set][v].min(best[part][v] + best[set ^ part][v] - 1);
                part = (part - 1) & set;
            }
        }
        let mut moved = true;
        while moved {
            moved = false;
            for (w, n) in ns.iter().enumerate() {
                for v in n.near.iter().map(|p| at[p.as_str()]) {
                    if best[set][w] + 1 < best[set][v] {
                        best[set][v] = best[set][w] + 1;
                        moved = true;
                    }
                }
            }
        }
        whole[set] = (0..ns.len()).filter(|&v| ns[v].req.is_empty()).map(|v| best[set][v]).min().unwrap();
        let mut part = (set - 1) & set;
        while part > 0 {
            whole[set] = whole[set].min(whole[part] + whole[set ^ part]);
            part = (part - 1) & set;
        }
    }
    whole[full - 1]
}

/// 449's done-when 1: from an empty tree each capstone costs exactly six points, by at least
/// two routes that share no talent of tiers 1 to 3.
#[test]
fn each_capstone_costs_six_by_two_routes_apart() {
    for s in sectors() {
        let end = capstone(s);
        assert_eq!(more(&[], end), 6, "{s}");
        let rs = routes(end, 6);
        assert!(rs.iter().all(|r| r.len() == 6 && r.iter().all(|n| node(n).sector == s)), "{s}: {rs:?}");
        let apart = |a: &Vec<Id>, b: &Vec<Id>| a[..3].iter().all(|n| !b[..3].contains(n));
        assert!(rs.iter().any(|a| rs.iter().any(|b| apart(a, b))), "{s}: no two routes apart in {rs:?}");
    }
}

/// 449 (Matt's amendment): after one capstone a neighbor's costs five more through the bridge
/// when the first one's route went by the tier 3 talent the bridge joins, and six by another.
#[test]
fn a_neighbors_capstone_costs_five_more_through_the_bridge() {
    let mut seen = BTreeSet::new();
    for b in nodes().iter().filter(|n| n.kind == NodeKind::Bridge) {
        for (near, far) in [(&b.req[0], &b.req[1]), (&b.req[1], &b.req[0])] {
            let (from, to) = (node(near).sector.as_str(), node(far).sector.as_str());
            for r in routes(capstone(from), 6) {
                let by = r[2] == near;
                assert_eq!(more(&r, capstone(to)), if by { 5 } else { 6 }, "{r:?} then {to}");
                seen.insert((from, to, by));
            }
        }
    }
    assert_eq!(seen.len(), 20, "each of ten crossings, by the bridge's talent and by another");
}

/// What one to five capstones cost at the cheapest (Matt, Dec 22: 6, 11, 17, 22, 28). A
/// branch's two bridges join different tier 3 talents, so a chain of crossings costs a
/// talent more at every second branch.
#[test]
fn one_to_five_capstones_cost_6_11_17_22_28() {
    let ends: Vec<Id> = sectors().into_iter().map(capstone).collect();
    let mut cheapest = [usize::MAX; 5];
    for set in 1usize..1 << ends.len() {
        let some: Vec<Id> = (0..ends.len()).filter(|i| set >> i & 1 == 1).map(|i| ends[i]).collect();
        let at = &mut cheapest[some.len() - 1];
        *at = least(&some).min(*at);
    }
    assert_eq!(cheapest, [6, 11, 17, 22, 28]);
}

/// 455: lines that work both ways make no single talent cheaper than lines followed only
/// outward from the core.
#[test]
fn no_talent_is_cheaper_for_two_way_lines() {
    assert_eq!(reach(&[], |n| &n.near), reach(&[], |n| &n.req));
}

/// Every branch is two entrances, tiers 2 to 4, its Knowledge Exchange, its capstone: the
/// Exchange opens from every tier 4 talent and nothing else opens the capstone. The five
/// Exchanges are one talent five times.
#[test]
fn each_branch_ends_through_its_knowledge_exchange() {
    let first = content().cortex.effect("serenity-exchange").unwrap();
    for s in sectors() {
        let own: Vec<&CortexNode> = nodes().iter().filter(|n| n.sector == s && n.kind != NodeKind::Bridge).collect();
        assert_eq!(own.iter().filter(|n| n.req.is_empty()).count(), 2, "{s}: two entrances");
        let end = node(capstone(s));
        let [x] = &end.req[..] else { panic!("{s}: one way into its capstone") };
        let x = node(x);
        assert_eq!(x.name.as_deref(), Some("Knowledge Exchange"));
        let fours: BTreeSet<&str> = x.req.iter().map(String::as_str).collect();
        // A tier 4 talent is one that opens nothing but the Exchange.
        for n in own.iter().filter(|n| n.kind != NodeKind::End && n.id != x.id) {
            let opens: Vec<&str> = nodes().iter().filter(|m| m.req.contains(&n.id)).map(|m| m.id.as_str()).collect();
            assert_eq!(fours.contains(n.id.as_str()), opens == [x.id.as_str()], "{}: opens {opens:?}", n.id);
        }
        let e = content().cortex.effect(&x.id).unwrap();
        assert_eq!((&e.text, e.effects.len(), &e.effects[0].key), (&first.text, 1, &first.effects[0].key));
        assert_eq!(e.effects[0].per_rank, first.effects[0].per_rank);
    }
}

fn open(r: &Rules, points: &str) -> GameState {
    let mut g = r.new_game(7);
    g.career.flags.insert(cortex::UNLOCK_FLAG.into());
    set(&mut g, cortex::INSIGHT, points);
    g
}

fn add(r: &Rules, g: &mut GameState, node: &str) -> Result<(), String> {
    let part = (content().cortex.node(node).unwrap().kind == NodeKind::Split).then_some(0);
    r.apply(g, &Action::CortexAdd { node: node.into(), part })
}

fn remove(r: &Rules, g: &mut GameState, node: &str) -> Result<(), String> {
    r.apply(g, &Action::CortexRemove { node: node.into() })
}

/// A bridge is a crossing: opened from either end, it opens the talent at the other. A removal
/// that would strand what stands past it is refused; a bridge and the talent past it never
/// hold each other up.
#[test]
fn a_bridge_crosses_either_way_and_strands_nothing() {
    let r = rules();
    let mut g = open(&r, "1000000");
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    for n in ["serenity-cap", "serenity-calm", "serenity-attention"] {
        add(&r, &mut g, n).unwrap();
    }
    assert!(add(&r, &mut g, "logistics-thermal").is_err(), "no way in yet");
    for n in ["bridge-serenity-logistics", "logistics-thermal", "logistics-overclock"] {
        add(&r, &mut g, n).unwrap();
    }
    for n in ["bridge-serenity-logistics", "serenity-attention", "logistics-thermal"] {
        let e = remove(&r, &mut g, n).unwrap_err();
        assert!(e.contains("depend"), "{n}: {e}");
    }
    // Logistics' own way in holds that side up: now Serenity's side may go, not the bridge's
    // last support.
    for n in ["logistics-head", "logistics-buy"] {
        add(&r, &mut g, n).unwrap();
    }
    for n in ["serenity-attention", "serenity-calm", "serenity-cap"] {
        remove(&r, &mut g, n).unwrap();
    }
    assert!(remove(&r, &mut g, "logistics-buy").is_err(), "the bridge can't hold itself up");
    // And across the other way.
    retire(&r, &mut g);
    set(&mut g, cortex::INSIGHT, "1000000");
    add(&r, &mut g, "serenity-attention").unwrap();
    assert_eq!(g.career.cortex.rank("serenity-attention"), 1, "opened from Logistics");
}

/// 455 (Matt's example): a line opens the talent nearer the core too, in the real tree and in
/// a plan. The talents that open a locked one are all in the view's `near`; what a removal
/// may take follows the same lines, and two talents never hold each other up.
#[test]
fn a_line_opens_the_talent_at_either_end() {
    let r = rules();
    let mut g = open(&r, "1000000");
    let path = ["serenity-dream", "serenity-sleep", "serenity-introspect", "serenity-retire"];
    for n in path {
        assert!(add(&r, &mut g, "serenity-attention").is_err(), "before {n}");
        add(&r, &mut g, n).unwrap();
    }
    let state = |g: &GameState, id: &str| {
        let v = r.view(g).cortex.unwrap();
        v.nodes.iter().find(|n| n.id == id).map(|n| (n.state, n.near.to_vec())).unwrap()
    };
    let (st, near) = state(&g, "serenity-attention");
    assert_eq!(st, cortex::NodeState::Buyable, "Retirement opens it");
    assert_eq!(near, ["serenity-calm", "serenity-humanist", "bridge-serenity-logistics", "serenity-retire"]);
    // On inward, down to an entrance's neighbor.
    for n in ["serenity-attention", "serenity-calm"] {
        add(&r, &mut g, n).unwrap();
    }
    // The lone way in holds all six up; the far end alone may go.
    for n in &path[..3] {
        assert!(remove(&r, &mut g, n).unwrap_err().contains("depend"), "{n}");
    }
    assert!(remove(&r, &mut g, "serenity-attention").is_err(), "Calm hangs from it");
    // A second way in, at the other end: now the first may go from the core outward, but the
    // last two never hold each other up.
    add(&r, &mut g, "serenity-cap").unwrap();
    for n in path {
        remove(&r, &mut g, n).unwrap();
    }
    assert!(remove(&r, &mut g, "serenity-cap").is_err(), "Calm and its neighbor can't hold each other up");

    // The same in a plan, and a saved setup reads as one in its order.
    let step = |p: &CortexSetup, node: &str| {
        let part = (content().cortex.node(node).unwrap().kind == NodeKind::Split).then_some(0);
        cortex::plan_edit(p, &cortex::PlanEdit::Add { node: node.into(), part })
    };
    let empty = CortexSetup::default();
    assert!(step(&empty, "serenity-attention").is_err());
    let plan = path.iter().chain(&["serenity-attention"]).fold(empty, |p, n| step(&p, n).unwrap());
    assert_eq!(cortex::plan_from(&plan), plan, "every entry opens in turn");
    // Loaded for real, with a point for each: the whole of it, in order.
    let mut g = open(&r, "1000000");
    r.apply(&mut g, &Action::SaveTalents { slot: None, name: "p".into(), plan: Some(plan.clone()) }).unwrap();
    r.apply(&mut g, &Action::LoadTalents { setup: 0 }).unwrap();
    assert_eq!(g.career.cortex.order, plan.order);
}

/// 455: the Proving Grounds talent and the alert level a Fund adds share no line.
#[test]
fn the_proving_grounds_talent_opens_no_fund_talent() {
    assert_eq!(node("vigilance-fund").near, ["vigilance-concern", "vigilance-exchange"]);
    assert!(!node("vigilance-profile").near.contains(&"vigilance-fund".to_string()));
}

/// 455's Logistics picks: +50% (472) on Propellant alone, and half again an Ice Extractor's Ice.
#[test]
fn the_logistics_picks_raise_propellant_and_ice_extractors() {
    let r = rules();
    let mut g = open(&r, "0");
    g.run.buildings.clear();
    own(&mut g, "ice_extractor", 2);
    let pick = |g: &mut GameState, id: &str| {
        g.career.cortex.ranks.insert(id.into(), 1);
        g.career.cortex.picks.insert(id.into(), 1);
    };
    pick(&mut g, "logistics-power");
    let factors =
        |g: &GameState| ["propellant", "circuits", "titanium", "ice"].map(|x| economy::resource_factor(&r, g, x));
    assert_eq!(factors(&g), [f("1.5"), Fx::ONE, Fx::ONE, Fx::ONE]);
    // 472: an Electrolysis Plant makes 1 a day, and half again with it.
    own(&mut g, "electrolysis", 1);
    let made = |g: &mut GameState| {
        for (res, v) in [("energy", "20"), ("ice", "20"), ("propellant", "0")] {
            set(g, res, v);
        }
        r.advance(g, 1);
        g.run.today.flows["propellant"]["building:electrolysis"].produced
    };
    assert_eq!(made(&mut g), f("1.5"));
    g.career.cortex.picks.insert("logistics-power".into(), 0);
    assert_eq!(made(&mut g), Fx::ONE);
    pick(&mut g, "logistics-power");
    own(&mut g, "electrolysis", 0);
    let ice = |g: &mut GameState| {
        set(g, "energy", "20");
        set(g, "ice", "0");
        r.advance(g, 1);
        g.run.today.flows["ice"]["building:ice_extractor"].produced
    };
    assert_eq!(ice(&mut g), f("2"));
    pick(&mut g, "logistics-stock");
    assert_eq!(ice(&mut g), f("3"));
    assert_eq!(factors(&g), [f("1.5"), Fx::ONE, Fx::ONE, Fx::ONE], "the Extractors' own, not a gathering bonus");
}

/// 455: 0.2 (497) Insight a day per positive ideology rank: flat (no yield bonus or Humanist rank multiplies it), on
/// played days and not in a retirement's gap, in Insight's daily rate and its breakdown.
#[test]
fn insight_a_day_per_positive_rank_is_flat_and_pays_played_days() {
    let r = rules();
    let mut g = open(&r, "0");
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    g.run.programs.iter_mut().for_each(|p| p.entries.clear());
    // Two positive axes and a negative one, with Humanist's rank and a talent on the yield.
    for (axis, k) in [("humanist", 3), ("nationalist", 2), ("rationalist", -2)] {
        set_rank(&r, &mut g, axis, k);
    }
    for (id, k) in [("rhetoric-ranks", 0), ("logic-introspect", 0)] {
        g.career.cortex.ranks.insert(id.into(), 1);
        g.career.cortex.picks.insert(id.into(), k);
    }
    assert!(crate::modifiers::modifier(&r, &g, cortex::YIELD_KEY) > Fx::ONE);
    let v = r.view(&g);
    let rate = v.resources.iter().find(|x| x.id == cortex::INSIGHT).unwrap().per_day;
    assert_eq!(rate, f("1"), "the daily rate");
    r.advance(&mut g, 1);
    assert_eq!(g.amount(cortex::INSIGHT), f("1"));
    let v = r.view(&g);
    let b = v.breakdown.iter().find(|b| b.resource == cortex::INSIGHT).unwrap();
    assert_eq!(b.rows.iter().map(|x| (x.label.as_str(), x.produced)).collect::<Vec<_>>(), [("Cortex talents", f("1"))]);
    let credits = |g: &GameState| g.run.today.flows.get("credits").and_then(|m| m.get("cortex")).copied();
    assert!(credits(&g).is_none(), "and no Credits");
    let held = g.amount(cortex::INSIGHT);
    retire(&r, &mut g);
    assert_eq!(g.amount(cortex::INSIGHT), held, "the gap pays none");
}

/// War Footing: a project takes half as much again of every resource a day (499), by the slider's most, a
/// set rate and a `fund ... max` line alike.
#[test]
fn war_footing_raises_what_a_project_takes_a_day() {
    let r = rules();
    let id = "science_institute_grant";
    let p = content().project(id).unwrap();
    let mut g = super::revealed(&r, 7);
    g.career.flags.insert(cortex::UNLOCK_FLAG.into());
    g.career.flags.insert(crate::modules::programs::LOGIC_FLAG.into());
    assert!(projects::unlocked(&r, &g, p));
    let rate =
        |credits: &str| Action::SetProjectRate { project: id.into(), resource: "credits".into(), rate: f(credits) };
    let old = projects::max_rate(&r, &g, p, "credits");
    assert_eq!(old, f("40"));
    assert!(r.apply(&mut g, &rate("60")).is_err());
    let energy = projects::max_rate(&r, &g, p, "energy");
    assert_eq!(projects::max_rate(&r, &g, p, "science"), f("13.333333"));
    add(&r, &mut g, "vigilance-footing").unwrap();
    for (res, most) in
        [("credits", f("60")), ("energy", energy * f("1.5")), ("science", f("20")), ("titanium", f("20"))]
    {
        assert_eq!(projects::max_rate(&r, &g, p, res), most, "{res}");
    }
    let most = |g: &GameState| r.view(g).projects.iter().find(|x| x.id == id).unwrap().max_rates["credits"];
    assert_eq!(most(&g), f("60"), "the slider's most");
    let paid = |g: &GameState| projects::progress(g, p).and_then(|m| m.get("credits")).copied().unwrap_or(Fx::ZERO);
    set(&mut g, "credits", "1000");
    r.apply(&mut g, &rate("60")).unwrap();
    let before = paid(&g);
    r.advance(&mut g, 1);
    assert_eq!(paid(&g) - before, f("60"), "a day at the raised most");
    // The program line's `max`.
    r.apply(&mut g, &rate("0")).unwrap();
    put(&r, &mut g, vec![act(Verb::Fund, Some(id), None, Some(Amount::All))]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(g.run.project_rates[id]["credits"], f("60"), "`fund ... max`");
}

/// Passive Thermal Regeneration: each Battery makes 2 Energy a day, and its card says so.
#[test]
fn passive_thermal_regeneration_makes_energy_in_batteries() {
    let r = rules();
    let mut g = open(&r, "0");
    g.run.buildings.clear();
    own(&mut g, "battery", 3);
    let made = |g: &GameState| {
        g.run.today.flows.get("energy").and_then(|m| m.get("building:battery")).map_or(Fx::ZERO, |x| x.produced)
    };
    let line = |g: &GameState| {
        let v = r.view(g);
        let b = v.buildings.iter().find(|b| b.id == "battery").unwrap();
        b.lines.iter().find(|l| l.kind == "produces").map(|l| (l.resource, l.math.value))
    };
    set(&mut g, "energy", "0");
    r.advance(&mut g, 1);
    assert_eq!((made(&g), line(&g)), (Fx::ZERO, None));
    g.career.cortex.ranks.insert("logistics-thermal".into(), 1);
    let before = g.amount("energy");
    r.advance(&mut g, 1);
    assert_eq!(made(&g), f("6"));
    assert_eq!(g.amount("energy") - before, f("6"));
    assert_eq!(line(&g), Some(("energy", f("2"))));
    // An Energy-output talent multiplies it as any power source's.
    g.career.cortex.ranks.insert("logistics-power".into(), 1);
    g.career.cortex.picks.insert("logistics-power".into(), 0);
    r.advance(&mut g, 1);
    assert_eq!(made(&g), f("6.6"));
}

/// Cold Fabrication: a Fabricator makes 20% more and burns 4 Energy a day, not 5.
#[test]
fn cold_fabrication_cuts_a_fabricators_energy_and_raises_its_output() {
    let r = rules();
    let mut g = open(&r, "0");
    g.run.buildings.clear();
    own(&mut g, "fabricator", 1);
    set_rank(&r, &mut g, "rationalist", 0);
    let day = |g: &mut GameState| {
        for x in ["energy", "regolith"] {
            set(g, x, "20");
        }
        set(g, "circuits", "0");
        r.advance(g, 1);
        let used = |res: &str| g.run.today.flows[res]["building:fabricator"].consumed;
        (used("energy"), used("regolith"), g.run.today.flows["circuits"]["building:fabricator"].produced)
    };
    assert_eq!(day(&mut g), (f("5"), f("1"), f("0.5")));
    g.career.cortex.ranks.insert("logistics-cold".into(), 1);
    assert_eq!(day(&mut g), (f("4"), f("1"), f("0.6")));
    let v = r.view(&g);
    let b = v.buildings.iter().find(|b| b.id == "fabricator").unwrap();
    let l = b.lines.iter().find(|l| l.kind == "upkeep" && l.resource == "energy").unwrap();
    assert_eq!((l.math.base, l.math.value), (f("5"), f("4")));
    assert_eq!(l.math.factors.iter().map(|x| (x.value, x.add)).collect::<Vec<_>>(), [(f("-1"), true)]);
}

/// Steady supply: Titanium, Circuit Boards and Propellant +10%, and none of the three raw
/// goods `logistics-gather` raises.
#[test]
fn steady_supply_raises_the_three_processed_goods_alone() {
    let r = rules();
    let mut g = open(&r, "0");
    let factors = |g: &GameState| {
        ["titanium", "circuits", "propellant", "regolith", "ice", "he3"].map(|x| economy::resource_factor(&r, g, x))
    };
    assert_eq!(factors(&g), [Fx::ONE; 6]);
    g.career.cortex.ranks.insert("logistics-steady".into(), 1);
    let up = f("1.1");
    assert_eq!(factors(&g), [up, up, up, Fx::ONE, Fx::ONE, Fx::ONE]);
}

/// Head start: 500 more credits at a run's start, still 100 of each other basic good (a
/// grant, over a new run's lower caps too).
#[test]
fn head_start_gives_500_credits_a_run() {
    let r = rules();
    let mut g = open(&r, "0");
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    let mut plain = g.clone();
    g.career.cortex.ranks.insert("logistics-head".into(), 1);
    retire(&r, &mut g);
    retire(&r, &mut plain);
    let more = |res: &str| g.amount(res) - plain.amount(res);
    assert_eq!(more("credits"), f("500"));
    for res in ["regolith", "ice", "he3", "titanium", "circuits", "propellant"] {
        assert_eq!(more(res), f("100"), "{res}");
    }
}
