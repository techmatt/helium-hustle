//! `hh-sim market` (528): what a steady seller's launches pay, for tuning prices, demand and the
//! speculators. It plays the market's own rules a day at a time in the tick's order (the day's
//! leavers, demand, Promotes, launches, the countdown and its wave: docs/rules/day.md) through
//! the engine's functions, and nothing else: no boredom, building or purchase, and launches are
//! the run's only credits. Beside each game it plays the same one with no speculators, so the
//! share of launch pay kept is theirs alone.

use std::fmt::Write as _;

use hh_core::modules::{demand, economy, income, shipments, speculators};
use hh_core::state::{Holding, TimelineEnd};
use hh_core::{Config, Fx, GameState, Rules};

use crate::{experiment, list, load_config, number, usage, Fail, BASELINE};

pub const USAGE: &str = "\
usage: hh-sim market [--goods he3,circuits] [--launches N,.. --days D | --rate R,.. [--days D]]
                     [--engines N,..] [--promotes N,..] [--credit-factor X,..]
                     [--batch N,..] [--hold-at X,..]
                     [--set module.key=value]... [--config F] [--seeds N]
  what a steady seller's launches pay: a row for each combination of the lists
  --goods          the goods sold, the full launches taken in turn over them (default he3)
  --launches       full launches in all, spread evenly over --days (default 46)
  --rate           or full launches a day
  --days           the days played, one run (default 2395)
  --engines        working Arbitrage Engines (default 0)
  --promotes       Promotes of each good a day, whole (default 0)
  --credit-factor  the credit record's multiplier, 1 or more (default 1)
  --batch          due launches wait until N are, then N go on one day (default 1)
  --hold-at        a batch waits for the demand of its first good to be X or more (default 0)
  --set            a config value changed, as compare's (repeats)
  --seeds          markets averaged over (default 20)";

/// One combination.
struct Seller<'a> {
    goods: &'a [String],
    /// Full launches a day.
    rate: f64,
    days: u64,
    engines: u32,
    promotes: u32,
    factor: Fx,
    batch: u64,
    hold_at: Fx,
}

/// What a combination's games made, averaged over the seeds.
struct Paid {
    credits: f64,
    launches: f64,
    /// Mean demand over the days and the goods sold, and at the launches.
    demand: f64,
    at_launch: f64,
    /// The most launches waiting at once, averaged over the markets: the pads a hold ties up.
    waiting: f64,
}

/// An ended timeline whose credit record multiplies credits by `factor` (`timeline::credit_term`
/// solved for its credits): none for 1.
fn record(r: &Rules, factor: Fx) -> Result<Option<TimelineEnd>, String> {
    let p = r.config.module("timeline").expect("Rules::new needs it");
    let (scale, power) = (p.fx("record_credit_scale"), p.fx("record_credit_power"));
    if factor == Fx::ONE {
        return Ok(None);
    }
    if factor < Fx::ONE || power == Fx::ZERO {
        return Err(format!("--credit-factor {factor}: the credit record gives 1 or more"));
    }
    let credits_base = hh_core::math::pow_frac(factor, Fx::ONE / power)
        .and_then(|x| (x - Fx::ONE).checked_mul(scale))
        .ok_or_else(|| format!("--credit-factor {factor}: more credits than a timeline can hold"))?;
    Ok(Some(TimelineEnd { number: 1, credits_base, ..TimelineEnd::default() }))
}

