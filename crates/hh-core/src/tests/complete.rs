//! (461) The Text mode's gray completion (`program_text::complete`).

use super::support::{everything_open, var};
use super::{f, logic_open, rules};
use crate::program_text::{complete, instructions};
use crate::state::{Entry, GameState};
use crate::{Action, Rules};

/// Line `line` of `text` once Tab takes its completion; `None` with none showing.
pub(super) fn tab_at(r: &Rules, g: &GameState, text: &str, line: usize) -> Option<String> {
    let c = complete(r, g, text, line)?;
    let typed = text.split('\n').nth(line).unwrap();
    assert!(!c.show.trim().is_empty(), "{text:?}: {c:?}");
    let kept = typed.encode_utf16().count() - c.back;
    let kept = String::from_utf16(&typed.encode_utf16().take(kept).collect::<Vec<_>>()).unwrap();
    let out = kept + &c.insert;
    assert!(out.ends_with(&c.show), "{text:?}: {c:?}");
    Some(out)
}

/// The scenario with everything open, a saved program, a talent setup and three variables.
fn rich(r: &Rules) -> GameState {
    let mut g = everything_open(r, &["geopolitical_intelligence"]);
    let idle = vec![Entry::command("idle", 1)];
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: idle }).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Opening, Run 1".into() }).unwrap();
    for (name, v) in [("RESERVE", "3000"), ("MODE", "1"), ("CYCLE", "7")] {
        var(r, &mut g, name, f(v));
    }
    g
}

#[test]
fn each_kind_of_word_completes() {
    let r = rules();
    let g = rich(&r);
    for (typed, taken) in [
        ("rese", "research"),
        ("4x sell cl", "4x sell cloud compute"),
        ("CYCLE x sell cl", "CYCLE x sell cloud compute"),
        ("un", "until done:"),
        ("whi", "while"),
        ("build so", "build solar panel"),
        ("BUILD SO", "BUILD SOlar panel"),
        ("build  solar pa", "build  solar panel"),
        ("build solar panel ", "build solar panel up to "),
        ("build solar panel u", "build solar panel up to "),
        ("buy la", "buy land"),
        ("buy land ", "buy land up to "),
        ("fund hu", "fund humanists"),
        ("fund humanists ", "fund humanists up to rank "),
        ("2x fund humanists ", "2x fund humanists up to rank "),
        ("set pads hel", "set pads helium-3"),
        ("set pads al", "set pads all"),
        ("load pads ti", "load pads titanium"),
        ("run sm", "run smelter"),
        ("if free p", "if free processors"),
        ("if tot", "if total processors"),
        ("while cr", "while credits"),
        ("if credits > 5 and free l", "if credits > 5 and free land"),
        ("if credits < RESERVE and fr", "if credits < RESERVE and free processors"),
        ("if MODE = 1 or fr", "if MODE = 1 or free processors"),
        ("load \"op", "load \"Opening, Run 1\" into "),
        ("load \"Opening, Run 1", "load \"Opening, Run 1\" into "),
        ("load \"Opening, Run 1\"", "load \"Opening, Run 1\" into "),
        ("load \"opening, run 1\"", "load \"opening, run 1\" into "),
        ("load \"Opening, Run 1\" in", "load \"Opening, Run 1\" into "),
        ("if credits < RES", "if credits < RESERVE"),
        ("if credits < res", "if credits < RESERVE"),
        ("if MO", "if MODE"),
        ("if run day % CY", "if run day % CYCLE"),
        ("build solar panel up to RES", "build solar panel up to RESERVE"),
        ("MO", "MODE"),
        ("mo", "MODE"),
        ("MODE = RES", "MODE = RESERVE"),
        ("MODE = MODE + RES", "MODE = MODE + RESERVE"),
        ("MODE = MODE * RES", "MODE = MODE * RESERVE"),
        ("MODE = MODE / RES", "MODE = MODE / RESERVE"),
        ("MODE = MODE/RES", "MODE = MODE/RESERVE"),
        ("RES", "RESERVE"),
    ] {
        assert_eq!(tab_at(&r, &g, typed, 0).as_deref(), Some(taken), "{typed:?}");
    }
    // Tracks open with Earth Tech, in Act 2.
    let mut act2 = super::revealed(&r, 7);
    super::open_meta(&mut act2);
    for (typed, taken) in [("focus ind", "focus industry"), ("focus industry, so", "focus industry, society")] {
        assert_eq!(tab_at(&r, &act2, typed, 0).as_deref(), Some(taken), "{typed:?}");
    }
    assert_eq!(complete(&r, &act2, "focus industry, ind", 0), None, "named already");
    // Fringe row 8's project (513: its name; it began with a number before).
    let mut late = g.clone();
    late.career.unlocked.projects.insert("starting_science".into());
    assert_eq!(tab_at(&r, &late, "fund las", 0).as_deref(), Some("fund lasting research"));
    // `else` only where one fits.
    assert_eq!(tab_at(&r, &g, "if credits > 5\n  2x sell cl", 1).as_deref(), Some("  2x sell cloud compute"));
    assert_eq!(tab_at(&r, &g, "if credits > 5\n  idle\nel", 2).as_deref(), Some("else:"));
    assert_eq!(tab_at(&r, &g, "if credits > 5\n  idle\nelse i", 2).as_deref(), Some("else if"));
    assert_eq!(tab_at(&r, &g, "if credits > 5\n  idle\nelse if fr", 2).as_deref(), Some("else if free processors"));
}

