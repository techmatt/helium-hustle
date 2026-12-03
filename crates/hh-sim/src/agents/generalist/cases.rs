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
    /// ahead of cheaper ones: from science made, bought only when it is cheap.
    Research { id: &'static str, why: &'static str },
}

/// The table.
pub const CASES: &[Case] = &[
    Case::MakeOnceShipping { res: "propellant", why: "every launch burns propellant, which no building's upkeep shows: get it made early" },
    Case::Stock { res: "ice", at_least: 16, why: "a Fabricator or an Electrolysis asks for ice before anything makes it: buy 16 early" },
    Case::Skip { building: "microwave_receiver", why: "dear and only useful with its Buy Power command, which the generalist never runs" },
    Case::Skip { building: "arbitrage_engine", why: "a market tool the generalist never plays" },
    Case::Research { id: "recreation_dome_blueprints", why: "the Recreation Dome raises the boredom cap, so a run lasts long enough for a rank" },
];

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
            }
        }
    }
}
