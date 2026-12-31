//! (512, 581) A sentence the engine says and the client only fills: a row of
//! `content/panels.json` and what fills its placeholders, which the client writes as the panels
//! do ([`Fill`]). A program line's hovers (`program_hovers`) and the reason it didn't act
//! (`view::line_reason`) are made of these.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::content::content;
use crate::fx::Fx;

/// A sentence: a `content/panels.json` row and what fills its placeholders.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Said {
    pub row: &'static str,
    pub vars: BTreeMap<&'static str, Fill>,
}

/// What fills a placeholder, by how the panels write it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Fill {
    /// As it is.
    Text(String),
    /// A stock on hand, or a fill percent of one (rounded down).
    Stock(Fx),
    StockPercent(Fx),
    /// Any other number.
    Amount(Fx),
    Percent(Fx),
    /// A demand, 1 for 100%.
    Demand(Fx),
    /// A change a day.
    Rate(Fx),
    /// (581) An amount as a cost shows it.
    Cost(Fx),
    /// (581) A stock under what was needed of it, never written as equal to that.
    Had {
        had: Fx,
        need: Fx,
    },
    /// (614) A number a condition compared, never written as equal to what it was held against when
    /// it wasn't.
    Against {
        value: Box<Fill>,
        against: Box<Fill>,
    },
    /// (581) A resource: its name, or its icon where a program row has little room.
    Resource {
        id: String,
        name: String,
    },
    /// (581) A sentence in this one.
    Said(Box<Said>),
}

pub(crate) fn say<const N: usize>(row: &'static str, vars: [(&'static str, Fill); N]) -> Said {
    Said { row, vars: BTreeMap::from(vars) }
}

pub(crate) fn text(s: impl Into<String>) -> Fill {
    Fill::Text(s.into())
}

pub(crate) fn whole(n: impl Into<i64>) -> Fill {
    Fill::Amount(Fx::from_int(n.into()))
}

pub(crate) fn resource(id: &str) -> Fill {
    let name = content().resource(id).map_or(id, |x| x.name.as_str());
    Fill::Resource { id: id.to_string(), name: name.to_string() }
}

/// A sentence in another.
pub(crate) fn within(s: Said) -> Fill {
    Fill::Said(Box::new(s))
}

/// The reason an action was refused with, as the action words it (its notice says the same).
pub(crate) fn refused(why: &str) -> Said {
    say("line.refused", [("why", text(why.trim_end_matches('.')))])
}

#[cfg(test)]
impl Said {
    /// The sentence as text, numbers bare (the client writes them as the panels do).
    pub fn plain(&self) -> String {
        let number = crate::program_text::number;
        let fill = |v: &Fill| match if let Fill::Against { value, .. } = v { value } else { v } {
            Fill::Against { .. } => unreachable!("one number in it"),
            Fill::Text(s) | Fill::Resource { name: s, .. } => s.clone(),
            Fill::Stock(x)
            | Fill::StockPercent(x)
            | Fill::Amount(x)
            | Fill::Percent(x)
            | Fill::Demand(x)
            | Fill::Rate(x)
            | Fill::Cost(x)
            | Fill::Had { had: x, .. } => number(*x),
            Fill::Said(s) => s.plain(),
        };
        let rows = crate::content::panel_texts();
        let row = rows.iter().find(|p| p.id == self.row).unwrap_or_else(|| panic!("no row {}", self.row));
        let mut t = row.text.clone();
        for (k, v) in &self.vars {
            t = t.replace(&format!("{{{k}}}"), &fill(v));
        }
        t
    }
}
