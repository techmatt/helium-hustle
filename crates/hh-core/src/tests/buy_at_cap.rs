//! (417, Matt) `buy <resource>` at that resource's cap is done (docs/rules/programs-blocks.md,
//! *Until done*): it ends an `until done` pass's need for it, while a `buy` short of credits
//! fails and keeps the block going. A program moves one line a day (430), so each `advance`
//! below is one line.

use super::{logic_open, outcomes, rules, set};
use crate::state::{Entry, GameState, LineOutcome as O, Op, ResultKind as K};
use crate::Rules;

fn until() -> Entry {
    Entry::new(Op::UntilDone {})
}

fn put(r: &Rules, g: &mut GameState, entries: Vec<Entry>) {
    super::support::put(r, g, entries).unwrap();
}

fn at(g: &GameState) -> u32 {
    g.run.programs[0].entry
}

fn cap(r: &Rules, g: &GameState, res: &str) -> String {
    crate::modules::economy::cap(r, g, res).unwrap_or_else(|| panic!("{res} has a cap")).to_string()
}

/// The line's result this pass (kind, and whether it found its resource full).
fn result(r: &Rules, g: &GameState, l: usize) -> Option<(K, bool)> {
    let v = crate::view::build(r, g);
    v.programs[0].results.get(l)?.as_ref().map(|x| (x.kind, x.at_cap))
}

/// `until done:` / `buy titanium` / `idle`, one day at a time with `titanium` and `credits`.
fn day(r: &Rules, g: &mut GameState, titanium: &str, credits: &str) {
    set(g, "titanium", titanium);
    set(g, "credits", credits);
    set(g, "energy", "100");
    r.advance(g, 1);
}

/// The brief's bar: with Titanium full the block ends (the line after it runs); with too few
/// credits it keeps looping.
#[test]
fn buy_titanium_at_its_cap_ends_the_block_and_short_of_credits_loops() {
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, vec![until(), Entry::targeted("buy", "titanium", 1).indent(), Entry::command("idle", 1)]);
    let full = cap(&r, &g, "titanium");
    // Too few credits, room to store: fails, the block goes round.
    day(&r, &mut g, "0", "0");
    for _ in 0..4 {
        day(&r, &mut g, "0", "0");
        assert_eq!(outcomes(&g)[1], Some(O::Failed));
        assert_eq!(at(&g), 1, "short of credits: round again");
        assert_eq!(r.view(&g).programs[0].status.clone().unwrap().looping, Some(0));
    }
    assert_eq!(result(&r, &g, 1), Some((K::Failed, false)));
    // Titanium full (credits to spare): done, nothing bought, the block ends.
    day(&r, &mut g, &full, "1000");
    assert_eq!(outcomes(&g)[1], Some(O::Done));
    assert_eq!(g.amount("credits"), super::f("1000"), "nothing paid");
    assert_eq!(at(&g), 2, "the block ended: the idle line next");
    assert_eq!(result(&r, &g, 1), Some((K::Success, true)), "success: already full");
    // The tab's light counts it in full (Matt: green).
    let light = r.view(&g).programs[0].status.clone().unwrap();
    assert_eq!(light.steps, light.full, "{}", light.tip);
}

/// Cap and credits both on one step: the cap wins (done). An energy shortage too.
#[test]
fn the_cap_wins_over_a_shortage_of_credits_or_energy() {
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, vec![until(), Entry::targeted("buy", "titanium", 1).indent(), Entry::command("idle", 1)]);
    let full = cap(&r, &g, "titanium");
    day(&r, &mut g, &full, "0");
    day(&r, &mut g, &full, "0");
    assert_eq!(outcomes(&g)[1], Some(O::Done));
    assert!(!g.run.today.shorts.contains_key("program:0:1"), "notes no short");
    assert_eq!(at(&g), 2, "done: the block ended");
    // No energy and no credits, Titanium full: still done; with room, it fails.
    set(&mut g, "titanium", &full);
    set(&mut g, "credits", "0");
    set(&mut g, "energy", "0");
    let c = crate::content::content().command("buy_titanium").unwrap();
    assert_eq!(crate::modules::programs::execute(&r, &mut g, c, "program:0", "program:0:1", None), O::Done);
    set(&mut g, "titanium", "0");
    assert_eq!(crate::modules::programs::execute(&r, &mut g, c, "program:0", "program:0:1", None), O::Failed);
}

