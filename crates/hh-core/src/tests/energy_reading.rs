//! (614) A program's `energy` leaves out what the upkeep-free buildings made that morning
//! (docs/rules/programs-readings.md), and the note beside an `if` or `while` says what it read
//! (docs/rules/programs-results.md, *What it read*).

use super::support::{assign, own, write};
use super::{act_2_lines_open, f, outcomes, rules, set};
use crate::modules::{atlas, economy, programs};
use crate::said::Said;
use crate::state::{AtlasEffect, GameState, LineOutcome as O, Named, Reading, VarValue};
use crate::{Action, Fx, Rules};

/// Matt's base (Dec 30): 11 Solar Panels, 26 energy as the day ends, `text` on one processor.
fn base(r: &Rules, text: &str) -> GameState {
    let mut g = act_2_lines_open(r);
    own(&mut g, "solar_panel", 11);
    own(&mut g, "battery", 3);
    assign(r, &mut g, 0, 1);
    write(r, &mut g, text);
    set(&mut g, "credits", "1000");
    set(&mut g, "energy", "26");
    g
}

/// The note beside program A's line `line`: what it read, a phrase a clause.
fn note(r: &Rules, g: &GameState, line: usize) -> Vec<String> {
    r.view(g).programs[0].says[line].as_ref().expect("a line").read.iter().map(Said::plain).collect()
}

fn number(g: &GameState, name: &str) -> Fx {
    match g.run.variables[name] {
        VarValue::Number(v) => v,
        ref v => panic!("{v:?}"),
    }
}

#[test]
fn an_if_on_low_energy_fires_with_eleven_solar_panels() {
    let r = rules();
    let mut g = base(&r, "if energy < 80:\n  buy ice\nidle");
    let made = economy::as_produced(&r, &g, "energy", f("77"));
    assert!(f("26") + made > f("80"), "the morning's energy alone would pass 80: {made}");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::True));
    assert_eq!(note(&r, &g, 0), ["energy was 26"]);
    let ice = g.amount("ice");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[1], Some(O::Ran));
    assert!(g.amount("ice") > ice);
}

/// Matt's own body: Buy Energy buys while the cap (his 250) has room over the morning's energy, and has nothing
/// to buy at a cap the morning fills.
#[test]
fn buy_energy_under_it_needs_room_over_the_mornings_energy() {
    let r = rules();
    let buys = |batteries: u32| {
        let mut g = base(&r, "if energy < 80:\n  4 x buy energy\nidle");
        own(&mut g, "battery", batteries);
        g.career.flags.insert("buy_energy".into());
        r.advance(&mut g, 1);
        set(&mut g, "energy", "26");
        let credits = g.amount("credits");
        r.advance(&mut g, 1);
        (outcomes(&g)[0], outcomes(&g)[1], g.amount("credits") < credits)
    };
    assert_eq!(buys(3).1, Some(O::Ran));
    assert!(buys(3).2, "it paid");
    assert!(!buys(0).2, "nothing to buy");
}

/// A variable that holds Energy reads as the panel writes it.
#[test]
fn a_variable_holding_energy_is_noted_as_the_panel_writes_it() {
    let r = rules();
    let mut g = base(&r, "idle");
    super::support::var(&r, &mut g, "HELD", Fx::ZERO);
    write(&r, &mut g, "if HELD < 80:\n  idle\nidle");
    g.run.variables.insert("HELD".into(), VarValue::Named(Named::Resource("energy".into())));
    set(&mut g, "energy", "26.97");
    r.advance(&mut g, 1);
    // `Fill::Stock` is the panel's writing (web/scripts/unit/programText.mjs: 26.9).
    let said = format!("{:?}", r.view(&g).programs[0].says[0].as_ref().unwrap().read);
    assert!(said.contains("Stock(") && !said.contains("Amount("), "{said}");
}

/// `energy %` and `X = energy` read the same, and between days everything reads the stock itself.
#[test]
fn every_reading_of_energy_is_the_panels() {
    let r = rules();
    let mut g = base(&r, "idle");
    super::support::var(&r, &mut g, "HELD", Fx::ZERO);
    write(&r, &mut g, "HELD = energy\nif energy < 50%:\n  idle");
    set(&mut g, "energy", "26");
    r.advance(&mut g, 1);
    assert_eq!(number(&g, "HELD"), f("26"));
    let shown = g.amount("energy");
    let cap = economy::cap(&r, &g, "energy").unwrap();
    r.advance(&mut g, 1);
    let percent = crate::program_text::number(shown / cap * f("100"));
    assert_eq!(note(&r, &g, 1), [format!("energy was {percent}")]);
    assert_eq!(g.run.today.morning_energy, Fx::ZERO);
    let now = programs::reading(&r, &g, &Reading::Amount { resource: "energy".into() });
    assert_eq!(now, Some(g.amount("energy")));
}

