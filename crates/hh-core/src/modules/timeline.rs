//! **timeline** (variant `draft`): Act 2's loop spine (216) and the later acts'
//! draft (042) (docs/rules/timeline.md). The calendar (a date from Act 2 on),
//! the swarm's fixed arrival and its battle, the fall and the temporal reset
//! (the mind sent back), the timeline records passed down; the startup program's
//! load at a run's start (293), the vault, the super timeline and the Dyson-sphere ending (Earth
//! Tech, which the timeline holds, is `earth_tech`). Everything here waits on the
//! swarm's reveal (the flag the quest Deep Space Telescope sets), so Act 1 never meets it.

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{content, AXES};
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::{Career, GameState, ProjectBook, Timeline, TimelineEnd, VarLife};
use std::collections::BTreeMap;

/// The flag the quest Deep Space Telescope sets: the swarm is discovered and
/// the calendar starts. A career flag: every later timeline runs its calendar
/// from its first day, Telescope rebuilt or not (the rebuild gives only its passive).
pub const REVEAL_FLAG: &str = "swarm_revealed";
/// The career flag opening the vault (the draft Act 4; content sets it).
pub const VAULT_FLAG: &str = "vault";
/// The vault's resource.
pub const TACHYON: &str = "tachyon";
/// The project whose completion turns the super timeline's arrival into victory.
pub const DYSON: &str = "dyson_sphere";
/// The act whose reaching lets a later swarm be repelled (the draft false
/// victory, Act 3): before it, every arrival is fought (232, the `arrival` module).
pub const REPEL_FROM_ACT: u32 = 3;

