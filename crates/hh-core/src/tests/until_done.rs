//! `until done:` blocks (374; docs/rules/programs-blocks.md, *Until done*). A program moves one
//! line a day (430), so each `advance` below is one line.

use super::support::own;
use super::{f, logic_open, outcomes, rules, set};
use crate::state::{Clause, Cmp, Condition, Entry, GameState, LineOutcome as O, Op, Reading};
use crate::{Action, Rules};

fn until() -> Entry {
    Entry::new(Op::UntilDone {})
}

fn build(b: &str, up_to: Option<u32>) -> Entry {
    Entry::new(Op::Build { building: b.into(), up_to })
}

fn put(r: &Rules, g: &mut GameState, entries: Vec<Entry>) {
    super::support::put(r, g, entries).unwrap();
}

/// Plenty of everything a Solar Panel or Data Center costs, land for them, and energy to
/// keep the processors working.
fn rich(g: &mut GameState) {
    for (res, v) in
        [("credits", "1000000"), ("titanium", "100000"), ("circuits", "100000"), ("land", "1000"), ("energy", "100")]
    {
        set(g, res, v);
    }
}

fn at(g: &GameState) -> u32 {
    g.run.programs[0].entry
}

/// 405, the brief's example: `until done:` around three `fund <project> max` lines funds all
/// three at their most every pass and leaves the block only once the last completes.
#[test]
fn fund_lines_hold_the_block_until_every_project_completes() {
    use crate::state::{Amount, Verb};
    let r = rules();
    let mut g = logic_open(&r);
    let projects = ["lunar_cartography", "foundation_grant", "blueprint_archive"];
    for p in projects {
        g.run.enabled_projects.insert(p.into());
    }
    let fund = |p: &str| {
        Entry::new(Op::Act { verb: Verb::Fund, target: Some(p.into()), tab: None, amount: Some(Amount::All) }).indent()
    };
    put(&r, &mut g, vec![until(), fund(projects[0]), fund(projects[1]), fund(projects[2]), Entry::command("idle", 1)]);
    let done = |g: &GameState, p: &str| crate::modules::projects::completed(g, p);
    let mut left_on = None;
    for day in 0..400 {
        for (res, v) in [("credits", "100000"), ("science", "10000"), ("titanium", "10000"), ("regolith", "10000")] {
            set(&mut g, res, v);
        }
        set(&mut g, "energy", "100");
        r.advance(&mut g, 1);
        let all = projects.iter().all(|p| done(&g, p));
        if at(&g) == 4 {
            assert!(all, "left the block on day {day} with {:?} not all complete", projects.map(|p| done(&g, p)));
            left_on = Some(day);
            break;
        }
        // Every line has run once by day 3: each open project is funded at its most.
        if day >= 3 {
            for p in projects.iter().filter(|p| !done(&g, p)) {
                let fg = crate::content::content().project(p).unwrap();
                let rates = g.run.project_rates.get(*p).cloned().unwrap_or_default();
                for res in fg.costs.keys() {
                    let most = crate::modules::projects::max_rate(&r, &g, fg, res);
                    assert_eq!(rates.get(res), Some(&most), "{p} {res} on day {day}");
                }
            }
        }
    }
    let left_on = left_on.expect("the block never ended");
    // The last to complete did so at most a pass (3 steps, the closing pass) before the block ended.
    assert!(left_on > 3, "funded for a while first: {left_on}");
    assert!(projects.iter().all(|p| !g.run.project_rates.contains_key(*p)), "no rate on a completed project");
}

/// 405: a `fund` line whose project isn't open yet waits: it runs as a skip (not a free
/// locked line), so `until done:` around it goes round, and it funds once the project opens.
#[test]
fn a_fund_line_ahead_of_its_unlock_waits_in_the_block() {
    use crate::state::{Amount, Verb};
    let r = rules();
    let mut g = logic_open(&r);
    let line = Entry::new(Op::Act {
        verb: Verb::Fund,
        target: Some("foundation_grant".into()),
        tab: None,
        amount: Some(Amount::All),
    });
    put(&r, &mut g, vec![until(), line.indent(), Entry::command("idle", 1)]);
    for _ in 0..6 {
        set(&mut g, "energy", "100");
        r.advance(&mut g, 1);
        assert_ne!(at(&g), 2, "the block ended before the project opened");
    }
    assert_eq!(outcomes(&g)[1], Some(O::Skipped));
    // A wait, not trouble: the tab's light counts the skip in full and names nothing.
    let light = r.view(&g).programs[0].status.clone().unwrap();
    assert!(light.steps == light.full && !light.tip.contains("cap"), "{}", light.tip);
    g.run.enabled_projects.insert("foundation_grant".into());
    set(&mut g, "energy", "100");
    r.advance(&mut g, 2);
    assert!(g.run.project_rates.contains_key("foundation_grant"), "funded once open");
    assert_ne!(at(&g), 2, "not complete: the block goes on");
}

