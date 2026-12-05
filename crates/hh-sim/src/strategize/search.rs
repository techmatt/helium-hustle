//! The search: each run's candidates scored by the run alone, then the shortlist by the
//! career ([`career`]); `strategy search` and the runs it searches in turn.

use super::*;

/// When the process's first search started (its progress lines' clock).
pub(super) static SEARCH_START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

/// A search's log line, kept for its output and also printed at once to stderr with the
/// seconds since the process's first search started (`regenerate` runs several: one clock;
/// 203: progress as each stage and run finishes).
pub(super) fn say(log: &mut String, line: String) {
    let s = SEARCH_START.get_or_init(std::time::Instant::now).elapsed().as_secs();
    eprintln!("[{s:>5} s] {line}");
    log.push_str(&line);
    log.push('\n');
}

/// A career score ([`career`]), summed over the search seeds; compared field by field in
/// this order (higher is better): the shares paid summed before the least-paid cost, the
/// reverse of [`RunScore`](super::play::RunScore).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct CareerScore {
    done: i64,
    /// 1,000,000 less the career day, from the searched run's start, the last goal finished.
    days: i64,
    progress: i64,
    least: i64,
    kept: i64,
    /// The searched run's own credits.
    credits: i64,
}

impl std::ops::Add for CareerScore {
    type Output = CareerScore;
    fn add(self, b: CareerScore) -> CareerScore {
        CareerScore {
            done: self.done + b.done,
            days: self.days + b.days,
            progress: self.progress + b.progress,
            least: self.least + b.least,
            kept: self.kept + b.kept,
            credits: self.credits + b.credits,
        }
    }
}

/// Scores each of `cands` not yet in `cache` on each of `states` search states
/// (`score(candidate, state index)`), in parallel, summed over the states into `cache`;
/// returns the rollouts played (both stages' evaluation, 197 and 200).
pub(super) fn score_new<S: Copy + Default + std::ops::Add<Output = S> + Send>(
    cands: &[Strategy],
    cache: &mut BTreeMap<Strategy, S>,
    states: usize,
    threads: usize,
    score: &(impl Fn(&Strategy, usize) -> Result<S, String> + Sync),
) -> Result<u64, String> {
    let mut fresh: Vec<&Strategy> = cands.iter().filter(|c| !cache.contains_key(*c)).collect();
    fresh.sort();
    fresh.dedup();
    let jobs: Vec<(usize, usize)> = (0..fresh.len()).flat_map(|i| (0..states).map(move |j| (i, j))).collect();
    let res = crate::pool::par_map(jobs.len(), threads, |k| score(fresh[jobs[k].0], jobs[k].1));
    for (k, r) in res.into_iter().enumerate() {
        let key = r?;
        let e = cache.entry(fresh[jobs[k].0].clone()).or_default();
        *e = *e + key;
    }
    Ok(jobs.len() as u64)
}

/// What follows a searched run in its career score (200): the runs after it up to
/// `last` on the strategies `later` (a run with none plays the nearest earlier run's,
/// the candidate's), and one run more past `last` while its goal is still open.
#[derive(Debug, Clone, Default)]
pub struct Tail {
    pub later: BTreeMap<u32, Strategy>,
    pub last: u32,
}

/// The career score of `cand` for the run under way in `state` (200): the run played on
/// it, then the runs [`Tail`] names, compared in order: the main quests and kept projects
/// done by the last run's end; the fewest days, counted from the searched run's start, to
/// the last of them; for a goal still open then, the shares of its costs paid by then,
/// summed (a cost paid in full takes no more, so the run after a run that filled one pays
/// the others), then its least-paid cost; side quests; the searched run's own credits. A run is judged by what the runs after it do
/// with what it leaves: research that only pays later, and an engine grown before paying
/// a goal the run can't finish, score by when the goal then finishes.
pub(super) fn career(
    state: &GameState,
    cand: &Strategy,
    tail: &Tail,
    commit: Option<usize>,
) -> Result<CareerScore, String> {
    let run = state.career.run_number;
    let mut runs: BTreeMap<u32, Strategy> = tail.later.range(run + 1..).map(|(k, v)| (*k, v.clone())).collect();
    runs.insert(run, cand.clone());
    let mut g = state.clone();
    let (mut before, mut last_day, mut first_credits) = (0i64, None, None);
    loop {
        let (o, next) = play(&g, &runs, commit, None)?;
        if let Some(f) = o.finished {
            last_day = Some(before + f as i64);
        }
        before += o.days as i64;
        let credits = *first_credits.get_or_insert(o.credits);
        let stuck = next.career.run_number == g.career.run_number;
        // Open: the run did no goal (one done moves the quest on, so the least-paid read
        // then is the next goal's).
        let open = o.finished.is_none() && o.least < 1000;
        if stuck || o.run > tail.last || (o.run == tail.last && !open) {
            return Ok(CareerScore {
                done: o.done,
                days: last_day.map_or(0, |d| 1_000_000 - d),
                progress: o.progress,
                least: o.least,
                kept: o.kept,
                credits,
            });
        }
        g = next;
    }
}

