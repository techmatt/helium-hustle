//! (496) A program's lists (docs/rules/programs-lists.md): the line that writes one, free, and the
//! line that reads one.

use super::support::{assign, everything_open, own, put_ok, var, why, write};
use super::{f, outcomes, rules};
use crate::fx::Fx;
use crate::program_highlight::tokens;
use crate::program_text::{complete, entry_text, inline_lines, instructions, parse, parse_line, to_text};
use crate::state::{Entry, GameState, LineOutcome as O, Op, ResultKind, VarType, VarValue};
use crate::{Action, Rules};

const TWO: &str = "PROJECT_LIST = [foundation grant, lunar cartography, cutter]\nACTIVE = PROJECT_LIST[run number]\n";

fn game(r: &Rules) -> GameState {
    let mut g = everything_open(r, &[]);
    var(r, &mut g, "ACTIVE", VarValue::named(VarType::Project, "ship_cutter").unwrap());
    var(r, &mut g, "GOOD", VarValue::named(VarType::Resource, "titanium").unwrap());
    var(r, &mut g, "COUNT", f("2"));
    g
}

/// Each line's reason, `None` for one that isn't red.
fn reds(r: &Rules, g: &GameState, text: &str) -> Vec<Option<String>> {
    let red = |l: crate::program_text::TextLine| (l.status == "red").then(|| l.reason.unwrap_or_default());
    parse(r, g, text).lines.into_iter().map(red).collect()
}

fn holds(g: &GameState, name: &str) -> VarValue {
    g.run.variables[name].clone()
}

#[test]
fn both_lines_read_and_write_back() {
    for (typed, line) in [
        ("A_LIST=[ Foundation Grant,lunar_cartography ]", "A_LIST = [foundation grant, lunar cartography]"),
        ("A_LIST = [1, 2.50, -3]", "A_LIST = [1, 2.5, -3]"),
        ("A_LIST = [he3, titanium, titanium]", "A_LIST = [helium-3, titanium, titanium]"),
        ("A_LIST = [humanists]", "A_LIST = [humanist]"),
        ("X1=A_LIST[ RUN  NUMBER ]", "X1 = A_LIST[run number]"),
        ("X1 = A_LIST [2]", "X1 = A_LIST[2]"),
        ("X1 = A_LIST[COUNT]", "X1 = A_LIST[COUNT]"),
        ("X1 = A_LIST[energy%]", "X1 = A_LIST[energy%]"),
        ("X1 = A_LIST[GOOD demand]", "X1 = A_LIST[GOOD demand]"),
        ("X1 = A_LIST[SHIP completed]", "X1 = A_LIST[SHIP completed]"),
        ("X1 = A_LIST[-1]", "X1 = A_LIST[-1]"),
    ] {
        let (op, var) = parse_line(typed).unwrap_or_else(|e| panic!("{typed}: {e}"));
        let e = Entry { var, ..Entry::new(op) };
        assert_eq!(entry_text(&e), line, "{typed}");
        let json = serde_json::to_string(&e).unwrap();
        assert_eq!(serde_json::from_str::<Entry>(&json).unwrap(), e, "{json}");
        assert!(crate::modules::programs::names_exist(&e.op), "{line}: kept in a save");
    }
}

