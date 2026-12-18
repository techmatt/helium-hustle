//! `hh-sim ab` (394): one question, two or more values, answered on paired seeds.
//!
//! `hh-sim ab content:buildings.fusion_plant.produces.energy 60,40 --from-timeline 3` plays
//! each seed's career once to the start of timeline 3 (the fork: a saved state a seed, kept
//! and reused by every later question with the same player, player code, config and content), then each
//! value's arm from that state for `--timelines` more, and reports each arm against the
//! first: the paired difference of each measure, its standard error and t. It plays the
//! seeds in batches and stops once the primary measure's answer is clear (|t| at `--z`, or
//! with `--resolve D` once `--z` standard errors are within D) or the seed budget is spent.
//!
//! An arm's batch is a farm read (`hh-sim farm ... timelines --json`): locally a child of
//! this binary, a process an arm (a content value is a process's, `content_set.rs`); with
//! `--farm` conductor's `farm-seeds --at <HEAD>`. This file only arranges those reads and
//! does the arithmetic on their records: no rule and no play of its own.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::process::Command;
use std::time::Instant;

use serde_json::Value;

use crate::{timelines, usage, Fail};

pub const USAGE: &str = "\
  hh-sim ab TARGET VALUE,VALUE[,VALUE...] [--first-seed S] [--batch B] [--min-seeds M] [--max-seeds M] [--from-timeline K] [--timelines N]
            [--metric won|waves|first_win|ratio|fleet|player_fleet|credits] [--z Z] [--resolve D]
            [--player P] [--ideology AXIS] [--knobs k=v,...] [--config F] [--max-ticks T]
            [--threads T | --farm [--shard-seeds N]] [--dir D] [--states D]
      an A/B read on paired seeds (394): each VALUE of TARGET is an arm, compared with the first.
      TARGET: content:FILE.ID.PATH (a content number: content:buildings.fusion_plant.produces.energy),
              set:MODULE.KEY (a config param, as --set), knob:NAME (a player knob, as --knobs), or
              knobs (each VALUE a knob list, + between knobs, - for none: knobs -,a=1,a=1+b=2).
      --from-timeline K (default 1, a new game): each seed's career is played once, at the shipped
              numbers, to timeline K's start and saved (--states D, default a folder under out/ab/states/
              named for the player, its code, config, content and revision, reused by later questions); every arm
              plays on from that state. Right when the number cannot matter before timeline K; for one
              that matters all along it reads the number's effect on a mid-career game instead.
      --timelines N: the timelines each arm plays (default 8 from a new game, 2 from a fork).
      Seeds --first-seed S (default 1) on, --batch B (default 12) at a time, at most --max-seeds M (default 48).
      After each batch: per arm against the first, each measure's paired difference, SE and t. From
      --min-seeds (default 24) on it stops when, on --metric (default won: the share of the arm's timelines
      won), every arm is decided: |t| >= --z (default 2.5: about 4% two-sided over the three looks from 24
      to 48 seeds), or with --resolve D, Z standard errors within D (no difference as large as D), or no
      seed's play differed at all.
      --player (default strong) --ideology (default nationalist) --knobs --config: the player and config of every arm.
      --threads T (default 6): the careers side by side, locally. --farm: each arm's batch through
      conductor's farm-seeds --at HEAD instead (run from Git Bash; a content arm --native-only; a fork's
      states must be committed under an experiments/results/<item>/farm/ folder: --states).
      --dir D: the run's records (default out/ab/<target>-<hash of the options>); a batch found there is not played
              again when its .key file (the fork, the arm's read, a farm's commit) matches, and is refused when not.
";

/// What an arm changes.
#[derive(Debug, Clone, PartialEq)]
enum Target {
    /// `content:FILE.ID.PATH`: `--content-set FILE.ID.PATH=VALUE`.
    Content(String),
    /// `set:MODULE.KEY`: `--set MODULE.KEY=VALUE`.
    Set(String),
    /// `knob:NAME`: `--knobs NAME=VALUE`.
    Knob(String),
    /// `knobs`: each value a whole knob list, `+` between knobs (`a=1+b=2`), `-` for none.
    Knobs,
}

impl Target {
    fn parse(s: &str) -> Result<Target, Fail> {
        match s.split_once(':') {
            Some(("content", t)) if t.split('.').count() >= 3 => Ok(Target::Content(t.into())),
            Some(("set", t)) if t.contains('.') => Ok(Target::Set(t.into())),
            Some(("knob", t)) if !t.is_empty() => Ok(Target::Knob(t.into())),
            None if s == "knobs" => Ok(Target::Knobs),
            _ => usage(format!("ab: TARGET is content:FILE.ID.PATH, set:MODULE.KEY, knob:NAME or knobs, not {s:?}")),
        }
    }