pub(super) fn career_text(key: CareerScore, n: i64) -> String {
    let n = n.max(1);
    let when = if key.days > 1_000_000 * (n - 1) {
        format!("the last on day {} of the career from this run (mean); ", (1_000_000 * n - key.days) / n)
    } else {
        String::new()
    };
    format!("career: {} main quests and kept projects done (sum over {n} seeds); {when}the last run's open goal {}.{}% paid, its costs summed, {}.{}% least paid; this run {} credits earned (mean)", key.done, key.progress / n / 10, key.progress / n % 10, key.least / n / 10, key.least / n % 10, key.credits / n)
}

/// The career stage's shortlist by default: the run-alone stage's six best line
/// combinations (`--shortlist N` for another, at most the ten it keeps).
pub(super) const SHORTLIST: usize = 6;

/// The career stage of a run's search (200): a shortlist of the run-scored search's best
/// (the best strategy of each of its `shortlist` best line combinations, each with and without
/// `learn`, with goal growth never, from the start or from 30%, and with pay-ins from
/// its own day or from 60%), scored by [`career`];
/// then the timing choices and `learn` from the best of them, one at a time, under the
/// career score, until a pass changes nothing (at most two passes).
pub(super) fn career_stage(
    states: &[GameState],
    ranked: &[Strategy],
    tail: &Tail,
    commit: Option<usize>,
    threads: usize,
    shortlist: usize,
    log: &mut String,
) -> Result<(Strategy, u64), String> {
    let mut cache: BTreeMap<Strategy, CareerScore> = BTreeMap::new();
    let mut evals = 0u64;
    let score = |c: &Strategy, j: usize| career(&states[j], c, tail, commit);
    let mut eval = |cands: &[Strategy], cache: &mut BTreeMap<Strategy, CareerScore>| -> Result<(), String> {
        evals += score_new(cands, cache, states.len(), threads, &score)?;
        Ok(())
    };
    let n = states.len() as i64;
    let mut short = Vec::new();
    for s in ranked.iter().take(shortlist) {
        for learn in [false, true] {
            for goal_from in [s.goal_from, 100, 0, 30] {
                for pay_from in [s.pay_from, 60] {
                    short.push(Strategy { learn, goal_from, pay_from, ..s.clone() });
                }
            }
        }
    }
    eval(&short, &mut cache)?;
    let first = ranked.first().cloned().unwrap_or_default();
    let at =
        short.iter().max_by(|a, b| cache[*a].cmp(&cache[*b]).then_with(|| b.cmp(a))).cloned().unwrap_or(first.clone());
    let (at, more) = career_timing(states, at, &mut cache, tail, commit, threads)?;
    evals += more;
    let run = states.first().map_or(1, |g| g.career.run_number);
    say(log, format!("run {run}: the run's own best, career-scored [{}]", career_text(cache[&first], n)));
    say(log, format!("run {run}: stage 2 (the career) done: {} [{}]", at.label(), career_text(cache[&at], n)));
    Ok((at, evals))
}

/// The career stage's timing pass (200): from `at`, the timing choices and `learn` one at
/// a time, the others held, under the career score ([`career`]), until a pass changes
/// nothing (at most two passes). The line choices stay `at`'s. Returns the best and the
/// rollouts played; `cache` keeps every candidate's score.
pub(super) fn career_timing(
    states: &[GameState],
    at: Strategy,
    cache: &mut BTreeMap<Strategy, CareerScore>,
    tail: &Tail,
    commit: Option<usize>,
    threads: usize,
) -> Result<(Strategy, u64), String> {
    let (_, mut timing) = dims();
    timing.push(vec![Box::new(|s| s.learn = false), Box::new(|s| s.learn = true)]);
    career_ascent(states, at, timing, cache, tail, commit, threads)
}

