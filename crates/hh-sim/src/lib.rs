//! `hh-sim`, the native command line (docs/simulator.md). It reads files and
//! prints; every rule is `hh-core`'s.

use hh_core::{
    content_hash, play, scenario, scenarios, Config, Policy, Record, Scenario, Session, RULES_REVISION, VERSION,
};
use std::fmt::Write as _;

#[cfg(not(target_arch = "wasm32"))]
pub mod ab;
pub mod agents;
pub mod autopilot;
pub mod axes;
pub mod battle;
pub mod career;
pub mod checkpoints;
pub mod content_set;
pub mod cortex_read;
pub mod effect_lines;
pub mod effect_rows;
pub mod experiment;
pub mod farm;
pub mod files;
pub mod gates;
pub mod handsfree;
pub mod human;
pub mod lab;
pub mod late_row;
pub mod live;
pub mod market;
pub mod milestones;
pub mod objectives;
pub mod odds;
pub mod params;
pub mod playlog;
pub mod playrecord;
pub mod pool;
pub mod readout;
pub mod short_days;
pub mod strategize;
pub mod summary;
pub mod timelines;
pub mod view_texts;
pub mod vs;

/// The median (the mean of the middle two of an even count); none of no rows.
pub(crate) fn median(mut xs: Vec<i64>) -> Option<i64> {
    xs.sort_unstable();
    let n = xs.len();
    (n > 0).then(|| if n % 2 == 1 { xs[n / 2] } else { (xs[n / 2 - 1] + xs[n / 2]) / 2 })
}

/// The baseline config, as this build embeds it: what a unit test plays on.
#[cfg(test)]
pub(crate) fn test_config() -> hh_core::Config {
    hh_core::Config::from_json(include_str!("../../../configs/baseline.json")).expect("baseline")
}

// The unit tests' binary (main.rs and tests/*.rs set their own): see main.rs.
#[cfg(test)]
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

