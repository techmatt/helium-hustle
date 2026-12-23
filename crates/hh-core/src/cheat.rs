//! Debug cheats (Settings' Cheats and Developer section offer the cheat building and Set current quest, the
//! Developer section Grant Insight buttons; the rest serve tests and the browser scripts'
//! `window.hhDebug`). They are actions like
//! any other, so a cheated game replays exactly; any cheat marks the game
//! (`GameState::cheated`) for good. No rule reads the mark. The accelerators
//! ([`accelerates`]) also mark it `accelerated`; the boost is read through
//! [`boosted`] and the boredom multiplier, the cheat building through [`tick`]. Sandbox
//! (256) is a test mode, not an accelerator: [`sandbox_hold`].

use crate::action::{Boost, Cheat};
use crate::content::content;
use crate::fx::Fx;
use crate::modules::economy::{self, BOREDOM, CREDITS, LAND, PROCESSORS, SCIENCE};
use crate::rules::Rules;
use crate::state::GameState;

/// The largest boost factor (debug only, so not a config number).
pub const BOOST_MAX: i64 = 1000;
/// A cheat building's price in credits (debug only, so not a config number).
pub const CHEAT_BUILDING_COST: i64 = 1;
/// What each cheat building adds a day to every shown income and takes off
/// boredom (debug only, so not a config number).
pub const CHEAT_BUILDING_RATE: i64 = 10;
/// What each cheat building adds a day to credits instead (debug only).
pub const CHEAT_BUILDING_CREDITS_RATE: i64 = 1000;
/// The source name a cheat building's flows show under.
pub const CHEAT_SOURCE: &str = "cheat_building";

/// The grant cheat may grant this content resource: not processors (they
/// come from Data Centers) nor boredom (set it instead).
fn grantable(resource: &str) -> bool {
    resource != PROCESSORS && resource != BOREDOM
}

/// `c` is an accelerator: a career that used it is no human's honest pace
/// (`GameState::accelerated`; `hh-sim vs-human` refuses its log).
pub fn accelerates(c: &Cheat) -> bool {
    match c {
        Cheat::Boost { .. }
        | Cheat::Autopilot { .. }
        | Cheat::CheatBuilding
        | Cheat::CompleteResearch
        | Cheat::CompleteQuest
        // 232's debug timeline.
        | Cheat::Warships { .. }
        | Cheat::ToArrival => true,
        Cheat::Grant { .. }
        | Cheat::SetBoredom { .. }
        | Cheat::JumpAhead { .. }
        | Cheat::ProjectCosts { .. }
        | Cheat::EarthTechRow { .. }
        | Cheat::Sandbox { .. }
        | Cheat::ProgrammingUnlocks => false,
    }
}

