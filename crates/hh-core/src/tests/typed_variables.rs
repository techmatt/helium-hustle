//! (487) Variables that hold an ideology, a resource or a project
//! (docs/rules/programs-variables.md): their types, a line naming one against the
//! same line with the name typed in, comparisons, assignment, and saved programs.

use std::collections::BTreeSet;

use super::support::{assign, coloned, everything_open, own, put, put_ok, red, reds};
use super::{f, outcomes, rules, set};
use crate::content::{content, AXES};
use crate::modules::programs::{self, variables};
use crate::program_text::{complete, entry_text, parse, parse_line};
use crate::rules::Rules;
use crate::state::{Entry, GameState, LineOutcome as O, Op, Program, VarType, VarValue};
use crate::Action;

fn game(r: &Rules) -> GameState {
    everything_open(r, &["geopolitical_intelligence", "trade_promotion", "market_awareness"])
}

/// Sets variable `name` to the `kind` named `id`, or to the number `id`.
fn typed(r: &Rules, g: &mut GameState, name: &str, kind: VarType, id: &str) {
    super::support::var(r, g, name, VarValue::named(kind, id).unwrap_or_else(|| f(id).into()));
}

/// GOOD, AXIS, SHIP and COUNT, one of each type.
fn four(r: &Rules, g: &mut GameState) {
    typed(r, g, "GOOD", VarType::Resource, "titanium");
    typed(r, g, "AXIS", VarType::Ideology, "humanist");
    typed(r, g, "SHIP", VarType::Project, "foundation_grant");
    typed(r, g, "COUNT", VarType::Number, "3");
}

#[test]
fn ids_name_one_thing_and_never_look_like_a_variable() {
    let c = content();
    let mut seen = BTreeSet::new();
    let ids = AXES.iter().map(|x| x.to_string());
    let ids = ids.chain(c.resources.iter().map(|x| x.id.clone())).chain(c.projects.iter().map(|x| x.id.clone()));
    for id in ids {
        assert!(!variables::is_name(&id), "{id}: a line naming it would read as a variable's");
        assert!(seen.insert(id.clone()), "{id} names two things a variable may hold");
    }
    // Nor is an ideology's name in capitals free for a variable, its plural too.
    for x in AXES {
        for name in [x.to_uppercase(), format!("{}S", x.to_uppercase())] {
            assert!(variables::name_ok(&rules(), &name).is_err(), "{name}");
        }
    }
    let targets = c.commands.iter().flat_map(|x| x.target.iter().chain([&x.id]));
    assert!(targets.chain(c.buildings.iter().map(|x| &x.id)).all(|id| !variables::is_name(id)));
}

#[test]
fn lines_with_names_read_and_write() {
    for line in [
        "fund AXIS up to rank 5",
        "fund AXIS",
        "5x fund AXIS",
        "COUNT x fund AXIS",
        "promote GOOD",
        "4x buy GOOD",
        "COUNT x promote GOOD",
        "launch pads GOOD",
        "load pads GOOD",
        "set pads GOOD 4",
        "set pads GOOD COUNT",
        "set mass driver GOOD",
        "fund SHIP max",
        "fund SHIP 10 up to 2",
        "fund SHIP COUNT up to COUNT",
        "fund SHIP GOOD 5",
        "fund SHIP GOOD max up to 2",
        "fund foundation grant GOOD 5",
        "fund SHIP credits 5",
        "if GOOD demand > 60%",
        "if AXIS rank < 5",
        "if GOOD < 500",
        "if GOOD < 50%",
        "if GOOD per day > 0 and SHIP completed < 2",
        "if SHIP not complete",
        "if wave target GOOD = 1",
        "while GOOD speculators > COUNT",
        "if GOOD = titanium",
        "if AXIS = OTHER or AXIS = humanist",
        "if SHIP = foundation grant",
        "GOOD = titanium",
        "GOOD = OTHER",
        "AXIS = humanist",
        "SHIP = foundation grant",
        "COUNT = GOOD demand",
        "COUNT = GOOD",
        "COUNT = AXIS rank",
        "COUNT = SHIP completed",
        "COUNT = GOOD%",
    ] {
        let (op, var) = parse_line(line).unwrap_or_else(|e| panic!("{line}: {e}"));
        let e = Entry { var, ..Entry::new(op) };
        assert_eq!(entry_text(&e), coloned(line));
        let json = serde_json::to_string(&e).unwrap();
        assert_eq!(serde_json::from_str::<Entry>(&json).unwrap(), e, "{line}: {json}");
        assert!(programs::names_exist(&e.op), "{line}: kept in a save");
    }
    // Words in capitals read as themselves, plurals and `max` too.
    for (typed, line) in [
        ("FUND AXIS UP TO RANK 5", "fund AXIS up to rank 5"),
        ("fund SHIP MAX", "fund SHIP max"),
        ("AXIS = HUMANIST", "AXIS = humanist"),
        ("GOOD=he3", "GOOD = helium-3"),
        ("1x fund AXIS", "fund AXIS"),
        ("AXIS = HUMANISTS", "AXIS = humanist"),
        ("IF GOOD DEMAND > 60%", "if GOOD demand > 60%:"),
        // 493: on an `X = value` line too.
        ("COUNT = GOOD DEMAND", "COUNT = GOOD demand"),
        ("COUNT = GOOD PER DAY", "COUNT = GOOD per day"),
        ("COUNT = WAVE TARGET GOOD", "COUNT = wave target GOOD"),
        ("COUNT = SHIP COMPLETED", "COUNT = SHIP completed"),
    ] {
        let (op, var) = parse_line(typed).unwrap_or_else(|e| panic!("{typed}: {e}"));
        assert_eq!(entry_text(&Entry { var, ..Entry::new(op) }), line, "{typed}");
    }
}

