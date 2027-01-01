//! 310's read for `hh-sim timelines`: a timeline's credits by source, what speculators took
//! from its launches, and what the counters (Arbitrage Engines, Promote) cost.
//!
//! - **Credits by source.** Launches are the runs' trade credits (`RunStats::trade_credits`);
//!   commands, the credits programs made (flow sources `program:*`); the rest (buildings,
//!   projects' sales) is every credit earned less those two.
//! - **The take** (`RunStats::speculator_take`): each launch's pay at its good's demand with
//!   no speculators (`demand::without_speculators`) less what it paid.
//! - **Counter costs.** The engines' energy upkeep (flow source `building:arbitrage_engine`)
//!   and the Promote commands run (`RunStats::promotes`); the engines' purchases are in the
//!   fall's `spent`.
//!
//! A run's stats restart at each run, so each tick adds the rise since the last tick; on the
//! tick a new run or timeline starts, the stats' whole value is new. The old run's last day
//! (the rise on the tick it retired) is not counted: its stats are gone by then.

use std::collections::BTreeMap;

use hh_core::state::GameState;
use hh_core::Fx;
use serde::Serialize;

/// The engines' flow source (hh-core's `building:<id>`).
const ENGINE_SRC: &str = "building:arbitrage_engine";

#[derive(Debug, Clone, Default, Serialize)]
pub struct MarketRead {
    /// Every credit earned, and its launch and command parts.
    pub credits: Fx,
    pub launch_credits: Fx,
    pub command_credits: Fx,
    /// (585) Credits the commands cost, over the whole timeline (`ShipFunding::command_spend` is
    /// its part from the first day a ship class is on sale): what `credits` is gross of.
    pub command_costs: Fx,
    /// The command credits by command (`RunStats::command_credits`), and every other credit
    /// by its flow source (a building `building:<id>`, a project's sale, `launch`, the Mass
    /// Driver...), programs' aside.
    pub by_command: BTreeMap<String, Fx>,
    pub by_source: BTreeMap<String, Fx>,
    /// (576) Times each command ran, by id.
    pub command_runs: BTreeMap<String, u32>,
    /// (576) Launches, and the sums of their goods' levels and demand as they launched.
    pub sales: u32,
    pub sold_level: Fx,
    pub sold_demand: Fx,
    /// Credits speculators took from launches.
    pub take: Fx,
    /// Promote commands run, and the engines' energy upkeep.
    pub promotes: u32,
    pub engine_energy: Fx,
    /// Days, the speculators on every market summed over them (their mean is this over `days`), the most
    /// at once, and the most engines working at once.
    pub days: u32,
    pub speculator_days: u64,
    pub speculators_peak: u32,
    pub engines_peak: u32,
    /// Days with each counter's research done this run: Market Awareness (the engines),
    /// Trade Promotion (Promote) and Speculator Analysis.
    pub research_days: [u32; 3],
    /// Times each was bought (research lasts a run, so each run buys it again).
    pub research_bought: [u32; 3],
    /// (541) Each run's day of its first launch, in run order; none for a run without one. A
    /// timeline that fell ends with the next one's first run, always none.
    pub first_launch: Vec<Option<u64>>,
    /// (601) Each run of the timeline, in order; a run's last day is left out, as above. A timeline that fell ends
    /// with the next one's first day, a run of 1 day here.
    pub runs: Vec<RunRead>,
}

/// One run's play (601).
#[derive(Debug, Clone, Default, Serialize)]
pub struct RunRead {
    pub days: u32,
    pub credits: Fx,
    /// Earth Tech points sent.
    pub earth_tech: Fx,
    pub dreams: u32,
    /// (657) Theorizes, the other boredom tool that is a command.
    pub theorizes: u32,
    /// (657) The most Meditation Gardens owned at once.
    pub gardens: u32,
    pub introspects: u32,
    pub promotes: u32,
    /// The most Arbitrage Engines working at once.
    pub engines: u32,
}

/// The research [`MarketRead::research_days`] counts.
const RESEARCH: [&str; 3] = ["market_awareness", "trade_promotion", "speculator_analysis"];

/// The last tick's run stats, to take each tick's rise from.
#[derive(Default)]
pub struct Tracker {
    read: MarketRead,
    last: (Fx, Fx, Fx, u32),
    /// The timeline's Earth Tech sent, at the last tick.
    sent: Fx,
    /// The run and timeline (none: before the first) at the last tick.
    run: Option<(u32, Option<u32>)>,
    /// Each of [`RESEARCH`] held at the last tick.
    had: [bool; 3],
    /// The run's command credits at the last tick.
    commands: BTreeMap<String, Fx>,
}

/// A stat's rise since the last tick: its whole value in a new run (or a fall from the last).
fn rise<T: PartialOrd + std::ops::Sub<Output = T> + Copy>(now: T, last: T, new_run: bool) -> T {
    if !new_run && now >= last {
        now - last
    } else {
        now
    }
}

