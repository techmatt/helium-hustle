//! The text editor's form (`program_text`): reading, writing, the round trip,
//! line status, and the note, unparsed and locked lines it keeps.

use super::support::{coloned, var};
use super::{f, logic_open, outcomes, rules};
use crate::modules::programs;
use crate::program_text::{parse, parse_op, to_text};
use crate::state::{Amount, Entry, GameState, Loadout, Op, Verb};
use crate::Action;

/// 060's L5 written in the text form (display names, ids and shorter forms mixed in).
const L5: &str = "\
# Program 1: build and seat processors
if free processors > 0
  assign processors tab 2 1
  assign processors p3 1
  assign processors 1 all
if Energy < 60% and credits > 20
  build solar panel
if energy >= 20%
  10X Sell Cloud Compute
if energy < 21%
  5x idle
if titanium > 99% or regolith > 99%
  build storage_depot
if free land < 5 and credits > 200
  buy land
if circuit boards > 79% and credits > 150
  build data center up to 6
  build research lab up to 2
if ice < 30% and credits > 200
  10 x buy ice
if credits > 150 and energy > 70%
  build excavator up to 2
  build smelter up to 1
  build refinery up to 1
  build launch pad up to 1
  build fabricator up to 1
if helium-3 > 10%
  5× load_pads
launch pads all
if propellant < 67% and energy > 30%
  5x buy propellant
if science > 49
  research conditional_logic
if run day > 299
  retire
if boredom > 50%
  5x dream
";

#[test]
fn text_reads_every_form_and_round_trips() {
    let r = rules();
    let g = logic_open(&r);
    let p = parse(&r, &g, L5);
    let red: Vec<_> = p.lines.iter().filter(|l| l.status == "red").collect();
    assert!(red.is_empty(), "{red:?}");
    assert_eq!(p.lines.len(), L5.split('\n').count());
    assert_eq!(p.entries[0].op, Op::Note { text: "Program 1: build and seat processors".into() });
    assert_eq!(
        p.entries[3].op,
        Op::act(Verb::AssignProcessors, None, Some(crate::state::Tab::At(2)), Some(Amount::N(1)))
    );
    assert_eq!(p.entries[8].op, Op::command("cloud_compute", None, 10));
    assert!(p.entries[8].indented() && !p.entries[9].indented());
    // Written and read again: the same lines, and the text is a fixed point.
    let text = to_text(&p.entries);
    let again = parse(&r, &g, &text);
    assert_eq!(again.entries, p.entries);
    assert_eq!(to_text(&again.entries), text);
    assert!(text.contains("  10x sell cloud compute\n"), "{text}");
    assert!(text.contains("if energy < 60% and credits > 20:\n"), "{text}");
    // And `set_program` takes it whole.
    let mut g = g;
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: p.entries }).unwrap();
}

#[test]
fn every_verb_round_trips() {
    let act = |verb, target: Option<&str>, tab, amount| super::support::act(verb, target, tab, amount).op;
    let ops = [
        // 393: a pad line is its command's, a good after it or none.
        Op::command("launch_pads", Some("he3"), 1),
        Op::command("load_pads", None, 3),
        act(Verb::SetPads, Some("titanium"), None, Some(Amount::N(2))),
        act(Verb::SetPads, Some("he3"), None, Some(Amount::N(0))),
        act(Verb::SetPads, None, None, Some(Amount::N(5))),
        act(Verb::Run, Some("smelter"), None, Some(Amount::All)),
        act(Verb::Run, Some("data_center"), None, Some(Amount::N(0))),
        act(Verb::SetMassDriver, Some("he3"), None, None),
        act(Verb::Focus, Some("fringe"), None, None),
        act(Verb::Pick, Some("fringe_dividends"), None, None),
        act(Verb::SendScience, None, None, Some(Amount::N(30))),
        act(Verb::LoadTalents, Some("Late Game"), None, None),
        act(Verb::Research, Some("conditional_logic"), None, None),
        act(Verb::LoadProgram, Some("My Builder 2"), Some(1), None),
        act(Verb::AssignProcessors, None, Some(0), Some(Amount::N(0))),
        act(Verb::Retire, None, None, None),
        act(Verb::Fund, Some("foundation_grant"), None, Some(Amount::N(3))),
        act(Verb::PayAtlas, None, None, None),
        act(Verb::PayAtlas, None, None, Some(Amount::N(20))),
        act(Verb::SetGameSpeed, None, None, Some(Amount::N(10))),
        act(Verb::SetGameSpeed, None, None, Some(Amount::N(0))),
        Op::BuyLand { up_to: None },
        Op::Build { building: "excavator".into(), up_to: Some(4) },
        Op::command("idle", None, 1),
    ];
    // A saved program's name is free text: signs, `#`, a verb's word, odd spacing.
    let names = ["x>y", "a <= b", "Plan #2", "Pads Morning", "Big  Plan", "go into orbit"];
    let loads = names.iter().map(|n| act(Verb::LoadProgram, Some(n), Some(2), None));
    for op in ops.into_iter().chain(loads) {
        let text = crate::program_text::op_text(&op);
        assert_eq!(parse_op(&text), Ok(op.clone()), "{text}");
    }
}

