//! The battle at the arrival (232, docs/rules/arrival.md): one tick battle a wave, the
//! calendar's production and repair between them, the fall when Earth's fleet is wiped
//! out, the timeline won with the mothership, and no retirement from the arrival. The
//! debug timeline: the warships and to-the-arrival cheats on a revealed game.

use super::support::cheat;
use super::{complete_chain_before, rules};
use crate::action::{Action, Cheat};
use crate::content::Condition;
use crate::modules::{arrival, events};
use crate::{Fx, GameState, Rules};

/// Timeline 1 running, with the Retirement panel open.
fn revealed(r: &Rules, seed: u64) -> GameState {
    let mut g = super::revealed(r, seed);
    g.run.enabled_panels.insert("retirement".into());
    g
}

/// `super::later` (timeline 2, nothing ended before it), with the Retirement panel open.
fn later(r: &Rules, seed: u64) -> GameState {
    let mut g = super::later(r, seed);
    g.run.enabled_panels.insert("retirement".into());
    g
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
    assert!(g.career.flags.contains(arrival::ARRIVED_FLAG), "the arrival's flag holds after the fall");
    assert!(!events::holds(&r, &g, "qsilenced", &Condition::BattleWon));
}

#[test]
fn a_strong_fleet_beats_two_waves_repairs_partway_and_destroying_the_mothership_wins() {
    let r = rules();
    let mut g = later(&r, 3);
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
    assert_eq!(t.battle.next, Some(t.day + gap), "wave 2 a gap of `wave_gap_repairs` full repairs later");
    // Since 235's screen a strong fleet comes out of wave 1 barely scratched, so two ships
    // are hurt by hand: one lightly, one badly.
    let t = g.saga.timeline.as_mut().unwrap();
    for (k, share) in [(0, 19), (1, 5)] {
        let w = &mut t.swarm.ships[k];
        w.hull = arrival::full_hull(&w.kind).mul_ratio(share, 20);
    }
    let t = g.saga.timeline.as_ref().unwrap();
    let after1: Vec<Fx> = t.swarm.ships.iter().map(|w| w.hull).collect();
    let full: Vec<Fx> = t.swarm.ships.iter().map(|w| arrival::full_hull(&w.kind)).collect();
    // The gap mends `wave_gap_repairs` of a full hull (339: a small share): a ship missing
    // less than that is whole by wave 2; one worse isn't.
    let light = |k: usize| full[k] - after1[k] <= full[k] * r.p.arrival.wave_gap_repairs;
    assert!((0..after1.len()).any(|k| after1[k] < full[k] && light(k)), "a lightly hurt ship");
    assert!((0..after1.len()).any(|k| !light(k)), "a badly hurt ship");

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
    assert_eq!((t.number, t.day, t.battle.begun), (3, 0, false), "a new timeline from 2100");
}

