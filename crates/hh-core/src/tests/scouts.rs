//! The swarm's scouts, intel and Earth's warships (docs/rules/scouts.md). The calendar
//! is played by its own step (`timeline::tick`, the day's last), the rest of the day
//! aside: the scouts read nothing of the run but Earth Tech's tracks.

use super::rules;
use crate::action::Action;
use crate::battle;
use crate::modules::{scouts, timeline};
use crate::state::ScoutGone;
use crate::{Fx, GameState, Rules};

fn revealed(r: &Rules, seed: u64) -> GameState {
    let mut g = r.new_game(seed);
    g.career.flags.insert(timeline::REVEAL_FLAG.into());
    g.career.completed_quests.insert("qpower_boot_sequence".into());
    r.advance(&mut g, 1);
    g
}

/// Plays the calendar's step until calendar day `day` (or a fall).
fn calendar_to(r: &Rules, g: &mut GameState, day: u64) {
    let ended = g.saga.ended;
    while g.saga.ended == ended && g.saga.timeline.as_ref().unwrap().day < day {
        timeline::tick(r, g);
    }
}

fn years(r: &Rules, s: &ScoutGone) -> f64 {
    (s.left - s.arrived) as f64 / r.p.economy.days_per_year as f64
}

/// A timeline-1 calendar to its end (a fall in a wave, or a win): its scouts' record.
fn timeline_one(r: &Rules, seed: u64) -> (GameState, Vec<ScoutGone>) {
    let mut g = revealed(r, seed);
    let arrival = g.saga.timeline.as_ref().unwrap().arrival;
    let ended = g.saga.ended;
    calendar_to(r, &mut g, arrival);
    // The arrival begins the waves; the timeline ends when one is lost or the last is won.
    while g.saga.ended == ended {
        timeline::tick(r, &mut g);
    }
    let scouts = g.saga.history[0].scouts.clone();
    (g, scouts)
}

/// The calibration read (225): every scout of timeline 1 on seeds 1 to 40 (`SEEDS=1,2`
/// for others). A read, on request only: it plays nothing unless `HH_SCOUTS_READ` is set,
/// so the full lane's `--include-ignored` passes over it.
/// `HH_SCOUTS_READ=1 cargo test -p hh-core --release scouts::read -- --ignored --nocapture`
#[test]
#[ignore = "a read, on request: HH_SCOUTS_READ=1 (its doc)"]
fn read() {
    if std::env::var_os("HH_SCOUTS_READ").is_none() {
        return;
    }
    let r = rules();
    let seeds: Vec<u64> = std::env::var("SEEDS")
        .map(|s| s.split(',').map(|x| x.trim().parse().unwrap()).collect())
        .unwrap_or_else(|_| (1..=40).collect());
    // Per wave: (scouts, destroyed, escaped, years each destroyed one lasted).
    let mut waves: std::collections::BTreeMap<u32, (u32, u32, u32, Vec<f64>)> = Default::default();
    for &seed in &seeds {
        let (g, scouts) = timeline_one(&r, seed);
        let end = &g.saga.history[0];
        let line: Vec<String> = scouts
            .iter()
            .map(|s| format!("w{}#{} {} {:.1}y{}", s.wave, s.number, &s.kind[..2], years(&r, s), &s.outcome[..1]))
            .collect();
        println!("seed {seed}: rank {} fleet {} | {}", end.intel_rank, end.fleet.len(), line.join(" "));
        for s in &scouts {
            let w = waves.entry(s.wave).or_default();
            w.0 += 1;
            match s.outcome.as_str() {
                "destroyed" => {
                    w.1 += 1;
                    w.3.push(years(&r, s));
                }
                "escaped" => w.2 += 1,
                _ => {}
            }
        }
    }
    for (wave, (n, d, e, mut ys)) in waves {
        ys.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let median = ys.get(ys.len() / 2).copied().unwrap_or(f64::NAN);
        println!("wave {wave}: {n} scouts, {d} destroyed (median {median:.1} years), {e} escaped");
    }
}