pub const USAGE: &str = "usage:
  hh-sim --help                                    this usage (also printed, as an error, with no command)
  any command but `ab` (farm reads too) takes --battle-config F: play battle config F in place of the built-in configs/battle.json (337; `battle` reads its own --config)
  and --content-set FILE.ID.PATH=VALUE: one content number changed for this process (394: buildings.fusion_plant.produces.energy=40; every ship's price: projects.@ships.costs=x1.3)
  hh-sim run [--config F] [--seed S] [--ticks N] [--policy P] [--scenario NAME | --scenario-file F] [--save F] [--json]
  hh-sim replay [--summary] RECORD.json...   --summary: each end state as `run` prints it
  hh-sim show [--config F]
  hh-sim scenarios                                 the embedded scenarios (docs/scenarios.md): name and description
  hh-sim gates                                     what each quest opens (unlocks, requires, research shown, projects)
  hh-sim effect-lines [--config F]                 each card's description and the effect lines the engine prints on it
  hh-sim view-texts                                the texts the view showed over three skilled careers, a line each: `python scripts/engine_text.py` finds its examples there
  hh-sim effect-rows [--config F]                  every effect as a row of JSON (source, shown text, what it changes, before and after): `python scripts/effect_audit.py` reads it (docs/effect-audit.md)
  hh-sim golden
  hh-sim battle fleet|arrival|even|left ...         the space battle (209, hh-core's `battle`): `hh-sim battle help` for its options
  hh-sim timelines [--seed S] [--timelines N] [--player P] [options]   a career through N timelines (216): `hh-sim timelines help`
  hh-sim handsfree [--programs DIR] [--seeds A,B] [--timelines N]   the hands-free benchmark (294): `hh-sim handsfree help`
  hh-sim farm [--threads T] [--disk] READ --seed F --games C [--out O] | --table FILE | --fingerprint   a read's careers, a JSON line a seed, for remote workers (308): `hh-sim farm help`
  hh-sim ab TARGET VALUE,VALUE[,...] [options]     an A/B read on paired seeds, from late fork states, stopping when clear (394): `hh-sim ab help`
  hh-sim late-row --row ROW --building B [options]   a late Earth Tech row's building from a timeline's start, buying against barring (277): `hh-sim late-row help`
  hh-sim market [--goods G,..] [--launches N,.. --days D | --rate R,..] [--engines N,..] [options]   what a steady seller's launches pay and what speculators take (528): `hh-sim market help`
  hh-sim cortex-read [--seed S] [--days D] [--player P]   each Cortex talent's effect on a played state (266): `hh-sim cortex-read help`
  hh-sim odds collect|read ...                     an arrival wave's win rate against its strength ratio (278): `hh-sim odds` for its options
  hh-sim params [--config F] [--write]             each module's param table from the registry (--write: into docs/rules/)
  hh-sim objectives SCENARIO.json [--config F] [--seed S] [--ticks N]
  hh-sim ladder [SPEC.json] [GRID]                 the agent ladder in game time (default experiments/ladder.json)
  hh-sim experiment SPEC.json [GRID]               any spec
  hh-sim compare [--config A] [--config-b B] [--set module.key=value]... [GRID]
  hh-sim balance [GRID]                            balance: lines for the judge's missed targets
  hh-sim trace [GRID] [--player P] [--knobs K] [--seed S] [--lines | --at T | --economy [--run N] [--timeline T] [--every D] | --refusals [--run N]]
                                                   one career's actions and milestones (--lines: each day's program lines run, as <line number> <command> <outcome>;
                                                   --at T: the state at career tick T instead, what walls a run in;
                                                   --economy: stocks, rates and buildings every D days (default 50), each purchase with the player's note;
                                                   --timeline T: only timeline T's runs (0: Act 1; a run number restarts in each timeline), played past
                                                   the retirements until T ends: raise --max-ticks to reach it; --player P, --knobs K, --seed S: as timelines';
                                                   --refusals: the player's refused actions per timeline (0: Act 1) and run, counted by kind (locked, prerequisite_earlier_run, unaffordable, ...) and action;
                                                   --seeds S[,S...]: trace each seed named (not a count; not with --first-seed))
  hh-sim summarize GAMES.jsonl [--milestones F]    a read's games: each run, the milestones, the career at the end
  hh-sim agents                                    the ladder's rungs
  hh-sim axes [--seeds N] [--first-seed S] [--skills skilled,medium] [--knobs k=v,...] [--reference] [--axes a,b] [--runs N] [--max-ticks N]
              [--config F] [--set module.key=value]... [--threads T] [--fresh] [--window DAYS [--follow]] [--last-run N]
                                                   the ideology players (skilled: the skilled player committed to the axis; medium: the skilled player less what medium does not know to do, committed to it): run and day each first reaches rank 5, the parity bars (--fresh: medium from a new game; --window: then on to that run's retirement or DAYS, what it made; --follow: then on until the Telescope completes; --last-run N, with --window and --follow: play to run N's end, the Telescope done or not, and table what it paid and what run N made)
  hh-sim speed                                     native engine speed (ticks/s)
  hh-sim playlog LOG.jsonl [--json] [--milestones F] [--human-models F] [--today]   replay and measure a human's play log, with a row a run (--today: best-effort on today's rules)
  hh-sim vs-human LOG.jsonl [--agents a,b] [--humans a,b] [--ticks N] [--json] [--threads T] [--milestones F] [--human-models F] [--include-accelerated] [--include-autoplayer] [--skilled [--agent SPEC]: the log's record beside the skilled player (or SPEC) alone, no replay]
                                                   the sim players on the log's game, beside the human
  hh-sim checkpoints make [--seed S | --find FIRST..LAST [--all] [--threads T]] [--dir D] [--root R]
  hh-sim checkpoints stale
                                                   debug checkpoints (docs/checkpoints.md): the medium player's career on one seed, a save as each Act 1 quest starts
                                                   and each named one (act2_start, mid_act2, act3_start, telescope_run), written to D (default web/public/checkpoints under R, default .); --find: the first seed whose arc completes with every named one due and whose expert, played on from the Telescope quest, does an Act 2 quest, a line a seed on stderr (--all: every seed of the range on T threads, the lines on stdout too)
  hh-sim checkpoints vs ID [LOG.jsonl] [--days N] [--every D] [--project P] [--dir D] [--agent SPEC] [--dump FILE]
                                                   the skilled player from checkpoint ID, beside a play log started from it: what each paid of the project's costs, and credits earned, by day
  hh-sim strategy search START [--seeds N] [--first-seed S] [--runs N] [--axis K] [--threads T] [--write] [--file F] [--key K] [--other F] [--shortlist N] [--run-only] [--warm] [--extend] [--try RUN=JSON] [--content DIR]
                                                   the expert's strategies, searched offline, on request only (docs/strategies.md): START is `new` (a new game, run by run:
                                                   the run alone, the career stage, then the `learn` branch, progress on stderr) or a checkpoint id;
                                                   --write stores what it found in configs/sim/strategies.json when the held-out guard lets it; --other F the career the branch did not keep
  hh-sim strategy read START [--seeds N] [--first-seed S] [--runs N] [--axis K] [--threads T] [--reference] [--plain] [--trace] [--try RUN=JSON] [--dump DIR] [--file F] [--key K] [--content DIR]
                                                   the expert on its stored strategies from START, on seeds the search did not see: each run's days,
                                                   credits earned and what the goal was paid, with medians (--reference: the reference opening beside it)
  hh-sim strategy show [FILE] | hh-sim strategy stale | hh-sim strategy regenerate [KEY ...] [--threads T] [--cold]
                                                   the stored strategies as play advice with what the search tried; the starts searched on another rules revision;
                                                   every stored start (or KEY) searched again and written where the held-out guard lets it (the expert's, on request only; each career with its learn branch about 17 minutes on 6 threads)
  hh-sim generalist [--seeds N] [--first-seed S] [--runs N] [--max-ticks N] [--threads T] [--tiers skilled,strong,medium,casual,simple,earth-first,own-ships,expert] [--agent SPEC]
                                                   the generalist's readouts (221): per seed, the run and day of each Act 1 main quest; per tier, the seeds with the Telescope by run 5
  hh-sim accelerate [--seed S] [--config F] [--agent SPEC] [--boost P,R,B | --no-boost] [--target milestone|quest|end|current:QUEST]
                    [--budget TICKS] [--save RECORD]   debug: a fresh career on the autopilot (docs/simulator-measuring.md, Accelerators)
GRID: [SPEC.json] [--agents a,b] [--humans a,b] [--seeds N] [--first-seed S]
      [--retirements N] [--max-ticks N] [--config F] [--set module.key=value]... [--threads T]
      [--out DIR (ladder, experiment, compare)] [--human-models F] [--milestones F]
players: [name=]agent[:knob=value,...]; --humans adds real time projected by those human models
defaults: --config configs/baseline.json --seed 0 --ticks 1000 (objectives: 5000) --policy idle
policies: idle, greedy (buy whatever is affordable every tick), greedy:every=N, script";

/// A failure: bad arguments or input (exit 2) or a failed check (exit 1).
#[derive(Debug)]
pub enum Fail {
    /// Bad arguments: printed with the usage text.
    Usage(String),
    /// A file that won't read or load (a missing file, a config with a renamed key): its
    /// one-line cause printed alone, exit 2, so a runner keeping the output's tail keeps it.
    Input(String),
    Check(String),
    /// A failed check whose text is the command's whole report (`accelerate`'s step list):
    /// printed to stdout as a pass's would be, exit 1 (229: a script redirecting stdout
    /// keeps it either way).
    Report(String),
}

impl Fail {
    /// The failure's text, whatever its kind.
    pub fn into_message(self) -> String {
        match self {
            Fail::Usage(s) | Fail::Input(s) | Fail::Check(s) | Fail::Report(s) => s,
        }
    }
}

/// Default files, relative to the repo root (the CLI runs from there).
pub(crate) const BASELINE: &str = "configs/baseline.json";
pub(crate) const MILESTONES: &str = "configs/sim/milestones.json";
pub(crate) const HUMANS: &str = "configs/sim/humans.json";
pub(crate) const LADDER: &str = "experiments/ladder.json";
pub(crate) const BALANCE: &str = "experiments/balance.json";

pub(crate) fn usage<T>(e: impl Into<String>) -> Result<T, Fail> {
    Err(Fail::Usage(e.into()))
}

/// The default `--threads` of the commands that run careers in parallel.
pub(crate) const THREADS: usize = 6;

/// A file's text (errors name it).
pub(crate) fn read(path: &str) -> Result<String, Fail> {
    files::read(path).map_err(Fail::Input)
}

/// `--battle-config F` taken out of a command line (337): the process plays F's battle
/// config in place of the built-in `configs/battle.json` (or the built-in one when absent),
/// so a sim read arms a battle config without a build. Read through the farm's file tree.
pub(crate) fn take_battle_config(args: &[String]) -> Result<Vec<String>, Fail> {
    let (mut out, mut file) = (Vec::new(), None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--battle-config" {
            file = Some(it.next().cloned().ok_or_else(|| Fail::Usage("--battle-config needs a value".into()))?);
        } else {
            out.push(a.clone());
        }
    }
    let json = file.as_deref().map(read).transpose()?;
    hh_core::battle::set_override(json.as_deref())
        .map_err(|e| Fail::Input(format!("--battle-config {}: {e}", file.unwrap_or_default())))?;
    Ok(out)
}

