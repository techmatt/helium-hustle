//! The measuring commands: `ladder`, `experiment`, `compare`, `balance`, `trace`
//! (with its state dump and line replay), `agents`, `speed` (docs/simulator-measuring.md).
//! `lib.rs` dispatches these here (`lib.rs::run` dispatches every other command).

use std::fmt::Write as _;
use std::time::Instant;

use hh_core::{driver, Config, Fx, Session};

use crate::experiment::{self, Spec, Variant};
use crate::{files, list, read, usage, Fail, BALANCE, BASELINE, HUMANS, LADDER, MILESTONES, THREADS};

mod trace;
pub use trace::{action_label, day_lines};
use trace::{economy_trace, refusals_trace, state_at};

pub const COMMANDS: &[&str] = &["ladder", "experiment", "compare", "balance", "trace", "agents", "speed"];

#[derive(Default)]
struct Grid {
    spec: Option<String>,
    agents: Option<Vec<String>>,
    humans: Option<Vec<String>>,
    seeds: Option<u64>,
    first_seed: Option<u64>,
    retirements: Option<u32>,
    max_ticks: Option<u64>,
    threads: usize,
    out: Option<String>,
    human_models: String,
    milestones: String,
    config: Option<String>,
    config_b: Option<String>,
    set: Vec<String>,
    /// `trace --lines`: each day's program lines run.
    lines: bool,
    /// `trace --at T`: the state at career tick T instead of the trace.
    at: Option<u64>,
    /// `trace --economy`: one career's economy over time ([`economy_trace`]).
    economy: bool,
    /// `trace --economy --run N`: only that run (of every timeline unless `--timeline`).
    run: Option<u32>,
    /// `trace --economy --timeline T` (345): only timeline T (0: Act 1); the career plays on
    /// whatever its retirements until T ends (or `--max-ticks`).
    timeline: Option<u32>,
    /// `trace --economy --every D`: a sample every D days (default 50).
    every: Option<u64>,
    /// `trace --refusals`: the player's refused actions, counted ([`refusals_trace`]).
    refusals: bool,
    /// `trace --player P` (345): the player `timelines --player P` plays (`live::spec`), in
    /// place of `--agents`.
    player: Option<String>,
    /// `trace --knobs K` (345): more of the player's knobs (`agents::add_knobs`).
    knobs: Option<String>,
    /// `trace --seed S` (345): that one seed (`--first-seed S --seeds 1`).
    seed: Option<u64>,
}

/// Players, comma-separated; a piece with `=` after a spec with knobs is
/// another knob of it unless it names a player (`name=kind[:...]`, a rung's
/// kind, or `name=tier`): `author:a=1,b=2,greedy` is two players, `slow=author:min_gap=110`
/// one, named, `x=medium` one, and `handsoff:every=5,loadout=C:/x.txt` one.
pub fn agent_list(s: &str) -> Vec<String> {
    let names_a_player = |piece: &str| {
        let spec = crate::agents::named(piece).1;
        crate::agents::tier(spec).is_some()
            || piece.contains(':') && crate::agents::RUNGS.iter().any(|r| r.0 == crate::agents::kind(spec))
    };
    let mut out: Vec<String> = Vec::new();
    for piece in s.split(',').filter(|x| !x.is_empty()) {
        match out.last_mut() {
            Some(prev) if piece.contains('=') && !names_a_player(piece) && prev.contains(':') => {
                prev.push(',');
                prev.push_str(piece);
            }
            _ => out.push(piece.to_string()),
        }
    }
    out
}

