//! The hands-free benchmark's tests: program files, the hand and short careers.

use super::*;

/// Notes, directives and indents read; an unknown directive is refused.
#[test]
fn a_program_file_reads() {
    let (p, startup) = parse_program(
        "x",
        "@startup\n@cortex a, b#1\n# a note\n\nif credits > 5  # trailing note\n  10x cloud_compute\nretire\n",
    )
    .unwrap();
    assert!(startup);
    assert_eq!(p.cortex, Some(vec!["a".to_string(), "b#1".to_string()]));
    assert_eq!(p.lines, 3);
    assert_eq!(p.entries.iter().map(|e| e.depth).collect::<Vec<_>>(), [0, 1, 0]);
    assert!(parse_program("x", "@nope\n").is_err());
    // 440: the entries a set is for, by content id.
    let (p, _) = parse_program("x", "@targets railgun, iron_wall\nretire\n").unwrap();
    assert_eq!(p.targets, ["railgun", "iron_wall"]);
    assert!(parse_program("x", "@targets Railgun\n").unwrap_err().contains("no achievement"));
    // 524: `var` lines declare the set's variables and aren't counted; `--vars` overrides them.
    let text = "@startup\nvar RESERVE = 3000\nvar GOOD = titanium\nRESERVE = 9\nretire\n";
    let (p, _) = parse_program("y", text).unwrap();
    let number = |n| hh_core::state::VarValue::Number(Fx::from_int(n));
    let vars = prog::variables::var_lines(&p.entries);
    assert_eq!((vars[0].line, vars[0].name.as_str(), &vars[0].value), (0, "RESERVE", &number(3000)));
    assert_eq!((vars.len(), p.entries.len(), p.lines), (2, 4, 2));
    assert!(parse_program("y", "retire\nvar RESERVE = 3000\n").unwrap_err().contains("below"));
    let mut set = Set { programs: vec![p] };
    set.override_vars(&[("RESERVE".into(), "5".into()), ("GOOD".into(), "he3".into())]).unwrap();
    assert_eq!(prog::variables::var_lines(&set.programs[0].entries)[0].value, number(5));
    assert!(set.override_vars(&[("NOPE".into(), "1".into())]).is_err());
    assert!(set.override_vars(&[("GOOD".into(), "1".into())]).is_err());
}

/// The shipped set reads, its startup program first, and every program it loads is in it.
#[test]
fn the_shipped_set_reads_and_loads_only_its_own_programs() {
    let set = read_set(&format!("../../{DIR}")).unwrap();
    assert_eq!(set.programs[0].name, "hypervisor");
    let names: BTreeSet<&str> = set.programs.iter().map(|p| p.name.as_str()).collect();
    for p in &set.programs {
        for e in &p.entries {
            if let Op::Act { verb: Verb::LoadProgram, target: Some(t), .. } = &e.op {
                assert!(names.contains(t.as_str()), "{}: loads {t}, not in the set", p.name);
            }
        }
    }
    assert!(set.length() > 0);
    opens_in_turn(&set);
}

/// (449) The set's saved talent setups each open in turn, so none waits on a talent it
/// doesn't reach.
fn opens_in_turn(set: &Set) {
    for p in &set.programs {
        let order = p.cortex.iter().flatten().map(String::as_str);
        assert_eq!(crate::agents::generalist::cases::first_stuck(order), None, "{}", p.name);
    }
}