/// An option's whole-number value, or the usage error that names the option.
pub(crate) fn number(flag: &str, v: &str) -> Result<u64, Fail> {
    v.parse().map_err(|_| Fail::Usage(format!("{flag}: not a number: {v}")))
}

/// A comma-separated list, empty pieces dropped.
pub(crate) fn list(s: &str) -> Vec<String> {
    s.split(',').filter(|x| !x.is_empty()).map(String::from).collect()
}

/// The milestones file at `path` (errors name it).
pub(crate) fn load_milestones(path: &str) -> Result<milestones::Milestones, Fail> {
    milestones::Milestones::from_json(&read(path)?).map_err(|e| Fail::Input(format!("{path}: {e}")))
}

/// The human time models file at `path` (errors name it).
pub(crate) fn load_humans(path: &str) -> Result<human::Humans, Fail> {
    human::Humans::from_json(&read(path)?).map_err(|e| Fail::Input(format!("{path}: {e}")))
}

/// The play log at `path` (errors name it).
pub(crate) fn load_log(path: &str) -> Result<playlog::Log, Fail> {
    let text = read(path)?;
    // Tolerant (Matt, 2026-11-27): a config key the log lacks takes today's default.
    // (This build's own baseline, embedded: the defaults are the rules it plays.)
    let today: Option<serde_json::Value> = serde_json::from_str(include_str!("../../../configs/baseline.json")).ok();
    playlog::Log::parse_with(&text, today.as_ref()).map_err(|e| {
        // A log from another rules revision says so, without the usage text (134: every log
        // Matt had, a revision or more old, failed on a missing config key under 40 lines of usage).
        let logged = text
            .lines()
            .next()
            .and_then(|l| serde_json::from_str::<serde_json::Value>(l).ok())
            .and_then(|h| h.get("rules_revision").and_then(serde_json::Value::as_u64));
        match logged {
            Some(n) if n != u64::from(hh_core::RULES_REVISION) => Fail::Check(format!(
                "{path}: {e}\nThe log is rules revision {n}, this build {}: replay it on a build of that revision (scripts/baseline.py, docs/simulator-humans.md, *Old logs*).",
                hh_core::RULES_REVISION
            )),
            _ => Fail::Input(format!("{path}: {e}")),
        }
    })
}

