//! The view's breakdown part: each resource's flows by source for the last day
//! and the rolling average, and who went short of it, with display labels.

use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

use super::numbers::capitalize;
use super::{names, Text};
use crate::content::content;
use crate::fx::Fx;
use crate::modules::{economy, ideology, programs};
use crate::rules::Rules;
use crate::state::{Flow, GameState, Op, Short};

/// One source's line in a resource's breakdown: the last day's flows and the
/// rolling average's.
#[derive(Debug, Clone, Serialize)]
pub struct FlowRow {
    /// The state's source key (`building:<id>`, `program:<n>`, `cap`, ...).
    pub source: String,
    pub label: String,
    pub produced: Fx,
    pub consumed: Fx,
    pub avg_produced: Fx,
    pub avg_consumed: Fx,
    /// (604) Energy's users: it is one of the rows paid in the order they are listed in, programs
    /// first, then buildings by the pay order (`economy::pay_position`).
    pub in_pay_order: bool,
}

/// Who ran short the last day, and of what (`state::Short`, labeled).
#[derive(Debug, Clone, Serialize)]
pub struct ShortView {
    pub source: String,
    pub label: String,
    pub resource: String,
    pub need: Fx,
    pub had: Fx,
    /// The fraction it ran at (0: not at all).
    pub ran: Fx,
    /// (340, 345) The resource's storage cap when `need` is over it (waiting never meets
    /// it: the row's "cap N" note); `None` otherwise.
    pub cap: Option<Fx>,
}

/// A resource's breakdown: its sources and sinks (sources first, each side
/// largest first, Earth Tech's send last; `cap` is what the clamp cut), and who went short of it. (604) Energy's
/// programs and buildings come last, in the order they are paid, one that got none too.
#[derive(Debug, Clone, Serialize)]
pub struct BreakdownView {
    pub resource: Text,
    pub rows: Vec<FlowRow>,
    pub shorts: Vec<ShortView>,
    /// (515) The faction rank moving what is made of it, already counted in `rows`: none at
    /// rank 0, for a resource of no axis, or while nothing brings any in.
    pub rank: Option<RankNote>,
    /// (577) The overclocks that raised what buildings made or used of it on the last day,
    /// already counted in `rows`.
    pub overclocks: Vec<OverclockNote>,
}

/// An overclock behind a resource's last day: `label` its command's name, `value` its
/// multiplier (`programs::overclock_factor_played`); `used`: on what the buildings used as a
/// material, otherwise on what they made.
#[derive(Debug, Clone, Serialize)]
pub struct OverclockNote {
    pub label: String,
    pub value: Fx,
    pub used: bool,
}

/// `resource`'s [`OverclockNote`]s: a category's with a building of it in the last day's flows.
fn overclock_notes(r: &Rules, g: &GameState, resource: &str, rows: &[FlowRow]) -> Vec<OverclockNote> {
    let mut out = Vec::new();
    let targets: BTreeSet<&str> = g.run.overclocks.iter().map(|o| o.target.as_str()).collect();
    for target in targets {
        let value = programs::overclock_factor_played(r, g, target);
        let flowed = |of: fn(&FlowRow) -> Fx| {
            rows.iter().filter(|x| of(x) > Fx::ZERO).any(|x| {
                let building = x.source.strip_prefix("building:").and_then(|id| content().building(id));
                building.is_some_and(|b| b.category == target)
            })
        };
        let mut note = |used: bool| out.push(OverclockNote { label: super::overclock_name(target), value, used });
        if flowed(|x| x.produced) {
            note(false);
        }
        if economy::overclock_raises_upkeep(resource) && flowed(|x| x.consumed) {
            note(true);
        }
    }
    out
}

/// The rank behind a resource's output: `label` "Rationalist rank 5", `value` its multiplier
/// (`ideology::output_factor`).
#[derive(Debug, Clone, Serialize)]
pub struct RankNote {
    pub label: String,
    pub value: Fx,
}

