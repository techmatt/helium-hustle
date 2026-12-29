//! (431, Matt) Readings and the Fund line's target (docs/rules/programs-readings.md,
//! programs-fund.md): Tech level, the readings a panel opens, the removed Days since a
//! purchase, the reading list's titles and `fund <axis> up to rank K`.

use super::support::{own, put};
use super::{f, logic_open, outcomes, revealed, rules, set, set_rank, th};
use crate::modules::{earth_tech, ideology, programs};
use crate::program_text::{op_text, parse_op};
use crate::state::{Clause, Cmp, Condition, Entry, GameState, LineOutcome as O, Op, Reading};
use crate::view::{reading_section, READING_SECTIONS};
use crate::{Action, Fx, Rules};

fn when(reading: Reading, cmp: Cmp, v: &str) -> Entry {
    Entry::new(Op::If { when: Condition { first: Clause::new(reading, cmp, f(v)), rest: None } })
}

fn rank_of(axis: &str) -> Reading {
    Reading::IdeologyRank { axis: axis.into() }
}

fn level_of(track: &str) -> Reading {
    Reading::TechLevel { track: track.into() }
}

/// Timeline 1 running with `if` open and both panels (Ideologies, Earth Tech).
fn act2(r: &Rules) -> GameState {
    let mut g = revealed(r, 7);
    g.career.flags.insert(programs::LOGIC_FLAG.into());
    super::open_if(&mut g);
    g.run.enabled_panels.insert(ideology::PANEL.into());
    g.run.enabled_panels.insert(earth_tech::PANEL.into());
    g
}

fn points(g: &mut GameState, track: &str, v: Fx) {
    g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert(track.into(), v);
}

/// 431's bar: `if` offers Tech level with the tracks the
/// screen shows and Ideology rank, each under its title, and no Days since a purchase.
#[test]
fn rank_and_tech_level_open_with_their_panels_not_research() {
    let r = rules();
    let g = act2(&r);
    let v = r.view(&g);
    let things = |group: &str| -> Vec<String> {
        v.readings.iter().filter(|x| x.group == Some(group)).filter_map(|x| (*x.item).clone()).collect()
    };
    assert_eq!(things("Ideology rank"), ["Nationalist", "Humanist", "Rationalist"]);
    // Fringe waits on its scene: the screen hides it, so the list does too.
    assert_eq!(things("Tech level"), ["Industry", "Aerospace", "Society"]);
    assert!(parse_op("if aerospace tech level > 0").is_ok(), "a track by its name");
    for x in v.readings.iter().filter(|x| matches!(x.group, Some("Ideology rank" | "Tech level"))) {
        assert_eq!(Some(x.section), x.group, "a per-thing gauge whose title is its entry");
    }
    assert!(!v.readings.iter().any(|x| x.label.to_lowercase().contains("since a purchase")));
    // A line reading either runs, with no research.
    let mut g = g;
    put(&r, &mut g, vec![when(rank_of("humanist"), Cmp::Ge, "0"), when(level_of("industry"), Cmp::Eq, "0")]).unwrap();
    assert_eq!(r.view(&g).programs[0].locked, [None, None]);
    assert_eq!(programs::reading(&r, &g, &rank_of("humanist")), Some(Fx::ZERO));
    assert_eq!(programs::reading(&r, &g, &level_of("industry")), Some(Fx::ZERO));
    // The instructions panel's `if` lists them among its choices, under the same titles.
    let groups = crate::program_text::instructions(&r, &g, "", 0);
    let flow = groups.iter().find(|x| x.name == "Control flow").expect("the control flow group");
    let ifs = flow.items.iter().find(|i| i.label.starts_with("if ")).expect("the if shape");
    let names: Vec<&str> = ifs.choices.iter().map(|c| c.name.as_str()).collect();
    assert!(names.contains(&"Tech level: Industry") && names.contains(&"Ideology rank: Humanist"), "{names:?}");
    assert!(names.contains(&"Capacity: Free land") && names.contains(&"Run: Run day"), "{names:?}");
}

