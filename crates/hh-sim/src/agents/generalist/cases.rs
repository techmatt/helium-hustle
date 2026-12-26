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
    /// Research `id` next once the objective's own research is done (or there is none),
    /// ahead of cheaper ones: from science made, bought only when it is cheap. The open rows
    /// are taken in content order, not this table's (222: table order played worse).
    Research { id: &'static str, why: &'static str },
    /// Act 2 (the `grow` rule, 484): once a run has launched, research `id` next, in table order,
    /// its science bought.
    Grow { id: &'static str, why: &'static str },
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
    /// Spend free talent points along `path`, in order: the first node it can take gets the
    /// next point (`node#k`: a split's part k); past it, the tree's own order, bridges last.
    /// `simple`: the order of the tiers that know less (the `simple_talents` knob), else skilled's.
    Cortex { simple: bool, path: &'static [&'static str], why: &'static str },
    /// Earth Tech's "Pick one" `upgrade`: take `part` (272; else the first part).
    Pick { upgrade: &'static str, part: &'static str, why: &'static str },
    /// Earth Tech: tick the track of row `upgrade` until it is reached, rows in table order,
    /// ahead of the nearest next row (272).
    TrackFirst { upgrade: &'static str, why: &'static str },
    /// Earth Tech: from timeline 2 only the track of row `upgrade` is ticked until it is
    /// reached (484; not a player with the simple ship rule).
    YardsFirst { upgrade: &'static str, why: &'static str },
    /// Own `upto` of `building` once it is open, ahead of the bit of everything (not under a
    /// project, 297; under the growth rule at most `pg_run`, 484).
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
    Case::Skip { building: "microwave_receiver", why: "dear and only useful with its Buy Power command: not for the bit of everything, bought by the growth rule when goods wait on energy (484)" },
    Case::Skip { building: "arbitrage_engine", why: "not for the bit of everything: bought by its own rule, when what it wins back from the speculators pays it back (310)" },
    Case::Skip { building: "fuel_cell", why: "eats propellant, every launch's fuel: not for the bit of everything (248: bought for its energy it starved shipping), only as energy's maker when cheapest per unit with its propellant priced (277)" },
    Case::Research { id: "recreation_dome_blueprints", why: "the Recreation Dome raises the boredom cap, so a run lasts long enough for a rank" },
    Case::Grow { id: "panel_efficiency", why: "every Solar Panel owned makes 7 energy, not 6, and energy is what an Act 2 run is short of: its science costs two panels' price" },
    Case::Grow { id: "regolith_processing", why: "half as much regolith again from the Excavators owned, whose sixth copy costs more than the science" },
    Case::Grow { id: "dream_protocols", why: "a Dream a day holds a run's boredom level for its last thousand days, where a retirement costs 8 years with nobody playing" },
    Case::Grow { id: "precision_lithography", why: "half as many Circuit Boards again, the good that pays most" },
    Case::Grow { id: "shipping_efficiency", why: "7 cargo a Load, not 5: a launch's loading takes 14 less energy, and energy is what launches wait on" },
    Case::Grow { id: "rapid_cycling", why: "launches pay 20% more, once Aerospace opens it" },
    Case::Grow { id: "momentum_tether", why: "half the propellant a launch, once Aerospace opens it" },
    Case::Project { id: "blueprint_archive", why: "the expert's run 1: blueprints kept across retirements, so a rank run opens on labs and Fund at once" },
    Case::Rebuild { id: "deep_space_telescope", why: "325: while it stands Earth's alert level rises every day, so each year earlier it stands is more warships at the arrival; with the `telescope` knob (326; `telescope=6`; off by default since 366: its credits do more in ships) it takes a ship's place once its worth a credit (its Alert as Earth's warships by the arrival, its science ×1.1 as credits) is at least the best class's: at 326's rate that is every timeline, early" },
    Case::Earner { command: "run_simulations", why: "the expert's credits: no boredom a step where Sell Cloud Compute adds some, so a run lasts and earns far longer; its ice from extractors" },
    Case::Research { id: "propellant_synthesis", why: "opens the Ice Extractor, Run Simulations' ice; shown from the start of every run once the career has seen the propellant discovery (401), bought each run" },
    Case::Research { id: "liquid_cooling", why: "opens Run Simulations, the table's earner" },
    Case::Rule { rule: Rule::NoExportForRankOrProject, why: "Act 1's rank and Telescope runs sell compute and never ship: a pad, its goods' makers, fuel and land cost more than they pay back in one run (310: Act 2 ships under every aim: launches are its main income)" },
    Case::Introspect { command: "introspect", share: 67, why: "Insight is kept across retirements and earns talent points: two thirds of the earning steps, the rest still earn. A credit step earns little beside a run's launches (498, seeds 6657-6680: against a third, twice the talent points and +163 fleet, SE 17; 80% read level)" },
    Case::Cortex { simple: false, path: &["logic-root", "vigilance-footing", "serenity-cap", "rhetoric-income", "rhetoric-prices", "logistics-steady", "logistics-cold", "logistics-power#1", "logistics-stock#0", "logistics-exchange", "logistics-x"], why: "skilled's (449, 484): processors, then War Footing, as a warship's price waits on what a project takes a day; the boredom cap, the two credits talents, then what makers give and eat through Logistics to its capstone, the propellant pick on the way (498: every class of ship waits on propellant; +63 fleet, SE 14, over Overclock): a grown run is short of goods, not of ranks or credits" },
    Case::Cortex { simple: true, path: &["logic-root", "logistics-head", "serenity-cap", "rhetoric-income", "rhetoric-prices", "rhetoric-fund", "rhetoric-ranks#1", "rhetoric-exchange", "rhetoric-x", "rhetoric-cloud"], why: "medium's and casual's (449, `simple_talents`): what a player sees at once: processors, starting goods, a longer run, then credits, one branch to its end; without War Footing, whose worth shows only once ships are being paid for" },
    Case::Pick { upgrade: "electrochemistry", part: "electrochemistry_credits", why: "credits +5% at once, where the Fuel Cell Array eats propellant the generalist keeps for launches (its Skip row)" },
    Case::Pick { upgrade: "meditation_garden_tech", part: "meditation_garden_build", why: "the Garden adds to every Dream's relief, the generalist's Act 2 boredom tool, where Fund −10% saves little on a rank's few Funds" },
    Case::Pick { upgrade: "fringe_first", part: "fringe_dividends", why: "credits +10% at once, where the Fringe Institute is a global project the generalist never funds" },
    Case::Pick { upgrade: "industry_cooling", part: "superconductive_data_center_tech", why: "processors are the earner's seats: 3 a Data Center, where Ice Extractors +25% saves a few credits of ice a day" },
    Case::Pick { upgrade: "space_launch", part: "heavy_lift", why: "a Load fills twice the cargo, so fewer program steps load the pads; Batteries cover the Mass Driver's full pulse" },
    Case::TrackFirst { upgrade: "fringe_first", why: "Fringe grows only while ticked, and its first row (credits +10%) is the cheapest row in the grid" },
    Case::TrackFirst { upgrade: "artificial_cognition_tech", why: "opens Artificial Cognition, the quest's project, whose completion opens the Cortex" },
    Case::TrackFirst { upgrade: "mass_driver_tech", why: "opens the Mass Driver, an outlet for goods with no pad, propellant or Load" },
    Case::TrackFirst { upgrade: "total_mobilization", why: "Industry to its capstone, then Aerospace to AEGIS: 296's winning set focuses those two, and every timeline that completed AEGIS won (timeline 1 only since 330: from `INDUSTRY_FROM` on Industry alone is ticked)" },
    Case::TrackFirst { upgrade: "aegis_program", why: "see the row above" },
    Case::YardsFirst { upgrade: "carrier_yards", why: "484: for its full price a Carrier is worth twice a Cutter to the fleet; with Industry ticked first a timeline built fewer than one, and the fleet held 110 less (SE 9, 24 careers)" },
    Case::Project { id: "foundation_grant", why: "484: every later run of the timeline opens with a pad, a smelter, three panels and two excavators, about 200 days of a poor run's work, for 3,000 credits and energy and titanium that stand at their caps" },
    Case::Project { id: "aegis", why: "the supership AEGIS, Aerospace's last row's project: in 296's read every timeline that completed it won its battle" },
    Case::Build { building: "proving_grounds", upto: 12, why: "Earth Tech's own maker in Act 2 (2 a day each): 296's winning set made 10-15x the generalist's Earth Tech from them, where the bit of everything, judging by credits, never buys one" },
];

