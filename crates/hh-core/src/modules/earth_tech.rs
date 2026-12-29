//! **earth_tech** (variant `placeholder`): Earth Tech, Act 2's research on Earth
//! (docs/rules/earth_tech.md). From Act 2's start (a timeline running) each open track
//! grows a little a day on its own; the funnel sends a share of science income to Earth
//! 1:1 instead of to the player's science, and Proving Grounds make it; both go to the
//! `earth_tech_points` stock, which the day's last step splits evenly across the ticked
//! open tracks (every open one when none is ticked). A track's points reach its
//! upgrades (one table, `content/earth_tech.json`, every effect a placeholder); a "Pick
//! one" branch gives nothing until the player's pick, and holds up none of the track's
//! later upgrades (293). The timeline holds it all: a retirement keeps it, a fall wipes it; the settings
//! (funnel, ticks) and what was seen are the mind's and survive falls. Nothing here is
//! kept for good: a permanent unlock is a global project (docs/rulings/earth-tech.md).

use std::collections::BTreeMap;

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{
    content, Content, EarthTech, EarthTechTrack, ProjectReward, SceneTrigger, Span, TechEffect, TechWhen,
};
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::{GameState, LineOutcome};

/// The stock the funnel and Proving Grounds fill; the day's last step empties it into
/// the tracks (fixed in code).
pub const EARTH_TECH_POINTS: &str = "earth_tech_points";

/// The flow source the funnel's share leaves science under ("Sent to Earth Tech" in a
/// resource's breakdown, 392).
pub const FUNNEL_SOURCE: &str = "funnel";

pub static DEF: ModuleDef = ModuleDef {
    id: "earth_tech",
    variants: &[VariantDef {
        name: "placeholder",
        params: &[
            param(
                "passive_per_day",
                K::Fx,
                Some(("0", "1000000")),
                "Earth Tech each open track with passive growth gains a day on its own",
            ),
            param(
                "first_timeline_start",
                K::Fx,
                Some(("0", "100000000")),
                "Earth Tech each open track with passive growth starts timeline 1 with (Act 1's years of Earth's own work)",
            ),
            param(
                "funnel_step",
                K::Int,
                Some(("1", "100")),
                "the funnel's step, in percent: its setting is a multiple of this, 0 to 100",
            ),
            param(
                "rows",
                K::Int,
                Some(("1", "100")),
                "the rows every track shares: an upgrade names its row, 1 to this",
            ),
            param("track_total", K::Fx, Some(("1", "100000000")), "the last row's threshold, a track's end"),
            param(
                "row_exponent",
                K::Fx,
                Some(("0.1", "10")),
                "row k's threshold is track_total × (k / rows) to this power",
            ),
        ],
        rng: &[],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub passive_per_day: Fx,
    pub first_timeline_start: Fx,
    pub funnel_step: u32,
    /// Each row's threshold (268), row 1 first: `track_total × (k / rows)^row_exponent`.
    pub thresholds: Vec<Fx>,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        let funnel_step = mc.int("funnel_step");
        if !(1..=100).contains(&funnel_step) || 100 % funnel_step != 0 {
            return Err("config: earth_tech.funnel_step must divide 100".into());
        }
        let rows = mc.int("rows");
        let (total, exp) = (mc.fx("track_total"), mc.fx("row_exponent"));
        let thresholds = (1..=rows)
            .map(|k| {
                crate::math::scaled_pow_ratio(total, k, rows, exp)
                    .ok_or_else(|| format!("config: earth_tech row {k}'s threshold is out of range"))
            })
            .collect::<Result<Vec<Fx>, String>>()?;
        if let Some(t) = content().earth_tech.iter().find(|t| t.row as usize > thresholds.len()) {
            return Err(format!("config: earth_tech.rows is {rows}, but {:?} sits in row {}", t.id, t.row));
        }
        Ok(Params {
            passive_per_day: mc.fx("passive_per_day"),
            first_timeline_start: mc.fx("first_timeline_start"),
            funnel_step: funnel_step as u32,
            thresholds,
        })
    }
}

/// Row `row`'s threshold (268; rows count from 1, every track shares them): the points a
/// track needs to reach the upgrade in that row.
pub fn threshold(r: &Rules, row: u32) -> Fx {
    let i = (row as usize).checked_sub(1).expect("rows count from 1");
    r.p.earth_tech.thresholds[i]
}

/// The rows' thresholds, row 1 first (the view's shared scale).
pub fn thresholds(r: &Rules) -> &[Fx] {
    &r.p.earth_tech.thresholds
}

/// Focus's share of passive, Earth Tech control (246; 0 to 1): the Earth Tech record's base
/// (`timeline::focus_base`) plus what completed projects add (448, `projects::focus_added`).
pub fn focus_share(r: &Rules, g: &GameState) -> Fx {
    let projects = super::projects::focus_added(g).iter().fold(Fx::ZERO, |a, x| a.saturating_add(x.1));
    focus_base_share(r, g).saturating_add(projects).min(Fx::ONE)
}

/// Focus as a day of Earth's own research takes it ([`passive_split`]): its share, and the
/// multiplier on what it redirects (448: [`active_mult`], as on what the player sends).
#[derive(Clone, Copy)]
pub struct Focus {
    pub share: Fx,
    pub mult: Fx,
}

impl Focus {
    /// Nothing redirected.
    pub const NONE: Focus = Focus { share: Fx::ZERO, mult: Fx::ONE };
}

/// Focus now: [`focus_share`] and [`active_mult`].
pub fn focus_now(r: &Rules, g: &GameState) -> Focus {
    Focus { share: focus_share(r, g), mult: active_mult(r, g) }
}

/// The record's part of Focus's share.
pub fn focus_base_share(r: &Rules, g: &GameState) -> Fx {
    super::timeline::focus_base(r, g)
}

/// The multiplier on Active and on the points Focus redirects (448; not on what Earth keeps
/// where it is): 1 plus the talents' `active_per_rank_add` (a Theorem) × the positive ideology
/// ranks summed over the axes.
pub fn active_mult(r: &Rules, g: &GameState) -> Fx {
    let ranks = Fx::from_int(super::ideology::positive_ranks(r, g));
    let talent = super::cortex::bonus(g, "active_per_rank_add").checked_mul(ranks).unwrap_or(Fx::MAX);
    Fx::ONE.saturating_add(talent)
}

/// A track's gain multiplier: the talents' `<track>_gain_mult` (1 for a track none names)
/// times `earth_tech_gain_mult` (283: Rationalist's rank-10 passive; 290: Second Wave
/// Broken; every track).
/// Every point the track gets is × this ([`grow`]).
pub fn gain_mult(r: &Rules, g: &GameState, track: &str) -> Fx {
    let all = crate::modifiers::modifier(r, g, GAIN_KEY);
    match gain_key(track) {
        Some(key) => crate::modifiers::modifier(r, g, key) * all,
        None => all,
    }
}

/// The modifier of every track's gain.
pub const GAIN_KEY: &str = "earth_tech_gain_mult";

/// The modifier of one track's gain; `None` for a track no talent names.
pub fn gain_key(track: &str) -> Option<&'static str> {
    match track {
        "society" => Some("society_gain_mult"),
        "industry" => Some("industry_gain_mult"),
        "fringe" => Some("fringe_gain_mult"),
        "space" => Some("space_gain_mult"),
        _ => None,
    }
}

