//! (560) `prioritize <good>[, <good>...]`: the program line for the loading priority
//! (docs/rules/programs-verbs.md).

use super::complete::tab_at;
use super::support::{act, at, own, put, put_ok, red, var, write};
use super::{all_lines_open, f, outcomes, rules, set};
use crate::modules::{achievements, shipments};
use crate::program_text::{op_text, parse_op};
use crate::state::{Entry, GameState, HandAct, LineOutcome as O, Named, ResultKind as K, VarValue, Verb};
use crate::{Action, Fx, Rules};

const DEFAULT: [&str; 4] = ["he3", "titanium", "circuits", "propellant"];

fn line(target: &str) -> Entry {
    act(Verb::Prioritize, Some(target), None, None)
}

fn order(g: &GameState) -> Vec<&str> {
    g.run.loading_priority.iter().map(String::as_str).collect()
}

fn game(r: &Rules) -> GameState {
    let g = all_lines_open(r);
    assert_eq!(order(&g), DEFAULT, "Helium-3, Titanium, Circuit Boards, Propellant");
    g
}

/// `text` played one day from the default order.
fn after(r: &Rules, text: &str) -> GameState {
    let mut g = game(r);
    write(r, &mut g, text);
    r.advance(&mut g, 1);
    g
}

#[test]
fn the_named_goods_go_to_the_front_in_the_order_written() {
    let r = rules();
    for (text, want) in [
        ("prioritize titanium", ["titanium", "he3", "circuits", "propellant"]),
        ("prioritize propellant, titanium", ["propellant", "titanium", "he3", "circuits"]),
        ("prioritize circuit boards, propellant, helium-3, titanium", ["circuits", "propellant", "he3", "titanium"]),
    ] {
        let g = after(&r, text);
        assert_eq!(order(&g), want, "{text}");
        assert_eq!(outcomes(&g)[0], Some(O::Ran), "{text}");
    }
    // A second line: the first one's good ends second.
    let mut g = after(&r, "prioritize titanium\nprioritize propellant");
    r.advance(&mut g, 1);
    assert_eq!(order(&g), ["propellant", "titanium", "he3", "circuits"]);
}

/// As `set pads` at its number: the day, no boredom or cost, and an `until done:` is over.
#[test]
fn already_in_front_is_done_and_costs_only_its_day() {
    let r = rules();
    let mut g = after(&r, "prioritize titanium, he3\nidle");
    assert_eq!(at(&g), 1, "it takes its day");
    r.advance(&mut g, 2);
    assert_eq!(outcomes(&g)[0], Some(O::Done));
    assert_eq!(at(&g), 1, "done, it still takes its day");
    // The same day as an unchanged `set pads` line's, but for the lines themselves.
    let day = |text: &str| {
        let mut g = game(&r);
        own(&mut g, "launch_pad", 1);
        g.run.pads[0].good = Some("titanium".into());
        write(&r, &mut g, text);
        r.advance(&mut g, 1);
        assert_eq!(outcomes(&g)[0], Some(O::Done), "{text}");
        g.run.resources
    };
    assert_eq!(day("prioritize he3, titanium"), day("set pads titanium up to 1"));
    let mut g = after(&r, "until done:\n  prioritize propellant\nidle");
    r.advance(&mut g, 2);
    assert_eq!(order(&g)[0], "propellant");
    assert_eq!(r.view(&g).programs[0].passed[0], Some(O::Done), "the block ends");
}