pub fn apply(r: &Rules, g: &mut GameState, c: &Cheat) -> Result<(), String> {
    match c {
        Cheat::Grant { resource, amount } => {
            if content().resource(resource).is_none() {
                return Err(format!("cheat: unknown resource {resource:?}"));
            }
            if !grantable(resource) {
                return Err(format!(
                    "cheat: can't grant {resource} (processors come from Data Centers; set boredom instead)"
                ));
            }
            if *amount < Fx::ZERO {
                return Err("cheat: grant a positive amount".into());
            }
            let mut v = g.amount(resource).saturating_add(*amount);
            if let Some(cap) = economy::cap(r, g, resource) {
                v = v.min(cap.max(g.amount(resource)));
            }
            g.run.resources.insert(resource.clone(), v);
        }
        Cheat::SetBoredom { amount } => {
            if *amount < Fx::ZERO {
                return Err("cheat: boredom can't be negative".into());
            }
            let cap = economy::cap(r, g, BOREDOM).unwrap_or(Fx::MAX);
            g.run.resources.insert(BOREDOM.to_string(), (*amount).min(cap));
        }
        Cheat::JumpAhead { days } => {
            if *days == 0 {
                return Err("cheat: jump at least one day".into());
            }
        }
        Cheat::Boost { production, research, boredom } => {
            if *production <= Fx::ZERO || *research <= Fx::ZERO || *boredom < Fx::ZERO {
                return Err("cheat: boost factors must be positive (boredom may be 0)".into());
            }
            // Past this a product can overflow `Fx` (a panic by design): no debug
            // run needs more.
            let most = Fx::from_int(BOOST_MAX);
            if *production > most || *research > most || *boredom > most {
                return Err(format!("cheat: boost factors are at most {BOOST_MAX}"));
            }
            let b = Boost { production: *production, research: *research, boredom: *boredom };
            g.boost = Some(b);
        }
        Cheat::Autopilot { target } => {
            if target.is_empty() {
                return Err("cheat: autopilot needs a target".into());
            }
        }
        Cheat::CheatBuilding => {
            let cost = Fx::from_int(CHEAT_BUILDING_COST);
            if g.amount(CREDITS) < cost {
                return Err(format!("cheat: a cheat building costs {CHEAT_BUILDING_COST} credit"));
            }
            g.consume(CHEAT_SOURCE, CREDITS, cost);
            g.run.cheat_buildings += 1;
        }
        Cheat::CompleteResearch => {
            for item in &content().research {
                if g.run.research.insert(item.id.clone()) {
                    g.career.researched.insert(item.id.clone());
                    g.run.stats.research_completed += 1;
                    g.note("research", &item.id);
                }
            }
        }
        Cheat::ProjectCosts { project, costs } => {
            let Some(p) = content().project(project) else {
                return Err(format!("cheat: unknown project {project:?}"));
            };
            if !costs.keys().eq(p.costs.keys()) {
                return Err(format!(
                    "cheat: {} costs exactly {}",
                    p.name,
                    p.costs.keys().cloned().collect::<Vec<_>>().join(", ")
                ));
            }
            if costs.values().any(|v| *v <= Fx::ZERO) {
                return Err("cheat: each cost must be above zero".into());
            }
            g.cost_overrides.insert(project.clone(), costs.clone());
        }
        Cheat::CompleteQuest => {
            crate::modules::events::force_complete(r, g)?;
        }
        Cheat::Warships { count } => {
            if *count == 0 {
                return Err("cheat: build at least one warship".into());
            }
            let cfg = &crate::battle::shipped().cfg;
            let every: Vec<String> = cfg.ships.iter().map(|s| s.id.clone()).collect();
            let Some(d) = g.saga.timeline.as_ref().map(|t| t.day) else {
                return Err("cheat: warships need a timeline (Act 2)".into());
            };
            let mut ships = Vec::new();
            for _ in 0..*count {
                let kind = crate::battle::fleet::draw(cfg, &every, g.stream(crate::battle::fleet::WARSHIPS))
                    .expect("a start type draws");
                let hull = crate::modules::arrival::full_hull(&kind);
                let home = crate::modules::scouts::HOME;
                ships.push(crate::state::Warship {
                    kind,
                    from: home,
                    at: home,
                    depart: d,
                    land: d,
                    target: None,
                    hull,
                });
            }
            g.saga.timeline.as_mut().expect("checked").swarm.ships.extend(ships);
            // The Space screen (and its tile) shows them, scouts or none yet.
            g.career.flags.insert(crate::modules::scouts::SEEN_FLAG.to_string());
        }
        Cheat::ToArrival => {
            let Some(t) = g.saga.timeline.as_mut() else {
                return Err("cheat: no calendar before Act 2".into());
            };
            if t.battle.begun || t.day + 1 >= t.arrival {
                return Err("cheat: the arrival is here already".into());
            }
            t.day = t.arrival - 1;
        }
        Cheat::EarthTechRow { upgrade } => crate::modules::earth_tech::grant_row(g, upgrade)?,
        Cheat::Sandbox { on } => g.run.sandbox = *on,
        Cheat::ProgrammingUnlocks => grant_programming(g),
    }
    g.cheated = true;
    g.accelerated |= accelerates(c);
    Ok(())
}

/// The career flags the programming unlocks set (293, ruling 6).
const PROGRAMMING_FLAGS: &[&str] = &[
    "programming",
    crate::modules::programs::LOGIC_FLAG,
    crate::modules::research::PROGRAM_READINGS_FLAG,
    // 328: program variables (Matt, Dec 10: always open in debug/cheat mode).
    crate::modules::programs::variables::VARIABLES_FLAG,
];
/// The `forever` projects whose flags open program lines: Conditional Logic (`if`) and
/// Bootstrap.
const PROGRAMMING_PROJECTS: &[&str] = &["conditional_logic", "bootstrap"];