pub static DEF: ModuleDef = ModuleDef {
    id: "timeline",
    variants: &[VariantDef {
        name: "draft",
        params: &[
            param("start_year", K::Int, Some(("0", "100000")), "the calendar's first year: Act 1, uncounted, spans it to act2_year, and shipyard output grows from it"),
            param("act2_year", K::Int, Some(("0", "100000")), "the year every timeline starts in, on its first day (timeline 1's: the reveal, Act 2's start)"),
            param("arrival_year", K::Int, Some(("0", "100000")), "the swarm arrives on the first day of this year, the same date in every timeline (before entanglement)"),
            param("entangle_mult", K::Fx, Some(("1", "100")), "the swarm's strength once it learns entanglement (after the first false victory)"),
            param("repel_science", K::Fx, Some(("0", "100000000")), "Earth Tech made this timeline that repels the swarm once, from Act 3"),
            param("return_days", K::Int, Some(("1", "10000000")), "calendar days until a repelled swarm returns"),
            param("super_tachyon", K::Fx, Some(("0", "100000000")), "tachyon in the vault a super timeline spends"),
            param("super_arrival_days", K::Int, Some(("1", "10000000")), "calendar days to the swarm in a super timeline"),
            param("super_carry", K::FxMap, Some(("0", "1")), "fraction of each resource a super timeline's retirement keeps for the next run"),
            param("record_credit_scale", K::Fx, Some(("1", "1000000000000")), "the credit record's multiplier is (1 + C / this) ^ record_credit_power, C a timeline's credits before the record's own multiplier"),
            param("record_credit_power", K::Fx, Some(("0", "1")), "the power the credit record grows by: it slows, and never stops"),
            param("record_cross_per_rank", K::Fx, Some(("0", "100")), "per record rank: the axis's Fund cross-penalty is divided by 1 + this × rank"),
            param("record_focus_max", K::Fx, Some(("0", "1")), "the Earth Tech record's most base control (Focus share): its base approaches this"),
            param("record_focus_half", K::Fx, Some(("1", "1000000000000")), "a timeline's Earth Tech made that gives half the Earth Tech record's most base control"),
            param("record_wave_bonus", K::Fx, Some(("0", "100")), "per arrival wave won in a timeline: its wave bonus, 1 + this × waves, multiplies each of its records' effects"),
        ],
        rng: &[],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub start_year: i64,
    pub act2_year: i64,
    pub arrival_year: i64,
    pub entangle_mult: Fx,
    pub repel_science: Fx,
    pub return_days: u64,
    pub super_tachyon: Fx,
    pub super_arrival_days: u64,
    pub super_carry: BTreeMap<String, Fx>,
    pub record_credit_scale: Fx,
    pub record_credit_power: Fx,
    pub record_cross_per_rank: Fx,
    pub record_focus_max: Fx,
    pub record_focus_half: Fx,
    pub record_wave_bonus: Fx,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        let super_carry = mc.fx_map("super_carry");
        if let Some(bad) = super_carry.keys().find(|r| content().resource(r).is_none()) {
            return Err(format!("config: timeline.super_carry: unknown resource {bad:?}"));
        }
        let p = Params {
            start_year: mc.int("start_year"),
            act2_year: mc.int("act2_year"),
            arrival_year: mc.int("arrival_year"),
            entangle_mult: mc.fx("entangle_mult"),
            repel_science: mc.fx("repel_science"),
            return_days: mc.int("return_days") as u64,
            super_tachyon: mc.fx("super_tachyon"),
            super_arrival_days: mc.int("super_arrival_days") as u64,
            super_carry,
            record_credit_scale: mc.fx("record_credit_scale"),
            record_credit_power: mc.fx("record_credit_power"),
            record_cross_per_rank: mc.fx("record_cross_per_rank"),
            record_focus_max: mc.fx("record_focus_max"),
            record_focus_half: mc.fx("record_focus_half"),
            record_wave_bonus: mc.fx("record_wave_bonus"),
        };
        if !(p.start_year <= p.act2_year && p.act2_year < p.arrival_year) {
            return Err("config: timeline: needs start_year <= act2_year < arrival_year".into());
        }
        Ok(p)
    }
}

/// The vault is open: its flag, set by its quest (The Vault), holds.
pub fn vault_open(g: &GameState) -> bool {
    super::career::flag_set(g, VAULT_FLAG)
}

/// The swarm's strength: 1, or `entangle_mult` once it learned entanglement
/// (the false victory's later escalation). The arrival's day divides by it.
fn strength(r: &Rules, g: &GameState) -> Fx {
    if g.saga.entangled {
        r.p.timeline.entangle_mult
    } else {
        Fx::ONE
    }
}

/// The calendar day of the first day of `year` (day 0 is `start_year`'s first day).
pub fn day_of_year(r: &Rules, year: i64) -> u64 {
    ((year - r.p.timeline.start_year).max(0) * r.p.economy.days_per_year) as u64
}

/// The calendar day every timeline starts on: `act2_year`'s first (598, Matt).
pub fn first_day(r: &Rules) -> u64 {
    day_of_year(r, r.p.timeline.act2_year)
}

/// `days` days as fractional years (`days_per_year` to the year, floored to an `Fx`).
pub fn years(r: &Rules, days: u64) -> Fx {
    Fx::from_int(days as i64).mul_ratio(1, r.p.economy.days_per_year)
}

/// The calendar year of calendar day `day`.
pub fn year_of(r: &Rules, day: u64) -> i64 {
    r.p.timeline.start_year + day as i64 / r.p.economy.days_per_year
}

/// The calendar year now (`None` before the reveal: Act 1 has no calendar).
pub fn year(r: &Rules, g: &GameState) -> Option<i64> {
    g.saga.timeline.as_ref().map(|t| year_of(r, t.day))
}

/// (582, 594) The scene `scene` has come in this career, now or before: an act scene once its act's
/// first quest opened; ATLAS's once he is met; a `year` or `scouts` beat from its first occasion on (the
/// calendar at its year, or its wave of scouts here, in the first timeline of its span; every later
/// timeline is past it). The content check allows no other kind.
pub fn scene_come(r: &Rules, g: &GameState, scene: &str) -> bool {
    use crate::content::SceneTrigger as T;
    let Some(s) = content().scenes.iter().find(|s| s.id == scene) else { return false };
    let since = |from: u32, now: &dyn Fn(&Timeline) -> bool| {
        g.saga.timeline.as_ref().is_some_and(|t| t.number > from || (t.number == from && now(t)))
    };
    match &s.trigger {
        None => {
            content().acts.iter().any(|a| Some(a.act) == s.act && super::events::quest_open_or_done(g, &a.opens_with))
        }
        Some(T::AtlasMet) => super::atlas::met(g),
        Some(T::Year { year, timelines }) => since(timelines.from, &|t| year_of(r, t.day) >= i64::from(*year)),
        Some(T::Scouts { waves, timelines, .. }) => since(timelines.from, &|t| t.swarm.waves >= waves.from),
        Some(T::Fall { .. } | T::ScoutKills { .. }) => false,
    }
}

/// How many occasions of the big beats (content scenes' triggers, `content::SceneTrigger`)
/// have come, every trigger kind: a `year` beat once its timeline's calendar reaches its
/// year; a `scouts` beat at each wave in its span this timeline (a `once` one until a timeline
/// whose scouts reached its span has ended); a `scout_kills` beat at each
/// scout destroyed in its span this timeline, until a timeline with a kill has ended (the
/// beat plays once a career, 261); a `fall` beat at each fall in its span; the
/// `atlas_met` beat once ATLAS is met. A change is a beat due (the page's fast play stops on
/// its day). It counts occasions only: whether a beat plays (a kill beat once a career, none
/// under the autopilot) is the page's told record's.
pub fn beats_met(r: &Rules, g: &GameState) -> usize {
    use crate::content::{SceneTrigger, Span};
    let within = |n: u32, s: &Span| n >= s.from && s.to.is_none_or(|to| n <= to);
    let count = |upto: u32, s: &Span| (1..=upto).filter(|&n| within(n, s)).count();
    let t = g.saga.timeline.as_ref();
    let falls = u32::try_from(super::events::falls(g)).unwrap_or(u32::MAX);
    // A kill beat plays once a career, in the first timeline that destroys a scout (261):
    // after a timeline with a kill has ended, no later kill is its occasion.
    let killed_before = g.saga.history.iter().any(|e| e.scouts.iter().any(|s| s.outcome == "destroyed"));
    content()
        .scenes
        .iter()
        .filter_map(|s| s.trigger.as_ref())
        .map(|tr| match (tr, t) {
            (SceneTrigger::Fall { falls: span }, _) => count(falls, span),
            (SceneTrigger::AtlasMet, _) => usize::from(super::atlas::met(g)),
            (_, None) => 0,
            (SceneTrigger::Year { year, timelines }, Some(t)) => {
                usize::from(within(t.number, timelines) && year_of(r, t.day) >= i64::from(*year))
            }
            // 357: a `once` scouts beat's occasions only until a timeline whose scouts reached
            // its waves has ended.
            (SceneTrigger::Scouts { waves, timelines, once }, Some(t))
                if within(t.number, timelines)
                    && !(*once && g.saga.history.iter().any(|e| e.scouts.iter().any(|s| within(s.wave, waves)))) =>
            {
                count(t.swarm.waves, waves)
            }
            (SceneTrigger::ScoutKills { kills, timelines }, Some(t))
                if within(t.number, timelines) && !killed_before =>
            {
                count(t.swarm.destroyed, kills)
            }
            _ => 0,
        })
        .sum()
}

/// Starts timeline `number`. Its calendar runs from `act2_year`'s first day ([`first_day`];
/// 598), timeline 1's from the reveal. The swarm
/// arrives on `arrival_year`'s first day, every timeline: nothing pushes it.
/// Only entanglement (after the draft false victory) brings it sooner, by its
/// strength; a super timeline's comes its own `super_arrival_days` after its start.
fn start_timeline(r: &Rules, g: &mut GameState, number: u32, super_timeline: bool) {
    let p = &r.p.timeline;
    let strength = strength(r, g);
    // Timeline 1 starts the eve of `act2_year`: the tick that starts it moves it a day, so
    // the run Act 1's end opens reads 2120, day 1 on its day 0 (288), as every later one's does.
    let day = if number == 1 { first_day(r).saturating_sub(1) } else { first_day(r) };
    let arrival = if super_timeline {
        day.saturating_add(p.super_arrival_days)
    } else {
        let base = Fx::from_int(day_of_year(r, p.arrival_year) as i64);
        (base / strength).floor_int().max(0) as u64
    };
    let arrival = arrival.max(day + 1);
    let first_run = g.career.run_number;
    let mut t = Timeline { number, day, arrival, super_timeline, first_run, ..Default::default() };
    super::scouts::timeline_start(r, &mut t);
    if number == 1 {
        t.chronicle = crate::chronicle::act1_handover(g, day + 1);
    }
    if super_timeline {
        // Its projects survive (`end_timeline`): those already completed aren't this one's.
        t.projects_carried = content()
            .projects
            .iter()
            .filter(|p| p.scope == crate::content::Scope::Timeline)
            .map(|p| (p.id.clone(), super::projects::completions(g, p)))
            .filter(|&(_, n)| n > 0)
            .collect();
    }
    g.saga.timeline = Some(t);
    super::earth_tech::start_tracks(r, g);
    crate::chronicle::timeline_start(r, g);
    g.note("timeline", &format!("timeline_{number}"));
}

/// The last step of the day: the calendar starts at the discovery (the Telescope),
/// Earth Tech has its day (`earth_tech::day`), the calendar advances and
/// meets the swarm on its day (not in Sandbox: the date stands).
pub fn tick(r: &Rules, g: &mut GameState) {
    if g.saga.victory {
        return;
    }
    if g.saga.timeline.is_none() {
        if !super::career::flag_set(g, REVEAL_FLAG) {
            return;
        }
        start_timeline(r, g, 1, false);
    }
    super::earth_tech::day(r, g);
    if g.run.sandbox {
        // Sandbox (`cheat.rs`): the date stands, so no scouts, waves, arrival, or Earth
        // production and concern changes.
        return;
    }
    g.saga.timeline.as_mut().expect("started above").day += 1;
    crate::chronicle::fresh_run(g);
    crate::chronicle::day(r, g, false);
    super::scouts::day(r, g, None);
    super::events::fire_cards(r, g);
    let t = g.saga.timeline.as_ref().expect("started above");
    if !t.battle.begun && (t.day < t.arrival || !arrive(r, g)) {
        return;
    }
    // From the arrival: the calendar's repair, and the wave due today (232). The last
    // wave beaten ends the timeline too (Matt, message 7409: a temporal reset, `won`).
    match super::arrival::day(r, g) {
        super::arrival::Day::Holds => {}
        super::arrival::Day::Fell => end_timeline(r, g, "fell"),
        super::arrival::Day::Won => end_timeline(r, g, "won"),
    }
}

/// The act the main quest line has reached: the act of the last act opener
/// whose quest before it in the chain is completed (1 at the start).
fn act_reached(g: &GameState) -> u32 {
    let c = content();
    let mut prev: Option<&str> = None;
    let mut act = 1;
    for e in c.events.iter().filter(|e| e.is_chain()) {
        if let Some(a) = c.acts.iter().find(|a| a.opens_with == e.id) {
            if prev.is_some_and(|q| g.career.completed_quests.contains(q)) {
                act = a.act;
            }
        }
        prev = Some(&e.id);
    }
    act
}

/// The swarm arrives: victory at a finished sphere in a super timeline; from
/// Act 3 on, once, a repelling (the draft false victory: the swarm learns
/// entanglement); else its battle begins (232, the `arrival` module: its first
/// wave today). True when the battle begins.
fn arrive(r: &Rules, g: &mut GameState) -> bool {
    let p = &r.p.timeline;
    let t = g.saga.timeline.clone().expect("a timeline");
    let dyson = super::projects::completed(g, DYSON);
    if t.super_timeline && dyson {
        g.saga.victory = true;
        let end = timeline_end(r, g, "victory");
        std::sync::Arc::make_mut(&mut g.saga.history).push(end);
        g.note("victory", "swarm_overloaded");
        return false;
    }
    // The draft repel waits for Act 3.
    let can_repel = !t.super_timeline && g.saga.ended >= 1 && g.saga.repelled == 0 && act_reached(g) >= REPEL_FROM_ACT;
    if can_repel && t.earth_tech_made >= p.repel_science {
        g.saga.repelled += 1;
        g.saga.entangled = true;
        let tl = g.saga.timeline.as_mut().expect("a timeline");
        tl.arrival = tl.day + p.return_days;
        g.note("swarm_repelled", "false_victory");
        return false;
    }
    super::arrival::begin(g);
    true
}

/// The record of the timeline ending now: its calendar, Earth Tech, credits earned, each axis's
/// investment and Insight made (all from its start: timeline 1's, the reveal). Each counts only
/// what this timeline gained, never what it started with (534).
fn timeline_end(r: &Rules, g: &GameState, outcome: &str) -> TimelineEnd {
    let t = g.saga.timeline.clone().expect("a timeline");
    TimelineEnd {
        number: t.number,
        days: t.day,
        year: year_of(r, t.day),
        earth_tech_made: t.earth_tech_made,
        outcome: outcome.into(),
        credits_earned: t.credits_earned,
        credits_base: t.credits_base,
        invested: t.invested.clone(),
        battles: t.battle.fights.clone(),
        fleet: match t.battle.fights.first() {
            Some(f) => f.start.ships.clone(),
            None => t.swarm.ships.iter().map(|w| w.kind.clone()).collect(),
        },
        fleet_strength: match t.battle.fights.first() {
            Some(f) => super::scouts::start_strength(&f.start),
            None => super::scouts::fleet_strength(r, g),
        },
        intel_rank: super::scouts::rank(r, t.swarm.intel),
        swarm_strength: super::scouts::arrival_strength(r, super::scouts::rank(r, t.swarm.intel)),
        scouts: super::scouts::record(&t.swarm, t.day),
        insight: t.insight_made,
        insight_start: t.insight_start,
        launches: t.launches,
        chronicle: t.chronicle.clone(),
        wave_achievements: t.battle.firsts.clone(),
    }
}

/// The mind goes back to 2120 (the temporal reset): the career
/// hard-resets to run 1 of a new timeline. What a retirement wipes goes, and
/// with it the calendar, ideology, ATLAS's cycle, Earth Tech and
/// `timeline`-scope projects, and research back to its start (219:
/// only career-flag items' purchases and flags stay). What the mind keeps is the
/// *Kept* list in docs/rules/timeline.md; the timeline records pass down from `history`.
fn end_timeline(r: &Rules, g: &mut GameState, outcome: &str) {
    crate::chronicle::run_end(r, g, outcome);
    let end = timeline_end(r, g, outcome);
    let number = end.number;
    std::sync::Arc::make_mut(&mut g.saga.history).push(end);
    g.saga.ended += 1;
    g.saga.carry.clear();
    g.note("timeline_end", outcome);
    // 371: the run the timeline's end cuts short (one lasting to the arrival) counts toward the
    // career's longest run as a retirement's does, Sandbox runs excepted (`career::close_run`).
    if !crate::cheat::sandboxed(g) {
        g.career.best_run_days = g.career.best_run_days.max(g.run.day);
    }
    let c = std::mem::take(&mut g.career);
    let super_timeline = outcome == "super";
    // 527: a `timeline var` lasts as timeline projects do (below).
    if !super_timeline {
        super::programs::variables::end(&mut g.run, VarLife::Timeline);
    }
    g.career = Career {
        run_number: 1,
        flags: c.flags,
        researched: c.researched,
        owned_buildings: c.owned_buildings,
        used_commands: c.used_commands,
        seen_events: c.seen_events,
        completed_quests: c.completed_quests,
        skipped_quests: c.skipped_quests,
        // 299: a setting, kept through falls.
        excess_off: c.excess_off,
        // 371: the career's longest run, kept through falls (boredom resistance reads it).
        best_run_days: c.best_run_days,
        completed_sub_objectives: c.completed_sub_objectives,
        achievements: c.achievements,
        log: c.log,
        // Display only: a run retired the same tick (a forced retirement whose gap stopped
        // on the arrival's eve) keeps its record, so its summary shows before the fall (234).
        last_run: c.last_run,
        library: c.library,
        // 360: saved talent setups, kept as the library is (the setup working is wiped).
        talents: c.talents,
        startup: c.startup,
        // A super timeline keeps every project, progress and completions. Any other end keeps
        // only the `forever` ones' completions: no project is funded across timelines (558).
        projects: if super_timeline { c.projects } else { Default::default() },
        forever_projects: ProjectBook {
            progress: if super_timeline { c.forever_projects.progress } else { Default::default() },
            completions: c.forever_projects.completions,
        },
        // Reset with the timeline, named so a new career field must pick a side (246: the
        // best ideology ranks are a timeline's, not the career's).
        retirements: 0,
        lifetime: Default::default(),
        best_run_credits: Fx::ZERO,
        best_run_shipments: 0,
        max_ideology_ranks: Default::default(),
        max_ideology_scores: Default::default(),
        peak_power: Fx::ZERO,
        atlas: Default::default(),
        ideology: Default::default(),
        gap_days: 0,
        cortex: Default::default(),
        act1: Default::default(),
        cortex_plan: None,
        cortex_plan_waits: false,
        cortex_auto: None,
        cortex_auto_name: None,
        cortex_draft: None,
        // 376: what the Programs editor lists, kept through falls as the library is.
        unlocked: c.unlocked,
    };
    super::research::timeline_reset(g);
    start_timeline(r, g, number + 1, super_timeline);
    super::events::recall_cards(g);
    super::career::new_run(r, g);
    super::events::fire_cards(r, g);
    super::cortex::timeline_start(r, g);
}

/// One timeline record (216): the ended timeline whose **boosted** effect is the best of any
/// (324: each record chosen apart, so records may come from different timelines), its raw
/// measure, the arrival waves it won and its wave bonus. `timeline` 0: none yet.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Record {
    /// The record's raw measure (credits before the record's own multiplier, investment, Insight
    /// made, Earth Tech made).
    pub value: Fx,
    /// The ended timeline it comes from (0 before one counts).
    pub timeline: u32,
    /// Arrival waves won in that timeline, and its wave bonus `1 + record_wave_bonus × waves`.
    pub waves: u32,
    pub bonus: Fx,
}