#[test]
fn a_locked_line_is_skipped_free_and_says_why() {
    let r = rules();
    // Before program logic: a `build` line is taken, amber, and skipped free when run.
    let mut g = r.new_game(1);
    super::set(&mut g, "credits", "100000");
    let solar = g.owned("solar_panel");
    let p = parse(&r, &g, "build solar panel\nlaunch pads all\n");
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: p.entries }).unwrap();
    r.advance(&mut g, 1);
    assert!(!programs::logic_unlocked(&g));
    assert_eq!(g.owned("solar_panel"), solar, "nothing bought before program logic");
    assert_eq!(outcomes(&g)[0], None);
    // With program logic open and no pad: the pad verb is amber, skipped when run.
    let g = logic_open(&r);
    let p = parse(&r, &g, "launch pads all\n");
    assert_eq!(p.lines[0].status, "amber", "{:?}", p.lines[0]);
}

/// 405: a fund line's most a day is written `max` (JSON `"all"`).
#[test]
fn a_fund_lines_most_a_day_is_max() {
    let max = parse_op("fund foundation grant max").unwrap();
    assert_eq!(max, Op::act(Verb::Fund, Some("foundation_grant"), None, Some(Amount::All)));
    assert_eq!(crate::program_text::op_text(&max), "fund foundation grant max");
    // 509: `all` reads as it.
    assert_eq!(parse_op("fund foundation grant all"), Ok(max));
}

#[test]
fn shorter_forms_read_as_the_canonical_form() {
    for (a, b) in [
        ("launch", "launch pads"),
        ("launch pads all", "launch pads"),
        ("load pads all", "load pads"),
        ("2x load pads all", "2x load pads"),
        ("2x launch pads Helium-3", "2x launch pads helium-3"),
        ("load_pads he3", "load pads helium-3"),
        ("IF   Credits <= 5", "if credits <= 5"),
        ("if energy≥50%", "if energy >= 50%"),
        ("if energy≤50%", "if energy <= 50%"),
        ("if propellant<20", "if propellant < 20"),
        ("3* buy_ice", "3x buy ice"),
        ("3 x buy ice", "3x buy ice"),
        ("3X Buy Ice", "3x buy ice"),
        ("3× buy ice", "3x buy ice"),
        ("set pads he3 2", "set pads helium-3 2"),
        ("load \"builder\" into tab 2", "load \"builder\" into B"),
        ("load \"builder\" into p2", "load \"builder\" into 2"),
        ("assign processors tab b all", "assign processors B all"),
    ] {
        assert_eq!(parse_op(a), parse_op(b), "{a} / {b}");
        assert!(parse_op(a).is_ok(), "{a}: {:?}", parse_op(a));
    }
}

/// (464) No form the game once wrote and has since changed is read: each is red with a reason.
#[test]
fn a_form_the_game_no_longer_writes_does_not_read() {
    for (old, says) in [
        ("load builder into B", "in quotes"),
        ("load \"builder\" into program B", "isn't a program letter or this"),
        ("assign processors program 2 1", "isn't a program letter or this"),
        ("load launch pads", "load \"<program>\" into"),
        ("launch full pads", "launch pads [good]"),
        ("fund humanist", "no project"),
        ("set game speed 3x", "no command or verb"),
        ("assign spare processors B all", "no command or verb"),
        ("build regolith excavator", "no building"),
        ("fund lunar land grant max", "no project"),
        ("fund bootstrap", "no project"),
        ("research process telemetry", "no research"),
        ("pause data center 1", "no command or verb"),
    ] {
        let why = parse_op(old).expect_err(old);
        assert!(why.contains(says), "{old}: {why}");
    }
}

