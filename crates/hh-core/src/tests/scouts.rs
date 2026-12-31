//! The swarm's scouts, intel and Earth's warships (docs/rules/scouts.md). The calendar
//! is played by its own step (`timeline::tick`, the day's last), the rest of the day
//! aside: the scouts read nothing of the run but Earth Tech's tracks.

use super::support::{near, retire};
use super::{f, revealed, rules, set_rank};
use crate::action::{Action, Cheat};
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

/// A timeline-1 calendar to its end (a fall in a wave, or a win).
fn timeline_one(r: &Rules, seed: u64) -> GameState {
    let mut g = revealed(r, seed);
    let arrival = g.saga.timeline.as_ref().unwrap().arrival;
    let ended = g.saga.ended;
    calendar_to(r, &mut g, arrival);
    // The arrival begins the waves; the timeline ends when one is lost or the last is won.
    while g.saga.ended == ended {
        timeline::tick(r, &mut g);
    }
    g
}

/// The default fleet's read (608): timeline 1's Earth with no help from the player (the Telescope standing, Earth's own
/// research, no launches counted, no Drydock, rank or ship of theirs) on seeds 1 to 40 (`SEEDS=1,2` or `1-200` for
/// others; `HH_SCOUTS_SET` as [`fleets_read`]'s), 2160 to the arrival. A scout still here then lived to it. A read, on
/// request only: it plays nothing unless `HH_SCOUTS_READ` is set, so the full lane's `--ignored` passes over it.
/// `HH_SCOUTS_READ=1 cargo test -p hh-core --release scouts::default_read -- --ignored --nocapture`
#[test]
#[ignore = "a read, on request: HH_SCOUTS_READ=1 (its doc)"]
fn default_read() {
    if std::env::var_os("HH_SCOUTS_READ").is_none() {
        return;
    }
    let r = Rules::new(&super::baseline_with(&set_params())).unwrap();
    let most = r.p.scouts.scouts_max as usize;
    // Per flight: its scouts, those destroyed, their lives in years.
    let mut flights: std::collections::BTreeMap<u32, (u32, u32, Vec<f64>)> = Default::default();
    let (mut came, mut fell, mut here, mut rank, mut at_most, mut piled, mut days) = (0, 0, 0, 0, 0, 0, 0);
    let seeds = seeds();
    for &seed in &seeds {
        let mut g = revealed(&r, seed);
        crate::modules::projects::mark_completed(&mut g, TELESCOPE);
        let arrival = g.saga.timeline.as_ref().unwrap().arrival;
        calendar_to(&r, &mut g, timeline::day_of_year(&r, r.p.scouts.first_year) - 1);
        while g.saga.timeline.as_ref().unwrap().day < arrival - 1 {
            timeline::tick(&r, &mut g);
            days += 1;
            let scouts = &g.saga.timeline.as_ref().unwrap().swarm.scouts;
            at_most += usize::from(scouts.len() == most);
            piled += usize::from(scouts.len() == most && scouts.iter().any(|s| s.wave != scouts[0].wave));
        }
        let sw = &g.saga.timeline.as_ref().unwrap().swarm;
        (came, fell, here) = (came + sw.arrived, fell + sw.destroyed, here + sw.scouts.len());
        rank += scouts::rank(&r, sw.intel);
        for s in scouts::record(sw, arrival) {
            let f = flights.entry(s.wave).or_default();
            f.0 += 1;
            f.1 += u32::from(s.outcome == "destroyed");
            f.2.push(years(&r, &s));
        }
    }
    let n = seeds.len() as f64;
    println!(
        "fire {}: {:.2} came, {:.2} destroyed ({:.1}%), {:.2} here at the arrival, {:.1}% of days at {most} ({:.1}% with more than one flight's), intel rank {:.2}",
        r.p.scouts.fight_seconds_per_day,
        came as f64 / n,
        fell as f64 / n,
        100.0 * fell as f64 / came as f64,
        here as f64 / n,
        100.0 * at_most as f64 / days as f64,
        100.0 * piled as f64 / days as f64,
        rank as f64 / n,
    );
    for (flight, (c, d, mut ys)) in flights {
        ys.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mean = ys.iter().sum::<f64>() / ys.len() as f64;
        println!(
            "  flight {flight}: {:.2} scouts a timeline, {:.1}% destroyed, years here: mean {mean:.1}, median {:.1}, longest {:.1}",
            c as f64 / n,
            100.0 * d as f64 / c as f64,
            ys[ys.len() / 2],
            ys[ys.len() - 1]
        );
    }
}

