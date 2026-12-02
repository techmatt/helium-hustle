//! `hh-sim search`'s command line: a tier's search and `--write`, `--stale`, `--eval`
//! and `--agent`.

use super::*;

fn runs_table(runs: &[Run1]) -> String {
    let mut t = String::from(
        "| Seed | Run-1 days | 1.3 | 1.4 | Blueprint Archive | Lunar Cartography | Research | Propellant Synthesis | Bought goods (credits) | Credits |\n|---|---|---|---|---|---|---|---|---|---|\n",
    );
    let d = |m: Option<&u64>| m.map_or("-".to_string(), |d| d.to_string());
    for r in runs {
        let prop = r.research.iter().find(|x| x.0 == "propellant_synthesis").map(|x| &x.1);
        let _ = writeln!(
            t,
            "| {} | {}{} | {} | {} | {} | {} | {} | {} | {} | {} |",
            r.seed,
            r.days,
            if r.forced { " (forced)" } else { "" },
            d(r.quests.get("qfull_load")),
            d(r.quests.get("qtrade")),
            d(r.projects.get("blueprint_archive")),
            d(r.projects.get("lunar_cartography")),
            r.research.len(),
            d(prop),
            r.waste,
            r.credits
        );
    }
    // Axis cases (171): each seed's rank 5 from a new game and, medium, from the medium start.
    if runs.iter().any(|r| r.axis_days.is_some()) {
        t += "\n| Seed | Rank 5 from a new game (career day) | Medium start: rank 5 in run 1 (day) | Telescope by run 3 (career day; else scored days) |\n|---|---|---|---|\n";
        for r in runs {
            let fresh = if r.reached { r.axis_days.map_or("-".into(), |d| d.to_string()) } else { "no".into() };
            let start = match (r.start_reached, r.start_days) {
                (Some(true), Some(d)) => d.to_string(),
                (Some(false), _) => "no".into(),
                _ => "-".into(),
            };
            let cap = match r.capstone_days {
                Some(d) if r.capstone => d.to_string(),
                Some(d) => format!("no ({d})"),
                None => "-".into(),
            };
            let _ = writeln!(t, "| {} | {fresh} | {start} | {cap} |", r.seed);
        }
    }
    t
}

/// A tier's mode (148): `skilled`, `medium`, `casual`, or `axis_<axis>_<skill>`.
fn tier_mode(tier: &str) -> Result<Mode, Fail> {
    Ok(match tier {
        "skilled" => Mode::Run1,
        "medium" => Mode::Coarse,
        "casual" => Mode::Casual,
        t => {
            let axis = hh_core::content::AXES.iter().copied().find(|a| t.starts_with(&format!("axis_{a}_")));
            let skill = ["skilled", "medium"].into_iter().find(|k| t.ends_with(&format!("_{k}")));
            match (axis, skill) {
                (Some(axis), Some(skill)) if t == crate::axes::plan_name(axis, skill) => Mode::Axis { axis, skill },
                _ => return usage(format!("search: unknown tier {t:?} (skilled, medium, casual, axis_<axis>_<skilled|medium>)")),
            }
        }
    })
}

/// One tier's search settings, from the command line or (`--stale`) its recorded entry.
#[derive(Debug, Clone)]
struct TierRun {
    tier: String,
    seeds: Vec<u64>,
    budget: usize,
    max_ticks: u64,
    starts: Option<Vec<String>>,
    knobs: Option<String>,
    require: Option<String>,
    /// `--write`'s fresh-seed check (170): its seeds (unset: [`fresh_seeds`]), and
    /// `--force`, which writes a plan the check finds well short.
    fresh: Option<Vec<u64>>,
    force: bool,
}

/// The default starts of a tier's search (the tier's own plan first).
fn default_starts(tier: &str, mode: &Mode) -> Vec<String> {
    match mode {
        Mode::Run1 => vec![tier.into(), "hand".into(), "matt146".into(), "opening".into(), "science_first".into()],
        Mode::Coarse => vec![tier.into(), "skilled".into(), "hand".into(), "matt146".into()],
        Mode::Casual => vec![tier.into(), "medium".into(), "hand".into(), "skilled".into()],
        Mode::Axis { skill, .. } => {
            let mut v = vec![tier.into(), if *skill == "skilled" { "skilled" } else { "medium" }.into(), "hand".into()];
            v.dedup();
            v
        }
    }
}

