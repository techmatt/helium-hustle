//! (472, Matt) Conditions on research and projects: `<research> [not] researched`, `<project>
//! [not] complete` and `<repeatable project> completed <cmp> N` (docs/rules/programs-readings.md).

use super::fund_up_to::{game, PICKET};
use super::support::{coloned, put, write};
use super::{f, logic_open, rules};
use crate::content::content;
use crate::modules::programs;
use crate::program_text::{complete, instructions, op_text, parse, parse_op, to_text};
use crate::state::{Clause, Cmp, Condition, Entry, GameState, LineOutcome as O, Op, Reading};
use crate::{Action, Fx, Rules};

const CLASS_D: &str = "abstract_theorems_d";

/// Whether line 0's condition holds now.
fn holds(r: &Rules, g: &GameState, text: &str) -> bool {
    match parse_op(text).unwrap() {
        Op::If { when } | Op::ElseIf { when } | Op::While { when } => programs::holds(r, g, &when),
        op => panic!("{op:?}"),
    }
}

fn error(text: &str) -> String {
    parse_op(text).expect_err(text)
}

/// The item's example: the program restarts until Class D is researched, then goes past it.
#[test]
fn a_program_restarts_until_its_research_is_bought() {
    let r = rules();
    let mut g = game(&r);
    let text = "idle\nif class d theorems not researched\n  continue\n2x sell cloud compute\n";
    write(&r, &mut g, text);
    assert_eq!(to_text(&g.run.programs[0].entries), coloned(text));
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 1 }).unwrap();
    for _ in 0..10 {
        r.advance(&mut g, 1);
        assert_ne!(g.run.programs[0].entry, 3, "never past the restart");
    }
    g.run.research.insert(CLASS_D.into());
    let past = (0..4).any(|_| {
        r.advance(&mut g, 1);
        g.run.programs[0].entry == 3
    });
    assert!(past, "past it once Class D is researched");
}

/// The done-when lines: each parses, is written back as typed and reads right.
#[test]
fn the_lines_read_and_write_and_hold() {
    let r = rules();
    let mut g = game(&r);
    for text in ["if foundation grant complete", "if picket completed < 3"] {
        assert_eq!(op_text(&parse_op(text).unwrap()), coloned(text));
    }
    let both = "while class d theorems not researched and credits > 1000";
    assert_eq!(op_text(&parse_op(both).unwrap()), coloned(both));

    assert!(!holds(&r, &g, "if foundation grant complete"));
    assert!(holds(&r, &g, "if foundation grant not complete"));
    g.career.projects.completions.insert("foundation_grant".into(), 1);
    assert!(holds(&r, &g, "if foundation grant complete"));
    assert!(!holds(&r, &g, "else if foundation grant not complete"));

    for (n, less) in [(0, true), (2, true), (3, false)] {
        g.career.projects.completions.insert(PICKET.into(), n);
        assert_eq!(holds(&r, &g, "if picket completed < 3"), less, "{n}");
        assert_eq!(holds(&r, &g, "if picket complete"), n > 0, "a repeatable one: at least once");
    }

    super::set(&mut g, "credits", "2000");
    assert!(holds(&r, &g, both));
    super::set(&mut g, "credits", "10");
    assert!(!holds(&r, &g, both));
    assert!(holds(&r, &g, "while class d theorems not researched or credits > 1000"));
    super::set(&mut g, "credits", "2000");
    g.run.research.insert(CLASS_D.into());
    assert!(!holds(&r, &g, both));
}

/// Every research item and project reads by its shown name, `%`, `+` and digits in it too.
#[test]
fn every_name_reads_and_writes_both_ways() {
    let check = |text: String| assert_eq!(op_text(&parse_op(&text).unwrap()), coloned(&text));
    for x in &content().research {
        let name = x.name.to_lowercase();
        check(format!("if {name} researched"));
        check(format!("while run day > 3 or {name} not researched"));
    }
    for p in &content().projects {
        let name = p.name.to_lowercase();
        check(format!("if {name} complete and credits > 5"));
        check(format!("if {name} not complete"));
        assert_eq!(parse_op(&format!("if {name} completed >= 2")).is_ok(), p.repeat.is_some(), "{name}");
    }
}