fn parse(args: &[String]) -> Result<Grid, Fail> {
    let mut g =
        Grid { threads: THREADS, human_models: HUMANS.into(), milestones: MILESTONES.into(), ..Default::default() };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = |name: &str| it.next().cloned().ok_or_else(|| Fail::Usage(format!("{name} needs a value")));
        fn num<T: std::str::FromStr>(name: &str, v: String) -> Result<T, Fail> {
            v.parse().map_err(|_| Fail::Usage(format!("bad {name} {v:?}")))
        }
        match a.as_str() {
            "--lines" => g.lines = true,
            "--at" => g.at = Some(num(a, val(a)?)?),
            "--economy" => g.economy = true,
            "--refusals" => g.refusals = true,
            "--run" => g.run = Some(num::<u32>(a, val(a)?)?),
            "--timeline" => g.timeline = Some(num::<u32>(a, val(a)?)?),
            "--every" => g.every = Some(num::<u64>(a, val(a)?)?.max(1)),
            "--agents" => g.agents = Some(agent_list(&val(a)?)),
            "--humans" => g.humans = Some(list(&val(a)?)),
            "--seeds" => g.seeds = Some(num(a, val(a)?)?),
            "--first-seed" => g.first_seed = Some(num(a, val(a)?)?),
            "--retirements" => g.retirements = Some(num(a, val(a)?)?),
            "--max-ticks" => g.max_ticks = Some(num(a, val(a)?)?),
            "--threads" => g.threads = num(a, val(a)?)?,
            "--out" => g.out = Some(val(a)?),
            "--human-models" => g.human_models = val(a)?,
            "--milestones" => g.milestones = val(a)?,
            "--config" => g.config = Some(val(a)?),
            "--config-b" => g.config_b = Some(val(a)?),
            "--set" => g.set.push(val(a)?),
            "--player" => g.player = Some(val(a)?),
            "--knobs" => g.knobs = Some(val(a)?),
            "--seed" => g.seed = Some(num(a, val(a)?)?),
            s if s.starts_with("--") => return usage(format!("unknown option {s}")),
            s if g.spec.is_none() => g.spec = Some(s.to_string()),
            s => return usage(format!("unexpected argument {s:?}")),
        }
    }
    if g.threads == 0 {
        return usage("--threads must be at least 1");
    }
    Ok(g)
}

impl Grid {
    /// The spec at `path` with the grid's overrides.
    fn spec(&self, path: &str) -> Result<Spec, Fail> {
        let mut s = Spec::from_json(&read(path)?).map_err(|e| Fail::Usage(format!("{path}: {e}")))?;
        if let Some(v) = &self.agents {
            s.agents = v.clone();
        }
        if let Some(p) = &self.player {
            s.agents = vec![crate::live::spec(p, "none").map_err(Fail::Usage)?];
        }
        if let Some(k) = &self.knobs {
            for a in &mut s.agents {
                crate::agents::add_knobs(a, k);
            }
        }
        if let Some(v) = self.seed {
            (s.first_seed, s.seeds) = (v, 1);
        }
        if let Some(v) = &self.humans {
            s.humans = v.clone();
        }
        if let Some(v) = self.seeds {
            s.seeds = v;
        }
        if let Some(v) = self.first_seed {
            s.first_seed = v;
        }
        if let Some(v) = self.retirements {
            s.retirements = v;
        }
        if let Some(v) = self.max_ticks {
            s.max_ticks = v;
        }
        if let Some(v) = &self.config {
            s.configs = vec![v.clone()];
        }
        // `--set` lands on every variant (for compare, on side B only: see there).
        for v in &mut s.variants {
            v.set.extend(self.set.iter().cloned());
        }
        s.check().map_err(Fail::Usage)?;
        Ok(s)
    }

    /// Refuses options the command doesn't read.
    fn only(&self, cmd: &str, out: bool, config_b: bool) -> Result<(), Fail> {
        if self.out.is_some() && !out {
            return usage(format!("{cmd} writes no files: --out not taken"));
        }
        if self.config_b.is_some() && !config_b {
            return usage("--config-b is compare's");
        }
        if (self.lines || self.at.is_some() || self.economy || self.refusals) && cmd != "trace" {
            return usage("--lines, --at, --economy and --refusals are trace's");
        }
        if self.refusals && (self.economy || self.at.is_some() || self.lines || self.every.is_some()) {
            return usage("trace --refusals takes only --run of trace's options");
        }
        if (self.player.is_some() || self.knobs.is_some() || self.seed.is_some()) && cmd != "trace" {
            return usage("--player, --knobs and --seed are trace's (timelines and handsfree take their own)");
        }
        if self.player.is_some() && self.agents.is_some() {
            return usage("trace: --player or --agents, not both");
        }
        if self.seed.is_some() && (self.first_seed.is_some() || self.seeds.is_some()) {
            return usage("trace: --seed or --first-seed/--seeds, not both");
        }
        if self.every.is_some() && !self.economy {
            return usage("--every is trace --economy's");
        }
        if self.timeline.is_some() && !self.economy {
            return usage("--timeline is trace --economy's");
        }
        if self.run.is_some() && !self.economy && !self.refusals {
            return usage("--run is trace --economy's and --refusals'");
        }
        if self.economy && (self.at.is_some() || self.lines) {
            return usage("trace --economy takes neither --at nor --lines");
        }
        if self.at.is_some() && self.lines {
            return usage("trace --at dumps the state: --lines not taken");
        }
        Ok(())
    }

