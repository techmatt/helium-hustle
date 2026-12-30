//! The draft later acts (docs/rules/timeline.md): the calendar, a timeline's
//! end, the vault and the ending (Earth Tech: `tests/earth_tech.rs`).

use super::{f, rules, set, th};
use crate::action::Action;
use crate::modules::timeline;
use crate::GameState;

use super::reach_arrival;

/// `super::revealed` on seed 7.
fn revealed(r: &crate::Rules) -> GameState {
    super::revealed(r, 7)
}

#[test]
fn nothing_runs_before_the_reveal() {
    let r = rules();
    let mut g = r.new_game(7);
    r.advance(&mut g, 50);
    assert!(crate::state::is_default(&g.saga), "no calendar before the reveal");
    assert!(!g.to_json().contains("saga"), "the saga stays out of an Act 1 game's JSON");
}

/// Every scene trigger kind counts toward `beats_met` (the page's fast play stops on a
/// change): a scene's year, a fall, a wave of scouts, a scout destroyed (First Kill, once a
/// career) and ATLAS met.
#[test]
fn every_beat_kind_counts() {
    let r = rules();
    let mut g = revealed(&r);
    let base = timeline::beats_met(&r, &g);
    g.saga.timeline.as_mut().unwrap().swarm.waves = 1;
    let waved = timeline::beats_met(&r, &g);
    assert!(waved > base, "a wave of scouts is a beat");
    g.saga.timeline.as_mut().unwrap().swarm.destroyed = 1;
    let killed = timeline::beats_met(&r, &g);
    assert!(killed > waved, "a scout destroyed is a beat");
    g.career.flags.insert(crate::modules::atlas::MET_FLAG.to_string());
    let met = timeline::beats_met(&r, &g);
    assert!(met > killed, "ATLAS met is a beat");
    // Timeline 1's 2199 (the Drones modal).
    g.saga.timeline.as_mut().unwrap().day = ((2199 - r.p.timeline.start_year) * r.p.economy.days_per_year) as u64;
    assert!(timeline::beats_met(&r, &g) > met, "a scene's year is a beat");
    // A later timeline: its fall is a beat; a kill is one only until a timeline with a kill
    // has ended (the First Kill plays once a career).
    let mut g = crate::tests::revealed(&r, 3);
    super::support::cheat(&r, &mut g, crate::action::Cheat::Warships { count: 4 });
    super::support::cheat(&r, &mut g, crate::action::Cheat::ToArrival);
    r.advance(&mut g, 1);
    assert_eq!(g.saga.timeline.as_ref().map(|t| t.number), Some(2), "timeline 1 fell");
    let mut unfallen = g.clone();
    std::sync::Arc::make_mut(&mut unfallen.saga.history).clear();
    assert!(timeline::beats_met(&r, &g) > timeline::beats_met(&r, &unfallen), "a fall is a beat");
    let before = timeline::beats_met(&r, &g);
    g.saga.timeline.as_mut().unwrap().swarm.destroyed = 1;
    assert!(timeline::beats_met(&r, &g) > before, "the career's first kill is a beat");
    std::sync::Arc::make_mut(&mut g.saga.history)[0].scouts.push(crate::state::ScoutGone {
        number: 1,
        kind: "scout".into(),
        wave: 1,
        arrived: 0,
        left: 1,
        outcome: "destroyed".into(),
    });
    assert_eq!(timeline::beats_met(&r, &g), before, "a kill after a timeline with one is no beat");
}

#[test]
fn the_calendar_starts_in_act2_year_and_retirements_cost_the_gap() {
    let r = rules();
    let mut g = revealed(&r);
    r.advance(&mut g, 1);
    let t = g.saga.timeline.clone().unwrap();
    let act2 = timeline::day_of_year(&r, r.p.timeline.act2_year);
    // The reveal's tick starts it on 2120's eve and moves it to 2120's first day (288), and
    // the tick here one more.
    assert_eq!((t.number, t.day), (1, act2 + 1), "timeline 1 starts at the reveal, on Act 2's first day");
    assert_eq!(t.arrival, timeline::day_of_year(&r, r.p.timeline.arrival_year), "a fixed date");
    let v = r.view(&g);
    assert_eq!((v.saga.year, v.saga.arrival_year), (Some(r.p.timeline.act2_year), Some(r.p.timeline.arrival_year)));
    let day = g.saga.timeline.as_ref().unwrap().day;
    retire(&r, &mut g, 1);
    assert_eq!(g.saga.timeline.as_ref().unwrap().day, day + r.p.career.gap_days, "one gap, every act");
    assert_eq!(r.p.career.gap_days, 8 * r.p.economy.days_per_year as u64, "a retirement costs 8 years (Matt, 358)");
    assert_eq!(timeline::year(&r, &g), Some(r.p.timeline.act2_year + 8));
}

