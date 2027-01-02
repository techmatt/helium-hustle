//! Projects' content types (split from `content.rs`, 494): how long one lasts, its repeats and
//! its rewards, from `projects.json`.

use super::*;

/// How long a project's progress and completions last (docs/rules/projects.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    /// Kept across retirements, reset at a timeline's end.
    Timeline,
    /// Completions kept for good, timeline ends included; progress as a `timeline` one's (558).
    Forever,
}

impl Scope {
    pub fn name(self) -> &'static str {
        match self {
            Scope::Timeline => "timeline",
            Scope::Forever => "forever",
        }
    }
}

/// A repeatable project: after each completion its progress starts over and
/// every cost is multiplied by `cost_growth` once more.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Repeat {
    pub cost_growth: Fx,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ProjectReward {
    /// Free (bonus) buildings at the start of every run.
    StartingBuildings {
        buildings: BTreeMap<String, u32>,
    },
    Modifier {
        key: String,
        value: Fx,
    },
    /// A flag held while the project counts as completed (never a career
    /// flag: a timeline's end takes it with the completion); `text` is what
    /// the card says it gives (never the flag's id).
    Flag {
        flag: String,
        text: String,
    },
    /// Research items counted as bought at completion and at the start of
    /// every run while the project counts as completed.
    StartingResearch {
        research: Vec<String>,
    },
    /// Replaces commands' flat boredom (283: the AI Consciousness Act's Introspect, a
    /// relief).
    BoredomModifiers {
        command_boredom: Amounts,
    },
    /// Research bought in an earlier run of this timeline costs this much of its price: only
    /// research of `category` (a research row's), or every item when null.
    ResearchDiscount {
        mult: Fx,
        category: Option<String>,
    },
    /// Earth Tech `amount` a day to `track` while the project counts as completed (248,
    /// Fringe's branch project): Earth's own research, like passive (run days and the
    /// gap's), not counted as made.
    EarthTechPerDay {
        track: String,
        amount: Fx,
    },
    /// Earth's own research makes `amount` more Earth Tech a day while the project counts as
    /// completed (444): Earth's total, split evenly over the open tracks with passive growth
    /// and part of their passive (`earth_tech::passive_split`: Focus, gain multipliers, the
    /// gap), not counted as made.
    EarthResearchPerDay {
        amount: Fx,
    },
    /// `amount` more cores in the timeline it is completed in (664, Core Reconstruction; `chorus::cores`):
    /// a project of the timeline's that doesn't repeat (Matt, Jan 1; 665).
    Cores {
        amount: u32,
    },
    /// Focus's share of Earth's own research is `amount` more (0.01: a share of 20% is 21%)
    /// while the project counts as completed (448, `earth_tech::focus_share`).
    FocusAdd {
        amount: Fx,
    },
    /// One warship of type `ship` (a `configs/battle.json` row) joins the timeline's fleet
    /// at each completion (299; AEGIS, 248, completes once); a lost one isn't rebuilt.
    Ship {
        ship: String,
    },
    /// `good`'s demand × `value` at every launch while completed, past the demand ceiling
    /// (271: the Fusion Accord, `shipments::demand_at_launch`).
    DemandMult {
        good: String,
        value: Fx,
    },
    /// Every market's demand level rises by `amount` a day while completed, up to 1 (271: the
    /// Broadcast Tower, `demand::update`).
    DemandNudge {
        amount: Fx,
    },
    /// `resources` added at the start of every run while completed (271: Lasting research's
    /// project, a career-long `forever` one).
    StartingResources {
        resources: Amounts,
    },
    /// Each execution of `command` also costs `costs` while completed (283: the AI
    /// Consciousness Act's circuits on Introspect), before the command's factors.
    CommandCosts {
        command: String,
        costs: Amounts,
    },
    /// `command` costs `costs` and makes `produces` instead of its own while completed (513: the
    /// Microwave Receiver's Buy Energy), before every factor on it.
    ReplaceCommand {
        command: String,
        costs: Amounts,
        produces: Amounts,
    },
    /// `resource` made past its cap is sold at the day's clamp for `credits` each while
    /// completed (283: the Power Export Treaty's excess energy), paid as income.
    SellExcess {
        resource: String,
        credits: Fx,
    },
    /// Each completion adds `share` of the land owned that day (free plus built on), rounded down,
    /// as free land, once (515: the Mining Charter; `projects::grant_land`).
    LandOwnedAdd {
        share: Fx,
    },
    /// `amount` of `resource` made each day of a run while completed, times every multiplier
    /// a building making it takes (Matt, Dec 24; 486: the Universal Research Archive's
    /// science; `economy::as_produced`).
    ProducePerDay {
        resource: String,
        amount: Fx,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub description: String,
    pub scope: Scope,
    /// Fundable while this holds (an events condition; `all_of` is refused).
    pub unlock: Condition,
    /// The first completion's costs (a repeatable one's grow per completion).
    pub costs: Amounts,
    /// Absent: completes once. Present: repeatable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat: Option<Repeat>,
    /// (550) Days its credits take at the most a day, so its most a day follows its price
    /// (`projects::max_rate`). Absent: the most a day is the config's, whatever it costs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fund_days: Option<u32>,
    /// Live while the project counts as completed (at least once).
    pub rewards: Vec<ProjectReward>,
    /// (299) The Projects screen's group it shows in instead of its scope's: `ships` (the
    /// warships built on the Moon; display, and the `ship_built` condition, only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

/// The Ships group's id (299): its projects are the player-built warships.
pub const SHIPS_GROUP: &str = "ships";

impl Project {
    /// In the Ships group (299).
    pub fn is_ship(&self) -> bool {
        self.group.as_deref() == Some(SHIPS_GROUP)
    }
}
