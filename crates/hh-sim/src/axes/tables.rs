//! `axes`' printed tables (split from `axes.rs`): the reference bars, windows, a last
//! run's output and the parity bars.

use super::*;

/// Credits a day, in tenths.
pub(super) fn a_day(c: &Credits) -> i64 {
    if c.2 == 0 {
        0
    } else {
        (c.0.mul_int(10) / Fx::from_int(c.2 as i64)).floor_int()
    }
}

pub(super) fn tenths(x: i64) -> String {
    format!("{}.{}", x / 10, x % 10)
}

/// `--reference`'s tables (189): each case's run-1 and last-run credits a day beside the
/// reference opening's from the same start, then 189's three bars for each skill and axis:
/// the median credits a day strictly above the reference's in both runs, launches paying
/// more than half the last run's credits, and the arc held (rank 5 by the end of run 2,
/// the capstone done in the last run) on all seeds but one.
pub(super) fn reference_bars(cases: &[Case], last_run: Option<u32>) -> String {
    let n = last_run.unwrap_or(1);
    let mut out = format!(
        "\n## Against the reference opening ({REFERENCE_SPEC})\n\n| Skill | Axis | Seed | Run 1 days | credits a day | reference days | reference a day | Run {n} days | credits a day | launch share | reference days | reference a day | reference launch share | Rank 5 | Capstone |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|\n"
    );
    let share = |c: &Credits| if c.0 > Fx::ZERO { (c.1.mul_int(100) / c.0).floor_int() } else { 0 };
    let cell = |c: Option<&Credits>| {
        c.map_or(("-".to_string(), "-".to_string(), "-".to_string()), |c| {
            (c.2.to_string(), tenths(a_day(c)), format!("{}%", share(c)))
        })
    };
    for c in cases {
        let (d1, a1, _) = cell(c.run_credits.get(&1));
        let (rd1, ra1, _) = cell(c.reference.get(&1));
        let (dn, an, sn) = cell(c.run_credits.get(&n));
        let (rdn, ran, rsn) = cell(c.reference.get(&n));
        let rank = c.reached.as_ref().map_or("no".to_string(), |(run, day, _)| format!("run {run} day {day}"));
        let cap = c.capstone_at.map_or("no".to_string(), |(run, day, _)| format!("run {run} day {day}"));
        let _ = writeln!(out, "| {} | {} | {} | {d1} | {a1} | {rd1} | {ra1} | {dn} | {an} | {sn} | {rdn} | {ran} | {rsn} | {rank} | {cap} |", c.skill, c.axis, c.seed);
    }
    out.push_str("\n## Bars (189)\n\n| Skill | Axis | Bar | Player | Reference | Met |\n|---|---|---|---|---|---|\n");
    let mut groups: Vec<(&str, &str)> = cases.iter().map(|c| (c.skill, c.axis)).collect();
    groups.dedup();
    let yes = |b: bool| if b { "yes" } else { "**no**" };
    for (skill, axis) in groups {
        let of: Vec<&Case> = cases.iter().filter(|c| c.skill == skill && c.axis == axis).collect();
        let seeds = of.len();
        // A seed whose run never finished (or whose reference failed) is counted out
        // loud, and a bar read on fewer seeds than played is not met.
        let cell = |xs: &[i64], show: &dyn Fn(i64) -> String| match median(xs.to_vec()) {
            Some(m) if xs.len() == seeds => show(m),
            Some(m) => format!("{} ({} of {seeds} seeds)", show(m), xs.len()),
            None => "-".to_string(),
        };
        for run in if n == 1 { vec![1] } else { vec![1, n] } {
            let mine: Vec<i64> = of.iter().filter_map(|c| c.run_credits.get(&run).map(a_day)).collect();
            let theirs: Vec<i64> = of.iter().filter_map(|c| c.reference.get(&run).map(a_day)).collect();
            let met = mine.len() == seeds
                && theirs.len() == seeds
                && matches!((median(mine.clone()), median(theirs.clone())), (Some(a), Some(b)) if a > b);
            let _ = writeln!(
                out,
                "| {skill} | {axis} | run {run} median credits a day above the reference | {} | {} | {} |",
                cell(&mine, &tenths),
                cell(&theirs, &tenths),
                yes(met)
            );
        }
        // The launch share and the arc are the last run's: read only with `--last-run`.
        if last_run.is_none() {
            continue;
        }
        let pct = |x: i64| format!("{x}%");
        let shares: Vec<i64> = of.iter().filter_map(|c| c.run_credits.get(&n).map(share)).collect();
        let ref_shares: Vec<i64> = of.iter().filter_map(|c| c.reference.get(&n).map(share)).collect();
        let _ = writeln!(
            out,
            "| {skill} | {axis} | run {n} launches pay more than half its credits (median share) | {} | {} | {} |",
            cell(&shares, &pct),
            cell(&ref_shares, &pct),
            yes(shares.len() == seeds && median(shares.clone()).is_some_and(|x| x > 50))
        );
        let arc = of
            .iter()
            .filter(|c| c.reached.as_ref().is_some_and(|r| r.0 <= 2) && c.capstone_at.is_some_and(|a| a.0 == n))
            .count();
        let _ = writeln!(out, "| {skill} | {axis} | the arc: rank 5 by the end of run 2, the capstone in run {n} | {arc} of {seeds} seeds | - | {} |", yes(arc + 1 >= seeds && seeds > 0));
    }
    out
}

