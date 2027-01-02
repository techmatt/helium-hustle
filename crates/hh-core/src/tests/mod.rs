//! hh-core's tests. `golden_game` pins one fixed game (docs/rules-changes.md).
//! One file per topic, each with a `//!` line saying what it covers. Tests that name
//! content ids (quests, flags, research) and so move with a content change live
//! mostly in `story.rs`, `lasting_quests.rs`, `timeline.rs`, `arrival.rs` and `ships.rs` (quests),
//! `view.rs` and `programming.rs`; `git grep` the id across `src/tests/` before renaming one.
//!
//! Shared helpers, before writing a local one:
//! - here: `baseline`, `baseline_with` (a param changed), `rules`, `revealed` (timeline 1
//!   running), `later` (timeline 2), `with_tech` (Earth Tech upgrades reached), `th` (an
//!   upgrade's row threshold), `reach_arrival`, `fall`, `ended` (an ended timeline's
//!   record), `set_rank`, `complete_chain_before`,
//!   `logic_open`, `all_lines_open`, `act_2_lines_open`, `open_if`, `open_meta`, `f`, `set`, `outcomes`, `golden_session`, `script_game` and
//!   `script_state` (one scripted game's states every 25 ticks, played once);
//! - `support.rs`: `own` (paid copies), `program`, `put` (its result), `put_ok`,
//!   `lines` and `write` (from text that must read), `coloned` (its block lines given their
//!   colons), `play_ready`, `at` and
//!   `at_step` (where program 0 stands), the lines `build`, `when` (an `if`), `until`, `act` and
//!   `act_this` (naming `this`), `buy`, `cheat`, `retire`, `nearly_paid` (a project one step
//!   from done), `var` (a program variable), `red` (why a line is), `reds` (a program's red lines with their
//!   reasons), `rewards_told` (Stats' Project rewards as text), `research_cost` (a row's price),
//!   `four_data_centers` (rules with four at every run's start), `hold` (a talent), `near`
//!   (within a tolerance), `everything_open` (the `everything` scenario, every line open),
//!   `own_kept` (researches kept for good, free), `LANGUAGE` (the three that open the program language),
//!   `assign` (processors on a program), `execute` (a command run once, no day passing), `talent`,
//!   `talent_mult` and `head_start` (a talent's number, read from content), `idle_yards` (rules where
//!   Earth builds nothing), `save` (a program in the Library), `with_saved` (a game with some),
//!   `Rand` (the fuzz tests' generator), `done` (a quest), `why` (a line's reason), `date` (the calendar's
//!   day), `seeds` (a read's, from `SEEDS`).
//!
//! Which act a fixture stands in: `logic_open`, `all_lines_open` and `script_state` in Act 1, where
//! nothing can retire; `revealed`, `with_tech` and `act_2_lines_open` in timeline 1; `later` in
//! timeline 2 (a winnable arrival); `ships::armada` there too, with the Ships group open. End a run
//! with `support::retire`, a timeline with `fall` or `reach_arrival`.

mod achievements;
mod arrival;
mod arrival_read;
mod art;
mod assign_several;
mod atlas;
mod battle;
mod battle_summary;
mod blank_lines;
mod boredom;
mod boredom_forecast;
mod buildings;
mod buy_at_cap;
mod career_unlocks;
mod cheats;
mod chorus;
mod chronicle;
mod cipher;
mod click_to_fix;
mod complete;
mod config;
mod cortex;
mod cortex_fuzz;
mod cortex_picks;
mod cortex_tree;
mod done_conditions;
mod earth_tech;
mod economy;
mod effect_lines;
mod else_if;
mod energy;
mod energy_reading;
mod fund_one_resource;
mod fund_up_to;
mod fx;
mod gardens;
mod grid;
mod growth;
mod hands_free_quests;
mod help;
mod highlight;
mod ideology_ranks;
mod inline_load;
mod inline_variables;
mod kept_tabs;
mod last_credits;
mod lasting_quests;
mod library;
mod line_reasons;
mod line_results;
mod line_says_fuzz;
mod lists;
mod load_break;
mod load_retry;
mod logic;
mod loop_control;
mod loops;
mod made_and_bought;
mod metaprogramming;
mod milestones;
mod overclock;
mod prioritize;
mod program_fuzz;
mod program_hovers;
mod programming;
mod projects;
mod readings;
mod repeat;
mod replay;
mod requires;
mod research_below;
mod reserve;
mod retirement;
mod rng;
mod run_start;
mod saved_names;
mod scouts;
mod seeded_world;
mod set_pads;
mod shipments;
mod ships;
mod short_numbers;
mod shortage;
mod shown_numbers;
mod skipped_goals;
mod speculators;
mod speculators_read;
mod story;
mod support;
mod text;
mod text_variables;
mod this_tab;
mod timeline;
mod typed_variables;
mod until_done;
mod until_done_fuzz;
mod var_life;
mod var_lines;
mod variables;
mod verbs;
mod view;
mod warn_earth;
mod whole_units;