/// A read's seeds: `SEEDS` (`1,2` or `1-200`), or 1 to 40.
fn seeds() -> Vec<u64> {
    let given = std::env::var("SEEDS").unwrap_or_else(|_| "1-40".into());
    match given.split_once('-') {
        Some((a, b)) => (a.trim().parse().unwrap()..=b.trim().parse().unwrap()).collect(),
        None => given.split(',').map(|x| x.trim().parse().unwrap()).collect(),
    }
}

/// A read's other values for the scouts' params: `HH_SCOUTS_SET=fight_seconds_per_day=0.0032,travel_per_speed=1.1`.
fn set_params() -> Vec<(&'static str, &'static str, serde_json::Value)> {
    let set: &'static str = std::env::var("HH_SCOUTS_SET").unwrap_or_default().leak();
    set.split(',').filter_map(|x| x.split_once('=')).map(|(k, v)| ("scouts", k, serde_json::json!(v))).collect()
}

/// The scouts alone (596): timeline 1's flights on seeds 1 to 40 (`SEEDS` for others) against
/// fixed fleets of light ships, there from the first scout on, with nothing built and no Earth Tech
/// growing: the days each scout destroyed lasted and the share still here at the arrival. A read, on
/// request only, as [`default_read`]:
/// `HH_SCOUTS_READ=1 cargo test -p hh-core --release scouts::fleets_read -- --ignored --nocapture`
#[test]
#[ignore = "a read, on request: HH_SCOUTS_READ=1 (its doc)"]
fn fleets_read() {
    if std::env::var_os("HH_SCOUTS_READ").is_none() {
        return;
    }
    let zero = || serde_json::json!("0");
    let mut edits = vec![
        ("scouts", "production_base", zero()),
        ("scouts", "production_growth", zero()),
        ("earth_tech", "passive_per_day", zero()),
    ];
    edits.extend(set_params());
    let r = Rules::new(&super::baseline_with(&edits)).unwrap();
    let seeds = seeds();
    let kinds = ["tender", "hornet", "cutter"];
    let line = |what: &str, days: &mut Vec<u64>, here: usize| {
        days.sort();
        let n = days.len() + here;
        let median = days.get(days.len() / 2).copied().unwrap_or(0);
        println!("{what}: {n} scouts, median {median} days, {:.1}% still here", 100.0 * here as f64 / n as f64);
    };
    let (mut all, mut all_here) = (Vec::new(), 0);
    for fleet in [1, 2, 3, 4, 6, 8, 12, 16] {
        let (mut days, mut here) = (Vec::new(), 0);
        for &seed in &seeds {
            let mut g = revealed(&r, seed);
            calendar_to(&r, &mut g, timeline::day_of_year(&r, r.p.scouts.first_year) - 1);
            let t = g.saga.timeline.as_mut().unwrap();
            t.swarm.ships = (0..fleet).map(|i| scouts::new_ship(kinds[i % 3].into(), t.day, false)).collect();
            let arrival = t.arrival;
            calendar_to(&r, &mut g, arrival - 1);
            let sw = &g.saga.timeline.as_ref().unwrap().swarm;
            assert_eq!(sw.ships.len(), fleet, "nothing built");
            days.extend(sw.gone.iter().map(|s| s.left - s.arrived));
            here += sw.scouts.len();
        }
        all.extend(&days);
        all_here += here;
        line(&format!("fleet {fleet}"), &mut days, here);
    }
    line("all", &mut all, all_here);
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
    // its start: with no Telescope and no rank it stays at 0 until the first scout.
    let sw = &g.saga.timeline.as_ref().unwrap().swarm;
    assert!(first > reveal && sw.concern == Fx::ZERO, "from the reveal, empty");
    calendar_to(&r, &mut g, first);
    let sw = &g.saga.timeline.as_ref().unwrap().swarm;
    assert_eq!(sw.waves, 1, "the first wave on 2160's first day");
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

/// 608 (Matt): a scout stays until it is destroyed and there are never more than `scouts_max`. With nothing to
/// hunt them, flights fill the sky, each cut to the room left; one with no room says nothing and takes no number.
#[test]
fn scouts_never_leave_and_never_pass_the_most() {
    let none = || serde_json::json!("0");
    let config =
        super::baseline_with(&[("scouts", "production_base", none()), ("scouts", "production_growth", none())]);
    let r = Rules::new(&config).unwrap();
    let most = r.p.scouts.scouts_max;
    for seed in 1..=12 {
        let mut g = revealed(&r, seed);
        let (first, arrival) =
            (timeline::day_of_year(&r, r.p.scouts.first_year), g.saga.timeline.as_ref().unwrap().arrival);
        calendar_to(&r, &mut g, first);
        let (mut due, mut last) = (0, 0);
        while g.saga.timeline.as_ref().unwrap().day < arrival - 1 {
            let next = g.saga.timeline.as_ref().unwrap().swarm.next_wave;
            timeline::tick(&r, &mut g);
            let sw = &g.saga.timeline.as_ref().unwrap().swarm;
            due += u32::from(sw.next_wave != next);
            assert!(sw.scouts.len() >= last && sw.scouts.len() <= most as usize, "seed {seed}");
            last = sw.scouts.len();
        }
        let sw = &g.saga.timeline.as_ref().unwrap().swarm;
        assert!(sw.gone.is_empty() && sw.scouts[0].arrived == first, "the first is here still");
        assert_eq!((sw.arrived, sw.scouts.len() as u32), (most, most), "full, and no more");
        assert!(sw.waves < 1 + due, "seed {seed}: a flight found no room");
        let told: Vec<(u32, u32)> = g
            .run
            .activity
            .iter()
            .filter_map(|a| a.id.strip_prefix("wave_")?.split_once('_'))
            .map(|(w, n)| (w.parse().unwrap(), n.parse().unwrap()))
            .collect();
        assert_eq!(told.iter().map(|x| x.0).collect::<Vec<_>>(), (1..=sw.waves).collect::<Vec<_>>());
        assert!(told.iter().all(|x| x.1 > 0) && told.iter().map(|x| x.1).sum::<u32>() == most, "{told:?}");
    }
}

/// 608 (Matt): before the arrival, intel doesn't make a scout harder to kill.
#[test]
fn intel_leaves_the_calendars_fire_alone() {
    let (r, mut g) = two_on_two();
    calendar_to(&r, &mut g, timeline::day_of_year(&r, r.p.scouts.first_year) + 20);
    let mut wise = g.clone();
    wise.saga.timeline.as_mut().unwrap().swarm.intel = r.p.scouts.intel_per_rank.mul_int(9);
    let hit = r.view(&g).swarm.into_inner().unwrap().scouts[0].damage_per_day;
    assert!(hit > Fx::ZERO && hit == r.view(&wise).swarm.into_inner().unwrap().scouts[0].damage_per_day, "as shown");
    let before = g.saga.timeline.as_ref().unwrap().swarm.scouts[0].hull;
    timeline::tick(&r, &mut g);
    timeline::tick(&r, &mut wise);
    let hull = |g: &GameState| g.saga.timeline.as_ref().unwrap().swarm.scouts[0].hull;
    assert_eq!((hull(&g), hull(&wise)), (before - hit, before - hit));
}

/// 608 (Matt): timeline 1's first scout, come in a retirement's gap, is at full hull when the next run begins, its
/// intel and alert level counted; from then on Earth's ships hunt it, a later gap included.
#[test]
fn the_first_scout_waits_for_the_player() {
    let r = rules();
    let fleet = |g: &mut GameState| {
        let t = g.saga.timeline.as_mut().unwrap();
        t.swarm.ships = (0..3).map(|_| scouts::new_ship("cutter".into(), t.day, false)).collect();
    };
    let swarm = |g: &GameState| g.saga.timeline.as_ref().unwrap().swarm.clone();
    let first = timeline::day_of_year(&r, r.p.scouts.first_year);
    let mut g = revealed(&r, 3);
    calendar_to(&r, &mut g, first - 365);
    fleet(&mut g);
    let mut later = g.clone();
    later.saga.timeline.as_mut().unwrap().number = 2;
    retire(&r, &mut g);
    let sw = swarm(&g);
    let s = sw.scouts.iter().find(|s| s.number == 1).expect("here");
    assert_eq!((s.arrived, s.hull), (first, s.max_hull), "untouched");
    assert!(sw.intel >= r.p.scouts.intel_per_scout_day.mul_int(6 * 365) && sw.concern > Fx::ZERO, "both count");
    assert!(sw.ships.iter().all(|w| w.target != Some(1)), "{:?}", sw.ships);
    timeline::tick(&r, &mut g);
    assert!(swarm(&g).ships.iter().any(|w| w.target == Some(1)), "hunted from the run's first day");
    // Its next gap holds nothing.
    let mut again = g.clone();
    retire(&r, &mut again);
    let left = swarm(&again).scouts.iter().find(|s| s.number == 1).map_or(Fx::ZERO, |s| s.hull);
    assert!(left < swarm(&g).scouts[0].hull, "hunted through a later gap");
    // A later timeline's first scouts don't wait.
    retire(&r, &mut later);
    assert!(
        swarm(&later).gone.iter().any(|s| s.wave == 1)
            || swarm(&later).scouts[0].hull < swarm(&later).scouts[0].max_hull
    );
}

/// Two scouts and two Cutters (596), the yards idle: the calendar on the scouts' first day.
fn two_on_two() -> (Rules, GameState) {
    let none = || serde_json::json!("0");
    let config =
        super::baseline_with(&[("scouts", "production_base", none()), ("scouts", "production_growth", none())]);
    let r = Rules::new(&config).unwrap();
    let mut g = revealed(&r, 3);
    let first = timeline::day_of_year(&r, r.p.scouts.first_year);
    calendar_to(&r, &mut g, first);
    let sw = &mut g.saga.timeline.as_mut().unwrap().swarm;
    let mut two = sw.scouts[0].clone();
    two.number = 2;
    two.at.x = -two.at.x;
    two.from = two.at;
    two.leave += 9;
    // Tougher, so the two fall on different days.
    (two.hull, two.max_hull) = (two.hull.mul_ratio(3, 2), two.max_hull.mul_ratio(3, 2));
    sw.scouts.push(two);
    sw.arrived = 2;
    sw.ships = (0..2).map(|_| scouts::new_ship("cutter".into(), first, false)).collect();
    (r, g)
}

/// Done-when (596): each ship flies one trip of under two weeks to its own scout, whose hull then
/// falls every day, through its darts, until it is destroyed; the ship then sets off once for the
/// scout left.
#[test]
fn a_ship_that_reaches_a_scout_stays_on_it() {
    let (r, mut g) = two_on_two();
    let swarm = |g: &GameState| g.saga.timeline.as_ref().unwrap().swarm.clone();
    let day = |g: &GameState| g.saga.timeline.as_ref().unwrap().day;
    timeline::tick(&r, &mut g);
    let start = swarm(&g);
    let set_off = day(&g);
    let targets: Vec<_> = start.ships.iter().map(|w| w.target).collect();
    assert_eq!(targets, [Some(1), Some(2)], "they split");
    assert!(start.ships.iter().all(|w| w.depart == set_off && w.land <= set_off + 14), "{:?}", start.ships);
    let (mut darts, mut on_the_way) = (0, 0);
    while swarm(&g).scouts.len() == 2 {
        let before = swarm(&g);
        timeline::tick(&r, &mut g);
        let (now, d) = (swarm(&g), day(&g));
        for s in &now.scouts {
            let old = before.scouts.iter().find(|o| o.number == s.number).unwrap();
            let w = now.ships.iter().zip(&start.ships).find(|(w, _)| w.target == Some(s.number)).unwrap();
            assert_eq!(w.0.land, w.1.land, "one trip, whatever the scout does");
            assert_eq!(w.0.at, s.at, "headed where it is");
            assert_eq!(s.hull < old.hull, d >= w.0.land, "day {d}: it falls every day from the trip's end");
            darts += u32::from(d >= w.0.land && d < s.land);
            on_the_way += u32::from(d < w.0.land);
        }
    }
    assert!(darts > 0 && on_the_way > 0, "hit while darting too: {darts}, {on_the_way}");
    let gone = day(&g);
    timeline::tick(&r, &mut g);
    let sw = swarm(&g);
    let left = sw.scouts[0].number;
    assert!(sw.ships.iter().all(|w| w.target == Some(left)));
    assert_eq!(sw.ships.iter().filter(|w| w.depart == gone + 1).count(), 1, "the freed ship alone sets off");
}

/// 596: a ship whose scout goes while it is on its way sets off again that day from where it is,
/// for another scout or for home.
#[test]
fn a_ship_under_way_turns_at_once() {
    let (r, mut g) = two_on_two();
    timeline::tick(&r, &mut g);
    timeline::tick(&r, &mut g);
    let sw = &mut g.saga.timeline.as_mut().unwrap().swarm;
    let w = sw.ships[0].clone();
    assert!(w.depart < w.land && w.target == Some(1));
    sw.scouts.remove(0);
    timeline::tick(&r, &mut g);
    let sw = &mut g.saga.timeline.as_mut().unwrap().swarm;
    let (d, now) = (w.depart + 2, sw.ships[0].clone());
    assert_eq!((now.target, now.depart, now.at), (Some(2), d, sw.scouts[0].at));
    let share = |from: Fx, at: Fx| from + (at - from).mul_ratio(2, (w.land - w.depart) as i64);
    assert_eq!((now.from.x, now.from.y), (share(w.from.x, w.at.x), share(w.from.y, w.at.y)), "from where it was");
    sw.scouts.clear();
    timeline::tick(&r, &mut g);
    let home = g.saga.timeline.as_ref().unwrap().swarm.ships.clone();
    assert!(home.iter().all(|w| w.target.is_none() && w.at == scouts::HOME && w.depart == d + 1 && w.land > d + 1));
    let last = home.iter().map(|w| w.land).max().unwrap();
    calendar_to(&r, &mut g, last + 5);
    assert_eq!(g.saga.timeline.as_ref().unwrap().swarm.ships, home, "home, and there it stays");
}

/// 596: a ship being built is `slowed` while output is short of its draw, and not once it covers it.
#[test]
fn a_keel_output_cant_fund_is_slowed() {
    let r = rules();
    let mut g = revealed(&r, 3);
    calendar_to(&r, &mut g, timeline::day_of_year(&r, r.p.scouts.first_year));
    let cfg = &battle::shipped().cfg;
    let cost = cfg.ship("cutter").unwrap().class.cost;
    let max = r.p.scouts.concern_max;
    let sw = &mut g.saga.timeline.as_mut().unwrap().swarm;
    sw.points = Fx::ZERO;
    sw.sent = None;
    sw.building = vec![crate::state::Keel { kind: "cutter".into(), laid: 0, done: cost.mul_ratio(1, 2) }];
    let mut at = |fill: Fx| {
        g.saga.timeline.as_mut().unwrap().swarm.concern = max * fill;
        let v = r.view(&g).swarm.into_inner().unwrap();
        (v.building[0].slowed, v.building[0].eta_days, v.output_per_year)
    };
    let need = battle::fleet::keel_rate(cfg, "cutter").mul_int(r.p.economy.days_per_year);
    let full = at(Fx::ONE).2;
    let (slowed, eta, _) = at(need / full * f("0.5"));
    assert!(slowed && eta.unwrap() > 900, "half its draw: {eta:?}");
    assert!(!at(need / full * f("1.01")).0, "covered");
    assert_eq!(at(need / full * f("1.01")).1, Some(500), "half its build time left");
    assert_eq!((at(Fx::ZERO).0, at(Fx::ZERO).1), (true, None), "no output at all");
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
    let from = h.saga.timeline.as_ref().unwrap().day + 1;
    let to = from - 1 + r.p.career.gap_days;
    crate::modules::earth_tech::send(&r, &mut h);
    let focus = crate::modules::earth_tech::focus_now(&r, &h);
    while h.saga.timeline.as_ref().unwrap().day < to {
        crate::modules::earth_tech::gap_day(&r, &mut h, focus);
        h.saga.timeline.as_mut().unwrap().day += 1;
        scouts::day(&r, &mut h, Some(from));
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
    // Never falls: full through the rest of the timeline (scouts destroyed included).
    let arrival = g.saga.timeline.as_ref().unwrap().arrival;
    calendar_to(&r, &mut g, arrival - 1);
    assert_eq!(g.saga.timeline.as_ref().unwrap().swarm.concern, p.concern_max);
}

/// Done-when (226; 325): in a later timeline the bar runs from 2120 at 0 (a fall starts it
/// over); with the Telescope standing from day 0 Earth builds before any scout.
#[test]
fn a_later_timeline_builds_from_its_first_day() {
    let r = rules();
    let p = &r.p.scouts;
    let mut g = timeline_one(&r, 3);
    let t = g.saga.timeline.as_ref().unwrap();
    let first = timeline::first_day(&r);
    assert_eq!((t.number, t.day), (2, first), "the bar runs from 2120");
    assert_eq!(t.swarm.concern, Fx::ZERO, "back to 0 after the fall");
    crate::modules::projects::mark_completed(&mut g, TELESCOPE);
    // The last year before the first wave (239, 255: a ship is dear and Earth production starts low).
    let years = 39;
    calendar_to(&r, &mut g, first + years * r.p.economy.days_per_year as u64);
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

/// Done-when (325): on a later timeline's first day the alert level is 0; before the first scout,
/// with no Nationalist rank, it rises only while the Telescope stands, by its rate a day.
#[test]
fn the_telescope_raises_the_alert_level() {
    let r = rules();
    let p = &r.p.scouts;
    let mut g = timeline_one(&r, 3);
    set_rank(&r, &mut g, "nationalist", 0);
    let concern = |g: &GameState| g.saga.timeline.as_ref().unwrap().swarm.concern;
    let day = |g: &GameState| g.saga.timeline.as_ref().unwrap().day;
    let first = timeline::first_day(&r);
    assert_eq!((g.saga.timeline.as_ref().unwrap().number, day(&g), concern(&g)), (2, first, Fx::ZERO), "0 at first");
    assert!(!crate::modules::projects::completed(&g, TELESCOPE), "a fall takes the Telescope");
    calendar_to(&r, &mut g, first + 100);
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
    // timeline's first day fills about 50% of the bar by `first_year` (598, Matt).
    let days = (p.first_year - r.p.timeline.act2_year) * r.p.economy.days_per_year;
    let fill = (p.telescope_concern_per_day.mul_int(days) / p.concern_max).to_f64();
    assert!((0.495..0.505).contains(&fill), "about 50% by the first scout: {fill}");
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
    let bad = include_str!("../../../../configs/battle.json")
        .replace(r#""scout": false, "placeholder": true"#, r#""scout": true, "placeholder": true"#);
    assert!(battle::BattleConfig::from_json(&bad).unwrap_err().contains("a scout has no abilities"));
}

/// The arrival's first wave plays the timeline's own warships against a swarm made
/// stronger by its intel (232), and the record replays to the result the rules got.
#[test]
fn the_arrival_battle_is_the_timelines_fleet_and_intel() {
    let r = rules();
    let g = timeline_one(&r, 3);
    let end = &g.saga.history[0];
    let first = &end.battles[0];
    assert_eq!((first.wave, first.start.wave), (1, 1));
    assert!(!first.start.ships.is_empty(), "the timeline built warships");
    assert_eq!(first.start.swarm_strength, end.swarm_strength);
    let res = battle::play(battle::shipped(), &first.start).unwrap();
    assert_eq!((res.outcome.as_str(), res.fingerprint.as_str()), (first.outcome.as_str(), first.fingerprint.as_str()));
}

/// Timeline 1 at the arrival, nothing played, with `tracks` at row `row`: the ship points its
/// yards spent on each type.
fn spent_at_arrival(tracks: &[&str], row: u32) -> std::collections::BTreeMap<String, Fx> {
    // No passive growth, so nothing opens but what each sets.
    let config = super::baseline_with(&[("earth_tech", "passive_per_day", serde_json::json!("0"))]);
    let r = Rules::new(&config).unwrap();
    let mut g = revealed(&r, 3);
    for t in tracks {
        let at = crate::modules::earth_tech::threshold(&r, row);
        g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert(t.to_string(), at);
    }
    r.advance(&mut g, 1);
    if tracks.contains(&"industry") {
        // Industry's first row is a "Pick one" (289): its rows past it wait for the pick.
        let pick = Action::EarthTechPick { upgrade: "electrochemistry".into(), part: "building_energy_cut".into() };
        r.apply(&mut g, &pick).unwrap();
    }
    let arrival = g.saga.timeline.as_ref().unwrap().arrival;
    calendar_to(&r, &mut g, arrival - 1);
    let t = g.saga.timeline.as_ref().unwrap();
    let cfg = &battle::shipped().cfg;
    let mut by = std::collections::BTreeMap::new();
    let kinds = t.swarm.ships.iter().map(|w| &w.kind).chain(t.swarm.building.iter().map(|k| &k.kind));
    for kind in kinds {
        *by.entry(kind.clone()).or_insert(Fx::ZERO) += cfg.ship(kind).unwrap().class.cost;
    }
    by
}

/// 542 (Matt): Earth builds what its tracks opened and nothing else, in equal parts by points:
/// Pickets only with no colored type open, Tenders alone with Industry's row 3, and two types'
/// points even with two tracks there.
#[test]
fn earth_builds_what_its_tracks_opened_in_equal_parts() {
    assert_eq!(spent_at_arrival(&[], 0).into_keys().collect::<Vec<_>>(), ["picket"]);
    let mut one = spent_at_arrival(&["industry"], 3);
    // (The timeline's own first days, before the test opened the row, may have laid a Picket.)
    one.remove("picket");
    assert_eq!(one.keys().collect::<Vec<_>>(), ["tender"]);
    let two = spent_at_arrival(&["industry", "society"], 3);
    let light = battle::shipped().cfg.ship("tender").unwrap().class.cost;
    let (t, c) = (two["tender"], two["cutter"]);
    assert!((t - c).max(c - t) <= light, "even to a ship: {t} and {c}");
    assert_eq!(spent_at_arrival(&["industry", "society"], 3), two, "it replays");
}

/// 552: Space's "Earth Tech opens more." goes once every type an Earth Tech row opens is open.
#[test]
fn space_offers_more_ship_types_only_while_there_are_some() {
    let r = rules();
    let mut g = revealed(&r, 3);
    let more = |g: &GameState| crate::view::build(&r, g).swarm.as_ref().map(|s| (s.open.len(), s.more_to_open));
    g.career.flags.insert(scouts::SEEN_FLAG.to_string());
    assert_eq!(more(&g), Some((1, true)), "the Picket alone");
    for t in crate::content::content().earth_tech.iter().filter(|t| t.id.ends_with("_yards")) {
        assert!(more(&g).unwrap().1, "before {}", t.id);
        r.apply(&mut g, &Action::Cheat { cheat: Cheat::EarthTechRow { upgrade: t.id.clone() } }).unwrap();
    }
    assert_eq!(more(&g), Some((6, false)));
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
    // starts since 288, is off by the growth times a step of `Fx`).
    let on_curve = |g: &GameState| {
        let day = g.saga.timeline.as_ref().unwrap().day as i64;
        let want = p.production_base + p.production_growth * Fx::from_int(day).mul_ratio(1, dpy);
        near(at(g), want, f("0.00005"))
    };
    // Each starts in 2120 already 20 years along; 2150 is the same in both timelines.
    let mut one = revealed(&r, 3);
    assert!(on_curve(&one), "timeline 1 from 2120: {}", at(&one));
    calendar_to(&r, &mut one, timeline::day_of_year(&r, 2150));
    assert!(on_curve(&one));
    let mut two = timeline_one(&r, 3);
    assert!(on_curve(&two), "a later timeline's first day, 2120: {}", at(&two));
    calendar_to(&r, &mut two, timeline::day_of_year(&r, 2150));
    assert!(on_curve(&two));
    // To the curve's rounding (timeline 1 starts on 2120's first day since 288).
    assert!(near(at(&two), at(&one), f("0.00005")), "the same year, the same production");
}

/// Shipments build Earth's industry (Matt, Dec 5; 270): each launch this timeline counts,
/// weighted by how full its pad was (a full pad 1); Earth production runs
/// `× (1 + L / (100 × launches_per_percent))` (550: no ceiling), shown as its own line in the
/// production's breakdown. Payouts (demand, Promote) don't enter it.
#[test]
fn launches_build_earths_industry() {
    let r = rules();
    let mut g = revealed(&r, 3);
    g.career.flags.insert(scouts::SEEN_FLAG.into());
    let k0 = scouts::points_per_year(&r, &g);
    assert_eq!(scouts::launch_factor(&r, &g), Fx::ONE, "no launch yet");
    let line = |g: &GameState| {
        let v = r.view(g).swarm.into_inner().unwrap();
        v.production_mult_parts.iter().find(|x| x.label.starts_with("Shipments")).map(|x| x.amount)
    };
    // 299: before Feed the Shipyards launches give nothing and the line is hidden.
    g.saga.timeline.as_mut().unwrap().launches = f("800");
    assert_eq!(scouts::launch_factor(&r, &g), Fx::ONE, "no bonus before Feed the Shipyards");
    assert_eq!(line(&g), None, "no shipments line before Feed the Shipyards");
    g.saga.timeline.as_mut().unwrap().launches = Fx::ZERO;
    g.career.flags.insert(scouts::LAUNCH_BONUS_FLAG.into());
    assert_eq!(line(&g), Some(Fx::ONE), "the breakdown's shipments line, ×1 before any launch");
    // A half-full pad's launch counts half.
    let cap = crate::modules::shipments::pad_capacity(&r, &g);
    let good = crate::modules::shipments::goods(&r)[0].clone();
    g.run.pads.push(crate::state::Pad { good: Some(good), paused: false, cargo: cap.mul_ratio(1, 2), cooldown: 0 });
    crate::modules::shipments::launch(&r, &mut g, 0, true);
    assert_eq!(g.saga.timeline.as_ref().unwrap().launches, f("0.5"));
    // Sandbox counts nothing toward the timeline.
    g.run.sandbox = true;
    g.run.pads[0].cargo = cap;
    g.run.pads[0].cooldown = 0;
    crate::modules::shipments::launch(&r, &mut g, 0, true);
    assert_eq!(g.saga.timeline.as_ref().unwrap().launches, f("0.5"), "no Sandbox launch counts");
    g.run.sandbox = false;
    // 1% for every 8, and no ceiling.
    for (launches, factor) in [("0", "1"), ("8", "1.01"), ("8000", "11"), ("800", "2")] {
        g.saga.timeline.as_mut().unwrap().launches = f(launches);
        assert_eq!(scouts::launch_factor(&r, &g), f(factor), "{launches} launches");
    }
    let want = f("2");
    assert_eq!(scouts::points_per_year(&r, &g), k0 * want);
    let parts = crate::modifiers::modifier_sources(&r, &g, "earth_production_mult");
    assert!(parts.iter().any(|(s, x)| s.label().starts_with("Shipments") && *x == want), "{parts:?}");
    assert_eq!(line(&g), Some(want));
}
