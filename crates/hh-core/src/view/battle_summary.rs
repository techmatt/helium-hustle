//! The battle summary after an arrival wave (273; docs/ui/battle-summary.md):
//! each side's combined strength as the wave began, the multipliers behind it and, for a
//! loss, the likely cause. Display only: it reads a fight's record (`WaveFight`, its
//! `BattleStart`) with the fleet-strength estimate of docs/rules/arrival.md (*Fleet
//! strength*), and decides nothing.
//!
//! Earth's strength is `Σ s · √q`, times its combat strength: `s` a ship's
//! [`battle::unit_strength`] and `q` the share of its full hull it began with (a unit's
//! strength is `√(hull × fire)`, so a hull at `q` gives `√q` of it). The swarm's is its wave's
//! units and intel's extra ones, times the wave's threat and the swarm's strength. The ratio of the two splits
//! into four factors whose product it is (`gaps`); for a loss with Earth behind, the
//! smallest below 1 is its likely cause.

use serde::Serialize;
use std::collections::BTreeMap;

use crate::battle;
use crate::fx::Fx;
use crate::modules::scouts;
use crate::rules::Rules;
use crate::state::WaveFight;

#[derive(Debug, Clone, Serialize)]
pub struct BattleSummary {
    /// The fight it sums up (1-based wave, calendar day) and its outcome.
    pub wave: u32,
    pub day: u64,
    pub outcome: String,
    pub earth: EarthSide,
    pub swarm: SwarmSide,
    /// Earth's strength over the swarm's (0 when the swarm's is 0).
    pub ratio: Fx,
    /// The ratio's factors, ours over theirs, in a fixed order (`numbers`, `hull`,
    /// `strength`, `intel_units`); their product is `ratio`, up to rounding.
    pub gaps: Vec<Gap>,
    /// A loss's likely cause: with Earth behind on the estimate (`ratio` under 1), the key
    /// of the smallest factor below 1; otherwise `estimate` (ahead and lost: the odds left
    /// that chance, and the mix, counters and reach the estimate leaves out count too).
    /// `None` for a wave won.
    pub cause: Option<String>,
    /// The odds a fight at `ratio` is won (278, `arrival::win_odds`): the battle's own
    /// measured spread (281).
    pub odds: Fx,
    /// Earth's production-side levers as the fight began (278): `alert_level`,
    /// `shipyard_output`, `ship_tech`, each now and the most this timeline could reach
    /// (empty for a record from before 278).
    pub levers: Vec<Lever>,
    /// After a loss, the lever to build (278): for too few ships the alert level or shipyard
    /// output, for strength ship tech, whichever has the most headroom (most over now) of at
    /// least 5%; for any other cause, and failing those, the one of the three with the most.
    /// `None` for a win, a record from before 278, or no lever with room.
    pub build: Option<String>,
}

/// One production-side lever (278): now and the most this timeline could reach.
#[derive(Debug, Clone, Serialize)]
pub struct Lever {
    pub key: String,
    pub now: Fx,
    pub most: Fx,
}

impl Lever {
    /// How much it could still rise: most over now (1 when it can't; a lever at 0 with room,
    /// the shipyards idle, has the most there is).
    pub fn headroom(&self) -> Fx {
        if self.most <= self.now {
            Fx::ONE
        } else if self.now <= Fx::ZERO {
            Fx::MAX
        } else {
            self.most / self.now
        }
    }
}

/// The least headroom a lever needs to be named what to build: 5% (`LEVER_MIN`).
fn lever_min() -> Fx {
    Fx::ONE.mul_ratio(105, 100)
}

#[derive(Debug, Clone, Serialize)]
pub struct EarthSide {
    /// Combined strength as the wave began (hull carried in, combat strength included).
    pub strength: Fx,
    pub ships: u32,
    /// Ships by type id, alphabetical.
    pub by_type: BTreeMap<String, u32>,
    /// The ships' summed unit strength at full hull, before any multiplier.
    pub base: Fx,
    /// The hull carried in: the strength the ships began with over theirs at full hull.
    pub hull_share: Fx,
    /// Combat strength: the battle config's times Earth ship tech.
    pub combat_strength: Fx,
    pub config_strength: Fx,
    pub ship_tech: Fx,
}

