//! The skilled axis players' arc plans (183): `hh-sim search --arc`. Act 1's three-run arc
//! (run 1 retires, run 2 reaches rank 5 and retires, run 3 builds the Telescope) as a
//! short vector of integers ([`LEN`]), compiled onto the tier's run-1 phases
//! ([`compile`]): for runs 2 and 3 each, target counts of [`BUILDINGS`] and Research
//! Labs (a `skip` phase: a target that makes no progress is dropped, never stalled on;
//! run 3's is also a `chain` phase, its Fabricator target's inputs first, its research
//! first, a stalled entry deferred once before it is dropped: [`circuits_chain`], 186);
//! research toggles over [`RESEARCH`]; run 1's retire trigger; and the capstone's share
//! of each of [`SHARES`]'s surplus.
//!
//! **Method: steepest ±1 coordinate ascent.** Each step plays the current vector and every
//! ±1 neighbor on every search seed, as one batch of cases (`case = plan × seeds + seed`),
//! so a step ships whole to remote workers (`hh-sim farm`, `crate::farm`) or plays on
//! the local threads. The best neighbor replaces the current one while it scores higher.
//!
//! **Score** (lexicographic): run-1 projects summed over seeds; cases playing the arc
//! (run 1 retires under 80% of rank 5's score and run 2 reaches rank 5); then what run 3
//! funded of the Telescope, played with `--bank` (it never completes, as at 100,000 a
//! cost), each resource in thousandths of its rules-59 cost ([`NORM`]): `4 × min + sum`
//! a seed, so funding all four outranks pouring one in (a plain sum rewards credits alone).

use std::fmt::Write as _;

use hh_core::{Config, Fx};

use crate::agents::author::Author;
use crate::agents::plan::{Phase, Plan, PlanFile};
use crate::agents::Knobs;

/// Buildings an arc plan sets a count of per run, in build order within a level.
pub const BUILDINGS: [&str; 7] = ["excavator", "ice_extractor", "electrolysis", "smelter", "refinery", "fabricator", "launch_pad"];
/// Research an arc plan toggles (runs 2 and 3, bought in this order when on).
pub const RESEARCH: [&str; 5] = ["regolith_processing", "propellant_synthesis", "shipping_efficiency", "liquid_cooling", "electrochemistry"];
/// The capstone's costs an arc plan sets a share of (tenths, 0-10).
pub const SHARES: [&str; 4] = ["credits", "titanium", "circuits", "science"];
/// The Telescope's rules-59 costs, the score's fixed scale (search strategy, 183's prompt).
pub const NORM: [i64; 4] = [2900, 570, 1250, 800];

/// Per run: [`BUILDINGS`]' counts, then the lab count.
const PER_RUN: usize = BUILDINGS.len() + 1;
const R2: usize = 0;
const R3: usize = PER_RUN;
const RES: usize = 2 * PER_RUN;
const RETIRE: usize = RES + RESEARCH.len();
const SHARE: usize = RETIRE + 1;
/// The vector's length: 26.
pub const LEN: usize = SHARE + SHARES.len();
/// Run 1's retire trigger: 0 holds run 1 open (boredom ends it), `k` retires after `k ×
/// STALE_STEP` days buying nothing.
const STALE_STEP: i64 = 50;

/// The hand-written start (183): a He-3 export chain (ice, electrolysis, refineries, pads)
/// beside titanium and circuits, half of every surplus to the Telescope.
pub const START: [i64; LEN] = [
    4, 2, 1, 2, 2, 2, 2, 1, // run 2
    6, 3, 2, 3, 3, 4, 3, 2, // run 3
    1, 1, 1, 0, 0, // research
    0, // run 1's retire trigger
    5, 5, 5, 5, // shares
];

/// Each coordinate's range.
fn bounds(i: usize) -> (i64, i64) {
    match i {
        _ if i < RES => (0, 12),
        _ if i < RETIRE => (0, 1),
        RETIRE => (0, 10),
        _ => (0, 10),
    }
}

/// `x` and its ±1 neighbors in range, `x` first, then coordinate by coordinate (−1, +1).
pub fn neighborhood(x: &[i64]) -> Vec<Vec<i64>> {
    let mut out = vec![x.to_vec()];
    for i in 0..x.len() {
        let (lo, hi) = bounds(i);
        for d in [-1, 1] {
            let v = x[i] + d;
            if (lo..=hi).contains(&v) {
                let mut y = x.to_vec();
                y[i] = v;
                out.push(y);
            }
        }
    }
    out
}

