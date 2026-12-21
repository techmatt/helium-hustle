//! The generalist's special cases for this game (Matt, 2026-12-03; 221): the one place
//! its code names content. Each row is a thing a skilled idle-game player would pick up
//! in a first session that the general rules (`generalist.rs`) don't see, with its why.
//! Short and readable on purpose: a row is added when a read shows the general rules
//! missing something, and removed when the rules change under it.

/// One special case.
pub enum Case {
    /// Keep at least `at_least` of `res` on hand, bought with its buy command while
    /// nothing makes it.
    Stock { res: &'static str, at_least: i64, why: &'static str },
    /// Once a pad is owned, own a maker of `res` (and so its inputs' makers, by the
    /// bottleneck rule), ahead of the bit of everything.
    MakeOnceShipping { res: &'static str, why: &'static str },
    /// Never buy `building` for the bit of everything (it may still fix a bottleneck or
    /// be a quest's ask).
    Skip { building: &'static str, why: &'static str },
    /// Never buy `building`, not even as a bottleneck's or an energy maker (248).
    Never { building: &'static str, why: &'static str },
    /// Research `id` next once the objective's own research is done (or there is none),
    /// ahead of cheaper ones: from science made, bought only when it is cheap. The open rows
    /// are taken in content order, not this table's (222: table order played worse).
    Research { id: &'static str, why: &'static str },
    /// Fund project `id` from what is past the target's needs whenever it is open, ahead of
    /// the main objective (its credits ahead of any building's); a rank's Fund waits for it.
    Project { id: &'static str, why: &'static str },
    /// A timeline project rebuilt in each later timeline, in Act 2 only (Earth Tech open): it
    /// takes a ship's place when worth as much with the `telescope` knob on (326; off by
    /// default since 366, then never funded), never pulled ahead in Act 1,
    /// where it may be the objective (325).
    Rebuild { id: &'static str, why: &'static str },
    /// While the objective is a project, run `command` as the credit command, ahead of a
    /// dearer-looking one, once it is open and its inputs are made (their makers bought for
    /// every processor, by the bottleneck rule).
    Earner { command: &'static str, why: &'static str },
    /// A named behavior `generalist.rs` switches on ([`Rule`]), copied from the expert.
    Rule { rule: Rule, why: &'static str },
    /// Once `command` is open, the main program runs it on `share` percent of its steps.
    Introspect { command: &'static str, share: i64, why: &'static str },
    /// Spend free talent points along `path`, in order: the first node not at full rank
    /// gets the next point (a split socket its first part).
    Cortex { path: &'static [&'static str], why: &'static str },
    /// Earth Tech's "Pick one" `upgrade`: take `part` (272; else the first part).
    Pick { upgrade: &'static str, part: &'static str, why: &'static str },
    /// Earth Tech: tick the track of row `upgrade` until it is reached, rows in table order,
    /// ahead of the nearest next row (272).
    TrackFirst { upgrade: &'static str, why: &'static str },
    /// Own `upto` of `building` once it is open, ahead of the bit of everything (not under a
    /// project, 297).
    Build { building: &'static str, upto: u32, why: &'static str },
}

/// The behaviors a [`Case::Rule`] row switches on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rule {
    /// While the objective is a rank or a project, no export line: the processors earn.
    NoExportForRankOrProject,
}

/// The table.
pub const CASES: &[Case] = &[
    Case::MakeOnceShipping { res: "propellant", why: "every launch burns propellant, which no building's upkeep shows: get it made early" },
    Case::Stock { res: "ice", at_least: 16, why: "a Fabricator or an Electrolysis asks for ice before anything makes it: buy 16 early" },
    Case::Skip { building: "microwave_receiver", why: "dear and only useful with its Buy Power command, which the generalist never runs" },
    Case::Skip { building: "arbitrage_engine", why: "not for the bit of everything: bought by its own rule, when what it wins back from the speculators pays it back (310)" },
    Case::Skip { building: "fuel_cell", why: "eats propellant, every launch's fuel: not for the bit of everything (248: bought for its energy it starved shipping), only as energy's maker when cheapest per unit with its propellant priced (277)" },
    Case::Research { id: "recreation_dome_blueprints", why: "the Recreation Dome raises the boredom cap, so a run lasts long enough for a rank" },
    Case::Project { id: "blueprint_archive", why: "the expert's run 1: blueprints kept across retirements, so a rank run opens on labs and Fund at once" },
    Case::Rebuild { id: "deep_space_telescope", why: "325: while it stands Earth's alert level rises every day, so each year earlier it stands is more warships at the arrival; with the `telescope` knob (326; `telescope=6`; off by default since 366, whose rush puts the credits in ships) it takes a ship's place once its worth a credit (its Alert as Earth's warships by the arrival, its science ×1.1 as credits) is at least the best class's: at 326's rate that is every timeline, early" },
    Case::Earner { command: "run_simulations", why: "the expert's credits: no boredom a step where Sell Cloud Compute adds some, so a run lasts and earns far longer; its ice from extractors" },
    Case::Research { id: "propellant_synthesis", why: "opens the Ice Extractor, Run Simulations' ice; shown from the start of every run once the career has seen the propellant discovery (401), bought each run" },
    Case::Research { id: "liquid_cooling", why: "opens Run Simulations, the table's earner" },
    Case::Rule { rule: Rule::NoExportForRankOrProject, why: "Act 1's rank and Telescope runs sell compute and never ship: a pad, its goods' makers, fuel and land cost more than they pay back in one run (310: Act 2 ships under every aim, its command credits fading with the run's)" },
    Case::Introspect { command: "introspect", share: 33, why: "Insight is kept across retirements and earns talent points: about a third of the earning steps (4 beside the earner's 10), the rest still earn. 326's read (seeds 4819-4842, 8 timelines): a third against a quarter brought the first mothership fall a timeline sooner and Deep Thought in 21 careers of 24 (was 1)" },
    Case::Cortex { path: &["logic-root", "logistics-head", "serenity-cap", "rhetoric-income", "rhetoric-prices", "rhetoric-ranks#1", "rhetoric-x", "rhetoric-decay", "rhetoric-cloud", "rhetoric-fund", "rhetoric-promote", "logic-rational", "logic-introspect#0", "logic-science", "logic-simulate", "logic-x", "logic-research", "logic-contrib", "logic-memory", "logistics-steady", "logistics-gather", "logistics-power#0", "logistics-stock#1", "logistics-overclock", "logistics-buy", "logistics-x", "logistics-pads", "logistics-titanium", "serenity-humanist", "serenity-dream", "serenity-calm#0", "serenity-retire", "serenity-introspect", "serenity-x", "serenity-sleep#0", "serenity-attention", "vigilance-nationalist", "vigilance-attention", "vigilance-profile", "vigilance-intel", "vigilance-x", "vigilance-titanium", "vigilance-concern", "vigilance-fund", "bridge-serenity-logistics", "bridge-logistics-logic", "bridge-logic-rhetoric", "bridge-rhetoric-vigilance", "bridge-vigilance-serenity"], why: "first the three single points 296's one-talent read rated highest (logic-root's processors and science, logistics-head's goods at each run start, serenity-cap's boredom cap); then Rhetoric (its credits a day and sale prices), Logic, Logistics, Serenity and Vigilance, each whole sector in turn (a split's part after `#`), the bridges last; a Grand Theorem whenever its Axioms are free. 266's search of five sector orders (3 seeds, 3 timelines): Rhetoric first made about twice the Earth Tech in timeline 3, fleet strength level" },
    Case::Pick { upgrade: "electrochemistry", part: "electrochemistry_credits", why: "credits +5% at once, where the Fuel Cell Array eats propellant the generalist keeps for launches (its Skip row)" },
    Case::Pick { upgrade: "meditation_garden_tech", part: "meditation_garden_build", why: "the Garden adds to every Dream's relief, the generalist's Act 2 boredom tool, where Fund −10% saves little on a rank's few Funds" },
    Case::Pick { upgrade: "fringe_first", part: "fringe_dividends", why: "credits +10% at once, where the Fringe Institute is a global project the generalist never funds" },
    Case::Pick { upgrade: "industry_cooling", part: "superconductive_data_center_tech", why: "processors are the earner's seats: 3 a Data Center, where Ice Extractors +25% saves a few credits of ice a day" },
    Case::Pick { upgrade: "space_launch", part: "heavy_lift", why: "a Load fills twice the cargo, so fewer program steps load the pads; Batteries cover the Mass Driver's full pulse" },
    Case::TrackFirst { upgrade: "fringe_first", why: "Fringe grows only from what is sent, and its first row (credits +10%) is the cheapest row in the grid" },
    Case::TrackFirst { upgrade: "artificial_cognition_tech", why: "opens Artificial Cognition, the quest's project, whose completion opens the Cortex" },
    Case::TrackFirst { upgrade: "mass_driver_tech", why: "opens the Mass Driver, an outlet for goods with no pad, propellant or Load" },
    Case::TrackFirst { upgrade: "total_mobilization", why: "Industry to its capstone, then Aerospace to AEGIS: 296's winning set focuses those two, and every timeline that completed AEGIS won (timeline 1 only since 330: from `INDUSTRY_FROM` on Industry alone is ticked)" },
    Case::TrackFirst { upgrade: "aegis_program", why: "see the row above" },
    Case::Project { id: "aegis", why: "the supership AEGIS, Aerospace's last row's project: in 296's read every timeline that completed it won its battle" },
    Case::Build { building: "proving_grounds", upto: 12, why: "Earth Tech's own maker in Act 2 (2 a day each): 296's winning set made 10-15x the generalist's Earth Tech from them, where the bit of everything, judging by credits, never buys one" },
];

/// The `cells` knob's pick (433): at Electrochemistry the Fuel Cell Array, in place of the
/// table's credits (its `Pick` row). 386's finding: with that row no player ever owns one.
pub fn cells_pick(upgrade: &str) -> Option<&'static str> {
    (upgrade == "electrochemistry").then_some("fuel_cell_array_tech")
}

