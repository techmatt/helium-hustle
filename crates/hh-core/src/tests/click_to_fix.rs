//! (615) The Text mode's click-to-fix (`program_text::fixes`) and the `total processors` reading.

use super::support::{assign, everything_open, own, red, var};
use super::{all_lines_open, f, logic_open, rules};
use crate::modules::programs;
use crate::program_text::{fixes, parse, parse_draft, FixKind};
use crate::state::{Entry, GameState, Reading, VarType, VarValue};
use crate::{Fx, Rules};

/// `text` once the fix of line `line` is clicked; `None` with none offered. Every offer is held to
/// its promise: the line reads then, and no other goes red.
fn clicked(r: &Rules, g: &GameState, text: &str, line: usize) -> Option<String> {
    let fix = fixes(r, g, text, 0).into_iter().find(|x| x.line == line)?;
    let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
    let down = match fix.kind {
        FixKind::Line => {
            assert_eq!(fix.at, line);
            lines[line] = fix.text;
            0
        }
        FixKind::Var => {
            lines.insert(fix.at, fix.text);
            1
        }
    };
    let new = lines.join("\n");
    let (was, now) = (parse_draft(r, g, text, 0).lines, parse_draft(r, g, &new, 0).lines);
    assert_ne!(now[line + down].status, "red", "{text:?} -> {new:?}: {:?}", now[line + down].reason);
    assert!(now.iter().filter(|l| l.status == "red").count() < was.iter().filter(|l| l.status == "red").count());
    Some(new)
}

fn fixed(r: &Rules, g: &GameState, text: &str) -> Option<String> {
    let line = parse_draft(r, g, text, 0).lines.iter().position(|l| l.status == "red").expect(text);
    clicked(r, g, text, line)
}

fn open(r: &Rules) -> GameState {
    let mut g = everything_open(r, &["geopolitical_intelligence", "trade_promotion"]);
    for (name, v) in [("RESERVE", "3000"), ("STAGE_1", "1")] {
        var(r, &mut g, name, f(v));
    }
    var(r, &mut g, "AXIS", VarValue::named(VarType::Ideology, "humanist").unwrap());
    var(r, &mut g, "GOOD", VarValue::named(VarType::Resource, "titanium").unwrap());
    g
}

#[test]
fn a_word_one_letter_off_is_put_right() {
    let r = rules();
    let g = open(&r);
    for (typed, right) in [
        // Swapped, missing, extra, wrong.
        ("sell cluod compute", "sell cloud compute"),
        ("sell clud compute", "sell cloud compute"),
        ("sell cloudd compute", "sell cloud compute"),
        ("sell cloyd compute", "sell cloud compute"),
        ("4x sell cluod  compute", "4x sell cloud  compute"),
        ("if credits < 5:\n  sell cluod compute", "if credits < 5:\n  sell cloud compute"),
        ("biuld solar panel up to 3", "build solar panel up to 3"),
        ("whlie credits < 5:\n  idle", "while credits < 5:\n  idle"),
        ("fi credits < 5\n  idle", "if credits < 5:\n  idle"),
        ("if credits < 5:\n  idle\nesle:\n  idle", "if credits < 5:\n  idle\nelse:\n  idle"),
        ("untl done:\n  idle", "until done:\n  idle"),
        ("if fre processors > 0:\n  idle", "if free processors > 0:\n  idle"),
        ("load pads heluim-3", "load pads helium-3"),
        ("set pads titanum 2", "set pads titanium 2"),
        ("fund humanits up to rank 2", "fund humanists up to rank 2"),
        ("AXIS = rationalst", "AXIS = rationalist"),
        // A variable, by its own name.
        ("if credits < RESERV:\n  idle", "if credits < RESERVE:\n  idle"),
        ("RESEVRE = 5", "RESERVE = 5"),
        ("RESERBEx idle", "RESERVEx idle"),
        ("RESERVE = RESERVEE-1", "RESERVE = RESERVE-1"),
        ("promote GOD", "promote GOOD"),
        // Made twice in a line, and inside braces.
        ("RESEVRE = RESEVRE + 1", "RESERVE = RESERVE + 1"),
        ("if RESEVRE > 5 and RESEVRE < 9:\n  idle", "if RESERVE > 5 and RESERVE < 9:\n  idle"),
        ("load {RESEVRE = 5} into B", "load {RESERVE = 5} into B"),
        // The game's words, typed in capitals or a letter long.
        ("if CREDTS > 5:\n  idle", "if credits > 5:\n  idle"),
        ("RESERVE = CREDTS", "RESERVE = credits"),
        ("SELL CLUOD COMPUTE", "SELL cloud COMPUTE"),
        ("f credits < 5\n  idle", "if credits < 5:\n  idle"),
        ("fund AXSI up to rank 2", "fund AXIS up to rank 2"),
    ] {
        assert_eq!(fixed(&r, &g, typed).as_deref(), Some(right), "{typed:?}");
    }
    // A list of the draft's.
    let list = "NUMS = [1, 2]\nRESERVE = NUMZ[1]";
    assert_eq!(fixed(&r, &g, list).as_deref(), Some("NUMS = [1, 2]\nRESERVE = NUMS[1]"));
}

