//! **scouts** (variant `draft`): the swarm's scouts before the arrival, its intel, and
//! Earth's warships (225; docs/rules/scouts.md). From `first_year` on, scouts come in
//! waves on the calendar; each dwells at a random point round Earth, darts to another
//! away from it (241: no named sites), and stays until it is destroyed (608); at most
//! `scouts_max` are here at once. Earth's warship output is Earth
//! production (ship points a year by the calendar, 255) times the fill of Earth
//! concern's bar (226), which runs from every timeline's first day (timeline 1's: the
//! reveal, 325), starts at `concern_start`, rises a day (more with scouts here) and never
//! falls; the points are spent on ships, an equal part on each open type (542). Ships go after scouts automatically: each
//! flies to its scout in one trip, then stays on it, firing every day, until it is destroyed
//! (596); with no scout here they go home to Earth. Every scout alive raises the swarm's intel each day; each intel rank makes the
//! arrival's swarm stronger against human ships (not the scouts here before it: 608). The unit types are rows of the battle config
//! (`battle::shipped`), converted to the calendar by
//! `fight_seconds_per_day` and `travel_per_speed`. The timeline holds it all: a
//! retirement's gap runs it day by day, a fall wipes it. Every number is a placeholder.
//! Earth's production side (shipyard output, launches, ship tech, the fleet estimate):
//! `scouts/production.rs` (docs/rules/production.md), re-exported here.

use std::collections::BTreeMap;

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::battle;
use crate::config::ModuleConfig;
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::{GameState, Point, Scout, ScoutGone, SentCredits, Swarm, Timeline, Warship};

/// Earth, at the field's origin: where a new warship is built and where one with no scout
/// to hunt goes home to.
pub const HOME: Point = Point { x: Fx::ZERO, y: Fx::ZERO };

/// A new warship of type `kind`: at Earth, at full hull, on calendar day `day`; `yours`: built
/// by the player's own project.
pub fn new_ship(kind: String, day: u64, yours: bool) -> Warship {
    let hull = super::arrival::full_hull(&kind);
    Warship { kind, from: HOME, at: HOME, depart: day, land: day, target: None, hull, yours }
}

/// The flag the Swarm Jammer project's completion holds (248, Fringe's capstone): while it
/// does, intel falls by the param `jammer_intel_per_day` a day (the flag's name is fixed in
/// code; the project is content).
pub const JAMMER_FLAG: &str = "swarm_jammer";

/// The flag the Deep Space Telescope's completion holds (325): while it does, the alert level
/// gains the param `telescope_concern_per_day` a day (the flag's name is fixed in code; the
/// project is content).
pub const TELESCOPE_FLAG: &str = "telescope_alert";

/// Draws a point tries before it settles for one short of the spacing rules (a search
/// bound, not a tunable: the area validates roomy enough that a few tries find one).
const POINT_TRIES: u32 = 64;

/// The stream every scout draw comes from (wave sizes and gaps, types, points, dwells).
pub const SCOUTS: &str = "scouts";
/// The career flag the first scout sets (a fall keeps it): the Space tile and the battle
/// screen show from then on.
pub const SEEN_FLAG: &str = "scouts_seen";