/// The `ifs` knob's project (433): Conditional Logic, which opens `if` and `while` lines for
/// the career.
pub fn logic_project() -> Option<&'static str> {
    Some("conditional_logic")
}

/// The stocks the table keeps: (resource, at least).
pub fn stocks() -> impl Iterator<Item = (&'static str, i64)> {
    CASES.iter().filter_map(|c| match c {
        Case::Stock { res, at_least, .. } => Some((*res, *at_least)),
        _ => None,
    })
}

/// The resources to make once shipping.
pub fn make_once_shipping() -> impl Iterator<Item = &'static str> {
    CASES.iter().filter_map(|c| match c {
        Case::MakeOnceShipping { res, .. } => Some(*res),
        _ => None,
    })
}

/// The research the table buys early.
pub fn research() -> impl Iterator<Item = &'static str> {
    CASES.iter().filter_map(|c| match c {
        Case::Research { id, .. } => Some(*id),
        _ => None,
    })
}

/// The projects the table funds first, in table order (not the [`Case::Rebuild`] rows: those
/// take a ship's place, [`rebuilds`]).
pub fn projects() -> impl Iterator<Item = &'static str> {
    CASES.iter().filter_map(|c| match c {
        Case::Project { id, .. } => Some(*id),
        _ => None,
    })
}

