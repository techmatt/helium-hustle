//! (523) `research cheapest below N`: the cheapest research on sale, if it costs less than N
//! science now (docs/rules/programs-readings.md).

use super::support::{act, assign, everything_open, put, var, write};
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
    assign(r, g, 0, 1);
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

/// Runs `text`, then an `idle` line, with plenty of science; what it bought before the `idle` ran, in order,
/// or `None` if it never did.
fn bought_by(r: &Rules, g: &mut GameState, text: &str) -> Option<Vec<String>> {
    write(r, g, &format!("{text}\nidle"));
    assign(r, g, 0, 1);
    let last = g.run.programs[0].entries.len() - 1;
    let mut bought = Vec::new();
    for _ in 0..60 {
        set(g, "science", "10000000");
        let before = g.run.research.clone();
        r.advance(g, 1);
        bought.extend(g.run.research.difference(&before).cloned());
        if outcomes(g)[last].is_some() {
            return Some(bought);
        }
    }
    None
}

/// (592, Matt) An `until done` stays until nothing it could buy is on sale: every item under N, one after
/// another, the dearer left; with no `below`, every item.
#[test]
fn until_done_buys_every_one_it_could_and_leaves_the_dearer() {
    let r = rules();
    let start = game(&r);
    let [_, dear] = prices(&r, &start);
    let loops = |tail: &str| bought_by(&r, &mut start.clone(), &format!("until done:\n  research cheapest{tail}"));
    assert_eq!(loops(&format!(" below {dear}")).unwrap(), [NEAR]);
    assert_eq!(loops(&format!(" below {}", dear + 1)).unwrap(), [NEAR, DEAR]);
    assert_eq!(loops("").unwrap(), [NEAR, DEAR]);
    // A variable N, read as the line reads it.
    let mut g = start.clone();
    open_meta(&mut g);
    var(&r, &mut g, "MOST", Fx::from_int(dear + 1));
    assert_eq!(bought_by(&r, &mut g, "until done:\n  research cheapest below MOST").unwrap(), [NEAR, DEAR]);
}

/// (592) An item a purchase opens holds the block too; one not shown yet never does.
#[test]
fn what_a_purchase_opens_counts_and_what_is_not_shown_does_not() {
    let r = rules();
    let mut g = game(&r);
    let c = crate::content::content();
    // An item whose prerequisite alone is on sale beside it.
    let (req, next) = c
        .research
        .iter()
        .filter_map(|it| Some((it.requires.clone()?, it)))
        .find(|(req, it)| {
            let mut g = g.clone();
            g.run.research.extend([NEAR.to_string(), DEAR.to_string()]);
            g.run.research.remove(req);
            g.run.research.remove(&it.id);
            let first = research::cheapest(&r, &g, None).is_some_and(|x| x.id == *req);
            g.run.research.insert(req.clone());
            first && research::cheapest(&r, &g, None).is_some_and(|x| x.id == it.id)
        })
        .expect("a chain of two");
    g.run.research.extend([NEAR.to_string(), DEAR.to_string()]);
    g.run.research.remove(&req);
    g.run.research.remove(&next.id);
    let all = bought_by(&r, &mut g.clone(), "until done:\n  research cheapest").unwrap();
    assert_eq!(all, [req.clone(), next.id.clone()]);
    // Two items unbought but not shown before their events: nothing on sale, and the block ends.
    let mut g = game(&r);
    g.run.events.remove("speculators_arrive");
    g.run.events.remove("atlas_arrives");
    assert!(!g.run.research.contains(NEAR) && !g.run.research.contains(DEAR));
    assert_eq!(bought_by(&r, &mut g, "until done:\n  research cheapest"), Some(vec![]));
}

/// Short of science it fails and the block waits, as before; the view says whether its target is met.
#[test]
fn short_of_science_it_waits_and_the_view_shows_its_target() {
    let r = rules();
    let mut g = game(&r);
    let [near, dear] = prices(&r, &g);
    write(&r, &mut g, &format!("until done:\n  research cheapest below {dear}\nidle"));
    assign(&r, &mut g, 0, 1);
    for _ in 0..8 {
        set(&mut g, "science", &(near - 1).to_string());
        r.advance(&mut g, 1);
        assert_eq!(outcomes(&g)[2], None, "the block holds");
    }
    let met = |g: &GameState| r.view(g).programs[0].targets_met[1];
    assert_eq!(met(&g), Some(false));
    g.run.research.insert(NEAR.into());
    assert_eq!(met(&g), Some(true));
    // Locked, it has none.
    g.career.flags.remove(programs::IF_FLAG);
    assert_eq!(met(&g), None);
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

/// (592, Matt) Skipped by an `if`, it holds the block while something it could buy is on sale.
#[test]
fn skipped_it_holds_the_block_while_it_could_buy() {
    let r = rules();
    let start = game(&r);
    let [near, _] = prices(&r, &start);
    for tail in [String::new(), format!(" below {}", near + 1)] {
        let text = format!("until done:\n  if credits < 0\n    research cheapest{tail}");
        assert_eq!(bought_by(&r, &mut start.clone(), &text), None, "{text}");
        let mut g = start.clone();
        g.run.research.extend([NEAR.to_string(), DEAR.to_string()]);
        assert_eq!(bought_by(&r, &mut g, &text), Some(vec![]), "{text}: none on sale");
    }
    let dearer = format!("until done:\n  if credits < 0\n    research cheapest below {near}");
    assert_eq!(bought_by(&r, &mut start.clone(), &dearer), Some(vec![]));
}
