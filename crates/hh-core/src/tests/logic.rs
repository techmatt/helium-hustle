//! Program instructions beyond commands: `if` blocks, `build` and `buy land`
//! (docs/rules/programs.md).

use super::support::{build, coloned, own, put, when};
use super::{f, logic_open, open_if, outcomes, rules, set};
use crate::modules::{economy, programs};
use crate::state::{Clause, Cmp, Condition, Entry, GameState, Holding, Join, Joined, LineOutcome as O, Op, Reading};
use crate::{Action, Fx};

fn clause(reading: Reading, cmp: Cmp, v: &str) -> Clause {
    Clause::new(reading, cmp, f(v))
}

fn amount(res: &str, cmp: Cmp, v: &str) -> Clause {
    clause(Reading::Amount { resource: res.into() }, cmp, v)
}

fn one(c: Clause) -> Condition {
    Condition { first: c, rest: None }
}

#[test]
fn the_briefs_program_builds_a_base_unattended() {
    let r = rules();
    let mut g = logic_open(&r);
    let energy = Reading::Percent { resource: "energy".into() };
    let entries = vec![
        build("solar_panel", Some(4)),
        when(one(clause(energy, Cmp::Lt, "1"))),
        build("solar_panel", None).indent(),
        when(Condition {
            first: clause(Reading::FreeLand, Cmp::Lt, "1"),
            rest: Some(Joined { join: Join::And, clause: amount("credits", Cmp::Gt, "500") }),
        }),
        Entry::new(Op::BuyLand { up_to: None }).indent(),
        when(one(amount("credits", Cmp::Gt, "800"))),
        build("data_center", Some(3)).indent(),
    ];
    put(&r, &mut g, entries).unwrap();
    own(&mut g, "storage_depot", 1);
    // Materials arrive daily; credits only from day 20: the Data Centers wait for them.
    for day in 0..60 {
        // Past their caps (over-cap stock stays, 267); a depot lets prices past the base caps.
        set(&mut g, "titanium", "500");
        set(&mut g, "circuits", "500");
        if day < 20 {
            set(&mut g, "credits", "100");
        } else {
            set(&mut g, "credits", "2000");
        }
        r.advance(&mut g, 1);
        if day == 10 {
            assert_eq!(g.owned("data_center"), 1, "waiting for credits");
            let v = r.view(&g);
            let c = v.programs[0].conditions[5].as_ref().expect("an if line");
            assert!(!c.holds);
            assert_eq!(c.clauses[0].value, Some(g.amount("credits")));
            assert!(v.programs[0].conditions[0].is_none());
        }
    }
    assert_eq!(g.owned("data_center"), 3, "{:?} {:?}", outcomes(&g), g.run.today.shorts);
    assert_eq!(g.owned("solar_panel"), 4, "energy never ran short, so the if never built");
    assert_eq!(g.run.land_bought, 0);
}

#[test]
fn a_false_if_jumps_its_body_in_its_one_step_and_a_true_one_runs_it_whole() {
    let r = rules();
    let mut g = logic_open(&r);
    set(&mut g, "credits", "10");
    let entries = vec![
        when(one(amount("credits", Cmp::Gt, "49"))),
        Entry::command("idle", 1).indent(),
        Entry::command("idle", 1).indent(),
        Entry::command("cloud_compute", 1),
    ];
    put(&r, &mut g, entries).unwrap();
    // False: the `if` is the day's line; the whole body is jumped with it.
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[..3], [Some(O::False), Some(O::Jumped), Some(O::Jumped)]);
    assert_eq!(g.run.programs[0].entry, 3);
    r.advance(&mut g, 1);
    assert!(outcomes(&g)[3].is_some());
    assert_eq!(g.run.programs[0].entry, 0);
    // True on entry: its step, then both body lines run, though the condition turns false midway.
    set(&mut g, "credits", "50");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::True));
    assert_eq!(g.run.programs[0].entry, 1);
    set(&mut g, "credits", "0");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[1], Some(O::Ran));
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[2], Some(O::Ran));
    assert_eq!(g.run.programs[0].entry, 3);
}

#[test]
fn an_if_decides_its_else_in_its_one_step_and_the_else_line_is_free() {
    let r = rules();
    let mut g = logic_open(&r);
    let entries = vec![
        when(one(amount("credits", Cmp::Gt, "49"))),
        Entry::command("idle", 1).indent(),
        Entry::new(Op::Else {}),
        Entry::command("idle", 2).indent(),
        Entry::command("idle", 1).indent(),
        Entry::command("idle", 1),
    ];
    put(&r, &mut g, entries).unwrap();
    // False: the `if`'s step jumps its body to the else's body.
    set(&mut g, "credits", "10");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[..3], [Some(O::False), Some(O::Jumped), None]);
    assert_eq!(g.run.programs[0].entry, 3);
    for _ in 0..2 {
        r.advance(&mut g, 1);
        assert_eq!(outcomes(&g)[3], Some(O::Ran));
    }
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[4], Some(O::Ran));
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[5], Some(O::Ran));
    assert_eq!(g.run.programs[0].entry, 0);
    // True: the `if`'s step, then its body; the else line is passed free with its body.
    set(&mut g, "credits", "50");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::True));
    assert_eq!(g.run.programs[0].entry, 1);
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[1], Some(O::Ran));
    assert_eq!(g.run.programs[0].entry, 2);
    // The next step passes the else free and runs the last line.
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[2..], [None, Some(O::Jumped), Some(O::Jumped), Some(O::Ran)]);
    assert_eq!(g.run.programs[0].entry, 0);
}

#[test]
fn an_else_after_an_empty_if_body_and_a_locked_if_skips_both_bodies() {
    let r = rules();
    let mut g = logic_open(&r);
    set(&mut g, "credits", "10");
    let entries = vec![
        when(one(amount("credits", Cmp::Gt, "49"))),
        Entry::new(Op::Else {}),
        Entry::command("idle", 1).indent(),
        Entry::command("cloud_compute", 1),
    ];
    put(&r, &mut g, entries.clone()).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(g.run.programs[0].entry, 2, "false: into the else's body");
    // A locked `if` passes over its body and its else's, free.
    let mut g = r.new_game(1);
    g.career.flags.insert(programs::LOGIC_FLAG.into());
    set(&mut g, "credits", "10");
    put(&r, &mut g, entries).unwrap();
    assert!(r.view(&g).programs[0].locked[1].is_some(), "an else is open when its if is");
    r.advance(&mut g, 1);
    let lines = outcomes(&g);
    assert_eq!(lines[..3], [None, None, Some(O::Jumped)]);
    assert!(lines[3].is_some(), "the line after both bodies took the step");
}

