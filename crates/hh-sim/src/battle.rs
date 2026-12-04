//! `hh-sim battle`: the space battle (hh-core's `battle`, 209) from the command line: play
//! one, build a fleet from the two factors, or sweep build mixes over seeds. Every rule is
//! hh-core's; this reads files, fans out and prints.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use hh_core::battle::fleet::{build_fleet, first_ships, stage_for, FleetInput};
use hh_core::battle::{new_battle, step, AbilityKind, BattleStart, Rules};
use hh_core::Fx;
use serde::{Deserialize, Serialize};

use crate::{read, usage, Fail};

pub const BATTLE_CONFIG: &str = "configs/battle.json";

pub const USAGE: &str = "\
  hh-sim battle play [FLEET] [--seed S] [--json] [--trace] one battle: its result (outcome, wave reached, ticks, ships left, fingerprint)
  hh-sim battle fleet [FLEET]                      the fleet the two factors build: yards, ships and the day each joins
  hh-sim battle sweep [FLEET] [--mixes FILE.json] [--seeds N] [--first-seed S] [--threads T]
                                                   each mix (FILE: a JSON list of {\"name\", \"mix\": {type: weight}}; default the
                                                   stage's own) over seeds: wins, the wave lost on, seconds to win, abilities firing at once, ms a battle
                                                   (wall time: a timing only with --threads 1 on a quiet box)
FLEET: [--config F (default configs/battle.json)] [--cs X (combat strength, default 1)] and one of
       --fleet type=n,...: those ships, in that order, or
       --count N [--unlocked a,b | --stage NAME]: the first N ships of the stage's build order, or
       --industry I --days D [--unlocked a,b | --stage NAME]: what I points a day build in D days (unlocked default: every type)
";

struct Opts {
    config: String,
    cs: Fx,
    count: Option<usize>,
    /// `--fleet type=n,...`: the ships themselves.
    fleet: Option<Vec<String>>,
    industry: Option<Fx>,
    days: Option<u32>,
    unlocked: Option<Vec<String>>,
    stage: Option<String>,
    seed: u64,
    seeds: u64,
    first_seed: u64,
    threads: usize,
    mixes: Option<String>,
    json: bool,
    trace: bool,
    /// The options given, for refusing one a subcommand doesn't read.
    given: Vec<String>,
}

fn parse(args: &[String]) -> Result<Opts, Fail> {
    let mut o = Opts {
        config: BATTLE_CONFIG.into(),
        cs: Fx::ONE,
        count: None,
        fleet: None,
        industry: None,
        days: None,
        unlocked: None,
        stage: None,
        seed: 1,
        seeds: 20,
        first_seed: 1,
        threads: crate::THREADS,
        mixes: None,
        json: false,
        trace: false,
        given: Vec::new(),
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{a} needs a value")));
        let num = |v: String| v.parse::<u64>().map_err(|_| Fail::Usage(format!("bad {a} {v:?}")));
        let fx = |v: String| Fx::parse(&v).map_err(|e| Fail::Usage(format!("{a}: {e}")));
        o.given.push(a.clone());
        match a.as_str() {
            "--config" => o.config = val()?,
            "--cs" => o.cs = fx(val()?)?,
            "--count" => o.count = Some(num(val()?)? as usize),
            "--fleet" => {
                let mut ships = Vec::new();
                for part in crate::list(&val()?) {
                    let (t, n) = part.split_once('=').unwrap_or((part.as_str(), "1"));
                    let n: usize = n.parse().map_err(|_| Fail::Usage(format!("--fleet: bad count in {part:?}")))?;
                    ships.extend(std::iter::repeat_n(t.to_string(), n));
                }
                o.fleet = Some(ships);
            }
            "--industry" => o.industry = Some(fx(val()?)?),
            "--days" => o.days = Some(u32::try_from(num(val()?)?).map_err(|_| Fail::Usage("--days too large".into()))?),
            "--unlocked" => o.unlocked = Some(crate::list(&val()?)),
            "--stage" => o.stage = Some(val()?),
            "--seed" => o.seed = num(val()?)?,
            "--seeds" => o.seeds = num(val()?)?,
            "--first-seed" => o.first_seed = num(val()?)?,
            "--threads" => o.threads = (num(val()?)? as usize).max(1),
            "--mixes" => o.mixes = Some(val()?),
            "--json" => o.json = true,
            "--trace" => o.trace = true,
            s => return usage(format!("battle: unknown argument {s:?}")),
        }
    }
    Ok(o)
}

/// Refuses an option `sub` doesn't read, and `--fleet` beside the options it overrides.
fn refuse_unread(o: &Opts, sub: &str, reads: &[&str]) -> Result<(), Fail> {
    if let Some(a) = o.given.iter().find(|a| !reads.contains(&a.as_str())) {
        return usage(format!("battle {sub}: {a} is not one of its options"));
    }
    const BUILT: [&str; 6] = ["--count", "--industry", "--days", "--unlocked", "--stage", "--mixes"];
    if o.fleet.is_some() {
        if let Some(a) = o.given.iter().find(|a| BUILT.contains(&a.as_str())) {
            return usage(format!("battle {sub}: --fleet gives the ships; {a} would be ignored"));
        }
    }
    Ok(())
}

/// One mix to sweep: a name and its weights.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mix {
    pub name: String,
    pub mix: BTreeMap<String, u32>,
}

/// The types unlocked: `--unlocked`, a stage's types, or every type.
fn unlocked(rules: &Rules, o: &Opts) -> Result<Vec<String>, Fail> {
    if let Some(u) = &o.unlocked {
        return Ok(u.clone());
    }
    if let Some(name) = &o.stage {
        return match rules.cfg.fleet.stages.iter().find(|s| &s.name == name) {
            Some(s) => Ok(s.types.clone()),
            None => usage(format!("battle: no stage {name:?}")),
        };
    }
    Ok(rules.cfg.ships.iter().map(|s| s.id.clone()).collect())
}

/// The fleet's ships for one mix (None: the stage's own).
fn fleet_ships(rules: &Rules, o: &Opts, mix: Option<&Mix>) -> Result<Vec<String>, Fail> {
    if let Some(f) = &o.fleet {
        return Ok(f.clone());
    }
    let unlocked = unlocked(rules, o)?;
    let mut cfg = rules.cfg.clone();
    if let Some(m) = mix {
        // The sweep's mix stands in for the stage's.
        let Some(stage) = stage_for(&cfg, &unlocked).map(|s| s.name.clone()) else {
            return usage("battle: no stage's types are all unlocked");
        };
        let st = cfg.fleet.stages.iter_mut().find(|s| s.name == stage).expect("found");
        for t in m.mix.keys() {
            if !st.types.contains(t) {
                return usage(format!("mix {}: {t:?} is not in stage {stage}", m.name));
            }
        }
        st.mix = m.mix.clone();
    }
    match (o.count, o.industry, o.days) {
        (Some(n), None, None) => Ok(first_ships(&cfg, &unlocked, n)),
        (None, Some(industry), Some(days)) => {
            let input = FleetInput { industry, combat_strength: o.cs, days, unlocked };
            let f = build_fleet(&cfg, &input).map_err(Fail::Usage)?;
            Ok(f.ships.into_iter().map(|s| s.ship).collect())
        }
        _ => usage("battle: give --count N, or --industry I and --days D"),
    }
}

/// What one battle showed, beyond its result.
struct Played {
    result: hh_core::battle::BattleResult,
    /// Ticks in which humanity fired, and the distinct ability kinds firing summed over them.
    firing_ticks: u64,
    kinds_sum: u64,
    /// Each wave's arrival and clearing, by tick.
    trace: Vec<String>,
    /// Enemy units destroyed, every wave.
    killed: u64,
}

fn play_one(rules: &Rules, start: &BattleStart) -> Result<Played, String> {
    let mut b = new_battle(rules, start)?;
    let (mut firing_ticks, mut kinds_sum) = (0u64, 0u64);
    let mut trace = Vec::new();
    while b.outcome.is_none() && b.tick < rules.cfg.max_ticks {
        let (wave, cleared) = (b.wave, b.cleared);
        step(rules, &mut b);
        if b.wave != wave {
            trace.push(format!("t{} wave {} arrives ({} ships left)", b.tick, b.wave, b.units.iter().filter(|u| u.human).count()));
        }
        if b.cleared && !cleared && b.wave == wave {
            trace.push(format!("t{} wave {} cleared", b.tick, b.wave));
        }
        let mut kinds: Vec<AbilityKind> = Vec::new();
        for s in &b.shots {
            // The shooter, alive or killed this same tick (its shots still fired).
            let alive = b.units.iter().find(|u| u.id == s.from).map(|u| u.def);
            let Some(def) = alive.or_else(|| b.deaths.iter().find(|d| d.id == s.from).map(|d| d.def)) else { continue };
            let def = &rules.defs[def as usize];
            if !def.human {
                continue;
            }
            let k = def.abilities[s.ability as usize].kind;
            if !kinds.contains(&k) {
                kinds.push(k);
            }
        }
        if !kinds.is_empty() {
            firing_ticks += 1;
            kinds_sum += kinds.len() as u64;
        }
    }
    let killed = b.lost.iter().zip(&rules.defs).filter(|(_, d)| !d.human).map(|(n, _)| u64::from(*n)).sum();
    Ok(Played { result: b.result(), firing_ticks, kinds_sum, trace, killed })
}

pub fn run(args: &[String]) -> Result<String, Fail> {
    let Some((sub, rest)) = args.split_first() else {
        return usage("battle: play, fleet or sweep");
    };
    let o = parse(rest)?;
    let rules = Rules::from_json(&read(&o.config)?).map_err(|e| Fail::Usage(format!("{}: {e}", o.config)))?;
    const FLEET: [&str; 7] = ["--config", "--cs", "--count", "--fleet", "--industry", "--days", "--unlocked"];
    match sub.as_str() {
        "play" => refuse_unread(&o, sub, &[&FLEET[..], &["--stage", "--seed", "--json", "--trace"]].concat())?,
        "fleet" => refuse_unread(&o, sub, &["--config", "--cs", "--industry", "--days", "--unlocked", "--stage", "--json"])?,
        "sweep" => refuse_unread(&o, sub, &[&FLEET[..], &["--stage", "--seeds", "--first-seed", "--threads", "--mixes", "--json"]].concat())?,
        _ => {}
    }
    match sub.as_str() {
        "play" => {
            let ships = fleet_ships(&rules, &o, None)?;
            let start = BattleStart { ships, combat_strength: o.cs, swarm_strength: Fx::ONE, seed: o.seed, hull: Vec::new(), wave: 0, extra: Vec::new() };
            let p = play_one(&rules, &start).map_err(Fail::Usage)?;
            if o.json {
                return Ok(serde_json::to_string(&p.result).expect("serializable") + "\n");
            }
            let r = &p.result;
            let trace: String = if o.trace { p.trace.iter().map(|l| format!("  {l}
")).collect() } else { String::new() };
            Ok(trace + &format!(
                "{} on wave {} ({} of {} destroyed) at {:.1} s; ships {} of {}; fingerprint {}\n",
                r.outcome,
                r.wave,
                r.wave_killed,
                r.wave_size,
                r.ticks as f64 / f64::from(rules.cfg.ticks_per_second),
                r.ships_left,
                r.ships_start,
                r.fingerprint
            ))
        }
        "fleet" => {
            let (Some(industry), Some(days)) = (o.industry, o.days) else {
                return usage("battle fleet: give --industry I and --days D");
            };
            let input = FleetInput { industry, combat_strength: o.cs, days, unlocked: unlocked(&rules, &o)? };
            let f = build_fleet(&rules.cfg, &input).map_err(Fail::Usage)?;
            if o.json {
                return Ok(serde_json::to_string(&f).expect("serializable") + "\n");
            }
            let mut out = format!(
                "stage {}: {} points, {} spent; {} yards, {} ships\n",
                f.stage.as_deref().unwrap_or("none"),
                f.points,
                f.spent,
                f.yards.len(),
                f.ships.len()
            );
            for y in &f.yards {
                let _ = writeln!(out, "  yard {:?} day {} cost {}", y.size, y.day, y.cost);
            }
            let mut counts: BTreeMap<&str, (u32, u32)> = BTreeMap::new();
            for s in &f.ships {
                let e = counts.entry(&s.ship).or_insert((0, s.day));
                e.0 += 1;
            }
            for (t, (n, first)) in counts {
                let _ = writeln!(out, "  {t}: {n} (first on day {first})");
            }
            Ok(out)
        }
        "sweep" => sweep(&rules, &o),
        other => usage(format!("battle: unknown subcommand {other:?}")),
    }
}

fn sweep(rules: &Rules, o: &Opts) -> Result<String, Fail> {
    let mixes: Vec<Option<Mix>> = match &o.mixes {
        Some(f) => serde_json::from_str::<Vec<Mix>>(&read(f)?)
            .map_err(|e| Fail::Usage(format!("{f}: {e}")))?
            .into_iter()
            .map(Some)
            .collect(),
        None => vec![None],
    };
    let mut jobs: Vec<(usize, u64, Vec<String>)> = Vec::new();
    for (m, mix) in mixes.iter().enumerate() {
        let ships = fleet_ships(rules, o, mix.as_ref())?;
        // Unknown ship types are a usage error here, not a panic in a worker.
        new_battle(rules, &BattleStart { ships: ships.clone(), combat_strength: o.cs, swarm_strength: Fx::ONE, seed: o.first_seed, hull: Vec::new(), wave: 0, extra: Vec::new() }).map_err(Fail::Usage)?;
        for s in 0..o.seeds {
            jobs.push((m, o.first_seed + s, ships.clone()));
        }
    }
    let threads = o.threads.min(jobs.len().max(1));
    let started = std::time::Instant::now();
    let chunks: Vec<Vec<(usize, u64, Vec<String>)>> = (0..threads)
        .map(|t| jobs.iter().skip(t).step_by(threads).cloned().collect())
        .collect();
    let results: Vec<(usize, u64, Played, f64)> = std::thread::scope(|sc| {
        let hs: Vec<_> = chunks
            .into_iter()
            .map(|chunk| {
                sc.spawn(move || {
                    chunk
                        .into_iter()
                        .map(|(m, seed, ships)| {
                            let t0 = std::time::Instant::now();
                            let start = BattleStart { ships, combat_strength: o.cs, swarm_strength: Fx::ONE, seed, hull: Vec::new(), wave: 0, extra: Vec::new() };
                            let p = play_one(rules, &start).expect("ships checked");
                            (m, seed, p, t0.elapsed().as_secs_f64() * 1e3)
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().expect("a sweep thread")).collect()
    });
    let wall = started.elapsed().as_secs_f64();
    let tps = f64::from(rules.cfg.ticks_per_second);
    let mut rows = Vec::new();
    let mut out = String::new();
    for (m, mix) in mixes.iter().enumerate() {
        let mine: Vec<&(usize, u64, Played, f64)> = results.iter().filter(|r| r.0 == m).collect();
        let n = mine.len().max(1) as f64;
        let wins: Vec<_> = mine.iter().filter(|r| r.2.result.outcome == "won").collect();
        let mut lost_on: BTreeMap<u32, u32> = BTreeMap::new();
        for r in mine.iter().filter(|r| r.2.result.outcome != "won") {
            *lost_on.entry(r.2.result.wave).or_default() += 1;
        }
        let win_s = if wins.is_empty() {
            None
        } else {
            Some(wins.iter().map(|r| r.2.result.ticks as f64).sum::<f64>() / wins.len() as f64 / tps)
        };
        let (ft, ks) = mine.iter().fold((0u64, 0u64), |a, r| (a.0 + r.2.firing_ticks, a.1 + r.2.kinds_sum));
        let at_once = if ft == 0 { 0.0 } else { ks as f64 / ft as f64 };
        let ms = mine.iter().map(|r| r.3).sum::<f64>() / n;
        let ships = mine.first().map_or(0, |r| r.2.result.ships_start);
        let killed = mine.iter().map(|r| r.2.killed as f64).sum::<f64>() / n;
        let left = mine.iter().map(|r| f64::from(r.2.result.ships_left)).sum::<f64>() / n;
        let name = mix.as_ref().map_or("stage".to_string(), |m| m.name.clone());
        let row = serde_json::json!({
            "name": name,
            "mix": mix.as_ref().map(|m| &m.mix),
            "ships": ships,
            "seeds": mine.len(),
            "wins": wins.len(),
            "lost_on_wave": lost_on,
            "win_seconds": win_s,
            "ships_left": left,
            "kinds_at_once": at_once,
            "ms_per_battle": ms,
            "killed": killed,
        });
        if o.json {
            rows.push(row);
            continue;
        }
        let lost: Vec<String> = lost_on.iter().map(|(w, c)| format!("w{w}:{c}")).collect();
        let _ = writeln!(
            out,
            "{name:<24} ships {ships:>3}  wins {:>3}/{:<3} lost {:<20} win {:>6}  left {left:>5.1}  killed {killed:>5.1}  kinds {at_once:.2}  {ms:.1} ms",
            wins.len(),
            mine.len(),
            if lost.is_empty() { "-".to_string() } else { lost.join(" ") },
            win_s.map_or("-".to_string(), |s| format!("{s:.0} s")),
        );
    }
    if o.json {
        return Ok(serde_json::to_string(&rows).expect("serializable") + "\n");
    }
    let _ = writeln!(out, "{} battles in {wall:.2} s on {threads} threads", results.len());
    Ok(out)
}