fn play(r: &Rules, s: &Seller, seeds: u64) -> Result<Paid, String> {
    let past = record(r, s.factor)?;
    let mut paid = Paid { credits: 0.0, launches: 0.0, demand: 0.0, at_launch: 0.0, waiting: 0.0 };
    for seed in 1..=seeds {
        let mut g: GameState = r.new_game(seed);
        g.saga.history = std::sync::Arc::new(past.iter().cloned().collect());
        g.run.buildings.insert("arbitrage_engine".into(), Holding::starting(s.engines));
        // Its launches are the market's alone, never counted (627): a career past its first wave.
        g.career.seen_events.insert("speculators_arrive".into());
        let cargo = shipments::pad_capacity(r, &g);
        let start = g.run.stats.credits_earned;
        let (mut sold, mut waiting) = (0u64, 0u64);
        for day in 1..=s.days {
            g.run.day = day;
            speculators::day(r, &mut g);
            demand::update(r, &mut g);
            for good in s.goods {
                for _ in 0..s.promotes {
                    demand::promote(r, &mut g, good);
                }
                paid.demand += g.run.markets[good].demand.to_f64();
            }
            // Spread evenly; a whole number of launches lands on the last day.
            let due = (day as f64 * s.rate + 1e-9).floor() as u64;
            waiting = waiting.max(due - sold);
            let mut going = 0;
            while sold < due {
                let good = &s.goods[sold as usize % s.goods.len()];
                // (A batch begun is sold whole, whatever each launch takes off demand.)
                if going == 0 {
                    if due - sold < s.batch || shipments::demand_at_launch(&g, good) < s.hold_at {
                        break;
                    }
                    going = s.batch;
                }
                going -= 1;
                paid.at_launch += shipments::demand_at_launch(&g, good).to_f64();
                let pay = shipments::pay(r, &g, good, cargo);
                let got = pay * income::credit_factor(r, &g);
                income::produce(r, &mut g, "launch", economy::CREDITS, pay);
                demand::on_launch(r, &mut g, good, got);
                sold += 1;
            }
            speculators::waves(r, &mut g);
        }
        paid.credits += (g.run.stats.credits_earned - start).to_f64();
        paid.launches += sold as f64;
        paid.waiting += waiting as f64;
    }
    let n = seeds as f64;
    paid.at_launch /= paid.launches.max(1.0);
    paid.credits /= n;
    paid.launches /= n;
    paid.waiting /= n;
    paid.demand /= n * s.days as f64 * s.goods.len() as f64;
    Ok(paid)
}

