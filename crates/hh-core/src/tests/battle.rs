//! The space battle (209): repeatable, the config's budget rule, the formation, the fleet's
//! closed form, and the bars (an early fleet falls early, a full one beats the mothership).

use crate::battle::config::{AbilityKind, Size};
use crate::battle::fleet::{build_fleet, drawn_ships, FleetInput};
use crate::battle::{formation, new_battle, play, step, BattleStart, Outcome, Rules};
use crate::fx::Fx;

const BATTLE: &str = include_str!("../../../../configs/battle.json");

fn rules() -> Rules {
    Rules::from_json(BATTLE).expect("configs/battle.json loads")
}

fn all_types(r: &Rules) -> Vec<String> {
    r.cfg.ships.iter().map(|s| s.id.clone()).collect()
}

/// The start's types; with `more`, those too.
fn start_types(r: &Rules, more: &[&str]) -> Vec<String> {
    let mut v = r.cfg.warships.start.clone();
    v.extend(more.iter().map(|s| s.to_string()));
    v
}

/// The first `n` ships production draws from `types` (seed 1).
fn first_ships(r: &Rules, types: &[String], n: usize) -> Vec<String> {
    drawn_ships(&r.cfg, types, n, 1)
}

fn start(ships: Vec<String>, seed: u64) -> BattleStart {
    BattleStart::mock(ships, Fx::ONE, seed)
}

#[test]
fn same_start_same_battle() {
    let r = rules();
    let s = start(first_ships(&r, &all_types(&r), 20), 7);
    let mut a = new_battle(&r, &s).unwrap();
    let mut b = new_battle(&r, &s).unwrap();
    for _ in 0..400 {
        step(&r, &mut a);
        step(&r, &mut b);
    }
    assert_eq!(a, b);
    // A saved battle resumes to the same future.
    let mut c: crate::battle::Battle = serde_json::from_str(&serde_json::to_string(&a).unwrap()).unwrap();
    for _ in 0..200 {
        step(&r, &mut a);
        step(&r, &mut c);
    }
    assert_eq!(a, c);
    assert_ne!(play(&r, &s).unwrap(), play(&r, &start(s.ships.clone(), 8)).unwrap(), "the seed matters");
}

/// Repair counts double in the budget rule below (209).
const REPAIR_WEIGHT: i64 = 2;

/// The default budget rule: within a size, every type's abilities sum to the same strength
/// (and hull matches), so variety is in how a ship fights. Repair counts double (209's
/// departure: at one for one, a fleet of tenders alone won the middle stage's sweep, a dull
/// fight). Costs differ: they track each type's worth in the arrival battle (233,
/// rules/arrival-fleets.md). The types production draws only: AEGIS (248), the one supership a
/// project builds (draw weight 0), is deliberately far above any budget.
#[test]
fn a_size_shares_one_budget() {
    let r = rules();
    let drawn =
        |s: &&crate::battle::config::ShipType| r.cfg.warships.draw.weight.get(&s.id).is_some_and(|w| *w > Fx::ZERO);
    for size in [Size::Small, Size::Big] {
        let of: Vec<_> = r.cfg.ships.iter().filter(|s| s.size == size).filter(drawn).collect();
        let weight = |a: &crate::battle::config::Ability| if a.kind == AbilityKind::Repair { REPAIR_WEIGHT } else { 1 };
        let sum =
            |s: &crate::battle::config::ShipType| s.abilities.iter().map(|a| a.strength.mul_int(weight(a))).sum::<Fx>();
        for s in &of {
            assert_eq!(sum(s), sum(of[0]), "{}'s budget", s.id);
            assert_eq!(s.hull, of[0].hull, "{}'s hull", s.id);
        }
    }
    let count = |size| r.cfg.ships.iter().filter(|s| s.size == size).filter(drawn).count();
    assert_eq!((count(Size::Small), count(Size::Big)), (5, 3), "five small types and three big drawn");
    let aegis = r.cfg.ships.iter().find(|s| s.id == "aegis").expect("AEGIS");
    assert!(!drawn(&aegis), "AEGIS is never drawn");
    let kinds: std::collections::BTreeSet<AbilityKind> =
        r.cfg.ships.iter().flat_map(|s| s.abilities.iter().map(|a| a.kind)).collect();
    assert_eq!(kinds.len(), 5, "every ability kind in use");
}