fn rank_note(r: &Rules, g: &GameState, resource: &str, rows: &[FlowRow]) -> Option<RankNote> {
    let axis = ideology::output_axis(resource)?;
    let rank = ideology::rank(r, g, axis);
    let made = rows
        .iter()
        .any(|x| (x.produced > Fx::ZERO || x.avg_produced > Fx::ZERO) && takes_rank(r, g, resource, &x.source));
    (rank != 0 && made)
        .then(|| RankNote { label: super::stock::rank_label(axis, rank), value: ideology::output_factor_at(r, rank) })
}

/// (516) Whether what `source` made of `resource` took the rank: what buildings, projects, the
/// Scout Study, the Cortex (its Insight is flat) and a program's commands make. Not a Buy command's,
/// nor a grant or a refund. The flows don't say which line made a program's part, so it is read
/// from the lines the program holds now: no rank only if they buy the resource and none that is
/// open makes it.
fn takes_rank(r: &Rules, g: &GameState, resource: &str, source: &str) -> bool {
    let mut parts = source.split(':');
    match (parts.next(), parts.next()) {
        (Some("building" | "project" | crate::modules::earth_tech::SCOUT_STUDY), _) => true,
        (Some("cortex"), _) => resource != crate::modules::cortex::INSIGHT,
        (Some("program"), Some(n)) => {
            use crate::modules::programs;
            let entries = n.parse().ok().and_then(|n: usize| g.run.programs.get(n)).map(|p| &p.entries);
            let gives = |buys: bool| {
                entries.into_iter().flatten().any(|e| {
                    // `buy GOOD`: what the variable held as the line ran isn't kept, so it counts.
                    if buys && programs::variables::names_things(e) {
                        return matches!(&e.op, Op::Command { command, .. } if command == "buy");
                    }
                    e.command_id().and_then(|id| content().command(id)).is_some_and(|c| {
                        c.buys() == buys
                            && (buys || programs::thing_locked(r, g, e).is_none())
                            && programs::flows(r, g, c).1.contains_key(resource)
                    })
                })
            };
            gives(false) || !gives(true)
        }
        _ => false,
    }
}