/// The warm start's pass (207): from `at` (a stored strategy), the line choices (what the
/// spare steps run, the export line, the boredom tool, hurrying, resting) and then the
/// timing choices and `learn`, one at a time under the career score, at most two passes. A
/// rules change that moves a run's best line is found from the line it had, without the
/// full search's every combination.
pub(super) fn warm_pass(
    states: &[GameState],
    at: Strategy,
    cache: &mut BTreeMap<Strategy, CareerScore>,
    tail: &Tail,
    commit: Option<usize>,
    threads: usize,
) -> Result<(Strategy, u64), String> {
    let (lines, timing) = dims();
    // The line dimensions without the coarse pay-in days (the timing pass has every one).
    let mut all: Vec<Vec<Set>> = lines.into_iter().take(5).collect();
    all.extend(timing);
    all.push(vec![Box::new(|s| s.learn = false), Box::new(|s| s.learn = true)]);
    career_ascent(states, at, all, cache, tail, commit, threads)
}

pub(super) fn career_ascent(
    states: &[GameState],
    mut at: Strategy,
    timing: Vec<Vec<Set>>,
    cache: &mut BTreeMap<Strategy, CareerScore>,
    tail: &Tail,
    commit: Option<usize>,
    threads: usize,
) -> Result<(Strategy, u64), String> {
    let score = |c: &Strategy, j: usize| career(&states[j], c, tail, commit);
    let mut evals = score_new(std::slice::from_ref(&at), cache, states.len(), threads, &score)?;
    for _pass in 0..2 {
        let before = at.clone();
        for dim in &timing {
            let cands: Vec<Strategy> = dim
                .iter()
                .map(|set| {
                    let mut s = at.clone();
                    set(&mut s);
                    s
                })
                .collect();
            evals += score_new(&cands, cache, states.len(), threads, &score)?;
            for c in cands {
                if cache[&c] > cache[&at] {
                    at = c;
                }
            }
        }
        if at == before {
            break;
        }
    }
    Ok((at, evals))
}

pub(super) type Set = Box<dyn Fn(&mut Strategy) + Send + Sync>;

/// The values the search tries for each of a strategy's choices, read from content: the
/// line choices, then the timing choices.
pub(super) fn dims() -> (Vec<Vec<Set>>, Vec<Vec<Set>>) {
    let c = content();
    let earners: Vec<String> = c
        .commands
        .iter()
        .filter(|x| x.effect.is_none() && !x.costs.is_empty())
        .filter(|x| {
            x.produces.get("credits").copied().unwrap_or(Fx::ZERO) > x.costs.get("credits").copied().unwrap_or(Fx::ZERO)
        })
        .map(|x| x.id.clone())
        .collect();
    let mut earn: Vec<Set> = vec![Box::new(|s| s.earn = None), Box::new(|s| s.earn = Some(Vec::new()))];
    for e in &earners {
        let e = e.clone();
        earn.push(Box::new(move |s| s.earn = Some(vec![e.clone()])));
    }
    if earners.len() > 2 {
        for skip in &earners {
            let rest: Vec<String> = earners.iter().filter(|e| *e != skip).cloned().collect();
            earn.push(Box::new(move |s| s.earn = Some(rest.clone())));
        }
    }
    let mut export: Vec<Set> = vec![Box::new(|s| s.export = None)];
    for x in &c.commands {
        if let Some(CommandEffect::Promote { good }) = &x.effect {
            let g = good.clone();
            export.push(Box::new(move |s| s.export = Some(g.clone())));
        }
    }
    let first: Vec<Set> = vec![Box::new(|s| s.export_first = false), Box::new(|s| s.export_first = s.export.is_some())];
    // Three pay-in days in the first stage: when the goal is paid decides which lines
    // are worth having (a run 2's best lines at a day-0 pay-in were not its best).
    let pay_coarse: Vec<Set> =
        [0u32, 30, 60].into_iter().map(|x| Box::new(move |s: &mut Strategy| s.pay_from = x) as Set).collect();
    let tool: Vec<Set> = vec![Box::new(|s| s.tool = true), Box::new(|s| s.tool = false)];
    let shortcuts: Vec<Set> = vec![Box::new(|s| s.shortcuts = true), Box::new(|s| s.shortcuts = false)];
    let rest: Vec<Set> = vec![Box::new(|s| s.rest = false), Box::new(|s| s.rest = true)];
    let pay: Vec<Set> = [0u32, 10, 20, 30, 40, 50, 60, 75]
        .into_iter()
        .map(|x| Box::new(move |s: &mut Strategy| s.pay_from = x) as Set)
        .collect();
    let fit: Vec<Set> =
        [40u32, 55, 70, 85, 100].into_iter().map(|x| Box::new(move |s: &mut Strategy| s.fit = x) as Set).collect();
    let margin: Vec<Set> =
        [0u32, 25, 50, 100, 200].into_iter().map(|x| Box::new(move |s: &mut Strategy| s.margin = x) as Set).collect();
    let goal: Vec<Set> = [100u32, 0, 10, 20, 30, 40, 60]
        .into_iter()
        .map(|x| Box::new(move |s: &mut Strategy| s.goal_from = x) as Set)
        .collect();
    let procs: Vec<Set> =
        [0u32, 1, 2, 3].into_iter().map(|x| Box::new(move |s: &mut Strategy| s.procs = x) as Set).collect();
    (vec![earn, export, tool, shortcuts, rest, pay_coarse], vec![goal, procs, pay, fit, margin, first])
}