#[test]
fn kept_and_forever_things_count() {
    let r = rules();
    let mut g = logic_open(&r);
    // Conditional Logic is kept for good: held, though not bought this run.
    assert!(!g.run.research.contains("conditional_logic"));
    assert!(holds(&r, &g, "if conditional logic researched"));
    // Not shown yet: not researched, not complete, and the line is not locked.
    let lines = ["if class s theorems researched", "  idle", "if dyson sphere not complete", "  idle"];
    let p = parse(&r, &g, &lines.join("\n"));
    assert!(p.lines.iter().all(|l| l.status == "ok"), "{:?}", p.lines);
    assert!(!holds(&r, &g, lines[0]));
    assert!(holds(&r, &g, lines[2]));
    // A `forever` project's own book.
    assert!(!holds(&r, &g, "if 100 starting science complete"));
    let p = content().project("starting_science").unwrap();
    assert_eq!(p.scope, crate::content::Scope::Forever);
    g.career.forever_projects.completions.insert(p.id.clone(), 1);
    assert!(holds(&r, &g, "if 100 starting science complete"));
    // Before Conditional Logic the line is locked, as any `if`.
    g.career.flags.remove(programs::IF_FLAG);
    let e = Entry::new(parse_op(lines[0]).unwrap());
    assert_eq!(programs::locked(&r, &g, &e).as_deref(), Some(programs::IF_LOCKED));
}

#[test]
fn what_does_not_read_says_what_to_write() {
    let r = rules();
    let mut g = game(&r);
    for (text, want) in [
        ("if foundation grant completed < 3", "write foundation grant complete"),
        ("if foundation grant completed", "write foundation grant complete"),
        ("if picket completed", "completed counts"),
        ("if class d theorems researched = 1", "no comparison"),
        ("if ice extractors +25% researched = 1", "no comparison"),
        ("if picket complete > 0", "no comparison"),
        ("if class d theorems researched % 2 = 0", "no comparison"),
        ("if not class d theorems researched", "class d theorems not researched"),
        ("if foundation grant researched", "write foundation grant complete"),
        ("if class d theorems not complete", "write class d theorems not researched"),
        ("if class d theorems completed > 1", "write class d theorems researched"),
        ("if class z theorems researched", "no research"),
        ("if lunar disco complete", "no project"),
        ("DONE = foundation grant complete", "not numbers"),
        ("DONE = class d theorems not researched", "not numbers"),
    ] {
        let why = crate::program_text::parse_line(text).expect_err(text);
        assert!(why.contains(want), "{text}: {why}");
    }
    assert!(error("if foundation grant").contains("no comparison"));
    // The same from an action.
    let class_d = || Reading::Researched { research: CLASS_D.into() };
    let grant = Reading::Completed { project: "foundation_grant".into() };
    let mut run = |first| put(&r, &mut g, vec![Entry::new(Op::If { when: Condition { first, rest: None } })]);
    assert!(run(Clause::yes_no(class_d(), false)).is_ok());
    for bad in [Clause::new(class_d(), Cmp::Gt, Fx::ZERO), Clause::new(class_d(), Cmp::Eq, f("2"))] {
        assert!(run(bad).is_err());
    }
    assert!(run(Clause::new(grant, Cmp::Gt, Fx::ZERO)).is_err());
}

/// N may be a variable, and an `X = value` line may take the count.
#[test]
fn completions_are_a_number() {
    let r = rules();
    let mut g = game(&r);
    r.apply(&mut g, &Action::SetVariable { name: "SHIPS".into(), value: f("2").into() }).unwrap();
    write(&r, &mut g, "if picket completed < SHIPS\n  idle\nSHIPS = picket completed");
    let text = to_text(&g.run.programs[0].entries);
    assert!(text.contains("if picket completed < SHIPS") && text.contains("SHIPS = picket completed"), "{text}");
    r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 1 }).unwrap();
    g.career.projects.completions.insert(PICKET.into(), 5);
    r.advance(&mut g, 1);
    assert_eq!(g.run.programs[0].results.passed[0], Some(O::False));
    r.advance(&mut g, 1);
    assert_eq!(crate::modules::programs::variables::value(&g, "SHIPS"), f("5"));
}

#[test]
fn the_lists_and_completion_offer_them() {
    let r = rules();
    let mut g = game(&r);
    g.career.unlocked.research.insert(CLASS_D.into());
    let v = r.view(&g);
    let of = |group: &str| -> Vec<String> {
        v.readings.iter().filter(|x| x.group == Some(group)).filter_map(|x| (*x.item).clone()).collect()
    };
    assert!(of("Research").contains(&"Class D Theorems".to_string()));
    assert!(of("Project").contains(&"Foundation Grant".to_string()));
    assert!(of("Times completed").contains(&"Picket".to_string()));
    assert!(!of("Times completed").contains(&"Foundation Grant".to_string()));
    let groups = instructions(&r, &g, "", 0);
    let flow = groups.iter().find(|x| x.name == "Control flow").unwrap();
    let text = |shape: &str, name: &str| {
        let i = flow.items.iter().find(|i| i.label.starts_with(shape)).unwrap();
        i.choices.iter().find(|c| c.name == name).map(|c| c.text.clone())
    };
    assert_eq!(text("if ", "Research: Class D Theorems").as_deref(), Some("if class d theorems researched:"));
    assert_eq!(text("while ", "Research: Class D Theorems").as_deref(), Some("while class d theorems not researched:"));
    assert_eq!(text("if ", "Projects: Foundation Grant").as_deref(), Some("if foundation grant complete:"));
    assert_eq!(text("if ", "Projects: Times completed: Picket").as_deref(), Some("if picket completed > 0:"));
    for (typed, rest) in [
        ("if class d th", "eorems researched"),
        ("if class d theorems n", "ot researched"),
        ("while credits > 5 and foundation g", "rant complete"),
        ("else if foundation grant not c", "omplete"),
        // `complete` first, and on from it to the count of one built again.
        ("if picket c", "omplete"),
        ("if picket complete", "d"),
        ("if picket completed", ""),
        ("if foundation grant complete", ""),
    ] {
        // An `else if` needs its `if`.
        let (text, line) = (format!("if credits > 5\n  idle\n{typed}"), 2);
        assert_eq!(complete(&r, &g, &text, line).map_or(String::new(), |c| c.insert), rest, "{typed}");
    }
}

