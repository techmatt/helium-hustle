//! (458) Random Cortex play (docs/rules/cortex.md): talents taken and taken back through loops
//! and bridges, drafts, Theorems, respecs, saved setups loaded, days and retirements. After
//! every action both setups are trees the rules allow, no more is spent than earned, and a save
//! reloads to the same game.

use super::set;
use super::support::{retire, Rand};
use crate::content::{content, NodeKind};
use crate::modules::{cortex, timeline};
use crate::state::CortexSetup;
use crate::view::cortex_view;
use crate::{Action, GameState, Rules};

/// The talents with a rank that the core reaches along lines through full ones.
fn reached(s: &CortexSetup) -> usize {
    let nodes = &content().cortex.nodes;
    let mut held: Vec<&str> = Vec::new();
    loop {
        let more: Vec<&str> = nodes
            .iter()
            .filter(|n| s.rank(&n.id) > 0 && !held.contains(&n.id.as_str()))
            .filter(|n| {
                n.req.is_empty()
                    || n.near
                        .iter()
                        .any(|p| held.contains(&p.as_str()) && cortex::full_in(s, content().cortex.node(p).unwrap()))
            })
            .map(|n| n.id.as_str())
            .collect();
        if more.is_empty() {
            return held.len();
        }
        held.extend(more);
    }
}

fn check(r: &Rules, g: &GameState, what: &str) {
    let target = cortex::target(g);
    for (which, s) in [("active", &g.career.cortex), ("build", target)] {
        assert_eq!(
            reached(s),
            s.ranks.values().filter(|n| **n > 0).count(),
            "{what}: a cut off talent in the {which}: {s:?}"
        );
        assert!(cortex::spent(s) <= cortex::points(r, g).earned, "{what}: overspent, {which}");
        let (earned, spent) = (cortex::axioms_earned_by(g, s), cortex::axioms_spent_by(s));
        assert!(spent.iter().all(|(b, n)| earned.get(b).is_some_and(|e| e >= n)), "{what}: Axioms, {which}");
        let order = &s.order;
        assert_eq!(
            order.len() as u32,
            cortex::spent(s) + s.theorems.len() as u32,
            "{what}: the {which}'s order {order:?}"
        );
        for (id, k) in &s.ranks {
            let n = order.iter().filter(|e| e.split('#').next() == Some(id)).count() as u32;
            assert_eq!(n, *k, "{what}: {id} in the {which}'s order");
        }
        let split = |id: &String| content().cortex.node(id).unwrap().kind == NodeKind::Split;
        assert!(s.ranks.keys().all(|id| split(id) == s.picks.contains_key(id)), "{what}: picks, {which}: {s:?}");
    }
    // The view agrees with the actions: a talent it calls removable is, one it calls open too.
    // (Only the Cortex's part of the view: the whole one took most of these tests' time, 547.)
    let v = cortex_view(r, g, false).unwrap();
    assert_eq!(cortex::spent(target) + v.free, v.points, "{what}");
    assert!(g.career.cortex_plan.is_some() || v.nodes.iter().all(|n| n.pending.is_none()), "{what}");
    let back = GameState::from_json(&g.to_json()).unwrap();
    assert_eq!(&back, g, "{what}: reloaded");
}

/// The fast lane plays the first 6 of the 60 seeded games, the slow lane the rest in three
/// parts that run side by side (459: all 60 took ~20 s of the fast lane).
#[test]
fn random_cortex_play_keeps_a_legal_tree() {
    legal_tree(1..=6);
}

#[test]
#[ignore = "slow lane: random Cortex games 7-24 of 60 (~5 s)"]
fn random_cortex_play_keeps_a_legal_tree_2() {
    legal_tree(7..=24);
}

#[test]
#[ignore = "slow lane: random Cortex games 25-42 of 60 (~5 s)"]
fn random_cortex_play_keeps_a_legal_tree_3() {
    legal_tree(25..=42);
}

#[test]
#[ignore = "slow lane: random Cortex games 43-60 of 60 (~5 s)"]
fn random_cortex_play_keeps_a_legal_tree_4() {
    legal_tree(43..=60);
}

