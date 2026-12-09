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

#[derive(Debug, Clone, Serialize)]
pub struct EarthTechView {
    /// The funnel's percent of science income, and the step it moves in.
    pub funnel: u32,
    pub funnel_step: u32,
    /// What each open track with passive growth gains a day on its own.
    pub passive_per_day: Fx,
    /// How many open tracks grow on their own (248: Fringe never does).
    pub passive_tracks: u32,
    /// The next day's, by source (projected; the day just played's when the next day
    /// ends the run): passive (every open passive track's), the funnel's and Proving Grounds'.
    pub passive: Fx,
    pub from_funnel: Fx,
    pub from_proving_grounds: Fx,
    /// Focus (237; Earth Tech control, 246): its share of passive (the Earth Tech record's
    /// base, `focus_record` made giving `focus_base`, plus `focus_per_rank` per positive rank
    /// of the ranks below), and the passive it redirects a day to the checked tracks (0 with
    /// none checked).
    pub focus_record: Fx,
    pub focus_base: Fx,
    pub focus_per_rank: Fx,
    pub focus_share: Fx,
    pub focus: Fx,
    pub ranks: Vec<AxisRank>,
    /// The checked open tracks with passive growth (Focus's targets; none, and Focus
    /// redirects nothing).
    pub checked: Vec<Text>,
    /// Active (the funnel's and Proving Grounds', as produced) times the Rationalist
    /// multiplier (`1 + active_per_rank × positive Rationalist rank`): what goes to Earth.
    pub active_per_rank: Fx,
    pub active_mult: Fx,
    pub active: Fx,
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

/// One ideology axis's rank, as Focus reads it (a negative rank gives nothing).
#[derive(Debug, Clone, Serialize)]
pub struct AxisRank {
    pub axis: Text,
    pub rank: i64,
    /// Its part of Focus's share (0 for a rank of 0 or below).
    pub share: Fx,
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
    /// It grows on its own and takes Focus (248: Fringe doesn't).
    pub passive: bool,
    pub points: Fx,
    pub ticked: bool,
    /// Its gain a day at the next day's rates (as `EarthTechView`'s): passive (less Focus's
    /// share when Focus runs), its share of Focus when checked, and its share of the funnel's
    /// and Proving Grounds' (times the Rationalist multiplier) when it is a target; and those parts.
    pub rate: Fx,
    pub from_passive: Fx,
    pub from_focus: Fx,
    pub from_funnel: Fx,
    pub from_proving_grounds: Fx,
    /// What completed projects grant it a day (248: Fringe's branch project).
    pub from_project: Fx,
    /// Its lever (270, Matt's "track passive"): the modifier key, what each row reached adds,
    /// its rows reached and the factor now (`1 + per_node × rows`, never below 0).
    pub lever_key: Text,
    pub lever_text: Text,
    pub lever_per_node: Fx,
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
    /// Its quest's title, if it needs one, and whether that is done.
    pub requires: Option<Text>,
    pub requires_met: bool,
    pub placeholder: bool,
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
    /// Its add-on's text (268: a second, smaller effect held with the row), if any.
    pub addon: Option<Text>,
    /// The Cortex sector whose Axiom it gives while held, by name (268: an Axiom node; 270:
    /// typed by branch), if any.
    pub axiom: Option<Text>,
    /// Its name shows (270): reached, seen in an earlier timeline, its open track's next row
    /// not reached, or a row shown from the start (`shown`). Otherwise "??".
    pub known: bool,
    /// The project it opens while held (one whose unlock is this row), if any.
    pub unlocks: Option<Text>,
    pub parts: Vec<TechPartView>,
    /// What it does, as effect lines (289, `effects::tech`; a "Pick one": on its parts), and
    /// its add-on's.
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
    /// The project it opens while picked (one whose unlock is this part), if any.
    pub unlocks: Option<Text>,
    /// What it does, as effect lines (289).
    pub effects: Shown<Vec<EffectGroup>>,
}

/// The project whose unlock is holding Earth Tech row or part `id` (248), by name.
fn unlocks(id: &str) -> Option<Text> {
    // The first project each row or part opens, in content order, found once (305: asked
    // for every row and part on every view).
    static BY_TECH: std::sync::OnceLock<std::collections::BTreeMap<&'static str, Text>> = std::sync::OnceLock::new();
    BY_TECH
        .get_or_init(|| {
            let mut m = std::collections::BTreeMap::new();
            for p in &content().projects {
                if let crate::content::Condition::EarthTech { tech } = &p.unlock {
                    m.entry(tech.as_str()).or_insert(p.name.as_str());
                }
            }
            m
        })
        .get(id)
        .copied()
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
    // The next day as it would play: its flows, and the ideology ranks its end reads (Focus,
    // the Rationalist multiplier), so the rates shown are what lands.
    let h = next.unwrap_or(g);
    let flows = h.run.today.flows.get(EARTH_TECH_POINTS);
    let from_proving_grounds = flows.and_then(|f| f.get(PROVING_GROUNDS)).map_or(Fx::ZERO, |f| f.produced);
    let all = flows.map_or(Fx::ZERO, |f| f.values().fold(Fx::ZERO, |a, x| a.saturating_add(x.produced)));
    let from_funnel = all - from_proving_grounds;
    let passive_per_day = r.p.earth_tech.passive_per_day;
    let targets = et::targets(r, g);
    let n = (targets.len() as i64).max(1);
    let active_mult = et::active_mult(r, h);
    let (funnel_share, pg_share) =
        ((from_funnel * active_mult).mul_ratio(1, n), (from_proving_grounds * active_mult).mul_ratio(1, n));
    // Sandbox (`cheat.rs`) pauses Earth's own growth: no passive, Focus or project rows.
    let paused = g.run.sandbox;
    let split = if paused { Vec::new() } else { et::passive_split(r, h, true) };
    let checked = et::checked(r, g);
    let focus = split.iter().fold(Fx::ZERO, |a, x| a.saturating_add(x.2));
    let day_of = |id: &str| t.earth_tech.reached.get(id).copied();
    let mut open = 0i64;
    let mut passive_tracks = 0u32;
    let tracks = c
        .earth_tech_tracks
        .iter()
        .map(|tr| {
            let is_open = et::track_open(r, g, tr);
            let grows = is_open && tr.passive && !paused;
            open += i64::from(grows);
            passive_tracks += u32::from(grows);
            // The track's rows in content order (305: found once, not filtered per track).
            let rows = et::track_rows(&tr.id);
            let last = rows.last().map(|u| u.id.as_str());
            // 270: the track's next row not reached always shows its name.
            let next = rows.iter().find(|u| day_of(&u.id).is_none()).map(|u| u.id.as_str());
            let upgrades = rows
                .iter()
                .map(|&u| {
                    let capstone = last == Some(u.id.as_str());
                    // 293: once its project is built, the row's other name (Bootstrap's
                    // Theorize gives Insight, 295).
                    let built = u.once_built.as_ref().filter(|o| crate::modules::projects::completed(g, &o.project));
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
                            unlocks: unlocks(&p.id),
                            effects: Shown::new(skip, "effects", || fx_lines::tech(&p.effects, Some(&p.id))),
                        })
                        .collect();
                    UpgradeView {
                        id: &u.id,
                        row: u.row,
                        threshold: et::threshold(r, u.row),
                        name: built.map_or(u.name.as_str(), |o| o.name.as_str()),
                        description: built.map_or(u.description.as_str(), |o| o.description.as_str()),
                        requires: u.requires.as_ref().map(|q| c.event(q).map_or(q.as_str(), |e| e.title.as_str())),
                        requires_met: u.requires.as_ref().is_none_or(|q| g.career.completed_quests.contains(q)),
                        placeholder: u.placeholder,
                        reached,
                        reached_day: day_of(&u.id),
                        held: et::held(g, &u.id) || et::picked(g, u).is_some(),
                        waiting: et::waiting(g, u),
                        seen_in: s.seen.get(&u.id).copied(),
                        capstone,
                        addon: u.addon.as_ref().map(|a| a.description.as_str()),
                        axiom: u.effects.iter().find_map(|e| match e {
                            crate::content::TechEffect::Axiom { sector } => {
                                Some(crate::modules::cortex::sector_name(sector))
                            }
                            _ => None,
                        }),
                        known: reached
                            || s.seen.contains_key(&u.id)
                            || u.shown
                            || (is_open && next == Some(u.id.as_str())),
                        unlocks: unlocks(&u.id),
                        parts,
                        // Once its project is built (293) the row no longer opens it.
                        effects: Shown::new(skip, "effects", || {
                            fx_lines::tech(&u.effects, if built.is_some() { None } else { Some(&u.id) })
                        }),
                        addon_effects: Shown::new(skip, "addon_effects", || {
                            u.addon.as_ref().map_or(Vec::new(), |a| fx_lines::tech(&a.effects, None))
                        }),
                    }
                })
                .collect();
            let target = is_open && targets.contains(&tr.id.as_str());
            let (from_passive, from_focus) =
                split.iter().find(|x| x.0 == tr.id).map_or((Fx::ZERO, Fx::ZERO), |x| (x.1, x.2));
            let (from_funnel, from_proving_grounds) =
                if target { (funnel_share, pg_share) } else { (Fx::ZERO, Fx::ZERO) };
            let from_project = if paused { Fx::ZERO } else { et::project_per_day(r, h, &tr.id) };
            // Every part lands × the track's gain multiplier (266: the talents').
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
                hidden: !is_open && tr.requires.as_deref().is_none_or(|q| g.career.completed_quests.contains(q)),
                passive: tr.passive,
                points: et::points(g, &tr.id),
                ticked: s.ticked.contains(&tr.id),
                rate: from_passive + from_focus + from_funnel + from_proving_grounds + from_project,
                from_passive,
                from_focus,
                from_funnel,
                from_proving_grounds,
                from_project,
                lever_key: &tr.lever.key,
                lever_text: &tr.lever.text,
                lever_per_node: tr.lever.per_node,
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
        passive_per_day,
        passive_tracks,
        passive: passive_per_day.mul_int(open),
        from_funnel,
        from_proving_grounds,
        focus_record: crate::modules::timeline::records(h).earth_tech,
        focus_base: et::focus_base_share(r, h),
        focus_per_rank: r.p.earth_tech.focus_per_rank,
        focus_share: et::focus_share(r, h),
        focus,
        ranks: crate::content::AXES
            .iter()
            .map(|&a| {
                let rank = crate::modules::ideology::rank(r, h, a);
                AxisRank { axis: a, rank, share: et::rank_focus_share(r, rank) }
            })
            .collect(),
        checked,
        active_per_rank: r.p.earth_tech.rationalist_active_per_rank,
        active_mult,
        active: (from_funnel + from_proving_grounds) * active_mult,
        made: t.earth_tech_made,
        targets,
        waiting,
        thresholds: et::thresholds(r).to_vec(),
        tracks,
    })
}