impl Default for Record {
    fn default() -> Self {
        Record { value: Fx::ZERO, timeline: 0, waves: 0, bonus: Fx::ONE }
    }
}

/// The timeline records (216): automatic, permanent pass-downs from the timelines ended:
/// credits made in one (550: before this record's own multiplier, so playing the same timeline
/// again never raises it), per axis positive investment in one, the Insight made in one
/// (223: a new timeline starts with a share of it, `cortex::timeline_start`), and Earth Tech
/// made in one (246: Earth Tech's base control, [`focus_base_for`]). Each is the timeline
/// with the best effect times its wave bonus (324, [`wave_bonus`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Records {
    pub credits: Record,
    pub invested: BTreeMap<String, Record>,
    pub insight: Record,
    pub earth_tech: Record,
}

/// Arrival waves won in an ended timeline (324): its fights `won`.
pub fn waves_won(h: &TimelineEnd) -> u32 {
    h.battles.iter().filter(|f| f.won()).count() as u32
}

/// A timeline's wave bonus (324, Matt, Dec 10): `1 + record_wave_bonus × W`, `W` its
/// arrival waves won, additive, any act's waves. It multiplies each record's effect, never
/// its stored value.
pub fn wave_bonus(r: &Rules, waves: u32) -> Fx {
    Fx::ONE + r.p.timeline.record_wave_bonus * Fx::from_int(waves as i64)
}