    fn load(&self, spec: Spec) -> Result<experiment::Loaded, Fail> {
        experiment::load(spec, &read(&self.human_models)?, &read(&self.milestones)?, &files::read).map_err(Fail::Usage)
    }
}

pub fn run(cmd: &str, args: &[String]) -> Result<String, Fail> {
    if cmd == "trace" {
        if let Some(out) = trace_seeds(args)? {
            return Ok(out);
        }
    }
    let g = parse(args)?;
    match cmd {
        "ladder" | "experiment" => {
            let path = match (&g.spec, cmd) {
                (Some(p), _) => p.clone(),
                (None, "ladder") => LADDER.into(),
                (None, _) => return usage("experiment: give a spec file"),
            };
            g.only(cmd, true, false)?;
            let l = g.load(g.spec(&path)?)?;
            let dir = g.out.clone().unwrap_or(format!("out/experiments/{}", l.spec.name));
            let res = experiment::run(&l, &files::read, g.threads, Some(&dir)).map_err(Fail::Usage)?;
            let sums = summaries(&res, &l);
            let mut table = experiment::tables(&sums, &l);
            let _ = writeln!(table, "\n{}", speed_line());
            let _ = writeln!(table, "{}", wasm_speed_line());
            experiment::write_out(&dir, &l, &res, &sums, &table).map_err(Fail::Usage)?;
            let out = format!(
                "{} ({} games, {:.1} s wall)\n\n{table}\nwritten to {dir}/ (report.md, results.json, games.jsonl)\n",
                l.spec.name,
                res.cells.iter().map(|c| c.1.len()).sum::<usize>(),
                res.wall_s
            );
            replayed(&[&res], out)
        }
        "compare" => {
            g.only(cmd, true, true)?;
            let a_path = g.config.clone().unwrap_or(BASELINE.into());
            let b_path = g.config_b.clone().unwrap_or(a_path.clone());
            if g.config_b.is_none() && g.set.is_empty() {
                return usage("compare: give --config-b B or --set module.key=value");
            }
            let base = g.spec.clone().unwrap_or(BALANCE.into());
            // Side A is the plain config, side B it or --config-b with --set;
            // the spec's own variants are dropped so the cells pair one to one.
            let mut sa = g.spec(&base)?;
            sa.name = "compare".into();
            sa.configs = vec![a_path.clone()];
            sa.variants = vec![Variant { name: "a".into(), set: Vec::new() }];
            let mut sb = sa.clone();
            sb.configs = vec![b_path.clone()];
            sb.variants = vec![Variant { name: "b".into(), set: g.set.clone() }];
            let la = g.load(sa)?;
            let lb = g.load(sb)?;
            // Side B's config built before side A plays: a bad --set is a usage error at
            // once, not after side A's whole grid (346: ~5 s of the fast lane).
            experiment::first_cell(&lb.spec, &files::read).map_err(Fail::Usage)?;
            let ra = experiment::run(&la, &files::read, g.threads, None).map_err(Fail::Usage)?;
            let rb = experiment::run(&lb, &files::read, g.threads, None).map_err(Fail::Usage)?;
            let name_b = if g.set.is_empty() { b_path.clone() } else { format!("{b_path} {}", g.set.join(" ")) };
            let models = la.models();
            let model = models.first().and_then(|(n, h)| Some((n.as_str(), (*h)?)));
            let mut t = experiment::compare_table(&ra, &rb, &la.milestones, (&a_path, &name_b), model);
            for (label, l, r) in [("A", &la, &ra), ("B", &lb, &rb)] {
                let _ = write!(t, "\n# Side {label}\n\n{}", experiment::tables(&summaries(r, l), l));
            }
            if let Some(dir) = &g.out {
                std::fs::create_dir_all(dir).map_err(|e| Fail::Usage(format!("{dir}: {e}")))?;
                std::fs::write(format!("{dir}/compare.md"), &t).map_err(|e| Fail::Usage(format!("{dir}: {e}")))?;
            }
            replayed(&[&ra, &rb], t)
        }
        "balance" => {
            g.only(cmd, false, false)?;
            let path = g.spec.clone().unwrap_or(BALANCE.into());
            let l = g.load(g.spec(&path)?)?;
            let res = experiment::run(&l, &files::read, g.threads, None).map_err(Fail::Usage)?;
            let lines = experiment::balance(&summaries(&res, &l), &l.milestones);
            replayed(&[&res], lines.iter().map(|l| format!("{l}\n")).collect())
        }
        "trace" => {
            g.only(cmd, false, false)?;
            let path = g.spec.clone().unwrap_or(BALANCE.into());
            let l = g.load(g.spec(&path)?)?;
            let s = &l.spec;
            let (config, scenario) = experiment::first_cell(s, &files::read).map_err(Fail::Usage)?;
            if g.refusals {
                return refusals_trace(
                    &config,
                    scenario.as_ref(),
                    s.first_seed,
                    &s.agents[0],
                    s.retirements,
                    s.max_ticks,
                    g.run,
                );
            }
            if g.economy {
                return economy_trace(
                    &config,
                    scenario.as_ref(),
                    s.first_seed,
                    &s.agents[0],
                    s.retirements,
                    s.max_ticks,
                    g.run,
                    g.timeline,
                    g.every.unwrap_or(50),
                );
            }
            // With --at, the career runs to that tick whatever its retirements.
            let game = crate::career::Game {
                config: &config,
                seed: s.first_seed,
                scenario: scenario.as_ref(),
                agent: &s.agents[0],
                retirements: if g.at.is_some() { u32::MAX } else { s.retirements },
                max_ticks: g.at.unwrap_or(s.max_ticks),
                milestones: &l.milestones,
                objectives: &l.objectives,
                trace: true,
            };
            let (r, sess) = crate::career::play_session(&game).map_err(Fail::Usage)?;
            if g.at.is_some() {
                let note = r.notes.last().map_or("", |n| n.1.as_str());
                return Ok(state_at(&sess, note));
            }
            let mut t = String::new();
            // Actions and the agent's notes, by tick (a note after that look's actions).
            let rec = sess.record();
            let mut notes = r.notes.iter().peekable();
            // With --lines, each day's program lines before the actions taken after it.
            let days = if g.lines { day_lines(&rec).map_err(Fail::Usage)? } else { Vec::new() };
            let mut days = days.iter().peekable();
            for a in &rec.actions {
                // By tick; a day's lines before a note at its tick (the day played, then the look).
                loop {
                    let day = days.peek().map(|(tick, _)| *tick).filter(|&d| d <= a.tick);
                    let note = notes.peek().map(|(tick, _)| *tick).filter(|&n| n < a.tick);
                    match (day, note) {
                        (Some(d), n) if n.is_none_or(|n| d <= n) => {
                            let (tick, d) = days.next().expect("peeked");
                            let _ = writeln!(t, "{tick:>6}  {d}");
                        }
                        (_, Some(_)) => {
                            let (tick, n) = notes.next().expect("peeked");
                            let _ = writeln!(t, "{tick:>6}  # {n}");
                        }
                        _ => break,
                    }
                }
                let _ = writeln!(t, "{:>6}  {}", a.tick, serde_json::to_string(&a.action).expect("json"));
            }
            for (tick, d) in days {
                let _ = writeln!(t, "{tick:>6}  {d}");
            }
            for (tick, n) in notes {
                let _ = writeln!(t, "{tick:>6}  # {n}");
            }
            t.push_str(&crate::objectives::career_log(&sess.state));
            let c = &sess.state.career;
            let _ = writeln!(
                t,
                "career: lifetime credits earned {} over {} days, {} shipments; best run credits {}, best run shipments {}",
                c.lifetime.credits_earned, c.lifetime.days, c.lifetime.shipments, c.best_run_credits, c.best_run_shipments
            );
            let _ = writeln!(t, "{}", serde_json::to_string(&r.runs).expect("json"));
            // The same per run as a table, for comparing two traces by eye (229).
            let _ = writeln!(t, "run   ticks    credits  ships  built  research  boredom growth/commands  projects");
            for x in &r.runs {
                let _ = writeln!(
                    t,
                    "{:>3}  {:>6}  {:>9.0}  {:>5}  {:>5}  {:>8}  {:>14.0} / {:<8.0}  {}{}",
                    x.run,
                    x.ticks,
                    x.credits_earned,
                    x.shipments,
                    x.buildings_built,
                    x.research,
                    x.boredom_growth,
                    x.boredom_commands,
                    x.projects.join(" "),
                    if x.forced { "  (forced)" } else { "" }
                );
            }
            let _ =
                writeln!(t, "{} looks, {} decisions, {} actions in {} ticks", r.looks, r.decisions, r.actions, r.ticks);
            let _ = writeln!(t, "{}", serde_json::to_string(&r.milestones).expect("json"));
            let _ = writeln!(t, "replay {}", if r.replay_ok { "ok" } else { "MISMATCH" });
            if r.replay_ok {
                Ok(t)
            } else {
                Err(Fail::Check(format!("{t}the game's record did not replay to its state")))
            }
        }
        "agents" | "speed" if !args.is_empty() => usage(format!("{cmd} takes no options")),
        "agents" => {
            let rungs: String = crate::agents::RUNGS.iter().map(|(k, w)| format!("{k:<8} {w}\n")).collect();
            Ok(format!(
                "{rungs}\nthe generalist's special cases (agents/generalist/cases.rs):\n{}\n",
                crate::agents::generalist::cases::table()
            ))
        }
        "speed" => Ok(format!("{}\n", speed_line())),
        _ => usage(format!("unknown command {cmd:?}")),
    }
}

