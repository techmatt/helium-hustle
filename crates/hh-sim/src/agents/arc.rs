//! Act 2's moves the author makes for a quest alone: The Lunar Frontier's one Proving Grounds, and
//! the startup program. It runs only under `acts` > 1 (`Brain::later_acts`), and engages only once the
//! swarm is revealed (the Deep Space Telescope), so Act 1 play, the ladder and the balance reads never
//! meet it. Player strategy: its numbers are knobs' kind, not rules (docs/rulings/sim.md).

use hh_core::Action;

use super::Player;

const PROVING_GROUNDS: &str = "proving_grounds";

/// One look's moves; nothing before the reveal.
pub fn act(p: &mut Player) {
    if !p.view().saga.revealed {
        return;
    }
    // The Lunar Frontier asks for one Proving Grounds (258): research its Charter and build one,
    // the funnel left at 0 (Act 2 leaves Earth Tech alone: 224).
    if p.view().quest.as_ref().is_some_and(|q| q.id == "qexperiments_service") {
        let _ = p.apply(&Action::Research { research: "proving_grounds_charter".into() });
        // Not before its Charter: a refused buy would buy land for nothing (258's review).
        if p.view().research.iter().any(|x| x.id == "proving_grounds_charter" && x.done) {
            build_one(p);
        }
    }
    let v = p.view();
    // 293: the startup program (Metaprogramming's) replaces the Meta panel's reset plan.
    if v.meta_open && v.startup.is_none() && !v.library.is_empty() {
        let _ = p.apply(&Action::SetStartup { loadout: Some(0) });
    }
}

/// Buys the first Proving Grounds, with land when land is all it lacks.
fn build_one(p: &mut Player) {
    let Some(b) = p.view().building(PROVING_GROUNDS) else { return };
    if b.owned >= 1 {
        return;
    }
    // One more try with land only when land is what an unlocked building lacks (281:
    // a locked one's refused buy bought land for nothing).
    let land_short = b.unlocked && b.short.iter().any(|s| s == "land");
    let buy = Action::Buy { building: PROVING_GROUNDS.to_string() };
    if p.apply(&buy).is_err() && land_short && p.apply(&Action::BuyLand).is_ok() {
        let _ = p.apply(&buy);
    }
}