    fn name(&self) -> String {
        match self {
            Target::Content(t) => format!("content:{t}"),
            Target::Set(t) => format!("set:{t}"),
            Target::Knob(t) => format!("knob:{t}"),
            Target::Knobs => "knobs".to_string(),
        }
    }

    /// The building whose copies bought show how often the number came into play.
    fn building(&self) -> Option<&str> {
        match self {
            Target::Content(t) => t.strip_prefix("buildings.").and_then(|r| r.split('.').next()),
            _ => None,
        }
    }
}

struct Opts {
    target: Target,
    values: Vec<String>,
    player: String,
    ideology: String,
    knobs: Option<String>,
    config: Option<String>,
    max_ticks: Option<String>,
    from_timeline: u32,
    timelines: u32,
    first_seed: u64,
    batch: u64,
    min_seeds: u64,
    max_seeds: u64,
    metric: String,
    z: f64,
    resolve: Option<f64>,
    threads: usize,
    farm: bool,
    shard_seeds: Option<String>,
    dir: String,
    states: String,
    /// What a fork's saved state depends on (never an arm's own change).
    key: String,
}

/// The measures, in the table's order: name and what a higher value means.
const METRICS: [(&str, &str); 7] = [
    ("won", "share of the arm's timelines won"),
    ("waves", "mean arrival waves won a timeline (0 to 3)"),
    ("first_win", "the arm's first won timeline (none: one past its last)"),
    ("ratio", "mean wave-1 strength ratio (1.0 an even fight)"),
    ("fleet", "mean fleet strength at the arrival"),
    ("player_fleet", "mean player-made fleet strength"),
    ("credits", "mean credits earned a timeline"),
];

fn parse(args: &[String]) -> Result<Option<Opts>, Fail> {
    let (mut pos, mut given) = (Vec::new(), BTreeMap::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "help" | "--help" => return Ok(None),
            "--farm" => {
                given.insert(a.clone(), String::new());
            }
            s if s.starts_with("--") => {
                let v = it.next().cloned().ok_or_else(|| Fail::Usage(format!("ab: {s} needs a value")))?;
                given.insert(a.clone(), v);
            }
            _ => pos.push(a.clone()),
        }
    }
    let [target, values] = pos.as_slice() else {
        return usage(format!("ab: a TARGET and its VALUES\n{USAGE}"));
    };
    let target = Target::parse(target)?;
    let values = crate::list(values);
    if values.len() < 2 || (1..values.len()).any(|i| values[..i].contains(&values[i])) {
        return usage("ab: two or more different VALUES, the first the one the others are compared with");
    }
    let mut take = |k: &str| given.remove(k);
    let num = |k: &str, v: Option<String>, d: u64| match v {
        Some(v) => v.parse::<u64>().map_err(|_| Fail::Usage(format!("ab: {k}: not a number: {v}"))),
        None => Ok(d),
    };
    let real = |k: &str, v: Option<String>| match v {
        Some(v) => v
            .parse::<f64>()
            .ok()
            .filter(|x| x.is_finite() && *x > 0.0)
            .map(Some)
            .ok_or_else(|| Fail::Usage(format!("ab: {k}: a number above 0, not {v}"))),
        None => Ok(None),
    };
    let from_timeline = num("--from-timeline", take("--from-timeline"), 1)?.max(1) as u32;
    let timelines = num("--timelines", take("--timelines"), if from_timeline > 1 { 2 } else { 8 })?.max(1) as u32;
    let metric = take("--metric").unwrap_or_else(|| "won".into());
    if !METRICS.iter().any(|m| m.0 == metric) {
        let names: Vec<&str> = METRICS.iter().map(|m| m.0).collect();
        return usage(format!("ab: --metric is one of {}, not {metric}", names.join(", ")));
    }
    let mut o = Opts {
        target,
        values,
        player: take("--player").unwrap_or_else(|| "strong".into()),
        ideology: take("--ideology").unwrap_or_else(|| "nationalist".into()),
        knobs: take("--knobs"),
        config: take("--config"),
        max_ticks: take("--max-ticks"),
        from_timeline,
        timelines,
        first_seed: num("--first-seed", take("--first-seed"), 1)?,
        batch: num("--batch", take("--batch"), 12)?.max(2),
        min_seeds: num("--min-seeds", take("--min-seeds"), 24)?,
        max_seeds: num("--max-seeds", take("--max-seeds"), 48)?.max(2),
        metric,
        z: real("--z", take("--z"))?.unwrap_or(2.5),
        resolve: real("--resolve", take("--resolve"))?,
        threads: num("--threads", take("--threads"), crate::THREADS as u64)?.max(1) as usize,
        farm: take("--farm").is_some(),
        shard_seeds: take("--shard-seeds"),
        dir: String::new(),
        states: String::new(),
        key: String::new(),
    };
    let (dir, states) = (take("--dir"), take("--states"));
    if let Some(k) = given.keys().next() {
        return usage(format!("ab: unknown option {k}"));
    }
    // The fork's key: what a saved state depends on (never the arm's own change).
    let config = crate::load_config(o.config.as_deref().unwrap_or(crate::BASELINE))?;
    let key = format!(
        "rules {} content {} config {} code {} player {} ideology {} knobs {} timeline {}",
        hh_core::RULES_REVISION,
        hh_core::content::content_hash(),
        config.hash(),
        crate::checkpoints::player_code(),
        o.player,
        o.ideology,
        o.knobs.as_deref().unwrap_or("-"),
        o.from_timeline
    );
    o.states = states.unwrap_or_else(|| format!("out/ab/states/{}", crate::files::fnv(&key)));
    o.key = key.clone();
    let whole = format!(
        "{key} {} {:?} n {} from {} states {} ticks {:?} farm {}",
        o.target.name(),
        o.values,
        o.timelines,
        o.first_seed,
        o.states,
        o.max_ticks,
        o.farm
    );
    let slug: String = o.target.name().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    o.dir = dir.unwrap_or_else(|| format!("out/ab/{slug}-{}", crate::files::fnv(&whole)));
    if o.farm
        && o.from_timeline > 1
        && !crate::files::Tree::wanted(&crate::files::key(&format!("{}/g1.json", o.states)))
    {
        return usage(format!(
            "ab: --farm from a fork reads its states on every worker: --states a folder under experiments/results/<item>/farm/, committed (not {})",
            o.states
        ));
    }
    Ok(Some(o))
}