/// Through the day it falls as programs spend energy and rises as they buy it; what they can spend
/// is the morning's energy too, and the reading stops at 0.
#[test]
fn the_reading_moves_with_what_programs_spend_and_buy() {
    let r = rules();
    let read = |held: &str, morning: &str| {
        let mut g = base(&r, "idle");
        set(&mut g, "energy", held);
        g.run.today.morning_energy = f(morning);
        programs::reading(&r, &g, &Reading::Amount { resource: "energy".into() }).unwrap()
    };
    assert_eq!(read("103", "77"), f("26"));
    assert_eq!(read("90", "77"), f("13"), "13 spent");
    assert_eq!(read("111", "77"), f("34"), "8 bought");
    assert_eq!(read("50", "77"), Fx::ZERO, "into the morning's energy: never below 0");

    // Program A sells compute on energy it reads as 1; B, after it, reads 0.
    let mut g = base(&r, "sell cloud compute");
    super::support::var(&r, &mut g, "HELD", f("9"));
    let lines = super::support::lines(&r, &g, "HELD = energy");
    crate::modules::programs::set_program(&r, &mut g, 1, &lines).unwrap();
    own(&mut g, "data_center", 4);
    assign(&r, &mut g, 1, 1);
    set(&mut g, "energy", "1");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Ran), "the morning's energy is there to spend");
    assert_eq!(number(&g, "HELD"), Fx::ZERO);
}

/// Grid disruption drains the morning's energy, not what the panel showed.
#[test]
fn grid_disruption_leaves_the_reading_alone() {
    let r = rules();
    let mut g = base(&r, "if energy < 80:\n  idle\nidle");
    let effect = AtlasEffect { peak: f("0.6"), full: f("0.6"), left: 100, days: 100 };
    g.career.atlas.effects.insert(atlas::GRID_DISRUPTION.into(), effect);
    r.advance(&mut g, 1);
    assert_eq!(note(&r, &g, 0), ["energy was 26"]);
}

/// Every clause says its value, the second's too when the first decides; a yes-or-no one has none.
#[test]
fn the_note_says_what_each_clause_read() {
    let r = rules();
    let read = |text: &str| {
        let mut g = base(&r, text);
        r.advance(&mut g, 1);
        note(&r, &g, 0)
    };
    assert_eq!(read("if energy > 80 and credits < 40:\n  idle"), ["energy was 26", "credits were 1000"]);
    assert_eq!(read("if energy < 80 or free land < 1:\n  idle").len(), 2);
    assert_eq!(read("if programming researched and energy < 80:\n  idle"), ["energy was 26"]);
    assert_eq!(read("if programming researched:\n  idle"), [""; 0]);
    assert_eq!(read("if run day % 4 = 1:\n  idle"), ["run day % 4 was 1"]);
    assert_eq!(read("while energy > 80:\n  idle"), ["energy was 26"]);
    assert_eq!(read("idle"), [""; 0]);
}

/// A `while` checked again as its body ends says that check. The note stays while the program is
/// elsewhere, moves with its line, and goes with an edit to it, a restart and a reload.
#[test]
fn the_note_is_the_last_checks_until_the_line_changes() {
    let r = rules();
    let text = "while credits > 500:\n  idle\nidle\nidle";
    let mut g = base(&r, text);
    r.advance(&mut g, 1);
    assert_eq!(note(&r, &g, 0), ["credits were 1000"]);
    set(&mut g, "credits", "700");
    r.advance(&mut g, 1);
    assert_eq!(note(&r, &g, 0), ["credits were 701"], "still true, checked again (Idle gave 1)");
    set(&mut g, "credits", "90");
    r.advance(&mut g, 1);
    assert_eq!(note(&r, &g, 0), ["credits were 91"], "it ended");
    set(&mut g, "credits", "80");
    r.advance(&mut g, 1);
    assert_eq!(note(&r, &g, 0), ["credits were 91"], "not checked today");

    let edit = |g: &mut GameState, text: &str, from: &[Option<u32>]| {
        let entries = super::support::lines(&r, g, text);
        programs::edit_program(&r, g, 0, &entries, from).unwrap();
    };
    let mut moved = g.clone();
    edit(&mut moved, &format!("idle\n{text}"), &[None, Some(0), Some(1), Some(2), Some(3)]);
    assert_eq!(note(&r, &moved, 1), ["credits were 91"]);
    let mut changed = g.clone();
    edit(&mut changed, &text.replace("500", "600"), &[Some(0), Some(1), Some(2), Some(3)]);
    assert_eq!(note(&r, &changed, 0), [""; 0]);
    let mut back = GameState::from_json(&g.to_json()).unwrap();
    economy::refresh(&mut back);
    assert_eq!(note(&r, &back, 0), [""; 0]);
    r.apply(&mut g, &Action::RestartProgram { program: 0 }).unwrap();
    assert_eq!(note(&r, &g, 0), [""; 0]);
}
