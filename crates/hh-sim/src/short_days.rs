//! Days a career's buildings ran short of upkeep (604), for the reads of `timelines` and `generalist`.

use std::collections::BTreeMap;

use hh_core::state::GameState;
use serde::{Deserialize, Serialize};

/// Days with a building short: any, a Data Center (its processors out the next day), and by building.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ShortDays {
    pub days: u32,
    pub processors: u32,
    pub by_building: BTreeMap<String, u32>,
}

impl ShortDays {
    /// Counts the day `g` last played (none just after a retirement: the new run has played none).
    pub fn note(&mut self, g: &GameState) {
        let mut any = false;
        for id in g.run.today.shorts.keys().filter_map(|k| k.strip_prefix("building:")) {
            any = true;
            self.processors += u32::from(matches!(id, "data_center" | "superconductive_data_center"));
            *self.by_building.entry(id.to_string()).or_default() += 1;
        }
        self.days += u32::from(any);
    }
}