/// A tier's knobs: given, else casual's own (149), else the author's defaults.
fn knob_text(mode: &Mode, given: Option<&str>) -> String {
    given.map(String::from).unwrap_or_else(|| if *mode == Mode::Casual { CASUAL_KNOBS.to_string() } else { String::new() })
}

/// The plan file as it is on disk now (reread at each call: `--stale` and `--write`
/// need what another tier's write left).
fn plan_file() -> Result<PlanFile, Fail> {
    PlanFile::parse(&read_plans().map_err(Fail::Usage)?).map_err(Fail::Usage)
}

/// Searches one tier from the plan file as it is on disk now; `write` puts the best
/// plan and its settings back into that file in place, every other tier untouched.
fn search_tier(config: &Config, r: &TierRun, threads: usize, write: bool) -> Result<String, Fail> {
    let file = plan_file()?;
    let mode = tier_mode(&r.tier)?;
    let knob_text = knob_text(&mode, r.knobs.as_deref());
    let knobs = parse_knobs(&knob_text).map_err(Fail::Usage)?;
    let o = Opts { seeds: r.seeds.clone(), budget: r.budget, threads, max_ticks: r.max_ticks, knobs, mode: mode.clone(), require: r.require.clone() };
    let tier = &r.tier;
    let names = r.starts.clone().unwrap_or_else(|| default_starts(tier, &mode));
    // A start missing from the file (a first search for its tier, a seed not there) is skipped.
    let mut starts: Vec<(String, Plan)> =
        names.iter().filter_map(|n| file.get(n).map(|p| (n.clone(), p.clone()))).collect();
    for (_, p) in &mut starts {
        if o.mode.coarse() {
            *p = coarsen(p);
        }
        if let Mode::Axis { axis, .. } = &mode {
            p.axis = Some(axis.to_string());
        }
        if o.mode == Mode::Casual {
            *p = with_research_phase(p);
        }
    }
    // A skilled axis tier keeps only starts playing the arc (180, `search` drops the rest).
    if matches!(o.mode, Mode::Axis { skill: "skilled", .. }) {
        for (n, p) in &starts {
            if !o.mode.keeps(p) {
                eprintln!("{tier}: start {n} dropped: not a three-run arc plan");
            }
        }
        starts.retain(|(_, p)| o.mode.keeps(p));
    }
    // The starts played, as `--write` records them.
    let names: Vec<String> = starts.iter().map(|s| s.0.clone()).collect();
    let t0 = std::time::Instant::now();
    let found = search(config, &o, &starts).map_err(Fail::Usage)?;
    let (first, last) = (r.seeds.first().copied().unwrap_or(0), r.seeds.last().copied().unwrap_or(0));
    let mut t = format!(
        "search {tier}: seeds {first}..{last}, budget {}, {} plans played in {:.0} s\n{}\nbest: {}\n\n{}",
        r.budget,
        found.evals,
        t0.elapsed().as_secs_f64(),
        found.log,
        found.score,
        runs_table(&found.runs)
    );
    let json = serde_json::to_string_pretty(&found.plan).unwrap_or_default();
    let _ = writeln!(t, "\n{json}");
    // The fresh-seed check (Matt, 2026-11-29; 170): before a write, the plan plays on
    // seeds outside the search's, and one falling well short there is not written.
    let mut fresh_entry = None;
    if write {
        let fresh: Vec<u64> = match &r.fresh {
            Some(f) => f.clone(),
            None => fresh_seeds(&r.seeds),
        };
        let fo = Opts { seeds: fresh.clone(), ..o.clone() };
        let mut ev = Evaluator { config, o: &fo, cache: BTreeMap::new(), evals: 0 };
        let (fs, fruns) = ev.eval(std::slice::from_ref(&found.plan)).map_err(Fail::Usage)?.remove(0);
        let (ff, fl) = (fresh.first().copied().unwrap_or(0), fresh.last().copied().unwrap_or(0));
        let _ = writeln!(t, "\nfresh seeds {ff}..{fl}: {fs}\n\n{}", runs_table(&fruns));
        let short = shortfall(&found.runs, &fruns, &mode, r.require.as_deref());
        fresh_entry = Some(serde_json::json!({ "seeds": fresh, "score": fs.to_string() }));
        if let Some(why) = short {
            if !r.force {
                let _ = writeln!(t, "NOT WRITTEN: the plan falls well short on fresh seeds ({why}); `--force` writes it anyway");
                eprintln!("{tier}: not written: well short on fresh seeds ({why})");
                return Ok(t);
            }
            let _ = writeln!(t, "well short on fresh seeds ({why}), written anyway (--force)");
            if let Some(e) = &mut fresh_entry {
                e["forced"] = serde_json::json!(why);
            }
        }
    }
    if write {
        let mut plan = found.plan.clone();
        plan.note = format!("hh-sim search --tier {tier}: {}", found.score);
        let mut entry = serde_json::json!({ "seeds": o.seeds, "budget": r.budget, "evals": found.evals, "max_ticks": r.max_ticks, "starts": names, "score": found.score.to_string() });
        if !knob_text.is_empty() {
            entry["knobs"] = serde_json::json!(knob_text);
        }
        if let Some(f) = fresh_entry {
            entry["fresh"] = f;
        }
        let path = write_tier(tier, plan, entry)?;
        let _ = writeln!(t, "written to {} (tier {tier}); players read it at run time", path.display());
    }
    Ok(t)
}

