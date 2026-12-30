//! The swarm's scouts, its intel and Earth's warships (docs/rules/scouts.md): what the
//! space battle screen and the adversary panel's Swarm card draw. Positions are points
//! round Earth (241), in the battle field's units with Earth at the origin; a unit under
//! way is drawn between `from` and `at` by the calendar day (the client's tween, no rule).

use serde::Serialize;
use std::collections::BTreeMap;

use super::numbers::capitalize;
use crate::battle;
use crate::fx::Fx;
use crate::modules::{arrival, earth_tech, scouts};
use crate::rules::Rules;
use crate::state::{GameState, Point, ScoutGone, SentPoints, WaveFight};

#[derive(Debug, Clone, Serialize)]
pub struct SwarmView {
    /// The calendar day now (units under way are drawn by it).
    pub day: u64,
    pub days_per_year: i64,
    /// Waves come this timeline, and scouts come, destroyed and escaped.
    pub waves: u32,
    pub arrived: u32,
    pub destroyed: u32,
    pub escaped: u32,
    /// The swarm's intel, its rank, the strength the rank gives against human ships,
    /// the intel the next rank needs, and what the scouts here add a day.
    pub intel: Fx,
    pub rank: u32,
    pub strength: Fx,
    /// Its strength in an arrival battle (`scouts::arrival_strength`: the waves' swarm scale
    /// times `strength`), the multiplier the wave estimates use (329: the Space card showed
    /// intel's alone under a Wave 1 estimate 1.9 times it).
    pub arrival_strength: Fx,
    /// The intel the current rank started at (the intel bar's left end).
    pub rank_at: Fx,
    pub next_rank_at: Fx,
    pub intel_per_day: Fx,
    /// Intel one scout adds a day (`scouts::intel_per_scout`; `intel_per_day` is it × the
    /// scouts here).
    pub intel_per_scout: Fx,
    /// Years a scout has before it teleports away.
    pub escape_years: i64,
    /// (377) The calendar day the timeline's first flight of scouts comes (`first_year`'s
    /// first day, every timeline): the Adversaries card's "from" date.
    pub first_flight_day: u64,
    /// Earth concern's bar (226): concern now, the bar when full, its fill, and what it
    /// gains a day now (0 once full).
    pub concern: Fx,
    pub concern_max: Fx,
    pub concern_fill: Fx,
    pub concern_per_day: Fx,
    /// What concern gains a day, by source (250): the Deep Space Telescope, each axis's
    /// ranks, the scouts here (those that apply), then the growth multipliers' share.
    pub concern_parts: Vec<PartView>,
    /// The alert level now by what built it (Matt, Dec 14): the opening fill, each source's
    /// rises so far, a talent's one-off adds (`Swarm::concern_from`), largest first.
    pub concern_built: Vec<PartView>,
    /// Earth's production: Earth production's ship points a
    /// year (full), the warship output a year (production times the bar's fill), the points
    /// made and not yet drawn by a ship, and the next ship and its cost.
    pub points_per_year: Fx,
    pub output_per_year: Fx,
    pub points: Fx,
    /// (526) The ship points retired runs' last credits gave this timeline, all and unspent;
    /// `points` leaves the unspent ones out, since they lay no keel.
    pub sent: Option<SentPoints>,
    pub next_ship: Option<String>,
    /// The next ship's draw a day (`fleet::keel_rate`): its keel is laid once the unspent
    /// points cover it.
    pub next_ship_per_day: Fx,
    /// Earth production by source (255): the base and the years' growth (ship points a year
    /// before the level multipliers); what the production a year grows a year now
    /// (`production_growth` times the level multiplier); the level multiplier and its
    /// sources (Industry's capstone).
    pub production_parts: Vec<PartView>,
    pub production_growth_per_year: Fx,
    pub production_mult_parts: Vec<PartView>,
    /// Ships under construction (250), oldest keel first, and the days each open type
    /// takes (255: one build time per type).
    pub building: Vec<KeelView>,
    pub build_days: BTreeMap<String, u32>,
    /// Earth ship tech (250): human ships' hull and fire multiplier, and its sources.
    pub ship_tech: Fx,
    pub ship_tech_parts: Vec<PartView>,
    /// Human ships' combat strength (`scouts::combat_strength`: the battle config's times
    /// ship tech), the arrival battle's own.
    pub combat_strength: Fx,
    /// Earth's fleet strength estimate at the hull it has now (258, 344, 348:
    /// `scouts::fleet_strength`, the rules' own) and the next wave's at today's intel
    /// (`scouts::wave_strength`; none for a wave not known yet, [`known`]). `next_wave` is 1
    /// until a wave is beaten, 0 once none is left to come.
    pub fleet_strength: Fx,
    pub next_wave: u32,
    pub next_wave_strength: Option<Fx>,
    /// Intel the Swarm Jammer takes a day (250; 0 unless complete).
    pub jammer_per_day: Fx,
    /// What intel will change by in a day as things stand (252): the scouts' gain less the
    /// Jammer's take, which stops at 0 (`scouts::intel_after_day`).
    pub intel_change_per_day: Fx,
    /// Warships by type id (alphabetical).
    pub fleet: BTreeMap<String, u32>,
    /// The warship types production may build now (232: the start's and those Earth Tech
    /// opened), in the battle config's order.
    pub open: Vec<String>,
    /// (552) An Earth Tech row not reached yet opens a type `open` lacks.
    pub more_to_open: bool,
    /// The box scouts' points are drawn from (the screen frames it whole) and Earth's
    /// clear disc in it, in field units.
    pub area: AreaView,
    pub scouts: Vec<ScoutView>,
    pub ships: Vec<WarshipView>,
    pub gone: Vec<ScoutGone>,
    /// The battle at the arrival (232, arrival.md).
    pub battle: ArrivalView,
}