/// The config at `path` (errors name it).
pub(crate) fn load_config(path: &str) -> Result<Config, Fail> {
    Config::from_json(&read(path)?).map_err(|e| Fail::Input(format!("{path}: {e}")))
}

struct Opts {
    config: String,
    seed: u64,
    ticks: u64,
    ticks_given: bool,
    policy: Policy,
    scenario: Option<Scenario>,
    save: Option<String>,
    json: bool,
    summary: bool,
    rest: Vec<String>,
    /// The options given, in order (checked against what the command reads).
    given: Vec<String>,
}

/// The options each single-game command reads (`parse` takes them all).
fn reads(cmd: &str) -> &'static [&'static str] {
    match cmd {
        "run" => &["--config", "--seed", "--ticks", "--policy", "--scenario", "--scenario-file", "--save", "--json"],
        "replay" => &["--summary"],
        "show" | "effect-rows" | "effect-lines" => &["--config"],
        "objectives" => &["--config", "--seed", "--ticks"],
        _ => &[],
    }
}

fn parse(args: &[String]) -> Result<Opts, Fail> {
    let mut o = Opts {
        config: BASELINE.into(),
        seed: 0,
        ticks: 1000,
        ticks_given: false,
        policy: Policy::Idle,
        scenario: None,
        save: None,
        json: false,
        summary: false,
        rest: Vec::new(),
        given: Vec::new(),
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = |name: &str| it.next().cloned().ok_or_else(|| Fail::Usage(format!("{name} needs a value")));
        if a.starts_with("--") {
            o.given.push(a.clone());
        }
        match a.as_str() {
            "--config" => o.config = val("--config")?,
            "--seed" => {
                let v = val("--seed")?;
                o.seed = number("--seed", &v)?;
            }
            "--ticks" => {
                let v = val("--ticks")?;
                o.ticks = number("--ticks", &v)?;
                o.ticks_given = true;
            }
            "--policy" => o.policy = Policy::parse(&val("--policy")?).map_err(Fail::Usage)?,
            "--scenario" => o.scenario = Some(scenario(&val("--scenario")?).map_err(Fail::Usage)?.clone()),
            "--scenario-file" => {
                let f = val("--scenario-file")?;
                o.scenario = Some(Scenario::from_json(&read(&f)?).map_err(|e| Fail::Usage(format!("{f}: {e}")))?);
            }
            "--save" => o.save = Some(val("--save")?),
            "--json" => o.json = true,
            "--summary" => o.summary = true,
            s if s.starts_with("--") => return usage(format!("unknown option {s}")),
            s => o.rest.push(s.to_string()),
        }
    }
    Ok(o)
}

