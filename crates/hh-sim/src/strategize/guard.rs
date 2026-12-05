//! The reads of stored strategies over many careers, and the held-out guard (206) that
//! refuses a found entry doing fewer steps or a later day than the stored one.

use super::*;

/// A read's rows for one run: seed and outcome.
pub(super) type Rows = Vec<(u64, Outcome)>;

pub(super) fn table(name: &str, rows: &[(u64, Outcome)], t: &mut String) {
    let res: Vec<String> = rows
        .iter()
        .flat_map(|r| r.1.paid.keys().cloned())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    // The last column but one is every kept project's paid shares summed, a cost each (204:
    // headed "goal paid", it read 400.0% for one goal paid in full).
    let _ = writeln!(
        t,
        "\n{name}\n| seed | run | days | end | earned | {}paid, summed | least paid | shares summed | done |",
        res.iter().map(|r| format!("{r} | ")).collect::<String>()
    );
    let _ = writeln!(t, "|---|---|---|---|---|{}---|---|---|---|", "---|".repeat(res.len()));
    let cells =
        |o: &Outcome| res.iter().map(|r| format!("{} | ", o.paid.get(r).copied().unwrap_or(0))).collect::<String>();
    for (seed, o) in rows {
        let _ = writeln!(
            t,
            "| {seed} | {} | {} | {} | {} | {}{} | {}.{}% | {}.{}% | {} |",
            o.run,
            o.days,
            if o.forced { "forced" } else { "retired" },
            o.credits,
            cells(o),
            o.paid_sum(),
            o.least / 10,
            o.least % 10,
            o.progress / 10,
            o.progress % 10,
            o.finished.map_or(format!("{}", o.done), |d| format!("{} (day {d})", o.done))
        );
    }
    let med = |f: &dyn Fn(&Outcome) -> i64| crate::median(rows.iter().map(|r| f(&r.1)).collect()).unwrap_or(0);
    let _ = writeln!(
        t,
        "| median | | {} | | {} | {}{} | {}.{}% | {}.{}% | {} |",
        med(&|o| o.days as i64),
        med(&|o| o.credits),
        res.iter().map(|r| format!("{} | ", med(&|o| o.paid.get(r).copied().unwrap_or(0)))).collect::<String>(),
        med(&|o| o.paid_sum()),
        med(&|o| o.least) / 10,
        med(&|o| o.least) % 10,
        med(&|o| o.progress) / 10,
        med(&|o| o.progress) % 10,
        med(&|o| o.done)
    );
}

/// What a run's seeds researched and built (200): each id with the number of seeds it was
/// on at the run's last look.
pub(super) fn did(rows: &[(u64, Outcome)]) -> String {
    let count = |f: &dyn Fn(&Outcome) -> &Vec<String>| {
        let mut n: BTreeMap<&str, usize> = BTreeMap::new();
        for r in rows {
            for id in f(&r.1) {
                *n.entry(id.as_str()).or_default() += 1;
            }
        }
        n.iter().map(|(id, k)| format!("{id} {k}")).collect::<Vec<_>>().join(", ")
    };
    format!("researched (seeds of {}): {}\nbuilt: {}", rows.len(), count(&|o| &o.research), count(&|o| &o.built))
}

/// The run's goal project's costs as they filled (207), outcomes only: per cost, the seeds
/// on which it was paid in full in the run and their median run day; and, over the seeds
/// on which every cost was, the cost that filled last (ties: each counted).
pub(super) fn fills(rows: &[(u64, Outcome)]) -> String {
    let mut days: BTreeMap<&str, Vec<i64>> = BTreeMap::new();
    let mut last: BTreeMap<&str, usize> = BTreeMap::new();
    let mut done = Vec::new();
    for (_, o) in rows {
        for (res, d) in &o.filled {
            days.entry(res.as_str()).or_default().push(*d as i64);
        }
        if o.filled.len() == o.paid.len() && !o.filled.is_empty() {
            let end = o.filled.values().max().copied().unwrap_or(0);
            done.push(end as i64);
            for (res, d) in &o.filled {
                if *d == end {
                    *last.entry(res.as_str()).or_default() += 1;
                }
            }
        }
    }
    if days.is_empty() {
        return "goal costs filled: none".to_string();
    }
    let each: Vec<String> = days
        .iter()
        .map(|(r, d)| format!("{r} on {} seeds (median day {})", d.len(), crate::median(d.clone()).unwrap_or(0)))
        .collect();
    let lasts: Vec<String> = last.iter().map(|(r, n)| format!("{r} {n}")).collect();
    let all = match crate::median(done.clone()) {
        Some(d) => format!("every cost on {} seeds (median day {d})", done.len()),
        None => "every cost on no seed".to_string(),
    };
    format!(
        "goal costs filled: {}; {all}; the last to fill (seeds): {}",
        each.join(", "),
        if lasts.is_empty() { "-".to_string() } else { lasts.join(", ") }
    )
}

