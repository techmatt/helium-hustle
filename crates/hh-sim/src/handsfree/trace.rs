//! A run as text for `--trace` and `--trace-table`.

use std::collections::BTreeMap;

use hh_core::{Fx, Rules};

/// A fall's ideology ranks in letter form (`N3`: the axis's initial, upper case, and its
/// rank), axes at rank 0 left out when `skip_zero`.
pub(super) fn rank_letters(ranks: &BTreeMap<String, i64>, skip_zero: bool) -> Vec<String> {
    ranks
        .iter()
        .filter(|(_, k)| !skip_zero || **k != 0)
        .map(|(a, k)| format!("{}{k}", a.chars().next().unwrap_or('?').to_ascii_uppercase()))
        .collect()
}

/// A run as it stands (`--trace`): its timeline, number and day, credits and science on hand,
/// credits earned, science made this run, Earth Tech made (the timeline's total, then the run's
/// own funnel output), the buildings owned and the projects done.
pub(super) fn run_line(r: &Rules, g: &hh_core::GameState) -> String {
    let tl = g.saga.timeline.as_ref();
    let mut owned: Vec<String> =
        g.run.buildings.iter().filter(|(_, h)| h.owned > 0).map(|(id, h)| format!("{id} {}", h.owned)).collect();
    owned.sort();
    format!(
        "t{} run {} day {} (calendar day {}): credits {} (earned {}), science {} (made {}), ET made {} (run {}), research {}, boredom {}, energy {}, regolith {}, He-3 {}, N rank {} (score {}), alert {}%, launches {} (run's shipments {}), ships {}, rows in{}+sp{}, processors {}, Insight {}, talents {}, AEGIS paid {} | {}",
        tl.map_or(0, |t| t.number),
        g.career.run_number,
        g.run.day,
        tl.map_or(0, |t| t.day),
        g.amount("credits").floor_int(),
        g.run.stats.credits_earned.floor_int(),
        g.amount("science").floor_int(),
        g.run.stats.produced.get("science").map_or(0, |x| x.floor_int()),
        tl.map_or(0, |t| t.earth_tech_made.floor_int()),
        g.run.stats.produced.get("earth_tech_points").map_or(0, |x| x.floor_int()),
        g.run.research.iter().map(|x| x.as_str()).collect::<Vec<_>>().join("+"),
        g.amount("boredom").floor_int(),
        g.amount("energy").floor_int(),
        g.amount("regolith").floor_int(),
        g.amount("he3").floor_int(),
        hh_core::modules::ideology::rank(r, g, "nationalist"),
        hh_core::modules::ideology::score(g, "nationalist").floor_int(),
        tl.map_or(0, |t| (hh_core::modules::scouts::fill(r, &t.swarm) * Fx::from_int(100)).floor_int()),
        tl.map_or(0, |t| t.launches.floor_int()),
        g.run.stats.shipments,
        tl.map_or(0, |t| t.swarm.ships.len()),
        hh_core::modules::earth_tech::rows_reached(g, "industry"),
        hh_core::modules::earth_tech::rows_reached(g, "space"),
        g.amount("processors").floor_int(),
        g.amount("insight").floor_int(),
        hh_core::modules::cortex::spent(&g.career.cortex),
        aegis_paid(g),
        owned.join(", ")
    )
}

/// (345) `--trace-table`'s header, and a run as one short row: timeline, run and day, credits
/// earned, Earth Tech made (the timeline's, then the run's), the Nationalist rank, alert,
/// launches (the timeline's) and shipments (the run's), ships, the Industry and Aerospace
/// rows, Insight.
pub const ROW_HEAD: &str =
    "  t  run   day   earned   ET tl/run      N  alert  launches  shipments  ships  rows in+sp  Insight";

pub(super) fn run_row(r: &Rules, g: &hh_core::GameState) -> String {
    let tl = g.saga.timeline.as_ref();
    format!(
        "{:>3} {:>4} {:>5} {:>8} {:>7}/{:<6} {:>2} {:>5}% {:>9} {:>10} {:>6} {:>7}+{:<3} {:>8}",
        tl.map_or(0, |t| t.number),
        g.career.run_number,
        g.run.day,
        g.run.stats.credits_earned.floor_int(),
        tl.map_or(0, |t| t.earth_tech_made.floor_int()),
        g.run.stats.produced.get("earth_tech_points").map_or(0, |x| x.floor_int()),
        hh_core::modules::ideology::rank(r, g, "nationalist"),
        tl.map_or(0, |t| (hh_core::modules::scouts::fill(r, &t.swarm) * Fx::from_int(100)).floor_int()),
        tl.map_or(0, |t| t.launches.floor_int()),
        g.run.stats.shipments,
        tl.map_or(0, |t| t.swarm.ships.len()),
        hh_core::modules::earth_tech::rows_reached(g, "industry"),
        hh_core::modules::earth_tech::rows_reached(g, "space"),
        g.amount("insight").floor_int(),
    )
}

/// AEGIS's progress, each cost paid so far (`-` when nothing is paid or it is done).
fn aegis_paid(g: &hh_core::GameState) -> String {
    let c = hh_core::content::content();
    let Some(p) = c.project("aegis") else { return "-".into() };
    if hh_core::modules::projects::completed(g, "aegis") {
        return "done".into();
    }
    match hh_core::modules::projects::progress(g, p) {
        Some(m) if !m.is_empty() => {
            m.iter().map(|(k, v)| format!("{k} {}", v.floor_int())).collect::<Vec<_>>().join(" ")
        }
        _ => "-".into(),
    }
}