/// (440) `@include NAME` puts `NAME.txt`'s lines, from the folder above the set's, in its place.
#[test]
fn a_set_includes_the_lines_it_shares() {
    let tree = crate::files::Tree(
        [
            ("configs/s/open.txt", "# shared\nassign processors 2 1\nidle"),
            ("configs/s/one/hyper.txt", "@startup\n@include open\n\nretire\n"),
            ("configs/s/both.txt", "@include open\ndream"),
            ("configs/s/two/hyper.txt", "@startup\n@include ../t/rest\n@include both\n"),
            ("configs/t/rest.txt", "@include more\n"),
            ("configs/t/more.txt", "retire"),
            ("configs/s/loop.txt", "@include loop"),
            ("configs/s/three/hyper.txt", "@startup\n@include loop\n"),
        ]
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .into(),
    );
    crate::files::with_tree(Some(Arc::new(tree)), || {
        let lines = |set: &str| -> Vec<String> {
            read_set(set).unwrap().programs[0].entries.iter().map(Entry::describe).collect()
        };
        assert_eq!(lines("configs/s/one/"), ["assign_processors program B 1", "idle x1", "retire"]);
        // 618: from a folder beside, and an include inside an included file.
        assert_eq!(lines("configs/s/two/"), ["retire", "assign_processors program B 1", "idle x1", "dream x1"]);
        assert!(read_set("configs/s/three/").unwrap_err().contains("nest"));
    });
}

/// (397) Every achievement program set (`configs/sim/achievements/<entry>/`, examples no
/// routine read plays) still reads: its lines parse, one program is its startup and (524) the game
/// takes it, every variable declared.
#[test]
fn every_achievement_set_reads() {
    let s = Session::new(&load_config(&format!("../../{BASELINE}")).unwrap(), 1, None).unwrap();
    let root = "../../configs/sim/achievements".to_string();
    let mut sets = 0;
    for d in std::fs::read_dir(&root).unwrap() {
        let d = d.unwrap().path();
        if d.is_dir() {
            let set = read_set(d.to_str().unwrap()).unwrap_or_else(|e| panic!("{}: {e}", d.display()));
            assert!(set.length() > 0, "{}", d.display());
            opens_in_turn(&set);
            assert!(set.targets().next().is_some(), "{}: no @targets", d.display());
            let mut g = s.state.clone();
            let taken = hand_over(&s.rules, &mut g, &set, set.plain(), &[]);
            assert!(taken.is_ok(), "{}: {taken:?}", d.display());
            // 532: a plain program holds no line Metaprogramming opens.
            let meta = |e: &&Entry| prog::locked(&s.rules, &g, e).as_deref() == Some(prog::META_LOCKED);
            if set.plain() {
                assert_eq!(set.programs[0].entries.iter().find(meta), None, "{}", d.display());
            }
            sets += 1;
        }
    }
    assert!(sets > 10, "{sets} sets under {root}");
}

/// A new game played through `want` timelines at most, nothing printed, saved or added.
fn quiet(want: u32) -> Opts {
    Opts {
        want,
        max_ticks: 4_000_000,
        trace: false,
        trace_days: None,
        table: false,
        reference: false,
        start: Start::New,
        without: Vec::new(),
        stop_losing: None,
        knobs: String::new(),
        save: None,
        from: None,
        until: None,
    }
}

/// `--trace-days A-B` turns the trace on and names its days; a backwards span is refused.
#[test]
fn trace_days_name_a_span() {
    let read = |days: &str| {
        parse(
            &[
                "--programs",
                "../../configs/sim/handsfree",
                "--config",
                "../../configs/baseline.json",
                "--trace-days",
                days,
            ]
            .map(String::from),
        )
    };
    let opts = read("780-820").unwrap().unwrap().opts;
    assert!(opts.trace && opts.trace_days == Some((780, 820)));
    assert_eq!(read("800").unwrap().unwrap().opts.trace_days, Some((800, 800)));
    assert!(matches!(read("820-780"), Err(Fail::Usage(_))));
}

/// Where [`standing_order`] saves its career.
const FROM: &str = "../../out/hh-sim-tests/from";

/// Standing Order's plain program on seed 1 through timeline 1, saved in [`FROM`]: played once for
/// the two tests that read it (547).
fn standing_order() -> &'static Played {
    static C: std::sync::OnceLock<Played> = std::sync::OnceLock::new();
    C.get_or_init(|| {
        let config = load_config(&format!("../../{BASELINE}")).unwrap();
        let set = read_set("../../configs/sim/achievements/standing_order").unwrap();
        career(&config, 1, &set, &Opts { save: Some(FROM.to_string()), ..quiet(1) }).unwrap()
    })
}