/// Puts one tier's plan and its search entry into the plan file in place, every other
/// tier untouched, and stamps the file with this build's rules revision.
fn write_tier(tier: &str, plan: Plan, entry: serde_json::Value) -> Result<std::path::PathBuf, Fail> {
    // Reread: another tier may have been written since this one's search began.
    let mut f = plan_file()?;
    f.rules_revision = hh_core::RULES_REVISION;
    f.tiers.insert(tier.to_string(), plan);
    if let serde_json::Value::Object(m) = &mut f.search {
        m.insert(tier.to_string(), entry);
    } else {
        f.search = serde_json::json!({ tier: entry });
    }
    let text = serde_json::to_string_pretty(&f).map_err(|e| Fail::Usage(e.to_string()))? + "\n";
    let path = crate::agents::plan::plans_file();
    std::fs::write(&path, text).map_err(|e| Fail::Usage(format!("{}: {e}", path.display())))?;
    Ok(path)
}

/// A tier's recorded search settings (`search` in the plan file), as `--stale` replays them.
fn recorded(file: &PlanFile, tier: &str) -> Option<(TierRun, String)> {
    let e = file.search.get(tier)?;
    let seeds: Vec<u64> = e.get("seeds")?.as_array()?.iter().filter_map(serde_json::Value::as_u64).collect();
    let starts = e.get("starts").and_then(|s| s.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect());
    let run = TierRun {
        tier: tier.to_string(),
        seeds,
        budget: e.get("budget")?.as_u64()? as usize,
        max_ticks: e.get("max_ticks")?.as_u64()?,
        starts,
        knobs: e.get("knobs").and_then(|k| k.as_str()).map(String::from),
        require: None,
        fresh: e.get("fresh").and_then(|f| f.get("seeds")).and_then(|s| s.as_array()).map(|a| a.iter().filter_map(serde_json::Value::as_u64).collect()),
        force: false,
    };
    Some((run, e.get("score")?.as_str()?.to_string()))
}