#[derive(Debug, Clone, Serialize)]
pub struct SwarmSide {
    /// Combined strength as the wave began (intel's strength included).
    pub strength: Fx,
    pub units: u32,
    /// Units by type id, alphabetical, intel's extra ones included.
    pub by_type: BTreeMap<String, u32>,
    /// The wave's own units' summed unit strength, and intel's extra units' (count and
    /// strength), before intel's strength.
    pub base: Fx,
    pub extra_units: u32,
    pub extra: Fx,
    /// The wave's threat (278, `battle::wave_threat`): `base` and `extra` include it, and
    /// the waves' `swarm_scale` (327).
    pub threat: Fx,
    /// The waves' `swarm_scale` the units' line counts (327; 1 for a record from before it):
    /// its own row under the units, as the threat's (329: "41 units 190, threat ×0.7" didn't
    /// multiply up).
    pub scale: Fx,
    /// The swarm's strength from intel (the start's over `swarm_scale`), and the intel rank
    /// that gives it (`None` if no rank does, a record from other rules, or a rank
    /// multiplier of 1 makes them all alike).
    pub swarm_strength: Fx,
    pub intel_rank: Option<u32>,
}

/// One factor of the strength ratio: Earth's side of it, the swarm's, and ours over theirs.
#[derive(Debug, Clone, Serialize)]
pub struct Gap {
    pub key: String,
    pub ours: Fx,
    pub theirs: Fx,
    pub ratio: Fx,
}

fn ratio(a: Fx, b: Fx) -> Fx {
    if b <= Fx::ZERO {
        Fx::ZERO
    } else {
        a / b
    }
}