/// Runs a command line (without the program name); returns what to print.
pub fn run(args: &[String]) -> Result<String, Fail> {
    let Some((cmd, rest)) = args.split_first() else {
        return usage("no command");
    };
    if matches!(cmd.as_str(), "--help" | "-h" | "help") {
        return Ok(USAGE.to_string());
    }
    // 337: `--battle-config F` on any command (the farm takes it per shard, from its tree).
    let stripped;
    // 394: `--content-set FILE.ID.PATH=VALUE` likewise. `ab` takes neither: it writes `--content-set`
    // itself for the arms of a `content:` target.
    let rest: &[String] = if cmd == "farm" || cmd == "ab" {
        rest
    } else {
        stripped = content_set::take(&take_battle_config(rest)?)?;
        &stripped
    };
    if lab::COMMANDS.contains(&cmd.as_str()) {
        return lab::run(cmd, rest);
    }
    match cmd.as_str() {
        "playlog" => return playlog_cmd(rest),
        "vs-human" => return vs::run(rest),
        "accelerate" => return autopilot::cli(rest),
        "params" => return params::run(rest),
        "summarize" => return summarize_cmd(rest),
        "battle" if rest.first().is_some_and(|a| a == "help" || a == "--help") => return Ok(battle::USAGE.to_string()),
        "battle" => return battle::run(rest),
        "axes" => return axes::run(rest),
        "timelines" => return timelines::run(rest),
        "handsfree" => return handsfree::run(rest),
        #[cfg(not(target_arch = "wasm32"))]
        "farm" => return farm::cli(rest),
        #[cfg(not(target_arch = "wasm32"))]
        "ab" => return ab::cli(rest),
        "odds" => return odds::run(rest),
        "late-row" => return late_row::run(rest),
        "market" => return market::run(rest),
        "cortex-read" => return cortex_read::run(rest),
        "checkpoints" => return checkpoints::run(rest),
        "strategy" => return strategize::run(rest),
        "generalist" => return readout::run(rest),
        _ => {}
    }
    let o = parse(rest)?;
    if cmd != "replay" && cmd != "objectives" && !o.rest.is_empty() {
        return usage(format!("unexpected argument {:?}", o.rest[0]));
    }
    if let Some(opt) = o.given.iter().find(|g| !reads(cmd).contains(&g.as_str())) {
        return usage(format!("{cmd} does not take {opt}"));
    }
    match cmd.as_str() {
        "run" => run_game(&o),
        "replay" => replay(&o.rest, o.summary),
        "show" => {
            let c = load_config(&o.config)?;
            Ok(format!(
                "{}\nconfig hash {}\ncontent hash {}\nrules revision {RULES_REVISION}\n",
                c.to_json(),
                c.hash(),
                content_hash()
            ))
        }
        "gates" => Ok(gates::run()),
        "effect-lines" => Ok(effect_lines::run(&hh_core::Rules::new(&load_config(&o.config)?).map_err(Fail::Usage)?)),
        "view-texts" => view_texts::run(),
        "effect-rows" => effect_rows::run(&load_config(&o.config)?).map_err(Fail::Usage),
        "scenarios" => Ok(scenarios().iter().map(|s| format!("{}: {}\n", s.name, s.description)).collect()),
        "objectives" => {
            let [path] = o.rest.as_slice() else {
                return usage("objectives: give one scenario file");
            };
            let c = load_config(&o.config)?;
            let ticks = if o.ticks_given { o.ticks } else { 5000 };
            objectives::run(path, &read(path)?, &c, o.seed, ticks).map_err(Fail::Usage)
        }
        "golden" => {
            let c = load_config(BASELINE)?;
            let s = hh_core::driver::golden_session(&c).map_err(Fail::Usage)?;
            Ok(format!(
                "revision {RULES_REVISION} fingerprint {} content {} config {}\n",
                s.state.fingerprint(),
                content_hash(),
                c.hash()
            ))
        }
        other => usage(format!("unknown command {other:?}")),
    }
}

