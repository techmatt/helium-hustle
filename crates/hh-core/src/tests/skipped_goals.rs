//! (456) Goals an `if` skips hold the `until done:` block around it
//! (docs/rules/programs-blocks.md, *Skipped goals*).

use super::support::{at, own, own_kept, play_ready, retire, write, LANGUAGE};
use super::{all_lines_open, logic_open, open_meta, outcomes, rules, set, set_rank};
use crate::state::{GameState, LineOutcome as O};
use crate::Rules;

/// Plenty of everything but energy, which stands at `percent` of its cap.
fn stock(r: &Rules, g: &mut GameState, percent: i64) {
    for (res, v) in [("credits", "1000000"), ("titanium", "100000"), ("circuits", "100000"), ("land", "1000")] {
        set(g, res, v);
    }
    set(g, "science", "10000");
    set(g, "regolith", "10000");
    let cap = crate::modules::economy::cap(r, g, "energy").unwrap();
    g.run.resources.insert("energy".into(), cap.mul_ratio(percent, 100));
}

/// A game with every block and reading open, on run `run`.
fn game(r: &Rules, run: u32) -> GameState {
    let mut g = all_lines_open(r);
    g.career.run_number = run;
    g
}

/// Whether `text`'s block, an `idle` line put after it, ends within a few passes.
fn ends(r: &Rules, g: &mut GameState, text: &str) -> bool {
    write(r, g, &format!("{text}\nidle"));
    let last = g.run.programs[0].entries.len() as u32 - 1;
    for _ in 0..30 {
        stock(r, g, 80);
        r.advance(g, 1);
        // Past a chain's `else` (free) the pointer runs the `idle` the same day.
        if at(g) == last || outcomes(g)[last as usize].is_some() {
            return true;
        }
    }
    false
}

/// Matt's block, his play on Dec 22.
const MATTS: &str = "until done:
  if credits < 1000
    5x sell cloud compute
  buy land up to 45
  build solar panel up to 6
  if energy > 50%
    build smelter up to 2
    build launch pad up to 1
    set pads helium-3 1
    research regolith processing
idle";

#[test]
fn matts_block_loops_while_energy_is_short_and_ends_once_all_is_built() {
    let r = rules();
    let mut g = logic_open(&r);
    play_ready(&mut g);
    own(&mut g, "solar_panel", 6);
    write(&r, &mut g, MATTS);
    let last = 10;
    assert!(g.run.programs[0].entries.iter().all(|e| crate::modules::programs::locked(&r, &g, e).is_none()));
    // The top goals met, Energy under 50% with the day's output added: round and round, nothing under the second `if` built.
    let mut rounds = 0;
    for day in 0..40 {
        stock(&r, &mut g, 5);
        r.advance(&mut g, 1);
        assert_ne!(at(&g), last, "ended on day {day} with its goals skipped");
        rounds += u32::from(r.view(&g).programs[0].status.as_ref().is_some_and(|s| s.looping == Some(0)));
    }
    assert!(rounds > 5, "went round {rounds} times");
    assert_eq!((g.owned("smelter"), g.owned("launch_pad")), (0, 0));
    // The skipped lines show as jumped, with no result of their own.
    assert!(g.run.programs[0].results.get(6).is_none());
    // Energy allows: it builds, points and researches them all, then ends, the cloud compute
    // line skipped all the while.
    let mut left = false;
    for _ in 0..60 {
        stock(&r, &mut g, 90);
        r.advance(&mut g, 1);
        assert_ne!(outcomes(&g)[2], Some(O::Ran), "credits are never short");
        if at(&g) == last {
            left = true;
            break;
        }
    }
    assert!(left, "still at line {}", at(&g));
    assert_eq!((g.owned("smelter"), g.owned("launch_pad")), (2, 1));
    assert_eq!(g.run.pads[0].good.as_deref(), Some("he3"));
    assert!(g.run.research.contains("regolith_processing"));
    // Now that they are held, a pass with Energy short ends it too.
    for _ in 0..12 {
        stock(&r, &mut g, 5);
        r.advance(&mut g, 1);
        if at(&g) == last && outcomes(&g)[0] == Some(O::Done) {
            return;
        }
    }
    panic!("goals held, the block still loops");
}

