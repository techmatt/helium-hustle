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
pub(super) fn revealed(r: &Rules, seed: u64) -> GameState {
    let mut g = super::revealed(r, seed);
    g.run.enabled_panels.insert("retirement".into());
    g
}

/// `super::later` (timeline 2, nothing ended before it), with the Retirement panel open.
pub(super) fn later(r: &Rules, seed: u64) -> GameState {
    let mut g = super::later(r, seed);
    g.run.enabled_panels.insert("retirement".into());
    g
}

/// The debug timeline's strong fleet: enough of every type to beat all three waves.
pub(super) const STRONG: u32 = 160;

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

    // 558: a win takes a `forever` project's part-paid progress as a fall does.
    let paid = [("credits".to_string(), Fx::from_int(5))].into();
    g.career.forever_projects.progress.insert("starting_science".into(), paid);
    r.advance(&mut g, gap);
    assert_eq!(g.saga.ended, 1, "the last wave won ends the timeline (message 7409)");
    assert!(g.career.forever_projects.progress.is_empty(), "no project is funded across timelines");
    let end = &g.saga.history[0];
    assert_eq!(end.outcome, "won");
    assert_eq!(end.battles.len(), 3);
    let third = &end.battles[2];
    assert_eq!((third.wave, third.outcome.as_str()), (3, "won"), "the mothership destroyed");
    assert!(events::holds(&r, &g, "qsilenced", &Condition::BattleWon), "battle_won");
    let t = g.saga.timeline.as_ref().unwrap();
    let first = crate::modules::timeline::first_day(&r);
    assert_eq!((t.number, t.day, t.battle.begun), (3, first, false), "a new timeline from 2120");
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

