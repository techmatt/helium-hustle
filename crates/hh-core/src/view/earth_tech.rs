//! Earth Tech's part of the view (docs/rules/earth_tech.md): the funnel, the day's Earth
//! Tech by source, each track's points, tick and rate, and every upgrade's state.

use serde::Serialize;

use super::effects::{self as fx_lines, EffectGroup};
use super::{Shown, Text};
use crate::content::content;
use crate::fx::Fx;
use crate::modules::earth_tech::{self as et, EARTH_TECH_POINTS};
use crate::rules::Rules;
use crate::state::GameState;

/// The flow source Proving Grounds' Earth Tech comes from (the rest of the stock's is the funnel's).
const PROVING_GROUNDS: &str = "building:proving_grounds";

/// (548) What a timeline's tracks started with, for the view's Earth's own research.
#[derive(Debug, Clone, Serialize)]
pub struct StartView {
    pub points: Fx,
    /// The calendar year it had been made by, the timeline's first.
    pub year: i64,
    pub tracks: Vec<Text>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EarthTechView {
    /// The funnel's percent of what is left of each day's new science, and the step it moves in.
    pub funnel: u32,
    pub funnel_step: u32,
    /// The next day's, by source (projected; the day just played's when the next day
    /// ends the run): passive (every open passive track's, what projects (444) and the
    /// Cortex (448) add to it included; before any multiplier), the funnel's and Proving Grounds'.
    pub passive: Fx,
    /// Earth's own research a day by source, as it lands on the tracks (after the gain
    /// multipliers and the Theorem's on Focus's part): the scientists' own first, then
    /// each project's (444), the Cortex's (448) and the Rationalist rank's (515). They add up to the tracks' `from_passive`
    /// and `from_focus`.
    pub own_sources: Vec<OwnSource>,
    /// (548) The Earth Tech each of Earth's own tracks started with; none in a timeline begun before
    /// 598, from 2100, which started with none.
    pub start: Option<StartView>,
    pub from_funnel: Fx,
    pub from_proving_grounds: Fx,
    /// Focus (237; Earth Tech control, 246): its share of passive (the Earth Tech record's
    /// base, `focus_record` (its Earth Tech made, timeline and wave bonus, 324) giving
    /// `focus_base`, plus `focus_projects`), and what it sends a day to the checked tracks, × `active_mult` (448)
    /// and the gain multiplier (0 with none checked).
    pub focus_record: crate::modules::timeline::Record,
    pub focus_base: Fx,
    pub focus_share: Fx,
    pub focus: Fx,
    /// What each completed project adds to Focus's share (448).
    pub focus_projects: Vec<FocusSource>,
    /// The checked open tracks (Focus's targets; none, and Focus redirects nothing).
    pub checked: Vec<Text>,
    /// What Earth's scientists would do through a retirement's gap now (444; the Retirement
    /// panel's line); none when a retirement would cost no days.
    pub gap: Option<GapResearch>,
    /// Active (the funnel's and Proving Grounds', as produced) times a Cortex Theorem's
    /// multiplier (its part per positive ideology rank; 1 without it): what goes to Earth.
    /// Focus's too (448).
    pub active_mult: Fx,
    pub active: Fx,
    /// (516) What multiplies the tracks' gains now (`earth_tech::gain_mult`), by source: already
    /// in the tracks' rates, `own_sources` and `focus`.
    pub gains: Vec<GainView>,
    /// Earth Tech made this timeline.
    pub made: Fx,
    /// The tracks the funnel's and Proving Grounds' Earth Tech goes to now (the ticked
    /// open ones, or every open one when none is).
    pub targets: Vec<Text>,
    /// A "Pick one" upgrade waits for a pick (the nav's dot).
    pub waiting: bool,
    /// The rows every track shares (268), row 1 first: each row's threshold, the view's one
    /// shared scale. A track's upgrade sits in its `row`; a row it leaves empty is an empty slot.
    pub thresholds: Vec<Fx>,
    pub tracks: Vec<TrackView>,
}

/// One source of Earth's own research (444): `source` is `own` (the scientists'), a
/// project's id, `cortex` (448) or `rationalist` (515).
#[derive(Debug, Clone, Serialize)]
pub struct OwnSource {
    pub source: Text,
    pub name: String,
    pub per_day: Fx,
}

/// A completed project's part of Focus's share (448).
#[derive(Debug, Clone, Serialize)]
pub struct FocusSource {
    pub project: Text,
    pub name: Text,
    pub share: Fx,
}

/// Earth's own research through a retirement's gap (444): `focused` with a track checked and
/// some Focus held, `tracks` then the checked ones, else those with passive growth.
#[derive(Debug, Clone, Serialize)]
pub struct GapResearch {
    pub focused: bool,
    pub tracks: Vec<Text>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TrackView {
    pub id: Text,
    pub name: Text,
    pub description: Text,
    /// Why it is locked (the quest that opens it, or "Not open yet" for one a scene opens),
    /// or none.
    pub locked: Option<String>,
    /// A scene opens it and it isn't open yet (Fringe before Dr. Quinn's scene, 248): the view
    /// hides it whole, nothing hinting at it (Matt, Dec 7; 289, parked P7).
    pub hidden: bool,
    /// It grows on its own (248: Fringe doesn't; ticked, it takes Focus as any track: 444).
    pub passive: bool,
    pub points: Fx,
    /// (431) Its Tech level (`earth_tech::tech_level`): the nodes reached this timeline by
    /// position, an empty slot counted, 0 before the first.
    pub level: u32,
    pub ticked: bool,
    /// Its gain a day at the next day's rates (as `EarthTechView`'s): passive (what projects and
    /// the Cortex add to Earth's own research included, less Focus's share when Focus runs), its
    /// share of Focus when checked, and its share of the funnel's and Proving Grounds' when it is
    /// a target (both times the Theorem's multiplier); and those parts.
    pub rate: Fx,
    pub from_passive: Fx,
    pub from_focus: Fx,
    pub from_funnel: Fx,
    pub from_proving_grounds: Fx,
    /// What completed projects grant it a day (248: Fringe's branch project).
    pub from_project: Fx,
    /// (516) What a talent adds to it with the day's Fund commands (`earth_tech::add_to`).
    pub from_funds: Fx,
    /// Its lever (270, Matt's "track passive"): its text, its rows reached and the factor now
    /// (`1 + per_node × rows`, never below 0).
    pub lever_text: Text,
    pub lever_rows: u32,
    pub lever: Fx,
    pub upgrades: Vec<UpgradeView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpgradeView {
    pub id: Text,
    /// Its row in the shared grid (1 first, 268) and that row's threshold.
    pub row: u32,
    pub threshold: Fx,
    pub name: Text,
    pub description: Text,
    /// Reached this timeline (a branch: its points came), and the calendar day it was.
    pub reached: bool,
    pub reached_day: Option<u64>,
    /// Gives its effects now (a plain upgrade reached, a branch picked).
    pub held: bool,
    /// A branch reached and not picked: it gives nothing until picked (293: it holds up
    /// none of the track's later rows).
    pub waiting: bool,
    /// The first timeline it was reached in, if ever.
    pub seen_in: Option<u32>,
    /// The track's last row (248): its capstone.
    pub capstone: bool,
    /// Its name shows (270): reached, seen in an earlier timeline, its open track's next row
    /// not reached, or a row shown from the start (`shown`). Otherwise "??".
    pub known: bool,
    /// Its "Pick one" branches, if it has any.
    pub parts: Vec<TechPartView>,
    /// What it does, as effect lines (289, `effects::tech`; a "Pick one": on its parts), and
    /// its add-on's (268: a second, smaller effect held with the row; none for a row without).
    pub effects: Shown<Vec<EffectGroup>>,
    pub addon_effects: Shown<Vec<EffectGroup>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TechPartView {
    pub id: Text,
    pub name: Text,
    pub description: Text,
    pub picked: bool,
    pub picked_day: Option<u64>,
    pub seen_in: Option<u32>,
    /// What it does, as effect lines (289).
    pub effects: Shown<Vec<EffectGroup>>,
}

/// Earth's own research by source, `base` its day before any multiplier: what the
/// tracks gain of it, split as the sources stand in `base` (each is spread over the tracks
/// alike), the scientists' own taking the remainder.
fn own_sources(r: &Rules, g: &GameState, tracks: &[TrackView], base: Fx) -> Vec<OwnSource> {
    let total = tracks.iter().fold(Fx::ZERO, |a, t| a.saturating_add(t.from_passive).saturating_add(t.from_focus));
    if base <= Fx::ZERO {
        return Vec::new();
    }
    let mut v = vec![OwnSource { source: "own", name: "Earth's scientists".into(), per_day: total }];
    let projects = crate::modules::projects::earth_research(g);
    let mut added: Vec<(Text, String, Fx)> =
        projects.iter().map(|(p, a)| (p.id.as_str(), p.name.clone(), *a)).collect();
    added.push(("cortex", "Knowledge Exchange (Cortex)".into(), et::cortex_research(g)));
    let axis = crate::modules::ideology::RESEARCH_AXIS;
    let rank = super::stock::rank_label(axis, crate::modules::ideology::rank(r, g, axis));
    added.push((axis, rank, crate::modules::ideology::research_added(r, g)));
    for (source, name, amount) in added.into_iter().filter(|x| x.2 > Fx::ZERO) {
        let per_day = if total == base { amount } else { total * (amount / base) };
        v[0].per_day -= per_day;
        v.push(OwnSource { source, name, per_day });
    }
    v
}

/// One source of a gain multiplier: `track` its track's name, none for every track.
#[derive(Debug, Clone, Serialize)]
pub struct GainView {
    pub source: String,
    pub track: Option<Text>,
    pub value: Fx,
}

fn gains(r: &Rules, g: &GameState) -> Vec<GainView> {
    let open = content().earth_tech_tracks.iter().filter(|t| et::track_open(r, g, t));
    let keys = open.filter_map(|t| Some((Some(t.name.as_str()), et::gain_key(&t.id)?)));
    std::iter::once((None, et::GAIN_KEY))
        .chain(keys)
        .flat_map(|(track, key)| {
            super::stock::key_factors(r, g, &[key]).into_iter().map(move |f| GainView {
                source: f.label,
                track,
                value: f.value,
            })
        })
        .collect()
}

/// What Earth's scientists would do through the gap of a retirement now.
fn gap_research(r: &Rules, g: &GameState, checked: &[Text]) -> Option<GapResearch> {
    let day = g.saga.timeline.as_ref()?.day;
    if crate::modules::timeline::gap_end(r, g)? <= day {
        return None;
    }
    let focused = !checked.is_empty() && et::focus_share(r, g) > Fx::ZERO;
    let tracks = if focused { checked.to_vec() } else { et::passive_tracks(r, g) };
    Some(GapResearch { focused, tracks })
}

/// Whether `t` began with `track_start`: every timeline but one begun before 598 from 2100, told by
/// its chart's first sample (timeline 1's is on 2120's eve).
fn began_with_start(r: &Rules, t: &crate::state::Timeline) -> bool {
    let first = crate::modules::timeline::first_day(r);
    t.chronicle.samples.first().is_none_or(|s| s.day + 1 >= first)
}

/// The view from Act 2's start (a timeline running); none before. `next`: the next day
/// as it would play (the view's peek), when it is this run's: the rates are its,
/// projected as the stock's are (234: the last played day's read 0 on a run's first day,
/// and a funnel step while paused showed nothing); else the day just played's.
pub fn build(r: &Rules, g: &GameState, next: Option<&GameState>, skip: bool) -> Option<EarthTechView> {
    if !et::active(g) {
        return None;
    }
    let c = content();
    let s = &g.saga.earth_tech;
    let t = g.saga.timeline.as_ref().expect("active");
    // The next day as it would play: its flows, and the ideology ranks its end reads (Earth's
    // research, the Theorem's multiplier), so the rates shown are what lands.
    let h = next.unwrap_or(g);
    let flows = h.run.today.flows.get(EARTH_TECH_POINTS);
    let from_proving_grounds = flows.and_then(|f| f.get(PROVING_GROUNDS)).map_or(Fx::ZERO, |f| f.produced);
    let all = flows.map_or(Fx::ZERO, |f| f.values().fold(Fx::ZERO, |a, x| a.saturating_add(x.produced)));
    let from_funnel = all - from_proving_grounds;
    let targets = et::targets(r, g);
    // Where the next day's Earth Tech goes: a program's `focus` line may change the ticks (458).
    let lands = et::targets(r, h);
    let n = (lands.len() as i64).max(1);
    let active_mult = et::active_mult(r, h);
    let (funnel_share, pg_share) =
        ((from_funnel * active_mult).mul_ratio(1, n), (from_proving_grounds * active_mult).mul_ratio(1, n));
    // Sandbox (`cheat.rs`) pauses Earth's own growth: no passive, Focus or project rows.
    let paused = g.run.sandbox;
    let split = if paused { Vec::new() } else { et::passive_split(r, h, et::focus_now(r, h)) };
    let checked = et::checked(r, g);
    // As it lands (446): × each track's gain multiplier, as the tracks' own rows.
    let focus = split.iter().fold(Fx::ZERO, |a, x| a.saturating_add(x.2 * et::gain_mult(r, h, x.0)));
    let day_of = |id: &str| t.earth_tech.reached.get(id).copied();
    let unfocused = if paused { Vec::new() } else { et::passive_split(r, h, et::Focus::NONE) };
    let base = unfocused.iter().fold(Fx::ZERO, |a, x| a.saturating_add(x.1));
    let tracks = c
        .earth_tech_tracks
        .iter()
        .map(|tr| {
            let is_open = et::track_open(r, g, tr);
            // The track's rows in content order (305: found once, not filtered per track).
            let rows = et::track_rows(&tr.id);
            let last = rows.last().map(|u| u.id.as_str());
            let upgrades = rows
                .iter()
                .map(|&u| {
                    let capstone = last == Some(u.id.as_str());
                    let reached = day_of(&u.id).is_some();
                    let parts = u
                        .parts
                        .iter()
                        .flatten()
                        .map(|p| TechPartView {
                            id: &p.id,
                            name: &p.name,
                            description: &p.description,
                            picked: et::held(g, &p.id),
                            picked_day: day_of(&p.id),
                            seen_in: s.seen.get(&p.id).copied(),
                            effects: Shown::new(skip, "effects", || fx_lines::tech_now(r, g, &p.effects, Some(&p.id))),
                        })
                        .collect();
                    UpgradeView {
                        id: &u.id,
                        row: u.row,
                        threshold: et::threshold(r, u.row),
                        name: &u.name,
                        description: &u.description,
                        reached,
                        reached_day: day_of(&u.id),
                        held: et::held(g, &u.id) || et::picked(g, u).is_some(),
                        waiting: et::waiting(g, u),
                        seen_in: s.seen.get(&u.id).copied(),
                        capstone,
                        known: et::row_known(r, g, u),
                        parts,
                        effects: Shown::new(skip, "effects", || fx_lines::tech_now(r, g, &u.effects, Some(&u.id))),
                        addon_effects: Shown::new(skip, "addon_effects", || {
                            u.addon.as_ref().map_or(Vec::new(), |a| fx_lines::tech(&a.effects, None))
                        }),
                    }
                })
                .collect();
            let target = is_open && lands.contains(&tr.id.as_str());
            let (from_passive, from_focus) =
                split.iter().find(|x| x.0 == tr.id).map_or((Fx::ZERO, Fx::ZERO), |x| (x.1, x.2));
            let (from_funnel, from_proving_grounds) =
                if target { (funnel_share, pg_share) } else { (Fx::ZERO, Fx::ZERO) };
            let from_project = if paused { Fx::ZERO } else { et::project_per_day(r, h, &tr.id) };
            // As it landed, the gain multiplier in; a Fund by hand has landed already.
            let funds = next.and_then(|h| h.run.today.fund_earth_tech.get(&tr.id));
            let from_funds = funds.copied().unwrap_or_default();
            // Every other part lands × the track's gain multiplier (266: the talents').
            let gain = et::gain_mult(r, h, &tr.id);
            let (from_passive, from_focus, from_funnel, from_proving_grounds, from_project) = (
                from_passive * gain,
                from_focus * gain,
                from_funnel * gain,
                from_proving_grounds * gain,
                from_project * gain,
            );
            TrackView {
                id: &tr.id,
                name: &tr.name,
                description: &tr.description,
                locked: if is_open {
                    None
                } else if let Some(q) = tr.requires.as_deref().filter(|q| !g.career.completed_quests.contains(*q)) {
                    Some(format!("Opens with {}", c.event(q).map_or(q, |e| e.title.as_str())))
                } else {
                    // A scene opens it (248): nothing upcoming is telegraphed.
                    Some("Not open yet".to_string())
                },
                hidden: !et::track_shown(r, g, tr),
                passive: tr.passive,
                points: et::points(g, &tr.id),
                level: et::tech_level(r, g, &tr.id),
                ticked: s.ticked.contains(&tr.id),
                rate: from_passive + from_focus + from_funnel + from_proving_grounds + from_project + from_funds,
                from_passive,
                from_focus,
                from_funnel,
                from_proving_grounds,
                from_project,
                from_funds,
                lever_text: &tr.lever.text,
                lever_rows: et::rows_reached(g, &tr.id),
                lever: et::lever_factor(g, tr),
                upgrades,
            }
        })
        .collect::<Vec<_>>();
    let waiting = tracks.iter().any(|tr| tr.locked.is_none() && tr.upgrades.iter().any(|u| u.waiting));
    Some(EarthTechView {
        funnel: s.funnel,
        funnel_step: r.p.earth_tech.funnel_step,
        passive: base,
        own_sources: own_sources(r, h, &tracks, base),
        start: (r.p.earth_tech.track_start > Fx::ZERO && began_with_start(r, t)).then(|| StartView {
            points: r.p.earth_tech.track_start,
            year: r.p.timeline.act2_year,
            tracks: c.earth_tech_tracks.iter().filter(|x| x.passive).map(|x| x.name.as_str()).collect(),
        }),
        from_funnel,
        from_proving_grounds,
        focus_record: crate::modules::timeline::records(r, h).earth_tech,
        focus_base: et::focus_base_share(r, h),
        focus_share: et::focus_share(r, h),
        focus,
        focus_projects: crate::modules::projects::focus_added(h)
            .into_iter()
            .map(|(p, share)| FocusSource { project: &p.id, name: &p.name, share })
            .collect(),
        gap: gap_research(r, g, &checked),
        checked,
        active_mult,
        active: (from_funnel + from_proving_grounds) * active_mult,
        gains: gains(r, h),
        made: t.earth_tech_made,
        targets,
        waiting,
        thresholds: et::thresholds(r).to_vec(),
        tracks,
    })
}
