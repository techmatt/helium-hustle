//! (581) One reason for why a line didn't act: the tab light's hover, the line's own sentence (its
//! row, its handle and its dot in Text) and the note beside it give it in the same words
//! (docs/rules/programs-results.md, *The reason*).

use super::support::{act, assign, own, put_ok, write};
use super::{all_lines_open, rules, set};
use crate::said::Said;
use crate::state::{GameState, Pad, Verb};
use crate::view::{Light, NoteKind};
use crate::Rules;

/// Program A's lines, on one processor, `days` run; `keep` sets the stocks before each.
fn run(r: &Rules, g: &mut GameState, text: &str, days: u32, keep: impl Fn(&mut GameState)) {
    assign(r, g, 0, 1);
    write(r, g, text);
    for _ in 0..days {
        keep(g);
        r.advance(g, 1);
    }
}

/// What line `line` says: the light's hover, its own sentences, and its note's kind and text.
fn said(r: &Rules, g: &GameState, line: usize) -> (String, String, Option<(NoteKind, String)>) {
    let p = &r.view(g).programs[0];
    let says = p.says[line].clone().expect("a line, not a note");
    let pass = says.pass.iter().map(Said::plain).collect::<Vec<_>>().join(". ");
    (p.status.as_ref().expect("a light").words(), pass, says.note.map(|n| (n.kind, n.text.plain())))
}

/// The light, the sentence and (with `note`) the note all give `why`.
#[track_caller]
fn agree(r: &Rules, g: &GameState, line: usize, why: &str, note: Option<NoteKind>) {
    let (light, pass, kept) = said(r, g, line);
    assert!(light.ends_with(why), "the light: {light}\nnot: {why}");
    assert!(pass.ends_with(why) || pass.contains(&format!("({why})")), "the line: {pass}\nnot: {why}");
    assert_eq!(kept.as_ref().map(|k| k.0), note, "{kept:?}");
    if let Some((_, text)) = kept {
        assert!(text.ends_with(why), "the note: {text}\nnot: {why}");
    }
}

fn short_of_credits(g: &mut GameState) {
    set(g, "energy", "100");
    set(g, "credits", "3");
}

#[test]
fn a_locked_line() {
    let r = rules();
    let mut g = all_lines_open(&r);
    run(&r, &mut g, "idle\ndream", 2, |_| {});
    let lock = r.view(&g).programs[0].locked[1].clone().expect("Dream is locked in a new game");
    agree(&r, &g, 1, &format!("locked ({lock})"), Some(NoteKind::Locked));
}

#[test]
fn a_line_short_of_a_resource() {
    let r = rules();
    let mut g = all_lines_open(&r);
    run(&r, &mut g, "build solar panel\nidle", 1, short_of_credits);
    let short = r.view(&g).programs[0].results[0].clone().unwrap().short.expect("short of something");
    let name = &crate::content::content().resource(&short.resource).unwrap().name;
    let [need, had] = [short.need, short.had].map(crate::program_text::number);
    let why = format!("needed {need} {name}, had {had}");
    agree(&r, &g, 0, &why, Some(NoteKind::Failed));
    // A reload keeps no results (display only), but what the day was short of, in the same words.
    let mut back = GameState::from_json(&g.to_json()).unwrap();
    crate::modules::economy::refresh(&mut back);
    let (light, pass, _) = said(&r, &back, 0);
    assert!(light.ends_with(&why) && pass.ends_with(&why), "{light}\n{pass}");
}

/// A run that got part of its count says how many, everywhere.
#[test]
fn a_line_whose_runs_stopped_part_way() {
    let r = rules();
    let mut g = all_lines_open(&r);
    run(&r, &mut g, "3x buy ice\nidle", 0, |_| {});
    for credits in ["1000", "0", "0"] {
        set(&mut g, "energy", "100");
        set(&mut g, "credits", credits);
        r.advance(&mut g, 1);
    }
    let short = r.view(&g).programs[0].results[0].clone().unwrap().short.expect("short of credits");
    let need = crate::program_text::number(short.need);
    agree(&r, &g, 0, &format!("bought 1 of 3, needed {need} Credits, had 0"), Some(NoteKind::Partial));
}