/// What is added to Earth's own research a day (444), in all: completed projects'
/// (`projects::earth_research`), the Cortex's (448, `earth_research_add`) and the Rationalist
/// rank's (515, `ideology::research_added`).
pub fn research_added(r: &Rules, g: &GameState) -> Fx {
    let own = cortex_research(g).saturating_add(super::ideology::research_added(r, g));
    super::projects::earth_research(g).iter().fold(own, |a, x| a.saturating_add(x.1))
}

/// The Cortex's part of [`research_added`] (449: each branch's Knowledge Exchange).
pub fn cortex_research(g: &GameState) -> Fx {
    super::cortex::bonus(g, "earth_research_add")
}

/// A talent's Earth Tech for `track` (a Fund's `fund_society_add`): grown as Earth's own
/// research is (not counted as made), while the track is open.
pub fn add_to(r: &Rules, g: &mut GameState, track: &str, v: Fx) {
    if !active(g) || !content().earth_tech_track(track).is_some_and(|t| track_open(r, g, t)) {
        return;
    }
    let before = points(g, track);
    grow(r, g, track, v, false);
    let added = points(g, track) - before;
    let day = crate::state::slot(&mut g.run.today.fund_earth_tech, track);
    *day = day.saturating_add(added);
}

/// The checked open tracks (content order): Focus goes to these, and nowhere when none is.
/// A track without passive (Fringe) takes its share like any other (444).
pub fn checked(r: &Rules, g: &GameState) -> Vec<&'static str> {
    content()
        .earth_tech_tracks
        .iter()
        .filter(|t| track_open(r, g, t) && g.saga.earth_tech.ticked.contains(&t.id))
        .map(|t| t.id.as_str())
        .collect()
}

/// The open tracks with passive growth (248: not Fringe), in content order.
pub fn passive_tracks(r: &Rules, g: &GameState) -> Vec<&'static str> {
    content().earth_tech_tracks.iter().filter(|t| t.passive && track_open(r, g, t)).map(|t| t.id.as_str()).collect()
}

/// Timeline 1 begins (548, Matt; `timeline::start_timeline`): each open track with passive growth
/// starts with `first_timeline_start`, Earth's own work through Act 1's years. Not counted as
/// made, and no gain multiplier applies; the day's end reaches any row it comes to.
pub fn first_start(r: &Rules, g: &mut GameState) {
    let start = r.p.earth_tech.first_timeline_start;
    if start <= Fx::ZERO {
        return;
    }
    let tracks = passive_tracks(r, g);
    if let Some(t) = g.saga.timeline.as_mut() {
        for id in tracks {
            let p = crate::state::slot(&mut t.earth_tech.tracks, id);
            *p = p.saturating_add(start);
        }
    }
}

/// One day of Earth's own research, as it lands (before each track's gain multiplier):
/// `(track, passive kept, Focus received)`, the open tracks with passive growth and the
/// checked ones. A track's passive is `passive_per_day` plus its even share of what
/// projects, the Cortex and the Rationalist rank add ([`research_added`]).
/// Each keeps `passive × (1 − share)`; the redirected rest, pooled and × `focus.mult` (448),
/// splits evenly across the checked tracks, Fringe among them (444). Each even split
/// rounds down and its last track takes the remainder. With nothing checked, or no Focus,
/// passive stays where it is.
pub fn passive_split(r: &Rules, g: &GameState, focus: Focus) -> Vec<(&'static str, Fx, Fx)> {
    split(r, g, focus, research_added(r, g))
}

