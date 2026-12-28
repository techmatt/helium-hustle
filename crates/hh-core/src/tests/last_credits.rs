//! Item 526: a retiring run's last credits go to Earth's shipyards as ship points.

use super::support::retire;
use super::{f, revealed, rules};
use crate::battle::fleet::{keel_rate, yard_day};
use crate::modules::{boredom, career, scouts};
use crate::state::{Keel, SentCredits, Swarm};
use crate::{Fx, GameState, Rules};

/// Timeline 1 with Earth's Armada started, so the Ships group is open, holding `credits`.
fn armada(r: &Rules, credits: &str) -> GameState {
    let mut g = super::ships::armada(r);
    // The fundable side quests' credits and the like settle first.
    r.advance(&mut g, 1);
    g.run.enabled_panels.insert("retirement".into());
    g.run.resources.insert("credits".into(), f(credits));
    g
}

fn swarm(g: &GameState) -> &Swarm {
    &g.saga.timeline.as_ref().unwrap().swarm
}

fn worth(r: &Rules, credits: &str) -> SentCredits {
    SentCredits { credits: f(credits), points: f(credits) * r.p.scouts.last_credits_points }
}

/// Done-when: with Armada open, 12,400 credits join the bank once at the rate, for a retirement
/// by hand and a forced one alike; the page tells it beforehand and the summary after, and the
/// next run starts with its usual credits.
#[test]
fn last_credits_join_the_shipyards_bank_once_forced_or_by_hand() {
    let r = rules();
    for forced in [false, true] {
        let mut g = armada(&r, "12400");
        let mut broke = armada(&r, "0");
        if forced {
            let cap = boredom::cap(&r, &g).unwrap();
            for h in [&mut g, &mut broke] {
                h.run.resources.insert("boredom".into(), cap);
                r.advance(h, 1);
            }
        } else {
            let want = worth(&r, "12400");
            assert_eq!(r.view(&g).next_run.sent, Some(want), "the page tells it");
            assert_eq!(r.view(&broke).next_run.sent, None, "nothing to send, no line");
            // The bank gets exactly that, before the gap's days draw on it.
            let (mut h, before) = (g.clone(), swarm(&g).points);
            assert_eq!(scouts::send_last_credits(&r, &mut h), Some(want));
            assert_eq!(swarm(&h).points, before + want.points);
            retire(&r, &mut g);
            retire(&r, &mut broke);
        }
        let last = g.career.last_run.as_ref().unwrap();
        assert_eq!(last.forced, forced);
        let sent = last.sent.expect("credits went");
        if !forced {
            assert_eq!(sent, worth(&r, "12400"));
        }
        assert!(sent.credits >= f("12400"), "a forced run's last day may add some");
        assert_eq!(sent.points, sent.credits * r.p.scouts.last_credits_points);
        assert_eq!(swarm(&g).sent.unwrap().total, sent.points, "once");
        assert_eq!(
            swarm(&broke).sent.map_or(Fx::ZERO, |s| s.total),
            broke.career.last_run.as_ref().unwrap().sent.map_or(Fx::ZERO, |s| s.points)
        );
        assert_eq!(g.amount("credits"), broke.amount("credits"), "the usual starting credits");
        assert_eq!(g.career.lifetime, broke.career.lifetime, "earned and spent stay as they were");
        r.advance(&mut g, 3);
        assert_eq!(swarm(&g).sent.unwrap().total, sent.points, "a day adds no more");
    }
}

/// Done-when: before Armada nothing goes and no line shows; nor from the arrival on, where a
/// forced retirement still ends a run, nor under one credit.
#[test]
fn last_credits_are_lost_before_armada_and_from_the_arrival_on() {
    let r = rules();
    let mut early = revealed(&r, 3);
    r.advance(&mut early, 1);
    early.run.resources.insert("credits".into(), f("12400"));
    early.run.enabled_panels.insert("retirement".into());
    let mut arrived = armada(&r, "12400");
    arrived.saga.timeline.as_mut().unwrap().battle.begun = true;
    for (g, why) in [(early, "before Armada"), (arrived, "arrived"), (armada(&r, "0.9"), "under a credit")] {
        assert_eq!(r.view(&g).next_run.sent, None, "{why}");
        let mut h = g.clone();
        career::retire(&r, &mut h, true);
        assert_eq!(h.career.last_run.as_ref().unwrap().sent, None, "{why}");
        assert_eq!(swarm(&h).sent, None, "{why}");
    }
}

/// A super timeline's retirement keeps some credits for the next run: only the rest goes.
#[test]
fn credits_a_super_timeline_carries_are_not_sent() {
    let r = rules();
    let mut g = armada(&r, "12400");
    g.saga.timeline.as_mut().unwrap().super_timeline = true;
    let kept = f("12400") * r.p.timeline.super_carry["credits"];
    assert!(kept > Fx::ZERO);
    let mut broke = g.clone();
    broke.run.resources.insert("credits".into(), Fx::ZERO);
    retire(&r, &mut broke);
    retire(&r, &mut g);
    assert_eq!(g.career.last_run.as_ref().unwrap().sent.unwrap().credits, f("12400") - kept);
    assert_eq!(g.amount("credits"), broke.amount("credits") + kept);
}

