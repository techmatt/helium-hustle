//! (456) Goals an `if` skips hold the `until done:` block around it
//! (docs/rules/programs-blocks.md, *Until done*).

use super::support::{at, own, put_ok, retire};
use super::{logic_open, open_meta, outcomes, rules, set, set_rank};
use crate::state::{GameState, LineOutcome as O, Op};
use crate::Rules;

/// Sets program 0 to `text`, every line of which must read.
fn write(r: &Rules, g: &mut GameState, text: &str) {
    let p = crate::program_text::parse(r, g, text);
    let unread = p.entries.iter().find(|e| matches!(e.op, Op::Unparsed { .. }));
    assert!(unread.is_none(), "{unread:?}");
    put_ok(r, g, p.entries);
}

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
    let mut g = logic_open(r);
    open_meta(&mut g);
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
    set pads helium-3 up to 1
    research regolith processing
idle";

#[test]
fn matts_block_loops_while_energy_is_short_and_ends_once_all_is_built() {
    let r = rules();
    let mut g = logic_open(&r);
    g.run.events.insert("research_lab_built".into(), 0);
    g.run.research.insert("basic_blueprints".into());
    // Past First Shipment, which holds every pad to titanium.
    for q in ["qsmelting", "qfirst_shipment"] {
        g.career.completed_quests.insert(q.into());
    }
    own(&mut g, "solar_panel", 6);
    own(&mut g, "storage_depot", 4);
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
    own(&mut g, "solar_panel", 1);
    let skipped = |line: &str| format!("until done:\n  if credits < 1\n    {line}");
    let land = crate::modules::economy::land_owned(&g).floor_int();
    for (line, over) in [
        // No goal: neither way.
        ("5x sell cloud compute", true),
        ("build solar panel", true),
        ("buy land", true),
        ("research cheapest", true),
        ("run smelter 1", true),
        ("fund lunar cartography 0", true),
        ("idle", true),
        ("# a note", true),
        // A goal, met or not.
        ("build solar panel up to 1", true),
        ("build solar panel up to 2", false),
        ("research regolith processing", false),
        ("fund lunar cartography max", false),
        ("set pads helium-3 up to 2", false),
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

/// A `set pads ... up to N` line that ran but leaves fewer than N pads isn't done, as the
/// same line skipped isn't.
#[test]
fn a_set_pads_line_short_of_its_count_is_not_done() {
    let r = rules();
    let mut g = game(&r, 2);
    g.run.research.insert("basic_blueprints".into());
    own(&mut g, "storage_depot", 4);
    for _ in 0..2 {
        stock(&r, &mut g, 80);
        r.apply(&mut g, &super::support::buy("launch_pad")).unwrap();
    }
    write(&r, &mut g, "until done:\n  set pads helium-3 up to 3\nidle");
    stock(&r, &mut g, 80);
    r.advance(&mut g, 2);
    assert_eq!(outcomes(&g)[1], Some(O::Ran), "two pads pointed");
    assert_eq!(at(&g), 1, "of three: round again");
    assert!(ends(&r, &mut g, "until done:\n  set pads helium-3 up to 2"));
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