/// (Matt) Waiting never turns the run or timeline number: what an `if` on one skips counts
/// neither way.
#[test]
fn a_goal_under_the_run_number_counts_neither_way() {
    let r = rules();
    let goal = "build solar panel up to 90";
    let block = |cond: &str| format!("until done:\n  {cond}\n    {goal}");
    // (condition, ends in run 2): Energy stands at 80%, credits at a million.
    for (cond, over) in [
        ("if run = 1", true),
        ("if run = 1 and run = 2", true),
        ("if credits < 1", false),
        // The number's part is false: nothing to wait for.
        ("if run = 1 and energy > 50%", true),
        ("if run = 1 and energy > 95%", true),
        // The other part alone is false.
        ("if run = 2 and energy > 95%", false),
        ("if energy > 95% and run = 2", false),
        // Either would do, and Energy may yet.
        ("if run = 1 or energy > 95%", false),
        ("if energy > 95% or run = 1", false),
    ] {
        assert_eq!(ends(&r, &mut game(&r, 2), &block(cond)), over, "{cond}");
    }
    // The timeline number likewise.
    let mut g = super::later(&r, 1);
    g.career.flags.insert(crate::modules::programs::LOGIC_FLAG.into());
    super::open_if(&mut g);
    open_meta(&mut g);
    assert!(ends(&r, &mut g, &block("if timeline = 1")));
    assert!(!ends(&r, &mut g, &block("if timeline = 2 and credits < 1")));
}

#[test]
fn a_chain_counts_the_branch_it_ran_else_every_branch() {
    let r = rules();
    let (no, yes) = ("credits < 1", "credits > 1");
    let (short, held) = ("build solar panel up to 90", "build solar panel up to 1");
    for (text, over) in [
        // `if` / `else`: the branch not taken doesn't hold the block, either way round.
        (format!("  if {no}\n    {short}\n  else\n    {held}"), true),
        (format!("  if {yes}\n    {held}\n  else\n    {short}"), true),
        // An empty `else` is a branch that ran.
        (format!("  if {no}\n    {short}\n  else"), true),
        // No `else`, none true: each branch counts, on its own condition.
        (format!("  if {no}\n    {short}\n  else if {no}\n    {held}"), false),
        (format!("  if {no}\n    {held}\n  else if {no}\n    {short}"), false),
        (format!("  if {no}\n    {held}\n  else if {no}\n    {held}"), true),
        (format!("  if run = 1\n    {short}\n  else if {no}\n    {held}"), true),
        (format!("  if {no}\n    {held}\n  else if run = 1\n    {short}"), true),
        // A later branch ran.
        (format!("  if {no}\n    {short}\n  else if {yes}\n    {held}"), true),
        // An `else if` locked on its own (Earth Tech not open): the false branch above counts, it doesn't.
        (format!("  if {no}\n    {short}\n  else if industry tech level > 1\n    {held}"), false),
        (format!("  if {no}\n    {held}\n  else if industry tech level > 1\n    {short}"), true),
    ] {
        let mut g = game(&r, 2);
        own(&mut g, "solar_panel", 1);
        assert_eq!(ends(&r, &mut g, &format!("until done:\n{text}")), over, "{text}");
    }
}

#[test]
fn nested_blocks_in_a_skipped_body_read_as_the_pass_would_meet_them() {
    let r = rules();
    let (no, yes) = ("credits < 1", "credits > 1");
    let (short, held) = ("build solar panel up to 90", "build solar panel up to 1");
    for (text, over) in [
        (format!("    if {yes}\n      {short}"), false),
        (format!("    if {yes}\n      {held}\n    else\n      {short}"), true),
        (format!("    if {no}\n      {short}\n    else\n      {held}"), true),
        (format!("    if {no}\n      {short}"), false),
        (format!("    if run = 1\n      {short}"), true),
        (format!("    if {no}\n      {held}\n    else if {no}\n      {short}\n    {held}"), false),
        (format!("    if {yes}\n      {held}\n    {short}"), false),
        (format!("    until done:\n      {short}"), false),
        (format!("    until done:\n      {held}"), true),
        (format!("    while {no}\n      {short}"), true),
        (format!("    while {yes}\n      {short}"), false),
    ] {
        let mut g = game(&r, 2);
        own(&mut g, "solar_panel", 1);
        assert_eq!(ends(&r, &mut g, &format!("until done:\n  if {no}\n{text}")), over, "{text}");
    }
    // A false `while` straight in the block counts neither way, as before.
    let mut g = game(&r, 2);
    assert!(ends(&r, &mut g, &format!("until done:\n  while {no}\n    {short}")));
}