/// Each wave's record replays to the result the rules got (the view's replay).
#[test]
fn a_wave_record_replays_exactly() {
    let r = rules();
    let mut g = revealed(&r, 5);
    cheat(&r, &mut g, Cheat::Warships { count: 30 });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    let w = g
        .saga
        .history
        .last()
        .map(|h| h.battles[0].clone())
        .unwrap_or_else(|| g.saga.timeline.as_ref().unwrap().battle.fights[0].clone());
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
    let mut g = later(&r, 3);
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
    let mut g = later(&r, 3);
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
    let mut g = later(&r, 3);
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

/// The fleet strength estimate (258): each unit's √(hull × fire a second), summed, times its
/// side's strength; wave 1's at today's intel with intel's extra units, times its threat (278).
#[test]
fn fleet_strength_sums_each_units_estimate_and_wave_1_grows_with_intel() {
    use crate::battle::{shipped, unit_strength};
    use crate::modules::scouts;
    let r = rules();
    let mut g = revealed(&r, 3);
    let b = shipped();
    // A Cutter's one beam: √(900 × 180) = 402.49 (337: 239's × 3); a Lancer's √(270 × 30) =
    // 90; a Drone's burst √(36 × 12) = 20.78; a scout, with no weapon, nothing; each times the
    // one display scale (281); a ship's also times its type's worth (319; 342: the Cutter's
    // 1.28, so 515.19).
    let scale = b.cfg.waves.strength_scale;
    assert_eq!(unit_strength(b, "lancer"), Fx::from_int(90) * scale);
    assert_eq!(b.cfg.ship("cutter").unwrap().worth, Fx::parse("1.28").unwrap());
    assert_eq!((unit_strength(b, "cutter") / scale).floor_int(), 515);
    assert_eq!(unit_strength(b, "scout"), Fx::ZERO);
    assert_eq!(scouts::fleet_strength(&r, &g), Fx::ZERO, "no warships yet");
    let w1 = scouts::wave_strength(&r, &g, 1);
    let units: Fx =
        b.cfg.waves.list[0].units.iter().fold(Fx::ZERO, |s, u| s + unit_strength(b, &u.unit).mul_int(u.count.into()));
    // 327: times the swarm's own strength, `swarm_scale`, at rank 0 its arrival strength.
    let swarm = b.cfg.waves.swarm_scale;
    assert_eq!(scouts::arrival_strength(&r, 0), swarm);
    assert_eq!(w1, units * crate::battle::wave_threat(b, 1) * swarm, "rank 0: the wave's own units, its threat");
    // 355 (Matt): the scale puts wave 1's base strength, at rank 0, at 100.
    assert!((w1.to_f64() - 100.0).abs() < 0.5, "wave 1 at 100 at rank 0: {w1:?}");
    cheat(&r, &mut g, Cheat::Warships { count: 6 });
    let t = g.saga.timeline.as_ref().unwrap();
    let sum = t.swarm.ships.iter().fold(Fx::ZERO, |s, w| s + unit_strength(b, &w.kind));
    assert_eq!(scouts::fleet_strength(&r, &g), sum * scouts::combat_strength(&r, &g));
    // The Timeline chart plots the same estimate (281, message 9200).
    assert_eq!(crate::chronicle::sample_now(&r, &g, true).unwrap().fleet, scouts::fleet_strength(&r, &g));
    // 348 (345's E1): one estimate, each ship at its hull now: a ship at a quarter hull counts
    // half (√ of its share), as a battle summary counts it; the Space card shows the same.
    let mut hurt = g.clone();
    let w0 = &mut hurt.saga.timeline.as_mut().unwrap().swarm.ships[0];
    let kind = w0.kind.clone();
    w0.hull = crate::modules::arrival::full_hull(&kind) / Fx::from_int(4);
    let lost = unit_strength(b, &kind) / Fx::from_int(2) * scouts::combat_strength(&r, &hurt);
    let gap = scouts::fleet_strength(&r, &g) - scouts::fleet_strength(&r, &hurt) - lost;
    assert!(gap.max(-gap) <= Fx::parse("0.00001").unwrap(), "a quarter hull counts half: off by {gap:?}");
    hurt.career.flags.insert(scouts::SEEN_FLAG.into());
    let v = r.view(&hurt).swarm.into_inner().expect("the swarm view once a scout was seen");
    assert_eq!(v.fleet_strength, scouts::fleet_strength(&r, &hurt));
    assert_eq!(
        (v.next_wave, v.next_wave_strength),
        (1, scouts::wave_strength(&r, &hurt, 1)),
        "no wave fought: wave 1 next"
    );
    g.saga.timeline.as_mut().unwrap().swarm.intel = r.p.scouts.intel_per_rank.mul_int(2);
    assert!(scouts::wave_strength(&r, &g, 1) > w1, "intel's extra units and strength raise it");
    // Earth's Armada (2.4) holds at its share of wave 1's.
    let armada = crate::content::content().event("qearths_armada").unwrap();
    let Condition::FleetShare { share } = armada.condition else { panic!("2.4 reads the estimate") };
    let met = scouts::fleet_strength(&r, &g) >= scouts::wave_strength(&r, &g, 1) * share;
    assert_eq!(events::holds(&r, &g, &armada.id, &armada.condition), met);
    cheat(&r, &mut g, Cheat::Warships { count: STRONG });
    assert!(events::holds(&r, &g, &armada.id, &armada.condition), "a strong fleet passes wave 1");
}

/// Act 2's chain (258): after Earth's Armada nothing is open until Earth's first fall; then
/// First Encounter, won by beating wave 1, and Silence the Resonator.
#[test]
fn first_encounter_opens_after_a_fall_and_completes_when_wave_1_is_beaten() {
    let r = rules();
    let mut g = revealed(&r, 3);
    complete_chain_before(&mut g, "qfirst_encounter");
    assert!(events::active_quest(&g).is_none(), "timeline 1: nothing open between 2.4 and the fall");
    cheat(&r, &mut g, Cheat::Warships { count: 4 });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    assert_eq!(events::falls(&g), 1);
    assert_eq!(events::active_quest(&g).map(|e| e.id.as_str()), Some("qfirst_encounter"));
    // Timeline 2: a strong fleet beats wave 1.
    cheat(&r, &mut g, Cheat::Warships { count: STRONG });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 2);
    assert!(g.career.completed_quests.contains("qfirst_encounter"), "wave 1 beaten");
    assert_eq!(events::active_quest(&g).map(|e| e.id.as_str()), Some("qsilenced"));
}

