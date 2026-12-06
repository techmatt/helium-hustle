//! **scouts** (variant `draft`): the swarm's scouts before the arrival, its intel, and
//! Earth's warships (225; docs/rules/scouts.md). From `first_year` on, scouts come in
//! waves on the calendar; each dwells at a random point round Earth, darts to another
//! away from it (241: no named sites), and teleports away if not destroyed within
//! `escape_years`. Earth's warship output is Earth
//! production (ship points a year by the calendar, 255) times the fill of Earth
//! concern's bar (226), which runs from timeline 1's first scout and from a later
//! timeline's first day, starts part full, rises a day (more with scouts here) and never
//! falls; the points are spent on ships, each drawn from the open types (236). Ships go after scouts automatically and
//! fire only where they are, at their scout's point; with no scout here they go home to
//! Earth. Every scout alive raises the swarm's intel each day; each intel rank makes the
//! swarm stronger against human ships. The unit types are rows of the battle config
//! (`battle::shipped`), converted to the calendar by
//! `fight_seconds_per_day` and `travel_per_speed`. The timeline holds it all: a
//! retirement's gap runs it day by day, a fall wipes it. Every number is a placeholder.

use std::collections::BTreeMap;

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::battle;
use crate::config::ModuleConfig;
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::{GameState, Point, Scout, ScoutGone, Swarm, Timeline, Warship};

/// Earth, at the field's origin: where a new warship is built and where one with no scout
/// to hunt goes home to.
pub const HOME: Point = Point { x: Fx::ZERO, y: Fx::ZERO };

/// The flag the Swarm Jammer project's completion holds (248, Fringe's capstone): while it
/// does, intel falls by the param `jammer_intel_per_day` a day (the flag's name is fixed in
/// code; the project is content).
pub const JAMMER_FLAG: &str = "swarm_jammer";

/// Draws a point tries before it settles for one short of the spacing rules (a search
/// bound, not a tunable: the area validates roomy enough that a few tries find one).
const POINT_TRIES: u32 = 64;

/// The stream every scout draw comes from (wave sizes and gaps, types, points, dwells).
pub const SCOUTS: &str = "scouts";
/// The career flag the first scout sets (a fall keeps it): the Space tile and the battle
/// screen show from then on.
pub const SEEN_FLAG: &str = "scouts_seen";

