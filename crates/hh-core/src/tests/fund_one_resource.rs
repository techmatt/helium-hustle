//! (470) `fund <project> <resource> <N | max>`: the one rate it sets, when it is done, how it
//! sits beside an `up to N` line, and what the editors say (docs/rules/programs-fund.md, *Fund
//! one resource*).

use super::fund_up_to::{built, day, game, nearly, rated, PICKET};
use super::support::{at, write};
use super::{f, outcomes, rules, set, set_rank};
use crate::content::content;
use crate::modules::{programs, projects};
use crate::program_highlight::tokens;
use crate::program_text::{complete, entry_text, instructions, parse, to_text};
use crate::state::{Entry, GameState, LineOutcome as O};
use crate::{Action, Fx, Rules};

const ACT: &str = "ai_consciousness";

/// [`game`] with the AI Consciousness Act open (Humanist rank 5 reached).
fn with_act(r: &Rules) -> GameState {
    let mut g = game(r);
    set_rank(r, &mut g, "humanist", 9);
    r.advance(&mut g, 1);
    assert!(projects::unlocked(r, &g, content().project(ACT).unwrap()));
    g
}

fn rate(g: &GameState, id: &str, res: &str) -> Fx {
    g.run.project_rates.get(id).and_then(|m| m.get(res)).copied().unwrap_or(Fx::ZERO)
}

/// A day with plenty of what the Act costs.
fn act_day(r: &Rules, g: &mut GameState) {
    set(g, "he3", "100");
    set(g, "circuits", "100");
    day(r, g);
}

#[test]
fn everything_at_the_most_but_helium_3() {
    let r = rules();
    let mut g = with_act(&r);
    write(&r, &mut g, "fund ai consciousness act max\nfund ai consciousness act helium-3 2");
    let act = content().project(ACT).unwrap();
    let most = |g: &GameState, res: &str| projects::max_rate(&r, g, act, res);
    act_day(&r, &mut g);
    act_day(&r, &mut g);
    assert_eq!(rate(&g, ACT, "he3"), f("2"));
    for res in ["credits", "circuits"] {
        assert_eq!(rate(&g, ACT, res), most(&g, res), "{res}");
    }
    // 0 stops it alone, and that line is done; `max` is the most a day.
    for (amount, want) in [("0", Fx::ZERO), ("max", most(&g, "he3"))] {
        write(&r, &mut g, &format!("fund ai consciousness act helium-3 {amount}"));
        act_day(&r, &mut g);
        assert_eq!(rate(&g, ACT, "he3"), want, "{amount}");
        assert_eq!(rate(&g, ACT, "credits"), most(&g, "credits"));
    }
}

#[test]
fn zero_stops_a_closed_projects_rates() {
    // 478: the rank lost, the Act closes and keeps its rates; a line at 0 ends them for good.
    let r = rules();
    for (line, left) in [("fund ai consciousness act 0", 0), ("fund ai consciousness act helium-3 0", 2)] {
        let mut g = with_act(&r);
        write(&r, &mut g, "fund ai consciousness act 5");
        act_day(&r, &mut g);
        assert_eq!(g.run.project_rates[ACT].len(), 3);
        set_rank(&r, &mut g, "humanist", 0);
        write(&r, &mut g, line);
        act_day(&r, &mut g);
        assert!(!projects::unlocked(&r, &g, content().project(ACT).unwrap()), "closed");
        assert_eq!(g.run.project_rates.get(ACT).map_or(0, |m| m.len()), left, "{line}");
        assert_eq!(rate(&g, ACT, "he3"), Fx::ZERO, "{line}");
        write(&r, &mut g, "idle");
        set_rank(&r, &mut g, "humanist", 9);
        act_day(&r, &mut g);
        act_day(&r, &mut g);
        assert_eq!(rate(&g, ACT, "he3"), Fx::ZERO, "{line}: open again, still stopped");
    }
}

