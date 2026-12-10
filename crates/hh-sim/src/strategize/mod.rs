//! `hh-sim strategy` (197; docs/strategies.md): the offline search for the expert's
//! strategies (221: the expert, run only when Matt asks), and the reads of what it found.
//!
//! A **start** is where a search or a read begins: `new` (a fresh game, run by run: each
//! run searched from the states the runs before it leave) or a checkpoint id
//! (`web/public/checkpoints/<id>.json`, its saved RNG streams reseeded per seed so one
//! saved game gives many futures). The search plays the expert
//! (`agents::expert_with`) to the end of the run on every search seed under each
//! candidate strategy and keeps the best by Matt's objective (197, 199, 200;
//! docs/strategies-search.md, *The objective*): the run alone first ([`Outcome::key`]), then
//! its career score ([`career`]).
//!
//! Sim tooling: nothing here is a rule, and the player it searches for runs no rollouts.
//!
//! Here: the CLI (arguments, starts, `read`, `show`, `regenerate`, `stale`); `play.rs`: one
//! run played and its [`Outcome`]; `search.rs`: the search and `strategy search`;
//! `guard.rs`: careers read over many seeds and the held-out guard.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use hh_core::content::{content, CommandEffect, Condition};
use hh_core::rng::Stream;
use hh_core::{Fx, GameState, Session, RULES_REVISION};

use crate::agents::strategy::{self, Found, Strategy, Tried};
use crate::agents::{self, Agent, Player};
use crate::{load_config, read, usage, Fail, BASELINE, THREADS};

mod guard;
mod play;
mod search;

use guard::*;
use play::*;
use search::*;

/// A start's states, one per seed, and what it is in words.
struct Start {
    key: String,
    what: String,
    states: Vec<(u64, GameState)>,
}

fn start(arg: &str, seeds: &[u64], axis: usize) -> Result<Start, Fail> {
    if arg == "new" {
        let config = load_config(BASELINE)?;
        let mut states = Vec::new();
        for &seed in seeds {
            states.push((seed, Session::new(&config, seed, None).map_err(Fail::Usage)?.state));
        }
        let name = hh_core::content::AXES.get(axis.wrapping_sub(1)).copied().unwrap_or("no axis");
        return Ok(Start {
            key: strategy::career_key(Some(axis)),
            what: format!("a new game, run by run, committed to the {name} axis"),
            states,
        });
    }
    let cp = crate::checkpoints::load(crate::checkpoints::DIR, arg)?;
    let base = GameState::from_json(&cp.state).map_err(|e| {
        Fail::Check(format!(
            "{arg}: made on rules revision {}, and this build ({RULES_REVISION}) can't load it: {e}",
            cp.rules_revision
        ))
    })?;
    let states = seeds
        .iter()
        .map(|&seed| {
            let mut g = base.clone();
            reseed(&mut g, seed);
            (seed, g)
        })
        .collect();
    Ok(Start {
        key: arg.to_string(),
        what: format!(
            "checkpoint {} ({}), run {} day {}, its future reseeded per seed",
            cp.id, cp.name, cp.run, cp.day
        ),
        states,
    })
}

struct Args {
    start: String,
    seeds: u64,
    first: u64,
    runs: u32,
    threads: usize,
    write: bool,
    file: String,
    key: Option<String>,
    reference: bool,
    plain: bool,
    /// `--run-only`: no career stage (each run scored alone, as before 200).
    run_only: bool,
    trace: bool,
    dump: Option<String>,
    axis: usize,
    /// `--content DIR` was given (a content variant).
    variant: bool,
    /// `--try RUN=JSON`: a strategy for that run in place of the stored one (a what-if).
    tries: Vec<(u32, Strategy)>,
    /// `--other F`: where a search writes the career its `learn` branch did not keep.
    other: Option<String>,
    /// `--shortlist N`: the career stage's line combinations (206; the run-alone stage's
    /// best of each, at most ten).
    shortlist: usize,
    /// `--warm` (207): each run starts from the strategy stored under the key and steps its
    /// line choices, then timing and `learn`, one at a time under the career score (no
    /// run-alone stage, no `learn` branch).
    warm: bool,
    /// `--extend` (207): a new career whose last run leaves its goal undone on most search
    /// seeds is searched for a run more.
    extend: bool,
}