#[test]
fn a_line_with_a_mistake_says_what_to_write() {
    for (line, says) in [
        ("A_LIST = [1, 2", "closing bracket"),
        ("A_LIST = []", "at least one entry"),
        ("A_LIST = [1,, 2]", "an empty entry"),
        ("A_LIST = [1, 2,]", "an empty entry"),
        ("A_LIST = [1, [2]]", "holds no lists"),
        ("A_LIST = [COUNT, 2]", "written out"),
        ("A_LIST = [run number]", "written out"),
        ("A_LIST = [land]", "can't hold Land"),
        ("a_list = [1]", "a list's name is in capitals (A_LIST)"),
        ("ENERGY = [1]", "can't be a list"),
        ("L = [1, 2]", "a list's name is capital letters"),
        ("1ST_LIST = [cutter]", "a list's name is capital letters"),
        ("MY LIST = [cutter]", "a list's name is capital letters"),
        ("X = A_LIST[1]", "a variable's name is capital letters"),
        ("X1 = A_LIST[", "no closing bracket"),
        ("X1 = A_LIST[]", "which entry?"),
        ("X1 = A_LIST[1] + 2", "nothing goes after"),
        ("X1 = A_LIST[run number + 1]", "no sums"),
        ("X1 = A_LIST[OTHER[1]]", "can't pick another's"),
        ("X1 = a_list[1]", "a list's name is in capitals (A_LIST)"),
        ("X1 = X1 + A_LIST[1]", "a line of its own"),
        ("fund A_LIST[1]", "a line of its own"),
        ("build solar panel up to A_LIST[1]", "a line of its own"),
        ("if credits > A_LIST[1]", "a line of its own"),
        ("if X1 = [1, 2]", "a line of its own"),
        ("A_LIST[2] x idle", "a line of its own"),
    ] {
        let err = parse_line(line).expect_err(line);
        assert!(err.contains(says), "{line}: {err}");
    }
    for code in ["A_LIST = [1, 2]", "X1 = A_LIST[1]"] {
        let err = inline_lines(code).unwrap_err();
        assert!(err.contains("no lists in braces"), "{err}");
    }
}

/// What only the whole program shows: types, names, and which tab the list is in.
#[test]
fn a_mistake_across_lines_is_red_with_its_reason() {
    let r = rules();
    let mut g = game(&r);
    for (text, line, says) in [
        ("NUMS = [1, cutter, 3]\n", 0, "Cutter is a project, and 1 is a number"),
        ("NUMS = [cutter, 1, 3]\n", 0, "Cutter is a project, and 1 is a number"),
        ("NUMS = [cutter, titanium]\n", 0, "Titanium is a resource, and Cutter is a project"),
        ("NUMS = [1, 2]\nACTIVE = NUMS[1]\n", 1, "ACTIVE is a project, and the entries of NUMS are numbers"),
        // No resource-to-stock conversion.
        ("GOODS = [titanium]\nCOUNT = GOODS[1]\n", 1, "COUNT is a number, and the entries of GOODS are resources"),
        ("NUMS = [1, 2]\nMISSING = NUMS[1]\n", 1, "no variable MISSING"),
        ("COUNT = NUMS[1]\n", 0, "no list NUMS in this program"),
        ("COUNT = GOOD[1]\n", 0, "GOOD is a variable, not a list"),
        ("NUMS = [1, cutter]\nCOUNT = NUMS[1]\n", 1, "the list NUMS on line 1 doesn't read"),
        ("NUMS = [1]\nNUMS = [2]\n", 1, "already has a list NUMS, on line 1"),
        ("COUNT = [1]\n", 0, "COUNT is a variable: give the list another name"),
        ("NUMS = [1]\nCOUNT = NUMS\n", 1, "NUMS is a list"),
        ("NUMS = [1]\nfund NUMS\n", 1, "NUMS is a list"),
        ("NUMS = [1]\nCOUNT = NUMS[NUMS]\n", 1, "NUMS is a list"),
        ("NUMS = [1]\nCOUNT = NUMS[GOOD]\n", 1, "GOOD is a resource: a number goes there"),
        ("NUMS = [1]\nCOUNT = NUMS[1.5]\n", 1, "whole one"),
        ("MAX = [1]\n", 0, "already a name in the game"),
        ("A23456789012345678901234567890 = [1]\n", 0, "a list's name is at most"),
    ] {
        let got = reds(&r, &g, text);
        assert!(got[line].as_deref().is_some_and(|w| w.contains(says)), "{text}{got:?}");
        // The page's text and the program it makes agree: the engine takes it, that line kept red.
        let entries = parse(&r, &g, text).entries;
        put_ok(&r, &mut g, entries);
        let errors = &r.view(&g).programs[0].errors;
        assert_eq!(errors[line], got[line], "{text}");
        assert_eq!(to_text(&g.run.programs[0].entries), text);
    }
    // Another tab's list is not this one's.
    write(&r, &mut g, TWO);
    let got = reds(&r, &g, "ACTIVE = PROJECT_LIST[1]");
    assert!(got[0].as_deref().unwrap().contains("a program sees only its own lists"), "{got:?}");
    // A panel's new variable may not take a list's name.
    let add =
        Action::AddVariable { program: 1, name: "PROJECT_LIST".into(), value: f("0").into(), life: Default::default() };
    assert!(r.apply(&mut g, &add).unwrap_err().contains("is a list in Program A, line 1"));
    // A list in error keeps all its words, past `line_text_max`.
    let long = format!("LONG = [{}, cutter]", vec!["1"; 200].join(", "));
    assert_eq!(to_text(&parse(&r, &g, &long).entries).trim_end(), long);
}