/// `trace --seeds S[,S...]` (P1, 311): a trace plays one career, so its `--seeds` names the
/// seeds to trace (not a count, as elsewhere), each traced in turn as with `--first-seed S`,
/// under a `== seed S ==` line when there are several. `None`: no `--seeds` given.
fn trace_seeds(args: &[String]) -> Result<Option<String>, Fail> {
    let Some(at) = args.iter().position(|a| a == "--seeds") else { return Ok(None) };
    if args.iter().any(|a| a == "--first-seed") {
        return usage("trace: --seeds names the seeds to trace; give it or --first-seed, not both");
    }
    let list = args.get(at + 1).ok_or_else(|| Fail::Usage("--seeds needs a value".into()))?;
    let seeds: Vec<u64> = list
        .split(',')
        .map(|x| x.trim().parse().map_err(|_| Fail::Usage(format!("bad --seeds {list:?}: seeds, comma-separated"))))
        .collect::<Result<_, _>>()?;
    if seeds.is_empty() || args[at + 2..].iter().any(|a| a == "--seeds") {
        return usage("trace: one --seeds, its seeds comma-separated");
    }
    let mut out = String::new();
    for seed in &seeds {
        let mut one: Vec<String> = args[..at].iter().chain(&args[at + 2..]).cloned().collect();
        one.extend(["--first-seed".to_string(), seed.to_string()]);
        let t = run("trace", &one)?;
        if seeds.len() > 1 {
            out.push_str(&format!("== seed {seed} ==\n"));
        }
        out.push_str(&t);
    }
    Ok(Some(out))
}