fn in_range(flag: &str, v: u64, lo: u64, hi: u64) -> Result<u64, Fail> {
    if (lo..=hi).contains(&v) {
        Ok(v)
    } else if hi == u64::MAX {
        Err(Fail::Usage(format!("{flag} must be at least {lo} (given {v})")))
    } else {
        Err(Fail::Usage(format!("{flag} must be {lo} to {hi} (given {v})")))
    }
}

fn args(rest: &[String], seeds: u64, first: u64) -> Result<Args, Fail> {
    let mut a = Args {
        start: String::new(),
        seeds,
        first,
        runs: 3,
        threads: THREADS,
        write: false,
        file: strategy::PATH.to_string(),
        key: None,
        reference: false,
        plain: false,
        run_only: false,
        trace: false,
        dump: None,
        axis: agents::SKILLED_AXIS,
        variant: false,
        tries: Vec::new(),
        other: None,
        shortlist: SHORTLIST,
        warm: false,
        extend: false,
    };
    let mut it = rest.iter();
    while let Some(x) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{x} needs a value")));
        let num = |s: String| s.parse::<u64>().map_err(|_| Fail::Usage(format!("{s:?} is not a number")));
        match x.as_str() {
            // Out of range is a usage error (204: 0 seeds read as 1, axis 9 as the
            // Rationalist, run 0 as run 1, silently).
            "--seeds" => a.seeds = in_range("--seeds", num(val()?)?, 1, u64::MAX)?,
            "--first-seed" => a.first = num(val()?)?,
            "--runs" => a.runs = in_range("--runs", num(val()?)?, 1, 9)? as u32,
            "--threads" => a.threads = num(val()?)?.max(1) as usize,
            "--axis" => a.axis = in_range("--axis", num(val()?)?, 1, hh_core::content::AXES.len() as u64)? as usize,
            "--file" => a.file = val()?,
            "--key" => a.key = Some(val()?),
            "--dump" => a.dump = Some(val()?),
            "--other" => a.other = Some(val()?),
            "--shortlist" => a.shortlist = in_range("--shortlist", num(val()?)?, 1, 10)? as usize,
            "--try" => {
                let v = val()?;
                let (run, json) = v.split_once('=').ok_or_else(|| Fail::Usage("--try RUN=JSON".into()))?;
                let run = run.parse::<u32>().map_err(|_| Fail::Usage(format!("--try: {run:?} is not a run number")))?;
                let s: Strategy = serde_json::from_str(json).map_err(|e| Fail::Usage(format!("--try: {e}")))?;
                a.tries.push((run, s));
            }
            "--content" => {
                val()?;
                a.variant = true;
            }
            "--write" => a.write = true,
            "--reference" => a.reference = true,
            "--plain" => a.plain = true,
            "--run-only" => a.run_only = true,
            "--warm" => a.warm = true,
            "--extend" => a.extend = true,
            "--trace" => a.trace = true,
            f if f.starts_with("--") => return usage(format!("strategy: unknown option {f:?}")),
            f if a.start.is_empty() => a.start = f.to_string(),
            f => return usage(format!("strategy: one start at a time (also given {f:?})")),
        }
    }
    if a.start.is_empty() {
        return usage("strategy: give a start: new, or a checkpoint id");
    }
    Ok(a)
}

/// The strategies file at `path`: the game's own falls back to the built-in copy when
/// absent, another file starts empty; one that does not parse is an error (a `--write`
/// over it would lose its other starts).
fn read_file(path: &str) -> Result<strategy::File, Fail> {
    match std::fs::read_to_string(path) {
        Ok(t) => strategy::File::parse(&t).map_err(|e| Fail::Usage(format!("{path}: {e}"))),
        Err(_) if path == strategy::PATH => Ok(strategy::File::built_in()),
        Err(_) => Ok(strategy::File::default()),
    }
}

fn config_hash(g: &GameState) -> String {
    hh_core::Rules::for_state(g).map(|r| r.config_hash.to_string()).unwrap_or_default()
}

/// Whether two paths name one file (the same text, or the same file on disk).
fn same_file(a: &str, b: &str) -> bool {
    a == b || matches!((std::fs::canonicalize(a), std::fs::canonicalize(b)), (Ok(x), Ok(y)) if x == y)
}

