//! What the world does is fixed by the game's seed and when it happens, never by what the player
//! did before (634, Matt; docs/rulings/engine.md): the scouts' flights and paths, the prices.

use std::collections::BTreeMap;

use super::support::retire;
use super::{baseline_with, revealed, rules};
use crate::modules::{scouts, timeline};
use crate::state::{Point, Swarm};
use crate::{Config, Fx, GameState, Rules};

fn swarm(g: &GameState) -> &Swarm {
    &g.saga.timeline.as_ref().unwrap().swarm
}

/// The rules with nothing built by Earth's yards.
fn idle_yards() -> Rules {
    let none = || serde_json::json!("0");
    let config = baseline_with(&[("scouts", "production_base", none()), ("scouts", "production_growth", none())]);
    Rules::new(&config).unwrap()
}

/// A scout's moves in order: its days (set off, landed, leaves), its drawn point and where it went.
type Path = Vec<(u64, u64, u64, Point, Point)>;

/// What a timeline's scouts did.
#[derive(Default)]
struct Seen {
    /// Each flight that came: its scouts, by year.
    flights: BTreeMap<i64, Vec<String>>,
    /// The scouts here on the eve of each of the table's years.
    eves: BTreeMap<i64, usize>,
    /// Each scout's path, by its row and place in the table.
    paths: BTreeMap<(u32, u32), Path>,
}

/// The calendar to the arrival's eve with `ships` Cutters from the first flight's eve.
fn calendar(r: &Rules, seed: u64, ships: usize) -> Seen {
    let mut g = revealed(r, seed);
    let p = &r.p.scouts;
    let arrival = g.saga.timeline.as_ref().unwrap().arrival;
    let mut seen = Seen::default();
    while g.saga.timeline.as_ref().unwrap().day < arrival - 1 {
        timeline::tick(r, &mut g);
        let t = g.saga.timeline.as_mut().unwrap();
        if t.day + 1 == timeline::day_of_year(r, p.first_year) {
            t.swarm.ships = (0..ships).map(|_| scouts::new_ship("cutter".into(), t.day, false)).collect();
        }
        if let Some(f) = p.flights.iter().find(|f| timeline::day_of_year(r, f.year) == t.day + 1) {
            seen.eves.insert(f.year, t.swarm.scouts.len());
        }
        for s in &t.swarm.scouts {
            if s.arrived == t.day {
                assert_eq!(t.day, timeline::day_of_year(r, timeline::year_of(r, t.day)), "a year's first day");
                seen.flights.entry(timeline::year_of(r, t.day)).or_default().push(s.kind.clone());
            }
            let path = seen.paths.entry((s.row, s.place)).or_default();
            if s.depart == t.day {
                assert_eq!(path.len(), s.darts as usize);
                path.push((s.depart, s.land, s.leave, s.drawn, s.at));
            }
        }
    }
    seen
}

/// The moves two games' scouts share, each checked to be the same but for where room sent it:
/// how many, and how many of them follow a stop that differed.
fn shared_moves(a: &Seen, b: &Seen, what: &str) -> (usize, usize) {
    let (mut shared, mut after) = (0, 0);
    for (at, one) in &a.paths {
        let Some(two) = b.paths.get(at) else { continue };
        let mut differed = false;
        for (m, n) in one.iter().zip(two) {
            assert_eq!((m.0, m.1, m.2, m.3), (n.0, n.1, n.2, n.3), "{what}: scout {at:?}");
            shared += 1;
            after += usize::from(differed);
            differed |= m.4 != n.4;
        }
    }
    (shared, after)
}

/// Done-when (634): the table, and with a fleet that kills its scouts sooner the same flights in the
/// same years wherever there is room; each scout in both lands, dwells and darts on the same days,
/// after a stop that room moved in one game alone too.
#[test]
fn a_stronger_fleet_changes_no_scouts_path() {
    let r = idle_yards();
    let most = r.p.scouts.scouts_max as usize;
    let table: BTreeMap<i64, Vec<String>> = r.p.scouts.flights.iter().map(|f| (f.year, f.scouts.clone())).collect();
    let (mut after, mut cut) = (0, 0);
    for seed in 1..=2 {
        let strong = calendar(&r, seed, 40);
        assert_eq!(
            strong.flights, table,
            "seed {seed}: every scout killed before the next flight, so each comes whole"
        );
        let weak = [0, 2].map(|ships| calendar(&r, seed, ships));
        for w in &weak {
            // Each flight brings what there was room for on its eve, in its row's order: none, no flight.
            for (year, row) in &table {
                let room = row.len().min(most - w.eves[year]);
                let came = w.flights.get(year).map_or(&[][..], |f| &f[..]);
                assert_eq!(came, &row[..room], "seed {seed}: {year}, {} here", w.eves[year]);
                cut += u32::from(room < row.len());
            }
            assert!(shared_moves(w, &strong, &format!("seed {seed}, a strong fleet")).0 >= w.paths.len());
        }
        for pair in weak.windows(2) {
            after += shared_moves(&pair[0], &pair[1], &format!("seed {seed}, weak fleets")).1;
        }
    }
    assert!(after > 0 && cut > 0, "moves after a stop moved in one game alone ({after}), flights cut ({cut})");
}

