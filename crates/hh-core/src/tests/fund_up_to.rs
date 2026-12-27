//! (466) `fund <repeatable project> up to N` and a plain `fund` of one: when each is done, where
//! its rate ends, and what the editors say (docs/rules/programs-fund.md, *Fund up to N*).

use super::support::{at, write};
use super::{complete_chain_before, f, open_if, open_meta, outcomes, revealed, rules, set};
use crate::content::content;
use crate::modules::{events, programs, projects};
use crate::program_text::{complete, entry_text, parse, to_text};
use crate::state::{GameState, LineOutcome as O, Op};
use crate::{Action, Fx, Rules};

const GRANT: &str = "science_institute_grant";
pub(super) const PICKET: &str = "ship_picket";

/// Act 2 from Earth's Armada on: the Ships group and the grant are open.
pub(super) fn game(r: &Rules) -> GameState {
    let mut g = revealed(r, 3);
    complete_chain_before(&mut g, "qearths_armada");
    events::check(r, &mut g);
    g.career.flags.insert(programs::LOGIC_FLAG.into());
    open_if(&mut g);
    open_meta(&mut g);
    g.run.enabled_projects.insert("foundation_grant".into());
    for p in [GRANT, PICKET, "foundation_grant"] {
        assert!(projects::unlocked(r, &g, content().project(p).unwrap()), "{p}");
    }
    g
}

/// A day with plenty of what the two projects cost.
pub(super) fn day(r: &Rules, g: &mut GameState) {
    for (res, v) in [("credits", "100000"), ("science", "100000"), ("propellant", "500"), ("energy", "100")] {
        set(g, res, v);
    }
    r.advance(g, 1);
}

/// Pays project `id` all but a step of every cost, its rates left as they are.
pub(super) fn nearly(r: &Rules, g: &mut GameState, id: &str) {
    let p = content().project(id).unwrap();
    for res in p.costs.keys() {
        let c = projects::cost(r, g, p, res);
        g.career.projects.progress.entry(id.into()).or_default().insert(res.clone(), c - Fx::EPSILON);
    }
}

pub(super) fn built(g: &GameState, id: &str) -> u32 {
    projects::completions(g, content().project(id).unwrap())
}

pub(super) fn rated(g: &GameState, id: &str) -> bool {
    g.run.project_rates.contains_key(id)
}

#[test]
fn up_to_two_ends_the_block_and_the_rate_with_the_second_completion() {
    let r = rules();
    let mut g = game(&r);
    write(&r, &mut g, "until done:\n  fund science institute grant max up to 2\nidle");
    for n in 1..=2 {
        for _ in 0..4 {
            day(&r, &mut g);
            assert_ne!(at(&g), 2, "{} of 2", built(&g, GRANT));
        }
        assert!(rated(&g, GRANT));
        assert_eq!(r.view(&g).programs[0].targets_met[1], Some(false));
        nearly(&r, &mut g, GRANT);
        day(&r, &mut g);
        assert_eq!(built(&g, GRANT), n);
    }
    // That very day: no rate left, nothing paid toward the third.
    assert!(!rated(&g, GRANT));
    assert_eq!(r.view(&g).programs[0].targets_met[1], Some(true));
    for _ in 0..6 {
        day(&r, &mut g);
        if outcomes(&g)[2].is_some() {
            break;
        }
    }
    assert_eq!(outcomes(&g)[2], Some(O::Ran), "past the block");
    assert!(projects::progress(&g, content().project(GRANT).unwrap()).is_none(), "the third gets nothing");
}

#[test]
fn a_plain_line_warns_and_ends_the_block_after_the_first() {
    let r = rules();
    let mut g = game(&r);
    write(&r, &mut g, "until done:\n  fund picket max\nidle");
    assert_eq!(r.view(&g).programs[0].warnings, [None, Some(programs::FUND_ONCE), None]);
    for _ in 0..5 {
        day(&r, &mut g);
        assert_ne!(at(&g), 2, "none built");
    }
    nearly(&r, &mut g, PICKET);
    day(&r, &mut g);
    assert_eq!(built(&g, PICKET), 1);
    let mut left = false;
    for _ in 0..4 {
        day(&r, &mut g);
        left |= outcomes(&g)[2].is_some();
    }
    assert!(left, "the block ended after the first");
    assert!(rated(&g, PICKET), "it keeps its rate and funds the next");
}