pub(super) fn score_text(key: RunScore, n: i64) -> String {
    let n = n.max(1);
    // The mean day holds only where every seed did a goal this run.
    let when = if key.days > 1_000_000 * (n - 1) {
        format!("the last on day {} (mean); ", (1_000_000 * n - key.days) / n)
    } else {
        String::new()
    };
    format!("{} main quests and kept projects done (sum over {n} seeds); {when}the open goal's least-paid cost (a rank: its score) {}.{}% paid, its costs summed {}.{}% (mean); {} credits earned (mean)", key.done, key.least / n / 10, key.least / n % 10, key.progress / n / 10, key.progress / n % 10, key.credits / n)
}

/// The best strategy for the run under way in `states` (one per search seed). First every
/// combination of the line choices (what the spare steps run, the export line, the
/// boredom tool, hurrying, resting) at three pay-in days; then, from each of the best [`KEEP`], the timing
/// choices (when goal growth starts, processors ahead, when to pay, growth's patience and margin, whether the
/// export line comes first) by coordinate
/// ascent: each choice's values tried in turn with the others held, the best kept, until a
/// whole pass changes nothing (at most three passes). Lines first: with one pass over all
/// seven choices a run 2 settled on a slow export line it could not leave.
pub(super) fn search_run(
    states: &[GameState],
    commit: Option<usize>,
    threads: usize,
    tail: Option<&Tail>,
    shortlist: usize,
    log: &mut String,
) -> Result<(Strategy, Vec<Tried>, u64), String> {
    const KEEP: usize = 4;
    let run = states.first().map_or(1, |g| g.career.run_number);
    let mut cache: BTreeMap<Strategy, RunScore> = BTreeMap::new();
    let mut evals = 0u64;
    let score = |c: &Strategy, j: usize| {
        let runs: BTreeMap<u32, Strategy> = [(run, c.clone())].into_iter().collect();
        play(&states[j], &runs, commit, None).map(|x| x.0.key())
    };
    let mut eval = |cands: &[Strategy], cache: &mut BTreeMap<Strategy, RunScore>| -> Result<(), String> {
        evals += score_new(cands, cache, states.len(), threads, &score)?;
        Ok(())
    };
    let (lines, timing) = dims();
    let mut combos = vec![Strategy::default()];
    for dim in &lines {
        combos = combos
            .iter()
            .flat_map(|s| {
                dim.iter().map(move |set| {
                    let mut s = s.clone();
                    set(&mut s);
                    s
                })
            })
            .collect();
    }
    eval(&combos, &mut cache)?;
    combos.sort_by(|a, b| cache[b].cmp(&cache[a]));
    combos.dedup();
    say(
        log,
        format!(
            "run {run}: stage 1 (the run alone): {} line combinations; best: {} [{}]",
            combos.len(),
            combos[0].label(),
            score_text(cache[&combos[0]], states.len() as i64)
        ),
    );
    let mut best = combos[0].clone();
    for start in combos.into_iter().take(KEEP) {
        let mut at = start;
        for _pass in 0..3 {
            let before = at.clone();
            for dim in &timing {
                let cands: Vec<Strategy> = dim
                    .iter()
                    .map(|set| {
                        let mut s = at.clone();
                        set(&mut s);
                        s
                    })
                    .collect();
                eval(&cands, &mut cache)?;
                for c in cands {
                    if cache[&c] > cache[&at] {
                        at = c;
                    }
                }
            }
            if at == before {
                break;
            }
        }
        if cache[&at] > cache[&best] {
            best = at;
        }
    }
    say(
        log,
        format!(
            "run {run}: stage 1 (the run alone) done: {} [{}]",
            best.label(),
            score_text(cache[&best], states.len() as i64)
        ),
    );
    // What the search tried, as a balance read: the best strategy of each line
    // combination (its timing choices set aside), the ten best combinations.
    let lines_of = |s: &Strategy| Strategy {
        earn: s.earn.clone(),
        export: s.export.clone(),
        tool: s.tool,
        shortcuts: s.shortcuts,
        rest: s.rest,
        ..Strategy::default()
    };
    let mut all: Vec<(&Strategy, &RunScore)> = cache.iter().collect();
    all.sort_by(|a, b| b.1.cmp(a.1));
    let mut seen: Vec<Strategy> = vec![lines_of(&best)];
    let mut ranked = vec![best.clone()];
    let mut tried = vec![Tried { strategy: best.label(), score: score_text(cache[&best], states.len() as i64) }];
    for (s, k) in all {
        let lines = lines_of(s);
        if !seen.contains(&lines) && tried.len() < 10 {
            seen.push(lines);
            ranked.push(s.clone());
            tried.push(Tried { strategy: s.label(), score: score_text(*k, states.len() as i64) });
        }
    }
    // The career stage (200): the run judged by the runs after it.
    if let Some(tail) = tail {
        let (career_best, more) = career_stage(states, &ranked, tail, commit, threads, shortlist, log)?;
        evals += more;
        if career_best != best {
            tried.insert(
                0,
                Tried {
                    strategy: career_best.label(),
                    score: "chosen by the career score (the search log has it)".to_string(),
                },
            );
        }
        return Ok((career_best, tried, evals));
    }
    Ok((best, tried, evals))
}