#[test]
fn the_wrong_type_is_red_and_says_the_type() {
    let why = parse_line("if COUNT researched").unwrap_err();
    assert!(why.starts_with("no research COUNT, and no variable holds one"), "{why}");
    // 493: a variable's costs aren't known, so none are listed.
    assert_eq!(parse_line("fund SHIP cheese 5").unwrap_err(), "no resource \"cheese\" after SHIP");
    let r = rules();
    let mut g = game(&r);
    four(&r, &mut g);
    for (line, says) in [
        ("promote AXIS", "AXIS is an ideology: a resource goes there"),
        ("AXIS = 5", "AXIS is an ideology: AXIS = <ideology>"),
        ("AXIS = titanium", "AXIS is an ideology, and Titanium is a resource"),
        ("GOOD = GOOD + 1", "GOOD is a resource: GOOD = <resource>"),
        ("GOOD = GOOD / 2", "GOOD is a resource: GOOD = <resource>"),
        ("COUNT = COUNT * GOOD", "GOOD is a resource: a number goes there"),
        ("GOOD = SHIP", "GOOD is a resource, and SHIP is a project"),
        ("GOOD = land", "GOOD can't hold Land"),
        ("COUNT = humanist", "COUNT is a number, and Humanist is an ideology"),
        ("COUNT = AXIS", "COUNT is a number, and AXIS is an ideology"),
        ("fund GOOD", "GOOD is a resource: an ideology or a project goes there"),
        ("fund AXIS 10", "AXIS is an ideology: a project goes there"),
        ("fund AXIS up to 2", "fund AXIS up to rank K"),
        ("fund SHIP up to rank 2", "SHIP is a project: an ideology goes there"),
        ("set pads COUNT 2", "COUNT is a number: a resource goes there"),
        ("build smelter up to GOOD", "GOOD is a resource: a number goes there"),
        ("if AXIS > 3", "AXIS is an ideology, not a number"),
        ("if AXIS = titanium", "AXIS is an ideology, and Titanium is a resource"),
        ("if GOOD > titanium", "names compare with = alone"),
        ("if COUNT rank > 2", "COUNT is a number: an ideology goes there"),
        ("if credits > GOOD", "GOOD is a resource: a number goes there"),
        ("NEW = 5", "no variable NEW: add var NEW = <value> at the top of this program"),
        ("promote NEW", "no variable NEW: add var NEW = <value> at the top of this program"),
        ("var COUNT = titanium", "COUNT is a number: Program E declares it first"),
    ] {
        let why = red(&r, &g, line).unwrap_or_else(|| panic!("{line} reads"));
        let first = line.starts_with("var ");
        assert!(first || why.contains(says), "{line}: {why}");
        // The program keeps it as red text too, whatever the client. (A tab before the other's gives
        // the type: the last one has a line of its own here.)
        let (op, var) = parse_line(line).unwrap();
        if first {
            let mut lines = g.run.programs[4].entries.clone();
            lines.push(Entry::new(op));
            r.apply(&mut g, &Action::SetProgram { program: 4, entries: lines }).unwrap();
            assert!(reds(&r, &g, 4)[0].1.contains("already declares COUNT"));
        } else {
            put(&r, &mut g, vec![Entry { var, ..Entry::new(op) }]).unwrap();
            assert_eq!(reds(&r, &g, 0), [(0, why)], "{line}");
        }
    }
}