/// 599 (Matt): intel is one multiplier. A wave fought at any rank brings the same units, each with
/// the rank's strength more hull, and its shown strength is its own times the same number.
#[test]
fn intel_makes_a_wave_stronger_and_no_larger() {
    use crate::battle::{new_battle, shipped, step};
    use crate::modules::scouts;
    let r = rules();
    let at = |rank: i64| {
        let mut g = later(&r, 3);
        cheat(&r, &mut g, Cheat::Warships { count: STRONG });
        cheat(&r, &mut g, Cheat::ToArrival);
        g.saga.timeline.as_mut().unwrap().swarm.intel = r.p.scouts.intel_per_rank.mul_int(rank);
        r.advance(&mut g, 1);
        let start = g.saga.timeline.as_ref().unwrap().battle.fights[0].start.clone();
        let mut b = new_battle(shipped(), &start).unwrap();
        while !b.units.iter().any(|u| !u.human) {
            step(shipped(), &mut b);
        }
        b.units.iter().filter(|u| !u.human).map(|u| (u.def, u.max_hp)).collect::<Vec<_>>()
    };
    let base = at(0);
    for rank in [1, 4, 6] {
        let mult = scouts::strength(&r, rank as u32);
        let now = at(rank);
        assert_eq!(now.len(), base.len(), "rank {rank}");
        for (a, b) in now.iter().zip(&base) {
            assert_eq!(a.0, b.0, "rank {rank}: the same units");
            assert!(
                super::support::near(a.1, b.1 * mult, Fx::ONE.mul_ratio(1, 100)),
                "rank {rank}: {:?} {:?}",
                a.1,
                b.1
            );
        }
    }
    let shown = |rank: u32| scouts::wave_strength_at(&r, 1, rank).round_whole().floor_int();
    assert_eq!([0, 1, 2, 4].map(shown), [130, 148, 169, 219], "wave 1 as shown (Matt, 625)");
    for wave in 1..=3 {
        let own = scouts::wave_strength_at(&r, wave, 0);
        for rank in 1..9 {
            let want = own * scouts::strength(&r, rank);
            let got = scouts::wave_strength_at(&r, wave, rank);
            assert!(
                super::support::near(got, want, Fx::ONE.mul_ratio(1, 100)),
                "wave {wave}, rank {rank}: {got} {want}"
            );
        }
    }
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
    t.swarm.concern = r.p.scouts.concern_max;
    // A head start (250: a ship takes its build time, longer than the gap): a keel all but
    // finished.
    let cfg = &crate::battle::shipped().cfg;
    let cost = cfg.ship("picket").unwrap().class.cost;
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
/// side's strength; wave 1's at today's intel, times its threat (278).
#[test]
fn fleet_strength_sums_each_units_estimate_and_wave_1_grows_with_intel() {
    use crate::battle::{shipped, unit_strength};
    use crate::modules::scouts;
    let r = rules();
    let mut g = revealed(&r, 3);
    let b = shipped();
    // A light's one beam: √(900 × 150) = 367.42; a Lancer's √(270 × 30) = 90; a Shard's burst
    // √(36 × 12) = 20.78; a scout, with no weapon, nothing; each times the one display scale (281).
    let scale = b.cfg.waves.strength_scale;
    assert_eq!(unit_strength(b, "lancer"), Fx::from_int(90) * scale);
    assert_eq!((unit_strength(b, "cutter") / scale).floor_int(), 367);
    assert_eq!(unit_strength(b, "scout"), Fx::ZERO);
    assert_eq!(scouts::fleet_strength(&r, &g), Fx::ZERO, "no warships yet");
    let w1 = scouts::wave_strength(&r, &g, 1);
    let units: Fx =
        b.cfg.waves.list[0].units.iter().fold(Fx::ZERO, |s, u| s + unit_strength(b, &u.unit).mul_int(u.count.into()));
    // 327: times the swarm's own strength, `swarm_scale`, at rank 0 its arrival strength.
    let swarm = b.cfg.waves.swarm_scale;
    assert_eq!(scouts::arrival_strength(&r, 0), swarm);
    assert_eq!(w1, units * crate::battle::wave_threat(b, 1) * swarm, "rank 0: the wave's own units, its threat");
    // 625 (Matt): wave 1 reads 130 at rank 0, on the scale that had it at 100 (355), so waves 2 and 3
    // read as they did.
    let shown = [1, 2, 3].map(|w| scouts::wave_strength(&r, &g, w).round_whole().floor_int());
    assert_eq!(shown, [130, 155, 180]);
    cheat(&r, &mut g, Cheat::Warships { count: 6 });
    let t = g.saga.timeline.as_ref().unwrap();
    let sum = t.swarm.ships.iter().fold(Fx::ZERO, |s, w| s + unit_strength(b, &w.kind));
    let mix = scouts::ships_mix(&t.swarm.ships).factor(b);
    assert_eq!(mix, Fx::ONE, "the cheat's fleet is even");
    assert_eq!(scouts::fleet_strength(&r, &g), sum * scouts::combat_strength(&r, &g));
    // 555: one color alone is worth (1/3)^(3/2) of it.
    let mut one = g.clone();
    for w in &mut one.saga.timeline.as_mut().unwrap().swarm.ships {
        w.kind = "tender".into();
    }
    let even = unit_strength(b, "tender").mul_int(6) * scouts::combat_strength(&r, &one);
    let share = scouts::fleet_strength(&r, &one) / even;
    assert!((share.to_f64() - 0.57735).abs() < 1e-4, "{share}");
    // The Timeline chart plots the same estimate (281, message 9200).
    assert_eq!(crate::chronicle::sample_now(&r, &g, true).unwrap().fleet, scouts::fleet_strength(&r, &g));
    // 348 (345's E1): one estimate, each ship at its hull now: a ship at a quarter hull counts
    // half (√ of its share), as a battle summary counts it; the Space card shows the same.
    let mut hurt = g.clone();
    let w0 = &mut hurt.saga.timeline.as_mut().unwrap().swarm.ships[0];
    let kind = w0.kind.clone();
    w0.hull = crate::modules::arrival::full_hull(&kind) / Fx::from_int(4);
    let lost = unit_strength(b, &kind) / Fx::from_int(2) * scouts::combat_strength(&r, &hurt);
    // Its color falls behind by what it lost, so the uneven colors' cost is taken off both sides first.
    let mixed = scouts::ships_mix(&hurt.saga.timeline.as_ref().unwrap().swarm.ships).factor(b);
    let gap = scouts::fleet_strength(&r, &g) - scouts::fleet_strength(&r, &hurt) / mixed - lost;
    assert!(gap.max(-gap) <= Fx::parse("0.001").unwrap(), "a quarter hull counts half: off by {gap:?}");
    hurt.career.flags.insert(scouts::SEEN_FLAG.into());
    let v = r.view(&hurt).swarm.into_inner().expect("the swarm view once a scout was seen");
    assert_eq!(v.fleet_strength, scouts::fleet_strength(&r, &hurt));
    // 602: wave 1 is next, its strength told only once it has been fought in some timeline.
    assert_eq!((v.next_wave, v.battle.makeup.len()), (1, 0), "never met");
    let mut met = hurt.clone();
    cheat(&r, &mut met, Cheat::ToArrival);
    r.advance(&mut met, 1);
    let v = r.view(&met).swarm.into_inner().unwrap();
    let waves: Vec<_> = v.battle.makeup.iter().map(|w| (w.wave, w.strength)).collect();
    assert_eq!((v.next_wave, waves), (1, vec![(1, scouts::wave_strength(&r, &met, 1))]), "met");
    g.saga.timeline.as_mut().unwrap().swarm.intel = r.p.scouts.intel_per_rank.mul_int(2);
    assert!(scouts::wave_strength(&r, &g, 1) > w1, "intel raises it");
    // Busy Skies holds at its share of wave 1's.
    let armada = crate::content::content().event("qearths_armada").unwrap();
    let Condition::FleetShare { share } = armada.condition else { panic!("2.7 reads the estimate") };
    let met = scouts::fleet_strength(&r, &g) >= scouts::wave_strength(&r, &g, 1) * share;
    assert_eq!(events::holds(&r, &g, &armada.id, &armada.condition), met);
    // 570: its bar reads the target as Space does, to the nearest whole, and never full while unmet.
    let bar = |g: &GameState| events::progress(&r, g, &armada.condition).unwrap();
    for rank in 0..6 {
        g.saga.timeline.as_mut().unwrap().swarm.intel = r.p.scouts.intel_per_rank.mul_int(rank);
        let (now, target) = bar(&g);
        assert_eq!(target, (scouts::wave_strength(&r, &g, 1) * share).round_whole(), "intel rank {rank}");
        assert_eq!(now >= target, events::holds(&r, &g, &armada.id, &armada.condition), "intel rank {rank}");
        // 599: and says what intel did to it, nothing at rank 0.
        let mut open = g.clone();
        complete_chain_before(&mut open, "qearths_armada");
        super::ended(&mut open, |_| ());
        let intel = r.view(&open).quest.as_ref().expect("Busy Skies is open").intel.clone();
        assert_eq!(intel.is_some(), rank > 0, "intel rank {rank}");
        if let Some(i) = intel {
            assert_eq!(i.base, scouts::wave_strength_at(&r, 1, 0) * share);
            assert_eq!(i.mult, scouts::strength(&r, rank as u32));
        }
    }
    cheat(&r, &mut g, Cheat::Warships { count: STRONG });
    assert!(events::holds(&r, &g, &armada.id, &armada.condition), "a strong fleet passes wave 1");
}

/// Act 2's chain (258, 602): after The Base Runs Itself nothing is open until Earth's first fall; then
/// Busy Skies, First Encounter, won by beating wave 1, and Silence the Resonator.
#[test]
fn busy_skies_opens_after_a_fall_and_first_encounter_completes_when_wave_1_is_beaten() {
    let r = rules();
    let mut g = revealed(&r, 3);
    complete_chain_before(&mut g, "qearths_armada");
    assert!(events::active_quest(&g).is_none(), "timeline 1: nothing open between 2.6 and the fall");
    cheat(&r, &mut g, Cheat::Warships { count: 4 });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    assert_eq!(events::falls(&g), 1);
    assert_eq!(events::active_quest(&g).map(|e| e.id.as_str()), Some("qearths_armada"));
    let mut early = g.clone();
    // Timeline 2: a strong fleet fills the skies, then beats wave 1.
    cheat(&r, &mut g, Cheat::Warships { count: STRONG });
    r.advance(&mut g, 1);
    assert_eq!(events::active_quest(&g).map(|e| e.id.as_str()), Some("qfirst_encounter"));
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 2);
    assert!(g.career.completed_quests.contains("qfirst_encounter"), "wave 1 beaten");
    // 629: both opened, so both tell their stories.
    assert_eq!([texts_told(&r, &g, "qearths_armada"), texts_told(&r, &g, "qfirst_encounter")], [(true, true); 2]);
    assert_eq!(events::active_quest(&g).map(|e| e.id.as_str()), Some("qsilenced"));

    // 633: wave 1 beaten while Busy Skies is open skips it. Its turn had come: it keeps both texts. First
    // Encounter's comes only by that skip, so it tells its payoff alone.
    std::sync::Arc::make_mut(&mut early.saga.history)[0].battles[0].outcome = "won".into();
    events::check(&r, &mut early);
    assert!(early.career.skipped_quests.contains("qearths_armada"));
    assert_eq!(texts_told(&r, &early, "qearths_armada"), (true, true));
    assert_eq!(texts_told(&r, &early, "qfirst_encounter"), (false, true));
}