#[test]
fn nothing_counts_toward_the_swarm_before_the_first_discovery() {
    let r = rules();
    let mut g = r.new_game(7);
    g.career.completed_quests.insert("qpower_boot_sequence".into());
    r.advance(&mut g, 10);
    // A retirement inside Act 1 (288: no longer played, called directly).
    crate::modules::career::retire(&r, &mut g, false);
    r.advance(&mut g, 10);
    assert!(crate::state::is_default(&g.saga), "neither days nor retirements count before 1.7");
    let v = r.view(&g);
    assert!(!v.saga.revealed && v.saga.days_left.is_none() && v.saga.year.is_none(), "no calendar shows");
    // The discovery starts the calendar that day, in Act 2's year, however many retirements came before.
    g.career.flags.insert(timeline::REVEAL_FLAG.into());
    r.advance(&mut g, 1);
    assert!(!crate::modules::projects::completed(&g, "deep_space_telescope"));
    let years = r.p.timeline.arrival_year - r.p.timeline.act2_year;
    // The discovery's day is 2120's first (288): the whole span to the arrival is left.
    assert_eq!(r.view(&g).saga.days_left, Some((years * r.p.economy.days_per_year) as u64));
}

/// Retires `n` times (each moves the calendar one gap).
fn retire(r: &crate::Rules, g: &mut GameState, n: u64) {
    for _ in 0..n {
        super::support::retire(r, g);
    }
}

/// Matt's rulings (086, 216, 598): the discovery is career-long; every later
/// timeline starts in 2120, Telescope rebuilt or not, and has eighty years to
/// the same arrival.
#[test]
fn a_later_timeline_runs_from_2120_to_the_same_arrival() {
    let r = rules();
    let mut g = revealed(&r);
    g.career.completed_quests.insert("qdeep_space_telescope".into());
    g.career.seen_events.insert("qdeep_space_telescope".into());
    finish(&r, &mut g, "deep_space_telescope");
    let arrival = g.saga.timeline.as_ref().unwrap().arrival;
    reach_arrival(&r, &mut g);
    assert_eq!(g.saga.ended, 1);
    assert!(!crate::modules::projects::completed(&g, "deep_space_telescope"), "the timeline's end took the Telescope");
    let t = g.saga.timeline.clone().unwrap();
    let first = timeline::day_of_year(&r, 2120);
    assert_eq!((t.number, t.day, t.arrival), (2, first, arrival), "timeline 2 starts in 2120; the arrival holds");
    let v = r.view(&g);
    assert_eq!(v.saga.year, Some(2120));
    assert_eq!(v.saga.days_left, Some(80 * r.p.economy.days_per_year as u64), "eighty years, shown at once");
    assert!(
        v.projects.iter().any(|p| p.id == "deep_space_telescope" && p.unlocked && !p.completed),
        "a rebuild is offered"
    );
    // Days and retirements count, never the Telescope; the swarm comes on schedule.
    r.advance(&mut g, 3);
    assert_eq!(g.saga.timeline.as_ref().unwrap().day, first + 3);
    let gap = r.p.career.gap_days;
    let retirements = (t.arrival - first - 3 - 10) / gap;
    retire(&r, &mut g, retirements);
    let day = g.saga.timeline.as_ref().unwrap().day;
    assert_eq!(day, first + 3 + retirements * gap, "each retirement moves it one gap");
    // The rest day by day, boredom held off so no forced retirement moves it.
    let retired = g.career.retirements;
    while g.saga.timeline.as_ref().unwrap().day < t.arrival - 1 {
        set(&mut g, "boredom", "0");
        r.advance(&mut g, 1);
    }
    assert_eq!(g.career.retirements, retired);
    assert_eq!((g.saga.ended, g.saga.timeline.as_ref().unwrap().day), (1, t.arrival - 1), "not a day early");
    r.advance(&mut g, 1);
    // Its first wave is fought that day (232): the timeline's fleet may hold or fall.
    let fought = match g.saga.history.get(1) {
        Some(end) => end.battles[0].day,
        None => g.saga.timeline.as_ref().unwrap().battle.fights[0].day,
    };
    assert_eq!(fought, t.arrival, "the swarm arrives on its day");
}

/// Ruling B (Matt, 216): a temporal reset wipes what a retirement does, plus
/// the calendar, ideology, ATLAS's cycle, Earth Tech and persistent projects; the
/// mind keeps achievements, programs and loadouts, and the story.
#[test]
fn the_battle_is_lost_and_the_temporal_reset_wipes_what_the_ruling_lists() {
    let r = rules();
    let mut g = revealed(&r);
    g.career.retirements = 4;
    g.career.best_run_days = 900;
    g.career.achievements.insert("first_profit".into());
    g.career.ideology.insert("humanist".into(), f("40"));
    let tax = crate::state::AtlasEffect { peak: f("0.5"), full: f("0.5"), left: 50, days: 100 };
    g.career.atlas.effects.insert("land_tax".into(), tax);
    g.career.atlas.share = Some(20);
    // Past the Broadcast Tower (row 5), the Garden's "Pick one" (row 2) picked on the way.
    g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert("society".into(), th(&r, "broadcast_tower_tech"));
    r.advance(&mut g, 1);
    let pick =
        Action::EarthTechPick { upgrade: "meditation_garden_tech".into(), part: "meditation_garden_build".into() };
    r.apply(&mut g, &pick).unwrap();
    assert_ne!(
        crate::modifiers::modifier(&r, &g, "promote_effectiveness_mult"),
        f("1"),
        "the Broadcast Tower's add-on"
    );
    g.saga.timeline.as_mut().unwrap().earth_tech_made = f("4000");
    reach_arrival(&r, &mut g);
    assert_eq!(g.saga.ended, 1, "no fleet: wave 1 wipes it out and Earth falls that day");
    assert_eq!(g.saga.repelled, 0);
    let end = &g.saga.history[0];
    assert_eq!(end.outcome, "fell");
    assert_eq!(end.battles.len(), 1, "the wave fought is recorded for the view");
    assert_eq!((end.battles[0].wave, end.battles[0].outcome.as_str()), (1, "lost"));
    let t = g.saga.timeline.as_ref().unwrap();
    assert_eq!((t.number, t.day), (2, timeline::first_day(&r)));
    // 371: the longest run is the career's, kept through the fall (boredom resistance reads it).
    assert_eq!((g.career.run_number, g.career.retirements, g.career.best_run_days), (1, 0, 900));
    assert!(g.career.completed_quests.contains("qpower_boot_sequence"), "quests are kept");
    assert!(g.career.achievements.contains("first_profit"), "achievements are kept");
    assert!(g.career.ideology.is_empty(), "ideology wiped");
    assert_eq!(g.career.atlas, Default::default(), "ATLAS's countdown, effects and share wiped (306)");
    let start = r.p.earth_tech.track_start;
    assert!(t.earth_tech.tracks.values().all(|&v| v == start), "Earth Tech wiped, back to what a timeline starts with");
    assert!(t.earth_tech.reached.is_empty(), "no row held");
    assert!(!crate::modules::earth_tech::held(&g, "broadcast_tower_tech"), "its upgrades go with it");
    assert_eq!(crate::modifiers::modifier(&r, &g, "promote_effectiveness_mult"), f("1"));
}