impl Opts {
    fn key_file(&self) -> String {
        format!("{}/key.txt", self.states)
    }

    fn state(&self, seed: &str) -> String {
        format!("{}/g{seed}.json", self.states)
    }

    /// The options every read of this question shares: the player and config.
    fn shared(&self, knob: Option<&str>) -> Vec<String> {
        let mut a: Vec<String> = ["--player", &self.player, "--ideology", &self.ideology].map(String::from).to_vec();
        for (flag, v) in [("--config", &self.config), ("--max-ticks", &self.max_ticks)] {
            if let Some(v) = v {
                a.extend([flag.to_string(), v.clone()]);
            }
        }
        let knobs: Vec<&str> = self.knobs.as_deref().into_iter().chain(knob).collect();
        if !knobs.is_empty() {
            a.extend(["--knobs".to_string(), knobs.join(",")]);
        }
        a
    }

    /// The farm read of one arm: `timelines ... --json` with the arm's change.
    fn arm(&self, value: &str) -> Vec<String> {
        let mut a = vec!["timelines".to_string(), "--timelines".into(), self.timelines.to_string(), "--json".into()];
        let knob = match &self.target {
            Target::Knob(k) => Some(format!("{k}={value}")),
            Target::Knobs if value != "-" => Some(value.replace('+', ",")),
            _ => None,
        };
        a.extend(self.shared(knob.as_deref()));
        match &self.target {
            Target::Content(t) => a.extend(["--content-set".to_string(), format!("{t}={value}")]),
            Target::Set(t) => a.extend(["--set".to_string(), format!("{t}={value}")]),
            Target::Knob(_) | Target::Knobs => {}
        }
        if self.from_timeline > 1 {
            a.extend(["--from".to_string(), self.state("{seed}")]);
        }
        a
    }

    /// Whether the arm must stay off the browser workers: a content other than the shipped.
    fn native_only(&self, value: &str) -> Result<bool, Fail> {
        match &self.target {
            Target::Content(t) => {
                Ok(!crate::content_set::variant(&[format!("{t}={value}")]).map_err(Fail::Usage)?.is_empty())
            }
            _ => Ok(false),
        }
    }
}

