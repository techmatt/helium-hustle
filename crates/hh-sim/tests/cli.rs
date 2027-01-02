use hh_sim::{run, Fail};

// As main.rs: games play about twice as fast on mimalloc.
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn baseline() -> String {
    "../../configs/baseline.json".to_string()
}

fn args(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

#[test]
fn run_prints_the_state_and_checks_replay() {
    let c = baseline();
    let out =
        run(&args(&["run", "--config", &c, "--seed", "1", "--ticks", "365", "--policy", "greedy:every=7"])).unwrap();
    assert!(out.contains("day 365") && out.contains("Solar Panel") && out.contains("replay ok"), "{out}");
}

#[test]
fn a_saved_record_replays() {
    let c = baseline();
    let dir = "../../out/hh-sim-tests".to_string();
    std::fs::create_dir_all(&dir).unwrap();
    let rec = format!("{dir}/scenario-record.json");
    run(&args(&["run", "--config", &c, "--scenario", "rich", "--ticks", "50", "--policy", "greedy", "--save", &rec]))
        .unwrap();
    let out = run(&args(&["replay", &rec])).unwrap();
    assert!(out.contains("tick 50"), "{out}");
    // --summary: the end state as `run` prints it.
    let out = run(&args(&["replay", "--summary", &rec])).unwrap();
    for want in ["tick 50, run 1 day ", "  Energy ", "career log (tick, run, day):"] {
        assert!(out.contains(want), "{want}: {out}");
    }
}

#[test]
fn json_output_parses() {
    let c = baseline();
    let out = run(&args(&["run", "--config", &c, "--ticks", "10", "--json"])).unwrap();
    let v: serde_json::Value = serde_json::from_str(out.trim()).unwrap();
    assert_eq!(v["replay_ok"], true);
    assert_eq!(v["state"]["tick"], 10);
}

#[test]
fn objectives_play_the_reference_scenario_to_its_end_condition() {
    let c = baseline();
    let sc = "../../reference/scenarios/run1_fresh.json".to_string();
    let out = run(&args(&["objectives", &sc, "--config", &c, "--seed", "1"])).unwrap();
    // 288: Act 1 has no forced retirement; the scenario's own end (boredom 100) ends the read.
    for want in
        ["first_ship", "quest qpower_boot_sequence", "quest qfirst_shipment", "end condition (boredom >= 100): tick"]
    {
        assert!(out.contains(want), "{want}: {out}");
    }
}

#[test]
fn bad_input_is_a_usage_error() {
    for a in [
        vec!["run", "--bogus"],
        vec!["run", "--seed", "-1"],
        vec!["run", "--policy", "smart"],
        vec!["run", "--scenario", "nope"],
        vec!["objectives"],
        // An option the command doesn't read is refused, not ignored.
        vec!["golden", "--config", "configs/baseline.json"],
        vec!["replay", "--json", "x.json"],
        vec!["objectives", "x.json", "--policy", "greedy"],
        vec!["frobnicate"],
        vec![],
        // The removed commands and options are unknown (200: the plain author's plan
        // search, and axes' --handoff).
        vec!["search", "--tier", "medium"],
        // The farm (308) plays timelines, handsfree and generalist reads only.
        vec!["farm", "battle", "--seed", "1", "--games", "1"],
        vec!["axes", "--fixed"],
        vec!["axes", "--fresh", "--handoff"],
    ] {
        assert!(matches!(run(&args(&a)), Err(Fail::Usage(_))), "{a:?}");
    }
}

fn root(p: &str) -> String {
    format!("../../{p}")
}

/// Medium's spec under the `author` label: the tables' player that ends Act 1's run (288:
/// the bare `author`, committed to no axis, never funds Friends in High Places'
/// rank and plays on to the cap).
const MEDIUM: &str = "author=medium";

/// A small grid: the given players, the mixed human model, 2 seeds, careers
/// of 2 retirements, at most 12,000 ticks (288: a player that never finishes the Telescope
/// plays Act 1's one run to the cap; the finishing ones' two retirements end by ~8,700).
fn grid(cmd: &str, agents: &str, extra: &[&str]) -> Vec<String> {
    let (spec, humans, milestones, config) = (
        root("experiments/balance.json"),
        root("configs/sim/humans.json"),
        root("configs/sim/milestones.json"),
        baseline(),
    );
    let mut a = vec![
        cmd.to_string(),
        spec,
        "--human-models".into(),
        humans,
        "--milestones".into(),
        milestones,
        "--config".into(),
        config,
        "--agents".into(),
        agents.into(),
        "--humans".into(),
        "mixed".into(),
        "--retirements".into(),
        "2".into(),
        "--max-ticks".into(),
        "12000".into(),
    ];
    // A trace plays one career (its first seed, or each seed `--seeds` names: P1, 311).
    if cmd != "trace" {
        a.extend(["--seeds".into(), "2".into()]);
    }
    a.extend(extra.iter().map(|s| s.to_string()));
    a
}

/// `a` with option `k`'s value replaced by `v` (a repeated option's last value wins, but `trace`
/// refuses a second `--seeds`).
fn set_opt(mut a: Vec<String>, k: &str, v: &str) -> Vec<String> {
    let i = a.iter().position(|x| x == k).unwrap_or_else(|| panic!("{k} not in {a:?}"));
    a[i + 1] = v.into();
    a
}

/// The ladder's players' games on the small grid (seeds 1-2, careers of 2
/// retirements), pinned: an agent edit that should play the same moves
/// (a refactor) keeps these, as the core's `golden_game` does for the rules.
/// One that changes play updates them and says so; a rules change moves them
/// all. `python scripts/set_pins.py` copies them from the test's `games.jsonl`.
/// (The handsoff rows play only its runs before the loadout, the expert's at medium's looks:
/// [`HANDSOFF_PIN`] pins its loadout.)
/// The `author` rows are the generalist at medium's looks, not the expert
/// ([`LADDER_PLAYERS`]): a generalist edit moves them with casual's.
const PINNED: &[(&str, u64, &str)] = &[
    ("random", 1, "7ed1ff5e21d311cd"),
    ("random", 2, "6ffc2c474741257b"),
    ("greedy", 1, "62255d73fbf18532"),
    ("greedy", 2, "63c1640ef69117bf"),
    ("author", 1, "f351b00a623c41e1"),
    ("author", 2, "f32a13e3fbef15f3"),
    ("casual", 1, "5e44c291215aa4b2"),
    ("casual", 2, "03c8811cc78ab386"),
    ("handsoff", 1, "0dc9a80c9e91c680"),
    ("handsoff", 2, "600eff464b484203"),
];

/// The view sim players read (`hh_sim::agents::set_full_view`) is process-wide, and tests run
/// side by side: the full view is switched on only in a child process of this test binary
/// ([`full_view_child`]), so no test here ever plays on it and none needs a lock (383: the
/// pinned tests held one, so the two ladder grids played one after the other).
const FULL_VIEW_CHILD: &str = "HH_FULL_VIEW_CHILD";

const LADDER_PLAYERS: &str = "random,greedy,author=medium,casual=casual,handsoff";

/// The pinned grid's tick cap (547: the small grid's 12,000 before). Only random and greedy, which
/// never end Act 1's run, play to it, and they took two thirds of the grid's time; the others'
/// careers end by tick ~5,000.
const PINNED_TICKS: &str = "6000";

/// The grid [`PINNED`] pins, or some of its players, on seeds 1 to `seeds`.
fn pinned_grid(agents: &str, dir: &str, threads: &str, seeds: u64) -> Vec<String> {
    let a = grid("experiment", agents, &["--out", dir, "--threads", threads]);
    set_opt(set_opt(a, "--max-ticks", PINNED_TICKS), "--seeds", &seeds.to_string())
}

/// [`PINNED`]'s rows of the agents named, on seeds 1 to `seeds`.
fn pinned(agents: &[&str], seeds: u64) -> Vec<(String, u64, String)> {
    let rows = PINNED.iter().filter(|(a, s, _)| agents.contains(a) && *s <= seeds);
    rows.map(|&(a, s, f)| (a.into(), s, f.into())).collect()
}

const PINNED_AGENTS: &[&str] = &["random", "greedy", "author", "casual", "handsoff"];

/// The experiment specs name the tiers (`author=medium`, `casual=casual`: `agents::TIERS`),
/// so a tier's knobs are spelled once, in `agents`; a spec spelled out would play a player no
/// tier is after the next tier edit. The hands-off read's `author` is no tier but the expert
/// at medium's looks, as the hands-off player's own runs before `if` (221), so it is held to
/// `agents::expert_medium`.
#[test]
fn the_experiment_specs_name_the_tiers() {
    let check = |what: &str, players: Vec<String>| {
        let medium = if what.ends_with("handsoff.json") {
            format!("author={}", hh_sim::agents::expert_medium(Some(1)))
        } else {
            MEDIUM.to_string()
        };
        for p in players {
            if p.starts_with("author=") {
                assert_eq!(p, medium, "{what}");
            } else if p.starts_with("casual=") {
                assert_eq!(p, "casual=casual", "{what}");
            }
        }
    };
    check("LADDER_PLAYERS", hh_sim::lab::agent_list(LADDER_PLAYERS));
    for file in ["experiments/ladder.json", "experiments/balance.json", "experiments/handsoff.json"] {
        let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(root(file)).unwrap()).unwrap();
        let players = j["agents"].as_array().unwrap().iter().map(|a| a.as_str().unwrap().to_string()).collect();
        check(file, players);
    }
}