/// The [`Case::Rebuild`] rows, in table order.
pub fn rebuilds() -> impl Iterator<Item = &'static str> {
    CASES.iter().filter_map(|c| match c {
        Case::Rebuild { id, .. } => Some(*id),
        _ => None,
    })
}

/// Whether project `id` is a [`Case::Rebuild`] row.
pub fn is_rebuild(id: &str) -> bool {
    CASES.iter().any(|c| matches!(c, Case::Rebuild { id: x, .. } if *x == id))
}

/// The credit commands the table prefers, first first.
pub fn earners() -> impl Iterator<Item = &'static str> {
    CASES.iter().filter_map(|c| match c {
        Case::Earner { command, .. } => Some(*command),
        _ => None,
    })
}

/// Whether the table switches `rule` on.
pub fn rule(rule: Rule) -> bool {
    CASES.iter().any(|c| matches!(c, Case::Rule { rule: r, .. } if *r == rule))
}

/// The command the main program introspects with, and its share of the steps.
pub fn introspect() -> Option<(&'static str, i64)> {
    CASES.iter().find_map(|c| match c {
        Case::Introspect { command, share, .. } => Some((*command, *share)),
        _ => None,
    })
}

/// The order free talent points go in.
pub fn cortex_path() -> &'static [&'static str] {
    CASES
        .iter()
        .find_map(|c| match c {
            Case::Cortex { path, .. } => Some(*path),
            _ => None,
        })
        .unwrap_or(&[])
}

/// The part the table takes for Earth Tech's "Pick one" `upgrade`, if it names one.
pub fn pick(upgrade: &str) -> Option<&'static str> {
    CASES.iter().find_map(|c| match c {
        Case::Pick { upgrade: u, part, .. } if *u == upgrade => Some(*part),
        _ => None,
    })
}