/// 351: Promote's good follows its name, by name or by its command's id; bare
/// `promote` and a good it doesn't take are red with the form.
#[test]
fn promote_names_its_good_after_it() {
    let want = Op::command("promote", Some("titanium"), 3);
    for line in ["3x promote titanium", "3x Promote Titanium", "3x promote_titanium"] {
        assert_eq!(parse_op(line), Ok(want.clone()), "{line}");
    }
    assert_eq!(crate::program_text::op_text(&want), "3x promote titanium");
    let he3 = parse_op("promote helium-3").unwrap();
    assert_eq!(he3, Op::command("promote", Some("he3"), 1));
    assert_eq!(crate::program_text::op_text(&he3), "promote helium-3");
    assert!(parse_op("promote").unwrap_err().contains("promote <"));
    assert!(parse_op("promote ice").unwrap_err().contains("can't target"));
    assert_eq!(parse_op("promote titanium 4").unwrap_err(), "a repeat count goes first: 4x promote titanium");
    // A group and a resource id read too: `promote he3` is Promote Helium-3.
    assert_eq!(parse_op("promote he3"), Ok(he3));
}

/// 351 (amendment #13174): Buy is one parameterized command: `buy ice` names the group and
/// the target, written as its row's name (613: Buy Energy too, `buy power` no longer); `buy land`
/// stays its own line.
#[test]
fn buy_names_its_resource_after_it() {
    let ice = Op::command("buy", Some("ice"), 10);
    for line in ["10x buy ice", "10x Buy Ice", "10x buy_ice"] {
        assert_eq!(parse_op(line), Ok(ice.clone()), "{line}");
    }
    assert_eq!(crate::program_text::op_text(&ice), "10x buy ice");
    let energy = Op::command("buy", Some("energy"), 1);
    assert_eq!(parse_op("buy energy"), Ok(energy.clone()));
    assert!(parse_op("buy power").unwrap_err().contains("Buy can't target"));
    assert_eq!(crate::program_text::op_text(&energy), "buy energy");
    assert_eq!(parse_op("buy land"), Ok(Op::BuyLand { up_to: None }));
    assert!(parse_op("buy").unwrap_err().contains("buy <regolith | ice | titanium | propellant | science | energy>"));
    assert!(parse_op("buy circuit boards").unwrap_err().contains("Buy can't target"));
}

#[test]
fn a_repeat_count_leads_and_a_trailing_number_is_an_argument() {
    let op = parse_op("4x sell cloud compute").unwrap();
    assert_eq!(op, Op::command("cloud_compute", None, 4));
    assert_eq!(crate::program_text::op_text(&op), "4x sell cloud compute");
    // The old trailing form is no longer read; the reason shows the new one.
    for old in ["sell cloud compute 4", "sell cloud compute x4", "cloud_compute (x4)", "sell cloud compute x 4"] {
        let why = parse_op(old).unwrap_err();
        assert_eq!(why, "a repeat count goes first: 4x sell cloud compute", "{old}");
    }
    assert!(parse_op("0x idle").is_err());
    assert!(parse_op("4x castle").is_err());
    // Verbs keep their trailing argument.
    assert_eq!(
        parse_op("run data center 1").unwrap(),
        Op::act(Verb::Run, Some("data_center"), None, Some(Amount::N(1)))
    );
}

#[test]
fn red_lines_say_why_and_stay_as_unparsed_lines() {
    let r = rules();
    let g = logic_open(&r);
    let p = parse(
        &r,
        &g,
        "if energy\nbuild castle\n  idle\nlaunch pads all # go\nif free land > 5%\nfrobnicate 3\n\n  # a note\n",
    );
    let st: Vec<_> = p.lines.iter().map(|l| l.status).collect();
    assert_eq!(st, ["red", "red", "red", "red", "red", "red", "blank", "note", "blank"]);
    for l in &p.lines[..6] {
        assert!(l.reason.as_deref().is_some_and(|w| !w.is_empty()));
    }
    assert_eq!(p.lines[2].reason.as_deref(), Some("an indented line needs an if or while before it"));
    assert_eq!(p.entries[1].op, Op::Unparsed { text: "build castle".into() });
    assert!(p.entries.iter().all(|e| !e.indented()), "no line above the indented ones is an if");
    // Applied, the program keeps them; they never run and cost no step.
    let mut g = g;
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: p.entries.clone() }).unwrap();
    r.advance(&mut g, 3);
    assert_eq!(g.run.programs[0].entries, p.entries);
    assert!(outcomes(&g).iter().all(Option::is_none));
    let v = crate::view::build(&r, &g);
    assert!(v.programs[0].errors[1].as_deref().is_some_and(|w| w.contains("castle")));
    // Back to text and read again: nothing lost.
    assert_eq!(parse(&r, &g, &to_text(&p.entries)).entries, p.entries);
}

