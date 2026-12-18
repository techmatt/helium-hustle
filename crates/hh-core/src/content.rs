//! Game data, embedded at compile time from `content/` (`hh-core` reads no
//! files). Ids are unique across all content and are what states, actions and
//! records name, so reordering a file never breaks a save. Order matters where
//! the rules say so: buildings resolve in file order, quests chain in file order.
//!
//! The rows were converted from the Godot build's `reference/data/*.json`
//! (docs/rules/README.md, *Content*). Numbers that are global tunables live in
//! `configs/`, not here.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use crate::fx::Fx;
use crate::hash::{fnv1a64, hex};

mod check;
mod cortex;
mod panels;
mod scenes;

pub use cortex::*;

pub use panels::{panel_texts, PanelText, PANELS_JSON};

pub use scenes::{paragraphs, Frame, Objective, Passage, Scene, SceneTrigger, SceneView, Slide, SlideView, Span};

/// The embedded files, in hash order: `(name, text)`.
pub(crate) const FILES: &[(&str, &str)] = &[
    ("resources.json", include_str!("../../../content/resources.json")),
    ("buildings.json", include_str!("../../../content/buildings.json")),
    ("commands.json", include_str!("../../../content/commands.json")),
    ("research.json", include_str!("../../../content/research.json")),
    ("events.json", include_str!("../../../content/events.json")),
    ("projects.json", include_str!("../../../content/projects.json")),
    ("achievements.json", include_str!("../../../content/achievements.json")),
    ("achievement_rows.json", include_str!("../../../content/achievement_rows.json")),
    ("wave_achievements.json", include_str!("../../../content/wave_achievements.json")),
    ("nav.json", include_str!("../../../content/nav.json")),
    ("earth_tech.json", include_str!("../../../content/earth_tech.json")),
    ("earth_tech_tracks.json", include_str!("../../../content/earth_tech_tracks.json")),
    ("acts.json", include_str!("../../../content/acts.json")),
    ("messages.json", include_str!("../../../content/messages.json")),
    ("scenes.json", include_str!("../../../content/scenes.json")),
    ("cortex.json", include_str!("../../../content/cortex.json")),
    ("cortex_effects.json", include_str!("../../../content/cortex_effects.json")),
    ("command_groups.json", include_str!("../../../content/command_groups.json")),
];

/// The modifier keys rewards may name (docs/rules/modifiers.md).
pub const MODIFIER_KEYS: &[&str] = &[
    "excavator_output_mult",
    // 289: Precision Lithography's Fabricators; Grid Recalibration's power plants (Solar
    // Panel, Fuel Cell Array, Fusion Plant).
    "fabricator_output_mult",
    "power_plant_output_mult",
    "building_upkeep_mult",
    "promote_effectiveness_mult",
    "speculator_burst_interval_mult",
    // 310: Speculator Analysis softens how much the speculators here weaken Promote.
    "promote_weakening_mult",
    "land_cost_mult",
    "storage_cap_mult",
    "shipment_credit_mult",
    "cargo_capacity_mult",
    "demand_ceiling",
    "buy_power_mult",
    "boredom_growth_mult",
    "ideology_cross_mult",
    "science_output_mult",
    "nationalist_growth_mult",
    "ideology_half_life_mult",
    "insight_yield_mult",
    // 248: every credit the rules pay (Fringe's income branch), and Earth's production, the
    // warship points a year (Industry's capstone).
    "credit_income_mult",
    "earth_production_mult",
    // 250: Earth ship tech, human ships' hull and fire (Aerospace track rows).
    "warship_strength_mult",
    // 266: the Cortex's talents (docs/rules/cortex.md, *Effects*; each key's one rule is
    // named in docs/rules/modifiers.md).
    "humanist_growth_mult",
    "rationalist_growth_mult",
    "dream_energy_mult",
    "dream_relief_mult",
    "introspect_energy_mult",
    "command_boredom_mult",
    "theorize_relief_mult",
    // 361: the Abstract Theorems' tiers, each × the yearly escalation's excess over 1.
    "escalation_excess_mult",
    "fund_cost_mult",
    "buy_power_energy_mult",
    "cloud_compute_credit_mult",
    // 373: the Rhetoric fork's Cloud Compute arm, Sell Cloud Compute's boredom.
    "cloud_compute_boredom_mult",
    "attention_decay_mult",
    "attention_growth_mult",
    "society_gain_mult",
    "industry_gain_mult",
    "fringe_gain_mult",
    "space_gain_mult",
    "gathering_mult",
    "raw_gathering_mult",
    "energy_output_mult",
    "refined_output_mult",
    "titanium_output_mult",
    "epiphany_output_mult",
    "pad_capacity_mult",
    "project_titanium_mult",
    "project_science_mult",
    "research_cost_mult",
    "research_repeat_cost_mult",
    "ideology_gap_decay_mult",
    "promote_lift_mult",
    "earth_concern_growth_mult",
    "gap_concern_growth_mult",
    "intel_growth_mult",
    "building_energy_upkeep_mult",
    "data_center_cost_mult",
    "building_cost_growth_mult",
    "land_cost_growth_mult",
    // 271: Matt's Earth Tech grid (docs/rules/earth_tech_rows.md; each key's one rule is
    // named in docs/rules/modifiers.md).
    "buy_power_cost_mult",
    "run_simulations_credit_mult",
    "dream_he3_mult",
    "launch_fuel_mult",
    "driver_energy_mult",
    "ice_extractor_output_mult",
    "land_gain_mult",
    "gap_days_mult",
    // 282: the achievements grid's row 1 reward, every Fund's push to its own axis.
    "ideology_gain_mult",
    // 283: Rationalist's rank-10 passive, every Earth Tech gain on every track.
    "earth_tech_gain_mult",
];

/// The ideology axes buildings, commands and projects may name; rules name one by its
/// constant, never a typed string.
pub const NATIONALIST: &str = "nationalist";
pub const HUMANIST: &str = "humanist";
pub const RATIONALIST: &str = "rationalist";
pub const AXES: &[&str] = &[NATIONALIST, HUMANIST, RATIONALIST];

pub type Amounts = BTreeMap<String, Fx>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Resource {
    pub id: String,
    pub name: String,
    /// Base storage cap; `None` is uncapped (boredom's cap is the boredom module's).
    pub cap: Option<Fx>,
    /// Shown from the start; otherwise once a building making it is or was owned, a
    /// command making it was ever used, or some is held (`economy::shown`).
    pub always_visible: bool,
    /// Modifier keys multiplying every building's output of it (266: the talents' gathering,
    /// Energy and Epiphany keys). Absent: none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub output_modifiers: Vec<String>,
}