/// Matt (Dec 27; 528): ordinary output is drawn first; the sent points fill what the ships under
/// construction are still short of, each up to its normal rate, and lay or free no keel.
#[test]
fn sent_points_fill_what_ships_under_construction_are_short_of() {
    let cfg = &crate::battle::shipped().cfg;
    let picket = || Some("picket".to_string());
    let rate = keel_rate(cfg, "picket");
    let lump = rate.mul_int(50);
    let (mut bank, mut sent, mut next) = (lump, lump, None);
    let mut building: Vec<Keel> = Vec::new();
    yard_day(cfg, &mut bank, &mut sent, &mut building, &mut next, 1, picket);
    assert!(building.is_empty() && bank == lump, "the lump lays nothing");
    // A day's draw from production lays one; the next day's production goes to it first, the
    // lump fills the rest of its share, and nothing is left to lay another.
    bank += rate;
    yard_day(cfg, &mut bank, &mut sent, &mut building, &mut next, 2, picket);
    assert_eq!((building.len(), bank, sent), (1, lump, lump));
    bank += rate.mul_ratio(1, 4);
    yard_day(cfg, &mut bank, &mut sent, &mut building, &mut next, 3, picket);
    assert_eq!((building.len(), sent), (1, lump - (rate - rate.mul_ratio(1, 4))));
    assert_eq!(bank, sent, "no production was freed");
    assert_eq!(building[0].done, rate.mul_int(2), "at its normal rate");
    // Production past the ship's share lays the next keel, as it always did.
    let before = sent;
    bank += rate.mul_int(2);
    yard_day(cfg, &mut bank, &mut sent, &mut building, &mut next, 4, picket);
    assert_eq!((building.len(), sent, bank), (2, before, before));
}

/// 2150 at half alert, one Picket under construction and nothing banked (526's case).
fn one_picket_in_2150(r: &Rules, credits: &str) -> GameState {
    let mut g = armada(r, credits);
    let t = g.saga.timeline.as_mut().unwrap();
    t.day = 50 * r.p.economy.days_per_year as u64;
    t.swarm.next_wave = u64::MAX;
    t.swarm.concern = r.p.scouts.concern_max.mul_ratio(1, 2);
    t.swarm.points = Fx::ZERO;
    t.swarm.ships.clear();
    t.swarm.building = vec![Keel { kind: "picket".into(), laid: t.day, done: Fx::ZERO }];
    g
}

/// Days until the first ship launches, and each day's count of keels until then.
fn to_launch(r: &Rules, g: &mut GameState) -> (u64, Vec<usize>) {
    let mut keels = Vec::new();
    while swarm(g).ships.is_empty() {
        g.saga.timeline.as_mut().unwrap().day += 1;
        scouts::day(r, g, true);
        keels.push(swarm(g).building.len());
        assert!(keels.len() < 30 * 365, "it launches");
    }
    (keels.len() as u64, keels)
}

/// Done-when (528): 12,400 credits give 3,348 points, no keel is laid because of them, and the
/// ship being built launches years sooner.
#[test]
fn sent_credits_launch_the_oldest_ship_years_sooner() {
    let r = rules();
    let mut g = one_picket_in_2150(&r, "12400");
    let mut broke = g.clone();
    assert_eq!(scouts::send_last_credits(&r, &mut g).unwrap().points, f("3348"));
    let ((sooner, with), (later, without)) = (to_launch(&r, &mut g), to_launch(&r, &mut broke));
    // The launch day itself: the ship is off the ways in both.
    let n = with.len() - 1;
    assert_eq!(with[..n], without[..n], "no extra keel while it builds");
    assert!(sooner + 2 * 365 < later, "{sooner} days against {later}");
    assert_eq!(swarm(&g).sent.unwrap().left, Fx::ZERO, "all of it in that ship");
}

/// The report's figures (Matt, #19399; 528): how long last credits' points last, and what they do
/// for the oldest ship.
#[test]
#[ignore = "a read, on request: HH_LAST_CREDITS=1 prints how long last credits' points last"]
fn how_long_sent_points_last() {
    if std::env::var("HH_LAST_CREDITS").is_err() {
        return;
    }
    let r = rules();
    let day = |g: &mut GameState| {
        g.saga.timeline.as_mut().unwrap().day += 1;
        scouts::day(&r, g, true);
    };
    for (credits, year, fill) in [
        ("12400", 50, "0.5"),
        ("72700", 50, "0.5"),
        ("72700", 50, "1"),
        ("72700", 80, "0.5"),
        ("72700", 80, "1"),
        ("72700", 90, "1"),
    ] {
        let mut g = one_picket_in_2150(&r, credits);
        let t = g.saga.timeline.as_mut().unwrap();
        t.day = year * r.p.economy.days_per_year as u64;
        t.swarm.concern = r.p.scouts.concern_max * f(fill);
        // The yards as they stand after a few ordinary years, but for 2150's one Picket.
        if (year, fill) != (50, "0.5") {
            t.swarm.building.clear();
            for _ in 0..3 * 365 {
                day(&mut g);
            }
            g.saga.timeline.as_mut().unwrap().swarm.ships.clear();
        }
        let mut broke = g.clone();
        let (out, keels) = (scouts::output_per_year(&r, &g), swarm(&g).building.len());
        let points = scouts::send_last_credits(&r, &mut g).unwrap().points;
        let mut used = None;
        let (mut first, mut first_broke) = (None, None);
        for d in 1..=30 * 365 {
            day(&mut g);
            day(&mut broke);
            if used.is_none() && swarm(&g).sent.unwrap().left <= Fx::ZERO {
                used = Some(d);
            }
            first = first.or((!swarm(&g).ships.is_empty()).then_some(d));
            first_broke = first_broke.or((!swarm(&broke).ships.is_empty()).then_some(d));
        }
        println!(
            "21{year} alert {fill} ({out:?}/yr, {keels} keels): {credits} credits = {points:?} points, used up after {used:?} days; first launch day {first:?}, {first_broke:?} with none sent"
        );
    }
}