#[test]
fn two_up_to_lines_stop_once_both_targets_are_held() {
    // The brief's example: `until done:` / `build Solar Panel up to 2` / `build Data Center
    // up to 5` ends once at least 2 and 5 are owned; the line after it then runs.
    let r = rules();
    let mut g = logic_open(&r);
    own(&mut g, "storage_depot", 4);
    put(
        &r,
        &mut g,
        vec![
            until(),
            build("solar_panel", Some(2)).indent(),
            build("data_center", Some(5)).indent(),
            Entry::command("idle", 1),
        ],
    );
    let solar0 = g.owned("solar_panel");
    assert!(solar0 < 2, "a new game owns {solar0}");
    let mut left_on = None;
    for day in 0..40 {
        rich(&mut g);
        r.advance(&mut g, 1);
        if left_on.is_none() && at(&g) == 3 {
            left_on = Some(day);
            assert!(g.owned("solar_panel") >= 2 && g.owned("data_center") >= 5);
            assert_eq!(outcomes(&g)[0], Some(O::Done), "the block line shows it ended");
        }
    }
    assert!(left_on.is_some(), "the block never ended: pointer at {}, {:?}", at(&g), g.run.today.shorts);
    // Held, never more: each later pass finds both done and ends at once.
    assert_eq!((g.owned("solar_panel"), g.owned("data_center")), (2, 5));
}

#[test]
fn a_failed_line_moves_on_and_keeps_the_block_going() {
    // No circuits: `build Data Center` (no target: done once it runs) fails, the cheaper
    // line below still builds; the block goes round until a pass where the first runs too.
    let r = rules();
    let mut g = logic_open(&r);
    own(&mut g, "solar_panel", 1);
    // Depots: a second Data Center's circuits fit under the cap.
    own(&mut g, "storage_depot", 4);
    let dc = g.owned("data_center");
    put(&r, &mut g, vec![until(), build("data_center", None).indent(), build("solar_panel", Some(2)).indent()]);
    let day = |g: &mut GameState, circuits: &str| {
        rich(g);
        set(g, "circuits", circuits);
        r.advance(g, 1);
    };
    // Day 1: the block line's step, a fresh pass.
    day(&mut g, "0");
    assert_eq!(at(&g), 1);
    // Day 2: the Data Center fails; the pointer moves on.
    day(&mut g, "0");
    assert_eq!(outcomes(&g)[1], Some(O::Failed));
    assert_eq!(at(&g), 2);
    // Day 3: the Solar Panel builds (its target now held), but the pass had a failure: round.
    day(&mut g, "0");
    assert_eq!(g.owned("solar_panel"), 2);
    assert_eq!(at(&g), 1, "back to the body's first line, not the block line");
    let s = r.view(&g).programs[0].status.clone().unwrap();
    assert_eq!(s.looping, Some(0));
    assert!(s.tip.contains("looping: until done (line 1)"), "{}", s.tip);
    // Circuits now: the Data Center builds, the Solar Panel is done: the block ends.
    day(&mut g, "100");
    assert_eq!(outcomes(&g)[1], Some(O::Ran), "{:?}", g.run.today.shorts);
    assert_eq!(g.owned("data_center"), dc + 1);
    day(&mut g, "100");
    assert_eq!(outcomes(&g)[2], Some(O::Done));
    assert_eq!(at(&g), 0, "past the block (wrapping to the top)");
    assert!(g.run.programs[0].unfinished.is_empty());
}