/// Each game's (agent, seed, fingerprint) in a grid's `games.jsonl`.
fn played(dir: &str) -> Vec<(String, u64, String)> {
    let games = std::fs::read_to_string(format!("{dir}/games.jsonl")).unwrap();
    games
        .lines()
        .map(|l| {
            let v: serde_json::Value = serde_json::from_str(l).unwrap();
            (
                v["cell"]["agent"].as_str().unwrap().into(),
                v["seed"].as_u64().unwrap(),
                v["fingerprint"].as_str().unwrap().into(),
            )
        })
        .collect()
}

/// The ladder's grid, played on the sim players' own view, prints its tables, writes its
/// results and plays `PINNED`'s games. The same grid on the full view plays them too:
/// [`the_full_view_plays_the_ladders_pinned_games`]. Both in the slow lane (383: ~6 s, a third
/// of the fast lane's tests; the fast lane's agent pins are the generalist's and the planner's).
#[test]
#[ignore = "slow lane: the ladder's grid, 10 careers (~3 s)"]
fn the_ladder_writes_results_and_plays_the_pinned_games() {
    let dir = root("out/hh-sim-tests/ladder");
    let out = run(&pinned_grid(LADDER_PLAYERS, &dir, "5", 2)).unwrap();
    for want in [
        "## Pace in game time",
        "## Milestones",
        "## Real time",
        "## Hands-off",
        "| handsoff |",
        "## Never built",
        "| author |",
        "| greedy |",
        "| random |",
        "| casual |",
        "| author | mixed |",
        "M4",
    ] {
        assert!(out.contains(want), "{want}: {out}");
    }
    let games = std::fs::read_to_string(format!("{dir}/games.jsonl")).unwrap();
    assert_eq!(games.lines().count(), 10);
    assert_eq!(played(&dir), pinned(PINNED_AGENTS, 2), "the ladder's players played other games (PINNED's doc says what to do; `python scripts/set_pins.py` copies it)");
    for line in games.lines() {
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        assert_eq!(v["replay_ok"], true, "{line}");
        // Random and greedy never finish the Telescope, so Act 1's one run plays to the
        // grid's cap (288); the others end it and retire once more.
        let ends_act1 = !matches!(v["cell"]["agent"].as_str(), Some("random" | "greedy"));
        assert_eq!(v["retirements"], if ends_act1 { 2 } else { 0 }, "{}", v["cell"]["agent"]);
        // Players skip stretches that need no decision.
        let (ticks, looks, decisions) =
            (v["ticks"].as_u64().unwrap(), v["looks"].as_u64().unwrap(), v["decisions"].as_u64().unwrap());
        assert!(decisions > 0 && decisions <= looks && looks * 2 < ticks, "{ticks} {looks} {decisions}");
        let runs = v["runs"].as_array().unwrap();
        let per_run: u64 = runs.iter().map(|r| r["decisions"].as_u64().unwrap()).sum();
        assert!(per_run <= decisions, "{per_run} {decisions}");
        if v["cell"]["agent"] == "casual" {
            assert!(ticks / looks >= 30, "casual looks at most every 45 ticks: {ticks} {looks}");
        }
    }
    // `summarize` reads it back: each game's runs, milestones and career.
    let ms = root("configs/sim/milestones.json");
    let s = run(&args(&["summarize", &format!("{dir}/games.jsonl"), "--milestones", &ms])).unwrap();
    for want in [
        "## Runs (10 games",
        "| author | 1 | 1 |",
        "| casual | 2 | 2 |",
        "## Milestones",
        "| M1 |",
        "## Career at the end",
    ] {
        assert!(s.contains(want), "{want}: {s}");
    }
}

/// The sim players' view (`Rules::agent_view`, docs/rulings/sim.md *View*) plays the same
/// games as the full view: the ladder's grid (seed 1 of it, 547) on the full view plays `PINNED`, as the
/// ladder's [`the_ladder_writes_results_and_plays_the_pinned_games`] does on their own.
/// (A field the view leaves out that a player starts reading panics instead; hh-core's
/// `the_sim_players_view_is_the_full_view_without_what_they_never_read` checks the fields.)
/// Until 286 one test played both grids. The grid plays in a child process of this test
/// binary ([`full_view_child`]), so it runs beside the other tests (383).
#[test]
#[ignore = "slow lane: the ladder's grid again, on the full view, 5 careers (~4 s)"]
fn the_full_view_plays_the_ladders_pinned_games() {
    let dir = root("out/hh-sim-tests/views-full");
    let _ = std::fs::remove_file(format!("{dir}/games.jsonl"));
    let exe = std::env::current_exe().unwrap();
    let child = std::process::Command::new(exe)
        .args(["--exact", "full_view_child", "--test-threads=1", "--nocapture"])
        .env(FULL_VIEW_CHILD, &dir)
        .output()
        .unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&child.stdout), String::from_utf8_lossy(&child.stderr));
    assert!(child.status.success() && said.contains("1 passed"), "the full-view child failed: {said}");
    assert_eq!(
        played(&dir),
        pinned(PINNED_AGENTS, 1),
        "the full view played other games than PINNED (the sim players' view's)"
    );
}

/// The full-view grid, in the child process [`the_full_view_plays_the_ladders_pinned_games`]
/// starts (`HH_FULL_VIEW_CHILD` names its output folder): the full view is switched on for
/// that whole process. Run any other way, it does nothing.
#[test]
fn full_view_child() {
    let Ok(dir) = std::env::var(FULL_VIEW_CHILD) else { return };
    hh_sim::agents::set_full_view(true);
    run(&pinned_grid(LADDER_PLAYERS, &dir, "5", 1)).unwrap();
}

/// The hands-off player's own play, pinned: PINNED's handsoff games are too short
/// for its loadout to play (they are the expert's at medium's looks).
/// This one plays `experiments/handsoff.json`'s start, `if`
/// already open (Matt, 203: the golden start), 5 runs on seed 1, and checks the
/// run after the one `if` was open in, where the loadout file plays, ships and
/// buys. A new loadout file moves the pin: `python scripts/set_pins.py` copies it.
const HANDSOFF_PIN: &str = "827219403fe6c6eb";

