//! What speculators take from a steady seller's launch pay, year by year, against the same play
//! with none (485's expectations: docs/rulings/adversaries.md). A read, on request only: it plays nothing unless
//! `HH_SPECULATORS_READ` is set, so the full lane's `--include-ignored` passes over it.
//! `HH_SPECULATORS_READ=1 cargo test -p hh-core speculators_read -- --ignored --nocapture`
//! (525: `steady_launches_read` beside it, one Helium-3 seller at 0, 2 and 4 engines)
//! (`CREDITS=400,800`: other `credits_per_speculator`; `ENGINE=0.5,1`: other `engine_removal`;
//! `SEEDS=20`).
//!
//! It plays the market's own rules a day at a time, as the tick orders them (a day's leavers,
//! demand, Promotes, launches, the wave), and nothing else: no boredom, building or purchase.

use super::rules;
use super::support::hold;
use crate::fx::Fx;
use crate::modules::economy::CREDITS;
use crate::modules::{demand, income, shipments, speculators};
use crate::state::Holding;
use crate::Rules;

const YEARS: usize = 6;
const YEAR: u64 = 365;

/// A steady seller of full pads.
struct Seller {
    name: &'static str,
    /// Pads on each good, `goods` of them (Helium-3 first).
    pads: u64,
    goods: usize,
    /// Days between a pad's launches: its return and its loading.
    every: u64,
    /// Promotes of each good a day.
    promotes: u32,
    engines: u32,
    /// Credits earned a day besides launches.
    side: i64,
    /// The Rhetoric talent: each Promote removes speculators too.
    talent: bool,
}

const GOODS: [&str; 4] = ["he3", "circuits", "titanium", "propellant"];

/// Each year's launch pay over `seeds` games, and the mean demand level and crowd on Helium-3.
fn play(r: &Rules, s: &Seller, seeds: u64) -> (Vec<Fx>, Fx, Fx) {
    let mut pay = vec![Fx::ZERO; YEARS];
    let (mut level, mut crowd) = (Fx::ZERO, Fx::ZERO);
    let days = YEARS as u64 * YEAR;
    let cargo = shipments::pad_capacity(r, &r.new_game(1));
    for seed in 1..=seeds {
        let mut g = r.new_game(seed);
        g.career.flags.insert("swarm_revealed".into());
        g.career.flags.insert("act2".into());
        g.run.buildings.insert("arbitrage_engine".into(), Holding::starting(s.engines));
        if s.talent {
            hold(&mut g, "rhetoric-promote", None);
        }
        for day in 1..=days {
            g.run.day = day;
            speculators::day(r, &mut g);
            demand::update(r, &mut g);
            for good in &GOODS[..s.goods] {
                for _ in 0..s.promotes {
                    demand::promote(r, &mut g, good);
                }
                for pad in 0..s.pads {
                    if (day + pad * s.every / s.pads).is_multiple_of(s.every) {
                        let earned = shipments::pay(r, &g, good, cargo);
                        income::produce(r, &mut g, "launch", CREDITS, earned);
                        demand::on_launch(r, &mut g, good, earned);
                        pay[((day - 1) / YEAR) as usize] += earned;
                    }
                }
            }
            income::produce(r, &mut g, "side", CREDITS, Fx::from_int(s.side));
            speculators::waves(r, &mut g);
            level += g.run.markets["he3"].level;
            crowd += g.run.markets["he3"].speculators;
        }
    }
    let n = Fx::from_int((days * seeds) as i64);
    (pay, level / n, crowd / n)
}

fn list(key: &str, default: &str) -> Vec<Fx> {
    std::env::var(key).unwrap_or_else(|_| default.into()).split(',').map(super::f).collect()
}