/// Index of a building in [`BUILDINGS`].
fn at(id: &str) -> usize {
    BUILDINGS.iter().position(|b| *b == id).expect("an arc building")
}

/// The research an Ice Extractor needs: a circuits chain's ice (186).
const ICE_RESEARCH: &str = "propellant_synthesis";

/// One run's phase from its slice of the vector. `circuits` (run 3, 186): the Fabricator
/// target's chain comes first, inputs included (see [`circuits_chain`]).
fn run_phase(from: &str, x: &[i64], counts: usize, circuits: bool) -> Phase {
    let n = |i: usize| x[counts + i].max(0) as u32;
    let top = (0..BUILDINGS.len()).map(n).max().unwrap_or(0);
    let mut build = if circuits { circuits_chain(&|id| n(at(id))) } else { Vec::new() };
    let have = |build: &[(String, u32)], id: &str| build.iter().filter(|(b, _)| b == id).map(|x| x.1).max().unwrap_or(0);
    // Level by level, so every chain grows together (one of each, then two of each).
    for k in 1..=top {
        for (i, b) in BUILDINGS.iter().enumerate() {
            if n(i) >= k && have(&build, b) < k {
                build.push((b.to_string(), k));
            }
        }
    }
    let mut research: Vec<String> = RESEARCH.iter().enumerate().filter(|(i, _)| x[RES + i] > 0).map(|(_, r)| r.to_string()).collect();
    // The chain's ice needs its research, whatever the toggle (inputs included).
    if circuits && n(at("fabricator")) > 0 && !research.iter().any(|r| r == ICE_RESEARCH) {
        research.insert(0, ICE_RESEARCH.to_string());
    }
    let share = SHARES.iter().enumerate().map(|(i, r)| (r.to_string(), (x[SHARE + i].clamp(0, 10) * 10) as u32)).collect();
    Phase { from: from.into(), labs: n(BUILDINGS.len()), build, research, skip: true, chain: circuits, share, ..Phase::default() }
}

/// Run 3's circuits chain (186): Fabricator by Fabricator up to its target, each level's
/// inputs before it. A Fabricator eats a regolith a day and costs titanium and ice, so
/// level `k` first has an Ice Extractor, a Smelter per two Fabricators (at most the
/// Smelter target, at least one) and enough Excavators for the chain's regolith upkeep
/// (2 a day each against 2 a Smelter and 1 a Fabricator), above their own targets if
/// need be; the rest of each target comes after, level by level. Every chain building
/// eats energy, so fewer inputs leave more for Fabricators. The level-by-level order of 183 put every building's level `k` before any
/// Fabricator's `k + 1`: a Refinery's 5 regolith a day starved the Smelters and the run
/// built one Fabricator (183 saw targets of 4 and 8 play the same).
fn circuits_chain(n: &dyn Fn(&str) -> u32) -> Vec<(String, u32)> {
    let mut build: Vec<(String, u32)> = Vec::new();
    let mut push = |id: &str, k: u32| {
        let had = build.iter().filter(|(b, _)| b == id).map(|x| x.1).max().unwrap_or(0);
        for j in had + 1..=k {
            build.push((id.to_string(), j));
        }
    };
    for k in 1..=n("fabricator") {
        let s = k.div_ceil(2).min(n("smelter").max(1));
        let i = 1;
        let e = k.min(n("excavator")).max((2 * s + k).div_ceil(2));
        push("excavator", e);
        push("smelter", s);
        push("ice_extractor", i);
        push("fabricator", k);
    }
    build
}