/// [`passive_split`] with `added` as what is added to the tracks' own.
fn split(r: &Rules, g: &GameState, focus: Focus, added: Fx) -> Vec<(&'static str, Fx, Fx)> {
    let open = passive_tracks(r, g);
    let to = checked(r, g);
    let share = if to.is_empty() { Fx::ZERO } else { focus.share };
    let passive = even_split(added, open.len());
    let mut pool = Fx::ZERO;
    let mut split: Vec<(&'static str, Fx, Fx)> = Vec::new();
    for t in &content().earth_tech_tracks {
        let id = t.id.as_str();
        if let Some(i) = open.iter().position(|&o| o == id) {
            let own = r.p.earth_tech.passive_per_day.saturating_add(passive[i]);
            let redirected = own * share;
            pool = pool.saturating_add(redirected);
            split.push((id, own - redirected, Fx::ZERO));
        } else if to.contains(&id) {
            split.push((id, Fx::ZERO, Fx::ZERO));
        }
    }
    for (&t, f) in to.iter().zip(even_split(pool * focus.mult, to.len())) {
        if let Some(x) = split.iter_mut().find(|x| x.0 == t) {
            x.2 = f;
        }
    }
    split
}

/// `v` in `n` even shares, each rounded down, the last taking the remainder, so none is lost.
fn even_split(v: Fx, n: usize) -> Vec<Fx> {
    let n = n as i64;
    let each = v.mul_ratio(1, n.max(1));
    (1..=n).map(|i| if i == n { v - each.mul_int(n - 1) } else { each }).collect()
}

/// Earth Tech runs: a timeline is running (Act 2's start in timeline 1, day 0 of every later one).
pub fn active(g: &GameState) -> bool {
    g.saga.timeline.is_some() && !g.saga.victory
}

/// The `year` trigger of scene `scene` (a track's `opens_with`): its year and timelines.
pub fn opening_trigger(c: &Content, scene: &str) -> Option<(i64, Span)> {
    c.scenes.iter().find(|s| s.id == scene).and_then(|s| match &s.trigger {
        Some(SceneTrigger::Year { year, timelines }) => Some((i64::from(*year), *timelines)),
        _ => None,
    })
}

/// The track is open: its quest (if any) is done, and its scene (if any, 248) has come: in
/// a timeline within the scene's span once the calendar reaches the scene's year, in every
/// later timeline from day 0.
pub fn track_open(r: &Rules, g: &GameState, t: &EarthTechTrack) -> bool {
    let quest = t.requires.as_ref().is_none_or(|q| g.career.completed_quests.contains(q));
    let scene = t.opens_with.as_deref().is_none_or(|s| {
        let (Some((year, span)), Some(tl)) = (opening_trigger(content(), s), g.saga.timeline.as_ref()) else {
            return false;
        };
        span.to.is_some_and(|to| tl.number > to)
            || (tl.number >= span.from && super::timeline::year_of(r, tl.day) >= year)
    });
    quest && scene
}

/// (495) What a track not open waits for: `Ok` its quest's id, `Err` its own name for one a scene
/// opens (which scene is never said, 289); none once it is open.
pub fn track_closed<'a>(r: &Rules, g: &GameState, t: &'a EarthTechTrack) -> Option<Result<&'a str, &'a str>> {
    if track_open(r, g, t) {
        return None;
    }
    let quest = t.requires.as_deref().filter(|q| !g.career.completed_quests.contains(*q));
    Some(quest.ok_or(t.name.as_str()))
}

/// The tracks the funnel's and Proving Grounds' Earth Tech goes to: the ticked open
/// ones, or every open one when none is ticked (content order).
pub fn targets(r: &Rules, g: &GameState) -> Vec<&'static str> {
    let ticked = checked(r, g);
    if !ticked.is_empty() {
        return ticked;
    }
    content().earth_tech_tracks.iter().filter(|t| track_open(r, g, t)).map(|t| t.id.as_str()).collect()
}

/// (431) The Earth Tech panel (`nav.json`'s `earth_lab`): open, it opens programs' Tech
/// level reading.
pub const PANEL: &str = "earth_lab";

/// A track's points this timeline.
pub fn points(g: &GameState, track: &str) -> Fx {
    g.saga.timeline.as_ref().and_then(|t| t.earth_tech.tracks.get(track).copied()).unwrap_or(Fx::ZERO)
}

/// (431, Matt) A track's **Tech level**: the nodes reached on it this timeline, counted by
/// position, 0 before the first. Level equals position (1 to the last row, the capstone's):
/// a row the track leaves empty counts as a level like any other, reached when the track's
/// points come to its threshold with every node before it reached. A node counts once it is
/// reached (`reached`, the day's end: `advance`), so the level never runs ahead of the nodes
/// when points arrive mid-day. Never below the track's furthest reached row (the row cheat
/// reaches a row with no points added); a track not open reads that row. 0 with no timeline
/// or for an unknown track.
pub fn tech_level(r: &Rules, g: &GameState, track: &str) -> u32 {
    let Some(t) = content().earth_tech_track(track) else { return 0 };
    if g.saga.timeline.is_none() {
        return 0;
    }
    let rows = track_rows(track);
    let furthest = rows.iter().filter(|u| reached(g, &u.id)).map(|u| u.row).max().unwrap_or(0);
    if !track_open(r, g, t) {
        return furthest;
    }
    let pts = points(g, track);
    let mut level = 0;
    for (th, row) in thresholds(r).iter().zip(1u32..) {
        // A node is a level once reached; an empty slot once the points come to it.
        let node = rows.iter().find(|u| u.row == row);
        if pts < *th || node.is_some_and(|u| !reached(g, &u.id)) {
            break;
        }
        level = row;
    }
    level.max(furthest)
}