#[test]
#[ignore = "read, on request: HH_SPECULATORS_READ=1 cargo test -p hh-core speculators_read -- --ignored --nocapture"]
fn speculators_read() {
    if std::env::var("HH_SPECULATORS_READ").is_err() {
        return;
    }
    let base = rules();
    let p = &base.p.speculators;
    let seeds = std::env::var("SEEDS").map_or(20, |x| x.parse().unwrap());
    let seller = |name, pads, goods, promotes, engines, side| Seller {
        name,
        pads,
        goods,
        every: base.p.shipments.launch_cooldown as u64 + 5,
        promotes,
        engines,
        side,
        talent: false,
    };
    let talented = |s: Seller| Seller { talent: true, ..s };
    // Launches are the main income, not the only one (docs/rulings/launches.md: 60% or more), so the
    // sellers earn something besides: 35 credits a day beside two pads, about 30%.
    let sellers = [
        seller("two He-3 pads, 1 Promote, no engines", 2, 1, 1, 0, 35),
        seller("  launches its only credits", 2, 1, 1, 0, 0),
        seller("  no Promote", 2, 1, 0, 0, 35),
        seller("  2 engines", 2, 1, 1, 2, 35),
        seller("  4 engines", 2, 1, 1, 4, 35),
        talented(seller("  the talent", 2, 1, 1, 0, 35)),
        seller("8 He-3 pads, 4 Promotes, no engines", 8, 1, 4, 0, 140),
        talented(seller("  the talent", 8, 1, 4, 0, 140)),
        seller("2 pads on each good, 1 Promote each, no engines", 2, 4, 1, 0, 140),
        talented(seller("  the talent", 2, 4, 1, 0, 140)),
        seller("20 He-3 pads, 10 Promotes, 40 engines", 20, 1, 10, 40, 350),
        seller("  20 engines", 20, 1, 10, 20, 350),
        seller("5 pads on each good, 3 Promotes each, 40 engines", 5, 4, 3, 40, 350),
        seller("  20 engines", 5, 4, 3, 20, 350),
        seller("ten He-3 pads, 1 Promote", 10, 1, 1, 0, 175),
        seller("  5 Promotes", 10, 1, 5, 0, 175),
    ];
    for credits in list("CREDITS", &p.credits_per_speculator.to_string()) {
        for engine in list("ENGINE", &p.engine_removal.to_string()) {
            println!("credits_per_speculator {credits}, engine_removal {engine}: share of launch pay kept, by year");
            for s in &sellers {
                let with = |credits: Fx| {
                    let mut r = rules();
                    let p = std::sync::Arc::make_mut(&mut r.p);
                    p.speculators.credits_per_speculator = credits;
                    p.speculators.engine_removal = engine;
                    play(&r, s, seeds)
                };
                let ((got, level, crowd), (none, _, _)) = (with(credits), with(Fx::from_int(1_000_000_000)));
                let kept: Vec<String> = got
                    .iter()
                    .zip(&none)
                    .map(|(a, b)| format!("{:3}%", (*a / *b).mul_int(100).round_whole().floor_int()))
                    .collect();
                let a_year = got[YEARS - 1] / Fx::from_int(seeds as i64);
                println!(
                    "  {:58} {}  ({} credits in year {YEARS}, mean level {:.2}, mean crowd {})",
                    s.name,
                    kept.join(" "),
                    a_year.floor_int(),
                    level.to_f64(),
                    crowd.floor_int(),
                );
            }
        }
    }
}

/// 525's steady play: 46 full Helium-3 launches spread over 2,395 days, no Promote, launches the
/// only credits, a credit record that pays ×1.25: the share of launch pay kept from the speculators.
#[test]
#[ignore = "read, on request: HH_SPECULATORS_READ=1 cargo test -p hh-core steady_launches_read -- --ignored --nocapture"]
fn steady_launches_read() {
    if std::env::var("HH_SPECULATORS_READ").is_err() {
        return;
    }
    const DAYS: u64 = 2395;
    const LAUNCHES: u64 = 46;
    let seeds = std::env::var("SEEDS").map_or(20, |x| x.parse().unwrap());
    let base = rules();
    let mut none = rules();
    std::sync::Arc::make_mut(&mut none.p).speculators.credits_per_speculator = Fx::from_int(1_000_000_000);
    let paid = |r: &Rules, engines: u32| {
        let mut total = Fx::ZERO;
        for seed in 1..=seeds {
            let mut g = super::revealed(r, seed);
            g.saga.timeline.as_mut().unwrap().credits_earned = Fx::from_int(1_000_000);
            super::fall(r, &mut g);
            assert_eq!(income::credit_factor(r, &g), super::f("1.25"));
            // The market alone: a fresh run's, on the days this read counts.
            g.run = r.new_game(seed).run;
            g.run.buildings.insert("arbitrage_engine".into(), Holding::starting(engines));
            let cargo = shipments::pad_capacity(r, &g);
            for day in 1..=DAYS {
                g.run.day = day;
                speculators::day(r, &mut g);
                demand::update(r, &mut g);
                if day * LAUNCHES / DAYS > (day - 1) * LAUNCHES / DAYS {
                    let pay = shipments::pay(r, &g, "he3", cargo);
                    let before = g.run.stats.credits_earned;
                    income::produce(r, &mut g, "launch", CREDITS, pay);
                    let got = g.run.stats.credits_earned - before;
                    demand::on_launch(r, &mut g, "he3", got);
                    total += got;
                }
                speculators::waves(r, &mut g);
            }
        }
        total / Fx::from_int(seeds as i64)
    };
    for engines in [0, 2, 4] {
        let (got, clean) = (paid(&base, engines), paid(&none, engines));
        println!(
            "{engines} engines: {}% kept ({} of {})",
            (got / clean).mul_int(100).to_f64(),
            got.floor_int(),
            clean.floor_int()
        );
    }
}