/// Resources a window reports (178: the Telescope's four costs and He-3).
pub(super) const WINDOW_GOODS: [&str; 5] = ["credits", "titanium", "circuits", "science", "he3"];

/// `--window`'s table (178): what each case made from rank 5 to its run's end.
pub(super) fn windows(cases: &[Case]) -> String {
    let mut out = String::from("\n## After rank 5 (1.6 open) to the run's end\n\n");
    let goods = WINDOW_GOODS.join(" | ");
    let _ = writeln!(
        out,
        "| Skill | Axis | Seed | From day | Days | End | {} capstone | made: {goods} | a day: {goods} |",
        capstone_id()
    );
    let _ = writeln!(
        out,
        "|---|---|---|---|---|---|---|{}{}",
        "---|".repeat(WINDOW_GOODS.len()),
        "---|".repeat(WINDOW_GOODS.len())
    );
    for c in cases {
        let Some(w) = &c.window else {
            let _ = writeln!(
                out,
                "| {} | {} | {} | - | - | not reached | - |{}{}",
                c.skill,
                c.axis,
                c.seed,
                " - |".repeat(WINDOW_GOODS.len()),
                " - |".repeat(WINDOW_GOODS.len())
            );
            continue;
        };
        let made = |g: &str| w.made.get(g).copied().unwrap_or(Fx::ZERO);
        let total: String = WINDOW_GOODS.iter().map(|g| format!(" {} |", made(g).floor_int())).collect();
        let daily: String =
            WINDOW_GOODS.iter().map(|g| format!(" {:.2} |", made(g).to_f64() / w.days.max(1) as f64)).collect();
        let cap = w.capstone.map_or("-".to_string(), |d| format!("+{d}"));
        let cap = match c.capstone_at {
            Some((run, day, tick)) => format!("{cap} (run {run} day {day}, career tick {tick})"),
            None => cap,
        };
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} | {cap} |{total}{daily}",
            c.skill, c.axis, c.seed, w.start_day, w.days, w.end
        );
    }
    // 180: what the capstone had been paid when the case ended (`--last-run`: the walls at
    // that run's end).
    let _ = writeln!(out, "\n## {} paid at the case's end\n\n| Skill | Axis | Seed | Runs played | Completed (run) | Paid |\n|---|---|---|---|---|---|", capstone_id());
    for c in cases {
        let paid: Vec<String> = c.capstone_paid.iter().map(|(r, x)| format!("{r} {}", x.floor_int())).collect();
        let done = c.capstone_at.map_or("no".to_string(), |(run, ..)| format!("run {run}"));
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {done} | {} |",
            c.skill,
            c.axis,
            c.seed,
            c.runs.len(),
            paid.join(", ")
        );
    }
    out
}

