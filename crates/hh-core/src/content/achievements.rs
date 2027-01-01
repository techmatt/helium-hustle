//! The achievements' content types (split from `content.rs`, 397): conditions, rewards, the
//! wave achievements and the grid's rows, from `achievements.json` and its sibling files
//! (docs/rules/achievements.md).

use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum AchievementCondition {
    /// Day: energy program commands used today (321: a building purchase's energy is no
    /// command's).
    ProgramEnergyInADay { at_least: Fx },
    /// Day: cargo of `good` launched today (pads and the Mass Driver).
    ShippedInADay { good: String, at_least: Fx },
    /// At a launch: this launch (of `good`, if given) paid at least `at_least` credits.
    ShipmentRevenue {
        at_least: Fx,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        good: Option<String>,
    },
    /// Run: Promote commands run this run.
    PromotesInRun { at_least: u32 },
    /// Run: research completed this run, on or before the run's day `by_day` if given.
    ResearchInRun {
        at_least: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by_day: Option<u64>,
    },
    /// Run: launches of full pads this run, of each traded good (the Mass Driver's are no pad's).
    FullPadsOfEachGoodInRun { at_least: u32 },
    /// Run: any one of `projects` begun and completed in this run, no earlier run having paid
    /// toward it (536).
    ProjectInRun { projects: Vec<String> },
    /// Timeline: Insight paid to ATLAS this timeline, across its runs (377).
    AtlasPaidInTimeline { at_least: Fx },
    /// Run, at the end of each run-year (days 1-365, 366-730, ...): launches paid at least
    /// `pay_at_least` credits in it and speculators took under `share_under` of what they
    /// would have paid with none.
    SpeculatorShareInYear { share_under: Fx, pay_at_least: Fx },
    /// Run: shipments this run.
    ShipmentsThisRun { at_least: u32 },
    /// Run: the run has lasted `days` days.
    RunDays { days: u64 },
    /// Run: buildings owned (bonus copies included) on or before the run's day `by_day`.
    BuildingsByDay { at_least: u32, by_day: u64 },
    /// Run: `resource` made this run (before caps), on or before the run's day `by_day`.
    ProducedInRun {
        resource: String,
        at_least: Fx,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by_day: Option<u64>,
    },
    /// Run: boredom Dream relieved this run.
    DreamReliefInRun { at_least: Fx },
    /// Run: cargo the Mass Driver launched this run.
    DriverCargoInRun { at_least: Fx },
    /// Run: at least `axes` ideology axes at rank `rank` or more on what this run gained (the
    /// score now less the one carried in).
    IdeologyRank { rank: i64, axes: u32 },
    /// Every ideology axis at rank `rank` or more now, on its whole score, carried or gained.
    IdeologyRanksHeld { rank: i64 },
    /// Every one of `projects` completed in its scope (a `timeline` project's, this timeline),
    /// by the end of `by_year` if given.
    ProjectsCompleted {
        projects: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by_year: Option<i64>,
    },
    /// Timeline: credits made this timeline.
    CreditsInTimeline { at_least: Fx },
    /// Timeline: Insight made this timeline (less what ATLAS takes).
    InsightInTimeline { at_least: Fx },
    /// Timeline: talent points spent in the Cortex build.
    TalentPointsSpent { at_least: u32 },
    /// Timeline: Ships-group ships built of `classes` classes (any Earth's yards build) this
    /// timeline (327).
    ShipClassesBuilt { classes: u32 },
    /// Timeline: `tracks` Earth Tech tracks have each reached `rows` upgrades.
    EarthTechRows { rows: u32, tracks: u32 },
    /// Timeline: every Earth Tech track has reached `rows` rows by the end of `by_year`.
    EarthTechRowsByYear { rows: u32, by_year: i64 },
    /// At an arrival wave: wave `wave` (any wave, if absent) won with at least
    /// `share_at_least` of the ships that met it still alive.
    WaveWonKeepingShips {
        share_at_least: Fx,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wave: Option<u32>,
    },
    /// At an arrival wave: any wave won whose strength ratio as it began (Earth's estimate
    /// over the swarm's, the battle summary's) was at least `ratio_at_least`.
    WaveWonAtRatio { ratio_at_least: Fx },
    /// At an arrival wave: any wave won.
    WaveWon {},
}

/// What a hands-free row's entries must be done in (532): with nothing done by hand that a program
/// line can do (`achievements::hand_act`), after the run's first day, or after the first
/// day of the timeline's first run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HandsFree {
    Run,
    Timeline,
}

/// What a row pays while it counts as complete (282): live from then on, in every run and
/// timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum AchievementReward {
    Modifier {
        key: String,
        value: Fx,
    },
    /// Talent points on top of those the Insight held earns.
    TalentPoints {
        count: u32,
    },
    /// Added to the boredom cap, flat.
    BoredomCap {
        amount: Fx,
    },
}

/// A wave achievement's reward (290): permanent from the wave's first win, in any timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum WaveReward {
    /// The first run of every later timeline starts with this many credits more (granted
    /// as starting credits are: not earned).
    FirstRunCredits { amount: Fx },
    /// A modifier key's factor, live from then on.
    Modifier { key: String, value: Fx },
}

/// One wave achievement (290): beating arrival wave `wave` for the first time, in any
/// timeline. Kept apart from the grid (not counted toward its rows).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaveAchievement {
    pub id: String,
    pub wave: u32,
    pub name: String,
    pub description: String,
    /// None: a record of the win alone (the Resonator's).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reward: Option<WaveReward>,
    /// The row's numbers are placeholders. Only `scripts/design_tables.py` reads it, to mark the reward in docs/tables/.
    #[serde(default)]
    pub placeholder: bool,
}

/// One entry of the achievements grid (282): earned once a career, by its condition.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Achievement {
    pub id: String,
    pub name: String,
    /// Its row's id (`achievement_rows.json`).
    pub row: String,
    pub description: String,
    pub condition: AchievementCondition,
    /// Its row's `hands_free`, put here as the content loads (never in the entry's own row).
    #[serde(skip)]
    pub hands_free: Option<HandsFree>,
}

/// A row of the achievements grid: its reward, paid once all but `row_missing_allowed` of
/// its entries are earned.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AchievementRow {
    pub id: String,
    pub name: String,
    /// The stage it belongs to (display: "Act 2").
    pub stage: String,
    /// (532) A hands-free row: its entries count only in a run, or a timeline, still hands-free.
    /// Absent on an ordinary row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hands_free: Option<HandsFree>,
    /// The row shows once the player reaches its stage (or by its entries: achievements.md).
    pub reveal: Visibility,
    pub reward: AchievementReward,
    pub reward_description: String,
}
