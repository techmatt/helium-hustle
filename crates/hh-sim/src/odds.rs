//! `hh-sim odds` (278): an arrival wave's win rate against its strength ratio, the battle
//! summary's (docs/ui/battle-summary.md), on real starts. `collect` plays
//! skilled careers and keeps every arrival wave each fought (`WaveFight`: its fleet, hulls,
//! strengths, intel's extra units); `read` replays each start with its fleet scaled to a list
//! of target ratios (ships dropped or repeated in the fleet's own order, so its mix and hulls
//! hold), on several battle seeds each (the battle's own spread: no hidden luck since 281),
//! and prints one row a fight: ratio, outcome, wave, the start it came from.
//! `experiments/results/278_balance_battle_spread/` tables and fits them. Every rule is
//! hh-core's.

use std::fmt::Write as _;

use hh_core::battle::{self, BattleStart, Outcome};
use hh_core::state::WaveFight;
use hh_core::view::battle_summary as summarize;
use serde::{Deserialize, Serialize};

use crate::pool::par_map;
use crate::{live, load_config, usage, Fail, BASELINE};

pub const USAGE: &str = "\
  hh-sim odds collect --seeds N [--first-seed S] [--timelines T] [--player P] [--knobs K] [--threads T] [--config F]
                         skilled careers (T timelines each, default 3); prints JSON: every arrival wave fought
  hh-sim odds read --starts FILE [--targets 0.7,0.8,...] [--battles M] [--waves own|all]
                   [--threads T] [--config F]
                         each start's fleet scaled to each target ratio (the summary's), M battle seeds each
                         (default 8; a target of 0: the fleet as it was), at its own wave or every wave; prints CSV: start,seed,timeline,wave,
                         target,ships,ratio,won,ships_left
";

#[derive(Serialize, Deserialize, Clone)]
pub struct Start {
    pub seed: u64,
    pub timeline: u32,
    pub fight: WaveFight,
}

/// A `collect` output, read leniently: a battle start's fields the current `BattleStart`
/// no longer has (281's `fortune`) are dropped, each named once on stderr, so kept starts
/// from an earlier revision still load (`BattleStart` itself refuses unknown fields).
fn read_starts(text: &str) -> Result<Vec<Start>, serde_json::Error> {
    // `endless` (299) serializes only when set: the mock sets it so it counts as known.
    let known =
        serde_json::to_value(BattleStart { endless: true, ..BattleStart::mock(Vec::new(), hh_core::Fx::ONE, 0) })?;
    let known = known.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>()).unwrap_or_default();
    let mut raw: Vec<serde_json::Value> = serde_json::from_str(text)?;
    let mut dropped = std::collections::BTreeSet::new();
    for s in &mut raw {
        if let Some(start) = s.pointer_mut("/fight/start").and_then(|v| v.as_object_mut()) {
            start.retain(|k, _| {
                let keep = known.contains(k);
                if !keep {
                    dropped.insert(k.clone());
                }
                keep
            });
        }
    }
    if !dropped.is_empty() {
        eprintln!("odds read: dropped battle-start fields this revision lacks: {dropped:?}");
    }
    raw.into_iter().map(serde_json::from_value).collect()
}

/// The ships of `s` scaled to `n` (each slot takes the ship at its share of the list), hulls
/// with them.
fn scaled(s: &BattleStart, n: usize) -> BattleStart {
    let m = s.ships.len();
    if m == 0 {
        return s.clone();
    }
    let pick: Vec<usize> = (0..n).map(|i| i * m / n.max(1)).collect();
    BattleStart {
        ships: pick.iter().map(|&i| s.ships[i].clone()).collect(),
        hull: if s.hull.is_empty() { Vec::new() } else { pick.iter().map(|&i| s.hull[i]).collect() },
        ..s.clone()
    }
}

fn mix(seed: u64, a: u64, b: u64) -> u64 {
    u64::from(hh_core::hash::fnv1a64(format!("{seed}:odds:{a}:{b}").as_bytes()) as u32)
}