/// The plan an arc vector plays: `base`'s run-1 phases (its `run:` phases dropped), run 1's
/// last phase given the retire trigger, a `run:2` phase before the rank-5 retirement and a
/// `run:3` phase after it.
pub fn compile(base: &Plan, x: &[i64]) -> Result<Plan, String> {
    if x.len() != LEN {
        return Err(format!("arc plan: {} integers, want {LEN}", x.len()));
    }
    let mut phases: Vec<Phase> = base.phases.iter().filter(|p| !p.from.starts_with("run:")).cloned().collect();
    let voice = phases.iter().position(|p| p.from == "quest:qa_voice" && p.retire).ok_or("arc plan: the base has no `quest:qa_voice` phase that retires")?;
    if voice == 0 {
        return Err("arc plan: no run-1 phase before rank 5".into());
    }
    let last = &mut phases[voice - 1];
    if x[RETIRE] > 0 {
        last.hold = false;
        last.stale_days = Some((x[RETIRE] * STALE_STEP) as u64);
    } else {
        last.hold = true;
        last.stale_days = None;
    }
    // Run 2 is the rank-5 race: its phase starts where run 1's last phase did (`run:2+`
    // that landmark, so run 2's opening plays run 1's phases) and keeps that phase's own
    // choices (its research, Fund's among them, labs, funding), the arc's targets added. A
    // bare `run:2` phase (no labs, no research, no opening) missed rank 5 in run 2 on
    // every axis on seed 100.
    let mut two = run_phase("run:2", x, R2, false);
    let race = &phases[voice - 1];
    let mut research = race.research.clone();
    research.extend(two.research.iter().filter(|r| !race.research.contains(r)).cloned());
    two = Phase { research, labs: two.labs.max(race.labs), build: two.build, skip: true, share: two.share, ..race.clone() };
    two.from = format!("run:2+{}", race.from);
    two.hold = false;
    two.stale_days = None;
    phases.insert(voice, two);
    phases.push(run_phase("run:3", x, R3, true));
    Ok(Plan { note: base.note.clone(), axis: base.axis.clone(), arc: x.to_vec(), phases })
}

/// One batch of cases: a tier, the vector whose neighborhood it plays, the seeds.
#[derive(Debug, Clone, PartialEq)]
pub struct Batch {
    pub axis: &'static str,
    pub plan: Vec<i64>,
    pub seeds: Vec<u64>,
    /// Play the neighborhood (else the vector alone).
    pub around: bool,
    /// The Telescope never completes (`axes --bank`): the search's 100,000-a-cost case.
    pub bank: bool,
    pub max_ticks: u64,
}

/// The ticks an arc case may play (three runs; search strategy).
pub const MAX_TICKS: u64 = 12_000;

impl Batch {
    /// `--axis A --plan 1,2,... --seeds 1,2 [--around] [--bank] [--max-ticks N]`.
    pub fn parse(args: &[String]) -> Result<Batch, String> {
        let (mut axis, mut plan, mut seeds, mut around, mut bank, mut max_ticks) = (None, None, Vec::new(), false, false, MAX_TICKS);
        let mut it = args.iter().flat_map(|a| a.split_whitespace().map(String::from).collect::<Vec<_>>());
        while let Some(a) = it.next() {
            let mut val = || it.next().ok_or_else(|| format!("{a} needs a value"));
            match a.as_str() {
                "--axis" => {
                    let v = val()?;
                    axis = Some(hh_core::content::AXES.iter().copied().find(|x| *x == v).ok_or_else(|| format!("unknown axis {v:?}"))?);
                }
                "--plan" => plan = Some(ints(&val()?)?),
                "--seeds" => seeds = ints(&val()?)?.into_iter().map(|s| s.max(0) as u64).collect(),
                "--around" => around = true,
                "--bank" => bank = true,
                "--max-ticks" => max_ticks = val()?.parse().map_err(|_| "--max-ticks: not a number".to_string())?,
                other => return Err(format!("farm: unknown argument {other:?}")),
            }
        }
        let plan = plan.ok_or("farm: --plan is required")?;
        if plan.len() != LEN {
            return Err(format!("farm: --plan has {} integers, want {LEN}", plan.len()));
        }
        if seeds.is_empty() {
            return Err("farm: --seeds is required".into());
        }
        Ok(Batch { axis: axis.ok_or("farm: --axis is required")?, plan, seeds, around, bank, max_ticks })
    }

    /// The arguments [`Batch::parse`] reads back (no spaces inside one: the wasm side gets
    /// them joined by spaces).
    pub fn args(&self) -> Vec<String> {
        let join = |v: &[i64]| v.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
        let mut a = vec!["--axis".into(), self.axis.into(), "--plan".into(), join(&self.plan), "--seeds".into(), join(&self.seeds.iter().map(|&s| s as i64).collect::<Vec<_>>())];
        if self.around {
            a.push("--around".into());
        }
        if self.bank {
            a.push("--bank".into());
        }
        a.extend(["--max-ticks".into(), self.max_ticks.to_string()]);
        a
    }

