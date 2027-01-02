//! The Chorus Tech panel (664; docs/ui/chorus.md): the cores, where more come from and at what
//! price, and each pick as it would work now. Display only; `None` until Chorus Tech is open.

use serde::Serialize;

use super::{EarthTechView, Text};
use crate::content::{
    content, ChorusEffect, ChorusPick, Condition, EarthTechTrack, ProjectReward, ResearchEffect, TechEffect,
};
use crate::fx::Fx;
use crate::modules::{atlas, chorus, earth_tech as et, economy, projects, research};
use crate::rules::Rules;
use crate::said::{say, text, whole, Fill, Said};
use crate::state::GameState;

#[derive(Debug, Clone, Serialize)]
pub struct ChorusView {
    /// Cores left to spend, and spent on picks this timeline.
    pub free: u32,
    pub spent: u32,
    /// Cores each timeline starts with.
    pub start: u32,
    /// Some pick not taken can be paid for now (the nav tile's dot).
    pub spendable: bool,
    pub sources: Vec<CoreSource>,
    pub picks: Vec<PickView>,
}

/// A project, a research item or an Earth Tech row that gives cores, once a timeline (665).
#[derive(Debug, Clone, Serialize)]
pub struct CoreSource {
    /// `project`, `research` or `earth_tech`.
    pub kind: Text,
    pub id: Text,
    pub name: Text,
    /// Cores it gives a timeline.
    pub gives: u32,
    /// It has given them this timeline.
    pub done: bool,
    /// Its price now, by resource id (none once done, nor for a row).
    pub costs: Vec<(Text, Fx)>,
    /// (666) What it still waits for, where it is listed before it opens (Dismantle CIPHER, once he
    /// is met).
    pub waits: Option<String>,
    /// Where an Earth Tech row is, and how far its track is from it.
    pub row: Option<CoreRow>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CoreRow {
    pub track: Text,
    /// Its Tech level.
    pub level: u32,
    /// The points its track still needs.
    pub left: Fx,
}

#[derive(Debug, Clone, Serialize)]
pub struct PickView {
    pub id: Text,
    pub name: Text,
    pub cores: u32,
    pub state: PickState,
    /// Cores it still needs; 0 once it can be taken, or is.
    pub short: u32,
    /// What it does, a sentence each, with the numbers as they are now.
    pub says: Vec<Said>,
    /// The calendar day it was taken on, and the track it named.
    pub taken_day: Option<u64>,
    pub taken_track: Option<Text>,
    /// The open tracks it can be taken on; empty for a pick that takes none.
    pub tracks: Vec<PickTrack>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PickState {
    CanTake,
    Taken,
    Short,
}

#[derive(Debug, Clone, Serialize)]
pub struct PickTrack {
    pub id: Text,
    pub name: Text,
    /// The rows the pick would reach on it now, by the name the Earth Tech screen shows
    /// (none for one still "??").
    pub rows: Vec<RowAhead>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RowAhead {
    pub row: u32,
    pub name: Option<String>,
}

fn sources(r: &Rules, g: &GameState) -> Vec<CoreSource> {
    let c = content();
    let mut out = Vec::new();
    for p in &c.projects {
        let gives: u32 =
            p.rewards.iter().map(|w| if let ProjectReward::Cores { amount } = w { *amount } else { 0 }).sum();
        let done = projects::finished(g, p);
        let open = projects::unlocked(r, g, p);
        // 666: an adversary's is listed from the day he is met.
        let met = matches!(p.unlock, Condition::AdversaryHere { .. }) && !projects::unsaid(g, p);
        if gives > 0 && (done || open || met) {
            let costs = projects::cost_ids(p).into_iter().map(|res| (res, projects::cost(r, g, p, res)));
            out.push(CoreSource {
                kind: "project",
                id: &p.id,
                name: &p.name,
                gives,
                done,
                costs: if done { Vec::new() } else { costs.collect() },
                waits: (!done && !open).then(|| super::projects::condition_text(r, &p.unlock)),
                row: None,
            });
        }
    }
    for x in &c.research {
        let gives: u32 =
            x.effects().iter().map(|e| if let ResearchEffect::Cores { amount } = e { *amount } else { 0 }).sum();
        if gives > 0 && research::shown(g, x) {
            let done = research::owned(g, x);
            out.push(CoreSource {
                kind: "research",
                id: &x.id,
                name: &x.name,
                gives,
                done,
                costs: if done { Vec::new() } else { vec![("science", research::price(r, g, x))] },
                waits: None,
                row: None,
            });
        }
    }
    for t in c.earth_tech_tracks.iter().filter(|t| et::track_open(r, g, t)) {
        for u in et::rows_now(g, &t.id) {
            let gives: u32 =
                u.effects.iter().map(|e| if let TechEffect::Cores { amount } = e { *amount } else { 0 }).sum();
            if gives > 0 {
                out.push(CoreSource {
                    kind: "earth_tech",
                    id: &u.id,
                    name: &u.name,
                    gives,
                    done: et::reached(g, &u.id),
                    costs: Vec::new(),
                    waits: None,
                    row: Some(CoreRow {
                        track: &t.name,
                        level: u.row,
                        left: (et::threshold(r, u.row) - et::points(g, &t.id)).max(Fx::ZERO),
                    }),
                });
            }
        }
    }
    out
}

/// What `amount` more of Earth's own research a day comes to on the tracks, with the multipliers
/// it gets now: its share of what the tracks gain of it all ([`EarthTechView::own_sources`]).
fn landed(r: &Rules, g: &GameState, tech: Option<&EarthTechView>, amount: Fx) -> Fx {
    let split = et::passive_split(r, g, et::Focus::NONE);
    let base = split.iter().fold(Fx::ZERO, |a, x| a.saturating_add(x.1));
    let total = tech.map_or(Fx::ZERO, |t| t.own_sources.iter().fold(Fx::ZERO, |a, s| a.saturating_add(s.per_day)));
    if base <= Fx::ZERO || total == base {
        amount
    } else {
        total * (amount / base)
    }
}

/// The building a flat growth cut is shown on: of those it reaches, the one owned most.
fn shown_building(r: &Rules, g: &GameState) -> Option<&'static crate::content::Building> {
    let reached = content().buildings.iter().filter(|b| economy::growth_cut_applies(r, b) && economy::unlocked(g, b));
    // The first of equals, in content order.
    reached.rev().max_by_key(|b| g.owned(&b.id))
}

fn says(r: &Rules, g: &GameState, tech: Option<&EarthTechView>, p: &ChorusPick) -> Vec<Said> {
    let hundred = |v: Fx| Fill::Percent(v.mul_int(100));
    match &p.effect {
        ChorusEffect::EarthResearchPerDay { amount } => vec![say(
            "chorus.pick_open_channel",
            [("amount", Fill::Amount(*amount)), ("adds", Fill::Amount(landed(r, g, tech, *amount)))],
        )],
        ChorusEffect::TrackRows { rows } => vec![say(
            "chorus.pick_leap_ahead",
            [("points", Fill::Cost(et::threshold(r, *rows))), ("rows", whole(*rows))],
        )],
        ChorusEffect::BothSides => {
            let met = content().earth_tech.iter().filter(|t| t.parts.is_some() && et::reached(g, &t.id)).count();
            vec![say("chorus.pick_both_ways", [("count", whole(met as i64))])]
        }
        ChorusEffect::Modifier { value, .. } => {
            let percent = hundred(*value - Fx::ONE);
            // Each has its own row (`Content::check_chorus`).
            let row = format!("chorus.pick_{}", p.id);
            let row = crate::content::panel_texts().iter().find(|t| t.id == row);
            row.map(|t| say(&t.id, [("percent", percent)])).into_iter().collect()
        }
        ChorusEffect::TalentPoints { amount } => vec![say("chorus.pick_clear_mind", [("points", whole(*amount))])],
        ChorusEffect::BuildingGrowthCut { amount } => {
            let held = chorus::growth_cut(g);
            let without = if chorus::is_held(g, &p.id) { held - *amount } else { held };
            let mut v = vec![say("chorus.pick_modular_construction", [("cut", hundred(*amount))])];
            v.extend(shown_building(r, g).map(|b| {
                let step = |cut: Fx| text(super::numbers::trimmed(economy::step_with(r, g, b, cut)));
                say(
                    "chorus.modular_step",
                    [("building", text(&b.name)), ("from", step(without)), ("to", step(without + *amount))],
                )
            }));
            v
        }
        ChorusEffect::SilenceAtlas => {
            let mut v = vec![say("chorus.pick_silence_atlas", [])];
            let named = |a: &&str| {
                let id = format!("atlas.{a}");
                crate::content::panel_texts().iter().find(|t| t.id == id).map(|t| t.text.clone())
            };
            let on = atlas::ACTIONS.iter().filter(|a| atlas::effect(g, a) > Fx::ZERO);
            let on: Vec<String> = on.filter_map(named).collect();
            if !on.is_empty() {
                v.push(say("chorus.silence_ends", [("effects", text(super::effects::listed(&on)))]));
            }
            v
        }
    }
}

/// A row's name as its node on the Earth Tech screen shows it: a "Pick one" row's is its parts'.
fn node_name(u: &crate::content::EarthTech) -> String {
    match &u.parts {
        Some(parts) => parts.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(" / "),
        None => u.name.clone(),
    }
}

fn tracks(r: &Rules, g: &GameState, p: &ChorusPick) -> Vec<PickTrack> {
    if !p.takes_track() {
        return Vec::new();
    }
    let open = content().earth_tech_tracks.iter().filter(|t| et::track_open(r, g, t));
    let one = |t: &'static EarthTechTrack| PickTrack {
        id: &t.id,
        name: &t.name,
        rows: chorus::rows_ahead(r, g, p, &t.id)
            .into_iter()
            .filter_map(|id| content().earth_tech(id))
            .map(|u| RowAhead {
                row: u.row,
                name: (g.saga.earth_tech.seen.contains_key(&u.id) || et::row_shown(r, g, u)).then(|| node_name(u)),
            })
            .collect(),
    };
    open.map(one).collect()
}

/// The panel, once Chorus Tech is open. `tech`: this view's Earth Tech, for what the tracks gain.
pub(super) fn build(r: &Rules, g: &GameState, tech: Option<&EarthTechView>) -> Option<ChorusView> {
    if !chorus::open(g) {
        return None;
    }
    let free = chorus::free(r, g);
    let pick = |p: &'static ChorusPick| {
        let taken = chorus::taken(g, &p.id);
        let short = if taken.is_some() { 0 } else { p.cores.saturating_sub(free) };
        PickView {
            id: &p.id,
            name: &p.name,
            cores: p.cores,
            state: match taken {
                Some(_) => PickState::Taken,
                None if short > 0 => PickState::Short,
                None => PickState::CanTake,
            },
            short,
            says: says(r, g, tech, p),
            taken_day: taken.map(|t| t.day),
            taken_track: taken.and_then(|t| content().earth_tech_track(t.track.as_deref()?)).map(|t| t.name.as_str()),
            tracks: if taken.is_some() { Vec::new() } else { tracks(r, g, p) },
        }
    };
    Some(ChorusView {
        free,
        spent: chorus::spent(g),
        start: r.p.chorus.start_cores,
        spendable: chorus::spendable(r, g),
        sources: sources(r, g),
        picks: content().chorus_tech.iter().map(pick).collect(),
    })
}