#[test]
fn a_growing_fleet_never_moves_a_ship() {
    let r = rules();
    let ids = first_ships(&r, &all_types(&r), 120);
    let defs: Vec<usize> = ids.iter().map(|id| r.def_index(id).unwrap()).collect();
    let all = formation(&r, &defs);
    for n in [1, 10, 30, 119] {
        assert_eq!(formation(&r, &defs[..n]), all[..n].to_vec(), "the first {n} stay put");
    }
    // Spread round Earth: none on top of another.
    for (i, a) in all.iter().enumerate() {
        for b in &all[..i] {
            assert!((a.0 - b.0).sq() + (a.1 - b.1).sq() > Fx::from_int(4).sq(), "two ships at one spot");
        }
    }
}

#[test]
fn the_fleet_follows_its_closed_form() {
    let r = rules();
    let unlocked = start_types(&r, &[]);
    // 337: ships cost three times 239's, so three times the industry.
    let input = FleetInput { industry: Fx::from_int(6), combat_strength: Fx::ONE, days: 10_950, unlocked, seed: 1 };
    let f = build_fleet(&r.cfg, &input).unwrap();
    // 250: below a ship's day's draw, one keel at a time takes every point, so the ships
    // finished cost the points made less those in the keel still building (and the few
    // banked before a keel is laid), and none took under the build time.
    let build =
        crate::battle::fleet::build_days(&r.cfg, "picket").min(crate::battle::fleet::build_days(&r.cfg, "cutter"));
    let cost = |id: &str| r.cfg.ship(id).unwrap().cost;
    let paid: Fx = f.ships.iter().map(|s| cost(&s.ship)).sum();
    assert!(f.building.len() <= 1, "one keel at a time");
    let open: Fx = f.building.iter().map(|k| k.done).sum();
    assert!(
        paid + open <= f.points && f.points - paid - open < cost("picket").max(cost("cutter")),
        "every point drawn"
    );
    assert!(f.ships.first().is_some_and(|s| s.day >= build), "a ship takes the build time at least");
    // More industry builds more ships at once, each in the build time exactly.
    let rich = FleetInput { industry: Fx::from_int(300), ..input.clone() };
    let g = build_fleet(&r.cfg, &rich).unwrap();
    assert!(g.building.len() > 5 && g.ships.len() > 50, "{} building, {} ships", g.building.len(), g.ships.len());
    // Ships are listed as they join, so the fleet on any day is a prefix of the next day's:
    // a big ship built slower than the small ones after it doesn't take an earlier place.
    // 239: fleets a third the size, so the first seed whose draw builds a big ship.
    let m = (1..=10)
        .map(|seed| {
            let middle = FleetInput {
                industry: Fx::from_int(60),
                unlocked: start_types(&r, &["hornet", "tender", "carrier"]),
                seed,
                ..input.clone()
            };
            build_fleet(&r.cfg, &middle).unwrap()
        })
        .find(|m| m.ships.iter().any(|s| r.cfg.ship(&s.ship).unwrap().size == Size::Big))
        .expect("a big ship is built");
    assert!(m.ships.windows(2).all(|w| w[0].day <= w[1].day), "in the order they join");
    // Locked types are never built.
    let full = FleetInput { unlocked: all_types(&r), ..rich };
    let h = build_fleet(&r.cfg, &full).unwrap();
    assert!(h.ships.iter().any(|s| r.cfg.ship(&s.ship).unwrap().size == Size::Big));
    assert!(g.ships.iter().all(|s| input.unlocked.contains(&s.ship)));
}

/// 255: each type its own build time, every small ship quicker than every big one, so a
/// small and a big keel fed in full show different ETAs.
#[test]
fn small_ships_build_quicker_than_big() {
    use crate::battle::fleet::{build_days, keel_etas, keel_rate};
    let r = rules();
    let days = |size: Size| {
        r.cfg.ships.iter().filter(move |s| s.size == size && s.id != "aegis").map(|s| build_days(&r.cfg, &s.id))
    };
    let (small_max, big_min) = (days(Size::Small).max().unwrap(), days(Size::Big).min().unwrap());
    assert!(small_max < big_min, "small at most {small_max} days, big at least {big_min}");
    let keels = vec![
        crate::state::Keel { kind: "picket".into(), laid: 0, done: Fx::ZERO },
        crate::state::Keel { kind: "dreadnought".into(), laid: 0, done: Fx::ZERO },
    ];
    let rate = keel_rate(&r.cfg, "picket") + keel_rate(&r.cfg, "dreadnought");
    let etas = keel_etas(&r.cfg, &keels, Fx::ZERO, rate);
    let (small, big) = (etas[0].1.unwrap(), etas[1].1.unwrap());
    assert!(small + 100 < big, "Picket {small} days, Dreadnought {big}");
}