/// Saves the fork state of each seed that has none: the career to timeline K's start at the
/// shipped numbers, in this process. Returns how many it played.
fn make_states(o: &Opts, seeds: &[u64]) -> Result<usize, Fail> {
    if o.from_timeline <= 1 {
        return Ok(0);
    }
    let missing: Vec<u64> =
        seeds.iter().copied().filter(|s| !std::path::Path::new(&o.state(&s.to_string())).exists()).collect();
    let key = std::fs::read_to_string(o.key_file()).ok();
    let want = format!("{}\n", o.key);
    if key.as_ref().is_some_and(|k| *k != want) {
        return Err(Fail::Check(format!(
            "ab: the states in {} were made for another fork ({}): give another --states or delete them",
            o.states,
            key.unwrap_or_default().trim()
        )));
    }
    if missing.is_empty() {
        return Ok(0);
    }
    std::fs::create_dir_all(&o.states).map_err(|e| Fail::Check(format!("{}: {e}", o.states)))?;
    std::fs::write(o.key_file(), want).map_err(|e| Fail::Check(format!("{}: {e}", o.key_file())))?;
    let mut args = vec!["--timelines".to_string(), (o.from_timeline - 1).to_string()];
    args.extend(o.shared(None));
    args.extend(["--save".to_string(), o.state("{seed}")]);
    let read = timelines::parse(&args)?.expect("not help");
    // A career that stopped short of the fork (--max-ticks) saved a state all the same: it is
    // removed, so no later read finds it as a fork state.
    let mut short = None;
    for (j, r) in crate::pool::par_map(missing.len(), o.threads, |j| read.play(missing[j])).into_iter().enumerate() {
        let ended = r.as_ref().map_or(0, |c| c.falls.len() as u32);
        if ended < o.from_timeline - 1 {
            let _ = std::fs::remove_file(o.state(&missing[j].to_string()));
            short = short.or(Some(match r {
                Err(e) => e,
                Ok(c) => Fail::Check(format!(
                    "ab: seed {} ended {} of {} timelines before the fork (--max-ticks)",
                    c.seed,
                    ended,
                    o.from_timeline - 1
                )),
            }));
        }
    }
    match short {
        Some(e) => Err(e),
        None => Ok(missing.len()),
    }
}

/// Runs `cmd`, its output passed through; a failure names it.
fn run(mut cmd: Command, what: &str) -> Result<(), Fail> {
    let status = cmd.status().map_err(|e| Fail::Check(format!("ab: {what}: {e}")))?;
    if !status.success() {
        return Err(Fail::Check(format!("ab: {what} failed ({status})")));
    }
    Ok(())
}

/// One arm's batch, seeds `first .. first + count`, into `out` (found there whole: not played).
fn play_arm(o: &Opts, value: &str, first: u64, count: u64, out: &str, at: Option<&str>) -> Result<(), Fail> {
    let whole = |t: String| t.lines().filter(|l| !l.trim().is_empty()).count() as u64 == count;
    let read = o.arm(value);
    // What the batch's records depend on, kept beside them: the fork, the arm's read and the
    // commit a farm played (a local read plays this binary: the player's code is in the fork key).
    let (key_file, key) = (format!("{out}.key"), format!("{}\n{}\n{}\n", o.key, read.join(" "), at.unwrap_or("local")));
    if std::fs::read_to_string(out).is_ok_and(whole) {
        if std::fs::read_to_string(&key_file).is_ok_and(|k| k == key) {
            return Ok(());
        }
        return Err(Fail::Check(format!(
            "ab: {out} holds another question's records, or another commit's ({key_file} does not match): give another --dir or delete them"
        )));
    }
    let cmd = match at {
        Some(sha) => {
            // farm-seeds is a shell script on conductor's PATH: through sh.
            let mut c = Command::new("sh");
            c.args(["-c", "exec farm-seeds \"$@\"", "farm-seeds"]);
            if o.native_only(value)? {
                c.arg("--native-only");
            }
            if let Some(n) = &o.shard_seeds {
                c.args(["--shard-seeds", n]);
            }
            c.args(["--at", sha, &first.to_string(), &count.to_string(), out]).args(&read);
            c
        }
        None => {
            let exe = std::env::current_exe().map_err(|e| Fail::Check(format!("ab: this binary's path: {e}")))?;
            let mut c = Command::new(exe);
            c.args(["farm", "--disk", "--threads", &o.threads.to_string()]).args(&read);
            c.args(["--seed", &first.to_string(), "--games", &count.to_string(), "--out", out]);
            c
        }
    };
    run(cmd, &format!("arm {value}, seeds {first}-{}", first + count - 1))?;
    std::fs::write(&key_file, key).map_err(|e| Fail::Check(format!("{key_file}: {e}")))
}