mod production;
pub use production::*;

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
            param("scouts_max", K::Int, Some(("1", "20")), "the most scouts here at once: a wave brings only what there is room for, and none comes where there is no room"),
            param("intel_per_scout_day", K::Fx, Some(("0", "1000000")), "intel each scout alive adds a day"),
            param("intel_per_rank", K::Fx, Some(("0.000001", "1000000000")), "intel per rank: the rank is intel over this, rounded down"),
            param("intel_rank_mult", K::Fx, Some(("1", "10")), "each intel rank multiplies the swarm's strength against human ships by this"),
            param("jammer_intel_per_day", K::Fx, Some(("0", "1000000")), "intel the Swarm Jammer (Fringe's capstone project, once complete) removes a day, never below 0"),
            param("concern_max", K::Fx, Some(("0.000001", "1000000000")), "the alert level's bar when full: warship output is shipyard output times the alert level over this"),
            param("concern_start", K::Fx, Some(("0", "1")), "the fraction of the bar the alert level starts at, on a timeline's first day (timeline 1's: the reveal)"),
            param("telescope_concern_per_day", K::Fx, Some(("0", "1000000")), "alert level the Deep Space Telescope adds a day while it counts as completed: sized so one standing from a timeline's first day fills about 50% of the bar by first_year"),
            param("concern_per_rank", K::FxMap, Some(("0", "1000000")), "alert level added a day per positive rank of each named ideology axis, on the days a run is played (a retirement gap's days add none)"),
            param("concern_per_scout_day", K::Fx, Some(("0", "1000000")), "alert level each scout alive adds a day"),
            param("production_base", K::Fx, Some(("0", "1000000000")), "shipyard output's ship points a year at 2100's start, before multipliers (warship output is shipyard output times the alert level's fill)"),
            param("production_growth", K::Fx, Some(("0", "1000000000")), "ship points a year shipyard output gains each calendar year from 2100 (by the calendar: a year's output is the same in every timeline)"),
            param("launches_per_percent", K::Fx, Some(("0.0001", "1000000")), "shipments raise shipyard output (270, 550): 1% for every this many of the timeline's launches (each weighted by how full it was), with no ceiling"),
            param("last_credits_points", K::Fx, Some(("0", "1000000")), "ship points each credit left at a retirement gives Earth's shipyards (526; 528: less than a credit's worth buys as the player's own ships, AEGIS aside)"),
            param("fight_seconds_per_day", K::Fx, Some(("0", "86400")), "a day a warship is on a scout is this many seconds of a warship's battle fire (its attacks' strength over their targets, a second)"),
            param("travel_per_speed", K::Fx, Some(("0.000001", "1000000")), "field units a calendar day per unit of a unit's battle speed"),
        ],
        rng: &[SCOUTS],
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
    pub scouts_max: u32,
    pub intel_per_scout_day: Fx,
    pub intel_per_rank: Fx,
    pub intel_rank_mult: Fx,
    pub jammer_intel_per_day: Fx,
    pub concern_max: Fx,
    pub concern_start: Fx,
    pub telescope_concern_per_day: Fx,
    pub concern_per_rank: BTreeMap<String, Fx>,
    pub concern_per_scout_day: Fx,
    pub production_base: Fx,
    pub production_growth: Fx,
    pub launches_per_percent: Fx,
    pub last_credits_points: Fx,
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
            scouts_max: mc.int("scouts_max") as u32,
            intel_per_scout_day: mc.fx("intel_per_scout_day"),
            intel_per_rank: mc.fx("intel_per_rank"),
            intel_rank_mult: mc.fx("intel_rank_mult"),
            jammer_intel_per_day: mc.fx("jammer_intel_per_day"),
            concern_max: mc.fx("concern_max"),
            concern_start: mc.fx("concern_start"),
            telescope_concern_per_day: mc.fx("telescope_concern_per_day"),
            concern_per_rank: mc.fx_map("concern_per_rank"),
            concern_per_scout_day: mc.fx("concern_per_scout_day"),
            production_base: mc.fx("production_base"),
            production_growth: mc.fx("production_growth"),
            launches_per_percent: mc.fx("launches_per_percent"),
            last_credits_points: mc.fx("last_credits_points"),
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
/// Earth concern's bar (and so production) runs from every timeline's first day (timeline 1's:
/// the reveal, 325), at `concern_start`.
pub fn timeline_start(r: &Rules, t: &mut Timeline) {
    t.swarm = Swarm { next_wave: super::timeline::day_of_year(r, r.p.scouts.first_year), ..Swarm::default() };
    // Earth production (255) by the calendar: the timeline's first day's.
    let p = &r.p.scouts;
    t.swarm.production = p.production_base.saturating_add(p.production_growth * years(r, t.day));
    t.swarm.production_day = t.day;
    start_concern(r, &mut t.swarm);
}

/// Earth concern's bar at `concern_start` of the bar.
fn start_concern(r: &Rules, sw: &mut Swarm) {
    sw.concern = r.p.scouts.concern_max * r.p.scouts.concern_start;
    sw.concern_from = BTreeMap::from([(START_KEY.to_string(), sw.concern)]);
}

/// `Swarm::concern_from`'s keys for the bar's opening fill and a talent's one-off add.
pub const START_KEY: &str = "start";
pub const TALENTS_KEY: &str = "talents";

/// A concern term's key in `Swarm::concern_from`.
fn term_key(t: &ConcernTerm) -> String {
    match t {
        ConcernTerm::Telescope => "telescope".to_string(),
        ConcernTerm::Rank { axis, .. } => format!("rank:{axis}"),
        ConcernTerm::Scouts(_) => "scouts".to_string(),
    }
}