/// (532) Each Hands-free runs entry but Platform Vote has its plain program, and that program earns
/// it: placed on a run's first day in timeline 1, never touched again. Five careers side by side
/// (slow lane), each stopped once its entry is earned but Standing Order's ([`standing_order`]).
#[test]
#[ignore = "slow lane: plays five careers into timeline 1 (~3 s)"]
fn each_plain_program_earns_its_hands_free_run_entry() {
    let config = load_config(&format!("../../{BASELINE}")).unwrap();
    let entries: Vec<_> = achievements::entries("hands_free_runs").filter(|e| e.id != "platform_vote").collect();
    let results = crate::pool::par_map(entries.len(), entries.len(), |i| {
        let id = entries[i].id.as_str();
        let set = read_set(&format!("../../configs/sim/achievements/{id}")).unwrap_or_else(|e| panic!("{e}"));
        assert!(set.plain() && set.targets().eq([id]), "{id}");
        let own;
        let c = if id == "standing_order" {
            standing_order()
        } else {
            own = career(&config, 1, &set, &Opts { until: Some(id), ..quiet(1) }).unwrap();
            &own
        };
        has_earned(&c.achievements, id).then_some(()).ok_or((id, c.bests.clone()))
    });
    let missed: Vec<_> = results.into_iter().filter_map(Result::err).collect();
    assert!(missed.is_empty(), "{missed:?}");
}

/// (537) Platform Vote's set earns it in a later timeline: a run's credits have to pay a rank-5 project
/// whole, and a plain program's do not (experiments/results/537). It takes over the Mid-Act 2
/// checkpoint's career on timeline 4's first day (547). That is one career, and a rules change can
/// make any one miss (538: 5 of seeds 1-8 got there), so only if it does miss are 537's three medium
/// careers played, two timelines and the set's third each (~24 s), one of which must earn it.
#[test]
#[ignore = "slow lane: a set plays into the Mid-Act 2 checkpoint's timeline (~2 s; it may rebuild stale checkpoints first)"]
fn platform_votes_set_earns_it_in_a_later_timeline() {
    const ID: &str = "platform_vote";
    let config = load_config(&format!("../../{BASELINE}")).unwrap();
    let set = read_set("../../configs/sim/achievements/platform_vote").unwrap();
    let dir = "../../out/hh-sim-tests/platform_vote".to_string();
    std::fs::create_dir_all(&dir).unwrap();
    let root = std::path::PathBuf::from("../..");
    crate::checkpoints::current(&root).unwrap();
    let cp = crate::checkpoints::load(&format!("../../{}", crate::checkpoints::DIR), "mid_act2").unwrap();
    let from = format!("{dir}/mid_act2.json");
    std::fs::write(&from, &cp.state).unwrap();
    let last = Opts { until: Some(ID), ..quiet(1) };
    let c = career(&config, 1, &set, &Opts { from: Some(from), ..last.clone() }).unwrap();
    assert!(!c.held.contains(&ID.to_string()), "the checkpoint's career earned it itself: this tells nothing");
    if has_earned(&c.achievements, ID) {
        return;
    }
    eprintln!("not earned from the checkpoint ({:?}): three medium careers", c.bests);
    let play = |seed: u64| {
        let knobs = format!("commit=1,{}", agents::MEDIUM_KNOBS);
        let first = Opts { reference: true, knobs: knobs.clone(), save: Some(dir.clone()), ..quiet(2) };
        career(&config, seed, &set, &first).unwrap();
        let from = Some(format!("{dir}/{{seed}}.json"));
        career(&config, seed, &set, &Opts { knobs, from, ..last.clone() }).unwrap()
    };
    let careers = crate::pool::par_map(3, 3, |i| play(i as u64 + 6));
    let earned = |c: &Played| has_earned(&c.achievements, ID);
    assert!(careers.iter().any(earned), "{:?}", careers.iter().map(|c| &c.bests).collect::<Vec<_>>());
}

