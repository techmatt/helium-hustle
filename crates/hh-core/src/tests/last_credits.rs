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

/// Matt (Dec 27): ships under construction draw the sent points at their normal rate, before
/// production's; new keels are laid from production alone, never dozens from the lump.
#[test]
fn sent_points_feed_ships_under_construction_and_lay_no_keel() {
    let cfg = &crate::battle::shipped().cfg;
    let picket = || Some("picket".to_string());
    let rate = keel_rate(cfg, "picket");
    let lump = rate.mul_int(50);
    let (mut bank, mut sent, mut next) = (lump, lump, None);
    let mut building: Vec<Keel> = Vec::new();
    yard_day(cfg, &mut bank, &mut sent, &mut building, &mut next, 1, picket);
    assert!(building.is_empty() && bank == lump, "the lump lays nothing");
    // A day's draw from production lays one; it then draws the lump, and production stays.
    bank += rate;
    yard_day(cfg, &mut bank, &mut sent, &mut building, &mut next, 2, picket);
    assert_eq!((building.len(), bank, sent), (1, lump, lump));
    bank += rate.mul_ratio(1, 4);
    yard_day(cfg, &mut bank, &mut sent, &mut building, &mut next, 3, picket);
    assert_eq!((building.len(), sent), (1, lump - rate));
    assert_eq!(bank - sent, rate.mul_ratio(1, 4), "production is freed for the next keel");
    assert_eq!(building[0].done, rate.mul_int(2), "at its normal rate");
}

/// The report's figure (Matt, #19399): how long 12,400 credits' worth lasts.
#[test]
#[ignore = "a read, on request: HH_LAST_CREDITS=1 prints how long 12,400 credits' points last"]
fn how_long_sent_points_last() {
    if std::env::var("HH_LAST_CREDITS").is_err() {
        return;
    }
    let r = rules();
    for (year, fill) in [(40, "0.25"), (40, "0.5"), (50, "0.25"), (50, "0.5"), (60, "0.5"), (60, "1")] {
        for sends in [false, true] {
            let mut g = armada(&r, "12400");
            let dpy = r.p.economy.days_per_year as u64;
            let t = g.saga.timeline.as_mut().unwrap();
            t.day = year * dpy;
            t.swarm.next_wave = u64::MAX;
            t.swarm.concern = r.p.scouts.concern_max * f(fill);
            // The yards as they stand: a few years of ordinary days first.
            for _ in 0..3 * dpy {
                g.saga.timeline.as_mut().unwrap().day += 1;
                scouts::day(&r, &mut g, true);
            }
            let (keels, ships) = (swarm(&g).building.len(), swarm(&g).ships.len());
            let out = scouts::output_per_year(&r, &g);
            if sends {
                scouts::send_last_credits(&r, &mut g).unwrap();
            }
            let (mut days, mut most, mut at_end) = (0, 0, 0);
            for d in 1..=20 * dpy {
                g.saga.timeline.as_mut().unwrap().day += 1;
                scouts::day(&r, &mut g, true);
                let sw = swarm(&g);
                most = most.max(sw.building.len());
                if days == 0 && sw.sent.is_none_or(|s| s.left <= Fx::ZERO) {
                    (days, at_end) = (d, sw.building.len());
                }
            }
            println!(
                "21{year} fill {fill} sends {sends}: output {out:?}/yr, spent in {days} days, keels {keels} -> {at_end} (most in 20 years {most}), ships {ships} -> {}",
                swarm(&g).ships.len()
            );
        }
    }
}