    /// The vectors played, in case order.
    pub fn plans(&self) -> Vec<Vec<i64>> {
        if self.around {
            neighborhood(&self.plan)
        } else {
            vec![self.plan.clone()]
        }
    }

    pub fn cases(&self) -> usize {
        self.plans().len() * self.seeds.len()
    }

    /// Case `i`'s line ([`Outcome::line`]).
    pub fn line(&self, config: &Config, base: &Plan, i: usize) -> Result<String, String> {
        let plans = self.plans();
        let (p, s) = (i / self.seeds.len(), i % self.seeds.len());
        let x = plans.get(p).ok_or_else(|| format!("case {i} past the batch's {}", self.cases()))?;
        let plan = compile(base, x)?;
        let o = case(config, self.seeds[s], &plan, self.axis, self.bank, self.max_ticks)?;
        Ok(o.line(i, self.seeds[s]))
    }
}

fn ints(s: &str) -> Result<Vec<i64>, String> {
    s.split(',').filter(|x| !x.is_empty()).map(|x| x.parse::<i64>().map_err(|_| format!("{x:?} is not an integer"))).collect()
}

/// The tier's base plan (its run-1 phases) from the plan file.
pub fn base_plan(axis: &str) -> Result<Plan, String> {
    let mut p = PlanFile::named(&crate::axes::plan_name(axis, "skilled"))?;
    p.axis = Some(axis.to_string());
    Ok(p)
}

/// What one arc case did.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Outcome {
    /// Run-1 projects of the ruling done in run 1.
    pub ruling: i64,
    /// Run 1 retired (not cut) under 80% of rank 5's score, and run 2 reached rank 5.
    pub arc: bool,
    /// Paid toward the Telescope over the career, by [`SHARES`] (banked: uncapped).
    pub funded: [i64; 4],
    /// The Telescope's completion (real costs): run and career tick.
    pub done: Option<(u32, u64)>,
    /// Run 3's days, credits earned and launch pay.
    pub run3: (u64, i64, i64),
    /// Run 3's most Fabricators owned at once, and the circuits it made (186: the build order's check).
    pub fab: (i64, i64),
}

impl Outcome {
    /// `case <i> seed <s> ruling <n> arc <0|1> funded <c,t,ci,s> done <run:tick|-> run3 <days,earned,launches> fab <n,circuits>`.
    pub fn line(&self, i: usize, seed: u64) -> String {
        let f: Vec<String> = self.funded.iter().map(i64::to_string).collect();
        let done = self.done.map_or("-".to_string(), |(r, t)| format!("{r}:{t}"));
        format!("case {i} seed {seed} ruling {} arc {} funded {} done {done} run3 {},{},{} fab {},{}\n", self.ruling, u8::from(self.arc), f.join(","), self.run3.0, self.run3.1, self.run3.2, self.fab.0, self.fab.1)
    }

    /// Reads a [`Outcome::line`]: its case index and outcome.
    pub fn parse(line: &str) -> Result<(usize, Outcome), String> {
        let w: Vec<&str> = line.split_whitespace().collect();
        let bad = || format!("farm line {line:?}");
        if w.len() != 16 || w[0] != "case" || w[14] != "fab" {
            return Err(bad());
        }
        let num = |s: &str| s.parse::<i64>().map_err(|_| bad());
        let f = ints(w[9]).map_err(|_| bad())?;
        let r3 = ints(w[13]).map_err(|_| bad())?;
        let fab = ints(w[15]).map_err(|_| bad())?;
        if f.len() != 4 || r3.len() != 3 || fab.len() != 2 {
            return Err(bad());
        }
        let done = match w[11].split_once(':') {
            Some((r, t)) => Some((num(r)? as u32, num(t)? as u64)),
            None => None,
        };
        let o = Outcome { ruling: num(w[5])?, arc: w[7] == "1", funded: [f[0], f[1], f[2], f[3]], done, run3: (r3[0] as u64, r3[1], r3[2]), fab: (fab[0], fab[1]) };
        Ok((num(w[1])? as usize, o))
    }

    /// The funded score: `4 × min + sum` of each resource's thousandths of [`NORM`].
    pub fn funded_score(&self) -> i64 {
        let g: Vec<i64> = self.funded.iter().zip(NORM).map(|(f, n)| f * 1000 / n).collect();
        4 * g.iter().copied().min().unwrap_or(0) + g.iter().sum::<i64>()
    }
}