#[test]
fn a_type_changes_only_while_no_line_names_it() {
    let r = rules();
    let mut g = game(&r);
    four(&r, &mut g);
    let change = |g: &mut GameState, kind| r.apply(g, &Action::SetVariableType { name: "GOOD".into(), kind });
    let line = parse(&r, &g, "idle\nif GOOD = titanium\n  idle").entries;
    put_ok(&r, &mut g, line);
    assert_eq!(change(&mut g, VarType::Project).unwrap_err(), "GOOD is used by Program A, line 2");
    let remove = r.apply(&mut g, &Action::RemoveVariable { name: "GOOD".into() });
    assert_eq!(remove.unwrap_err(), "GOOD is used by Program A, line 2");
    put_ok(&r, &mut g, vec![]);
    for kind in [VarType::Project, VarType::Ideology, VarType::Resource, VarType::Text, VarType::Number] {
        change(&mut g, kind).unwrap();
        let start = g.run.declared["GOOD"].start.clone();
        assert_eq!(start.kind(), kind);
        assert_eq!(g.run.variables["GOOD"], start, "now, too");
        // The default is one the panel offers.
        let v = r.view(&g);
        let of = v.variable_types.iter().find(|t| t.kind == kind).unwrap();
        match &start {
            VarValue::Named(n) => assert_eq!(of.choices[0].value, n.id()),
            VarValue::Number(n) => assert!(*n == f("0") && of.choices.is_empty()),
            VarValue::Text { text } => assert!(text.is_empty() && of.choices.is_empty()),
        }
    }
    // A start value keeps the type, and must be one of it.
    let set =
        |g: &mut GameState, name: &str, value: VarValue| r.apply(g, &Action::SetVariable { name: name.into(), value });
    let named = |k, id| VarValue::named(k, id).unwrap();
    assert!(set(&mut g, "AXIS", f("5").into()).is_err());
    assert!(set(&mut g, "AXIS", named(VarType::Resource, "titanium")).is_err());
    assert!(set(&mut g, "AXIS", named(VarType::Ideology, "titanium")).is_err());
    let land = Action::AddVariable {
        program: 0,
        name: "NEW".into(),
        value: named(VarType::Resource, "land"),
        life: Default::default(),
    };
    assert!(r.apply(&mut g, &land).is_err());
    set(&mut g, "AXIS", named(VarType::Ideology, "rationalist")).unwrap();
    let v = r.view(&g);
    let axis = v.variables.iter().find(|x| x.name == "AXIS").unwrap();
    assert_eq!((axis.kind, axis.start_name.as_deref()), (VarType::Ideology, Some("Rationalist")));
}