pub fn run(args: &[String]) -> Result<String, Fail> {
    let (mut goods, mut launches, mut rates) = (vec!["he3".to_string()], None, None);
    let (mut engines, mut promotes, mut factors) = (vec![0u32], vec![0u32], vec![Fx::ONE]);
    let (mut batches, mut holds) = (vec![1u32], vec![Fx::ZERO]);
    let (mut days, mut seeds, mut config, mut set) = (2395u64, 20u64, BASELINE.to_string(), Vec::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "help" || a == "--help" {
            return Ok(USAGE.to_string());
        }
        let v = it.next().ok_or_else(|| Fail::Usage(format!("market: {a} needs a value\n{USAGE}")))?;
        let whole = |v: &str| -> Result<Vec<u32>, Fail> {
            list(v)
                .iter()
                .map(|x| x.parse().map_err(|_| Fail::Usage(format!("{a}: not a whole number: {x}"))))
                .collect()
        };
        match a.as_str() {
            "--goods" => goods = list(v),
            "--launches" => launches = Some(whole(v)?),
            "--rate" => {
                let xs: Result<Vec<f64>, Fail> = list(v)
                    .iter()
                    .map(|x| {
                        x.parse::<f64>()
                            .ok()
                            .filter(|x| (0.0..=1000.0).contains(x))
                            .ok_or_else(|| Fail::Usage(format!("--rate: not launches a day: {x}")))
                    })
                    .collect();
                rates = Some(xs?);
            }
            "--days" => days = number(a, v)?,
            "--engines" => engines = whole(v)?,
            "--promotes" => promotes = whole(v)?,
            "--credit-factor" => {
                let xs: Result<Vec<Fx>, Fail> =
                    list(v).iter().map(|x| Fx::parse(x).map_err(|e| Fail::Usage(format!("{a} {x}: {e}")))).collect();
                factors = xs?;
            }
            "--batch" => batches = whole(v)?,
            "--hold-at" => {
                let xs: Result<Vec<Fx>, Fail> =
                    list(v).iter().map(|x| Fx::parse(x).map_err(|e| Fail::Usage(format!("{a} {x}: {e}")))).collect();
                holds = xs?;
            }
            "--set" => set.push(v.clone()),
            "--config" => config = v.clone(),
            "--seeds" => seeds = number(a, v)?,
            _ => return usage(format!("market: unknown option {a:?}\n{USAGE}")),
        }
    }
    if launches.is_some() && rates.is_some() {
        return usage("market: --launches or --rate, not both");
    }
    if days == 0 || seeds == 0 || batches.contains(&0) {
        return usage("market: --days, --seeds and --batch are at least 1");
    }
    let base: Config = experiment::apply_set(&load_config(&config)?, &set).map_err(Fail::Input)?;
    let r = Rules::new(&base).map_err(Fail::Input)?;
    // The same game with a crowd that never comes: the price of a speculator out of reach.
    let never = "speculators.credits_per_speculator=1000000000".to_string();
    let none = experiment::apply_set(&base, &[never]).and_then(|c| Rules::new(&c)).map_err(Fail::Input)?;
    let sold = shipments::goods(&r);
    if goods.is_empty() {
        return usage("market: --goods names no good");
    }
    if let Some(bad) = goods.iter().find(|x| !sold.contains(x)) {
        return usage(format!("market: no good {bad:?} (one of {})", sold.join(", ")));
    }
    let rates = rates
        .unwrap_or_else(|| launches.unwrap_or_else(|| vec![46]).iter().map(|&n| f64::from(n) / days as f64).collect());
    let mut t = String::new();
    let _ = writeln!(
        t,
        "Full launches of {} over {days} days, the mean of {seeds} markets{}\n",
        goods.join(", "),
        if set.is_empty() { String::new() } else { format!(" ({})", set.join(", ")) }
    );
    t.push_str("| Launches | Engines | Promotes a day | Credit factor | Credits | With no speculators | Kept | Mean demand | At launch | Batch | Hold at | Most waiting |\n");
    t.push_str("|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|\n");
    let mut ways: Vec<(Fx, u64, Fx)> = Vec::new();
    for &factor in &factors {
        for &batch in &batches {
            ways.extend(holds.iter().map(|&hold_at| (factor, u64::from(batch), hold_at)));
        }
    }
    for &rate in &rates {
        for &engines in &engines {
            for &promotes in &promotes {
                for &(factor, batch, hold_at) in &ways {
                    let s = Seller { goods: &goods, rate, days, engines, promotes, factor, batch, hold_at };
                    let got = play(&r, &s, seeds).map_err(Fail::Input)?;
                    let clean = play(&none, &s, seeds).map_err(Fail::Input)?;
                    let kept = if clean.credits > 0.0 {
                        format!("{:.1}%", 100.0 * got.credits / clean.credits)
                    } else {
                        "-".into()
                    };
                    let _ = writeln!(
                        t,
                        "| {:.0} | {engines} | {promotes} | ×{:.2} | {:.0} | {:.0} | {kept} | {:.3} | {:.3} | {batch} | {hold_at} | {:.1} |",
                        got.launches,
                        factor.to_f64(),
                        got.credits,
                        clean.credits,
                        got.demand,
                        got.at_launch,
                        got.waiting
                    );
                }
            }
        }
    }
    Ok(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tests run in the crate's folder.
    fn args(s: &str) -> Vec<String> {
        format!("{s} --config ../../configs/baseline.json").split_whitespace().map(String::from).collect()
    }

    /// The table's figures: a column of each row.
    fn column(t: &str, i: usize) -> Vec<f64> {
        t.lines()
            .filter(|l| l.starts_with("| ") && !l.starts_with("| Launches"))
            .map(|l| l.split('|').nth(i + 1).unwrap().trim().trim_matches(['%', '×']).parse().unwrap())
            .collect()
    }

    #[test]
    fn a_row_for_each_combination_and_the_speculators_share_from_the_rules() {
        let t = run(&args("--launches 46,20 --days 800 --engines 0,4 --credit-factor 1,1.25 --seeds 2")).unwrap();
        assert_eq!(column(&t, 0), [46.0, 46.0, 46.0, 46.0, 20.0, 20.0, 20.0, 20.0], "{t}");
        let (credits, clean, kept) = (column(&t, 4), column(&t, 5), column(&t, 6));
        assert!((clean[1] / clean[0] - 1.25).abs() < 0.001, "the record's factor on every credit: {t}");
        assert!(kept[2] >= kept[0] && kept.iter().all(|k| *k <= 100.0), "engines keep more: {t}");
        // No speculator can land: everything is kept.
        let free = run(&args("--launches 46 --days 800 --seeds 2 --set speculators.wave_min=1000000")).unwrap();
        assert_eq!(column(&free, 6), [100.0], "{free}");
        assert!((column(&free, 4)[0] - clean[0]).abs() <= 1.0 && credits[0] < clean[0], "{t}{free}");
        // Two goods share the launches, and a rate gives the same count.
        let two = run(&args("--goods he3,circuits --rate 0.05 --days 800 --seeds 1")).unwrap();
        assert_eq!(column(&two, 0), [40.0]);
        for bad in ["--goods ice", "--credit-factor 0.5", "--launches 4 --rate 1", "--sett x"] {
            assert!(run(&args(bad)).is_err(), "{bad}");
        }
    }
}
