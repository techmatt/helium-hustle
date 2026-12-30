//! (468, 569) `set pads <good> N` and `set pads all N` switch the pads they need
//! (docs/rules/programs-pads.md), and a failed line keeps its reason for the pass (docs/rules/programs-results.md).

use super::support::{act, at, own, put_ok, write};
use super::{all_lines_open, f, outcomes, rules, set};
use crate::modules::shipments::{pad_switches, point_pads};
use crate::state::{Amount, Entry, GameState, LineOutcome as O, Pad, ResultKind as K, Verb};
use crate::{Fx, Rules};

fn pad(good: Option<&str>, cargo: &str, cooldown: u32) -> Pad {
    Pad { good: good.map(str::to_string), paused: false, cargo: f(cargo), cooldown }
}

/// A game past First Shipment (which holds pads to titanium), its Launch Pads as given.
fn game(r: &Rules, pads: Vec<Pad>) -> GameState {
    let mut g = all_lines_open(r);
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

fn goods(g: &GameState) -> Vec<&str> {
    g.run.pads.iter().map(|p| p.good.as_deref().unwrap_or("none")).collect()
}

/// Line `line`'s result this pass, and its reason (a locked line's its lock).
fn result(r: &Rules, g: &GameState, line: usize) -> (K, Option<String>) {
    let res = r.view(g).programs[0].results[line].clone().expect("it ran this pass");
    (res.kind, res.locked.or(res.why.map(|w| w.plain())))
}

/// Matt's case: two pads on Helium-3, one part-loaded and one returning.
#[test]
fn matts_two_lines_leave_a_pad_on_each_good_and_the_block_ends() {
    let r = rules();
    let mut g = game(&r, vec![pad(Some("he3"), "40", 0), pad(Some("he3"), "0", 9)]);
    write(&r, &mut g, "until done:\n  set pads helium-3 1\n  set pads propellant 1\nidle");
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
        assert!(point_pads(&r, &mut g, Some("propellant"), n as u32));
        let mut on: Vec<usize> = (0..6).filter(|&i| goods(&g)[i] == "propellant").collect();
        let mut want = order[..n].to_vec();
        on.sort_unstable();
        want.sort_unstable();
        assert_eq!(on, want, "{n}");
    }
    let mut g = game(&r, all);
    for p in &mut g.run.pads {
        p.paused = true;
    }
    set(&mut g, "he3", "0");
    set(&mut g, "titanium", "0");
    point_pads(&r, &mut g, Some("propellant"), 6);
    assert_eq!((g.amount("he3"), g.amount("titanium")), (f("40"), f("10")), "each cargo to its own stockpile");
    assert!(g.run.pads.iter().all(|p| p.paused && p.cargo == Fx::ZERO));
    assert_eq!(g.run.pads[3].cooldown, 5, "still returning");
}

/// Too many: the extras go to No cargo, in the order pads switch, cargo back to stock.
#[test]
fn extra_pads_go_to_no_cargo_least_loaded_first() {
    let r = rules();
    let all = vec![
        pad(Some("he3"), "30", 0),
        pad(Some("he3"), "10", 0),
        pad(Some("titanium"), "10", 0),
        pad(Some("he3"), "0", 5),
        pad(Some("he3"), "0", 0),
        pad(None, "0", 0),
    ];
    let order = [4, 3, 1, 0];
    for n in 0..=3 {
        let mut g = game(&r, all.clone());
        set(&mut g, "he3", "0");
        assert!(point_pads(&r, &mut g, Some("he3"), n as u32));
        for (k, &i) in order.iter().enumerate() {
            assert_eq!(goods(&g)[i], if k < order.len() - n { "none" } else { "he3" }, "{n}: pad {i}");
        }
        assert_eq!(goods(&g)[2], "titanium", "another good's pad stays");
        assert_eq!(g.run.pads[3].cooldown, 5, "still returning");
        assert_eq!(g.amount("he3"), [f("40"), f("10"), Fx::ZERO, Fx::ZERO][n], "{n}");
        assert!(!point_pads(&r, &mut g, Some("he3"), n as u32), "nothing more to do");
    }
}