#[test]
#[ignore = "slow lane: a 5-run career (~1-4 s)"]
fn the_handsoff_loadout_ships_and_buys_after_if_opens() {
    let dir = root("out/hh-sim-tests/handsoff");
    let mut a = grid("experiment", "handsoff", &["--out", &dir]);
    a[1] = root("experiments/handsoff.json");
    run(&set_opt(set_opt(a, "--seeds", "1"), "--retirements", "5")).unwrap();
    let games = std::fs::read_to_string(format!("{dir}/games.jsonl")).unwrap();
    let v: serde_json::Value = serde_json::from_str(games.lines().next().unwrap()).unwrap();
    let runs = v["runs"].as_array().unwrap();
    // `if` is open from the start (Conditional Logic completed by the scenario): run 1
    // is the expert's at medium's looks, the loadout plays from run 2.
    let loaded = runs.get(1).expect("run 2 finished");
    assert!(loaded["shipments"].as_u64().unwrap() > 0 && loaded["buildings_built"].as_u64().unwrap() > 0, "{loaded}");
    assert_eq!(v["replay_ok"], true);
    assert_eq!(
        v["fingerprint"], HANDSOFF_PIN,
        "the hands-off player played another game (HANDSOFF_PIN's doc; `python scripts/set_pins.py` copies it)"
    );
}

#[test]
#[ignore = "slow lane: medium's career twice (~2 s)"]
fn real_time_is_a_projection_that_changes_no_game() {
    let fp = |humans: &str| {
        let dir = root(&format!("out/hh-sim-tests/humans-{}", humans.replace(',', "-")));
        // One seed (547: two): the clock is worked out from the game's log, the same way on each.
        let a = set_opt(grid("experiment", MEDIUM, &["--out", &dir]), "--humans", humans);
        let out = run(&set_opt(a, "--seeds", "1")).unwrap();
        let games = std::fs::read_to_string(format!("{dir}/games.jsonl")).unwrap();
        let fps: Vec<String> = games
            .lines()
            .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap()["fingerprint"].to_string())
            .collect();
        (out, fps)
    };
    let (slow, a) = fp("careful");
    let (fast, b) = fp("brisk");
    assert_eq!(a, b);
    let run1 = |out: &str, h: &str| -> f64 {
        let line = out.lines().find(|l| l.starts_with(&format!("| author | {h} |"))).unwrap();
        line.split('|').nth(3).unwrap().trim().parse().unwrap()
    };
    assert!(run1(&slow, "careful") > run1(&fast, "brisk"), "{slow}\n{fast}");
}

/// On one thread, random's and medium's games on seed 1 are the ones the ladder's test plays on five
/// (547: this played both sides itself, two seeds each). A new pin moves both tests.
#[test]
#[ignore = "slow lane: two pinned games on one thread (~3 s)"]
fn a_game_is_the_same_whatever_the_thread_count() {
    let dir = root("out/hh-sim-tests/threads1");
    run(&pinned_grid(&format!("random,{MEDIUM}"), &dir, "1", 1)).unwrap();
    assert_eq!(
        played(&dir),
        pinned(&["random", "author"], 1),
        "one thread played other games than PINNED (five threads)"
    );
}

#[test]
#[ignore = "slow lane: medium's grid on two configs (~3 s)"]
fn compare_pairs_two_configs_on_the_same_seeds() {
    let out = run(&grid("compare", MEDIUM, &["--set", "ideology.rank_base_score=400"])).unwrap();
    assert!(out.contains("## Paired") && out.contains("run 1 ticks") && out.contains("# Side B"), "{out}");
    // Dearer ranks reach rank 5 later, so the Telescope ends Act 1's run later (288). Not
    // cheaper ranks (430): at the shipped price the Telescope's materials, not rank 5, are
    // what the generalist's run waits on, so a cheaper rank moves the run by noise alone (nor a
    // rank only 2.6 times as dear, at Act 1's launch pay since 489). At 500 and up one of the two
    // seeds doesn't end run 1 within the grid's ticks at 525's prices, so there is no pair of both;
    // 300 to 450 all read thousands of ticks later.
    let line = out.lines().find(|l| l.contains("| run 1 ticks |")).unwrap();
    assert!(line.contains("| +"), "{line}");
}

#[test]
fn balance_prints_only_balance_lines() {
    // Empty is fine: M2-M14 and run 1's bands are paused (judge.paused, Matt 2026-11-27).
    // The bare author never ends Act 1's run, so its lines are the same at 1,000 ticks as at
    // the grid's 12,000 (346: empty at both; ~5 s to ~0.5 s).
    let out = run(&set_opt(grid("balance", "author", &[]), "--max-ticks", "1000")).unwrap();
    assert!(out.lines().all(|l| l.starts_with("balance: ")), "{out}");
}

/// A judge's spec with no human model says run 1's real time went unjudged
/// (balance.json's `humans` is the model's one home), never drops it silently.
#[test]
fn balance_without_a_human_model_says_so() {
    let dir = root("out/hh-sim-tests/no-humans");
    std::fs::create_dir_all(&dir).unwrap();
    let mut spec: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(root("experiments/balance.json")).unwrap()).unwrap();
    spec.as_object_mut().unwrap().remove("humans");
    spec["configs"] = serde_json::json!([baseline()]);
    let path = format!("{dir}/spec.json");
    std::fs::write(&path, spec.to_string()).unwrap();
    // The line is said whatever was played: a short game on one seed (346: ~5 s to ~0.2 s).
    let mut a = set_opt(set_opt(grid("balance", "author", &[]), "--max-ticks", "300"), "--seeds", "1");
    a[1] = path;
    let at = a.iter().position(|x| x == "--humans").unwrap();
    a.drain(at..at + 2);
    let out = run(&a).unwrap();
    assert!(out.contains("balance: run 1's real time not judged: the spec names no human model, author"), "{out}");
}

/// The planner's model holds a recipe for every content building and every command that
/// makes something.
#[test]
fn the_planners_model_holds_all_content() {
    let config = hh_core::Config::from_json(&std::fs::read_to_string(baseline()).unwrap()).unwrap();
    let s = hh_core::Session::new(&config, 1, None).unwrap();
    let v = s.rules.view(&s.state);
    let m = hh_sim::agents::planner::model::Model::build(&s, &v);
    let c = hh_core::content();
    for b in &c.buildings {
        assert!(m.recipe(&b.id).is_some(), "no recipe for building {}", b.id);
    }
    for cmd in c.commands.iter().filter(|x| x.effect.is_none() && !x.produces.is_empty()) {
        assert!(m.recipe(&cmd.id).is_some(), "no recipe for command {}", cmd.id);
    }
}

/// The planner under the author (189) plays an opening on its arc plan and its record
/// replays: its note names the goal and the run's stored strategy; the reference
/// opening's script plays and buys nothing off its list.
#[test]
fn the_planner_under_the_author_and_the_reference_opening_play() {
    let econ = hh_sim::agents::expert(Some(1));
    let out = run(&grid("trace", &econ, &["--max-ticks", "150"])).unwrap();
    assert!(out.contains("replay ok"), "{out}");
    assert!(
        out.contains("goal qpower_boot_sequence") && out.contains("strategy {spare steps"),
        "the planner's note names its goal and its strategy: {out}"
    );
    assert!(out.contains("solar_panel"), "it buys the quest's Solar Panel: {out}");
    // The tools-off player (191): the same spec with its boredom tool and Promote off.
    let out = run(&grid("trace", &format!("{econ},tool=0,promote=0"), &["--max-ticks", "150"])).unwrap();
    assert!(out.contains("replay ok") && out.contains("goal qpower_boot_sequence"), "{out}");
    let reference = hh_sim::axes::REFERENCE_SPEC
        .replace("configs/sim/reference_opening.json", &root("configs/sim/reference_opening.json"));
    let out = run(&grid("trace", &reference, &["--max-ticks", "700"])).unwrap();
    assert!(out.contains("replay ok"), "{out}");
    for off in ["data_center x", "research_lab x", "fabricator x", "storage_depot x"] {
        assert!(!out.contains(&format!("bought {off}")), "the reference opening bought off its script ({off}): {out}");
    }
    assert!(out.contains("excavator"), "the reference opening builds its Excavators: {out}");
}

/// The planner under the author's own play, pinned (189): 400 days of run 1 on seed 1, on
/// its stored strategies (197: `configs/sim/strategies.json`, no rollouts). A refactor of
/// `planner/under.rs` or of the author's hooks keeps it; a change to how it plays, or a
/// new search of the `career` strategies, moves it: `python scripts/set_pins.py` copies the
/// new one in.
const ECON_PIN: &str = "4d627055490b09dd";