pub static DEF: ModuleDef = ModuleDef {
    id: "scouts",
    variants: &[VariantDef {
        name: "draft",
        params: &[
            param("first_year", K::Int, Some(("0", "100000")), "the first wave of scouts comes on this year's first day, every timeline"),
            param("wave_gap_min_years", K::Int, Some(("1", "1000")), "the least years from one wave of scouts to the next (drawn, in days)"),
            param("wave_gap_max_years", K::Int, Some(("1", "1000")), "the most years from one wave of scouts to the next"),
            param("wave_min", K::Int, Some(("1", "20")), "the fewest scouts in a wave (drawn)"),
            param("wave_max", K::Int, Some(("1", "20")), "the most scouts in a wave"),
            param("first_wave_size", K::Int, Some(("1", "20")), "timeline 1's first wave is this many scouts, never drawn"),
            param("scout_from", K::IntMap, Some(("0", "100000")), "each scout type (a scout row of the battle config) and the year it can first come; a wave's scouts each take one of the types come by then, evenly"),
            param("dwell_min_days", K::Int, Some(("1", "100000")), "the fewest days a scout stays at its point before it darts to another (drawn)"),
            param("dwell_max_days", K::Int, Some(("1", "100000")), "the most days a scout stays at its point"),
            param("area_half_width", K::Int, Some(("1", "100000")), "a scout's points are drawn from a box round Earth this many field units either side of it"),
            param("area_half_height", K::Int, Some(("1", "100000")), "the box's field units above and below Earth"),
            param("area_clear", K::Int, Some(("0", "100000")), "a scout's point is at least this many field units from Earth's center (clear of its disc as drawn)"),
            param("dart_min", K::Int, Some(("0", "100000")), "a scout darts to a point at least this many field units from its last"),
            param("scout_spacing", K::Int, Some(("0", "100000")), "a new point is at least this many field units from every other scout's, where the box has room"),
            param("escape_years", K::Int, Some(("1", "1000")), "a scout not destroyed this many years after it came teleports away"),
            param("intel_per_scout_day", K::Fx, Some(("0", "1000000")), "intel each scout alive adds a day"),
            param("intel_per_rank", K::Fx, Some(("0.000001", "1000000000")), "intel per rank: the rank is intel over this, rounded down"),
            param("intel_rank_mult", K::Fx, Some(("1", "10")), "each intel rank multiplies the swarm's strength against human ships by this"),
            param("jammer_intel_per_day", K::Fx, Some(("0", "1000000")), "intel the Swarm Jammer (Fringe's capstone project, once complete) removes a day, never below 0"),
            param("concern_max", K::Fx, Some(("0.000001", "1000000000")), "the alert level's bar when full: warship output is shipyard output times the alert level over this"),
            param("concern_start", K::Fx, Some(("0", "1")), "the fraction of the bar the alert level starts at (timeline 1's first scout; a later timeline's first day)"),
            param("concern_per_day", K::Fx, Some(("0", "1000000")), "alert level added each day once the bar runs"),
            param("concern_per_rank", K::FxMap, Some(("0", "1000000")), "alert level added a day per positive rank of each named ideology axis"),
            param("concern_per_scout_day", K::Fx, Some(("0", "1000000")), "alert level each scout alive adds a day"),
            param("production_base", K::Fx, Some(("0", "1000000000")), "shipyard output's ship points a year at 2100's start, before multipliers (warship output is shipyard output times the alert level's fill)"),
            param("production_growth", K::Fx, Some(("0", "1000000000")), "ship points a year shipyard output gains each calendar year from 2100, before the growth multiplier (by the calendar: a year's output is the same in every timeline)"),
            param("launch_bonus_max", K::Fx, Some(("0", "100")), "shipments raise shipyard output (270): its most extra share from this timeline's launches (0.25 is +25%), approached, never reached"),
            param("launch_bonus_half", K::Fx, Some(("0.000001", "1000000000")), "the timeline's launches (each weighted by how full its pad was) that give half of launch_bonus_max"),
            param("fight_seconds_per_day", K::Fx, Some(("0", "86400")), "a calendar day at a scout's point is this many seconds of a warship's battle fire (its attacks' strength over their targets, a second)"),
            param("travel_per_speed", K::Fx, Some(("0.000001", "1000000")), "field units a calendar day per unit of a unit's battle speed"),
        ],
        rng: &[SCOUTS, battle::fleet::WARSHIPS],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub first_year: i64,
    pub wave_gap_min_years: i64,
    pub wave_gap_max_years: i64,
    pub wave_min: u32,
    pub wave_max: u32,
    pub first_wave_size: u32,
    pub scout_from: BTreeMap<String, i64>,
    pub dwell_min_days: u32,
    pub dwell_max_days: u32,
    pub area_half_width: i64,
    pub area_half_height: i64,
    pub area_clear: i64,
    pub dart_min: i64,
    pub scout_spacing: i64,
    pub escape_years: i64,
    pub intel_per_scout_day: Fx,
    pub intel_per_rank: Fx,
    pub intel_rank_mult: Fx,
    pub jammer_intel_per_day: Fx,
    pub concern_max: Fx,
    pub concern_start: Fx,
    pub concern_per_day: Fx,
    pub concern_per_rank: BTreeMap<String, Fx>,
    pub concern_per_scout_day: Fx,
    pub production_base: Fx,
    pub production_growth: Fx,
    pub launch_bonus_max: Fx,
    pub launch_bonus_half: Fx,
    pub fight_seconds_per_day: Fx,
    pub travel_per_speed: Fx,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        let p = Params {
            first_year: mc.int("first_year"),
            wave_gap_min_years: mc.int("wave_gap_min_years"),
            wave_gap_max_years: mc.int("wave_gap_max_years"),
            wave_min: mc.int("wave_min") as u32,
            wave_max: mc.int("wave_max") as u32,
            first_wave_size: mc.int("first_wave_size") as u32,
            scout_from: mc.int_map("scout_from"),
            dwell_min_days: mc.int("dwell_min_days") as u32,
            dwell_max_days: mc.int("dwell_max_days") as u32,
            area_half_width: mc.int("area_half_width"),
            area_half_height: mc.int("area_half_height"),
            area_clear: mc.int("area_clear"),
            dart_min: mc.int("dart_min"),
            scout_spacing: mc.int("scout_spacing"),
            escape_years: mc.int("escape_years"),
            intel_per_scout_day: mc.fx("intel_per_scout_day"),
            intel_per_rank: mc.fx("intel_per_rank"),
            intel_rank_mult: mc.fx("intel_rank_mult"),
            jammer_intel_per_day: mc.fx("jammer_intel_per_day"),
            concern_max: mc.fx("concern_max"),
            concern_start: mc.fx("concern_start"),
            concern_per_day: mc.fx("concern_per_day"),
            concern_per_rank: mc.fx_map("concern_per_rank"),
            concern_per_scout_day: mc.fx("concern_per_scout_day"),
            production_base: mc.fx("production_base"),
            production_growth: mc.fx("production_growth"),
            launch_bonus_max: mc.fx("launch_bonus_max"),
            launch_bonus_half: mc.fx("launch_bonus_half"),
            fight_seconds_per_day: mc.fx("fight_seconds_per_day"),
            travel_per_speed: mc.fx("travel_per_speed"),
        };
        let mut errors = Vec::new();
        if p.wave_gap_min_years > p.wave_gap_max_years {
            errors.push("wave_gap_min_years over wave_gap_max_years");
        }
        if p.wave_min > p.wave_max {
            errors.push("wave_min over wave_max");
        }
        if p.dwell_min_days > p.dwell_max_days {
            errors.push("dwell_min_days over dwell_max_days");
        }
        let cfg = &battle::shipped().cfg;
        if p.scout_from.is_empty() || p.scout_from.keys().any(|k| !cfg.enemy(k).is_some_and(|e| e.scout)) {
            errors.push("scout_from must name scout rows of configs/battle.json, at least one");
        }
        if p.scout_from.values().all(|&y| y > p.first_year) {
            errors.push("scout_from: no scout type comes by first_year");
        }
        if p.area_clear >= p.area_half_width.min(p.area_half_height) {
            errors.push(
                "area_clear must be under area_half_width and area_half_height (the box has room outside Earth's disc)",
            );
        }
        if p.dart_min > p.area_half_width {
            errors.push("dart_min over area_half_width (a dart could find no point)");
        }
        if p.concern_per_rank.keys().any(|k| !crate::content::AXES.contains(&k.as_str())) {
            errors.push("concern_per_rank names an unknown ideology axis");
        }
        if errors.is_empty() {
            Ok(p)
        } else {
            Err(format!("config: scouts: {}", errors.join("; ")))
        }
    }
}

/// A new timeline's swarm: nothing yet, the first wave due on `first_year`'s first day.
/// Earth concern's bar (and so production) runs from a later timeline's first day, at
/// `concern_start`; timeline 1's waits for its first scout.
pub fn timeline_start(r: &Rules, t: &mut Timeline) {
    t.swarm = Swarm { next_wave: super::timeline::day_of_year(r, r.p.scouts.first_year), ..Swarm::default() };
    // Earth production (255) by the calendar: the timeline's first day's, no growth row yet.
    let p = &r.p.scouts;
    t.swarm.production = p.production_base.saturating_add(p.production_growth * years(r, t.day));
    t.swarm.production_day = t.day;
    t.swarm.production_growth = Fx::ONE;
    if t.number > 1 {
        start_concern(r, &mut t.swarm, t.day);
    }
}

/// Earth concern's bar appears on day `d` at `concern_start` of the bar, and production
/// with it.
fn start_concern(r: &Rules, sw: &mut Swarm, d: u64) {
    sw.concern_since = Some(d);
    sw.concern = r.p.scouts.concern_max * r.p.scouts.concern_start;
}

/// The bar's fill: concern over `concern_max` (0 before the bar appears).
pub fn fill(r: &Rules, sw: &Swarm) -> Fx {
    sw.concern / r.p.scouts.concern_max
}

/// Earth concern added a day now: `concern_per_day`, each named axis's positive rank
/// times its `concern_per_rank`, and `concern_per_scout_day` per scout alive, the sum × the
/// `earth_concern_growth_mult` (Cortex talents, Society's track passive; a retirement's days also × `gap_concern_growth_mult`:
/// [`day`]).
pub fn concern_per_day(r: &Rules, g: &GameState, sw: &Swarm) -> Fx {
    concern_terms(r, g, sw).iter().fold(Fx::ZERO, |sum, (_, x)| sum.saturating_add(*x))
        * crate::modifiers::modifier(r, g, "earth_concern_growth_mult")
}

/// A talent's Earth concern (Fund Nationalists' `fund_nationalist_concern_add`): added once
/// its bar runs, never past full.
pub fn add_concern(r: &Rules, g: &mut GameState, v: Fx) {
    let Some(t) = g.saga.timeline.as_mut() else { return };
    if v <= Fx::ZERO || t.swarm.concern_since.is_none() {
        return;
    }
    t.swarm.concern = t.swarm.concern.saturating_add(v).min(r.p.scouts.concern_max);
}

/// A term of Earth's concern a day or of its production a year, for the Space screen's
/// breakdowns (250): the rule's one home is here; `concern_per_day` and `points_per_year` sum
/// these.
#[derive(Debug, Clone, PartialEq)]
pub enum Term {
    Base,
    /// An ideology axis at a rank above 0.
    Rank {
        axis: String,
        rank: i64,
    },
    /// The scouts here (some).
    Scouts(usize),
    /// Earth production's growth since 2100 (255) over these calendar years (the growth rows'
    /// multipliers in force through them included in its amount).
    Growth(Fx),
}

/// The terms of `concern_per_day`: the base, each axis at a rank above 0, and the scouts
/// here (when some are).
pub fn concern_terms(r: &Rules, g: &GameState, sw: &Swarm) -> Vec<(Term, Fx)> {
    let p = &r.p.scouts;
    let mut out = vec![(Term::Base, p.concern_per_day)];
    for (axis, per) in &p.concern_per_rank {
        let rank = super::ideology::rank(r, g, axis).max(0);
        if rank > 0 {
            out.push((Term::Rank { axis: axis.clone(), rank }, per.mul_int(rank)));
        }
    }
    if !sw.scouts.is_empty() {
        out.push((Term::Scouts(sw.scouts.len()), p.concern_per_scout_day.mul_int(sw.scouts.len() as i64)));
    }
    out
}

/// Calendar years since 2100 at calendar day `day`.
fn years(r: &Rules, day: u64) -> Fx {
    Fx::from_int(day as i64).mul_ratio(1, r.p.economy.days_per_year)
}

/// Earth production a year on calendar day `day` before its level multipliers (255): the
/// figure banked on `sw.production_day`, plus `production_growth` times the growth multiplier in
/// force since then, a year. So, piecewise, `production_base + Σ production_growth × growth
/// multiplier × years in each stretch`.
pub fn production_before_levels(r: &Rules, sw: &Swarm, day: u64) -> Fx {
    let since = years(r, day.saturating_sub(sw.production_day));
    sw.production.saturating_add(r.p.scouts.production_growth * sw.production_growth * since)
}

/// Growth rows (255): when `earth_production_growth_mult` (`growth`, the product of those
/// held) differs from the multiplier in force, Earth production up to day `d` is banked and
/// the new multiplier runs from `d`. No jump: only the growth from `d` on changes.
fn sync_growth(r: &Rules, sw: &mut Swarm, growth: Fx, d: u64) {
    if growth != sw.production_growth {
        sw.production = production_before_levels(r, sw, d);
        sw.production_day = d;
        sw.production_growth = growth;
    }
}

/// The terms of Earth production a year on day `day` before its level multipliers: the base
/// and the growth over the calendar years since 2100.
pub fn production_terms(r: &Rules, sw: &Swarm, day: u64) -> Vec<(Term, Fx)> {
    let p = &r.p.scouts;
    let growth = production_before_levels(r, sw, day) - p.production_base;
    vec![(Term::Base, p.production_base), (Term::Growth(years(r, day)), growth)]
}

/// Earth's warship output a year now: Earth production (`points_per_year`) times the bar's
/// fill; nothing before the bar appears.
pub fn output_per_year(r: &Rules, g: &GameState) -> Fx {
    let Some(t) = g.saga.timeline.as_ref() else { return Fx::ZERO };
    if t.swarm.concern_since.is_none() {
        return Fx::ZERO;
    }
    points_per_year(r, g) * fill(r, &t.swarm)
}

/// A timeline's scouts for its record: those gone, then those still here (`here`, on
/// `day`), by the order they came.
pub fn record(sw: &Swarm, day: u64) -> Vec<ScoutGone> {
    let mut all = sw.gone.clone();
    all.extend(sw.scouts.iter().map(|s| ScoutGone {
        number: s.number,
        kind: s.kind.clone(),
        wave: s.wave,
        arrived: s.arrived,
        left: day,
        outcome: "here".into(),
    }));
    all.sort_by_key(|s| s.number);
    all
}

/// The intel rank: intel over `intel_per_rank`, rounded down.
pub fn rank(r: &Rules, intel: Fx) -> u32 {
    u32::try_from((intel / r.p.scouts.intel_per_rank).floor_int().max(0)).unwrap_or(u32::MAX)
}

/// The swarm's strength against human ships at `rank`: `intel_rank_mult ^ rank`.
pub fn strength(r: &Rules, rank: u32) -> Fx {
    r.p.scouts.intel_rank_mult.pow_int(i64::from(rank)).unwrap_or(Fx::MAX)
}

/// Earth production's ship points a year now, before concern (255): its calendar curve
/// (`production_before_levels`) times the level multipliers, `earth_production_mult` (248:
/// Industry's capstone), at once. 0 with no timeline.
pub fn points_per_year(r: &Rules, g: &GameState) -> Fx {
    let Some(t) = g.saga.timeline.as_ref() else { return Fx::ZERO };
    production_before_levels(r, &t.swarm, t.day) * crate::modifiers::modifier(r, g, "earth_production_mult")
}

/// The modifier key the launches' factor joins (270): Earth production's level multipliers.
pub const LAUNCH_KEY: &str = "earth_production_mult";

/// Shipments build Earth's industry (270): Earth production's factor from this timeline's
/// launches `L` (each weighted by how full its pad was: `shipments::launch`),
/// `1 + launch_bonus_max × L / (L + launch_bonus_half)`. A source of `earth_production_mult`
/// (`modifiers::Source::Launches`); 1 with no timeline. Payouts, demand and Promote don't
/// touch it.
pub fn launch_factor(r: &Rules, g: &GameState) -> Fx {
    let Some(t) = g.saga.timeline.as_ref() else { return Fx::ONE };
    let p = &r.p.scouts;
    let l = t.launches;
    if l <= Fx::ZERO {
        return Fx::ONE;
    }
    Fx::ONE + p.launch_bonus_max * (l / (l + p.launch_bonus_half))
}

/// Earth ship tech (250): the multiplier on human ships' hull and fire, the product of the
/// held `warship_strength_mult` sources (Aerospace track rows, its passive), mirroring intel's on the swarm.
pub fn ship_tech(r: &Rules, g: &GameState) -> Fx {
    crate::modifiers::modifier(r, g, "warship_strength_mult")
}

/// Earth's production-side levers now (278, the battle summary's): the alert level's fill;
/// shipyard output's level multiplier and its most (Earth Tech's headroom on it, and the
/// launches' factor at its most); ship tech and its most. `None` with no timeline.
pub fn levers(r: &Rules, g: &GameState) -> Option<crate::state::FightLevers> {
    let t = g.saga.timeline.as_ref()?;
    let shipyard = crate::modifiers::modifier(r, g, "earth_production_mult");
    let launches = (Fx::ONE + r.p.scouts.launch_bonus_max) / launch_factor(r, g);
    let ship_tech = ship_tech(r, g);
    Some(crate::state::FightLevers {
        alert_fill: fill(r, &t.swarm).min(Fx::ONE),
        shipyard,
        shipyard_most: shipyard * super::earth_tech::headroom(g, "earth_production_mult") * launches.max(Fx::ONE),
        ship_tech,
        ship_tech_most: ship_tech * super::earth_tech::headroom(g, "warship_strength_mult"),
    })
}

/// Human ships' combat strength now: the battle config's `combat_strength` times ship tech.
pub fn combat_strength(r: &Rules, g: &GameState) -> Fx {
    battle::shipped().cfg.warships.combat_strength * ship_tech(r, g)
}

/// Earth's fleet strength estimate now (258; docs/rules/arrival.md, *Fleet strength*): each
/// warship's [`battle::unit_strength`], summed, times the combat strength; 0 with no
/// timeline. Counters, pairs, repair and hull lost are ignored: an estimate.
pub fn fleet_strength(r: &Rules, g: &GameState) -> Fx {
    let Some(t) = g.saga.timeline.as_ref() else { return Fx::ZERO };
    let rules = battle::shipped();
    let sum = t.swarm.ships.iter().fold(Fx::ZERO, |s, w| s + battle::unit_strength(rules, &w.kind));
    (sum * combat_strength(r, g)).round_whole()
}

/// The arrival's wave `wave` (1-based) estimated the same way at today's intel: its units
/// and intel's extra ones (`arrival::extra`), times the wave's threat (278) and the swarm's
/// strength at the rank.
pub fn wave_strength(r: &Rules, g: &GameState, wave: usize) -> Fx {
    let rules = battle::shipped();
    let Some(w) = wave.checked_sub(1).and_then(|i| rules.cfg.waves.list.get(i)) else { return Fx::ZERO };
    let rank = g.saga.timeline.as_ref().map_or(0, |t| rank(r, t.swarm.intel));
    let sum = w
        .units
        .iter()
        .cloned()
        .chain(super::arrival::extra(r, rank))
        .fold(Fx::ZERO, |s, u| s + battle::unit_strength(rules, &u.unit).mul_int(i64::from(u.count)));
    (sum * w.threat * strength(r, rank)).round_whole()
}

/// A warship's damage a calendar day to a scout where they meet, before intel: the
/// battle's fire at a coarse step (232, `battle::coarse_hit`): `fight_seconds_per_day` of
/// its attacks on one target in reach, at combat strength `strength` (`combat_strength`:
/// the config's times ship tech), with the battle's counter on the scout's type and the
/// damage pairs of the types `beside` it there (238).
pub fn ship_damage(r: &Rules, kind: &str, scout: &str, beside: &[&str], strength: Fx) -> Fx {
    battle::coarse_hit(battle::shipped(), kind, scout, beside, strength, r.p.scouts.fight_seconds_per_day)
}

/// The warships fighting scout `s` on day `d`: those after it, at rest at its point, with
/// it landed there (none while it darts).
pub fn hunters_here<'a>(ships: &'a [Warship], s: &Scout, d: u64) -> Vec<&'a Warship> {
    if s.land > d {
        return Vec::new();
    }
    ships.iter().filter(|w| w.target == Some(s.number) && w.land <= d && w.at == s.at).collect()
}

