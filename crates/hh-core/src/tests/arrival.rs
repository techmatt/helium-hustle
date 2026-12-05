//! The battle at the arrival (232, docs/rules/arrival.md): one tick battle a wave, the
//! calendar's production and repair between them, the fall when Earth's fleet is wiped
//! out, the timeline won with the mothership, and no retirement from the arrival. The
//! debug timeline: the warships and to-the-arrival cheats on a revealed game.

use super::rules;
use crate::action::{Action, Cheat};
use crate::content::Condition;
use crate::modules::{arrival, events, timeline};
use crate::{Fx, GameState, Rules};

fn revealed(r: &Rules, seed: u64) -> GameState {
    let mut g = r.new_game(seed);
    g.career.flags.insert(timeline::REVEAL_FLAG.into());
    g.career.completed_quests.insert("qpower_boot_sequence".into());
    r.advance(&mut g, 1);
    g.run.enabled_panels.insert("retirement".into());
    g
}

fn cheat(r: &Rules, g: &mut GameState, c: Cheat) {
    r.apply(g, &Action::Cheat { cheat: c }).unwrap();
}

/// The debug timeline's strong fleet: enough of every type to beat all three waves.
const STRONG: u32 = 160;

#[test]
fn a_weak_fleet_is_wiped_out_in_wave_1_and_earth_falls() {
    let r = rules();
    let mut g = revealed(&r, 3);
    cheat(&r, &mut g, Cheat::Warships { count: 4 });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    assert_eq!(g.saga.ended, 1, "Earth falls the day its fleet is wiped out");
    let end = &g.saga.history[0];
    assert_eq!(end.outcome, "fell");
    assert_eq!(end.year, r.p.timeline.arrival_year);
    assert_eq!(end.battles.len(), 1, "one wave fought");
    let w = &end.battles[0];
    assert_eq!((w.wave, w.outcome.as_str(), w.ships_left), (1, "lost", 0));
    assert_eq!(w.start.ships.len(), 4);
    assert!(g.career.flags.contains(arrival::ARRIVED_FLAG), "2.3 Drones' condition holds after the fall");
    assert!(!events::holds(&r, &g, "qsilenced", &Condition::BattleWon));
}

#[test]
fn a_strong_fleet_beats_two_waves_repairs_partway_and_destroying_the_mothership_wins() {
    let r = rules();
    let mut g = revealed(&r, 3);
    cheat(&r, &mut g, Cheat::Warships { count: STRONG });
    cheat(&r, &mut g, Cheat::ToArrival);
    assert!(r.is_legal(&g, &Action::Retire), "retiring is open before the arrival");
    r.advance(&mut g, 1);
    let t = g.saga.timeline.as_ref().unwrap();
    assert_eq!(g.saga.ended, 0);
    assert_eq!(t.battle.fights.len(), 1);
    let first = t.battle.fights[0].clone();
    assert_eq!((first.wave, first.outcome.as_str()), (1, "won"), "wave 1 beaten");
    assert!(!r.is_legal(&g, &Action::Retire) && !r.view(&g).can_retire, "no retirement from the arrival");
    let gap = arrival::gap_days(&r);
    assert_eq!(t.battle.next, Some(t.day + gap), "wave 2 a gap of half a full repair later");
    // Since 235's screen a strong fleet comes out of wave 1 barely scratched, so two ships
    // are hurt by hand: one lightly, one badly.
    let t = g.saga.timeline.as_mut().unwrap();
    for (k, share) in [(0, 3), (1, 1)] {
        let w = &mut t.swarm.ships[k];
        w.hull = arrival::full_hull(&w.kind).mul_ratio(share, 4);
    }
    let t = g.saga.timeline.as_ref().unwrap();
    let after1: Vec<Fx> = t.swarm.ships.iter().map(|w| w.hull).collect();
    let full: Vec<Fx> = t.swarm.ships.iter().map(|w| arrival::full_hull(&w.kind)).collect();
    // A ship at half or better mends fully by wave 2; one worse doesn't.
    let half = |k: usize| after1[k] >= full[k].mul_ratio(1, 2);
    assert!((0..after1.len()).any(|k| after1[k] < full[k] && half(k)), "a lightly hurt ship");
    assert!((0..after1.len()).any(|k| !half(k)), "a badly hurt ship");

    r.advance(&mut g, gap - 1);
    let t = g.saga.timeline.as_ref().unwrap();
    assert_eq!(t.battle.fights.len(), 1, "no wave in the gap");
    r.advance(&mut g, 1);
    let t = g.saga.timeline.as_ref().unwrap();
    assert_eq!(t.battle.fights.len(), 2);
    let second = &t.battle.fights[1];
    assert_eq!(second.start.ships.len(), after1.len(), "the survivors (no production without concern)");
    let per_day: Vec<Fx> = full.iter().map(|f| f.mul_ratio(1, r.p.arrival.repair_days)).collect();
    for k in 0..after1.len() {
        let want = (0..gap).fold(after1[k], |h, _| (h + per_day[k]).min(full[k]));
        assert_eq!(second.start.hull[k], want, "ship {k} mends a share a day");
    }
    assert!((0..after1.len()).any(|k| after1[k] < full[k] && second.start.hull[k] == full[k]), "some repair finishes");
    assert!((0..after1.len()).any(|k| second.start.hull[k] < full[k]), "but not all");
    assert_eq!((second.wave, second.outcome.as_str()), (2, "won"), "wave 2 beaten");
    assert_eq!(g.saga.ended, 0);

    r.advance(&mut g, gap);
    assert_eq!(g.saga.ended, 1, "the last wave won ends the timeline (message 7409)");
    let end = &g.saga.history[0];
    assert_eq!(end.outcome, "won");
    assert_eq!(end.battles.len(), 3);
    let third = &end.battles[2];
    assert_eq!((third.wave, third.outcome.as_str()), (3, "won"), "the mothership destroyed");
    assert!(events::holds(&r, &g, "qsilenced", &Condition::BattleWon), "battle_won");
    let t = g.saga.timeline.as_ref().unwrap();
    assert_eq!((t.number, t.day, t.battle.begun), (2, 0, false), "a new timeline from 2100");
}