/// Three pads and a line that asks for five: the line did what it could, so its light stays green.
#[test]
fn a_line_short_of_its_count() {
    let r = rules();
    let mut g = all_lines_open(&r);
    for q in ["qsmelting", "qfirst_shipment", "qfull_load"] {
        g.career.completed_quests.insert(q.into());
    }
    own(&mut g, "launch_pad", 3);
    g.run.pads = (0..3).map(|_| Pad { good: None, paused: false, cargo: crate::Fx::ZERO, cooldown: 0 }).collect();
    run(&r, &mut g, "set pads titanium 5\nidle", 1, |_| {});
    agree(&r, &g, 0, "you have 3 pads, and this line asks for 5", None);
    assert_eq!(r.view(&g).programs[0].status.as_ref().unwrap().light, Light::Green);
}

/// Passed over by an `if`: the line that sent the program on is named, by its number, where the line
/// is; the light says nothing of it (587, Matt: that is a program working as written).
#[test]
fn a_line_an_if_passed_over() {
    let r = rules();
    let mut g = all_lines_open(&r);
    let text = "idle\nif credits >= 1000:\n  buy ice\nelse:\n  idle\nidle";
    run(&r, &mut g, text, 2, short_of_credits);
    let (light, pass, _) = said(&r, &g, 2);
    assert!(pass.ends_with("the if on line 2 was false"), "{pass}");
    assert_eq!(light, "1 processor · 1 of 1 runs in full");
    assert_eq!(r.view(&g).programs[0].status.as_ref().unwrap().light, Light::Green);
    // The other branch: the if ran, so its else didn't. No fault, so the light doesn't name it.
    let mut g = all_lines_open(&r);
    run(&r, &mut g, text, 4, |g| {
        set(g, "energy", "100");
        set(g, "credits", "2000");
    });
    let (light, pass, _) = said(&r, &g, 4);
    assert!(pass.ends_with("a branch above the else on line 4 ran"), "{pass}");
    assert!(!light.contains("branch"), "{light}");
}

/// A failure that is no shortage: what refused it.
#[test]
fn a_line_that_failed() {
    let r = rules();
    let mut g = super::blank_lines::game(&r);
    crate::modules::economy::refresh(&mut g);
    put_ok(&r, &mut g, vec![act(Verb::LoadProgram, Some("gone"), Some(1), None)]);
    r.advance(&mut g, 1);
    agree(&r, &g, 0, "no saved program named \"gone\"", Some(NoteKind::Failed));
}

/// The sentences of line `line`, and its note's short form, each part as text.
fn says(r: &Rules, g: &GameState, line: usize) -> (String, Vec<String>) {
    let says = r.view(g).programs[0].says[line].clone().unwrap();
    let short = says.note.map(|n| n.short.iter().map(Said::plain).collect()).unwrap_or_default();
    (says.pass.iter().map(Said::plain).collect::<Vec<_>>().join(". "), short)
}

/// A price past what storage holds says to build storage, its slot both amounts.
#[test]
fn a_need_past_what_storage_holds() {
    let r = rules();
    let mut g = all_lines_open(&r);
    run(&r, &mut g, "build data center\nidle", 1, |g| set(g, "credits", "100000"));
    let p = &r.view(&g).programs[0];
    let s = p.results[0].clone().unwrap().short.expect("short of a capped resource");
    let [need, cap] = [s.need, s.cap.expect("past its cap")].map(crate::program_text::number);
    let name = &crate::content::content().resource(&s.resource).unwrap().name;
    agree(&r, &g, 0, &format!("needs more storage for {need} {name} (it holds at most {cap})"), Some(NoteKind::Failed));
    assert!(p.says[0].as_ref().unwrap().note.as_ref().unwrap().over_cap);
    assert_eq!(says(&r, &g, 0).1, [format!("needs {name}{need}"), format!("cap {cap}")]);
}