/// The warships `here`'s damage a calendar day to a scout of type `scout`, before intel.
pub fn hunters_hit(r: &Rules, here: &[&crate::state::Warship], scout: &str, strength: Fx) -> Fx {
    let beside: Vec<&str> = here.iter().map(|w| w.kind.as_str()).collect();
    here.iter().fold(Fx::ZERO, |h, w| h + ship_damage(r, &w.kind, scout, &beside, strength))
}

/// Calendar days from point `a` to point `b` at battle speed `speed`: the distance over
/// `speed × travel_per_speed`, rounded up, at least one.
pub fn travel_days(r: &Rules, a: Point, b: Point, speed: Fx) -> u64 {
    let dist = ((a.x - b.x).sq() + (a.y - b.y).sq()).root();
    let per_day = (speed * r.p.scouts.travel_per_speed).max(Fx::EPSILON);
    let q = dist / per_day;
    let days = q.floor_int() + i64::from(Fx::from_int(q.floor_int()) < q);
    days.max(1) as u64
}

/// Whether `a` and `b` are nearer than `d` field units.
fn within(a: Point, b: Point, d: i64) -> bool {
    (a.x - b.x).sq() + (a.y - b.y).sq() < Fx::from_int(d).sq()
}

/// A scout's next point, drawn (241): whole field units in the box `area_half_width` by
/// `area_half_height` round Earth, at least `area_clear` from its center, at least
/// `dart_min` from `last` (its point before) and `scout_spacing` from every point in
/// `others`. After `POINT_TRIES` draws it settles for the first that kept clear of Earth
/// and of `last`, else the first clear of Earth.
fn draw_point(r: &Rules, g: &mut GameState, last: Option<Point>, others: &[Point]) -> Point {
    let p = &r.p.scouts;
    let (w, h) = (p.area_half_width, p.area_half_height);
    let (mut clear, mut darted) = (None, None);
    for _ in 0..POINT_TRIES {
        let x = i64::from(g.stream(SCOUTS).below((2 * w + 1) as u32)) - w;
        let y = i64::from(g.stream(SCOUTS).below((2 * h + 1) as u32)) - h;
        let pt = Point { x: Fx::from_int(x), y: Fx::from_int(y) };
        if within(pt, HOME, p.area_clear) {
            continue;
        }
        clear.get_or_insert(pt);
        if last.is_some_and(|l| within(pt, l, p.dart_min)) {
            continue;
        }
        darted.get_or_insert(pt);
        if others.iter().any(|o| within(pt, *o, p.scout_spacing)) {
            continue;
        }
        return pt;
    }
    darted.or(clear).unwrap_or(Point { x: Fx::from_int(w), y: Fx::ZERO })
}

