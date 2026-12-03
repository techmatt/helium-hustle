//! `hh-sim timelines`: a career through Act 2's timelines (216). A live player (the
//! debug autoplayer's, `live::spec`) plays from a new game until N timelines have
//! ended; each fall prints its calendar, its runs, its records' measures, the
//! battle at its arrival (played natively from `configs/battle.json`'s arrival
//! placeholders and the fall's seed) and the timeline records passed down.
//! Every rule is hh-core's; this reads files, plays and prints.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use hh_core::battle::fleet::arrival_start;
use hh_core::battle::{play, Rules as BattleRules};
use hh_core::record::Session;
use hh_core::state::TimelineEnd;
use hh_core::Fx;
use serde::Serialize;

use crate::career::{drive, Watch};
use crate::{agents, live, load_config, read, usage, Fail, BASELINE};

pub const USAGE: &str = "\
  hh-sim timelines [--seed S] [--timelines N] [--player casual|medium|skilled] [--ideology AXIS|none]
                   [--max-ticks T] [--config F] [--battle F] [--json]
                                                   a career from a new game through N timelines (default 3): each fall's
                                                   calendar, runs, credits, investment, arrival battle and the records after
";

/// One fall, as the command prints it.
#[derive(Debug, Clone, Serialize)]
pub struct Fall {
    pub end: TimelineEnd,
    /// The year the timeline's calendar started.
    pub from_year: i64,
    /// Runs played in the timeline (retirements + the run the fall ended).
    pub runs: u32,
    /// Career ticks the timeline took (gaps aren't ticks).
    pub ticks: u64,
    pub battle: Option<BattleSummary>,
    /// The credit multiplier and each axis's record rank after the fall.
    pub credit_mult: Fx,
    pub ranks: BTreeMap<String, i64>,
    /// The Cortex (223): the most talent points spent at once in the timeline, and its
    /// retirements with a setup held: how many kept setup and Insight, and how many didn't.
    pub cortex: CortexRead,
}

/// What a timeline did with the Cortex (`hh-sim timelines`, 223).
#[derive(Debug, Clone, Default, Serialize)]
pub struct CortexRead {
    pub peak_spent: u32,
    pub retirements_kept: u32,
    pub retirements_lost: u32,
    /// After the fall: whether the setup was empty, the next timeline's starting Insight,
    /// and `timeline_carry` × the Insight record it should be.
    pub wiped: bool,
    pub start_insight: Fx,
    pub carry_due: Fx,
}

#[derive(Debug, Clone, Serialize)]
pub struct BattleSummary {
    pub outcome: String,
    pub wave: u32,
    pub ships_start: u32,
    pub ships_left: u32,
    pub ticks: u64,
    pub fingerprint: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Career {
    pub seed: u64,
    pub agent: String,
    pub falls: Vec<Fall>,
    /// The tick and timeline the calendar first read 2140 (the forum's year), if it did.
    pub year_2140: Option<(u64, u32)>,
    pub ticks: u64,
    pub wall_s: f64,
}

struct Falls<'a> {
    want: u32,
    battle: &'a BattleRules,
    falls: Vec<Fall>,
    from_year: i64,
    started_tick: u64,
    /// The career's retirements when this timeline started (timeline 1: at the reveal).
    retirements: u32,
    year_2140: Option<(u64, u32)>,
    cortex: CortexRead,
    /// The last tick's end: timelines ended, retirements, the Cortex setup and Insight (a
    /// voluntary retirement is an action between ticks, so it shows at the next tick's start).
    last: (u32, u32, hh_core::state::CortexSetup, Fx),
}

impl Falls<'_> {
    /// Counts a retirement since `before` (same timeline) that held a setup: kept (every
    /// rank still held, picks and theorems too, and no Insight lost: points the player
    /// spent in the same look may add to it) or lost.
    fn retired(&mut self, before: &(u32, u32, hh_core::state::CortexSetup, Fx), g: &hh_core::GameState) {
        let (ended, retirements, setup, insight) = before;
        if g.saga.ended == *ended && g.career.retirements > *retirements && !setup.is_empty() {
            let now = &g.career.cortex;
            let ranks = setup.ranks.iter().all(|(id, k)| now.ranks.get(id).is_some_and(|n| n >= k));
            let picks = setup.picks.iter().all(|(id, p)| now.picks.get(id) == Some(p));
            if ranks && picks && setup.theorems.is_subset(&now.theorems) && g.amount(hh_core::modules::cortex::INSIGHT) >= *insight {
                self.cortex.retirements_kept += 1;
            } else {
                self.cortex.retirements_lost += 1;
            }
        }
    }
}

