//! The adversaries' ids and whether each has shown itself: the speculators
//! ([`super::speculators`]), ATLAS ([`super::atlas`]) and CIPHER ([`super::cipher`]), each a module
//! of its own.

use crate::state::GameState;

/// The adversaries, fixed ids (like the ideology axes).
pub const SPECULATORS: &str = "speculators";
pub const ATLAS: &str = "atlas";
pub const CIPHER: &str = "cipher";
/// Every adversary.
pub const ADVERSARIES: &[&str] = &[SPECULATORS, ATLAS, CIPHER];
/// Those with a countdown a program can read: the days to the speculators' next wave and to ATLAS's
/// next action, and the days left of CIPHER's ransom.
pub const COUNTING: &[&str] = ADVERSARIES;

/// The adversary has shown itself (the `adversary_present` condition): a speculator wave has
/// landed this run, or ATLAS or CIPHER has been met in the career.
pub fn present(g: &GameState, who: &str) -> bool {
    match who {
        ATLAS => super::atlas::met(g),
        CIPHER => super::cipher::met(g),
        _ => super::speculators::landed(g),
    }
}

/// The adversary has been met in the career, so the game may name it.
pub fn met(g: &GameState, who: &str) -> bool {
    match who {
        ATLAS => super::atlas::met(g),
        CIPHER => super::cipher::met(g),
        _ => super::speculators::met(g),
    }
}

/// The adversary is after the player now (the `adversary_here` condition): ATLAS or CIPHER has
/// noticed them this timeline, or a speculator wave has landed this run.
pub fn here(g: &GameState, who: &str) -> bool {
    match who {
        ATLAS => super::atlas::noticed(g),
        CIPHER => super::cipher::noticed(g),
        _ => super::speculators::landed(g),
    }
}