#[test]
fn an_up_to_line_that_buys_short_of_its_target_is_not_done() {
    let r = rules();
    let mut g = logic_open(&r);
    own(&mut g, "solar_panel", 0);
    put(&r, &mut g, vec![until(), build("solar_panel", Some(3)).indent(), Entry::command("idle", 1)]);
    for _ in 0..3 {
        rich(&mut g);
        r.advance(&mut g, 1);
    }
    // Two buys so far, each a pass of its own: still short, still in the block.
    assert_eq!(g.owned("solar_panel"), 2);
    assert_eq!(at(&g), 1);
    rich(&mut g);
    r.advance(&mut g, 1);
    assert_eq!(g.owned("solar_panel"), 3);
    // The pass that reached the target counts as done: the block ends there.
    assert_eq!(at(&g), 2);
}

#[test]
fn a_repeated_lines_failed_run_moves_on_in_the_block() {
    // `3x buy ice` with no credits: its first run fails and the pointer moves on at once (outside
    // a block it would stay for all three runs); afforded, it runs its three as usual.
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, vec![until(), Entry::targeted("buy", "ice", 3).indent(), Entry::command("idle", 1).indent()]);
    let day = |g: &mut GameState, credits: &str| {
        set(g, "credits", credits);
        set(g, "ice", "0");
        set(g, "energy", "100");
        r.advance(g, 1);
    };
    day(&mut g, "0");
    day(&mut g, "0");
    assert_eq!(outcomes(&g)[1], Some(O::Failed));
    assert_eq!(at(&g), 2, "a failed run moves on");
    day(&mut g, "0");
    assert_eq!(at(&g), 1, "the pass had a failure: round again");
    for _ in 0..3 {
        day(&mut g, "1000");
        assert_eq!(outcomes(&g)[1], Some(O::Ran));
    }
    assert_eq!(at(&g), 2, "three runs, then on");
}

/// 377: Restart, mid-`until done` with a repeat line part run, sends the pointer to line 1
/// with every pass cleared, and leaves the hands-off marker ("Hands off since") standing.
#[test]
fn restart_mid_until_done_goes_to_line_one_and_keeps_hands_off() {
    let r = rules();
    let mut g = super::revealed(&r, 1);
    g.career.flags.insert(crate::modules::programs::LOGIC_FLAG.into());
    super::open_if(&mut g);
    put(
        &r,
        &mut g,
        vec![
            Entry::command("idle", 1),
            until(),
            Entry::targeted("buy", "ice", 3).indent(),
            Entry::command("idle", 1).indent(),
        ],
    );
    // As though the program were set on the run's first day: the challenge stands.
    g.run.program_touched = false;
    let day = |g: &mut GameState| {
        set(g, "credits", "1000");
        set(g, "ice", "0");
        set(g, "energy", "100");
        r.advance(g, 1);
    };
    // Line 1, the block line, then the first of `3x buy ice`.
    for _ in 0..3 {
        day(&mut g);
    }
    assert_eq!((at(&g), g.run.programs[0].step), (2, 1), "mid-block, one run of three done");
    assert!(!g.run.programs[0].repeats.is_empty());
    let hands_off = crate::modules::achievements::hands_off_days(&g);
    assert!(hands_off.is_some(), "the marker shows in Act 2 with the program untouched");
    r.apply(&mut g, &Action::RestartProgram { program: 0 }).unwrap();
    let p = &g.run.programs[0];
    assert_eq!((p.entry, p.step), (0, 0), "back to line 1, fresh");
    assert!(p.repeats.is_empty() && p.unfinished.is_empty());
    assert!(!g.run.program_touched);
    assert_eq!(crate::modules::achievements::hands_off_days(&g), hands_off, "Hands off since unchanged");
    // Paused, the next tick runs line 1.
    day(&mut g);
    assert_eq!(outcomes(&g)[0], Some(O::Ran));
    assert_eq!(at(&g), 1);
    assert!(!crate::modules::achievements::touches_program(&Action::RestartProgram { program: 0 }, 5));
}

#[test]
fn an_empty_until_done_is_done_at_once() {
    let r = rules();
    let mut g = logic_open(&r);
    put(&r, &mut g, vec![until(), Entry::command("idle", 1)]);
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Ran));
    assert_eq!(at(&g), 1);
}

