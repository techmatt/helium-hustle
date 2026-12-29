//! The later acts (draft, 042) for the author: just enough play to get
//! through them, not to play them well. It runs only under `acts` > 1
//! (`Brain::later_acts`), and engages only once the swarm is
//! revealed (the Deep Space Telescope) and the calendar runs, so Act 1
//! play, the ladder and the balance reads never meet it. Player strategy: its
//! numbers are knobs' kind, not rules (docs/rulings/sim.md).

use hh_core::{Action, Fx};

use super::Player;

/// Later-act buildings and how many of each it keeps (strategy).
const PROVING_GROUNDS: &str = "proving_grounds";
const BUILD: &[(&str, u32)] =
    &[(PROVING_GROUNDS, 4), ("tachyon_condenser", 3), ("neodymium_mine", 3), ("dyson_foundry", 4)];

/// One look's later-act moves; nothing before the reveal.
pub fn act(p: &mut Player) {
    if !p.view().saga.revealed {
        return;
    }
    if p.view().saga.victory {
        // Done: idle the later acts' buildings (they eat the energy and
        // titanium Act 1's play needs), so play goes on as Act 1's.
        let idle: Vec<String> = p
            .view()
            .buildings
            .iter()
            .filter(|b| b.active > 0 && BUILD.iter().any(|(id, _)| *id == b.id))
            .map(|b| b.id.to_string())
            .collect();
        for id in idle {
            let _ = p.apply(&Action::SetActive { building: id, active: 0 });
        }
        return;
    }
    // Earth Tech: Act 2 leaves it alone (funnel 0, only The Lunar Frontier's one Proving Grounds: 224, 258);
    // from Act 3 (Silence the Resonator done: Catastrophic Success, Rules for Building and The Vault ask for
    // Earth Tech made) it ticks Fringe alone, sends half its science and builds Proving Grounds.
    // (Fringe itself opens in Act 2 since 248.)
    let act3 = p.view().completed_quests.contains(&"qsilenced");
    let fringe_open = act3
        && p.view()
            .earth_tech
            .as_ref()
            .is_some_and(|e| e.tracks.iter().any(|t| t.id == "fringe" && t.locked.is_none()));
    if fringe_open {
        let ticked =
            p.view().earth_tech.as_ref().is_some_and(|e| e.tracks.iter().any(|t| t.id == "fringe" && t.ticked));
        if !ticked {
            let _ = p.apply(&Action::SetEarthTechTrack { track: "fringe".into(), on: true });
            let _ = p.apply(&Action::SetEarthTechFunnel { percent: 50 });
        }
        let _ = p.apply(&Action::Research { research: "proving_grounds_charter".into() });
    }
    // The Lunar Frontier asks for one Proving Grounds (258): research it and build one,
    // the funnel left at 0.
    let lunar_frontier = p.view().quest.as_ref().is_some_and(|q| q.id == "qexperiments_service");
    if lunar_frontier {
        let _ = p.apply(&Action::Research { research: "proving_grounds_charter".into() });
    }
    let charter = p.view().research.iter().any(|x| x.id == "proving_grounds_charter" && x.done);
    for &(id, keep) in BUILD {
        // Not before its Charter: a refused buy would buy land for nothing (258's review).
        if id == PROVING_GROUNDS && ((!fringe_open && !lunar_frontier) || !charter) {
            continue;
        }
        let keep = if id == PROVING_GROUNDS && !fringe_open { 1 } else { keep };
        for _ in 0..2 {
            let v = p.view();
            let Some(b) = v.building(id) else { break };
            if b.owned >= keep {
                break;
            }
            // One more try with land only when land is what an unlocked building lacks (281:
            // a locked one's refused buy bought land for nothing).
            let land_short = b.unlocked && b.short.iter().any(|s| s == "land");
            if p.apply(&Action::Buy { building: id.to_string() }).is_err()
                && (!land_short
                    || p.apply(&Action::BuyLand).is_err()
                    || p.apply(&Action::Buy { building: id.to_string() }).is_err())
            {
                break;
            }
        }
    }
    let v = p.view();
    if v.saga.vault_open && v.saga.tachyon_here > Fx::ZERO {
        let _ = p.apply(&Action::Deposit { resource: "tachyon".into() });
    }
    let v = p.view();
    if v.quest.as_ref().is_some_and(|q| q.kind == "super_timeline") && v.saga.super_blocker.is_none() {
        let _ = p.apply(&Action::BeginSuperTimeline);
    }
    fund_dyson(p);
    let v = p.view();
    // 293: the startup program (Metaprogramming's) replaces the Meta panel's reset plan.
    if v.meta_open && v.startup.is_none() && !v.library.is_empty() {
        let _ = p.apply(&Action::SetStartup { loadout: Some(0) });
    }
}

/// Funds the Dyson Sphere at the most a day on each of its costs.
fn fund_dyson(p: &mut Player) {
    let v = p.view();
    let Some(d) = v.projects.iter().find(|d| d.id == "dyson_sphere" && d.unlocked && !d.completed) else { return };
    let want: Vec<(String, Fx)> = d
        .costs
        .keys()
        .map(|res| (res.clone(), d.max_rates.get(res).copied().unwrap_or(Fx::ZERO)))
        .filter(|(res, max)| d.rates.get(res).is_none_or(|r| r < max))
        .collect();
    for (res, rate) in want {
        let _ = p.apply(&Action::SetProjectRate { project: "dyson_sphere".into(), resource: res, rate });
    }
}