/// (431) The Earth Tech screen shows the track: open, or waiting on a quest it names. One
/// a scene opens later is hidden whole until then (289: the view's `hidden`).
pub fn track_shown(r: &Rules, g: &GameState, t: &EarthTechTrack) -> bool {
    track_open(r, g, t) || t.requires.as_deref().is_some_and(|q| !g.career.completed_quests.contains(q))
}

/// (270) A row's name shows (else "??"): reached this timeline, seen in an earlier one, its open
/// track's next row not reached, or a row shown from the start.
pub fn row_known(r: &Rules, g: &GameState, u: &EarthTech) -> bool {
    let next = || track_rows(&u.track).iter().find(|x| !reached(g, &x.id)).is_some_and(|x| x.id == u.id);
    let open = || content().earth_tech_track(&u.track).is_some_and(|t| track_open(r, g, t));
    reached(g, &u.id) || g.saga.earth_tech.seen.contains_key(&u.id) || u.shown || (next() && open())
}

/// (495) The Earth Tech screen shows the row's name: [`row_known`], on a track it shows.
pub fn row_shown(r: &Rules, g: &GameState, u: &EarthTech) -> bool {
    row_known(r, g, u) && content().earth_tech_track(&u.track).is_some_and(|t| track_shown(r, g, t))
}

/// The funnel's share of science income (0 to 1).
pub fn funnel_share(g: &GameState) -> Fx {
    Fx::ONE.mul_ratio(i64::from(g.saga.earth_tech.funnel), 100)
}

/// Science income `v` from `source` passes here (`income::produce`): while Earth
/// Tech runs, the funnel's share of it goes to Earth Tech instead, 1:1; the rest, returned,
/// is the player's. The share takes science's debug boost, as the science it replaces would.
/// Science's own flows show the share too (392: at 100% a Research Lab read "Nothing
/// moved it"): made by `source`, then sent under [`FUNNEL_SOURCE`], so its breakdown
/// nets to the stock's change. Flows are display only; no rule reads them.
pub fn funnel(g: &mut GameState, source: &str, v: Fx) -> Fx {
    if !active(g) || g.saga.earth_tech.funnel == 0 || v <= Fx::ZERO {
        return v;
    }
    let sent = v * funnel_share(g);
    let pts = crate::cheat::boosted(g, super::economy::SCIENCE, sent);
    g.track(source, super::economy::SCIENCE, pts, Fx::ZERO);
    g.track(FUNNEL_SOURCE, super::economy::SCIENCE, Fx::ZERO, pts);
    g.produce_unboosted(source, EARTH_TECH_POINTS, pts);
    v - sent
}

/// A held upgrade (or picked part) sets `flag` (`career::flag_set`).
pub fn flag_held(g: &GameState, flag: &str) -> bool {
    !none_held(g) && effects().flags.get(flag).is_some_and(|ids| ids.iter().any(|id| reached(g, id)))
}

/// The warship types Earth's production builds now (232): each type a held upgrade opens (a
/// `ship` effect), or the battle config's `warships.start` while none is open (542), in the
/// config's order of ship types.
pub fn open_ships(g: &GameState) -> Vec<String> {
    let cfg = &crate::battle::shipped().cfg;
    let held =
        |ship: &str| !none_held(g) && effects().ships.get(ship).is_some_and(|ids| ids.iter().any(|id| reached(g, id)));
    let open: Vec<String> = cfg.ships.iter().filter(|s| held(&s.id)).map(|s| s.id.clone()).collect();
    if open.is_empty() {
        cfg.warships.start.clone()
    } else {
        open
    }
}

/// Whether an Earth Tech row not reached yet opens a warship type `open` ([`open_ships`]) lacks.
pub fn more_ships(open: &[String]) -> bool {
    effects().ships.keys().any(|s| !open.iter().any(|o| o == s))
}

/// Adds `v` × the track's [`gain_mult`] to `track`; what was sent (`made`, not the passive
/// growth) also counts toward the timeline's Earth Tech made.
fn grow(r: &Rules, g: &mut GameState, track: &str, v: Fx, made: bool) {
    // Nothing to grow (zero times any multiplier is zero) or no timeline: the multiplier's
    // modifiers aren't worked out (305).
    if v == Fx::ZERO || g.saga.timeline.is_none() {
        return;
    }
    let v = v * gain_mult(r, g, track);
    let Some(t) = g.saga.timeline.as_mut() else { return };
    if v <= Fx::ZERO {
        return;
    }
    let p = crate::state::slot(&mut t.earth_tech.tracks, track);
    *p = p.saturating_add(v);
    if made {
        t.earth_tech_made = t.earth_tech_made.saturating_add(v);
    }
}

/// The run's stock of Earth Tech goes to Earth, split evenly across the targets (each
/// day's last step, and before a retirement resets the run).
pub fn send(r: &Rules, g: &mut GameState) {
    if !active(g) {
        return;
    }
    let stock = g.run.resources.insert(EARTH_TECH_POINTS.to_string(), Fx::ZERO).unwrap_or(Fx::ZERO);
    // Active, times the Theorem's multiplier (as Focus's points are: `passive_split`).
    let stock = stock * active_mult(r, g);
    let to = targets(r, g);
    if stock > Fx::ZERO && !to.is_empty() {
        for (t, v) in to.iter().zip(even_split(stock, to.len())) {
            grow(r, g, t, v, true);
        }
    }
    advance(r, g);
}