/// Credits a day's rise `added` to the day's `terms` by their share (display only: the
/// last term takes the rounding, so the parts sum to the rise).
fn credit_concern(sw: &mut Swarm, terms: &[(ConcernTerm, Fx)], added: Fx) {
    let raw = terms.iter().fold(Fx::ZERO, |s, (_, x)| s.saturating_add(*x));
    if added <= Fx::ZERO || raw <= Fx::ZERO {
        return;
    }
    let mut left = added;
    for (i, (t, x)) in terms.iter().enumerate() {
        let part = if i + 1 == terms.len() { left } else { (added * *x / raw).min(left) };
        left -= part;
        let e = sw.concern_from.entry(term_key(t)).or_insert(Fx::ZERO);
        *e = e.saturating_add(part);
    }
}

/// The bar's fill: concern over `concern_max` (0 to 1).
pub fn fill(r: &Rules, sw: &Swarm) -> Fx {
    sw.concern / r.p.scouts.concern_max
}

/// Earth concern added a day now: `telescope_concern_per_day` while the Telescope stands, each named axis's positive rank
/// times its `concern_per_rank` (none `in_gap`), and `concern_per_scout_day` per scout alive, the sum × the
/// `earth_concern_growth_mult` (Cortex talents, Society's track passive; a retirement's days also × `gap_concern_growth_mult`:
/// [`day`]).
pub fn concern_per_day(r: &Rules, g: &GameState, sw: &Swarm, in_gap: bool) -> Fx {
    concern_terms(r, g, sw, in_gap).iter().fold(Fx::ZERO, |sum, (_, x)| sum.saturating_add(*x))
        * crate::modifiers::modifier(r, g, "earth_concern_growth_mult")
}

/// A talent's Earth concern (Fund Nationalists' `fund_nationalist_concern_add`): never past
/// full.
pub fn add_concern(r: &Rules, g: &mut GameState, v: Fx) {
    let Some(t) = g.saga.timeline.as_mut() else { return };
    if v <= Fx::ZERO {
        return;
    }
    let before = t.swarm.concern;
    t.swarm.concern = t.swarm.concern.saturating_add(v).min(r.p.scouts.concern_max);
    let e = t.swarm.concern_from.entry(TALENTS_KEY.to_string()).or_insert(Fx::ZERO);
    *e = e.saturating_add(t.swarm.concern - before);
}

/// A term of Earth's concern a day, for the Space screen's breakdown (250): the rule's one
/// home is here; `concern_per_day` sums these. (Production's terms: [`ProductionTerm`].)
#[derive(Debug, Clone, PartialEq)]
pub enum ConcernTerm {
    /// An ideology axis at a rank above 0.
    Rank { axis: String, rank: i64 },
    /// The scouts here (some).
    Scouts(usize),
    /// The Deep Space Telescope, while it counts as completed (325).
    Telescope,
}

/// The terms of `concern_per_day` (325, Matt: no base rate): the Telescope's while it stands,
/// each axis at a rank above 0, and the scouts here (when some are). Rank counts only while a
/// run is played (489, Matt): a retirement gap's day (`in_gap`) has no rank terms.
pub fn concern_terms(r: &Rules, g: &GameState, sw: &Swarm, in_gap: bool) -> Vec<(ConcernTerm, Fx)> {
    let p = &r.p.scouts;
    let mut out = Vec::new();
    if super::career::flag_set(g, TELESCOPE_FLAG) {
        out.push((ConcernTerm::Telescope, p.telescope_concern_per_day));
    }
    for (axis, per) in p.concern_per_rank.iter().filter(|_| !in_gap) {
        let rank = super::ideology::rank(r, g, axis).max(0);
        if rank > 0 {
            out.push((ConcernTerm::Rank { axis: axis.clone(), rank }, per.mul_int(rank)));
        }
    }
    if !sw.scouts.is_empty() {
        out.push((ConcernTerm::Scouts(sw.scouts.len()), p.concern_per_scout_day.mul_int(sw.scouts.len() as i64)));
    }
    out
}

/// Scout `s`'s row in the record, gone (or still here) on `day`.
fn gone_row(s: &Scout, day: u64, outcome: &str) -> ScoutGone {
    ScoutGone {
        number: s.number,
        kind: s.kind.clone(),
        wave: s.wave,
        arrived: s.arrived,
        left: day,
        outcome: outcome.into(),
    }
}