/// A timeline won outright with no fall before it still moves the chain on: First
/// Encounter's trigger reads any ended timeline, and the won arrival completes it and Silence
/// the Resonator (258's diff review; since 299 only a later timeline can be won, so it is
/// numbered 2 here with nothing ended).
#[test]
fn a_timeline_won_outright_moves_the_chain_past_first_encounter() {
    let r = rules();
    let mut g = later(&r, 3);
    complete_chain_before(&mut g, "qfirst_encounter");
    cheat(&r, &mut g, Cheat::Warships { count: STRONG });
    cheat(&r, &mut g, Cheat::ToArrival);
    let mut days = 0;
    while g.saga.history.is_empty() && days < 2000 {
        r.advance(&mut g, 1);
        days += 1;
    }
    assert_eq!(g.saga.history.last().map(|h| h.outcome.as_str()), Some("won"), "the arrival beaten");
    assert_eq!(events::falls(&g), 0);
    r.advance(&mut g, 2);
    assert!(g.career.completed_quests.contains("qfirst_encounter"), "First Encounter done without a fall");
    assert!(g.career.completed_quests.contains("qsilenced"), "Silence the Resonator done");
}

/// 299: timeline 1's loss is certain. A fleet that beats every wave in a later timeline still
/// falls to wave 1 in timeline 1: the wave comes again each time it is wiped out. The record
/// replays exactly, and its start says so (`endless`); the displayed wave strength is the
/// config's, untouched.
#[test]
fn timeline_1_falls_even_with_a_very_strong_fleet() {
    let r = rules();
    let mut g = revealed(&r, 3);
    let wave1 = crate::modules::scouts::wave_strength(&r, &g, 1);
    cheat(&r, &mut g, Cheat::Warships { count: STRONG });
    cheat(&r, &mut g, Cheat::ToArrival);
    assert_eq!(crate::modules::scouts::wave_strength(&r, &g, 1), wave1, "no repeat enters the estimate");
    let mut days = 0;
    while g.saga.history.is_empty() && days < 10 {
        r.advance(&mut g, 1);
        days += 1;
    }
    let end = g.saga.history.last().expect("timeline 1 ends");
    assert_eq!(end.outcome, "fell");
    assert_eq!(end.battles.len(), 1, "wave 1 only");
    let w = &end.battles[0];
    assert!(w.start.endless && w.outcome != "won", "{}", w.outcome);
    let res = crate::battle::play(crate::battle::shipped(), &w.start).unwrap();
    assert_eq!((res.outcome, res.fingerprint, res.ticks), (w.outcome.clone(), w.fingerprint.clone(), w.ticks));
    // The same fleet in a later timeline beats wave 1.
    let mut g = later(&r, 3);
    cheat(&r, &mut g, Cheat::Warships { count: STRONG });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    let f = &g.saga.timeline.as_ref().unwrap().battle.fights[0];
    assert!(!f.start.endless);
    assert_eq!(f.outcome, "won");
}

