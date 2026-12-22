//! Scope icons (display only, docs/rulings/ui-nav.md): how long a card's effect lasts,
//! read from the rules that decide it, so the client shows a badge without knowing
//! them. `legacy`: kept when the AI retires. `eternal`: kept through everything, a
//! timeline's end included. Run-only research has none. Before the swarm's reveal
//! every durable thing shows `legacy`: the difference needs timelines to explain.
//! Projects are the exception (352): every one outlasts a retirement, so only a
//! `forever` one is tagged, `eternal`, and only from the reveal.

use crate::content::{Event, Research, ResearchEffect, Scope};
use crate::modules::{career, timeline};
use crate::state::GameState;

pub const LEGACY: &str = "legacy";
pub const ETERNAL: &str = "eternal";

/// `eternal`, shown as `legacy` until the reveal.
fn eternal(g: &GameState) -> &'static str {
    if career::flag_set(g, timeline::REVEAL_FLAG) {
        ETERNAL
    } else {
        LEGACY
    }
}

/// A research item: bought research resets at retirement; a career flag
/// (Programming) is kept by retirements and a timeline's end (research.md).
pub fn research(g: &GameState, item: &Research) -> Option<&'static str> {
    match item.effect {
        Some(ResearchEffect::CareerFlag { .. }) => Some(eternal(g)),
        _ => None,
    }
}

/// A project, by its scope (projects.md): `timeline` lasts until a timeline's end,
/// `forever` past it. Every project outlasts a retirement, so only one that carries past a
/// timeline's end is tagged (Matt, 352), and only from the reveal: before it, none is.
pub fn project(g: &GameState, scope: Scope) -> Option<&'static str> {
    match scope {
        Scope::Forever if career::flag_set(g, timeline::REVEAL_FLAG) => Some(ETERNAL),
        _ => None,
    }
}

/// A side quest with a reward: its completion outlives every reset and its unlocks
/// re-apply at each run's start (events.md). One with no unlock of its own has none.
pub fn side_quest(g: &GameState, e: &Event) -> Option<&'static str> {
    (!e.unlocks.is_empty()).then(|| eternal(g))
}