/// 250: a ship takes its build time; production three Pickets' day's draw a day keeps
/// three keels building at once, each finishing its `build_days` after it was laid;
/// production short of one keel's draw builds one ship slower, taking every point.
#[test]
fn keels_share_production_and_take_the_build_time() {
    use crate::battle::fleet::{keel_etas, keel_rate, yard_day};
    let r = rules();
    let build = u64::from(crate::battle::fleet::build_days(&r.cfg, "picket"));
    let rate = keel_rate(&r.cfg, "picket");
    let (mut bank, mut building, mut next) = (Fx::ZERO, Vec::new(), None);
    let mut finished = Vec::new();
    for day in 1..=3 * build {
        bank += rate.mul_int(3);
        for _ in yard_day(&r.cfg, &mut bank, &mut building, &mut next, day, || Some("picket".to_string())) {
            finished.push(day);
        }
        assert!(building.len() <= 3, "day {day}: {} keels", building.len());
    }
    // Laid on day 1, each done in the build time (297: the draw rounds up, no day more).
    assert!(finished[..3].iter().all(|&d| d == build), "{finished:?}");
    assert!(finished.len() >= 6, "{} finished", finished.len());
    // Short of one keel's draw: one keel, every point drawn, its ETA past the build time.
    let (mut bank, mut building, mut next) = (Fx::ZERO, Vec::new(), None);
    let half = rate.mul_ratio(1, 2);
    for day in 1..=10 {
        bank += half;
        yard_day(&r.cfg, &mut bank, &mut building, &mut next, day, || Some("picket".to_string()));
    }
    assert_eq!(building.len(), 1);
    assert!(bank < half, "every point drawn but today's leftover");
    let eta = keel_etas(&r.cfg, &building, bank, half)[0].1.unwrap();
    assert!(eta > build, "eta {eta}");
    // An older keel finishing passes its draw on: one keel's draw a day, the old keel a day
    // from done, the new one gets nothing today and finishes about a build time later.
    let cost = r.cfg.ship("picket").unwrap().cost;
    let two = vec![
        crate::state::Keel { kind: "picket".into(), laid: 1, done: cost - rate },
        crate::state::Keel { kind: "picket".into(), laid: 2, done: Fx::ZERO },
    ];
    let etas = keel_etas(&r.cfg, &two, Fx::ZERO, rate);
    assert_eq!(etas[0], (rate, Some(1)));
    assert_eq!(etas[1].0, Fx::ZERO);
    let late = etas[1].1.expect("reached once the old keel is done");
    assert!((build..=build + 1).contains(&late), "eta {late}");
}

/// 262: `keel_etas` passes over the days that repeat and lands where playing every day
/// lands: random yards (any kinds, an unknown one too, part built), banks and production,
/// from none to many keels' draw, against the day-by-day reference. The fast lane checks the
/// first 500 of the 3,000 seeded cases, the slow lane the rest (286: all 3,000 took ~3.5 s).
#[test]
fn keel_etas_skip_to_the_same_days() {
    keel_etas_cases(0..500);
}

#[test]
#[ignore = "slow lane: the other 2,500 seeded keel_etas cases (~3 s)"]
fn keel_etas_skip_to_the_same_days_all_cases() {
    keel_etas_cases(500..3000);
}

/// The seeded cases `checked` of `keel_etas_skip_to_the_same_days`'s 3,000: every case is
/// drawn, so each keeps its numbers whichever lane checks it.
fn keel_etas_cases(checked: std::ops::Range<u32>) {
    use crate::battle::fleet::{keel_etas, keel_etas_daily, keel_rate};
    let r = rules();
    let mut kinds = all_types(&r);
    kinds.push("bogus".into());
    let mut rng = crate::rng::Stream::new(262, "keel_etas_test");
    let picket = keel_rate(&r.cfg, "picket");
    // Up to `most` (fx_in's span is narrow): whole units, then a fraction.
    let upto = |rng: &mut crate::rng::Stream, most: Fx| {
        (Fx::from_int(i64::from(rng.below(most.floor_int().max(1) as u32))) + rng.fx_in(Fx::ZERO, Fx::ONE)).min(most)
    };
    for case in 0..3000 {
        let n = rng.below(7) as usize;
        let keels: Vec<crate::state::Keel> = (0..n)
            .map(|k| {
                let kind = kinds[rng.below(kinds.len() as u32) as usize].clone();
                let cost = r.cfg.ship(&kind).map_or(Fx::from_int(1000), |s| s.cost);
                let done = if rng.below(3) == 0 { Fx::ZERO } else { upto(&mut rng, cost) };
                crate::state::Keel { kind, laid: k as u64, done }
            })
            .collect();
        let per_day = match rng.below(5) {
            0 => Fx::ZERO,
            1 => picket.mul_ratio(1, 1000),
            2 => picket.mul_int(i64::from(rng.below(8))),
            _ => upto(&mut rng, picket.mul_int(6)),
        };
        let bank = match rng.below(3) {
            0 => Fx::ZERO,
            1 => upto(&mut rng, picket),
            _ => upto(&mut rng, picket.mul_int(5000)),
        };
        if !checked.contains(&case) {
            continue;
        }
        assert_eq!(
            keel_etas(&r.cfg, &keels, bank, per_day),
            keel_etas_daily(&r.cfg, &keels, bank, per_day),
            "case {case}: {keels:?} bank {bank} a day {per_day}"
        );
    }
}