/// 430 (Matt: one fleet strength estimate, the √hull one, for every reader): for one fleet,
/// hurt ships included, the Space screen's strength and the battle summary's Earth strength
/// are the same figure (`scouts::strength_at_hull`'s weighting, through `fleet_strength` and
/// `start_strength`), and the summary's hull share is that figure over the fleet's at full hull.
#[test]
fn the_space_screens_strength_and_the_battle_summarys_are_one_figure() {
    use crate::modules::scouts;
    let r = rules();
    let mut g = later(&r, 3);
    cheat(&r, &mut g, Cheat::Warships { count: STRONG });
    cheat(&r, &mut g, Cheat::ToArrival);
    // Two ships go in hurt: a quarter and a half of their hull.
    let fleet = &mut g.saga.timeline.as_mut().unwrap().swarm.ships;
    for (w, part) in fleet.iter_mut().zip([4, 2]) {
        w.hull = crate::modules::arrival::full_hull(&w.kind) / Fx::from_int(part);
    }
    r.advance(&mut g, 1);
    let fight = g.saga.timeline.as_ref().unwrap().battle.fights[0].clone();
    let summary = crate::view::battle_summary(&r, &fight);
    assert_eq!(summary.earth.strength, scouts::start_strength(&fight.start), "the summary reads the one estimate");
    assert!(summary.earth.hull_share < Fx::ONE, "it went in hurt: {:?}", summary.earth.hull_share);
    // The same fleet as the Space screen shows it: the ships as the wave began, each at the
    // hull it began with (the state keeps a hull before ship tech, the battle after it).
    let tech = scouts::ship_tech(&r, &g);
    let mut before = g.clone();
    before.career.flags.insert(scouts::SEEN_FLAG.into());
    let t = before.saga.timeline.as_mut().unwrap();
    let model = t.swarm.ships.first().cloned().or_else(|| later_ship(&r)).expect("a warship to copy");
    t.swarm.ships = fight
        .start
        .ships
        .iter()
        .zip(&fight.start.hull)
        .map(|(kind, hull)| crate::state::Warship { kind: kind.clone(), hull: *hull / tech, ..model.clone() })
        .collect();
    assert_eq!(scouts::combat_strength(&r, &before), fight.start.combat_strength);
    let space = r.view(&before).swarm.into_inner().expect("the swarm view").fleet_strength;
    assert_eq!(space, scouts::fleet_strength(&r, &before));
    let off = space - summary.earth.strength;
    assert!(
        off.max(-off) <= Fx::parse("0.00001").unwrap(),
        "Space {space:?}, the summary {:?}",
        summary.earth.strength
    );
    // And the hull share is the √ weighting: under the plain share of hull carried in.
    let full: Fx = fight.start.ships.iter().map(|k| crate::battle::unit_strength(crate::battle::shipped(), k)).sum();
    let share = summary.earth.strength / fight.start.combat_strength / full;
    let off = share - summary.earth.hull_share;
    assert!(off.max(-off) <= Fx::parse("0.00001").unwrap(), "{share:?} against {:?}", summary.earth.hull_share);
}

/// A warship to copy when the fleet is gone (the test above rebuilds the wave's start).
fn later_ship(r: &Rules) -> Option<crate::state::Warship> {
    let mut g = later(r, 3);
    cheat(r, &mut g, Cheat::Warships { count: 1 });
    g.saga.timeline.as_ref().and_then(|t| t.swarm.ships.first().cloned())
}