/// A breakdown source's display label.
pub(super) fn source_label(g: &GameState, source: &str) -> String {
    let names = names();
    let mut parts = source.split(':');
    match (parts.next(), parts.next(), parts.next()) {
        (Some("building" | "command" | "project"), Some(id), _) => names.get(id).copied().unwrap_or(id).to_string(),
        (Some("program"), Some(n), line) => {
            let n: usize = n.parse().unwrap_or(0);
            match line.and_then(|l| l.parse::<usize>().ok()) {
                Some(l) => {
                    let entry = g.run.programs.get(n).and_then(|p| p.entries.get(l));
                    let what = match entry.map(|e| &e.op) {
                        // 487: a target that is a variable by its name ("Buy GOOD").
                        Some(_) if entry.is_some_and(crate::modules::programs::variables::names_things) => {
                            capitalize(&entry.map(crate::program_text::entry_text).unwrap_or_default())
                        }
                        // 351: a grouped command by its target's row ("Buy Ice").
                        Some(Op::Command { .. }) => {
                            let id = entry.and_then(|e| e.command_id()).unwrap_or_default();
                            names.get(id).copied().unwrap_or(id).to_string()
                        }
                        Some(Op::Build { building, .. }) => {
                            format!("Build {}", names.get(building.as_str()).copied().unwrap_or(building))
                        }
                        Some(Op::BuyLand { .. }) => "Buy Land".to_string(),
                        // 493: a verb's line as written ("Research basic blueprints").
                        Some(Op::Act { .. }) => {
                            capitalize(&entry.map(crate::program_text::entry_text).unwrap_or_default())
                        }
                        _ => String::new(),
                    };
                    format!("Program {}, line {}: {}", crate::state::slot_letter(n as u32), l + 1, what)
                }
                None => format!("Program {}", crate::state::slot_letter(n as u32)),
            }
        }
        (Some(k), _, _) => match k {
            "pads" => "Pad loading",
            "launch" => "Launches",
            crate::modules::shipments::FULL_LAUNCH_SOURCE => "Full pad launches",
            "buy" => "Buildings bought",
            "sell" => "Buildings sold",
            "land" => "Land bought",
            "research" => "Research",
            "projects" => "Projects",
            "growth" => "Daily growth",
            "cap" => "At cap, lost",
            // An event's grant (292: it showed as a raw "event").
            "event" => "Events",
            // 392: Earth Tech's daily send, out of Science; and (606) into Earth Tech.
            crate::modules::earth_tech::FUNNEL_SOURCE => "Sent to Earth Tech",
            crate::modules::earth_tech::SCIENCE_SOURCE => "Science sent",
            // The Cortex talents' science, credits and Insight a day (`cortex::day`; read raw before 392).
            "cortex" => "Cortex talents",
            // (397) ATLAS's Grid disruption, the science from studying scouts, the Mass Driver's
            // cargo and pulse.
            crate::modules::adversaries::ATLAS => "ATLAS",
            crate::modules::earth_tech::SCOUT_STUDY => "Scout study",
            crate::modules::shipments::MASS_DRIVER => "Mass Driver",
            // (398) ATLAS's share of new Insight (`atlas::pay`), as the funnel's for Science.
            crate::modules::atlas::PAID_SOURCE => "Paid to ATLAS",
            // (666) CIPHER's ransoms.
            crate::modules::cipher::RANSOM_SOURCE => "Paid to CIPHER",
            // (594) What his Land tax took of the credits earned (`income::produce`).
            crate::modules::atlas::TAX_SOURCE => super::stock::LAND_TAX,
            crate::cheat::CHEAT_SOURCE => "Cheat Fountain",
            other => other,
        }
        .to_string(),
        _ => source.to_string(),
    }
}

pub(super) fn short_view(r: &Rules, g: &GameState, source: &str, s: &Short) -> ShortView {
    ShortView {
        source: source.to_string(),
        label: source_label(g, source),
        resource: s.resource.clone(),
        need: s.need,
        had: s.had,
        ran: s.ran,
        cap: economy::cap(r, g, &s.resource).filter(|c| s.need > *c),
    }
}

/// (604) A user's place in the order Energy is paid in: programs by slot, then the buildings whose
/// upkeep it is. None for any other source or resource.
fn pay_place(resource: &str, source: &str) -> Option<(bool, usize, usize)> {
    if resource != economy::ENERGY {
        return None;
    }
    match source.split_once(':')? {
        ("program", n) => Some((false, n.parse().ok()?, 0)),
        ("building", id) => {
            let uses = content().building(id)?.upkeep.contains_key(resource);
            economy::pay_position(id).filter(|_| uses).map(|(row, place)| (true, row, place))
        }
        _ => None,
    }
}