#[test]
fn the_lookup_takes_the_runs_entry_and_fails_past_the_end() {
    let r = rules();
    let mut g = game(&r);
    write(&r, &mut g, TWO);
    for (run, id) in [(1, "foundation_grant"), (2, "lunar_cartography"), (3, "ship_cutter")] {
        g.career.run_number = run;
        r.advance(&mut g, 1);
        assert_eq!(outcomes(&g), [None, Some(O::Ran)]);
        assert_eq!(holds(&g, "ACTIVE"), VarValue::named(VarType::Project, id).unwrap());
    }
    g.career.run_number = 5;
    g.run.variables = g.run.declared.iter().map(|(n, d)| (n.clone(), d.start.clone())).collect();
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g), [None, Some(O::Failed)]);
    assert_eq!(why(&g, 1).as_deref(), Some("PROJECT_LIST has 3 entries, and run number is 5"));
    assert_eq!(g.run.programs[0].results.get(1).unwrap().kind, ResultKind::Failed);
    assert_eq!(holds(&g, "ACTIVE"), g.run.declared["ACTIVE"].start, "its start value");
}

#[test]
fn keys_count_from_one_and_round_down() {
    let r = rules();
    let mut g = game(&r);
    // The list below its lookup, inside a block that never runs.
    let text = |key: &str| format!("COUNT = NUMS[{key}]\nif credits < 0:\n  NUMS = [10, 20.5]\n");
    for (key, count, want) in [("1", "0", Ok("10")), ("COUNT", "2.9", Ok("20.5"))] {
        var(&r, &mut g, "COUNT", f(count));
        write(&r, &mut g, &text(key));
        r.advance(&mut g, 1);
        assert_eq!(
            holds(&g, "COUNT"),
            want.map(|v: &str| f(v).into()).unwrap_or_else(|e: &str| panic!("{e}")),
            "{key}"
        );
    }
    for (key, count, says) in [
        ("0", "7", "NUMS has 2 entries, and none is number 0"),
        ("-1", "7", "NUMS has 2 entries, and none is number -1"),
        ("3", "7", "NUMS has 2 entries, and none is number 3"),
        ("COUNT", "0.9", "NUMS has 2 entries, and COUNT rounds down to 0"),
        ("COUNT", "3", "NUMS has 2 entries, and COUNT is 3"),
        ("COUNT", "-9000000000000", "NUMS has 2 entries, and COUNT is -9000000000000"),
    ] {
        var(&r, &mut g, "COUNT", f(count));
        write(&r, &mut g, &text(key));
        r.advance(&mut g, 1);
        assert_eq!(why(&g, 0).as_deref(), Some(says), "{key}");
        assert_eq!(holds(&g, "COUNT"), f(count).into());
    }
    // A fill keeps its `%`.
    write(&r, &mut g, "NUMS = [1]\nCOUNT = NUMS[energy%]\n");
    r.advance(&mut g, 1);
    assert!(why(&g, 1).unwrap().contains(", and energy% "), "{:?}", why(&g, 1));
    // A key that reads nothing now.
    write(&r, &mut g, "NUMS = [1]\nCOUNT = NUMS[GOOD speculators]\n");
    var(&r, &mut g, "GOOD", VarValue::named(VarType::Resource, "energy").unwrap());
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[1], Some(O::Failed));
    assert!(why(&g, 1).is_some());
}

