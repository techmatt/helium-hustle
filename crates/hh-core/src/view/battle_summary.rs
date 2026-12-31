//! The battle summary after an arrival wave (273, in points since 528; docs/ui/battle-summary.md):
//! each side's strength as the wave began (and the swarm's reinforcements, 605), as rows of whole points that add up to it, and for a
//! loss why it was lost and what would have helped, in the same points. Display only: it reads a
//! fight's record (`WaveFight`, its `BattleStart`) with the fleet-strength estimate of
//! docs/rules/arrival.md (*Fleet strength*), and decides nothing but `achievements::wave_ratio`'s ratio.
//!
//! Earth's strength is its ships' `s · √q` combined over the three colors (555, `battle::Mix`), times
//! its combat strength: `s` a ship's [`battle::unit_strength`] and `q` the share of its full hull it began with (a unit's
//! strength is `√(hull × fire)`, so a hull at `q` gives `√q` of it). The swarm's is its wave's
//! units, times the wave's threat, the waves' `swarm_scale` and intel's
//! strength. Each multiplier's row is what it adds to the rows above it.

use serde::Serialize;
use std::collections::BTreeMap;

use crate::battle;
use crate::fx::Fx;
use crate::modules::scouts;
use crate::rules::Rules;
use crate::state::{FightLevers, WaveFight};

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
    /// The strength the fleet was expected to have left (555, `arrival::strength_left`), and how the
    /// wave looked; `None` for timeline 1's second wave, which no fleet beats (299, 625).
    pub left: Fx,
    pub looks: Option<crate::modules::arrival::Looks>,
    /// Why a loss was lost (528), by what decided it: `chance` (ahead, and lost), `intel` (even or
    /// ahead without it), `hull` (even or ahead at full hull), `mix` (even or ahead with an even
    /// mix of colors), or `few`. With several deciding, the one worth the most points.
    /// `reinforcements` when the wave came again before the fleet was gone (605; timeline 1's
    /// second wave only). `None` for a wave won.
    pub why: Option<&'static str>,
    /// `intel`'s sentence: without it the wave would have been about even (within 5%), not weaker.
    pub even_without_intel: bool,
    /// Points Earth was short of an even fight, as the totals read (0 when it wasn't).
    pub short: i64,
    /// What would have helped after a loss (528), most points first; empty for a wave won, and for
    /// timeline 1's second, where nothing would.
    pub helps: Vec<Help>,
    /// The credits still held as the wave began, after a loss, when they would have covered
    /// at least the credits of the cheapest ship open to the player.
    pub unspent: Option<Fx>,
}

/// One row of a side's column: whole points, each column's rows adding up to its `total`. Never 0.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Row {
    pub key: &'static str,
    pub points: i64,
}

/// Something that would have given Earth more points, or the swarm fewer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Help {
    /// `ships`, `mix`, `intel`, `ship_tech`, `shipyard_output` or `alert_level`.
    pub key: &'static str,
    /// For `ships` what `count` more add; for `mix` what the mix took; for `intel` what it added;
    /// for the rest the most the
    /// timeline could still have added.
    pub points: i64,
    /// `ships`: how many like the fleet's average would have made it even (1 when it was ahead).
    pub count: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct EarthSide {
    /// Combined strength as the wave began (hull carried in, combat strength included).
    pub strength: Fx,
    /// It as shown, and its rows: `ships` (at full hull), `hull` (lost before the wave, below 0),
    /// `mix` (what uneven colors take off, below 0) and `ship_tech`.
    pub total: i64,
    pub rows: Vec<Row>,
    pub ships: u32,
    /// Ships by type id, alphabetical.
    pub by_type: BTreeMap<String, u32>,
    /// The hull carried in: the strength the ships began with over theirs at full hull.
    pub hull_share: Fx,
    /// Its combined strength over its ships' summed (542), its strength in each color (555), and
    /// the colors it had the least of.
    pub mix: Fx,
    pub colors: Vec<super::ColorStrength>,
    pub short: Vec<super::ColorView>,
    pub ship_tech: Fx,
    /// Where ship tech came from, and what built the fleet; `None` for a fight that kept none.
    pub built: Option<Built>,
}