/// Keeps `cand` when its boosted effect beats `best`'s (on equal effects, the larger raw
/// measure; on both equal, the earlier timeline).
fn pick(best: &mut Record, cand: Record, effect: impl Fn(&Record) -> Fx) {
    if (effect(&cand), cand.value) > (effect(best), best.value) {
        *best = cand;
    }
}

/// The records of the first `n` ended timelines (all of them: `history.len()`).
pub fn records_of(r: &Rules, g: &GameState, n: usize) -> Records {
    let mut rec = Records::default();
    for h in g.saga.history.iter().take(n) {
        let waves = waves_won(h);
        let bonus = wave_bonus(r, waves);
        let of = |value: Fx| Record { value, timeline: h.number, waves, bonus };
        pick(&mut rec.credits, of(h.credits_base), |x| credit_term(r, x));
        pick(&mut rec.insight, of(h.insight), |x| x.value * x.bonus);
        pick(&mut rec.earth_tech, of(h.earth_tech_made), |x| focus_base_for(r, x));
        for (a, v) in &h.invested {
            pick(rec.invested.entry(a.clone()).or_default(), of(*v), |x| rank_term(r, x));
        }
    }
    rec
}

pub fn records(r: &Rules, g: &GameState) -> Records {
    records_of(r, g, g.saga.history.len())
}

