//! A retirement's end of run and its gap (docs/rules/career.md): the scores fade by the days
//! that pass, the passives a rank holds go with them, and goals met since the last day count.

use super::support::{own, retire};
use super::{revealed, rules, set_rank};
use crate::modules::{career, earth_tech, ideology, scouts, timeline};
use crate::{Fx, GameState, Rules};

fn day(g: &GameState) -> u64 {
    g.saga.timeline.as_ref().unwrap().day
}

/// `score` after `days` days of the gap.
fn faded(r: &Rules, g: &GameState, score: Fx, days: u64) -> Fx {
    let f = ideology::gap_decay_factor(r, g);
    (0..days).fold(score, |s, _| s * f)
}

/// Done-when (521): two years before the arrival a retirement fades ideology by two years, not
/// the gap's eight; the page's next-run ranks and its fade line agree. On the eve no day
/// passes, and nothing fades.
#[test]
fn a_gap_the_arrival_cuts_short_fades_ideology_by_the_days_that_pass() {
    let r = rules();
    let year = r.p.economy.days_per_year as u64;
    let mut g = revealed(&r, 7);
    set_rank(&r, &mut g, "humanist", 8);
    let score = ideology::score(&g, "humanist");
    let arrival = g.saga.timeline.as_ref().unwrap().arrival;
    // Back on the arrival's eve, two years on.
    g.saga.timeline.as_mut().unwrap().day = arrival - 1 - 2 * year;
    let v = r.view(&g).next_run;
    let told = v.ideology.iter().find(|a| a.axis == "humanist").unwrap().score;
    assert!(v.ideology_fades);
    let mut h = g.clone();
    retire(&r, &mut h);
    assert_eq!(day(&h), arrival - 1);
    let now = ideology::score(&h, "humanist");
    assert_eq!(now, faded(&r, &g, score, 2 * year), "two years' fade");
    assert!(now > faded(&r, &g, score, career::gap_len(&r, &g)), "not eight");
    assert_eq!(told, now, "the page shows what comes");
    assert_eq!(h.career.gap_days - g.career.gap_days, 2 * year);

    g.saga.timeline.as_mut().unwrap().day = arrival - 1;
    let v = r.view(&g).next_run;
    assert!(!v.ideology_fades, "no day to fade in");
    retire(&r, &mut g);
    assert_eq!(ideology::score(&g, "humanist"), score);
}

/// Done-when (532, Matt): a score below 0 is 0 from the retirement on; one above 0 fades as
/// before, with and without Friends Everywhere's slower fade. The page's preview shows both.
#[test]
fn a_score_below_0_returns_to_0_at_a_retirement() {
    let r = rules();
    let mut ends = vec![];
    for friends in [false, true] {
        let mut g = revealed(&r, 7);
        if friends {
            g.career.completed_quests.insert("qthree_voices".into());
        }
        g.run.ideology.insert("humanist".into(), Fx::from_int(-500));
        g.run.ideology.insert("nationalist".into(), Fx::from_int(500));
        let kept = faded(&r, &g, Fx::from_int(500), career::gap_len(&r, &g));
        let told = r.view(&g).next_run;
        let told = |axis: &str| told.ideology.iter().find(|a| a.axis == axis).unwrap().score;
        assert_eq!((told("humanist"), told("nationalist")), (Fx::ZERO, kept));
        retire(&r, &mut g);
        assert_eq!(ideology::score(&g, "humanist"), Fx::ZERO, "friends {friends}");
        assert!(g.career.last_run.as_ref().unwrap().ideology_reset, "the run summary says so");
        assert_eq!(ideology::score(&g, "nationalist"), kept, "friends {friends}");
        ends.push(kept);
    }
    assert!(ends[0] > Fx::ZERO && ends[1] > ends[0], "Friends Everywhere keeps more: {ends:?}");
}

/// Done-when (548, Matt): over one full gap with no modifiers a score at rank 5 carries about half
/// of rank 1's; one that fades to under `carry_min` starts the next run at 0, one above it is
/// kept, the preview agrees, and a retirement with no gap follows the same rule.
#[test]
fn a_carried_score_under_the_least_starts_the_next_run_at_0() {
    let r = rules();
    let least = r.p.ideology.carry_min;
    let base = revealed(&r, 7);
    let days = career::gap_len(&r, &base);
    let carried = |g: &GameState, score: Fx| {
        let mut g = g.clone();
        g.run.ideology.insert("humanist".into(), score);
        let told = r.view(&g).next_run.ideology.iter().find(|a| a.axis == "humanist").unwrap().score;
        retire(&r, &mut g);
        assert_eq!(ideology::score(&g, "humanist"), told, "the page shows what comes");
        assert_eq!(g.career.ideology["humanist"], told, "the run's change counts from it");
        told
    };
    let five = carried(&base, ideology::score_for_rank(&r, 5));
    assert!(five >= Fx::from_int(19) && five <= Fx::from_int(20), "{five}");
    // The least whole score that fades to `least` or more, and the one under it.
    let over = (1..1000).map(Fx::from_int).find(|&s| faded(&r, &base, s, days) >= least).unwrap();
    let under = over - Fx::ONE;
    assert!(faded(&r, &base, under, days) > least - Fx::ONE, "just under");
    assert_eq!(carried(&base, under), Fx::ZERO);
    assert_eq!(carried(&base, over), faded(&r, &base, over, days));
    // On the arrival's eve no day passes: the same rule.
    let mut eve = base.clone();
    let t = eve.saga.timeline.as_mut().unwrap();
    t.day = t.arrival - 1;
    assert_eq!(carried(&eve, least - Fx::EPSILON), Fx::ZERO);
    assert_eq!(carried(&eve, least), least);
}