#[test]
fn which_skipped_lines_have_a_goal() {
    let r = rules();
    let mut g = game(&r, 2);
    g.run.events.insert("research_lab_built".into(), 0);
    g.run.research.insert("basic_blueprints".into());
    g.run.enabled_panels.insert("research".into());
    own(&mut g, "solar_panel", 1);
    let skipped = |line: &str| format!("until done:\n  if credits < 1\n    {line}");
    let land = crate::modules::economy::land_owned(&g).floor_int();
    for (line, over) in [
        // No goal: neither way.
        ("5x sell cloud compute", true),
        ("build solar panel", true),
        ("buy land", true),
        ("run smelter 1", true),
        ("fund lunar cartography 0", true),
        ("idle", true),
        ("# a note", true),
        // A goal, met or not.
        ("build solar panel up to 1", true),
        ("build solar panel up to 2", false),
        ("research regolith processing", false),
        ("fund lunar cartography max", false),
        // 592: something to buy on sale; nothing that cheap.
        ("research cheapest", false),
        ("research cheapest below 100000", false),
        ("research cheapest below 1", true),
        // Locked: neither way.
        ("build fusion plant up to 1", true),
        ("research propellant synthesis", true),
    ] {
        assert_eq!(ends(&r, &mut g, &skipped(line)), over, "{line}");
    }
    assert!(ends(&r, &mut g, &skipped(&format!("buy land up to {}", land.max(1)))));
    assert!(!ends(&r, &mut g, &skipped("buy land up to 5000")));
    g.run.research.insert("regolith_processing".into());
    assert!(ends(&r, &mut g, &skipped("research regolith processing")), "researched");
    // A rank, its Fund command open, not held and held.
    g.run.research.insert("geopolitical_intelligence".into());
    g.run.enabled_panels.insert("ideology".into());
    let fund = "fund humanists up to rank 2";
    write(&r, &mut g, fund);
    let line = g.run.programs[0].entries[0].clone();
    assert_eq!(crate::modules::programs::locked(&r, &g, &line), None);
    assert!(!ends(&r, &mut g, &skipped(fund)));
    set_rank(&r, &mut g, "humanist", 3);
    assert!(ends(&r, &mut g, &skipped(fund)));
}

/// (569) A `set pads` line that has done what it can is done, short of its N or not. (592) Skipped, it is
/// a setting with no goal, pads to switch or not; the tint still says whether it would switch one.
#[test]
fn a_set_pads_line_short_of_its_count_is_done() {
    let r = rules();
    let mut g = game(&r, 2);
    play_ready(&mut g);
    for _ in 0..2 {
        stock(&r, &mut g, 80);
        r.apply(&mut g, &super::support::buy("launch_pad")).unwrap();
    }
    let skipped = |line: &str| format!("until done:\n  if credits < 1\n    {line}");
    for line in ["set pads helium-3 3", "set pads all 1"] {
        write(&r, &mut g, line);
        assert_eq!(r.view(&g).programs[0].targets_met[0], Some(false), "{line}: two pads could switch");
        assert!(ends(&r, &mut g, &skipped(line)), "{line}");
    }
    write(&r, &mut g, "until done:\n  set pads helium-3 3\nidle");
    stock(&r, &mut g, 80);
    r.advance(&mut g, 2);
    assert_eq!(at(&g), 2, "both pads switched: the block is over");
    for line in ["set pads helium-3 3", "set pads helium-3 0", "set pads all 1"] {
        assert!(ends(&r, &mut g, &skipped(line)), "{line}");
    }
}