/// `3x buy titanium` with room for one: buys one, then finds Titanium full: partial ("bought
/// 1 of 3, at cap") and done, so the block ends after its pass.
#[test]
fn a_repeated_buy_that_fills_up_partway_is_partial_and_done() {
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, vec![until(), Entry::targeted("buy", "titanium", 3).indent(), Entry::command("idle", 1)]);
    let full = crate::modules::economy::cap(&r, &g, "titanium").unwrap();
    let less = (full - super::f("1")).to_string();
    // The block line, then the three runs (the first buys the last one there is room for).
    day(&r, &mut g, &less, "1000");
    day(&r, &mut g, &less, "1000");
    assert_eq!(outcomes(&g)[1], Some(O::Ran));
    assert_eq!(g.amount("titanium"), full);
    for _ in 0..2 {
        set(&mut g, "energy", "100");
        r.advance(&mut g, 1);
        assert_eq!(outcomes(&g)[1], Some(O::Done));
    }
    let v = crate::view::build(&r, &g);
    let res = v.programs[0].results[1].as_ref().unwrap();
    assert_eq!((res.kind, res.at_cap, res.ran, res.count), (K::Partial, true, Some(1), Some(3)));
    assert_eq!(g.run.programs[0].repeats[&1].full, 2);
    assert_eq!(at(&g), 2, "done: the block ended");
}

/// `3x buy titanium` that buys one and then runs out of credits: partial and not done, so the
/// block goes round.
#[test]
fn a_repeated_buy_that_runs_out_of_credits_is_partial_and_not_done() {
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, vec![until(), Entry::targeted("buy", "titanium", 3).indent(), Entry::command("idle", 1)]);
    let price = crate::content::content().command("buy_titanium").unwrap().costs["credits"].to_string();
    day(&r, &mut g, "0", &price);
    day(&r, &mut g, "0", &price);
    assert_eq!(outcomes(&g)[1], Some(O::Ran));
    // The second run fails: it moves on at once (374), leaving the body, and the pass is not
    // done: round again.
    set(&mut g, "energy", "100");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[1], Some(O::Failed));
    let v = crate::view::build(&r, &g);
    let res = v.programs[0].results[1].as_ref().unwrap();
    assert_eq!((res.kind, res.at_cap, res.ran), (K::Partial, false, Some(1)));
    assert_eq!(at(&g), 1, "not done: round again");
}

/// Other commands past their cap are unchanged: skipped (which `until done` counts not done).
/// No shipped command outside `buy` makes a capped output (credits and science have no cap),
/// so Cloud Compute's row stands in making Titanium: in no group, then in `promote`'s.
#[test]
fn another_command_past_its_cap_is_still_skipped() {
    let r = rules();
    let mut g = logic_open(&r);
    let full = cap(&r, &g, "titanium");
    set(&mut g, "titanium", &full);
    set(&mut g, "credits", "1000");
    set(&mut g, "energy", "100");
    let mut c = crate::content::content().command("cloud_compute").unwrap().clone();
    c.produces = [("titanium".to_string(), super::f("1"))].into_iter().collect();
    let run = |g: &mut GameState, c: &crate::content::Command| {
        crate::modules::programs::execute(&r, g, c, "program:0", "program:0:0", None)
    };
    assert_eq!(run(&mut g, &c), O::Skipped);
    c.group = Some("promote".into());
    c.target = Some("titanium".into());
    assert_eq!(run(&mut g, &c), O::Skipped);
    c.group = Some("buy".into());
    assert_eq!(run(&mut g, &c), O::Done);
    assert_eq!(g.amount("credits"), super::f("1000"), "nothing paid");
}