/// Before its panel opens a panel reading is not offered, reads nothing and locks its line.
#[test]
fn a_panel_reading_waits_for_its_panel() {
    let r = rules();
    let mut g = logic_open(&r);
    let v = r.view(&g);
    assert!(!v.readings.iter().any(|x| matches!(x.group, Some("Ideology rank" | "Tech level"))));
    assert_eq!(programs::reading(&r, &g, &rank_of("humanist")), None);
    assert_eq!(programs::reading(&r, &g, &level_of("industry")), None);
    put(&r, &mut g, vec![when(rank_of("humanist"), Cmp::Ge, "0"), when(level_of("industry"), Cmp::Ge, "0")]).unwrap();
    let locked = r.view(&g).programs[0].locked.clone();
    assert_eq!(locked[0].as_deref(), Some("its reading opens with Ideologies"));
    assert_eq!(locked[1].as_deref(), Some("its reading opens with Earth Tech"));
    g.run.enabled_panels.insert(ideology::PANEL.into());
    assert_eq!(r.view(&g).programs[0].locked[0], None);
    assert_eq!(programs::reading(&r, &g, &rank_of("humanist")), Some(Fx::ZERO));
}

/// (458) A line of Metaprogramming's names its research first, whatever panel its reading waits for.
#[test]
fn a_metaprogramming_line_names_its_research_before_its_panel() {
    let r = rules();
    let mut g = logic_open(&r);
    g.career.flags.remove(programs::META_FLAG);
    let text = "if humanist rank > 0 and run number > 2\n  idle\nif humanist rank > 0\n  idle\npay atlas 5%";
    let entries = crate::program_text::parse(&r, &g, text).entries;
    put(&r, &mut g, entries).unwrap();
    // A line written while Metaprogramming was open keeps its variable.
    g.run.variables.insert("RATE".into(), f("5").into());
    g.run.programs[0].entries[4].var = Some("RATE".into());
    let locked = r.view(&g).programs[0].locked.clone();
    assert_eq!(locked[0].as_deref(), Some(programs::META_LOCKED));
    assert_eq!(locked[2].as_deref(), Some("its reading opens with Ideologies"));
    assert_eq!(locked[4].as_deref(), Some(programs::META_LOCKED));
}

/// Tech level is position: 0 before the first node, each threshold passed one level, an
/// empty slot a level like any other, the capstone the last.
#[test]
fn tech_level_counts_positions_empty_slots_too() {
    let r = rules();
    let mut g = act2(&r);
    let read = |g: &GameState, t: &str| programs::reading(&r, g, &level_of(t));
    let ths = earth_tech::thresholds(&r).to_vec();
    assert_eq!(read(&g, "space"), Some(Fx::ZERO));
    points(&mut g, "space", ths[0] - f("0.000001"));
    assert_eq!(read(&g, "space"), Some(Fx::ZERO), "short of the first node");
    // Points that arrive mid-day (a Fund's Society grant): the node is reached at the day's
    // end, and the level never runs ahead of it.
    points(&mut g, "space", ths[0]);
    assert_eq!(read(&g, "space"), Some(Fx::ZERO), "its points are there, the node not reached yet");
    earth_tech::advance(&r, &mut g);
    assert_eq!(read(&g, "space"), Some(Fx::ONE));
    // A row the track leaves empty: its threshold passed is a level all the same.
    let rows: Vec<u32> = earth_tech::track_rows("space").iter().map(|u| u.row).collect();
    let empty = (1..=ths.len() as u32).find(|row| !rows.contains(row)).expect("Aerospace leaves a row empty");
    points(&mut g, "space", ths[empty as usize - 1]);
    assert_eq!(read(&g, "space"), Some(Fx::ONE), "the nodes before the empty slot come first");
    earth_tech::advance(&r, &mut g);
    assert_eq!(read(&g, "space"), Some(Fx::from_int(i64::from(empty))));
    let nodes = rows.iter().filter(|row| **row < empty).count() as u32;
    assert_eq!(earth_tech::rows_reached(&g, "space"), nodes, "the lever counts nodes, not the empty slot");
    points(&mut g, "space", *ths.last().unwrap());
    earth_tech::advance(&r, &mut g);
    assert_eq!(read(&g, "space"), Some(Fx::from_int(ths.len() as i64)), "the capstone is the last level");
    assert_eq!(r.view(&g).earth_tech.as_ref().unwrap().tracks.iter().find(|t| t.id == "space").unwrap().level, 12);
    // A row reached with no points (the row cheat): never below the furthest reached row.
    let row3 = earth_tech::track_rows("industry").iter().find(|u| u.row == 3).expect("Industry's third row");
    assert_eq!(th(&r, &row3.id), ths[2]);
    let t = g.saga.timeline.as_mut().unwrap();
    t.earth_tech.reached.insert(row3.id.clone(), t.day);
    assert_eq!(read(&g, "industry"), Some(Fx::from_int(3)));
    // Text, both ways.
    let op = parse_op("if industry tech level >= 3").unwrap();
    assert_eq!(op, when(level_of("industry"), Cmp::Ge, "3").op);
    assert_eq!(op_text(&op), "if industry tech level >= 3:");
    assert!(parse_op("if mining tech level >= 3").is_err());
}

