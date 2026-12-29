//! (523) `research cheapest below N`: the cheapest research on sale, if it costs less than N
//! science now (docs/rules/programs-readings.md).

use super::support::{act, everything_open, put, var, write};
use super::{f, open_meta, outcomes, rules, set};
use crate::modules::programs::{self, CHEAPEST};
use crate::modules::research;
use crate::program_text::{complete, entry_text, instructions, parse, parse_line};
use crate::state::{Amount, Entry, GameState, LineOutcome as O, Verb};
use crate::{Action, Fx, Rules};

const NEAR: &str = "market_awareness";
const DEAR: &str = "threat_forecasting";

/// Everything open, and two items on sale, `NEAR` cheaper than `DEAR` ([`prices`]).
fn game(r: &Rules) -> GameState {
    let mut g = everything_open(r, &[]);
    for it in &crate::content::content().research {
        if it.id != NEAR && it.id != DEAR {
            g.run.research.insert(it.id.clone());
        }
    }
    g.run.research.remove(NEAR);
    g.run.research.remove(DEAR);
    let [near, dear] = prices(r, &g);
    assert!(1 < near && near + 1 < dear, "{near} {dear}");
    g
}

/// What [`NEAR`] and [`DEAR`] cost now.
fn prices(r: &Rules, g: &GameState) -> [i64; 2] {
    let c = crate::content::content();
    [NEAR, DEAR].map(|id| research::price(r, g, c.research_item(id).unwrap()).floor_int())
}

/// The outcome of `e` alone in program A, run once.
fn run_one(r: &Rules, g: &mut GameState, e: Entry) -> O {
    put(r, g, vec![e]).unwrap();
    r.apply(g, &Action::SetProcessors { program: 0, processors: 1 }).unwrap();
    r.advance(g, 1);
    outcomes(g)[0].expect("ran")
}

fn line(text: &str) -> Entry {
    let (op, var) = parse_line(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    Entry { var, ..Entry::new(op) }
}

#[test]
fn it_buys_what_costs_less_and_leaves_the_dearer() {
    let r = rules();
    let mut g = game(&r);
    let [near, dear] = prices(&r, &g);
    let below = |n: i64| line(&format!("research cheapest below {n}"));
    // Short of science: failed, and it says why, whatever is dearer.
    set(&mut g, "science", &(near - 1).to_string());
    assert_eq!(run_one(&r, &mut g, below(dear)), O::Failed);
    let said = r.view(&g).programs[0].results[0].clone().unwrap();
    let short = said.short.expect("what it was short of");
    assert_eq!((short.resource.as_str(), short.need), ("science", Fx::from_int(near)));
    // Nothing costs less than the cheapest: its own price is not below itself.
    set(&mut g, "science", &(near + dear).to_string());
    assert_eq!(run_one(&r, &mut g, below(near)), O::Done);
    assert_eq!(run_one(&r, &mut g, below(dear)), O::Ran);
    assert!(g.run.research.contains(NEAR));
    // Then done, the dearer one left though the stock covers it.
    assert_eq!(run_one(&r, &mut g, below(dear)), O::Done);
    assert!(!g.run.research.contains(DEAR) && g.amount("science") >= Fx::from_int(dear));
    assert_eq!(run_one(&r, &mut g, below(dear + 1)), O::Ran);
    assert!(g.run.research.contains(DEAR));
    assert_eq!(run_one(&r, &mut g, below(dear + 1)), O::Done, "none on sale");
}

#[test]
fn a_variable_stands_for_the_number() {
    let r = rules();
    let mut g = game(&r);
    let [near, dear] = prices(&r, &g);
    open_meta(&mut g);
    var(&r, &mut g, "MOST", f("0"));
    set(&mut g, "science", &(near + dear).to_string());
    let e = line("research cheapest below MOST");
    assert_eq!(entry_text(&e), "research cheapest below MOST");
    assert_eq!(run_one(&r, &mut g, e.clone()), O::Done, "nothing costs less than 0");
    var(&r, &mut g, "MOST", Fx::from_int(near + 1));
    assert_eq!(run_one(&r, &mut g, e), O::Ran);
    assert!(g.run.research.contains(NEAR) && !g.run.research.contains(DEAR));
}

/// An `until done` pass counts it as `research cheapest`: done once nothing costs less.
#[test]
fn until_done_ends_with_the_dearer_left() {
    let r = rules();
    let mut g = game(&r);
    let [near, dear] = prices(&r, &g);
    set(&mut g, "science", &(near + dear).to_string());
    write(&r, &mut g, &format!("until done:\n  research cheapest below {dear}\nidle"));
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 1 }).unwrap();
    for _ in 0..6 {
        r.advance(&mut g, 1);
    }
    assert!(g.run.research.contains(NEAR) && !g.run.research.contains(DEAR));
    assert_eq!(outcomes(&g)[2], Some(O::Ran), "the loop ended");
}