/// A timeline's scouts for its record: those gone, then those still here (`here`, on
/// `day`), by the order they came.
pub fn record(sw: &Swarm, day: u64) -> Vec<ScoutGone> {
    let mut all = sw.gone.clone();
    all.extend(sw.scouts.iter().map(|s| gone_row(s, day, "here")));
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

/// The swarm's strength in an arrival battle at `rank` (327): the waves' `swarm_scale` (its
/// side's own, as `warships.combat_strength` is Earth's) times [`strength`]. The scouts on
/// the calendar take neither (608).
pub fn arrival_strength(r: &Rules, rank: u32) -> Fx {
    // Saturates at `Fx::MAX` as [`strength`] does.
    battle::shipped().cfg.waves.swarm_scale.checked_mul(strength(r, rank)).unwrap_or(Fx::MAX)
}

/// The arrival's wave `wave` (1-based) estimated the same way at today's intel: its units,
/// times the wave's threat (278) and the swarm's
/// arrival strength at the rank ([`arrival_strength`]). Unrounded (281: the rescaled estimate's numbers are small).
pub fn wave_strength(r: &Rules, g: &GameState, wave: usize) -> Fx {
    wave_strength_at(r, wave, g.saga.timeline.as_ref().map_or(0, |t| rank(r, t.swarm.intel)))
}

/// [`wave_strength`] at intel rank `rank`.
pub fn wave_strength_at(r: &Rules, wave: usize, rank: u32) -> Fx {
    let rules = battle::shipped();
    let Some(w) = wave.checked_sub(1).and_then(|i| rules.cfg.waves.list.get(i)) else { return Fx::ZERO };
    let sum =
        w.units.iter().fold(Fx::ZERO, |s, u| s + battle::unit_strength(rules, &u.unit).mul_int(i64::from(u.count)));
    sum * w.threat * arrival_strength(r, rank)
}

/// A warship's damage a calendar day to the scout it is on: the
/// battle's fire at a coarse step (232, `battle::coarse_hit`): `fight_seconds_per_day` of
/// its attacks on one target in reach, at combat strength `strength` (`combat_strength`:
/// the config's times ship tech), with the ship's color's multiplier on the
/// scout's type (1: no color beats a scout).
fn ship_damage(r: &Rules, kind: &str, scout: &str, strength: Fx) -> Fx {
    battle::coarse_hit(battle::shipped(), kind, scout, strength, r.p.scouts.fight_seconds_per_day)
}

/// The warships fighting scout `s` on day `d`: those after it whose trip has ended (596: they
/// stay on it from then on, through its darts).
pub fn hunters_here<'a>(ships: &'a [Warship], s: &Scout, d: u64) -> Vec<&'a Warship> {
    ships.iter().filter(|w| w.target == Some(s.number) && w.land <= d).collect()
}

/// Where warship `w` is on day `d`: at `at` once its trip is over (one on a darting scout counts as
/// at the dart's end already), or its share of the way there.
fn place(w: &Warship, d: u64) -> Point {
    if d >= w.land {
        return w.at;
    }
    let (gone, trip) = ((d - w.depart) as i64, (w.land - w.depart) as i64);
    let part = |a: Fx, b: Fx| a + (b - a).mul_ratio(gone, trip);
    Point { x: part(w.from.x, w.at.x), y: part(w.from.y, w.at.y) }
}

/// The warships `here`'s damage a calendar day to a scout of type `scout`.
pub fn hunters_hit(r: &Rules, here: &[&crate::state::Warship], scout: &str, strength: Fx) -> Fx {
    here.iter().fold(Fx::ZERO, |h, w| h + ship_damage(r, &w.kind, scout, strength))
}