fn read_cmd(rest: &[String]) -> Result<String, Fail> {
    let a = args(rest, 8, 101)?;
    if a.write || a.run_only || a.warm || a.extend || a.other.is_some() || a.shortlist != SHORTLIST {
        return usage(
            "strategy read: --write, --run-only, --warm, --extend, --other and --shortlist are search's options",
        );
    }
    if a.dump.is_some() && a.start == "new" {
        return usage("strategy read --dump: a checkpoint start's saves (a new game has none to write)");
    }
    let seeds: Vec<u64> = (a.first..a.first + a.seeds).collect();
    let st = start(&a.start, &seeds, a.axis)?;
    let file = read_file(&a.file)?;
    let key = a.key.clone().unwrap_or(st.key.clone());
    let found = file.starts.get(&key);
    let mut runs = found.map(|f| f.runs.clone()).unwrap_or_default();
    for (run, s) in &a.tries {
        runs.insert(*run, s.clone());
    }
    let mut t = format!("read from {} on seeds {}..{}\n", st.what, a.first, a.first + a.seeds - 1);
    if st.states.iter().any(|x| guard_seeds().contains(&x.0)) {
        let _ = writeln!(t, "warning: some of these seeds are the held-out guard's ({GUARD_FIRST}..{}): the searches stored were chosen on them", GUARD_FIRST + GUARD_SEEDS - 1);
    }
    match found {
        Some(f) => {
            let stale = f.rules_revision != RULES_REVISION;
            let _ = writeln!(
                t,
                "strategies [{key}] of {}, searched on rules revision {}{} (seeds {:?})",
                a.file,
                f.rules_revision,
                if stale { format!(" (STALE: this engine plays {RULES_REVISION})") } else { String::new() },
                f.seeds
            );
            if seeds.iter().any(|s| f.seeds.contains(s)) {
                let _ = writeln!(t, "warning: some of these seeds are the search's own: not a held-out read");
            }
            for (run, s) in &f.runs {
                let _ = writeln!(t, "  run {run}: {}", s.label());
            }
        }
        None => {
            let _ = writeln!(t, "no strategies stored for [{key}] in {}: the model's defaults play", a.file);
        }
    }
    if let Some(dir) = &a.dump {
        // The start's reseeded saves as checkpoint files, for another build's
        // `checkpoints vs <id>_<seed> --dir DIR`.
        if a.start != "new" {
            let cp = crate::checkpoints::load(crate::checkpoints::DIR, &a.start)?;
            std::fs::create_dir_all(dir).map_err(|e| Fail::Check(format!("{dir}: {e}")))?;
            for (seed, g) in &st.states {
                let mut c = cp.clone();
                c.id = format!("{}_{seed}", cp.id);
                c.state = g.to_json();
                let text = serde_json::to_string(&c).map_err(|e| Fail::Check(e.to_string()))?;
                std::fs::write(format!("{dir}/{}.json", c.id), text).map_err(|e| Fail::Check(format!("{dir}: {e}")))?;
            }
            let _ = writeln!(t, "wrote {} reseeded checkpoint files to {dir}", st.states.len());
        }
    }
    let n_runs = if a.start == "new" { a.runs } else { 1 };
    let clock = std::time::Instant::now();
    let career =
        |runs: &BTreeMap<u32, Strategy>, trace: bool| play_careers(&st.states, runs, n_runs, a.axis, a.threads, trace);
    for (run, s) in &a.tries {
        let _ = writeln!(t, "  tried by hand, run {run}: {}", s.label());
    }
    let (rows, notes) = career(&runs, a.trace)?;
    let wall = clock.elapsed();
    for (k, r) in rows.iter().enumerate() {
        table(&format!("the expert, run {} of the read", k + 1), r, &mut t);
        let _ = writeln!(t, "{}\n{}", did(r), fills(r));
    }
    let careers = st.states.len() as u64;
    // The arc as the held-out guard reads it (206).
    let _ = writeln!(t, "\narc: {}", Arc::of(&rows, st.states.len()).text());
    let _ = writeln!(
        t,
        "\n{careers} careers of {n_runs} run(s) in {:.2} s wall on {} threads",
        wall.as_secs_f64(),
        a.threads
    );
    if a.plain {
        let (rows, _) = career(&BTreeMap::new(), false)?;
        for (k, r) in rows.iter().enumerate() {
            table(&format!("no strategy (the model's defaults), run {} of the read", k + 1), r, &mut t);
        }
    }
    if a.reference {
        // The reference opening (189) from each seed's same start, to that run's end.
        let res = crate::pool::par_map(st.states.len(), a.threads, |i| {
            let mut agent = agents::build(crate::axes::REFERENCE_SPEC, st.states[i].0)?;
            play_agent(&st.states[i].1, agent.as_mut(), None).map(|x| x.0)
        });
        let rows: Vec<(u64, Outcome)> = res
            .into_iter()
            .enumerate()
            .map(|(i, r)| r.map(|o| (st.states[i].0, o)))
            .collect::<Result<_, _>>()
            .map_err(Fail::Check)?;
        table("the reference opening, from the same start, that run", &rows, &mut t);
    }
    if a.trace {
        let _ = writeln!(t, "\nthe first seed's looks that bought or researched:\n{notes}");
    }
    Ok(t)
}