#[test]
fn the_planner_under_the_author_is_pinned() {
    let dir = root("out/hh-sim-tests/econ");
    let econ = hh_sim::agents::expert(Some(1));
    let a = grid("experiment", &econ, &["--out", &dir, "--max-ticks", "400"]);
    run(&set_opt(a, "--seeds", "1")).unwrap();
    let games = std::fs::read_to_string(format!("{dir}/games.jsonl")).unwrap();
    let v: serde_json::Value = serde_json::from_str(games.lines().next().unwrap()).unwrap();
    assert_eq!(v["replay_ok"], true);
    assert_eq!(
        v["fingerprint"], ECON_PIN,
        "the planner under the author played another game (ECON_PIN's doc; `python scripts/set_pins.py` copies it)"
    );
}

/// The generalist's own play, pinned (221): 1,000 days of run 1 on seed 1. A refactor of
/// `agents/generalist.rs` or its cases table keeps it; a change to how it plays moves it:
/// `python scripts/set_pins.py` copies the new one.
const GENERALIST_PIN: &str = "344ad63f26e9db65";

#[test]
fn the_generalist_is_pinned() {
    let dir = root("out/hh-sim-tests/generalist");
    let spec = hh_sim::agents::skilled(Some(1));
    let a = grid("experiment", &spec, &["--out", &dir, "--max-ticks", "1000"]);
    run(&set_opt(a, "--seeds", "1")).unwrap();
    let games = std::fs::read_to_string(format!("{dir}/games.jsonl")).unwrap();
    let v: serde_json::Value = serde_json::from_str(games.lines().next().unwrap()).unwrap();
    assert_eq!(v["replay_ok"], true);
    assert_eq!(
        v["fingerprint"], GENERALIST_PIN,
        "the generalist played another game (GENERALIST_PIN's doc; `python scripts/set_pins.py` copies it)"
    );
}

/// The committed generalists play their own axes (245: the Humanist and the Rationalist
/// played identical games, seed for seed, before each ran its own boredom tool): on one
/// seed the two play different careers, and each raises its own axis to past half of
/// rank 5's score in some run. (401: from the bigger Foundation Grant start both reach rank
/// 5 in run 1, and on some seeds on the same day: seed 3946, where they part.)
#[test]
fn the_committed_generalists_play_their_own_axes() {
    let c = baseline();
    let out = run(&args(&[
        "axes",
        "--config",
        &c,
        "--seeds",
        "1",
        "--first-seed",
        "3946",
        "--skills",
        "medium",
        "--axes",
        "humanist,rationalist",
        "--threads",
        "2",
    ]))
    .unwrap();
    // The case table's rows (a seed in the third column; the parity bars have none).
    let rows: Vec<Vec<String>> = out
        .lines()
        .filter(|l| l.starts_with("| medium |"))
        .map(|l| l.trim_matches('|').split('|').map(|c| c.trim().to_string()).collect::<Vec<_>>())
        .filter(|c| c.len() == 7 && c[2] == "3946")
        .collect();
    assert_eq!(rows.len(), 2, "{out}");
    assert_ne!(rows[0][4], rows[1][4], "the Humanist and the Rationalist played the same runs: {out}");
    for r in &rows {
        let best = r[4].split('(').skip(1).filter_map(|x| x.split('%').next()?.parse::<i64>().ok()).max().unwrap_or(0);
        assert!(best >= 50, "{} raised its axis to {best}% of rank 5 at most: {out}", r[1]);
    }
}

#[test]
fn bad_grids_are_usage_errors() {
    for (agents, extra) in [
        ("smart", vec![]),
        ("oracle", vec![]),
        ("planner:axis=1", vec![]),
        ("author:bogus=1", vec![]),
        ("author", vec!["--humans", "warp"]),
        ("a=author,a=greedy", vec![]),
        ("author", vec!["--seeds", "0"]),
        ("author", vec!["--set", "boredom.nope=1"]),
    ] {
        let mut a = grid("experiment", agents, &[]);
        a.extend(extra.iter().map(|s| s.to_string()));
        if a.iter().any(|s| s == "--set") {
            a[0] = "compare".into();
        }
        assert!(matches!(run(&a), Err(Fail::Usage(_))), "{a:?}");
    }
}

/// 204: `strategy` options out of range were clamped silently (`--seeds 0` read one seed,
/// `--axis 9` the Rationalist, `--runs 0` one run), and `show` of a missing file printed
/// its name and nothing: each is a usage error.
#[test]
fn strategy_options_out_of_range_are_usage_errors() {
    for a in [
        vec!["strategy", "read", "new", "--seeds", "0"],
        vec!["strategy", "read", "new", "--axis", "0"],
        vec!["strategy", "read", "new", "--axis", "9"],
        vec!["strategy", "search", "new", "--runs", "0"],
        vec!["strategy", "search", "new", "--runs", "10"],
        vec!["strategy", "show", "no/such/strategies.json"],
        // search and read share a parser: the other's options are refused, not ignored.
        vec!["strategy", "search", "new", "--trace"],
        vec!["strategy", "search", "new", "--dump", "x"],
        vec!["strategy", "read", "new", "--write"],
        vec!["strategy", "read", "new", "--run-only"],
        vec!["strategy", "read", "new", "--dump", "x"],
    ] {
        assert!(matches!(run(&args(&a)), Err(Fail::Usage(_))), "{a:?}");
    }
}

#[test]
fn agents_keep_their_knobs_and_cope_with_one_program() {
    let dir = root("out/hh-sim-tests/knobs");
    // Neither player ends Act 1's run: 3,000 ticks of it, not the grid's 12,000 (346: ~7 s
    // to ~2.5 s).
    let a = grid(
        "experiment",
        "author:hand_gap=0,loads=10,greedy",
        &["--out", &dir, "--set", "programs.program_count=1", "--set", "economy.upkeep_epsilon=0.000001"],
    );
    let out = run(&set_opt(a, "--max-ticks", "3000")).unwrap();
    assert!(out.contains("| author:hand_gap=0,loads=10 |") && out.contains("| greedy |"), "{out}");
}

/// `--agents` splits players, not knobs: a knob's value may hold a `:` (a
/// drive path for `handsoff`'s `loadout`).
#[test]
fn the_agent_list_keeps_knobs_with_their_player() {
    let l = |s: &str| hh_sim::lab::agent_list(s);
    assert_eq!(l("author:a=1,b=2,greedy"), ["author:a=1,b=2", "greedy"]);
    assert_eq!(l("greedy,casual=author:min_gap=110"), ["greedy", "casual=author:min_gap=110"]);
    assert_eq!(l("h=handsoff:every=5,loadout=C:/x/a.txt,author"), ["h=handsoff:every=5,loadout=C:/x/a.txt", "author"]);
    assert_eq!(l("a=author:fill=4,b=author:fill=8"), ["a=author:fill=4", "b=author:fill=8"]);
    // 440: a player named for a tier, after one with knobs.
    assert_eq!(l("a=author:fill=4,casual=casual"), ["a=author:fill=4", "casual=casual"]);
}

/// `effect-lines` prints each card's description and its printed lines (a project's as
/// the card's sentence).
#[test]
fn effect_lines_lists_each_cards_lines() {
    let out = run(&args(&["effect-lines", "--config", &root("configs/baseline.json")])).unwrap();
    for head in ["# projects", "# research", "# earth tech", "# cortex talents", "# wave achievements"] {
        assert!(out.lines().any(|l| l.starts_with(head)), "{head}: {out}");
    }
    let grid: Vec<&str> = out.lines().skip_while(|l| *l != "projects:microwave_receiver").take(4).collect();
    assert!(grid.contains(&"  line: Replaces Buy Energy: 40 credits for 40 energy."), "{grid:?}");
}