fn run_game(o: &Opts) -> Result<String, Fail> {
    let c = load_config(&o.config)?;
    let mut s = Session::new(&c, o.seed, o.scenario.as_ref()).map_err(Fail::Usage)?;
    play(&mut s, o.ticks, o.policy);
    let rec = s.record();
    let (replayed, warnings) = rec.replay().map_err(Fail::Check)?;
    let replay_ok = replayed == s.state && warnings.is_empty();
    if let Some(path) = &o.save {
        std::fs::write(path, rec.to_json() + "\n").map_err(|e| Fail::Usage(format!("{path}: {e}")))?;
    }
    let out = if o.json {
        serde_json::json!({
            "engine": VERSION,
            "rules_revision": RULES_REVISION,
            "config": c.name,
            "config_hash": c.hash(),
            "content_hash": content_hash(),
            "seed": o.seed.to_string(),
            "scenario": o.scenario.as_ref().map(|s| &s.name),
            "actions": rec.actions.len(),
            "fingerprint": s.state.fingerprint(),
            "replay_ok": replay_ok,
            "state": s.state,
        })
        .to_string()
            + "\n"
    } else {
        let mut t = String::new();
        let _ = writeln!(
            t,
            "{} (config {}, content {}), seed {}{}, rules revision {RULES_REVISION}",
            c.name,
            c.hash(),
            content_hash(),
            o.seed,
            o.scenario.as_ref().map(|s| format!(", scenario {}", s.name)).unwrap_or_default()
        );
        t.push_str(&state_summary(&s.rules, &s.state, rec.actions.len()));
        let _ = writeln!(t, "fingerprint {}", s.state.fingerprint());
        let _ = writeln!(t, "replay {}", if replay_ok { "ok" } else { "MISMATCH" });
        t
    };
    if replay_ok {
        Ok(out)
    } else {
        Err(Fail::Check(format!("{out}replay mismatch: {warnings:?}")))
    }
}