/// (464) A line of saved state this build can't read (a kind of line, verb, reading or key it
/// doesn't have, a name not in the content) is kept as text to retype, whatever it is, with the
/// block that hung on it; the rest of its program loads, plays and can be edited. No removed
/// name is known anywhere: every id here is made up. An action's lines are refused instead.
#[test]
fn a_saved_line_that_no_longer_reads_is_kept_as_text() {
    let lines = r#"[
        {"op":"if","when":{"first":{"reading":{"kind":"days_since_x"},"cmp":"gt","value":"300","var":"N"},
            "rest":{"join":"or","clause":{"reading":{"kind":"amount","resource":"credits"},"cmp":"lt","value":"5"}}}},
        {"op":"act","verb":"retire","depth":1},
        {"op":"else"},
        {"op":"command","command":"idle","count":2,"depth":1},
        {"op":"if","when":{"first":{"reading":{"kind":"run_day"},"cmp":"gt","value":"5"},"rest":null}},
        {"op":"command","command":"idle","count":1,"depth":1},
        {"op":"act","verb":"halt_all","target":"data_center","amount":{"n":1}},
        {"op":"act","verb":"fund","target":"old_project","amount":"all"},
        {"op":"act","verb":"research","target":"old_item"},
        {"op":"command","command":"buy_ice","count":3},
        {"op":"command","command":"old_command","count":4},
        {"op":"build","building":"old_building","up_to":2},
        {"op":"act","verb":"load_inline","target":"idle; fund old project max","tab":1},
        {"op":"wait_until","days":3},
        {"op":"buy_land","sideways":true},
        {"op":"if","when":{"first":{"reading":{"kind":"owned","building":"old_building"},"cmp":"ge","value":"1"},"rest":null}},
        {"op":"set","variable":"X1","value":{"reading":{"kind":"amount","resource":"old_good"}}},
        {"op":"command","command":"idle","count":1}
    ]"#;
    let want = [
        ("if days since x > 300 N or amount credits < 5", 0),
        ("  retire", 0),
        ("else:", 0),
        ("  2x idle", 0),
        ("if run day > 5:", 0),
        ("idle", 1),
        ("halt all data center 1", 0),
        ("fund old_project max", 0),
        ("research old_item", 0),
        ("3x buy ice", 0),
        ("4x old_command", 0),
        ("build old_building up to 2", 0),
        ("load {idle; fund old project max} into B", 0),
        ("wait until 3", 0),
        ("buy land true", 0),
        ("if old_building owned >= 1:", 0),
        ("X1 = old_good", 0),
        ("idle", 0),
    ];
    let reads = [4, 5, 17];
    let r = rules();
    let mut v: serde_json::Value = serde_json::from_str(&funding(&r, 1).to_json()).unwrap();
    let lines: serde_json::Value = serde_json::from_str(lines).unwrap();
    v["run"]["programs"][0]["entries"] = lines.clone();
    v["career"]["library"] = serde_json::json!([{"name": "Old", "entries": lines}]);
    let mut g = GameState::from_json(&v.to_string()).expect("the save loads");
    let words = |es: &[Entry]| -> Vec<(String, u8)> {
        es.iter().map(|e| (crate::program_text::entry_text(e), e.depth)).collect()
    };
    for es in [&g.run.programs[0].entries, &g.career.library[0].entries] {
        assert_eq!(words(es), want.map(|(t, d)| (t.to_string(), d)));
        for (i, e) in es.iter().enumerate() {
            assert_eq!(!matches!(e.op, Op::Unparsed { .. }), reads.contains(&i), "line {i}: {e:?}");
        }
    }
    assert_eq!(GameState::from_json(&g.to_json()).unwrap(), g, "saved again, it reads as it is");
    // Each says why, the program loads from the Library, takes an edit and plays; the lost
    // condition's `retire` never runs.
    let errors = r.view(&g).programs[0].errors.clone();
    assert!((0..want.len()).all(|i| errors[i].is_some() != reads.contains(&i)), "{errors:?}");
    r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 1 }).unwrap();
    let entries = g.run.programs[0].entries.clone();
    put(&r, &mut g, entries).expect("the program can be edited");
    let run = g.career.run_number;
    r.advance(&mut g, 4);
    assert_eq!(g.career.run_number, run);
    // An action's lines: refused.
    for line in [0, 6, 13, 14] {
        let json = serde_json::json!({"type": "set_program", "program": 0, "entries": [lines[line]]});
        assert!(serde_json::from_value::<Action>(json).is_err(), "{line}");
    }
    // An unread line longer than a typed one may be loses no program: its library copy loads.
    let long = (0..40).map(|_| "fund old project max").collect::<Vec<_>>().join("; ");
    let long = serde_json::json!([{"name": "Long", "entries": [
        {"op": "act", "verb": "load_inline", "target": long, "tab": 1}, {"op": "command", "command": "idle", "count": 1}]}]);
    let a: Action = serde_json::from_value(serde_json::json!({"type": "import_library", "library": long})).unwrap();
    r.apply(&mut g, &a).unwrap();
    r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 1 }).unwrap();
    assert_eq!(g.run.programs[1].entries.len(), 2);
    // A program with nothing lost is read as it is, whatever its shape.
    let odd =
        r#"{"entries":[{"op":"command","command":"idle","count":1,"depth":1}],"processors":0,"entry":0,"step":0}"#;
    let p: crate::state::Program = serde_json::from_str(odd).unwrap();
    assert_eq!(p.entries[0], Entry::at(Entry::command("idle", 1).op, 1));
}