/// `effect-rows` gives every kind of source as cards of rows (scripts/effect_audit.py's
/// input), an effect's base beside what the engine prints for it.
#[test]
fn effect_rows_covers_every_kind_of_source() {
    let out = run(&args(&["effect-rows", "--config", &root("configs/baseline.json")])).unwrap();
    let dump: serde_json::Value = serde_json::from_str(&out).unwrap();
    let cards = dump["cards"].as_array().unwrap();
    let id = |c: &serde_json::Value| c["id"].as_str().unwrap().to_string();
    for kind in [
        "projects",
        "research",
        "earth_tech",
        "earth_tech_tracks",
        "cortex_effects",
        "buildings",
        "commands",
        "events",
        "achievements",
        "achievement_rows",
        "wave_achievements",
        "ideology",
    ] {
        assert!(cards.iter().any(|c| id(c).starts_with(&format!("{kind}:"))), "no {kind} card");
    }
    // A command factor's base is the command's own number: Sell Cloud Compute's 5 credits.
    let cloud = cards.iter().find(|c| id(c) == "cortex_effects:rhetoric-cloud").unwrap();
    let credits = &cloud["rows"][0];
    assert_eq!(credits["key"], "cloud_compute_credit_mult", "{credits}");
    assert_eq!((credits["before"].as_str(), credits["after"].as_str()), (Some("5"), Some("7.5")), "{credits}");
    assert!(credits["shown"][0].as_str().unwrap().contains("Credits"), "{credits}");
    // Every modifier and talent key is listed, with the content rows that read it.
    let keys = dump["keys"].as_array().unwrap();
    assert_eq!(keys.len(), hh_core::content::MODIFIER_KEYS.len() + hh_core::modules::cortex::TALENT_KEYS.len());
    let read = keys.iter().find(|k| k["key"] == "power_plant_output_mult").unwrap();
    assert!(read["readers"].as_array().unwrap().iter().any(|r| r == "buildings:solar_panel.output_modifiers"));
}

/// `gates` lists each quest with what it opens.
#[test]
fn gates_lists_what_each_quest_opens() {
    let out = run(&["gates".to_string()]).unwrap();
    assert!(out.contains("on completion: "), "{out}");
    assert!(out.contains("research shown once done: "), "{out}");
    assert!(
        out.lines().any(|l| l.contains("research revealed this run: ") && l.contains("regolith_processing")),
        "{out}"
    );
    assert!(matches!(run(&["gates".to_string(), "x".to_string()]), Err(Fail::Usage(_))));
}

#[test]
fn help_prints_the_usage() {
    for h in ["--help", "-h", "help"] {
        assert!(run(&[h.to_string()]).unwrap().starts_with("usage:"));
    }
}

/// P1 (311): `trace --seeds` names the seeds to trace, each in turn as `--first-seed` would
/// (it was a count, ignored, and seed 1 played).
#[test]
fn trace_seeds_traces_each_seed_named() {
    let one = |extra: &[&str]| run(&grid("trace", "author", &[&["--max-ticks", "60"], extra].concat())).unwrap();
    // (Act 1's first 60 days play alike on every seed: the equality with `--first-seed` is the check.)
    assert_eq!(one(&["--seeds", "3"]), one(&["--first-seed", "3"]));
    let both = one(&["--seeds", "1,3"]);
    assert_eq!(both, format!("== seed 1 ==\n{}== seed 3 ==\n{}", one(&[]), one(&["--seeds", "3"])));
    for extra in [&["--seeds", "3", "--first-seed", "3"][..], &["--seeds", "x"], &["--seeds", "1", "--seeds", "2"]] {
        assert!(matches!(run(&grid("trace", "author", extra)), Err(Fail::Usage(_))), "{extra:?}");
    }
}

/// `trace --at T` prints the state at career tick T: what walls a run in.
#[test]
fn trace_at_prints_the_state_at_a_tick() {
    let out = run(&grid("trace", "author", &["--at", "300"])).unwrap();
    for want in [
        "tick 300 run 1 day ",
        "solar_panel",
        "  program 1 procs ",
        "      1. ",
        "  pad 1 good ",
        "  # target ",
        "research held: ",
        "ideology: ",
        "boredom by source: ",
        "career: retirements 0",
    ] {
        assert!(out.contains(want), "{want}: {out}");
    }
    assert!(matches!(run(&grid("experiment", "author", &["--at", "300"])), Err(Fail::Usage(_))));
}

/// 273: `trace --refusals` counts the player's refused actions by kind; only `--run` goes
/// with it.
#[test]
fn trace_refusals_counts_refused_actions() {
    let out = run(&grid("trace", "generalist", &["--refusals", "--max-ticks", "3000"])).unwrap();
    assert!(out.contains("refused actions per run, by kind and action"), "{out}");
    assert!(out.contains("\ntotal: "), "{out}");
    for extra in [&["--refusals", "--economy"][..], &["--refusals", "--every", "5"], &["--run", "1"]] {
        assert!(matches!(run(&grid("trace", "generalist", extra)), Err(Fail::Usage(_))), "{extra:?}");
    }
    assert!(matches!(run(&grid("experiment", "author", &["--refusals"])), Err(Fail::Usage(_))));
    // The seat records a refusal only when asked, with its kind and apply's text.
    use hh_core::action::Refusal;
    let c = hh_core::Config::from_json(&std::fs::read_to_string(baseline()).unwrap()).unwrap();
    let mut s = hh_core::Session::new(&c, 1, None).unwrap();
    let mut p = hh_sim::agents::Player::new(&mut s);
    let a = hh_core::Action::Research { research: "basic_blueprints".into() };
    assert!(p.apply(&a).is_err());
    assert!(p.take_refusals().is_empty(), "not recorded unasked");
    p.record_refusals();
    assert!(p.apply(&a).is_err());
    let got = p.take_refusals();
    assert_eq!(got.len(), 1);
    assert_eq!((&got[0].0, got[0].1), (&a, Refusal::Locked));
    assert!(got[0].2.contains("not open"), "{}", got[0].2);
}

/// 273: `timelines --knobs` adds the player's knobs to its spec; an unknown one is a usage
/// error before any play (`--timelines 0`: no career played).
#[test]
fn timelines_takes_the_players_knobs() {
    let cfg = baseline();
    let t = |k: &str| run(&args(&["timelines", "--config", &cfg, "--timelines", "0", "--json", "--knobs", k]));
    let out = t("min_gap=5").unwrap();
    assert!(out.contains("acts=9,min_gap=5"), "{out}");
    assert!(matches!(t("bogus=1"), Err(Fail::Usage(_))));
}

/// 394's review fix: a career that stops short of `ab`'s fork (`--max-ticks`) saved a state
/// all the same; `ab` removes it and fails naming the seed, so no later question finds it as
/// a fork state.
#[test]
fn ab_removes_the_fork_state_of_a_career_short_of_the_fork() {
    let (cfg, dir) = (baseline(), root("out/hh-sim-tests/ab-short"));
    let _ = std::fs::remove_dir_all(&dir);
    let (states, records) = (format!("{dir}/states"), format!("{dir}/run"));
    let r = run(&args(&[
        "ab",
        "knob:min_gap",
        "1,3",
        "--config",
        &cfg,
        "--from-timeline",
        "2",
        "--max-ticks",
        "20",
        "--batch",
        "2",
        "--min-seeds",
        "2",
        "--max-seeds",
        "2",
        "--threads",
        "1",
        "--states",
        &states,
        "--dir",
        &records,
    ]));
    match r {
        Err(Fail::Check(m)) => assert!(m.contains("before the fork"), "{m}"),
        r => panic!("{r:?}"),
    }
    for seed in [1, 2] {
        assert!(!std::path::Path::new(&format!("{states}/g{seed}.json")).exists(), "seed {seed}'s state kept");
    }
}

/// Every standing spec (`experiments/*.json`: balance, handsoff, ladder) loads and
/// builds its players.
#[test]
fn every_standing_spec_loads() {
    let read = |p: &str| std::fs::read_to_string(root(p)).map_err(|e| format!("{p}: {e}"));
    let (humans, ms) = (read("configs/sim/humans.json").unwrap(), read("configs/sim/milestones.json").unwrap());
    let mut names = Vec::new();
    for entry in std::fs::read_dir(root("experiments")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|x| x == "json") {
            let spec = hh_sim::experiment::Spec::from_json(&std::fs::read_to_string(&path).unwrap()).unwrap();
            let l = hh_sim::experiment::load(spec, &humans, &ms, &read)
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            names.push(l.spec.name);
        }
    }
    names.sort();
    assert_eq!(names, ["balance", "handsoff", "ladder"]);
}