#[test]
fn the_first_scout_comes_in_2160_and_starts_production() {
    let r = rules();
    let mut g = revealed(&r, 3);
    let first = timeline::day_of_year(&r, r.p.scouts.first_year);
    calendar_to(&r, &mut g, first - 1);
    assert!(!g.career.flags.contains(scouts::SEEN_FLAG) && r.view(&g).swarm.is_none(), "no scout, no battle screen before 2160");
    assert_eq!(g.saga.timeline.as_ref().unwrap().swarm.concern_since, None, "no production before the first scout");
    calendar_to(&r, &mut g, first);
    let sw = &g.saga.timeline.as_ref().unwrap().swarm;
    assert_eq!((sw.waves, sw.concern_since), (1, Some(first)), "the first wave on 2160's first day; production starts");
    assert_eq!(sw.scouts.len(), 1, "timeline 1's first wave is a single scout");
    let v = r.view(&g).swarm.expect("the battle screen opens at the first scout");
    assert_eq!((v.waves, v.rank), (1, 0));
    // Three years on, ship points (ramping with Earth concern) have built warships.
    calendar_to(&r, &mut g, first + 3 * r.p.economy.days_per_year as u64);
    assert!(!g.saga.timeline.as_ref().unwrap().swarm.ships.is_empty(), "warships are built");
}

/// Done-when (225): the first scout escapes after 7 years with intel risen; a later one is
/// destroyed in about 5 years.
#[test]
fn the_first_scouts_escape_and_a_later_one_falls() {
    let r = rules();
    let (g, scouts) = timeline_one(&r, 3);
    let first = &scouts[0];
    assert_eq!((first.wave, first.outcome.as_str()), (1, "escaped"), "{scouts:?}");
    assert!((years(&r, first) - r.p.scouts.escape_years as f64).abs() < 0.01, "teleports away after 7 years");
    let later = scouts.iter().find(|s| s.wave > 1 && s.outcome == "destroyed").expect("a later scout falls");
    assert!((3.0..=7.0).contains(&years(&r, later)), "about 5 years: {later:?}");
    assert!(g.saga.history[0].intel_rank > 0, "intel rose");
}

#[test]
fn intel_rises_with_each_scout_and_a_fall_resets_it() {
    let r = rules();
    let mut g = revealed(&r, 3);
    let first = timeline::day_of_year(&r, r.p.scouts.first_year);
    calendar_to(&r, &mut g, first + 10);
    let sw = &g.saga.timeline.as_ref().unwrap().swarm;
    assert_eq!(sw.intel, r.p.scouts.intel_per_scout_day.mul_int(10 * sw.scouts.len() as i64 + sw.scouts.len() as i64));
    let arrival = g.saga.timeline.as_ref().unwrap().arrival;
    calendar_to(&r, &mut g, arrival);
    assert_eq!(g.saga.ended, 1, "the fall");
    let t = g.saga.timeline.as_ref().unwrap();
    assert_eq!((t.number, t.swarm.intel, t.swarm.ships.len(), t.swarm.waves), (2, Fx::ZERO, 0, 0), "a fall wipes intel, scouts and fleet");
    assert_eq!(t.swarm.next_wave, timeline::day_of_year(&r, r.p.scouts.first_year), "the next timeline's first wave is due in 2160");
    assert!(g.career.flags.contains(scouts::SEEN_FLAG) && r.view(&g).swarm.is_some(), "the battle screen stays open");
    let end = &g.saga.history[0];
    assert!(!end.fleet.is_empty() && end.swarm_strength == scouts::strength(&r, end.intel_rank));
}