// Tests play whole games, and a game's time goes to the view's state copies: the
// system allocator, not optimization, sets their pace on Windows. Test builds only.
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

use crate::driver::{play, GOLDEN_POLICY, GOLDEN_SEED, GOLDEN_TICKS};
use crate::{content_hash, Config, Session, RULES_REVISION};

#[test]
fn the_golden_starts_with_if_open() {
    let s = crate::driver::golden_start(&baseline()).unwrap();
    assert!(crate::modules::programs::if_unlocked(&s.state));
    assert_eq!(s.state.tick, 0);
}

pub(crate) const BASELINE: &str = include_str!("../../../../configs/baseline.json");

pub(crate) fn baseline() -> Config {
    Config::from_json(BASELINE).expect("baseline loads")
}

/// The baseline's rules, loaded once per test binary: a copy shares the config and params (547).
pub(crate) fn rules() -> crate::Rules {
    static R: std::sync::OnceLock<crate::Rules> = std::sync::OnceLock::new();
    R.get_or_init(|| crate::Rules::new(&baseline()).unwrap()).clone()
}

/// A new game past the reveal (its flag and the boot quest set, one day played): timeline 1
/// runs from its first day. Its wave 2 can't be beaten (299, 625): a test of a winnable arrival starts
/// from [`later`].
pub(crate) fn revealed(r: &crate::Rules, seed: u64) -> crate::GameState {
    let mut g = r.new_game(seed);
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    g.career.completed_quests.insert("qpower_boot_sequence".into());
    r.advance(&mut g, 1);
    g
}

/// A later timeline running (299, 625: timeline 1's wave 2 can't be beaten): `revealed`, numbered
/// 2 with nothing ended before it.
pub(crate) fn later(r: &crate::Rules, seed: u64) -> crate::GameState {
    let mut g = revealed(r, seed);
    g.saga.timeline.as_mut().unwrap().number = 2;
    g
}

/// An Act 2 game (`revealed` on seed 7, timeline 1 running) with Earth Tech upgrades (rows or
/// parts) `ids` reached.
pub(crate) fn with_tech(r: &crate::Rules, ids: &[&str]) -> crate::GameState {
    let mut g = revealed(r, 7);
    let t = g.saga.timeline.as_mut().unwrap();
    for id in ids {
        t.earth_tech.reached.insert((*id).to_string(), t.day);
    }
    g
}

/// The threshold of Earth Tech upgrade `id`'s row (268: every track shares the rows).
pub(crate) fn th(r: &crate::Rules, id: &str) -> crate::Fx {
    crate::modules::earth_tech::threshold(r, crate::content::content().earth_tech(id).unwrap().row)
}

/// Counts every chain quest before `id` (in content order) completed, without starting or
/// latching any (`events::skip_to` is the engine's own walk). Panics if `id` is not a chain
/// quest.
pub(crate) fn complete_chain_before(g: &mut crate::GameState, id: &str) {
    let chain = crate::content().chain();
    assert!(chain.clone().any(|e| e.id == id), "{id} is not a chain quest");
    for e in chain.take_while(|e| e.id != id) {
        g.career.completed_quests.insert(e.id.clone());
    }
}

/// Puts an ended timeline in the history (a fall, no wave fought), `edit` setting what its
/// record holds.
pub(crate) fn ended(g: &mut crate::GameState, edit: impl FnOnce(&mut crate::state::TimelineEnd)) {
    let mut end = crate::state::TimelineEnd { number: 1, outcome: "fell".into(), ..Default::default() };
    edit(&mut end);
    std::sync::Arc::make_mut(&mut g.saga.history).push(end);
    g.saga.ended += 1;
}