#[test]
fn no_word_is_offered_that_is_unmet_or_unsure() {
    let r = rules();
    // Early: no pads, Helium-3 or Refinery seen yet. The same slips are put right once they are.
    let early = all_lines_open(&r);
    let g = open(&r);
    for typed in ["load pads heluim-3", "build refinry", "if heluim-3 > 5:\n  idle"] {
        assert_eq!(fixed(&r, &early, typed), None, "{typed:?}");
        assert!(fixed(&r, &g, typed).is_some(), "{typed:?}");
    }
    // Two variables one letter away: neither, and no new one.
    let mut two = g.clone();
    for name in ["LOW", "NOW"] {
        var(&r, &mut two, name, f("1"));
    }
    assert_eq!(fixed(&r, &two, "if credits < POW:\n  idle"), None);
    // Two letters off, two words off, a word inside a saved program's name, code in braces.
    for typed in ["sell cluod copmute", "sell clod computr", "sell clowns", "load {sell cluod compute} into B"] {
        assert_eq!(fixed(&r, &g, typed), None, "{typed:?}");
    }
    // A digit is no letter: another variable of a series is a new one.
    assert_eq!(fixed(&r, &g, "STAGE_2 = 5").as_deref(), Some("var STAGE_2 = 5\nSTAGE_2 = 5"));
}

#[test]
fn a_missing_variable_gets_its_var_line() {
    let r = rules();
    let g = open(&r);
    let first = "if timeline = 1:\n  idle\nelse if timeline = 2:\n  ACTIVE_IDEOLOGY=rationalist\n";
    assert_eq!(clicked(&r, &g, first, 3), Some(format!("var ACTIVE_IDEOLOGY = rationalist\n{first}")));
    for (typed, line) in [
        // Its own value; the first line that gives one, before or after the red line clicked.
        ("STEP = 2\nSTEP = 5", "var STEP = 2"),
        ("if STEP > 1:\n  STEP = 7", "var STEP = 7"),
        ("fund IDEAL up to rank 2\nIDEAL = humanist", "var IDEAL = humanist"),
        // A resource's name is the resource where another line says so, else its amount.
        ("METAL = titanium\npromote METAL", "var METAL = titanium"),
        ("METAL = titanium\nif METAL demand > 5%:\n  idle", "var METAL = titanium"),
        ("MARK = credits\nbuild solar panel up to MARK", "var MARK = 0"),
        // Only a number's place.
        ("if credits < FLOOR:\n  idle", "var FLOOR = 0"),
        ("COUNT = COUNT + 1", "var COUNT = 0"),
        ("4x idle\nCOUNT x idle", "var COUNT = 0"),
        ("LEFT = free land", "var LEFT = 0"),
        ("load {STEP = 3} into B", "var STEP = 3"),
    ] {
        assert_eq!(fixed(&r, &g, typed), Some(format!("{line}\n{typed}")), "{typed:?}");
    }
    // Below the `var` lines there, blank lines and notes left as they are; else first.
    assert_eq!(
        fixed(&r, &g, "# mine\nvar AA = 1\n# more\nvar BB = 2\n\nSTEP = 2").as_deref(),
        Some("# mine\nvar AA = 1\n# more\nvar BB = 2\nvar STEP = 2\n\nSTEP = 2")
    );
    // The 0 that nothing gives is left selected, a value that a line gives isn't.
    let select = |text: &str| fixes(&r, &g, text, 0)[0].select;
    assert_eq!(select("if credits < FLOOR:\n  idle"), Some((12, 13)));
    assert_eq!(select("FLOOR = 0"), None);
}