/// A line's slot says what its sentence does, short: a shortage over an earlier run at its cap.
#[test]
fn a_slot_and_its_sentence_name_the_same_trouble() {
    let r = rules();
    let mut g = all_lines_open(&r);
    run(&r, &mut g, "idle\n3x buy titanium", 1, |_| {});
    for (titanium, credits) in [("20", "100"), ("0", "100"), ("0", "0")] {
        set(&mut g, "energy", "100");
        set(&mut g, "titanium", titanium);
        set(&mut g, "credits", credits);
        r.advance(&mut g, 1);
    }
    agree(&r, &g, 1, "bought 1 of 3, needed 20 Credits, had 0", Some(NoteKind::Partial));
    assert_eq!(says(&r, &g, 1).1, ["needs Credits20"]);
    // The next pass: the same trouble, an earlier pass's.
    r.advance(&mut g, 1);
    let (pass, _) = says(&r, &g, 1);
    assert_eq!(pass, "Done in part on an earlier pass: bought 1 of 3, needed 20 Credits, had 0");
}

/// A pad line with nothing to launch, and what the light and the line still say of it after a reload.
#[test]
fn a_pad_line_with_no_pad_ready() {
    let r = rules();
    let mut g = all_lines_open(&r);
    for q in ["qsmelting", "qfirst_shipment", "qfull_load"] {
        g.career.completed_quests.insert(q.into());
    }
    own(&mut g, "launch_pad", 1);
    g.run.pads = vec![Pad { good: None, paused: false, cargo: crate::Fx::ZERO, cooldown: 0 }];
    run(&r, &mut g, "launch pads\nidle", 1, |_| {});
    agree(&r, &g, 0, "no pad ready", None);
    let back = GameState::from_json(&g.to_json()).unwrap();
    let (light, pass, _) = said(&r, &back, 0);
    assert!(light.ends_with("no pad ready"), "{light}");
    assert_eq!(pass, "Not run yet this pass. On the last day: no pad ready", "a reload: as the light");
}

/// A block line says how its last check went, never that a `while`'s lines were skipped.
#[test]
fn a_block_line_says_its_last_check() {
    let r = rules();
    let mut g = all_lines_open(&r);
    let pass = |g: &GameState| says(&r, g, 0).0;
    run(&r, &mut g, "if credits >= 1000:\n  buy ice\nidle", 1, short_of_credits);
    assert_eq!(pass(&g), "Last check this pass: false, so its lines were skipped. At its last check, credits were 3");
    run(&r, &mut g, "while credits >= 1000:\n  buy ice\nidle", 1, short_of_credits);
    assert_eq!(
        pass(&g),
        "Last check this pass: false, so the program went on past its lines. At its last check, credits were 3"
    );
    run(&r, &mut g, "if credits >= 1:\n  buy ice\nidle", 1, short_of_credits);
    assert_eq!(pass(&g), "Last check this pass: true. At its last check, credits were 3");
    run(&r, &mut g, "until done:\n  idle\nidle", 2, |_| {});
    assert_eq!(pass(&g), "Done this pass");
}

/// Every `line.` and `light.` row the engine names is in `LINE_ROWS` or `WARNING_ROWS`, which a test holds to the
/// content (`program_hovers.rs`).
#[test]
fn every_row_the_engine_names_is_listed() {
    let sources = [
        include_str!("../view/line_reason.rs"),
        include_str!("../view/programs.rs"),
        include_str!("../said.rs"),
        include_str!("../modules/programs.rs"),
        include_str!("../modules/programs/blocks.rs"),
        include_str!("../modules/programs/commands.rs"),
        include_str!("../modules/programs/interpreter.rs"),
        include_str!("../modules/programs/lists.rs"),
        include_str!("../modules/shipments.rs"),
    ];
    let mut named = 0;
    for word in sources.iter().flat_map(|s| s.split('"')) {
        let id = word.strip_prefix("line.").or(word.strip_prefix("light."));
        if id.is_some_and(|id| !id.is_empty() && id.chars().all(|c| c.is_ascii_lowercase() || c == '_')) {
            named += 1;
            let mut rows = crate::view::LINE_ROWS.iter().chain(crate::modules::programs::WARNING_ROWS);
            assert!(rows.any(|(row, _)| *row == word), "{word} is not in LINE_ROWS");
        }
    }
    assert!(named > 80, "{named}");
}