/// Matt (219): a fall wipes research back to its starting state, the career's
/// memory of it included (no item shows or is discounted as bought before);
/// only the kept (eternal) career-flag items (the three program researches, the two speeds')
/// stay: research lasts a run or forever, never a timeline (Matt, Dec 4).
#[test]
fn a_fall_wipes_research_but_the_eternal_unlocks() {
    let r = rules();
    let mut g = revealed(&r);
    let fresh = r.new_game(7);
    let eternal =
        ["accelerated_scheduling", "conditional_logic", "metaprogramming", "priority_scheduling", "programming"];
    for id in ["basic_blueprints", "regolith_processing"].into_iter().chain(eternal) {
        g.run.research.insert(id.into());
        g.career.researched.insert(id.into());
    }
    let flags = ["programming", "logic_if", "metaprogramming", "fast_speeds", "fastest_speed"];
    for flag in flags {
        g.career.flags.insert(flag.into());
    }
    retire(&r, &mut g, 1);
    assert!(g.career.researched.contains("regolith_processing"), "a retirement keeps the career's memory");
    reach_arrival(&r, &mut g);
    assert_eq!(g.saga.ended, 1);
    assert_eq!(g.run.research, fresh.run.research, "the run's research is a new game's");
    let kept: Vec<&str> = g.career.researched.iter().map(String::as_str).collect();
    assert_eq!(kept, eternal, "only the eternal purchases stay");
    assert!(flags.iter().all(|f| g.career.flags.contains(*f)), "the language and the fast speeds stay");
    assert_eq!(r.view(&g).speed_max, 200);
}

/// A retirement close to the arrival can't carry the calendar past it: the
/// gap stops on the arrival's eve, and the fall comes the next day, in the
/// arrival year (216's review).
#[test]
fn a_retirement_never_carries_the_calendar_past_the_arrival() {
    let r = rules();
    let mut g = revealed(&r);
    let arrival = g.saga.timeline.as_ref().unwrap().arrival;
    g.saga.timeline.as_mut().unwrap().day = arrival - 100;
    retire(&r, &mut g, 1);
    assert_eq!(g.saga.timeline.as_ref().unwrap().day, arrival - 1, "the gap stops on the eve");
    assert_eq!(g.saga.ended, 0);
    r.advance(&mut g, 1);
    assert_eq!(g.saga.ended, 1, "the arrival comes the next day");
    assert_eq!(g.saga.history[0].year, r.p.timeline.arrival_year, "the fall is in the arrival year");
}

/// A forced retirement within a gap of the arrival (234): its gap stops on the eve, the
/// same tick's day brings the arrival and, with no fleet, the fall; the retired run's
/// record survives the fall, so its summary can show first.
/// (363: rechecked 227's note, 100 days and 3 years before the arrival.)
#[test]
fn a_forced_retirement_into_the_fall_keeps_its_run_record() {
    for before in [100, 3 * 365] {
        let r = rules();
        let mut g = revealed(&r);
        let arrival = g.saga.timeline.as_ref().unwrap().arrival;
        g.saga.timeline.as_mut().unwrap().day = arrival - before;
        let run = g.career.run_number;
        let cap = crate::modules::boredom::cap(&r, &g).expect("Act 2: a cap");
        g.run.resources.insert("boredom".into(), cap);
        r.advance(&mut g, 1);
        assert_eq!(g.saga.ended, 1, "the same tick falls ({before} days before)");
        let last = g.career.last_run.as_ref().expect("the run's record survives the fall");
        assert_eq!((last.run, last.forced), (run, true));
    }
}

/// Funding in Act 1, before the reveal, counts toward no timeline record (234).
#[test]
fn act_1_funding_counts_toward_no_record() {
    use crate::modules::ideology;
    let r = rules();
    let mut g = r.new_game(7);
    for _ in 0..50 {
        ideology::fund(&r, &mut g, "rationalist");
    }
    g.career.flags.insert(timeline::REVEAL_FLAG.into());
    g.career.completed_quests.insert("qpower_boot_sequence".into());
    r.advance(&mut g, 1);
    assert!(g.saga.timeline.as_ref().unwrap().invested.is_empty());
}