/// Every reading sits under one of the titles, and the list holds each title's readings
/// together, the titles in their order.
#[test]
fn the_reading_list_is_grouped_under_its_titles_in_order() {
    let r = rules();
    let mut g = act2(&r);
    super::open_meta(&mut g);
    g.run.waves.landed = 1;
    own(&mut g, "launch_pad", 1);
    g.run.research.insert("market_awareness".into());
    let v = r.view(&g);
    let at: Vec<usize> =
        v.readings.iter().map(|x| READING_SECTIONS.iter().position(|s| *s == x.section).unwrap()).collect();
    assert!(at.windows(2).all(|w| w[0] <= w[1]), "{at:?}");
    for x in &v.readings {
        assert_eq!(x.section, reading_section(&x.reading));
    }
    let titles: std::collections::BTreeSet<&str> = v.readings.iter().map(|x| x.section).collect();
    for want in ["Resources", "Capacity", "Pads", "Run", "Daily rate", "Buildings owned", "Markets", "Calendar"] {
        assert!(titles.contains(want), "{want} of {titles:?}");
    }
    let under =
        |s: &str| -> Vec<String> { v.readings.iter().filter(|x| x.section == s).map(|x| (*x.label).clone()).collect() };
    assert_eq!(under("Capacity"), ["Free processors", "Free land"]);
    assert_eq!(under("Run"), ["Run day", "Run number"]);
    assert_eq!(under("Calendar"), ["Year", "Years to the arrival", "Alert level", "Timeline"]);
    assert!(under("Markets").iter().any(|l| l.ends_with(" speculators")));
    assert!(under("Adversaries").iter().any(|l| l == "Speculators countdown"));
}

