//! The swarm's scouts, intel and Earth's warships (docs/rules/scouts.md). The calendar
//! is played by its own step (`timeline::tick`, the day's last), the rest of the day
//! aside: the scouts read nothing of the run but Earth Tech's tracks.

use super::support::retire;
use super::{f, revealed, rules, set_rank};
use crate::action::Action;
use crate::battle;
use crate::modules::{scouts, timeline};
use crate::state::ScoutGone;
use crate::{Fx, GameState, Rules};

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
fn the_first_scout_comes_in_2160_and_the_bar_runs_from_the_reveal() {
    let r = rules();
    let mut g = revealed(&r, 3);
    let reveal = g.saga.timeline.as_ref().unwrap().day;
    let first = timeline::day_of_year(&r, r.p.scouts.first_year);
    calendar_to(&r, &mut g, first - 1);
    assert!(
        !g.career.flags.contains(scouts::SEEN_FLAG) && r.view(&g).swarm.is_none(),
        "no scout, no battle screen before 2160"
    );
    // 325: timeline 1's bar (and production) runs from the reveal, as every timeline's from
    // its start; with no Telescope and no rank it stays at 0 until the first scout.
    let sw = &g.saga.timeline.as_ref().unwrap().swarm;
    // (The timeline starts on the reveal's eve, then moves a day: `revealed` is a day on.)
    let since = sw.concern_since.expect("the bar runs from the reveal");
    assert!(since < reveal && reveal - since <= 1 && sw.concern == Fx::ZERO, "from the reveal, empty: {since}");
    calendar_to(&r, &mut g, first);
    let sw = &g.saga.timeline.as_ref().unwrap().swarm;
    assert_eq!((sw.waves, sw.concern_since), (1, Some(since)), "the first wave on 2160's first day");
    assert!(sw.concern > Fx::ZERO, "the first scout raises the alert level");
    assert_eq!(sw.scouts.len(), 1, "timeline 1's first wave is a single scout");
    let v = r.view(&g).swarm.into_inner().expect("the battle screen opens at the first scout");
    assert_eq!((v.waves, v.rank), (1, 0));
    // Ship points (ramping with Earth concern) build warships within a few years (239: a ship
    // costs three times 238's, so the first comes later than 238's three years; 337: three
    // times again, and later again).
    let mut years = 0;
    while g.saga.timeline.as_ref().unwrap().swarm.ships.is_empty() && years < 20 {
        years += 1;
        calendar_to(&r, &mut g, first + years * r.p.economy.days_per_year as u64);
    }
    println!("the first warship within {years} years");
    assert!(years <= 18, "warships are built: none in {years} years");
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
    // 250's build times and ship tech move it (2.96 years on this seed; 337's fewer, stronger
    // ships come later and hit harder: here wave 2's escape and wave 3's falls in 1.16).
    assert!((1.0..=7.0).contains(&years(&r, later)), "about 5 years: {later:?}");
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
    assert_eq!(
        (t.number, t.swarm.intel, t.swarm.ships.len(), t.swarm.waves),
        (2, Fx::ZERO, 0, 0),
        "a fall wipes intel, scouts and fleet"
    );
    assert_eq!(
        t.swarm.next_wave,
        timeline::day_of_year(&r, r.p.scouts.first_year),
        "the next timeline's first wave is due in 2160"
    );
    assert!(g.career.flags.contains(scouts::SEEN_FLAG) && r.view(&g).swarm.is_some(), "the battle screen stays open");
    let end = &g.saga.history[0];
    // 327: the arrival's strength, the waves' `swarm_scale` times intel's.
    assert!(!end.fleet.is_empty() && end.swarm_strength == scouts::arrival_strength(&r, end.intel_rank));
}