/// Every arrival is fought in Act 2 (232): with no fleet each is a fall, and the draft
/// repel waits for Act 3.
#[test]
fn every_act_2_arrival_is_fought_even_with_earth_tech_to_repel() {
    let r = rules();
    let mut g = revealed(&r);
    for n in 1..=3 {
        g.saga.timeline.as_mut().unwrap().earth_tech_made = f("100000");
        reach_arrival(&r, &mut g);
        assert_eq!((g.saga.ended, g.saga.repelled), (n, 0));
    }
    assert!(g.saga.history.iter().all(|h| h.outcome == "fell"));
    let seeds: std::collections::BTreeSet<_> = g.saga.history.iter().map(|h| h.battles[0].start.seed).collect();
    assert_eq!(seeds.len(), 3, "a battle seed a timeline");
}

/// Ruling B's records (216): the best timeline's credits give a credit
/// multiplier; each axis's investment record ranks and softens the Fund
/// cross-penalty that axis takes (Matt, message 6840).
#[test]
fn timeline_records_pass_down_a_credit_multiplier_and_softer_cross_penalties() {
    use crate::modules::ideology;
    let r = rules();
    let mut g = revealed(&r);
    assert_eq!(timeline::credit_mult(&r, &g), f("1"));
    // Funding pays into the record; what funding another axis takes doesn't.
    for _ in 0..600 {
        ideology::fund(&r, &mut g, "rationalist");
    }
    timeline::invest(&mut g, "humanist", f("-5"));
    let inv = &g.saga.timeline.as_ref().unwrap().invested;
    assert_eq!(inv.get("rationalist"), Some(&f("600")));
    assert!(!inv.contains_key("humanist") && !inv.contains_key("nationalist"));
    // Credits earned count from the reveal (234): Act 1's lifetime total is not in it.
    g.career.lifetime.credits_earned = f("5000000");
    crate::modules::income::produce(&r, &mut g, "test", "credits", f("1000000"));
    reach_arrival(&r, &mut g);
    let end = g.saga.history[0].clone();
    assert_eq!((end.credits_earned, end.credits_base), (f("1000000"), f("1000000")));
    // (1 + C / 1,000,000) ^ 0.35 (550): 2 ^ 0.35.
    let p = &r.p.timeline;
    let want = timeline::credit_mult(&r, &g);
    assert_eq!(want.round_to(f("0.001")), f("1.275"));
    let t = g.saga.timeline.as_ref().unwrap();
    assert!(t.invested.is_empty() && t.credits_earned == f("0"), "the new timeline's records start at 0");
    let rank = timeline::record_rank_for(&r, f("600"));
    assert!(rank > 0);
    let factor = timeline::cross_factor(&r, &g, "rationalist");
    assert_eq!(factor, f("1") / (f("1") + p.record_cross_per_rank * crate::fx::Fx::from_int(rank)));
    assert_eq!(timeline::cross_factor(&r, &g, "humanist"), f("1"));
    // Funding Humanist now costs Rationalist less than it costs Nationalist.
    ideology::fund(&r, &mut g, "humanist");
    let (rat, nat) = (ideology::score(&g, "rationalist"), ideology::score(&g, "nationalist"));
    assert!(rat > nat && nat < f("0"), "rationalist {rat:?} nationalist {nat:?}");
    // 423: the run's tally by source is saved and out of the fingerprint, and the view's
    // columns say why the two scores differ: Rationalist's record factor.
    let mut plain = g.clone();
    plain.run.ideology_moves.clear();
    assert_ne!(g.run.ideology_moves, plain.run.ideology_moves);
    assert_eq!(g.fingerprint(), plain.fingerprint(), "the tally moves no fingerprint");
    let back = GameState::from_json(&g.to_json()).unwrap();
    assert_eq!(back.run.ideology_moves, g.run.ideology_moves, "a save keeps it");
    let v = r.view(&g);
    let col = |a: &str| v.ideology_funding.iter().find(|x| x.axis == a).unwrap().clone();
    let (hum, rati, nati) = (col("humanist"), col("rationalist"), col("nationalist"));
    assert_eq!((hum.gained, hum.change), (hum.gain, hum.gain));
    for (c, score) in [(&rati, rat), (&nati, nat)] {
        let by_hum = c.losses.iter().find(|l| l.axis == "humanist").unwrap().moved;
        assert_eq!((by_hum, c.gained), (-c.loss, f("0")), "{}", c.axis);
        assert_eq!(c.start + c.change, score);
    }
    assert_eq!(rati.loss, rati.loss_base * factor);
    assert_eq!(rati.loss_factors.iter().map(|x| (x.label.as_str(), x.value)).collect::<Vec<_>>(), [("record", factor)]);
    assert!(nati.loss_factors.is_empty() && nati.loss == nati.loss_base);
    // Only the rank-5 slots name a project (the panel's hover card).
    assert!(v.ideology.iter().all(|a| a.milestones.iter().all(|m| (m.project.is_some()) == (m.rank == 5))));
    // Credits are paid times the multiplier.
    let before = g.amount("credits");
    crate::modules::income::produce(&r, &mut g, "test", "credits", f("100"));
    assert_eq!(g.amount("credits") - before, f("100") * want);
    // The summary: the first end against none, records before (none) and after.
    let v = r.view(&g);
    let s = v.saga.last_end.into_inner().unwrap();
    assert!(s.prior.is_none());
    assert_eq!((s.before.credit_mult, s.after.credit_mult), (f("1"), want));
    // A worse timeline keeps the record.
    reach_arrival(&r, &mut g);
    assert_eq!(timeline::credit_mult(&r, &g), want, "a record is the best timeline's");
    let s = r.view(&g).saga.last_end.into_inner().unwrap();
    assert_eq!(s.prior.unwrap().number, 1);
    assert_eq!(s.before.credit_mult, s.after.credit_mult, "nothing improved");
}