#[test]
fn a_repeat_through_a_variable_is_ignored_and_one_written_is_an_error() {
    let r = rules();
    let mut g = game(&r);
    var(&r, &mut g, "GOOD", VarValue::Named(Named::Resource("titanium".into())));
    write(&r, &mut g, "prioritize propellant, GOOD, circuit boards, titanium");
    r.advance(&mut g, 1);
    assert_eq!(order(&g), ["propellant", "titanium", "circuits", "he3"], "the first place stands");
    assert_eq!(outcomes(&g)[0], Some(O::Ran));
    // In front already, whatever the variable repeats: done.
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Done));
    // The line keeps the name.
    assert_eq!(g.run.programs[0].entries[0], line("propellant,GOOD,circuits,titanium"));
    // A value that isn't traded fails with the reason, and moves nothing.
    let before = g.run.loading_priority.clone();
    var(&r, &mut g, "GOOD", VarValue::Named(Named::Resource("energy".into())));
    r.advance(&mut g, 1);
    assert_eq!(g.run.loading_priority, before);
    let res = r.view(&g).programs[0].results[0].clone().unwrap();
    assert_eq!((res.kind, res.why.as_deref()), (K::Failed, Some("Energy is not a traded good")));
    // Written twice, a good or a variable: red in the editor, refused as an action.
    for (text, name) in [("prioritize titanium, he3, Titanium", "Titanium"), ("prioritize GOOD, GOOD", "GOOD")] {
        assert_eq!(red(&r, &g, text), Some(format!("prioritize: {name} is written twice")), "{text}");
    }
    assert!(put(&r, &mut g, vec![line("titanium,titanium")]).is_err());
}

#[test]
fn it_reads_and_writes_in_the_order_written() {
    let r = rules();
    let g = game(&r);
    for (text, target, written) in [
        ("Prioritize Titanium", "titanium", "prioritize titanium"),
        (
            "prioritize propellant,he3 , circuits",
            "propellant,he3,circuits",
            "prioritize propellant, helium-3, circuit boards",
        ),
    ] {
        assert_eq!(parse_op(text), Ok(line(target).op), "{text}");
        assert_eq!(op_text(&line(target).op), written);
        assert_eq!(parse_op(written), Ok(line(target).op));
    }
    for bad in [
        "prioritize",
        "prioritize titanium,",
        "prioritize , titanium",
        "prioritize titanium propellant",
        "prioritize all",
        "prioritize energy",
        "prioritize titanium + he3",
    ] {
        assert!(red(&r, &g, bad).is_some(), "{bad}");
    }
    // From JSON, the order kept.
    let json = r#"{"op": "act", "verb": "prioritize", "target": "propellant,he3"}"#;
    let read: Entry = serde_json::from_str(json).unwrap();
    assert_eq!(read, line("propellant,he3"));
    // No list: its error says to write the goods out.
    for text in
        ["ORDER = [titanium, propellant]\nprioritize ORDER", "prioritize ORDER[1]", "prioritize [titanium, propellant]"]
    {
        let last = crate::program_text::parse(&r, &g, text).lines.pop().unwrap();
        assert_eq!(last.status, "red", "{text}");
        let why = last.reason.unwrap();
        assert!(why.contains("write the goods out: prioritize titanium, propellant"), "{text}: {why}");
    }
}

/// One startup program from the first run on: a good not made yet is no lock. It opens with
/// program logic, as `set pads`.
#[test]
fn any_traded_good_may_be_named_where_set_pads_is_open() {
    let r = rules();
    let mut g = super::logic_open(&r);
    let locked = |g: &GameState, text: &str| crate::program_text::parse(&r, g, text).lines[0].reason.clone();
    for good in ["titanium", "circuit boards", "propellant, circuit boards"] {
        assert_eq!(locked(&g, &format!("prioritize {good}")), None, "{good}");
    }
    let closed = r.new_game(1);
    let why = locked(&closed, "prioritize titanium");
    assert!(why.is_some());
    assert_eq!(why, locked(&closed, "set pads titanium up to 1"));
    write(&r, &mut g, "prioritize circuit boards");
    r.advance(&mut g, 1);
    assert_eq!(order(&g)[0], "circuits");
}