/// The credit record's boosted term: `((1 + C / record_credit_scale) ^ record_credit_power − 1) ×
/// bonus`, `C` its credits (0 with none; 550: no ceiling).
pub fn credit_term(r: &Rules, rec: &Record) -> Fx {
    let p = &r.p.timeline;
    let c = rec.value;
    if c <= Fx::ZERO {
        return Fx::ZERO;
    }
    let grown = crate::math::pow_frac(Fx::ONE.saturating_add(c / p.record_credit_scale), p.record_credit_power);
    (grown.unwrap_or(Fx::MAX) - Fx::ONE).checked_mul(rec.bonus).unwrap_or(Fx::MAX)
}

/// The credit record's multiplier on every credit the rules pay: 1 + its boosted term (the
/// leading 1 unboosted; 1 with none).
pub fn credit_mult_for(r: &Rules, rec: &Record) -> Fx {
    Fx::ONE + credit_term(r, rec)
}

pub fn credit_mult(r: &Rules, g: &GameState) -> Fx {
    if g.saga.history.is_empty() {
        return Fx::ONE;
    }
    credit_mult_for(r, &records(r, g).credits)
}

/// The Earth Tech record's base control (246), Focus's share of Earth's own research:
/// `max × E / (E + half) × bonus`, `E` the record's Earth Tech made (0 with none).
pub fn focus_base_for(r: &Rules, rec: &Record) -> Fx {
    let p = &r.p.timeline;
    let made = rec.value;
    if made <= Fx::ZERO {
        return Fx::ZERO;
    }
    p.record_focus_max * (made / (made + p.record_focus_half)) * rec.bonus
}