/// A decimal string field as a number (state quantities serialize as decimal strings).
fn num(v: &Value) -> f64 {
    v.as_str().and_then(|s| s.parse().ok()).or_else(|| v.as_f64()).unwrap_or(0.0)
}

/// A career's measures ([`METRICS`]), and the copies of `building` it bought.
fn measures(career: &Value, want: u32, building: Option<&str>) -> (Vec<f64>, f64) {
    let none = Vec::new();
    let falls = career["falls"].as_array().unwrap_or(&none);
    let n = falls.len().max(1) as f64;
    let won: Vec<bool> = falls.iter().map(|f| f["end"]["outcome"] == "won").collect();
    let mean = |f: &dyn Fn(&Value) -> f64| falls.iter().map(f).sum::<f64>() / n;
    let ratios: Vec<f64> = falls.iter().filter_map(|f| f["battles"].get(0)).map(|b| num(&b["ratio"])).collect();
    let waves = |f: &Value| f["battles"].as_array().map_or(0, |b| b.iter().filter(|w| w["outcome"] == "won").count());
    let m = vec![
        won.iter().filter(|w| **w).count() as f64 / f64::from(want.max(1)),
        mean(&|f| waves(f) as f64),
        won.iter().position(|w| *w).map_or(f64::from(want) + 1.0, |i| i as f64 + 1.0),
        ratios.iter().sum::<f64>() / ratios.len().max(1) as f64,
        mean(&|f| num(&f["end"]["fleet_strength"])),
        mean(&|f| num(&f["fleet"]["player_made"])),
        mean(&|f| num(&f["end"]["credits_earned"])),
    ];
    let copies = building.map_or(0.0, |b| falls.iter().map(|f| f["spent"][b]["copies"].as_f64().unwrap_or(0.0)).sum());
    (m, copies)
}

/// One seed in one arm.
struct Row {
    measures: Vec<f64>,
    copies: f64,
    /// The career's record text less the player's spec, to tell whether two arms played the
    /// same game.
    career: String,
}

fn read_arm(o: &Opts, path: &str) -> Result<Vec<(u64, Row)>, Fail> {
    let text = std::fs::read_to_string(path).map_err(|e| Fail::Check(format!("{path}: {e}")))?;
    let mut rows = Vec::new();
    for l in text.lines().filter(|l| !l.trim().is_empty()) {
        let v: Value = serde_json::from_str(l).map_err(|e| Fail::Check(format!("{path}: {e}")))?;
        let seed = v["seed"].as_u64().ok_or_else(|| Fail::Check(format!("{path}: a record with no seed")))?;
        let career = &v["career"];
        if !career.is_object() {
            return Err(Fail::Check(format!("{path}: seed {seed} has no career (a timelines --json record)")));
        }
        let (measures, copies) = measures(career, o.timelines, o.target.building());
        // Without the player's spec: a knob arm's names its knobs, whatever was played.
        let mut played = career.clone();
        if let Some(m) = played.as_object_mut() {
            m.remove("agent");
        }
        rows.push((seed, Row { measures, copies, career: played.to_string() }));
    }
    Ok(rows)
}

/// The paired difference `xs - base`: mean, standard error and t (0 with no spread).
pub(crate) fn paired(base: &[f64], xs: &[f64]) -> (f64, f64, f64) {
    let n = base.len().min(xs.len());
    if n == 0 {
        return (0.0, 0.0, 0.0);
    }
    let d: Vec<f64> = (0..n).map(|i| xs[i] - base[i]).collect();
    let mean = d.iter().sum::<f64>() / n as f64;
    if n < 2 {
        return (mean, 0.0, 0.0);
    }
    let var = d.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (n - 1) as f64;
    let se = (var / n as f64).sqrt();
    (mean, se, if se > 0.0 { mean / se } else { 0.0 })
}

/// An arm's standing against the base on the primary measure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Verdict {
    /// |t| reached `z`: higher or lower than the base.
    Differs(bool),
    /// `z` standard errors within `resolve`: no difference that large.
    Same,
    /// No seed's play differed: the number never came into play.
    Inert,
    Open,
}