/// (533) `--from`: a set takes over a saved career for one more timeline, on its first day, and
/// what the career had earned is not the set's.
#[test]
#[ignore = "slow lane: plays timeline 1 and a set's timeline 2"]
fn a_set_takes_over_a_saved_career() {
    let config = load_config(&format!("../../{BASELINE}")).unwrap();
    let set = read_set("../../configs/sim/achievements/standing_order").unwrap();
    let before = standing_order();
    assert!(has_earned(&before.achievements, "standing_order"), "{:?}", before.achievements);
    let opts = Opts { from: Some(format!("{FROM}/{{seed}}.json")), ..quiet(1) };
    let after = career(&config, 1, &set, &opts).unwrap();
    assert!(!has_earned(&after.achievements, "standing_order"), "held already: {:?}", after.achievements);
    let best = |id: &str| after.by_timeline.iter().find(|(e, tl, _)| e.starts_with(id) && *tl == 2).map(|b| b.2);
    assert!(best("standing_order").is_some_and(|b| b >= Fx::from_int(10)), "{:?}", after.by_timeline);
}

/// (527) A program the startup one loads over its own tab may name the variables it declared.
#[test]
fn a_loaded_program_names_the_startup_ones_variables() {
    let s = Session::new(&load_config(&format!("../../{BASELINE}")).unwrap(), 1, None).unwrap();
    let programs = [("hyper", "@startup\nvar LAB = 0\nload \"economy\" into this"), ("economy", "if LAB = 1\n  idle")];
    let set = Set { programs: programs.map(|(n, t)| parse_program(n, t).unwrap().0).into() };
    let taken = hand_over(&s.rules, &mut s.state.clone(), &set, false, &[]);
    assert!(taken.is_ok(), "{taken:?}");
}

/// The new start owns every programming unlock and the Cortex (its free point too); the
/// old start only Programming and Conditional Logic; nothing is granted twice.
#[test]
fn the_starts_grant_their_unlocks_once() {
    let config = load_config(&format!("../../{BASELINE}")).unwrap();
    let mut s = Session::new(&config, 1, None).unwrap();
    let mut old = s.state.clone();
    assert_eq!(grant(&mut old, true), ["programming", prog::LOGIC_FLAG, prog::IF_FLAG]);
    assert!(!prog::meta_open(&old) && !hh_core::modules::cortex::unlocked(&old));
    assert_eq!(grant(&mut s.state, false).len(), 5);
    assert!(prog::meta_open(&s.state) && hh_core::modules::cortex::unlocked(&s.state));
    assert_eq!(hh_core::modules::cortex::bonus_points(&s.rules, &s.state), 1);
    assert!(grant(&mut s.state, false).is_empty(), "nothing is granted twice");
}

/// (509) The hand plays a several-tab `assign processors` line whole in one look, though the
/// line takes its own tab's last processor.
#[test]
fn the_hand_plays_a_several_tab_line_whole() {
    let config = load_config(&format!("../../{BASELINE}")).unwrap();
    let mut s = Session::new(&config, 1, None).unwrap();
    grant(&mut s.state, true);
    for (k, n) in [3, 0, 0, 1, 0].into_iter().enumerate() {
        s.state.run.programs[k].processors = n;
    }
    let read = hh_core::program_text::parse(&s.rules, &s.state, "assign processors A 0, C all, D 0");
    s.state.run.programs[0].entries = read.entries;
    let todo = hand_actions(&s.rules, &s.state);
    let set = |program, processors| Action::SetProcessors { program, processors };
    assert!(todo.len() == 3 && todo[2] == set(2, 4 + prog::free(&s.state)), "{todo:?}");
    assert!(todo.contains(&set(0, 0)) && todo.contains(&set(3, 0)), "{todo:?}");
}