/// (592) A `pick` an `if` skips holds the block until its row is picked, either part, its row reached or
/// not; locked, it counts neither way. It has no tint.
#[test]
fn a_skipped_pick_holds_the_block_until_its_row_is_picked() {
    let r = rules();
    let block = "until done:\n  if credits < 1\n    pick fringe dividends";
    let mut g = game(&r, 2);
    write(&r, &mut g, "pick fringe dividends");
    let line = g.run.programs[0].entries[0].clone();
    assert!(crate::modules::programs::locked(&r, &g, &line).is_some(), "no timeline yet");
    assert!(ends(&r, &mut g, block), "locked");

    let mut g = super::revealed(&r, 7);
    own_kept(&r, &mut g, LANGUAGE);
    assert_eq!(crate::modules::programs::locked(&r, &g, &line), None);
    let row = crate::content::content().earth_tech("fringe_first").unwrap();
    let parts: Vec<&str> = row.parts.iter().flatten().map(|p| p.id.as_str()).collect();
    assert_eq!(parts.len(), 2);
    assert!(!ends(&r, &mut g, block), "its row not reached");
    r.apply(&mut g, &crate::Action::Cheat { cheat: crate::Cheat::EarthTechRow { upgrade: row.id.clone() } }).unwrap();
    assert!(!ends(&r, &mut g, block), "reached, not picked");
    assert_eq!(r.view(&g).programs[0].targets_met[2], None);
    for part in parts {
        let mut g = g.clone();
        r.apply(&mut g, &crate::Action::EarthTechPick { upgrade: row.id.clone(), part: part.into() }).unwrap();
        assert!(ends(&r, &mut g, block), "{part} picked");
    }
}

/// (458) An edit that deletes the `else if` waiting to be checked ends its chain with no branch
/// run: the goals under the false branches above it count, so the block doesn't end on them.
#[test]
fn deleting_a_waiting_else_if_still_counts_the_goals_above_it() {
    let r = rules();
    let mut g = game(&r, 2);
    let text =
        "until done:\n  if credits < 1\n    build solar panel up to 90\n  else if credits < 2\n    idle\n  idle\nidle";
    write(&r, &mut g, text);
    stock(&r, &mut g, 80);
    r.advance(&mut g, 2);
    assert_eq!((at(&g), g.run.programs[0].else_if), (3, Some(3)), "the else if waits");
    let old = g.run.programs[0].entries.clone();
    let kept = [0u32, 1, 2, 5, 6];
    let edit = crate::Action::EditProgram {
        program: 0,
        entries: kept.iter().map(|&k| old[k as usize].clone()).collect(),
        from: kept.iter().map(|&k| Some(k)).collect(),
    };
    r.apply(&mut g, &edit).unwrap();
    for day in 0..8 {
        assert_ne!(at(&g), 4, "day {day}: the block ended with 90 panels unbuilt");
        stock(&r, &mut g, 80);
        r.advance(&mut g, 1);
        assert!(!matches!(outcomes(&g)[4], Some(O::Ran)), "day {day}: past the block");
    }
}