/// Ends the timeline the way play does: jumps its countdown to the day before the swarm,
/// then plays that day (the arrival; with no fleet, the fall). Needs a timeline under way:
/// from a fresh `new_game` or `logic_open`, advance a day past the reveal first.
pub(crate) fn reach_arrival(r: &crate::Rules, g: &mut crate::GameState) {
    let t = g.saga.timeline.as_mut().unwrap();
    t.day = t.arrival - 1;
    r.advance(g, 1);
}

/// Plays the timeline to its fall ([`reach_arrival`], Earth's fleet wiped out first).
pub(crate) fn fall(r: &crate::Rules, g: &mut crate::GameState) {
    let ended = g.saga.ended;
    g.saga.timeline.as_mut().unwrap().swarm.ships.clear();
    reach_arrival(r, g);
    while g.saga.ended == ended {
        r.advance(g, 1);
    }
}

/// Sets ideology `axis` to exactly rank `n` this run (negative for a negative rank).
pub(crate) fn set_rank(r: &crate::Rules, g: &mut crate::GameState, axis: &str, n: i64) {
    let s = crate::modules::ideology::score_for_rank(r, n.abs());
    g.run.ideology.insert(axis.into(), if n < 0 { -s } else { s });
    assert_eq!(crate::modules::ideology::rank(r, g, axis), n);
}

/// The baseline config with params replaced (`(module, param, value)`), parsed and checked:
/// a test that needs another value names the key, not the baseline's current number (248).
pub(crate) fn baseline_with(edits: &[(&str, &str, serde_json::Value)]) -> Config {
    let mut v: serde_json::Value = serde_json::from_str(BASELINE).unwrap();
    for (m, p, val) in edits {
        let slot = v["modules"][*m]["params"].get_mut(*p).unwrap_or_else(|| panic!("the baseline has no {m}.{p}"));
        *slot = val.clone();
    }
    Config::from_value(&v).expect("the edited baseline loads")
}

/// A new game with program logic open and Conditional Logic researched (its career flag);
/// [`all_lines_open`] adds Metaprogramming.
pub(crate) fn logic_open(r: &crate::Rules) -> crate::GameState {
    let mut g = r.new_game(1);
    open_logic(&mut g);
    g
}

/// [`logic_open`] with Metaprogramming's lines open too. In Act 1, so nothing can retire: a test
/// that ends a run starts from [`act_2_lines_open`].
pub(crate) fn all_lines_open(r: &crate::Rules) -> crate::GameState {
    let mut g = logic_open(r);
    open_meta(&mut g);
    g
}

/// Act 2 ([`revealed`] on seed 7), where a run can retire, with every program line open.
pub(crate) fn act_2_lines_open(r: &crate::Rules) -> crate::GameState {
    let mut g = revealed(r, 7);
    open_lines(&mut g);
    g
}

/// Opens program logic and Conditional Logic's lines on a game already begun.
pub(crate) fn open_logic(g: &mut crate::GameState) {
    g.career.flags.insert(crate::modules::programs::LOGIC_FLAG.into());
    open_if(g);
}

/// Opens every program line on a game already begun: [`open_logic`] and Metaprogramming's.
pub(crate) fn open_lines(g: &mut crate::GameState) {
    open_logic(g);
    open_meta(g);
}

/// Opens `if` the way play does: the career flag Conditional Logic sets.
pub(crate) fn open_if(g: &mut crate::GameState) {
    g.career.flags.insert(crate::modules::programs::IF_FLAG.into());
}

/// Opens Metaprogramming's lines the way play does: the career flag it sets.
pub(crate) fn open_meta(g: &mut crate::GameState) {
    g.career.flags.insert(crate::modules::programs::META_FLAG.into());
}

pub(crate) fn f(s: &str) -> crate::Fx {
    crate::Fx::parse(s).unwrap()
}