fn legal_tree(seeds: std::ops::RangeInclusive<u64>) {
    let games = (seeds.end() - seeds.start() + 1) as u32;
    // The price curve before 598: its Insight reaches the whole tree, so Theorems are met.
    let r = Rules::new(&super::baseline_with(&[("cortex", "point_growth", serde_json::json!("1.15"))])).unwrap();
    let c = &content().cortex;
    let mut done = [0u32; 5];
    for seed in seeds {
        let mut rng = Rand(seed);
        let mut g = r.new_game(seed);
        g.career.flags.insert(cortex::UNLOCK_FLAG.into());
        g.career.flags.insert(timeline::REVEAL_FLAG.into());
        set(&mut g, cortex::INSIGHT, ["20000", "80000", "900000000"][(seed % 3) as usize]);
        // A third start with the whole tree held: Theorems need two or three capstones.
        for node in c.nodes.iter().cycle().take(if seed % 3 == 2 { 6 * c.nodes.len() } else { 0 }) {
            let part = (node.kind == NodeKind::Split).then(|| rng.below(2) as u32);
            let _ = r.apply(&mut g, &Action::CortexAdd { node: node.id.clone(), part });
        }
        for step in 0..160 {
            let node = &c.nodes[rng.below(c.nodes.len() as u64) as usize];
            let kind = rng.below(20);
            let what = format!("seed {seed} step {step} kind {kind} {}", node.id);
            let ok = match kind {
                0..=9 => {
                    let part = (node.kind == NodeKind::Split).then(|| rng.below(2) as u32);
                    r.apply(&mut g, &Action::CortexAdd { node: node.id.clone(), part }).is_ok()
                }
                10..=13 => {
                    let said = cortex_view(&r, &g, false)
                        .unwrap()
                        .nodes
                        .iter()
                        .find(|n| n.id == node.id)
                        .unwrap()
                        .remove_blocked
                        .clone();
                    let held = cortex::target(&g).rank(&node.id) > 0;
                    let done = r.apply(&mut g, &Action::CortexRemove { node: node.id.clone() }).is_ok();
                    assert_eq!(done, held && said.is_none(), "{what}: {said:?}");
                    done
                }
                14 => {
                    let t = &c.theorems[rng.below(c.theorems.len() as u64) as usize];
                    // One learned already is taken back, where it doesn't work yet (461).
                    r.apply(&mut g, &Action::CortexLearn { theorem: t.id.clone() }).is_ok()
                        || r.apply(&mut g, &Action::CortexUnlearn { theorem: t.id.clone() }).is_ok()
                }
                15 => r.apply(&mut g, &Action::CortexDraft).is_ok(),
                16 => {
                    r.advance(&mut g, 1);
                    assert!(g.career.cortex_draft.is_none(), "{what}: a day commits the draft");
                    true
                }
                17 => {
                    let name = format!("s{}", rng.below(3));
                    r.apply(&mut g, &Action::SaveTalents { slot: None, name, plan: None }).is_ok()
                }
                18 if rng.below(3) == 0 => {
                    let setup = rng.below(3) as u32;
                    r.apply(&mut g, &Action::LoadTalents { setup }).is_ok()
                }
                19 if rng.below(8) == 0 => r.apply(&mut g, &Action::CortexRespec).is_ok(),
                19 if rng.below(4) == 0 => {
                    let build = cortex::target(&g).clone();
                    retire(&r, &mut g);
                    let now = &g.career.cortex;
                    assert!(
                        build.ranks.iter().all(|(id, k)| now.rank(id) >= *k),
                        "{what}: the build starts at the retirement"
                    );
                    true
                }
                _ => false,
            };
            if ok {
                done[match kind {
                    0..=9 => 0,
                    10..=13 => 1,
                    14 => 2,
                    18 => 3,
                    _ => 4,
                }] += 1;
                check(&r, &g, &what);
            }
        }
        // A setup saved now and loaded where nothing is held gives the same talents.
        r.apply(&mut g, &Action::SaveTalents { slot: None, name: "last".into(), plan: None }).unwrap();
        let build = cortex::target(&g).clone();
        let mut fresh = r.new_game(1);
        fresh.career.flags.insert(cortex::UNLOCK_FLAG.into());
        set(&mut fresh, cortex::INSIGHT, "900000000");
        let saved = g.career.talents.iter().find(|t| t.name == "last").unwrap().clone();
        fresh.career.talents = vec![saved];
        r.apply(&mut fresh, &Action::LoadTalents { setup: 0 }).unwrap();
        assert!(
            build.ranks.iter().all(|(id, k)| fresh.career.cortex.rank(id) >= *k),
            "seed {seed}: the saved setup loads"
        );
    }
    // More than 20 of each in the 60 games, the rarest (learning a theorem) included.
    assert!(done.iter().all(|n| 3 * n > games), "each kind of edit is met: {done:?} in {games} games");
}