/// Plays one arc case on the plan-runner (the author with `plan`), to run 3's end.
pub fn case(config: &Config, seed: u64, plan: &Plan, axis: &'static str, bank: bool, max_ticks: u64) -> Result<Outcome, String> {
    let mut agent = Author::new(&Knobs::default()).with_plan(plan.clone());
    let read = crate::axes::Read { max_runs: 2, max_ticks, fresh: true, window: Some(u64::MAX), follow: true, last_run: Some(super::ARC_RUNS), bank, reference: false };
    let c = crate::axes::play_agent(config, axis, "skilled", seed, &mut agent, read)?;
    let first = c.runs.first();
    let bar = hh_core::modules::ideology::score_for_rank(&hh_core::Rules::new(config)?, 5);
    let run1_ok = first.is_some_and(|r| !r.cut && r.best.mul_int(100) < bar.mul_int(80));
    let mut o = Outcome {
        ruling: first.map_or(0, |r| super::RULING.iter().filter(|p| r.done.iter().any(|d| d.0 == **p)).count() as i64),
        arc: run1_ok && c.reached.as_ref().is_some_and(|x| x.0 == 2),
        done: c.capstone_at.map(|x| (x.0, x.2)),
        ..Outcome::default()
    };
    for (i, r) in SHARES.iter().enumerate() {
        o.funded[i] = c.capstone_paid.get(*r).copied().unwrap_or(Fx::ZERO).floor_int();
    }
    if let (Some((_, days)), Some((earned, trade))) = (&c.last_made, c.last_credits) {
        o.run3 = (*days, earned.floor_int(), trade.floor_int());
    }
    if let Some((made, _)) = &c.last_made {
        o.fab = (i64::from(c.last_peak.get("fabricator").copied().unwrap_or(0)), made.get("circuits").copied().unwrap_or(Fx::ZERO).floor_int());
    }
    Ok(o)
}

/// A plan's score over its seeds (bigger is better).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct ArcScore {
    pub ruling: i64,
    pub arc: i64,
    /// Real costs: cases completing the Telescope by run 3, then sooner (negated ticks).
    pub done: i64,
    pub sooner: i64,
    pub funded: i64,
}

impl std::fmt::Display for ArcScore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ruling {}, arc {}, telescope {}, ticks {}, funded {}", self.ruling, self.arc, self.done, -self.sooner, self.funded)
    }
}

pub fn score(os: &[Outcome]) -> ArcScore {
    let done: Vec<&Outcome> = os.iter().filter(|o| o.done.is_some_and(|d| d.0 <= super::ARC_RUNS)).collect();
    ArcScore {
        ruling: os.iter().map(|o| o.ruling).sum(),
        arc: os.iter().map(|o| i64::from(o.arc)).sum(),
        done: done.len() as i64,
        sooner: -done.iter().map(|o| o.done.map_or(0, |d| d.1) as i64).sum::<i64>(),
        funded: os.iter().map(Outcome::funded_score).sum(),
    }
}

/// Plays a batch: locally on `threads`, or (`farm`) through conductor's `farm-seeds`, the
/// merged output written under `dir`. Outcomes in case order.
pub fn play(config: &Config, base: &Plan, b: &Batch, threads: usize, farm: Option<&str>) -> Result<Vec<Outcome>, String> {
    let text = match farm {
        Some(dir) => {
            std::fs::create_dir_all(dir).map_err(|e| format!("{dir}: {e}"))?;
            let out = format!("{dir}/batch_{}_{}.txt", b.axis, crate::farm::fnv(&b.args().join(" ")));
            let cmd = format!("farm-seeds 0 {} {out} {}", b.cases(), b.args().join(" "));
            let st = std::process::Command::new("sh").args(["-c", &cmd]).status().map_err(|e| format!("farm-seeds: {e}"))?;
            if !st.success() {
                return Err(format!("farm-seeds failed ({st}): {cmd}"));
            }
            std::fs::read_to_string(&out).map_err(|e| format!("{out}: {e}"))?
        }
        None => crate::pool::par_map(b.cases(), threads, |i| b.line(config, base, i)).into_iter().collect::<Result<Vec<_>, _>>()?.concat(),
    };
    let mut got: Vec<(usize, Outcome)> = text.lines().filter(|l| !l.trim().is_empty()).map(Outcome::parse).collect::<Result<_, _>>()?;
    got.sort_by_key(|x| x.0);
    if got.len() != b.cases() || got.iter().enumerate().any(|(i, x)| x.0 != i) {
        return Err(format!("batch: {} lines for {} cases", got.len(), b.cases()));
    }
    Ok(got.into_iter().map(|x| x.1).collect())
}

