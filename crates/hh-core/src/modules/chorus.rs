//! **chorus** (variant `draft`): Chorus Tech, the first built piece of Act 3 (664; a draft:
//! docs/rules/chorus.md). From the timeline after the career's first win over the Resonator, each
//! timeline starts with `start_cores` cores; a project, a research item and an Earth Tech row each
//! give one more, once a timeline (665), and the player spends them on picks (`content/chorus_tech.json`). Cores are never stored: what the
//! timeline has is counted from its sources, what is left from the picks taken. The timeline
//! holds the picks, so they last through retirements and end with it.

use std::collections::BTreeSet;

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{content, ChorusEffect, ChorusPick, ProjectReward, ResearchEffect};
use crate::fx::Fx;
use crate::rules::Rules;
use crate::said::{say, text, whole, Said};
use crate::state::{join_target, target_names, ChorusTaken, GameState, LineOutcome};

pub static DEF: ModuleDef = ModuleDef {
    id: "chorus",
    variants: &[VariantDef {
        name: "draft",
        params: &[param(
            "start_cores",
            K::Int,
            Some(("0", "1000")),
            "placeholder: the cores each timeline starts with, once Chorus Tech is open",
        )],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub start_cores: u32,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        Ok(Params { start_cores: mc.int("start_cores") as u32 })
    }
}

/// The career flag that opens Chorus Tech: its card sets it, as the timeline after the first win
/// starts (content/events.json).
pub const OPEN_FLAG: &str = "chorus_open";

/// The nav tile.
pub const PANEL: &str = "chorus";

/// Chorus Tech is open: its card has come, this timeline or before.
pub fn open(g: &GameState) -> bool {
    g.saga.timeline.is_some() && g.career.flags.contains(OPEN_FLAG)
}

/// The pick taken this timeline, if it is.
pub fn taken<'a>(g: &'a GameState, id: &str) -> Option<&'a ChorusTaken> {
    g.saga.timeline.as_ref()?.chorus.get(id)
}

/// The picks taken this timeline, in content order.
fn held(g: &GameState) -> impl Iterator<Item = &'static ChorusPick> + '_ {
    let t = g.saga.timeline.as_ref().filter(|t| !t.chorus.is_empty());
    t.into_iter().flat_map(|t| content().chorus_tech.iter().filter(|p| t.chorus.contains_key(&p.id)))
}

/// The research item or project `id` gives cores, and Chorus Tech isn't open: the view leaves its row
/// out and a line naming it waits without saying what for.
pub fn unsaid(g: &GameState, id: &str) -> bool {
    let c = content();
    let gives =
        c.research_item(id).is_some_and(|x| x.effects().iter().any(|e| matches!(e, ResearchEffect::Cores { .. })))
            || c.project(id).is_some_and(|p| p.rewards.iter().any(|w| matches!(w, ProjectReward::Cores { .. })));
    gives && !open(g)
}

/// The cores projects completed this timeline gave (each one's `cores` reward).
pub fn cores_from_projects(g: &GameState) -> u32 {
    super::projects::live_rewards_counted(g)
        .map(|(rw, n)| if let ProjectReward::Cores { amount } = rw { amount.saturating_mul(n) } else { 0 })
        .fold(0, u32::saturating_add)
}

/// The cores research bought this timeline gave (each item's `cores` effect).
pub fn cores_from_research(g: &GameState) -> u32 {
    let given = content().research.iter().filter(|x| g.career.researched.contains(&x.id));
    given
        .flat_map(|x| x.effects())
        .map(|e| if let ResearchEffect::Cores { amount } = e { *amount } else { 0 })
        .fold(0, u32::saturating_add)
}

/// Every core this timeline has had: 0 until Chorus Tech is open.
pub fn cores(r: &Rules, g: &GameState) -> u32 {
    if !open(g) {
        return 0;
    }
    let given = [cores_from_projects(g), cores_from_research(g), super::earth_tech::cores(g)];
    given.into_iter().fold(r.p.chorus.start_cores, u32::saturating_add)
}