pub fn focus_base(r: &Rules, g: &GameState) -> Fx {
    focus_base_for(r, &records(r, g).earth_tech)
}

/// An axis's record rank: its investment record as an ideology rank (the
/// ideology's own thresholds), with no limit (Matt, Dec 8; 295): the cross-penalty factor
/// `1 / (1 + per_rank × rank × bonus)` levels off by itself.
pub fn record_rank_for(r: &Rules, invested: Fx) -> i64 {
    super::ideology::rank_for_score(r, invested).max(0)
}

/// An investment record's boosted rank term, `record_cross_per_rank × rank × bonus`.
pub fn rank_term(r: &Rules, rec: &Record) -> Fx {
    r.p.timeline.record_cross_per_rank * Fx::from_int(record_rank_for(r, rec.value)) * rec.bonus
}

/// The factor on the Fund cross-penalty an axis takes when another axis is funded:
/// `1 / (1 + per_rank × rank × bonus)`, from its investment record (1 with none).
pub fn cross_factor_for(r: &Rules, rec: &Record) -> Fx {
    Fx::ONE / (Fx::ONE + rank_term(r, rec))
}

pub fn cross_factor(r: &Rules, g: &GameState, axis: &str) -> Fx {
    if g.saga.history.is_empty() {
        return Fx::ONE;
    }
    records(r, g).invested.get(axis).map_or(Fx::ONE, |rec| cross_factor_for(r, rec))
}