/// `--last-run N`'s output table (180): what run N made, each case, and the median over
/// the cases that played it with 70% of it (Matt, 2026-11-30: each Telescope cost about
/// 70% of a skilled run 3's output, the median over fresh seeds).
pub(super) fn last_run_output(cases: &[Case], n: u32) -> String {
    let goods = WINDOW_GOODS.join(" | ");
    let mut out = format!(
        "\n## Run {n}'s output\n\n| Skill | Axis | Seed | Days | made: {goods} | credits earned | of them launches | credits a day | capstone paid (career): credits, titanium, circuits, science |\n|---|---|---|---|{}---|---|---|---|\n",
        "---|".repeat(WINDOW_GOODS.len())
    );
    let mut all: BTreeMap<&str, Vec<i64>> = BTreeMap::new();
    for c in cases {
        let Some((made, days)) = &c.last_made else {
            let _ = writeln!(
                out,
                "| {} | {} | {} | not played |{}",
                c.skill,
                c.axis,
                c.seed,
                " - |".repeat(WINDOW_GOODS.len())
            );
            continue;
        };
        let row: String = WINDOW_GOODS
            .iter()
            .map(|g| {
                let x = made.get(*g).copied().unwrap_or(Fx::ZERO).floor_int();
                all.entry(g).or_default().push(x);
                format!(" {x} |")
            })
            .collect();
        let (earned, launches) = c.last_credits.unwrap_or((Fx::ZERO, Fx::ZERO));
        let tenths = if *days > 0 { (earned.mul_int(10) / Fx::from_int(*days as i64)).floor_int() } else { 0 };
        let paid: Vec<String> = ["credits", "titanium", "circuits", "science"]
            .iter()
            .map(|r| c.capstone_paid.get(*r).copied().unwrap_or(Fx::ZERO).floor_int().to_string())
            .collect();
        let _ = writeln!(
            out,
            "| {} | {} | {} | {days} |{row} {} | {} | {}.{} | {} |",
            c.skill,
            c.axis,
            c.seed,
            earned.floor_int(),
            launches.floor_int(),
            tenths / 10,
            tenths % 10,
            paid.join(", ")
        );
    }
    let median = |v: &mut Vec<i64>| {
        v.sort_unstable();
        let k = v.len();
        if k == 0 {
            0
        } else if k % 2 == 1 {
            v[k / 2]
        } else {
            (v[k / 2 - 1] + v[k / 2]) / 2
        }
    };
    let (mut med, mut seventy) = (String::new(), String::new());
    for g in WINDOW_GOODS {
        let m = all.get_mut(g).map_or(0, median);
        med.push_str(&format!(" {m} |"));
        seventy.push_str(&format!(" {} |", m * 7 / 10));
    }
    let _ = writeln!(out, "| median | | | |{med}\n| 70% | | | |{seventy}");
    out
}