#[test]
fn an_else_stands_only_after_an_if_or_its_body_once() {
    let r = rules();
    let mut g = logic_open(&r);
    let yes = || when(one(amount("credits", Cmp::Gt, "49")));
    let idle = || Entry::command("idle", 1);
    let els = || Entry::new(Op::Else {});
    let bad = [
        vec![els()],
        vec![idle(), els()],
        vec![yes(), idle(), els()],
        vec![yes(), els(), els()],
        vec![yes(), els(), idle().indent(), els()],
        vec![yes(), els().indent()],
        // 311: a while has no else; an else stands at its if's depth.
        vec![Entry::new(Op::While { when: one(amount("credits", Cmp::Gt, "49")) }), els()],
        vec![yes(), idle().indent(), els().indent()],
    ];
    for entries in bad {
        assert!(put(&r, &mut g, entries.clone()).is_err(), "{entries:?}");
    }
    for entries in [
        vec![yes(), els()],
        vec![yes(), idle().indent(), els(), idle().indent(), idle(), yes(), els()],
        // 311: blocks nest, an else in a body too.
        vec![yes(), els(), yes().indent()],
        vec![yes(), yes().indent(), idle().indent().indent(), els()],
        vec![
            yes(),
            yes().indent(),
            idle().indent().indent(),
            els().indent(),
            idle().indent().indent(),
            els(),
            idle().indent(),
        ],
    ] {
        put(&r, &mut g, entries).unwrap();
    }
    let json = serde_json::to_string(&els()).unwrap();
    assert_eq!(json, r#"{"op":"else"}"#);
}

#[test]
fn an_if_is_checked_once_and_its_body_line_runs_once_per_processor() {
    let r = rules();
    let mut g = logic_open(&r);
    own(&mut g, "data_center", 3);
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 3 }).unwrap();
    set(&mut g, "credits", "1000");
    set(&mut g, "titanium", "500");
    // 430: the `if` is checked once and costs the day, whatever the processors; the next
    // day its body line builds three Solar Panels, though the first leaves the `if` false.
    let rich = one(amount("credits", Cmp::Gt, "999"));
    put(&r, &mut g, vec![when(rich), build("solar_panel", None).indent()]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(g.owned("solar_panel"), 1);
    assert_eq!(outcomes(&g), [Some(O::True), None]);
    assert_eq!(g.run.today.steps[&0].taken, 1, "one check, not one per processor");
    r.advance(&mut g, 1);
    assert_eq!(g.owned("solar_panel"), 4);
    assert_eq!(outcomes(&g), [None, Some(O::Ran)]);
    assert_eq!(g.run.today.steps[&0].taken, 3);
}

#[test]
fn a_repeated_line_records_each_run_of_its_pass_for_the_gutter() {
    use crate::state::Repeat;
    let r = rules();
    let mut g = logic_open(&r);
    let rep = |g: &GameState| crate::view::build(&r, g).programs[0].repeats.clone();
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 1 }).unwrap();
    put(&r, &mut g, vec![Entry::command("idle", 4)]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(rep(&g), [Some(Repeat { done: 1, ..Repeat::default() })]);
    r.advance(&mut g, 3);
    assert_eq!(rep(&g), [Some(Repeat { done: 4, ..Repeat::default() })], "the last pass stays whole");
    r.advance(&mut g, 1);
    assert_eq!(rep(&g)[0].map(|x| x.done), Some(1), "a new pass starts afresh");
    // Failed runs: red, by run; a new program clears the record; a single run keeps none.
    set(&mut g, "credits", "0");
    put(&r, &mut g, vec![Entry::command("buy_ice", 3), Entry::command("idle", 1)]).unwrap();
    assert_eq!(rep(&g), [None, None]);
    r.advance(&mut g, 2);
    assert_eq!(rep(&g), [Some(Repeat { done: 2, failed: 2, first_fails: 0b11, ..Repeat::default() }), None]);
}

#[test]
fn editing_a_program_keeps_its_pointer_on_its_instruction() {
    // Matt, 140: only Reset and a load restart the pointer.
    let r = rules();
    let mut g = logic_open(&r);
    let at = |g: &GameState| (g.run.programs[0].entry, g.run.programs[0].step);
    let edit = |g: &mut GameState, entries: Vec<Entry>, from: Vec<Option<u32>>| {
        r.apply(g, &Action::EditProgram { program: 0, entries, from }).unwrap()
    };
    let (a, b, c) = (Entry::command("idle", 1), Entry::command("idle", 3), Entry::command("cloud_compute", 1));
    let three = vec![a.clone(), b.clone(), c.clone()];
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 1 }).unwrap();
    put(&r, &mut g, three.clone()).unwrap();
    r.advance(&mut g, 3);
    assert_eq!(at(&g), (1, 2), "2 of x3 done on line 2");
    // A count raised: 2 of 3 goes on at 3 of 4, its gutter record kept.
    let b4 = Entry::command("idle", 4);
    edit(&mut g, vec![a.clone(), b4.clone(), c.clone()], vec![Some(0), Some(1), Some(2)]);
    assert_eq!(at(&g), (1, 2));
    assert_eq!(g.run.programs[0].repeats.get(&1).map(|x| x.done), Some(2));
    // A line inserted above: the pointer moves down with its line.
    edit(&mut g, vec![c.clone(), a.clone(), b4.clone(), c.clone()], vec![None, Some(0), Some(1), Some(2)]);
    assert_eq!(at(&g), (2, 2));
    // Reordered: the same instruction, wherever it went.
    edit(&mut g, vec![b4.clone(), c.clone(), a.clone(), c.clone()], vec![Some(2), Some(0), Some(1), Some(3)]);
    assert_eq!(at(&g), (0, 2));
    // Moved again with a line below deleted, then the count lowered to the runs done: the
    // next line, fresh.
    edit(&mut g, vec![c.clone(), b4.clone(), a.clone()], vec![Some(1), Some(0), Some(2)]);
    assert_eq!(at(&g), (1, 2));
    edit(&mut g, vec![c.clone(), Entry::command("idle", 2), a.clone()], vec![Some(0), Some(1), Some(2)]);
    assert_eq!(at(&g), (2, 0));
    // A line added below; then the current line deleted: the line taking its place, fresh;
    // with none below, the pointer wraps to the top.
    edit(&mut g, vec![c.clone(), b.clone(), a.clone(), c.clone()], vec![Some(0), Some(1), Some(2), None]);
    assert_eq!(at(&g), (2, 0));
    edit(&mut g, vec![c.clone(), b.clone(), c.clone()], vec![Some(0), Some(1), Some(3)]);
    assert_eq!(at(&g), (2, 0), "the line below moved up into its place");
    edit(&mut g, vec![c.clone(), b.clone()], vec![Some(0), Some(1)]);
    assert_eq!(at(&g), (0, 0), "nothing below: wraps to the top");
    // An instruction changed in place: the pointer stays, no runs done.
    r.advance(&mut g, 2);
    assert_eq!(at(&g), (1, 1));
    edit(&mut g, vec![c.clone(), Entry::command("cloud_compute", 3)], vec![Some(0), Some(1)]);
    assert_eq!(at(&g), (1, 0));
    // Origins must match the lines, each old line at most once.
    assert!(r.apply(&mut g, &Action::EditProgram { program: 0, entries: vec![a.clone()], from: vec![] }).is_err());
    assert!(r
        .apply(
            &mut g,
            &Action::EditProgram { program: 0, entries: vec![a.clone(), a.clone()], from: vec![Some(0), Some(0)] }
        )
        .is_err());
    assert!(r
        .apply(&mut g, &Action::EditProgram { program: 0, entries: vec![a.clone()], from: vec![Some(5)] })
        .is_err());
    // set_program still restarts it.
    put(&r, &mut g, three).unwrap();
    assert_eq!(at(&g), (0, 0));
}

