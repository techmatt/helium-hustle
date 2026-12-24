//! The adversaries' ids and whether each has shown itself: the speculators
//! ([`super::speculators`]) and ATLAS ([`super::atlas`]), each a module of its own.

use crate::state::GameState;

/// The adversaries, fixed ids (like the ideology axes).
pub const SPECULATORS: &str = "speculators";
pub const ATLAS: &str = "atlas";
/// Every adversary.
pub const ADVERSARIES: &[&str] = &[SPECULATORS, ATLAS];

/// The adversary has shown itself (the `adversary_present` condition): a speculator wave has
/// landed this run, or ATLAS has been met in the career.
pub fn present(g: &GameState, who: &str) -> bool {
    if who == ATLAS {
        super::atlas::met(g)
    } else {
        super::speculators::landed(g)
    }
}