fn dwell(r: &Rules, g: &mut GameState) -> u64 {
    u64::from(g.stream(SCOUTS).int_in(r.p.scouts.dwell_min_days, r.p.scouts.dwell_max_days))
}

/// A wave of scouts comes on day `d` of timeline `number`: its size drawn (timeline 1's
/// first is `first_wave_size`), each scout's type drawn from those come by the year, each
/// at its own drawn point (`draw_point`, apart from the other scouts'); Earth concern's
/// bar, and production, start with the first if not yet running.
fn wave(r: &Rules, g: &mut GameState, sw: &mut Swarm, d: u64, number: u32) {
    let p = &r.p.scouts;
    let year = super::timeline::year_of(r, d);
    let types: Vec<&String> = p.scout_from.iter().filter(|(_, &y)| y <= year).map(|(k, _)| k).collect();
    let count =
        if number == 1 && sw.waves == 0 { p.first_wave_size } else { g.stream(SCOUTS).int_in(p.wave_min, p.wave_max) };
    sw.waves += 1;
    for _ in 0..count {
        let kind = types[g.stream(SCOUTS).below(types.len() as u32) as usize].clone();
        let others: Vec<Point> = sw.scouts.iter().map(|c| c.at).collect();
        let at = draw_point(r, g, None, &others);
        let hull = battle::shipped().cfg.enemy(&kind).map(|e| e.hull).unwrap_or(Fx::ONE);
        sw.arrived += 1;
        let leave = d + dwell(r, g);
        sw.scouts.push(Scout {
            number: sw.arrived,
            kind,
            wave: sw.waves,
            hull,
            max_hull: hull,
            arrived: d,
            from: at,
            at,
            depart: d,
            land: d,
            leave,
        });
    }
    if sw.concern_since.is_none() {
        start_concern(r, sw, d);
    }
    let dpy = r.p.economy.days_per_year as u32;
    let gap = g.stream(SCOUTS).int_in(p.wave_gap_min_years as u32 * dpy, p.wave_gap_max_years as u32 * dpy);
    sw.next_wave = d + u64::from(gap);
    g.note("scouts", &format!("wave_{}_{}", sw.waves, count));
}