/// (458) A goal raised, a line added or the block put around lines already passed, in the middle
/// of a pass: that pass hasn't done the line, so the block goes round for it.
#[test]
fn an_edit_above_the_pointer_holds_the_block_for_another_pass() {
    let r = rules();
    // Paused on `idle` (line 2) with 2 panels owned and nothing left undone.
    let start = |text: &str| {
        let mut g = game(&r, 2);
        write(&r, &mut g, text);
        own(&mut g, "solar_panel", 2);
        for _ in 0..4 {
            if at(&g) == 2 {
                break;
            }
            stock(&r, &mut g, 80);
            r.advance(&mut g, 1);
        }
        assert_eq!((at(&g), own_panels(&g)), (2, 2));
        g
    };
    let edit = |g: &mut GameState, text: &str, from: &[Option<u32>]| {
        let entries = crate::program_text::parse(&r, g, text).entries;
        r.apply(g, &crate::Action::EditProgram { program: 0, entries, from: from.to_vec() }).unwrap();
    };
    let day = |g: &mut GameState| {
        stock(&r, g, 80);
        r.advance(g, 1);
    };
    // Plays on until a day ends with the pointer on `line`.
    let reach = |g: &mut GameState, line: u32| {
        for _ in 0..12 {
            if at(g) == line {
                return;
            }
            day(g);
        }
        panic!("line {line} not reached: {}", at(g));
    };
    let base = "until done:\n  build solar panel up to 2\n  idle\nretire";
    let old = [Some(0), Some(1), Some(2), Some(3)];

    let mut g = start(base);
    day(&mut g);
    assert_eq!(at(&g), 3, "with no edit the block ends");

    let mut g = start(base);
    edit(&mut g, &base.replace("to 2", "to 3"), &old);
    day(&mut g);
    assert_eq!(at(&g), 1, "the goal raised: round again");
    for _ in 0..8 {
        day(&mut g);
    }
    assert!(
        own_panels(&g) >= 3 || g.career.run_number > 2,
        "and ends once it is met: {} panels, line {}, {:?}",
        own_panels(&g),
        at(&g),
        outcomes(&g)
    );

    let mut g = start(base);
    let more = "until done:\n  build solar panel up to 2\n  build battery up to 5\n  idle\nretire";
    edit(&mut g, more, &[Some(0), Some(1), None, Some(2), Some(3)]);
    assert_eq!(at(&g), 3, "the pointer stays on its line");
    day(&mut g);
    assert_eq!(at(&g), 1, "a line added above: round again");

    // A note or a line below asks for nothing more.
    let mut g = start(base);
    let note = "until done:\n  build solar panel up to 2\n  # two\n  idle\nretire";
    edit(&mut g, note, &[Some(0), Some(1), None, Some(2), Some(3)]);
    day(&mut g);
    assert_eq!(at(&g), 4, "a note holds nothing");
    let mut g = start(base);
    let brk = "until done:\n  build solar panel up to 2\n  breakpoint\n  idle\nretire";
    edit(&mut g, brk, &[Some(0), Some(1), None, Some(2), Some(3)]);
    day(&mut g);
    assert_eq!(at(&g), 4, "nor a breakpoint");

    // A line dragged up from below the pointer hasn't run this pass.
    let mut g = start("until done:\n  idle\n  idle\n  build solar panel up to 3\nretire");
    let up = "until done:\n  idle\n  build solar panel up to 3\n  idle\nretire";
    edit(&mut g, up, &[Some(0), Some(1), Some(3), Some(2), Some(4)]);
    assert_eq!(at(&g), 3);
    day(&mut g);
    assert_eq!(at(&g), 1, "a line moved up: round again");
    // Nor one dragged in from a block above it, its own depth kept.
    let mut g = start("if credits < 0\n  build solar panel up to 3\nuntil done:\n  idle\n  idle\nretire");
    reach(&mut g, 4);
    let into = "if credits < 0\nuntil done:\n  idle\n  build solar panel up to 3\n  idle\nretire";
    edit(&mut g, into, &[Some(0), Some(2), Some(3), Some(1), Some(4), Some(5)]);
    assert_eq!(at(&g), 4);
    day(&mut g);
    assert_eq!(at(&g), 2, "a line moved into the block: round again");
    // A jumped line put under the branch that ran.
    let chain = "until done:\n  if credits >= 0\n    idle\n  else if credits < 0\n    build solar panel up to 3\n  idle\n  idle\nretire";
    let mut g = start(chain);
    reach(&mut g, 6);
    let joined = "until done:\n  if credits >= 0\n    idle\n    build solar panel up to 3\n  idle\n  idle\nretire";
    edit(&mut g, joined, &[Some(0), Some(1), Some(2), Some(4), Some(5), Some(6), Some(7)]);
    day(&mut g);
    assert_eq!(at(&g), 1, "it hasn't run under that branch: round again");
    // The whole block moved a level out asks for nothing.
    let mut g = start("if credits >= 0\n  until done:\n    idle\n    idle\nretire");
    reach(&mut g, 3);
    edit(
        &mut g,
        "if credits >= 0\nuntil done:\n  idle\n  idle\nretire",
        &[Some(0), Some(1), Some(2), Some(3), Some(4)],
    );
    day(&mut g);
    assert_eq!(at(&g), 4, "every line was done");

    // The block written around lines the pointer was already among.
    let mut g = start("idle\nbuild solar panel up to 2\nidle\nretire");
    edit(&mut g, "until done:\n  build solar panel up to 2\n  idle\nretire", &[None, Some(1), Some(2), Some(3)]);
    assert_eq!(at(&g), 2);
    day(&mut g);
    assert_eq!(at(&g), 1, "a new block starts with a whole pass");
}

fn own_panels(g: &GameState) -> u32 {
    g.owned("solar_panel")
}

/// Nothing carries over: a new run's block reads its own goals.
#[test]
fn a_new_run_starts_with_no_mark() {
    let r = rules();
    let mut g = super::revealed(&r, 1);
    g.career.flags.insert(crate::modules::programs::LOGIC_FLAG.into());
    super::open_if(&mut g);
    write(&r, &mut g, "until done:\n  if credits < 1\n    build solar panel up to 90\n  idle");
    stock(&r, &mut g, 80);
    r.advance(&mut g, 2);
    assert!(g.run.programs[0].unfinished.contains(&0));
    retire(&r, &mut g);
    assert!(g.run.programs.iter().all(|p| p.unfinished.is_empty()));
}