/// The day's last step (before the calendar moves): Earth's own research grows the tracks
/// ([`passive_split`]), then the stock goes to Earth and upgrades are reached. In Sandbox
/// (`cheat.rs`) Earth's own growth pauses with the calendar; what is sent still counts.
pub fn day(r: &Rules, g: &mut GameState) {
    if !active(g) {
        return;
    }
    if !g.run.sandbox {
        grow_passive(r, g, focus_now(r, g), research_added(r, g));
        grow_projects(r, g);
    }
    send(r, g);
}

/// A day of a retirement's gap (232, P1; `timeline::on_retire`, before the calendar
/// moves): Earth keeps researching, its tracks grow as on a run's day, Focus included (444:
/// the player's ticks, and `focus`, its share and multiplier held at the retirement), and
/// upgrades are reached; nothing is sent (the run's stock went before the gap). The run's
/// ideology scores are that day's faded ones, for the Rationalist rank's part (515) and the
/// rank-10 passive on every gain (521).
pub fn gap_day(r: &Rules, g: &mut GameState, focus: Focus) {
    if !active(g) {
        return;
    }
    let added = research_added(r, g);
    grow_passive(r, g, focus, added);
    grow_projects(r, g);
    advance(r, g);
}

/// What completed projects grant `track` a day (248: Fringe's branch project), each
/// project's `earth_tech_per_day` times its completions; 0 while the track is closed.
pub fn project_per_day(r: &Rules, g: &GameState, track: &str) -> Fx {
    if !content().earth_tech_track(track).is_some_and(|t| track_open(r, g, t)) {
        return Fx::ZERO;
    }
    super::projects::live_rewards_counted(g)
        .filter_map(|(rw, n)| match rw {
            ProjectReward::EarthTechPerDay { track: t, amount } if t == track => Some(amount.mul_int(i64::from(n))),
            _ => None,
        })
        .fold(Fx::ZERO, Fx::saturating_add)
}

/// Each open track gains what completed projects grant it a day (Earth's own research,
/// like passive: not counted as made; Focus takes none of it).
fn grow_projects(r: &Rules, g: &mut GameState) {
    for t in &content().earth_tech_tracks {
        let v = project_per_day(r, g, &t.id);
        grow(r, g, &t.id, v, false);
    }
}

/// Each open track gains its part of Earth's own research, `added` in, focused as `focus` says
/// ([`passive_split`]; none of it counted as made).
fn grow_passive(r: &Rules, g: &mut GameState, focus: Focus, added: Fx) {
    for (t, kept, focused) in split(r, g, focus, added) {
        grow(r, g, t, kept.saturating_add(focused), false);
    }
}

/// The upgrade or part is reached this timeline.
fn reached(g: &GameState, id: &str) -> bool {
    g.saga.timeline.as_ref().is_some_and(|t| t.earth_tech.reached.contains_key(id))
}

/// The part picked on a reached branch, if any.
pub fn picked(g: &GameState, t: &EarthTech) -> Option<&'static str> {
    let row = content().earth_tech(&t.id)?;
    row.parts.iter().flatten().find(|p| reached(g, &p.id)).map(|p| p.id.as_str())
}

/// A branch reached and not yet picked: it waits for the player (the view's green dot),
/// giving nothing meanwhile.
pub fn waiting(g: &GameState, t: &EarthTech) -> bool {
    t.parts.is_some() && reached(g, &t.id) && picked(g, t).is_none()
}

/// The upgrade (a plain row) or part (a picked one) gives its effects now. A branch row
/// itself gives none.
pub fn held(g: &GameState, id: &str) -> bool {
    reached(g, id)
        && match content().earth_tech_any(id) {
            Some((t, None)) => t.parts.is_none(),
            Some((_, Some(_))) => true,
            None => false,
        }
}

/// A modifier a row gives: the giver, its value and (271) the condition it holds under.
pub(crate) type HeldModifier = (&'static str, Fx, Option<&'static TechWhen>);

