//! `hh-sim farm` (308): a read's careers for conductor's remote workers (`[remote]` in
//! conductor.toml; docs/farming.md). `hh-sim farm <timelines|handsfree|generalist> [its options]
//! --seed F --games C --out O` plays the careers of seeds F .. F + C, one independent career
//! a seed, and writes one JSON line a seed, in seed order: byte for byte what the wasm bundle
//! (`crates/hh-farm`) writes for the same range, so shards from any worker concatenate into
//! the read. `hh-sim farm --table FILE` prints the read as the plain command prints it,
//! less each career's wall time.
//!
//! Every file a career reads comes from the farm's tree (`files.rs`): `configs/` and
//! `experiments/results/*/farm/`, walked from disk natively and built into the bundle.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::files::{self, Tree};
use crate::{handsfree, readout, timelines, usage, Fail};

/// One seed's record: a farm output line.
#[derive(Debug, Default, Serialize)]
struct Record<'a> {
    seed: u64,
    cmd: &'a str,
    /// The seed's text as the plain command prints it, less the wall time.
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    /// handsfree: the score, the no-win score and the programs' length (the mean line's).
    #[serde(skip_serializing_if = "Option::is_none")]
    score: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cap: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    length: Option<String>,
    /// timelines --json: the career, its `wall_s` 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    career: Option<timelines::Career>,
    /// handsfree --json (345): the falls, as `timelines --json` writes them.
    #[serde(skip_serializing_if = "Option::is_none")]
    falls: Option<&'a [timelines::Fall]>,
    /// handsfree --json (345): the entries earned (`id t<T> r<R> d<D>`) and the bests.
    #[serde(skip_serializing_if = "Option::is_none")]
    achievements: Option<&'a [String]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    bests: Option<&'a [String]>,
    /// (513) Where the career stopped, when it fell short of the timelines asked for (a
    /// `career` holds its own).
    #[serde(skip_serializing_if = "Option::is_none")]
    stopped: Option<timelines::Stopped>,
    /// timelines (575): how much the career used of each tool its tier knows (a `career` holds its own).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tools: Vec<timelines::ToolUse>,
    /// generalist (519): the players, by name and spec, and each one's career on the seed.
    #[serde(skip_serializing_if = "Option::is_none")]
    players: Option<&'a [(String, String)]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    act1: Option<Vec<readout::Career>>,
}

/// A record as `--table` reads it (a `career` is left for the reader).
#[derive(Debug, Deserialize)]
struct Line {
    seed: u64,
    cmd: String,
    text: Option<String>,
    score: Option<u32>,
    cap: Option<u32>,
    length: Option<String>,
    stopped: Option<timelines::Stopped>,
    #[serde(default)]
    tools: Vec<timelines::ToolUse>,
    players: Option<Vec<(String, String)>>,
    act1: Option<Vec<readout::Career>>,
}

fn line(r: &Record) -> String {
    let mut s = serde_json::to_string(r).expect("a record serializes");
    s.push('\n');
    s
}

/// Seeds `first .. first + count` of the read `args` names (`timelines ...` or
/// `handsfree ...`, without seeds), one record line each, read from `tree`. `threads` only
/// spreads the careers (native); the text is the same on any count.
pub fn run_text(first: u64, count: u64, args: &[String], threads: usize, tree: Arc<Tree>) -> Result<String, Fail> {
    files::with_tree(Some(tree), || play(first, count, args, threads))
}

/// [`run_text`] on one thread from the arguments as a worker gets them, joined by spaces
/// (the wasm bundle's `run`): a leading `--threads T` is dropped.
pub fn run_joined(first: u64, count: u64, args: &str, tree: Arc<Tree>) -> Result<String, String> {
    let mut v: Vec<String> = args.split_whitespace().map(String::from).collect();
    if v.first().is_some_and(|a| a == "--threads") {
        v.drain(..v.len().min(2));
    }
    run_text(first, count, &v, 1, tree).map_err(Fail::into_message)
}