#[test]
fn over_long_text_and_too_many_lines_are_red() {
    let r = rules();
    let g = logic_open(&r);
    let long = format!("# {}", "x".repeat(r.p.programs.line_text_max + 5));
    let p = parse(&r, &g, &long);
    assert_eq!(p.lines[0].status, "red");
    // A red line's kept indent takes room too: what it pushes out is said.
    let deep = format!("    {}", "x".repeat(r.p.programs.line_text_max));
    let why = parse(&r, &g, &deep).lines[0].reason.clone().unwrap();
    assert!(why.contains("cut to"), "{why}");
    let many = "idle\n".repeat(r.p.programs.max_entries + 2);
    let p = parse(&r, &g, &many);
    assert_eq!(p.lines.iter().filter(|l| l.status == "red").count(), 2);
}

/// (492) A colon ends a line that opens a block, written always and read with or without, and
/// no other line.
#[test]
fn a_colon_ends_only_a_line_that_opens_a_block() {
    let r = rules();
    let g = logic_open(&r);
    let text = "if credits > 1000\n  idle\nelse if energy < 20% and credits > 5\n  idle\nelse\n  while credits < 5\n    idle\nuntil done\n  idle\n";
    let plain = parse(&r, &g, text);
    assert!(plain.lines.iter().all(|l| l.status != "red"), "{:?}", plain.lines);
    let written = to_text(&plain.entries);
    assert_eq!(written, coloned(text).replace("until done", "until done:"));
    assert_eq!(parse(&r, &g, &written).entries, plain.entries);
    assert_eq!(parse(&r, &g, &written.replace(':', " : ")).entries, plain.entries);
    let red = |line: &str| {
        let p = parse(&r, &g, line);
        assert_eq!(p.lines[0].status, "red", "{line}");
        assert_eq!(p.entries[0].op, Op::Unparsed { text: line.into() });
        p.lines[0].reason.clone().unwrap()
    };
    for line in ["idle:", ":", "build solar panel up to 2:", "continue:", "load {idle; dream} into B:", "BATCH x idle:"]
    {
        assert!(red(line).starts_with("only a line that opens a block"), "{line}: {}", red(line));
    }
    assert!(red("load {idle:} into B").contains("only a line that opens a block"));
    // One that doesn't read says that first.
    assert!(red("if:").starts_with("no comparison"), "{}", red("if:"));
    red("else::");
    // A name in quotes keeps its own, a note any.
    for line in ["load \"a:\" into B", "# later:"] {
        assert_ne!(parse(&r, &g, line).lines[0].status, "red", "{line}");
    }
}