#[test]
fn a_program_of_only_false_ifs_idles_after_one_loop() {
    let r = rules();
    let mut g = logic_open(&r);
    let never = one(amount("credits", Cmp::Lt, "0"));
    put(&r, &mut g, vec![when(never.clone()), Entry::command("idle", 1).indent()]).unwrap();
    let before = g.run.resources.clone();
    r.advance(&mut g, 3);
    assert_eq!(outcomes(&g), [Some(O::False), Some(O::Jumped)]);
    assert_eq!(g.amount("credits"), before["credits"]);
}

#[test]
fn a_done_line_costs_its_step_and_a_guarded_one_is_jumped() {
    let r = rules();
    let mut g = logic_open(&r);
    assert_eq!(g.run.programs[0].processors, 1, "one run a day");
    assert_eq!(g.owned("solar_panel"), 1);
    // `build up to 1` with one owned: done, the day's step, Idle not reached.
    put(&r, &mut g, vec![build("solar_panel", Some(1)), Entry::command("idle", 1)]).unwrap();
    let credits = g.amount("credits");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g), [Some(O::Done), None]);
    assert_eq!(g.amount("credits"), credits, "a done line pays nothing");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g), [None, Some(O::Ran)], "the next step is the next line");
    // Guarded: the false `if` takes the step and jumps its body; Idle runs the next day.
    let never = one(amount("credits", Cmp::Lt, "0"));
    put(&r, &mut g, vec![when(never), build("solar_panel", Some(1)).indent(), Entry::command("idle", 1)]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g), [Some(O::False), Some(O::Jumped), None]);
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g), [None, None, Some(O::Ran)]);
}

#[test]
fn a_build_line_over_a_storage_cap_shows_the_cap_and_one_short_of_credits_none() {
    // (340, 345) The row's "cap N" note is the engine's: `ShortView.cap`, set only when the
    // need is over the resource's cap, so waiting never meets it.
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, vec![build("solar_panel", None)]).unwrap();
    r.advance(&mut g, 1);
    let v = r.view(&g);
    let why = v.programs[0].shorts[0].as_ref().unwrap();
    assert_eq!((why.resource.as_str(), why.cap), ("credits", None), "credits have no cap");
    // The second Data Center's titanium is past the base cap (267).
    own(&mut g, "data_center", 1);
    set(&mut g, "credits", "10000");
    set(&mut g, "circuits", "100");
    set(&mut g, "titanium", "100");
    put(&r, &mut g, vec![build("data_center", None)]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(g.owned("data_center"), 1, "refused: past the cap");
    let why = r.view(&g).programs[0].shorts[0].clone().unwrap();
    let cap = crate::modules::economy::cap(&r, &g, &why.resource).unwrap();
    assert!(why.need > cap);
    assert_eq!(why.cap, Some(cap));
}

#[test]
fn build_fails_and_advances_when_it_cannot_pay_or_has_no_land() {
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, vec![build("solar_panel", None), Entry::command("idle", 1)]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Failed));
    assert_eq!(g.run.programs[0].entry, 1, "a failed build costs its step and advances");
    assert_eq!(g.run.today.shorts["program:0:0"].resource, "credits");
    r.advance(&mut g, 1);
    set(&mut g, "credits", "500");
    set(&mut g, "titanium", "20");
    set(&mut g, "land", "0");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Failed));
    assert_eq!(g.run.today.shorts["program:0:0"].resource, "land");
    assert_eq!(g.owned("solar_panel"), 1);
    // Buy Land as an instruction, then the build goes through.
    put(&r, &mut g, vec![Entry::new(Op::BuyLand { up_to: None }), build("solar_panel", None)]).unwrap();
    r.advance(&mut g, 2);
    assert_eq!(g.run.land_bought, 1);
    assert_eq!(g.owned("solar_panel"), 2);
    assert_eq!(g.run.stats.buildings_built, 1);
}

#[test]
fn readings_read_the_state() {
    let r = rules();
    let mut g = logic_open(&r);
    let read = |g: &GameState, what: Reading| programs::reading(&r, g, &what);
    set(&mut g, "energy", "25");
    set(&mut g, "land", "3");
    assert_eq!(read(&g, Reading::Percent { resource: "energy".into() }), Some(f("25")));
    assert_eq!(read(&g, Reading::Percent { resource: "credits".into() }), None, "no cap, nothing to read");
    assert_eq!(read(&g, Reading::Amount { resource: "credits".into() }), Some(g.amount("credits")));
    assert_eq!(read(&g, Reading::FreeLand), Some(f("3")));
    assert_eq!(read(&g, Reading::FreeProcessors), Some(Fx::ZERO), "the one processor is on Program 1");
    assert_eq!(read(&g, Reading::IdlePads), Some(Fx::ZERO));
    // The view offers one reading per thing the player can see, by display name.
    let v = r.view(&g);
    let labels: Vec<&str> = v.readings.iter().map(|x| x.label.as_str()).collect();
    for want in ["Energy", "Regolith", "Titanium", "Boredom", "Credits", "Free processors", "Free land"] {
        assert!(labels.contains(&want), "{want} in {labels:?}");
    }
    assert!(!labels.iter().any(|l| l.starts_with("Helium-3") || *l == "Idle pads" || *l == "Land"), "{labels:?}");
    // A per-thing gauge's things are one entry (295): count the entries the editor lists.
    let mut entries: Vec<&str> = Vec::new();
    for x in &v.readings {
        let e = x.group.unwrap_or(x.label.as_str());
        if !entries.contains(&e) {
            entries.push(e);
        }
    }
    assert!(entries.len() <= 13, "{entries:?}");
}