fn play(first: u64, count: u64, args: &[String], threads: usize) -> Result<String, Fail> {
    // 337: set (or cleared) per shard, so a worker's earlier job never carries over.
    let args = crate::take_battle_config(args)?;
    // 394: a content arm's shard. One content a process: a worker that has loaded another refuses.
    let args = crate::content_set::take(&args)?;
    let Some((cmd, rest)) = args.split_first() else {
        return usage("farm: name the read: timelines, handsfree or generalist, then its options");
    };
    let seeds: Vec<u64> = (first..first.saturating_add(count)).collect();
    if let Some(a) = rest.iter().find(|a| *a == "--seed" || *a == "--seeds") {
        return usage(format!("farm: {a}: the seeds are the farm's (--seed F --games C)"));
    }
    if rest.iter().any(|a| a == "--threads") {
        return usage("farm: --threads goes before the read's name (hh-sim farm --threads T READ ...)");
    }
    let mut out = String::new();
    match cmd.as_str() {
        "timelines" => {
            let Some(r) = timelines::parse(rest)? else { return usage("farm: help is not a read") };
            if r.frozen.save.is_some() && crate::files::current().is_some() {
                return usage("farm: --save writes a file no worker hands back: not a farmable read");
            }
            let played = crate::pool::par_map(seeds.len(), threads, |j| r.play(seeds[j]));
            for c in played {
                let mut c = c?;
                c.wall_s = 0.0;
                let mut rec = Record { seed: c.seed, cmd, ..Record::default() };
                if r.json {
                    rec.career = Some(c);
                } else {
                    rec.text = Some(timelines::text(&r, &c, false));
                    rec.stopped = c.stopped;
                    rec.tools = c.tools;
                }
                out.push_str(&line(&rec));
            }
        }
        "handsfree" => {
            let Some(r) = handsfree::parse(rest)? else { return usage("farm: help is not a read") };
            if r.opts.stop_losing.is_some() {
                return usage("farm: --stop-losing stops every seed on the others' scores: not a farmable read");
            }
            if r.opts.save.is_some() && crate::files::current().is_some() {
                return usage("farm: --save writes files no worker hands back: not a farmable read");
            }
            let (config, set, opts) = (&r.config, &r.set, &r.opts);
            let played = crate::pool::par_map(seeds.len(), threads, |j| handsfree::career(config, seeds[j], set, opts));
            let length = r.length();
            for c in played {
                let c = c.map_err(Fail::Check)?;
                let rec = Record {
                    seed: c.seed,
                    cmd,
                    text: Some(handsfree::report(&r.rules, &c, r.shown_set(), r.quiet, false)),
                    score: Some(r.score(&c)),
                    cap: Some(r.opts.want + 1),
                    length: Some(length.clone()),
                    falls: r.json.then_some(c.falls.as_slice()),
                    achievements: r.json.then_some(c.achievements.as_slice()),
                    bests: r.json.then_some(c.bests.as_slice()),
                    stopped: c.short.clone(),
                    ..Record::default()
                };
                out.push_str(&line(&rec));
            }
        }
        "generalist" => {
            let r = readout::parse(rest)?;
            if r.seeded {
                return usage("farm: --first-seed: the seeds are the farm's (--seed F --games C)");
            }
            let played = crate::pool::par_map(seeds.len(), threads, |j| r.play(seeds[j]));
            for (c, &seed) in played.into_iter().zip(&seeds) {
                let act1 = Some(c.map_err(Fail::Check)?);
                out.push_str(&line(&Record { seed, cmd, players: Some(&r.cases), act1, ..Record::default() }));
            }
        }
        s => return usage(format!("farm: {s}: the reads farmed are timelines, handsfree and generalist")),
    }
    Ok(out)
}