/// The last to set a rate wins: the line takes over one set before it, by hand or by a plain line,
/// at the same number too; one set after it stands past the N-th.
#[test]
fn the_last_to_set_a_rate_decides_its_end() {
    let r = rules();
    let picket = content().project(PICKET).unwrap();
    let by_hand = |g: &mut GameState| {
        for res in picket.costs.keys() {
            let rate = projects::max_rate(&r, g, picket, res);
            r.apply(g, &Action::SetProjectRate { project: PICKET.into(), resource: res.clone(), rate }).unwrap();
        }
    };
    let line = "fund picket max up to 1";
    // By hand first, by hand after, a plain line after, the line alone, and a plain line first.
    for case in 0..5 {
        let mut g = game(&r);
        if case == 0 {
            by_hand(&mut g);
        }
        if case == 4 {
            write(&r, &mut g, "fund picket max");
            day(&r, &mut g);
            assert!(rated(&g, PICKET) && g.run.project_until.is_empty());
        }
        write(&r, &mut g, line);
        day(&r, &mut g);
        assert_eq!(g.run.project_until[PICKET].len(), picket.costs.len(), "case {case}");
        if case == 1 {
            by_hand(&mut g);
        }
        if case == 2 {
            write(&r, &mut g, "fund picket max");
            day(&r, &mut g);
        }
        write(&r, &mut g, "idle");
        nearly(&r, &mut g, PICKET);
        day(&r, &mut g);
        assert_eq!(built(&g, PICKET), 1);
        assert_eq!(rated(&g, PICKET), case == 1 || case == 2, "case {case}");
    }
    // One cost set by hand since: that one alone goes on.
    let mut g = game(&r);
    write(&r, &mut g, line);
    day(&r, &mut g);
    r.apply(&mut g, &Action::SetProjectRate { project: PICKET.into(), resource: "credits".into(), rate: f("5") })
        .unwrap();
    write(&r, &mut g, "idle");
    nearly(&r, &mut g, PICKET);
    day(&r, &mut g);
    assert_eq!(g.run.project_rates[PICKET].keys().collect::<Vec<_>>(), ["credits"]);
}

/// Excess production completing the N-th ends the line's rates too, and a save keeps their end.
#[test]
fn excess_production_completing_the_last_ends_the_rate() {
    let r = rules();
    let mut g = game(&r);
    write(&r, &mut g, "fund picket 5 up to 1");
    day(&r, &mut g);
    let saved = serde_json::to_string(&g).unwrap();
    g = serde_json::from_str(&saved).unwrap();
    assert!(!g.run.project_until.is_empty());
    let picket = content().project(PICKET).unwrap();
    nearly(&r, &mut g, PICKET);
    let credits = projects::cost(&r, &g, picket, "credits");
    g.career.projects.progress.get_mut(PICKET).unwrap().insert("credits".into(), credits);
    projects::fund_excess(&r, &mut g, &[("propellant".to_string(), f("5"))].into());
    assert_eq!(built(&g, PICKET), 1);
    assert!(!rated(&g, PICKET));
}

/// 516: the excess of the day the drain completes the N-th counts what it took: the next Picket
/// gets only the rest of the most a day.
#[test]
fn the_day_the_last_completes_takes_no_more_than_the_most_a_day() {
    let r = rules();
    let mut g = game(&r);
    write(&r, &mut g, "fund picket max up to 1");
    day(&r, &mut g);
    let picket = content().project(PICKET).unwrap();
    let mut paid = projects::costs(&r, &g, picket);
    *paid.get_mut("propellant").unwrap() -= f("5");
    g.career.projects.progress.insert(PICKET.into(), paid);
    super::set(&mut g, "propellant", "50");
    projects::drain(&r, &mut g);
    assert!(built(&g, PICKET) == 1 && !rated(&g, PICKET));
    projects::fund_excess(&r, &mut g, &[("propellant".to_string(), f("1000"))].into());
    let most = projects::max_rate(&r, &g, picket, "propellant");
    assert_eq!(projects::excess_rate(&g, picket, "propellant"), most - f("5"));
}

/// A line already at its N ends any funding still set: a higher line's (an edit that lowered N),
/// and a rate set by hand.
#[test]
fn a_line_already_at_n_ends_the_funding() {
    let r = rules();
    for by_hand in [false, true] {
        let mut g = game(&r);
        write(&r, &mut g, "fund picket max up to 5");
        day(&r, &mut g);
        g.career.projects.completions.insert(PICKET.into(), 2);
        if by_hand {
            let set = Action::SetProjectRate { project: PICKET.into(), resource: "credits".into(), rate: f("5") };
            r.apply(&mut g, &set).unwrap();
        }
        write(&r, &mut g, "fund picket max up to 2");
        day(&r, &mut g);
        assert!(!rated(&g, PICKET), "by hand: {by_hand}");
    }
}