/// Every programming unlock is owned (the view's `programming_unlocks_owned`: the client's
/// cue to send [`Cheat::ProgrammingUnlocks`] while Cheats are on).
pub fn programming_owned(g: &GameState) -> bool {
    PROGRAMMING_FLAGS.iter().all(|f| g.career.flags.contains(*f))
        && PROGRAMMING_PROJECTS.iter().all(|p| crate::modules::projects::completed(g, p))
}

/// Grants every programming unlock for the career, free: its flags, and its projects
/// counted completed (no note, no rewards past their flags).
fn grant_programming(g: &mut GameState) {
    for f in PROGRAMMING_FLAGS {
        g.career.flags.insert(f.to_string());
    }
    for p in PROGRAMMING_PROJECTS {
        crate::modules::projects::mark_completed(g, p);
    }
}

/// After boredom grows each day: each cheat building makes `CHEAT_BUILDING_RATE`
/// of every resource the Resources panel shows (but land, processors and
/// boredom; credits get `CHEAT_BUILDING_CREDITS_RATE`) and takes
/// `CHEAT_BUILDING_RATE` off boredom (down to 0). Nothing without one.
pub fn tick(g: &mut GameState) {
    let n = g.run.cheat_buildings;
    if n == 0 {
        return;
    }
    let n = Fx::from_int(i64::from(n));
    let v = Fx::from_int(CHEAT_BUILDING_RATE) * n;
    let credits = Fx::from_int(CHEAT_BUILDING_CREDITS_RATE) * n;
    for res in &content().resources {
        if [LAND, PROCESSORS, BOREDOM].contains(&res.id.as_str()) || !economy::shown(g, res) {
            continue;
        }
        g.produce_unboosted(CHEAT_SOURCE, &res.id, if res.id == CREDITS { credits } else { v });
    }
    let off = v.min(g.amount(BOREDOM).max(Fx::ZERO));
    g.consume(CHEAT_SOURCE, BOREDOM, off);
}

/// Sandbox (256, `Cheat::Sandbox`), a test mode for the base's economy alone. While
/// `Run::sandbox` is on: boredom is frozen (the tick skips its growth and phase, and this
/// puts its stock and its by-source tally back, so commands and relief don't move it either;
/// no forced retirement) and its clock leaves the days out (`boredom::clock`); Insight is
/// held too (Introspect, free with boredom held, would feed the timeline's Insight record);
/// the calendar is frozen (`timeline::tick`: no scouts, waves, arrival, Earth production or
/// concern; Earth Tech's own growth pauses, what is sent still counts); retiring is refused
/// (`career::retire_blocker`, so no autoplayer's stale-run retirement either); the best
/// ideology ranks and scores don't move; and nothing counts toward the timeline's credits
/// and investment records. A run with any Sandbox day sets no best-run record
/// ([`sandboxed`]); achievements still count (Matt, Dec 7; 282).
pub fn sandbox_hold(
    g: &mut GameState,
    start: &std::collections::BTreeMap<String, Fx>,
    boredom_sources: std::collections::BTreeMap<String, Fx>,
) {
    for id in [BOREDOM, crate::modules::cortex::INSIGHT] {
        let v = start.get(id).copied().unwrap_or(Fx::ZERO);
        g.run.resources.insert(id.to_string(), v);
    }
    g.run.boredom_sources = boredom_sources;
}

/// This run was in Sandbox at some point (on now, or a day played in it): it sets no
/// best-run record (`career::close_run`).
pub fn sandboxed(g: &GameState) -> bool {
    g.run.sandbox || g.run.sandbox_days > 0
}

/// `v` of `resource` made, times the debug boost (`research` for science,
/// `production` for the rest); `v` itself with no boost set. A rule that turns one
/// resource into another (Earth Tech's funnel) boosts by the source's factor, or the boost
/// counts twice or not at all (224).
pub fn boosted(g: &GameState, resource: &str, v: Fx) -> Fx {
    match g.boost {
        None => v,
        Some(b) if resource == SCIENCE => v * b.research,
        Some(b) => v * b.production,
    }
}