/// `hh-sim strategy search`: a refusal by the held-out guard is a failed check (the
/// output says why).
pub(super) fn search(rest: &[String]) -> Result<String, Fail> {
    match search_guarded(rest)? {
        (t, None) => Ok(t),
        (t, Some(_)) => Err(Fail::Check(t)),
    }
}

/// The search, and the held-out guard's refusal when `--write` was given and it refused.
pub(super) fn search_guarded(rest: &[String]) -> Result<(String, Option<String>), Fail> {
    let a = args(rest, 4, 1)?;
    // One parser serves both: an option of the other's is refused, not ignored (204).
    if a.reference || a.plain || a.trace || a.dump.is_some() {
        return usage("strategy search: --reference, --plain, --trace and --dump are read's options");
    }
    if a.write && a.variant && same_file(&a.file, strategy::PATH) {
        return usage(format!(
            "strategy search --content: a content variant's strategies are not the game's; give --file F (not {})",
            strategy::PATH
        ));
    }
    if a.other.as_deref().is_some_and(|o| same_file(o, strategy::PATH) || same_file(o, &a.file)) {
        return usage("strategy search --other: not the game's strategies file nor --file");
    }
    let seeds: Vec<u64> = (a.first..a.first + a.seeds).collect();
    let st = start(&a.start, &seeds, a.axis)?;
    let clock = std::time::Instant::now();
    SEARCH_START.get_or_init(|| clock);
    let mut t = String::new();
    say(&mut t, format!("search from {} on seeds {}..{}", st.what, a.first, a.first + a.seeds - 1));
    let states: Vec<GameState> = st.states.iter().map(|x| x.1.clone()).collect();
    let mut found = Found {
        rules_revision: RULES_REVISION,
        config: format!("{} content {}", config_hash(&states[0]), hh_core::content_hash()),
        start: st.what.clone(),
        seeds: seeds.clone(),
        axis: a.axis,
        ..Found::default()
    };
    let mut n_runs = if a.start == "new" { a.runs } else { 1 };
    // The career score's later runs (200): a career's runs after the one searched play
    // the strategies stored for them (the last search's), a checkpoint's next run the
    // candidate's own; the tail ends at the last run searched, or one past it while the
    // goal is open.
    let key = a.key.clone().unwrap_or(st.key.clone());
    let stored = read_file(&a.file)?.starts.get(&key).map(|f| f.runs.clone()).unwrap_or_default();
    let first_run = states[0].career.run_number;
    let last_run = first_run + n_runs - 1;
    // The `learn` branch (203): a new career's run 1 kept without `learn` is also played
    // with it, the later runs searched again on what that leaves, and the career with the
    // better career score on the search's seeds kept.
    // A warm search starts from the stored career and keeps its run 1 `learn` choice
    // unless the timing pass changes it: no branch.
    if a.warm && stored.is_empty() {
        return usage(format!("strategy search --warm: nothing stored under [{key}] in {} to start from", a.file));
    }
    if a.warm && (a.run_only || a.other.is_some()) {
        return usage("strategy search --warm: --run-only and --other are the full search's (a warm search runs the career stage alone, with no learn branch)");
    }
    let branch = !a.warm && a.start == "new" && n_runs > 1 && !a.run_only && !a.tries.iter().any(|x| x.0 == first_run);
    let after = search_runs(
        states.clone(),
        Span { stop: if branch { first_run } else { last_run }, tail_last: last_run },
        &a,
        &seeds,
        &stored,
        &mut found,
        &mut t,
    )?;
    // A warm career that stops short (a run that does not end on every seed): the stored
    // strategy no longer plays; refused, so `regenerate` searches cold.
    if a.warm && after.is_empty() {
        return Ok((t, Some(format!("the warm start did not play out to run {last_run} on every search seed"))));
    }
    let mut other: Option<Found> = None;
    if branch && !after.is_empty() {
        let (kept, not_kept) = learn_branch(&states, after, found, &a, &seeds, &stored, (first_run, last_run), &mut t)?;
        (found, other) = (kept, not_kept);
    }
    if a.extend
        && a.start == "new"
        && found.runs.keys().next_back() == Some(&last_run)
        && extend(&states, &mut found, &a, &seeds, last_run, n_runs, &mut t)?
    {
        n_runs += 1;
    }
    found.seconds = clock.elapsed().as_secs();
    let _ = writeln!(t, "{} run-rollouts in {} s on {} threads", found.evals, found.seconds, a.threads);
    for (run, s) in &found.runs {
        let _ = writeln!(t, "run {run}: {}", s.label());
        // As `--try` takes it, so a career the guard refuses can still be read (206).
        let _ = writeln!(t, "  --try {run}='{}'", serde_json::to_string(s).unwrap_or_default());
    }
    // `--other F`: the career the branch did not keep, for a held-out read of both.
    match (&a.other, other) {
        (Some(path), Some(o)) => {
            write_found(path, &key, o)?;
            let _ = writeln!(t, "wrote the career not kept to {path} [{key}]");
        }
        (Some(path), None) => {
            let _ = writeln!(t, "no learn branch ran (run 1 kept learn itself, or no branch for this search): nothing written to {path}");
        }
        _ => {}
    }
    let mut refused = None;
    if a.write {
        // The held-out guard (206): what the search found is stored only when it reaches
        // the arc's steps on the guard's seeds at least as often as the stored entry, and as
        // soon by the median day of the last.
        let (verdict, text) = guard(&a, &key, &found, n_runs)?;
        t.push_str(&text);
        match verdict {
            Ok(why) => {
                found.held_out = text.lines().map(|l| l.trim_start_matches("held out ")).collect::<Vec<_>>().join("; ");
                write_found(&a.file, &key, found)?;
                say(&mut t, format!("stored ({why}): wrote {} [{key}]", a.file));
            }
            Err(why) => {
                say(&mut t, format!("refused ({why}): {} [{key}] keeps the stored entry", a.file));
                // A stale entry the guard just read on this revision, and kept over a fresh
                // search, is current: it is stamped so, or it would stay stale for good. (A
                // warm search refused leaves it: `regenerate` searches cold next, which does.)
                if let Some(mut old) = read_file(&a.file)?
                    .starts
                    .get(&key)
                    .cloned()
                    .filter(|o| !a.warm && o.rules_revision != RULES_REVISION)
                {
                    old.held_out = format!(
                        "kept over a search on revision {RULES_REVISION} (searched on {}): {}",
                        old.rules_revision,
                        text.lines().map(|l| l.trim_start_matches("held out ")).collect::<Vec<_>>().join("; ")
                    );
                    old.rules_revision = RULES_REVISION;
                    old.config.clone_from(&found.config);
                    write_found(&a.file, &key, old)?;
                    say(&mut t, format!("restamped {} [{key}] to rules revision {RULES_REVISION}", a.file));
                }
                refused = Some(why);
            }
        }
    }
    Ok((t, refused))
}

