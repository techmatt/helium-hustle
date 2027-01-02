//! Chorus Tech's content types (664): the picks cores buy, from `chorus_tech.json`
//! (docs/rules/chorus.md). What a pick says is a `panels.json` row, `chorus.pick_<id>`.

use super::*;

/// One pick: taken once a timeline for its cores, held until the timeline ends.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChorusPick {
    pub id: String,
    pub name: String,
    pub cores: u32,
    /// Its name and numbers are placeholders (Matt, Jan 1). No rule reads it.
    pub draft: bool,
    pub effect: ChorusEffect,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ChorusEffect {
    /// Earth's own research makes `amount` more Earth Tech a day, as a project's
    /// `earth_research_per_day` does (`earth_tech::research_added`).
    EarthResearchPerDay { amount: Fx },
    /// The player names an open Earth Tech track: it gains row `rows`'s threshold in points at
    /// once, no multiplier on them and none of it counted as made (`earth_tech::leap`).
    TrackRows { rows: u32 },
    /// Every "Pick one" row reached this timeline, before or after, holds all its parts
    /// (`earth_tech::reach`).
    BothSides,
    /// Multiplies a modifier key (`crate::modifiers`).
    Modifier { key: String, value: Fx },
    /// `amount` more talent points (`cortex::points`).
    TalentPoints { amount: u32 },
    /// Takes `amount` off the price step (`cost_scaling`) of every building the flat cuts reach
    /// (`economy::growth_cut_applies`).
    BuildingGrowthCut { amount: Fx },
    /// ATLAS's effects end, and he neither acts nor notices the player (`atlas::silence`).
    SilenceAtlas,
}

impl ChorusPick {
    /// Taking it names an Earth Tech track.
    pub fn takes_track(&self) -> bool {
        matches!(self.effect, ChorusEffect::TrackRows { .. })
    }
}