/// A program with the list, and the same without it, reach the same line on the same day.
#[test]
fn the_list_takes_no_day_and_holds_no_until_done() {
    let r = rules();
    let mut with = game(&r);
    own(&mut with, "data_center", 3);
    let mut without = with.clone();
    write(&r, &mut with, "NUMS = [1, 2]\nidle\nuntil done:\n  MORE = [3]\n  idle\nsell cloud compute\n");
    write(&r, &mut without, "idle\nuntil done:\n  idle\nsell cloud compute\n");
    // Each line's number without the lists.
    let at = |line: u32| [9, 0, 1, 9, 2, 3][line as usize];
    let mut seen = std::collections::BTreeSet::new();
    for day in 0..12 {
        r.advance(&mut with, 1);
        r.advance(&mut without, 1);
        let ran = |g: &GameState| -> Vec<usize> {
            outcomes(g).iter().enumerate().filter(|(_, o)| o.is_some()).map(|(i, _)| i).collect()
        };
        let (a, b): (Vec<u32>, Vec<u32>) =
            (ran(&with).iter().map(|&l| at(l as u32)).collect(), ran(&without).iter().map(|&l| l as u32).collect());
        assert_eq!(a, b, "day {day}");
        assert_eq!(with.run.resources, without.run.resources, "day {day}");
        seen.extend(a);
    }
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), [0, 1, 2, 3]);
    // A tab of lists alone has no line to run.
    write(&r, &mut with, "NUMS = [1, 2]\n");
    r.advance(&mut with, 1);
    assert!(r.view(&with).programs[0].status.as_ref().is_none_or(|s| s.words().contains("no lines to run")));
}

/// A line red for another list line reads again once an edit in Blocks takes that line away.
#[test]
fn a_red_line_reads_again_when_its_cause_is_gone() {
    let r = rules();
    let mut g = game(&r);
    let twice = parse(&r, &g, "NUMS = [1]\nNUMS = [2]\nCOUNT = NUMS[1]\n").entries;
    put_ok(&r, &mut g, twice);
    assert!(matches!(g.run.programs[0].entries[1].op, Op::Unparsed { .. }));
    let entries = g.run.programs[0].entries[1..].to_vec();
    r.apply(&mut g, &Action::EditProgram { program: 0, entries, from: vec![Some(1), Some(2)] }).unwrap();
    assert!(!g.run.programs[0].entries.iter().any(|e| matches!(e.op, Op::Unparsed { .. })));
    r.advance(&mut g, 1);
    assert_eq!(holds(&g, "COUNT"), f("2").into());
}

#[test]
fn both_lines_wait_for_metaprogramming() {
    let r = rules();
    let mut g = game(&r);
    g.career.flags.remove(crate::modules::programs::META_FLAG);
    let p = parse(&r, &g, TWO);
    for l in &p.lines[..2] {
        assert_eq!((l.status, l.reason.as_deref()), ("amber", Some("requires Metaprogramming")));
    }
    put_ok(&r, &mut g, p.entries);
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g), [None, None]);
    assert_eq!(holds(&g, "ACTIVE"), g.run.declared["ACTIVE"].start);
}