/// The summary of one wave fought, from its record alone.
pub fn summarize(r: &Rules, f: &WaveFight) -> BattleSummary {
    let rules = battle::shipped();
    let s = &f.start;
    let cs = s.combat_strength;
    // Earth: each ship's strength at full hull, and at the hull it began with.
    let mut by_type: BTreeMap<String, u32> = BTreeMap::new();
    let (mut base, mut began) = (Fx::ZERO, Fx::ZERO);
    for (i, kind) in s.ships.iter().enumerate() {
        *by_type.entry(kind.clone()).or_insert(0) += 1;
        let u = battle::unit_strength(rules, kind);
        let full = battle::full_hull(rules, kind, cs);
        let q = match s.hull.get(i) {
            Some(&h) if full > Fx::ZERO => ratio(h, full).min(Fx::ONE).max(Fx::ZERO),
            _ => Fx::ONE,
        };
        base += u;
        began += u * q.root();
    }
    let config_strength = rules.cfg.warships.combat_strength;
    let earth = EarthSide {
        // Unrounded (281: at the rescaled estimate's small numbers a whole would move the
        // ratio); the UI rounds what it shows.
        strength: began * cs,
        ships: s.ships.len() as u32,
        by_type,
        base,
        hull_share: if base > Fx::ZERO { ratio(began, base) } else { Fx::ONE },
        combat_strength: cs,
        config_strength,
        ship_tech: ratio(cs, config_strength),
    };
    // The swarm: the wave's own units, then intel's extra ones.
    let mut units: BTreeMap<String, u32> = BTreeMap::new();
    let sum = |list: &[battle::config::WaveUnits], units: &mut BTreeMap<String, u32>| {
        list.iter().fold((Fx::ZERO, 0u32), |(x, n), u| {
            *units.entry(u.unit.clone()).or_insert(0) += u.count;
            (x + battle::unit_strength(rules, &u.unit).mul_int(i64::from(u.count)), n + u.count)
        })
    };
    let own = f.wave.checked_sub(1).and_then(|i| rules.cfg.waves.list.get(i as usize));
    let threat = battle::wave_threat(rules, f.wave as usize);
    let (wave_base, wave_n) = own.map_or((Fx::ZERO, 0), |w| sum(&w.units, &mut units));
    let (extra, extra_n) = sum(&s.extra, &mut units);
    let ss = s.swarm_strength;
    // A rank multiplier of 1 gives every rank the same strength: no rank to read back.
    // Above 1 the strength rises with the rank (to `Fx::MAX`), so the walk ends at the
    // first rank at or past the record's.
    let walk = |of: &dyn Fn(u32) -> Fx| {
        (0..u32::MAX).map(|k| (k, of(k))).find(|&(_, x)| x >= ss).filter(|&(_, x)| x == ss).map(|(k, _)| k)
    };
    // 327: the start's strength is the waves' `swarm_scale` times intel's; a record from
    // before the scale (a save of revision 121 or older) holds intel's alone, scale 1.
    let (intel_rank, scale) = if scouts::strength(r, 1) == scouts::strength(r, 0) {
        (None, rules.cfg.waves.swarm_scale)
    } else if let Some(k) = walk(&|k| scouts::arrival_strength(r, k)) {
        (Some(k), rules.cfg.waves.swarm_scale)
    } else {
        let k = walk(&|k| scouts::strength(r, k));
        (k, if k.is_some() { Fx::ONE } else { rules.cfg.waves.swarm_scale })
    };
    // The scale counts with the wave's units (its size, which only more ships answer),
    // intel's part as the strength factor, as before the scale.
    let intel = intel_rank.map_or_else(|| ss / scale, |k| scouts::strength(r, k));
    let (wave_base, extra) = (wave_base * threat * scale, extra * threat * scale);
    let swarm = SwarmSide {
        strength: (wave_base + extra) * intel,
        units: wave_n + extra_n,
        by_type: units,
        base: wave_base,
        extra_units: extra_n,
        extra,
        threat,
        scale,
        swarm_strength: intel,
        intel_rank,
    };
    let gaps = vec![
        Gap { key: "numbers".into(), ours: base, theirs: wave_base, ratio: ratio(base, wave_base) },
        Gap { key: "hull".into(), ours: earth.hull_share, theirs: Fx::ONE, ratio: earth.hull_share },
        Gap { key: "strength".into(), ours: cs, theirs: intel, ratio: ratio(cs, intel) },
        Gap {
            key: "intel_units".into(),
            ours: wave_base,
            theirs: wave_base + extra,
            ratio: ratio(wave_base, wave_base + extra),
        },
    ];
    let overall = ratio(earth.strength, swarm.strength);
    // A loss with Earth not behind on the estimate is the estimate's blind spot, whatever
    // factor fell short; behind, the smallest factor below 1 is the largest gap.
    let cause = (f.outcome != "won").then(|| {
        if overall >= Fx::ONE {
            return "estimate".to_string();
        }
        gaps.iter()
            .filter(|g| g.ratio < Fx::ONE)
            .min_by_key(|g| g.ratio)
            .map_or_else(|| "estimate".to_string(), |g| g.key.clone())
    });
    let levers: Vec<Lever> = f
        .levers
        .as_ref()
        .map(|l| {
            vec![
                Lever { key: "alert_level".into(), now: l.alert_fill, most: Fx::ONE.max(l.alert_fill) },
                Lever { key: "shipyard_output".into(), now: l.shipyard, most: l.shipyard_most },
                Lever { key: "ship_tech".into(), now: l.ship_tech, most: l.ship_tech_most },
            ]
        })
        .unwrap_or_default();
    let build = cause.as_deref().and_then(|c| build_lever(c, &levers));
    BattleSummary {
        wave: f.wave,
        day: f.day,
        outcome: f.outcome.clone(),
        ratio: overall,
        odds: crate::modules::arrival::win_odds(r, overall),
        earth,
        swarm,
        gaps,
        cause,
        levers,
        build,
    }
}

/// The lever to build after a loss whose cause is `cause` (278, [`BattleSummary::build`]).
fn build_lever(cause: &str, levers: &[Lever]) -> Option<String> {
    let family: &[&str] = match cause {
        "numbers" => &["alert_level", "shipyard_output"],
        "strength" => &["ship_tech"],
        _ => &[],
    };
    let best = |keys: &[&str]| {
        levers
            .iter()
            .filter(|l| keys.contains(&l.key.as_str()) && l.headroom() >= lever_min())
            .max_by_key(|l| l.headroom())
            .map(|l| l.key.clone())
    };
    best(family).or_else(|| best(&["alert_level", "shipyard_output", "ship_tech"]))
}
