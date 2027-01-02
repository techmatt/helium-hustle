//! Earth Tech's content types (split from `content.rs`, 397): tracks and their levers, rows,
//! parts and add-ons, effects and conditions, from `earth_tech_tracks.json` and
//! `earth_tech.json` (docs/rules/earth_tech.md).

use super::*;

/// An Earth Tech track (`content/earth_tech_tracks.json`, docs/rules/earth_tech.md).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EarthTechTrack {
    pub id: String,
    pub name: String,
    /// The big beat that opens it (248, Fringe: Dr. Quinn's forum scene): in a timeline
    /// within the scene's `year` trigger's span it opens when the calendar reaches that
    /// year; in every later timeline it is open from day 0. The year lives on the scene. Until then
    /// the track gets nothing and can't be ticked.
    pub opens_with: Option<String>,
    /// It grows on its own (`passive_per_day` and its share of what is added,
    /// `earth_tech::research_added`),
    /// and gives Focus its share of that. Fringe doesn't (248): only Focus (444), what the
    /// player sends and its branch project grow it.
    pub passive: bool,
    /// Its battle lever (270, Matt's "track passive"): each of its rows reached adds
    /// `per_node` to a factor on `key` (`earth_tech::lever_factor`).
    pub lever: TrackLever,
    pub description: String,
}

/// A track's lever (270): a modifier key and what each row reached adds to its factor,
/// `1 + per_node × rows reached` (never below 0; a negative `per_node` slows).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrackLever {
    pub key: String,
    pub per_node: Fx,
    /// What it does, as the player reads it ("Shipyard output +2%"; the view says "Each node reached:" before it).
    pub text: String,
}

/// An Earth Tech upgrade (`content/earth_tech.json`, docs/rules/earth_tech_rows.md): it sits in
/// `row` of the grid every track shares (268: 1 to the config's `rows`) and is reached once
/// its track's points come to that row's threshold (`earth_tech::threshold`). With `parts`
/// it is a "Pick one" branch: its effects are the part picked.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EarthTech {
    pub id: String,
    pub track: String,
    pub row: u32,
    pub name: String,
    /// What it is called away from the grid (656): its name, or its parts' where the design gives the branch
    /// none ("Pick one: Heavy Lift or Launch pay +20%"), as a Cortex split's.
    #[serde(skip)]
    pub label: String,
    pub description: String,
    pub effects: Vec<TechEffect>,
    pub parts: Option<Vec<TechPart>>,
    /// A second, smaller effect held with the row (268; a row without parts only).
    pub addon: Option<TechAddon>,
    /// It shows its name from the start (270), not "??" until it is its track's next row
    /// or seen.
    pub shown: bool,
    /// (665) One of Act 3's: there is no such row until Chorus Tech is open (`earth_tech::exists`),
    /// and the page draws it in Act 3's own look.
    #[serde(default, skip_serializing_if = "crate::state::is_default")]
    pub act3: bool,
    /// Its name and text are placeholders, as a Chorus Tech pick's are. No rule reads it.
    #[serde(default, skip_serializing_if = "crate::state::is_default")]
    pub draft: bool,
}

/// The name of a branch the design leaves unnamed.
const UNNAMED: &str = "Pick one";

/// Gives each upgrade its `label`.
pub(super) fn labeled(mut all: Vec<EarthTech>) -> Vec<EarthTech> {
    for t in &mut all {
        let parts: Vec<&str> = t.parts.iter().flatten().map(|p| p.name.as_str()).collect();
        t.label = if t.name == UNNAMED && !parts.is_empty() {
            format!("{UNNAMED}: {}", parts.join(" or "))
        } else {
            t.name.clone()
        };
    }
    all
}

/// An upgrade's add-on (268): held while its row is, shown as "+ add-on".
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TechAddon {
    pub effects: Vec<TechEffect>,
}

/// One part of a "Pick one" upgrade.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TechPart {
    pub id: String,
    pub name: String,
    pub description: String,
    pub effects: Vec<TechEffect>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum TechEffect {
    Modifier {
        key: String,
        value: Fx,
        /// Held only while this holds too (271): Creative Frenzy's boredom, Lasting
        /// research's project. Absent: whenever the row is held.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        when: Option<TechWhen>,
    },
    /// Each execution of `command` makes `value` more `resource` while held (271: Theorize's
    /// Insight; `programs::commands::flows`).
    CommandOutputAdd { command: String, resource: String, value: Fx },
    /// Every swarm scout alive makes `value` science a run day while held (271: Scout Study,
    /// `earth_tech::scout_science`).
    SciencePerScout { value: Fx },
    /// Sets a career flag while held, as a project's flag reward does (`career::flag_set`).
    Flag { flag: String },
    /// Opens a warship type (a ship row of `configs/battle.json`) to Earth's production
    /// while held (232, `earth_tech::open_ships`).
    Ship { ship: String },
    /// One more Axiom of Cortex sector `sector` while held (268; typed by branch in 270,
    /// `earth_tech::axioms`).
    Axiom { sector: String },
    /// `amount` more talent points while held (513: the Axiom nodes, `earth_tech::talent_points`).
    TalentPoints { amount: u32 },
    /// `amount` more of the timeline's cores while held (665, `chorus::cores`): an `act3` row's alone.
    Cores { amount: u32 },
}

/// When a held row's modifier applies (271).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum TechWhen {
    /// Boredom is above `share` of its cap (Creative Frenzy).
    BoredomAbove { share: Fx },
    /// Project `project` has been completed in its scope (Lasting research's once-done rule).
    ProjectCompleted { project: String },
    /// Every one of `all` holds (293; none of the shipped rows uses it since 295, kept for a
    /// draft row: Matt, 429).
    All { all: Vec<TechWhen> },
}