/// A game whose Fund commands are open, `n` processors on program A, paid for.
fn funding(r: &Rules, n: u32) -> GameState {
    let mut g = act2(r);
    g.run.research.insert("geopolitical_intelligence".into());
    own(&mut g, "data_center", n);
    own(&mut g, "solar_panel", 10);
    set(&mut g, "energy", "100");
    set(&mut g, "credits", "1000");
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: n }).unwrap();
    g
}

fn fund_up_to(rank: i32, count: u32) -> Entry {
    Entry::new(Op::Command {
        command: "fund_humanist".into(),
        target: None,
        count,
        up_to_rank: Some(rank),
        above: None,
    })
}

/// The item's bar: `fund humanists up to rank 2` stops funding the day Humanist reaches rank
/// 2; under 430's rule the day's repeats stop there, and the line is done from then on.
#[test]
fn fund_up_to_rank_stops_the_day_its_rank_comes() {
    let r = rules();
    let mut g = funding(&r, 3);
    let push = ideology::fund_push(&r, &g, "humanist");
    // Two funds short of rank 2, on three processors.
    let need = ideology::score_for_rank(&r, 2);
    g.run.ideology.insert("humanist".into(), need - push - push.mul_ratio(1, 2));
    assert_eq!(ideology::rank(&r, &g, "humanist"), 1);
    let op = parse_op("fund humanists up to rank 2").unwrap();
    assert_eq!(op, fund_up_to(2, 1).op);
    put(&r, &mut g, vec![Entry::new(op), Entry::command("idle", 1)]).unwrap();
    assert_eq!(r.view(&g).programs[0].targets_met[0], Some(false));
    r.advance(&mut g, 1);
    assert_eq!(ideology::rank(&r, &g, "humanist"), 2, "the rank came today");
    let res = r.view(&g).programs[0].results[0].clone().expect("a result");
    assert_eq!((res.ran, res.done), (Some(2), Some(2)), "the third processor's run stopped at rank 2");
    assert!(g.run.ideology["humanist"] < need + push, "two funds, not three");
    assert_eq!(outcomes(&g)[0], Some(O::Ran));
    assert_eq!(r.view(&g).programs[0].targets_met[0], Some(true));
    // Round again: done (the day only), nothing funded.
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[1], Some(O::Ran), "the idle line");
    let score = g.run.ideology["humanist"];
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Done));
    assert!(g.run.ideology["humanist"] <= score, "no fund today");
    let res = r.view(&g).programs[0].results[0].clone().expect("a result");
    assert_eq!(res.kind, crate::state::ResultKind::Success);
    assert!(!res.at_cap);
}

/// A repeated Fund line leaves at its rank whatever days its count has left, and a plain
/// Fund line still funds past any rank.
#[test]
fn a_repeated_fund_line_leaves_at_its_rank() {
    let r = rules();
    let mut g = funding(&r, 1);
    let push = ideology::fund_push(&r, &g, "humanist");
    g.run.ideology.insert("humanist".into(), ideology::score_for_rank(&r, 1) - push.mul_ratio(3, 2));
    put(&r, &mut g, vec![fund_up_to(1, 10), Entry::command("fund_humanist", 1)]).unwrap();
    r.advance(&mut g, 1);
    assert_eq!((g.run.programs[0].entry, g.run.programs[0].step), (0, 1), "still short: the next of its ten days");
    r.advance(&mut g, 1);
    assert_eq!(ideology::rank(&r, &g, "humanist"), 1);
    assert_eq!(g.run.programs[0].entry, 1, "at rank 1 on day 2 of 10: through");
    let score = g.run.ideology["humanist"];
    r.advance(&mut g, 1);
    assert!(g.run.ideology["humanist"] > score, "the plain line funds on");
    // Already at or above K when reached: done, the day only.
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Done));
    assert_eq!(g.run.programs[0].entry, 1);
    // A negative K is a target too: an axis pushed below 0 funded back up to -1.
    set_rank(&r, &mut g, "humanist", -3);
    put(&r, &mut g, vec![fund_up_to(-1, 1)]).unwrap();
    assert_eq!(r.view(&g).programs[0].targets_met[0], Some(false));
    set_rank(&r, &mut g, "humanist", -1);
    assert_eq!(r.view(&g).programs[0].targets_met[0], Some(true));
}