/// Intel one scout adds a day: `intel_per_scout_day` × `intel_growth_mult` (Cortex talents, Fringe's track passive).
pub fn intel_per_scout(r: &Rules, g: &GameState) -> Fx {
    r.p.scouts.intel_per_scout_day * crate::modifiers::modifier(r, g, "intel_growth_mult")
}

/// The swarm's intel after a day's gain with `scouts` alive: each adds
/// [`intel_per_scout`], then the Swarm Jammer (248), once built, takes
/// `jammer_intel_per_day`, never below 0. [`day`]'s rule; the view's daily change too.
pub fn intel_after_day(r: &Rules, g: &GameState, intel: Fx, scouts: usize) -> Fx {
    let p = &r.p.scouts;
    let gained = intel.saturating_add(intel_per_scout(r, g).mul_int(scouts as i64));
    if super::career::flag_set(g, JAMMER_FLAG) {
        (gained - p.jammer_intel_per_day).max(Fx::ZERO)
    } else {
        gained
    }
}

/// Days a scout stays before it teleports away (`escape_years`).
pub fn escape_days(r: &Rules) -> u64 {
    (r.p.scouts.escape_years * r.p.economy.days_per_year) as u64
}

/// The calendar's day `d` for the swarm (`timeline::tick` after the calendar moves, and
/// each day of a retirement's gap): scouts past `escape_years` teleport away (first, so a
/// wave that day keeps clear of none of them); a wave if one is due before the arrival;
/// production; scouts dart; warships pick targets and move; warships fire on their scout
/// where they meet it; then intel
/// rises by each scout alive, and Earth concern by its day's growth (`in_gap`: a
/// retirement's day, when the talents' `gap_concern_growth_mult` applies too).
pub fn day(r: &Rules, g: &mut GameState, in_gap: bool) {
    let Some(t) = g.saga.timeline.as_ref() else { return };
    let (d, arrival, number) = (t.day, t.arrival, t.number);
    let growth = crate::modifiers::modifier(r, g, "earth_production_growth_mult");
    sync_growth(r, &mut g.saga.timeline.as_mut().expect("checked").swarm, growth, d);
    let k = points_per_year(r, g);
    let mut sw = std::mem::take(&mut g.saga.timeline.as_mut().expect("checked").swarm);
    let p = &r.p.scouts;
    let cfg = &battle::shipped().cfg;
    let escape_days = escape_days(r);
    let waves_before: Vec<u32> = sw.scouts.iter().map(|s| s.wave).collect();
    let mut kept = Vec::with_capacity(sw.scouts.len());
    for s in std::mem::take(&mut sw.scouts) {
        if d >= s.arrived + escape_days {
            sw.escaped += 1;
            g.note("scouts", &format!("escaped_{}", s.number));
            sw.gone.push(ScoutGone {
                number: s.number,
                kind: s.kind,
                wave: s.wave,
                arrived: s.arrived,
                left: d,
                outcome: "escaped".into(),
            });
        } else {
            kept.push(s);
        }
    }
    sw.scouts = kept;
    if d >= sw.next_wave && d < arrival {
        wave(r, g, &mut sw, d, number);
        g.career.flags.insert(SEEN_FLAG.to_string());
    }
    // Production (250): the day's points (Earth production times concern's fill) go to the
    // yards; each ship finished joins the fleet at Earth.
    if sw.concern_since.is_some() {
        sw.points = sw.points.saturating_add((k * fill(r, &sw)).mul_ratio(1, r.p.economy.days_per_year));
        let open = super::earth_tech::open_ships(g);
        let Swarm { points, building, next, .. } = &mut sw;
        let done = battle::fleet::yard_day(cfg, points, building, next, d, || {
            battle::fleet::draw(cfg, &open, g.stream(battle::fleet::WARSHIPS))
        });
        for id in done {
            g.note("warships", &format!("launched_{id}"));
            let hull = super::arrival::full_hull(&id);
            sw.ships.push(Warship { kind: id, from: HOME, at: HOME, depart: d, land: d, target: None, hull });
        }
    }
    // Scouts: one whose dwell is up darts to a new point, away from its last and the
    // other scouts'.
    for i in 0..sw.scouts.len() {
        let s = &sw.scouts[i];
        if s.land > d || d < s.leave {
            continue;
        }
        let (from, number) = (s.at, s.number);
        let others: Vec<Point> = sw.scouts.iter().filter(|c| c.number != number).map(|c| c.at).collect();
        let to = draw_point(r, g, Some(from), &others);
        let speed = cfg.enemy(&sw.scouts[i].kind).map(|e| e.speed).unwrap_or(Fx::ONE);
        let land = d + travel_days(r, from, to, speed);
        let leave = land + dwell(r, g);
        let s = &mut sw.scouts[i];
        (s.from, s.at, s.depart, s.land, s.leave) = (from, to, d, land, leave);
    }
    // Warships: a ship keeps its scout while it lives; a free one takes the live scout
    // with the fewest ships (the earliest on a tie). A ship at rest away from its scout's
    // point (where it is, or is headed) sets off, and one with no scout to hunt goes home
    // to Earth; one under way finishes its leg first.
    let alive: Vec<u32> = sw.scouts.iter().map(|s| s.number).collect();
    let mut count: BTreeMap<u32, u32> = alive.iter().map(|n| (*n, 0)).collect();
    for w in &mut sw.ships {
        if w.target.is_some_and(|n| !alive.contains(&n)) {
            w.target = None;
        }
        if let Some(n) = w.target {
            *count.get_mut(&n).expect("alive") += 1;
        }
    }
    for i in 0..sw.ships.len() {
        if sw.ships[i].target.is_none() {
            if let Some((&n, _)) = count.iter().min_by(|a, b| a.1.cmp(b.1).then(a.0.cmp(b.0))) {
                sw.ships[i].target = Some(n);
                *count.get_mut(&n).expect("alive") += 1;
            }
        }
        let w = &sw.ships[i];
        let goal = w.target.and_then(|n| sw.scouts.iter().find(|s| s.number == n)).map_or(HOME, |s| s.at);
        if w.land > d || w.at == goal {
            continue;
        }
        let speed = cfg.ship(&w.kind).map(|s| s.speed).unwrap_or(Fx::ONE);
        let land = d + travel_days(r, w.at, goal, speed);
        let w = &mut sw.ships[i];
        (w.from, w.at, w.depart, w.land) = (w.at, goal, d, land);
    }
    // Fire: every warship at rest at its landed scout's point hits it, at Earth's combat
    // strength (ship tech, 250), divided by the swarm's strength at its intel rank.
    let swarm = strength(r, rank(r, sw.intel));
    let ours = combat_strength(r, g);
    let mut kept = Vec::with_capacity(sw.scouts.len());
    for mut s in std::mem::take(&mut sw.scouts) {
        if s.land <= d {
            let here = hunters_here(&sw.ships, &s, d);
            let hit = hunters_hit(r, &here, &s.kind, ours);
            s.hull -= hit / swarm;
        }
        if s.hull > Fx::ZERO {
            kept.push(s);
            continue;
        }
        sw.destroyed += 1;
        g.note("scouts", &format!("destroyed_{}", s.number));
        sw.gone.push(ScoutGone {
            number: s.number,
            kind: s.kind,
            wave: s.wave,
            arrived: s.arrived,
            left: d,
            outcome: "destroyed".into(),
        });
    }
    sw.scouts = kept;
    // A wave whose last scout went today (destroyed or teleported away) closes (250: a beat
    // the screen announces).
    let mut closed: Vec<u32> = waves_before.into_iter().filter(|w| !sw.scouts.iter().any(|s| s.wave == *w)).collect();
    closed.dedup();
    for w in closed {
        g.note("scouts", &format!("cleared_{w}"));
    }
    // The scouts' intel, less the Swarm Jammer's (248) once built, never below 0.
    sw.intel = intel_after_day(r, g, sw.intel, sw.scouts.len());
    // Earth concern rises once its bar runs, never past full, never down.
    if sw.concern_since.is_some() {
        let gap = if in_gap { crate::modifiers::modifier(r, g, "gap_concern_growth_mult") } else { Fx::ONE };
        sw.concern = sw.concern.saturating_add(concern_per_day(r, g, &sw) * gap).min(p.concern_max);
    }
    g.saga.timeline.as_mut().expect("checked").swarm = sw;
}