pub(crate) fn verdict(mean: f64, se: f64, differed: usize, z: f64, resolve: Option<f64>) -> Verdict {
    if differed == 0 {
        return Verdict::Inert;
    }
    if se > 0.0 && (mean / se).abs() >= z {
        return Verdict::Differs(mean > 0.0);
    }
    match resolve {
        Some(d) if mean.abs() + z * se <= d => Verdict::Same,
        _ => Verdict::Open,
    }
}

fn fmt(x: f64) -> String {
    let a = x.abs();
    if a >= 1000.0 {
        format!("{x:.0}")
    } else if a >= 10.0 {
        format!("{x:.1}")
    } else {
        format!("{x:.3}")
    }
}

/// The table after `n` seeds and each arm's verdict on the primary measure.
fn table(o: &Opts, arms: &[Vec<Row>]) -> (String, Vec<Verdict>) {
    let mut t = String::new();
    let mut verdicts = Vec::new();
    let col = |a: usize, k: usize| -> Vec<f64> { arms[a].iter().map(|r| r.measures[k]).collect() };
    let n = arms[0].len();
    for a in 1..arms.len() {
        let differed = (0..n).filter(|&i| arms[a][i].career != arms[0][i].career).count();
        let _ =
            writeln!(t, "{} against {} on {n} paired seeds (play differed on {differed}):", o.values[a], o.values[0]);
        let _ = writeln!(
            t,
            "  {:<13}{:>11}{:>11}{:>11}{:>10}{:>7}",
            "measure", o.values[0], o.values[a], "difference", "SE", "t"
        );
        for (k, (name, _)) in METRICS.iter().enumerate() {
            let (b, x) = (col(0, k), col(a, k));
            let (mean, se, tt) = paired(&b, &x);
            let avg = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
            let _ = writeln!(
                t,
                "  {:<13}{:>11}{:>11}{:>11}{:>10}{:>7.1}{}",
                name,
                fmt(avg(&b)),
                fmt(avg(&x)),
                format!("{}{}", if mean > 0.0 { "+" } else { "" }, fmt(mean)),
                fmt(se),
                tt,
                if *name == o.metric { "  <" } else { "" }
            );
            if *name == o.metric {
                verdicts.push(verdict(mean, se, differed, o.z, o.resolve));
            }
        }
        if let Some(b) = o.target.building() {
            let sum = |x: usize| arms[x].iter().map(|r| r.copies).sum::<f64>();
            let with = |x: usize| arms[x].iter().filter(|r| r.copies > 0.0).count();
            let _ = writeln!(
                t,
                "  {b} copies bought: {} on {} seeds at {}, {} on {} at {}",
                sum(0),
                with(0),
                o.values[0],
                sum(a),
                with(a),
                o.values[a]
            );
        }
        let says = match verdicts[a - 1] {
            Verdict::Differs(up) => {
                format!("{} is {} on {} (|t| >= {})", o.values[a], if up { "higher" } else { "lower" }, o.metric, o.z)
            }
            Verdict::Same => format!(
                "no difference on {} as large as {} ({} SE within it)",
                o.metric,
                o.resolve.unwrap_or_default(),
                o.z
            ),
            Verdict::Inert => "no seed's play differed: the number never came into play".to_string(),
            Verdict::Open => format!("not settled on {} (|t| under {})", o.metric, o.z),
        };
        let _ = writeln!(t, "  {says}");
    }
    (t, verdicts)
}

