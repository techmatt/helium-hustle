//! 575: the tools each tier knows (docs/rulings/sim-players.md, *Tiers*) and how much of each a
//! read used, so a tier that quietly stops using one shows at the end of the next read
//! (docs/simulator.md, *A tool a tier stopped using*). A warning only: nothing gates on it.
//!
//! What a tier knows is read off the tier's own knobs, never off the spec played: a read's
//! `--knobs engines=0` is disuse, and warned of. Use is counted from the records every read keeps.

use hh_core::Fx;
use serde::{Deserialize, Serialize};

use super::{Fall, Read};
use crate::agents;

/// The tiers the rulings describe; the measuring players and the expert are none of them.
pub(super) const TIERS: [&str; 4] = ["casual", "medium", "skilled", "strong"];

/// A tool, how a read counts its use, and how little is hardly any.
struct Tool {
    name: &'static str,
    /// What the count is of, after the number: "3 built".
    unit: &'static str,
    /// The knob that is 0 in a tier's spec when the tier doesn't know the tool; none: every tier does.
    knob: Option<&'static str>,
    /// A timeline's use; `None` where the timeline gave no occasion for it.
    used: fn(&Fall) -> Option<Fx>,
    /// Less than this a timeline, over the whole read, is hardly used: under what the tiers
    /// that know it do now, and no tuning target.
    least: i64,
    /// `--lean` leaves the count empty.
    lean_empty: bool,
}

/// Timeline 1 builds the economy: ships and an ideology's ranks come from the second on.
fn after_first(f: &Fall, n: Fx) -> Option<Fx> {
    (f.end.number > 1).then_some(n)
}

/// Whether the timeline's objective builds ships of its own (659; any timeline of a player with no plan).
fn flies(f: &Fall) -> bool {
    agents::generalist::objective::objective(&f.objective).is_none_or(|o| o.flies)
}

fn count(n: u32) -> Fx {
    Fx::from_int(i64::from(n))
}

const TOOLS: &[Tool] = &[
    Tool {
        name: "Promote",
        unit: "run",
        knob: Some("promote"),
        used: |f| Some(count(f.market.promotes)),
        least: 20,
        lean_empty: true,
    },
    Tool {
        name: "Arbitrage Engines",
        unit: "built",
        knob: Some("engines"),
        used: |f| Some(count(f.spent.get("arbitrage_engine").map_or(0, |s| s.copies))),
        least: 1,
        lean_empty: false,
    },
    Tool {
        name: "ATLAS payments",
        unit: "Insight paid",
        knob: Some("appease"),
        // (Paid only for an action worth its price (601); an ask or two just before the arrival may find little new Insight to pay from.)
        // (659: an Insight timeline pays nothing.)
        used: |f| (flies(f) && f.atlas.asked >= Fx::from_int(1_000)).then_some(f.atlas.paid),
        least: 100,
        lean_empty: false,
    },
    Tool {
        name: "Dream or Theorize",
        unit: "boredom relieved",
        knob: None,
        used: |f| Some(f.science.relieved),
        least: 1_000,
        lean_empty: true,
    },
    Tool {
        name: "ships of its own",
        unit: "built",
        knob: None,
        // (659: a record timeline's objective builds none.)
        used: |f| after_first(f, count(f.ships_built)).filter(|_| flies(f)),
        least: 1,
        lean_empty: false,
    },
    Tool {
        name: "ideology",
        unit: "invested",
        knob: None,
        used: |f| after_first(f, f.end.invested.values().fold(Fx::ZERO, |a, v| a.saturating_add(*v))),
        least: 50,
        lean_empty: false,
    },
    Tool {
        name: "Warn Earth",
        unit: "alert raised",
        knob: Some("warn"),
        used: |f| after_first(f, f.warned).filter(|_| flies(f)),
        least: 100,
        lean_empty: false,
    },
    Tool {
        name: "projects",
        unit: "paid into",
        knob: Some("projects"),
        used: |f| Some(Fx::from_int(f.projects_paid.len() as i64)),
        least: 3,
        lean_empty: true,
    },
    Tool {
        name: "Cortex talents",
        unit: "points spent at once",
        knob: None,
        used: |f| Some(count(f.cortex.peak_spent)),
        least: 2,
        lean_empty: false,
    },
    Tool { name: "launches", unit: "made", knob: None, used: |f| Some(f.end.launches), least: 50, lean_empty: false },
];

/// The least science a timeline sent to Earth Tech.
const SENT: i64 = 1_000;

/// The least days a timeline an open Earth Tech track is ticked (a row a track, from content).
const TICKED_DAYS: i64 = 30;

/// The tracks whose disuse is a finding and not a fault, and why: never warned of.
const TRACK_FINDINGS: [(&str, &str); 2] = [
    (
        "industry",
        "519: Aerospace up to the Mass Driver first read stronger; on 574's careers most aren't there by timeline 3",
    ),
    ("fringe", "447: at 444's numbers its next row is always too far off to tick for (the `fringe_years` knob)"),
];

/// One tool's use over a career, or over a read once summed ([`warnings`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolUse {
    pub tier: String,
    pub tool: String,
    pub unit: String,
    pub used: Fx,
    /// What `used` must reach, the timelines' least summed, not to be warned of.
    pub least: Fx,
    /// The timelines that gave occasion for it.
    pub timelines: u32,
}