/// 629: whether the view gives quest `id`'s story, and its payoff.
fn texts_told(r: &Rules, g: &GameState, id: &str) -> (bool, bool) {
    let q = r.view(g).story.into_inner().into_iter().find(|s| s.id == id).expect("completed");
    (!q.story.is_empty(), !q.payoff.is_empty())
}

/// A timeline won outright with no fall before it still moves the chain on: Busy
/// Skies' trigger reads any ended timeline, and the won arrival completes First Encounter and Silence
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
    // 609: done as the new timeline opens, before its first day: the page shows it right after the ending.
    let v = r.view(&g);
    assert_eq!((v.day, v.quest.is_none(), v.no_quest), (0, true, Some("story_over")));
    assert!(g.career.completed_quests.contains("qfirst_encounter"), "First Encounter done without a fall");
    assert!(g.career.completed_quests.contains("qsilenced"), "Silence the Resonator done");
}

/// 625 (Matt): timeline 1's wave 1 is an ordinary fight. A fleet that beats every wave in a later
/// timeline beats it, meets wave 2 a year on and falls there however strong it is (299): that wave comes
/// again, stronger (612), each time it is wiped out. The record replays exactly, and its start says so
/// (`endless`); the displayed wave strength is the config's, untouched. The win counts as any other.
#[test]
fn timeline_1s_wave_1_can_be_won_and_wave_2_ends_it() {
    let r = rules();
    let mut g = revealed(&r, 3);
    let waves = |g: &GameState| [1, 2].map(|w| crate::modules::scouts::wave_strength(&r, g, w));
    let before = waves(&g);
    cheat(&r, &mut g, Cheat::Warships { count: STRONG });
    cheat(&r, &mut g, Cheat::ToArrival);
    assert_eq!(waves(&g), before, "no repeat enters the estimate");
    r.advance(&mut g, 1);
    let t = g.saga.timeline.as_ref().unwrap();
    let f = &t.battle.fights[0];
    assert_eq!((t.number, f.outcome.as_str(), f.start.endless, f.came_again), (1, "won", false, 0));
    assert_eq!(t.battle.next, Some(t.day + arrival::gap_days(&r)), "the calendar runs on to wave 2");
    assert!(g.saga.waves_beaten.contains(&1), "First Wave Broken");
    let sw = r.view(&g).swarm.into_inner().unwrap();
    assert!(!sw.battle.makeup.iter().any(|m| m.wave == 2), "wave 2 stays unknown until it comes");
    let mut days = 0;
    while g.saga.history.is_empty() && days < 1000 {
        r.advance(&mut g, 1);
        days += 1;
    }
    let end = g.saga.history.last().expect("timeline 1 ends");
    assert_eq!((end.outcome.as_str(), end.battles.len()), ("fell", 2));
    let w = &end.battles[1];
    assert!(w.start.endless && w.came_again > 0);
    assert_eq!(w.outcome, "lost");
    let res = crate::battle::play(crate::battle::shipped(), &w.start).unwrap();
    assert_eq!((res.outcome, res.fingerprint, res.ticks), (w.outcome.clone(), w.fingerprint.clone(), w.ticks));
    assert_eq!(crate::modules::timeline::waves_won(end), 1, "its records' wave bonus counts it");
    // The same fleet in a later timeline beats wave 2 as well.
    let mut g = later(&r, 3);
    cheat(&r, &mut g, Cheat::Warships { count: STRONG });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1 + arrival::gap_days(&r));
    let f = &g.saga.timeline.as_ref().unwrap().battle.fights[1];
    assert_eq!((f.start.endless, f.outcome.as_str()), (false, "won"));
}