/// `hh-sim ab ...`.
pub fn cli(args: &[String]) -> Result<String, Fail> {
    let Some(o) = parse(args)? else { return Ok(USAGE.into()) };
    let start = Instant::now();
    std::fs::create_dir_all(&o.dir).map_err(|e| Fail::Check(format!("{}: {e}", o.dir)))?;
    // A farm reads one commit: HEAD as it stands now, for every batch.
    let at = if o.farm {
        let out = Command::new("git").args(["rev-parse", "HEAD"]).output();
        let sha =
            out.ok().filter(|x| x.status.success()).map(|x| String::from_utf8_lossy(&x.stdout).trim().to_string());
        Some(sha.ok_or_else(|| Fail::Check("ab: --farm: git rev-parse HEAD failed".into()))?)
    } else {
        None
    };
    if o.farm && o.from_timeline > 1 {
        // Every state before the first farm, so one commit holds them all.
        let all: Vec<u64> = (o.first_seed..o.first_seed + o.max_seeds).collect();
        let made = make_states(&o, &all)?;
        if made > 0 {
            return Err(Fail::Check(format!(
                "ab: saved {made} fork states in {}: commit them, then run this again (a farm reads a commit)",
                o.states
            )));
        }
    }
    let mut arms: Vec<Vec<Row>> = o.values.iter().map(|_| Vec::new()).collect();
    let (mut states_s, mut made_all, mut arms_s) = (0.0, 0, 0.0);
    let mut text = String::new();
    let mut done = 0u64;
    let mut stopped = "the seed budget is spent";
    while done < o.max_seeds {
        let (first, count) = (o.first_seed + done, o.batch.min(o.max_seeds - done));
        let seeds: Vec<u64> = (first..first + count).collect();
        let t0 = Instant::now();
        made_all += make_states(&o, &seeds)?;
        states_s += t0.elapsed().as_secs_f64();
        let t0 = Instant::now();
        for (a, value) in o.values.iter().enumerate() {
            let out = format!("{}/arm{a}_{first}.jsonl", o.dir);
            play_arm(&o, value, first, count, &out, at.as_deref())?;
            let rows = read_arm(&o, &out)?;
            if rows.iter().map(|r| r.0).ne(seeds.iter().copied()) {
                return Err(Fail::Check(format!("{out}: not seeds {first}-{} in order", first + count - 1)));
            }
            arms[a].extend(rows.into_iter().map(|r| r.1));
        }
        arms_s += t0.elapsed().as_secs_f64();
        done += count;
        let (t, verdicts) = table(&o, &arms);
        text = t;
        eprintln!("ab: {done} seeds, {:.0} s\n{text}", start.elapsed().as_secs_f64());
        // No stop on a first small batch: a t near the bar on a dozen seeds is often noise.
        if done >= o.min_seeds && verdicts.iter().all(|v| *v != Verdict::Open) {
            stopped = "every arm is decided";
            break;
        }
    }
    let mut head = String::new();
    let from = if o.from_timeline > 1 {
        let last = o.from_timeline + o.timelines - 1;
        let span =
            if o.timelines > 1 { format!("timelines {}-{last}", o.from_timeline) } else { format!("timeline {last}") };
        format!("{span} from each seed's own start of timeline {}", o.from_timeline)
    } else {
        format!("{} timelines from a new game", o.timelines)
    };
    let _ = writeln!(
        head,
        "ab {}: {} ({} the base); {} {}, {from}; seeds {}-{} ({done} of at most {}); rules revision {}",
        o.target.name(),
        o.values.join(" / "),
        o.values[0],
        o.player,
        o.ideology,
        o.first_seed,
        o.first_seed + done - 1,
        o.max_seeds,
        hh_core::RULES_REVISION
    );
    let _ = writeln!(
        text,
        "stopped: {stopped}. wall {:.0} s (fork states {states_s:.0} s for {made_all} played, the rest found; arms {arms_s:.0} s{}); records in {}",
        start.elapsed().as_secs_f64(),
        if o.farm { ", farmed" } else { "" },
        o.dir
    );
    let report = head + &text;
    let path = format!("{}/report.txt", o.dir);
    std::fs::write(&path, &report).map_err(|e| Fail::Check(format!("{path}: {e}")))?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    /// `parse` with the repo's files (a test runs in the crate's folder).
    fn parse(a: &[String]) -> Result<Option<Opts>, Fail> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let tree = std::sync::Arc::new(crate::files::Tree::from_disk(&root).unwrap());
        crate::files::with_tree(Some(tree), || super::parse(a))
    }

    #[test]
    fn the_paired_difference_and_its_verdicts() {
        let (mean, se, t) = paired(&[1.0, 2.0, 3.0, 4.0], &[2.0, 3.0, 5.0, 4.0]);
        assert!((mean - 1.0).abs() < 1e-12 && (se - (2.0f64 / 3.0 / 4.0).sqrt()).abs() < 1e-12);
        assert!((t - mean / se).abs() < 1e-12);
        assert_eq!(paired(&[1.0, 1.0], &[1.0, 1.0]), (0.0, 0.0, 0.0));
        assert_eq!(verdict(0.0, 0.0, 0, 2.5, None), Verdict::Inert);
        assert_eq!(verdict(0.3, 0.1, 5, 2.5, None), Verdict::Differs(true));
        assert_eq!(verdict(-0.3, 0.1, 5, 2.5, None), Verdict::Differs(false));
        assert_eq!(verdict(0.1, 0.1, 5, 2.5, None), Verdict::Open);
        assert_eq!(verdict(0.01, 0.01, 5, 2.5, Some(0.05)), Verdict::Same);
        assert_eq!(verdict(0.01, 0.02, 5, 2.5, Some(0.05)), Verdict::Open);
    }

    #[test]
    fn an_arm_is_a_farm_read_with_its_change() {
        let o = parse(&args("content:buildings.fusion_plant.produces.energy 60,40 --from-timeline 3 --states out/s"))
            .unwrap()
            .unwrap();
        assert_eq!(o.timelines, 2);
        let a = o.arm("40").join(" ");
        assert_eq!(
            a,
            "timelines --timelines 2 --json --player strong --ideology nationalist --content-set buildings.fusion_plant.produces.energy=40 --from out/s/g{seed}.json"
        );
        let o = parse(&args("knob:min_gap 1,3 --knobs appease=0")).unwrap().unwrap();
        assert_eq!(o.timelines, 8);
        assert!(o.arm("3").join(" ").ends_with("--knobs appease=0,min_gap=3"));
        let o = parse(&args("knobs -,min_gap=2+max_gap=20")).unwrap().unwrap();
        assert!(o.arm("-").join(" ").ends_with("--ideology nationalist"));
        assert!(o.arm("min_gap=2+max_gap=20").join(" ").ends_with("--knobs min_gap=2,max_gap=20"));
        let o = parse(&args("set:boredom.base_cap 100,120")).unwrap().unwrap();
        assert!(o.arm("120").join(" ").ends_with("--set boredom.base_cap=120"));
        for bad in
            ["content:buildings.x 1,2", "knob:a 1", "knob:a 1,1", "knob:a 1,2 --metric nope", "knob:a 1,2 --nope 3"]
        {
            assert!(matches!(parse(&args(bad)), Err(Fail::Usage(_))), "{bad}");
        }
        // A farm's fork states live where every worker reads them.
        assert!(matches!(parse(&args("knob:a 1,2 --farm --from-timeline 3")), Err(Fail::Usage(_))));
        assert!(parse(&args("knob:a 1,2 --farm --from-timeline 3 --states experiments/results/x/farm/s")).is_ok());
    }

    /// A found batch is this question's only by its key file, and two arms that played the
    /// same game read as the same play whatever their specs say.
    #[test]
    fn a_found_batch_is_checked_and_play_is_compared_without_the_spec() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../out/hh-sim-tests/ab");
        std::fs::create_dir_all(&root).unwrap();
        let o = parse(&args("knob:min_gap 1,3")).unwrap().unwrap();
        let file = |name: &str, agent: &str| {
            let p = root.join(name).to_string_lossy().into_owned();
            let record = format!("{{\"seed\": 1, \"career\": {{\"agent\": \"{agent}\", \"falls\": []}}}}\n");
            std::fs::write(&p, record).unwrap();
            p
        };
        let (a, b) = (file("a.jsonl", "g:min_gap=1"), file("b.jsonl", "g:min_gap=3"));
        assert_eq!(read_arm(&o, &a).unwrap()[0].1.career, read_arm(&o, &b).unwrap()[0].1.career);
        // With no key file, or another arm's, the batch is refused, not read as this arm's.
        let _ = std::fs::remove_file(format!("{a}.key"));
        assert!(matches!(play_arm(&o, "1", 1, 1, &a, None), Err(Fail::Check(_))));
        std::fs::write(format!("{a}.key"), format!("{}\n{}\nlocal\n", o.key, o.arm("1").join(" "))).unwrap();
        assert!(play_arm(&o, "1", 1, 1, &a, None).is_ok());
        assert!(matches!(play_arm(&o, "3", 1, 1, &a, None), Err(Fail::Check(_))));
    }

    #[test]
    fn a_career_s_measures() {
        let c: Value = serde_json::from_str(
            r#"{"falls": [
              {"end": {"outcome": "fell", "fleet_strength": "100.000000", "credits_earned": "10.000000"},
               "battles": [{"ratio": "0.500000"}], "fleet": {"player_made": "40.000000"},
               "spent": {"fusion_plant": {"copies": 2}}},
              {"end": {"outcome": "won", "fleet_strength": "300.000000", "credits_earned": "30.000000"},
               "battles": [{"ratio": "1.500000"}, {"ratio": "9.000000"}], "fleet": {"player_made": "60.000000"},
               "spent": {}}]}"#,
        )
        .unwrap();
        let (m, copies) = measures(&c, 2, Some("fusion_plant"));
        assert_eq!(m, vec![0.5, 0.0, 2.0, 1.0, 200.0, 50.0, 20.0]);
        assert_eq!(copies, 2.0);
    }
}