/// 299: beating wave 1 in timeline 2 with Earth's Armada unfinished skips it (and Feed the
/// Yards): both complete silently, with their rewards and no note, First Encounter completes
/// as usual and Silence the Resonator is the quest.
#[test]
fn a_won_wave_1_skips_an_unfinished_armada_to_silence_the_resonator() {
    let r = rules();
    let mut g = revealed(&r, 3);
    complete_chain_before(&mut g, "qfeed_the_yards");
    // Timeline 1's certain fall (First Encounter's trigger), with Feed the Yards still open.
    cheat(&r, &mut g, Cheat::Warships { count: 4 });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    assert_eq!(events::falls(&g), 1);
    assert_eq!(events::active_quest(&g).map(|e| e.id.as_str()), Some("qfeed_the_yards"), "a fall skips nothing");
    let notes = g.career.log.len();
    cheat(&r, &mut g, Cheat::Warships { count: STRONG });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 2);
    for q in ["qfeed_the_yards", "qearths_armada", "qfirst_encounter"] {
        assert!(g.career.completed_quests.contains(q), "{q} completed");
    }
    assert!(g.career.skipped_quests.contains("qfeed_the_yards") && g.career.skipped_quests.contains("qearths_armada"));
    assert!(!g.career.skipped_quests.contains("qfirst_encounter"), "the skipper completes in play");
    assert!(g.career.flags.contains(crate::modules::scouts::LAUNCH_BONUS_FLAG), "Feed the Yards' reward given");
    let quest_notes: Vec<&str> =
        g.career.log[notes..].iter().filter(|e| e.kind == "quest").map(|e| e.id.as_str()).collect();
    assert_eq!(quest_notes, ["qfirst_encounter"], "no note (popup) for a skipped quest");
    assert_eq!(events::active_quest(&g).map(|e| e.id.as_str()), Some("qsilenced"));
    let v = r.view(&g);
    let skipped: Vec<&str> = v.story.into_inner().iter().filter(|s| s.skipped).map(|s| s.id).collect();
    assert_eq!(skipped, ["qfeed_the_yards", "qearths_armada"]);
}

/// The battle summary (273, docs/ui/battle-summary.md): a lost wave shows both sides' strength, the
/// factors whose product is their ratio, and a cause (the smallest factor below 1); a wave
/// won has no cause. The summaries reach the views: the live arrival's and the ended
/// timeline's.
#[test]
fn the_battle_summary_gives_both_sides_the_factors_and_a_losss_cause() {
    let r = rules();
    let mut g = revealed(&r, 3);
    // 337: one ship stands for three, so a third of the old four (rounded down) loses.
    cheat(&r, &mut g, Cheat::Warships { count: 1 });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    let lost = crate::view::battle_summary(&r, &g.saga.history[0].battles[0]);
    assert_eq!((lost.wave, lost.outcome.as_str(), lost.earth.ships), (1, "lost", 1));
    assert!(lost.earth.strength > Fx::ZERO && lost.swarm.strength > lost.earth.strength);
    assert_eq!(lost.earth.hull_share, Fx::ONE, "a fresh fleet carries its full hull");
    let keys: Vec<&str> = lost.gaps.iter().map(|x| x.key.as_str()).collect();
    assert_eq!(keys, ["numbers", "hull", "strength", "intel_units"]);
    let product = lost.gaps.iter().fold(Fx::ONE, |p, x| p * x.ratio);
    let off = (product - lost.ratio).to_f64().abs();
    assert!(off < 0.01, "the factors multiply to the ratio: {product} vs {}", lost.ratio);
    assert_eq!(lost.cause.as_deref(), Some("numbers"), "one ship against wave 1: too few");
    // A loss with Earth ahead on the estimate names the estimate's blind spot, not a factor
    // (the same record with a far stronger combat strength, still lost).
    let mut ahead = g.saga.history[0].battles[0].clone();
    ahead.start.combat_strength = ahead.start.combat_strength.mul_int(1000);
    let ahead = crate::view::battle_summary(&r, &ahead);
    assert!(ahead.ratio >= Fx::ONE);
    assert_eq!(ahead.cause.as_deref(), Some("estimate"));
    let v = r.view(&g);
    let end = v.saga.last_end.as_ref().expect("an ended timeline");
    assert_eq!(end.battle_summaries.len(), 1);

    let mut g = later(&r, 3);
    cheat(&r, &mut g, Cheat::Warships { count: STRONG });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    let sw = r.view(&g).swarm.into_inner().expect("the swarm view");
    let won = &sw.battle.summaries[0];
    assert_eq!((won.outcome.as_str(), won.cause.as_deref()), ("won", None));
    assert!(won.earth.strength > won.swarm.strength);
    assert!(won.odds > Fx::ONE.mul_ratio(95, 100), "far ahead: the odds near certain");
    assert_eq!(won.build, None, "a win names nothing to build");
}