/// Each axis's result against the ideology-parity ruling's bars (docs/rulings/sim.md,
/// *Ideology parity*), over the seeds played: skilled, run 1 finishes Blueprint Archive
/// and Lunar Cartography and ends under 80% of the rank-5 score, run 2 reaches rank 5,
/// each axis's run-2 day within 15% of the three axes' mean; medium, rank 5 within one run
/// (`fresh`: from a new game, where that bar doesn't apply: reached, and the career days).
pub(super) fn parity(cases: &[Case], bar: Fx, fresh: bool) -> String {
    let mut out = String::from("\n## Parity bars\n\n| Skill | Axis | Bar | Result | Met |\n|---|---|---|---|---|\n");
    let yes = |b: bool| if b { "yes" } else { "**no**" };
    for skill in ["skilled", "medium"] {
        let of = |axis: &str| cases.iter().filter(move |c| c.skill == skill && c.axis == axis).collect::<Vec<_>>();
        let axes: Vec<&str> = AXES.iter().copied().filter(|a| !of(a).is_empty()).collect();
        if axes.is_empty() {
            continue;
        }
        // Mean run-2 day of rank 5 per axis (over the seeds that reached it in run 2).
        let day2 = |axis: &str| {
            let d: Vec<u64> =
                of(axis).iter().filter_map(|c| c.reached.as_ref().filter(|r| r.0 == 2).map(|r| r.1)).collect();
            (!d.is_empty()).then(|| d.iter().sum::<u64>() as f64 / d.len() as f64)
        };
        let days: Vec<f64> = axes.iter().filter_map(|a| day2(a)).collect();
        // The three-axis mean (the ruling's): none when an axis wasn't played or missed.
        let mean = (days.len() == AXES.len()).then(|| days.iter().sum::<f64>() / days.len() as f64);
        for axis in &axes {
            let cs = of(axis);
            let n = cs.len();
            if skill == "skilled" {
                let both = cs
                    .iter()
                    .filter(|c| c.runs.first().is_some_and(|r| RULING.iter().all(|p| r.done.iter().any(|d| d.0 == *p))))
                    .count();
                let pct: Vec<i64> = cs
                    .iter()
                    .filter_map(|c| c.runs.first())
                    .map(|r| if bar > Fx::ZERO { (r.best.mul_int(100) / bar).floor_int() } else { 0 })
                    .collect();
                let under =
                    cs.iter().all(|c| c.reached.as_ref().is_none_or(|r| r.0 > 1)) && pct.iter().all(|&p| p < 80);
                let r2 = cs.iter().filter(|c| c.reached.as_ref().is_some_and(|r| r.0 == 2)).count();
                let _ = writeln!(
                    out,
                    "| skilled | {axis} | run 1 finishes BA and LC | {both} of {n} seeds | {} |",
                    yes(both == n)
                );
                let _ = writeln!(out, "| skilled | {axis} | run 1 under 80% of rank 5 | {:?}% | {} |", pct, yes(under));
                let _ =
                    writeln!(out, "| skilled | {axis} | run 2 reaches rank 5 | {r2} of {n} seeds | {} |", yes(r2 == n));
                let (res, met) = match (day2(axis), mean) {
                    (Some(d), Some(m)) => (
                        format!("day {d:.0}, {:+.0}% of the mean {m:.0}", (d / m - 1.0) * 100.0),
                        (d / m - 1.0).abs() <= 0.15,
                    ),
                    (Some(d), None) => {
                        (format!("day {d:.0}; no three-axis mean (an axis not played or not reached in run 2)"), false)
                    }
                    _ => ("not reached in run 2".to_string(), false),
                };
                let _ = writeln!(out, "| skilled | {axis} | run-2 day within 15% of the mean | {res} | {} |", yes(met));
            } else if fresh {
                // From a new game (170) the medium-start bar doesn't apply: reached, and the
                // career days to it.
                let got: Vec<String> = cs
                    .iter()
                    .filter_map(|c| c.reached.as_ref().map(|r| (c, r)))
                    .map(|(c, r)| {
                        // The runs before the reaching one (`--follow` plays runs after it).
                        let before: u64 = c.runs[..c.reached_run.saturating_sub(1)].iter().map(|x| x.days).sum();
                        format!("run {} career day {}", r.0, before + r.1)
                    })
                    .collect();
                let _ = writeln!(
                    out,
                    "| medium | {axis} | rank 5 from a new game | {} of {n} seeds ({}) | - |",
                    got.len(),
                    got.join("; ")
                );
            } else {
                let one = cs.iter().filter(|c| c.reached.as_ref().is_some_and(|r| r.0 == 1)).count();
                let days: Vec<u64> = cs.iter().filter_map(|c| c.reached.as_ref().map(|r| r.1)).collect();
                let _ = writeln!(
                    out,
                    "| medium | {axis} | rank 5 within one run | {one} of {n} seeds (days {days:?}) | {} |",
                    yes(one == n)
                );
            }
        }
    }
    out
}