/// `--stale`: each tier's committed plan played with its recorded settings; a tier whose
/// score is the one recorded played the same on today's rules and is left alone, the
/// others are searched again with those settings (and, `write`, written in place).
fn stale(config: &Config, threads: usize, write: bool) -> Result<String, Fail> {
    let file = plan_file()?;
    let mut t = String::new();
    // Skilled first and medium before casual: later tiers start from earlier ones.
    let mut tiers: Vec<String> = file.tiers.keys().cloned().collect();
    let rank = |x: &str| match x {
        "skilled" => 0,
        "medium" => 1,
        "casual" => 2,
        _ => 3,
    };
    tiers.sort_by_key(|x| (rank(x), x.clone()));
    for tier in tiers {
        let arc = file.search.get(&tier).and_then(|e| e.get("arc")).and_then(serde_json::Value::as_bool) == Some(true);
        let Some((r, was)) = recorded(&file, &tier) else {
            let why = if arc { "an arc plan (not replayed here: `search --arc --tier` it)" } else { "no recorded search" };
            let _ = writeln!(t, "{tier}: {why}, skipped");
            continue;
        };
        let now = plan_file()?;
        let plan = now.tiers[&tier].clone();
        let mode = tier_mode(&tier)?;
        let knobs = parse_knobs(&knob_text(&mode, r.knobs.as_deref())).map_err(Fail::Usage)?;
        let o = Opts { seeds: r.seeds.clone(), budget: 1, threads, max_ticks: r.max_ticks, knobs, mode, require: None };
        let mut ev = Evaluator { config, o: &o, cache: BTreeMap::new(), evals: 0 };
        let (s, _) = ev.eval(&[plan]).map_err(Fail::Usage)?.remove(0);
        if s.to_string() == was {
            let _ = writeln!(t, "{tier}: unchanged ({was})");
            eprintln!("{tier}: unchanged");
            continue;
        }
        // A plan picked by hand (`chosen`, `kept`: 164) is never replaced by the search's
        // plain best: the search runs as a read and the tier is left for a hand decision.
        let hand = ["chosen", "kept"].into_iter().find(|k| file.search.get(&tier).and_then(|e| e.get(*k)).is_some());
        let _ = writeln!(t, "{tier}: moved ({was} -> {s}), searched again");
        eprintln!("{tier}: moved ({was} -> {s}), searching");
        t += &search_tier(config, &r, threads, write && hand.is_none())?;
        if let (Some(k), true) = (hand, write) {
            let _ = writeln!(t, "{tier}: not written: its plan is `{k}` by hand (see its note); decide it by hand");
        }
        t.push('\n');
    }
    Ok(t)
}