/// Each seed's career from its start, `n_runs` runs on `runs` (a run that does not end
/// within [`RUN_CAP`] days ends the seed's career there): the outcomes by run, and the
/// first seed's purchases with the planner's note when `trace` (one thread then).
pub(super) fn play_careers(
    states: &[(u64, GameState)],
    runs: &BTreeMap<u32, Strategy>,
    n_runs: u32,
    axis: usize,
    threads: usize,
    trace: bool,
) -> Result<(Vec<Rows>, String), Fail> {
    let per_seed = crate::pool::par_map(states.len(), if trace { 1 } else { threads }, |i| {
        let mut g = states[i].1.clone();
        let mut outs = Vec::new();
        let mut notes = String::new();
        for _ in 0..n_runs {
            let (o, next) = play(&g, runs, Some(axis), if trace && i == 0 { Some(&mut notes) } else { None })?;
            let stuck = next.career.run_number == g.career.run_number;
            outs.push(o);
            g = next;
            if stuck {
                break;
            }
        }
        Ok::<_, String>((outs, notes))
    });
    let mut by_run: Vec<Rows> = vec![Vec::new(); n_runs as usize];
    let mut notes = String::new();
    for (i, r) in per_seed.into_iter().enumerate() {
        let (outs, n) = r.map_err(Fail::Check)?;
        notes.push_str(&n);
        for (k, o) in outs.into_iter().enumerate() {
            by_run[k].push((states[i].0, o));
        }
    }
    Ok((by_run, notes))
}

/// The held-out guard's seeds (206): the 16 careers 203 read held out, on which the
/// Humanist's `learn` career, best on its six search seeds, missed run 3's goal on three.
/// Fixed, so every guard decision reads the same futures; a final read of a stored entry
/// takes fresh seeds (docs/seeds.md).
pub(super) const GUARD_FIRST: u64 = 3559;
pub(super) const GUARD_SEEDS: u64 = 16;

pub(super) fn guard_seeds() -> Vec<u64> {
    (GUARD_FIRST..GUARD_FIRST + GUARD_SEEDS).collect()
}

/// The arc a read reached (206), outcomes only: per run of the read, the seeds that did
/// the run's goal (a main quest or kept project done in it), a seed counting for a run
/// only when it counted for every run before; and the median day of the last run on which
/// its goal was done, over the seeds that counted (a new career's: run 1's goals, run 2's
/// rank, run 3's Telescope).
///
/// 207: counted on the career's goals, not on a goal in each run, so a run that only pays
/// into a project the next run finishes (a longer career) breaks no seed's arc: a run's
/// **level** is the goals done in the career by its end on the read's median seed (the
/// guard: the higher of the two reads'), a seed counts for the run when it has done at
/// least that many, and the day is the median career day (from the read's start) the last
/// run's level was reached, over the seeds that reached it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Arc {
    /// Per run of the read, each seed's goals done in the career by the run's end and the
    /// career day of the last of them (a seed whose career stopped short is absent).
    by_run: Vec<BTreeMap<u64, (i64, Option<i64>)>>,
    seeds: usize,
}

impl Arc {
    pub(super) fn of(rows: &[Rows], seeds: usize) -> Arc {
        let mut before: BTreeMap<u64, i64> = BTreeMap::new();
        let mut last: BTreeMap<u64, Option<i64>> = BTreeMap::new();
        let mut by_run = Vec::new();
        for r in rows {
            let mut m = BTreeMap::new();
            for (seed, o) in r {
                let b = before.entry(*seed).or_insert(0);
                let l = last.entry(*seed).or_insert(None);
                if let Some(f) = o.finished {
                    *l = Some(*b + f as i64);
                }
                *b += o.days as i64;
                m.insert(*seed, (o.done, *l));
            }
            by_run.push(m);
        }
        Arc { by_run, seeds }
    }

    /// Each run's level on this read alone: the median seed's goals done by its end.
    pub(super) fn levels(&self) -> Vec<i64> {
        self.by_run.iter().map(|m| crate::median(m.values().map(|x| x.0).collect()).unwrap_or(0)).collect()
    }

    /// Per run, the seeds that had done the run's level of goals by its end.
    pub(super) fn steps(&self, levels: &[i64]) -> Vec<usize> {
        self.by_run.iter().zip(levels).map(|(m, l)| m.values().filter(|x| x.0 >= *l).count()).collect()
    }

    /// The median, over the seeds that reached the last run's level, of the career day of
    /// the last goal done by the end of the first run in which they had reached it (a run
    /// that does more than the level counts its later goals' day too).
    pub(super) fn day(&self, levels: &[i64]) -> Option<i64> {
        let level = *levels.get(self.by_run.len().checked_sub(1)?)?;
        let last = self.by_run.last()?;
        let days = last
            .keys()
            .filter_map(|s| self.by_run.iter().find_map(|m| m.get(s).filter(|x| x.0 >= level).map(|x| x.1)).flatten())
            .collect();
        crate::median(days)
    }