/// Matt, Dec 8 (295): with Conditional Logic just bought (Cheats off), the editor offers Run
/// day, one daily-rate entry and one buildings-owned entry, each a dropdown of only what the
/// player has met, and (452) neither the run number nor the timeline.
#[test]
fn conditional_logic_opens_the_basic_gauges_grouped() {
    let r = rules();
    let mut g = logic_open(&r);
    let v = r.view(&g);
    let groups: Vec<Option<&str>> = v.readings.iter().map(|x| x.group).collect();
    assert!(v.readings.iter().any(|x| x.reading == Reading::RunDay && x.group.is_none()));
    let rates: Vec<&str> =
        v.readings.iter().filter(|x| x.group == Some("Daily rate")).map(|x| x.label.as_str()).collect();
    assert!(rates.contains(&"Energy per day") && !rates.iter().any(|l| l.starts_with("Helium-3")), "{rates:?}");
    let owned = |g: &GameState| -> Vec<String> {
        r.view(g)
            .readings
            .iter()
            .filter(|x| x.group == Some("Buildings owned"))
            .map(|x| (*x.item).clone().unwrap())
            .collect()
    };
    assert_eq!(owned(&g), ["Data Center", "Solar Panel"], "only buildings owned this career");
    assert!(!groups.contains(&Some("Ideology rank")) && !groups.contains(&Some("Demand")));
    for x in &v.readings {
        assert!(!x.reading.meta(), "{} is Metaprogramming's", *x.label);
    }
    // A building owned once this career stays on offer after it is sold.
    g.career.owned_buildings.insert("excavator".into());
    assert!(owned(&g).contains(&"Excavator".to_string()), "{:?}", owned(&g));
    // The instructions panel (334): one `if` entry, every reading among its choices, a
    // per-thing gauge's things named with their kind.
    let panel = crate::program_text::instructions(&r, &g, "", 0);
    let flow = panel.iter().find(|x| x.name == "Control flow").unwrap();
    let ifs = flow.items.iter().find(|i| i.label == "if <reading> <comparison> N:").unwrap();
    assert_eq!(flow.items.iter().filter(|i| i.text.starts_with("if ")).count(), 1, "{flow:?}");
    let rate = ifs.choices.iter().find(|o| o.text == "if energy per day > 0:").unwrap();
    assert!(rate.name.starts_with("Daily rate: "), "{rate:?}");
    assert!(ifs.choices.iter().any(|i| i.text == "if run day > 0:"));
    assert!(!ifs.choices.iter().any(|i| i.text.contains("since") || i.text.contains("year")));
    // Before Conditional Logic: none of them.
    let mut g = r.new_game(1);
    g.career.flags.insert(programs::LOGIC_FLAG.into());
    assert!(!r.view(&g).readings.iter().any(|x| x.group.is_some() || x.reading == Reading::RunDay));
}

#[test]
fn the_days_rate_reads_demand_all_through_a_brownout() {
    // Production less demand (docs/rules/programs.md): unmet upkeep counts, so
    // Energy's rate (the Resources panel's per-day number) stays negative
    // after the store has drained.
    let r = rules();
    let mut g = logic_open(&r);
    own(&mut g, "data_center", 6);
    let rate = |g: &GameState| g.run.day_net.get("energy").copied().unwrap_or(Fx::ZERO);
    r.advance(&mut g, 1);
    assert_eq!(rate(&g), f("-17"), "one panel's 7 against six Data Centers' 24");
    let mut brownout_days = 0;
    for _ in 0..60 {
        r.advance(&mut g, 1);
        assert_eq!(rate(&g), f("-17"), "the demand stays, met or not (day {})", g.run.day);
        if g.amount("energy") < f("0.01") {
            brownout_days += 1;
        }
    }
    assert!(brownout_days > 30, "a steady brownout: {brownout_days} days at 0");
    // The panel shows the same quantity for the next day, with the stock's change beside it.
    let e = r.view(&g).resources.into_iter().find(|x| x.id == "energy").unwrap();
    assert_eq!(e.per_day, f("-17"));
    assert!(e.unmet > f("16.99") && e.change_per_day < f("0.01") && e.change_per_day > f("-0.01"), "{e:?}");
}

#[test]
fn unmet_demand_counts_only_on_the_input_that_ran_short() {
    // A Smelter starved of energy wanted its regolith too, but regolith was on
    // hand: its rate reads what was used, not a shortage.
    let r = rules();
    let mut g = logic_open(&r);
    own(&mut g, "smelter", 4);
    set(&mut g, "energy", "0");
    set(&mut g, "regolith", "40");
    r.advance(&mut g, 1);
    let read = |res: &str| g.run.day_net.get(res).copied().unwrap_or(Fx::ZERO);
    assert_eq!(read("regolith"), g.amount("regolith") - f("40"), "regolith: actual use");
    assert!(!g.run.today.unmet.contains_key("regolith"));
    assert!(read("energy") < Fx::ZERO && g.run.today.unmet["energy"] > Fx::ZERO);
}

#[test]
fn a_failed_command_and_a_short_project_count_as_demand() {
    let r = rules();
    let mut g = logic_open(&r);
    // Cloud Compute wants 2 energy a run; with none on hand it fails, still wanting it.
    g.run.buildings.insert("solar_panel".into(), Holding::default());
    economy::refresh(&mut g);
    set(&mut g, "energy", "0");
    put(&r, &mut g, vec![Entry::command("cloud_compute", 1)]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Failed));
    assert_eq!(g.run.today.unmet["energy"], f("6"), "Cloud Compute's 2 and the Data Center's 4");
}

/// (493) A verb's line has its text in the breakdown's list of who went short.
#[test]
fn a_research_line_short_of_science_is_named() {
    let r = rules();
    let mut g = logic_open(&r);
    set(&mut g, "science", "5");
    let read = crate::program_text::parse(&r, &g, "research basic blueprints").entries;
    put(&r, &mut g, read).unwrap();
    r.advance(&mut g, 1);
    let v = r.view(&g);
    let science = v.breakdown.iter().find(|b| b.resource == "science").expect("a short line");
    assert_eq!(science.shorts[0].label, "Program A, line 1: Research basic blueprints");
}

#[test]
fn a_loadout_saved_in_one_run_loads_and_runs_in_the_next() {
    let r = rules();
    let mut g = logic_open(&r);
    let lines = vec![when(one(amount("credits", Cmp::Gt, "-1"))), Entry::command("idle", 1).indent()];
    put(&r, &mut g, lines.clone()).unwrap();
    let save = |g: &mut GameState, slot: Option<u32>, name: &str| {
        r.apply(g, &Action::SaveLoadout { program: 0, slot, name: name.into() })
    };
    save(&mut g, None, "  Opening  ").unwrap();
    assert_eq!(g.career.library[0].name, "Opening", "trimmed");
    crate::modules::career::retire(&r, &mut g, false);
    assert_eq!(g.run.programs[0].entries, lines, "549: the tab stays");
    assert_eq!(r.view(&g).library.len(), 1, "the library is career state");
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: Vec::new() }).unwrap();
    r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 0 }).unwrap();
    assert_eq!(g.run.programs[0].entries, lines);
    r.advance(&mut g, 2);
    assert_eq!(outcomes(&g), vec![None, Some(O::Ran)], "day 1 the `if`, day 2 its body");
    // Overwrite, rename, delete; the refusals change nothing.
    put(&r, &mut g, vec![Entry::command("idle", 3)]).unwrap();
    save(&mut g, Some(0), "Idle").unwrap();
    assert_eq!(g.career.library[0].entries, vec![Entry::command("idle", 3)]);
    r.apply(&mut g, &Action::RenameLoadout { loadout: 0, name: "Idler".into() }).unwrap();
    assert_eq!(g.career.library[0].name, "Idler");
    let before = g.clone();
    assert!(save(&mut g, None, "   ").is_err(), "a name is needed");
    assert!(save(&mut g, None, &"x".repeat(r.p.programs.loadout_name_max + 1)).is_err());
    assert!(save(&mut g, Some(5), "nope").is_err(), "no slot 6");
    assert!(r.apply(&mut g, &Action::SaveLoadout { program: 1, slot: None, name: "empty".into() }).is_err());
    assert!(r.apply(&mut g, &Action::LoadLoadout { loadout: 3, program: 0 }).is_err());
    assert!(r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 99 }).is_err());
    assert_eq!(g, before);
    // 360: no cap; a 13th program saves.
    for k in 0..12 {
        save(&mut g, None, &format!("more {k}")).unwrap();
    }
    assert_eq!(g.career.library.len(), 13, "a 13th program saves");
    r.apply(&mut g, &Action::DeleteLoadout { loadout: 0 }).unwrap();
    assert_eq!(g.career.library.len(), 12);
    assert_eq!(g.career.library[0].name, "more 0", "later slots move up");
}