#[test]
fn it_reads_writes_and_locks_as_research_cheapest() {
    let r = rules();
    let mut g = game(&r);
    for (typed, written) in [
        ("research cheapest below 500", "research cheapest below 500"),
        ("Research  Cheapest BELOW 500", "research cheapest below 500"),
        ("research cheapest", "research cheapest"),
    ] {
        assert_eq!(entry_text(&line(typed)), written);
        assert_eq!(parse(&r, &g, typed).lines[0].status, "ok", "{typed}");
    }
    for (typed, why) in [
        ("research cheapest below", "below N"),
        ("research cheapest below 0", "an amount of 0"),
        ("research cheapest below all", "all"),
        ("research cheapest below 2.5", "2.5"),
        ("research cheapest 500", "below N"),
        ("research cheapest up to 500", "below N"),
        ("research market awareness below 500", "no research"),
    ] {
        let l = parse(&r, &g, typed).lines[0].clone();
        assert!(l.status == "red" && l.reason.as_deref().is_some_and(|x| x.contains(why)), "{typed}: {l:?}");
    }
    // An action's line: an amount goes with `cheapest` alone, and it is a number.
    let set_line = |g: &mut GameState, item: &str, n: Amount| {
        let entries = vec![act(Verb::Research, Some(item), None, Some(n))];
        r.apply(g, &Action::SetProgram { program: 0, entries })
    };
    assert!(set_line(&mut g, CHEAPEST, Amount::N(500)).is_ok());
    assert!(set_line(&mut g, CHEAPEST, Amount::All).is_err());
    assert!(set_line(&mut g, NEAR, Amount::N(500)).is_err());
    // Opened by Conditional Logic.
    assert_eq!(programs::locked(&r, &g, &line("research cheapest below 500")), None);
    g.career.flags.remove(programs::IF_FLAG);
    let why = programs::locked(&r, &g, &line("research cheapest below 500"));
    assert_eq!(why.as_deref(), Some(programs::IF_LOCKED));
    let labels = |g: &GameState| -> Vec<String> {
        instructions(&r, g, "", 0).iter().flat_map(|x| x.all().map(|i| i.label.clone()).collect::<Vec<_>>()).collect()
    };
    assert!(!labels(&g).iter().any(|l| l.contains("cheapest")));
}

#[test]
fn the_list_and_the_completion_know_it() {
    let r = rules();
    let mut g = game(&r);
    open_meta(&mut g);
    let groups = instructions(&r, &g, "", 0);
    let research = groups.iter().flat_map(|x| &x.items).find(|i| i.label == "research <research>").unwrap();
    let forms: Vec<_> = research.forms.iter().map(|i| (i.label.as_str(), i.text.as_str(), i.card.as_deref())).collect();
    assert_eq!(
        forms,
        [
            ("research cheapest", "research cheapest", Some("help:research_cheapest")),
            ("research cheapest below N", "research cheapest below 500", Some("help:research_cheapest_below")),
        ]
    );
    var(&r, &mut g, "MOST", f("500"));
    let shows = |typed: &str| complete(&r, &g, typed, 0).map(|c| c.show);
    assert_eq!(shows("research ch").as_deref(), Some("eapest"));
    assert_eq!(shows("research cheapest"), None);
    assert_eq!(shows("research cheapest ").as_deref(), Some("below "));
    assert_eq!(shows("research cheapest be").as_deref(), Some("low "));
    assert_eq!(shows("research cheapest below MO").as_deref(), Some("ST"));
    assert_eq!(shows("research cheapest below 5"), None);
}

/// Skipped by an `if`, it counts neither way, as `research cheapest` does.
#[test]
fn skipped_it_has_no_goal() {
    let r = rules();
    let mut g = game(&r);
    write(&r, &mut g, "until done:\n  if credits < 0\n    research cheapest below 500\nidle");
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 1 }).unwrap();
    for _ in 0..3 {
        r.advance(&mut g, 1);
    }
    assert_eq!(outcomes(&g)[3], Some(O::Ran), "the loop ended");
}