/// The Earth Tech rows the table reaches first, in order.
pub fn track_first() -> impl Iterator<Item = &'static str> {
    CASES.iter().filter_map(|c| match c {
        Case::TrackFirst { upgrade, .. } => Some(*upgrade),
        _ => None,
    })
}

/// The buildings the table owns a count of: (building, up to).
pub fn builds() -> impl Iterator<Item = (&'static str, u32)> {
    CASES.iter().filter_map(|c| match c {
        Case::Build { building, upto, .. } => Some((*building, *upto)),
        _ => None,
    })
}

/// Whether the bit of everything skips `building`.
pub fn skipped(building: &str) -> bool {
    never(building) || CASES.iter().any(|c| matches!(c, Case::Skip { building: b, .. } if *b == building))
}

/// Whether the generalist never buys `building` (a [`Case::Never`] row, or the `bar` knob's).
pub fn never(building: &str) -> bool {
    BARRED.with(|x| x.get() == Some(building))
        || CASES.iter().any(|c| matches!(c, Case::Never { building: b, .. } if *b == building))
}

thread_local! {
    /// The `bar` knob's building (277: a read's A/B, buying against barring), set by the
    /// player at each look; a career plays on one thread.
    static BARRED: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}

/// Sets the building the `bar` knob bars (none: `None`).
pub fn set_barred(building: Option<&'static str>) {
    BARRED.with(|x| x.set(building));
}

/// The table as text, a row a line (`hh-sim agents`, docs/generalist.md).
pub fn table() -> String {
    CASES
        .iter()
        .map(|c| match c {
            Case::Stock { res, at_least, why } => format!("stock {res} >= {at_least}: {why}"),
            Case::MakeOnceShipping { res, why } => format!("make {res} once shipping: {why}"),
            Case::Skip { building, why } => format!("skip {building}: {why}"),
            Case::Never { building, why } => format!("never buy {building}: {why}"),
            Case::Research { id, why } => format!("research {id} early: {why}"),
            Case::Project { id, why } => format!("fund {id} first: {why}"),
            Case::Rebuild { id, why } => format!("rebuild {id} in Act 2: {why}"),
            Case::Earner { command, why } => format!("earn by {command}: {why}"),
            Case::Rule { rule, why } => format!("rule {rule:?}: {why}"),
            Case::Introspect { command, share, why } => {
                format!("run {command} for {share}% of the earning steps (rounded down): {why}")
            }
            Case::Cortex { path, why } => format!("cortex points along {}: {why}", path.join(", ")),
            Case::Pick { upgrade, part, why } => format!("pick {part} at {upgrade}: {why}"),
            Case::TrackFirst { upgrade, why } => format!("reach {upgrade} first: {why}"),
            Case::Build { building, upto, why } => format!("own {upto} {building}: {why}"),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    /// Every id the table names is content's: a renamed row shows here, not as a silent
    /// no-op.
    #[test]
    fn every_case_names_content() {
        let c = hh_core::content::content();
        for case in super::CASES {
            match case {
                super::Case::Stock { res, .. } | super::Case::MakeOnceShipping { res, .. } => {
                    assert!(c.resources.iter().any(|r| r.id == *res), "{res}")
                }
                super::Case::Skip { building, .. }
                | super::Case::Never { building, .. }
                | super::Case::Build { building, .. } => {
                    assert!(c.building(building).is_some(), "{building}")
                }
                super::Case::Research { id, .. } => assert!(c.research.iter().any(|r| r.id == *id), "{id}"),
                super::Case::Project { id, .. } | super::Case::Rebuild { id, .. } => {
                    assert!(c.projects.iter().any(|p| p.id == *id), "{id}")
                }
                super::Case::Earner { command, .. } => assert!(c.command(command).is_some(), "{command}"),
                super::Case::Rule { .. } => {}
                super::Case::Introspect { command, .. } => assert!(c.command(command).is_some(), "{command}"),
                super::Case::Cortex { path, .. } => {
                    assert!(path.iter().all(|n| c.cortex.node(n.split('#').next().unwrap()).is_some()), "{path:?}")
                }
                super::Case::Pick { upgrade, part, .. } => assert!(
                    c.earth_tech.iter().any(|t| t.id == *upgrade && t.parts.iter().flatten().any(|p| p.id == *part)),
                    "{upgrade}/{part}"
                ),
                super::Case::TrackFirst { upgrade, .. } => {
                    assert!(c.earth_tech.iter().any(|t| t.id == *upgrade), "{upgrade}")
                }
            }
        }
    }
}