#[test]
fn a_saved_program_carries_its_list_and_a_later_edit_is_read_next() {
    let r = rules();
    let mut g = game(&r);
    write(&r, &mut g, TWO);
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "L".into() }).unwrap();
    // Exported and read into a game with the variable but not the list.
    let saved = serde_json::to_string(&g.career.library).unwrap();
    let mut other = game(&r);
    r.apply(&mut other, &Action::ImportLibrary { library: serde_json::from_str(&saved).unwrap() }).unwrap();
    r.apply(&mut other, &Action::LoadLoadout { loadout: 0, program: 1 }).unwrap();
    assert_eq!(to_text(&other.run.programs[1].entries), TWO);
    assign(&r, &mut other, 0, 0);
    assign(&r, &mut other, 1, 1);
    r.advance(&mut other, 1);
    assert_eq!(holds(&other, "ACTIVE"), VarValue::named(VarType::Project, "foundation_grant").unwrap());
    // Where the list's name is a variable's, both lines load red.
    r.apply(&mut other, &Action::SetProgram { program: 1, entries: vec![] }).unwrap();
    var(&r, &mut other, "PROJECT_LIST", f("1"));
    r.apply(&mut other, &Action::LoadLoadout { loadout: 0, program: 1 }).unwrap();
    assert!(other.run.programs[1].entries.iter().all(|e| matches!(e.op, Op::Unparsed { .. })));
    assert_eq!(to_text(&other.run.programs[1].entries), TWO);

    // The next lookup reads the list as edited.
    let entries = parse(&r, &g, &TWO.replace("foundation grant", "cutter")).entries;
    r.apply(&mut g, &Action::EditProgram { program: 0, entries, from: vec![Some(0), Some(1)] }).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(holds(&g, "ACTIVE"), VarValue::named(VarType::Project, "ship_cutter").unwrap());
    // The list's line taken away in Blocks: its lookup stays, red, and an undo brings both back.
    let whole = g.run.programs[0].entries.clone();
    let lookup = whole[1..].to_vec();
    r.apply(&mut g, &Action::EditProgram { program: 0, entries: lookup, from: vec![Some(1)] }).unwrap();
    let p = &r.view(&g).programs[0];
    assert!(p.errors[0].as_deref().unwrap().contains("no list PROJECT_LIST"), "{:?}", p.errors);
    r.apply(&mut g, &Action::EditProgram { program: 0, entries: whole, from: vec![None, Some(0)] }).unwrap();
    assert!(r.view(&g).programs[0].errors.iter().all(Option::is_none), "the list back, its lookup reads");
}

#[test]
fn completion_offers_lists_entries_and_keys() {
    let r = rules();
    let mut g = game(&r);
    // 563: Act 1's lists leave out the run's number.
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    let tab = |text: &str| {
        let line = text.split('\n').count() - 1;
        let c = complete(&r, &g, text, line)?;
        let typed = text.split('\n').next_back().unwrap();
        Some(format!("{}{}", &typed[..typed.len() - c.back], c.insert))
    };
    let two = |line: &str| tab(&format!("PROJECT_LIST = [cutter]\nNUMS = [1, 2]\n{line}"));
    for (typed, taken) in [
        ("ACTIVE = PRO", Some("ACTIVE = PROJECT_LIST[")),
        // Not a list of another type than X's.
        ("COUNT = PROJ", None),
        ("COUNT = NU", Some("COUNT = NUMS[")),
        ("COUNT = NUMS[run nu", Some("COUNT = NUMS[run number]")),
        ("COUNT = NUMS[run number", Some("COUNT = NUMS[run number]")),
        ("COUNT = NUMS[CO", Some("COUNT = NUMS[COUNT]")),
        ("COUNT = NUMS[cou", Some("COUNT = NUMS[COUNT]")),
        ("COUNT = NUMS[1]", None),
        ("OTHERS = [foundation g", Some("OTHERS = [foundation grant")),
        ("OTHERS = [titanium, ic", Some("OTHERS = [titanium, ice")),
        ("OTHERS = [titanium, pic", None),
        ("OTHERS = [", None),
        ("OTHERS = [titanium, ", None),
        ("COUNT = NUMS[\u{131}\u{131}", None),
    ] {
        assert_eq!(two(typed).as_deref(), taken, "{typed}");
    }
}