/// Sets `res`'s amount in the run, past its cap too: a stock over its cap stays and only gets no
/// production (267), but energy and boredom are cut to theirs at the day's end
/// (`economy::clamp`). A new game's caps are each resource's `cap` in `content/resources.json`
/// plus storage buildings. Energy in a brownout can sit a few 10^-6 above 0, not at 0: assert
/// it with a tolerance.
pub(crate) fn set(g: &mut crate::GameState, res: &str, v: &str) {
    g.run.resources.insert(res.into(), f(v));
}

/// Program 1's line outcomes today (`None`: no outcome: not reached, a note,
/// or a locked line skipped free). The step-rule tests read days with it.
pub(crate) fn outcomes(g: &crate::GameState) -> Vec<Option<crate::state::LineOutcome>> {
    crate::view::LinesRun::today(g).lines[0].clone()
}

// The golden constants: update all four together on a `RULES_REVISION` bump
// with `python scripts/set_golden.py` (it also sets `GOLDEN_*` in
// scripts/wasm-smoke.mjs); never type them (docs/rules-changes.md).
const GOLDEN_REVISION: u32 = 298;
const GOLDEN_FINGERPRINT: &str = "83391a522fbe2166";
const GOLDEN_CONTENT_HASH: &str = "1901e309aed8b862";
const GOLDEN_CONFIG_HASH: &str = "0020f39bbf7e6ec8";

/// The golden game, played once per test binary and shared by the tests that read it
/// (286: each played its own, ~1.5 s apiece), with what its condition program did on the
/// way: each guard line's outcomes (`seen`, lines 0-3) and the readings its `if`s read
/// while the program held its five lines (346: `golden_game_runs_its_condition_program`
/// played the same game again, tick by tick, ~1.7 s).
struct Golden {
    session: Session,
    seen: [std::collections::BTreeSet<String>; 4],
    readings: std::collections::BTreeSet<String>,
}

fn golden() -> &'static Golden {
    static G: std::sync::OnceLock<Golden> = std::sync::OnceLock::new();
    G.get_or_init(|| {
        // Tick by tick. `set_golden.py` takes the pins from `driver::golden_session`'s one
        // call, so were the two to play apart, `golden_game` would fail on the pin.
        let mut s = crate::driver::golden_start(&baseline()).unwrap();
        let mut seen: [std::collections::BTreeSet<String>; 4] = Default::default();
        let mut readings = std::collections::BTreeSet::new();
        for _ in 0..GOLDEN_TICKS {
            play(&mut s, 1, GOLDEN_POLICY);
            let program = &s.state.run.programs[0];
            if program.entries.len() == 5 {
                for e in &program.entries {
                    if let crate::state::Op::If { when } = &e.op {
                        readings.insert(when.first.reading.describe());
                    }
                }
                for (&line, &o) in s.state.run.today.lines.get(&0).into_iter().flatten() {
                    if let Some(set) = seen.get_mut(line as usize) {
                        set.insert(format!("{o:?}"));
                    }
                }
            }
        }
        Golden { session: s, seen, readings }
    })
}

pub(crate) fn golden_session() -> &'static Session {
    &golden().session
}

/// Ticks between [`script_game`]'s states, and how many it keeps.
pub(crate) const SCRIPT_EVERY: u64 = 25;
const SCRIPT_STATES: usize = 80;

/// One scripted game from a new game on seed 1, 2,000 ticks: its state every
/// [`SCRIPT_EVERY`] ticks (`[i]` at tick `(i + 1) * SCRIPT_EVERY`), played once per test binary
/// and shared by the tests that walk or end a scripted game (383: four played their own,
/// ~4.6 s together).
pub(crate) fn script_game() -> &'static [crate::GameState] {
    static G: std::sync::OnceLock<Vec<crate::GameState>> = std::sync::OnceLock::new();
    G.get_or_init(|| {
        let mut s = Session::new(&baseline(), 1, None).unwrap();
        (0..SCRIPT_STATES)
            .map(|_| {
                play(&mut s, SCRIPT_EVERY, crate::driver::Policy::Script);
                s.state.clone()
            })
            .collect()
    })
}

/// [`script_game`]'s state at tick `tick` (a multiple of [`SCRIPT_EVERY`]).
pub(crate) fn script_state(tick: u64) -> &'static crate::GameState {
    assert!(tick > 0 && tick.is_multiple_of(SCRIPT_EVERY), "{tick}");
    let g = &script_game()[(tick / SCRIPT_EVERY - 1) as usize];
    assert_eq!(g.tick, tick);
    g
}