/// The cores spent on picks this timeline.
pub fn spent(g: &GameState) -> u32 {
    held(g).map(|p| p.cores).sum()
}

/// The cores left to spend.
pub fn free(r: &Rules, g: &GameState) -> u32 {
    cores(r, g).saturating_sub(spent(g))
}

/// A pick not taken that the free cores pay for (the nav tile's dot).
pub fn spendable(r: &Rules, g: &GameState) -> bool {
    let free = free(r, g);
    open(g) && content().chorus_tech.iter().any(|p| p.cores <= free && taken(g, &p.id).is_none())
}

// ---- what the picks taken do ----

/// What the picks taken add to Earth's own research a day, each with its amount.
pub fn earth_research(g: &GameState) -> Vec<(&'static ChorusPick, Fx)> {
    held(g)
        .filter_map(|p| match p.effect {
            ChorusEffect::EarthResearchPerDay { amount } => Some((p, amount)),
            _ => None,
        })
        .collect()
}

/// A "Pick one" row reached holds all its parts.
pub fn both_sides(g: &GameState) -> bool {
    held(g).any(|p| p.effect == ChorusEffect::BothSides)
}

/// The pick's `modifier` on its key holds now (`modifiers::each_source`).
pub fn is_held(g: &GameState, id: &str) -> bool {
    taken(g, id).is_some()
}

/// The talent points the picks taken give, each with how many.
pub fn talent_points(g: &GameState) -> Vec<(&'static ChorusPick, u32)> {
    held(g)
        .filter_map(|p| match p.effect {
            ChorusEffect::TalentPoints { amount } => Some((p, amount)),
            _ => None,
        })
        .collect()
}

/// The flat cuts on a building's price step from the picks taken, each with its amount. Whether
/// they reach a building at all is `economy::growth_cut_applies`.
pub fn growth_cuts(g: &GameState) -> Vec<(&'static ChorusPick, Fx)> {
    held(g)
        .filter_map(|p| match p.effect {
            ChorusEffect::BuildingGrowthCut { amount } => Some((p, amount)),
            _ => None,
        })
        .collect()
}

/// [`growth_cuts`], summed.
pub fn growth_cut(g: &GameState) -> Fx {
    growth_cuts(g).iter().fold(Fx::ZERO, |sum, x| sum + x.1)
}

/// The pick that silenced ATLAS this timeline, if one did.
pub fn silences_atlas(g: &GameState) -> Option<&'static ChorusPick> {
    held(g).find(|p| p.effect == ChorusEffect::SilenceAtlas)
}

// ---- taking one ----

/// Why `pick` can't be taken now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Blocked {
    Locked,
    Taken,
    /// It needs this many more cores.
    Short(u32),
    /// It names no track, or one that isn't open.
    NoTrack,
    TrackClosed(&'static str),
}

/// Why `pick` can't be taken now (with `track`, where it takes one), in the order checked.
pub fn blocked(r: &Rules, g: &GameState, pick: &ChorusPick, track: Option<&str>) -> Option<Blocked> {
    if !open(g) {
        return Some(Blocked::Locked);
    }
    if taken(g, &pick.id).is_some() {
        return Some(Blocked::Taken);
    }
    if pick.takes_track() {
        let Some(t) = track.and_then(|t| content().earth_tech_track(t)) else { return Some(Blocked::NoTrack) };
        if !super::earth_tech::track_open(r, g, t) {
            return Some(Blocked::TrackClosed(&t.name));
        }
    }
    let free = free(r, g);
    (pick.cores > free).then(|| Blocked::Short(pick.cores - free))
}