/// Calendar days from point `a` to point `b` at battle speed `speed`: the distance over
/// `speed × travel_per_speed`, rounded up, at least one.
pub fn travel_days(r: &Rules, a: Point, b: Point, speed: Fx) -> u64 {
    let dist = ((a.x - b.x).sq() + (a.y - b.y).sq()).root();
    let per_day = (speed * r.p.scouts.travel_per_speed).max(Fx::EPSILON);
    (dist / per_day).ceil_int().max(1) as u64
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
/// at its own drawn point (`draw_point`, apart from the other scouts'). Only as many come as
/// `scouts_max` leaves room for; with no room the wave doesn't come: no note, and the next one
/// to come takes its number (608). Whether it came.
fn wave(r: &Rules, g: &mut GameState, sw: &mut Swarm, d: u64, number: u32) -> bool {
    let p = &r.p.scouts;
    let year = super::timeline::year_of(r, d);
    let types: Vec<&String> = p.scout_from.iter().filter(|(_, &y)| y <= year).map(|(k, _)| k).collect();
    let count =
        if number == 1 && sw.waves == 0 { p.first_wave_size } else { g.stream(SCOUTS).int_in(p.wave_min, p.wave_max) };
    let count = count.min(p.scouts_max.saturating_sub(sw.scouts.len() as u32));
    sw.waves += u32::from(count > 0);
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
    let dpy = r.p.economy.days_per_year as u32;
    let gap = g.stream(SCOUTS).int_in(p.wave_gap_min_years as u32 * dpy, p.wave_gap_max_years as u32 * dpy);
    sw.next_wave = d + u64::from(gap);
    if count > 0 {
        g.note("scouts", &format!("wave_{}_{}", sw.waves, count));
    }
    count > 0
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

/// (526, Matt) A retiring run's last credits, whole ones, go to Earth's shipyards: they join
/// the bank as ship points (`last_credits_points` each, once: neither the alert level nor the
/// output's multipliers touch them). Only once the Ships group is open, and none from the
/// arrival on. Returns what went, for the run's summary. `career::close_run`'s.
pub fn send_last_credits(r: &Rules, g: &mut GameState) -> Option<SentCredits> {
    if g.saga.victory || super::arrival::arrived(g) || !super::projects::ships_open(r, g) {
        return None;
    }
    // What a super timeline carries to the next run isn't left over.
    let left = g.amount(super::economy::CREDITS) - super::timeline::carried(r, g, super::economy::CREDITS);
    let credits = Fx::from_int(left.floor_int());
    let points = credits.checked_mul(r.p.scouts.last_credits_points).unwrap_or(Fx::MAX);
    if points <= Fx::ZERO {
        return None;
    }
    let sw = &mut g.saga.timeline.as_mut()?.swarm;
    sw.points = sw.points.saturating_add(points);
    let sent = sw.sent.get_or_insert_default();
    sent.total = sent.total.saturating_add(points);
    sent.left = sent.left.saturating_add(points);
    Some(SentCredits { credits, points })
}

/// Timeline 1's first scout, come in the retirement's gap being played (`gap`, its first day):
/// Earth's ships leave it alone until the next run begins, so its own kill never follows First
/// Contact at once (608, Matt: that one scout only; a second flight in the same gap is hunted).
fn held(s: &Scout, timeline: u32, gap: Option<u64>) -> bool {
    timeline == 1 && s.wave == 1 && gap.is_some_and(|from| s.arrived >= from)
}

/// The calendar's day `d` for the swarm (`timeline::tick` after the calendar moves, and
/// each day of a retirement's gap): a wave if one is due before the arrival;
/// production; scouts dart, their hunters with them; warships pick targets and set off; those
/// on their scout fire; then intel
/// rises by each scout alive, and Earth concern by its day's growth. `gap`: on a retirement's
/// day, the first day of its gap (rank then adds no concern, the talents'
/// `gap_concern_growth_mult` applies, and timeline 1's first scout, come in that gap, isn't
/// hunted until the next run begins: 608, [`held`]).
pub fn day(r: &Rules, g: &mut GameState, gap: Option<u64>) {
    let Some(t) = g.saga.timeline.as_ref() else { return };
    let (d, arrival, number) = (t.day, t.arrival, t.number);
    let k = points_per_year(r, g);
    let mut sw = std::mem::take(&mut g.saga.timeline.as_mut().expect("checked").swarm);
    let p = &r.p.scouts;
    let cfg = &battle::shipped().cfg;
    let in_gap = gap.is_some();
    let waves_before: Vec<u32> = sw.scouts.iter().map(|s| s.wave).collect();
    if d >= sw.next_wave && d < arrival && wave(r, g, &mut sw, d, number) {
        g.career.flags.insert(SEEN_FLAG.to_string());
    }
    // Production (250): the day's points (Earth production times concern's fill) go to the
    // yards; each ship finished joins the fleet at Earth.
    let made = (k * fill(r, &sw)).mul_ratio(1, r.p.economy.days_per_year);
    sw.points = sw.points.saturating_add(made);
    sw.made = sw.made.saturating_add(made);
    sw.made_full = sw.made_full.saturating_add(k.mul_ratio(1, r.p.economy.days_per_year));
    let mut yard = battle::fleet::Yard {
        bank: sw.points,
        sent: sw.sent.as_ref().map_or(Fx::ZERO, |s| s.left),
        building: std::mem::take(&mut sw.building),
        spent: std::mem::take(&mut sw.spent),
    };
    let done = yard.day(cfg, d, || super::earth_tech::open_ships(g));
    (sw.points, sw.building, sw.spent) = (yard.bank, yard.building, yard.spent);
    if let Some(s) = &mut sw.sent {
        s.left = yard.sent;
    }
    // Timeline 1's yards build from the reveal (325), but their launches are told only
    // from the first scout on (329, Matt Dec 11): the player meets the swarm first.
    let told = g.career.flags.contains(SEEN_FLAG);
    for id in done {
        if told {
            g.note("warships", &format!("launched_{id}"));
        }
        sw.ships.push(new_ship(id, d, false));
    }
    // Scouts: one whose dwell is up darts to a new point, away from its last and the
    // other scouts'. The ships on it go with it, and those on their way still arrive on the
    // day their trip ends (596).
    for i in 0..sw.scouts.len() {
        let s = &sw.scouts[i];
        if d < s.leave {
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
        for w in sw.ships.iter_mut().filter(|w| w.target == Some(number)) {
            w.at = to;
        }
    }
    // Warships: a ship keeps its scout while it lives; a free one takes the live scout
    // with the fewest ships (the earliest on a tie) and sets off for it from where it is, in
    // one trip; with no scout to hunt it goes home to Earth.
    let alive: Vec<u32> = sw.scouts.iter().filter(|s| !held(s, number, gap)).map(|s| s.number).collect();
    let mut count: BTreeMap<u32, u32> = alive.iter().map(|n| (*n, 0)).collect();
    for w in &mut sw.ships {
        if w.target.is_some_and(|n| !alive.contains(&n)) {
            w.target = None;
        }
        if let Some(n) = w.target {
            *count.get_mut(&n).expect("alive") += 1;
        }
    }
    for w in sw.ships.iter_mut().filter(|w| w.target.is_none()) {
        let goal = match count.iter().min_by(|a, b| a.1.cmp(b.1).then(a.0.cmp(b.0))) {
            Some((&n, _)) => {
                w.target = Some(n);
                *count.get_mut(&n).expect("alive") += 1;
                sw.scouts.iter().find(|s| s.number == n).expect("alive").at
            }
            // Home already, or on its way there.
            None if w.at == HOME => continue,
            None => HOME,
        };
        let from = place(w, d);
        let speed = cfg.ship(&w.kind).map(|s| s.class.speed).unwrap_or(Fx::ONE);
        (w.from, w.at, w.depart, w.land) = (from, goal, d, d + travel_days(r, from, goal, speed));
    }
    // Fire: every warship on its scout hits it, at Earth's combat strength (ship tech, 250).
    // The swarm's intel doesn't lessen it (608, Matt).
    let ours = combat_strength(r, g);
    let mut kept = Vec::with_capacity(sw.scouts.len());
    for mut s in std::mem::take(&mut sw.scouts) {
        s.hull -= hunters_hit(r, &hunters_here(&sw.ships, &s, d), &s.kind, ours);
        if s.hull > Fx::ZERO {
            kept.push(s);
            continue;
        }
        sw.destroyed += 1;
        g.note("scouts", &format!("destroyed_{}", s.number));
        sw.gone.push(gone_row(&s, d, "destroyed"));
    }
    sw.scouts = kept;
    // A wave whose last scout was destroyed today closes (250: a beat
    // the screen announces).
    let mut closed: Vec<u32> = waves_before.into_iter().filter(|w| !sw.scouts.iter().any(|s| s.wave == *w)).collect();
    closed.dedup();
    for w in closed {
        g.note("scouts", &format!("cleared_{w}"));
    }
    // The scouts' intel, less the Swarm Jammer's (248) once built, never below 0.
    sw.intel = intel_after_day(r, g, sw.intel, sw.scouts.len());
    // Earth concern rises, never past full, never down.
    let gap = if in_gap { crate::modifiers::modifier(r, g, "gap_concern_growth_mult") } else { Fx::ONE };
    let before = sw.concern;
    sw.concern = sw.concern.saturating_add(concern_per_day(r, g, &sw, in_gap) * gap).min(p.concern_max);
    let terms = concern_terms(r, g, &sw, in_gap);
    let added = sw.concern - before;
    credit_concern(&mut sw, &terms, added);
    g.saga.timeline.as_mut().expect("checked").swarm = sw;
}