/// Each cell's summary, in the results' cell order.
fn summaries(r: &experiment::Results, l: &experiment::Loaded) -> Vec<experiment::Summary> {
    r.cells.iter().map(|(c, games)| experiment::summarize(c, games, &l.milestones, &l.models())).collect()
}

/// `out`, or a check failure if any game's record didn't replay to its state.
fn replayed(results: &[&experiment::Results], out: String) -> Result<String, Fail> {
    let bad = results.iter().flat_map(|r| r.cells.iter()).flat_map(|c| c.1.iter()).any(|g| !g.replay_ok);
    if bad {
        Err(Fail::Check(format!("{out}a game's record did not replay to its state")))
    } else {
        Ok(out)
    }
}

/// Native engine speed: the golden game (the script reads a view each tick)
/// and a plain advance of a new game.
pub fn speed_line() -> String {
    let Ok(c) = files::read(BASELINE).and_then(|t| Config::from_json(&t)) else {
        return "engine speed: configs/baseline.json not readable".into();
    };
    let t0 = Instant::now();
    driver::golden_session(&c).expect("baseline plays");
    let scripted = driver::GOLDEN_TICKS as f64 / t0.elapsed().as_secs_f64();
    let t1 = Instant::now();
    let mut s = Session::new(&c, 1, None).expect("baseline plays");
    let n = 20_000;
    s.advance(n);
    let plain = n as f64 / t1.elapsed().as_secs_f64();
    format!("engine speed, native: {scripted:.0} ticks/s scripted (golden game, a view a tick), {plain:.0} ticks/s plain advance")
}

/// The same read in wasm, by `node scripts/wasm-speed.mjs` when the package is built.
pub fn wasm_speed_line() -> String {
    if !std::path::Path::new("web/src/wasm/hh_wasm_bg.wasm").exists() {
        return "engine speed, wasm: not measured (build web/src/wasm: node web/scripts/build-wasm.mjs)".into();
    }
    match std::process::Command::new("node").arg("scripts/wasm-speed.mjs").output() {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Ok(o) => format!("engine speed, wasm: failed ({})", String::from_utf8_lossy(&o.stderr).trim()),
        Err(e) => format!("engine speed, wasm: not measured (node: {e})"),
    }
}