/// The panel's entry and its longer form, and what Tab completes after a comma.
#[test]
fn the_panel_lists_it_and_tab_completes_each_good() {
    let r = rules();
    let mut g = game(&r);
    super::support::play_ready(&mut g);
    for x in ["he3", "titanium", "propellant"] {
        set(&mut g, x, "5");
    }
    own(&mut g, "launch_pad", 1);
    r.advance(&mut g, 1);
    let groups = crate::program_text::instructions(&r, &g, "", 0);
    let pads = groups.iter().find(|x| x.name == "Pads").expect("the Pads group");
    let i = pads.items.iter().find(|i| i.label == "prioritize <good>").expect("prioritize");
    assert_eq!(i.card.as_deref(), Some("help:prioritize"));
    assert_eq!((i.forms.len(), i.forms[0].label.as_str()), (1, "prioritize <good>, <good>"));
    assert_eq!(i.forms[0].card.as_deref(), Some("help:prioritize_several"));
    for (typed, taken) in [
        ("prior", "prioritize"),
        ("prioritize ti", "prioritize titanium"),
        ("prioritize titanium, pro", "prioritize titanium, propellant"),
    ] {
        assert_eq!(tab_at(&r, &g, typed, 0).as_deref(), Some(taken), "{typed:?}");
    }
    assert_eq!(crate::program_text::complete(&r, &g, "prioritize titanium, ti", 0), None, "named already");
    // A variable among them, before or being typed.
    var(&r, &mut g, "GOOD", VarValue::Named(Named::Resource("propellant".into())));
    for (typed, taken) in [
        ("prioritize GOOD, ti", "prioritize GOOD, titanium"),
        ("prioritize titanium, GO", "prioritize titanium, GOOD"),
        ("prioritize titanium,GO", "prioritize titanium,GOOD"),
    ] {
        assert_eq!(tab_at(&r, &g, typed, 0).as_deref(), Some(taken), "{typed:?}");
    }
}

/// The Load goes to the good the line put first, and what its pads have no stock for goes on to the
/// next; a new run starts from the default order.
#[test]
fn a_short_stock_loads_the_first_good_and_the_rest_goes_on() {
    let r = rules();
    let mut g = game(&r);
    own(&mut g, "launch_pad", 2);
    for (p, good) in g.run.pads.iter_mut().zip(["he3", "titanium"]) {
        (p.good, p.cargo) = (Some(good.into()), Fx::ZERO);
    }
    put_ok(&r, &mut g, vec![line("titanium")]);
    r.advance(&mut g, 1);
    set(&mut g, "he3", "50");
    set(&mut g, "titanium", "1");
    let load = shipments::load_amount(&r, &g);
    assert!(load > Fx::ONE);
    shipments::load(&r, &mut g, Default::default());
    assert_eq!((g.run.pads[1].cargo, g.run.pads[0].cargo), (Fx::ONE, load - Fx::ONE));
    assert_eq!((g.amount("titanium"), g.amount("he3")), (f("0"), f("50") - (load - Fx::ONE)));
}

/// By hand it ends a hands-free run; a program doing it doesn't. The order resets with the run.
#[test]
fn by_hand_it_ends_a_hands_free_run_and_a_line_does_not() {
    let r = rules();
    let mut g = super::act_2_lines_open(&r);
    g.run.day = 0;
    write(&r, &mut g, "prioritize propellant\n");
    r.advance(&mut g, 2);
    assert_eq!(order(&g)[0], "propellant");
    assert!(achievements::run_hands_free(&g));
    let goods = DEFAULT.map(String::from).to_vec();
    r.apply(&mut g, &Action::SetLoadingPriority { goods }).unwrap();
    assert!(!achievements::run_hands_free(&g));
    assert_eq!(g.run.hand.unwrap().what, HandAct::LoadingPriority);
    r.advance(&mut g, 1);
    assert_eq!(order(&g)[0], "propellant");
    super::support::retire(&r, &mut g);
    assert_eq!(order(&g), DEFAULT, "a new run's own order");
}