/// The wave bonus (324, Matt, Dec 10): a timeline's `1 + record_wave_bonus × W`, W its arrival
/// waves won, multiplies each record's effect, and each record is the timeline with the best
/// boosted effect, chosen apart: a 2-wave run with fewer credits takes the credits record from a
/// 0-wave run when its boosted term is higher, while the 0-wave run keeps the Insight record.
#[test]
fn a_wave_run_with_fewer_credits_takes_the_credits_record_on_its_boosted_effect() {
    let r = rules();
    let mut g = revealed(&r);
    reach_arrival(&r, &mut g);
    reach_arrival(&r, &mut g);
    let p = &r.p.timeline;
    assert_eq!(p.record_wave_bonus, f("0.1"));
    {
        let h = std::sync::Arc::make_mut(&mut g.saga.history);
        // Timeline 1, the metrics run: more credits and Insight, no wave won.
        h[0].credits_base = f("1000000");
        h[0].insight = f("100");
        h[0].earth_tech_made = f("10000");
        h[0].invested.insert("rationalist".into(), f("600"));
        h[0].battles.iter_mut().for_each(|w| w.outcome = "lost".into());
        // Timeline 2, the wave run: fewer credits, waves 1 and 2 won, wave 3 lost.
        h[1].credits_base = f("900000");
        h[1].insight = f("50");
        h[1].earth_tech_made = f("10000");
        h[1].invested.insert("rationalist".into(), f("600"));
        let fight = |wave: u32, outcome: &str| {
            let mut w = h[1].battles[0].clone();
            (w.wave, w.outcome) = (wave, outcome.to_string());
            w
        };
        h[1].battles = vec![fight(1, "won"), fight(2, "won"), fight(3, "lost")];
    }
    assert_eq!(timeline::waves_won(&g.saga.history[1]), 2);
    let bonus = f("1.2");
    assert_eq!(timeline::wave_bonus(&r, 2), bonus);
    let rec = timeline::records(&r, &g);
    // Credits: 2 ^ 0.35 − 1 = 0.275 raw against (1.9 ^ 0.35 − 1) × 1.2 = 0.302 boosted.
    let term = |c: &str| timeline::credit_term(&r, &timeline::Record { value: f(c), ..Default::default() });
    let boosted_b = term("900000") * bonus;
    assert!(boosted_b > term("1000000") && term("900000") < term("1000000"));
    assert_eq!((rec.credits.timeline, rec.credits.waves, rec.credits.bonus), (2, 2, bonus));
    assert_eq!(rec.credits.value, f("900000"), "the stored value is raw");
    assert_eq!(timeline::credit_mult(&r, &g), f("1") + boosted_b, "the leading 1 unboosted");
    // Insight: 100 against 50 × 1.2 = 60: the metrics run keeps it, so records part ways.
    assert_eq!((rec.insight.timeline, rec.insight.bonus), (1, f("1")));
    assert_eq!(crate::modules::cortex::carry_due(&r, &g), f("100") * r.p.cortex.timeline_carry);
    // Equal Earth Tech and investment: the boost decides, and multiplies the effect.
    assert_eq!(rec.earth_tech.timeline, 2);
    let frac = f("10000") / (f("10000") + p.record_focus_half);
    assert_eq!(timeline::focus_base(&r, &g), p.record_focus_max * frac * bonus);
    let rank = timeline::record_rank_for(&r, f("600"));
    assert!(rank > 0 && rec.invested["rationalist"].timeline == 2);
    let want = f("1") / (f("1") + p.record_cross_per_rank * crate::fx::Fx::from_int(rank) * bonus);
    assert_eq!(timeline::cross_factor(&r, &g, "rationalist"), want);
    // The summary: the wave run's waves and bonus, and the credits record moving to it.
    let s = r.view(&g).saga.last_end.into_inner().unwrap();
    assert_eq!((s.end.number, s.waves, s.wave_bonus), (2, 2, bonus));
    assert_eq!((s.before.credits.timeline, s.after.credits.timeline), (1, 2));
    assert_eq!(s.after.credit_mult, f("1") + boosted_b);
    assert_eq!(s.after.insight.timeline, 1);
}