/// Whether the tier whose own spec this is knows the tool behind `knob`.
fn knows(tier_spec: &str, knob: Option<&str>) -> bool {
    knob.is_none_or(|k| !tier_spec.split([':', ',']).any(|x| x.strip_prefix(k) == Some("=0")))
}

/// What a career used of each tool its tier knows and is expected to use; empty for a player that is
/// no tier.
pub(super) fn uses(r: &Read, falls: &[Fall]) -> Vec<ToolUse> {
    let Some(spec) = r.tier.and_then(agents::tier).map(|t| t(None)) else { return Vec::new() };
    let tier = r.tier.unwrap_or_default();
    let mut out = Vec::new();
    let mut add = |name: &str, unit: &str, least: i64, by: Vec<Fx>| {
        if !by.is_empty() {
            out.push(ToolUse {
                tier: tier.into(),
                tool: name.into(),
                unit: unit.into(),
                used: by.iter().fold(Fx::ZERO, |a, v| a.saturating_add(*v)),
                least: Fx::from_int(least * by.len() as i64),
                timelines: by.len() as u32,
            });
        }
    };
    for t in TOOLS {
        if !(t.lean_empty && r.frozen.lean) && knows(&spec, t.knob) {
            add(t.name, t.unit, t.least, falls.iter().filter_map(t.used).collect());
        }
    }
    // (`--earth-tech` sends and ticks for the player.)
    if !r.frozen.lean && r.send.is_none() {
        add("science for Earth Tech", "sent", SENT, falls.iter().map(|f| f.science.sent).collect());
        let tracks = hh_core::content::content().earth_tech_tracks.iter();
        for t in tracks.filter(|t| TRACK_FINDINGS.iter().all(|x| x.0 != t.id)) {
            let open = falls.iter().filter(|f| f.earth_tech.tracks.iter().any(|x| x.0 == t.id));
            let days = open.map(|f| count(f.earth_tech.ticked.get(&t.id).copied().unwrap_or(0))).collect();
            add(&format!("the {} track", t.name), "days ticked", TICKED_DAYS, days);
        }
    }
    out
}

/// The lines a read ends with: a line for each tool its careers together never used, or hardly.
/// Empty when all is well. (`scripts/farm_pair.py`'s `unused` says the same of `--json` files.)
pub fn warnings<'a>(careers: impl IntoIterator<Item = &'a [ToolUse]>) -> String {
    let mut all: Vec<ToolUse> = Vec::new();
    for u in careers.into_iter().flatten() {
        match all.iter_mut().find(|a| a.tier == u.tier && a.tool == u.tool) {
            Some(a) => {
                a.used = a.used.saturating_add(u.used);
                a.least = a.least.saturating_add(u.least);
                a.timelines += u.timelines;
            }
            None => all.push(u.clone()),
        }
    }
    all.iter().filter(|u| u.used < u.least).map(line).collect()
}

fn line(u: &ToolUse) -> String {
    let how = if u.used == Fx::ZERO { "never used" } else { "hardly used" };
    let n = u.used.ceil_int();
    let s = if u.timelines == 1 { "" } else { "s" };
    format!("warning: {} {how} by {}: {n} {} in {} timeline{s}\n", u.tool, u.tier, u.unit, u.timelines)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(name: &str) -> &'static Tool {
        TOOLS.iter().find(|t| t.name == name).unwrap()
    }

    /// The table's knobs are real ones, on unless a spec says 0, and tell the tiers apart as the rulings do.
    #[test]
    fn the_tiers_knobs_say_what_each_knows() {
        for k in TOOLS.iter().filter_map(|t| t.knob) {
            assert!(agents::generalist::KNOBS.contains(&k), "{k}");
        }
        for (id, _) in TRACK_FINDINGS {
            assert!(hh_core::content::content().earth_tech_tracks.iter().any(|t| t.id == id), "{id}");
        }
        let knows = |tier: &str, name: &str| super::knows(&agents::tier(tier).unwrap()(None), tool(name).knob);
        for name in ["Promote", "Arbitrage Engines", "ATLAS payments"] {
            assert!(!knows("casual", name) && knows("medium", name) && knows("skilled", name), "{name}");
        }
        for tier in TIERS {
            assert!(knows(tier, "projects"), "{tier}");
        }
    }

    /// A line for a tool never used or hardly used over the whole read, none for one used on some seeds enough.
    #[test]
    fn a_read_names_what_it_never_or_hardly_used() {
        let u = |tool: &str, used: i64, least: i64| ToolUse {
            tier: "skilled".into(),
            tool: tool.into(),
            unit: "built".into(),
            used: Fx::from_int(used),
            least: Fx::from_int(least),
            timelines: 3,
        };
        let a = [u("Arbitrage Engines", 0, 3), u("ships", 0, 3), u("launches", 1, 9)];
        let b = [u("Arbitrage Engines", 0, 3), u("ships", 6, 3), u("launches", 1, 9)];
        assert_eq!(
            warnings([&a[..], &b[..]]),
            "warning: Arbitrage Engines never used by skilled: 0 built in 6 timelines\n\
             warning: launches hardly used by skilled: 2 built in 6 timelines\n"
        );
        assert_eq!(warnings([&b[1..2]]), "");
    }
}