#[test]
fn no_fleet_loses_at_once() {
    let r = rules();
    let res = play(&r, &start(Vec::new(), 1)).unwrap();
    assert_eq!((res.outcome.as_str(), res.wave, res.ticks), ("lost", 0, 1));
}

/// The bars (209, 232's three waves played straight through, no repair between): 1 early
/// ship falls in wave 1; 18 of the full set beat the mothership on most seeds (239: a third
/// of 232's 10 and 160, every unit three times as strong; 337: Earth's a third again).
#[test]
fn the_bars_hold() {
    let r = rules();
    let early = first_ships(&r, &start_types(&r, &[]), 1);
    let full = first_ships(&r, &all_types(&r), 18);
    let (mut fell_early, mut won) = (0, 0);
    for seed in 1..=20 {
        let a = play(&r, &start(early.clone(), seed)).unwrap();
        fell_early += u32::from(a.outcome == "lost" && a.wave <= 1);
        let b = play(&r, &start(full.clone(), seed)).unwrap();
        won += u32::from(b.outcome == "won");
    }
    assert!(fell_early == 20, "1 early ship fell in wave 1 on {fell_early} of 20");
    assert!(won >= 14, "18 ships of the full set won on {won} of 20");
}

#[test]
fn a_lost_battle_plays_out_the_fall() {
    let r = rules();
    let mut b = new_battle(&r, &start(first_ships(&r, &start_types(&r, &[]), 4), 3)).unwrap();
    while b.outcome.is_none() {
        step(&r, &mut b);
    }
    assert_eq!(b.outcome, Some(Outcome::Lost));
    let before = b.result();
    let near = |b: &crate::battle::Battle| {
        let e = r.cfg.field.earth_radius + r.cfg.field.swarm_spacing.mul_int(2);
        b.units.iter().filter(|u| u.x.sq() + u.y.sq() <= e.sq()).count()
    };
    let at_loss = near(&b);
    for _ in 0..300 {
        step(&r, &mut b);
    }
    assert!(near(&b) > at_loss && near(&b) == b.units.len(), "the swarm reaches Earth");
    assert_eq!(b.result().outcome, before.outcome, "the result stands");
    assert!(b.shots.is_empty());
}