/// The `learn` branch (203): `found`'s run 1, kept without `learn`, is also played with it,
/// the later runs searched again on what that leaves (`after`: the states run 1 as kept
/// leaves), and the career with the better career score on the search's seeds kept. The
/// career kept, and the one not (none when run 1 kept `learn` itself).
#[allow(clippy::too_many_arguments)]
fn learn_branch(
    states: &[GameState],
    after: Vec<GameState>,
    found: Found,
    a: &Args,
    seeds: &[u64],
    stored: &BTreeMap<u32, Strategy>,
    (first_run, last_run): (u32, u32),
    t: &mut String,
) -> Result<(Found, Option<Found>), Fail> {
    let base_evals = found.evals;
    let r1 = found.runs[&first_run].clone();
    let mut main = found.clone();
    say(
        t,
        format!(
            "runs {}-{last_run}: searched on run 1 as kept ({})",
            first_run + 1,
            if r1.learn { "with learn: it is the learn branch" } else { "without learn" }
        ),
    );
    search_runs(after, Span { stop: last_run, tail_last: last_run }, a, seeds, stored, &mut main, t)?;
    if r1.learn {
        return Ok((main, None));
    }
    {
        say(
            t,
            format!(
                "the learn branch: run {first_run} with learn, runs {}-{last_run} searched again on what it leaves",
                first_run + 1
            ),
        );
        let mut br = found.clone();
        br.runs.insert(first_run, Strategy { learn: true, ..r1 });
        let runs = br.runs.clone();
        let played = crate::pool::par_map(states.len(), a.threads, |i| play(&states[i], &runs, Some(a.axis), None));
        let played: Vec<(Outcome, GameState)> = played.into_iter().collect::<Result<_, _>>().map_err(Fail::Check)?;
        let rows: Vec<(u64, Outcome)> = played.iter().enumerate().map(|(i, x)| (seeds[i], x.0.clone())).collect();
        br.did.insert(first_run, did(&rows));
        let next: Vec<GameState> = played.into_iter().map(|x| x.1).collect();
        br.evals += states.len() as u64;
        if next.iter().any(|g| g.career.run_number == first_run) {
            say(t, format!("run {first_run} with learn did not end on every seed within {RUN_CAP} days: the branch's later runs not searched"));
        } else {
            search_runs(next, Span { stop: last_run, tail_last: last_run }, a, seeds, stored, &mut br, t)?;
        }
        // Each whole career scored from the start, as the career stage scores a run.
        let score = |f: &Found| -> Result<CareerScore, Fail> {
            let tail = Tail { later: f.runs.clone(), last: last_run };
            let r = crate::pool::par_map(states.len(), a.threads, |i| {
                career(&states[i], &f.runs[&first_run], &tail, Some(a.axis))
            });
            r.into_iter().try_fold(CareerScore::default(), |acc, k| k.map(|k| acc + k)).map_err(Fail::Check)
        };
        let (sm, sb) = (score(&main)?, score(&br)?);
        let n = states.len() as i64;
        say(t, format!("without learn: [{}]", career_text(sm, n)));
        say(t, format!("the learn branch: [{}]", career_text(sb, n)));
        let evals = main.evals + br.evals - base_evals + 2 * states.len() as u64;
        let (mut won, lost, name) = if sb > sm { (br, main, "the learn branch") } else { (main, br, "without learn") };
        won.evals = evals;
        won.tried.entry(first_run).or_default().insert(
            0,
            Tried {
                strategy: format!("kept: {name}"),
                score: format!(
                    "career scores: without learn [{}]; the learn branch [{}]",
                    career_text(sm, n),
                    career_text(sb, n)
                ),
            },
        );
        say(t, format!("kept {name}"));
        Ok((won, Some(lost)))
    }
}