impl Tracker {
    /// After a tick: its credits, take, Promotes and the engines' upkeep. `counted`: the tick
    /// is in a timeline the read counts (else only the stats are noted).
    pub fn day(&mut self, g: &GameState, counted: bool) {
        let s = &g.run.stats;
        let now = (s.credits_earned, s.trade_credits, s.speculator_take, s.promotes);
        let (c, l, t, p) = self.last;
        self.last = now;
        let sent = g.saga.timeline.as_ref().map_or(Fx::ZERO, |t| t.earth_tech_made);
        let was_sent = std::mem::replace(&mut self.sent, sent);
        let run = (g.career.run_number, g.saga.timeline.as_ref().map(|t| t.number));
        let new_run = self.run.replace(run).is_some_and(|was| was != run);
        let r = &mut self.read;
        // A counted tick adds each command's rise (its entry made at the first, a rise or not).
        let mut add = |id: &String, v: Fx, was: Fx| {
            if counted {
                let d = rise(v, was, new_run);
                match r.by_command.get_mut(id) {
                    Some(e) => *e += d,
                    None => {
                        r.by_command.insert(id.clone(), d);
                    }
                }
            }
        };
        // The same commands as the last tick (most ticks): the values written over, no copy.
        if self.commands.len() == s.command_credits.len() && self.commands.keys().eq(s.command_credits.keys()) {
            for ((id, v), was) in s.command_credits.iter().zip(self.commands.values_mut()) {
                add(id, *v, *was);
                *was = *v;
            }
        } else {
            let last = std::mem::replace(&mut self.commands, s.command_credits.clone());
            for (id, v) in &s.command_credits {
                add(id, *v, last.get(id).copied().unwrap_or(Fx::ZERO));
            }
        }
        if !counted {
            return;
        }
        if new_run || r.first_launch.is_empty() {
            r.first_launch.push(None);
        }
        if let Some(day) = r.first_launch.last_mut().filter(|d| d.is_none() && s.shipments > 0) {
            *day = Some(g.run.day);
        }
        if new_run || r.runs.is_empty() {
            r.runs.push(RunRead::default());
        }
        if let Some(x) = r.runs.last_mut() {
            let ran = |id: &str| g.run.today.ran.0.iter().filter(|c| c.as_str() == id).count() as u32;
            x.days += 1;
            x.credits += rise(now.0, c, new_run);
            x.earth_tech += rise(sent, was_sent, false);
            x.dreams += ran("dream");
            x.theorizes += ran("theorize");
            x.gardens = x.gardens.max(g.run.buildings.get("meditation_garden").map_or(0, |b| b.owned));
            x.introspects += ran("introspect");
            x.promotes += rise(now.3, p, new_run);
            x.engines = x.engines.max(g.working("arbitrage_engine"));
        }
        r.credits += rise(now.0, c, new_run);
        r.launch_credits += rise(now.1, l, new_run);
        r.take += rise(now.2, t, new_run);
        r.promotes += rise(now.3, p, new_run);
        for &(level, demand) in &g.run.today.sold_at.0 {
            r.sales += 1;
            r.sold_level += level;
            r.sold_demand += demand;
        }
        for id in &g.run.today.ran.0 {
            match r.command_runs.get_mut(id) {
                Some(n) => *n += 1,
                None => {
                    r.command_runs.insert(id.clone(), 1);
                }
            }
        }
        if let Some(by) = g.run.today.flows.get("credits") {
            // 594: flows show credits before ATLAS's Land tax. The commands' go in net; the rest's
            // tax is an entry of its own.
            use hh_core::modules::atlas;
            let kept = atlas::credit_factor(g);
            let mut taxed = by.get(atlas::TAX_SOURCE).map_or(Fx::ZERO, |f| f.consumed);
            for (src, f) in by {
                if src.starts_with("program:") {
                    r.command_credits += f.produced * kept;
                    taxed -= f.produced - f.produced * kept;
                    r.command_costs += f.consumed;
                } else if f.produced > Fx::ZERO {
                    *r.by_source.entry(src.clone()).or_default() += f.produced;
                }
            }
            if taxed > Fx::ZERO {
                *r.by_source.entry(atlas::TAX_SOURCE.into()).or_default() += Fx::ZERO - taxed;
            }
        }
        if let Some(f) = g.run.today.flows.get("energy").and_then(|by| by.get(ENGINE_SRC)) {
            r.engine_energy += f.consumed;
        }
        let crowds = g.run.markets.values().fold(Fx::ZERO, |a, m| a.saturating_add(m.speculators));
        let n = u32::try_from(crowds.floor_int()).unwrap_or(u32::MAX);
        r.days += 1;
        r.speculator_days += u64::from(n);
        r.speculators_peak = r.speculators_peak.max(n);
        r.engines_peak = r.engines_peak.max(g.working("arbitrage_engine"));
        for (i, id) in RESEARCH.iter().enumerate() {
            let has = g.run.research.contains(*id);
            r.research_days[i] += u32::from(has);
            r.research_bought[i] += u32::from(has && !self.had[i]);
            self.had[i] = has;
        }
    }

    /// The timeline's read so far, cleared for the next.
    pub fn take(&mut self) -> MarketRead {
        std::mem::take(&mut self.read)
    }

    /// Drops what was read so far (timeline 1 starts at the reveal).
    pub fn clear(&mut self) {
        self.read = MarketRead::default();
    }
}