/// What must hold before a building can be bought or a command run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Requirement {
    None,
    /// At least `count` of `building` owned.
    Building {
        building: String,
        count: u32,
    },
    /// The quest is active or completed (`"type": "quest"` in content).
    #[serde(rename = "quest")]
    QuestReached {
        quest: String,
    },
    /// The quest is completed (in any run).
    QuestCompleted {
        quest: String,
    },
    /// Researched this run.
    Research {
        research: String,
    },
    /// A career flag is set.
    Flag {
        flag: String,
    },
    /// The project is completed (in its scope: a building it gates follows it).
    Project {
        project: String,
    },
}

impl Requirement {
    /// Every id it names is in the content (`Content::check`).
    fn ids_ok(&self, c: &Content) -> bool {
        match self {
            Requirement::None | Requirement::Flag { .. } => true,
            Requirement::Project { project } => c.project(project).is_some(),
            Requirement::Building { building, .. } => c.building(building).is_some(),
            Requirement::QuestReached { quest: q } | Requirement::QuestCompleted { quest: q } => {
                c.event(q).is_some_and(|e| e.is_chain())
            }
            Requirement::Research { research: x } => c.research_item(x).is_some(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum BuildingEffect {
    /// Each working one (active, upkeep paid) adds `amount` of a derived resource
    /// (processors); active ones set the processor assignment limit (`economy::grants`).
    Grant { resource: String, amount: Fx },
    /// Each working one raises `resource`'s cap by `amount`.
    Store { resource: String, amount: Fx },
    /// Each working one raises every cap `building`'s `store` effects raise, by `times` that
    /// building's amount (269: the Lava-Tube Vault, 2.5 Storage Depots' worth). Resolved at load
    /// into plain `store` effects (`Content::resolve_stores`), so no rule sees this one.
    StoreAs { building: String, times: Fx },
    /// Each working one speeds speculator decay (demand config).
    SpeculatorDecay,
    /// Each working one adds `amount` to every Dream's relief, before its factors (271: the
    /// Meditation Garden, `dream::relief`).
    DreamRelief { amount: Fx },
    /// Each working one takes `amount` × its tagged axis's modifier off boredom every day, not
    /// below zero (361: the Recreation Dome's small daily cut, `boredom::building_relief`).
    BoredomRelief { amount: Fx },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Building {
    pub id: String,
    pub name: String,
    /// `core`, `capacity`, `extraction`, `processing`, `trade`, `science`;
    /// overclocks target `extraction` and `processing`.
    pub category: String,
    /// The ideology axis it is tagged to, if any: its price is ÷ that axis's
    /// modifier, and a boredom effect it has is × it (ideology.md).
    pub ideology: Option<String>,
    pub requires: Requirement,
    pub land: u32,
    pub cost_scaling: Fx,
    pub max_count: Option<u32>,
    /// Selling stops at this many owned (1: the last one can't be sold; 0: no floor).
    pub min_count: u32,
    /// Price of the first one, by resource id.
    pub cost: Amounts,
    /// Made per day by each active one.
    pub produces: Amounts,
    /// Used per day by each active one.
    pub upkeep: Amounts,
    pub effects: Vec<BuildingEffect>,
    /// Modifier keys multiplying its production.
    pub output_modifiers: Vec<String>,
    /// Modifier keys multiplying its price, never its land (266: Lean grid's). Absent: none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cost_modifiers: Vec<String>,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum CommandEffect {
    LoadPads,
    LaunchFullPads,
    Dream,
    /// Multiplies `target` category output by `1 + bonus` for `duration` days.
    Overclock {
        target: String,
        bonus: Fx,
        duration: u32,
    },
    Promote {
        good: String,
    },
    Fund {
        axis: String,
    },
}

/// (351) A parameterized command (Matt): one command to the player, a resource its line's
/// target (`buy ice`, `promote titanium`), each target one row of `commands.json` with its own
/// costs, unlock and effect (the row's `group` and `target`). `content/command_groups.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommandGroup {
    pub id: String,
    /// The command's name ("Buy"); a row's name is it and the target's ("Buy Ice").
    pub name: String,
    /// What a target is, for the instruction panel's shape (`buy <resource>`).
    pub slot: String,
}

/// (351) A grouped row's line form, `(group, target)`: `buy_ice` is `buy` on `ice`. Saved
/// programs, the library, scenarios and sim players naming a row's id read as it. `None` for
/// a row in no group, or no row.
pub fn legacy_command(id: &str) -> Option<(&'static str, &'static str)> {
    let c = content().command(id)?;
    Some((c.group.as_deref()?, c.target.as_deref()?))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Command {
    pub id: String,
    pub name: String,
    pub requires: Requirement,
    pub costs: Amounts,
    pub produces: Amounts,
    /// Flat boredom added per execution (negative: relief, × its tagged
    /// axis's modifier when it has one).
    pub boredom: Fx,
    /// The ideology axis whose boredom tool it is, if any (Dream, Theorize):
    /// its relief is × that axis's modifier. Using it never moves the axis's score
    /// (Matt, 242: only Fund does).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ideology: Option<String>,
    /// (351) The parameterized command it is one target of (`buy`), and that target (a
    /// resource id): a program line names the group and the target, never this row's id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// (393) Earlier names a program line still reads it by ("Load Launch Pads"): never
    /// written or listed. Absent: none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    pub effect: Option<CommandEffect>,
    /// A modifier key scaling both its costs and its production.
    pub scale_modifier: Option<String>,
    pub description: String,
}

impl Command {
    /// (393) A pad command (Load Pads, Launch Pads): its program line may name one good,
    /// and is done, the step only, with no pad to work on.
    pub fn pads(&self) -> bool {
        matches!(self.effect, Some(CommandEffect::LoadPads | CommandEffect::LaunchFullPads))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ResearchEffect {
    CommandCostOverride {
        command: String,
        resource: String,
        value: Fx,
    },
    OverclockCap {
        value: Fx,
    },
    LoadPerExecution {
        value: Fx,
    },
    /// Markets show exact demand (not a tier).
    RevealDemand,
    /// (306, Threat Forecasting) Each met adversary's next action and target show beside
    /// its countdown, and programs' forecast readings answer.
    RevealForecast,
    /// Buying it sets a career flag that retirements and a timeline's end keep
    /// (Programming, Accelerated Scheduling: research lasts a run or forever, never a
    /// timeline, Matt, 248); once the flag holds the item never shows again.
    CareerFlag {
        flag: String,
    },
    /// Multiplies a modifier key while it is done this run (`crate::modifiers`).
    Modifier {
        key: String,
        value: Fx,
    },
    /// Several modifier keys at once, each × its value while done this run (271: the Dream
    /// research's relief and its Helium-3).
    Modifiers {
        values: BTreeMap<String, Fx>,
    },
    /// Each copy of `building` makes `value` more `resource`, added to its `produces`
    /// before the output factor, while it is done this run (`economy::base_changes`).
    BuildingOutputAdd {
        building: String,
        resource: String,
        value: Fx,
    },
    /// Each copy of `building` makes and burns `value` times as much: its every `produces`
    /// amount (after the flat adds) and `upkeep` amount, before every factor, while it is done
    /// this run (386: Rich Fuel Mix on the Fuel Cell Array; `economy::base_output`,
    /// `economy::base_upkeep`).
    BuildingScale {
        building: String,
        value: Fx,
    },
    /// Each new copy of every building in `buildings` costs `value` more `resource`, flat:
    /// added after the price's growth, rounding and every factor, the same for every copy
    /// (289: Grid Recalibration's surcharge on power plants; `economy::price`). Copies
    /// already built are untouched.
    BuildingCostAdd {
        buildings: Vec<String>,
        resource: String,
        value: Fx,
    },
    /// Takes `amount` off the price step (`cost_scaling`) of every building the flat cuts
    /// reach (`economy::growth_cut_applies`) but those in `except`, while it is done this run
    /// (269's Earth Tech cut, Modular Construction since 350; `research::growth_cut`).
    BuildingGrowthCut {
        amount: Fx,
        except: Vec<String>,
    },
    /// Several effects at once, each as on its own (289: Grid Recalibration's output and
    /// surcharge). Never nested.
    All {
        effects: Vec<ResearchEffect>,
    },
}

impl ResearchEffect {
    /// Its plain effects: an `all`'s parts in order, else itself.
    pub fn leaves(&self) -> &[ResearchEffect] {
        match self {
            ResearchEffect::All { effects } => effects,
            one => std::slice::from_ref(one),
        }
    }
}

impl Research {
    /// Its plain effects ([`ResearchEffect::leaves`]), none for an item without one.
    pub fn effects(&self) -> &[ResearchEffect] {
        self.effect.as_ref().map_or(&[], ResearchEffect::leaves)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Visibility {
    Always,
    /// Never: a row kept in the engine but not placed in the game yet.
    Never,
    /// The event fired this run.
    EventCompleted {
        event: String,
    },
    BoredomAbove {
        threshold: Fx,
    },
    ResearchPurchased {
        research: String,
    },
    BuildingCount {
        building: String,
        count: u32,
    },
    /// Shipments over the career, this run included.
    ShipmentsCompleted {
        count: u32,
    },
    QuestCompleted {
        quest: String,
    },
    /// The chain quest is active now or completed (events.md, `quest_active`).
    QuestActive {
        quest: String,
    },
    /// The flag holds (`career::flag_set`: a career flag, a live project reward's or a held
    /// Earth Tech's).
    Flag {
        flag: String,
    },
    /// The panel is open this run (an event's `enable_nav_panel`, as the nav's `panel`).
    PanelOpen {
        panel: String,
    },
    /// The Earth Tech row (or picked part) `tech` is held this timeline (271: research Earth
    /// Tech opens).
    EarthTech {
        tech: String,
    },
    /// Every one holds.
    AllOf {
        all: Vec<Visibility>,
    },
    /// Any one holds.
    AnyOf {
        any: Vec<Visibility>,
    },
}

impl Visibility {
    /// Every id it names is in the content, and no `all_of` or `any_of` is empty
    /// (`Content::check`).
    fn ids_ok(&self, c: &Content) -> bool {
        match self {
            Visibility::Always
            | Visibility::Never
            | Visibility::BoredomAbove { .. }
            | Visibility::ShipmentsCompleted { .. }
            | Visibility::Flag { .. }
            | Visibility::PanelOpen { .. } => true,
            Visibility::EventCompleted { event } => c.event(event).is_some(),
            Visibility::EarthTech { tech } => c.earth_tech_any(tech).is_some(),
            Visibility::ResearchPurchased { research: x } => c.research_item(x).is_some(),
            Visibility::BuildingCount { building, .. } => c.building(building).is_some(),
            Visibility::QuestCompleted { quest: q } | Visibility::QuestActive { quest: q } => {
                c.event(q).is_some_and(|e| e.is_chain())
            }
            Visibility::AllOf { all: xs } | Visibility::AnyOf { any: xs } => {
                !xs.is_empty() && xs.iter().all(|x| x.ids_ok(c))
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Research {
    pub id: String,
    pub name: String,
    pub category: String,
    pub cost: Fx,
    /// Another research item that must come first.
    pub requires: Option<String>,
    /// The ideology axis it is tagged to, if any: its science price is ÷ that axis's
    /// modifier (361: the Abstract Theorems, Rationalist; `research::price`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ideology: Option<String>,
    pub effect: Option<ResearchEffect>,
    pub visible_when: Visibility,
    /// This run's trigger for its group: it must hold even for an item bought in an
    /// earlier run, so each run's research unfolds in the same order.
    pub reveal_when: Visibility,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Trigger {
    /// From the start of a run (only run `run_number`, if given; a quest ignores it).
    GameStart {
        run_number: Option<u32>,
    },
    QuestComplete {
        quest: String,
    },
    BoredomPhase {
        phase: u32,
    },
    /// Once the career flag is set and the chain quest `beside` is active or
    /// done (a side quest hangs beside it in the Story view).
    Flag {
        flag: String,
        beside: String,
    },
    /// Once the quest `after` is completed and a timeline has ended (Earth fell, or the
    /// arrival was won outright) in the career (258: First Encounter, timeline 2's goal).
    Fell {
        after: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SubObjective {
    pub id: String,
    pub label: String,
    pub condition: Condition,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Condition {
    BuildingOwned {
        building: String,
        count: u32,
    },
    /// Produced this run (before caps).
    ResourceCumulative {
        resource: String,
        amount: Fx,
    },
    /// Shipments this run.
    ShipmentCompleted {
        count: u32,
    },
    ResearchCompleted {
        research: String,
    },
    Immediate,
    Never,
    /// Every sub-objective, each latched in the career once met.
    AllOf {
        sub_objectives: Vec<SubObjective>,
    },
    IdeologyRankAny {
        rank: i64,
    },
    /// Opened and held (246): this timeline's best rank on `axis` (the career's best, which
    /// a timeline's end clears; recorded at the day's end, so from the next day) reached
    /// `rank`, and the run's rank on it now is at least `rank / 2`, rounded down.
    IdeologyRank {
        axis: String,
        rank: i64,
    },
    /// Any project of the scope is completed.
    ProjectCompletedAny {
        scope: Scope,
    },
    /// An event's `enable_project` enabled the project this run.
    ProjectEnabled {
        project: String,
    },
    /// The quest is active now or completed in any run.
    QuestActive {
        quest: String,
    },
    /// The career flag is set.
    FlagSet {
        flag: String,
    },
    /// The one-off event has not fired this run (one earlier in file order
    /// firing the same day counts: it fires first).
    EventNotFired {
        event: String,
    },
    DaysSurvived {
        days: u64,
    },
    CreditsEarned {
        amount: Fx,
    },
    /// The career's retirements (forced or chosen) reach `count`.
    Retirements {
        count: u32,
    },
    /// The adversary is present now (at least one of its entities here, attention.md).
    AdversaryPresent {
        adversary: String,
    },
    /// Boredom is at least the config's `fumes_share` of its cap (Running on Fumes, 309).
    /// Never in Act 1, which has no cap.
    BoredomNearCap,
    /// Launches paid at least `amount` credits in all this run.
    TradeCredits {
        amount: Fx,
    },
    /// One launch this run paid at least `amount` credits.
    LaunchCredits {
        amount: Fx,
    },
    /// One launch this run carried at least `amount` of the good.
    LaunchCargo {
        resource: String,
        amount: Fx,
    },
    /// One launch this run carried a full pad (`pad_cargo_capacity`) of the good.
    LaunchFull {
        resource: String,
    },
    /// At least `count` research items are bought this run.
    ResearchCount {
        count: u32,
    },
    /// The career's best rank on every axis reached `rank`.
    IdeologyRankEach {
        rank: i64,
    },
    // Draft (042), the later acts (docs/rules/timeline.md):
    /// Days this run since the player's last order (programs don't count).
    QuietDays {
        days: u64,
    },
    /// Earth Tech made this timeline.
    EarthTechPoints {
        amount: Fx,
    },
    /// The Earth tech is held now.
    EarthTech {
        tech: String,
    },
    TimelinesEnded {
        count: u32,
    },
    /// The calendar (Act 2 on) has reached the year.
    CalendarYear {
        year: i64,
    },
    /// An arrival's last wave was won: the mothership destroyed (232: a timeline ended `won`).
    BattleWon,
    /// Earth's fleet strength estimate is at least `share` of the first arrival wave's
    /// (258, docs/rules/arrival.md, *Fleet strength*).
    FleetShare {
        share: Fx,
    },
    /// The arrival's wave `wave` was beaten, in this timeline or an earlier one.
    WaveWon {
        wave: u32,
    },
    SwarmRepelled,
    /// The vault holds at least `amount` of the resource.
    VaultHolds {
        resource: String,
        amount: Fx,
    },
    SuperTimeline,
    /// The project (any scope) is completed (its completion still counts in its scope).
    ProjectCompleted {
        project: String,
    },
    Victory,
    /// (299) Every condition holds now (nothing latched, unlike `all_of`): a project unlock
    /// that needs two things (a Ships-group row: Earth's Armada started and the class open).
    AllNow {
        all: Vec<Condition>,
    },
    /// (299) Earth's yards build the warship class this timeline (`earth_tech::open_ships`:
    /// the starting classes and each held "-class" row's).
    EarthBuilds {
        ship: String,
    },
    /// (363) The launches made while a quest with this condition was the active quest, this
    /// timeline, each weighted by how full it was, the Mass Driver's included
    /// (`Timeline::quest_launches`), reach `count`. Launches before it opened don't count.
    QuestLaunches {
        count: Fx,
    },
    /// (299) At least `count` talent points spent in the Cortex's build now.
    TalentsSpent {
        count: u32,
    },
    /// (299) A project of the Ships group (`group: "ships"`) has completed this timeline.
    ShipBuilt,
}

/// An Earth Tech track (`content/earth_tech_tracks.json`, docs/rules/earth_tech.md).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EarthTechTrack {
    pub id: String,
    pub name: String,
    /// The quest that opens it, if any: until then it gets nothing and can't be ticked.
    pub requires: Option<String>,
    /// The big beat that opens it (248, Fringe: Dr. Quinn's forum scene): in a timeline
    /// within the scene's `year` trigger's span it opens when the calendar reaches that
    /// year; in every later timeline it is open from day 0. The year lives on the scene.
    pub opens_with: Option<String>,
    /// It grows on its own (`passive_per_day`) and takes Focus (248: Fringe doesn't; only
    /// what the player sends and its branch project grow it).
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

/// An Earth Tech upgrade (`content/earth_tech.json`, docs/rules/earth_tech.md): it sits in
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
    pub description: String,
    pub effects: Vec<TechEffect>,
    pub parts: Option<Vec<TechPart>>,
    /// A second, smaller effect held with the row (268; a row without parts only).
    pub addon: Option<TechAddon>,
    /// Once its project is built (293, Fringe row 4's Bootstrap since 295): the row's name and
    /// description from then on (the project is no longer offered). Absent: one name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub once_built: Option<TechOnceBuilt>,
    /// It shows its name from the start (270), not "??" until it is its track's next row
    /// or seen.
    pub shown: bool,
}

/// A row's name once its project is built (293).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TechOnceBuilt {
    pub project: String,
    pub name: String,
    pub description: String,
}

/// An upgrade's add-on (268): held while its row is, shown as "+ add-on".
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TechAddon {
    pub description: String,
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
        /// Held only while this holds too (271): Creative Frenzy's boredom, Fringe row 9's
        /// project. Absent: whenever the row is held.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        when: Option<TechWhen>,
    },
    /// Each execution of `command` makes `value` more `resource` while held (271: Theorize's
    /// Insight; `programs::interpreter::flows`), and while `when` holds too (295: Fringe row
    /// 4's once Bootstrap is built). Absent: whenever the row is held.
    CommandOutputAdd {
        command: String,
        resource: String,
        value: Fx,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        when: Option<TechWhen>,
    },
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
}

/// When a held row's modifier applies (271).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum TechWhen {
    /// Boredom is above `share` of its cap (Creative Frenzy).
    BoredomAbove { share: Fx },
    /// Project `project` has been completed in its scope (Fringe row 9's once-done rule).
    ProjectCompleted { project: String },
    /// Every one of `all` holds (293; none of the shipped rows uses it since 295).
    All { all: Vec<TechWhen> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Unlock {
    EnableBuilding {
        building: String,
    },
    EnableNavPanel {
        panel: String,
    },
    EnableProject {
        project: String,
    },
    SetFlag {
        flag: String,
    },
    /// Adds `amount` of `resource` to this run's stock (re-applied at each
    /// later run's start, like every unlock: docs/rules/events.md).
    Grant {
        resource: String,
        amount: Fx,
    },
    /// A permanent modifier while the quest counts as completed (a side
    /// quest's reward: completions outlive every reset; modifiers.rs).
    Modifier {
        key: String,
        value: Fx,
    },
    /// (299) `count` more talent points while the quest counts as completed (Know Thyself;
    /// read live, `cortex::points`).
    TalentPoints {
        count: u32,
    },
    /// (299, an `on_complete` only: once) A second warship of the class of the first Ships-group
    /// project completed this timeline joins the fleet; if that was a class no Earth Tech row
    /// or starting list names (AEGIS), the strongest open class instead.
    BonusShip,
}

impl Unlock {
    /// Every id it names is in the content, and a grant is positive
    /// (`Content::check`).
    fn ids_ok(&self, c: &Content) -> bool {
        match self {
            Unlock::EnableNavPanel { .. } | Unlock::SetFlag { .. } => true,
            Unlock::EnableBuilding { building } => c.building(building).is_some(),
            Unlock::EnableProject { project } => c.project(project).is_some(),
            Unlock::Grant { resource, amount } => c.resource(resource).is_some() && *amount > Fx::ZERO,
            Unlock::Modifier { key, value } => MODIFIER_KEYS.contains(&key.as_str()) && *value > Fx::ZERO,
            Unlock::TalentPoints { count } => *count > 0,
            Unlock::BonusShip => true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub id: String,
    /// `story` events are the quest chain, in file order; `side` quests
    /// complete once a career beside it; `ongoing` fire once a run.
    pub category: String,
    /// A side quest's beat id (`1.a` ... `1.d`); a chain quest's is derived from the
    /// chain at load (`1.1` ..., `Content::number_chain`), never in the data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub beat: Option<String>,
    pub silent: bool,
    pub title: String,
    /// A one-off event's one line, the feed's beside its title (a quest has `goal` instead);
    /// optional: without one the feed shows the title alone.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub summary: String,
    /// A quest's mechanics text (docs/rulings/story-ui.md, *Quest mechanics text*): what to do,
    /// and what completing it does (no how-to steps: Matt, 2026-11-26). Display only, never
    /// read by a rule; the narrative (`body`, `story`, `payoff`) carries no instructions or
    /// numbers.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub goal: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reward: String,
    /// (357) Its reward lasts the whole career: the UI labels it "Reward (permanent):"
    /// (display only, never read by a rule; the reward text itself says no "for good").
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reward_permanent: bool,
    /// A one-off event's mechanics text: what it does (may hold `{rate}`, filled for a
    /// boredom-phase event: Burnout).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub effect: String,
    /// A one-off event's text, its popup's (a quest has `story` instead; a `once` one-off
    /// with a `story` has no body: one text per purpose).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub body: String,
    /// A quest's story (every quest has one), shown when it becomes active (a side quest's
    /// in its popup); a `once` one-off's, shown when it fires (UI only;
    /// docs/rules/events-display.md). One text: panels split by a line holding only `--` ([`panels`]),
    /// paragraphs inside a panel kept.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub story: String,
    /// A quest's payoff (chain or side), shown when it completes (same format as `story`): its
    /// completion modal's text, above its reward. Without one, that modal shows its title
    /// and reward alone.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub payoff: String,
    /// A quest's picture (display only, never read by a rule): the stem of a file in
    /// the web client's `src/assets/quests/` (docs/rules/events-display.md).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<String>,
    /// Applied once a career, the first time the quest becomes active
    /// (only `grant` here).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_start: Vec<Unlock>,
    /// Applied once a career, as the quest completes (only `grant` here): unlike
    /// `unlocks`, a new run doesn't re-apply it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub on_complete: Vec<Unlock>,
    /// While the quest is active, the only goods a pad may be set to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pad_goods: Option<Vec<String>>,
    /// A one-off that fires at most once a career, not once a run.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub once: bool,
    /// (299) A chain quest whose goal no ordinary earlier play meets (a wave beaten): met while
    /// an earlier quest of its act is still open, it completes every unfinished chain quest
    /// before it silently (`events::skip_to`), then completes itself.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub skips_earlier: bool,
    pub trigger: Trigger,
    pub condition: Condition,
    pub unlocks: Vec<Unlock>,
}

impl Event {
    /// A main-story quest: one of the chain (category `story`), not a side quest.
    pub fn is_chain(&self) -> bool {
        self.category == "story"
    }

    /// A side quest: completes once a career, beside the chain.
    pub fn is_side(&self) -> bool {
        self.category == "side"
    }

    /// A one-off event: neither a chain quest nor a side quest.
    pub fn is_one_off(&self) -> bool {
        !self.is_chain() && !self.is_side()
    }
}

/// A story or payoff text's panels, in order: split at each line holding only `--`, each
/// trimmed, an empty one dropped (paragraphs inside a panel, split by a blank line, kept).
/// Display only: one modal page or Story page each.
pub fn panels(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if line.trim() == "--" {
            out.push(text[start..at].trim());
            start = at + line.len();
        }
        at += line.len();
    }
    out.push(text[start..].trim());
    out.retain(|p| !p.is_empty());
    out
}

/// How long a project's progress and completions last (docs/rules/projects.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    /// Kept across retirements, reset at a timeline's end (kept into a super timeline).
    Timeline,
    /// Kept for good, timeline ends included.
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
    /// (328) A career flag set at the first completion and kept for good, whatever the
    /// project's scope (the Fringe Institute's: program variables); `text` as `Flag`'s.
    CareerFlag {
        flag: String,
        text: String,
    },
    /// Research items counted as bought at completion and at the start of
    /// every run while the project counts as completed.
    StartingResearch {
        research: Vec<String>,
    },
    /// Multiplies the boredom growth rate; replaces commands' flat boredom.
    BoredomModifiers {
        base_rate_mult: Fx,
        command_boredom: Amounts,
    },
    /// Research bought in an earlier run costs this much of its price: only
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
    /// One warship of type `ship` (a `configs/battle.json` row) joins the timeline's fleet
    /// at completion (248, AEGIS): once, not rebuilt if lost.
    Ship {
        ship: String,
    },
    /// `good`'s demand × `value` at every launch while completed, past the demand ceiling
    /// (271: the Fusion Accord, `shipments::demand_at_launch`).
    DemandMult {
        good: String,
        value: Fx,
    },
    /// Every market's promote term rises by `amount` a day while completed, as a small
    /// Promote would (271: the Broadcast Tower, `demand::update`).
    DemandNudge {
        amount: Fx,
    },
    /// `resources` added at the start of every run while completed (271: Fringe row 9's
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
    /// `resource` made past its cap is sold at the day's clamp for `credits` each while
    /// completed (283: the Lunar Power Exchange's excess energy), paid as income.
    SellExcess {
        resource: String,
        credits: Fx,
    },
    /// While completed, each run starts owning every research the career bought this
    /// timeline (283: the Universal Research Archive).
    KeepResearch,
    /// While completed, research bought at any point in the career (any run of this timeline
    /// or of an ended one, `research::bought_in_career`) costs this much of its price (Matt,
    /// Dec 16; 386: the Universal Research Archive).
    CareerResearchDiscount {
        mult: Fx,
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
    /// A deliberate fewest days funding may take (the Deep Space Telescope's):
    /// each resource's most a day is also at most its cost over this. Absent:
    /// only the projects module's funding cap limits it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_days: Option<u32>,
    /// Absent: completes once. Present: repeatable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat: Option<Repeat>,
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
    /// Run: research completed this run, on or before the run's day `by_day`.
    ResearchByDay { at_least: u32, by_day: u64 },
    /// Timeline: Insight paid to ATLAS this timeline, across its runs (377; was a run's).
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
    /// Run: at least `axes` ideology axes at rank `rank` or more now.
    IdeologyRank { rank: i64, axes: u32 },
    /// Every one of `projects` completed in its scope (a `timeline` project's, this timeline).
    ProjectsCompleted { projects: Vec<String> },
    /// Timeline: credits made this timeline.
    CreditsInTimeline { at_least: Fx },
    /// Timeline: talent points spent in the Cortex build.
    TalentPointsSpent { at_least: u32 },
    /// Timeline: Ships-group ships built of `classes` classes (any Earth's yards build) this
    /// timeline (327; was every class the yards build, at least `classes`).
    ShipClassesBuilt { classes: u32 },
    /// Timeline: `tracks` Earth Tech tracks have reached their last row.
    EarthTechFinal { tracks: u32 },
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
    /// At an arrival wave: wave `wave` won by a fleet whose ships, as they met wave 1, cost
    /// at most `cost_at_most` ship points.
    WaveWonUnderCost { wave: u32, cost_at_most: Fx },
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
    /// Research may be flagged to complete on its own once science permits.
    AutoResearch,
    /// Talent points on top of those the Insight held earns.
    TalentPoints {
        count: u32,
    },
    /// Credits made each day (the Cortex's step, after the buildings).
    CreditsPerDay {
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
    /// Opens Act 3 (as quest Silence the Resonator does; display only: the quest's rule).
    OpensAct3,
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
    pub reward: WaveReward,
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
    /// The fixed program challenge: it holds only in a run whose programs stayed fixed
    /// (`achievements::program_fixed`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fixed_program: bool,
}

/// A row of the achievements grid: its reward, paid once all but `row_missing_allowed` of
/// its entries are earned.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AchievementRow {
    pub id: String,
    pub name: String,
    /// The stage it belongs to (display: "Act 1").
    pub stage: String,
    /// The row shows once the player reaches its stage (or by its entries: achievements.md).
    pub reveal: Visibility,
    pub reward: AchievementReward,
    pub reward_description: String,
}

/// When a nav tile shows (display only: no rule reads it).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum NavCondition {
    Always,
    /// An event's `enable_nav_panel` enabled the panel this run (seen events
    /// re-enable theirs at each run start).
    Panel {
        panel: String,
    },
    /// The building is owned now or was in any run.
    BuildingKnown {
        building: String,
    },
    /// The career flag holds (`career::flag_set`).
    Flag {
        flag: String,
    },
}

/// A tile of the UI's nav grid, in display order. Nav ids are panel names, a
/// namespace of their own (not checked against the other content ids).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NavTile {
    pub id: String,
    pub name: String,
    pub visible: NavCondition,
}

/// An act of the story, in order (display, and `timeline::act_reached`). It opens
/// with the chain quest `opens_with`; each chain quest belongs to the last act
/// opened at or before it in file order.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Act {
    pub act: u32,
    pub name: String,
    pub opens_with: String,
}

/// A line of UI prose the view carries (display only), so it lives in content
/// and `scripts/prose.py` exports it with the rest. Every id in `MESSAGES`, no other.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Message {
    pub id: String,
    pub text: String,
}

/// The messages the view reads: the run summary's line on why the run ended, and why a
/// building's last copy can't be sold.
pub const MESSAGES: &[&str] = &["forced_retirement", "retired", "act1_end", "last_unsellable"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Content {
    pub resources: Vec<Resource>,
    pub buildings: Vec<Building>,
    pub commands: Vec<Command>,
    /// (351) The parameterized commands (Buy, Promote): their targets are `commands` rows.
    pub command_groups: Vec<CommandGroup>,
    pub research: Vec<Research>,
    pub events: Vec<Event>,
    pub projects: Vec<Project>,
    /// The grid's entries, each row's in display order (282).
    pub achievements: Vec<Achievement>,
    /// The grid's rows, in order.
    pub achievement_rows: Vec<AchievementRow>,
    /// The wave achievements, by wave (290).
    pub wave_achievements: Vec<WaveAchievement>,
    pub nav: Vec<NavTile>,
    /// Earth Tech's upgrades, each track's in ascending row (`check`).
    pub earth_tech: Vec<EarthTech>,
    pub earth_tech_tracks: Vec<EarthTechTrack>,
    pub acts: Vec<Act>,
    pub messages: Vec<Message>,
    /// Act scenes and big beats (display only, but for the `year` trigger of a scene that
    /// opens an Earth Tech track, `EarthTechTrack::opens_with`).
    pub scenes: Vec<Scene>,
    /// The Cortex's tree (`cortex.json`) and its talents' effects (`cortex_effects.json`).
    pub cortex: Cortex,
    /// Each list's rows by id, for the lookups below (305: they were scans).
    #[serde(skip)]
    ids: Ids,
}

/// Row positions by id (the first row of each id), and the buildings an event gates. Built
/// once content has loaded; a lookup by id checks the row it finds and scans on a miss, so a
/// copy edited since (a test's) still finds what a scan would. `gated` has no such check: it
/// is the loaded events', so a copy whose events' `enable_building` changed still answers as
/// loaded (no test edits one).
#[derive(Debug, Clone, Default)]
struct Ids {
    resources: BTreeMap<String, usize>,
    buildings: BTreeMap<String, usize>,
    commands: BTreeMap<String, usize>,
    research: BTreeMap<String, usize>,
    events: BTreeMap<String, usize>,
    projects: BTreeMap<String, usize>,
    earth_tech: BTreeMap<String, usize>,
    achievements: BTreeMap<String, usize>,
    achievement_rows: BTreeMap<String, usize>,
    /// Each Earth Tech row's and part's id: its row and part index, the first in content order.
    earth_tech_any: BTreeMap<String, (usize, Option<usize>)>,
    gated: Option<std::collections::BTreeSet<String>>,
}

fn positions<'a>(ids: impl Iterator<Item = &'a String>) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for (i, id) in ids.enumerate() {
        m.entry(id.clone()).or_insert(i);
    }
    m
}

/// The row `ix` places at `id`, or the first by a scan.
fn by_id<'a, T>(rows: &'a [T], ix: &BTreeMap<String, usize>, id: &str, of: impl Fn(&T) -> &str) -> Option<&'a T> {
    if let Some(t) = ix.get(id).and_then(|&i| rows.get(i)).filter(|t| of(t) == id) {
        return Some(t);
    }
    rows.iter().find(|t| of(t) == id)
}

/// A content variant for a sim read (197): files that stand in for the embedded ones in
/// this process. Unset in the game and in every test: only `hh-sim strategy --content`
/// and `--content-set` (394) set it, before content is first read.
static VARIANT: OnceLock<Vec<(String, String)>> = OnceLock::new();
/// Set once content has loaded: a variant after that would change nothing but the hash.
static LOADED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The embedded content files' names.
pub fn file_names() -> Vec<&'static str> {
    FILES.iter().map(|f| f.0).collect()
}

/// An embedded content file's own text (never the variant's), by name.
pub fn embedded(name: &str) -> Option<&'static str> {
    FILES.iter().find(|f| f.0 == name).map(|f| f.1)
}

/// The content variant set in this process (empty: the embedded content).
pub fn variant() -> &'static [(String, String)] {
    VARIANT.get().map_or(&[], Vec::as_slice)
}

/// Sets the content variant (name, text): once, and before [`content`] is first called
/// (content loads once a process). Setting the variant already set again is fine.
pub fn set_variant(files: Vec<(String, String)>) -> Result<(), String> {
    if let Some(bad) = files.iter().find(|f| !FILES.iter().any(|x| x.0 == f.0)) {
        return Err(format!("content variant: no content file named {:?}", bad.0));
    }
    if variant() == files.as_slice() {
        return Ok(());
    }
    if LOADED.load(std::sync::atomic::Ordering::SeqCst) {
        return Err("content variant: content has loaded already (set it first)".to_string());
    }
    VARIANT.set(files).map_err(|_| "content variant: already set".to_string())
}

fn file_text(name: &str) -> &'static str {
    if let Some(v) = VARIANT.get().and_then(|v| v.iter().find(|f| f.0 == name)) {
        return v.1.as_str();
    }
    FILES.iter().find(|(n, _)| *n == name).expect("an embedded file").1
}

fn parse<T: for<'de> Deserialize<'de>>(name: &str) -> Result<Vec<T>, String> {
    serde_json::from_str(file_text(name)).map_err(|e| format!("content/{name}: {e}"))
}

impl Content {
    fn load() -> Result<Content, String> {
        let mut c = Content {
            resources: parse("resources.json")?,
            buildings: parse("buildings.json")?,
            commands: parse("commands.json")?,
            command_groups: parse("command_groups.json")?,
            research: parse("research.json")?,
            events: parse("events.json")?,
            projects: parse("projects.json")?,
            achievements: parse("achievements.json")?,
            achievement_rows: parse("achievement_rows.json")?,
            wave_achievements: parse("wave_achievements.json")?,
            nav: parse("nav.json")?,
            earth_tech: parse("earth_tech.json")?,
            earth_tech_tracks: parse("earth_tech_tracks.json")?,
            acts: parse("acts.json")?,
            messages: parse("messages.json")?,
            scenes: parse("scenes.json")?,
            cortex: Cortex::from_rows(parse("cortex.json")?, parse("cortex_effects.json")?),
            ids: Ids::default(),
        };
        c.number_chain()?;
        c.resolve_stores()?;
        c.check()?;
        c.ids = Ids {
            resources: positions(c.resources.iter().map(|x| &x.id)),
            buildings: positions(c.buildings.iter().map(|x| &x.id)),
            commands: positions(c.commands.iter().map(|x| &x.id)),
            research: positions(c.research.iter().map(|x| &x.id)),
            events: positions(c.events.iter().map(|x| &x.id)),
            projects: positions(c.projects.iter().map(|x| &x.id)),
            earth_tech: positions(c.earth_tech.iter().map(|x| &x.id)),
            achievements: positions(c.achievements.iter().map(|x| &x.id)),
            achievement_rows: positions(c.achievement_rows.iter().map(|x| &x.id)),
            earth_tech_any: {
                let mut m = BTreeMap::new();
                for (i, t) in c.earth_tech.iter().enumerate() {
                    m.entry(t.id.clone()).or_insert((i, None));
                    for (j, p) in t.parts.iter().flatten().enumerate() {
                        m.entry(p.id.clone()).or_insert((i, Some(j)));
                    }
                }
                m
            },
            gated: Some(
                c.events
                    .iter()
                    .flat_map(|e| &e.unlocks)
                    .filter_map(|u| match u {
                        Unlock::EnableBuilding { building } => Some(building.clone()),
                        _ => None,
                    })
                    .collect(),
            ),
        };
        Ok(c)
    }

    /// Replaces each `store_as` effect with the `store` effects it stands for (its building's,
    /// each × `times`), in place, so the caps, the cards and the boredom cap read only `store`.
    /// The building it names must exist and store something itself.
    fn resolve_stores(&mut self) -> Result<(), String> {
        let mut resolved = Vec::new();
        for b in &self.buildings {
            let mut effects = Vec::new();
            for e in &b.effects {
                let BuildingEffect::StoreAs { building, times } = e else {
                    effects.push(e.clone());
                    continue;
                };
                let src = self
                    .building(building)
                    .ok_or_else(|| format!("building {:?}: store_as names unknown building {building:?}", b.id))?;
                let before = effects.len();
                for se in &src.effects {
                    if let BuildingEffect::Store { resource, amount } = se {
                        effects.push(BuildingEffect::Store { resource: resource.clone(), amount: *amount * *times });
                    }
                }
                if effects.len() == before || *times <= Fx::ZERO {
                    return Err(format!(
                        "building {:?}: store_as needs a positive times and a building with store effects",
                        b.id
                    ));
                }
            }
            resolved.push(effects);
        }
        for (b, effects) in self.buildings.iter_mut().zip(resolved) {
            b.effects = effects;
        }
        Ok(())
    }

    /// Numbers the chain quests from their order: the `k`th quest of act `a` is `a.k`, its
    /// `beat` and the head of its displayed title (`1.2 — First Shipment`), so a reorder or a
    /// deletion touches only the chain. The data carries neither (a side quest keeps its own
    /// `beat`, `1.a`, and title).
    fn number_chain(&mut self) -> Result<(), String> {
        let mut numbers = Vec::new();
        let (mut act, mut k) = (0, 0);
        for e in self.events.iter().filter(|e| e.is_chain()) {
            if e.beat.is_some() || e.title.starts_with(|ch: char| ch.is_ascii_digit()) {
                return Err(format!("event {:?}: a chain quest's number comes from the chain, not the data", e.id));
            }
            if let Some(a) = self.acts.iter().find(|a| a.opens_with == e.id) {
                (act, k) = (a.act, 0);
            }
            k += 1;
            numbers.push(format!("{act}.{k}"));
        }
        for (e, n) in self.events.iter_mut().filter(|e| e.is_chain()).zip(numbers) {
            e.title = format!("{n} — {}", e.title);
            e.beat = Some(n);
        }
        Ok(())
    }

    /// The act a chain quest belongs to: the last act opened at or before it in
    /// file order (display only). `None` for a quest not in the chain.
    pub fn act_of(&self, quest: &str) -> Option<u32> {
        let mut act = None;
        for e in self.events.iter().filter(|e| e.is_chain()) {
            if let Some(a) = self.acts.iter().find(|a| a.opens_with == e.id) {
                act = Some(a.act);
            }
            if e.id == quest {
                return act;
            }
        }
        None
    }

    pub fn resource(&self, id: &str) -> Option<&Resource> {
        by_id(&self.resources, &self.ids.resources, id, |x| &x.id)
    }

    pub fn building(&self, id: &str) -> Option<&Building> {
        by_id(&self.buildings, &self.ids.buildings, id, |x| &x.id)
    }

    pub fn command(&self, id: &str) -> Option<&Command> {
        by_id(&self.commands, &self.ids.commands, id, |x| &x.id)
    }

    /// (351) A parameterized command (Buy, Promote).
    pub fn command_group(&self, id: &str) -> Option<&CommandGroup> {
        self.command_groups.iter().find(|x| x.id == id)
    }

    /// (351) The row a program line runs: group `command`'s row for `target`, or with no
    /// target the row `command` when it is in no group (a grouped row is named by its group
    /// and target, never alone). (393) A pad command's row whatever good its line names
    /// (`load pads helium-3`: the target is the good its pads carry, not a row).
    pub fn line_command(&self, command: &str, target: Option<&str>) -> Option<&Command> {
        match target {
            Some(t) => self
                .commands
                .iter()
                .find(|x| x.group.as_deref() == Some(command) && x.target.as_deref() == Some(t))
                .or_else(|| self.command(command).filter(|x| x.pads())),
            None => self.command(command).filter(|x| x.group.is_none()),
        }
    }

    /// (393) The pad command: Launch Pads (`launch`) or Load Pads.
    pub fn pad_command(&self, launch: bool) -> Option<&Command> {
        self.commands.iter().find(|c| match c.effect {
            Some(CommandEffect::LaunchFullPads) => launch,
            Some(CommandEffect::LoadPads) => !launch,
            _ => false,
        })
    }

    /// A message's text (every id in `MESSAGES` is there: `check`).
    pub fn message(&self, id: &str) -> &str {
        self.messages.iter().find(|m| m.id == id).map_or("", |m| m.text.as_str())
    }

    pub fn research_item(&self, id: &str) -> Option<&Research> {
        by_id(&self.research, &self.ids.research, id, |x| &x.id)
    }

    pub fn event(&self, id: &str) -> Option<&Event> {
        by_id(&self.events, &self.ids.events, id, |x| &x.id)
    }

    /// The project's place in `projects` (content order).
    pub fn project_position(&self, id: &str) -> Option<usize> {
        match self.ids.projects.get(id) {
            Some(&i) if self.projects.get(i).is_some_and(|p| p.id == id) => Some(i),
            _ => self.projects.iter().position(|p| p.id == id),
        }
    }

    pub fn project(&self, id: &str) -> Option<&Project> {
        by_id(&self.projects, &self.ids.projects, id, |x| &x.id)
    }

    pub fn earth_tech(&self, id: &str) -> Option<&EarthTech> {
        by_id(&self.earth_tech, &self.ids.earth_tech, id, |x| &x.id)
    }

    pub fn earth_tech_track(&self, id: &str) -> Option<&EarthTechTrack> {
        self.earth_tech_tracks.iter().find(|t| t.id == id)
    }

    /// The upgrade or "Pick one" part with this id: its row, and the part if it is one.
    pub fn earth_tech_any(&self, id: &str) -> Option<(&EarthTech, Option<&TechPart>)> {
        if let Some(&(i, part)) = self.ids.earth_tech_any.get(id) {
            let t = &self.earth_tech[i];
            match part {
                None if t.id == id => return Some((t, None)),
                Some(j) => {
                    if let Some(p) = t.parts.iter().flatten().nth(j).filter(|p| p.id == id) {
                        return Some((t, Some(p)));
                    }
                }
                None => {}
            }
        }
        self.earth_tech.iter().find_map(|t| {
            if t.id == id {
                return Some((t, None));
            }
            t.parts.iter().flatten().find(|p| p.id == id).map(|p| (t, Some(p)))
        })
    }

    /// An upgrade's or a part's display name (the id when unknown).
    pub fn earth_tech_name<'a>(&'a self, id: &'a str) -> &'a str {
        match self.earth_tech_any(id) {
            Some((_, Some(p))) => &p.name,
            Some((t, None)) => &t.name,
            None => id,
        }
    }

    pub fn achievement(&self, id: &str) -> Option<&Achievement> {
        by_id(&self.achievements, &self.ids.achievements, id, |x| &x.id)
    }

    pub fn achievement_row(&self, id: &str) -> Option<&AchievementRow> {
        by_id(&self.achievement_rows, &self.ids.achievement_rows, id, |x| &x.id)
    }

    /// Buildings an event's `enable_building` gates: buyable only once enabled this run.
    pub fn event_gated(&self, building: &str) -> bool {
        if let Some(gated) = &self.ids.gated {
            return gated.contains(building);
        }
        self.events
            .iter()
            .any(|e| e.unlocks.iter().any(|u| matches!(u, Unlock::EnableBuilding { building: b } if b == building)))
    }
}

/// The embedded content (checked once; a broken file panics at first use and
/// fails every test).
pub fn content() -> &'static Content {
    static C: OnceLock<Content> = OnceLock::new();
    C.get_or_init(|| {
        LOADED.store(true, std::sync::atomic::Ordering::SeqCst);
        Content::load().unwrap_or_else(|e| panic!("{e}"))
    })
}

/// FNV-1a over the embedded files' names and raw bytes, and the built-in battle config's
/// (its rows are game rules too: the scouts and Earth's warships; 225).
pub fn content_hash() -> String {
    let mut bytes = Vec::new();
    let battle = [("configs/battle.json", crate::battle::SHIPPED_JSON)];
    for (name, text) in FILES.iter().map(|(n, _)| (*n, file_text(n))).chain(battle) {
        bytes.extend_from_slice(name.as_bytes());
        bytes.push(0);
        bytes.extend_from_slice(text.as_bytes());
        bytes.push(0);
    }
    hex(fnv1a64(&bytes))
}