/// Artificial Cognition (258): its first completion opens Introspect and the Cortex for
/// good (its quest's flag); every completion gives Introspect +25% Insight for its timeline,
/// and a timeline's end takes the completion, so a later timeline rebuilds it.
#[test]
fn artificial_cognition_opens_the_cortex_for_good_and_boosts_insight_while_built() {
    let r = rules();
    let mut g = revealed(&r);
    let yield_mult = |g: &GameState| crate::modifiers::modifier(&r, g, crate::modules::cortex::YIELD_KEY);
    let base = yield_mult(&g);
    assert!(!crate::modules::cortex::unlocked(&g));
    super::complete_chain_before(&mut g, "qartificial_cognition");
    // 271: its project opens with Society's row 1 on the Earth Tech page.
    let society_row_1 = |g: &mut GameState| {
        let th = crate::modules::earth_tech::threshold(&r, 1);
        g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert("society".into(), th);
    };
    society_row_1(&mut g);
    r.advance(&mut g, 1);
    finish(&r, &mut g, "artificial_cognition");
    assert!(g.career.completed_quests.contains("qartificial_cognition"), "its completion completes 2.2");
    assert!(crate::modules::cortex::unlocked(&g));
    assert_eq!(yield_mult(&g), base * f("1.25"));
    reach_arrival(&r, &mut g);
    assert!(crate::modules::cortex::unlocked(&g), "kept through the fall");
    assert_eq!(yield_mult(&g), base, "the boost went with the timeline");
    let p = r.view(&g).projects.into_iter().find(|p| p.id == "artificial_cognition").unwrap();
    assert!(!p.unlocked && !p.completed, "gone with its row");
    society_row_1(&mut g);
    r.advance(&mut g, 1);
    let p = r.view(&g).projects.into_iter().find(|p| p.id == "artificial_cognition").unwrap();
    assert!(p.unlocked && !p.completed, "offered again to rebuild once the row is back");
}

#[test]
fn a_timeline_end_clears_timeline_projects_and_what_they_replace_but_keeps_finished_forever_ones() {
    let r = rules();
    let mut g = revealed(&r);
    let replaced = |g: &GameState| crate::modules::projects::replaced_command(g, "buy_power").is_some();
    assert!(!replaced(&g));
    g.career.projects.completions.insert("microwave_receiver".into(), 1);
    assert!(replaced(&g), "the Microwave Receiver replaces Buy Power");
    // A forever book's progress and completions (the book itself, by an id no row has).
    g.career.forever_projects.completions.insert("some_forever".into(), 3);
    g.career.forever_projects.progress.insert("some_forever".into(), [("credits".to_string(), f("5"))].into());
    reach_arrival(&r, &mut g);
    assert_eq!(g.saga.ended, 1);
    assert!(g.career.projects.completions.is_empty(), "timeline projects reset");
    assert!(!replaced(&g), "Buy Power is back to its own with the timeline");
    assert_eq!(g.career.forever_projects.completions.get("some_forever"), Some(&3));
    assert!(g.career.forever_projects.progress.is_empty(), "part-paid progress goes (558)");
}

/// 558 (Matt): no project is funded across timelines. Lasting research part paid is lost at a
/// timeline's end, kept by a retirement and into a super timeline; completed, it stays for good.
/// Its card warns until then.
#[test]
fn a_forever_project_must_be_finished_in_one_timeline() {
    use crate::modules::{career, projects};
    let r = rules();
    let id = "starting_science";
    let p = crate::content::content().project(id).unwrap();
    let paid = |g: &GameState| projects::progress(g, p).and_then(|m| m.get("credits").copied()).unwrap_or_default();
    let card = |g: &GameState| r.view(g).projects.into_iter().find(|x| x.id == id).unwrap();
    let part_paid = || {
        let mut g = super::with_tech(&r, &["starting_science_tech"]);
        set(&mut g, "credits", "1000");
        let rate = Action::SetProjectRate { project: id.into(), resource: "credits".into(), rate: f("10") };
        r.apply(&mut g, &rate).unwrap();
        r.advance(&mut g, 1);
        assert_eq!(paid(&g), f("10"));
        g
    };

    let mut g = part_paid();
    assert!(card(&g).one_timeline && card(&g).keep == Some("eternal"), "tagged, and warned about");
    assert!(!r.view(&g).projects.iter().any(|x| x.scope == "timeline" && x.one_timeline), "by its scope");
    super::support::retire(&r, &mut g);
    assert_eq!(paid(&g), f("10"), "a retirement keeps it");
    super::fall(&r, &mut g);
    assert_eq!(g.saga.history.last().unwrap().outcome, "fell");
    assert_eq!(paid(&g), f("0"), "a fall takes it");
    assert!(card(&g).progress.is_empty());

    // A super timeline keeps projects' progress.
    let mut g = part_paid();
    g.career.flags.insert("vault".into());
    g.career.completed_quests.insert("qfilling_vault".into());
    set(&mut g, "tachyon", "3000");
    r.apply(&mut g, &Action::Deposit { resource: "tachyon".into() }).unwrap();
    r.apply(&mut g, &Action::BeginSuperTimeline).unwrap();
    assert_eq!(paid(&g), f("10"), "a super timeline keeps it");

    let mut g = part_paid();
    finish(&r, &mut g, id);
    assert!(!card(&g).one_timeline, "finished: no warning");
    super::fall(&r, &mut g);
    assert!(projects::completed(&g, id) && !card(&g).one_timeline);
    g.saga.timeline.as_mut().unwrap().earth_tech.reached.insert("starting_science_tech".into(), 0);
    assert!(!projects::unlocked(&r, &g, p), "not offered again");
    assert!(g.amount("science") >= f("100"), "its science starts the next timeline's first run");
    assert!(career::flag_set(&g, timeline::REVEAL_FLAG));
}