#[test]
fn until_done_ends_when_that_cost_is_paid() {
    let r = rules();
    let mut g = with_act(&r);
    let act = content().project(ACT).unwrap();
    write(&r, &mut g, "until done:\n  fund ai consciousness act helium-3 2\nidle");
    for _ in 0..6 {
        act_day(&r, &mut g);
        assert_ne!(at(&g), 2, "still owed");
    }
    assert_eq!(r.view(&g).programs[0].targets_met[1], Some(false));
    let owed = projects::cost(&r, &g, act, "he3") - Fx::EPSILON;
    g.career.projects.progress.entry(ACT.into()).or_default().insert("he3".into(), owed);
    let mut left = false;
    for _ in 0..5 {
        act_day(&r, &mut g);
        left |= outcomes(&g)[2] == Some(O::Ran);
    }
    assert!(left, "past the block");
    assert_eq!(r.view(&g).programs[0].targets_met[1], Some(true));
    assert_eq!(projects::funded_lines(&r, &g, act), ["he3"]);
    assert_eq!(built(&g, ACT), 0);
}

/// Skipped by an `if`, the goal is the same; with an amount of 0 the line has none.
#[test]
fn a_skipped_line_has_the_same_goal() {
    let r = rules();
    let act = content().project(ACT).unwrap();
    for (line, paid, ends) in [("2", false, false), ("2", true, true), ("0", false, true)] {
        let mut g = with_act(&r);
        if paid {
            let cost = projects::cost(&r, &g, act, "he3");
            g.career.projects.progress.entry(ACT.into()).or_default().insert("he3".into(), cost);
        }
        let text = format!("until done:\n  if credits < 1\n    fund ai consciousness act helium-3 {line}\nidle");
        write(&r, &mut g, &text);
        let mut ended = false;
        for _ in 0..8 {
            act_day(&r, &mut g);
            ended |= outcomes(&g)[3].is_some();
        }
        assert_eq!(ended, ends, "{line}, paid: {paid}");
    }
}

/// After an `up to 2` line: its rate alone changes, every rate ends at the second Picket, and the
/// line starts no third however often it runs, until that rate is set by hand.
#[test]
fn up_to_n_still_ends_every_rate() {
    let r = rules();
    for looping in [false, true] {
        let mut g = game(&r);
        write(&r, &mut g, "fund picket max up to 2\nfund picket propellant 0\nfund picket propellant 2");
        for _ in 0..3 {
            day(&r, &mut g);
        }
        let most = projects::max_rate(&r, &g, content().project(PICKET).unwrap(), "credits");
        assert_eq!((rate(&g, PICKET, "propellant"), rate(&g, PICKET, "credits")), (f("2"), most));
        if !looping {
            write(&r, &mut g, "fund picket propellant 2");
        }
        for n in 1..=2 {
            assert!(rated(&g, PICKET), "{n}");
            nearly(&r, &mut g, PICKET);
            // Looping, the pass has a day with propellant at 0: a few days each.
            for _ in 0..3 {
                if built(&g, PICKET) < n {
                    day(&r, &mut g);
                }
            }
            assert_eq!(built(&g, PICKET), n);
        }
        // The row's hover says why it sets nothing.
        let why = "funding stopped after the 2nd Picket, so this line sets nothing";
        let mut said = false;
        for _ in 0..7 {
            assert!(!rated(&g, PICKET), "looping: {looping}");
            day(&r, &mut g);
            let v = r.view(&g);
            said |=
                v.programs[0].results.iter().flatten().any(|x| x.outcome == O::Done && x.why.as_deref() == Some(why));
        }
        assert!(said, "looping: {looping}");
        // Funded again by hand, the line sets its rate again; each resource its own.
        write(&r, &mut g, "fund picket propellant 2");
        by_hand(&r, &mut g, "credits");
        day(&r, &mut g);
        assert_eq!((rate(&g, PICKET, "propellant"), rate(&g, PICKET, "credits")), (Fx::ZERO, f("5")));
        by_hand(&r, &mut g, "propellant");
        day(&r, &mut g);
        assert_eq!((rate(&g, PICKET, "propellant"), rate(&g, PICKET, "credits")), (f("2"), f("5")));
    }
}