#[test]
fn empty_lists_and_stray_options_are_usage_errors() {
    for extra in [vec!["--humans", "warp,mixed"], vec!["--agents", ""], vec!["--first-seed", "18446744073709551615"]] {
        let mut a = grid("balance", "author", &[]);
        a.extend(extra.iter().map(|s| s.to_string()));
        assert!(matches!(run(&a), Err(Fail::Usage(_))), "{a:?}");
    }
    let mut a = grid("trace", "author", &[]);
    a.extend(["--out".to_string(), "x".to_string()]);
    assert!(matches!(run(&a), Err(Fail::Usage(_))), "{a:?}");
    let mut a = grid("compare", "author", &[]);
    a.push("--lines".to_string());
    assert!(matches!(run(&a), Err(Fail::Usage(_))), "{a:?}");
    for cmd in ["agents", "speed"] {
        let a = args(&[cmd, "--threads", "2"]);
        assert!(matches!(run(&a), Err(Fail::Usage(_))), "{a:?}");
    }
    let mut a = grid("balance", "author", &[]);
    a.push("--lines".into());
    assert!(matches!(run(&a), Err(Fail::Usage(_))), "{a:?}");
}

/// `trace --lines` shows a program's lines run in the order queued, day after
/// day: counts 2, 1, 3 on one processor (more processors: hh-core's
/// `programs_run_and_show_their_lines_in_queue_order_day_after_day`).
#[test]
fn trace_lines_show_the_queue_in_order() {
    use hh_core::{state::Entry, Action, Config, Session};
    let c = Config::from_json(&std::fs::read_to_string(baseline()).unwrap()).unwrap();
    let mut s = Session::new(&c, 3, None).unwrap();
    let e = Entry::command;
    let entries = vec![e("idle", 2), e("cloud_compute", 1), e("idle", 3)];
    s.apply(&Action::SetProgram { program: 0, entries }).unwrap();
    s.advance(7);
    let days = hh_sim::lab::day_lines(&s.record()).unwrap();
    let got: Vec<String> = days.iter().map(|(t, d)| format!("{t} {d}")).collect();
    let want = [
        "1 lines p1: 1 idle ran",
        "2 lines p1: 1 idle ran",
        "3 lines p1: 2 cloud_compute ran",
        "4 lines p1: 3 idle ran",
        "5 lines p1: 3 idle ran",
        "6 lines p1: 3 idle ran",
        "7 lines p1: 1 idle ran",
    ];
    assert_eq!(got, want);
}

/// 459: no path to this checkout is compiled in. The lanes build through the build cache's
/// junction (`crates/xtask/src/cache.rs`), which points at another worktree by the time a
/// binary runs: a test finds its files from the crate's folder, where cargo runs it.
#[test]
fn no_checkout_path_is_compiled_in() {
    let named = concat!("env!(\"CARGO_", "MANIFEST_DIR");
    let mut dirs: Vec<std::path::PathBuf> = vec![root("crates").into()];
    let mut files = 0;
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|x| x == "rs") {
                files += 1;
                assert!(!std::fs::read_to_string(&path).unwrap().contains(named), "{}: {named}", path.display());
            }
        }
    }
    assert!(files > 100, "only {files} files read");
}

/// Agents decide in integers and `Fx` with ordered maps only, so a decision
/// can't differ between native and wasm builds (docs/agents.md).
#[test]
fn agents_use_no_floats_or_hash_maps() {
    // Every file under `agents/`, subfolders (`planner/`) included, and
    // `milestones.rs`.
    let mut dirs = vec![std::path::PathBuf::from("src/agents")];
    let tracker = std::fs::read_to_string("src/milestones.rs").unwrap();
    for banned in ["f64", "f32", "HashMap", "HashSet", "to_f64", "from_f64"] {
        assert!(!tracker.contains(banned), "milestones.rs uses {banned}");
    }
    let mut files = 0;
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            files += 1;
            let text = std::fs::read_to_string(&path).unwrap();
            for banned in ["f64", "f32", "HashMap", "HashSet", "to_f64", "from_f64"] {
                assert!(!text.contains(banned), "{} uses {banned}", path.display());
            }
        }
    }
    assert!(files >= 9, "only {files} agent files read");
}

#[test]
fn a_stockpile_milestone_on_a_capped_resource_is_refused() {
    let m = std::fs::read_to_string(root("configs/sim/milestones.json")).unwrap();
    let bad = m.replace("\"resource\": \"credits\"", "\"resource\": \"he3\"");
    assert!(hh_sim::milestones::Milestones::from_json(&bad).unwrap_err().contains("capped"));
    assert!(hh_sim::milestones::Milestones::from_json(&m).is_ok());
}

/// A play log as the web client writes one: a scripted career at 10x with a
/// minute's pause, its actions, and a closing checkpoint. The game is played once per test
/// binary and shared (286: six logs played it six times).
fn write_playlog(path: &str, tamper: bool) {
    use hh_core::{driver, Config, Session};
    static PLAYED: std::sync::OnceLock<(Config, Session)> = std::sync::OnceLock::new();
    let (c, s) = PLAYED.get_or_init(|| {
        let c = Config::from_json(&std::fs::read_to_string(baseline()).unwrap()).unwrap();
        let mut s = Session::new(&c, 7, None).unwrap();
        driver::play(&mut s, 600, driver::Policy::Script);
        (c, s)
    });
    write_log_of(path, c, s, tamper);
}

/// The play log of a played session (seed 7, 600 ticks).
fn write_log_of(path: &str, c: &hh_core::Config, s: &hh_core::Session, tamper: bool) {
    use hh_core::RULES_REVISION;
    let rec = s.record();
    assert_eq!(s.state.tick, 600);
    // 10 ticks a second, with a 60 s pause at tick 300.
    let t = |tick: u64| tick as f64 * 100.0 + if tick >= 300 { 60_000.0 } else { 0.0 };
    let mut lines = vec![serde_json::json!({
        "kind": "header", "format": "hh-playlog/1", "career": "test", "rules_revision": RULES_REVISION,
        "config_hash": c.hash(), "engine": "test", "config": c, "seed": "7", "scenario": null,
        "prior_actions": [], "t": 0.0, "commit": "test",
    })];
    let at = |kind: &str, tick: u64, ms: f64, speed: u32| serde_json::json!({"t": ms, "kind": kind, "tick": tick, "run": 1, "day": tick, "speed": speed});
    lines.push(at("session_start", 0, 0.0, 10));
    let mut paused = false;
    for a in &rec.actions {
        if a.tick >= 300 && !paused {
            lines.push(at("speed", 300, t(300) - 60_000.0, 0));
            lines.push(at("speed", 300, t(300), 10));
            paused = true;
        }
        let mut l = at("action", a.tick, t(a.tick), 10);
        l["action"] = serde_json::to_value(&a.action).unwrap();
        lines.push(l);
    }
    let mut end = at("checkpoint", 600, t(600), 10);
    let fp = s.state.fingerprint();
    end["fingerprint"] = serde_json::json!(if tamper { "0000000000000000".to_string() } else { fp });
    lines.push(end);
    let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
    std::fs::write(path, text).unwrap();
}