/// (458) A loop body's last line deleted under the pointer, or its count lowered to the days
/// done: the pointer leaves the line as a step does, so a pass not done, or a true `while`, goes
/// back to the body's first line, and a finished pass ends the block.
#[test]
fn the_last_line_of_a_loop_taken_from_under_the_pointer_goes_round() {
    let r = rules();
    // Three days in (the block line takes one), on the body's last line with a day of it done.
    let start = |text: &str| {
        let mut g = game(&r, 2);
        g.run.research.insert("geopolitical_intelligence".into());
        g.run.enabled_panels.insert("ideology".into());
        write(&r, &mut g, text);
        for _ in 0..3 {
            stock(&r, &mut g, 80);
            r.advance(&mut g, 1);
        }
        assert_eq!((at(&g), g.run.programs[0].step), (2, 1), "{text}");
        g
    };
    let edit = |g: &mut GameState, text: &str, from: &[Option<u32>]| {
        let entries = crate::program_text::parse(&r, g, text).entries;
        r.apply(g, &crate::Action::EditProgram { program: 0, entries, from: from.to_vec() }).unwrap();
        (at(g), g.run.programs[0].step)
    };
    let kept = [Some(0), Some(1), Some(2), Some(3)];
    let gone = [Some(0), Some(1), Some(3)];

    let undone = "until done:\n  build solar panel up to 90\n  3x sell cloud compute\nretire";
    let mut g = start(undone);
    assert_eq!(edit(&mut g, &undone.replace("3x", "1x"), &kept), (1, 0), "lowered: round again");
    let mut g = start(undone);
    assert_eq!(edit(&mut g, "until done:\n  build solar panel up to 90\nretire", &gone), (1, 0), "deleted: too");

    let done = "until done:\n  idle\n  3x idle\nretire";
    let mut g = start(done);
    assert_eq!(edit(&mut g, &done.replace("3x idle", "1x idle"), &kept), (3, 0), "a pass all done ends the block");
    // The goal raised in the same edit as the count lowered.
    let mut g = start(done);
    let both = "until done:\n  build solar panel up to 90\n  1x idle\nretire";
    assert_eq!(edit(&mut g, both, &[Some(0), None, Some(2), Some(3)]), (1, 0), "a new line above counts");

    let held = "while credits >= 0\n  idle\n  3x idle\nretire";
    let mut g = start(held);
    assert_eq!(edit(&mut g, "while credits >= 0\n  idle\nretire", &gone), (1, 0), "a true while goes round");
    let mut g = start(held);
    assert_eq!(edit(&mut g, "while credits < 0\n  idle\nretire", &gone), (2, 0), "a false one ends");
    // The program's last line: round to the body, not to the top.
    let mut g = start("while credits >= 0\n  idle\n  3x idle");
    assert_eq!(edit(&mut g, "while credits >= 0\n  idle", &gone[..2]), (1, 0));
    assert!(!g.run.programs[0].results.stale, "the pass goes on");

    // The whole body deleted: an empty `while` waits on its own line, an empty block is done, and
    // the pointer never stands past the program's end.
    let mut g = start(held);
    assert_eq!(edit(&mut g, "while credits >= 0\nretire", &[Some(0), Some(3)]), (0, 0), "it still holds");
    let mut g = start("while credits >= 0\n  idle\n  3x idle");
    assert_eq!(edit(&mut g, "while credits >= 0", &[Some(0)]), (0, 0));
    r.advance(&mut g, 2);
    let mut g = start(undone);
    assert_eq!(edit(&mut g, "until done:\nretire", &[Some(0), Some(3)]), (1, 0), "nothing left to do");
    let mut g = start("until done:\n  build solar panel up to 90\n  3x idle");
    assert_eq!(edit(&mut g, "until done:", &[Some(0)]), (0, 0));
    r.advance(&mut g, 2);
    let mut g = start(done);
    assert_eq!(edit(&mut g, "", &[]), (0, 0), "no line left at all");
    r.advance(&mut g, 2);

    // A goal the edit gives the line itself, its count lowered to the days done.
    let mut g = start("until done:\n  idle\n  3x fund humanists\nretire");
    let ranked = "until done:\n  idle\n  fund humanists up to rank 5\nretire";
    assert_eq!(edit(&mut g, ranked, &kept), (1, 0), "rank 5 is still to reach");
}