/// (389) A new save under a name the library holds replaces the first program of that name
/// in place; no duplicate. Duplicates already held stay.
#[test]
fn saving_a_program_under_a_held_name_replaces_it_in_place() {
    let r = rules();
    let mut g = logic_open(&r);
    let save =
        |g: &mut GameState, name: &str| r.apply(g, &Action::SaveLoadout { program: 0, slot: None, name: name.into() });
    for (n, name) in [(1, "Before"), (2, "Dreaming"), (3, "After")] {
        put(&r, &mut g, vec![Entry::command("idle", n)]).unwrap();
        save(&mut g, name).unwrap();
    }
    put(&r, &mut g, vec![Entry::command("idle", 9)]).unwrap();
    save(&mut g, " Dreaming ").unwrap();
    let names: Vec<_> = g.career.library.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["Before", "Dreaming", "After"], "one Dreaming, in its place");
    assert_eq!(g.career.library[1].entries, vec![Entry::command("idle", 9)], "holding the second save");
    // Duplicates from before (an import) stay; a save replaces the first listed.
    let mut dup = g.career.library.clone();
    dup.push(dup[1].clone());
    r.apply(&mut g, &Action::ImportLibrary { library: dup }).unwrap();
    put(&r, &mut g, vec![Entry::command("idle", 7)]).unwrap();
    save(&mut g, "Dreaming").unwrap();
    assert_eq!(g.career.library.len(), 4);
    assert_eq!(g.career.library[1].entries, vec![Entry::command("idle", 7)]);
    assert_eq!(g.career.library[3].entries, vec![Entry::command("idle", 9)], "the later duplicate untouched");
}

/// (402) A tab's source: set by Save-as, Save over a slot and Load; another tab saving over
/// it leaves a clean tab clean (395); deleting it clears it, a later slot's moves up; an
/// import keeps it by name.
#[test]
fn a_tab_remembers_the_library_program_it_came_from() {
    let r = rules();
    let mut g = logic_open(&r);
    let save = |g: &mut GameState, program: u32, slot: Option<u32>, name: &str| {
        r.apply(g, &Action::SaveLoadout { program, slot, name: name.into() })
    };
    assert_eq!(g.run.programs[0].source, None);
    put(&r, &mut g, vec![Entry::command("idle", 1)]).unwrap();
    save(&mut g, 0, None, "One").unwrap();
    save(&mut g, 0, None, "Two").unwrap();
    assert_eq!(g.run.programs[0].source, Some(1), "Save-as: the new slot");
    save(&mut g, 0, Some(0), "One").unwrap();
    assert_eq!(g.run.programs[0].source, Some(0), "Save over a slot");
    r.apply(&mut g, &Action::LoadLoadout { loadout: 1, program: 1 }).unwrap();
    assert_eq!(g.run.programs[1].source, Some(1), "Load");
    assert!(!r.view(&g).programs[1].unsaved);
    // Another tab saving over tab 1's source: tab 1 stays clean.
    put(&r, &mut g, vec![Entry::command("idle", 4)]).unwrap();
    save(&mut g, 0, Some(1), "Two").unwrap();
    assert!(!r.view(&g).programs[1].unsaved, "395: not marked");
    assert_eq!(g.run.programs[0].source, Some(1), "the slot it saved over");
    // Edited and edited back.
    let set1 =
        |g: &mut GameState, entries: Vec<Entry>| r.apply(g, &Action::SetProgram { program: 1, entries }).unwrap();
    let kept = g.run.programs[1].entries.clone();
    set1(&mut g, vec![Entry::command("idle", 8)]);
    assert!(r.view(&g).programs[1].unsaved, "edited");
    set1(&mut g, kept);
    assert!(!r.view(&g).programs[1].unsaved, "an edit undone");
    save(&mut g, 0, Some(0), "One").unwrap();
    // Deleting slot 0: tab 0's source goes, tab 1's moves up.
    r.apply(&mut g, &Action::DeleteLoadout { loadout: 0 }).unwrap();
    assert_eq!((g.run.programs[0].source, g.run.programs[1].source), (None, Some(0)));
    // An import keeps it by name.
    let mut lib = g.career.library.clone();
    lib.insert(0, crate::state::Loadout { name: "First".into(), ..lib[0].clone() });
    r.apply(&mut g, &Action::ImportLibrary { library: lib }).unwrap();
    assert_eq!(g.run.programs[1].source, Some(1), "Two, now second");
    r.apply(&mut g, &Action::ImportLibrary { library: vec![] }).unwrap();
    assert_eq!(g.run.programs[1].source, None);
}