/// `--extend` (207): a career whose last run leaves its goal undone on more than half
/// the search seeds is searched for one run more, from the states the career found
/// leaves (warm: from its last run's strategy). Decided on what was found, so a run
/// searched past a goal already done (another act's play) is never stored for it.
/// Whether it did.
fn extend(
    states: &[GameState],
    found: &mut Found,
    a: &Args,
    seeds: &[u64],
    last_run: u32,
    n_runs: u32,
    t: &mut String,
) -> Result<bool, Fail> {
    let runs = found.runs.clone();
    let ends = crate::pool::par_map(states.len(), a.threads, |i| {
        let mut g = states[i].clone();
        let mut done = false;
        for _ in 0..n_runs {
            // The run's goal: the quest's project at its start when it has one (done:
            // completed by the run's end), else any goal done in the run.
            let goal = hh_core::modules::events::active_quest(&g).and_then(|e| {
                if let Condition::ProjectCompleted { project } = &e.condition {
                    Some(project.clone())
                } else {
                    None
                }
            });
            let (o, next) = play(&g, &runs, Some(a.axis), None)?;
            done = match &goal {
                Some(p) => hh_core::modules::projects::completed(&next, p),
                None => o.finished.is_some(),
            };
            g = next;
        }
        Ok::<_, String>((done, g))
    });
    let ends: Vec<(bool, GameState)> = ends.into_iter().collect::<Result<_, _>>().map_err(Fail::Check)?;
    let done = ends.iter().filter(|x| x.0).count();
    let ended = ends.iter().all(|x| x.1.career.run_number == last_run + 1);
    if ended && done * 2 < seeds.len() {
        say(
            t,
            format!(
                "run {last_run}'s goal done on {done} of {} search seeds: the career searched for a run more",
                seeds.len()
            ),
        );
        let from = found.runs.clone();
        search_runs(
            ends.into_iter().map(|x| x.1).collect(),
            Span { stop: last_run + 1, tail_last: last_run + 1 },
            a,
            seeds,
            &from,
            found,
            t,
        )?;
        return Ok(true);
    }
    Ok(false)
}