#[test]
fn until_done_nests_in_a_while_and_a_while_false_leaves_it() {
    let r = rules();
    let mut g = logic_open(&r);
    let poor = Condition {
        first: Clause::new(Reading::Amount { resource: "credits".into() }, Cmp::Lt, f("1000")),
        rest: None,
    };
    // `while credits < 1000` / `  until done:` / `    build Data Center`: no credits, so the
    // inner block never finishes; the while turning false still leaves both.
    put(
        &r,
        &mut g,
        vec![
            Entry::new(Op::While { when: poor }),
            until().indent(),
            build("data_center", None).indent().indent(),
            Entry::command("idle", 1),
        ],
    );
    let dc = g.owned("data_center");
    for _ in 0..4 {
        set(&mut g, "credits", "0");
        set(&mut g, "energy", "100");
        r.advance(&mut g, 1);
    }
    assert_eq!(outcomes(&g)[2], Some(O::Failed));
    assert_eq!(at(&g), 2, "the inner block goes round on its failing line");
    // Credits past the while's bar, short of a Data Center's circuits: the line fails again,
    // and the while, false, sends the pointer past both blocks.
    set(&mut g, "credits", "5000");
    set(&mut g, "circuits", "0");
    set(&mut g, "energy", "100");
    r.advance(&mut g, 1);
    assert_eq!(g.owned("data_center"), dc);
    assert_eq!(at(&g), 3, "the while, false, sends the pointer past both");
}

#[test]
fn until_done_is_locked_before_conditional_logic_and_takes_no_else() {
    let r = rules();
    let mut g = r.new_game(1);
    g.career.flags.insert(crate::modules::programs::LOGIC_FLAG.into());
    put(&r, &mut g, vec![until(), Entry::command("idle", 1).indent(), Entry::command("idle", 1)]);
    let why = crate::modules::programs::locked(&r, &g, &until()).expect("locked");
    assert!(why.contains("until done"), "{why}");
    // Locked: passed over free with its body.
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g), [None, Some(O::Jumped), Some(O::Ran)]);
    let g = logic_open(&r);
    let mut g2 = g.clone();
    let err = r
        .apply(
            &mut g2,
            &Action::SetProgram {
                program: 0,
                entries: vec![until(), Entry::command("idle", 1).indent(), Entry::new(Op::Else {})],
            },
        )
        .unwrap_err();
    assert!(err.contains("an until done has no else"), "{err}");
}

#[test]
fn until_done_reads_and_writes_as_text() {
    let r = rules();
    let g = logic_open(&r);
    let text = "until done:\n  build solar panel up to 2\n  build data center up to 5\nidle";
    let p = crate::program_text::parse(&r, &g, text);
    assert_eq!(p.entries[0].op, Op::UntilDone {});
    assert_eq!(p.entries[1].depth, 1);
    assert!(
        p.lines.iter().all(|l| l.status != "red"),
        "{:?}",
        p.lines.iter().map(|l| l.reason.clone()).collect::<Vec<_>>()
    );
    assert_eq!(crate::program_text::op_text(&Op::UntilDone {}), "until done:");
    // The colon is optional; a word after it is not.
    assert_eq!(crate::program_text::parse(&r, &g, "Until Done").entries[0].op, Op::UntilDone {});
    let bad = crate::program_text::parse(&r, &g, "until done now");
    assert_eq!(bad.lines[0].status, "red");
    // Offered in the instructions panel, with its help card.
    let groups = crate::program_text::instructions(&r, &g, "", 0);
    let flow = groups.iter().find(|g| g.name == "Control flow").expect("a Control flow group");
    let u = flow.items.iter().find(|i| i.text == "until done:").expect("until done offered");
    assert_eq!(u.card.as_deref(), Some("help:until_done"));
}

/// (388) Rules whose Buy Land adds 1 land (the baseline's adds 15), so `up to owned + 2`
/// takes two purchases.
fn one_land_rules() -> Rules {
    let json = super::BASELINE.replace("\"land_per_purchase\": \"15\"", "\"land_per_purchase\": \"1\"");
    assert_ne!(json, super::BASELINE, "the baseline's land_per_purchase moved");
    Rules::new(&crate::Config::from_json(&json).unwrap()).unwrap()
}

fn buy_land(up_to: Option<u32>) -> Entry {
    Entry::new(Op::BuyLand { up_to })
}

fn land(g: &GameState) -> i64 {
    crate::modules::economy::land_owned(g).floor_int()
}