fn snapshot(g: &hh_core::GameState) -> (u32, u32, hh_core::state::CortexSetup, Fx) {
    (g.saga.ended, g.career.retirements, g.career.cortex.clone(), g.amount(hh_core::modules::cortex::INSIGHT))
}

impl Watch for Falls<'_> {
    fn tick(&mut self, s: &mut Session) -> Result<(), String> {
        let ended = s.state.saga.ended;
        let retirements = s.state.career.retirements;
        let had = s.state.saga.timeline.is_some();
        let last = std::mem::replace(&mut self.last, snapshot(&s.state));
        self.retired(&last, &s.state);
        let before = snapshot(&s.state);
        s.advance(1);
        self.retired(&before, &s.state);
        self.last = snapshot(&s.state);
        let r = &s.rules;
        let g = &s.state;
        let cx = &mut self.cortex;
        cx.peak_spent = cx.peak_spent.max(hh_core::modules::cortex::spent(&g.career.cortex));
        // Timeline 1 starts at the reveal (Act 2's year), not with Act 1.
        if !had && self.falls.is_empty() {
            if let Some(y) = hh_core::modules::timeline::year(r, g) {
                (self.from_year, self.started_tick, self.retirements) = (y, g.tick, g.career.retirements);
            }
        }
        if self.year_2140.is_none() {
            if let (Some(y), Some(t)) = (hh_core::modules::timeline::year(r, g), g.saga.timeline.as_ref()) {
                if y >= 2140 {
                    self.year_2140 = Some((g.tick, t.number));
                }
            }
        }
        if g.saga.ended > ended {
            let end = g.saga.history.last().cloned().expect("a fall is recorded");
            let v = r.view(g).saga;
            let battle = match end.battle_seed {
                Some(seed) => {
                    let start = arrival_start(&self.battle.cfg, end.year, v.days_per_year, seed.into())?;
                    let res = play(self.battle, &start)?;
                    Some(BattleSummary {
                        outcome: res.outcome.clone(),
                        wave: res.wave,
                        ships_start: res.ships_start,
                        ships_left: res.ships_left,
                        ticks: res.ticks,
                        fingerprint: res.fingerprint.clone(),
                    })
                }
                None => None,
            };
            let rec = hh_core::modules::timeline::records(g);
            let ranks = hh_core::content::AXES
                .iter()
                .map(|&a| {
                    let v = rec.invested.get(a).copied().unwrap_or(Fx::ZERO);
                    (a.to_string(), hh_core::modules::timeline::record_rank_for(r, v))
                })
                .collect();
            self.falls.push(Fall {
                end,
                from_year: self.from_year,
                runs: retirements - self.retirements + 1,
                ticks: g.tick - self.started_tick,
                battle,
                credit_mult: hh_core::modules::timeline::credit_mult(r, g),
                ranks,
                cortex: CortexRead {
                    wiped: g.career.cortex.is_empty(),
                    start_insight: g.amount(hh_core::modules::cortex::INSIGHT),
                    carry_due: hh_core::modules::cortex::carry_due(r, g),
                    ..std::mem::take(&mut self.cortex)
                },
            });
            self.from_year = v.year.unwrap_or(v.start_year);
            self.started_tick = g.tick;
            self.retirements = 0;
        }
        Ok(())
    }
    fn done(&self, s: &Session) -> bool {
        s.state.saga.ended >= self.want
    }
}