/// The Picket's `res` at 5 a day, as the Projects panel sets it.
fn by_hand(r: &Rules, g: &mut GameState, res: &str) {
    let set = Action::SetProjectRate { project: PICKET.into(), resource: res.into(), rate: f("5") };
    r.apply(g, &set).unwrap();
}

/// (Amendment #17447) One-resource lines each with their own `up to 2`: two Pickets, nothing toward
/// a third, and the block around them ends.
#[test]
fn one_resource_lines_with_up_to_build_two() {
    let r = rules();
    let mut g = game(&r);
    let lines = "fund picket credits max up to 2\n  fund picket propellant 2 up to 2";
    write(&r, &mut g, &format!("until done:\n  {lines}\nidle"));
    let picket = content().project(PICKET).unwrap();
    for n in 1..=2 {
        for _ in 0..4 {
            day(&r, &mut g);
            assert_ne!(at(&g), 3, "{} of 2", built(&g, PICKET));
        }
        let most = projects::max_rate(&r, &g, picket, "credits");
        assert_eq!((rate(&g, PICKET, "propellant"), rate(&g, PICKET, "credits")), (f("2"), most));
        // A cost paid is not the goal: the completions are.
        let paid = projects::cost(&r, &g, picket, "propellant");
        g.career.projects.progress.entry(PICKET.into()).or_default().insert("propellant".into(), paid);
        assert_eq!(r.view(&g).programs[0].targets_met[2], Some(false));
        nearly(&r, &mut g, PICKET);
        day(&r, &mut g);
        assert_eq!(built(&g, PICKET), n);
    }
    let mut left = false;
    for _ in 0..8 {
        assert!(!rated(&g, PICKET));
        left |= outcomes(&g)[3].is_some();
        day(&r, &mut g);
    }
    assert!(left, "past the block");
    assert!(projects::progress(&g, picket).is_none(), "the third gets nothing");
}

/// (478) An `up to N` line that ends funding says what it ended: one cost's, or the project's.
#[test]
fn an_up_to_line_says_what_it_stopped() {
    let r = rules();
    for (line, want) in [
        ("fund picket credits 1 up to 1", "the 1st Picket is complete, so it stopped the Credits funding"),
        ("fund picket max up to 1", "the 1st Picket is complete, so it stopped the funding"),
    ] {
        let mut g = game(&r);
        g.career.projects.completions.insert(PICKET.into(), 1);
        by_hand(&r, &mut g, "credits");
        by_hand(&r, &mut g, "propellant");
        write(&r, &mut g, line);
        day(&r, &mut g);
        let why = r.view(&g).programs[0].results[0].as_ref().and_then(|x| x.why.clone());
        assert_eq!(why.as_deref(), Some(want), "{line}");
        assert_eq!(rate(&g, PICKET, "propellant") > Fx::ZERO, line.contains("credits"), "{line}");
    }
}

/// Each rate has its own end; the last to set it wins; a line without `up to` keeps its present end.
#[test]
fn each_rate_has_its_own_end() {
    let r = rules();
    let mut g = game(&r);
    // The credits end at the first; the propellant, set by hand, goes on.
    by_hand(&r, &mut g, "propellant");
    write(&r, &mut g, "fund picket credits max up to 1");
    day(&r, &mut g);
    write(&r, &mut g, "fund picket credits 3");
    day(&r, &mut g);
    assert_eq!((rate(&g, PICKET, "credits"), rate(&g, PICKET, "propellant")), (f("3"), f("5")));
    nearly(&r, &mut g, PICKET);
    for _ in 0..3 {
        day(&r, &mut g);
        assert_eq!((rate(&g, PICKET, "credits"), rate(&g, PICKET, "propellant")), (Fx::ZERO, f("5")));
    }
    // The propellant still funded, the hover names the cost that stopped.
    let why = r.view(&g).programs[0].results[0].as_ref().and_then(|x| x.why.clone());
    assert_eq!(why.as_deref(), Some("Credits funding stopped after the 1st Picket, so this line sets nothing"));
    // Setting the other cost's rate lifts nothing, nor does its own `up to` at its N, which ends
    // the rate still set.
    write(&r, &mut g, "fund picket propellant 4\nfund picket credits 3\nfund picket propellant 4 up to 1");
    for want in ["4", "4", "0", "0"] {
        day(&r, &mut g);
        assert_eq!((rate(&g, PICKET, "credits"), rate(&g, PICKET, "propellant")), (Fx::ZERO, f(want)));
    }
    // A higher `up to` funds it again, to its own end.
    write(&r, &mut g, "fund picket credits 3 up to 2");
    day(&r, &mut g);
    assert_eq!((rate(&g, PICKET, "credits"), rate(&g, PICKET, "propellant")), (f("3"), Fx::ZERO));
}

