//! The timeline chronicle (243): what the Timeline view draws, recorded as play goes.
//! Display only: these check what it records, never that play reads it.

use super::support::retire;
use super::{rules, set};
use crate::modules::timeline;
use crate::state::When;

#[test]
fn act_1_runs_pass_to_timeline_1_and_a_fall_archives_the_chronicle() {
    let r = rules();
    let mut g = r.new_game(7);
    g.career.completed_quests.insert("qpower_boot_sequence".into());
    r.advance(&mut g, 20);
    // A retirement inside Act 1 (288: no longer played, called directly).
    crate::modules::career::retire(&r, &mut g, false);
    r.advance(&mut g, 10);
    // Act 1: no calendar, so its runs are dated in its own days (runs and gaps).
    let act1 = &g.career.act1;
    assert_eq!(act1.runs.len(), 2);
    let first = &act1.runs[0];
    assert_eq!((first.run, first.start, first.days), (1, When { day: 0, act1: true }, 20));
    assert_eq!(first.end, Some(When { day: 20, act1: true }));
    assert_eq!(first.ended.as_deref(), Some("retired"));
    assert_eq!(
        act1.runs[1].start,
        When { day: 20 + r.p.career.gap_days, act1: true },
        "the gap's days count in Act 1's band"
    );
    assert!(act1.samples.is_empty(), "no chart before the calendar");

    // The reveal: timeline 1 takes them; the open run carries on into the calendar.
    g.career.flags.insert(timeline::REVEAL_FLAG.into());
    r.advance(&mut g, 1);
    assert!(crate::state::is_default(&g.career.act1));
    let c = &g.saga.timeline.as_ref().unwrap().chronicle;
    // The reveal's day is run 2's 11th: the calendar starts at that day's end.
    let act1_days = 20 + r.p.career.gap_days + 11;
    assert_eq!(c.act1_days, act1_days);
    assert_eq!(c.runs.len(), 2);
    assert!(c.runs[1].end.is_none() && c.runs[1].start.act1, "run 2 began in Act 1 and plays on");
    assert!(!c.samples.is_empty(), "the calendar's first sample");

    // A retirement in the calendar: the run closes on its day, the gap's years sample
    // without scores, the next run opens after the gap. A day on first, off 2120's first
    // day (288: the reveal's), so each of the gap's year starts falls inside it.
    r.advance(&mut g, 1);
    let day = g.saga.timeline.as_ref().unwrap().day;
    set(&mut g, "boredom", "0");
    retire(&r, &mut g);
    let c = &g.saga.timeline.as_ref().unwrap().chronicle;
    assert_eq!(c.runs[1].end, Some(When { day, act1: false }));
    let next = c.runs.last().unwrap();
    assert_eq!((next.run, next.start.day, next.end), (3, day + r.p.career.gap_days, None));
    let dpy = r.p.economy.days_per_year as u64;
    let in_gap: Vec<_> = c.samples.iter().filter(|s| s.day > day && s.day < day + r.p.career.gap_days).collect();
    assert_eq!(in_gap.len() as u64, r.p.career.gap_days / dpy, "one a year through the gap");
    assert!(in_gap.iter().all(|s| s.ideology.is_empty() && s.day % dpy == 0));
    assert!(c.samples.windows(2).all(|w| w[0].day < w[1].day), "one a day at most, in order");

    // 493: a run begun inside a day (boredom) starts on the date its day 0 reads.
    set(&mut g, "boredom", "1000");
    let run = g.career.run_number;
    r.advance(&mut g, 1);
    assert_eq!((g.career.run_number, g.run.day), (run + 1, 0), "retired by boredom");
    let t = g.saga.timeline.as_ref().unwrap();
    assert_eq!(t.chronicle.runs.last().unwrap().start, When { day: t.day, act1: false });
    let first = t.chronicle.samples.last().unwrap();
    assert_eq!((first.day, first.ideology.is_empty()), (t.day, false), "its first sample on that day too");

    // The fall: the open run ends with the outcome, and the history keeps the chronicle.
    super::reach_arrival(&r, &mut g);
    assert_eq!(g.saga.ended, 1);
    let end = &g.saga.history[0];
    assert_eq!(end.chronicle.runs.last().unwrap().ended.as_deref(), Some("fell"));
    assert_eq!(end.chronicle.act1_days, act1_days);
    let c = &g.saga.timeline.as_ref().unwrap().chronicle;
    assert_eq!(c.runs.len(), 1, "timeline 2 opens with its run 1");
    let day = timeline::first_day(&r);
    assert_eq!((c.runs[0].run, c.runs[0].start, c.act1_days), (1, When { day, act1: false }, 0));
}

#[test]
fn milestones_pin_with_their_day_and_the_view_names_them() {
    let r = rules();
    let mut g = r.new_game(7);
    g.career.flags.insert(timeline::REVEAL_FLAG.into());
    g.career.completed_quests.insert("qpower_boot_sequence".into());
    r.advance(&mut g, 2);
    let day = g.saga.timeline.as_ref().unwrap().day;
    g.note("research", "basic_blueprints");
    g.note("scouts", "wave_2_3");
    g.note("scouts", "destroyed_4");
    g.note("achievement", "first_profit");
    let pins = &g.saga.timeline.as_ref().unwrap().chronicle.pins;
    let kinds: Vec<_> = pins.iter().map(|p| (p.kind.as_str(), p.at.day)).collect();
    assert_eq!(kinds, [("research", day), ("scouts", day)], "a scout's wave pins; its end and achievements don't");
    let v = r.view(&g);
    assert_eq!(v.saga.pins["scouts:wave_2_3"].name, "Scout flight 2");
    assert_eq!(v.saga.pins["scouts:wave_2_3"].opened, "3 scouts");
    assert_eq!(v.saga.pins["research:basic_blueprints"].name, "Basic Blueprints", "named from content");
}

#[test]
fn back_online_is_a_gap_on_and_stops_on_the_arrival_eve() {
    let r = rules();
    let mut g = r.new_game(7);
    g.career.flags.insert(timeline::REVEAL_FLAG.into());
    r.advance(&mut g, 2);
    g.run.enabled_panels.insert("retirement".into());
    let years = r.p.career.gap_days as i64 / r.p.economy.days_per_year;
    assert_eq!(r.view(&g).saga.back_online_year, Some(r.p.timeline.act2_year + years));
    let t = g.saga.timeline.as_mut().unwrap();
    t.day = t.arrival - 10;
    assert_eq!(r.view(&g).saga.back_online_year, Some(r.p.timeline.arrival_year - 1));
}