/// (443) A tab whose last lines go is a cleared one: no source, no inline mark, nothing
/// unsaved, by either edit action; a `load` line loads into it. `UndoClear` brings the lines
/// back standing as they stood, its source following the Library meanwhile; lines written
/// anew have none.
#[test]
fn an_emptied_tab_is_cleared_and_undoable() {
    let r = rules();
    let mut g = logic_open(&r);
    let idle = |n| vec![Entry::command("idle", n)];
    let set = |g: &mut GameState, entries: Vec<Entry>| r.apply(g, &Action::SetProgram { program: 1, entries }).unwrap();
    let undo = |g: &mut GameState, at: Option<u32>| r.apply(g, &Action::UndoClear { program: 1, at });
    let shown = |g: &GameState| {
        let v = r.view(g);
        let p = &v.programs[1];
        (p.source, p.unsaved, p.inline, p.undo_clear.is_some())
    };
    let plain = (None, false, false, true);
    assert!(undo(&mut g, None).is_err(), "nothing cleared yet");
    for (n, name) in [(1, "One"), (2, "Two")] {
        put(&r, &mut g, idle(n)).unwrap();
        r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: name.into() }).unwrap();
    }
    r.apply(&mut g, &Action::LoadLoadout { loadout: 1, program: 1 }).unwrap();
    // Clean, by `set_program`.
    set(&mut g, vec![]);
    assert_eq!(shown(&g), plain);
    assert_eq!(g.career.library[1].entries, idle(2), "the saved program is untouched");
    undo(&mut g, None).unwrap();
    assert_eq!((g.run.programs[1].entries.clone(), shown(&g)), (idle(2), (Some(1), false, false, false)));
    assert!(undo(&mut g, None).is_err(), "it holds lines");
    // Edited, by `edit_program`; the Library's first slot goes while it is cleared, and the
    // game is saved and loaded.
    set(&mut g, idle(3));
    r.apply(&mut g, &Action::EditProgram { program: 1, entries: vec![], from: vec![] }).unwrap();
    assert_eq!(shown(&g), plain);
    r.apply(&mut g, &Action::DeleteLoadout { loadout: 0 }).unwrap();
    let mut g: GameState = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    // Written anew: no source. Emptied again, the named clear comes back past the later one.
    set(&mut g, idle(9));
    assert_eq!(shown(&g), (None, true, false, false));
    set(&mut g, vec![]);
    assert!(undo(&mut g, Some(2)).is_err(), "no such clear");
    let mut latest = g.clone();
    undo(&mut latest, None).unwrap();
    assert_eq!(latest.run.programs[1].entries, idle(9), "none named: the latest");
    undo(&mut g, Some(0)).unwrap();
    assert_eq!((g.run.programs[1].entries.clone(), shown(&g)), (idle(3), (Some(0), true, false, false)));
    set(&mut g, idle(2));
    assert!(!r.view(&g).programs[1].unsaved, "back to the lines as loaded");
    // A `load` line's inline lines go in at once, and drop the clears; their mark comes back
    // too.
    super::open_meta(&mut g);
    set(&mut g, vec![]);
    let code = super::support::act(crate::state::Verb::LoadInline, Some("idle"), Some(1), None);
    put(&r, &mut g, vec![code]).unwrap();
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 1 }).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(shown(&g), (None, false, true, false));
    assert!(g.run.programs[1].cleared.is_empty());
    set(&mut g, vec![]);
    assert_eq!(shown(&g), plain);
    undo(&mut g, None).unwrap();
    assert_eq!(shown(&g), (None, false, true, false));
    // An empty tab that still names a source (an empty program loaded) reads cleared.
    set(&mut g, vec![]);
    g.run.programs[1].source = Some(0);
    assert_eq!(shown(&g), plain);
    set(&mut g, idle(5));
    assert_eq!(g.run.programs[1].source, None);
    let undone = crate::modules::achievements::hand_act(&g, &Action::UndoClear { program: 1, at: None });
    assert_eq!(undone, Some(crate::state::HandAct::Program));
}

#[test]
fn an_imported_library_replaces_the_whole_library_and_survives_a_json_round_trip() {
    // 344: the web client's copy of the library (browser storage) goes back in whole.
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, vec![Entry::command("idle", 2)]).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Kept".into() }).unwrap();
    let copy: Vec<crate::state::Loadout> =
        serde_json::from_str(&serde_json::to_string(&r.view(&g).library).unwrap()).unwrap();
    let mut fresh = logic_open(&r);
    assert!(fresh.career.library.is_empty());
    r.apply(&mut fresh, &Action::ImportLibrary { library: copy.clone() }).unwrap();
    assert_eq!(fresh.career.library, g.career.library, "the same library in a new game");
    r.apply(&mut fresh, &Action::LoadLoadout { loadout: 0, program: 0 }).unwrap();
    assert_eq!(fresh.run.programs[0].entries, vec![Entry::command("idle", 2)]);
    // A refusal changes nothing: a blank name.
    let before = fresh.clone();
    let blank = vec![crate::state::Loadout { name: "  ".into(), ..copy[0].clone() }];
    assert!(r.apply(&mut fresh, &Action::ImportLibrary { library: blank }).is_err());
    assert_eq!(fresh, before);
    // The startup mark stays while its slot is held, and goes with it.
    fresh.career.startup = Some(0);
    r.apply(&mut fresh, &Action::ImportLibrary { library: copy }).unwrap();
    assert_eq!(fresh.career.startup, Some(0));
    r.apply(&mut fresh, &Action::ImportLibrary { library: vec![] }).unwrap();
    assert_eq!(fresh.career.startup, None);
}

#[test]
fn a_loaded_line_this_career_has_not_unlocked_is_skipped_free() {
    let r = rules();
    let mut g = r.new_game(1);
    g.career.flags.insert(programs::LOGIC_FLAG.into());
    // `if` not open (a loadout from elsewhere, say): a saved line holds one.
    let any = one(amount("credits", Cmp::Gt, "-1"));
    let later = vec![when(any.clone()), Entry::command("idle", 1).indent(), Entry::command("dream", 1)];
    g.career.library.push(crate::state::Loadout::new("Later", later));
    // set_program takes it too (063): kept, locked this run.
    put(&r, &mut g, vec![when(any.clone())]).unwrap();
    assert!(r.view(&g).programs[0].locked[0].as_deref().is_some_and(|w| w.contains("Conditional Logic")));
    r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 0 }).unwrap();
    let credits = g.amount("credits");
    r.advance(&mut g, 1);
    // `if` not open: skipped free with its body; Dream not researched: skipped free.
    assert_eq!(outcomes(&g), vec![None, Some(O::Jumped), None]);
    assert!(g.amount("credits") >= credits, "nothing ran");
    // The loaded program stays editable, new locked lines and all.
    let mut lines = g.run.programs[0].entries.clone();
    lines.push(Entry::command("idle", 2));
    lines.push(when(one(amount("credits", Cmp::Lt, "5"))));
    put(&r, &mut g, lines).unwrap();
}

#[test]
fn a_project_funded_past_the_stock_counts_its_rate_as_demand() {
    let r = rules();
    let mut g = logic_open(&r);
    let p = crate::content::content()
        .projects
        .iter()
        .find(|p| {
            p.costs.contains_key("credits") && matches!(p.unlock, crate::content::Condition::ProjectEnabled { .. })
        })
        .expect("an event-unlocked project costs credits");
    g.run.enabled_projects.insert(p.id.clone());
    set(&mut g, "credits", "0");
    g.run.project_rates.insert(p.id.clone(), [("credits".to_string(), f("3"))].into());
    crate::modules::projects::drain(&r, &mut g);
    assert_eq!(g.run.today.unmet["credits"], f("3"), "it wanted 3 and got none");
}