#[test]
fn else_reads_writes_and_says_why_where_it_cant_stand() {
    let r = rules();
    let g = logic_open(&r);
    let text = "if energy < 20%\n  idle\nELSE\n  2x sell cloud compute\n  # a note\nidle\nif credits > 5\nelse\n";
    let p = parse(&r, &g, text);
    assert!(p.lines.iter().all(|l| l.status != "red"), "{:?}", p.lines);
    assert_eq!(p.entries[2].op, Op::Else {});
    assert!(!p.entries[2].indented() && p.entries[3].indented() && p.entries[4].indented() && !p.entries[5].indented());
    assert_eq!(p.entries[7].op, Op::Else {});
    let written = to_text(&p.entries);
    assert_eq!(written, coloned(&text.replace("ELSE", "else")));
    assert_eq!(parse(&r, &g, &written).entries, p.entries);
    let red = |t: &str| {
        let p = parse(&r, &g, t);
        p.lines.iter().find(|l| l.status == "red").and_then(|l| l.reason.clone())
    };
    assert_eq!(red("else\n").as_deref(), Some("an else needs an if before it"));
    assert_eq!(red("if free land > 0\nelse\nelse\n").as_deref(), Some("an if has one else"));
    assert_eq!(red("if free land > 0\n  idle\n  else\n").as_deref(), Some("an else needs an if before it"));
    // 438: `else if` reads (tests/else_if.rs).
    assert_eq!(red("if free land > 0\nelse if credits > 1\n"), None);
    // 311: blocks nest; an else stands at its if's depth, and a while takes none.
    assert_eq!(red("if free land > 0\nelse\n  if credits > 1\n    idle\n  else\n    idle\n"), None);
    assert_eq!(red("while free land > 0\n  idle\nelse\n").as_deref(), Some("a while has no else"));
    assert!(red("if free land > 0\nelse idle\n").is_some());
    // A red else's body lines are red too: nothing above them opens a block.
    let p = parse(&r, &g, "else\n  idle\n");
    assert_eq!(p.lines[1].reason.as_deref(), Some("an indented line needs an if or while before it"));
    // Held as unparsed lines, the view says why each one doesn't read.
    let mut g = g;
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: p.entries }).unwrap();
    let v = r.view(&g);
    assert_eq!(v.programs[0].errors[0].as_deref(), Some("an else needs an if before it"));
}

#[test]
fn notes_in_a_body_ride_with_it_and_cost_nothing() {
    let r = rules();
    let mut g = logic_open(&r);
    let p = parse(&r, &g, "if credits > 999999\n  # never\n  idle\nidle\n# end\n");
    assert!(p.entries[1].indented(), "a note may sit in a body");
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: p.entries }).unwrap();
    use crate::state::LineOutcome as O;
    // The false `if` takes the day's step; its body (note aside) is jumped.
    r.advance(&mut g, 1);
    let lines = outcomes(&g);
    assert_eq!(lines[..3], [Some(O::False), None, Some(O::Jumped)]);
    r.advance(&mut g, 1);
    let lines = outcomes(&g);
    assert_eq!(lines[3], Some(O::Ran));
    assert_eq!((lines[1], lines[4]), (None, None));
}

#[test]
fn locked_lines_are_amber_accepted_and_kept() {
    let r = rules();
    // A fresh game: no program logic, no `if`.
    let mut g = r.new_game(1);
    let text = "if energy > 50%\n  build launch pad\nfund foundation_grant max\nresearch dream_protocols\nidle\n";
    let p = parse(&r, &g, text);
    let st: Vec<_> = p.lines.iter().map(|l| l.status).collect();
    assert_eq!(st, ["amber", "amber", "amber", "amber", "ok", "blank"]);
    assert_eq!(
        p.lines[0].reason.as_deref(),
        Some(programs::IF_LOCKED),
        "a block names its research, program logic or not"
    );
    assert!(p.lines[1].reason.as_deref().is_some_and(|w| w.contains("program logic")));
    // `set_program` takes what this run hasn't unlocked; the view says why each waits.
    r.apply(&mut g, &Action::SetProgram { program: 0, entries: p.entries.clone() }).unwrap();
    let v = crate::view::build(&r, &g);
    assert_eq!(v.programs[0].locked.iter().filter(|l| l.is_some()).count(), 4);
    // Program logic open, `if` not yet: the `if` is still amber, the rest move on.
    g.career.flags.insert(programs::LOGIC_FLAG.into());
    let p = parse(&r, &g, text);
    assert_eq!(p.lines[0].status, "amber");
    assert!(p.lines[0].reason.as_deref().is_some_and(|w| w.contains("Conditional Logic")));
}

#[test]
fn a_loadout_with_locked_lines_loads_at_a_fresh_reset_and_keeps_them() {
    let r = rules();
    let mut g = r.new_game(1);
    let entries = parse(&r, &logic_open(&r), L5).entries;
    g.career.library.push(Loadout::new("L5", entries.clone()));
    // A fresh run: nothing of it open but plain commands.
    assert!(!programs::logic_unlocked(&g));
    r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 0 }).unwrap();
    assert_eq!(g.run.programs[0].entries, entries);
    r.advance(&mut g, 5);
    assert_eq!(g.run.programs[0].entries, entries, "kept while they wait");
    let v = crate::view::build(&r, &g);
    assert!(v.programs[0].locked.iter().filter(|l| l.is_some()).count() > 20);
    // Saved again from the program, it round-trips through the library.
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "again".into() }).unwrap();
    assert_eq!(g.career.library[1].entries, entries);
}