/// What built the fleet, as the wave began (528: the fight's own record).
#[derive(Debug, Clone, Serialize)]
pub struct Built {
    pub ship_tech_parts: Vec<super::swarm::PartView>,
    /// Full shipyard output a year, and its multiplier's sources.
    pub points_per_year: Fx,
    pub shipyard_parts: Vec<super::swarm::PartView>,
    /// The alert level: its share, its points and the full bar's.
    pub alert_fill: Fx,
    pub concern: Fx,
    pub concern_max: Fx,
}

/// One group of a wave: its strength as shown, and that over the first group's.
#[derive(Debug, Clone, Serialize)]
pub struct Group {
    pub points: i64,
    pub times: Fx,
}

#[derive(Debug, Clone, Serialize)]
pub struct SwarmSide {
    /// Combined strength as the wave began (intel's strength included), its reinforcements not.
    pub strength: Fx,
    /// It as shown.
    pub wave_total: i64,
    /// (612) Each group that came, the first (`wave_total`) included: the strength card shows each
    /// as it arrives, and never that more will come.
    pub groups: Vec<Group>,
    /// How many times as strong as the one before it each group was (`waves.again_growth`).
    pub again_growth: Fx,
    /// `wave_total` and every reinforcement (605), and its rows: `wave`, `intel_rank` and
    /// `reinforcements` (each further group that came, as `groups` has it).
    pub total: i64,
    pub rows: Vec<Row>,
    pub units: u32,
    /// Its units by type id, alphabetical.
    pub by_type: BTreeMap<String, u32>,
    /// How many times the wave came again (605).
    pub came_again: u32,
    /// The swarm's strength from intel (the start's over `swarm_scale`), and the intel rank
    /// that gives it (`None` if no rank does, a record from other rules, or a rank
    /// multiplier of 1 makes them all alike).
    pub swarm_strength: Fx,
    pub intel_rank: Option<u32>,
    /// After a loss with points from intel: the ways to lower it the player has met and wasn't
    /// using (`swarm_jammer`, `vigilance`).
    pub intel_ways: Vec<&'static str>,
}

/// The rounding of every figure shown: a whole number of points.
fn whole(x: Fx) -> i64 {
    x.round_whole().floor_int()
}

