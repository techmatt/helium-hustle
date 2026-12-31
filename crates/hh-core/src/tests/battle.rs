//! The space battle (209): repeatable, the config's budget rule, the formation, the fleet's
//! closed form, and the bars (an early fleet falls early, a full one beats the mothership).

use crate::battle::config::Size;
use crate::battle::fleet::{build_fleet, first_ships as built_first, FleetInput};
use crate::battle::{formation, new_battle, play, step, unit_strength, BattleStart, Mix, Outcome, Rules};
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

/// The first `n` ships production builds from `types`.
fn first_ships(r: &Rules, types: &[String], n: usize) -> Vec<String> {
    built_first(&r.cfg, types, n)
}

/// A fleet by type.
fn ships(list: &[(&str, usize)]) -> Vec<String> {
    list.iter().flat_map(|&(t, n)| std::iter::repeat_n(t.to_string(), n)).collect()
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

/// 542 (Matt): color and size are the only differences between the ships Earth builds, so no
/// ship is best by itself: each color has one light and one heavy, each size one class, a heavy
/// costs three lights and is 3.6 times as strong, and the Picket is the worse value.
#[test]
fn ships_differ_only_by_color_and_size() {
    let r = rules();
    for c in &r.cfg.colors.list {
        let of: Vec<_> = r.cfg.ships.iter().filter(|s| s.color.as_ref() == Some(&c.id)).collect();
        let sizes: Vec<Size> = of.iter().map(|s| s.class.size).collect();
        assert_eq!(sizes, [Size::Light, Size::Heavy], "{}", c.id);
    }
    let ship = |id: &str| r.cfg.ship(id).unwrap();
    for (light, heavy) in [("hornet", "ranger"), ("cutter", "carrier")] {
        assert_eq!(ship(light).class, ship("tender").class);
        assert_eq!(ship(heavy).class, ship("dreadnought").class);
    }
    assert_eq!(ship("dreadnought").class.cost, ship("tender").class.cost.mul_int(3));
    let strength = |id: &str| unit_strength(&r, id);
    let times = strength("dreadnought") / strength("tender");
    assert!((times.to_f64() - 3.6).abs() < 0.01, "{times}");
    let value = |id: &str| strength(id) / ship(id).class.cost;
    assert!(value("picket").mul_int(10) < value("tender").mul_int(9), "a tenth worse at least");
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
    let input = FleetInput { industry: Fx::from_int(6), combat_strength: Fx::ONE, days: 10_950, unlocked };
    let f = build_fleet(&r.cfg, &input).unwrap();
    // 250: below a ship's day's draw, one keel at a time takes every point, so the ships
    // finished cost the points made less those in the keel still building (and the few
    // banked before a keel is laid), and none took under the build time.
    let build = crate::battle::fleet::build_days(&r.cfg, "picket");
    let cost = |id: &str| r.cfg.ship(id).unwrap().class.cost;
    let paid: Fx = f.ships.iter().map(|s| cost(&s.ship)).sum();
    assert!(f.building.len() <= 1, "one keel at a time");
    let open: Fx = f.building.iter().map(|k| k.done).sum();
    assert!(paid + open <= f.points && f.points - paid - open < cost("picket"), "every point drawn");
    assert!(f.ships.first().is_some_and(|s| s.day >= build), "a ship takes the build time at least");
    // More industry builds more ships at once, each in the build time exactly.
    let rich = FleetInput { industry: Fx::from_int(300), ..input.clone() };
    let g = build_fleet(&r.cfg, &rich).unwrap();
    assert!(g.building.len() > 5 && g.ships.len() > 50, "{} building, {} ships", g.building.len(), g.ships.len());
    // Ships are listed as they join, so the fleet on any day is a prefix of the next day's:
    // a big ship built slower than the small ones after it doesn't take an earlier place.
    let middle = FleetInput {
        industry: Fx::from_int(60),
        unlocked: start_types(&r, &["hornet", "tender", "carrier"]),
        ..input.clone()
    };
    let m = build_fleet(&r.cfg, &middle).unwrap();
    assert!(m.ships.iter().any(|s| r.cfg.ship(&s.ship).unwrap().class.size == Size::Heavy), "a heavy is built");
    assert!(m.ships.windows(2).all(|w| w[0].day <= w[1].day), "in the order they join");
    // Locked types are never built.
    let full = FleetInput { unlocked: all_types(&r), ..rich };
    let h = build_fleet(&r.cfg, &full).unwrap();
    assert!(h.ships.iter().any(|s| r.cfg.ship(&s.ship).unwrap().class.size == Size::Heavy));
    assert!(g.ships.iter().all(|s| input.unlocked.contains(&s.ship)));
}

/// 255: a class has its own build time, a light quicker than a heavy, so a light and a heavy
/// keel fed in full show different ETAs.
#[test]
fn lights_build_quicker_than_heavies() {
    use crate::battle::fleet::{build_days, keel_etas, keel_rate};
    let r = rules();
    assert!(build_days(&r.cfg, "picket") < build_days(&r.cfg, "tender"));
    assert!(build_days(&r.cfg, "tender") < build_days(&r.cfg, "dreadnought"));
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
    use crate::battle::fleet::{keel_etas, keel_rate, Yard};
    let r = rules();
    let build = u64::from(crate::battle::fleet::build_days(&r.cfg, "picket"));
    let rate = keel_rate(&r.cfg, "picket");
    let picket = || vec!["picket".to_string()];
    let mut yard = Yard::default();
    let mut finished = Vec::new();
    for day in 1..=3 * build {
        yard.bank += rate.mul_int(3);
        for _ in yard.day(&r.cfg, day, picket) {
            finished.push(day);
        }
        assert!(yard.building.len() <= 3, "day {day}: {} keels", yard.building.len());
    }
    // Laid on day 1, each done in the build time (297: the draw rounds up, no day more).
    assert!(finished[..3].iter().all(|&d| d == build), "{finished:?}");
    assert!(finished.len() >= 6, "{} finished", finished.len());
    // Short of one keel's draw: one keel, every point drawn, its ETA past the build time.
    let mut yard = Yard::default();
    let half = rate.mul_ratio(1, 2);
    for day in 1..=10 {
        yard.bank += half;
        yard.day(&r.cfg, day, picket);
    }
    assert_eq!(yard.building.len(), 1);
    assert!(yard.bank < half, "every point drawn but today's leftover");
    let eta = keel_etas(&r.cfg, &yard.building, yard.bank, half)[0].1.unwrap();
    assert!(eta > build, "eta {eta}");
    // An older keel finishing passes its draw on: one keel's draw a day, the old keel a day
    // from done, the new one gets nothing today and finishes about a build time later.
    let cost = r.cfg.ship("picket").unwrap().class.cost;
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

/// 542 (Matt): the yards build every type open to them in equal amounts by points, always the
/// one they have spent least on; one opened later joins level with the least of the others and
/// catches nothing up.
#[test]
fn the_yards_split_their_points_evenly_and_a_new_type_joins_level() {
    use crate::battle::fleet::{next_type, Yard};
    let r = rules();
    let open = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let mut yard = Yard::default();
    let run = |yard: &mut Yard, types: &[String], days: std::ops::Range<u64>| {
        for day in days {
            yard.bank += Fx::from_int(100);
            yard.day(&r.cfg, day, || types.to_vec());
        }
    };
    let two = open(&["tender", "hornet"]);
    run(&mut yard, &two, 1..6000);
    let cost = |id: &str| r.cfg.ship(id).unwrap().class.cost;
    let (t, h) = (yard.spent["tender"], yard.spent["hornet"]);
    assert!(t > cost("tender").mul_int(8) && (t - h).max(h - t) <= cost("tender"), "even: {t} and {h}");
    // The Carrier opens: level with the least, not from nothing.
    let three = open(&["tender", "hornet", "carrier"]);
    run(&mut yard, &three, 6000..12_000);
    let new = |k: &str| yard.spent[k];
    let apart = |a: Fx, b: Fx| (a - b).max(b - a);
    assert!(apart(new("carrier"), new("tender")) <= cost("carrier"));
    assert!(apart(new("hornet"), new("tender")) <= cost("carrier"));
    assert!(new("carrier") - t.min(h) < (new("tender") - t) + cost("carrier") + cost("tender"), "no catching up");
    assert_eq!(next_type(&three, &std::collections::BTreeMap::new()).unwrap(), "tender", "the first on a tie");
    assert_eq!(next_type(&[], &yard.spent), None);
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
                let cost = r.cfg.ship(&kind).map_or(Fx::from_int(1000), |s| s.class.cost);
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

/// The bars (209, 232's three waves played straight through, no repair between), at the swarm's
/// arrival strength: 1 early ship falls in wave 1; 36 ships of the full set, about the most the
/// battle is built for (239), beat the mothership on most seeds.
#[test]
fn the_bars_hold() {
    let r = rules();
    let at = |ships: &[String], seed: u64| BattleStart {
        swarm_strength: r.cfg.waves.swarm_scale,
        ..start(ships.to_vec(), seed)
    };
    let early = first_ships(&r, &start_types(&r, &[]), 1);
    let mut kinds = all_types(&r);
    kinds.retain(|t| t != "aegis" && t != "picket");
    let full = first_ships(&r, &kinds, 36);
    let (mut fell_early, mut won) = (0, 0);
    for seed in 1..=10 {
        let a = play(&r, &at(&early, seed)).unwrap();
        fell_early += u32::from(a.outcome == "lost" && a.wave <= 1);
        let b = play(&r, &at(&full, seed)).unwrap();
        won += u32::from(b.outcome == "won");
    }
    assert!(fell_early == 10, "1 early ship fell in wave 1 on {fell_early} of 10");
    assert!(won >= 8, "36 ships of the full set won on {won} of 10");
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

/// 235: the fleet closes at its slowest ship's pace.
#[test]
fn the_fleet_closes_together() {
    let r = rules();
    // Closing together: with the swarm on the field, no ship outpaces the fleet's slowest
    // until an enemy is in its reach.
    let mut b = new_battle(&r, &start(ships(&[("picket", 3), ("cutter", 3), ("aegis", 1)]), 2)).unwrap();
    let (mut fast_moves, mut broke) = (0, 0);
    // Near the swarm: an enemy in reach of (x, y), where it stood before the
    // step or after it (units move in turn).
    let near = |units: &[crate::battle::Unit], d: &crate::battle::Def, x: Fx, y: Fx| {
        let reach = d.engage.sq();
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
        step(&r, &mut b);
        none |= !b.units.iter().any(|u| !u.human);
        for u in b.units.iter().filter(|u| u.human) {
            let &(_, x, y) = before.iter().find(|p| p.0 == u.id).unwrap();
            let d = &r.defs[u.def as usize];
            let close = near(&was, d, x, y) || near(&b.units, d, x, y);
            let moved = (u.x - x).sq() + (u.y - y).sq();
            let own = r.defs[u.def as usize].step;
            let cap = if close || none { own } else { own.min(pace) };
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
        }
    }
    assert!(fast_moves > 0, "the fleet closed at all");
    assert!(broke > 0, "a ship near the swarm broke from the line at its own speed");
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

/// The first attack's damage a shot to one of its targets, before its color's multiplier.
fn shot(r: &Rules, ship: &str) -> Fx {
    r.defs[r.def_index(ship).unwrap()].per_target[0]
}

/// 542: a color does `strong_damage` times its damage to the type it beats, `weak_damage` times
/// to the one it is weak to and its own to the rest, a ship with no color its own to all; and
/// an attack takes the types it does most to first: a Cutter's beam passes over a nearer Lancer
/// for a Shard. The calendar's coarse hit takes the same multiple (none on a scout).
#[test]
fn colors_set_damage_and_target_order() {
    let r = rules();
    let (strong, weak) = (r.cfg.colors.strong_damage, r.cfg.colors.weak_damage);
    let hull = |e: &str| r.defs[r.def_index(e).unwrap()].hull;
    let mut b = staged(&r, &[("cutter", 500, 0, None)], &[("lancer", 560, 0), ("drone", 620, 0)]);
    step(&r, &mut b);
    assert_eq!(hull_of(&b, 100), hull("lancer"), "the nearer Lancer is passed over");
    assert_eq!(hull_of(&b, 101), hull("drone") - shot(&r, "cutter") * strong);
    let rows = [
        ("tender", ["monolith", "lancer", "drone"]),
        ("hornet", ["lancer", "drone", "monolith"]),
        ("cutter", ["drone", "monolith", "lancer"]),
    ];
    for (ship, foes) in rows {
        for (foe, by) in foes.into_iter().zip([strong, Fx::ONE, weak]) {
            let mut b = staged(&r, &[(ship, 500, 0, None)], &[(foe, 560, 0)]);
            step(&r, &mut b);
            assert_eq!(hull_of(&b, 100), hull(foe) - shot(&r, ship) * by, "{ship} on {foe}");
            let hit = |e: &str| crate::battle::coarse_hit(&r, ship, e, Fx::ONE, Fx::ONE);
            assert_eq!(hit(foe), hit("scout") * by);
        }
    }
    let mut b = staged(&r, &[("picket", 500, 0, None)], &[("drone", 560, 0)]);
    step(&r, &mut b);
    assert_eq!(hull_of(&b, 100), hull("drone") - shot(&r, "picket"));
}

/// 555 (Matt): a fleet has a strength in each color and one combined, their soft average: three
/// colors of 100 make 100, two of 150 make 82, 200 and 100 make 80, one of 300 makes 58. A ship with no
/// color adds to every color alike.
#[test]
fn three_colors_combine_into_one_strength() {
    let r = rules();
    let whole = |x: Fx| x.round_whole().floor_int();
    // Ships' strength by type, to each color's strength and the combined one.
    let read = |parts: &[(&str, i64)]| {
        let mut m = Mix::new(&r);
        parts.iter().for_each(|&(k, n)| m.add(&r, k, Fx::from_int(n)));
        (m.colors(&r).into_iter().map(whole).collect::<Vec<_>>(), whole(m.strength(&r)))
    };
    let of = |industry: i64, space: i64, society: i64| {
        let mut m = Mix::new(&r);
        m.color = [industry, space, society].map(|x| Fx::ONE.mul_ratio(x, 3)).to_vec();
        whole(m.strength(&r))
    };
    assert_eq!([of(100, 100, 100), of(150, 150, 0), of(200, 100, 0), of(300, 0, 0)], [100, 82, 80, 58]);
    // No color is special.
    assert_eq!([of(0, 300, 0), of(0, 0, 300), of(0, 200, 100), of(100, 0, 200)], [58, 58, 80, 80]);
    assert_eq!(read(&[("tender", 40), ("ranger", 40), ("cutter", 40)]), (vec![120; 3], 120));
    let plain = whole(r.cfg.colors.neutral_strength.mul_int(100));
    assert_eq!(read(&[("picket", 100)]), (vec![plain; 3], plain), "no color: a bit under two thirds, spread evenly");
    assert_eq!(read(&[]), (vec![0; 3], 0));
    // An even fleet reads its ships' own strength exactly.
    let mut even = Mix::new(&r);
    ["dreadnought", "hornet", "carrier"].iter().for_each(|k| even.add(&r, k, Fx::parse("12.345678").unwrap()));
    assert_eq!((even.strength(&r), even.factor(&r)), (even.total(), Fx::ONE));
    // Another ship of any type always adds, most in the weakest color.
    let with = |k: &str| {
        let mut m = Mix::new(&r);
        [("tender", 60), ("hornet", 30), ("cutter", 10), (k, 5)]
            .iter()
            .for_each(|&(k, n)| m.add(&r, k, Fx::from_int(n)));
        m.strength(&r)
    };
    assert!(with("cutter") > with("hornet") && with("hornet") > with("tender") && with("tender") > with("picket"));
}

/// The smallest combat strength of a few at which `fleet` wins most of its fights against `r`'s wave 2.
fn needs(r: &Rules, fleet: &[String]) -> Fx {
    let wins = |cs: Fx| {
        let win = |seed: &u64| {
            let s = BattleStart {
                swarm_strength: r.cfg.waves.swarm_scale,
                wave: 2,
                ..BattleStart::mock(fleet.to_vec(), cs, *seed)
            };
            play(r, &s).unwrap().outcome == "won"
        };
        // Best of 7, stopped once it is settled.
        let (mut won, mut lost) = (0, 0);
        for seed in 1..=7 {
            *(if win(&seed) { &mut won } else { &mut lost }) += 1;
            if won == 4 || lost == 4 {
                break;
            }
        }
        won == 4
    };
    let (mut low, mut high) = (Fx::ONE.mul_ratio(1, 5), Fx::from_int(5));
    for _ in 0..7 {
        let mid = (low * high).root();
        if wins(mid) {
            high = mid;
        } else {
            low = mid;
        }
    }
    high
}

/// 542's bar: at equal strength before the mix, against wave 2, three even colors beat every
/// even two, which beat a single color on average, and the soft average (555) is right within 8 points on
/// average for two colors and for one; and each color does best against a wave of only the type it beats.
#[test]
#[ignore = "slow lane: ~600 battles (~2 s)"]
fn played_fights_bear_the_combined_strength_out() {
    let r = rules();
    let of = |list: &[(&str, usize)]| needs(&r, &ships(list)).to_f64();
    let even = of(&[("tender", 4), ("hornet", 4), ("cutter", 4)]);
    let two = [("tender", "hornet"), ("tender", "cutter"), ("hornet", "cutter")];
    let two = two.map(|(a, b)| even / of(&[(a, 6), (b, 6)]));
    let one = ["tender", "hornet", "cutter"].map(|a| even / of(&[(a, 12)]));
    let mean = |x: [f64; 3]| x.iter().sum::<f64>() / 3.0;
    assert!(two.iter().all(|x| *x < 0.97), "{two:?}");
    assert!(mean(one) < mean(two) - 0.05, "{one:?} {two:?}");
    assert!((mean(two) - 0.82).abs() < 0.08 && (mean(one) - 0.58).abs() < 0.08, "{one:?} {two:?}");
    for (foe, n, best) in [("monolith", 9, "tender"), ("lancer", 18, "hornet"), ("drone", 78, "cutter")] {
        let mut only = r.clone();
        only.cfg.waves.list[1].units = vec![crate::battle::config::WaveUnits { unit: foe.into(), count: n }];
        let need = |k: &str| needs(&only, &ships(&[(k, 12)]));
        let least = need(best);
        for other in ["tender", "hornet", "cutter"].into_iter().filter(|k| *k != best) {
            assert!(least.mul_int(12) < need(other).mul_int(10), "{best} beats {other} on {foe}s");
        }
    }
}

/// 542: the config checks its colors: every one beats one type and is weak to another, and no
/// two beat the same.
#[test]
fn colors_are_checked() {
    for (from, to, says) in [
        (r#""strong": "monolith", "weak": "drone""#, r#""strong": "nobody", "weak": "drone""#, "color \"industry\""),
        (r#""strong": "monolith", "weak": "drone""#, r#""strong": "lancer", "weak": "drone""#, "color "),
        (r#""class": "light", "color": "industry""#, r#""class": "light", "color": "nobody""#, "nobody"),
        (r#""class": "light", "color": "industry""#, r#""class": "nobody", "color": "industry""#, "nobody"),
        (r#""class": "light", "color": "industry""#, r#""class": "light""#, "missing field"),
    ] {
        assert_eq!(BATTLE.matches(from).count(), 1, "{from}");
        let Err(e) = Rules::from_json(&BATTLE.replace(from, to)) else { panic!("{to}: loaded") };
        assert!(e.contains(says), "{to}: {e}");
    }
}

/// 542 (Matt): every wave is about a third Shards, a third Lancers and a third heavies by
/// strength.
#[test]
fn every_wave_is_a_third_of_each_type() {
    let r = rules();
    for w in &r.cfg.waves.list {
        let of = |kind: &str| {
            let n: u32 = w.units.iter().filter(|u| u.unit == kind).map(|u| u.count).sum();
            unit_strength(&r, kind).mul_int(i64::from(n)).to_f64()
        };
        let by = ["drone", "lancer", "monolith"].map(of);
        let total: f64 = by.iter().sum();
        assert!(by.iter().all(|x| (x / total - 1.0 / 3.0).abs() < 0.06), "{by:?}");
    }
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

/// 612: timeline 1's endless wave comes again 1.25 times as strong each time, in hull and in fire, with
/// the same units, and so ends even an absurd fleet, far short of the cap and of `Fx`'s range.
#[test]
fn an_endless_wave_grows_until_the_fleet_is_gone() {
    let r = rules();
    let drone = r.def_index("drone").unwrap();
    for cs in [1, 1_000, 1_000_000] {
        let start = BattleStart {
            wave: 1,
            endless: true,
            swarm_strength: r.cfg.waves.swarm_scale,
            ..BattleStart::mock(all_types(&r), Fx::from_int(cs), 7)
        };
        let mut b = crate::battle::new_battle(&r, &start).unwrap();
        let (mut group, mut size) = (None, 0);
        while b.outcome.is_none() {
            crate::battle::step(&r, &mut b);
            if b.wave_size == 0 || group == Some(b.group) {
                continue;
            }
            assert_eq!(b.group, group.map_or(0, |g| g + 1));
            assert!(group.is_none() || b.wave_size == size, "the same units every time");
            (group, size) = (Some(b.group), b.wave_size);
            let times = libm::pow(1.25, f64::from(b.group));
            let hull = b.units.iter().find(|u| u.def as usize == drone).unwrap().max_hp.to_f64();
            let want = r.defs[drone].hull.to_f64() * start.swarm_strength.to_f64() * times;
            assert!((hull / want - 1.0).abs() < 1e-4, "group {}: hull {hull} for {want}", b.group);
        }
        assert_eq!(b.outcome, Some(Outcome::Lost), "strength {cs}");
        assert!(b.group > 0 && b.tick < r.cfg.max_ticks / 4, "strength {cs}: {} groups, tick {}", b.group, b.tick);
    }
}

/// 612: a group's fire grows as its hull does: one ship too tough to fall takes 1.25 times the damage a
/// hit from the second group that it took from the first.
#[test]
fn an_endless_waves_fire_grows_too() {
    let r = rules();
    let start =
        BattleStart { wave: 1, endless: true, ..BattleStart::mock(vec!["picket".into(); 6], Fx::from_int(500), 3) };
    let mut b = crate::battle::new_battle(&r, &start).unwrap();
    let lancer = r.def_index("lancer").unwrap();
    let mut hit = [Fx::ZERO; 3];
    while b.outcome.is_none() && b.group < 3 {
        // One Lancer alone on the field, so the tick's damage is its own.
        if b.wave_size > 0 && !b.cleared {
            let keep = b.units.iter().find(|u| u.def as usize == lancer).map(|u| u.id);
            b.units.retain(|u| u.human || Some(u.id) == keep);
            // It lives until it has fired once, then falls to the next shot.
            let hp = if hit[b.group as usize] == Fx::ZERO { Fx::from_int(1_000_000_000) } else { Fx::EPSILON };
            b.units.iter_mut().filter(|u| !u.human).for_each(|u| u.hp = hp);
        }
        let k = b.group as usize;
        crate::battle::step(&r, &mut b);
        if b.group as usize == k && b.dealt_enemy > Fx::ZERO && hit[k] == Fx::ZERO {
            hit[k] = b.dealt_enemy;
        }
    }
    let per = r.defs[lancer].per_target[0];
    assert_eq!(hit, [per, per * Fx::parse("1.25").unwrap(), per * Fx::parse("1.5625").unwrap()]);
}

/// 612: no battle is decided by a clock: one still on at `max_ticks` is an error, never a result.
#[test]
fn a_battle_at_the_cap_is_an_error() {
    let r = Rules::from_json(&BATTLE.replace(r#""max_ticks": 60000"#, r#""max_ticks": 30"#)).unwrap();
    assert_eq!(r.cfg.max_ticks, 30);
    let e = crate::battle::play(&r, &BattleStart::mock(vec!["picket".into()], Fx::ONE, 1)).unwrap_err();
    assert!(e.contains("still on at max_ticks (30)"), "{e}");
    let Err(e) = Rules::from_json(&BATTLE.replace(r#""again_growth": "1.25""#, r#""again_growth": "1""#)) else {
        panic!("a wave that never grows loaded")
    };
    assert!(e.contains("again_growth"), "{e}");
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
/// mix, hurt or whole, at several strengths, every wave and single waves,
/// play tick for tick as the scan over every unit plays them.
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
        let mut ships = first_ships(&r, &types, n);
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
        let s = BattleStart {
            hull,
            swarm_strength: Fx::from_int(ss),
            wave,
            ..BattleStart::mock(ships, Fx::from_int(cs), seed)
        };
        ticks += same_with_and_without_grid(&r, new_battle(&r, &s).unwrap(), &format!("{n} ships, seed {seed}"));
    }
    assert!(ticks > 1200, "the battles were played: {ticks} ticks");
    // Ties: ships at equal distances round foes, and foes at equal distances from ships,
    // awake, so each side's picks and nearest foes tie on distance and fall to their order.
    let mut ring = Vec::new();
    for k in 0..8i64 {
        let (x, y) = [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)][k as usize];
        ring.push((
            ["picket", "cutter", "hornet", "tender", "ranger", "carrier", "dreadnought", "aegis"][k as usize],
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
    use crate::battle::play_out;
    let one = Rules::from_json(&with_swarm_scale("1")).unwrap();
    let two = Rules::from_json(&with_swarm_scale("2")).unwrap();
    for unit in ["lancer", "drone", "mothership", "cutter"] {
        assert_eq!(unit_strength(&two, unit), unit_strength(&one, unit), "{unit}");
    }
    assert!(Rules::from_json(&with_swarm_scale("0")).is_err(), "zero refused");
    let types = start_types(&one, &["hornet", "carrier"]);
    let ships = first_ships(&one, &types, 22);
    let start = BattleStart { wave: 2, ..BattleStart::mock(ships, Fx::ONE, 5) };
    assert_eq!(play_out(&two, &start).unwrap().result(), play_out(&one, &start).unwrap().result());
}