#[test]
fn the_written_up_loadouts_read_without_a_red_line() {
    let r = rules();
    let g = logic_open(&r);
    for text in [
        include_str!("programs/L4_program1.txt"),
        include_str!("programs/L4_program2.txt"),
        include_str!("programs/L5_program3.txt"),
    ] {
        let p = parse(&r, &g, text);
        assert!(p.lines.iter().all(|l| l.status != "red"), "{:?}", p.lines);
        // Written back, it reads to the same lines.
        let back = to_text(&p.entries);
        assert_eq!(parse(&r, &g, &back).entries, p.entries, "{back}");
    }
}

#[test]
fn hand_entries_match_the_text_form() {
    // The text of a held program is what the editor shows; an empty program is empty text.
    assert_eq!(to_text(&[]), "");
    let e = vec![Entry::command("idle", 3), Entry::new(Op::Note { text: String::new() })];
    assert_eq!(to_text(&e), "3x idle\n#\n");
}

#[test]
fn the_instruction_panel_lists_what_is_revealed_and_each_line_reads() {
    use crate::program_text::{else_indent, instructions};
    let r = rules();
    let mut g = logic_open(&r);
    // 452: no Metaprogramming entry before its research.
    let early = instructions(&r, &g, "", 0);
    assert!(!early.iter().any(|x| x.name == "Metaprogramming"));
    assert!(!early
        .iter()
        .flat_map(|x| x.all())
        .any(|i| i.label.starts_with("retire") || i.label.starts_with("load {")));
    super::open_meta(&mut g);
    // 487: with no variable, `<variable> = <value>` is a form to fill in, grayed.
    var(&r, &mut g, "MODE", f("0"));
    let groups = instructions(&r, &g, "", 0);
    let names: Vec<_> = groups.iter().map(|x| x.name).collect();
    assert_eq!(names.first(), Some(&"Commands"));
    assert_eq!(names.last(), Some(&"Control flow"));
    // Every entry and every filled choice reads back as a line, none red at the top level (496: but
    // a list's lookup, grayed while the program has no list to read).
    let forms = |i: &&crate::program_text::Instruction| i.label != "<variable> = <list>[<number>]" || !i.unavailable;
    for item in groups.iter().flat_map(|x| x.all()).filter(forms) {
        for text in std::iter::once(&item.text).chain(item.choices.iter().map(|c| &c.text)) {
            let p = parse(&r, &g, text);
            assert_ne!(p.lines[0].status, "red", "{text}: {:?}", p.lines[0]);
        }
    }
    let flow = &groups.last().unwrap().items;
    let ifs = flow.iter().find(|i| i.label == "if <reading> <comparison> N:").unwrap();
    assert!(ifs.choices.iter().any(|i| i.text == "if energy > 0%:"), "{ifs:?}");
    assert!(ifs.choices.iter().any(|i| i.text == "if credits > 0:"), "{ifs:?}");
    assert!(flow.iter().all(|i| !i.text.starts_with("else")), "no else at the top of an empty program");
    // 334: one entry per shape, filled with a valid thing; 359: an optional part in
    // brackets on the one entry.
    let build = groups.iter().find(|x| x.name == "Build").unwrap();
    let shape = build.items.iter().find(|i| i.label == "build <building> [up to N]").unwrap();
    assert!(shape.choices.iter().any(|c| c.name == "Solar Panel" && c.text == "build solar panel"), "{shape:?}");
    assert_eq!(build.items.len(), 2, "build [up to N] and buy land: {build:?}");
    // 359: Metaprogramming: load, assign processors, set speed (the speeds the player
    // has, and pause) and retire.
    let meta = groups.iter().find(|x| x.name == "Metaprogramming").unwrap();
    let speed = meta.items.iter().find(|i| i.label == "set speed <speed | pause>").unwrap();
    let speeds: Vec<&str> = speed.choices.iter().map(|c| c.text.as_str()).collect();
    assert_eq!(
        speeds,
        ["set speed pause", "set speed 1x", "set speed 3x", "set speed 10x"],
        "no 50x before Accelerated Scheduling"
    );
    assert_eq!(speed.text, "set speed 10x");
    // 360: `assign processors A 2`, the tab by its letter; 393: the label as the line.
    let assign = meta.items.iter().find(|i| i.label == "assign processors <tab> <N | all>").expect("assign");
    assert!(assign.text.starts_with("assign processors A "), "{meta:?}");
    // `else` fits below an `if` or its body, never below a plain line or a second time.
    let text = "if credits > 0\n  idle\nidle\nif energy > 0%\nelse\n  idle";
    // On the `if` line it would take the body: only at the body's end.
    let fits = |text: &str, cursor: usize| else_indent(&r, &g, text, cursor).is_some();
    assert!(!fits(text, 0) && fits(text, 1));
    assert!(!fits(text, 2) && !fits(text, 3) && !fits(text, 4));
    assert!(fits("if credits > 0", 0) && fits("if credits > 0\n  idle\n\nidle", 1));
    // 311: an `if` in a body takes its `else` at its own indent, which the entry carries; a
    // `while` is listed once.
    let nested = "while credits < 5\n  if credits > 0\n    idle";
    assert_eq!(crate::program_text::else_indent(&r, &g, nested, 2).as_deref(), Some("  "));
    // 322: tab indents (pasted text) step back a tab, not two bytes: the inner `if`'s else.
    let tabs = "if credits > 0\n\tif energy > 50%\n\t\tidle";
    assert_eq!(crate::program_text::else_indent(&r, &g, tabs, 2).as_deref(), Some("\t"));
    let flow = instructions(&r, &g, nested, 2).pop().unwrap().items;
    assert!(flow.iter().any(|i| i.text == "  else:"), "{flow:?}");
    // 438: `else if` where an `else` fits, its choices indented alike; and between a body
    // and its `else`, where a second `else` doesn't fit.
    let forms = |f: &[crate::program_text::Instruction]| f.iter().flat_map(|i| i.forms.clone()).collect::<Vec<_>>();
    let under = forms(&flow);
    let else_ifs = under.iter().find(|i| i.label == "else if <reading> <comparison> N:").expect("else if");
    assert!(else_ifs.text.starts_with("  else if "), "{else_ifs:?}");
    assert!(else_ifs.choices.iter().any(|c| c.text == "  else if credits > 0:"), "{else_ifs:?}");
    let chain = "if credits > 0\n  idle\nelse\n  idle";
    let flow = instructions(&r, &g, chain, 1).pop().unwrap().items;
    assert!(forms(&flow).iter().any(|i| i.text.starts_with("else if ")) && flow.iter().all(|i| i.text != "else:"));
    let flow = instructions(&r, &g, chain, 3).pop().unwrap().items;
    assert!(
        forms(&flow).is_empty() && flow.iter().all(|i| !i.text.starts_with("else")),
        "nothing follows an else: {flow:?}"
    );
    assert_eq!(flow.iter().filter(|i| i.text.starts_with("while ")).count(), 1, "{flow:?}");
    assert!(flow.iter().any(|i| i.text == "while credits < 1000:"), "{flow:?}");
    // Only what can be used now: before program logic, nothing locked (amber) is listed.
    let fresh = r.new_game(1);
    let groups = instructions(&r, &fresh, "", 0);
    assert!(groups.iter().all(|x| x.name != "Build"), "{groups:?}");
    for item in groups.iter().flat_map(|x| x.all()) {
        let p = parse(&r, &fresh, &item.text);
        assert!(["ok", "note"].contains(&p.lines[0].status), "{}: {:?}", item.text, p.lines[0]);
    }
    assert!(!groups.is_empty(), "the commands are usable on a fresh career");
}