#[test]
fn set_program_refuses_what_the_language_does_not_allow() {
    let r = rules();
    let mut locked = r.new_game(1);
    let cond = one(amount("credits", Cmp::Gt, "1"));
    // Before the unlock a line is taken on its form (063), locked this run.
    put(&r, &mut locked, vec![when(cond.clone())]).unwrap();
    assert_eq!(r.view(&locked).programs[0].locked[0].as_deref(), Some(programs::IF_LOCKED));
    assert!(put(&r, &mut locked, vec![Entry::command("idle", 1)]).is_ok());

    let mut g = logic_open(&r);
    let bad = [
        vec![Entry::command("idle", 1).indent()],
        vec![when(cond.clone()), Entry::command("idle", 1).indent().indent()],
        vec![when(cond.clone()), Entry::command("idle", 1), Entry::command("idle", 1).indent()],
        vec![build("nope", None)],
        vec![build("solar_panel", Some(0))],
        vec![when(one(amount("nope", Cmp::Gt, "1")))],
        // An uncapped stock has no percent; land and processors read their
        // free counts.
        vec![when(one(amount("land", Cmp::Gt, "1")))],
        vec![when(one(amount("processors", Cmp::Gt, "1")))],
        vec![when(one(clause(Reading::Percent { resource: "credits".into() }, Cmp::Gt, "1")))],
    ];
    for entries in bad {
        assert!(put(&r, &mut g, entries.clone()).is_err(), "{entries:?}");
    }
    let boredom = one(clause(Reading::Percent { resource: "boredom".into() }, Cmp::Gt, "1"));
    put(&r, &mut g, vec![when(cond), Entry::new(Op::BuyLand { up_to: None }).indent(), when(boredom)]).unwrap();
    // The unit toggle: a capped stock, boredom too, may read its amount.
    put(&r, &mut g, vec![when(one(amount("energy", Cmp::Gt, "1"))), when(one(amount("boredom", Cmp::Gt, "1")))])
        .unwrap();
}

#[test]
fn a_capped_amount_reads_what_the_days_clamp_leaves() {
    let r = rules();
    let mut g = logic_open(&r);
    let read = |g: &GameState, res: &str| programs::reading(&r, g, &Reading::Amount { resource: res.into() });
    set(&mut g, "energy", "25");
    assert_eq!(read(&g, "energy"), Some(f("25")));
    let cap = economy::cap(&r, &g, "energy").unwrap();
    set(&mut g, "energy", "100000");
    assert_eq!(read(&g, "energy"), Some(cap), "energy's hard cap, as the day's clamp leaves it");
    // Titanium over its cap is kept (267); today's production past the cap reads as the
    // clamp will leave it: the cap.
    let ti = economy::cap(&r, &g, "titanium").unwrap();
    set(&mut g, "titanium", "500");
    assert_eq!(read(&g, "titanium"), Some(f("500")));
    g.run.today.produced.insert("titanium".into(), f("500"));
    assert_eq!(read(&g, "titanium"), Some(ti));
    g.run.today.produced.clear();
    // A clause on it: "Energy < 30" against "Energy < 30%".
    set(&mut g, "energy", "40");
    assert!(programs::clause_holds(&r, &g, &amount("energy", Cmp::Gt, "30")));
    // The four comparisons, at the edge: `>=` and `<=` hold on equal, `>` and `<` don't.
    for (cmp, holds) in [(Cmp::Gt, false), (Cmp::Lt, false), (Cmp::Ge, true), (Cmp::Le, true)] {
        assert_eq!(programs::clause_holds(&r, &g, &amount("energy", cmp, "40")), holds, "{cmp:?}");
    }
    assert_eq!(
        programs::reading(&r, &g, &Reading::Percent { resource: "energy".into() }),
        Some(f("40") / cap * f("100"))
    );
}

/// (452) Every reading but the run and timeline numbers opens with Conditional Logic, each
/// still offered only once the player has met it.
#[test]
fn every_reading_but_the_run_and_timeline_numbers_opens_with_conditional_logic() {
    let r = rules();
    let mut g = r.new_game(1);
    g.run.waves.landed = 1;
    set(&mut g, "he3", "1");
    let offered = |g: &GameState| r.view(g).readings.iter().map(|x| (*x.label).clone()).collect::<Vec<_>>();
    let has = |g: &GameState, want: &str| offered(g).iter().any(|l| l == want);
    let rate = one(clause(Reading::PerDay { resource: "energy".into() }, Cmp::Lt, "0"));
    let crowd = one(clause(Reading::Speculators { good: "he3".into() }, Cmp::Gt, "5"));
    let run = one(clause(Reading::RunNumber, Cmp::Gt, "0"));
    let lines = vec![when(rate), when(crowd), when(run)];
    put(&r, &mut g, lines).unwrap();
    assert!(!has(&g, "Energy per day") && !has(&g, "Helium-3 speculators") && !has(&g, "Run number"));
    let why = Some(programs::IF_LOCKED.to_string());
    assert_eq!(r.view(&g).programs[0].locked, [why.clone(), why.clone(), why]);
    open_if(&mut g);
    assert!(has(&g, "Energy per day") && has(&g, "Helium-3 speculators") && !has(&g, "Run number"));
    assert_eq!(r.view(&g).programs[0].locked, [None, None, Some(programs::META_LOCKED.to_string())]);
    super::open_meta(&mut g);
    assert!(!has(&g, "Run number") && !has(&g, "Timeline"), "Act 1 is one run (563)");
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    assert!(has(&g, "Run number") && !has(&g, "Timeline"), "no timeline before the calendar");
    assert_eq!(r.view(&g).programs[0].locked, [None, None, None]);
    // Before this run's first wave, the markets' speculators aren't offered.
    g.run.waves.landed = 0;
    assert!(!has(&g, "Helium-3 speculators"));
}

#[test]
fn the_unlock_is_a_career_first_kept_across_retirement() {
    let r = rules();
    let mut g = r.new_game(1);
    r.advance(&mut g, 3);
    assert!(!programs::logic_unlocked(&g), "one processor");
    assert!(!r.view(&g).program_logic);
    own(&mut g, "data_center", 2);
    r.advance(&mut g, 1);
    assert!(programs::logic_unlocked(&g));
    crate::modules::career::retire(&r, &mut g, false);
    assert_eq!(g.owned("data_center"), 1);
    assert!(r.view(&g).program_logic, "kept in run 2");
}

#[test]
fn if_opens_on_its_own_flag() {
    let r = rules();
    let mut g = r.new_game(1);
    g.career.flags.insert(programs::LOGIC_FLAG.into());
    let cond = one(amount("credits", Cmp::Gt, "-1"));
    let iff = vec![when(cond), Entry::command("idle", 1).indent()];
    put(&r, &mut g, iff.clone()).unwrap();
    assert!(r.view(&g).programs[0].locked[0].is_some(), "if needs the Conditional Logic flag");
    assert!(put(&r, &mut g, vec![build("solar_panel", Some(9))]).is_ok(), "build needs only program logic");
    open_if(&mut g);
    assert!(put(&r, &mut g, iff).is_ok());
}