/// Plays one career through `want` timelines.
pub fn career(config: &hh_core::Config, battle: &BattleRules, seed: u64, spec: &str, want: u32, max_ticks: u64) -> Result<Career, String> {
    #[cfg(not(target_arch = "wasm32"))]
    let start = std::time::Instant::now();
    let mut s = Session::new(config, seed, None)?;
    let mut agent = agents::build(spec, seed)?;
    let mut w = Falls {
        want,
        battle,
        falls: Vec::new(),
        from_year: s.rules.view(&s.state).saga.start_year,
        started_tick: 0,
        retirements: 0,
        year_2140: None,
        cortex: CortexRead::default(),
        last: (0, 0, Default::default(), Fx::ZERO),
    };
    drive(&mut s, agent.as_mut(), max_ticks, &mut w)?;
    #[cfg(not(target_arch = "wasm32"))]
    let wall_s = start.elapsed().as_secs_f64();
    #[cfg(target_arch = "wasm32")]
    let wall_s = 0.0;
    Ok(Career { seed, agent: spec.into(), falls: w.falls, year_2140: w.year_2140, ticks: s.state.tick, wall_s })
}

pub fn run(args: &[String]) -> Result<String, Fail> {
    let (mut seed, mut want, mut max_ticks) = (1u64, 3u32, 2_000_000u64);
    let (mut player, mut ideology) = ("skilled".to_string(), "none".to_string());
    let (mut config, mut battle_path, mut json) = (BASELINE.to_string(), crate::battle::BATTLE_CONFIG.to_string(), false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{a} needs a value")));
        let num = |v: String| v.parse::<u64>().map_err(|_| Fail::Usage(format!("{a}: not a number: {v}")));
        match a.as_str() {
            "--seed" => seed = num(val()?)?,
            "--timelines" => want = num(val()?)? as u32,
            "--max-ticks" => max_ticks = num(val()?)?,
            "--player" => player = val()?,
            "--ideology" => ideology = val()?,
            "--config" => config = val()?,
            "--battle" => battle_path = val()?,
            "--json" => json = true,
            "help" | "--help" => return Ok(USAGE.into()),
            s => return usage(format!("timelines: unknown argument {s}")),
        }
    }
    let config = load_config(&config)?;
    let battle = BattleRules::from_json(&read(&battle_path)?).map_err(Fail::Check)?;
    let spec = live::spec(&player, &ideology).map_err(Fail::Usage)?;
    let c = career(&config, &battle, seed, &spec, want, max_ticks).map_err(Fail::Check)?;
    if json {
        return Ok(serde_json::to_string_pretty(&c).expect("serializes"));
    }
    let mut t = String::new();
    let _ = writeln!(t, "seed {} player {} ({}): {} ticks, {:.1}s", c.seed, player, c.agent, c.ticks, c.wall_s);
    match c.year_2140 {
        Some((tick, n)) => {
            let _ = writeln!(t, "the calendar reached 2140 (the forum's year) at tick {tick}, timeline {n}");
        }
        None => {
            let _ = writeln!(t, "the calendar never reached 2140");
        }
    }
    for f in &c.falls {
        let e = &f.end;
        let inv: Vec<String> = e.invested.iter().map(|(a, v)| format!("{a} {}", v.floor_int())).collect();
        let _ = writeln!(
            t,
            "timeline {}: {}-{} ({}), {} runs, {} ticks, {} credits earned, invested [{}]",
            e.number,
            f.from_year,
            e.year,
            e.outcome,
            f.runs,
            f.ticks,
            e.credits_earned.floor_int(),
            inv.join(", ")
        );
        if let Some(b) = &f.battle {
            let _ = writeln!(
                t,
                "  battle at the arrival: {} on wave {}, {} of {} ships left, {} ticks, fingerprint {}",
                b.outcome, b.wave, b.ships_left, b.ships_start, b.ticks, b.fingerprint
            );
        }
        let ranks: Vec<String> = f.ranks.iter().map(|(a, r)| format!("{a} {r}")).collect();
        let _ = writeln!(t, "  records after: credits x{}, ranks [{}]", f.credit_mult, ranks.join(", "));
        let x = &f.cortex;
        let _ = writeln!(
            t,
            "  cortex: Insight {} at the fall, at most {} points spent; retirements with a setup: {} kept it and the Insight, {} didn't; after the fall: setup {}, Insight {} (due {})",
            e.insight,
            x.peak_spent,
            x.retirements_kept,
            x.retirements_lost,
            if x.wiped { "wiped" } else { "kept" },
            x.start_insight,
            x.carry_due
        );
    }
    if (c.falls.len() as u32) < want {
        let _ = writeln!(t, "stopped after {} of {want} timelines (max ticks {max_ticks})", c.falls.len());
    }
    Ok(t)
}
