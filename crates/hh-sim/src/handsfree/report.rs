//! A hands-free career's report and the read's mean line (split from `handsfree.rs`, 397).

use super::*;

pub(super) fn join<T: std::fmt::Display>(xs: impl IntoIterator<Item = T>) -> String {
    let v: Vec<String> = xs.into_iter().map(|x| x.to_string()).collect();
    if v.is_empty() {
        "-".into()
    } else {
        v.join("+")
    }
}

/// What a fleet of these ship types cost in ship points (the battle config's `cost`).
fn fleet_cost(kinds: &[String]) -> Fx {
    let cfg = &hh_core::battle::shipped().cfg;
    kinds.iter().fold(Fx::ZERO, |s, k| s + cfg.ship(k).map_or(Fx::ZERO, |x| x.class.cost))
}

/// One career's report. `set` is `None` for `--reference` (the generalist's own play: no
/// hand-over, no programs' length). `timed`: the career's wall time on its first line (the
/// farm's records leave it out: no two machines reproduce it).
pub fn report(r: &Rules, c: &Played, set: Option<&Set>, quiet: bool, timed: bool) -> String {
    let mut t = String::new();
    if !quiet {
        let wall = if timed { format!(", {:.1}s", c.wall_s) } else { String::new() };
        let handed = match (c.start, set.is_some()) {
            (Some((tick, tl)), true) => {
                format!("hand-over at tick {tick} (timeline {tl}), granted [{}]", c.granted.join(", "))
            }
            (Some((tick, tl)), false) => format!(
                "no hand-over (the generalist plays on), granted [{}] at tick {tick} (timeline {tl})",
                c.granted.join(", ")
            ),
            (None, _) => "no hand-over (the generalist plays on)".to_string(),
        };
        // Open, not bought: under the new start Metaprogramming is granted at the hand-over.
        let _ = writeln!(
            t,
            "seed {}: {} ticks{wall}; {handed}; Metaprogramming open {}",
            c.seed,
            c.ticks,
            c.meta.map_or("never".to_string(), |(tl, run)| format!("from timeline {tl}, run {run}"))
        );
        if c.table && !c.runs.is_empty() {
            let _ = writeln!(t, "{ROW_HEAD}");
        }
        for l in &c.runs {
            let _ = writeln!(t, "  {l}");
        }
        // 328: what the set earned, for the achievement programs' reads.
        let _ = writeln!(
            t,
            "  achievements: {}",
            if c.achievements.is_empty() { "none".to_string() } else { c.achievements.join(", ") }
        );
        // 440: each entry the set is for, when it was earned or that it wasn't.
        let targets: Vec<String> = set
            .into_iter()
            .flat_map(Set::targets)
            .map(|id| {
                let earned = c.achievements.iter().find(|a| a.split(' ').next() == Some(id));
                let held = c.held.iter().any(|h| h == id);
                earned.cloned().unwrap_or_else(|| format!("{id} {}", if held { "held already" } else { "not earned" }))
            })
            .collect();
        if !targets.is_empty() {
            let _ = writeln!(t, "  targets: {}", targets.join(", "));
        }
        if !c.bests.is_empty() {
            let _ = writeln!(t, "  bests: {}", c.bests.join(", "));
        }
        for (f, sp) in c.falls.iter().zip(&c.specialty) {
            let e = &f.end;
            let ranks = rank_letters(&f.ranks, false);
            let waves: Vec<String> = e
                .battles
                .iter()
                .map(|w| {
                    let summary = hh_core::view::battle_summary(r, w);
                    let ratio = summary.ratio;
                    // The production-side levers as it began: alert fill, yards, ship tech.
                    let lv = w.levers.as_ref().map_or(String::new(), |l| {
                        let p = |x: Fx| x.round_to(Fx::from_f64(0.01));
                        format!(" (fill {} yards x{} tech x{})", p(l.alert_fill), p(l.shipyard), p(l.ship_tech))
                    });
                    // The ships that met it still alive after it (331: Iron Wall's measure).
                    // And Earth's strength as it began (339: what the last wave's damage carried in).
                    let kept = format!(
                        " kept {}/{} str {}",
                        w.ships_left,
                        w.start.ships.len(),
                        summary.earth.strength.round_to(Fx::ONE).floor_int()
                    );
                    format!("w{} {} x{}{kept}{lv}", w.wave, w.outcome, ratio.round_to(Fx::from_f64(0.01)))
                })
                .collect();
            let _ = writeln!(
                t,
                "t{:<2} {} {}-{} runs {:<2} | tabs {} | cortex {} | funnel {} focus {} | records: credits x{}, ranks {}, ET {}, Insight {} | rows {} | fleet {} ships str {} intel {} cost {} own {} | {} | done {}",
                e.number,
                e.outcome,
                f.from_year,
                e.year,
                f.runs,
                join(&sp.tabs),
                join(&sp.cortex),
                join(&sp.funnel),
                join(&sp.focus),
                f.credit_mult.round_to(Fx::from_f64(0.001)),
                ranks.join(" "),
                sp.et_record.floor_int(),
                sp.insight_record.floor_int(),
                join(f.earth_tech.tracks.iter().map(|(id, n, _, _)| format!("{}{n}", &id[..2]))),
                e.fleet.len(),
                e.fleet_strength.floor_int(),
                e.intel_rank,
                // What the fleet that met wave 1 cost in ship points.
                e.battles
                    .first()
                    .map_or(Fx::ZERO, |w| fleet_cost(&w.start.ships))
                    .floor_int(),
                own_ships(e),
                if waves.is_empty() { "no wave".to_string() } else { waves.join(", ") },
                join(f.done.iter().map(|(id, y)| format!("{id} {y}")))
            );
            // 340: the timeline's ship-project funding, and its launches.
            let launches = f.launches.last().map_or(0, |l| l.1);
            let _ = writeln!(t, "    ships t{}: {} | launches {launches}", e.number, f.ship_funding.line());
        }
    }
    // The growth table (296): a line per timeline, kept under --quiet. Fleet strength at the
    // arrival, the most talent points earned, the records after the fall in order (credit
    // multiplier, ideology ranks, Earth Tech, Insight), credits a run, wave 1's ratio.
    let _ = writeln!(
        t,
        "seed {} tl | fleet | points | credits x | ranks | ET rec | Insight rec | credits/run | wave 1",
        c.seed
    );
    let mut per_run = Vec::new();
    for (f, sp) in c.falls.iter().zip(&c.specialty) {
        let e = &f.end;
        let ranks = rank_letters(&f.ranks, true);
        let cpr = e.credits_earned.floor_int() / i64::from(f.runs.max(1));
        if e.number > 1 {
            per_run.push(cpr);
        }
        let w1 = e
            .battles
            .iter()
            .find(|w| w.wave == 1)
            .map_or("-".to_string(), |w| format!("x{:.2}", hh_core::view::battle_summary(r, w).ratio.to_f64()));
        let _ = writeln!(
            t,
            "seed {} t{:<2} | {:>4} | {:>2} | x{:.3} | {} | {} | {} | {} | {w1}",
            c.seed,
            e.number,
            e.fleet_strength.floor_int(),
            sp.points,
            f.credit_mult.to_f64(),
            if ranks.is_empty() { "-".to_string() } else { ranks.join(" ") },
            sp.et_record.floor_int(),
            sp.insight_record.floor_int(),
            cpr
        );
    }
    let score = match c.won() {
        Some(n) => format!("won in timeline {n}"),
        None => {
            let best = c.falls.iter().map(|f| f.end.battles.len()).max().unwrap_or(0);
            format!("none won in {} timelines (best: wave {best} reached)", c.falls.len())
        }
    };
    // The measure short of a win: waves won, the best ratio any wave met, and wave 1's mean.
    let fights: Vec<(u32, u32, Fx, bool)> = c
        .falls
        .iter()
        .flat_map(|f| f.end.battles.iter().map(move |w| (f.end.number, w.wave, w, w.outcome == "won")))
        .map(|(tl, wave, w, won)| (tl, wave, hh_core::view::battle_summary(r, w).ratio, won))
        .collect();
    let won = fights.iter().filter(|x| x.3).count();
    let best = fights.iter().max_by_key(|x| x.2).map(|x| format!("x{:.2} (t{} w{})", x.2.to_f64(), x.0, x.1));
    let w1: Vec<Fx> = fights.iter().filter(|x| x.1 == 1).map(|x| x.2).collect();
    let mean =
        if w1.is_empty() { Fx::ZERO } else { w1.iter().fold(Fx::ZERO, |a, x| a + *x) / Fx::from_int(w1.len() as i64) };
    let strength: Vec<String> = c.falls.iter().map(|f| f.end.fleet_strength.floor_int().to_string()).collect();
    // Timeline 1 is mostly Act 1's generalist: the means start at timeline 2.
    let later: Vec<i64> =
        c.falls.iter().filter(|f| f.end.number > 1).map(|f| f.end.fleet_strength.floor_int()).collect();
    let avg = |v: &[i64]| if v.is_empty() { 0 } else { v.iter().sum::<i64>() / v.len() as i64 };
    let _ = writeln!(
        t,
        "seed {} waves won {won} of {}; best ratio {}; mean wave-1 ratio x{:.2}; fleet strength by timeline {}; mean fleet (t2 on) {}; mean credits a run (t2 on) {}",
        c.seed,
        fights.len(),
        best.unwrap_or("-".into()),
        mean.to_f64(),
        strength.join(" "),
        avg(&later),
        avg(&per_run)
    );
    let _ = writeln!(t, "seed {} score: {score}; {}", c.seed, length_text(set));
    t
}

/// The programs' length as the score lines give it: every program's statement lines.
pub(super) fn length_text(set: Option<&Set>) -> String {
    match set {
        Some(set) => {
            let lens: Vec<String> = set.programs.iter().map(|p| format!("{} {}", p.name, p.lines)).collect();
            format!("length {} lines ({})", set.length(), lens.join(", "))
        }
        None => "the generalist (no programs)".to_string(),
    }
}

/// A read's mean-score line (more than one seed), as `run` prints it and the farm's table
/// (`farm.rs`) after the same careers.
pub fn mean_line(scores: &[u32], cap: u32, length: &str) -> String {
    let mean = scores.iter().map(|&s| f64::from(s)).sum::<f64>() / scores.len() as f64;
    format!("mean score {mean:.2} over {} seeds (a career with no win counts {cap}); {length}\n", scores.len())
}