/// Completes a project honestly: paid all but its last step (`nearly_paid`), then a day.
fn finish(r: &crate::Rules, g: &mut GameState, id: &str) {
    super::support::nearly_paid(r, g, id);
    r.advance(g, 1);
    assert!(crate::modules::projects::completed(g, id), "{id} completes");
}

#[test]
fn global_projects_effects_last_as_long_as_their_completion() {
    use crate::modules::career;
    let r = rules();
    let mut g = revealed(&r);
    for q in ["qa_voice", "qdeep_space_telescope"] {
        g.career.completed_quests.insert(q.into());
        g.career.seen_events.insert(q.into());
    }
    // The first global projects are offered from Friends in High Places' start, the Blueprint
    // Archive from the first retirement (Act 1's end, 288) (a day's events).
    g.career.retirements = 1;
    r.advance(&mut g, 1);
    for id in ["blueprint_archive", "deep_space_telescope"] {
        finish(&r, &mut g, id);
    }
    assert!(g.run.research.contains("basic_blueprints") && g.run.research.contains("advanced_blueprints"));
    let science = crate::modifiers::modifier(&r, &g, "science_output_mult");
    assert_eq!(science, f("1.1"));

    // The timeline ends: every timeline project's effect goes with its completion.
    reach_arrival(&r, &mut g);
    assert_eq!(g.saga.ended, 1);
    let v = r.view(&g);
    assert!(!g.run.research.contains("basic_blueprints") && !g.run.research.contains("advanced_blueprints"));
    assert!(g.career.completed_quests.contains("qa_voice"), "quests stay completed");
    assert_eq!(crate::modifiers::modifier(&r, &g, "science_output_mult"), f("1"));
    for id in ["blueprint_archive", "deep_space_telescope"] {
        let p = v.projects.iter().find(|p| p.id == id).unwrap();
        assert!(p.unlocked && !p.completed, "{id} is offered again");
    }
    assert!(career::flag_set(&g, timeline::REVEAL_FLAG), "what the Telescope revealed stays known");
    assert!(g.saga.timeline.is_some() && g.run.enabled_panels.contains("timeline"), "the calendar stays");
    let t = g.saga.timeline.as_ref().unwrap();
    assert_eq!(v.saga.days_left, Some(t.arrival - timeline::first_day(&r)), "the countdown runs without it");

    // Re-funded, each gives its effect back; the Telescope replays no story.
    let quest_notes = |g: &GameState| g.career.log.iter().filter(|e| e.kind == "quest").count();
    let before = (quest_notes(&g), g.career.completed_quests.clone());
    finish(&r, &mut g, "blueprint_archive");
    assert!(g.run.research.contains("basic_blueprints") && g.run.research.contains("advanced_blueprints"));
    finish(&r, &mut g, "deep_space_telescope");
    assert_eq!((quest_notes(&g), g.career.completed_quests.clone()), before, "no quest completes again");
    let told = super::support::rewards_told(&r.view(&g));
    for text in ["You make 10% more Science.", "alert level rises"] {
        assert!(told.iter().any(|x| x.contains(text)), "Stats shows {text}: {told:?}");
    }
    // The Archive's Blueprints come with every later run of the timeline.
    retire(&r, &mut g, 1);
    assert!(g.run.research.contains("basic_blueprints") && g.run.research.contains("advanced_blueprints"));
}

/// 325: the Telescope no longer speeds a Fund Nationalist (its passive is science and Alert).
#[test]
fn a_telescope_leaves_nationalist_funding_alone() {
    let r = rules();
    let mut g = revealed(&r);
    let before = crate::modules::ideology::score(&g, "nationalist");
    crate::modules::ideology::fund(&r, &mut g, "nationalist");
    let plain = crate::modules::ideology::score(&g, "nationalist") - before;
    g.career.projects.completions.insert("deep_space_telescope".into(), 1);
    let before = crate::modules::ideology::score(&g, "nationalist");
    crate::modules::ideology::fund(&r, &mut g, "nationalist");
    assert_eq!(crate::modules::ideology::score(&g, "nationalist") - before, plain);
}

#[test]
fn from_act_3_a_later_swarm_can_be_repelled_once_and_returns_entangled() {
    let r = rules();
    let mut g = revealed(&r);
    g.saga.ended = 1;
    // Act 3 reached: the quest before its opener is done (as after the mothership's fall).
    g.career.completed_quests.insert("qsilenced".into());
    g.saga.timeline.as_mut().unwrap().earth_tech_made = f("3000");
    let t = g.saga.timeline.clone().unwrap();
    reach_arrival(&r, &mut g);
    assert_eq!(g.saga.repelled, 1);
    assert!(g.saga.entangled);
    let t2 = g.saga.timeline.clone().unwrap();
    assert_eq!(t2.number, 1, "the timeline goes on");
    assert_eq!(t2.arrival, t.arrival + 600);
    // The entangled swarm comes sooner in every later timeline.
    reach_arrival(&r, &mut g);
    let t3 = g.saga.timeline.clone().unwrap();
    assert_eq!(t3.number, 2);
    let base = timeline::day_of_year(&r, r.p.timeline.arrival_year);
    assert_eq!(t3.arrival, base * 2 / 3, "the fixed arrival / entangle_mult");
}