/// A repeatable project done but not fundable now is not grayed: it still counts.
#[test]
fn a_ship_built_stays_on_offer() {
    let r = rules();
    let mut g = logic_open(&r);
    let grayed = |g: &GameState| -> Vec<bool> {
        let picket = |x: &&crate::view::ReadingView| matches!(&x.reading, Reading::Complete { project } | Reading::Completed { project } if project == PICKET);
        r.view(g).readings.iter().filter(picket).map(|x| x.unavailable).collect()
    };
    assert_eq!(grayed(&g), [] as [bool; 0], "never shown");
    g.career.unlocked.projects.insert(PICKET.into());
    assert_eq!(grayed(&g), [true, true]);
    g.career.projects.completions.insert(PICKET.into(), 3);
    assert_eq!(grayed(&g), [false, false]);
}

/// A name shown in capitals is no try at a variable where a clause names it.
#[test]
fn a_name_in_capitals_gets_the_plain_reason() {
    for text in ["if AEGIS completed < 3", "if credits > 5 and AEGIS researched", "if AEGIS complete = 1"] {
        let why = crate::program_text::parse_line(text).expect_err(text);
        assert!(!why.contains("variable"), "{text}: {why}");
    }
    let why = crate::program_text::parse_line("if credits > AEGIS and picket complete").unwrap_err();
    assert!(why.contains("can't be a variable"), "{why}");
    // 478: compared with a variable too.
    let why = crate::program_text::parse_line("if AEGIS completed < LOW").unwrap_err();
    assert!(why.contains("built once"), "{why}");
    let why = crate::program_text::parse_line("IF AEGIS COMPLETED < LOW").unwrap_err();
    assert!(why.contains("built once") && !why.contains("variable"), "{why}");
}

/// (478) `not completed` is told the words to write, for a project and for research.
#[test]
fn not_completed_says_what_to_write() {
    for (text, want) in [
        ("if foundation grant not completed", "write foundation grant not complete"),
        ("if picket not completed", "write picket not complete"),
        ("if class d theorems not completed", "write class d theorems not researched"),
        ("if not picket completed", "write picket not complete"),
        ("IF PICKET NOT COMPLETED", "write picket not complete"),
        ("if nonsense not completed", "no project \"nonsense\""),
    ] {
        assert_eq!(crate::program_text::parse_line(text).unwrap_err(), want, "{text}");
    }
}

/// (478) A number that would read as a variable's mark is refused beside one, and reads alone.
#[test]
fn a_number_in_the_marks_range_is_no_variable() {
    for text in ["if credits > 4000000000 and energy < LOW", "fund picket 4000000000 up to SHIPS"] {
        let why = crate::program_text::parse_line(text).expect_err(text);
        assert!(why.contains("write 3999999999 instead"), "{text}: {why}");
    }
    assert!(crate::program_text::parse_line("if credits > 4000000000").is_ok());
    assert!(crate::program_text::parse_line("if credits > 3999999999 and energy < LOW").is_ok());
}

/// (478) A whole condition in capitals reads as its lowercase twin, however many words it has.
#[test]
fn a_long_line_in_capitals_reads() {
    for text in
        ["if class d theorems not researched and energy < LOW", "if foundation grant not complete and energy < LOW"]
    {
        let twin = crate::program_text::parse_line(text).unwrap();
        assert_eq!(crate::program_text::parse_line(&text.to_uppercase()), Ok(twin), "{text}");
    }
    // More capital words than a mask has bits: an error, not a panic.
    let many: Vec<String> = (0..40).map(|k| format!("WORD_{k}")).collect();
    assert!(crate::program_text::parse_line(&many.join(" ")).is_err());
}