/// A variable at 0 on an `up to N` line lifts no end reached; an N at 0 stops the funding and leaves
/// a one-resource line done.
#[test]
fn a_variable_at_0_on_an_up_to_line() {
    let r = rules();
    let mut g = game(&r);
    r.apply(&mut g, &Action::SetVariable { name: "ZERO".into(), value: Fx::ZERO.into() }).unwrap();
    write(&r, &mut g, "until done:\n  fund picket max up to ZERO\n  fund picket propellant 2\nidle");
    let mut left = false;
    for _ in 0..6 {
        day(&r, &mut g);
        assert!(!rated(&g, PICKET));
        left |= outcomes(&g)[3].is_some();
    }
    assert!(left, "past the block");
    let mut g = game(&r);
    r.apply(&mut g, &Action::SetVariable { name: "ZERO".into(), value: Fx::ZERO.into() }).unwrap();
    g.career.projects.completions.insert(PICKET.into(), 2);
    write(&r, &mut g, "fund picket ZERO up to 2\nfund picket propellant 2");
    for _ in 0..4 {
        day(&r, &mut g);
        assert!(!rated(&g, PICKET));
    }
}

#[test]
fn the_line_reads_writes_and_refuses() {
    let r = rules();
    let mut g = with_act(&r);
    r.apply(&mut g, &Action::SetVariable { name: "RATE".into(), value: f("3").into() }).unwrap();
    for text in [
        "fund ai consciousness act helium-3 2",
        "fund ai consciousness act circuit boards max",
        "fund picket propellant 0",
        "fund picket propellant RATE",
        "fund picket propellant max up to 2",
        "fund picket propellant RATE up to RATE",
    ] {
        let p = parse(&r, &g, text);
        assert_eq!((p.lines[0].status, p.lines[0].warning), ("ok", None), "{text}: {:?}", p.lines);
        assert_eq!(entry_text(&p.entries[0]), text);
        let json = serde_json::to_string(&p.entries[0]).unwrap();
        assert_eq!(serde_json::from_str::<Entry>(&json).unwrap(), p.entries[0]);
    }
    assert_eq!(
        to_text(&parse(&r, &g, "fund ai_consciousness he3 2").entries).trim_end(),
        "fund ai consciousness act helium-3 2"
    );
    let costs = "It costs Helium-3, Circuit Boards and Credits.";
    for (text, why) in [
        ("fund ai consciousness act titanium 2", format!("AI Consciousness Act costs no Titanium. {costs}")),
        ("fund ai consciousness act cheese 2", format!("no resource \"cheese\" after AI Consciousness Act. {costs}")),
        (
            "fund ai consciousness act helium-3 2 up to 2",
            "AI Consciousness Act is built once, so it takes no up to N".into(),
        ),
        (
            "fund picket propellant 0 up to 2",
            "fund Picket Propellant 0 stops the funding, so it takes no up to N".into(),
        ),
        ("fund picket propellant up to 2", "fund Picket Propellant needs an amount: N a day, or max".into()),
        ("fund picket propellant", "fund Picket Propellant needs an amount: N a day, or max".into()),
    ] {
        let p = parse(&r, &g, text);
        assert_eq!((p.lines[0].status, p.lines[0].reason.as_deref()), ("red", Some(why.as_str())), "{text}");
    }
    // The repeatable project's warning is the whole-project line's alone.
    let p = parse(&r, &g, "until done:\n  fund picket propellant 2\n  fund picket max");
    assert_eq!([p.lines[1].warning, p.lines[2].warning], [None, Some(programs::FUND_ONCE)]);
    // The variable's value, and at 0 a stop.
    for (v, want) in [("3", "3"), ("0", "0")] {
        r.apply(&mut g, &Action::SetVariable { name: "RATE".into(), value: f(v).into() }).unwrap();
        write(&r, &mut g, "fund picket propellant RATE");
        day(&r, &mut g);
        assert_eq!(rate(&g, PICKET, "propellant"), f(want));
    }
}