/// 278: the odds are even at ratio 1 and 9 in 10 at `ratio_for_90` (281: the battle's own
/// spread, no hidden luck).
#[test]
fn odds_follow_the_ratio() {
    let r = rules();
    let p = &r.p.arrival;
    let near = |a: Fx, b: Fx| super::support::near(a, b, Fx::ONE.mul_ratio(5, 10_000));
    assert!(near(arrival::win_odds(&r, Fx::ONE), Fx::ONE.mul_ratio(1, 2)));
    assert!(near(arrival::win_odds(&r, p.ratio_for_90), Fx::ONE.mul_ratio(9, 10)));
    assert!(arrival::win_odds(&r, Fx::ONE.mul_ratio(4, 5)) < Fx::ONE.mul_ratio(2, 10));
}

/// 319 (Matt, Dec 9: skill shows): within a timeline, one more ship of any type, or more ship
/// tech, raises the summary's shown odds.
#[test]
fn more_ships_or_ship_tech_raise_the_shown_odds() {
    let r = rules();
    let mut g = revealed(&r, 3);
    cheat(&r, &mut g, Cheat::Warships { count: 8 });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    let mut f = g.saga.history[0].battles[0].clone();
    f.start.hull.clear();
    // The same fleet at the combat strength that makes it an even fight.
    let even = crate::view::battle_summary(&r, &f).ratio;
    f.start.combat_strength = f.start.combat_strength / even;
    let base = crate::view::battle_summary(&r, &f);
    assert!(base.odds > Fx::ONE.mul_ratio(4, 10) && base.odds < Fx::ONE.mul_ratio(6, 10), "even: {:?}", base.odds);
    for t in crate::battle::shipped().cfg.ships.iter().map(|s| &s.id) {
        let mut more = f.clone();
        more.start.ships.push(t.clone());
        let s = crate::view::battle_summary(&r, &more);
        assert!(s.odds > base.odds, "one more {t} raises the odds");
    }
    let mut tech = f.clone();
    tech.start.combat_strength = tech.start.combat_strength.mul_ratio(11, 10);
    assert!(crate::view::battle_summary(&r, &tech).odds > base.odds, "ship tech raises the odds");
}