#[test]
fn a_play_log_replays_to_its_final_state_and_measures_real_time() {
    let dir = root("out/hh-sim-tests");
    std::fs::create_dir_all(&dir).unwrap();
    let path = format!("{dir}/play.jsonl");
    write_playlog(&path, false);
    let (ms, pf) = (root("configs/sim/milestones.json"), root("configs/sim/humans.json"));
    let out = run(&args(&["playlog", &path, "--milestones", &ms, "--human-models", &pf])).unwrap();
    assert!(
        out.contains("final state reproduced") && out.contains("## Milestones") && out.contains("| paused |"),
        "{out}"
    );
    let j = run(&args(&["playlog", &path, "--json", "--milestones", &ms, "--human-models", &pf])).unwrap();
    let v: serde_json::Value = serde_json::from_str(j.trim()).unwrap();
    assert_eq!(v["reproduced"], true);
    assert_eq!(v["game"]["ticks"], 600);
    // The table of runs: this log's one, still going, with what it holds.
    assert!(out.contains("## Runs") && out.contains("| Act 1 | 1 | - |") && out.contains(", going |"), "{out}");
    let row = &v["runs"][0];
    assert_eq!((v["runs"].as_array().unwrap().len(), &row["going"], &row["timeline"]), (1, &true.into(), &0.into()));
    assert_eq!((&row["credit_mult"], &row["tick"]), (&1.0.into(), &600.into()), "no record yet, to the last tick");
    let paused = v["time"]["at_speed_s"]["0"].as_f64().unwrap();
    assert!((paused - 60.0).abs() < 1e-6, "{paused}");
    // 600 ticks at 10x plus the pause, all played.
    let real = v["game"]["real_s"].as_f64().unwrap();
    assert!((real - 120.0).abs() < 1e-6, "{real}");
    // 528: reloaded onto newer rules at the last tick: checked there, and the run that ended
    // after it is read from the log's own lines.
    let moved = format!("{dir}/play-moved.jsonl");
    let more = [
        serde_json::json!({"kind": "rebased", "tick": 0, "t": 200_000.0, "revision": 9999}),
        serde_json::json!({"kind": "snapshot", "tick": 610, "run": 1, "day": 610, "t": 201_000.0, "speed": 10,
            "resources": {"credits": 1234, "science": 56}, "buildings": {"arbitrage_engine": 3}, "ranks": {}, "boredom": 0, "earned": 7000}),
        serde_json::json!({"kind": "run_end", "tick": 615, "run": 1, "day": 615, "t": 201_500.0, "speed": 10,
            "earned": 7890, "per_day": 1.0, "summary": {"buildings_built": 1, "research": 0, "projects_done": 0, "shipments": 4}}),
    ];
    let text = std::fs::read_to_string(&path).unwrap() + &more.map(|l| format!("{l}\n")).concat();
    std::fs::write(&moved, text).unwrap();
    let out = run(&args(&["playlog", &moved, "--milestones", &ms, "--human-models", &pf])).unwrap();
    assert!(
        out.contains("rules revision 9999 at tick 610") && out.contains("the state at tick 600 is reproduced"),
        "{out}"
    );
    assert!(out.contains("| Act 1† | 1 | - | 615 | 7,890 | 1,234 | 56 | 0 | 4 | 3 | - |"), "{out}");
    // The first batch sent twice (the page saw the send fail): its header repeats.
    let resent = format!("{dir}/play-resent.jsonl");
    write_playlog(&resent, false);
    let text = std::fs::read_to_string(&resent).unwrap();
    let mut head: serde_json::Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
    head["id"] = serde_json::json!("p:0");
    let rest: Vec<&str> = text.lines().skip(1).collect();
    std::fs::write(&resent, format!("{head}\n{}\n{head}\n", rest.join("\n"))).unwrap();
    let out = run(&args(&["playlog", &resent, "--milestones", &ms, "--human-models", &pf])).unwrap();
    assert!(out.contains("final state reproduced"), "{out}");
    let bad = format!("{dir}/play-bad.jsonl");
    write_playlog(&bad, true);
    assert!(matches!(run(&args(&["playlog", &bad, "--milestones", &ms, "--human-models", &pf])), Err(Fail::Check(_))));
    // An action after the last checkpoint, at its tick: the fingerprint no longer
    // stands for the end, so nothing is checked (not a mismatch); a line written at a
    // later visit (`offline`) takes no time.
    let late = format!("{dir}/play-late.jsonl");
    write_playlog(&late, false);
    let mut text = std::fs::read_to_string(&late).unwrap();
    // The same line twice (a resend): read once.
    let dup = serde_json::json!({"id": "p:1", "t": 999_998.0, "kind": "action", "tick": 600, "run": 1, "day": 600,
        "speed": 10, "action": {"type": "cheat", "cheat": {"kind": "grant", "resource": "credits", "amount": "1"}}});
    text.push_str(&format!("{dup}\n{dup}\n"));
    text.push_str(&format!(
        "{}\n{}\n",
        serde_json::json!({"t": 999_999.0, "kind": "action", "tick": 600, "run": 1, "day": 600, "speed": 10,
            "action": {"type": "set_program", "program": 4, "entries": []}}),
        serde_json::json!({"t": 9.9e12, "kind": "career_end", "tick": 0, "run": 0, "day": 0, "speed": 0,
            "reason": "save discarded", "offline": true})
    ));
    std::fs::write(&late, text).unwrap();
    let actions = v["game"]["actions"].as_u64().unwrap();
    let j = run(&args(&["playlog", &late, "--json", "--milestones", &ms, "--human-models", &pf])).unwrap();
    let v: serde_json::Value = serde_json::from_str(j.trim()).unwrap();
    assert_eq!(v["reproduced"], serde_json::Value::Null);
    assert_eq!(v["game"]["actions"].as_u64().unwrap(), actions + 2, "the repeated line is read once");
    // Time at the last tick (the actions there, 880 s on) is played; the
    // offline line adds none.
    let real = v["game"]["real_s"].as_f64().unwrap();
    let active = v["time"]["active_s"].as_f64().unwrap();
    assert!((real - 999.999).abs() < 1e-6 && (real - active).abs() < 1e-6, "{real} {active}");
}

/// The human and the sim players on the same game: a log of the author's own
/// career parts from the author nowhere; the scripted opening parts from it.
#[test]
fn vs_human_sets_the_players_beside_the_human_and_finds_where_they_part() {
    use hh_core::Config;
    let dir = root("out/hh-sim-tests");
    std::fs::create_dir_all(&dir).unwrap();
    let c = Config::from_json(&std::fs::read_to_string(baseline()).unwrap()).unwrap();
    let ms_text = std::fs::read_to_string(root("configs/sim/milestones.json")).unwrap();
    let ms = hh_sim::milestones::Milestones::from_json(&ms_text).unwrap();
    let game = hh_sim::career::Game {
        config: &c,
        seed: 7,
        scenario: None,
        agent: "author",
        retirements: u32::MAX,
        max_ticks: 600,
        milestones: &ms,
        objectives: &[],
        trace: false,
    };
    let (_, s) = hh_sim::career::play_session(&game).unwrap();
    let mine = format!("{dir}/vs-author.jsonl");
    write_log_of(&mine, &c, &s, false);
    let (msf, hf) = (root("configs/sim/milestones.json"), root("configs/sim/humans.json"));
    let opts = ["--agents", "greedy,author", "--humans", "mixed", "--milestones", &msf, "--human-models", &hf];
    let mut a = vec!["vs-human", mine.as_str()];
    a.extend(opts);
    let out = run(&args(&a)).unwrap();
    for want in [
        "## Side by side",
        "| human | 600 |",
        "| author | 600 |",
        "| greedy | 600 |",
        "## Real time",
        "| human | log |",
        "| author | mixed |",
    ] {
        assert!(out.contains(want), "{want}: {out}");
    }
    assert!(out.contains("best player, author") && out.contains("First apart in what: never"), "{out}");
    // The scripted opening builds in another order.
    let script = format!("{dir}/vs-script.jsonl");
    write_playlog(&script, false);
    let mut a = vec!["vs-human", script.as_str()];
    a.extend(opts);
    let out = run(&args(&a)).unwrap();
    assert!(out.contains("First apart in what: run 1, purchase"), "{out}");
    let mut a = vec!["vs-human", script.as_str(), "--json"];
    a.extend(opts);
    let v: serde_json::Value = serde_json::from_str(run(&args(&a)).unwrap().trim()).unwrap();
    assert_eq!(v["rows"].as_array().unwrap().len(), 3);
    assert_eq!(v["rows"][0]["name"], "human");
    assert!(v["divergence"]["what"]["nth"].as_u64().unwrap() >= 1);
    // A tampered log is a failed check.
    let bad = format!("{dir}/vs-bad.jsonl");
    write_playlog(&bad, true);
    let mut a = vec!["vs-human", bad.as_str()];
    a.extend(opts);
    assert!(matches!(run(&args(&a)), Err(Fail::Check(_))));
    // No players besides `--skilled`'s: a usage error before any career (134: it panicked
    // after playing them).
    let a = ["vs-human", script.as_str(), "--agents", ",", "--skilled", "--milestones", &msf, "--human-models", &hf];
    assert!(matches!(run(&args(&a)), Err(Fail::Usage(_))));
    // A log from another rules revision missing a config key loads tolerantly (135): the
    // key takes today's default, with a warning; one with a key today's config dropped too.
    let old = format!("{dir}/vs-old.jsonl");
    let text = std::fs::read_to_string(&script).unwrap();
    let mut head: serde_json::Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
    head["rules_revision"] = serde_json::json!(1);
    head["config"]["modules"]["ideology"]["params"].as_object_mut().unwrap().remove("rank_figures");
    head["config"]["modules"]["ideology"]["params"]["gone_key"] = serde_json::json!(3);
    let rest: Vec<&str> = text.lines().skip(1).collect();
    std::fs::write(&old, format!("{head}\n{}\n", rest.join("\n"))).unwrap();
    // Exact replay still refuses it (a patched config is another game), naming its revision...
    match run(&args(&["playlog", &old, "--milestones", &msf, "--human-models", &hf])) {
        Err(Fail::Check(e)) => assert!(e.contains("rules revision 1") && e.contains("rank_figures"), "{e}"),
        other => panic!("{:?}", other.map(|_| ())),
    }
    // ...and best effort on today's rules plays it, saying what it patched.
    let out = run(&args(&["playlog", &old, "--today"])).unwrap();
    assert!(out.contains("warning: config modules.ideology.params.rank_figures: not in the log"), "{out}");
    assert!(out.contains("gone_key: no longer a key") && out.contains("Every action applied"), "{out}");
}