/// The one rule: a line naming a variable does what the same line with the name typed in does.
#[test]
fn a_line_does_what_the_same_line_with_the_name_does() {
    let r = rules();
    let mut base = super::fund_up_to::game(&r);
    base.run.research.extend(content().research.iter().map(|x| x.id.clone()));
    base.career.flags.insert("mass_driver".into());
    r.advance(&mut base, 1);
    put_ok(&r, &mut base, vec![]);
    four(&r, &mut base);
    typed(&r, &mut base, "HE", VarType::Resource, "he3");
    typed(&r, &mut base, "BAD", VarType::Resource, "energy");
    typed(&r, &mut base, "FUEL", VarType::Resource, "propellant");
    typed(&r, &mut base, "PICK", VarType::Project, super::fund_up_to::CUTTER);
    own(&mut base, "launch_pad", 3);
    own(&mut base, "data_center", 3);
    base.career.flags.insert("buy_energy".into());
    own(&mut base, crate::modules::shipments::MASS_DRIVER, 1);
    set(&mut base, "titanium", "400");
    // The names a line holds, and the results' texts, aside.
    let bare = |g: &GameState| {
        let mut g = g.clone();
        g.run.programs.iter_mut().for_each(|p| *p = Program { entries: vec![], ..p.clone() });
        g.run.today.lines.clear();
        g
    };
    for (line, plain) in [
        ("fund AXIS", "fund humanists"),
        ("fund AXIS up to rank 1", "fund humanists up to rank 1"),
        ("3x fund AXIS", "3x fund humanists"),
        ("promote GOOD", "promote titanium"),
        ("2x promote HE", "2x promote helium-3"),
        ("buy BAD", "buy energy"),
        ("launch pads GOOD", "launch pads titanium"),
        ("load pads HE", "load pads helium-3"),
        ("set pads GOOD 2", "set pads titanium 2"),
        ("set pads HE 9", "set pads helium-3 9"),
        ("set mass driver GOOD", "set mass driver titanium"),
        ("fund SHIP 1", "fund foundation grant 1"),
        ("fund SHIP credits 2", "fund foundation grant credits 2"),
        ("fund PICK max up to 1", "fund cutter max up to 1"),
        ("fund PICK FUEL 1", "fund cutter propellant 1"),
        ("if GOOD demand > 10%\n  idle", "if titanium demand > 10%\n  idle"),
        ("if AXIS rank < 1\n  idle", "if humanist rank < 1\n  idle"),
        (
            "if GOOD per day < 1 and SHIP not complete\n  idle",
            "if titanium per day < 1 and foundation grant not complete\n  idle",
        ),
        ("while PICK completed < 1\n  idle", "while cutter completed < 1\n  idle"),
        ("if GOOD > 399\n  idle", "if titanium > 399\n  idle"),
        ("COUNT = GOOD", "COUNT = titanium"),
        ("COUNT = GOOD demand", "COUNT = titanium demand"),
    ] {
        // Alone, and in an `until done:`, whose passes read whether it counts as done.
        for nest in [false, true] {
            let play = |text: &str| {
                let text = match nest {
                    true => format!("until done:\n  {}\nidle", text.replace('\n', "\n  ")),
                    false => format!("{text}\nidle"),
                };
                let mut g = base.clone();
                let p = parse(&r, &g, &text);
                assert!(p.lines.iter().all(|l| l.status == "ok"), "{text}: {:?}", p.lines);
                let status: Vec<_> = p.lines.iter().map(|l| (l.status, l.reason.clone())).collect();
                put_ok(&r, &mut g, p.entries);
                assign(&r, &mut g, 0, 2);
                let mut days = Vec::new();
                for _ in 0..8 {
                    for (res, v) in [("credits", "20000"), ("energy", "300"), ("propellant", "60")] {
                        set(&mut g, res, v);
                    }
                    r.advance(&mut g, 1);
                    let v = r.view(&g);
                    let p = &v.programs[0];
                    let results = serde_json::to_string(&(&p.results, &p.targets_met, &p.locked, &p.requires)).unwrap();
                    // A shortage's label is the line's own text.
                    let results = results.replace("Fund AXIS", "Fund Humanists");
                    days.push((outcomes(&g), g.run.programs[0].entry, results, bare(&g)));
                }
                (status, days)
            };
            let (a, b) = (play(line), play(plain));
            assert_eq!(a.0, b.0, "{line} against {plain}");
            for (k, (x, y)) in a.1.iter().zip(&b.1).enumerate() {
                assert_eq!((&x.0, x.1, &x.2), (&y.0, y.1, &y.2), "{line} against {plain}, day {k}, nested {nest}");
                assert!(x.3 == y.3, "{line} against {plain}, day {k}, nested {nest}: the state differs");
            }
        }
    }
}