/// No project's name followed by a resource's is another project's, by name or id; each pair
/// reads as itself and is colored as its two things.
#[test]
fn a_project_then_a_resource_is_never_another_project() {
    let c = content();
    let low = |s: &str| s.to_lowercase();
    let mut lines = Vec::new();
    for p in &c.projects {
        for res in &c.resources {
            for (a, b) in [(&p.name, &res.name), (&p.id, &res.id), (&p.name, &res.id), (&p.id, &res.name)] {
                let both = low(&format!("{a} {b}"));
                assert!(c.projects.iter().all(|x| low(&x.name) != both && low(&x.id) != both), "{both}");
            }
            if p.costs.contains_key(&res.id) {
                lines.push((low(&p.name), res));
            }
        }
    }
    let text: Vec<String> = lines.iter().map(|(p, res)| format!("fund {p} {} 2", low(&res.name))).collect();
    for ((line, (p, res)), ts) in text.iter().zip(&lines).zip(tokens(&text.join("\n"))) {
        assert_eq!(ts.iter().map(|t| t.kind).collect::<Vec<_>>(), ["verb", "thing", "thing", "number"], "{line}");
        assert_eq!((&line[ts[1].from..ts[1].to], ts[2].resource.as_ref()), (p.as_str(), Some(&res.id)));
    }
}

#[test]
fn tab_and_all_instructions_offer_a_projects_costs() {
    let r = rules();
    let mut g = with_act(&r);
    r.apply(&mut g, &Action::SetVariable { name: "RATE".into(), value: f("5").into() }).unwrap();
    let shown = |text: &str| complete(&r, &g, text, 0).map(|c| c.show);
    for (text, rest) in [
        ("fund ai consciousness act h", "elium-3"),
        ("fund ai consciousness act ci", "rcuit boards"),
        ("fund picket p", "ropellant"),
        ("fund picket propellant R", "ATE"),
        ("fund picket ", "up to "),
        ("fund picket propellant 2 ", "up to "),
        ("fund picket propellant max u", "p to "),
        ("fund picket propellant RATE ", "up to "),
    ] {
        assert_eq!(shown(text).as_deref(), Some(rest), "{text}");
    }
    for text in [
        "fund ai consciousness act t",
        "fund picket propellant ",
        "fund ai consciousness act helium-3 2 ",
        "fund ai consciousness act helium-3 2 u",
    ] {
        assert_eq!(shown(text), None, "{text}");
    }
    let groups = instructions(&r, &g, "", 0);
    let item = groups
        .iter()
        .flat_map(|x| &x.items)
        .find(|i| i.label == "fund <project> <resource> <N | max> [up to N]")
        .unwrap();
    assert_eq!(item.card.as_deref(), Some("help:fund_resource"));
    assert!(item.choices.iter().any(|c| c.text == "fund ai consciousness act helium-3 max"), "{:?}", item.choices);
    assert!(item.choices.iter().all(|c| parse(&r, &g, &c.text).lines[0].status == "ok"));
    // Blocks' choice: the project's own costs.
    let v = r.view(&g);
    let fund = v.verbs.iter().find(|x| x.verb == crate::state::Verb::Fund).unwrap();
    let act = fund.targets.as_ref().unwrap().iter().find(|c| c.value == ACT).unwrap();
    assert_eq!(act.costs, ["he3", "circuits", "credits"]);
}