/// The read's records as the plain command prints them: each seed's text in order,
/// handsfree's mean-score line after more than one (`handsfree::mean_line`, the same code), and
/// (513) the careers that fell short of the timelines asked for, each with where it stopped, then
/// (575) the tools a tier knows and the whole read never used, or hardly.
pub fn table(text: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut lines = Vec::new();
    for (i, l) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        let r: Line = serde_json::from_str(l).map_err(|e| format!("line {}: {e}", i + 1))?;
        if lines.first().is_some_and(|f: &Line| f.cmd != r.cmd) {
            return Err(format!("line {}: a {} record among {} ones", i + 1, r.cmd, lines[0].cmd));
        }
        // One read's seeds in order, none twice or missing (a shard pasted twice reads wrong).
        if let Some(prev) = lines.last().map(|l: &Line| l.seed).filter(|&p| r.seed != p + 1) {
            return Err(format!("line {}: seed {} after seed {prev}: not one read's seeds in order", i + 1, r.seed));
        }
        if r.act1.is_some() {
            if lines.first().is_some_and(|f: &Line| f.players != r.players) {
                return Err(format!("line {}: other players than line 1's", i + 1));
            }
            lines.push(r);
            continue;
        }
        let Some(t) = &r.text else {
            return Err(format!("seed {}: no text (timelines --json): read each line's `career`", r.seed));
        };
        out.push_str(t);
        lines.push(r);
    }
    if let Some(players) = lines.first().and_then(|l| l.players.clone()) {
        let careers: Vec<_> = lines.iter_mut().filter_map(|l| l.act1.take()).collect();
        return Ok(readout::text(&players, &careers));
    }
    if lines.len() > 1 && lines[0].cmd == "handsfree" {
        let scores: Vec<u32> = lines.iter().map(|l| l.score.unwrap_or_default()).collect();
        let (cap, length) = (lines[0].cap.unwrap_or_default(), lines[0].length.clone().unwrap_or_default());
        out.push_str(&handsfree::mean_line(&scores, cap, &length));
    }
    let short: Vec<String> =
        lines.iter().filter_map(|l| l.stopped.as_ref().map(|x| format!("  seed {}: {}\n", l.seed, x.line()))).collect();
    if !short.is_empty() {
        out.push_str(&format!("{} of {} careers fell short:\n{}", short.len(), lines.len(), short.concat()));
    }
    out.push_str(&timelines::warnings(lines.iter().map(|l| l.tools.as_slice())));
    Ok(out)
}

/// What a worker must reproduce before it gets shards: the rules revision, the content hash,
/// the tree's hash, the hash of a short generalist career (`timelines`) and of a short
/// program one (the shipped set from its hand-over), both played from the tree.
pub fn fingerprint(tree: Arc<Tree>) -> Result<String, String> {
    let hash = tree.hash();
    let args: Vec<String> = ["timelines", "--timelines", "1", "--max-ticks", "2500"].map(String::from).to_vec();
    let text = run_text(1, 1, &args, 1, tree.clone()).map_err(Fail::into_message)?;
    let programs = files::with_tree(Some(tree), || -> Result<String, String> {
        let r = handsfree::parse(&[])
            .map_err(|e| format!("handsfree's defaults: {}", e.into_message()))?
            .expect("not help");
        let opts = handsfree::Opts { max_ticks: 6_000, ..r.opts.clone() };
        let c = handsfree::career(&r.config, 1, &r.set, &opts)?;
        Ok(handsfree::report(&r.rules, &c, r.shown_set(), false, false))
    })?;
    Ok(format!(
        "rules {} content {} files {hash} careers {} {}",
        hh_core::RULES_REVISION,
        hh_core::content::content_hash(),
        files::fnv(&text),
        files::fnv(&programs)
    ))
}

pub const USAGE: &str = "usage:
  hh-sim farm [--threads T] [--disk] timelines|handsfree|generalist [its options] --seed F --games C [--out O]
      the careers of seeds F .. F + C, one JSON line a seed in seed order (no seeds in the
      options; handsfree without --stop-losing); conductor's farm-seeds runs it in shards
  hh-sim farm --table FILE     the read as the plain command prints it, less wall times
  hh-sim farm --fingerprint    the native reference a remote worker must reproduce