/// Where each kind of effect sits, found once (content is fixed for the process): for each
/// modifier key, flag and ship type, the upgrades (a row without parts) and parts giving
/// it, in content order, a row's add-on (268) after its own effects; and the rows giving
/// an Axiom. Held effects are those whose upgrade or part is reached. 262: `modifier` and
/// `flag_set` ask for a key many times a day, and listing every held effect for each ask
/// was most of a late tick's caps and rates.
#[derive(Default)]
struct Effects {
    modifiers: BTreeMap<&'static str, Vec<HeldModifier>>,
    /// Command output adds (271): the giver, command, resource and amount.
    command_adds: Vec<(&'static str, &'static str, &'static str, Fx)>,
    /// Science per scout alive (271): the giver and its amount.
    scout_science: Vec<(&'static str, Fx)>,
    flags: BTreeMap<&'static str, Vec<&'static str>>,
    ships: BTreeMap<&'static str, Vec<&'static str>>,
    /// The rows giving an Axiom, each with its sector (270).
    axioms: Vec<(&'static str, &'static str)>,
    /// The rows giving talent points, each with how many (513).
    talent_points: Vec<(&'static str, u32)>,
}

fn effects() -> &'static Effects {
    static INDEX: std::sync::OnceLock<Effects> = std::sync::OnceLock::new();
    INDEX.get_or_init(|| {
        let mut ix = Effects::default();
        let mut add = |id: &'static str, effects: &'static [TechEffect]| {
            for e in effects {
                match e {
                    TechEffect::Modifier { key, value, when } => {
                        ix.modifiers.entry(key.as_str()).or_default().push((id, *value, when.as_ref()))
                    }
                    TechEffect::CommandOutputAdd { command, resource, value } => {
                        ix.command_adds.push((id, command.as_str(), resource.as_str(), *value))
                    }
                    TechEffect::SciencePerScout { value } => ix.scout_science.push((id, *value)),
                    TechEffect::Flag { flag } => ix.flags.entry(flag.as_str()).or_default().push(id),
                    TechEffect::Ship { ship } => ix.ships.entry(ship.as_str()).or_default().push(id),
                    TechEffect::Axiom { sector } => ix.axioms.push((id, sector.as_str())),
                    TechEffect::TalentPoints { amount } => ix.talent_points.push((id, *amount)),
                }
            }
        };
        for t in &content().earth_tech {
            if t.parts.is_none() {
                add(&t.id, &t.effects);
            }
            if let Some(a) = &t.addon {
                add(&t.id, &a.effects);
            }
            for p in t.parts.iter().flatten() {
                add(&p.id, &p.effects);
            }
        }
        ix
    })
}

/// How far `key`'s Earth Tech sources could still rise this timeline (278, the battle
/// summary's levers): each track lever on it at every row of its track over its factor now,
/// times each row or part giving it (above 1) not yet reached. 1 when nothing is left.
pub fn headroom(g: &GameState, key: &str) -> Fx {
    let c = content();
    let mut h = Fx::ONE;
    for t in c.earth_tech_tracks.iter().filter(|t| t.lever.key == key) {
        let full = lever_factor_at(t, track_rows(&t.id).len() as u32);
        let now = lever_factor(g, t);
        if now > Fx::ZERO && full > now {
            h = h * (full / now);
        }
    }
    for &(id, value, _) in effects().modifiers.get(key).map_or(&[][..], Vec::as_slice) {
        if value > Fx::ONE && !reached(g, id) {
            h = h * value;
        }
    }
    h
}

/// Nothing is held before the reveal.
fn none_held(g: &GameState) -> bool {
    g.saga.timeline.is_none()
}

/// The Axioms the held rows give the Cortex, by sector (268: an Axiom node's one each; 270:
/// of the branch it names), added to those its tree earns (`cortex::axioms_earned_by`). They
/// go with the timeline: a fall wipes them with the Cortex setup.
pub fn axioms(g: &GameState) -> BTreeMap<&'static str, u32> {
    let mut m = BTreeMap::new();
    if none_held(g) {
        return m;
    }
    for &(id, sector) in &effects().axioms {
        if reached(g, id) {
            *m.entry(sector).or_default() += 1;
        }
    }
    m
}

/// The Axioms the held rows give, all sectors.
pub fn axioms_total(g: &GameState) -> u32 {
    axioms(g).values().sum()
}

/// The rows of `track` reached this timeline (270, its lever's count): a "Pick one" row counts
/// once, reached; a row the track leaves empty is no row.
pub fn rows_reached(g: &GameState, track: &str) -> u32 {
    let Some(t) = g.saga.timeline.as_ref() else { return 0 };
    track_rows(track).iter().filter(|u| t.earth_tech.reached.contains_key(&u.id)).count() as u32
}

/// Each track's rows in content order, found once (305: `rows_reached` is asked by every
/// modifier a lever is on).
pub(crate) fn track_rows(track: &str) -> &'static [&'static EarthTech] {
    static INDEX: std::sync::OnceLock<BTreeMap<&'static str, Vec<&'static EarthTech>>> = std::sync::OnceLock::new();
    INDEX
        .get_or_init(|| {
            let mut ix: BTreeMap<&'static str, Vec<&'static EarthTech>> = BTreeMap::new();
            for t in &content().earth_tech {
                ix.entry(t.track.as_str()).or_default().push(t);
            }
            ix
        })
        .get(track)
        .map_or(&[], Vec::as_slice)
}

/// A track's lever factor (270, Matt's "track passive"): `1 + per_node × rows reached`, never
/// below 0.
pub fn lever_factor(g: &GameState, t: &EarthTechTrack) -> Fx {
    lever_factor_at(t, rows_reached(g, &t.id))
}

/// [`lever_factor`] at `n` rows reached.
fn lever_factor_at(t: &EarthTechTrack, n: u32) -> Fx {
    Fx::ONE.saturating_add(t.lever.per_node.checked_mul(Fx::from_int(i64::from(n))).unwrap_or(Fx::MAX)).max(Fx::ZERO)
}

/// The tracks whose lever is on a modifier key, in content order (found once a key: 305).
pub(crate) fn levers_on(key: &str) -> Vec<&'static EarthTechTrack> {
    content().earth_tech_tracks.iter().filter(|t| t.lever.key == key).collect()
}