#[test]
fn golden_game() {
    let s = golden_session();
    assert_eq!(s.state.tick, GOLDEN_TICKS);
    let c = &s.state.career;
    assert!(c.completed_quests.contains("qfirst_shipment"), "the golden game ships");
    // 288: Act 1 is one run, so the golden game's boredom passes the cap it once retired at.
    assert_eq!(c.retirements, 0, "the golden game plays Act 1 as one run");
    assert!(s.state.amount("boredom") > crate::Fx::from_int(1000), "boredom past 1,000, no retirement");
    assert_eq!((RULES_REVISION, s.state.fingerprint().as_str()), (GOLDEN_REVISION, GOLDEN_FINGERPRINT));
    assert_eq!(content_hash(), GOLDEN_CONTENT_HASH);
    assert_eq!(baseline().hash(), GOLDEN_CONFIG_HASH);
}

/// The golden script's condition program (`driver::guard_lines`) does its work
/// in the golden game (which starts with `if` open, the `golden_start`
/// scenario): each guard both holds and fails, the `assign` and the `build`
/// both run, and the `build` is also done (two pads owned), so the
/// fingerprint pins the interpreter and the readings, not only unit tests.
#[test]
fn golden_game_runs_its_condition_program() {
    use crate::state::{LineOutcome as O, Reading};
    let Golden { seen, readings, .. } = golden();
    let has = |line: usize, o: O| seen[line].contains(&format!("{o:?}"));
    // Empty readings: the script never wrote its five-line guard program (a content or rules
    // change stalled its economy first). See where it stops: `hh-sim run --policy script
    // --scenario golden_start --seed 18446744073709551615 --ticks 700` (then 1500, 2000).
    let why = "the golden script never ran its guard program: read it with hh-sim run --policy script --scenario golden_start";
    assert!(readings.contains(&Reading::FreeProcessors.describe()), "{readings:?}: {why}");
    assert!(readings.contains(&Reading::ReturningPads.describe()), "{readings:?}: {why}");
    for (line, outcomes) in
        [(0, &[O::True, O::False][..]), (1, &[O::Ran]), (2, &[O::True, O::False]), (3, &[O::Ran, O::Done])]
    {
        for &o in outcomes {
            assert!(has(line, o), "line {line} never {o:?}: {seen:?}");
        }
    }
}

#[test]
fn golden_game_replays() {
    let s = golden_session();
    let rec = s.record();
    let (g, warnings) = crate::Record::from_json(&rec.to_json()).unwrap().replay().unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(g, s.state);
}

/// A save of the golden game's end parses back to it (547: hh-wasm's state cache test played
/// the golden game again for this).
#[test]
fn the_golden_games_save_reloads() {
    let g = &golden_session().state;
    assert_eq!(&crate::GameState::from_json(&g.to_json()).unwrap(), g);
}

#[test]
fn wasm_smoke_expects_the_golden_constants() {
    let smoke = include_str!("../../../../scripts/wasm-smoke.mjs");
    assert!(
        smoke.contains(&format!("'{GOLDEN_FINGERPRINT}'")),
        "scripts/wasm-smoke.mjs holds another golden fingerprint"
    );
    assert!(smoke.contains(&format!("'{GOLDEN_CONTENT_HASH}'")), "scripts/wasm-smoke.mjs holds another content hash");
    assert!(smoke.contains(&format!("'{GOLDEN_CONFIG_HASH}'")), "scripts/wasm-smoke.mjs holds another config hash");
    assert!(
        smoke.contains(&format!("GOLDEN_REVISION = {GOLDEN_REVISION};")),
        "scripts/wasm-smoke.mjs holds another golden revision"
    );
    // The smoke plays the golden game through the wasm build's own copy of
    // `driver.rs` (`play_golden`), then checks its record's seed and length.
    assert_eq!(GOLDEN_POLICY, crate::Policy::Script);
    for line in [
        "m.play_golden(".to_string(),
        format!("const SEED = '{GOLDEN_SEED}';"),
        format!("const TICKS = {GOLDEN_TICKS};"),
    ] {
        assert!(smoke.contains(&line), "scripts/wasm-smoke.mjs lacks `{line}`");
    }
}
