//! (468) `set pads <good> up to N` switches the pads it needs (docs/rules/programs-verbs.md),
//! and a failed line keeps its reason for the pass (docs/rules/programs-results.md).

use super::support::{act, at, own, put_ok};
use super::{f, logic_open, open_meta, outcomes, rules, set};
use crate::modules::shipments::point_pads;
use crate::state::{Amount, Entry, GameState, LineOutcome as O, Op, Pad, ResultKind as K, Verb};
use crate::{Fx, Rules};

fn pad(good: Option<&str>, cargo: &str, cooldown: u32) -> Pad {
    Pad { good: good.map(str::to_string), paused: false, cargo: f(cargo), cooldown }
}

/// A game past First Shipment (which holds pads to titanium), its Launch Pads as given.
fn game(r: &Rules, pads: Vec<Pad>) -> GameState {
    let mut g = logic_open(r);
    open_meta(&mut g);
    for q in ["qsmelting", "qfirst_shipment", "qfull_load"] {
        g.career.completed_quests.insert(q.into());
    }
    own(&mut g, "launch_pad", pads.len() as u32);
    g.run.pads = pads;
    g
}

fn set_pads(good: &str, n: u32) -> Entry {
    act(Verb::SetPads, Some(good), None, Some(Amount::N(n)))
}

fn write(r: &Rules, g: &mut GameState, text: &str) {
    let p = crate::program_text::parse(r, g, text);
    assert!(!p.entries.iter().any(|e| matches!(e.op, Op::Unparsed { .. })), "{:?}", p.lines);
    put_ok(r, g, p.entries);
}

fn goods(g: &GameState) -> Vec<&str> {
    g.run.pads.iter().map(|p| p.good.as_deref().unwrap_or("none")).collect()
}

/// Line `line`'s result this pass, and its reason (a locked line's its lock).
fn result(r: &Rules, g: &GameState, line: usize) -> (K, Option<String>) {
    let res = r.view(g).programs[0].results[line].clone().expect("it ran this pass");
    (res.kind, res.locked.or(res.why))
}

/// Matt's case: two pads on Helium-3, one part-loaded and one returning.
#[test]
fn matts_two_lines_leave_a_pad_on_each_good_and_the_block_ends() {
    let r = rules();
    let mut g = game(&r, vec![pad(Some("he3"), "40", 0), pad(Some("he3"), "0", 9)]);
    write(&r, &mut g, "until done:\n  set pads helium-3 up to 1\n  set pads propellant up to 1\nidle");
    r.advance(&mut g, 3);
    assert_eq!(goods(&g), ["he3", "propellant"], "the returning pad goes before the loaded one");
    assert_eq!(g.run.pads[0].cargo, f("40"));
    assert_eq!(at(&g), 3, "one pass and the block is over");
    assert_eq!(r.view(&g).programs[0].passed[0], Some(O::Done));
}

#[test]
fn pads_switch_in_order_and_as_by_hand() {
    let r = rules();
    let all = vec![
        pad(Some("he3"), "30", 0),
        pad(Some("he3"), "10", 0),
        pad(Some("titanium"), "10", 0),
        pad(Some("he3"), "0", 5),
        pad(Some("he3"), "0", 0),
        pad(None, "0", 0),
    ];
    // No cargo, empty, returning, then the least cargo, ties in pad order.
    let order = [5, 4, 3, 1, 2, 0];
    for n in 1..=order.len() {
        let mut g = game(&r, all.clone());
        point_pads(&r, &mut g, "propellant", n as u32).unwrap();
        let mut on: Vec<usize> = (0..6).filter(|&i| goods(&g)[i] == "propellant").collect();
        let mut want = order[..n].to_vec();
        on.sort_unstable();
        want.sort_unstable();
        assert_eq!(on, want, "up to {n}");
    }
    let mut g = game(&r, all);
    for p in &mut g.run.pads {
        p.paused = true;
    }
    set(&mut g, "he3", "0");
    set(&mut g, "titanium", "0");
    point_pads(&r, &mut g, "propellant", 6).unwrap();
    assert_eq!((g.amount("he3"), g.amount("titanium")), (f("40"), f("10")), "each cargo to its own stockpile");
    assert!(g.run.pads.iter().all(|p| p.paused && p.cargo == Fx::ZERO));
    assert_eq!(g.run.pads[3].cooldown, 5, "still returning");
    // Still "up to": more on the good than asked switches nothing away.
    let before = g.run.pads.clone();
    point_pads(&r, &mut g, "propellant", 1).unwrap();
    assert_eq!(g.run.pads, before);
}