/// Done-when (521): a goal met while paused, then a retirement with no day between, counts, and
/// the next run's first day tells it. The page's preview knows it.
#[test]
fn a_goal_met_while_paused_counts_when_the_player_retires() {
    let r = rules();
    let mut g = revealed(&r, 7);
    let quest = "qexperiments_service";
    let before = crate::content::content().events.iter().take_while(|e| e.id != quest).filter(|e| e.is_chain());
    g.career.completed_quests.extend(before.map(|e| e.id.clone()));
    r.advance(&mut g, 2);
    assert!(!g.career.completed_quests.contains(quest));
    assert!(!g.career.achievements.contains("boomtown"), "own 15 buildings by day 100");
    own(&mut g, "proving_grounds", 1);
    own(&mut g, "solar_panel", 15);
    g.run.enabled_panels.insert("retirement".into());
    assert!(career::next_run_preview(&r, &g).career.completed_quests.contains(quest));
    retire(&r, &mut g);
    assert!(g.career.completed_quests.contains(quest));
    assert!(g.career.achievements.contains("boomtown"));
    for id in [quest, "boomtown"] {
        let line = g.run.activity.iter().find(|a| a.id == id).unwrap_or_else(|| panic!("{id}: {:?}", g.run.activity));
        assert_eq!(line.day, 0, "told on the new run's first day");
    }
    // Told once: the next day adds nothing.
    r.advance(&mut g, 1);
    assert_eq!(g.run.activity.iter().filter(|a| a.id == quest).count(), 1);
}

/// Done-when (521, Matt): a rank-10 passive holds only while the rank does. Retiring at rank 10
/// or a little over, the ×1.2 applies on the gap's first days and stops on the day the faded score
/// falls under rank 10; Focus stays as it was at the retirement.
#[test]
fn a_rank_10_passive_stops_on_the_gap_day_its_rank_fades_away() {
    let r = rules();
    for (axis, key) in [("nationalist", "earth_production_mult"), ("rationalist", "earth_tech_gain_mult")] {
        let mut g = revealed(&r, 7);
        r.advance(&mut g, 1);
        let rank_10 = ideology::score_for_rank(&r, 10);
        // A little over rank 10: it holds for some days, then not.
        g.run.ideology.insert(axis.into(), rank_10 * Fx::parse("1.1").unwrap());
        let score = ideology::score(&g, axis);
        let days = timeline::gap_end(&r, &g).unwrap() - day(&g);
        let held = (1..=days).take_while(|&n| faded(&r, &g, score, n) >= rank_10).count() as u64;
        assert!(held > 1 && held < days, "{axis}: {held} of {days} days");
        let with = crate::modifiers::modifier(&r, &g, key);
        let mut plain = g.clone();
        plain.run.ideology.insert(axis.into(), Fx::ZERO);
        assert_eq!(with, crate::modifiers::modifier(&r, &plain, key) * Fx::parse("1.2").unwrap());

        // The same gap a day at a time, the passive on for exactly `held` days.
        let mut by_hand = g.clone();
        earth_tech::send(&r, &mut by_hand);
        let focus = earth_tech::focus_now(&r, &by_hand);
        let from = by_hand.saga.timeline.as_ref().unwrap().day + 1;
        for n in 1..=days {
            let mut now = faded(&r, &g, score, n);
            assert_eq!(now >= rank_10, n <= held);
            if n > held {
                now = now.min(rank_10 - Fx::EPSILON);
            }
            by_hand.run.ideology.insert(axis.into(), now);
            assert_eq!(ideology::passive_on(&r, &by_hand, axis), n <= held, "{axis}, day {n}");
            earth_tech::gap_day(&r, &mut by_hand, focus);
            by_hand.saga.timeline.as_mut().unwrap().day += 1;
            scouts::day(&r, &mut by_hand, Some(from));
        }
        let mut real = g.clone();
        timeline::on_retire(&r, &mut real);
        let (a, b) = (real.saga.timeline.as_ref().unwrap(), by_hand.saga.timeline.as_ref().unwrap());
        assert_eq!(a.swarm, b.swarm, "{axis}: the yards");
        assert_eq!(a.earth_tech, b.earth_tech, "{axis}: the tracks");
    }
}