/// The play record lines a career writes as it plays (as the web client's recorder
/// does), for the career of `s`'s record.
fn record_lines(s: &hh_core::Session) -> Vec<serde_json::Value> {
    use hh_sim::playrecord::Recorder;
    let ms = hh_sim::milestones::Milestones::from_json(
        &std::fs::read_to_string(root("configs/sim/milestones.json")).unwrap(),
    )
    .unwrap();
    let rec = s.record();
    let mut g = hh_core::Session::new(&rec.config, rec.seed, None).unwrap();
    let (mut r, mut lines) = Recorder::new(&ms, &g.rules, &g.state, false);
    let mut i = 0;
    while g.state.tick < rec.ticks {
        while i < rec.actions.len() && rec.actions[i].tick == g.state.tick {
            g.apply(&rec.actions[i].action).unwrap();
            i += 1;
            lines.extend(r.observe(&ms, &g.rules, &g.state, false));
        }
        r.before(&g.state);
        g.advance(1);
        lines.extend(r.observe(&ms, &g.rules, &g.state, true));
    }
    lines
        .iter()
        .map(|l| {
            let mut v = serde_json::to_value(l).unwrap();
            v["t"] = serde_json::json!(v["tick"].as_u64().unwrap() as f64 * 100.0);
            v["speed"] = serde_json::json!(10);
            v
        })
        .collect()
}

/// A 600-tick scripted log, written bare (`<dir>/<tag>-none.jsonl`, no play record) and with
/// its play record under a header from rules revision 1 (`<tag>-with.jsonl`): the two
/// `vs_human_skilled_` tests', each under its own tag (they run side by side).
struct SkilledLogs {
    dir: String,
    msf: String,
    hf: String,
    bare: String,
    with: String,
    lines: Vec<String>,
}

fn skilled_logs(tag: &str) -> SkilledLogs {
    use hh_core::{driver, Config, Session};
    let dir = root("out/hh-sim-tests");
    std::fs::create_dir_all(&dir).unwrap();
    let (msf, hf) = (root("configs/sim/milestones.json"), root("configs/sim/humans.json"));
    let c = Config::from_json(&std::fs::read_to_string(baseline()).unwrap()).unwrap();
    let mut s = Session::new(&c, 7, None).unwrap();
    driver::play(&mut s, 600, driver::Policy::Script);
    let bare = format!("{dir}/{tag}-none.jsonl");
    write_log_of(&bare, &c, &s, false);
    let with = format!("{dir}/{tag}-with.jsonl");
    let mut text = std::fs::read_to_string(&bare).unwrap();
    for l in record_lines(&s) {
        text.push_str(&format!("{l}\n"));
    }
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let mut head: serde_json::Value = serde_json::from_str(&lines[0]).unwrap();
    head["rules_revision"] = serde_json::json!(1);
    lines[0] = head.to_string();
    std::fs::write(&with, lines.join("\n") + "\n").unwrap();
    SkilledLogs { dir, msf, hf, bare, with, lines }
}

#[test]
fn vs_human_skilled_reads_the_play_record() {
    let SkilledLogs { msf, hf, bare, with, .. } = skilled_logs("rec");
    // No record: said plainly.
    match run(&args(&["vs-human", &bare, "--skilled", "--milestones", &msf, "--human-models", &hf])) {
        Err(Fail::Check(e)) => assert!(e.contains("no play record"), "{e}"),
        other => panic!("{:?}", other.map(|_| ())),
    }
    // With a record, and a header from another revision: no replay needed.
    let out = run(&args(&["vs-human", &with, "--skilled", "--milestones", &msf, "--human-models", &hf])).unwrap();
    for want in [
        "## Against the skilled player",
        "| At/ahead |",
        "| M1 First Light | run 1 day",
        "| quest ",
        "| research ",
        "credits a day, by run",
        "play record: ",
        "rules revision 1 (this engine plays",
    ] {
        assert!(out.contains(want), "{want}: {out}");
    }
}

#[test]
fn vs_human_skilled_reads_an_older_record_and_today_replays_best_effort() {
    let SkilledLogs { dir, msf, hf, with, lines, .. } = skilled_logs("rec2");
    // A record from before 147 (no `event` lines, a bare `run_end`) still reads: no
    // quest rows on the human's side, the rest as before.
    let older = format!("{dir}/rec-older.jsonl");
    let kept: Vec<String> = lines
        .iter()
        .filter(|l| !l.contains("\"kind\":\"event\""))
        .map(|l| {
            let mut v: serde_json::Value = serde_json::from_str(l).unwrap();
            if v["kind"] == "run_end" {
                v.as_object_mut().unwrap().retain(|k, _| k != "reason" && k != "summary");
            }
            v.to_string()
        })
        .collect();
    std::fs::write(&older, kept.join("\n") + "\n").unwrap();
    let out = run(&args(&["vs-human", &older, "--skilled", "--milestones", &msf, "--human-models", &hf])).unwrap();
    assert!(out.contains("| M1 First Light | run 1 day") && out.contains(" 0 events,"), "{out}");
    // Best effort on today's rules: every action of a log made today applies...
    let out = run(&args(&["playlog", &with, "--today"])).unwrap();
    assert!(out.contains("Every action applied"), "{out}");
    // ...and one today's game refuses (a second Data Center at once) is skipped and
    // reported; apply's reason follows, unchecked, as its wording moves with the rules.
    let bad = format!("{dir}/rec-today.jsonl");
    let buy = serde_json::json!({"t": 150.0, "kind": "action", "tick": 1, "run": 1, "day": 1, "speed": 10,
        "action": {"type": "buy", "building": "data_center"}});
    std::fs::write(&bad, format!("{}\n{buy}\n{}\n", lines[0], lines[1..].join("\n"))).unwrap();
    let out = run(&args(&["playlog", &bad, "--today"])).unwrap();
    assert!(out.contains("First stops working: run 1 day 1 (tick 1): Buy Data Center skipped,"), "{out}");
}
