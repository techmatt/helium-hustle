//! `hh-sim late-row` (277): is a late Earth Tech row's building worth buying once reached?
//! The skilled player plays a career from a new game to the first tick of timeline T (an
//! in-memory checkpoint at a realistic timeline start), the row is granted there by the
//! Earth Tech row cheat (an override, as a debug checkpoint's), and the game forks: the
//! same player plays on with the building, and barred from it (`bar`), over a fixed span of
//! played days (or to the timeline's end). Reaching the row is not the question; only
//! whether buying beats barring from there.
//! Every rule is hh-core's; this reads files, plays and prints.

use std::fmt::Write as _;

use hh_core::action::Cheat;
use hh_core::record::Session;
use hh_core::{Action, Fx};

use crate::career::{drive, Watch};
use crate::{agents, live, load_config, usage, Fail, BASELINE};

pub const USAGE: &str = "\
  hh-sim late-row --row ROW --building B [--seed S] [--timeline T] [--days N] [--player P] [--knobs k=v,...] [--config F]
                                                   a late Earth Tech row's building, buying against barring (277): the
                                                   player's career to timeline T's start (default 2), ROW granted there
                                                   by the Earth Tech row cheat, then N played days (default 6000, or the
                                                   timeline's end) with B and with B barred: credits earned, B's copies,
                                                   Earth Tech made and fleet strength at the end of each
";

/// Plays to the first tick of timeline `n`.
struct ToTimeline(u32);

impl Watch for ToTimeline {
    fn tick(&mut self, s: &mut Session) -> Result<(), String> {
        s.advance(1);
        Ok(())
    }
    fn done(&self, s: &Session) -> bool {
        s.state.saga.timeline.as_ref().is_some_and(|t| t.number >= self.0)
    }
}

/// Plays a span within the timeline, counting the building's copies bought.
struct Span {
    timeline: u32,
    building: String,
    had: u32,
    copies: u32,
}

impl Watch for Span {
    fn before(&mut self, p: &mut agents::Player) {
        self.had = p.view().building(&self.building).map_or(0, |b| b.owned);
    }
    fn acted(&mut self, p: &mut agents::Player, _agent: &dyn agents::Agent) {
        let now = p.view().building(&self.building).map_or(0, |b| b.owned);
        self.copies += now.saturating_sub(self.had);
    }
    fn tick(&mut self, s: &mut Session) -> Result<(), String> {
        s.advance(1);
        Ok(())
    }
    fn done(&self, s: &Session) -> bool {
        s.state.saga.timeline.as_ref().is_none_or(|t| t.number != self.timeline)
    }
}

/// One side's result.
struct Side {
    credits: Fx,
    copies: u32,
    earth_tech: Fx,
    strength: Fx,
    days: u64,
}

fn side(s: &Session, spec: &str, seed: u64, building: &str, days: u64) -> Result<Side, String> {
    let mut s = s.fork();
    let number = s.state.saga.timeline.as_ref().map_or(0, |t| t.number);
    let start = (
        s.state.tick,
        s.state.saga.timeline.as_ref().map_or(Fx::ZERO, |t| t.credits_earned),
        s.state.saga.timeline.as_ref().map_or(Fx::ZERO, |t| t.earth_tech_made),
    );
    let mut agent = agents::build(spec, seed)?;
    let mut w = Span { timeline: number, building: building.to_string(), had: 0, copies: 0 };
    drive(&mut s, agent.as_mut(), days, &mut w)?;
    // The timeline's own numbers while it runs; its record once it has fallen.
    let (credits, made) = match s.state.saga.timeline.as_ref().filter(|t| t.number == number) {
        Some(t) => (t.credits_earned, t.earth_tech_made),
        None => s.state.saga.history.last().map_or((Fx::ZERO, Fx::ZERO), |e| (e.credits_earned, e.earth_tech_made)),
    };
    Ok(Side {
        credits: credits - start.1,
        copies: w.copies,
        earth_tech: made - start.2,
        strength: hh_core::modules::scouts::fleet_strength(&s.rules, &s.state),
        days: s.state.tick - start.0,
    })
}

pub fn run(args: &[String]) -> Result<String, Fail> {
    let (mut seed, mut timeline, mut days) = (1u64, 2u32, 6000u64);
    let (mut row, mut building, mut player, mut knobs) = (None, None, "skilled".to_string(), None);
    let mut config = BASELINE.to_string();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{a} needs a value")));
        let num = |v: String| v.parse::<u64>().map_err(|_| Fail::Usage(format!("{a}: not a number: {v}")));
        match a.as_str() {
            "--seed" => seed = num(val()?)?,
            "--timeline" => timeline = num(val()?)? as u32,
            "--days" => days = num(val()?)?,
            "--row" => row = Some(val()?),
            "--building" => building = Some(val()?),
            "--player" => player = val()?,
            "--knobs" => knobs = Some(val()?),
            "--config" => config = val()?,
            "help" | "--help" => return Ok(USAGE.into()),
            s => return usage(format!("late-row: unknown argument {s}")),
        }
    }
    let (Some(row), Some(building)) = (row, building) else { return usage("late-row needs --row and --building") };
    let c = hh_core::content::content();
    if c.earth_tech_any(&row).is_none() {
        return usage(format!("late-row: no Earth Tech row {row}"));
    }
    let Some(index) = c.buildings.iter().position(|b| b.id == building) else {
        return usage(format!("late-row: no building {building}"));
    };
    let config = load_config(&config)?;
    let mut spec = live::spec(&player, "none").map_err(Fail::Usage)?;
    if let Some(k) = knobs.filter(|k| !k.is_empty()) {
        spec.push(if spec.contains(':') { ',' } else { ':' });
        spec.push_str(&k);
    }
    let barred = format!("{spec}{}bar={}", if spec.contains(':') { ',' } else { ':' }, index + 1);
    let fail = |e: String| Fail::Check(e);
    let mut s = Session::new(&config, seed, None).map_err(fail)?;
    let mut agent = agents::build(&spec, seed).map_err(Fail::Usage)?;
    drive(&mut s, agent.as_mut(), 400_000, &mut ToTimeline(timeline)).map_err(fail)?;
    if !ToTimeline(timeline).done(&s) {
        return Err(Fail::Check(format!("the career never reached timeline {timeline}")));
    }
    s.apply(&Action::Cheat { cheat: Cheat::EarthTechRow { upgrade: row.clone() } }).map_err(fail)?;
    let with = side(&s, &spec, seed, &building, days).map_err(fail)?;
    let without = side(&s, &barred, seed, &building, days).map_err(fail)?;
    let mut t = String::new();
    let _ = writeln!(t, "seed {seed}, timeline {timeline} from tick {}, {row} granted; {spec}", s.state.tick);
    for (name, x) in [("buys", &with), ("barred", &without)] {
        let _ = writeln!(
            t,
            "{name:>6}: {} days, credits {}, {building} x{}, earth tech made {}, fleet strength {}",
            x.days,
            x.credits.floor_int(),
            x.copies,
            x.earth_tech.floor_int(),
            x.strength.floor_int()
        );
    }
    let gain =
        if without.credits > Fx::ZERO { (with.credits.to_f64() / without.credits.to_f64() - 1.0) * 100.0 } else { 0.0 };
    let _ = writeln!(t, "buying against barring: credits {gain:+.1}%");
    Ok(t)
}