/// Each wave's record replays to the result the rules got (the view's replay).
#[test]
fn a_wave_record_replays_exactly() {
    let r = rules();
    let mut g = revealed(&r, 5);
    cheat(&r, &mut g, Cheat::Warships { count: 30 });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    let w = g.saga.history.last().map(|h| h.battles[0].clone()).unwrap_or_else(|| g.saga.timeline.as_ref().unwrap().battle.fights[0].clone());
    let res = crate::battle::play(crate::battle::shipped(), &w.start).unwrap();
    assert_eq!((res.outcome, res.fingerprint, res.ticks), (w.outcome, w.fingerprint, w.ticks));
}

/// Intel adds units to each wave, `intel_extra` a rank up to the cap.
#[test]
fn intel_adds_a_few_units_up_to_a_cap() {
    let r = rules();
    assert!(arrival::extra(&r, 0).is_empty());
    let one: u32 = arrival::extra(&r, 1).iter().map(|u| u.count).sum();
    let p = &r.p.arrival;
    assert_eq!(i64::from(one), p.intel_extra.values().sum::<i64>().min(p.intel_extra_cap));
    let many: u32 = arrival::extra(&r, 1000).iter().map(|u| u.count).sum();
    assert_eq!(i64::from(many), p.intel_extra_cap);
}

/// A fought wave carries the intel rank's extra units.
#[test]
fn a_wave_at_an_intel_rank_carries_its_extra_units() {
    let r = rules();
    let mut g = revealed(&r, 3);
    cheat(&r, &mut g, Cheat::Warships { count: STRONG });
    cheat(&r, &mut g, Cheat::ToArrival);
    g.saga.timeline.as_mut().unwrap().swarm.intel = r.p.scouts.intel_per_rank.mul_int(2);
    r.advance(&mut g, 1);
    let t = g.saga.timeline.as_ref().unwrap();
    let start = &t.battle.fights[0].start;
    assert!(!start.extra.is_empty());
    assert_eq!(start.extra, arrival::extra(&r, 2));
}

/// Earth's production runs between waves: ships built in the gap join wave 2 at full hull.
#[test]
fn ships_built_between_waves_join_the_next_at_full_hull() {
    let r = rules();
    let mut g = revealed(&r, 3);
    cheat(&r, &mut g, Cheat::Warships { count: STRONG });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    let t = g.saga.timeline.as_mut().unwrap();
    assert_eq!(t.battle.fights.len(), 1);
    let after1 = t.swarm.ships.len();
    t.swarm.concern_since = Some(t.day);
    t.swarm.concern = r.p.scouts.concern_max;
    // A head start (250: a ship takes its build time, longer than the gap): a keel all but
    // finished.
    let cfg = &crate::battle::shipped().cfg;
    let cost = cfg.ship("picket").unwrap().cost;
    let near = cost - crate::battle::fleet::keel_rate(cfg, "picket").mul_int(10);
    t.swarm.building.push(crate::state::Keel { kind: "picket".into(), laid: t.day - 900, done: near });
    r.advance(&mut g, arrival::gap_days(&r));
    let t = g.saga.timeline.as_ref().unwrap();
    assert_eq!(t.battle.fights.len(), 2);
    let s = &t.battle.fights[1].start;
    assert!(s.ships.len() > after1, "{} built in the gap", s.ships.len() - after1);
    for k in after1..s.ships.len() {
        assert_eq!(s.hull[k], arrival::full_hull(&s.ships[k]), "new ship {k} at full hull");
    }
}

/// From the arrival a forced retirement (boredom at its cap) brings the AI back online at
/// once: the run resets, the calendar doesn't move.
#[test]
fn a_forced_retirement_after_the_arrival_moves_no_calendar() {
    let r = rules();
    let mut g = revealed(&r, 3);
    cheat(&r, &mut g, Cheat::Warships { count: STRONG });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    assert!(arrival::arrived(&g) && g.saga.ended == 0);
    let (day, run, gaps) = (g.saga.timeline.as_ref().unwrap().day, g.career.run_number, g.career.gap_days);
    crate::modules::career::retire(&r, &mut g, true);
    assert_eq!(g.career.run_number, run + 1, "the run resets");
    assert_eq!((g.saga.timeline.as_ref().unwrap().day, g.career.gap_days), (day, gaps), "no gap");
}

/// Waves come in visibly different patterns (one point, a spread, a few vectors).
#[test]
fn the_waves_come_in_three_patterns() {
    use crate::battle::config::Pattern;
    let cfg = &crate::battle::shipped().cfg;
    let p: Vec<Pattern> = cfg.waves.list.iter().map(|w| w.pattern).collect();
    assert_eq!(p, [Pattern::Point, Pattern::Spread, Pattern::Vectors]);
    let boss = cfg.enemies.iter().find(|e| e.boss).unwrap();
    assert!(cfg.waves.list[2].units.iter().any(|u| u.unit == boss.id), "the third carries the mothership");
}