fn show(rest: &[String]) -> Result<String, Fail> {
    if let Some(x) = rest.get(1) {
        return usage(format!("strategy show takes one file at most: {x}"));
    }
    let file = rest.first().map_or(strategy::PATH, String::as_str);
    // A file named that isn't there is an error (204: it printed its name and nothing).
    if file != strategy::PATH && !std::path::Path::new(file).exists() {
        return usage(format!("strategy show: no file {file}"));
    }
    let f = read_file(file)?;
    let mut t = format!("{file}\n");
    for (key, found) in &f.starts {
        let stale = if found.rules_revision != RULES_REVISION {
            format!(" STALE (this engine plays {RULES_REVISION}): hh-sim strategy regenerate")
        } else {
            String::new()
        };
        let _ = writeln!(
            t,
            "\n[{key}] {}; rules revision {}{stale}; {} run-rollouts, {} s, seeds {:?}",
            found.start, found.rules_revision, found.evals, found.seconds, found.seeds
        );
        for (run, s) in &found.runs {
            let _ = writeln!(t, "  run {run}: {}", s.label());
            for x in found.tried.get(run).into_iter().flatten().take(5) {
                let _ = writeln!(t, "    tried: {} -> {}", x.strategy, x.score);
            }
            if let Some(d) = found.did.get(run) {
                let _ = writeln!(t, "    on the search's seeds, {}", d.replace('\n', "\n    "));
            }
        }
        if !found.held_out.is_empty() {
            let _ = writeln!(t, "  held out when stored: {}", found.held_out);
        }
    }
    Ok(t)
}