#[test]
fn the_vault_buys_a_super_timeline_and_a_finished_sphere_wins() {
    let r = rules();
    let mut g = revealed(&r);
    assert!(r.apply(&mut g, &Action::Deposit { resource: "tachyon".into() }).is_err(), "needs the vault");
    g.career.flags.insert("vault".into());
    set(&mut g, "tachyon", "3000");
    r.apply(&mut g, &Action::Deposit { resource: "tachyon".into() }).unwrap();
    assert!(r.apply(&mut g, &Action::BeginSuperTimeline).is_err(), "4.2 Filling the Vault first");
    g.career.completed_quests.insert("qfilling_vault".into());
    g.career.projects.completions.insert("foundation_grant".into(), 1);
    r.apply(&mut g, &Action::BeginSuperTimeline).unwrap();
    let t = g.saga.timeline.clone().unwrap();
    assert!(t.super_timeline);
    assert_eq!((t.day, t.arrival), (7_300, 36_500), "eighty years, as any timeline");
    assert!(g.career.projects.completions.contains_key("foundation_grant"), "projects survive into it");
    r.advance(&mut g, 1);
    assert_eq!(g.saga.timeline.as_ref().unwrap().day, 7_301, "its countdown runs from its first day");
    // A retirement inside it keeps resources.
    set(&mut g, "neodymium", "40");
    retire(&r, &mut g, 1);
    assert_eq!(g.amount("neodymium"), f("40"));
    // Earth Tech made on a retirement day still reaches Earth.
    set(&mut g, "earth_tech_points", "7");
    let made = g.saga.timeline.as_ref().unwrap().earth_tech_made;
    retire(&r, &mut g, 1);
    let got = g.saga.timeline.as_ref().unwrap().earth_tech_made - made;
    assert_eq!(got, f("7"));
    g.career.projects.completions.insert(timeline::DYSON.into(), 1);
    reach_arrival(&r, &mut g);
    assert!(g.saga.victory);
    assert_eq!(g.saga.history.last().unwrap().outcome, "victory");
    let day = g.saga.timeline.as_ref().unwrap().day;
    r.advance(&mut g, 10);
    assert_eq!(g.saga.timeline.as_ref().unwrap().day, day, "the calendar stops");
}

#[test]
fn scope_icons_show_legacy_until_the_reveal_then_eternal() {
    let r = rules();
    let mut g = r.new_game(7);
    // Big Launch (a lasting reward) started.
    g.career.flags.insert("act2".into());
    g.career.completed_quests.insert("qexperiments_service".into());
    g.career.completed_quests.insert("qa_voice".into());
    g.career.completed_quests.insert("qtrade".into());
    g.career.completed_quests.insert("qfirst_shipment".into());
    let research = |v: &crate::View, id: &str| v.research.iter().find(|x| x.id == id).unwrap().keep;
    let project = |v: &crate::View, id: &str| v.projects.iter().find(|x| x.id == id).unwrap().keep;
    let side = |v: &crate::View, id: &str| v.side_quests.iter().find(|x| x.id == id).unwrap().keep;
    let v = r.view(&g);
    assert_eq!(research(&v, "programming"), Some("legacy"), "before the reveal, Legacy");
    assert_eq!(research(&v, "regolith_processing"), None, "run-only research shows nothing");
    assert_eq!(
        project(&v, "blueprint_archive"),
        None,
        "every project outlasts a retirement: no tag before the reveal (352)"
    );
    assert_eq!(side(&v, "qbig_launch"), Some("legacy"));
    g.career.flags.insert(timeline::REVEAL_FLAG.into());
    let v = r.view(&g);
    assert_eq!(research(&v, "programming"), Some("eternal"), "after the reveal, Eternal");
    assert_eq!(research(&v, "regolith_processing"), None);
    assert_eq!(project(&v, "blueprint_archive"), None, "a timeline's end clears it: no tag");
    assert_eq!(side(&v, "qbig_launch"), Some("eternal"));
}

#[test]
fn a_rank_on_one_axis_shows_its_progress() {
    // The timeline's best rank on an axis counts up, as `holds` reads it.
    let r = rules();
    let mut g = r.new_game(7);
    let c = crate::content::Condition::IdeologyRank { axis: "humanist".into(), rank: 5 };
    g.career.max_ideology_ranks.insert("humanist".into(), 3);
    assert_eq!(crate::modules::events::progress(&r, &g, &c), Some((f("3"), f("5"))));
    assert!(!crate::modules::events::holds(&r, &g, "", &c));
}

/// (371) A run the fall cuts short, one lasting to the arrival, sets the career's longest run
/// as a retirement would (boredom resistance reads it); a run with Sandbox days sets none.
#[test]
fn a_run_lasting_to_the_fall_sets_the_longest_run() {
    let r = rules();
    for sandboxed in [false, true] {
        let mut g = revealed(&r);
        g.career.best_run_days = 900;
        g.run.day = 5000;
        if sandboxed {
            g.run.sandbox_days = 1;
        }
        reach_arrival(&r, &mut g);
        assert_eq!(g.saga.ended, 1, "the fall");
        let best = g.career.best_run_days;
        if sandboxed {
            assert_eq!(best, 900, "a Sandbox run sets no record");
        } else {
            assert!((5000..=5001).contains(&best), "the fallen run's length: {best}");
        }
    }
}