/// Rows from a column's running totals: each row the rounded total with it less the rounded one
/// before it, so what shows always adds up. Rows at 0 don't show.
fn rows(steps: &[(&'static str, Fx)]) -> (Vec<Row>, i64) {
    let mut at = 0;
    let mut out = Vec::new();
    for &(key, total) in steps {
        let points = whole(total) - at;
        at += points;
        if points != 0 {
            out.push(Row { key, points });
        }
    }
    (out, at)
}

fn ratio(a: Fx, b: Fx) -> Fx {
    if b <= Fx::ZERO {
        Fx::ZERO
    } else {
        a / b
    }
}

/// About even: within 5% either way. Also the least a lever must add, of the fleet, to be named.
fn five_percent() -> Fx {
    Fx::ONE.mul_ratio(5, 100)
}

/// The summary of one wave fought, from its record alone.
pub fn summarize(r: &Rules, f: &WaveFight) -> BattleSummary {
    let rules = battle::shipped();
    let s = &f.start;
    let lost = f.outcome != "won";
    // Earth: each ship's strength at full hull, and at the hull it began with: the one
    // fleet estimate (`scouts::start_strength`, the Space screen's `fleet_strength` at the
    // wave's start; a ship with no recorded hull counts at full).
    let mut by_type: BTreeMap<String, u32> = BTreeMap::new();
    let mut whole_mix = battle::Mix::new(rules);
    for kind in &s.ships {
        *by_type.entry(kind.clone()).or_insert(0) += 1;
        whole_mix.add(rules, kind, battle::unit_strength(rules, kind));
    }
    let base = whole_mix.total();
    let mix = scouts::start_mix(s);
    let (began, mixed) = (mix.total(), mix.strength(rules));
    let config = rules.cfg.warships.combat_strength;
    let strength = scouts::start_strength(s);
    let (earth_rows, earth_total) =
        rows(&[("ships", base * config), ("hull", began * config), ("mix", mixed * config), ("ship_tech", strength)]);
    let earth = EarthSide {
        // Unrounded (281: at the rescaled estimate's small numbers a whole would move the
        // ratio); `total` is what shows.
        strength,
        total: earth_total,
        rows: earth_rows,
        ships: s.ships.len() as u32,
        by_type,
        hull_share: if base > Fx::ZERO { ratio(began, base) } else { Fx::ONE },
        mix: mix.factor(rules),
        colors: super::fleet_mix::color_strengths(&mix, s.combat_strength),
        short: super::fleet_mix::short(&mix),
        ship_tech: ratio(s.combat_strength, config),
        built: f.levers.as_ref().map(|l| built(r, l)),
    };
    // The swarm: the wave's units.
    let mut units: BTreeMap<String, u32> = BTreeMap::new();
    let own = f.wave.checked_sub(1).and_then(|i| rules.cfg.waves.list.get(i as usize));
    for u in own.iter().flat_map(|w| &w.units) {
        *units.entry(u.unit.clone()).or_insert(0) += u.count;
    }
    let ss = s.swarm_strength;
    // A rank multiplier of 1 gives every rank the same strength: no rank to read back.
    // Above 1 the strength rises with the rank (to `Fx::MAX`), so the walk ends at the
    // first rank at or past the record's.
    // 327: the start's strength is the waves' `swarm_scale` times intel's.
    let scale = rules.cfg.waves.swarm_scale;
    let intel_rank = if scouts::strength(r, 1) == scouts::strength(r, 0) {
        None
    } else {
        (0..u32::MAX)
            .map(|k| (k, scouts::arrival_strength(r, k)))
            .find(|&(_, x)| x >= ss)
            .filter(|&(_, x)| x == ss)
            .map(|(k, _)| k)
    };
    // The threat and the scale are the wave's own size: both sit inside its points.
    let intel = intel_rank.map_or_else(|| ss / scale, |k| scouts::strength(r, k));
    let wave = f.wave as usize;
    let wave_base = battle::wave_units_strength(rules, wave) * battle::wave_threat(rules, wave) * scale;
    let swarm_strength = wave_base * intel;
    let (mut swarm_rows, wave_total) = rows(&[("wave", wave_base), ("intel_rank", swarm_strength)]);
    let intel_points = wave_total - whole(wave_base);
    let groups: Vec<Group> = (0..=f.came_again)
        .map(|k| battle::group_growth(rules, k))
        .map(|times| Group { points: whole(swarm_strength * times), times })
        .collect();
    let reinforcements = groups[1..].iter().map(|x| x.points).sum::<i64>();
    if reinforcements > 0 {
        swarm_rows.push(Row { key: "reinforcements", points: reinforcements });
    }
    let day = f.levers.as_ref().map(|l| &l.day);
    let mut intel_ways = Vec::new();
    if let Some(d) = day.filter(|_| lost && intel_points > 0) {
        intel_ways.extend(d.jammer.then_some("swarm_jammer"));
        intel_ways.extend(d.vigilance.then_some("vigilance"));
    }
    let swarm = SwarmSide {
        strength: swarm_strength,
        wave_total,
        groups,
        again_growth: rules.cfg.waves.again_growth,
        total: wave_total + reinforcements,
        rows: swarm_rows,
        units: units.values().sum(),
        by_type: units,
        came_again: f.came_again,
        swarm_strength: intel,
        intel_rank,
        intel_ways,
    };
    let overall = ratio(strength, swarm_strength);
    let unhurt = whole_mix.strength(rules) * s.combat_strength;
    let hull_points = whole(unhurt) - whole(strength);
    let even_mix = began * s.combat_strength;
    let mix_points = whole(even_mix) - whole(strength);
    let without_intel = ratio(strength, wave_base);
    let why = lost.then(|| {
        if f.came_again > 0 {
            return "reinforcements";
        }
        if overall >= Fx::ONE {
            return "chance";
        }
        let intel = intel_points > 0 && without_intel >= Fx::ONE - five_percent();
        let hull = hull_points > 0 && unhurt >= swarm_strength;
        let mix = mix_points > 0 && even_mix >= swarm_strength;
        // The one worth the most points of those that decided it (the first listed on a tie).
        [("mix", mix, mix_points), ("hull", hull, hull_points), ("intel", intel, intel_points)]
            .into_iter()
            .filter(|x| x.1)
            .min_by_key(|x| std::cmp::Reverse(x.2))
            .map_or("few", |x| x.0)
    });
    let beatable = lost && !s.endless;
    let short = if s.endless { 0 } else { (swarm.total - earth.total).max(0) };
    let helps = if beatable {
        helps(&earth, short, intel_points, mix_points, f.levers.as_ref(), s.combat_strength)
    } else {
        Vec::new()
    };
    BattleSummary {
        wave: f.wave,
        day: f.day,
        outcome: f.outcome.clone(),
        ratio: overall,
        left: if s.endless { Fx::ZERO } else { crate::modules::arrival::strength_left(r, strength, swarm_strength) },
        looks: (!s.endless).then(|| crate::modules::arrival::looks(r, strength, swarm_strength)),
        why,
        even_without_intel: without_intel <= Fx::ONE + five_percent(),
        short,
        helps,
        // Not on timeline 1's second wave: no ship it could have paid for would have been enough (625).
        unspent: day
            .filter(|d| lost && !s.endless && d.cheapest_ship.is_some_and(|c| d.credits >= c))
            .map(|d| d.credits),
        earth,
        swarm,
    }
}

/// The fight's own record of what built the fleet, as the view's parts.
fn built(r: &Rules, l: &FightLevers) -> Built {
    let d = &l.day;
    let parts = |p: &[(String, Fx)]| {
        p.iter().map(|(label, amount)| super::swarm::PartView { label: label.clone(), amount: *amount }).collect()
    };
    Built {
        ship_tech_parts: parts(&d.ship_tech_parts),
        points_per_year: d.points_per_year,
        shipyard_parts: parts(&d.shipyard_parts),
        alert_fill: l.alert_fill,
        concern: d.concern,
        concern_max: r.p.scouts.concern_max,
    }
}

/// What would have helped, most points first (528, [`BattleSummary::helps`]).
fn helps(earth: &EarthSide, short: i64, intel: i64, mix: i64, levers: Option<&FightLevers>, combat: Fx) -> Vec<Help> {
    let mut out = Vec::new();
    // Ships like the fleet's average: as many as would have made it even.
    if earth.ships > 0 && earth.strength > Fx::ZERO {
        let each = earth.strength.mul_ratio(1, i64::from(earth.ships));
        let count = (Fx::from_int(short) / each).ceil_int().clamp(1, i64::from(u32::MAX));
        out.push(Help { key: "ships", points: whole(each.mul_int(count)), count: count as u32 });
    } else {
        out.push(Help { key: "ships", points: short, count: 0 });
    }
    if intel > 0 {
        out.push(Help { key: "intel", points: intel, count: 0 });
    }
    // The levers, each at the most this timeline could reach, the rest as it was.
    let least = whole(earth.strength * five_percent()).max(1);
    let mut lever = |key: &'static str, more: Fx| {
        let points = whole(more);
        if points >= least {
            out.push(Help { key, points, count: 0 });
        }
    };
    lever("mix", Fx::from_int(mix));
    if let Some(l) = levers {
        lever("ship_tech", earth.strength * (ratio(l.ship_tech_most, l.ship_tech) - Fx::ONE).max(Fx::ZERO));
        // Ship points more, as the ships they would have built.
        let d = &l.day;
        let ships = |points: Fx| points.max(Fx::ZERO) * d.per_point * earth.mix * combat;
        lever("shipyard_output", ships(d.made * (ratio(l.shipyard_most, l.shipyard) - Fx::ONE)));
        lever("alert_level", ships(d.made_full - d.made));
    }
    out.sort_by_key(|h| std::cmp::Reverse(h.points));
    out
}