#[test]
fn a_retirement_gap_runs_the_scouts_day_by_day() {
    let r = rules();
    let mut g = revealed(&r, 3);
    let first = timeline::day_of_year(&r, r.p.scouts.first_year);
    calendar_to(&r, &mut g, first + 30);
    let mut h = g.clone();
    g.run.enabled_panels.insert("retirement".into());
    r.apply(&mut g, &Action::Retire).unwrap();
    // The same days played one by one, with Earth Tech's passive growth (232: a gap grows
    // every track, nothing sent).
    let to = h.saga.timeline.as_ref().unwrap().day + r.p.career.gap_days;
    crate::modules::earth_tech::send(&r, &mut h);
    while h.saga.timeline.as_ref().unwrap().day < to {
        crate::modules::earth_tech::gap_day(&r, &mut h);
        h.saga.timeline.as_mut().unwrap().day += 1;
        scouts::day(&r, &mut h);
    }
    assert_eq!(g.saga.timeline.as_ref().unwrap().swarm, h.saga.timeline.as_ref().unwrap().swarm);
    assert!(g.saga.timeline.as_ref().unwrap().swarm.intel > Fx::ZERO);
}

/// A wave that comes in a retirement's gap is told: its line opens the new run's Recent
/// Activity, dated day 0 (227: it went with the ended run's feed).
#[test]
fn a_wave_in_the_gap_opens_the_new_runs_feed() {
    let r = rules();
    let mut g = revealed(&r, 3);
    let first = timeline::day_of_year(&r, r.p.scouts.first_year);
    calendar_to(&r, &mut g, first - 30);
    assert!(!g.run.activity.iter().any(|a| a.kind == "scouts"));
    g.run.enabled_panels.insert("retirement".into());
    r.apply(&mut g, &Action::Retire).unwrap();
    let wave = g.run.activity.iter().find(|a| a.kind == "scouts").expect("the gap's wave in the new run's feed");
    assert!(wave.id.starts_with("wave_1_"), "{}", wave.id);
    assert_eq!(wave.day, 0);
}

/// Done-when (226): in timeline 1 Earth concern's bar appears at 10% with the first (single)
/// scout and fills over a few years; warship output tracks the fill; it never falls.
#[test]
fn timeline_one_concern_fills_from_the_first_scout() {
    let r = rules();
    let p = &r.p.scouts;
    let mut g = revealed(&r, 3);
    let first = timeline::day_of_year(&r, p.first_year);
    calendar_to(&r, &mut g, first - 1);
    assert_eq!(g.saga.timeline.as_ref().unwrap().swarm.concern, Fx::ZERO, "no bar before the first scout");
    calendar_to(&r, &mut g, first);
    let sw = &g.saga.timeline.as_ref().unwrap().swarm;
    assert_eq!(sw.scouts.len(), 1);
    // The bar starts at 10% that day and gains the day's growth with its one scout.
    let day = p.concern_per_day + p.concern_per_scout_day;
    assert_eq!(sw.concern, p.concern_max * p.concern_start + day);
    let v = r.view(&g).swarm.unwrap();
    assert_eq!(v.output_per_year, v.points_per_year * v.concern_fill, "output is industry times the fill");
    assert!(v.output_per_year < v.points_per_year);
    // Full in (max - start) / a day's growth days: about 2.5 years with one scout.
    let full = ((p.concern_max - p.concern_max * p.concern_start) / day).floor_int() as u64 + 1;
    assert!((800..1000).contains(&full), "about 2.5 years: {full} days");
    calendar_to(&r, &mut g, first + full - 2);
    let sw = &g.saga.timeline.as_ref().unwrap().swarm;
    assert!(sw.concern < p.concern_max && sw.scouts.len() == 1, "{}", sw.concern);
    calendar_to(&r, &mut g, first + full + 1);
    let v = r.view(&g).swarm.unwrap();
    assert_eq!((v.concern, v.output_per_year), (p.concern_max, v.points_per_year), "full: the whole industry");
    // Never falls: full through the rest of the timeline (escapes and losses included).
    let arrival = g.saga.timeline.as_ref().unwrap().arrival;
    calendar_to(&r, &mut g, arrival - 1);
    assert_eq!(g.saga.timeline.as_ref().unwrap().swarm.concern, p.concern_max);
}

