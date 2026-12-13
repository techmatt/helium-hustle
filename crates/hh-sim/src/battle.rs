//! `hh-sim battle`: the space battle (hh-core's `battle`) from the command line: build a
//! fleet from the two factors, or fight the arrival by its rules over seeds (209's one-battle
//! model, `play` and `sweep`, went in 297). Every rule is hh-core's; this reads files, fans
//! out and prints.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use hh_core::battle::fleet::{build_fleet, FleetInput};
use hh_core::battle::{new_battle, step, AbilityKind, BattleStart, Rules};
use hh_core::Fx;
use serde::{Deserialize, Serialize};

use crate::{read, usage, Fail};

pub const BATTLE_CONFIG: &str = "configs/battle.json";

pub const USAGE: &str = "\
  hh-sim battle fleet [FLEET] [--seed S] [--json]  the fleet the two factors build: ships, the day each joins, those under construction
  hh-sim battle arrival --fleets FILE.json --rank R [--config F] [--game-config G] [--seeds N] [--first-seed S] [--threads T] [--json] [--per-wave]
                                                   the arrival by its rules (arrival.md): each fleet (FILE: a JSON list of
                                                   {\"name\", \"fleet\": {type: count}}) against the shipped waves in turn at intel rank R
                                                   (its strength and extra units, fixed for all waves), survivors keep their hull and
                                                   mend over the gap; no production between waves. Prints wins, the wave lost on, progress (waves
                                                   beaten plus the share of the losing wave destroyed) and ships left; --per-wave adds
                                                   each type's mean ships left after each wave (0 on a seed that lost it);
                                                   --game-config (345): the game config the repair and intel come from
                                                   (default configs/baseline.json)
FLEET: [--config F (default configs/battle.json)] [--cs X (combat strength, default 1)]
       --industry I --days D [--unlocked a,b]: what I points a day build in D days (unlocked default: every type)
";

struct Opts {
    config: String,
    cs: Fx,
    industry: Option<Fx>,
    days: Option<u32>,
    unlocked: Option<Vec<String>>,
    seed: u64,
    seeds: u64,
    first_seed: u64,
    threads: usize,
    fleets: Option<String>,
    rank: Option<u32>,
    json: bool,
    /// `battle arrival --per-wave`: each type's ships left after each wave.
    per_wave: bool,
    /// `battle arrival --game-config` (345): the game config for repair and intel.
    game_config: String,
    /// The options given, for refusing one a subcommand doesn't read.
    given: Vec<String>,
}

fn parse(args: &[String]) -> Result<Opts, Fail> {
    let mut o = Opts {
        config: BATTLE_CONFIG.into(),
        cs: Fx::ONE,
        industry: None,
        days: None,
        unlocked: None,
        seed: 1,
        seeds: 20,
        first_seed: 1,
        threads: crate::THREADS,
        fleets: None,
        rank: None,
        json: false,
        per_wave: false,
        game_config: crate::BASELINE.into(),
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
            "--industry" => o.industry = Some(fx(val()?)?),
            "--days" => o.days = Some(u32::try_from(num(val()?)?).map_err(|_| Fail::Usage("--days too large".into()))?),
            "--unlocked" => o.unlocked = Some(crate::list(&val()?)),
            "--seed" => o.seed = num(val()?)?,
            "--seeds" => o.seeds = num(val()?)?,
            "--first-seed" => o.first_seed = num(val()?)?,
            "--threads" => o.threads = (num(val()?)? as usize).max(1),
            "--fleets" => o.fleets = Some(val()?),
            "--rank" => o.rank = Some(u32::try_from(num(val()?)?).map_err(|_| Fail::Usage("--rank too large".into()))?),
            "--json" => o.json = true,
            "--per-wave" => o.per_wave = true,
            "--game-config" => o.game_config = val()?,
            s => return usage(format!("battle: unknown argument {s:?}")),
        }
    }
    Ok(o)
}

/// Refuses an option `sub` doesn't read.
fn refuse_unread(o: &Opts, sub: &str, reads: &[&str]) -> Result<(), Fail> {
    if let Some(a) = o.given.iter().find(|a| !reads.contains(&a.as_str())) {
        return usage(format!("battle {sub}: {a} is not one of its options"));
    }
    Ok(())
}

/// The types unlocked: `--unlocked`, or every type.
fn unlocked(rules: &Rules, o: &Opts) -> Vec<String> {
    match &o.unlocked {
        Some(u) => u.clone(),
        None => rules.cfg.ships.iter().map(|s| s.id.clone()).collect(),
    }
}

/// What one battle showed, beyond its result.
struct Played {
    result: hh_core::battle::BattleResult,
    /// Ticks in which humanity fired, and the distinct ability kinds firing summed over them.
    firing_ticks: u64,
    kinds_sum: u64,
    /// Humanity's ships left, by place in the start's list, with their hull.
    survivors: Vec<(usize, Fx)>,
    won: bool,
}

fn play_one(rules: &Rules, start: &BattleStart) -> Result<Played, String> {
    let mut b = new_battle(rules, start)?;
    let (mut firing_ticks, mut kinds_sum) = (0u64, 0u64);
    while b.outcome.is_none() && b.tick < rules.cfg.max_ticks {
        step(rules, &mut b);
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
    let (survivors, won) = (b.survivors(), b.outcome == Some(hh_core::battle::Outcome::Won));
    Ok(Played { result: b.result(), firing_ticks, kinds_sum, survivors, won })
}

pub fn run(args: &[String]) -> Result<String, Fail> {
    let Some((sub, rest)) = args.split_first() else {
        return usage("battle: fleet or arrival");
    };
    let o = parse(rest)?;
    let rules = Rules::from_json(&read(&o.config)?).map_err(|e| Fail::Usage(format!("{}: {e}", o.config)))?;
    match sub.as_str() {
        "fleet" => {
            refuse_unread(&o, sub, &["--config", "--cs", "--industry", "--days", "--unlocked", "--seed", "--json"])?
        }
        "arrival" => refuse_unread(
            &o,
            sub,
            &[
                "--config",
                "--game-config",
                "--fleets",
                "--rank",
                "--seeds",
                "--first-seed",
                "--threads",
                "--json",
                "--per-wave",
            ],
        )?,
        _ => {}
    }
    match sub.as_str() {
        "fleet" => {
            let (Some(industry), Some(days)) = (o.industry, o.days) else {
                return usage("battle fleet: give --industry I and --days D");
            };
            let input =
                FleetInput { industry, combat_strength: o.cs, days, unlocked: unlocked(&rules, &o), seed: o.seed };
            let f = build_fleet(&rules.cfg, &input).map_err(Fail::Usage)?;
            if o.json {
                return Ok(serde_json::to_string(&f).expect("serializable") + "\n");
            }
            let mut out = format!(
                "{} points, {} drawn; {} ships, {} under construction (build days by type: {:?})\n",
                f.points,
                f.spent,
                f.ships.len(),
                f.building.len(),
                rules.cfg.warships.build_days
            );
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
        "arrival" => arrival(&o, &rules),
        other => usage(format!("battle: unknown subcommand {other:?}")),
    }
}

/// One fleet for `battle arrival`: a name and its ships by type.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArrivalFleet {
    pub name: String,
    pub fleet: BTreeMap<String, u32>,
}

/// How one fleet fared at the arrival on one seed.
struct ArrivalRun {
    /// The wave lost on, or None for all beaten.
    lost_on: Option<u32>,
    /// Waves beaten plus the share of the losing wave destroyed.
    progress: f64,
    /// Ships left at the end: a win's survivors, or an unfinished wave's.
    ships_left: u32,
    /// Lost because the wave was still on at the battle's `max_ticks`.
    unfinished: bool,
    /// Ticks humanity fired in, and the distinct ability kinds firing summed over them (every wave).
    firing_ticks: u64,
    kinds_sum: u64,
    /// Ships left of each type after each wave won (235's per-type survivors, `--per-wave`).
    left_by_wave: Vec<BTreeMap<String, u32>>,
}

/// The fleet's ships interleaved, a fixed order for the read (233's, kept so its figures
/// compare): each next ship of the type furthest behind its share of the counts (the least
/// `(built + 1) / count`; a tie to the type first in the config).
fn arrival_order(cfg: &hh_core::battle::config::BattleConfig, fleet: &BTreeMap<String, u32>) -> Vec<String> {
    let mut built: BTreeMap<&str, u64> = BTreeMap::new();
    let mut ships = Vec::new();
    for _ in 0..fleet.values().sum::<u32>() {
        let mut best: Option<(&str, u64, u64)> = None; // (type, built + 1, count)
        for s in &cfg.ships {
            let w = u64::from(fleet.get(&s.id).copied().unwrap_or(0));
            let n = built.get(s.id.as_str()).copied().unwrap_or(0) + 1;
            if w > 0 && n <= w && best.is_none_or(|(_, bn, bw)| n * bw < bn * w) {
                best = Some((s.id.as_str(), n, w));
            }
        }
        let Some((t, _, _)) = best else { break };
        *built.entry(t).or_insert(0) += 1;
        ships.push(t.to_string());
    }
    ships
}

/// The arrival's waves in turn against `ships`, by `modules::arrival`'s rules: the
/// timeline-1 wave seeds of game seed `seed`, survivors' hull kept and mended over the gap.
/// Unlike the game, intel stays at `rank` for every wave (scouts still here raise it),
/// nothing is built between waves, and Earth ship tech stays 1 (250: no Aerospace-track rows).
/// `rules` (238: `--config`) play the battles and give the full hulls mended to (253);
/// repair days and intel's extra units are the game config's (`--game-config`, default
/// `configs/baseline.json`).
fn arrival_run(rules: &Rules, game: &hh_core::Rules, ships: &[String], rank: u32, seed: u64) -> ArrivalRun {
    use hh_core::modules::{arrival, scouts};
    let waves = rules.cfg.waves.list.len() as u32;
    let full = |k: &str| hh_core::battle::full_hull(rules, k, rules.cfg.warships.combat_strength);
    let mut kinds: Vec<String> = ships.to_vec();
    let mut hull: Vec<Fx> = kinds.iter().map(|k| full(k)).collect();
    let (mut firing_ticks, mut kinds_sum) = (0u64, 0u64);
    let mut left_by_wave = Vec::new();
    for wave in 1..=waves {
        let start = BattleStart {
            hull: hull.clone(),
            // As the game's arrival (`scouts::arrival_strength`), at these rules' scale.
            swarm_strength: rules.cfg.waves.swarm_scale * scouts::strength(game, rank),
            wave,
            extra: arrival::extra(game, rank),
            ..BattleStart::mock(kinds.clone(), rules.cfg.warships.combat_strength, arrival::wave_seed(seed, 1, wave))
        };
        let p = play_one(rules, &start).expect("ships checked");
        firing_ticks += p.firing_ticks;
        kinds_sum += p.kinds_sum;
        if !p.won {
            let r = p.result;
            let share = if r.wave_size == 0 { 0.0 } else { f64::from(r.wave_killed) / f64::from(r.wave_size) };
            let unfinished = r.outcome == "unfinished";
            return ArrivalRun {
                lost_on: Some(wave),
                progress: f64::from(wave - 1) + share,
                ships_left: r.ships_left,
                unfinished,
                firing_ticks,
                kinds_sum,
                left_by_wave,
            };
        }
        let survivors = p.survivors;
        kinds = survivors.iter().map(|&(i, _)| kinds[i].clone()).collect();
        let mut by: BTreeMap<String, u32> = BTreeMap::new();
        for k in &kinds {
            *by.entry(k.clone()).or_default() += 1;
        }
        left_by_wave.push(by);
        hull = survivors
            .iter()
            .zip(&kinds)
            .map(|(&(_, hp), k)| arrival::mend(game, full(k), hp, arrival::gap_days(game)))
            .collect();
    }
    ArrivalRun {
        lost_on: None,
        progress: f64::from(waves),
        ships_left: kinds.len() as u32,
        unfinished: false,
        firing_ticks,
        kinds_sum,
        left_by_wave,
    }
}

fn arrival(o: &Opts, rules: &Rules) -> Result<String, Fail> {
    let (Some(file), Some(rank)) = (&o.fleets, o.rank) else {
        return usage("battle arrival: give --fleets FILE.json and --rank R");
    };
    let fleets: Vec<ArrivalFleet> =
        serde_json::from_str(&read(file)?).map_err(|e| Fail::Usage(format!("{file}: {e}")))?;
    let config = hh_core::Config::from_json(&read(&o.game_config)?).map_err(Fail::Usage)?;
    let game = hh_core::Rules::new(&config).map_err(Fail::Usage)?;
    let cfg = &rules.cfg;
    let mut jobs: Vec<(usize, u64, Vec<String>)> = Vec::new();
    for (f, fl) in fleets.iter().enumerate() {
        if let Some(t) = fl.fleet.keys().find(|t| cfg.ship(t).is_none()) {
            return usage(format!("fleet {}: unknown ship type {t:?}", fl.name));
        }
        let ships = arrival_order(cfg, &fl.fleet);
        for s in 0..o.seeds {
            jobs.push((f, o.first_seed + s, ships.clone()));
        }
    }
    let threads = o.threads.min(jobs.len().max(1));
    let started = std::time::Instant::now();
    let chunks: Vec<Vec<(usize, u64, Vec<String>)>> =
        (0..threads).map(|t| jobs.iter().skip(t).step_by(threads).cloned().collect()).collect();
    let game = &game;
    let results: Vec<(usize, ArrivalRun)> = std::thread::scope(|sc| {
        let hs: Vec<_> = chunks
            .into_iter()
            .map(|chunk| {
                sc.spawn(move || {
                    chunk
                        .into_iter()
                        .map(|(f, seed, ships)| (f, arrival_run(rules, game, &ships, rank, seed)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().expect("an arrival thread")).collect()
    });
    let wall = started.elapsed().as_secs_f64();
    let mut rows = Vec::new();
    let mut out = String::new();
    for (f, fl) in fleets.iter().enumerate() {
        let mine: Vec<&ArrivalRun> = results.iter().filter(|r| r.0 == f).map(|r| &r.1).collect();
        let n = mine.len().max(1) as f64;
        let wins = mine.iter().filter(|r| r.lost_on.is_none()).count();
        let mut lost_on: BTreeMap<u32, u32> = BTreeMap::new();
        for w in mine.iter().filter_map(|r| r.lost_on) {
            *lost_on.entry(w).or_default() += 1;
        }
        let progress = mine.iter().map(|r| r.progress).sum::<f64>() / n;
        let left = mine.iter().map(|r| f64::from(r.ships_left)).sum::<f64>() / n;
        let ships: u32 = fl.fleet.values().sum();
        let unfinished = mine.iter().filter(|r| r.unfinished).count();
        let (ft, ks) = mine.iter().fold((0u64, 0u64), |a, r| (a.0 + r.firing_ticks, a.1 + r.kinds_sum));
        let at_once = if ft == 0 { 0.0 } else { ks as f64 / ft as f64 };
        // Each wave's mean ships left by type, over every seed (0 where the wave was lost).
        let per_wave: Vec<BTreeMap<&str, f64>> = (0..cfg.waves.list.len())
            .map(|w| {
                fl.fleet
                    .keys()
                    .map(|t| {
                        (
                            t.as_str(),
                            mine.iter()
                                .map(|r| f64::from(r.left_by_wave.get(w).and_then(|b| b.get(t)).copied().unwrap_or(0)))
                                .sum::<f64>()
                                / n,
                        )
                    })
                    .collect()
            })
            .collect();
        if o.json {
            let mut row = serde_json::json!({
                "name": fl.name, "fleet": fl.fleet, "ships": ships, "seeds": mine.len(), "wins": wins,
                "lost_on_wave": lost_on, "unfinished": unfinished, "progress": progress, "ships_left": left,
                "kinds_at_once": at_once,
            });
            if o.per_wave {
                row["left_by_wave"] = serde_json::json!(per_wave);
            }
            rows.push(row);
            continue;
        }
        let lost: Vec<String> = lost_on.iter().map(|(w, c)| format!("w{w}:{c}")).collect();
        let _ = writeln!(
            out,
            "{:<24} ships {ships:>3}  wins {wins:>3}/{:<3} lost {:<16} unfinished {unfinished:>2}  progress {progress:.2}  left {left:>5.1}  kinds {at_once:.2}",
            fl.name,
            mine.len(),
            if lost.is_empty() { "-".to_string() } else { lost.join(" ") },
        );
        if o.per_wave {
            for (w, by) in per_wave.iter().enumerate() {
                let cells: Vec<String> = by.iter().map(|(t, m)| format!("{t} {:.1}/{}", m, fl.fleet[*t])).collect();
                let _ = writeln!(out, "  after wave {}: {}", w + 1, cells.join(", "));
            }
        }
    }
    if o.json {
        return Ok(serde_json::to_string(&rows).expect("serializable") + "\n");
    }
    let _ = writeln!(out, "{} arrivals in {wall:.2} s on {threads} threads", results.len());
    Ok(out)
}