/// 625: wave 1 won in timeline 1 completes First Encounter and skips what is left before it, whether the
/// next quest was open or, The Base Runs Itself done, none was (Busy Skies waits for a timeline's end).
/// Silence the Resonator opens there and stays the quest in timeline 2; what Busy Skies' start reveals shows.
#[test]
fn a_wave_1_won_in_timeline_1_moves_the_chain_to_silence_the_resonator() {
    let r = rules();
    let active = |g: &GameState| events::active_quest(g).map(|e| e.id.as_str());
    for (from, open, skipped) in [
        ("qearths_armada", None, vec!["qearths_armada"]),
        ("qbase_runs_itself", Some("qbase_runs_itself"), vec!["qbase_runs_itself", "qearths_armada"]),
    ] {
        let mut g = revealed(&r, 3);
        complete_chain_before(&mut g, from);
        assert_eq!(active(&g), open);
        let notes = g.career.log.len();
        cheat(&r, &mut g, Cheat::Warships { count: STRONG });
        cheat(&r, &mut g, Cheat::ToArrival);
        r.advance(&mut g, 2);
        assert_eq!(g.saga.timeline.as_ref().unwrap().number, 1);
        assert!(g.career.completed_quests.contains("qfirst_encounter"));
        assert_eq!(active(&g), Some("qsilenced"));
        let told = g.career.log[notes..].iter().filter(|e| e.kind == "quest").map(|e| e.id.as_str());
        assert_eq!(told.collect::<Vec<_>>(), ["qfirst_encounter"], "one popup of its own");
        let v = r.view(&g);
        assert_eq!(v.story.iter().filter(|s| s.skipped).map(|s| s.id).collect::<Vec<_>>(), skipped);
        // 629: neither's turn came before the win, so neither story is told, nor the skipped one's payoff. The Base Runs Itself
        // had opened: skipped or done, it keeps both.
        let stories = |g: &GameState| {
            assert_eq!(texts_told(&r, g, "qfirst_encounter"), (false, true));
            assert_eq!(texts_told(&r, g, "qearths_armada"), (false, false));
            assert_eq!(texts_told(&r, g, "qbase_runs_itself"), (true, true));
        };
        stories(&g);
        for row in ["hands_free_timelines", "row4"] {
            assert!(v.achievements.rows.iter().any(|x| x.id == row && x.visible), "{row} revealed");
        }
        while g.saga.history.is_empty() {
            r.advance(&mut g, 30);
        }
        r.advance(&mut g, 1);
        assert_eq!((g.saga.timeline.as_ref().unwrap().number, active(&g)), (2, Some("qsilenced")));
        stories(&g);
    }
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
    let model = t.swarm.ships.first().cloned().expect("the fleet that won");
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
    let share = summary.earth.strength / summary.earth.mix / fight.start.combat_strength / full;
    let off = share - summary.earth.hull_share;
    assert!(off.max(-off) <= Fx::parse("0.00001").unwrap(), "{share:?} against {:?}", summary.earth.hull_share);
}