/// 393: the list shows one form each and no old one: the pad commands only as the Pads
/// group's `load pads [good]` and `launch pads [good]`, the Fund commands as one `fund
/// <ideology>` beside `fund <project>`, the Overclock commands as one entry.
#[test]
fn the_instruction_panel_lists_only_the_short_forms() {
    use crate::program_text::instructions;
    let r = rules();
    let mut g = logic_open(&r);
    g.career.completed_quests.insert("qfull_load".into());
    g.run.research.insert("geopolitical_intelligence".into());
    g.career.flags.insert("overclocking".into());
    super::support::own(&mut g, "launch_pad", 1);
    super::open_meta(&mut g);
    var(&r, &mut g, "MODE", f("0"));
    r.advance(&mut g, 1);
    let groups = instructions(&r, &g, "", 0);
    let group = |name: &str| groups.iter().find(|x| x.name == name).unwrap_or_else(|| panic!("{name}: {groups:?}"));
    let labels = |name: &str| group(name).items.iter().map(|i| i.label.as_str()).collect::<Vec<_>>();
    assert_eq!(
        labels("Pads"),
        ["load pads [good] [above N | N%]", "launch pads [good]", "set pads <good | all> N", "prioritize <good>"]
    );
    let load = &group("Pads").items[0];
    assert_eq!((load.text.as_str(), load.card.as_deref()), ("load pads", Some("help:load_pads")));
    // A choice per traded good seen so far (titanium, on a new game), after every pad.
    assert_eq!(load.choices[0].text, "load pads");
    assert!(load.choices.iter().any(|c| c.text == "load pads titanium"), "{load:?}");
    let commands = labels("Commands");
    assert!(commands.contains(&"overclock <mining | factories>"), "{commands:?}");
    assert!(commands.iter().all(|l| !l.contains("pads") && !l.starts_with("fund")), "{commands:?}");
    let over = group("Commands").items.iter().find(|i| i.label.starts_with("overclock")).unwrap();
    let texts: Vec<&str> = over.choices.iter().map(|c| c.text.as_str()).collect();
    assert_eq!(texts, ["overclock mining", "overclock factories"]);
    let rp = labels("Research and projects");
    // 431: a Fund line's optional `up to rank K`.
    assert!(rp.contains(&"fund <ideology>"), "{rp:?}");
    let fund = group("Research and projects").items.iter().find(|i| i.label.starts_with("fund <ideology>")).unwrap();
    let ranked = &fund.forms[0];
    assert_eq!(ranked.label, "fund <ideology> up to rank K");
    assert_eq!(ranked.choices[0].text, "fund nationalists up to rank 2");
    let texts: Vec<&str> = fund.choices.iter().map(|c| c.text.as_str()).collect();
    assert_eq!(texts, ["fund nationalists", "fund humanists", "fund rationalists"]);
    let meta = labels("Metaprogramming");
    assert!(meta.contains(&"set speed <speed | pause>") && meta.contains(&"assign processors <tab> <N | all>"));
    // No old form anywhere in the list, and every line reads.
    for item in groups.iter().flat_map(|x| x.all()) {
        for text in [&item.label, &item.text].into_iter().chain(item.choices.iter().map(|c| &c.text)) {
            for old in ["launch full", "load launch", "game speed", "spare", "load pads all", "launch pads all"] {
                assert!(!text.contains(old), "{text}");
            }
        }
        // 496: a list's lookup is grayed while the program has no list to read.
        if item.label == "<variable> = <list>[<number>]" && item.unavailable {
            continue;
        }
        for text in std::iter::once(&item.text).chain(item.choices.iter().map(|c| &c.text)) {
            assert_ne!(parse(&r, &g, text).lines[0].status, "red", "{text}");
        }
    }
}