/// `hh-sim search [--tier T] [--seeds N] [--first-seed S] [--budget N] [--threads T]
/// [--max-ticks N] [--start a,b] [--write] [--eval NAME] [--agent SPEC] [--knobs k=v,...]
/// [--stale] [--require R] [--fresh-first S] [--force]`.
pub fn run(args: &[String]) -> Result<String, Fail> {
    // `--arc` (183): the skilled axis tiers' arc plans, their own search (`search::arc`).
    if args.iter().any(|a| a == "--arc") {
        return super::arc::run(args);
    }
    // Defaults: dev seeds 100-103 (the final read takes fresh ones), and a budget whose
    // run is ~12 minutes on 4 threads (147: 3,920 plans in 715 s), inside the ~30
    // minutes Matt asked of the default.
    let (mut tier, mut n, mut first, mut budget, mut threads, mut max_ticks) = ("skilled".to_string(), 4u64, 100u64, 4000usize, THREADS, 4000u64);
    let mut starts: Option<Vec<String>> = None;
    let mut require: Option<String> = None;
    let (mut fresh_first, mut force) = (None::<u64>, false);
    let (mut write, mut stale_only, mut eval, mut agent, mut knob_arg) = (false, false, None::<String>, None::<String>, None::<String>);
    let mut it = args.iter();
    // The options given other than --threads and --write (--stale takes no others).
    let mut given: Vec<&str> = Vec::new();
    while let Some(a) = it.next() {
        if !matches!(a.as_str(), "--threads" | "--write" | "--stale") {
            given.push(a);
        }
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{a} needs a value")));
        let num = |s: String| s.parse::<u64>().map_err(|_| Fail::Usage(format!("{a}: {s} is not a number")));
        match a.as_str() {
            "--tier" => tier = val()?,
            "--seeds" => n = num(val()?)?,
            "--first-seed" => first = num(val()?)?,
            "--budget" => budget = num(val()?)? as usize,
            "--threads" => threads = num(val()?)? as usize,
            "--max-ticks" => max_ticks = num(val()?)?,
            "--start" => starts = Some(crate::list(&val()?)),
            "--eval" => eval = Some(val()?),
            "--agent" => agent = Some(val()?),
            "--knobs" => knob_arg = Some(val()?),
            "--require" => require = Some(val()?),
            "--fresh-first" => fresh_first = Some(num(val()?)?),
            "--force" => force = true,
            "--write" => write = true,
            "--stale" => stale_only = true,
            _ => return usage(format!("search: unexpected argument {a:?}")),
        }
    }
    // Usage errors before any play (165): each of these once ran on, ignored or panicked.
    if stale_only && !given.is_empty() {
        return usage(format!("search: --stale replays each tier's recorded settings and takes only --threads and --write, not {}", given.join(" ")));
    }
    if n == 0 {
        return usage("search: --seeds must be at least 1".to_string());
    }
    if (fresh_first.is_some() || force) && !write {
        return usage("search: --fresh-first and --force qualify --write's fresh-seed check".to_string());
    }
    if let Some(r) = &require {
        if hh_core::content::content().research_item(r).is_none() {
            return usage(format!("search: --require {r:?} is no research id"));
        }
        if agent.is_some() {
            return usage("search: --require scores plans; --agent plays a player spec, unscored by it".to_string());
        }
    }
    // `--eval NAME` of a tier plays and scores as that tier, unless --tier says otherwise.
    if let Some(name) = &eval {
        if !given.contains(&"--tier") && tier_mode(name).is_ok() {
            tier = name.clone();
        }
    }
    let config = crate::load_config(BASELINE)?;
    if stale_only {
        return stale(&config, threads, write);
    }
    let file = plan_file()?;
    let mode = tier_mode(&tier)?;
    // Two runs need room (the skilled axis case), and a medium one's runs from a new game
    // (170), unless set.
    if let Mode::Axis { skill, .. } = mode {
        if !args.iter().any(|a| a == "--max-ticks") {
            max_ticks *= u64::from(axis_runs(skill));
        }
    }
    // Casual plans are searched at casual's own looks and knobs (149), the others at the
    // author's defaults; `--eval NAME` at the knobs NAME's search recorded; `--knobs`
    // overrides any of them.
    let recorded_knobs = eval.as_ref().and_then(|n| file.search.get(n)).and_then(|s| s.get("knobs")).and_then(|k| k.as_str()).map(String::from);
    let knob_given = knob_arg.or(recorded_knobs);
    let knobs = parse_knobs(&knob_text(&mode, knob_given.as_deref())).map_err(Fail::Usage)?;
    let o = Opts { seeds: (first..first + n).collect(), budget, threads, max_ticks, knobs, mode: mode.clone(), require: require.clone() };
    let named = |name: &str| file.get(name).cloned().ok_or_else(|| Fail::Usage(format!("no plan {name:?} in {PLANS_PATH}")));
    if let Some(spec) = agent {
        // One player spec's run 1 on each seed, on the threads.
        let seeds = &o.seeds;
        let runs = crate::pool::par_map(seeds.len(), threads, |j| run1_spec(&config, seeds[j], &spec, max_ticks));
        let runs: Vec<Run1> = runs.into_iter().collect::<Result<_, _>>().map_err(Fail::Usage)?;
        return Ok(format!("{spec}: {}\n\n{}", score(&runs), runs_table(&runs)));
    }
    if let Some(name) = eval {
        let plan = named(&name)?;
        let mut ev = Evaluator { config: &config, o: &o, cache: BTreeMap::new(), evals: 0 };
        let (s, runs) = ev.eval(&[plan]).map_err(Fail::Usage)?.remove(0);
        return Ok(format!("plan {name}: {s}\n\n{}", runs_table(&runs)));
    }
    if require.is_some() && write {
        return usage("search: --require is a read, never written".to_string());
    }
    let fresh = fresh_first.map(|f| (f..f + n).collect::<Vec<u64>>());
    if fresh.as_ref().is_some_and(|f| f.iter().any(|s| o.seeds.contains(s))) {
        return usage("search: --fresh-first overlaps the search seeds".to_string());
    }
    let r = TierRun { tier, seeds: o.seeds.clone(), budget, max_ticks, starts, knobs: knob_given, require, fresh, force };
    search_tier(&config, &r, threads, write)
}