/// 299: beating wave 1 in timeline 2 with Letting Go to The Base Runs Itself unfinished
/// skips them: each completes with its rewards and no note (the page's Ahead of Schedule popup
/// lists them, 564), First Encounter completes as usual and Silence the Resonator is the quest.
#[test]
fn a_won_wave_1_skips_an_unfinished_armada_to_silence_the_resonator() {
    let r = rules();
    let mut g = revealed(&r, 3);
    complete_chain_before(&mut g, "qletting_go");
    // Timeline 1's fall (Busy Skies' trigger), with Letting Go still open.
    cheat(&r, &mut g, Cheat::Warships { count: 4 });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    assert_eq!(events::falls(&g), 1);
    assert_eq!(events::active_quest(&g).map(|e| e.id.as_str()), Some("qletting_go"), "a fall skips nothing");
    let notes = g.career.log.len();
    cheat(&r, &mut g, Cheat::Warships { count: STRONG });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 2);
    let passed = ["qletting_go", "qfeed_the_yards", "qbase_runs_itself", "qearths_armada"];
    for q in passed {
        assert!(g.career.completed_quests.contains(q) && g.career.skipped_quests.contains(q), "{q} completed");
    }
    assert!(g.career.completed_quests.contains("qfirst_encounter"));
    assert!(!g.career.skipped_quests.contains("qfirst_encounter"), "the skipper completes in play");
    assert!(g.career.flags.contains(crate::modules::scouts::LAUNCH_BONUS_FLAG), "Feed the Shipyards' reward given");
    let quest_notes: Vec<&str> =
        g.career.log[notes..].iter().filter(|e| e.kind == "quest").map(|e| e.id.as_str()).collect();
    assert_eq!(quest_notes, ["qfirst_encounter"], "no note (popup) for a skipped quest");
    assert_eq!(events::active_quest(&g).map(|e| e.id.as_str()), Some("qsilenced"));
    let v = r.view(&g);
    let skipped: Vec<&str> = v.story.into_inner().iter().filter(|s| s.skipped).map(|s| s.id).collect();
    assert_eq!(skipped, passed);
}

/// 528: the ways to lower intel a fight records are those met and not yet used: the Vigilance
/// talent once the Cortex is open, until it is taken.
#[test]
fn a_fight_records_the_ways_to_lower_intel_already_met() {
    let r = rules();
    let mut g = later(&r, 3);
    let met = |g: &GameState| {
        let d = crate::modules::scouts::levers(&r, g).expect("in a timeline").day;
        (d.jammer, d.vigilance)
    };
    g.career.flags.remove(crate::modules::cortex::UNLOCK_FLAG);
    assert_eq!(met(&g), (false, false), "nothing met");
    g.career.flags.insert(crate::modules::cortex::UNLOCK_FLAG.into());
    assert_eq!(met(&g), (false, true));
    super::support::hold(&mut g, "vigilance-intel", None);
    assert_eq!(met(&g), (false, false), "already taken");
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