/// The arrival's battle: begun, the day the next wave comes, the waves in all, the
/// calendar's repair (days to mend a ship from no hull to full) and the gap between waves,
/// and each wave fought (the view replays the newest).
#[derive(Debug, Clone, Serialize)]
pub struct ArrivalView {
    pub begun: bool,
    pub next: Option<u64>,
    pub waves: u32,
    /// What each wave [`known`] would bring at today's intel (542), the first first.
    pub makeup: Vec<WaveMakeup>,
    /// (555) Today's fleet against the waves met, once timeline 1 is over.
    pub ahead: Option<super::BattleAhead>,
    pub repair_days: i64,
    pub gap_days: u64,
    pub fights: Vec<WaveFight>,
    /// Each fight's battle summary (273, `battle_summary`), in the same order.
    pub summaries: Vec<super::BattleSummary>,
}

/// One arrival wave's units at today's intel (542): the types the colors fight, then the rest.
#[derive(Debug, Clone, Serialize)]
pub struct WaveMakeup {
    pub wave: u32,
    /// Its strength (`scouts::wave_strength`).
    pub strength: Fx,
    pub units: Vec<WaveUnitView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WaveUnitView {
    pub kind: String,
    pub name: String,
    pub count: u32,
    /// Its part of the wave's strength (0 to 1).
    pub share: Fx,
    /// The color that beats it (a track's id and name); none for the neutral ones.
    pub beaten_by: Option<super::fleet_mix::ColorView>,
}

/// (555, Matt) The player is told of a wave once it has been fought in some timeline; of the
/// first from the start, since Busy Skies asks for its strength.
fn known(g: &GameState, wave: u32) -> bool {
    wave == 1 || arrival::met(g, wave)
}

/// Wave `wave` (1-based) at today's intel.
fn makeup(r: &Rules, g: &GameState, wave: usize, rank: u32) -> WaveMakeup {
    let rules = battle::shipped();
    let mut count: BTreeMap<&str, u32> = BTreeMap::new();
    let extra = arrival::extra(r, rank);
    for u in rules.cfg.waves.list[wave - 1].units.iter().chain(&extra) {
        *count.entry(u.unit.as_str()).or_insert(0) += u.count;
    }
    let part = |id: &str, n: u32| battle::unit_strength(rules, id).mul_int(i64::from(n));
    let total = count.iter().fold(Fx::ZERO, |s, (id, n)| s + part(id, *n));
    let mut units: Vec<WaveUnitView> = rules
        .cfg
        .enemies
        .iter()
        .filter_map(|e| Some((e, *count.get(e.id.as_str())?)))
        .map(|(e, n)| WaveUnitView {
            kind: e.id.clone(),
            name: e.name.clone(),
            count: n,
            share: if total > Fx::ZERO { part(&e.id, n) / total } else { Fx::ZERO },
            beaten_by: super::fleet_mix::beats(&e.id),
        })
        .collect();
    units.sort_by_key(|u| u.beaten_by.is_none());
    WaveMakeup { wave: wave as u32, strength: scouts::wave_strength(r, g, wave), units }
}

/// One line of a breakdown: its label and amount.
#[derive(Debug, Clone, Serialize)]
pub struct PartView {
    pub label: String,
    pub amount: Fx,
}

/// A ship under construction (250): its type, the day its keel was laid, the points drawn
/// and its cost, what it draws a day at today's output, and the days to finish at that
/// (none while output can't reach it).
#[derive(Debug, Clone, Serialize)]
pub struct KeelView {
    pub kind: String,
    pub laid: u64,
    pub done: Fx,
    pub cost: Fx,
    pub per_day: Fx,
    pub eta_days: Option<u64>,
    /// (596) It takes longer than its full draw a day would: output is short of the draws.
    pub slowed: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct AreaView {
    pub half_width: i64,
    pub half_height: i64,
    pub clear: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScoutView {
    pub number: u32,
    pub kind: String,
    pub name: String,
    pub wave: u32,
    pub hull: Fx,
    pub max_hull: Fx,
    pub arrived: u64,
    /// The calendar day it teleports away unless destroyed first.
    pub escapes: u64,
    pub from: Point,
    pub at: Point,
    pub depart: u64,
    pub land: u64,
    pub leave: u64,
    /// Warships after it now, those fighting it (their trip to it over), and
    /// the hull they take off it a day (after intel).
    pub hunters: u32,
    pub ships_here: u32,
    pub damage_per_day: Fx,
}

#[derive(Debug, Clone, Serialize)]
pub struct WarshipView {
    pub kind: String,
    pub from: Point,
    pub at: Point,
    pub depart: u64,
    pub land: u64,
    pub target: Option<u32>,
    /// Hull left and full (232: an arrival wave hurts it, the calendar mends it).
    pub hull: Fx,
    pub max_hull: Fx,
}

/// From a scout's first coming in the career (`scouts::SEEN_FLAG`) while a timeline runs.
pub fn build(r: &Rules, g: &GameState) -> Option<SwarmView> {
    let t = g.saga.timeline.as_ref()?;
    if !g.career.flags.contains(scouts::SEEN_FLAG) {
        return None;
    }
    let sw = &t.swarm;
    let cfg = &battle::shipped().cfg;
    let p = &r.p.scouts;
    let d = t.day;
    let rank = scouts::rank(r, sw.intel);
    let strength = scouts::strength(r, rank);
    let dpy = r.p.economy.days_per_year;
    let open = earth_tech::open_ships(g);
    let next_ship = battle::fleet::next_type(&open, &sw.spent).cloned();
    let ours = scouts::combat_strength(r, g);
    // The wave the arrival fights next (as `arrival::day` numbers it); 0 with none left.
    let next_wave = Some(t.battle.fights.len() as u32 + 1).filter(|&w| w as usize <= cfg.waves.list.len()).unwrap_or(0);
    let parts = |key: &str| -> Vec<PartView> {
        crate::modifiers::modifier_sources(r, g, key)
            .into_iter()
            .map(|(s, x)| PartView { label: s.label(), amount: x })
            .collect()
    };
    let output_per_year = scouts::output_per_year(r, g);
    let etas = battle::fleet::keel_etas(cfg, &sw.building, sw.points, output_per_year.mul_ratio(1, dpy));
    let building = sw
        .building
        .iter()
        .zip(etas)
        .map(|(k, (per_day, eta_days))| KeelView {
            kind: k.kind.clone(),
            laid: k.laid,
            done: k.done,
            cost: cfg.ship(&k.kind).map_or(Fx::ZERO, |s| s.class.cost),
            per_day,
            eta_days,
            slowed: battle::fleet::full_draw_days(cfg, k).is_some_and(|full| eta_days.is_none_or(|d| d > full)),
        })
        .collect();
    let concern_label = |t: scouts::ConcernTerm| match t {
        scouts::ConcernTerm::Rank { axis, rank } => format!("{} rank {rank}, only during a run", capitalize(&axis)),
        scouts::ConcernTerm::Scouts(n) => format!("{n} {} here", if n == 1 { "scout" } else { "scouts" }),
        scouts::ConcernTerm::Telescope => "Deep Space Telescope".to_string(),
    };
    let production_label = |t: scouts::ProductionTerm| match t {
        scouts::ProductionTerm::Base => "Earth's base".to_string(),
        scouts::ProductionTerm::Growth(years) => {
            format!("{} years' growth since {}", years.floor_int(), r.p.timeline.start_year)
        }
    };
    let mut concern_parts: Vec<PartView> = scouts::concern_terms(r, g, sw, false)
        .into_iter()
        .map(|(t, x)| PartView { label: concern_label(t), amount: x })
        .collect();
    // The growth multiplier's share (the Cortex's, 266; Society's track passive, 270) as its
    // own part, named by its sources, so the parts sum to the total.
    let summed = concern_parts.iter().fold(Fx::ZERO, |s, p| s.saturating_add(p.amount));
    let talents = scouts::concern_per_day(r, g, sw, false) - summed;
    if talents != Fx::ZERO {
        let names: Vec<String> = crate::modifiers::modifier_sources(r, g, "earth_concern_growth_mult")
            .into_iter()
            .map(|(s, _)| s.label())
            .collect();
        let label = if names.is_empty() { "Growth multipliers".to_string() } else { names.join(", ") };
        concern_parts.push(PartView { label, amount: talents });
    }
    let built_label = |k: &str| match k {
        scouts::START_KEY => "Start of the timeline".to_string(),
        scouts::TALENTS_KEY => "Talents".to_string(),
        "telescope" => "Deep Space Telescope".to_string(),
        "scouts" => "Scouts".to_string(),
        k => k.strip_prefix("rank:").map_or_else(|| k.to_string(), |a| format!("{} ranks", capitalize(a))),
    };
    let mut concern_built: Vec<PartView> = sw
        .concern_from
        .iter()
        .filter(|(_, x)| **x > Fx::ZERO)
        .map(|(k, x)| PartView { label: built_label(k), amount: *x })
        .collect();
    concern_built.sort_by_key(|p| std::cmp::Reverse(p.amount));
    let production_parts = scouts::production_terms(r, sw, d)
        .into_iter()
        .map(|(t, x)| PartView { label: production_label(t), amount: x })
        .collect();
    let mut fleet: BTreeMap<String, u32> = BTreeMap::new();
    for w in &sw.ships {
        *fleet.entry(w.kind.clone()).or_insert(0) += 1;
    }
    let scouts_view = sw
        .scouts
        .iter()
        .map(|s| {
            let here = scouts::hunters_here(&sw.ships, s, d);
            let hit = scouts::hunters_hit(r, &here, &s.kind, ours);
            ScoutView {
                number: s.number,
                kind: s.kind.clone(),
                name: cfg.enemy(&s.kind).map(|e| e.name.clone()).unwrap_or_default(),
                wave: s.wave,
                hull: s.hull,
                max_hull: s.max_hull,
                arrived: s.arrived,
                escapes: s.arrived + scouts::escape_days(r),
                from: s.from,
                at: s.at,
                depart: s.depart,
                land: s.land,
                leave: s.leave,
                hunters: sw.ships.iter().filter(|w| w.target == Some(s.number)).count() as u32,
                ships_here: here.len() as u32,
                damage_per_day: hit / strength,
            }
        })
        .collect();
    Some(SwarmView {
        day: d,
        days_per_year: dpy,
        waves: sw.waves,
        arrived: sw.arrived,
        destroyed: sw.destroyed,
        escaped: sw.escaped,
        intel: sw.intel,
        rank,
        strength,
        arrival_strength: scouts::arrival_strength(r, rank),
        rank_at: p.intel_per_rank.mul_int(i64::from(rank)),
        next_rank_at: p.intel_per_rank.mul_int(i64::from(rank) + 1),
        intel_per_day: crate::modules::scouts::intel_per_scout(r, g).mul_int(sw.scouts.len() as i64),
        intel_per_scout: crate::modules::scouts::intel_per_scout(r, g),
        escape_years: p.escape_years,
        first_flight_day: crate::modules::timeline::day_of_year(r, p.first_year),
        concern: sw.concern,
        concern_max: p.concern_max,
        concern_fill: scouts::fill(r, sw),
        concern_per_day: if sw.concern < p.concern_max { scouts::concern_per_day(r, g, sw, false) } else { Fx::ZERO },
        concern_parts,
        concern_built,
        points_per_year: scouts::points_per_year(r, g),
        output_per_year,
        points: sw.points - sw.sent.map_or(Fx::ZERO, |s| s.left),
        sent: sw.sent,
        next_ship_per_day: next_ship
            .as_ref()
            .filter(|id| cfg.ship(id).is_some())
            .map_or(Fx::ZERO, |id| battle::fleet::keel_rate(cfg, id)),
        next_ship,
        production_parts,
        production_growth_per_year: p.production_growth * crate::modifiers::modifier(r, g, "earth_production_mult"),
        production_mult_parts: parts("earth_production_mult"),
        building,
        build_days: open.iter().map(|s| (s.clone(), battle::fleet::build_days(cfg, s))).collect(),
        ship_tech: scouts::ship_tech(r, g),
        ship_tech_parts: parts("warship_strength_mult"),
        combat_strength: ours,
        fleet_strength: scouts::fleet_strength(r, g),
        next_wave,
        next_wave_strength: known(g, next_wave).then(|| scouts::wave_strength(r, g, next_wave as usize)),
        jammer_per_day: if crate::modules::career::flag_set(g, scouts::JAMMER_FLAG) {
            p.jammer_intel_per_day
        } else {
            Fx::ZERO
        },
        intel_change_per_day: scouts::intel_after_day(r, g, sw.intel, sw.scouts.len()) - sw.intel,
        fleet,
        more_to_open: earth_tech::more_ships(&open),
        open,
        area: AreaView { half_width: p.area_half_width, half_height: p.area_half_height, clear: p.area_clear },
        scouts: scouts_view,
        ships: sw
            .ships
            .iter()
            .map(|w| WarshipView {
                kind: w.kind.clone(),
                from: w.from,
                at: w.at,
                depart: w.depart,
                land: w.land,
                target: w.target,
                hull: w.hull,
                max_hull: arrival::full_hull(&w.kind),
            })
            .collect(),
        gone: sw.gone.clone(),
        battle: ArrivalView {
            begun: t.battle.begun,
            next: t.battle.next,
            waves: cfg.waves.list.len() as u32,
            makeup: (1..=cfg.waves.list.len()).filter(|&w| known(g, w as u32)).map(|w| makeup(r, g, w, rank)).collect(),
            ahead: super::battle_ahead::build(r, g),
            repair_days: r.p.arrival.repair_days,
            gap_days: arrival::gap_days(r),
            fights: t.battle.fights.clone(),
            summaries: t.battle.fights.iter().map(|f| super::battle_summary(r, f)).collect(),
        },
    })
}