/// `hh-sim playlog LOG [--json] [--milestones F] [--human-models F] [--today]`: replays
/// a human's play log and measures it as the ladder measures an agent; `--today` plays
/// its actions best-effort on today's rules instead ([`playlog::replay_today`]).
fn playlog_cmd(args: &[String]) -> Result<String, Fail> {
    let (mut path, mut json, mut today) = (None, false, false);
    let mut milestones = MILESTONES.to_string();
    let mut humans = HUMANS.to_string();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--json" => json = true,
            "--today" => today = true,
            "--milestones" => milestones = it.next().ok_or(Fail::Usage("--milestones needs a value".into()))?.clone(),
            "--human-models" => humans = it.next().ok_or(Fail::Usage("--human-models needs a value".into()))?.clone(),
            f if f.starts_with("--") => return usage(format!("playlog: unknown option {f:?}")),
            f if path.is_none() => path = Some(f.to_string()),
            f => return usage(format!("playlog: one log at a time (also given {f:?})")),
        }
    }
    let Some(path) = path else {
        return usage("playlog: give a log file");
    };
    let log = load_log(&path)?;
    if today {
        let r = playlog::replay_today(&log).map_err(|e| Fail::Check(format!("{path}: {e}")))?;
        return Ok(if json {
            serde_json::json!({ "log": path, "warnings": log.warnings, "today": r }).to_string() + "\n"
        } else {
            playlog::today_report(&path, &log, &r)
        });
    }
    let ms = load_milestones(&milestones)?;
    let pf = load_humans(&humans)?;
    let r = playlog::replay(&log, &ms).map_err(|e| Fail::Check(format!("{path}: replay failed: {e}")))?;
    let out = if json {
        serde_json::json!({
            "log": path,
            "career": log.career,
            "rules_revision": log.rules_revision,
            "config_hash": log.config_hash,
            "commit": log.commit,
            "fingerprint": r.fingerprint,
            "reproduced": r.matches,
            "accelerated": log.accelerated,
            "game": r.game,
            "time": r.time,
            "runs": r.runs,
        })
        .to_string()
            + "\n"
    } else {
        playlog::report(&path, &log, &r, ms, pf)
    };
    match r.matches {
        Some(false) => Err(Fail::Check(out)),
        _ => Ok(out),
    }
}

/// `hh-sim summarize GAMES.jsonl [--milestones F]`: a read's per-game tables.
fn summarize_cmd(args: &[String]) -> Result<String, Fail> {
    let mut path = None;
    let mut milestones = MILESTONES.to_string();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--milestones" => milestones = it.next().ok_or(Fail::Usage("--milestones needs a value".into()))?.clone(),
            f if f.starts_with("--") => return usage(format!("summarize: unknown option {f:?}")),
            f if path.is_none() => path = Some(f.to_string()),
            f => return usage(format!("summarize: one games.jsonl at a time (also given {f:?})")),
        }
    }
    let Some(path) = path else {
        return usage("summarize: give a games.jsonl");
    };
    let games = summary::parse(&read(&path)?).map_err(|e| Fail::Usage(format!("{path}: {e}")))?;
    let ms = load_milestones(&milestones)?;
    Ok(summary::tables(&games, &ms))
}

/// The end of a game as `run` prints it: tick, run and day, each resource,
/// the buildings owned and the career log.
fn state_summary(rules: &hh_core::Rules, g: &hh_core::GameState, actions: usize) -> String {
    let mut t = String::new();
    let v = rules.view(g);
    let _ = writeln!(t, "tick {}, run {} day {}, {actions} actions", g.tick, v.run, v.day);
    for r in &v.resources {
        let cap = r.cap.map(|c| format!(" / {c}")).unwrap_or_default();
        let _ = writeln!(t, "  {:<16} {}{cap}  ({} per day)", r.name, r.amount, r.per_day);
    }
    for b in v.buildings.iter().filter(|b| b.owned > 0) {
        let _ = writeln!(t, "  {:<20} {} owned, {} active", b.name, b.owned, b.active);
    }
    t.push_str(&objectives::career_log(g));
    t
}

fn replay(paths: &[String], summary: bool) -> Result<String, Fail> {
    if paths.is_empty() {
        return usage("replay: no record given");
    }
    let mut out = String::new();
    let mut bad = false;
    for p in paths {
        let rec = Record::from_json(&read(p)?);
        match rec.as_ref().map_err(Clone::clone).and_then(|r| r.replay()) {
            Ok((g, warnings)) => {
                let _ = writeln!(out, "{p}: tick {}, fingerprint {}", g.tick, g.fingerprint());
                if let (true, Ok(r)) = (summary, &rec) {
                    let rules = hh_core::Rules::new(&r.config).map_err(Fail::Usage)?;
                    out.push_str(&state_summary(&rules, &g, r.actions.len()));
                }
                for w in &warnings {
                    let _ = writeln!(out, "  warning: {w}");
                }
                bad |= !warnings.is_empty();
            }
            Err(e) => {
                let _ = writeln!(out, "{p}: FAILED: {e}");
                bad = true;
            }
        }
    }
    if bad {
        Err(Fail::Check(out))
    } else {
        Ok(out)
    }
}