/// Skipped by an `if`, the goal is the same one (*Skipped goals*).
#[test]
fn a_skipped_line_has_the_same_goal() {
    let r = rules();
    for (line, needs) in [("fund picket max up to 2", 2), ("fund picket max", 1)] {
        for n in 0..=2 {
            let mut g = game(&r);
            g.career.projects.completions.insert(PICKET.into(), n);
            write(&r, &mut g, &format!("until done:\n  if credits < 1\n    {line}\nidle"));
            let mut ended = false;
            for _ in 0..8 {
                day(&r, &mut g);
                ended |= outcomes(&g)[3].is_some();
            }
            assert_eq!(ended, n >= needs, "{line} with {n} built");
        }
    }
}

#[test]
fn both_numbers_may_be_variables() {
    let r = rules();
    let mut g = game(&r);
    for (n, v) in [("RATE", "5"), ("SHIPS", "1")] {
        r.apply(&mut g, &Action::SetVariable { name: n.into(), value: f(v).into() }).unwrap();
    }
    let text = "fund picket RATE up to SHIPS";
    write(&r, &mut g, text);
    let e = g.run.programs[0].entries[0].clone();
    assert_eq!(entry_text(&e), text);
    assert_eq!(e.variables(), ["RATE", "SHIPS"]);
    assert_eq!(serde_json::from_str::<crate::state::Entry>(&serde_json::to_string(&e).unwrap()).unwrap(), e);
    day(&r, &mut g);
    assert_eq!(g.run.project_rates[PICKET]["credits"], f("5"));
    nearly(&r, &mut g, PICKET);
    day(&r, &mut g);
    assert!(built(&g, PICKET) == 1 && !rated(&g, PICKET));
    assert_eq!(r.view(&g).programs[0].targets_met[0], Some(true));
}

#[test]
fn the_line_reads_writes_and_refuses() {
    let r = rules();
    let g = game(&r);
    for text in ["fund picket up to 1", "fund picket 5 up to 3", "fund science institute grant max up to 2"] {
        let p = parse(&r, &g, text);
        assert_eq!((p.lines[0].status, p.lines[0].warning), ("ok", None), "{text}: {:?}", p.lines);
        assert_eq!(to_text(&p.entries).trim_end(), text);
    }
    for (text, why) in [
        ("fund foundation grant up to 2", "Foundation Grant is built once, so it takes no up to N"),
        ("fund foundation grant max up to 1", "Foundation Grant is built once, so it takes no up to N"),
        ("fund picket up to 0", "fund Picket up to 0"),
        ("fund picket 0 up to 2", "fund Picket 0 stops the funding, so it takes no up to N"),
    ] {
        let p = parse(&r, &g, text);
        assert_eq!((p.lines[0].status, p.lines[0].reason.as_deref()), ("red", Some(why)), "{text}");
        assert!(matches!(p.entries[0].op, Op::Unparsed { .. }));
    }
}

#[test]
fn the_warning_shows_only_on_a_plain_line_inside_an_until_done() {
    let r = rules();
    let g = game(&r);
    let warned = |text: &str| -> Vec<usize> {
        let p = parse(&r, &g, text);
        assert!(p.lines.iter().all(|l| l.status == "ok"), "{:?}", p.lines);
        (0..p.lines.len()).filter(|&k| p.lines[k].warning == Some(programs::FUND_ONCE)).collect()
    };
    assert_eq!(warned("until done:\n  if credits > 5\n    fund picket\n  else\n    fund picket 5"), [2, 4]);
    assert_eq!(warned("until done:\n  while credits > 5\n    fund science institute grant max"), [2]);
    assert!(warned("fund picket max\nif credits > 5\n  fund picket").is_empty(), "outside");
    let quiet = "until done:\n  fund picket up to 1\n  fund picket 0\n  fund foundation grant max\nfund picket";
    assert!(warned(quiet).is_empty());
}

#[test]
fn tab_offers_up_to_after_a_repeatable_projects_name_or_amount() {
    let r = rules();
    let mut g = game(&r);
    r.apply(&mut g, &Action::SetVariable { name: "RATE".into(), value: f("5").into() }).unwrap();
    let shown = |text: &str| complete(&r, &g, text, 0).map(|c| c.show);
    for text in [
        "fund picket",
        "fund picket max",
        "fund picket 5",
        "fund picket RATE",
        "fund picket all",
        "Fund Science Institute Grant max",
    ] {
        assert_eq!(shown(&format!("{text} ")).as_deref(), Some("up to "), "{text}");
        assert_eq!(shown(&format!("{text} u")).as_deref(), Some("p to "), "{text} u");
    }
    for text in ["fund foundation grant ", "fund foundation grant max ", "fund foundation grant max u"] {
        assert_eq!(shown(text), None, "{text}");
    }
}