#[test]
fn the_instruction_list_has_an_entry_for_each() {
    let r = rules();
    let mut g = game(&r);
    let items = |g: &GameState, text: &str| {
        let meta = instructions(&r, g, text, 0).into_iter().find(|x| x.name == "Metaprogramming");
        let items: Vec<_> = meta.iter().flat_map(|x| x.all().cloned()).collect();
        let find = |l: &str| items.iter().find(|i| i.label == l).cloned();
        (find("<list> = [<entry>, <entry>, ...]"), find("<variable> = <list>[<number>]"))
    };
    let (list, lookup) = items(&g, "");
    let (list, lookup) = (list.unwrap(), lookup.unwrap());
    assert_eq!((list.text.as_str(), list.card.as_deref()), ("LIST = [1, 2, 3]", Some("help:list")));
    assert!(!list.unavailable && lookup.unavailable);
    let (list, lookup) = items(&g, &format!("{TWO}LIST = [1]\n"));
    assert_eq!(list.unwrap().text, "LIST_2 = [1, 2, 3]");
    let texts = |x: Option<crate::program_text::Instruction>| -> Vec<String> {
        x.unwrap().choices.into_iter().map(|c| c.text).collect()
    };
    // 563: Act 1 is one run, so its example is a plain number.
    assert_eq!(texts(lookup), ["COUNT = LIST[1]", "ACTIVE = PROJECT_LIST[1]"]);
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    let (_, lookup) = items(&g, &format!("{TWO}LIST = [1]\n"));
    assert_eq!(texts(lookup), ["COUNT = LIST[run number]", "ACTIVE = PROJECT_LIST[run number]"]);
    g.career.flags.remove(crate::modules::programs::META_FLAG);
    assert_eq!(items(&g, ""), (None, None));
}

#[test]
fn the_lines_take_the_colors_names_numbers_and_variables_have() {
    let kinds = |line: &str| -> Vec<(String, &'static str)> {
        let line = line.to_string();
        tokens(&line).remove(0).into_iter().map(|t| (line[t.from..t.to].to_string(), t.kind)).collect()
    };
    let own = |v: &[(&str, &'static str)]| v.iter().map(|(a, b)| (a.to_string(), *b)).collect::<Vec<_>>();
    assert_eq!(
        kinds("A_LIST = [foundation grant, 2.5]"),
        own(&[("A_LIST", "variable"), ("foundation grant", "thing"), ("2.5", "number")])
    );
    assert_eq!(kinds("X1 = A_LIST[2]"), own(&[("X1", "variable"), ("A_LIST", "variable"), ("2", "number")]));
    assert_eq!(kinds("X1 = A_LIST[COUNT]").len(), 3);
}

/// (617) A key past any list, at either end of what a number holds: the line fails, and nothing panics.
#[test]
fn a_key_as_far_as_a_number_goes_is_no_entry() {
    let r = rules();
    let just_under = Fx::MIN + Fx::parse("0.5").unwrap();
    for key in [Fx::MIN, just_under, Fx::MAX] {
        let mut g = game(&r);
        g.run.programs[0].processors = 1;
        write(&r, &mut g, "PLANS = [cutter, foundation grant]\nACTIVE = PLANS[COUNT]");
        g.run.variables.insert("COUNT".into(), VarValue::Number(key));
        let was = holds(&g, "ACTIVE");
        r.advance(&mut g, 1);
        assert_eq!((outcomes(&g)[1], holds(&g, "ACTIVE")), (Some(O::Failed), was), "{key:?}");
        assert!(why(&g, 1).is_some());
        r.view(&g);
        crate::program_hovers::program_line(&r, &g, 0, 1);
    }
    let g = game(&r);
    let reds = reds(&r, &g, "PLANS = [cutter]\nACTIVE = PLANS[-9223372036854.5]");
    assert!(reds[1].is_some());
}