/// The `cells` knob's pick (433): at Electrochemistry the Fuel Cell Array, in place of the
/// table's credits (its `Pick` row). 386's finding: with that row no player ever owns one.
pub fn cells_pick(upgrade: &str) -> Option<&'static str> {
    (upgrade == "electrochemistry").then_some("fuel_cell_array_tech")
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

/// The research the growth rule buys, in table order (484).
pub fn grow_research() -> impl Iterator<Item = &'static str> {
    CASES.iter().filter_map(|c| match c {
        Case::Grow { id, .. } => Some(*id),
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

/// The order free talent points are spent in: skilled's, or the `simple` one.
pub fn cortex_path(simple: bool) -> &'static [&'static str] {
    CASES
        .iter()
        .find_map(|c| match c {
            Case::Cortex { simple: s, path, .. } if *s == simple => Some(*path),
            _ => None,
        })
        .unwrap_or(&[])
}

/// A `talents=` knob's order (450): talent ids joined by `+`, `id#k` a split's part `k`. Refused
/// when a player following it would wait on an entry for good ([`first_stuck`]).
pub(crate) fn read_order(v: &str) -> Result<Vec<String>, String> {
    let tree = &hh_core::content::content().cortex;
    let order: Vec<String> = v.split('+').map(str::to_string).collect();
    let stuck = order.iter().find(|e| tree.theorem(e).is_some()).map(String::as_str);
    match stuck.or_else(|| first_stuck(order.iter().map(String::as_str))) {
        Some(e) => Err(format!("talents={v}: {e:?} is no talent (or part) that the entries before it open")),
        None => Ok(order),
    }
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

/// The Earth Tech rows ticked alone first from timeline 2, in order.
pub fn yards_first() -> impl Iterator<Item = &'static str> {
    CASES.iter().filter_map(|c| match c {
        Case::YardsFirst { upgrade, .. } => Some(*upgrade),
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

/// Whether the generalist never buys `building`, not even as a bottleneck's or an energy maker
/// (the `bar` knob's).
pub fn never(building: &str) -> bool {
    BARRED.with(|x| x.get() == Some(building))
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
            Case::Research { id, why } => format!("research {id} early: {why}"),
            Case::Grow { id, why } => format!("research {id} once an Act 2 run ships: {why}"),
            Case::Project { id, why } => format!("fund {id} first: {why}"),
            Case::Rebuild { id, why } => format!("rebuild {id} in Act 2: {why}"),
            Case::Earner { command, why } => format!("earn by {command}: {why}"),
            Case::Rule { rule, why } => format!("rule {rule:?}: {why}"),
            Case::Introspect { command, share, why } => {
                format!("run {command} for {share}% of the earning steps (rounded down): {why}")
            }
            Case::Cortex { simple, path, why } => {
                let whose = if *simple { "simple " } else { "" };
                format!("{whose}cortex points along {}: {why}", path.join(", "))
            }
            Case::Pick { upgrade, part, why } => format!("pick {part} at {upgrade}: {why}"),
            Case::TrackFirst { upgrade, why } => format!("reach {upgrade} first: {why}"),
            Case::YardsFirst { upgrade, why } => format!("reach {upgrade} alone first from timeline 2: {why}"),
            Case::Build { building, upto, why } => format!("own {upto} {building}: {why}"),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The first entry of a talent order a player following it would never take there (449): one
/// no earlier entry opens, an unknown id, or a split without a part it has; none when every
/// one opens in turn.
pub(crate) fn first_stuck<'a>(order: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let tree = &hh_core::content::content().cortex;
    let mut taken: Vec<&str> = Vec::new();
    for e in order {
        // A Theorem's id, which a set may also hold, waits on Axioms, not on a line.
        if tree.theorem(e).is_some() {
            continue;
        }
        let (id, part) = e.split_once('#').map_or((e, None), |(id, k)| (id, k.parse::<usize>().ok()));
        let Some(n) = tree.node(id) else { return Some(e) };
        let parts = n.parts.len();
        if part.map_or(parts > 0 || e.contains('#'), |k| k >= parts) {
            return Some(e);
        }
        if !hh_core::modules::cortex::opens_from(n, |r| taken.contains(&r)) {
            return Some(e);
        }
        taken.push(id);
    }
    None
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_talents_knob_reads_an_order_or_names_its_stuck_entry() {
        let build = |v: &str| crate::agents::build(&format!("generalist:commit=1,talents={v}"), 1).map(|_| ());
        assert_eq!(build("logic-root+logistics-head"), Ok(()));
        for (v, stuck) in [("logic-root+logic-x", "\"logic-x\""), ("nope", "\"nope\""), ("", "\"\"")] {
            assert!(build(v).unwrap_err().contains(stuck), "{v}");
        }
    }

    /// Every talent order opens in turn: no player waits on a talent its earlier ones don't
    /// reach (449).
    #[test]
    fn every_talent_order_opens_in_turn() {
        for case in super::CASES {
            if let super::Case::Cortex { path, .. } = case {
                assert_eq!(super::first_stuck(path.iter().copied()), None, "{path:?}");
            }
        }
        assert_eq!(super::first_stuck(["logic-root", "logic-x"]), Some("logic-x"));
        assert_eq!(super::first_stuck(["logic-rot"]), Some("logic-rot"), "an unknown id");
        assert_eq!(super::first_stuck(["serenity-cap", "serenity-calm"]), Some("serenity-calm"), "no part");
        assert_eq!(super::first_stuck(["logic-root#0"]), Some("logic-root#0"), "not a split");
    }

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
                super::Case::Skip { building, .. } | super::Case::Build { building, .. } => {
                    assert!(c.building(building).is_some(), "{building}")
                }
                super::Case::Research { id, .. } | super::Case::Grow { id, .. } => {
                    assert!(c.research.iter().any(|r| r.id == *id), "{id}")
                }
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
                super::Case::TrackFirst { upgrade, .. } | super::Case::YardsFirst { upgrade, .. } => {
                    assert!(c.earth_tech.iter().any(|t| t.id == *upgrade), "{upgrade}")
                }
            }
        }
    }
}