/// Each of `tracks` (those whose lever is on a key, [`levers_on`]) with a row reached: its
/// id, rows reached and factor, in content order (a source of the key,
/// `modifiers::Source::TrackLever`).
pub(crate) fn lever_sources_in(
    g: &GameState,
    tracks: impl IntoIterator<Item = &'static EarthTechTrack>,
    mut f: impl FnMut(&'static str, u32, Fx),
) {
    if none_held(g) {
        return;
    }
    for t in tracks {
        let n = rows_reached(g, &t.id);
        if n > 0 {
            f(&t.id, n, lever_factor_at(t, n));
        }
    }
}

/// The rows' `modifier` effects on `key`, in content order (found once a key: 305).
pub(crate) fn modifier_rows(key: &str) -> &'static [HeldModifier] {
    effects().modifiers.get(key).map_or(&[][..], Vec::as_slice)
}

/// The held `modifier` effects among `rows` (a key's, [`modifier_rows`]), each with its
/// upgrade's (or part's) id, in content order (the order their product is taken in).
pub(crate) fn held_modifiers_in(r: &Rules, g: &GameState, rows: &[HeldModifier], mut f: impl FnMut(&'static str, Fx)) {
    if none_held(g) {
        return;
    }
    for &(id, value, when) in rows {
        if reached(g, id) && when.is_none_or(|w| holds(r, g, w)) {
            f(id, value);
        }
    }
}

/// Some row's `modifier` effect on `key` holds under a condition (271): only then can a held
/// row's part of `key` change without a row reached or lost.
pub fn conditional(key: &str) -> bool {
    effects().modifiers.get(key).is_some_and(|v| v.iter().any(|(_, _, when)| when.is_some()))
}

/// A held modifier's condition holds now (271).
pub fn holds(r: &Rules, g: &GameState, w: &TechWhen) -> bool {
    match w {
        TechWhen::BoredomAbove { share } => {
            g.amount(super::economy::BOREDOM) > super::boredom::cap_value(r, g) * *share
        }
        TechWhen::ProjectCompleted { project } => super::projects::completed(g, project),
        TechWhen::All { all } => all.iter().all(|w| holds(r, g, w)),
    }
}

/// The held rows giving talent points (513: the Axiom nodes), each with how many, in content
/// order: this timeline's, as the rows are.
pub fn talent_points(g: &GameState) -> Vec<(&'static str, u32)> {
    if none_held(g) {
        return Vec::new();
    }
    effects().talent_points.iter().copied().filter(|(id, _)| reached(g, id)).collect()
}

/// The held rows' extra output of `command`'s `resource` each execution, summed (271).
pub fn command_add(g: &GameState, command: &str, resource: &str) -> Fx {
    if none_held(g) {
        return Fx::ZERO;
    }
    effects()
        .command_adds
        .iter()
        .filter(|(id, c, res, _)| *c == command && *res == resource && reached(g, id))
        .fold(Fx::ZERO, |sum, (_, _, _, v)| sum + *v)
}

/// The commands and resources a held row may add to (271), for the view's flows: each
/// pair once.
pub fn command_adds() -> impl Iterator<Item = (&'static str, &'static str)> {
    let mut seen: Vec<(&'static str, &'static str)> = Vec::new();
    for &(_, c, res, _) in &effects().command_adds {
        if !seen.contains(&(c, res)) {
            seen.push((c, res));
        }
    }
    seen.into_iter()
}

/// Scout Study (271): each swarm scout alive makes the held rows' science a run day, under
/// the source `scout_study` (the funnel takes its share, as of every science gain).
pub fn scout_science(r: &Rules, g: &mut GameState) {
    if none_held(g) {
        return;
    }
    let per = effects().scout_science.iter().filter(|(id, _)| reached(g, id)).fold(Fx::ZERO, |s, (_, v)| s + *v);
    let alive = g.saga.timeline.as_ref().map_or(0, |t| t.swarm.scouts.len());
    if per > Fx::ZERO && alive > 0 {
        let v = super::economy::as_produced(r, g, super::economy::SCIENCE, per.mul_int(alive as i64));
        super::income::produce(r, g, SCOUT_STUDY, super::economy::SCIENCE, v);
    }
}

/// Scout Study's flow source (271).
pub const SCOUT_STUDY: &str = "scout_study";

/// Marks `id` reached on the calendar's day, and seen.
fn reach(g: &mut GameState, id: &str) {
    let Some(t) = g.saga.timeline.as_mut() else { return };
    t.earth_tech.reached.insert(id.to_string(), t.day);
    let number = t.number;
    g.saga.earth_tech.seen.entry(id.to_string()).or_insert(number);
    g.note("earth_tech", id);
}

/// The Earth Tech row cheat (277, `Cheat::EarthTechRow`): reaches row or part `id` now (a
/// part's row with it), no points added. Refused with no timeline or an unknown id.
pub fn grant_row(g: &mut GameState, id: &str) -> Result<(), String> {
    if g.saga.timeline.is_none() {
        return Err("cheat: Earth Tech rows need a timeline (Act 2)".into());
    }
    let Some((row, part)) = content().earth_tech_any(id) else {
        return Err(format!("cheat: unknown Earth Tech row {id:?}"));
    };
    if part.is_some() {
        reach(g, &row.id);
    }
    reach(g, id);
    Ok(())
}

/// Reaches every upgrade whose track's points have come to its row's threshold, in row
/// order per track. A branch reached
/// gives nothing until picked, but holds up nothing (293, Matt's ruling 4): the track's
/// later rows are reached at their thresholds as usual.
pub fn advance(r: &Rules, g: &mut GameState) {
    if !active(g) {
        return;
    }
    for track in &content().earth_tech_tracks {
        if !track_open(r, g, track) {
            continue;
        }
        let pts = points(g, &track.id);
        for t in content().earth_tech.iter().filter(|t| t.track == track.id) {
            if reached(g, &t.id) {
                continue;
            }
            if pts < threshold(r, t.row) {
                break;
            }
            reach(g, &t.id);
        }
    }
}

/// The tracks a `focus` line's target names (420): its ids, `,` between (one id: one track).
pub fn focus_tracks(target: &str) -> impl Iterator<Item = &str> {
    target.split(FOCUS_SEP)
}

/// Between the track ids of a `focus` line's target (420).
pub const FOCUS_SEP: char = ',';

/// A `focus` line's target from the tracks it names: content order, each once (so two
/// lines naming the same set hold the same target). `None`: an unknown track, or none named.
pub fn focus_target<'a>(tracks: impl IntoIterator<Item = &'a str>) -> Option<String> {
    let c = content();
    let named: Vec<&str> = tracks.into_iter().collect();
    if named.is_empty() || named.iter().any(|t| c.earth_tech_track(t).is_none()) {
        return None;
    }
    let ids: Vec<&str> = c.earth_tech_tracks.iter().map(|t| t.id.as_str()).filter(|id| named.contains(id)).collect();
    Some(ids.join(&FOCUS_SEP.to_string()))
}