#[test]
fn a_program_reassigns_its_names_and_acts_on_them() {
    let r = rules();
    let mut g = game(&r);
    four(&r, &mut g);
    typed(&r, &mut g, "OTHER", VarType::Resource, "he3");
    let text = "GOOD = OTHER\npromote GOOD\nAXIS = rationalist\nfund AXIS\nif AXIS = rationalist and GOOD = he3\n  \
                COUNT = COUNT + 1\nif AXIS = humanist\n  COUNT = 99";
    let p = parse(&r, &g, text);
    assert!(p.lines.iter().all(|l| l.status == "ok"), "{:?}", p.lines);
    put_ok(&r, &mut g, p.entries);
    let before = crate::modules::ideology::score(&g, "rationalist");
    for _ in 0..7 {
        set(&mut g, "credits", "1000");
        set(&mut g, "energy", "100");
        r.advance(&mut g, 1);
    }
    assert!(crate::modules::ideology::score(&g, "rationalist") > before);
    assert!(g.career.used_commands.contains("promote_he3") && !g.career.used_commands.contains("promote_titanium"));
    let count = variables::value(&g, "COUNT");
    assert!(count > f("3") && count < f("99"), "{count}");
    // The page reads the names as the game writes them.
    let v = r.view(&g);
    let good = v.variables.iter().find(|x| x.name == "GOOD").unwrap();
    assert_eq!((good.start_name.as_deref(), good.current_name.as_deref()), (Some("Titanium"), Some("Helium-3")));
    let clause = &v.programs[0].conditions[4].as_ref().unwrap().clauses[0];
    assert_eq!((clause.holds, clause.name.as_deref()), (true, Some("Rationalist")));
    // A new run starts from the start values, once a program declares them again.
    let entries = g.run.programs[4].entries.clone();
    crate::modules::career::new_run(&r, &mut g);
    r.apply(&mut g, &Action::SetProgram { program: 4, entries }).unwrap();
    assert_eq!(variables::id(&g, "GOOD"), Some("titanium"));
    assert_eq!(variables::id(&g, "AXIS"), Some("humanist"));
}

#[test]
fn a_value_the_line_cant_take_fails_as_it_runs() {
    let r = rules();
    let mut g = game(&r);
    four(&r, &mut g);
    typed(&r, &mut g, "BAD", VarType::Resource, "energy");
    typed(&r, &mut g, "ORE", VarType::Resource, "ice");
    own(&mut g, "data_center", 2);
    for (line, says) in [
        ("promote BAD", "Promote can't target Energy"),
        ("set pads BAD 2", "Energy is not a traded good"),
        ("launch pads BAD", "Energy is not a traded good"),
        ("set mass driver BAD", "Energy is not a traded good"),
        ("fund SHIP up to 2", "Foundation Grant is built once"),
        ("fund SHIP ORE 5", "Foundation Grant costs no Ice"),
        ("COUNT = BAD demand", "Energy is not a traded good"),
    ] {
        assert_eq!(red(&r, &g, line), None, "{line} is right in type");
        let p = parse(&r, &g, line);
        assert_eq!(p.lines[0].status, "ok", "{line}");
        put_ok(&r, &mut g, p.entries);
        assign(&r, &mut g, 0, 2);
        let credits = g.amount("credits");
        r.advance(&mut g, 1);
        assert_eq!(outcomes(&g)[0], Some(O::Failed), "{line}");
        let v = r.view(&g);
        let res = v.programs[0].results[0].as_ref().unwrap();
        let why = res.why.as_ref().map(|w| w.plain());
        assert!(why.as_deref().is_some_and(|w| w.contains(says)), "{line}: {why:?}");
        // 493: the reason alone, not the line's verb again.
        let lead = why.as_deref().and_then(|w| w.split_once(": ")).map(|(lead, _)| lead);
        assert!(lead.is_none_or(|l| l.ends_with("is built once")), "{line}: {lead:?}");
        assert!(g.amount("credits") >= credits, "{line} cost nothing");
        assert_eq!(g.run.today.steps[&0].taken, 1, "{line}: once a day, whatever the processors");
    }
    // In a condition its clause is false, and says why.
    let e = parse(&r, &g, "if BAD demand > 0%\n  idle").entries;
    put_ok(&r, &mut g, e);
    let v = r.view(&g);
    let clause = &v.programs[0].conditions[0].as_ref().unwrap().clauses[0];
    assert!(!clause.holds && clause.why.as_deref() == Some("Energy is not a traded good"), "{clause:?}");
}