#[test]
fn no_var_line_where_its_value_is_a_guess() {
    let r = rules();
    let g = open(&r);
    for typed in [
        // A name nothing gives; a resource's name alone, the resource or its amount.
        "promote METAL",
        "if IDEAL = humanist:\n  idle",
        "fund SHIP",
        "METAL = titanium",
        "METAL = GOOD",
        // Two types.
        "STEP = 2\npromote STEP",
        "STEP = 2\nSTEP = humanist",
        "IDEAL = humanist\nif credits < IDEAL:\n  idle",
        // Two missing on one line, or a form wrong too.
        "if FIRST < SECOND:\n  idle",
        "SET STEP = 1",
        "step = 1",
    ] {
        assert_eq!(fixed(&r, &g, typed), None, "{typed:?}");
    }
    // Before variables open.
    assert_eq!(fixed(&r, &logic_open(&r), "STEP = 2"), None);
}

/// Each error that spells out one exact line, with what a click makes of it. The words are in the
/// error's own message, so a reworded one that no longer gives its fix fails here.
#[test]
fn an_error_that_gives_the_exact_line_is_a_click() {
    let r = rules();
    let mut g = open(&r);
    for id in ["cutter", "foundation_grant"] {
        g.career.unlocked.projects.insert(id.into());
    }
    var(&r, &mut g, "XY", f("1"));
    for (typed, right, says) in [
        ("SET XY = 1", "XY = 1", "XY = 1"),
        ("set xy = 1", "XY = 1", "XY = 1"),
        ("xy = 1", "XY = 1", "(XY)"),
        ("xy = xy + 1", "XY = xy + 1", ""),
        ("var step = 3", "var STEP = 3", "(STEP)"),
        ("nums = [1, 2]", "NUMS = [1, 2]", "(NUMS)"),
        ("var NUMS = [1, 2]", "NUMS = [1, 2]", "NUMS = [a, b, c]"),
        ("load pads 100", "load pads above 100", "load pads above 100"),
        ("load pads 25%", "load pads above 25%", "load pads above 25%"),
        ("2x load pads helium-3 100", "2x load pads helium-3 above 100", "load pads helium-3 above 100"),
        ("XY x load pads 5", "XY x load pads above 5", "load pads above 5"),
        ("XYx load pads titanium 25%", "XYx load pads titanium above 25%", "load pads titanium above 25%"),
        ("idle 3", "3x idle", "3x idle"),
        ("sell cloud compute x4", "4x sell cloud compute", "4x sell cloud compute"),
        ("fund humanists up to 2", "fund humanists up to rank 2", "up to rank K"),
        ("fund AXIS 5 up to 2", "", ""),
        ("if land < 5:\n  idle", "if free land < 5:\n  idle", "free land"),
        ("XY = land", "XY = free land", "free land"),
        ("if cutter not completed:\n  idle", "if cutter not complete:\n  idle", "cutter not complete"),
        ("if not cutter complete:\n  idle", "if cutter not complete:\n  idle", "cutter not complete"),
        (
            "if credits > 5 and foundation grant researched:\n  idle",
            "if credits > 5 and foundation grant complete:\n  idle",
            "foundation grant complete",
        ),
        ("while programming complete\n  idle", "while programming researched:\n  idle", "programming researched"),
    ] {
        let why = parse(&r, &g, typed).lines.remove(0).reason.unwrap_or_default();
        if right.is_empty() || typed == "xy = xy + 1" {
            // Still red after the one change.
            assert_eq!(fixed(&r, &g, typed), None, "{typed:?}: {why}");
            continue;
        }
        assert!(why.contains(says), "{typed:?}: {why}");
        assert_eq!(fixed(&r, &g, typed).as_deref(), Some(right), "{typed:?}: {why}");
    }
    // One that names two forms, a form to fill in, an example, or no line at all.
    for typed in [
        "if processors < 2:\n  idle",
        "XY = processors",
        "set pads titanium",
        "launch pads above 5",
        "assign processors B all - 1",
        "idle:",
        "idle # later",
        "XY",
        "AXIS = 5",
        "if foundation grant completed < 1:\n  idle",
        "if programming completed < 1:\n  idle",
        "idle\nvar STEP = 1",
        "XY = 1 / 2",
        "load {idle 3} into B",
        // 617: a resource is no count.
        "GOOD x load pads 5",
    ] {
        assert_eq!(fixed(&r, &g, typed), None, "{typed:?}");
    }
}