#[test]
fn the_instruction_panel_does_not_grow_with_content() {
    // 334: one entry per shape; every visible building is a choice of the build shapes,
    // never an entry of its own, and owning one more building of each adds no entry.
    use crate::program_text::instructions;
    let r = rules();
    let mut g = logic_open(&r);
    let entries = |g: &GameState| instructions(&r, g, "", 0).iter().map(|x| x.items.len()).sum::<usize>();
    let groups = instructions(&r, &g, "", 0);
    let build = groups.iter().find(|x| x.name == "Build").unwrap();
    let visible = r.view(&g).buildings.iter().filter(|b| b.visible).count();
    assert!(visible >= 2, "{visible}");
    assert_eq!(build.items.len(), 2);
    assert_eq!(build.items[0].choices.len(), visible, "{build:?}");
    let before = entries(&g);
    let switchable: Vec<String> =
        r.view(&g).buildings.iter().filter(|b| b.visible && b.pausable).map(|b| b.id.to_string()).collect();
    for id in switchable {
        let n = g.owned(&id) + 1;
        super::support::own(&mut g, &id, n);
    }
    let run = instructions(&r, &g, "", 0).into_iter().find(|x| x.name == "Buildings on/off").unwrap();
    assert_eq!(run.items.len(), 1, "{run:?}");
    // At most the `run` shape is new (its first switchable building now owned).
    assert!(entries(&g) <= before + 1, "{before} -> {}", entries(&g));
}