/// `hh-sim strategy regenerate [KEY ...] [--threads T]`: every start stored in the game's
/// file (or those named) searched again, the career first, each on the seeds and for the
/// runs it was searched on before, and written where the held-out guard lets it (206): a
/// refusal keeps the stored entry and the next start goes on. The one command after a rules
/// change (the checkpoint starts search from the saved checkpoints as they stand:
/// `checkpoints make` first when those are stale too). Of the search's options only
/// `--threads` (205: another would silently win over the stored seeds, runs or axis), and
/// its own `--cold` (no `--warm` start from the stored strategy).
fn regenerate(rest: &[String]) -> Result<String, Fail> {
    let f = read_file(strategy::PATH)?;
    let (mut only, mut threads, mut cold) = (Vec::new(), None, false);
    let mut it = rest.iter();
    while let Some(x) = it.next() {
        match x.as_str() {
            "--threads" => {
                let n = it.next().ok_or_else(|| Fail::Usage("--threads needs a value".into()))?;
                n.parse::<usize>().map_err(|_| Fail::Usage(format!("--threads takes a number, not {n:?}")))?;
                threads = Some(n.clone());
            }
            "--cold" => cold = true,
            o if o.starts_with("--") => return usage(format!("strategy regenerate: {o} is not taken (only --threads and --cold: a start is searched on its stored seeds, runs and axis)")),
            k if f.starts.contains_key(k) => only.push(k.to_string()),
            k => return usage(format!("strategy regenerate: no start [{k}] stored in {}", strategy::PATH)),
        }
    }
    let mut keys: Vec<&String> = f.starts.keys().filter(|k| only.is_empty() || only.contains(k)).collect();
    keys.sort_by_key(|k| (!strategy::is_career(k), *k != strategy::CAREER));
    let mut t = String::new();
    let mut refused = Vec::new();
    let threads_n = threads.as_deref().and_then(|n| n.parse::<usize>().ok()).unwrap_or(THREADS).max(1);
    for key in keys {
        let found = &f.starts[key];
        let start = if strategy::is_career(key) { "new" } else { key.as_str() };
        let first = found.seeds.first().copied().unwrap_or(1);
        // A career is searched for three runs: since 288, Act 1's one run and the two Act 2
        // runs after it (the stored strategies are stale, regenerated only on Matt's
        // request), and one more where the career found leaves its last run's goal undone
        // on most search seeds (207: `--extend`).
        let runs = if strategy::is_career(key) { 3 } else { 1 };
        // The stored career played on these rules on its search seeds (207): one that no
        // longer ends a run on every seed is searched cold.
        let mut plays = true;
        if strategy::is_career(key) {
            let st = self::start(start, &found.seeds, found.axis)?.states;
            let n = found.runs.keys().next_back().copied().unwrap_or(1).max(runs);
            let (rows, _) = play_careers(&st, &found.runs, n, found.axis, threads_n, false)?;
            // Every run on every seed, the last ending within the cap too.
            plays = rows.iter().all(|r| r.len() == found.seeds.len())
                && rows.last().is_some_and(|r| r.iter().all(|x| x.1.days < RUN_CAP));
        }
        let mut args: Vec<String> = [
            start,
            "--seeds",
            &found.seeds.len().max(1).to_string(),
            "--first-seed",
            &first.to_string(),
            "--runs",
            &runs.to_string(),
            "--axis",
            &found.axis.to_string(),
            "--key",
            key,
            "--write",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        if strategy::is_career(key) {
            args.push("--extend".to_string());
        }
        if let Some(n) = &threads {
            args.extend(["--threads".to_string(), n.clone()]);
        }
        // Warm first (207), from the stored entry; cold when the stored career no longer
        // plays, when `--cold` is given, or when the guard refuses the warm result.
        let mut tries: Vec<bool> = if cold || !plays { vec![false] } else { vec![true, false] };
        if !plays {
            let _ = writeln!(t, "[{key}]: the stored career does not end every run on its search seeds: searched cold");
        }
        while let Some(warm) = tries.first().copied() {
            tries.remove(0);
            let mut a = args.clone();
            if warm {
                a.push("--warm".to_string());
            }
            match search_guarded(&a) {
                Ok((out, None)) => {
                    t.push_str(&out);
                    break;
                }
                Ok((out, Some(why))) => {
                    t.push_str(&out);
                    if tries.is_empty() {
                        refused.push(format!("[{key}]: {why}"));
                    } else {
                        let _ = writeln!(t, "[{key}]: the warm start refused ({why}): the full search");
                    }
                }
                // What was searched and written before the failure is still said.
                Err(Fail::Usage(e) | Fail::Input(e) | Fail::Check(e) | Fail::Report(e)) => {
                    return Err(Fail::Check(format!("{t}[{key}]: {e}")))
                }
            }
        }
    }
    if t.is_empty() {
        t.push_str("no start stored: search one first (hh-sim strategy search new --write)\n");
    }
    if !refused.is_empty() {
        let _ = writeln!(t, "\nthe held-out guard kept the stored entry for:\n  {}", refused.join("\n  "));
    }
    Ok(t)
}

/// Starts whose stored strategies were searched on another rules revision.
fn stale(rest: &[String]) -> Result<String, Fail> {
    if let Some(x) = rest.first() {
        return usage(format!("strategy stale takes no options: {x}"));
    }
    let f = read_file(strategy::PATH)?;
    let mut t = String::new();
    for (key, found) in f.starts.iter().filter(|x| x.1.rules_revision != RULES_REVISION) {
        let _ = writeln!(
            t,
            "{key}: searched on rules revision {}, this engine plays {RULES_REVISION}",
            found.rules_revision
        );
    }
    Ok(t)
}

/// `--content DIR`: content files of that folder replace the built-in ones for this
/// process (a variant for a read; never the game's).
fn content_variant(rest: &[String]) -> Result<(), Fail> {
    let Some(i) = rest.iter().position(|x| x == "--content") else { return Ok(()) };
    let Some(dir) = rest.get(i + 1) else { return usage("--content needs a folder") };
    let mut files = Vec::new();
    for name in hh_core::content::file_names() {
        let path = format!("{dir}/{name}");
        if std::path::Path::new(&path).exists() {
            files.push((name.to_string(), read(&path)?));
        }
    }
    if files.is_empty() {
        return usage(format!("--content {dir}: no content file there"));
    }
    hh_core::content::set_variant(files).map_err(Fail::Usage)
}

/// `hh-sim strategy search|read|show|stale|regenerate ...`.
pub fn run(rest: &[String]) -> Result<String, Fail> {
    content_variant(rest)?;
    match rest.split_first() {
        Some((c, rest)) if c == "search" => search(rest),
        Some((c, rest)) if c == "read" => read_cmd(rest),
        Some((c, rest)) if c == "show" => show(rest),
        Some((c, rest)) if c == "stale" => stale(rest),
        Some((c, rest)) if c == "regenerate" => regenerate(rest),
        _ => usage("strategy: search, read, show, stale or regenerate"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_guard_refuses_fewer_steps_or_a_later_day_and_stores_a_tie() {
        // Runs of 100 days; `done` the career's goals by the run's end.
        let o = |run, done, finished: Option<u64>| Outcome { run, days: 100, done, finished, ..Outcome::default() };
        // Seed 3 misses run 2's goal: behind on run 2 and run 3, its run 3 goal its second.
        let rows: Vec<Rows> = vec![
            vec![(1, o(1, 1, Some(5))), (2, o(1, 1, Some(6))), (3, o(1, 1, Some(7)))],
            vec![(1, o(2, 2, Some(9))), (2, o(2, 2, Some(8))), (3, o(2, 1, None))],
            vec![(1, o(3, 3, Some(30))), (2, o(3, 3, Some(20))), (3, o(3, 2, Some(50)))],
        ];
        let a = Arc::of(&rows, 3);
        assert_eq!((a.levels(), a.steps(&a.levels()), a.day(&a.levels())), (vec![1, 2, 3], vec![3, 2, 2], Some(225)));
        // A run that only pays (no goal on any seed) breaks no arc: the next run's goal counts.
        let paying: Vec<Rows> =
            vec![vec![(1, o(1, 1, Some(5)))], vec![(1, o(2, 1, None))], vec![(1, o(3, 2, Some(40)))]];
        let p = Arc::of(&paying, 1);
        assert_eq!((p.steps(&p.levels()), p.day(&p.levels())), (vec![1, 1, 1], Some(240)));
        // One seed, three runs: (goals done by each run's end, the run day of its last).
        let arc = |r: [(i64, Option<u64>); 3]| {
            Arc::of(&r.iter().enumerate().map(|(k, x)| vec![(1, o(k as u32 + 1, x.0, x.1))]).collect::<Vec<Rows>>(), 1)
        };
        let stored = arc([(1, Some(5)), (2, Some(9)), (3, Some(40))]);
        assert!(arc([(1, Some(5)), (2, Some(9)), (2, None)]).against(&stored).is_err(), "a level on fewer seeds");
        assert!(arc([(1, Some(5)), (2, Some(9)), (3, Some(41))]).against(&stored).is_err(), "as often, later");
        assert!(arc([(1, Some(5)), (2, Some(9)), (3, Some(40))]).against(&stored).is_ok(), "a tie stores");
        assert!(arc([(1, Some(5)), (3, Some(90)), (3, None)]).against(&stored).is_ok(), "sooner on a level, any day");
    }

    #[test]
    fn a_reseed_changes_every_stream_and_the_dims_come_from_content() {
        let config = hh_core::Config::from_json(include_str!("../../../../configs/baseline.json")).expect("baseline");
        let g = Session::new(&config, 7, None).expect("session").state;
        let mut h = g.clone();
        reseed(&mut h, 8);
        assert!(g.rng.iter().all(|(k, s)| serde_json::to_string(s).ok() != serde_json::to_string(&h.rng[k]).ok()));
        let (lines, timing) = dims();
        assert!(lines.len() == 6 && timing.len() == 6 && lines.iter().chain(&timing).all(|x| x.len() >= 2));
    }
}