/// Every resource with a flow (the last day's or the average's) or a shortfall.
pub(super) fn breakdown(r: &Rules, g: &GameState) -> Vec<BreakdownView> {
    let (today, avg) = (&g.run.today.flows, &g.run.flow_average);
    content()
        .resources
        .iter()
        .filter_map(|res| {
            let mut sources: Vec<&String> =
                today.get(&res.id).into_iter().chain(avg.get(&res.id)).flat_map(|m| m.keys()).collect();
            // Who got none of it still has a place in the pay order: a program by its slot, whatever
            // the line short.
            let short_of = g.run.today.shorts.iter().filter(|(_, s)| s.resource == res.id);
            let source_of =
                |k: &String| k.match_indices(':').nth(1).map_or(k.as_str(), |(end, _)| &k[..end]).to_string();
            let short_of: Vec<String> = short_of.map(|(k, _)| source_of(k)).collect();
            sources.extend(short_of.iter().filter(|k| pay_place(&res.id, k).is_some()));
            sources.sort();
            sources.dedup();
            let get = |m: &BTreeMap<String, BTreeMap<String, Flow>>, s: &String| {
                m.get(&res.id).and_then(|x| x.get(s)).copied().unwrap_or_default()
            };
            let mut rows: Vec<FlowRow> = sources
                .into_iter()
                .map(|s| {
                    let (d, a) = (get(today, s), get(avg, s));
                    FlowRow {
                        source: s.clone(),
                        label: source_label(g, s),
                        produced: d.produced,
                        consumed: d.consumed,
                        avg_produced: a.produced,
                        avg_consumed: a.consumed,
                        in_pay_order: false,
                    }
                })
                .collect();
            // Who is paid in order: by the last day, or by the average if it neither moved any
            // that day nor ran short.
            let place = |r: &FlowRow| {
                let moved = r.produced != Fx::ZERO || r.consumed != Fx::ZERO || short_of.contains(&r.source);
                let user = if moved { r.produced <= r.consumed } else { r.avg_produced <= r.avg_consumed };
                pay_place(&res.id, &r.source).filter(|_| user)
            };
            // Sources (net in) first, then sinks, each largest first, Earth Tech's send after every
            // other (606: it gets what they leave); then who is paid in order.
            rows.sort_by_key(|r| {
                let net = (r.produced - r.consumed, r.avg_produced - r.avg_consumed);
                let sink = net.0 <= Fx::ZERO && net.1 <= Fx::ZERO;
                let last = r.source == crate::modules::earth_tech::FUNNEL_SOURCE;
                (place(r), sink, last, std::cmp::Reverse((net.0.max(-net.0), net.1.max(-net.1))))
            });
            for r in &mut rows {
                r.in_pay_order = place(r).is_some();
            }
            let shorts: Vec<ShortView> = g
                .run
                .today
                .shorts
                .iter()
                .filter(|(_, s)| s.resource == res.id)
                .map(|(k, s)| short_view(r, g, k, s))
                .collect();
            (!rows.is_empty() || !shorts.is_empty()).then(|| {
                let rank = rank_note(r, g, &res.id, &rows);
                let overclocks = overclock_notes(r, g, &res.id, &rows);
                BreakdownView { resource: &res.id, rows, shorts, rank, overclocks }
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::source_label;

    /// (397) Every bare source key the engine records a flow under has a label: one without
    /// reads raw in a breakdown (`cortex` until 392; `achievements`, `atlas`, `scout_study`
    /// and `mass_driver` until 397). A new `produce`, `consume` or `track` source adds its
    /// key here and its label above. Whatever the scripted game recorded has one too.
    #[test]
    fn every_bare_flow_source_has_a_label() {
        let r = crate::tests::rules();
        let g = r.new_game(1);
        let bare = [
            "pads",
            "launch",
            crate::modules::shipments::FULL_LAUNCH_SOURCE,
            "buy",
            "sell",
            "land",
            "research",
            "projects",
            "growth",
            "cap",
            "event",
            "cortex",
            crate::modules::earth_tech::FUNNEL_SOURCE,
            crate::modules::earth_tech::SCIENCE_SOURCE,
            crate::modules::adversaries::ATLAS,
            crate::modules::earth_tech::SCOUT_STUDY,
            crate::modules::shipments::MASS_DRIVER,
            crate::modules::atlas::PAID_SOURCE,
            crate::modules::atlas::TAX_SOURCE,
            crate::modules::cipher::RANSOM_SOURCE,
            crate::cheat::CHEAT_SOURCE,
        ];
        for key in bare {
            assert_ne!(source_label(&g, key), key, "no label for the flow source {key:?}");
        }
        for g in crate::tests::script_game() {
            for key in g.run.today.flows.values().flat_map(|by| by.keys()) {
                assert_ne!(&source_label(g, key), key, "no label for the flow source {key:?}");
            }
        }
    }
}
