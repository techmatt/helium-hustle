//! `hh-sim battle`: the space battle (hh-core's `battle`) from the command line: build a
//! fleet from the two factors, or fight the arrival by its rules over seeds. Every rule is
//! hh-core's; this reads files, fans out and prints.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use hh_core::battle::config::WaveUnits;
use hh_core::battle::fleet::{build_fleet, FleetInput};
use hh_core::battle::{new_battle, step, AbilityKind, BattleStart, Rules};
use hh_core::Fx;
use serde::{Deserialize, Serialize};

use crate::{read, usage, Fail};

pub const BATTLE_CONFIG: &str = "configs/battle.json";

pub const USAGE: &str = "\
  hh-sim battle fleet [FLEET] [--json]  the fleet the two factors build: ships, the day each joins, those under construction
  hh-sim battle arrival --fleets FILE.json --rank R [--config F] [--game-config G] [--seeds N] [--first-seed S] [--threads T] [--json] [--per-wave] [--at 1.0,1.2,1.5]
                                                   the arrival by its rules (arrival.md): each fleet (FILE: a JSON list of
                                                   {\"name\", \"fleet\": {type: count}}) against the shipped waves in turn at intel rank R
                                                   (its strength and extra units, fixed for all waves), survivors keep their hull and
                                                   mend over the gap; no production between waves. Prints wins, the wave lost on, progress (waves
                                                   beaten plus the share of the losing wave destroyed) and ships left; --per-wave adds
                                                   each type's mean ships left after each wave (0 on a seed that lost it) and
                                                   the page's chain of estimates (each wave's strength, the fleet's, what it would
                                                   have left and the word); --at sizes each fleet, by combat strength, to those
                                                   multiples of wave 1's strength, a row each (default: the config's combat strength);
                                                   --game-config (345): the game config the repair and intel come from
                                                   (default configs/baseline.json)
  hh-sim battle even --fleets FILE.json [--wave W] [--against drone=60,lancer=5] [--rank R] [--config F]
                     [--game-config G] [--seeds N] [--first-seed S] [--threads T] [--json]
                                                   (542) the strength, before the mix, at which each fleet wins half (and 90%) of its
                                                   fights against wave W (default 2; --against: these units in place of the wave's),
                                                   its own strength and mix, the wave's, and its worth: the wave's strength over the
                                                   even one
  hh-sim battle left --fleets FILE.json [--at 1.0,1.2,1.5] [--rank R] [--config F] [--game-config G]
                     [--seeds N] [--first-seed S] [--threads T] [--json]
                                                   (555) each fleet against each wave alone, whole, at each ratio of its combined
                                                   strength to the wave's (reached by combat strength): the share won, the strength
                                                   left as played (its mean, a loss 0) beside `arrival::strength_left`'s, both again
                                                   after the gap's repair, and how the page words the fight (`arrival::looks`)
FLEET: [--config F (default configs/battle.json)] [--cs X (combat strength, default 1)]
       --industry I --days D [--unlocked a,b]: what I points a day build in D days (unlocked default: every colored type)
";

struct Opts {
    config: String,
    cs: Fx,
    industry: Option<Fx>,
    days: Option<u32>,
    unlocked: Option<Vec<String>>,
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
    /// `battle even`: the wave fought, and units in place of its own.
    wave: usize,
    against: Vec<WaveUnits>,
    /// `battle left` and `battle arrival`: the strength ratios fought at.
    at: Vec<Fx>,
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
        seeds: 20,
        first_seed: 1,
        threads: crate::THREADS,
        fleets: None,
        rank: None,
        json: false,
        per_wave: false,
        game_config: crate::BASELINE.into(),
        wave: 2,
        against: Vec::new(),
        at: vec![Fx::ONE, Fx::ONE.mul_ratio(12, 10), Fx::ONE.mul_ratio(15, 10)],
        given: Vec::new(),
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{a} needs a value")));
        let num = |v: String| crate::number(a, &v);
        let fx = |v: String| Fx::parse(&v).map_err(|e| Fail::Usage(format!("{a}: {e}")));
        o.given.push(a.clone());
        match a.as_str() {
            "--config" => o.config = val()?,
            "--cs" => o.cs = fx(val()?)?,
            "--industry" => o.industry = Some(fx(val()?)?),
            "--days" => o.days = Some(u32::try_from(num(val()?)?).map_err(|_| Fail::Usage("--days too large".into()))?),
            "--unlocked" => o.unlocked = Some(crate::list(&val()?)),
            "--seeds" => o.seeds = num(val()?)?,
            "--first-seed" => o.first_seed = num(val()?)?,
            "--threads" => o.threads = (num(val()?)? as usize).max(1),
            "--fleets" => o.fleets = Some(val()?),
            "--rank" => o.rank = Some(u32::try_from(num(val()?)?).map_err(|_| Fail::Usage("--rank too large".into()))?),
            "--json" => o.json = true,
            "--wave" => o.wave = num(val()?)? as usize,
            "--against" => {
                for one in crate::list(&val()?) {
                    let bad = || Fail::Usage(format!("--against: {one:?} is not unit=count"));
                    let (unit, n) = one.split_once('=').ok_or_else(bad)?;
                    o.against.push(WaveUnits { unit: unit.into(), count: n.parse().map_err(|_| bad())? });
                }
            }
            "--at" => {
                o.at = crate::list(&val()?).into_iter().map(fx).collect::<Result<_, _>>()?;
                if o.at.iter().any(|x| *x <= Fx::ZERO) {
                    return usage("--at: ratios above 0");
                }
            }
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

/// The types unlocked: `--unlocked`, or every type Earth's tracks open (every colored one).
fn unlocked(rules: &Rules, o: &Opts) -> Vec<String> {
    match &o.unlocked {
        Some(u) => u.clone(),
        None => rules.cfg.ships.iter().filter(|s| s.color.is_some()).map(|s| s.id.clone()).collect(),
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
        return usage("battle: fleet, arrival, even or left");
    };
    let o = parse(rest)?;
    let rules = Rules::from_json(&read(&o.config)?).map_err(|e| Fail::Usage(format!("{}: {e}", o.config)))?;
    match sub.as_str() {
        "fleet" => refuse_unread(&o, sub, &["--config", "--cs", "--industry", "--days", "--unlocked", "--json"])?,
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
                "--at",
            ],
        )?,
        "even" => refuse_unread(
            &o,
            sub,
            &[
                "--config",
                "--game-config",
                "--fleets",
                "--rank",
                "--wave",
                "--against",
                "--seeds",
                "--first-seed",
                "--threads",
                "--json",
            ],
        )?,
        "left" => refuse_unread(
            &o,
            sub,
            &[
                "--config",
                "--game-config",
                "--fleets",
                "--rank",
                "--at",
                "--seeds",
                "--first-seed",
                "--threads",
                "--json",
            ],
        )?,
        _ => {}
    }
    match sub.as_str() {
        "fleet" => {
            let (Some(industry), Some(days)) = (o.industry, o.days) else {
                return usage("battle fleet: give --industry I and --days D");
            };
            let input = FleetInput { industry, combat_strength: o.cs, days, unlocked: unlocked(&rules, &o) };
            let f = build_fleet(&rules.cfg, &input).map_err(Fail::Usage)?;
            if o.json {
                return Ok(serde_json::to_string(&f).expect("serializable") + "\n");
            }
            let mut out = format!(
                "{} points, {} spent; {} ships, {} under construction\n",
                f.points,
                f.spent,
                f.ships.len(),
                f.building.len(),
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
        "even" => even(&o, rules),
        "left" => left(&o, &rules),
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
/// `configs/baseline.json`). The ships fight at combat strength `cs`.
fn arrival_run(rules: &Rules, game: &hh_core::Rules, ships: &[String], cs: Fx, rank: u32, seed: u64) -> ArrivalRun {
    use hh_core::modules::{arrival, scouts};
    let waves = rules.cfg.waves.list.len() as u32;
    let full = |k: &str| hh_core::battle::full_hull(rules, k, cs);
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
            ..BattleStart::mock(kinds.clone(), cs, arrival::wave_seed(seed, 1, wave))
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

/// `battle even` (542): each fleet's even fight against one wave, found by halving the span of
/// combat strengths on the same battle seeds.
fn even(o: &Opts, mut rules: Rules) -> Result<String, Fail> {
    use hh_core::modules::{arrival, scouts};
    let Some(file) = &o.fleets else { return usage("battle even: give --fleets FILE.json") };
    let fleets: Vec<ArrivalFleet> =
        serde_json::from_str(&read(file)?).map_err(|e| Fail::Usage(format!("{file}: {e}")))?;
    if let Some((n, t)) =
        fleets.iter().flat_map(|f| f.fleet.keys().map(move |t| (&f.name, t))).find(|(_, t)| rules.cfg.ship(t).is_none())
    {
        return usage(format!("fleet {n}: unknown ship type {t:?}"));
    }
    if let Some(u) = o.against.iter().find(|u| rules.cfg.enemy(&u.unit).is_none()) {
        return usage(format!("--against: unknown unit {:?}", u.unit));
    }
    let config = hh_core::Config::from_json(&read(&o.game_config)?).map_err(Fail::Usage)?;
    let game = hh_core::Rules::new(&config).map_err(Fail::Usage)?;
    let rank = o.rank.unwrap_or(0);
    let Some(w) = o.wave.checked_sub(1).and_then(|i| rules.cfg.waves.list.get_mut(i)) else {
        return usage(format!("battle even: no wave {}", o.wave));
    };
    let mut extra = arrival::extra(&game, rank);
    if !o.against.is_empty() {
        w.units = o.against.clone();
        extra = Vec::new();
    }
    let (units, threat) = (w.units.clone(), w.threat);
    let swarm = rules.cfg.waves.swarm_scale * scouts::strength(&game, rank);
    let strength = |id: &str| hh_core::battle::unit_strength(&rules, id);
    let wave = units.iter().chain(&extra).fold(Fx::ZERO, |s, u| s + strength(&u.unit).mul_int(i64::from(u.count)))
        * swarm
        * threat;
    let at = |ships: &[String], share: f64| -> Option<Fx> {
        let wins = |cs: Fx| {
            (0..o.seeds)
                .filter(|s| {
                    let start = BattleStart {
                        swarm_strength: swarm,
                        wave: o.wave as u32,
                        extra: extra.clone(),
                        ..BattleStart::mock(ships.to_vec(), cs, arrival::wave_seed(o.first_seed + s, 1, o.wave as u32))
                    };
                    play_one(&rules, &start).expect("ships checked").won
                })
                .count() as f64
                / o.seeds.max(1) as f64
        };
        let (mut low, mut high) = (Fx::ONE.mul_ratio(1, 16), Fx::from_int(16));
        if wins(high) < share {
            return None;
        }
        // (Halving the ratio, to 1%.)
        while high.to_f64() / low.to_f64() > 1.01 {
            let mid = (low * high).root();
            if wins(mid) < share {
                low = mid;
            } else {
                high = mid;
            }
        }
        Some((low * high).root())
    };
    let shares = [0.5, 0.9];
    let found = crate::pool::par_map(fleets.len() * 2, o.threads, |i| {
        at(&arrival_order(&rules.cfg, &fleets[i / 2].fleet), shares[i % 2])
    });
    let (mut rows, mut out) = (Vec::new(), format!("the wave: {:.1}\n", wave.to_f64()));
    for (i, fl) in fleets.iter().enumerate() {
        let mut m = hh_core::battle::Mix::new(&rules);
        for (t, n) in &fl.fleet {
            m.add(&rules, t, strength(t).mul_int(i64::from(*n)));
        }
        let (raw, mix) = (m.total().to_f64(), m.factor(&rules).to_f64());
        let needs = |k: usize| found[i * 2 + k].map(|cs| raw * cs.to_f64());
        let ships: u32 = fl.fleet.values().sum();
        // What a point of the fleet's strength before the mix is worth in the fight, by the wave's.
        let worth = needs(0).map(|n| wave.to_f64() / n);
        if o.json {
            rows.push(serde_json::json!({"name": fl.name, "fleet": fl.fleet, "ships": ships, "wave": wave.to_f64(),
                "strength": raw, "mix": mix, "even": needs(0), "win90": needs(1), "worth": worth}));
            continue;
        }
        let show = |x: Option<f64>| x.map_or("-".into(), |x| format!("{x:.1}"));
        let _ = writeln!(
            out,
            "{:<26} ships {ships:>3}  strength {raw:>6.1}  mix {:>3.0}%  even at {:>6}  90% at {:>6}  worth {:>5}",
            fl.name,
            mix * 100.0,
            show(needs(0)),
            show(needs(1)),
            worth.map_or("-".into(), |w| format!("{w:.3}")),
        );
    }
    if o.json {
        return Ok(serde_json::to_string(&rows).expect("serializable") + "\n");
    }
    Ok(out)
}

/// The combined strength of `ships` at the hulls given, at combat strength `cs`, under `rules`.
fn combined<'a>(rules: &Rules, cs: Fx, ships: impl Iterator<Item = (&'a String, Fx)>) -> Fx {
    let mut m = hh_core::battle::Mix::new(rules);
    for (k, hull) in ships {
        let full = hh_core::battle::full_hull(rules, k, cs);
        m.add(rules, k, hh_core::modules::scouts::strength_at_hull(rules, k, hull, full));
    }
    m.strength(rules) * cs
}

/// The combined strength of `ships`, all at full hull, at combat strength `cs`.
fn whole(rules: &Rules, cs: Fx, ships: &[String]) -> Fx {
    combined(rules, cs, ships.iter().map(|k| (k, hh_core::battle::full_hull(rules, k, cs))))
}

/// The combat strength at which `ships` are together `strength` strong.
fn sized_to(rules: &Rules, ships: &[String], strength: Fx) -> Fx {
    strength / whole(rules, Fx::ONE, ships).max(Fx::EPSILON)
}

/// Wave `n`'s strength (from 1) with intel's `extra` units, at swarm strength `swarm`.
fn wave_strength(rules: &Rules, n: usize, extra: &[WaveUnits], swarm: Fx) -> Fx {
    let units = rules.cfg.waves.list[n - 1].units.iter().chain(extra);
    units.fold(Fx::ZERO, |s, u| s + hh_core::battle::unit_strength(rules, &u.unit).mul_int(i64::from(u.count)))
        * swarm
        * hh_core::battle::wave_threat(rules, n)
}

/// What the page would say of each wave in turn for a fleet of `fleet` that has met them all
/// (`view/battle_ahead.rs`): the wave's strength, the fleet's as it comes to it, what it would
/// have left and the word. No fleet, and so no more than the wave's strength, past an estimate of 0.
fn estimates(rules: &Rules, game: &hh_core::Rules, fleet: Fx, rank: u32) -> Vec<serde_json::Value> {
    use hh_core::modules::{arrival, scouts};
    let swarm = rules.cfg.waves.swarm_scale * scouts::strength(game, rank);
    let extra = arrival::extra(game, rank);
    let mut fleet = Some(fleet);
    (1..=rules.cfg.waves.list.len())
        .map(|n| {
            let wave = wave_strength(rules, n, &extra, swarm);
            let ours = fleet;
            let left = ours.map(|f| arrival::strength_left(game, f, wave));
            fleet = ours.zip(left).filter(|(_, l)| *l > Fx::ZERO).map(|(f, l)| arrival::strength_mended(game, l, f));
            serde_json::json!({"wave": n, "swarm": wave.to_f64(), "fleet": ours.map(Fx::to_f64),
                "left": left.map(Fx::to_f64), "looks": ours.map(|f| arrival::looks(game, f, wave))})
        })
        .collect()
}

/// `battle left` (555): the strength a fleet has left after a wave, played beside the estimate.
fn left(o: &Opts, rules: &Rules) -> Result<String, Fail> {
    use hh_core::modules::{arrival, scouts};
    let Some(file) = &o.fleets else { return usage("battle left: give --fleets FILE.json") };
    let fleets: Vec<ArrivalFleet> =
        serde_json::from_str(&read(file)?).map_err(|e| Fail::Usage(format!("{file}: {e}")))?;
    if let Some(t) = fleets.iter().flat_map(|f| f.fleet.keys()).find(|t| rules.cfg.ship(t).is_none()) {
        return usage(format!("unknown ship type {t:?}"));
    }
    let config = hh_core::Config::from_json(&read(&o.game_config)?).map_err(Fail::Usage)?;
    let game = hh_core::Rules::new(&config).map_err(Fail::Usage)?;
    let rank = o.rank.unwrap_or(0);
    let swarm = rules.cfg.waves.swarm_scale * scouts::strength(&game, rank);
    let extra = arrival::extra(&game, rank);
    let mut jobs = Vec::new();
    for f in 0..fleets.len() {
        for w in 0..rules.cfg.waves.list.len() {
            for a in 0..o.at.len() {
                jobs.push((f, w, a));
            }
        }
    }
    let rows = crate::pool::par_map(jobs.len(), o.threads, |j| {
        let (f, w, a) = jobs[j];
        let ships = arrival_order(&rules.cfg, &fleets[f].fleet);
        let wave = wave_strength(rules, w + 1, &extra, swarm);
        let cs = sized_to(rules, &ships, wave * o.at[a]);
        let (mut won, mut sum, mut mended) = (0u64, 0.0, 0.0);
        for s in 0..o.seeds {
            let start = BattleStart {
                swarm_strength: swarm,
                wave: w as u32 + 1,
                extra: extra.clone(),
                ..BattleStart::mock(ships.clone(), cs, arrival::wave_seed(o.first_seed + s, 1, w as u32 + 1))
            };
            let p = play_one(rules, &start).expect("ships checked");
            if !p.won {
                continue;
            }
            won += 1;
            sum += combined(rules, cs, p.survivors.iter().map(|&(i, hp)| (&ships[i], hp))).to_f64();
            let mend = |k: &str, hp: Fx| {
                arrival::mend(&game, hh_core::battle::full_hull(rules, k, cs), hp, arrival::gap_days(&game))
            };
            mended += combined(rules, cs, p.survivors.iter().map(|&(i, hp)| (&ships[i], mend(&ships[i], hp)))).to_f64();
        }
        let n = o.seeds.max(1) as f64;
        let fleet = whole(rules, cs, &ships);
        let estimate = arrival::strength_left(&game, fleet, wave);
        serde_json::json!({"name": fleets[f].name, "wave": w + 1, "at": o.at[a].to_f64(), "fleet": fleet.to_f64(),
            "swarm": wave.to_f64(), "won": won as f64 / n, "left": sum / n, "mended": mended / n,
            "estimate": estimate.to_f64(), "looks": arrival::looks(&game, fleet, wave),
            "estimate_mended": arrival::strength_mended(&game, estimate, fleet).to_f64()})
    });
    if o.json {
        return Ok(serde_json::to_string(&rows).expect("serializable") + "\n");
    }
    let mut out = String::new();
    for r in &rows {
        let f = |k: &str| r[k].as_f64().unwrap_or(0.0);
        let _ = writeln!(
            out,
            "{:<26} wave {}  {:>5.2}x  fleet {:>6.1}  swarm {:>6.1}  won {:>4.0}%  left {:>6.1}  estimate {:>6.1}  mended {:>6.1}  estimate {:>6.1}  looks {}",
            r["name"].as_str().unwrap_or(""),
            r["wave"],
            f("at"),
            f("fleet"),
            f("swarm"),
            100.0 * f("won"),
            f("left"),
            f("estimate"),
            f("mended"),
            f("estimate_mended"),
            r["looks"].as_str().unwrap_or(""),
        );
    }
    Ok(out)
}

/// One row of `battle arrival`: a fleet at one size.
struct ArrivalRow<'a> {
    fleet: &'a ArrivalFleet,
    /// The multiple of wave 1's strength (`--at`), or None at the config's combat strength.
    at: Option<Fx>,
    cs: Fx,
    ships: Vec<String>,
}

fn arrival(o: &Opts, rules: &Rules) -> Result<String, Fail> {
    use hh_core::modules::{arrival, scouts};
    let (Some(file), Some(rank)) = (&o.fleets, o.rank) else {
        return usage("battle arrival: give --fleets FILE.json and --rank R");
    };
    let fleets: Vec<ArrivalFleet> =
        serde_json::from_str(&read(file)?).map_err(|e| Fail::Usage(format!("{file}: {e}")))?;
    let config = hh_core::Config::from_json(&read(&o.game_config)?).map_err(Fail::Usage)?;
    let game = hh_core::Rules::new(&config).map_err(Fail::Usage)?;
    let cfg = &rules.cfg;
    let sizes: Vec<Option<Fx>> =
        if o.given.iter().any(|a| a == "--at") { o.at.iter().copied().map(Some).collect() } else { vec![None] };
    let first =
        wave_strength(rules, 1, &arrival::extra(&game, rank), cfg.waves.swarm_scale * scouts::strength(&game, rank));
    let mut sized: Vec<ArrivalRow> = Vec::new();
    for fl in &fleets {
        if let Some(t) = fl.fleet.keys().find(|t| cfg.ship(t).is_none()) {
            return usage(format!("fleet {}: unknown ship type {t:?}", fl.name));
        }
        let ships = arrival_order(cfg, &fl.fleet);
        for &at in &sizes {
            let cs = at.map_or(cfg.warships.combat_strength, |x| sized_to(rules, &ships, first * x));
            sized.push(ArrivalRow { fleet: fl, at, cs, ships: ships.clone() });
        }
    }
    let jobs: Vec<(usize, u64)> =
        (0..sized.len()).flat_map(|f| (0..o.seeds).map(move |s| (f, o.first_seed + s))).collect();
    let threads = o.threads.min(jobs.len().max(1));
    let started = std::time::Instant::now();
    let results: Vec<(usize, ArrivalRun)> = crate::pool::par_map(jobs.len(), threads, |i| {
        let (f, seed) = jobs[i];
        (f, arrival_run(rules, &game, &sized[f].ships, sized[f].cs, rank, seed))
    });
    let wall = started.elapsed().as_secs_f64();
    let mut rows = Vec::new();
    let mut out = String::new();
    for (f, row) in sized.iter().enumerate() {
        let fl = row.fleet;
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
        let ahead =
            if o.per_wave { estimates(rules, &game, whole(rules, row.cs, &row.ships), rank) } else { Vec::new() };
        if o.json {
            let mut json = serde_json::json!({
                "name": fl.name, "fleet": fl.fleet, "ships": ships, "seeds": mine.len(), "wins": wins,
                "lost_on_wave": lost_on, "unfinished": unfinished, "progress": progress, "ships_left": left,
                "kinds_at_once": at_once,
            });
            if o.per_wave {
                json["left_by_wave"] = serde_json::json!(per_wave);
                json["estimates"] = serde_json::json!(ahead);
            }
            if let Some(at) = row.at {
                json["at"] = serde_json::json!(at.to_f64());
            }
            rows.push(json);
            continue;
        }
        let lost: Vec<String> = lost_on.iter().map(|(w, c)| format!("w{w}:{c}")).collect();
        let _ = writeln!(
            out,
            "{:<24} ships {ships:>3}  wins {wins:>3}/{:<3} lost {:<16} unfinished {unfinished:>2}  progress {progress:.2}  left {left:>5.1}  kinds {at_once:.2}{}",
            fl.name,
            mine.len(),
            if lost.is_empty() { "-".to_string() } else { lost.join(" ") },
            row.at.map_or(String::new(), |at| format!("  at {:.2}x wave 1", at.to_f64())),
        );
        if o.per_wave {
            for e in &ahead {
                let n = |k: &str| e[k].as_f64().map_or("-".to_string(), |x| format!("{x:.1}"));
                let _ = writeln!(
                    out,
                    "  wave {} at {}: fleet {}, estimate {} left, looks {}",
                    e["wave"],
                    n("swarm"),
                    n("fleet"),
                    n("left"),
                    e["looks"].as_str().unwrap_or("-"),
                );
            }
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
