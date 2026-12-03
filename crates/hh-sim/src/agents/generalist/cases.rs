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
    /// Fund project `id` from what is past the target's needs whenever it is open, ahead of
    /// the main objective (its credits ahead of any building's); a rank's Fund waits for it.
    Project { id: &'static str, why: &'static str },
    /// While the objective is a project, run `command` as the credit command, ahead of a
    /// dearer-looking one, once it is open and its inputs are made (their makers bought for
    /// every processor, by the bottleneck rule).
    Earner { command: &'static str, why: &'static str },
    /// A named behaviour `generalist.rs` switches on ([`Rule`]), copied from the expert.
    Rule { rule: Rule, why: &'static str },
}

/// The behaviours a [`Case::Rule`] row switches on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rule {
    /// While the objective is a rank or a project, no export line: the processors earn.
    NoExportForRankOrProject,}

/// The table.
pub const CASES: &[Case] = &[
    Case::MakeOnceShipping { res: "propellant", why: "every launch burns propellant, which no building's upkeep shows: get it made early" },
    Case::Stock { res: "ice", at_least: 16, why: "a Fabricator or an Electrolysis asks for ice before anything makes it: buy 16 early" },
    Case::Skip { building: "microwave_receiver", why: "dear and only useful with its Buy Power command, which the generalist never runs" },
    Case::Skip { building: "arbitrage_engine", why: "a market tool the generalist never plays" },
    Case::Research { id: "recreation_dome_blueprints", why: "the Recreation Dome raises the boredom cap, so a run lasts long enough for a rank" },
    Case::Project { id: "blueprint_archive", why: "the expert's run 1: blueprints kept across retirements, so a rank run opens on labs and Fund at once" },
    Case::Earner { command: "run_simulations", why: "the expert's credits: no boredom a step where Sell Cloud Compute adds some, so a run lasts and earns far longer; its ice from extractors" },
    Case::Research { id: "propellant_synthesis", why: "opens the Ice Extractor, Run Simulations' ice; shown in later runs only once researched, so the expert buys it in run 1" },
    Case::Research { id: "liquid_cooling", why: "opens Run Simulations, the table's earner" },
    Case::Rule { rule: Rule::NoExportForRankOrProject, why: "the expert's rank and Telescope runs sell compute and never ship: a pad, its goods' makers, fuel and land cost more than they pay back in one run" },];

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

/// The projects the table funds first.
pub fn projects() -> impl Iterator<Item = &'static str> {
    CASES.iter().filter_map(|c| match c {
        Case::Project { id, .. } => Some(*id),
        _ => None,
    })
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

/// Whether the bit of everything skips `building`.
pub fn skipped(building: &str) -> bool {
    CASES.iter().any(|c| matches!(c, Case::Skip { building: b, .. } if *b == building))
}

/// The table as text, a row a line (`hh-sim agents`, docs/agents.md).
pub fn table() -> String {
    CASES
        .iter()
        .map(|c| match c {
            Case::Stock { res, at_least, why } => format!("stock {res} >= {at_least}: {why}"),
            Case::MakeOnceShipping { res, why } => format!("make {res} once shipping: {why}"),
            Case::Skip { building, why } => format!("skip {building}: {why}"),
            Case::Research { id, why } => format!("research {id} early: {why}"),
            Case::Project { id, why } => format!("fund {id} first: {why}"),
            Case::Earner { command, why } => format!("earn by {command}: {why}"),
            Case::Rule { rule, why } => format!("rule {rule:?}: {why}"),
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
                super::Case::Stock { res, .. } | super::Case::MakeOnceShipping { res, .. } => assert!(c.resources.iter().any(|r| r.id == *res), "{res}"),
                super::Case::Skip { building, .. } => assert!(c.building(building).is_some(), "{building}"),
                super::Case::Research { id, .. } => assert!(c.research.iter().any(|r| r.id == *id), "{id}"),
                super::Case::Project { id, .. } => assert!(c.projects.iter().any(|p| p.id == *id), "{id}"),
                super::Case::Earner { command, .. } => assert!(c.command(command).is_some(), "{command}"),
                super::Case::Rule { .. } => {}
            }
        }
    }
}