/// A rate an earlier pass set on one project keeps running once the variable names another.
#[test]
fn what_an_earlier_pass_set_stays() {
    let r = rules();
    let mut g = game(&r);
    typed(&r, &mut g, "SHIP", VarType::Project, "foundation_grant");
    let open: Vec<String> = content()
        .projects
        .iter()
        .filter(|p| crate::modules::projects::unlocked(&r, &g, p) && p.id != "foundation_grant")
        .map(|p| p.id.clone())
        .collect();
    let (first, second) = (open[0].clone(), open[1].clone());
    typed(&r, &mut g, "SHIP", VarType::Project, &first);
    let name = crate::program_text::op_text(&Op::Set {
        var: "SHIP".into(),
        value: crate::state::SetValue::Name(second.clone()),
    });
    let e = parse(&r, &g, &format!("fund SHIP 1\n{name}\nfund SHIP 1\nwhile run day > 0\n  idle"));
    assert!(e.lines.iter().all(|l| l.status != "red"), "{:?}", e.lines);
    put_ok(&r, &mut g, e.entries);
    r.advance(&mut g, 3);
    assert!(g.run.project_rates.contains_key(&first) && g.run.project_rates.contains_key(&second), "{open:?}");
}

#[test]
fn saved_programs_bring_their_types_back() {
    let r = rules();
    let mut g = game(&r);
    four(&r, &mut g);
    r.apply(&mut g, &Action::SetProgram { program: 4, entries: vec![] }).unwrap();
    let text = "var GOOD = titanium\nvar AXIS = humanist\nvar SHIP = foundation grant\n\
                promote GOOD\nfund AXIS up to rank 2\nif GOOD = titanium\n  idle\nfund SHIP max";
    let e = parse(&r, &g, text).entries;
    put_ok(&r, &mut g, e.clone());
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Names".into() }).unwrap();
    put_ok(&r, &mut g, vec![]);
    assert!(g.run.declared.is_empty());
    let load = Action::LoadLoadout { loadout: 0, program: 0 };
    let mut back = g.clone();
    r.apply(&mut back, &load).unwrap();
    assert_eq!(back.run.programs[0].entries, e);
    assert_eq!(variables::kind(&back, "AXIS"), Some(VarType::Ideology));
    assert_eq!(variables::id(&back, "GOOD"), Some("titanium"));
    // The name declared with another type by an earlier tab: that one counts, the lines that don't
    // fit red; an `if` among them takes its body along.
    let number = parse(&r, &g, "var GOOD = 7").entries;
    put_ok(&r, &mut g, number);
    r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 1 }).unwrap();
    assert_eq!(g.run.declared["GOOD"].start, f("7").into());
    let v = r.view(&g);
    let errors = &v.programs[1].errors;
    let why = errors[0].as_deref();
    assert_eq!(why, Some("GOOD is a number: Program A declares it first"), "{errors:?}");
    assert!(errors[3].as_deref().is_some_and(|w| w.contains("GOOD is a number")), "{errors:?}");
    let red: Vec<usize> = (0..errors.len()).filter(|&i| errors[i].is_some()).collect();
    assert_eq!(red, [0, 3, 5, 6], "{errors:?}");
    // A program's `load` of it is then done: the tab holds it as it loads here.
    assert!(programs::holds_loadout(&r, &g, 0, 1));
    // The library as the page exports it.
    let json = serde_json::to_string(&g.career.library).unwrap();
    assert!(json.contains(r#"{"op":"var","name":"GOOD","value":{"resource":"titanium"}}"#), "{json}");
    let library = serde_json::from_str(&json).unwrap();
    assert_eq!(g.career.library, Vec::from_iter::<Vec<crate::state::Loadout>>(library));
}

/// A count edited mid-line keeps the days a `fund` line has done, typed as a number or a name.
#[test]
fn an_edited_count_keeps_a_fund_line_s_place() {
    let r = rules();
    // A count changed mid-line leaves the days done done, as it does with the name typed in.
    let after = |who: &str, was: &str, now: &str| {
        let mut g = game_with(&r);
        set(&mut g, "credits", "1000");
        let table = game_with(&r);
        let lines = |x: &str| parse(&r, &table, &format!("{x}fund {who}\nidle")).entries;
        put_ok(&r, &mut g, lines(was));
        r.advance(&mut g, 1);
        r.apply(&mut g, &Action::EditProgram { program: 0, entries: lines(now), from: vec![Some(0), Some(1)] })
            .unwrap();
        let p = &g.run.programs[0];
        ((p.entry, p.step), format!("{:?}", p.results), format!("{:?}", p.repeats))
    };
    for (was, now, at) in [("3x ", "", (1, 0)), ("3x ", "1x ", (1, 0)), ("3x ", "5x ", (0, 1)), ("", "3x ", (1, 0))] {
        let named = after("humanists", was, now);
        assert_eq!(named.0, at, "{was} to {now}");
        assert_eq!(after("AXIS", was, now), named, "{was} to {now}");
    }
}

fn game_with(r: &Rules) -> GameState {
    let mut g = game(r);
    four(r, &mut g);
    g
}

#[test]
fn a_full_buy_stays_full_when_its_variable_moves_on() {
    let r = rules();
    let mut g = game(&r);
    four(&r, &mut g);
    let e = parse(&r, &g, "buy GOOD\nidle\nidle").entries;
    put_ok(&r, &mut g, e);
    let cap = crate::modules::economy::cap(&r, &g, "titanium").unwrap();
    g.run.resources.insert("titanium".into(), cap);
    set(&mut g, "credits", "1000");
    r.advance(&mut g, 1);
    assert_eq!(outcomes(&g)[0], Some(O::Done));
    let full = |g: &GameState| r.view(g).programs[0].results[0].as_ref().unwrap().at_cap;
    assert!(full(&g));
    typed(&r, &mut g, "GOOD", VarType::Resource, "energy");
    assert!(full(&g));
}

/// A number variable is saved as its bare number; a `set` line's JSON reads as the line.
#[test]
fn a_number_variable_and_a_set_line_read_from_their_json() {
    let table: std::collections::BTreeMap<String, VarValue> =
        serde_json::from_str(r#"{"RESERVE":"3000.000000"}"#).unwrap();
    assert_eq!(table["RESERVE"], f("3000").into());
    assert_eq!(serde_json::to_string(&table).unwrap(), r#"{"RESERVE":"3000.000000"}"#);
    let line = r#"{"op":"set","variable":"RESERVE","value":{"reading":{"kind":"amount","resource":"credits"}}}"#;
    let e: Entry = serde_json::from_str(line).unwrap();
    assert_eq!(entry_text(&e), "RESERVE = credits");
}

#[test]
fn variables_wait_for_metaprogramming_whatever_they_hold() {
    let r = rules();
    let mut g = game(&r);
    four(&r, &mut g);
    let e = parse(&r, &g, "promote GOOD\nfund AXIS\nidle").entries;
    put_ok(&r, &mut g, e);
    g.career.flags.remove(programs::META_FLAG);
    let v = r.view(&g);
    let why = Some(programs::META_LOCKED.to_string());
    assert_eq!(v.programs[0].locked, [why.clone(), why, None]);
    assert!(v.variable_types.is_empty());
}

#[test]
fn completion_offers_a_variable_where_its_type_fits() {
    let r = rules();
    let mut g = game(&r);
    four(&r, &mut g);
    let tab = |typed: &str| {
        let c = complete(&r, &g, typed, 0)?;
        let keep = typed.len() - c.back;
        Some(format!("{}{}", &typed[..keep], c.insert))
    };
    for (typed, taken) in [
        ("promote GO", "promote GOOD"),
        ("fund AX", "fund AXIS"),
        ("fund SH", "fund SHIP"),
        ("set pads GO", "set pads GOOD"),
        ("fund SHIP GO", "fund SHIP GOOD"),
        ("if AX", "if AXIS"),
        ("if SHIP comp", "if SHIP complete"),
        ("if GOOD dem", "if GOOD demand"),
        ("AXIS = ra", "AXIS = rationalist"),
        ("GOOD = tit", "GOOD = titanium"),
        ("COUNT = free l", "COUNT = free land"),
        ("COUNT = tit", "COUNT = titanium"),
        ("COUNT = GO", "COUNT = GOOD"),
        ("SHIP = found", "SHIP = foundation grant"),
        ("if GOOD = tit", "if GOOD = titanium"),
        ("CO", "COUNT"),
    ] {
        assert_eq!(tab(typed).as_deref(), Some(taken), "{typed:?}");
    }
    // Not where it doesn't fit.
    for typed in ["promote AX", "fund GO", "AXIS = CO", "set mass driver SH", "AXIS = tit"] {
        assert_eq!(tab(typed), None, "{typed:?}");
    }
}

/// All instructions lists the line, one choice a variable, each reading; with none made it is
/// there to fill in, grayed.
#[test]
fn the_instructions_list_the_line() {
    let r = rules();
    let mut g = game(&r);
    let item = |g: &GameState| {
        let groups = crate::program_text::instructions(&r, g, "", 0);
        let meta = groups.into_iter().find(|x| x.name == "Metaprogramming").unwrap();
        meta.items.into_iter().find(|i| i.label == "<variable> = <value>").unwrap()
    };
    let none = item(&g);
    assert!(none.unavailable && none.choices.is_empty() && none.card.as_deref() == Some("help:assign"));
    four(&r, &mut g);
    let some = item(&g);
    assert_eq!(some.choices.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["AXIS", "COUNT", "GOOD", "SHIP"]);
    for c in &some.choices {
        assert_eq!(red(&r, &g, &c.text), None, "{}", c.text);
    }
    // Each reading of a variable the `if` entry lists reads.
    for i in crate::program_text::instructions(&r, &g, "", 0).iter().flat_map(|x| x.all()) {
        for c in i.choices.iter().filter(|c| c.text.starts_with("if ") || c.text.starts_with("while ")) {
            assert_eq!(red(&r, &g, &c.text), None, "{}", c.text);
        }
    }
}

/// (493) A program saved while no program declared a variable it names loads as its instructions
/// once one does, blocks and their bodies too, and a repeated `load` finds it there.
#[test]
fn a_program_saved_before_its_variable_loads_as_instructions_after() {
    let r = rules();
    let mut g = game(&r);
    let text = "if COUNT > 5:\n  COUNT = COUNT + 1\nidle\n";
    let e = parse(&r, &g, text).entries;
    put_ok(&r, &mut g, e);
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "L".into() }).unwrap();
    typed(&r, &mut g, "COUNT", VarType::Number, "0");
    r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 1 }).unwrap();
    let p = &g.run.programs[1];
    assert!(p.entries.iter().all(|e| !matches!(e.op, Op::Unparsed { .. })), "{:?}", p.entries);
    assert_eq!(crate::program_text::to_text(&p.entries), text);
    assert!(!p.unsaved() && programs::holds_loadout(&r, &g, 0, 1));
}