pub fn run(args: &[String]) -> Result<String, Fail> {
    let Some((sub, rest)) = args.split_first() else { return Ok(USAGE.into()) };
    // Each subcommand refuses the other's options (docs/simulator.md).
    let theirs: &[&str] = match sub.as_str() {
        "collect" => &["--starts", "--targets", "--battles", "--waves"],
        "read" => &["--seeds", "--first-seed", "--timelines", "--player", "--knobs"],
        "help" | "--help" | "-h" => return Ok(USAGE.into()),
        _ => return usage(format!("odds: collect or read, not {sub}")),
    };
    if let Some(a) = rest.iter().find(|a| theirs.contains(&a.as_str())) {
        return usage(format!("odds {sub} doesn't read {a}"));
    }
    let (mut seeds, mut first, mut want, mut threads) = (4u64, 1u64, 3u32, crate::THREADS);
    let (mut player, mut knobs, mut config) = ("skilled".to_string(), String::new(), BASELINE.to_string());
    let (mut starts, mut battles, mut all_waves) = (None, 8u64, false);
    let mut targets: Vec<f64> = vec![0.6, 0.7, 0.8, 0.9, 1.0, 1.1, 1.2, 1.25, 1.3, 1.4, 1.6, 2.0];
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{a} needs a value")));
        let num = |v: String| v.parse::<u64>().map_err(|_| Fail::Usage(format!("{a}: not a number: {v}")));
        match a.as_str() {
            "--seeds" => seeds = num(val()?)?,
            "--first-seed" => first = num(val()?)?,
            "--timelines" => want = num(val()?)? as u32,
            "--threads" => threads = num(val()?)? as usize,
            "--player" => player = val()?,
            "--knobs" => knobs = val()?,
            "--config" => config = val()?,
            "--starts" => starts = Some(val()?),
            "--battles" => battles = num(val()?)?,
            "--waves" => {
                all_waves = match val()?.as_str() {
                    "all" => true,
                    "own" => false,
                    x => return usage(format!("odds: --waves takes own or all, not {x}")),
                }
            }
            "--targets" => {
                targets = val()?
                    .split(',')
                    .map(|x| x.parse::<f64>().map_err(|_| Fail::Usage(format!("--targets: {x}"))))
                    .collect::<Result<_, _>>()?
            }
            s => return usage(format!("odds: unknown argument {s}")),
        }
    }
    let cfg = load_config(&config)?;
    match sub.as_str() {
        "collect" => {
            let mut spec = live::spec(&player, "none").map_err(Fail::Usage)?;
            crate::agents::add_knobs(&mut spec, &knobs);
            let got = par_map(seeds as usize, threads, |i| {
                crate::timelines::career(&cfg, first + i as u64, &spec, want, 4_000_000)
            });
            let mut out = Vec::new();
            for c in got {
                let c = c.map_err(Fail::Check)?;
                for f in &c.falls {
                    for w in &f.end.battles {
                        out.push(Start { seed: c.seed, timeline: f.end.number, fight: w.clone() });
                    }
                }
            }
            Ok(serde_json::to_string(&out).expect("serializes"))
        }
        "read" => {
            let Some(path) = starts else { return usage("odds read: --starts FILE") };
            let text = std::fs::read_to_string(&path).map_err(|e| Fail::Usage(format!("{path}: {e}")))?;
            let list = read_starts(&text).map_err(|e| Fail::Usage(format!("{path}: {e}")))?;
            let game = hh_core::Rules::new(&cfg).map_err(Fail::Check)?;
            let rules = battle::shipped();
            let waves = rules.cfg.waves.list.len() as u32;
            let mut jobs = Vec::new();
            for (k, s) in list.iter().enumerate() {
                let ws: Vec<u32> = if all_waves { (1..=waves).collect() } else { vec![s.fight.wave] };
                for w in ws {
                    for (ti, &t) in targets.iter().enumerate() {
                        for j in 0..battles {
                            jobs.push((k, w, ti, t, j));
                        }
                    }
                }
            }
            let rows = par_map(jobs.len(), threads, |q| {
                let (k, w, ti, t, j) = jobs[q];
                let s = &list[k];
                let mut f = s.fight.clone();
                f.wave = w;
                f.start.wave = w;
                // The fit measures one wave as it would play in any timeline: timeline 1's
                // repeats of wave 1 (299) are not part of it.
                f.start.endless = false;
                // The ratio at the fleet as it was, then the count that comes nearest `t`.
                let r0 = summarize(&game, &f).ratio.to_f64();
                if r0 <= 0.0 {
                    return None;
                }
                // A target of 0: the fleet as it was.
                let n = if t <= 0.0 {
                    f.start.ships.len().max(1)
                } else {
                    ((f.start.ships.len() as f64) * t / r0).round().max(1.0) as usize
                };
                f.start = scaled(&f.start, n);
                f.start.seed = mix(s.fight.start.seed, (k as u64) << 8 | u64::from(w), (ti as u64) << 16 | j);
                let ratio = summarize(&game, &f).ratio;
                let b = battle::play_out(rules, &f.start).ok()?;
                let won = b.outcome == Some(Outcome::Won);
                Some(format!(
                    "{k},{},{},{w},{t},{n},{:.4},{},{}",
                    s.seed,
                    s.timeline,
                    ratio.to_f64(),
                    u8::from(won),
                    b.survivors().len()
                ))
            });
            let mut out = String::from("start,seed,timeline,wave,target,ships,ratio,won,ships_left\n");
            for r in rows.into_iter().flatten() {
                let _ = writeln!(out, "{r}");
            }
            Ok(out)
        }
        _ => unreachable!("the subcommand was matched above"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A kept start with a field this revision dropped (281's `fortune`) still loads.
    #[test]
    fn a_start_with_a_removed_field_still_loads() {
        let fight = WaveFight {
            wave: 1,
            day: 2,
            start: BattleStart::mock(vec!["corvette".into()], hh_core::Fx::ONE, 3),
            outcome: "won".into(),
            ships_left: 1,
            ticks: 4,
            fingerprint: "x".into(),
            levers: None,
        };
        let mut v = serde_json::to_value(vec![Start { seed: 5, timeline: 1, fight: fight.clone() }]).unwrap();
        v[0]["fight"]["start"]["fortune"] = serde_json::json!("1.1");
        let text = v.to_string();
        assert!(serde_json::from_str::<Vec<Start>>(&text).is_err(), "the strict read refuses it");
        let got = read_starts(&text).unwrap();
        assert_eq!(got[0].fight, fight);
    }
}