/// Four goods in this priority, as Matt's examples have them.
fn four(r: &Rules, pads: Vec<Pad>) -> GameState {
    let mut g = game(r, pads);
    let order = ["he3", "titanium", "circuits", "propellant"].map(String::from);
    crate::modules::shipments::set_loading_priority(r, &mut g, &order).unwrap();
    g
}

fn count(g: &GameState) -> Vec<usize> {
    let on = |x: &str| goods(g).iter().filter(|y| **y == x).count();
    ["he3", "titanium", "circuits", "propellant", "none"].map(on).to_vec()
}

/// Matt's two examples (569), and a second run that changes nothing.
#[test]
fn all_splits_the_pads_in_rounds_and_a_second_run_changes_nothing() {
    let r = rules();
    let bare = |n: usize| vec![pad(None, "0", 0); n];
    for (pads, n, want) in [
        (bare(6), 5, vec![2, 2, 1, 1, 0]),
        (bare(10), 2, vec![2, 2, 2, 2, 2]),
        (bare(3), 1, vec![1, 1, 1, 0, 0]),
        (vec![pad(Some("propellant"), "9", 0); 6], 5, vec![2, 2, 1, 1, 0]),
        (vec![pad(Some("he3"), "9", 0); 6], 0, vec![0, 0, 0, 0, 6]),
        (vec![], 5, vec![0; 5]),
    ] {
        let mut g = four(&r, pads);
        point_pads(&r, &mut g, None, n);
        assert_eq!(count(&g), want, "{n}");
        for p in g.run.pads.iter_mut().filter(|p| p.good.is_some()) {
            p.cargo = f("7");
        }
        let before = (g.run.pads.clone(), g.run.resources.clone());
        assert!(!point_pads(&r, &mut g, None, n));
        assert_eq!(before, (g.run.pads, g.run.resources), "{n}: no pad and no cargo moved");
    }
}

/// Only the pads that must change do, the least loaded of a good with too many.
#[test]
fn all_switches_as_few_pads_as_it_can() {
    let r = rules();
    let g = four(
        &r,
        vec![
            pad(Some("he3"), "30", 0),
            pad(Some("he3"), "10", 0),
            pad(Some("he3"), "20", 0),
            pad(Some("circuits"), "5", 0),
            pad(None, "0", 0),
        ],
    );
    let to = |i: usize, x: &str| (i, Some(x.to_string()));
    // He-3's two lighter pads fill Titanium and Propellant; the No-cargo pad stays.
    assert_eq!(pad_switches(&g, None, 1), [to(1, "titanium"), to(2, "propellant")]);
    // Shares 2, 1, 1, 1: one He-3 pad leaves, and the No-cargo pad takes the other good.
    assert_eq!(pad_switches(&g, None, 9), [to(1, "titanium"), to(4, "propellant")]);
}

/// Short of N: every pad switches and the line is done (569), its hover saying why on later days.
#[test]
fn short_of_its_count_it_does_what_it_can_and_is_done() {
    let r = rules();
    let mut g = game(&r, vec![pad(Some("he3"), "40", 0), pad(Some("he3"), "0", 9)]);
    put_ok(&r, &mut g, vec![set_pads("propellant", 3), Entry::command("idle", 3)]);
    r.advance(&mut g, 1);
    assert_eq!(goods(&g), ["propellant", "propellant"]);
    assert_eq!(outcomes(&g)[0], Some(O::Ran));
    let why = Some("you have 2 pads, and this line asks for 3".to_string());
    assert_eq!(result(&r, &g, 0), (K::Success, why));
    assert_eq!(r.view(&g).programs[0].targets_met[0], Some(true));
    own(&mut g, "launch_pad", 3);
    g.run.pads.push(pad(None, "0", 0));
    assert_eq!(r.view(&g).programs[0].targets_met[0], Some(false), "a third pad to switch");
}

