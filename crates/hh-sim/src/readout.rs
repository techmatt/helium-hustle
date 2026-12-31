//! `hh-sim generalist` (221): the generalist's readouts. Each tier (skilled, medium,
//! casual: `agents::{skilled, medium, casual}`) plays a career from a new game on each
//! seed until Act 1 ends (the main quest moves past it), `--runs` runs end, or
//! `--max-ticks` pass. Per seed it prints the run and day each Act 1 main quest was done;
//! per tier, the seeds with the Telescope by run 5 (the bar, Matt, 2026-12-03) and the
//! medians. Readouts, not bars: nothing here fails on a slow player. Farmed (519; `farm.rs`), a
//! record is one seed's careers, a tier each, and `farm --table` prints the same text.

use std::fmt::Write as _;

use hh_core::content::{self, content};
use hh_core::modules::ideology;
use hh_core::Session;
use serde::{Deserialize, Serialize};

use crate::agents;
use crate::career::{drive, Watch};
use crate::short_days::ShortDays;
use crate::{load_config, usage, Fail, BASELINE, THREADS};

/// The run by which the Telescope is the bar (Matt, 2026-12-03).
pub const BAR_RUN: u32 = 5;

/// The main quests of Act 1, in chain order.
fn act1() -> Vec<&'static str> {
    let c = content();
    c.events.iter().filter(|e| e.is_chain() && c.act_of(&e.id) == Some(1)).map(|e| e.id.as_str()).collect()
}

/// One career's readout: each Act 1 quest's (run, run day, career tick) when done.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Career {
    pub seed: u64,
    pub done: Vec<Option<(u32, u64, u64)>>,
    pub runs: u32,
    pub ticks: u64,
    /// Each run's best rank on any axis.
    pub ranks: Vec<i64>,
    /// Each run's best score on any axis, whole points (229: progress toward a rank the
    /// rank alone hides).
    pub scores: Vec<i64>,
    /// (604) Days with a building short of its upkeep.
    #[serde(default)]
    pub short_days: ShortDays,
}

impl Career {
    /// The run the last Act 1 quest (the Telescope's) was done in.
    pub fn last_run(&self) -> Option<u32> {
        self.done.last().copied().flatten().map(|x| x.0)
    }
}

struct Seen {
    quests: Vec<&'static str>,
    done: Vec<Option<(u32, u64, u64)>>,
    runs: u32,
    ranks: Vec<i64>,
    scores: Vec<i64>,
    short: ShortDays,
}

impl Seen {
    fn see(&mut self, s: &Session) {
        let g = &s.state;
        let run = g.career.run_number as usize;
        if self.ranks.len() < run {
            self.ranks.resize(run, 0);
            self.scores.resize(run, 0);
        }
        let best = content::AXES.iter().map(|a| ideology::rank(&s.rules, g, a)).max().unwrap_or(0);
        let score = content::AXES.iter().map(|a| ideology::score(g, a).floor_int()).max().unwrap_or(0);
        if let (Some(r), Some(x)) =
            (self.ranks.get_mut(run.saturating_sub(1)), self.scores.get_mut(run.saturating_sub(1)))
        {
            *r = (*r).max(best);
            *x = (*x).max(score);
        }
        for (i, q) in self.quests.iter().enumerate() {
            if self.done[i].is_none() && g.career.completed_quests.contains(*q) {
                self.done[i] = Some((g.career.run_number, g.run.day, g.tick));
            }
        }
    }
}

impl Watch for Seen {
    fn tick(&mut self, s: &mut Session) -> Result<(), String> {
        s.advance(1);
        self.short.note(&s.state);
        self.see(s);
        Ok(())
    }
    fn done(&self, s: &Session) -> bool {
        self.done.last().is_some_and(|d| d.is_some())
            || s.state.career.run_number > self.runs
            || crate::career::past_act_1(&s.state)
    }
}

/// Plays `agent` from a new game on `seed` (see the module doc).
pub fn career(agent: &str, seed: u64, runs: u32, max_ticks: u64) -> Result<Career, String> {
    let config = load_config(BASELINE).map_err(|e| format!("{e:?}"))?;
    let mut s = Session::new(&config, seed, None)?;
    let mut a = agents::build(agents::named(agent).1, seed)?;
    let quests = act1();
    let done = vec![None; quests.len()];
    let mut w = Seen { done, quests, runs, ranks: Vec::new(), scores: Vec::new(), short: ShortDays::default() };
    w.see(&s);
    drive(&mut s, a.as_mut(), max_ticks, &mut w)?;
    Ok(Career {
        seed,
        done: w.done,
        runs: s.state.career.run_number,
        ticks: s.state.tick,
        ranks: w.ranks,
        scores: w.scores,
        short_days: w.short,
    })
}

/// [`crate::median`] of counts (the mean of the middle two of an even count).
fn median(v: Vec<u64>) -> Option<u64> {
    crate::median(v.into_iter().map(|x| x as i64).collect()).map(|x| x as u64)
}