Files come from configs/ and experiments/results/*/farm/ only (.json and .txt), as on every worker;
--disk (394, a local run only: `hh-sim ab`'s arms) reads any path from the disk instead.";

/// `hh-sim farm ...`.
#[cfg(not(target_arch = "wasm32"))]
pub fn cli(args: &[String]) -> Result<String, Fail> {
    let tree = || Tree::from_disk(std::path::Path::new(".")).map(Arc::new).map_err(Fail::Check);
    if args.iter().any(|a| a == "--fingerprint") {
        return fingerprint(tree()?).map(|f| f + "\n").map_err(Fail::Check);
    }
    let (mut first, mut count, mut out, mut threads, mut table_of) = (None, None, None, 1usize, None);
    let mut disk = false;
    // The farm's own `--seed`, `--games` and `--out` are each one's last (conductor appends them
    // after the read); an earlier one stays in the read, which refuses a seed as a worker's
    // `run` does, so a job fails alike on every worker.
    let last = |flag: &str| args.iter().rposition(|a| a == flag);
    let own = [last("--seed"), last("--games"), last("--out")];
    let mut rest = Vec::new();
    let mut it = args.iter().enumerate();
    while let Some((i, a)) = it.next() {
        let mut val =
            || it.next().map(|(_, v)| v.clone()).ok_or_else(|| Fail::Usage(format!("farm: {a} needs a value")));
        let num = |v: String| crate::number(&format!("farm: {a}"), &v);
        // Before the read's name only, so its own options pass through.
        if !rest.is_empty() && !own.contains(&Some(i)) {
            rest.push(a.clone());
            continue;
        }
        match a.as_str() {
            "--seed" => first = Some(num(val()?)?),
            "--games" => count = Some(num(val()?)?),
            "--out" => out = Some(val()?),
            "--threads" => threads = num(val()?)?.max(1) as usize,
            "--table" => table_of = Some(val()?),
            "--disk" => disk = true,
            "help" | "--help" => return Ok(USAGE.into()),
            _ => rest.push(a.clone()),
        }
    }
    let text = if let Some(f) = table_of {
        table(&crate::read(&f)?).map_err(|e| Fail::Check(format!("{f}: {e}")))?
    } else {
        let (Some(first), Some(count)) = (first, count) else {
            return usage(format!("farm: --seed F --games C (the seed range) and the read\n{USAGE}"));
        };
        if disk {
            // 394: files straight from the disk (`ab`'s local arms: fork states under out/).
            files::with_tree(None, || play(first, count, &rest, threads))?
        } else {
            run_text(first, count, &rest, threads, tree()?)?
        }
    };
    match out {
        Some(path) => {
            if let Some(dir) = std::path::Path::new(&path).parent().filter(|d| !d.as_os_str().is_empty()) {
                std::fs::create_dir_all(dir).map_err(|e| Fail::Check(format!("{}: {e}", dir.display())))?;
            }
            std::fs::write(&path, &text).map_err(|e| Fail::Check(format!("{path}: {e}")))?;
            Ok(String::new())
        }
        None => Ok(text),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> Arc<Tree> {
        Arc::new(Tree::from_disk(&std::path::PathBuf::from("../..")).unwrap())
    }

    fn args(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    /// 519: a farmed `generalist` read's table is what the plain command prints.
    #[test]
    fn a_generalist_reads_table_is_the_plain_text() {
        let t = tree();
        let out = run_text(3, 2, &args("generalist --tiers medium,casual --max-ticks 700"), 2, t.clone()).unwrap();
        let plain = files::with_tree(Some(t), || {
            readout::run(&args("--tiers medium,casual --max-ticks 700 --first-seed 3 --seeds 2")).unwrap()
        });
        assert_eq!(table(&out).unwrap(), plain);
    }

    /// A farmed timelines record is the plain command's text less its wall time, and the
    /// table is the records' texts in order.
    #[test]
    fn a_timelines_record_is_the_plain_text_less_the_clock() {
        let t = tree();
        let a = "timelines --timelines 1 --max-ticks 1500";
        let out = run_text(3, 2, &args(a), 2, t.clone()).unwrap();
        assert_eq!(out.lines().count(), 2);
        assert_eq!(out, run_text(3, 2, &args(a), 1, t.clone()).unwrap(), "the same on any thread count");
        // The plain command's careers, its config read from the same tree (tests run in the crate).
        let plain = files::with_tree(Some(t.clone()), || {
            let r = timelines::parse(&args("--timelines 1 --max-ticks 1500")).unwrap().unwrap();
            [3, 4].map(|seed| timelines::text(&r, &r.play(seed).unwrap(), false)).concat()
        });
        // The table is those texts, then the careers that fell short (513), each with where it stopped.
        let all = table(&out).unwrap();
        let short = all.strip_prefix(plain.as_str()).unwrap_or_else(|| panic!("{all}"));
        assert!(
            short.contains("2 of 2 careers fell short:") && short.matches("career day 1500").count() == 2,
            "{short}"
        );
        let json = run_text(3, 1, &args(&format!("{a} --json")), 1, t.clone()).unwrap();
        assert!(json.contains("\"career\":{") && json.contains("\"wall_s\":0.0"));
        assert!(table(&json).is_err(), "json records have no text");
    }

    /// 575: a timelines table ends with one line for a tool the whole read's careers never used,
    /// however many seeds, and none for one some seeds used enough.
    #[test]
    fn a_timelines_table_ends_with_the_unused_tools() {
        let rec = |seed: u64, ships: i64| {
            let u = |tool: &str, used: i64| timelines::ToolUse {
                tier: "medium".into(),
                tool: tool.into(),
                unit: "built".into(),
                used: hh_core::Fx::from_int(used),
                least: hh_core::Fx::from_int(3),
                timelines: 3,
            };
            let tools = vec![u("Arbitrage Engines", 0), u("ships", ships)];
            line(&Record { seed, cmd: "timelines", text: Some(format!("seed {seed}\n")), tools, ..Record::default() })
        };
        assert_eq!(
            table(&format!("{}{}", rec(1, 0), rec(2, 8))).unwrap(),
            "seed 1\nseed 2\nwarning: Arbitrage Engines never used by medium: 0 built in 6 timelines\n"
        );
    }

    /// Seeds, --stop-losing and unknown reads are refused; a file outside the tree is too.
    #[test]
    fn what_cannot_farm_is_refused() {
        let t = tree();
        for a in [
            "timelines --seed 4",
            "handsfree --seeds 1,2",
            "handsfree --stop-losing 3",
            "handsfree --threads 2",
            "timelines --save out/s.json",
            "handsfree --save out/s",
            "battle arrival",
            "",
        ] {
            assert!(matches!(run_text(1, 1, &args(a), 1, t.clone()), Err(Fail::Usage(_))), "{a}");
        }
        let e = run_text(1, 1, &args("timelines --config experiments/balance.json"), 1, t).unwrap_err();
        assert!(matches!(e, Fail::Input(s) if s.contains("not in the farm's file tree")));
        // A seed in the read fails natively too, as it does in a worker's `run` (conductor
        // appends the farm's own last).
        let e = cli(&args("timelines --seed 4 --timelines 1 --seed 1 --games 1")).unwrap_err();
        assert!(matches!(e, Fail::Usage(s) if s.contains("the seeds are the farm's")));
    }

    /// handsfree's table ends with the mean line `handsfree::run` prints, then the careers that
    /// fell short (513).
    #[test]
    fn a_handsfree_table_ends_with_the_mean_line() {
        let rec = |seed: u64, score: u32| {
            line(&Record {
                seed,
                cmd: "handsfree",
                text: Some(format!("seed {seed} report\n")),
                score: Some(score),
                cap: Some(9),
                length: Some("length 3 lines (a 3)".into()),
                career: None,
                // (345) A `--json` record's fields beside the text: `--table` reads past them.
                falls: Some(&[]),
                achievements: Some(&[]),
                bests: None,
                stopped: (score == 9).then(|| timelines::Stopped {
                    timeline: 1,
                    run: 3,
                    day: 4102,
                    quest: Some("qfeed_the_yards".into()),
                    ended: 0,
                    want: 8,
                }),
                ..Record::default()
            })
        };
        let text = format!("{}{}", rec(1, 2), rec(2, 9));
        for bad in [
            format!("{}{}", rec(1, 2), rec(1, 2)),
            format!("{}{}", rec(2, 2), rec(1, 2)),
            format!("{}{}", rec(1, 2), rec(3, 2)),
        ] {
            assert!(table(&bad).is_err(), "a seed twice, out of order or missing");
        }
        assert_eq!(
            table(&text).unwrap(),
            "seed 1 report\nseed 2 report\nmean score 5.50 over 2 seeds (a career with no win counts 9); length 3 lines (a 3)\n\
             1 of 2 careers fell short:\n  \
             seed 2: 0 of 8 timelines, stopped in timeline 1, run 3, career day 4102, at quest qfeed_the_yards\n"
        );
    }
}
