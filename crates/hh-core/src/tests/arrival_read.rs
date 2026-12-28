//! The arrival battle's read (232): how fleets fare against the three waves, played as the
//! game plays them (repair and production between). A read, on request only: it plays
//! nothing unless `HH_ARRIVAL_READ` is set, so the full lane's `--include-ignored` passes
//! over it. `HH_ARRIVAL_READ=1 cargo test -p hh-core --release arrival_read -- --ignored --nocapture`
//! (`SEEDS=1,2`, `SIZES=10,40`, `TYPES=start|all|noheal`).

use super::{later, revealed, rules};
use crate::action::{Action, Cheat};
use crate::modules::{arrival, scouts, timeline};
use crate::{Fx, GameState, Rules};

fn list(key: &str, default: &str) -> Vec<u64> {
    std::env::var(key).unwrap_or_else(|_| default.into()).split(',').map(|x| x.trim().parse().unwrap()).collect()
}

/// Plays the calendar's step from the arrival's eve until the timeline ends or its
/// battle is over; one line per wave.
fn waves(r: &Rules, g: &mut GameState) -> Vec<String> {
    let mut out = Vec::new();
    let ended = g.saga.ended;
    // After each wave the fleet holds: ships hurt, and hurt past half their hull.
    let mut after = Vec::new();
    for _ in 0..(3 * arrival::gap_days(r) + 5) {
        let fought = g.saga.timeline.as_ref().unwrap().battle.fights.len();
        timeline::tick(r, g);
        if g.saga.ended != ended {
            break;
        }
        let t = g.saga.timeline.as_ref().unwrap();
        if t.battle.fights.len() > fought {
            let full = |k: &str| arrival::full_hull(k);
            let hurt = t.swarm.ships.iter().filter(|w| w.hull < full(&w.kind)).count();
            let bad = t.swarm.ships.iter().filter(|w| w.hull < full(&w.kind).mul_ratio(1, 2)).count();
            after.push(format!("w{} after: {hurt} hurt, {bad} past half", t.battle.fights.len()));
        }
    }
    if !after.is_empty() {
        out.push(after.join(", "));
    }
    let fights = if g.saga.ended != ended {
        g.saga.history.last().unwrap().battles.clone()
    } else {
        g.saga.timeline.as_ref().unwrap().battle.fights.clone()
    };
    for w in &fights {
        let full: Vec<Fx> = w.start.ships.iter().map(|k| arrival::full_hull(k)).collect();
        let hurt = w.start.hull.iter().zip(&full).filter(|(h, f)| h < f).count();
        out.push(format!(
            "w{} {} ships {}->{} hurt-at-start {} ticks {} strength {} extra {}",
            w.wave,
            w.outcome,
            w.start.ships.len(),
            w.ships_left,
            hurt,
            w.ticks,
            w.start.swarm_strength,
            w.start.extra.iter().map(|u| u.count).sum::<u32>()
        ));
    }
    out
}

#[test]
#[ignore = "a read, on request: HH_ARRIVAL_READ=1 (its doc)"]
fn read() {
    if std::env::var_os("HH_ARRIVAL_READ").is_none() {
        return;
    }
    let r = rules();
    let seeds = list("SEEDS", "1,2,3,4,5,6");
    // Fleets of each size as production draws them (multiplier 1 each): every type (`all`),
    // the start's two (`start`), or every type but the healers, Tender and Ark (`noheal`).
    let types = std::env::var("TYPES").unwrap_or_else(|_| "all".into());
    let cfg = &crate::battle::shipped().cfg;
    let open: Vec<String> = cfg
        .ships
        .iter()
        .map(|s| s.id.clone())
        .filter(|id| match types.as_str() {
            "start" => cfg.warships.start.contains(id),
            "noheal" => id != "tender" && id != "ark",
            _ => true,
        })
        .collect();
    for n in list("SIZES", "10,20,40,80,120,160") {
        for &seed in &seeds {
            // Timeline 2: no fleet beats timeline 1's wave 1 (299).
            let mut g = later(&r, seed);
            let t = g.saga.timeline.as_mut().unwrap();
            let mut stream = crate::rng::Stream::new(seed, crate::battle::fleet::WARSHIPS);
            for _ in 0..n {
                let kind = crate::battle::fleet::draw(cfg, &open, &mut stream).unwrap();
                let hull = arrival::full_hull(&kind);
                t.swarm.ships.push(crate::state::Warship {
                    kind,
                    from: scouts::HOME,
                    at: scouts::HOME,
                    depart: 0,
                    land: 0,
                    target: None,
                    hull,
                });
            }
            r.apply(&mut g, &Action::Cheat { cheat: Cheat::ToArrival }).unwrap();
            println!("{n:>4} ships seed {seed}: {}", waves(&r, &mut g).join(" | "));
        }
    }
    // Timeline 1's own fleet at the arrival (the calendar alone, no runs played).
    for &seed in &seeds {
        let mut g = revealed(&r, seed);
        let arrival = g.saga.timeline.as_ref().unwrap().arrival;
        while g.saga.timeline.as_ref().unwrap().day + 1 < arrival {
            timeline::tick(&r, &mut g);
        }
        let sw = &g.saga.timeline.as_ref().unwrap().swarm;
        let (fleet, rank) = (sw.ships.len(), scouts::rank(&r, sw.intel));
        let open = crate::modules::earth_tech::open_ships(&g).join(",");
        println!(
            "calendar-only timeline 1 seed {seed}: fleet {fleet} rank {rank} open {open}: {}",
            waves(&r, &mut g).join(" | ")
        );
    }
}