/// A readout as asked for: the players, by name and spec, and the seeds.
pub struct Read {
    pub cases: Vec<(String, String)>,
    first: u64,
    seeds: u64,
    runs: u32,
    max_ticks: u64,
    threads: usize,
    /// Whether the seeds or the threads were given (the farm's own to set).
    pub seeded: bool,
}

impl Read {
    /// Each player's career on `seed`, in order.
    pub fn play(&self, seed: u64) -> Result<Vec<Career>, String> {
        self.cases.iter().map(|(_, spec)| career(spec, seed, self.runs, self.max_ticks)).collect()
    }
}

pub fn parse(args: &[String]) -> Result<Read, Fail> {
    let (mut seeds, mut first, mut runs, mut max_ticks, mut threads) = (8u64, 1u64, 8u32, 40_000u64, THREADS);
    let mut tiers = vec!["skilled".to_string(), "medium".to_string(), "casual".to_string()];
    let mut agent: Option<String> = None;
    let mut seeded = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{a} needs a value")));
        let num = |v: String| crate::number(a, &v);
        seeded |= matches!(a.as_str(), "--seeds" | "--first-seed" | "--threads");
        match a.as_str() {
            "--seeds" => seeds = num(val()?)?,
            "--first-seed" => first = num(val()?)?,
            "--runs" => runs = num(val()?)? as u32,
            "--max-ticks" => max_ticks = num(val()?)?,
            "--threads" => threads = num(val()?)? as usize,
            "--tiers" => tiers = val()?.split(',').map(str::to_string).collect(),
            "--agent" => agent = Some(val()?),
            f => return usage(format!("generalist: unknown argument {f:?}")),
        }
    }
    let cases: Vec<(String, String)> = match agent {
        Some(a) => vec![("agent".to_string(), a)],
        None => tiers
            .iter()
            .map(|x| {
                let k = Some(agents::SKILLED_AXIS);
                let Some(tier) = agents::tier(x) else {
                    return Err(Fail::Usage(format!("generalist: unknown tier {x:?} ({})", agents::tier_names())));
                };
                Ok((x.clone(), tier(k)))
            })
            .collect::<Result<_, _>>()?,
    };
    Ok(Read { cases, first, seeds, runs, max_ticks, threads, seeded })
}

pub fn run(args: &[String]) -> Result<String, Fail> {
    let r = parse(args)?;
    let seeds: Vec<u64> = (r.first..r.first + r.seeds).collect();
    let got = crate::pool::par_map(seeds.len(), r.threads, |i| r.play(seeds[i]));
    Ok(text(&r.cases, &got.into_iter().collect::<Result<Vec<_>, _>>().map_err(Fail::Check)?))
}

/// The readout of `seeds`' careers, one a case each: a table a case.
pub fn text(cases: &[(String, String)], seeds: &[Vec<Career>]) -> String {
    let quests = act1();
    let mut t = String::new();
    for (i, (name, spec)) in cases.iter().enumerate() {
        let _ = writeln!(t, "{name}: {spec}");
        let _ = writeln!(
            t,
            "  seed  {}",
            quests
                .iter()
                .map(|q| format!("{:>10}", q.trim_start_matches('q').chars().take(10).collect::<String>()))
                .collect::<Vec<_>>()
                .join("")
        );
        let cs: Vec<&Career> = seeds.iter().filter_map(|x| x.get(i)).collect();
        for c in &cs {
            let cells: String = c
                .done
                .iter()
                .map(|d| format!("{:>10}", d.map_or("-".to_string(), |(r, day, _)| format!("r{r}:{day}"))))
                .collect();
            let _ = writeln!(
                t,
                "  {:>4}  {cells}  (runs {}, career day {}, best rank by run {:?}, best score {:?})",
                c.seed, c.runs, c.ticks, c.ranks, c.scores
            );
        }
        let bar = cs.iter().filter(|c| c.last_run().is_some_and(|r| r <= BAR_RUN)).count();
        let med_run = median(cs.iter().filter_map(|c| c.last_run().map(u64::from)).collect());
        let med_tick = median(cs.iter().filter_map(|c| c.done.last().copied().flatten().map(|x| x.2)).collect());
        let per_quest: Vec<String> = (0..quests.len())
            .map(|i| {
                let runs: Vec<u64> = cs.iter().filter_map(|c| c.done[i].map(|x| u64::from(x.0))).collect();
                format!(
                    "{}:{}/{} r{}",
                    quests[i],
                    runs.len(),
                    cs.len(),
                    median(runs).map_or("-".to_string(), |r| r.to_string())
                )
            })
            .collect();
        let _ = writeln!(
            t,
            "  Telescope by run {BAR_RUN}: {bar}/{} seeds; median Telescope run {}, career day {}",
            cs.len(),
            med_run.map_or("-".into(), |x| x.to_string()),
            med_tick.map_or("-".into(), |x| x.to_string())
        );
        let _ = writeln!(t, "  quests done (seeds, median run): {}", per_quest.join(", "));
    }
    t
}