/// Another seed or another timeline draws the same scout another path.
#[test]
fn paths_differ_by_seed_and_timeline() {
    let r = idle_yards();
    let first = |seed: u64, number: u32| {
        let mut g = revealed(&r, seed);
        let t = g.saga.timeline.as_mut().unwrap();
        t.number = number;
        t.day = timeline::day_of_year(&r, r.p.scouts.first_year);
        scouts::day(&r, &mut g, None);
        let s = swarm(&g).scouts[0].clone();
        (s.drawn, s.leave)
    };
    assert_eq!(first(3, 1), first(3, 1));
    assert_ne!(first(3, 1), first(3, 2));
    assert_ne!(first(3, 1), first(4, 1));
}

/// Every good's swing in the run under way: its frequency and key.
fn swings(g: &GameState) -> BTreeMap<String, (Fx, u64)> {
    g.run.markets.iter().map(|(good, m)| (good.clone(), (m.noise_freq, m.noise_key))).collect()
}

/// Done-when (634): an extra retirement in timeline 1 changes no run's prices in timeline 2; runs,
/// goods, timelines and seeds still differ.
#[test]
fn an_extra_retirement_changes_no_later_timelines_prices() {
    let r = rules();
    let game = |seed: u64, retirements: u32| {
        let mut g = revealed(&r, seed);
        let mut one = vec![swings(&g)];
        for _ in 0..retirements {
            retire(&r, &mut g);
            one.push(swings(&g));
        }
        while g.saga.ended == 0 {
            timeline::tick(&r, &mut g);
        }
        assert_eq!(g.saga.timeline.as_ref().unwrap().number, 2);
        let mut two = vec![swings(&g)];
        for _ in 0..3 {
            retire(&r, &mut g);
            two.push(swings(&g));
        }
        (one, two)
    };
    let ((one, two), (longer, same)) = (game(3, 1), game(3, 2));
    assert_eq!(longer[..2], one[..], "timeline 1's runs before the extra one");
    assert_eq!(two, same, "every run of timeline 2");
    let (_, other) = game(4, 1);
    let mut keys: Vec<u64> = one.iter().chain(&two).chain(&other).flat_map(|run| run.values().map(|s| s.1)).collect();
    let all = keys.len();
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), all, "no two runs, goods, timelines or seeds share a swing");
}

/// Done-when (634): a game saved, loaded and given the same actions matches one never saved, through
/// flights, retirements and a fall; and a save holds no random stream.
#[test]
fn a_loaded_game_plays_as_one_never_saved() {
    let r = rules();
    let mut never = revealed(&r, 3);
    let near = timeline::day_of_year(&r, r.p.scouts.first_year) + 200;
    while never.saga.timeline.as_ref().unwrap().day < near {
        timeline::tick(&r, &mut never);
    }
    assert!(!swarm(&never).scouts.is_empty() && !never.to_json().contains("word_pos"));
    let mut saved = GameState::from_json(&never.to_json()).unwrap();
    for step in 0..5 {
        for g in [&mut never, &mut saved] {
            r.advance(g, 60);
            retire(&r, g);
            if step == 3 {
                while g.saga.ended == 0 {
                    timeline::tick(&r, g);
                }
            }
        }
        assert_eq!(never, saved, "step {step}");
        saved = GameState::from_json(&saved.to_json()).unwrap();
    }
    assert_eq!(never.saga.ended, 1);
    assert_eq!(never.fingerprint(), saved.fingerprint());
}

/// A row in the arrival's year never comes, and the view's day on the arrival's eve, which holds the
/// arrival off (`Rules::peek_held`), counts none of it.
#[test]
fn a_flight_on_the_arrivals_day_never_comes() {
    let base = rules();
    let last = base.p.timeline.arrival_year.to_string();
    let r = Rules::new(&baseline_with(&[("scouts", "flights", serde_json::json!({last: ["scout"]}))])).unwrap();
    let mut g = revealed(&r, 3);
    let arrival = g.saga.timeline.as_ref().unwrap().arrival;
    while g.saga.timeline.as_ref().unwrap().day < arrival - 1 {
        timeline::tick(&r, &mut g);
    }
    assert!(swarm(&r.peek_held(&g)).scouts.is_empty() && swarm(&g).scouts.is_empty());
}

/// The table's load checks.
#[test]
fn a_bad_flights_table_is_refused() {
    let with = |flights: serde_json::Value| {
        let mut v: serde_json::Value = serde_json::from_str(super::BASELINE).unwrap();
        v["modules"]["scouts"]["params"]["flights"] = flights;
        Config::from_value(&v).and_then(|c| Rules::new(&c)).map(|r| r.p.scouts.flights.len())
    };
    assert_eq!(with(serde_json::json!({"900": ["scout"], "2160": ["surveyor", "scout"]})), Ok(2));
    for (bad, says) in [
        (serde_json::json!({"soon": ["scout"]}), "expected a whole number"),
        (serde_json::json!({"02160": ["scout"]}), "expected a whole number"),
        (serde_json::json!({"200000": ["scout"]}), "out of range"),
        (serde_json::json!({"2160": [3]}), "expected an id"),
        (serde_json::json!({"2160": ["picket"]}), "scout rows"),
        (serde_json::json!({"2160": []}), "at least one"),
        (serde_json::json!({}), "must have a row"),
    ] {
        let e = with(bad.clone()).unwrap_err();
        assert!(e.contains(says), "{bad}: {e}");
    }
    // By year, not by the text of it.
    let config = baseline_with(&[("scouts", "flights", serde_json::json!({"2160": ["scout"], "900": ["surveyor"]}))]);
    assert_eq!(Rules::new(&config).unwrap().p.scouts.first_year, 900);
}