/// 278: after a loss to too few ships the summary names the production lever with the most
/// room: the alert level when the shipyards ran at half, shipyard output once it is full.
#[test]
fn a_loss_names_the_production_lever_to_build() {
    let r = rules();
    let mut g = revealed(&r, 3);
    cheat(&r, &mut g, Cheat::Warships { count: 1 });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    let mut f = g.saga.history[0].battles[0].clone();
    assert!(f.levers.is_some(), "the fight keeps its levers");
    let lever = |fill: Fx, shipyard_most: Fx| crate::state::FightLevers {
        alert_fill: fill,
        shipyard: Fx::ONE,
        shipyard_most,
        ship_tech: Fx::ONE,
        ship_tech_most: Fx::ONE.mul_ratio(12, 10),
    };
    f.levers = Some(lever(Fx::ONE.mul_ratio(1, 2), Fx::ONE.mul_ratio(15, 10)));
    let s = crate::view::battle_summary(&r, &f);
    assert_eq!((s.cause.as_deref(), s.build.as_deref()), (Some("numbers"), Some("alert_level")));
    f.levers = Some(lever(Fx::ONE, Fx::ONE.mul_ratio(15, 10)));
    let s = crate::view::battle_summary(&r, &f);
    assert_eq!(s.build.as_deref(), Some("shipyard_output"));
    // Nothing left on the numbers' levers: ship tech, the one with room.
    f.levers = Some(lever(Fx::ONE, Fx::ONE));
    assert_eq!(crate::view::battle_summary(&r, &f).build.as_deref(), Some("ship_tech"));
    // Ahead on the estimate and lost anyway: still a lever, the one with the most room.
    f.levers = Some(lever(Fx::ONE, Fx::ONE.mul_ratio(15, 10)));
    let ships = f.start.ships.clone();
    f.start.ships = ships.iter().cycle().take(ships.len() * 40).cloned().collect();
    f.start.hull.clear();
    let s = crate::view::battle_summary(&r, &f);
    assert!(s.ratio > Fx::ONE, "{}", s.ratio);
    assert_eq!((s.cause.as_deref(), s.build.as_deref()), (Some("estimate"), Some("shipyard_output")));
    f.levers = None;
    assert_eq!(crate::view::battle_summary(&r, &f).build, None, "none recorded");
}

/// Wave achievements (Matt, Dec 7; 290): each wave beaten for the first time, in any timeline,
/// is recorded for good and in that timeline's summary; wave 2's Earth Tech growth is live
/// from then on, and wave 1's credits start the first run of every later timeline.
#[test]
fn beating_each_wave_earns_its_wave_achievement_for_good() {
    let r = rules();
    let mut g = later(&r, 3);
    assert!(!r.view(&g).achievements.into_inner().waves_known, "?? before the arrival");
    let gain = |g: &GameState| crate::modifiers::modifier(&r, g, "earth_tech_gain_mult");
    let before = gain(&g);
    cheat(&r, &mut g, Cheat::Warships { count: STRONG });
    cheat(&r, &mut g, Cheat::ToArrival);
    let mut days = 0;
    while g.saga.history.is_empty() && days < 2000 {
        r.advance(&mut g, 1);
        days += 1;
    }
    assert_eq!(g.saga.history.last().map(|h| h.outcome.as_str()), Some("won"));
    assert_eq!(g.saga.waves_beaten.iter().copied().collect::<Vec<_>>(), [1, 2, 3]);
    assert_eq!(g.saga.history[0].wave_achievements, [1, 2, 3], "in the timeline's summary");
    assert_eq!(gain(&g), before * crate::fx::Fx::parse("1.1").unwrap(), "wave 2: Earth Tech growth +10%");
    let v = r.view(&g).achievements.into_inner();
    assert!(v.waves_known && v.waves.iter().all(|w| w.earned) && v.waves.len() == 3);
    // Wave 1: a later timeline's first run starts with 1,000 credits more, granted.
    assert_eq!(crate::modules::achievements::first_run_credits(&g), Fx::from_int(1000));
    let mut none = g.clone();
    none.saga.waves_beaten.clear();
    let (mut a, mut b) = (g.clone(), none);
    crate::modules::career::new_run(&r, &mut a);
    crate::modules::career::new_run(&r, &mut b);
    assert_eq!(a.amount("credits") - b.amount("credits"), Fx::from_int(1000));
    assert_eq!(a.run.stats.credits_earned, b.run.stats.credits_earned, "not credits earned");
    // Only the first run of a timeline.
    a.career.run_number = 2;
    assert_eq!(crate::modules::achievements::first_run_credits(&a), Fx::ZERO);
}