/// 235: big ships screen the small (the enemy reckons a big ship `field.screen` times nearer)
/// and the fleet closes at its slowest ship's pace (`line_pace` `always`; 338's
/// `until_contact`, which frees it at first contact, plays apart). A one-size fleet of one type
/// plays exactly as without the screen; a mixed one doesn't.
#[test]
fn big_ships_screen_and_the_fleet_closes_together() {
    let r = rules();
    assert!(r.cfg.field.screen > Fx::ONE, "the shipped config screens");
    let key = r#""screen": ""#;
    let at = BATTLE.find(key).expect("field.screen") + key.len();
    let end = at + BATTLE[at..].find('"').unwrap();
    let unscreened = Rules::from_json(&format!("{}1{}", &BATTLE[..at], &BATTLE[end..])).unwrap();
    assert_eq!(unscreened.cfg.field.screen, Fx::ONE);
    let ships = |list: &[(&str, usize)]| {
        list.iter().flat_map(|&(t, n)| std::iter::repeat_n(t.to_string(), n)).collect::<Vec<_>>()
    };
    for one in [ships(&[("picket", 40)]), ships(&[("dreadnought", 8)])] {
        let s = start(one, 5);
        assert_eq!(play(&r, &s).unwrap(), play(&unscreened, &s).unwrap(), "one size, one play");
    }
    let mixed = start(first_ships(&r, &all_types(&r), 60), 5);
    assert_ne!(play(&r, &mixed).unwrap(), play(&unscreened, &mixed).unwrap(), "the screen bites");
    // 338: `until_contact` (the arm) frees the line's pace at first contact, and plays apart.
    assert_eq!(r.cfg.field.line_pace, crate::battle::LinePace::Always, "the shipped pace");
    let uc = Rules::from_json(&BATTLE.replace(r#""line_pace": "always""#, r#""line_pace": "until_contact""#)).unwrap();
    assert_eq!(uc.cfg.field.line_pace, crate::battle::LinePace::UntilContact);
    assert_ne!(play(&r, &mixed).unwrap(), play(&uc, &mixed).unwrap(), "the pace after contact bites");
    for (rules, frees) in [(&r, false), (&uc, true)] {
        let r = rules;
        // Closing together: with the swarm on the field, no ship outpaces the fleet's slowest
        // until an enemy is within `break_off` of its reach (319: then it closes at its own speed)
        // or, `line_pace` `until_contact` (338), until any ship has an enemy within its reach.
        let mut b = new_battle(r, &start(ships(&[("picket", 3), ("cutter", 3), ("dreadnought", 3)]), 2)).unwrap();
        let (mut fast_moves, mut broke, mut freed) = (0, 0, 0);
        // Near the swarm: an enemy within `break_off` reaches of (x, y), where it stood before the
        // step or after it (units move in turn).
        let near = |units: &[crate::battle::Unit], d: &crate::battle::Def, x: Fx, y: Fx| {
            let reach = (d.engage * r.cfg.field.break_off).sq();
            units.iter().any(|v| !v.human && (v.x - x).sq() + (v.y - y).sq() <= reach)
        };
        for _ in 0..160 {
            // The slowest of the ships still flying.
            let Some(pace) = b.units.iter().filter(|u| u.human).map(|u| r.defs[u.def as usize].step).min() else {
                break;
            };
            if b.outcome.is_some() {
                break;
            }
            // With no enemy on the field (before the step, or after its fire) ships go home at
            // their own speed.
            let mut none = !b.units.iter().any(|u| !u.human);
            let was = b.units.clone();
            let before: Vec<(u32, Fx, Fx)> = b.units.iter().filter(|u| u.human).map(|u| (u.id, u.x, u.y)).collect();
            step(r, &mut b);
            none |= !b.units.iter().any(|u| !u.human);
            for u in b.units.iter().filter(|u| u.human) {
                let &(_, x, y) = before.iter().find(|p| p.0 == u.id).unwrap();
                let d = &r.defs[u.def as usize];
                let close = near(&was, d, x, y) || near(&b.units, d, x, y);
                let moved = (u.x - x).sq() + (u.y - y).sq();
                let own = r.defs[u.def as usize].step;
                // Contact this step frees the ships after the first to make it, so the step's end
                // bounds it.
                let cap = if close || none || (frees && b.contact) { own } else { own.min(pace) };
                assert!(
                moved <= (cap + Fx::EPSILON.mul_int(4)).sq(),
                "ship {} ({}) outpaced the fleet at tick {}: moved² {moved:?}, own {own:?}, pace {pace:?}, at ({x:?}, {y:?}) home ({:?}, {:?}), now ({:?}, {:?})",
                u.id,
                d.id,
                b.tick,
                u.home_x,
                u.home_y,
                u.x,
                u.y
            );
                fast_moves += u32::from(moved > Fx::ZERO.sq());
                broke += u32::from(close && moved > (pace + Fx::EPSILON.mul_int(4)).sq());
                freed += u32::from(!close && !none && moved > (pace + Fx::EPSILON.mul_int(4)).sq());
            }
        }
        assert!(fast_moves > 0, "the fleet closed at all");
        assert!(broke > 0, "a ship near the swarm broke from the line at its own speed");
        assert_eq!(
            freed > 0,
            frees,
            "after contact a ship out of reach closes at its own speed only under `until_contact` (338)"
        );
    }
    // The screen: a Drone with a Picket 50 off to one side and an Ark 100 off the other way
    // (under `screen` times further) closes on the Ark; unscreened, on the Picket.
    for (rules, toward_big) in [(&r, true), (&unscreened, false)] {
        let mut b = new_battle(rules, &start(ships(&[("picket", 1), ("ark", 1)]), 2)).unwrap();
        let at = |x: i64, y: i64| (Fx::from_int(x), Fx::from_int(y));
        ((b.units[0].x, b.units[0].y), (b.units[1].x, b.units[1].y)) = (at(530, 50), at(430, 0));
        let drone = rules.def_index("drone").unwrap();
        let def = &rules.defs[drone];
        b.units.push(crate::battle::Unit {
            id: 99,
            def: drone as u32,
            human: false,
            x: Fx::from_int(530),
            y: Fx::ZERO,
            // 337: a ship's shot now kills a Drone outright; this one only has to move.
            hp: def.hull.mul_int(100),
            max_hp: def.hull.mul_int(100),
            wave: 1,
            home_x: Fx::ZERO,
            home_y: Fx::ZERO,
            wake: 0,
            ready: vec![0; def.abilities.len()],
        });
        step(rules, &mut b);
        let d = b.units.iter().find(|u| u.id == 99).expect("the drone lives a tick");
        assert_eq!((d.x < Fx::from_int(530), d.y > Fx::ZERO), (toward_big, !toward_big), "screened: {toward_big}");
    }
}

/// A battle of `ships` with the swarm held off, each ship placed at its `at` with its `hp`
/// (none: whole), and `foes` (type, x, y) asleep for the test's ticks (they neither move nor
/// fire).
fn staged(r: &Rules, ships: &[(&str, i64, i64, Option<i64>)], foes: &[(&str, i64, i64)]) -> crate::battle::Battle {
    let mut b = new_battle(r, &start(ships.iter().map(|s| s.0.to_string()).collect(), 2)).unwrap();
    for (u, &(_, x, y, hp)) in b.units.iter_mut().zip(ships) {
        (u.x, u.y) = (Fx::from_int(x), Fx::from_int(y));
        if let Some(hp) = hp {
            u.hp = Fx::from_int(hp);
        }
    }
    for (k, &(kind, x, y)) in foes.iter().enumerate() {
        let d = r.def_index(kind).unwrap();
        let def = &r.defs[d];
        b.units.push(crate::battle::Unit {
            id: 100 + k as u32,
            def: d as u32,
            human: false,
            x: Fx::from_int(x),
            y: Fx::from_int(y),
            hp: def.hull,
            max_hp: def.hull,
            wave: 1,
            home_x: Fx::ZERO,
            home_y: Fx::ZERO,
            wake: 1_000_000,
            ready: vec![0; def.abilities.len()],
        });
    }
    b
}

fn hull_of(b: &crate::battle::Battle, id: u32) -> Fx {
    b.units.iter().find(|u| u.id == id).map_or(Fx::ZERO, |u| u.hp)
}

/// The first attack's damage a shot to one of its targets, before counters and pairs.
fn shot(r: &Rules, ship: &str) -> Fx {
    r.defs[r.def_index(ship).unwrap()].per_target[0]
}

/// 238: each ship type does its counter's multiple of its damage to each enemy type, and an
/// attack takes the types it counters most first: a Cutter's beam passes over a nearer Lancer
/// for a Drone (337: small ships lean toward Drones). The calendar's coarse hit takes the
/// counter too.
#[test]
fn counters_set_damage_and_target_order() {
    let r = rules();
    let vs = |s: &str, e: &str| r.cfg.counters.factor(s, e);
    assert!(vs("cutter", "drone") > vs("cutter", "lancer"), "the shipped Cutter counters Drones");
    let mut b = staged(&r, &[("cutter", 500, 0, None)], &[("lancer", 560, 0), ("drone", 620, 0)]);
    let lancer = r.defs[r.def_index("lancer").unwrap()].hull;
    let drone = r.defs[r.def_index("drone").unwrap()].hull;
    step(&r, &mut b);
    assert_eq!(hull_of(&b, 100), lancer, "the nearer Lancer is passed over");
    assert_eq!(
        hull_of(&b, 101),
        drone - shot(&r, "cutter") * vs("cutter", "drone"),
        "the Drone takes it at its counter"
    );
    // Alone, the Lancer takes the beam at its counter.
    let mut b = staged(&r, &[("cutter", 500, 0, None)], &[("lancer", 560, 0)]);
    step(&r, &mut b);
    assert_eq!(hull_of(&b, 100), lancer - shot(&r, "cutter") * vs("cutter", "lancer"));
    let hit = |s: &str, e: &str| crate::battle::coarse_hit(&r, s, e, &[], Fx::ONE, Fx::ONE);
    for (s, e) in [("picket", "drone"), ("picket", "scout"), ("ranger", "surveyor")] {
        assert_eq!(hit(s, e), hit(s, "nothing") * vs(s, e), "{s} on {e}");
    }
}

/// 238: a damage pair (a Ranger near a Hornet) multiplies the Hornet's fire, also in the
/// calendar's coarse hit when both are at the site; a repair pair (a Tender mending a big
/// ship) multiplies its repair of that ship only.
#[test]
fn signature_pairs_bite() {
    let r = rules();
    let pair = |id: &str| r.cfg.pairs.list.iter().find(|p| p.id == id).expect("shipped pair").factor;
    let vs = r.cfg.counters.factor("hornet", "lancer");
    let lancer = r.defs[r.def_index("lancer").unwrap()].hull;
    // The Ranger 360 from the Hornet (within the pair's reach), 500 from the Lancer (out of its rail's).
    for (with, f) in [(false, Fx::ONE), (true, pair("ranger_spots_hornets"))] {
        let ships: Vec<(&str, i64, i64, Option<i64>)> = if with {
            vec![("hornet", 500, 0, None), ("ranger", 300, -300, None)]
        } else {
            vec![("hornet", 500, 0, None)]
        };
        let mut b = staged(&r, &ships, &[("lancer", 700, 0)]);
        step(&r, &mut b);
        assert_eq!(hull_of(&b, 100), lancer - shot(&r, "hornet") * f * vs, "with a Ranger: {with}");
    }
    let hit = |beside: &[&str]| crate::battle::coarse_hit(&r, "hornet", "scout", beside, Fx::ONE, Fx::ONE);
    assert_eq!(hit(&["hornet", "ranger"]), hit(&["hornet"]) * pair("ranger_spots_hornets"));
    // A Tender's repair: the Dreadnought beside it at the pair's factor, the Picket at once.
    let mut b =
        staged(&r, &[("tender", 500, 0, None), ("dreadnought", 520, 0, Some(100)), ("picket", 540, 0, Some(50))], &[]);
    let mend = r.defs[r.def_index("tender").unwrap()].per_target[0];
    step(&r, &mut b);
    assert_eq!(hull_of(&b, 2), Fx::from_int(100) + mend * pair("tender_mends_big"));
    assert_eq!(hull_of(&b, 3), Fx::from_int(50) + mend);
}

/// 238: the counter table keys every ship and enemy type and says it is a placeholder; a
/// pair names real types.
#[test]
fn counters_and_pairs_are_checked() {
    let picket_row = r#""picket": { "drone": "#;
    assert_eq!(BATTLE.matches(picket_row).count(), 1);
    let at = BATTLE.find(picket_row).unwrap();
    let end = at + BATTLE[at..].find('}').unwrap();
    let short =
        format!("{}{}", &BATTLE[..at], BATTLE[at..end].replace(r#", "surveyor": "#, r#", "zz": "#)) + &BATTLE[end..];
    let Err(e) = Rules::from_json(&short) else { panic!("a row without the Surveyor loaded") };
    assert!(e.contains("counters.table"), "{e}");
    let labeled = r#""counters": {
    "placeholder": true"#;
    assert_eq!(BATTLE.matches(labeled).count(), 1);
    let Err(e) = Rules::from_json(&BATTLE.replace(labeled, &labeled.replace("true", "false"))) else {
        panic!("unlabeled")
    };
    assert!(e.contains("counters.placeholder"), "{e}");
    let from = r#""from": "carrier", "to": "small""#;
    assert_eq!(BATTLE.matches(from).count(), 1);
    let Err(e) = Rules::from_json(&BATTLE.replace(from, r#""from": "carrier", "to": "nobody""#)) else {
        panic!("a pair to nobody")
    };
    assert!(e.contains("pair"), "{e}");
}

/// A wave's entries must suit its pattern: one point, 2 to 3 vectors, a spread of 8 or more.
#[test]
fn a_wave_with_the_wrong_entries_for_its_pattern_is_refused() {
    for (from, to) in [
        (r#""pattern": "point", "entries": 1"#, r#""pattern": "point", "entries": 2"#),
        (r#""pattern": "vectors", "entries": 3"#, r#""pattern": "vectors", "entries": 4"#),
        (r#""pattern": "spread", "entries": 12"#, r#""pattern": "spread", "entries": 3"#),
    ] {
        assert_eq!(BATTLE.matches(from).count(), 1, "{from}");
        let Err(e) = Rules::from_json(&BATTLE.replace(from, to)) else { panic!("{to}: loaded") };
        assert!(e.contains("takes"), "{to}: {e}");
    }
    let two = BATTLE.replace(r#""pattern": "vectors", "entries": 3"#, r#""pattern": "vectors", "entries": 2"#);
    assert!(Rules::from_json(&two).is_ok(), "two vectors are fine");
}

/// Plays `b` with the grid at any size and a copy scanning every unit (the rule as it was
/// before 262's grid), asserting the same state after every tick; returns the ticks.
fn same_with_and_without_grid(r: &Rules, b: crate::battle::Battle, what: &str) -> u64 {
    let mut a = b.clone();
    let mut s = b;
    while a.outcome.is_none() && a.tick < r.cfg.max_ticks {
        crate::battle::step_by(r, &mut a, crate::battle::Look::Grid);
        crate::battle::step_by(r, &mut s, crate::battle::Look::Scan);
        assert!(a == s, "{what}: the grid's battle parts from the scan's at tick {}", a.tick);
    }
    a.tick
}

/// The grid (262) narrows where a unit looks and nothing else: battles of every size and
/// mix, hurt or whole, at several strengths, every wave and single waves with intel's
/// extras, play tick for tick as the scan over every unit plays them.
#[test]
fn the_grid_plays_as_the_scan() {
    let r = rules();
    let mut types = all_types(&r);
    types.retain(|t| t != "aegis");
    let cases: [(usize, u64, i64, i64, u32); 9] = [
        (3, 1, 1, 1, 0),
        (12, 2, 1, 1, 0),
        (40, 3, 1, 2, 0),
        (40, 4, 3, 1, 0),
        (90, 5, 1, 3, 2),
        (150, 6, 2, 3, 3),
        (250, 7, 1, 2, 1),
        (400, 8, 2, 5, 3),
        (600, 9, 3, 6, 2),
    ];
    let mut ticks = 0;
    for (n, seed, cs, ss, wave) in cases {
        let mut ships = drawn_ships(&r.cfg, &types, n, seed);
        if n >= 90 {
            ships.push("aegis".into());
        }
        // Every third ship hurt, to a share of its hull that varies with it.
        let hull = ships
            .iter()
            .enumerate()
            .map(|(k, t)| crate::battle::full_hull(&r, t, Fx::from_int(cs)).mul_ratio(1 + (k as i64 % 3) * 3, 10))
            .map(|h| if seed % 2 == 0 { h } else { Fx::from_int(1_000_000) })
            .collect();
        let extra = if wave > 0 {
            vec![crate::battle::config::WaveUnits { unit: "lancer".into(), count: 4 }]
        } else {
            Vec::new()
        };
        let s = BattleStart {
            hull,
            swarm_strength: Fx::from_int(ss),
            wave,
            extra,
            ..BattleStart::mock(ships, Fx::from_int(cs), seed)
        };
        ticks += same_with_and_without_grid(&r, new_battle(&r, &s).unwrap(), &format!("{n} ships, seed {seed}"));
    }
    assert!(ticks > 1500, "the battles were played: {ticks} ticks");
    // Ties: ships at equal distances round foes, and foes at equal distances from ships,
    // awake, so each side's picks and nearest foes tie on distance and fall to their order.
    let mut ring = Vec::new();
    for k in 0..8i64 {
        let (x, y) = [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)][k as usize];
        ring.push((
            ["picket", "cutter", "hornet", "tender", "ranger", "carrier", "dreadnought", "ark"][k as usize],
            90 * x,
            90 * y,
            None,
        ));
    }
    let mut b = staged(
        &r,
        &ring,
        &[("drone", 0, 0), ("lancer", 0, 0), ("drone", 300, 0), ("drone", -300, 0), ("lancer", 0, 300)],
    );
    for u in b.units.iter_mut().filter(|u| !u.human) {
        u.wake = 0;
    }
    same_with_and_without_grid(&r, b, "ties");
}

/// `BATTLE` with `waves.swarm_scale` set to `value`.
fn with_swarm_scale(value: &str) -> String {
    let key = r#""swarm_scale": ""#;
    let at = BATTLE.find(key).expect("the key") + key.len();
    let end = at + BATTLE[at..].find('"').unwrap();
    format!("{}{value}{}", &BATTLE[..at], &BATTLE[end..])
}

/// 327: `waves.swarm_scale` is the swarm's side strength, put into a start's
/// `swarm_strength` by the game's arrival (`scouts::arrival_strength`, tests/arrival.rs):
/// the battle and each unit's estimate never read it. Zero is refused.
#[test]
fn swarm_scale_is_read_by_the_arrival_not_the_battle() {
    use crate::battle::{play_out, unit_strength};
    let one = Rules::from_json(&with_swarm_scale("1")).unwrap();
    let two = Rules::from_json(&with_swarm_scale("2")).unwrap();
    for unit in ["lancer", "drone", "mothership", "cutter"] {
        assert_eq!(unit_strength(&two, unit), unit_strength(&one, unit), "{unit}");
    }
    assert!(Rules::from_json(&with_swarm_scale("0")).is_err(), "zero refused");
    let types = start_types(&one, &["hornet", "carrier"]);
    let ships = drawn_ships(&one.cfg, &types, 22, 5);
    let start = BattleStart { wave: 2, ..BattleStart::mock(ships, Fx::ONE, 5) };
    assert_eq!(play_out(&two, &start).unwrap().result(), play_out(&one, &start).unwrap().result());
}