/// The done-when: 3 pads, `set pads he3 5`; and no pads at all.
#[test]
fn an_until_done_of_a_short_set_pads_ends() {
    let r = rules();
    for pads in [3, 0] {
        for (line, good) in [("he3 5", "he3"), ("all 0", "none")] {
            let mut g = game(&r, vec![pad(Some("titanium"), "4", 0); pads]);
            write(&r, &mut g, &format!("until done:\n  set pads {line}\nidle"));
            r.advance(&mut g, 2);
            assert_eq!(at(&g), 2, "{pads} pads, {line}");
            assert_eq!(goods(&g), vec![good; pads]);
        }
    }
}

/// A good the quest doesn't allow gets no pad, and the line is done; `all` leaves it out.
#[test]
fn a_quest_that_holds_pads_to_other_goods_leaves_the_line_done() {
    let r = rules();
    let mut g = game(&r, vec![pad(None, "0", 0), pad(Some("he3"), "3", 0), pad(Some("he3"), "2", 0)]);
    g.career.completed_quests.insert("qpower_boot_sequence".into());
    g.career.completed_quests.remove("qsmelting");
    assert!(!point_pads(&r, &mut g, Some("he3"), 3));
    write(&r, &mut g, "until done:\n  set pads he3 3\nidle");
    r.advance(&mut g, 2);
    assert_eq!(at(&g), 2);
    assert_eq!(result(&r, &g, 1), (K::Success, Some("the active quest doesn't allow Helium-3 on a pad".into())));
    assert!(point_pads(&r, &mut g, Some("he3"), 1), "it still takes pads off");
    assert_eq!(goods(&g), ["none", "he3", "none"]);
    point_pads(&r, &mut g, None, 1);
    assert_eq!(goods(&g), ["none", "titanium", "none"]);
}

#[test]
fn the_old_form_and_a_missing_number_are_red_with_the_new_form() {
    let r = rules();
    let g = game(&r, vec![]);
    for text in
        ["set pads he3 up to 2", "set pads all up to 2", "set pads he3", "set pads all", "set pads 2", "set pads"]
    {
        let line = crate::program_text::parse(&r, &g, text).lines.remove(0);
        assert_eq!(line.status, "red", "{text}");
        assert_eq!(line.reason.as_deref(), Some("write set pads <good> N, or set pads all N"), "{text}");
    }
}

/// Text, its hover on N and a variable's number.
#[test]
fn all_reads_a_variable_and_its_hover_says_the_split() {
    let r = rules();
    let mut g = four(&r, vec![pad(None, "0", 0); 6]);
    write(&r, &mut g, "var EACH = 5\nset pads all EACH\nidle");
    r.advance(&mut g, 1);
    assert_eq!(count(&g), [2, 2, 1, 1, 0]);
    let hovers = crate::program_hovers::program_line(&r, &g, 0, 1);
    let n = hovers.iter().find(|h| h.role == "variable").expect("a hover on N");
    let said = format!("{:?}", n.said);
    assert!(said.contains("2 Helium-3, 2 Titanium, 1 Circuit Boards, 1 Propellant"), "{said}");
    // One good's N, typed or a variable's: its pads against it.
    for (line, role) in [("set pads he3 5", "up_to"), ("var EACH = 5\nset pads he3 EACH", "variable")] {
        write(&r, &mut g, line);
        let at = g.run.programs[0].entries.len() - 1;
        let hovers = crate::program_hovers::program_line(&r, &g, 0, at);
        let said = format!("{:?}", hovers.iter().find(|h| h.role == role).expect(line).said);
        assert!(said.contains("now.have") && said.contains("target"), "{line}: {said}");
    }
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