/// In an `until done` body the Fund line is not done until its rank is held.
#[test]
fn until_done_goes_round_until_the_rank_is_held() {
    let r = rules();
    let mut g = funding(&r, 1);
    let push = ideology::fund_push(&r, &g, "humanist");
    g.run.ideology.insert("humanist".into(), ideology::score_for_rank(&r, 1) - push.mul_ratio(5, 2));
    let lines = vec![Entry::new(Op::UntilDone {}), fund_up_to(1, 1).indent(), Entry::command("idle", 1)];
    put(&r, &mut g, lines).unwrap();
    // The block line, then three funds, each sending the body round again.
    r.advance(&mut g, 4);
    assert_eq!(ideology::rank(&r, &g, "humanist"), 1);
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[2], Some(O::Ran), "the block ended once the rank was held");
}

/// The text form, both ways; refused on any line but a Fund command's.
#[test]
fn fund_up_to_rank_reads_and_writes_as_text() {
    for (text, want) in [
        ("fund humanists up to rank 2", fund_up_to(2, 1)),
        ("Fund Humanists up to rank 2", fund_up_to(2, 1)),
        ("5x fund humanists up to rank 3", fund_up_to(3, 5)),
        ("fund humanists up to rank -1", fund_up_to(-1, 1)),
    ] {
        assert_eq!(parse_op(text), Ok(want.op), "{text}");
    }
    assert_eq!(op_text(&fund_up_to(2, 1).op), "fund humanists up to rank 2");
    assert_eq!(op_text(&fund_up_to(3, 5).op), "5x fund humanists up to rank 3");
    assert_eq!(parse_op("fund nationalists"), Ok(Entry::command("fund_nationalist", 1).op));
    assert_eq!(op_text(&Entry::command("fund_nationalist", 1).op), "fund nationalists");
    for bad in ["idle up to rank 2", "fund humanists up to rank two", "build solar panel up to rank 2"] {
        assert!(parse_op(bad).is_err(), "{bad}");
    }
    // A variable stands for the repeat count, as on any command line.
    let mut e = fund_up_to(2, 1);
    e.var = Some("BATCH".into());
    assert_eq!(crate::program_text::entry_text(&e), "BATCH x fund humanists up to rank 2");
    // JSON: the key only on a line that has it.
    let json = serde_json::to_string(&fund_up_to(2, 1)).unwrap();
    assert_eq!(json, r#"{"op":"command","command":"fund_humanist","count":1,"up_to_rank":2}"#);
    assert_eq!(
        serde_json::to_string(&Entry::command("fund_humanist", 1)).unwrap(),
        r#"{"op":"command","command":"fund_humanist","count":1}"#
    );
    // On any other command the line is refused.
    let r = rules();
    let mut g = funding(&r, 1);
    let idle =
        Entry::new(Op::Command { command: "idle".into(), target: None, count: 1, up_to_rank: Some(2), above: None });
    assert!(put(&r, &mut g, vec![idle]).unwrap_err().contains("only a Fund line"));
    // 446: the reason names the mistake, not the Fund line's shape or a keyword in capitals.
    let why = |line: &str| crate::program_text::parse_line(line).unwrap_err();
    assert_eq!(why("fund humanits up to rank 2"), "no ideology \"humanits\"");
    assert_eq!(why("fund humanists up to 2"), "an ideology is funded up to a rank: fund <ideology> up to rank K");
    assert!(why("idle up to rank 2").contains("only a Fund line"));
    for (caps, plain) in [
        ("ELSE IF credts < 5", "else if credts < 5"),
        ("ASSIGN PROCESSORS THIS", "assign processors this"),
        ("SET MASS DRIVER lead", "set mass driver lead"),
    ] {
        assert_eq!(why(caps), why(plain), "{caps}");
    }
}