#[test]
fn nothing_shows_where_nothing_is_plainly_right() {
    let r = rules();
    let g = rich(&r);
    for typed in [
        "",
        "  ",
        "r",
        "4x r",
        "4x",
        "4x ",
        "4x bui",
        "build ",
        "build solar panel",
        "build zz",
        "build solar panel up to ",
        "build solar panel up to 6",
        "build solar panel up to 6 ",
        "buy",
        "buy ",
        "run ",
        "run solar",
        "research ",
        "research basic blueprints ",
        "fund foundation grant ",
        "if ",
        "if credits ",
        "if credits > ",
        "if credits > 5 ",
        "if credits > 5 a",
        "if credits > 5 and idle pads > 1 or fr",
        "# rese",
        "load \"",
        "load \"zz",
        "load \"<no",
        "load {id",
        "set speed 1",
        "else",
        "el",
        "zz so",
        "RESERVE",
        "until done:",
        "sell cloud compute ",
        "build solar panel RES",
    ] {
        assert_eq!(complete(&r, &g, typed, 0), None, "{typed:?}");
    }
    // An indent the line can't hold: the line is red, so nothing.
    assert_eq!(complete(&r, &g, "idle\n    rese", 1), None);
    // A wide space after a count (a paste): no slip on its bytes.
    assert_eq!(tab_at(&r, &g, "4x\u{a0}sell cl", 0).as_deref(), Some("4x\u{a0}sell cloud compute"));
    // A caret line past the text.
    assert_eq!(complete(&r, &g, "rese", 4), None);
}

/// Each probe line typed partway (its verb begun, a letter or two of the name, most of it, all
/// of it and a space): what is offered starts one of the panel's own lines (or is its `up to`),
/// so nothing unmet is ever named.
fn offers_only_the_panels(r: &Rules, g: &GameState, probes: &[String]) -> usize {
    let groups = instructions(r, g, "", 0);
    let mut lines: Vec<String> = Vec::new();
    for i in groups.iter().flat_map(|x| x.all()) {
        for t in std::iter::once(&i.text).chain(i.choices.iter().map(|c| &c.text)) {
            let t = t.to_lowercase();
            if let Some(c) = t.strip_prefix("if ") {
                lines.extend([format!("else if {c}"), format!("while {c}")]);
            }
            lines.push(t);
        }
    }
    lines.push("else:".into());
    let mut shown = 0;
    let mut seen = std::collections::BTreeSet::new();
    for p in probes {
        let verb = p.find(' ').unwrap_or(0);
        let cuts: std::collections::BTreeSet<usize> = [2, verb + 2, verb + 3, p.len() - 1, p.len() + 1].into();
        let typed = format!("{p} ");
        for t in cuts.into_iter().filter_map(|n| typed.get(..n)).filter(|t| seen.insert(t.to_string())) {
            let Some(taken) = tab_at(r, g, t, 0) else { continue };
            shown += 1;
            let low = taken.to_lowercase();
            let whole = low.strip_suffix(" up to ").or(low.strip_suffix(" up to rank ")).unwrap_or(&low);
            assert!(lines.iter().any(|l| l.starts_with(whole)), "{t:?} offers {taken:?}");
        }
    }
    shown
}

/// Every line the rich game can write, and more names it can't: what a poorer game must not offer.
fn rich_probes(r: &Rules) -> Vec<String> {
    let mut probes: Vec<String> = Vec::new();
    for i in instructions(r, &rich(r), "", 0).iter().flat_map(|x| x.all()) {
        probes.extend(std::iter::once(&i.text).chain(i.choices.iter().map(|c| &c.text)).cloned());
    }
    for (_, name) in crate::program_text::parts() {
        probes.push(format!("pick {}", name.to_lowercase()));
    }
    let c = crate::content::content();
    probes.extend(c.buildings.iter().map(|b| format!("build {}", b.name.to_lowercase())));
    probes.extend(c.research.iter().map(|b| format!("research {}", b.name.to_lowercase())));
    probes.extend(c.projects.iter().map(|b| format!("fund {}", b.name.to_lowercase())));
    probes
}

#[test]
fn a_new_game_is_offered_nothing_the_pickers_do_not_show() {
    let r = rules();
    let new = r.new_game(1);
    assert!(offers_only_the_panels(&r, &new, &rich_probes(&r)) > 0);
    // Not named, though the words are the game's.
    assert_eq!(complete(&r, &new, "build cry", 0), None);
}

/// The same with program lines open (547: apart from the new game's, side by side).
#[test]
fn a_new_game_with_logic_is_offered_nothing_the_pickers_do_not_show() {
    let r = rules();
    let g = logic_open(&r);
    assert!(offers_only_the_panels(&r, &g, &rich_probes(&r)) > 0);
    assert_eq!(complete(&r, &g, "build cry", 0), None);
}

#[test]
fn a_clause_after_a_compared_name_completes() {
    // 493: past `and` or `or`, a reading, as after a compared number.
    use crate::state::{Named, VarValue};
    let r = rules();
    let mut g = rich(&r);
    let axis = Named::Ideology("humanist".into());
    var(&r, &mut g, "AXIS", VarValue::Named(axis));
    let tab = |t: &str| tab_at(&r, &g, t, 0);
    assert_eq!(tab("if AXIS = hum").as_deref(), Some("if AXIS = humanist"));
    assert_eq!(tab("if AXIS = humanist and cre").as_deref(), Some("if AXIS = humanist and credits"));
}

#[test]
fn a_thing_bought_or_done_this_run_is_still_offered() {
    let r = rules();
    let mut g = logic_open(&r);
    g.run.research.insert("basic_blueprints".into());
    r.advance(&mut g, 1);
    assert_eq!(tab_at(&r, &g, "research basic", 0).as_deref(), Some("research basic blueprints"));
    assert_eq!(tab_at(&r, &g, "build sme", 0).as_deref(), Some("build smelter"));
}