/// (494) A line kept as text, longer than a typed one may be, keeps all of it through a load.
#[test]
fn a_long_line_kept_as_text_loads_whole() {
    let r = rules();
    let mut g = game(&r);
    let long = format!("nothing reads this {}", "x".repeat(r.p.programs.line_text_max));
    let entries = vec![Entry::new(Op::Unparsed { text: long.clone() }), Entry::command("idle", 1)];
    g.career.library.push(crate::state::Loadout::new("L", entries));
    r.apply(&mut g, &Action::LoadLoadout { loadout: 0, program: 1 }).unwrap();
    assert_eq!(g.run.programs[1].entries[0].op, Op::Unparsed { text: long });
}

/// (493) A variable a program's own `load` brings makes another tab's red line read, with no
/// program edit (a hands-free run stays one) and the tab still saved.
#[test]
fn a_loaded_variable_makes_other_tabs_red_lines_read() {
    let r = rules();
    let mut g = game(&r);
    let waits = parse(&r, &g, "if COUNT > 1:\n  idle\n").entries;
    r.apply(&mut g, &Action::SetProgram { program: 1, entries: waits }).unwrap();
    r.apply(&mut g, &Action::SaveLoadout { program: 1, slot: None, name: "B".into() }).unwrap();
    assert!(matches!(g.run.programs[1].entries[0].op, Op::Unparsed { .. }));
    let e = parse(&r, &g, "var COUNT = 3\nCOUNT = COUNT + 1\nidle\n").entries;
    g.career.library.push(crate::state::Loadout::new("L", e));
    // Two loads, one after the other: the first program is what names L.
    g.career.library.push(crate::state::Loadout::new("Next", parse(&r, &g, "load \"L\" into C").entries));
    let load = parse(&r, &g, "load \"Next\" into D").entries;
    put_ok(&r, &mut g, load);
    // The variable is there before L ever loads.
    let p = &g.run.programs[1];
    assert_eq!(crate::program_text::to_text(&p.entries), "if COUNT > 1:\n  idle\n");
    assert!(!p.unsaved());
    g.run.hand = None;
    r.advance(&mut g, 1);
    let p = &g.run.programs[1];
    assert_eq!(crate::program_text::to_text(&p.entries), "if COUNT > 1:\n  idle\n");
    assert!(p.entries.iter().all(|e| !matches!(e.op, Op::Unparsed { .. })), "{:?}", p.entries);
    assert!(!p.unsaved() && g.run.hand.is_none());
}