#[test]
fn a_line_that_reads_has_no_fix() {
    let r = rules();
    let g = open(&r);
    let text = "# note\nvar STEP = 1\n\nif credits < STEP:\n  idle\nsell cluod compute";
    let all = fixes(&r, &g, text, 0);
    assert_eq!(all.iter().map(|x| x.line).collect::<Vec<_>>(), [5]);
    assert_eq!(fixes(&r, &g, "idle", 0), []);
}

/// `total processors` is the Processors row's total, whatever is unpaid or assigned.
#[test]
fn total_processors_reads_the_rows_total() {
    let r = rules();
    let mut g = logic_open(&r);
    own(&mut g, "data_center", 1);
    let read = |g: &GameState, what: Reading| programs::reading(&r, g, &what);
    let holds = |g: &GameState, line: &str| {
        let e: Entry = parse(&r, g, line).entries.remove(0);
        let crate::state::Op::If { when } = &e.op else { panic!("{line}: {e:?}") };
        let (c, v) = (&when.first, read(g, when.first.reading.clone()).unwrap());
        if c.cmp == crate::state::Cmp::Lt {
            v < c.value
        } else {
            v > c.value
        }
    };
    assert_eq!(programs::assigned(&g), 1);
    assert!(holds(&g, "if total processors < 2:"));
    assert!(!holds(&g, "if free processors > 0:"));
    own(&mut g, "data_center", 2);
    assert!(!holds(&g, "if total processors < 2:"));
    // As the row counts them: a Cryo Data Center's, one unpaid, and one switched off.
    own(&mut g, "superconductive_data_center", 1);
    let row = |g: &GameState| Some(Fx::from_int(i64::from(r.view(g).processors)));
    let all = read(&g, Reading::TotalProcessors);
    assert_eq!(all, row(&g));
    assert!(all > Some(f("3")), "{all:?}");
    g.run.buildings.get_mut("data_center").unwrap().unpaid = 2;
    crate::modules::economy::refresh(&mut g);
    assert_eq!(read(&g, Reading::TotalProcessors), all, "unpaid ones still count");
    g.run.buildings.get_mut("data_center").unwrap().active = 1;
    crate::modules::economy::refresh(&mut g);
    assert_eq!(read(&g, Reading::TotalProcessors), row(&g));
    assert!(read(&g, Reading::TotalProcessors) < all, "one switched off doesn't");
    assign(&r, &mut g, 0, 2);
    assert_eq!(read(&g, Reading::TotalProcessors), row(&g));
}

/// (617) A percent of what is no reading at all: the words are what is wrong, not the %.
#[test]
fn an_unknown_reading_is_named_with_or_without_a_percent() {
    let r = rules();
    let g = open(&r);
    for what in ["foo demand", "foo"] {
        let plain = red(&r, &g, &format!("if {what} > 60:")).unwrap();
        assert_eq!(red(&r, &g, &format!("if {what} > 60%:")), Some(plain), "{what}");
    }
    assert!(red(&r, &g, "if credits per day > 5%:").unwrap().contains("is not a percent"));
    assert_eq!(red(&r, &g, "if titanium demand > 60%:"), None);
}

#[test]
fn bare_processors_is_told_both_readings() {
    let r = rules();
    let g = open(&r);
    let both = "write total processors or free processors";
    for line in ["if processors < 2:", "while processors < 50%:", "RESERVE = processors"] {
        assert_eq!(red(&r, &g, line).as_deref(), Some(both), "{line}");
    }
    assert!(red(&r, &g, "if total processors < 50%:").unwrap().contains("a count, not a percent"));
    for line in ["while total processors < RESERVE:", "RESERVE = total processors", "else if total processors < 2:"] {
        let text = format!("if credits > 1:\n  idle\n{line}");
        assert!(parse(&r, &g, &text).lines[2].status != "red", "{line}");
    }
    let v = r.view(&g);
    let at = |x: Reading| v.readings.iter().position(|o| o.reading == x).unwrap();
    assert_eq!(at(Reading::TotalProcessors), at(Reading::FreeProcessors) + 1);
    let o = &v.readings[at(Reading::TotalProcessors)];
    assert_eq!((o.label.as_str(), o.section), ("Total processors", "Capacity"));
}