#[test]
fn a_line_is_json_with_an_op_tag() {
    let line = build("solar_panel", Some(4)).indent();
    let json = serde_json::to_string(&line).unwrap();
    assert_eq!(json, r#"{"op":"build","building":"solar_panel","up_to":4,"depth":1}"#);
    assert_eq!(serde_json::from_str::<Entry>(&json).unwrap(), line);
    // 311: a line two blocks deep.
    let deep = Entry::new(Op::BuyLand { up_to: None }).indent().indent();
    assert_eq!(serde_json::to_string(&deep).unwrap(), r#"{"op":"buy_land","depth":2}"#);
    assert_eq!(serde_json::from_str::<Entry>(r#"{"op":"buy_land","depth":2}"#).unwrap(), deep);
    let cmd: Entry = serde_json::from_str(r#"{"op":"command","command":"idle","count":2}"#).unwrap();
    assert_eq!(cmd, Entry::command("idle", 2));
    assert!(serde_json::from_str::<Entry>(r#"{"command":"idle","count":2}"#).is_err(), "the op tag is required");
    // A misspelt key is refused, not dropped (an unlimited build, a top-level line).
    for bad in [
        r#"{"op":"build","building":"solar_panel","upto":3}"#,
        r#"{"op":"buy_land","indent":true}"#,
        r#"{"op":"command","command":"idle","count":1,"up_to":2}"#,
    ] {
        assert!(serde_json::from_str::<Entry>(bad).is_err(), "{bad}");
    }
    assert_eq!(
        serde_json::from_str::<Entry>(r#"{"op":"build","building":"solar_panel"}"#).unwrap(),
        build("solar_panel", None)
    );
    let a: Action = serde_json::from_str(
        r#"{"type":"set_program","program":0,"entries":[{"op":"if","when":{"first":{"reading":{"kind":"amount","resource":"credits"},"cmp":"gt","value":"5"},"rest":null}},{"op":"buy_land","depth":1}]}"#,
    )
    .unwrap();
    let Action::SetProgram { entries, .. } = a else { panic!() };
    assert_eq!(entries[1], Entry::new(Op::BuyLand { up_to: None }).indent());
    // Gone: `wait until`, a reading on the right side, comparators but the five.
    let clause = |rest: &str| {
        format!(
            r#"{{"op":"if","when":{{"first":{{"reading":{{"kind":"amount","resource":"credits"}},{rest}}},"rest":null}}}}"#
        )
    };
    assert!(serde_json::from_str::<Entry>(&clause(r#""cmp":"gt","value":"5""#)).is_ok());
    for bad in [
        clause(r#""cmp":"ne","value":"5""#),
        clause(r#""cmp":"above","value":"5""#),
        clause(r#""cmp":"gt","value":"5","against":{"kind":"land_price"}"#),
        r#"{"op":"wait_until","when":{"first":{"reading":{"kind":"free_land"},"cmp":"lt","value":"1"},"rest":null}}"#
            .to_string(),
    ] {
        assert!(serde_json::from_str::<Entry>(&bad).is_err(), "{bad}");
    }
}

/// 290's readings: each offered only for what is unlocked,
/// each reading its number, and in text form both ways.
#[test]
fn telemetry_reads_the_new_gauges() {
    use crate::program_text::{op_text, parse_op};
    let r = rules();
    let mut g = logic_open(&r);
    let read = |g: &GameState, what: Reading| programs::reading(&r, g, &what);
    let labels = r.view(&g).readings.iter().map(|x| (*x.label).clone()).collect::<Vec<_>>();
    assert!(labels.iter().any(|l| l == "Solar Panel owned") && labels.iter().any(|l| l == "Run day"));
    assert!(!labels.iter().any(|l| l == "Year" || l.ends_with("speculators")), "Act 1: no calendar; no wave yet");
    assert_eq!(
        read(&g, Reading::Owned { building: "solar_panel".into() }),
        Some(Fx::from_int(g.owned("solar_panel").into()))
    );
    assert_eq!(read(&g, Reading::RunDay), Some(Fx::from_int(g.run.day as i64)));
    assert_eq!(read(&g, Reading::Year), None, "no calendar before Act 2");
    assert_eq!(read(&g, Reading::YearsToArrival), None);
    assert_eq!(read(&g, Reading::Demand { good: "he3".into() }), None, "only while Market Awareness shows it");
    assert_eq!(read(&g, Reading::IdeologyRank { axis: "humanist".into() }), None, "431: with its panel");
    g.run.enabled_panels.insert(crate::modules::ideology::PANEL.into());
    assert_eq!(read(&g, Reading::IdeologyRank { axis: "humanist".into() }), Some(Fx::ZERO));
    for line in [
        "if energy per day < 0",
        "if solar panel owned >= 3",
        "if run day > 10",
        "if years to the arrival < 5",
        "if alert level > 50%",
        "if humanist rank >= 2",
        "if helium-3 demand > 50%",
        "if helium-3 speculators > 1",
        "if wave target helium-3 = 1",
        "if speculators countdown < 5",
        "research cheapest",
    ] {
        let op = parse_op(line).unwrap_or_else(|e| panic!("{line}: {e}"));
        assert_eq!(op_text(&op), coloned(line), "reads back as written");
    }
    // Demand is a percent, its `%` optional (292).
    assert_eq!(op_text(&parse_op("if helium-3 demand > 50").unwrap()), "if helium-3 demand > 50%:");
    // 493: before the research that shows demand the line is false, and says why.
    let mut unread = g.clone();
    open_if(&mut unread);
    put(&r, &mut unread, vec![Entry::new(parse_op("if helium-3 demand > 50").unwrap())]).unwrap();
    let now = r.view(&unread).programs[0].conditions[0].clone().unwrap();
    assert!(!now.holds && now.clauses[0].why.as_deref().unwrap().contains("Market Awareness"), "{now:?}");
    put(&r, &mut unread, vec![Entry::new(parse_op("if wave target helium-3 = 1").unwrap())]).unwrap();
    let now = r.view(&unread).programs[0].conditions[0].clone().unwrap();
    assert!(!now.holds && now.clauses[0].why.as_deref().unwrap().contains("Threat Forecasting"), "{now:?}");
    g.run.research.insert("market_awareness".into());
    let demand = g.run.markets.get("he3").expect("helium-3 is traded").demand;
    assert_eq!(read(&g, Reading::Demand { good: "he3".into() }), Some(demand.mul_int(100)), "the panel's percent");
}

/// `research cheapest` (290): the cheapest research on sale in science, ties in content
/// order; done when none is on sale; locked before Conditional
/// Logic.
#[test]
fn research_cheapest_buys_the_cheapest_on_sale() {
    let r = rules();
    let mut g = r.new_game(1);
    g.career.flags.insert(programs::LOGIC_FLAG.into());
    g.run.enabled_panels.insert(crate::modules::research::RESEARCH_PANEL.into());
    let line = crate::program_text::parse_op("research cheapest").unwrap();
    put(&r, &mut g, vec![Entry::new(line)]).unwrap();
    assert_eq!(r.view(&g).programs[0].locked[0].as_deref(), Some(programs::IF_LOCKED));
    open_if(&mut g);
    assert!(r.view(&g).programs[0].locked[0].is_none());
    let want = crate::modules::research::cheapest(&r, &g, None).expect("something on sale");
    let cost = crate::modules::research::price(&r, &g, want);
    let on_sale = crate::content::content().research.iter().filter(|it| {
        crate::modules::research::visible(&g, it)
            && !g.run.research.contains(&it.id)
            && it.requires.as_ref().is_none_or(|q| g.run.research.contains(q))
    });
    assert!(on_sale.clone().all(|it| crate::modules::research::price(&r, &g, it) >= cost));
    set(&mut g, "science", "100000");
    r.advance(&mut g, 1);
    assert!(g.run.research.contains(&want.id), "bought: {}", want.id);
}