#[test]
fn buy_land_up_to_buys_until_the_total_is_owned_then_is_done() {
    let r = one_land_rules();
    let mut g = logic_open(&r);
    let start = land(&g);
    let target = u32::try_from(start + 2).unwrap();
    put(&r, &mut g, vec![buy_land(Some(target))]);
    let mut outs = Vec::new();
    for _ in 0..5 {
        stock(&mut g);
        r.advance(&mut g, 1);
        outs.push(outcomes(&g)[0]);
    }
    assert_eq!(land(&g), start + 2, "two land bought, no more");
    assert_eq!(g.run.land_bought, 2);
    assert_eq!(outs, [Some(O::Ran), Some(O::Ran), Some(O::Done), Some(O::Done), Some(O::Done)]);
    assert_eq!(buy_land(Some(target)).describe(), format!("buy land up to {target}"));
    // Plain `buy land` still buys every pass.
    put(&r, &mut g, vec![buy_land(None)]);
    stock(&mut g);
    r.advance(&mut g, 1);
    assert_eq!(land(&g), start + 3);
    // Up to 0 is refused, as Build's.
    let err = r.apply(&mut g, &Action::SetProgram { program: 0, entries: vec![buy_land(Some(0))] }).unwrap_err();
    assert!(err.contains("buy land up to 0"), "{err}");
}

/// Credits for any land price, and energy to keep the processors working.
fn stock(g: &mut GameState) {
    set(g, "credits", "1000000");
    set(g, "energy", "100");
}

#[test]
fn until_done_ends_once_the_buy_land_target_is_owned() {
    let r = one_land_rules();
    let mut g = logic_open(&r);
    let start = land(&g);
    let target = u32::try_from(start + 2).unwrap();
    put(&r, &mut g, vec![until(), buy_land(Some(target)).indent(), Entry::command("idle", 1)]);
    let mut left_on = None;
    for day in 0..8 {
        stock(&mut g);
        r.advance(&mut g, 1);
        if left_on.is_none() && at(&g) == 2 {
            left_on = Some(day);
            assert_eq!(land(&g), start + 2);
        }
    }
    // Block line, buy (short: round), buy (held), then the block ends: the idle line next.
    assert_eq!(left_on, Some(2), "pointer at {}", at(&g));
    assert_eq!(land(&g), start + 2, "held, never more");
}

#[test]
fn the_view_marks_up_to_lines_whose_target_is_held() {
    // 388 (A14863): Blocks tints an `up to` line with its target held, in a block or not.
    let r = rules();
    let mut g = logic_open(&r);
    own(&mut g, "storage_depot", 2);
    let land_now = u32::try_from(land(&g)).unwrap();
    put(
        &r,
        &mut g,
        vec![
            build("storage_depot", Some(2)),
            build("storage_depot", Some(3)),
            build("storage_depot", None),
            until(),
            buy_land(Some(land_now)).indent(),
            buy_land(Some(land_now + 1)).indent(),
            buy_land(None),
            Entry::command("idle", 1),
        ],
    );
    let met = r.view(&g).programs[0].targets_met.clone();
    assert_eq!(met, [Some(true), Some(false), None, None, Some(true), Some(false), None, None]);
}

#[test]
fn buy_land_up_to_reads_and_writes_as_text() {
    let r = rules();
    let g = logic_open(&r);
    let p = crate::program_text::parse(&r, &g, "buy land up to 60\nbuy land");
    assert_eq!(p.entries[0].op, Op::BuyLand { up_to: Some(60) });
    assert_eq!(p.entries[1].op, Op::BuyLand { up_to: None });
    assert_eq!(crate::program_text::op_text(&p.entries[0].op), "buy land up to 60");
    assert_eq!(crate::program_text::parse(&r, &g, "buy land up to 0").lines[0].status, "red");
    // Old JSON (no `up_to`) still loads; a plain line writes none.
    let old: Entry = serde_json::from_str(r#"{"op":"buy_land"}"#).unwrap();
    assert_eq!(old.op, Op::BuyLand { up_to: None });
    assert_eq!(serde_json::to_string(&old).unwrap(), r#"{"op":"buy_land"}"#);
    // The All instructions entry shows the optional part and inserts plain `buy land`.
    let groups = crate::program_text::instructions(&r, &g, "", 0);
    let b = groups.iter().find(|g| g.name == "Build").expect("a Build group");
    let i = b.items.iter().find(|i| i.text == "buy land").expect("buy land offered");
    assert_eq!(i.label, "buy land [up to N]");
}