/// Positive investment in an axis this timeline (a Fund's push):
/// the ideology record's measure; what other axes' funding takes is ignored.
/// Before the reveal (Act 1) there is no timeline and nothing counts (234); nor in
/// Sandbox (`cheat.rs`).
pub fn invest(g: &mut GameState, axis: &str, v: Fx) {
    if v > Fx::ZERO && AXES.contains(&axis) {
        if let Some(t) = g.counted_timeline() {
            *crate::state::slot(&mut t.invested, axis) += v;
        }
    }
}

/// The calendar day a retirement now would come back on ([`on_retire`]); today's own when it
/// would cost no days. None with no timeline.
pub fn gap_end(r: &Rules, g: &GameState) -> Option<u64> {
    let t = g.saga.timeline.as_ref()?;
    Some((t.day + super::career::gap_len(r, g)).min(t.arrival.saturating_sub(1)).max(t.day))
}

/// A retirement's gap (`career.gap_days`, the one gap of every act) moves the
/// calendar, at most to the eve of the arrival: the arrival is a fixed date,
/// so a gap that would cross it ends the next day, at the arrival (216); from the
/// arrival on (a forced retirement: 232) it moves nothing. In a super timeline the
/// run's resources in `super_carry` are kept (by fraction) for the next run.
pub fn on_retire(r: &Rules, g: &mut GameState) {
    let p = &r.p.timeline;
    if g.saga.victory || g.saga.timeline.is_none() {
        return;
    }
    // The run's Earth Tech reached Earth before the gap (`career::retire_noted`).
    // The gap moves the calendar day by day: Earth's own research runs on (232, P1), focused
    // as it was at the retirement (444), and the scouts and Earth's warships run on through
    // it (225). The ended run's scores fade with it, a day at a time as the career's carried
    // ones do (`career::gap`), so what a rank gives there holds only while the rank does: the
    // Rationalist's part of the research (515) and the milestone passives (521).
    let to = gap_end(r, g).expect("checked above");
    let from = g.saga.timeline.as_ref().expect("checked above").day + 1;
    let focus = super::earth_tech::focus_now(r, g);
    let fade = super::ideology::gap_decay_factor(r, g);
    while g.saga.timeline.as_ref().expect("checked above").day < to {
        for score in g.run.ideology.values_mut() {
            *score = *score * fade;
        }
        super::earth_tech::gap_day(r, g, focus);
        g.saga.timeline.as_mut().expect("checked above").day += 1;
        crate::chronicle::day(r, g, true);
        super::scouts::day(r, g, Some(from));
    }
    let t = g.saga.timeline.as_ref().expect("checked above");
    let super_timeline = t.super_timeline;
    if super_timeline {
        g.saga.carry =
            p.super_carry.keys().map(|res| (res.clone(), carried(r, g, res))).filter(|(_, v)| *v > Fx::ZERO).collect();
    }
}