/// Short of N: both pads switch, the line fails, and its reason holds on later days of the pass.
#[test]
fn short_of_its_count_it_switches_what_it_can_and_says_why_all_pass() {
    let r = rules();
    let mut g = game(&r, vec![pad(Some("he3"), "40", 0), pad(Some("he3"), "0", 9)]);
    put_ok(&r, &mut g, vec![set_pads("propellant", 3), Entry::command("idle", 3)]);
    r.advance(&mut g, 1);
    assert_eq!(goods(&g), ["propellant", "propellant"]);
    assert_eq!(outcomes(&g)[0], Some(O::Failed));
    let light = r.view(&g).programs[0].status.clone().unwrap();
    assert!(light.tip.contains("you have 2 pads, and this line needs 3"), "{}", light.tip);
    for day in 0..3 {
        let why = Some("you have 2 pads, and this line needs 3".to_string());
        assert_eq!(result(&r, &g, 0), (K::Failed, why), "day {day}");
        // The reason is the day's it failed, whatever is owned since.
        own(&mut g, "launch_pad", 3);
        r.advance(&mut g, 1);
    }
}

#[test]
fn a_quest_that_holds_pads_to_other_goods_is_the_reason() {
    let r = rules();
    let mut g = game(&r, vec![pad(None, "0", 0)]);
    g.career.completed_quests.insert("qpower_boot_sequence".into());
    g.career.completed_quests.remove("qsmelting");
    let why = point_pads(&r, &mut g, "he3", 1).unwrap_err();
    assert_eq!(why, "the active quest doesn't allow Helium-3 on a pad");
    assert_eq!(goods(&g), ["none"]);
}

/// Other lines' failures with nothing they were short of say why too.
#[test]
fn other_lines_keep_their_reason() {
    let r = rules();
    let mut g = game(&r, vec![]);
    let why = |g: &GameState, line: Entry| {
        let mut h = g.clone();
        put_ok(&r, &mut h, vec![line, Entry::command("idle", 1)]);
        r.advance(&mut h, 1);
        result(&r, &h, 0)
    };
    let missing = why(&g, act(Verb::LoadProgram, Some("missing"), Some(1), None));
    assert_eq!(missing, (K::Failed, Some("no saved program named \"missing\"".into())));
    for line in [
        act(Verb::Retire, None, None, None),
        act(Verb::SetMassDriver, Some("he3"), None, None),
        act(Verb::Focus, Some("industry"), None, None),
        act(Verb::SendScience, None, None, Some(Amount::N(50))),
        act(Verb::PayAtlas, None, None, None),
        act(Verb::Research, Some("shipping_efficiency"), None, None),
    ] {
        let (kind, reason) = why(&g, line.clone());
        assert_eq!(kind, K::Failed, "{line:?}");
        let reason = reason.unwrap_or_else(|| panic!("no reason: {line:?}"));
        println!("{}: {reason}", crate::program_text::entry_text(&line));
        assert!(!reason.contains("couldn't"), "{reason}");
    }
    // Past its gates, a Mass Driver line with none built names that.
    g.run.pads.clear();
    let mut why = None;
    if let Err(e) = crate::modules::shipments::set_driver_good(&r, &mut g, Some("he3")) {
        why = Some(e);
    }
    assert!(why.unwrap().ends_with("no Mass Driver built"));
}

/// An `until done:` left by a `break` says so.
#[test]
fn an_until_done_left_by_a_break_is_not_still_going() {
    let r = rules();
    let mut g = game(&r, vec![]);
    write(&r, &mut g, "until done:\n  if credits < 0\n    idle\n  else\n    idle\n    break\n2x idle");
    r.advance(&mut g, 4);
    assert_eq!(at(&g), 6);
    assert_eq!(r.view(&g).programs[0].passed[0], Some(O::False));
}

/// A block line's last check and a jumped line's pass, for their rows' hover: cleared as the
/// results are.
#[test]
fn block_lines_keep_their_last_check_this_pass() {
    let r = rules();
    let mut g = game(&r, vec![]);
    write(&r, &mut g, "if credits < 0\n  idle\nidle\nidle");
    let passed = |g: &GameState| r.view(g).programs[0].passed.clone();
    assert_eq!(passed(&g), [None; 4]);
    r.advance(&mut g, 1);
    for _ in 0..2 {
        assert_eq!(passed(&g), [Some(O::False), Some(O::Jumped), None, None]);
        r.advance(&mut g, 1);
    }
    assert_eq!(at(&g), 0, "the pass is over, shown whole");
    assert_eq!(passed(&g)[0], Some(O::False));
    write(&r, &mut g, "idle\nif credits < 0\n  idle\nidle");
    assert_eq!(passed(&g), [None; 4], "new lines: nothing yet");
    r.advance(&mut g, 4);
    assert_eq!(passed(&g), [None; 4], "a new pass clears the last one's");
}