    fn text_at(&self, levels: &[i64]) -> String {
        let steps: Vec<String> = self
            .steps(levels)
            .iter()
            .enumerate()
            .map(|(k, n)| format!("run {} {n}/{} ({} goals)", k + 1, self.seeds, levels[k]))
            .collect();
        format!(
            "{}; median career day of the last level {}",
            steps.join(", "),
            self.day(levels).map_or("-".to_string(), |d| d.to_string())
        )
    }

    pub(super) fn text(&self) -> String {
        self.text_at(&self.levels())
    }

    /// The levels both reads are counted at: per run, the higher of the two.
    fn shared(&self, other: &Arc) -> Vec<i64> {
        let (a, b) = (self.levels(), other.levels());
        (0..a.len().max(b.len())).map(|k| a.get(k).copied().unwrap_or(0).max(b.get(k).copied().unwrap_or(0))).collect()
    }

    /// Per run, the seeds that had done at least `level` goals by its end.
    fn count(&self, run: usize, level: i64) -> usize {
        self.by_run.get(run).map_or(0, |m| m.values().filter(|x| x.0 >= level).count())
    }

    /// The most goals any seed had done by the run's end.
    fn top(&self, run: usize) -> i64 {
        self.by_run.get(run).and_then(|m| m.values().map(|x| x.0).max()).unwrap_or(0)
    }

    /// Whether `self` (a search's find) may replace `stored`, and why: refused when, in any
    /// run, any number of goals (not only the median seed's) is reached on fewer seeds, or
    /// when every count is the same and the shared levels' last comes on a later median day
    /// (a tie stores).
    pub(super) fn against(&self, stored: &Arc) -> Result<String, String> {
        let levels = self.shared(stored);
        let n = self.by_run.len().max(stored.by_run.len());
        let mut more = false;
        for k in 0..n {
            for level in 1..=self.top(k).max(stored.top(k)) {
                let (m, t) = (self.count(k, level), stored.count(k, level));
                if m < t {
                    return Err(format!(
                        "run {}'s {level} goals reached on {m} of {} held-out seeds, the stored entry's on {t}",
                        k + 1,
                        self.seeds
                    ));
                }
                more |= m > t;
            }
        }
        if more {
            return Ok("its goals reached on more held-out seeds".to_string());
        }
        match (self.day(&levels), stored.day(&levels)) {
            (Some(d), Some(s)) if d > s => Err(format!(
                "its goals reached as often, but the last level on median career day {d}, the stored entry's on {s}"
            )),
            (Some(d), Some(s)) if d < s => {
                Ok(format!("its goals reached as often, the last level sooner (median career day {d}, the stored {s})"))
            }
            _ => Ok("a tie with the stored entry".to_string()),
        }
    }
}

/// The held-out guard (206): `found` and the entry stored under `key` in `a.file`, each
/// played on the guard's seeds from `a.start`, side by side; `Ok` to store, `Err` to keep
/// the stored entry, each with why. The text is what to print.
pub(super) fn guard(a: &Args, key: &str, found: &Found, n_runs: u32) -> Result<(Result<String, String>, String), Fail> {
    let seeds = guard_seeds();
    let st = start(&a.start, &seeds, a.axis)?;
    let mut t = String::new();
    if seeds.iter().any(|s| found.seeds.contains(s)) {
        say(&mut t, "warning: the guard's seeds include the search's own".to_string());
    }
    // Both sides play as many runs as the longer of the two careers, so a find with fewer
    // runs is never judged on a shorter arc than the entry it would replace.
    let stored = read_file(&a.file)?.starts.get(key).cloned();
    // Runs counted from the start's own (a checkpoint's run 3 entry is one run, not three).
    let first = st.states.first().map_or(1, |x| x.1.career.run_number);
    let last = |runs: &BTreeMap<u32, Strategy>| runs.keys().next_back().map_or(0, |r| (r + 1).saturating_sub(first));
    let n_runs = n_runs.max(last(&found.runs)).max(stored.as_ref().map_or(0, |o| last(&o.runs)));
    let read = |runs: &BTreeMap<u32, Strategy>| -> Result<Arc, Fail> {
        Ok(Arc::of(&play_careers(&st.states, runs, n_runs, a.axis, a.threads, false)?.0, seeds.len()))
    };
    let new = read(&found.runs)?;
    let span = format!("seeds {}..{}", seeds[0], seeds[seeds.len() - 1]);
    let verdict = match stored.as_ref() {
        Some(old) => {
            // Both read at the shared levels, as the verdict counts them.
            let old_arc = read(&old.runs)?;
            let levels = new.shared(&old_arc);
            say(&mut t, format!("held out ({span}), found:  {}", new.text_at(&levels)));
            say(&mut t, format!("held out ({span}), stored: {}", old_arc.text_at(&levels)));
            new.against(&old_arc)
        }
        None => {
            say(&mut t, format!("held out ({span}), found:  {}", new.text()));
            Ok(format!("nothing stored under [{key}]"))
        }
    };
    Ok((verdict, t))
}