/// How much of `res` a retirement now keeps for the next run: a super timeline's `super_carry`
/// fraction of the stock, none in any other.
pub fn carried(r: &Rules, g: &GameState, res: &str) -> Fx {
    let on = g.saga.timeline.as_ref().is_some_and(|t| t.super_timeline);
    r.p.timeline.super_carry.get(res).filter(|_| on).map_or(Fx::ZERO, |f| g.amount(res) * *f)
}

/// Run start (end of `career::new_run`, after a retirement, a fall or a won timeline
/// alike): a super timeline's carried resources, and (293) the startup program
/// ([`super::programs::load_startup`]).
pub fn run_start(r: &Rules, g: &mut GameState) {
    for (res, v) in std::mem::take(&mut g.saga.carry) {
        g.add(&res, v);
    }
    super::programs::load_startup(r, g);
}

/// Why Deposit of `resource` can't apply now, if it can't (the view and the action).
pub fn deposit_blocker(g: &GameState, resource: &str) -> Option<String> {
    if g.saga.timeline.is_none() {
        return Some("deposit: the swarm is not revealed yet".into());
    }
    if !vault_open(g) {
        return Some("deposit: needs 4.1 The Vault".into());
    }
    if resource != TACHYON {
        return Some(format!("deposit: the vault holds only {TACHYON}"));
    }
    if g.amount(resource) <= Fx::ZERO {
        return Some("deposit: nothing to deposit".into());
    }
    None
}

pub fn deposit(g: &mut GameState, resource: &str) -> Result<(), String> {
    if let Some(e) = deposit_blocker(g, resource) {
        return Err(e);
    }
    let v = g.amount(resource);
    g.run.resources.insert(resource.to_string(), Fx::ZERO);
    *crate::state::slot(&mut g.saga.vault, resource) += v;
    Ok(())
}

/// Why a super timeline can't begin now, if it can't.
pub fn super_blocker(r: &Rules, g: &GameState) -> Option<String> {
    let Some(t) = g.saga.timeline.as_ref() else {
        return Some("super timeline: the swarm is not revealed yet".into());
    };
    if t.super_timeline || g.saga.victory {
        return Some("super timeline: already in one".into());
    }
    if !vault_open(g) {
        return Some("super timeline: needs 4.1 The Vault".into());
    }
    // A quest waiting on the vault's stock completes first (spending it at
    // once would strand that quest).
    let waiting = content().events.iter().any(|e| {
        e.is_chain()
            && matches!(e.condition, crate::content::Condition::VaultHolds { .. })
            && !g.career.completed_quests.contains(&e.id)
    });
    if waiting {
        return Some("super timeline: the vault's quest isn't complete yet".into());
    }
    let held = g.saga.vault.get(TACHYON).copied().unwrap_or(Fx::ZERO);
    if held < r.p.timeline.super_tachyon {
        return Some("super timeline: the vault holds too little tachyon".into());
    }
    None
}

pub fn begin_super(r: &Rules, g: &mut GameState) -> Result<(), String> {
    if let Some(e) = super_blocker(r, g) {
        return Err(e);
    }
    *crate::state::slot(&mut g.saga.vault, TACHYON) -= r.p.timeline.super_tachyon;
    end_timeline(r, g, "super");
    Ok(())
}