/// Done-when (226): in a later timeline the bar runs from 2100 at 10%, Earth builds from the
/// start, and a fall starts it over.
#[test]
fn a_later_timeline_builds_from_its_first_day() {
    let r = rules();
    let p = &r.p.scouts;
    let (mut g, _) = timeline_one(&r, 3);
    let t = g.saga.timeline.as_ref().unwrap();
    assert_eq!((t.number, t.day, t.swarm.concern_since), (2, 0, Some(0)), "the bar runs from 2100");
    assert_eq!(t.swarm.concern, p.concern_max * p.concern_start, "back to 10% after the fall");
    let years = 20;
    calendar_to(&r, &mut g, years * r.p.economy.days_per_year as u64);
    let sw = &g.saga.timeline.as_ref().unwrap().swarm;
    assert!(sw.concern >= p.concern_max * p.concern_start + p.concern_per_day.mul_int(years as i64 * r.p.economy.days_per_year));
    assert!(sw.waves == 0 && !sw.ships.is_empty(), "warships before any scout");
}

#[test]
fn nationalist_rank_adds_concern() {
    let r = rules();
    let p = &r.p.scouts;
    let mut g = revealed(&r, 3);
    calendar_to(&r, &mut g, timeline::day_of_year(&r, p.first_year));
    let per_rank = p.concern_per_rank["nationalist"];
    let base = scouts::concern_per_day(&r, &g, &g.saga.timeline.as_ref().unwrap().swarm);
    g.run.ideology.insert("nationalist".into(), crate::modules::ideology::score_for_rank(&r, 3));
    let ranked = scouts::concern_per_day(&r, &g, &g.saga.timeline.as_ref().unwrap().swarm);
    assert_eq!(ranked, base + per_rank.mul_int(3));
    g.run.ideology.insert("nationalist".into(), -crate::modules::ideology::score_for_rank(&r, 3));
    assert_eq!(scouts::concern_per_day(&r, &g, &g.saga.timeline.as_ref().unwrap().swarm), base, "a negative rank adds none");
}

#[test]
fn scouts_are_weaponless_enemy_rows() {
    let cfg = &battle::shipped().cfg;
    let scouts: Vec<&str> = cfg.enemies.iter().filter(|e| e.scout).map(|e| e.id.as_str()).collect();
    assert_eq!(scouts, ["scout", "surveyor"], "two types");
    assert!(cfg.enemies.iter().filter(|e| e.scout).all(|e| e.abilities.is_empty() && !e.boss));
    let mut bad = cfg.clone();
    bad.enemies.iter_mut().find(|e| e.scout).unwrap().abilities = cfg.enemies[0].abilities.clone();
    let json = serde_json::to_string(&bad).unwrap();
    assert!(battle::BattleConfig::from_json(&json).unwrap_err().contains("a scout has no abilities"));
}

/// The arrival's first wave plays the timeline's own warships against a swarm made
/// stronger by its intel (232), and the record replays to the result the rules got.
#[test]
fn the_arrival_battle_is_the_timelines_fleet_and_intel() {
    let r = rules();
    let (g, _) = timeline_one(&r, 3);
    let end = &g.saga.history[0];
    let first = &end.battles[0];
    assert_eq!((first.wave, first.start.wave), (1, 1));
    assert!(!first.start.ships.is_empty(), "the timeline built warships");
    assert_eq!(first.start.swarm_strength, end.swarm_strength);
    let res = battle::play(battle::shipped(), &first.start).unwrap();
    assert_eq!((res.outcome.as_str(), res.fingerprint.as_str()), (first.outcome.as_str(), first.fingerprint.as_str()));
}