pub(super) fn write_found(path: &str, key: &str, found: Found) -> Result<(), Fail> {
    let mut f = read_file(path)?;
    f.starts.insert(key.to_string(), found);
    let tmp = format!("{path}.tmp");
    std::fs::write(&tmp, f.to_text())
        .and_then(|()| std::fs::rename(&tmp, path))
        .map_err(|e| Fail::Check(format!("{path}: {e}")))
}

/// Which runs [`search_runs`] searches and how far each is scored: two run numbers that
/// differ (a career's run 1 searched alone, `stop` 1, is still scored to the career's last
/// run, `tail_last`; 203's bug was one number doing both jobs).
#[derive(Debug, Clone, Copy)]
pub(super) struct Span {
    /// The last run searched.
    pub(super) stop: u32,
    /// The run each searched run's career stage scores to ([`Tail::last`]): the career's last.
    pub(super) tail_last: u32,
}

/// Searches each run from the one under way in `states` to `span.stop` into `found`, each
/// from the states the kept strategy of the run before leaves on each seed; each run's
/// career stage scores it to `span.tail_last`. Returns the states after the last run
/// searched (empty where a run did not end on every seed).
pub(super) fn search_runs(
    mut states: Vec<GameState>,
    span: Span,
    a: &Args,
    seeds: &[u64],
    stored: &BTreeMap<u32, Strategy>,
    found: &mut Found,
    t: &mut String,
) -> Result<Vec<GameState>, Fail> {
    loop {
        let run = states[0].career.run_number;
        let tail =
            Tail { later: stored.range(run + 1..).map(|(r, s)| (*r, s.clone())).collect(), last: span.tail_last };
        // `--try RUN=JSON` fixes that run's strategy (a what-if).
        let (best, tried, evals) = match a.tries.iter().find(|x| x.0 == run) {
            Some((_, s)) => {
                say(t, format!("run {run}: given, not searched: {}", s.label()));
                (s.clone(), Vec::new(), 0)
            }
            None if a.warm => {
                // The warm start (207): the stored strategy for this run (a run with none
                // stored: the nearest earlier run's, as the player plays it), each choice
                // tried one at a time from it under the career score ([`warm_pass`]).
                let from = stored.range(..=run).next_back().map(|x| x.1.clone()).unwrap_or_default();
                let mut cache = BTreeMap::new();
                let (best, evals) = warm_pass(&states, from.clone(), &mut cache, &tail, Some(a.axis), a.threads)
                    .map_err(Fail::Check)?;
                let n = states.len() as i64;
                say(t, format!("run {run}: warm, from the stored {} [{}]", from.label(), career_text(cache[&from], n)));
                say(
                    t,
                    format!("run {run}: warm timing pass done: {} [{}]", best.label(), career_text(cache[&best], n)),
                );
                let mut tried = vec![Tried {
                    strategy: best.label(),
                    score: format!("warm start, career-scored: {}", career_text(cache[&best], n)),
                }];
                if best != from {
                    tried.push(Tried {
                        strategy: from.label(),
                        score: format!("the stored strategy it started from: {}", career_text(cache[&from], n)),
                    });
                }
                (best, tried, evals)
            }
            None => search_run(&states, Some(a.axis), a.threads, (!a.run_only).then_some(&tail), a.shortlist, t)
                .map_err(Fail::Check)?,
        };
        found.evals += evals;
        found.tried.insert(run, tried);
        found.runs.insert(run, best);
        // The run played on its best strategy on each seed: what it researched and built
        // (for `show`), and the state the next run starts from.
        let runs = found.runs.clone();
        let played = crate::pool::par_map(states.len(), a.threads, |i| play(&states[i], &runs, Some(a.axis), None));
        let played: Vec<(Outcome, GameState)> = played.into_iter().collect::<Result<_, _>>().map_err(Fail::Check)?;
        let rows: Vec<(u64, Outcome)> = played.iter().enumerate().map(|(i, x)| (seeds[i], x.0.clone())).collect();
        found.did.insert(run, did(&rows));
        say(t, format!("run {run} done: kept {}", found.runs[&run].label()));
        // The next run starts where this one's best strategy leaves each seed.
        states = played.into_iter().map(|x| x.1).collect();
        if states.iter().any(|g| g.career.run_number == run) {
            say(t, format!("run {run} did not end on every seed within {RUN_CAP} days: later runs not searched"));
            return Ok(Vec::new());
        }
        if run >= span.stop {
            return Ok(states);
        }
    }
}