#[test]
fn a_retirement_gap_runs_the_scouts_day_by_day() {
    let r = rules();
    let mut g = revealed(&r, 3);
    let first = timeline::day_of_year(&r, r.p.scouts.first_year);
    calendar_to(&r, &mut g, first + 30);
    let mut h = g.clone();
    retire(&r, &mut g);
    // The same days played one by one, with Earth Tech's passive growth (232: a gap grows
    // every track, nothing sent).
    let to = h.saga.timeline.as_ref().unwrap().day + r.p.career.gap_days;
    crate::modules::earth_tech::send(&r, &mut h);
    let focus = crate::modules::earth_tech::focus_now(&r, &h);
    while h.saga.timeline.as_ref().unwrap().day < to {
        crate::modules::earth_tech::gap_day(&r, &mut h, focus);
        h.saga.timeline.as_mut().unwrap().day += 1;
        scouts::day(&r, &mut h, true);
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
    retire(&r, &mut g);
    let wave = g.run.activity.iter().find(|a| a.kind == "scouts").expect("the gap's wave in the new run's feed");
    assert!(wave.id.starts_with("wave_1_"), "{}", wave.id);
    assert_eq!(wave.day, 0);
}

/// Done-when (226; 325): in timeline 1 with no Telescope the bar is empty until the first
/// (single) scout, then fills over a few years; warship output tracks the fill; it never falls.
#[test]
fn timeline_one_concern_fills_from_the_first_scout() {
    let r = rules();
    let p = &r.p.scouts;
    let mut g = revealed(&r, 3);
    let first = timeline::day_of_year(&r, p.first_year);
    calendar_to(&r, &mut g, first - 1);
    assert_eq!(g.saga.timeline.as_ref().unwrap().swarm.concern, Fx::ZERO, "empty before the first scout");
    calendar_to(&r, &mut g, first);
    let sw = &g.saga.timeline.as_ref().unwrap().swarm;
    assert_eq!(sw.scouts.len(), 1);
    // The bar gains the day's growth with its one scout (× the Society track's lever by then,
    // 270), from `concern_start` (0 since 325, and no base rate).
    let day = p.concern_per_scout_day * crate::modifiers::modifier(&r, &g, "earth_concern_growth_mult");
    assert_eq!(sw.concern, p.concern_max * p.concern_start + day);
    let v = r.view(&g).swarm.into_inner().unwrap();
    assert_eq!(v.output_per_year, v.points_per_year * v.concern_fill, "output is production times the fill");
    assert!(v.output_per_year < v.points_per_year);
    // Full in (max - start) / a day's growth days: under 3 years with one scout.
    let full = ((p.concern_max - p.concern_max * p.concern_start) / day).floor_int() as u64 + 1;
    assert!((800..1100).contains(&full), "about 2.7 years: {full} days");
    calendar_to(&r, &mut g, first + full - 2);
    let sw = &g.saga.timeline.as_ref().unwrap().swarm;
    assert!(sw.concern < p.concern_max && sw.scouts.len() == 1, "{}", sw.concern);
    calendar_to(&r, &mut g, first + full + 1);
    let v = r.view(&g).swarm.into_inner().unwrap();
    assert_eq!((v.concern, v.output_per_year), (p.concern_max, v.points_per_year), "full: the whole production");
    // Never falls: full through the rest of the timeline (escapes and losses included).
    let arrival = g.saga.timeline.as_ref().unwrap().arrival;
    calendar_to(&r, &mut g, arrival - 1);
    assert_eq!(g.saga.timeline.as_ref().unwrap().swarm.concern, p.concern_max);
}

/// Done-when (226; 325): in a later timeline the bar runs from 2100 at 0 (a fall starts it
/// over); with the Telescope standing from day 0 Earth builds before any scout.
#[test]
fn a_later_timeline_builds_from_its_first_day() {
    let r = rules();
    let p = &r.p.scouts;
    let (mut g, _) = timeline_one(&r, 3);
    let t = g.saga.timeline.as_ref().unwrap();
    assert_eq!((t.number, t.day, t.swarm.concern_since), (2, 0, Some(0)), "the bar runs from 2100");
    assert_eq!(t.swarm.concern, Fx::ZERO, "back to 0 after the fall");
    crate::modules::projects::mark_completed(&mut g, TELESCOPE);
    // 239: a ship costs three times 238's, so the first comes later than 238's 20 years;
    // 255: Earth production starts low in 2100 and grows by the calendar, so later still (the
    // last year before the first wave).
    let years = 59;
    calendar_to(&r, &mut g, years * r.p.economy.days_per_year as u64);
    let sw = &g.saga.timeline.as_ref().unwrap().swarm;
    assert!(sw.concern >= p.telescope_concern_per_day.mul_int(years as i64 * r.p.economy.days_per_year));
    // A drawn Cutter may still be on the slip: a keel laid is enough to say Earth builds from
    // the start.
    assert!(sw.waves == 0 && !(sw.ships.is_empty() && sw.building.is_empty()), "warships before any scout");
}

const TELESCOPE: &str = "deep_space_telescope";

/// 325: in timeline 1 the Telescope stands from the reveal, so its rate runs from then, by the
/// same rule as any timeline (no special case).
#[test]
fn timeline_one_s_telescope_raises_the_alert_level_from_the_reveal() {
    let r = rules();
    let p = &r.p.scouts;
    let mut g = revealed(&r, 3);
    crate::modules::projects::mark_completed(&mut g, TELESCOPE);
    set_rank(&r, &mut g, "nationalist", 0);
    let t = g.saga.timeline.as_ref().unwrap();
    assert_eq!((t.number, t.swarm.concern), (1, Fx::ZERO));
    let start = t.day;
    let mut want = Fx::ZERO;
    for _ in 0..365 {
        want += p.telescope_concern_per_day * crate::modifiers::modifier(&r, &g, "earth_concern_growth_mult");
        timeline::tick(&r, &mut g);
    }
    let t = g.saga.timeline.as_ref().unwrap();
    assert_eq!((t.day - start, t.swarm.concern), (365, want), "a year of the Telescope's rate");
}

/// Done-when (325): on a later timeline's day 0 the alert level is 0; before the first scout,
/// with no Nationalist rank, it rises only while the Telescope stands, by its rate a day.
#[test]
fn the_telescope_raises_the_alert_level() {
    let r = rules();
    let p = &r.p.scouts;
    let (mut g, _) = timeline_one(&r, 3);
    set_rank(&r, &mut g, "nationalist", 0);
    let concern = |g: &GameState| g.saga.timeline.as_ref().unwrap().swarm.concern;
    let day = |g: &GameState| g.saga.timeline.as_ref().unwrap().day;
    assert_eq!((g.saga.timeline.as_ref().unwrap().number, day(&g), concern(&g)), (2, 0, Fx::ZERO), "0 on day 0");
    assert!(!crate::modules::projects::completed(&g, TELESCOPE), "a fall takes the Telescope");
    calendar_to(&r, &mut g, 100);
    assert_eq!(concern(&g), Fx::ZERO, "no Telescope, no scout, no rank: no rise");
    crate::modules::projects::mark_completed(&mut g, TELESCOPE);
    for _ in 0..50 {
        let before = concern(&g);
        let mult = crate::modifiers::modifier(&r, &g, "earth_concern_growth_mult");
        timeline::tick(&r, &mut g);
        assert_eq!(concern(&g) - before, p.telescope_concern_per_day * mult, "the Telescope's rate a day");
    }
    assert!(concern(&g) > Fx::ZERO);
    // Taken away (as a timeline's end takes it), the rise stops; the level stays (never falls).
    g.career.projects.completions.remove(TELESCOPE);
    let held = concern(&g);
    let to = day(&g) + 30;
    calendar_to(&r, &mut g, to);
    assert_eq!(concern(&g), held, "no Telescope: no rise, no fall");
    // The relation the param is sized by (docs/rules/scouts.md): a Telescope standing from a
    // later timeline's first day fills about 60% of the bar by `first_year` (326, Matt).
    let days = (p.first_year - r.p.timeline.start_year) * r.p.economy.days_per_year;
    let fill = (p.telescope_concern_per_day.mul_int(days) / p.concern_max).to_f64();
    assert!((0.55..0.65).contains(&fill), "about 60% by the first scout: {fill}");
}

/// 330 (Matt, Dec 11; 329's finding): timeline 1's yards build before the first scout, but
/// their launches (Recent Activity, the banners) and Ideologies' alert line wait for it.
#[test]
fn timeline_ones_launches_and_alert_line_wait_for_the_first_scout() {
    let r = rules();
    let mut g = revealed(&r, 3);
    set_rank(&r, &mut g, "nationalist", 5);
    crate::modules::projects::mark_completed(&mut g, TELESCOPE);
    let first = timeline::day_of_year(&r, r.p.scouts.first_year);
    calendar_to(&r, &mut g, first - 1);
    assert!(!g.career.flags.contains(scouts::SEEN_FLAG));
    assert!(!g.saga.timeline.as_ref().unwrap().swarm.ships.is_empty(), "the yards built before the first scout");
    assert!(!g.career.log.iter().any(|e| e.kind == "warships"), "no launch told before the first scout");
    let alert = |g: &GameState| r.view(g).ideology_effects.iter().any(|e| e.kind == "concern");
    assert!(!alert(&g), "no alert line before the first scout");
    g.career.flags.insert(scouts::SEEN_FLAG.into());
    assert!(alert(&g), "the alert line from the first scout");
}

#[test]
fn nationalist_rank_adds_concern() {
    let r = rules();
    let p = &r.p.scouts;
    let mut g = revealed(&r, 3);
    calendar_to(&r, &mut g, timeline::day_of_year(&r, p.first_year));
    let per_rank = p.concern_per_rank["nationalist"];
    let base = scouts::concern_per_day(&r, &g, &g.saga.timeline.as_ref().unwrap().swarm, false);
    set_rank(&r, &mut g, "nationalist", 3);
    let ranked = scouts::concern_per_day(&r, &g, &g.saga.timeline.as_ref().unwrap().swarm, false);
    // × the Society track's lever (270), as every term is.
    assert_eq!(ranked, base + per_rank.mul_int(3) * crate::modifiers::modifier(&r, &g, "earth_concern_growth_mult"));
    set_rank(&r, &mut g, "nationalist", -3);
    assert_eq!(
        scouts::concern_per_day(&r, &g, &g.saga.timeline.as_ref().unwrap().swarm, false),
        base,
        "a negative rank adds none"
    );
}

/// The relation the param is sized by (docs/rules/scouts.md; Matt, Dec 24, 489): rank 5 alone,
/// no Telescope, no scouts and no growth bonus, fills the bar in 15 years of runs.
#[test]
fn nationalist_rank_5_fills_the_bar_in_15_years_of_runs() {
    let r = rules();
    let p = &r.p.scouts;
    let days = 15 * r.p.economy.days_per_year;
    let fill = (p.concern_per_rank["nationalist"].mul_int(5 * days) / p.concern_max).to_f64();
    assert!((0.999..1.001).contains(&fill), "{fill}");
}

/// Done-when (489): a gap with Nationalist rank held at retirement adds only the Telescope's
/// and the scouts' part, as the same gap with no rank does; what rank added in the run stays,
/// and the alert level never drops within a timeline.
#[test]
fn a_gap_adds_no_alert_for_rank() {
    let r = rules();
    let concern = |g: &GameState| g.saga.timeline.as_ref().unwrap().swarm.concern;
    let from_rank = |g: &GameState| {
        g.saga.timeline.as_ref().unwrap().swarm.concern_from.get("rank:nationalist").copied().unwrap_or(Fx::ZERO)
    };
    let mut g = revealed(&r, 3);
    crate::modules::projects::mark_completed(&mut g, TELESCOPE);
    let first = timeline::day_of_year(&r, r.p.scouts.first_year);
    calendar_to(&r, &mut g, first + 30);
    set_rank(&r, &mut g, "nationalist", 5);
    let to = first + 60;
    calendar_to(&r, &mut g, to);
    let (level, ranks) = (concern(&g), from_rank(&g));
    assert!(ranks > Fx::ZERO, "rank adds while the run is played");
    let mut plain = g.clone();
    set_rank(&r, &mut plain, "nationalist", 0);
    retire(&r, &mut g);
    retire(&r, &mut plain);
    assert_eq!(from_rank(&g), ranks, "nothing in the gap, and what it added stays");
    assert_eq!(concern(&g), concern(&plain), "only the Telescope and the scouts");
    assert!(concern(&g) > level, "they go on in the gap");
    let mut last = concern(&g);
    for _ in 0..400 {
        timeline::tick(&r, &mut g);
        assert!(concern(&g) >= last, "it never drops");
        last = concern(&g);
    }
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

/// 236's bar: with the same seed and Earth production, a timeline with Aerospace's and Industry's
/// ships unlocked arrives with fewer Pickets and Cutters, and more types, than one with
/// nothing unlocked. Production draws each ship (seeded), so the same seed replays.
#[test]
fn unlocks_mean_fewer_starter_ships_and_more_types() {
    // No passive growth, so nothing opens but what each sets (Earth production is the
    // calendar's, 255; its growth multiplier has had no content source since 271).
    let config = super::baseline_with(&[("earth_tech", "passive_per_day", serde_json::json!("0"))]);
    let r = Rules::new(&config).unwrap();
    type Counts = std::collections::BTreeMap<String, u32>;
    let at_arrival = |tracks: &[&str], seed: u64| -> Counts {
        let mut g = revealed(&r, seed);
        for t in tracks {
            // Row 5: past each track's first ship row, short of its capstone (255: no draw
            // boost; the unlocked types join the pool).
            let row_5 = crate::modules::earth_tech::threshold(&r, 5);
            g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert(t.to_string(), row_5);
        }
        r.advance(&mut g, 1);
        if tracks.contains(&"industry") {
            // Industry's first row is a "Pick one" (289): its rows past it wait for the pick.
            let pick =
                Action::EarthTechPick { upgrade: "electrochemistry".into(), part: "electrochemistry_credits".into() };
            r.apply(&mut g, &pick).unwrap();
        }
        let arrival = g.saga.timeline.as_ref().unwrap().arrival;
        calendar_to(&r, &mut g, arrival - 1);
        let mut by = Counts::new();
        for w in &g.saga.timeline.as_ref().unwrap().swarm.ships {
            *by.entry(w.kind.clone()).or_insert(0) += 1;
        }
        by
    };
    let starters = |by: &Counts| by.get("picket").copied().unwrap_or(0) + by.get("cutter").copied().unwrap_or(0);
    // More types over the three seeds together (248: one seed's few ships can draw only two
    // of the unlocked four, as many types as the start's two).
    let (mut types_none, mut types_some) = (std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    let (mut starters_none, mut starters_some) = (0, 0);
    // The nine games side by side (286: one after another they took ~3 s).
    let games: Vec<(u64, Counts, Counts, Counts)> = std::thread::scope(|sc| {
        let at_arrival = &at_arrival;
        let runs: Vec<_> = [3u64, 4, 5]
            .into_iter()
            .map(|seed| {
                let play = |tracks: &'static [&'static str]| sc.spawn(move || at_arrival(tracks, seed));
                (seed, play(&[]), play(&["space", "industry"]), play(&["space", "industry"]))
            })
            .collect();
        runs.into_iter()
            .map(|(seed, a, b, c)| (seed, a.join().unwrap(), b.join().unwrap(), c.join().unwrap()))
            .collect()
    });
    for (seed, none, some, again) in games {
        println!("seed {seed}: nothing unlocked {none:?}; Space and Industry {some:?}");
        assert!(
            none.keys().all(|k| k == "picket" || k == "cutter"),
            "nothing unlocked builds the start's two: {none:?}"
        );
        // 337: with 5-7 ships a seed, the three seeds together (seed 3 draws a sixth starter).
        starters_none += starters(&none);
        starters_some += starters(&some);
        // 342: no per-seed "an unlocked type": a seed's 4-7 ships can draw only the start's two
        // (342's costs: one of the three did); the three together must, below.
        assert_eq!(again, some, "the draw replays");
        types_none.extend(none.into_keys());
        types_some.extend(some.into_keys());
    }
    assert!(starters_some < starters_none, "fewer Pickets and Cutters: {starters_some} vs {starters_none}");
    assert!(types_some.len() > types_none.len(), "more types: {types_some:?} vs {types_none:?}");
}

/// The draw (236): cheap ships come more often than dear ones.
#[test]
fn the_draw_favors_cheap_ships() {
    let cfg = &battle::shipped().cfg;
    let all: Vec<String> = cfg.ships.iter().map(|s| s.id.clone()).collect();
    let ships = battle::fleet::drawn_ships(cfg, &all, 4000, 1);
    let count = |id: &str| ships.iter().filter(|s| *s == id).count();
    assert!(count("picket") > 2 * count("dreadnought"), "small more often than big");
    assert!(battle::fleet::draw_weight(cfg, "picket") > battle::fleet::draw_weight(cfg, "dreadnought"));
}

/// Earth production (Matt, 255): `production_base + production_growth × years since 2100` by the
/// calendar, the same in timeline 1 and a later one.
#[test]
fn earth_production_is_a_calendar_curve() {
    // No passive growth: no row is reached but what the test sets.
    let config = super::baseline_with(&[("earth_tech", "passive_per_day", serde_json::json!("0"))]);
    let r = Rules::new(&config).unwrap();
    let p = &r.p.scouts;
    let dpy = r.p.economy.days_per_year;
    let at = |g: &GameState| scouts::points_per_year(&r, g);
    // The curve on the calendar day now, to its rounding (2120's first day, where timeline 1
    // starts since 288, is 0.000024 off at 327's doubled output).
    let on_curve = |g: &GameState| {
        let day = g.saga.timeline.as_ref().unwrap().day as i64;
        let want = p.production_base + p.production_growth * Fx::from_int(day).mul_ratio(1, dpy);
        (at(g) - want).max(want - at(g)) <= f("0.00005")
    };
    // Timeline 1 starts in 2120 already 20 years along; 2150 is the same in both timelines.
    let mut one = revealed(&r, 3);
    assert!(on_curve(&one), "timeline 1 from 2120: {}", at(&one));
    calendar_to(&r, &mut one, timeline::day_of_year(&r, 2150));
    assert!(on_curve(&one));
    let (mut two, _) = timeline_one(&r, 3);
    assert_eq!(at(&two), p.production_base, "a later timeline's first day, 2100");
    calendar_to(&r, &mut two, timeline::day_of_year(&r, 2150));
    assert!(on_curve(&two));
    // To the curve's rounding (timeline 1 starts on 2120's first day since 288).
    assert!((at(&two) - at(&one)).max(at(&one) - at(&two)) <= f("0.00005"), "the same year, the same production");
}

/// Shipments build Earth's industry (Matt, Dec 5; 270): each launch this timeline counts,
/// weighted by how full its pad was (a full pad 1); Earth production runs
/// `× (1 + launch_bonus_max × L / (L + launch_bonus_half))`, shown as its own line in the
/// production's breakdown. Payouts (demand, Promote) don't enter it.
#[test]
fn launches_build_earths_industry() {
    let r = rules();
    let p = &r.p.scouts;
    let mut g = revealed(&r, 3);
    g.career.flags.insert(scouts::SEEN_FLAG.into());
    let k0 = scouts::points_per_year(&r, &g);
    assert_eq!(scouts::launch_factor(&r, &g), Fx::ONE, "no launch yet");
    let line = |g: &GameState| {
        let v = r.view(g).swarm.into_inner().unwrap();
        v.production_mult_parts.iter().find(|x| x.label.starts_with("Shipments")).map(|x| x.amount)
    };
    // 299: before Feed the Yards launches give nothing and the line is hidden.
    g.saga.timeline.as_mut().unwrap().launches = p.launch_bonus_half;
    assert_eq!(scouts::launch_factor(&r, &g), Fx::ONE, "no bonus before Feed the Yards");
    assert_eq!(line(&g), None, "no shipments line before Feed the Yards");
    g.saga.timeline.as_mut().unwrap().launches = Fx::ZERO;
    g.career.flags.insert(scouts::LAUNCH_BONUS_FLAG.into());
    assert_eq!(line(&g), Some(Fx::ONE), "the breakdown's shipments line, ×1 before any launch");
    // A half-full pad's launch counts half.
    let cap = crate::modules::shipments::pad_capacity(&r, &g);
    let good = crate::modules::shipments::goods(&r)[0].clone();
    g.run.pads.push(crate::state::Pad { good: Some(good), paused: false, cargo: cap.mul_ratio(1, 2), cooldown: 0 });
    crate::modules::shipments::launch(&r, &mut g, 0);
    assert_eq!(g.saga.timeline.as_ref().unwrap().launches, f("0.5"));
    // Sandbox counts nothing toward the timeline.
    g.run.sandbox = true;
    g.run.pads[0].cargo = cap;
    g.run.pads[0].cooldown = 0;
    crate::modules::shipments::launch(&r, &mut g, 0);
    assert_eq!(g.saga.timeline.as_ref().unwrap().launches, f("0.5"), "no Sandbox launch counts");
    g.run.sandbox = false;
    // At L = half, half the most: × (1 + max / 2).
    g.saga.timeline.as_mut().unwrap().launches = p.launch_bonus_half;
    let want = Fx::ONE + p.launch_bonus_max.mul_ratio(1, 2);
    assert_eq!(scouts::launch_factor(&r, &g), want);
    assert_eq!(scouts::points_per_year(&r, &g), k0 * want);
    let parts = crate::modifiers::modifier_sources(&r, &g, "earth_production_mult");
    assert!(parts.iter().any(|(s, x)| s.label().starts_with("Shipments") && *x == want), "{parts:?}");
    assert_eq!(line(&g), Some(want));
}