/// `hh-sim search --arc --tier axis_<axis>_skilled [--seeds N] [--first-seed S] [--steps N]
/// [--threads T] [--start 1,2,...] [--farm DIR] [--write [--force]]`.
pub fn run(args: &[String]) -> Result<String, crate::Fail> {
    use crate::Fail;
    let (mut tier, mut n, mut first, mut steps, mut threads) = (String::new(), 8u64, 100u64, 20usize, crate::THREADS);
    let (mut start, mut farm, mut write, mut fresh_first, mut force) = (None, None, false, None, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{a} needs a value")));
        let num = |s: String| s.parse::<u64>().map_err(|_| Fail::Usage(format!("{a}: {s} is not a number")));
        match a.as_str() {
            "--arc" => {}
            "--tier" => tier = val()?,
            "--seeds" => n = num(val()?)?,
            "--first-seed" => first = num(val()?)?,
            "--steps" => steps = num(val()?)? as usize,
            "--threads" => threads = num(val()?)?.max(1) as usize,
            "--start" => start = Some(ints(&val()?).map_err(Fail::Usage)?),
            "--farm" => farm = Some(val()?),
            "--fresh-first" => fresh_first = Some(num(val()?)?),
            "--write" => write = true,
            "--force" => force = true,
            other => return crate::usage(format!("search --arc: unknown option {other:?}")),
        }
    }
    let axis = hh_core::content::AXES.iter().copied().find(|a| tier == crate::axes::plan_name(a, "skilled"));
    let Some(axis) = axis else { return crate::usage(format!("search --arc: --tier axis_<axis>_skilled, not {tier:?}")) };
    let config = crate::load_config(crate::BASELINE)?;
    let base = base_plan(axis).map_err(Fail::Usage)?;
    let mut cur = start.or_else(|| (base.arc.len() == LEN).then(|| base.arc.clone())).unwrap_or_else(|| START.to_vec());
    let seeds: Vec<u64> = (first..first + n).collect();
    let t0 = std::time::Instant::now();
    let mut log = String::new();
    let mut best: Option<(ArcScore, Vec<Outcome>)> = None;
    for step in 0..steps {
        let b = Batch { axis, plan: cur.clone(), seeds: seeds.clone(), around: true, bank: true, max_ticks: MAX_TICKS };
        let os = play(&config, &base, &b, threads, farm.as_deref()).map_err(Fail::Check)?;
        let plans = b.plans();
        let scored: Vec<ArcScore> = os.chunks(seeds.len()).map(score).collect();
        let here = scored[0];
        best = Some((here, os[..seeds.len()].to_vec()));
        let top = (1..plans.len()).max_by_key(|&i| (scored[i], std::cmp::Reverse(i))).filter(|&i| scored[i] > here);
        let line = format!("step {step}: {here} ({} cases, {:.0} s)", b.cases(), t0.elapsed().as_secs_f64());
        eprintln!("  {tier} {line}");
        let _ = writeln!(log, "{line}");
        match top {
            Some(i) => {
                let _ = writeln!(log, "  move to {:?}: {}", plans[i], scored[i]);
                cur = plans[i].clone();
                // Its cases are played already: the best if the steps run out here.
                best = Some((scored[i], os[i * seeds.len()..(i + 1) * seeds.len()].to_vec()));
            }
            None => {
                let _ = writeln!(log, "  local best");
                break;
            }
        }
    }
    let (sc, os) = best.ok_or(Fail::Check("search --arc: no step played".into()))?;
    let _ = writeln!(log, "best {cur:?}: {sc}");
    // The fresh-seed check (170): the same count of seeds, `FRESH_OFFSET` on (or --fresh-first).
    let ff = fresh_first.unwrap_or(first + super::FRESH_OFFSET);
    let fseeds: Vec<u64> = (ff..ff + n).collect();
    let fb = Batch { axis, plan: cur.clone(), seeds: fseeds.clone(), around: false, bank: true, max_ticks: MAX_TICKS };
    let fos = play(&config, &base, &fb, threads, farm.as_deref()).map_err(Fail::Check)?;
    let fsc = score(&fos);
    let _ = writeln!(log, "fresh seeds {}-{}: {fsc}", ff, ff + n - 1);
    let mut t = format!("# search --arc {tier}\n\n{log}\n| Seeds | Seed | Run-1 projects | Arc | Funded (c, ti, ci, sci) | Run 3 days | Run 3 credits | of them launches | Run-3 Fabricators | Run-3 circuits |\n|---|---|---|---|---|---|---|---|---|---|\n");
    for (kind, ss, oo) in [("search", &seeds, &os), ("fresh", &fseeds, &fos)] {
        for (s, o) in ss.iter().zip(oo.iter()) {
            let _ = writeln!(t, "| {kind} | {s} | {} | {} | {:?} | {} | {} | {} | {} | {} |", o.ruling, o.arc, o.funded, o.run3.0, o.run3.1, o.run3.2, o.fab.0, o.fab.1);
        }
    }
    let short = fsc.arc * 4 < sc.arc * 3 || fsc.ruling * 4 < sc.ruling * 3;
    if write && short && !force {
        let _ = writeln!(t, "\nNOT WRITTEN: well short on fresh seeds ({fsc} against {sc}); `--force` writes it anyway");
    } else if write {
        let mut f = PlanFile::parse(&crate::agents::plan::read_plans().map_err(Fail::Usage)?).map_err(Fail::Usage)?;
        let mut plan = compile(&base, &cur).map_err(Fail::Usage)?;
        plan.note = format!("hh-sim search --arc --tier {tier}: {sc}");
        f.tiers.insert(tier.clone(), plan);
        let mut entry = serde_json::json!({ "arc": true, "seeds": seeds, "steps": steps, "score": sc.to_string(), "fresh": { "seeds": fseeds, "score": fsc.to_string() } });
        if short {
            entry["fresh"]["forced"] = serde_json::json!(format!("well short on fresh seeds ({fsc} against {sc})"));
        }
        if let serde_json::Value::Object(m) = &mut f.search {
            m.insert(tier.clone(), entry);
        }
        f.rules_revision = hh_core::RULES_REVISION;
        let text = serde_json::to_string_pretty(&f).map_err(|e| Fail::Usage(e.to_string()))? + "\n";
        let path = crate::agents::plan::plans_file();
        std::fs::write(&path, text).map_err(|e| Fail::Usage(format!("{}: {e}", path.display())))?;
        let _ = writeln!(t, "\nwritten to {} (tier {tier})", path.display());
    }
    Ok(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A batch's arguments read back, its lines read back, and the vector compiles onto each
    /// axis's run-1 phases as an arc plan (run 2's phase before the rank-5 retirement).
    #[test]
    fn arc_plans_compile_and_batches_round_trip() {
        let b = Batch { axis: "humanist", plan: START.to_vec(), seeds: vec![3, 4], around: true, bank: true, max_ticks: 500 };
        assert_eq!(Batch::parse(&b.args()).unwrap(), b);
        assert_eq!(Batch::parse(&[b.args().join(" ")]).unwrap(), b, "one joined argument, as the wasm side gets");
        assert_eq!(b.cases(), neighborhood(&START).len() * 2);
        let o = Outcome { ruling: 2, arc: true, funded: [1, 2, 3, 4], done: Some((3, 99)), run3: (700, 5000, 4000), fab: (4, 900) };
        assert_eq!(Outcome::parse(&o.line(7, 3)).unwrap(), (7, o));
        for axis in hh_core::content::AXES {
            let p = compile(&base_plan(axis).unwrap(), &START).unwrap();
            let froms: Vec<&str> = p.phases.iter().map(|x| x.from.as_str()).collect();
            let v = froms.iter().position(|f| *f == "quest:qa_voice").unwrap();
            assert!(froms[v - 1].starts_with("run:2+") && *froms.last().unwrap() == "run:3", "{axis}: {froms:?}");
            assert_eq!(p.clone().normalized(), p);
            assert_eq!(compile(&p, &START).unwrap(), p, "{axis}: compiling is idempotent");
        }
    }
}
