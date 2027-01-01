//! A career's text report.

use super::*;

/// A career's text report. `timed`: its wall time on the first line (the farm's records
/// leave it out: no two machines reproduce it).
pub fn text(r: &Read, c: &Career, timed: bool) -> String {
    let (player, max_ticks, send) = (&r.player, r.max_ticks, &r.send);
    let mut t = String::new();
    let wall = if timed { format!(", {:.1}s", c.wall_s) } else { String::new() };
    let _ = writeln!(t, "seed {} player {} ({}): {} ticks{wall}", c.seed, player, c.agent, c.ticks);
    match c.year_2140 {
        Some((tick, n)) => {
            let _ = writeln!(t, "the calendar reached 2140 (the forum's year) at tick {tick}, timeline {n}");
        }
        None => {
            let _ = writeln!(t, "the calendar never reached 2140");
        }
    }
    for f in &c.falls {
        let e = &f.end;
        let inv: Vec<String> = e.invested.iter().map(|(a, v)| format!("{a} {}", v.floor_int())).collect();
        let _ = writeln!(
            t,
            "timeline {}: {}-{} ({}), {} runs, {} ticks, {} credits earned, invested [{}], {} ships built",
            e.number,
            f.from_year,
            e.year,
            e.outcome,
            f.runs,
            f.ticks,
            e.credits_earned.floor_int(),
            inv.join(", "),
            f.ships_built
        );
        if !f.objective.is_empty() {
            let full = f.alert_full.map_or("never full".to_string(), |y| format!("full in {y}"));
            let _ = writeln!(
                t,
                "  plan: {} as {}; alert bar {full}, {} of it from Warn Earth",
                f.objective,
                f.ideology,
                f.warned.floor_int()
            );
        }
        for b in &f.battles {
            let _ = writeln!(
                t,
                "  arrival wave {} ({}): {}, {} of {} ships left, {} ticks, fingerprint {}",
                b.wave, b.year, b.outcome, b.ships_left, b.ships_start, b.ticks, b.fingerprint
            );
        }
        // The scouts (225): each one's wave, type, year come, outcome and years it lasted.
        let scouts: Vec<String> = e
            .scouts
            .iter()
            .map(|s| {
                let years = Fx::from_int((s.left - s.arrived) as i64) / Fx::from_int(f.days_per_year);
                let came = f.start_year + (s.arrived as i64) / f.days_per_year;
                format!(
                    "#{} w{} {} {came} {} {}y",
                    s.number,
                    s.wave,
                    s.kind,
                    s.outcome,
                    years.round_to(Fx::from_f64(0.1))
                )
            })
            .collect();
        let _ = writeln!(
            t,
            "  scouts: {} ({}); intel rank {} (x{}); fleet {} ships at the arrival, strength {}",
            e.scouts.len(),
            scouts.join(", "),
            e.intel_rank,
            e.swarm_strength,
            // The fleet that met the arrival (wave 1's), or the end's when none was fought.
            e.fleet.len(),
            e.fleet_strength.floor_int()
        );
        let _ = writeln!(t, "  ship funding: {}", f.ship_funding.line());
        // 307: the fleet by who made it (player_fleet.rs), each run's land owned at
        // three quarters through, and ATLAS.
        let fl = &f.fleet;
        let land: Vec<String> = f.runs_land.iter().map(|r| r.at_three_quarters.floor_int().to_string()).collect();
        let _ = writeln!(
            t,
            "  fleet {:.1}: the player's own ships {:.1}, Earth's yards {:.1}, launches and Drydocks {:.1} (ship tech x{:.2}); land at 3/4 of each run [{}]; ATLAS {}, {} actions, paid {:.0} of {:.0} asked, Insight gained {:.0}",
            fl.strength.to_f64(),
            fl.own_strength.to_f64(),
            fl.yards_strength.to_f64(),
            fl.added_strength.to_f64(),
            fl.ship_tech.to_f64(),
            land.join(", "),
            f.atlas.noticed.map_or("never noticed".to_string(), |d| format!("noticed day {d}")),
            f.atlas.acted,
            f.atlas.paid.to_f64(),
            f.atlas.asked.to_f64(),
            f.atlas.insight_gained.to_f64()
        );
        // (601) His actions by kind: paid or not, with what the player reckoned they cost against their price.
        for (kind, sides) in &f.atlas.choices {
            for (what, c) in ["paid", "unpaid"].iter().zip(sides).filter(|(_, c)| c.actions > 0) {
                let mean = |x: Fx| x.to_f64() / f64::from(c.actions);
                let _ = writeln!(
                    t,
                    "    {kind}: {} {what}, {:.0} of {:.0} Insight; each reckoned at {:.0} credits against a price of {:.0}",
                    c.actions,
                    c.paid.to_f64(),
                    c.asked.to_f64(),
                    mean(c.cost),
                    mean(c.price)
                );
            }
        }
        // Earth Tech at the arrival (237): rows reached of each open track.
        let et: Vec<String> =
            f.earth_tech.tracks.iter().map(|(id, n, of, p)| format!("{id} {n}/{of} ({} pts)", p.floor_int())).collect();
        let _ = writeln!(
            t,
            "  earth tech: {}; {}",
            et.join(", "),
            if f.earth_tech.intervened {
                "the player intervened (funnel, a tick or Proving Grounds)"
            } else {
                "passive alone"
            }
        );
        if let Some(want) = send.as_ref().map(|s| s.pg).filter(|&n| f.earth_tech.proving_grounds_peak < n) {
            // 248: the knob drops refused buys; a shortfall all timeline is a read's caveat.
            let _ = writeln!(
                t,
                "  --earth-tech: at most {} of {want} Proving Grounds this timeline (its Charter or the build refused)",
                f.earth_tech.proving_grounds_peak
            );
        }
        // Earth's own science is the tracks' points less what the player sent (246: does
        // the player triple it?), and control (Focus's share) at the same tick.
        let total = f.earth_tech.tracks.iter().fold(Fx::ZERO, |a, (_, _, _, p)| a.saturating_add(*p));
        let own = total - f.earth_tech.made;
        let _ = writeln!(
            t,
            "  earth tech made {} of {} in all: x{} Earth's own; control {}% (at most {}% in the timeline)",
            f.earth_tech.made.floor_int(),
            total.floor_int(),
            if own > Fx::ZERO { (total / own).round_to(Fx::from_f64(0.01)) } else { Fx::ZERO },
            (f.earth_tech.control * Fx::from_int(100)).round_to(Fx::from_f64(0.01)),
            (f.earth_tech.control_peak * Fx::from_int(100)).round_to(Fx::from_f64(0.01))
        );
        let ranks: Vec<String> = f.ranks.iter().map(|(a, r)| format!("{a} {r}")).collect();
        let _ = writeln!(t, "  records after: credits x{}, ranks [{}]", f.credit_mult, ranks.join(", "));
        // (345) Where each record comes from: its timeline, waves won there and wave bonus.
        let sources: Vec<String> = f
            .records
            .iter()
            .filter(|x| x.timeline > 0)
            .map(|x| format!("{} {} (t{}, {} waves, x{})", x.name, x.value.floor_int(), x.timeline, x.waves, x.bonus))
            .collect();
        if !sources.is_empty() {
            let _ = writeln!(t, "  record sources: {}", sources.join(", "));
        }
        let x = &f.cortex;
        let _ = writeln!(
            t,
            "  cortex: Insight {} made, at most {} points spent; retirements with a setup: {} kept it and the Insight, {} didn't; after the fall: setup {}, Insight {} (due {})",
            e.insight,
            x.peak_spent,
            x.retirements_kept,
            x.retirements_lost,
            if x.wiped { "wiped" } else { "kept" },
            x.start_insight,
            x.carry_due
        );
        // The quests of Act 2 on (chain and side, by their beat in content: 317) and the
        // tracked projects, by year (258).
        let late = |id: &str| {
            hh_core::content::content().events.iter().any(|e| {
                e.id == id
                    && (e.is_chain() || e.is_side())
                    && e.beat.as_deref().and_then(|b| b.split('.').next()?.parse::<u32>().ok()).is_some_and(|a| a >= 2)
            })
        };
        let done: Vec<String> = f
            .done
            .iter()
            .filter(|(id, _)| late(id) || id.starts_with("project:"))
            .map(|(id, y)| format!("{id} {y}"))
            .collect();
        let _ = writeln!(t, "  done: {}", if done.is_empty() { "none".to_string() } else { done.join(", ") });
        // 299: the timeline's launches as each Act 2 quest completed, and at its end.
        let launches: Vec<String> =
            f.launches.iter().filter(|(q, _)| late(q) || q == "end").map(|(q, n)| format!("{q} {n}")).collect();
        if !launches.is_empty() {
            let _ = writeln!(t, "  launches at: {}", launches.join(", "));
        }
    }
    if let Some(x) = &c.stopped {
        let _ = writeln!(t, "fell short: {} (max ticks {max_ticks})", x.line());
    }
    // 282: achievement entries by when they were earned (timeline 0: Act 1).
    let earned: Vec<String> = c
        .achievements
        .iter()
        .map(|e| match e.year {
            Some(y) => format!("{} t{} r{} {y}", e.id, e.timeline, e.run),
            None => format!("{} act1 r{} d{}", e.id, e.run, e.day),
        })
        .collect();
    let _ = writeln!(t, "achievements: {}", if earned.is_empty() { "none".to_string() } else { earned.join(", ") });
    for a in &hh_core::content::content().achievements {
        let by: Vec<String> = c
            .bests
            .iter()
            .filter(|(x, _, _)| *x == a.id)
            .map(|(_, tl, v)| format!("t{tl} {}", v.round_to(Fx::from_f64(0.01))))
            .collect();
        if !by.is_empty() {
            let _ = writeln!(t, "  best {}: {}", a.id, by.join(", "));
        }
    }
    t
}