/// Takes `id` for the rest of the timeline, and does what it does at once.
pub fn take(r: &Rules, g: &mut GameState, id: &str, track: Option<&str>) -> Result<(), String> {
    let pick = content().chorus_pick(id).ok_or_else(|| format!("chorus tech: no pick {id:?}"))?;
    if track.is_some() && !pick.takes_track() {
        return Err(format!("chorus tech: {} takes no track", pick.name));
    }
    match blocked(r, g, pick, track) {
        None => {}
        Some(Blocked::Locked) => return Err("chorus tech: not open yet".into()),
        Some(Blocked::Taken) => return Err(format!("chorus tech: {} is already taken", pick.name)),
        Some(Blocked::Short(n)) => return Err(format!("chorus tech: {} needs {n} more cores", pick.name)),
        Some(Blocked::NoTrack) => return Err(format!("chorus tech: {} needs an Earth Tech track", pick.name)),
        Some(Blocked::TrackClosed(t)) => return Err(format!("chorus tech: {t} is locked")),
    }
    let t = g.saga.timeline.as_mut().expect("open");
    t.chorus.insert(pick.id.clone(), ChorusTaken { day: t.day, track: track.map(str::to_string) });
    g.note("chorus", &pick.id);
    match pick.effect {
        ChorusEffect::TrackRows { rows } => {
            super::earth_tech::leap(r, g, track.expect("checked above"), rows);
        }
        ChorusEffect::BothSides => super::earth_tech::reach_both_sides(g),
        ChorusEffect::SilenceAtlas => super::atlas::silence(g),
        // Read live while it is held.
        ChorusEffect::EarthResearchPerDay { .. }
        | ChorusEffect::Modifier { .. }
        | ChorusEffect::TalentPoints { .. }
        | ChorusEffect::BuildingGrowthCut { .. } => {}
    }
    Ok(())
}

// ---- a program's `pick` line ----

/// A `pick` line's target for a pick: its id, and after a comma the track it names.
pub fn line_target(pick: &str, track: Option<&str>) -> String {
    join_target(std::iter::once(pick).chain(track))
}

/// The pick and track a `pick` line's target names, if it names a pick of Chorus Tech's: a track
/// exactly where the pick takes one, and a real one.
pub fn of_line(target: &str) -> Option<(&'static ChorusPick, Option<&'static str>)> {
    let mut names = target_names(target);
    let pick = content().chorus_pick(names.next()?)?;
    let track = match names.next() {
        Some(t) => Some(content().earth_tech_track(t)?.id.as_str()),
        None => None,
    };
    (names.next().is_none() && track.is_some() == pick.takes_track()).then_some((pick, track))
}

/// A `pick` line on a pick (`earth_tech::pick_line` is a row's): taken already, done; its cores
/// or its track not there yet, skipped as a row not reached is, with what it waits for (the inner
/// `Err`); else taken.
pub fn pick_line(
    r: &Rules,
    g: &mut GameState,
    pick: &ChorusPick,
    track: Option<&str>,
) -> Result<Result<LineOutcome, Said>, String> {
    Ok(match blocked(r, g, pick, track) {
        Some(Blocked::Taken) => Ok(LineOutcome::Done),
        Some(Blocked::Short(1)) => Err(say("line.wait_core", [])),
        Some(Blocked::Short(n)) => Err(say("line.wait_cores", [("count", whole(n))])),
        Some(Blocked::TrackClosed(t)) => Err(say("line.wait_track", [("track", text(t))])),
        _ => {
            take(r, g, &pick.id, track)?;
            Ok(LineOutcome::Ran)
        }
    })
}

/// The rows `pick` would reach on `track` now, with its points in (the panel's line beside each
/// track): each row's id, in row order.
pub fn rows_ahead(r: &Rules, g: &GameState, pick: &ChorusPick, track: &str) -> Vec<&'static str> {
    let ChorusEffect::TrackRows { rows } = pick.effect else { return Vec::new() };
    let to = super::earth_tech::points(g, track).saturating_add(super::earth_tech::threshold(r, rows));
    let held: BTreeSet<&str> =
        g.saga.timeline.iter().flat_map(|t| t.earth_tech.reached.keys()).map(String::as_str).collect();
    super::earth_tech::track_rows(track)
        .iter()
        .filter(|u| !held.contains(u.id.as_str()) && super::earth_tech::threshold(r, u.row) <= to)
        .map(|u| u.id.as_str())
        .collect()
}