/// `focus <track>[, <track>...]` (293; 420: several): ticks exactly the named tracks and
/// unticks every other. `Ok(false)`: already so (done). Refused as ticking one is (no
/// timeline, any named track locked), nothing changed.
pub fn focus(r: &Rules, g: &mut GameState, tracks: &str) -> Result<bool, String> {
    running(g)?;
    let mut named = std::collections::BTreeSet::new();
    for track in focus_tracks(tracks) {
        let Some(t) = content().earth_tech_track(track) else { return Err(format!("earth tech: no track {track:?}")) };
        if !track_open(r, g, t) {
            return Err(format!("earth tech: {} is locked", t.name));
        }
        named.insert(track.to_string());
    }
    if g.saga.earth_tech.ticked == named {
        return Ok(false);
    }
    g.saga.earth_tech.ticked = named;
    Ok(true)
}

/// `pick <part>` (293): its row not reached yet, skipped (nothing, the program moves on);
/// the row already picked, either part, done (a pick holds for the timeline); else the
/// pick, as the Earth Tech view makes it. `Err`: it failed, and why.
pub fn pick_line(r: &Rules, g: &mut GameState, part: &str) -> Result<LineOutcome, String> {
    let Some((row, Some(_))) = content().earth_tech_any(part) else {
        return Err(format!("earth tech: no part {part:?}"));
    };
    running(g)?;
    if !reached(g, &row.id) {
        return Ok(LineOutcome::Skipped);
    }
    if picked(g, row).is_some() {
        return Ok(LineOutcome::Done);
    }
    pick(r, g, &row.id, part).map(|()| LineOutcome::Ran)
}

fn running(g: &GameState) -> Result<(), String> {
    if !active(g) {
        return Err("earth tech: no timeline running (before Act 2, or after the victory)".into());
    }
    Ok(())
}

/// The funnel can be `percent`: a multiple of `funnel_step`, 0 to 100 (the slider's steps;
/// a program's `send science` checks the same, 293).
pub fn funnel_step_ok(r: &Rules, percent: u32) -> bool {
    percent <= 100 && percent.is_multiple_of(r.p.earth_tech.funnel_step)
}

/// Sets the funnel to `percent` of science income: a multiple of `funnel_step`, 0 to 100.
pub fn set_funnel(r: &Rules, g: &mut GameState, percent: u32) -> Result<(), String> {
    running(g)?;
    if !funnel_step_ok(r, percent) {
        return Err(format!("earth tech: the funnel takes steps of {}%, 0 to 100", r.p.earth_tech.funnel_step));
    }
    g.saga.earth_tech.funnel = percent;
    Ok(())
}

/// Ticks a track (its share of the funnel's and Proving Grounds' Earth Tech) or unticks it.
pub fn set_track(r: &Rules, g: &mut GameState, track: &str, on: bool) -> Result<(), String> {
    running(g)?;
    let Some(t) = content().earth_tech_track(track) else { return Err(format!("earth tech: no track {track:?}")) };
    if !track_open(r, g, t) {
        return Err(format!("earth tech: {} is locked", t.name));
    }
    if on {
        g.saga.earth_tech.ticked.insert(track.to_string());
    } else {
        g.saga.earth_tech.ticked.remove(track);
    }
    Ok(())
}

/// Picks `part` on a waiting branch: it holds for the timeline.
pub fn pick(r: &Rules, g: &mut GameState, upgrade: &str, part: &str) -> Result<(), String> {
    running(g)?;
    let Some(t) = content().earth_tech(upgrade) else { return Err(format!("earth tech: no upgrade {upgrade:?}")) };
    let Some(parts) = &t.parts else { return Err(format!("earth tech: {} has no parts to pick", t.name)) };
    if !reached(g, upgrade) {
        return Err(format!("earth tech: {} isn't reached yet", t.name));
    }
    if picked(g, t).is_some() {
        return Err(format!("earth tech: {} is already picked", t.name));
    }
    if !parts.iter().any(|p| p.id == part) {
        return Err(format!("earth tech: {} has no part {part:?}", t.name));
    }
    reach(g, part);
    advance(r, g);
    Ok(())
}
