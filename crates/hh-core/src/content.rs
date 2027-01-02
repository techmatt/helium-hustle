//! Game data, embedded at compile time from `content/` (`hh-core` reads no
//! files). Ids are unique across all content and are what states, actions and
//! records name, so reordering a file never breaks a save. Order matters where
//! the rules say so: a day with no shortage pays buildings in file order (a short one by
//! `upkeep_order.json`), quests chain in file order.
//!
//! The rows were converted from the Godot build's `reference/data/*.json`
//! (docs/rules/README.md, *Content*). Numbers that are global tunables live in
//! `configs/`, not here.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use crate::fx::Fx;
use crate::hash::{fnv1a64, hex};

mod achievements;
mod check;
mod chorus;
mod cortex;
mod earth_tech;
mod events;
mod panels;
mod projects;
mod scenes;

pub use achievements::*;
pub use chorus::*;
pub use cortex::*;
pub use earth_tech::*;
pub use events::*;
pub use projects::*;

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
    ("upkeep_order.json", include_str!("../../../content/upkeep_order.json")),
    ("chorus_tech.json", include_str!("../../../content/chorus_tech.json")),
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
    // 483: days between the speculators' waves, a wave's size and what an Arbitrage Engine
    // removes.
    "speculator_wave_interval_mult",
    "speculator_wave_mult",
    "engine_removal_mult",
    "land_cost_mult",
    "storage_cap_mult",
    "shipment_credit_mult",
    "cargo_capacity_mult",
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
    "theorize_relief_mult",
    // 361: the Abstract Theorems' tiers, each × the yearly escalation's excess over 1.
    "escalation_excess_mult",
    "fund_cost_mult",
    "buy_energy_mult",
    "cloud_compute_credit_mult",
    // 373: the Rhetoric fork's Cloud Compute arm, Sell Cloud Compute's boredom.
    "cloud_compute_boredom_mult",
    // 483: the Insight ATLAS asks for an action, as it is announced.
    "atlas_price_mult",
    "society_gain_mult",
    "industry_gain_mult",
    "fringe_gain_mult",
    "space_gain_mult",
    "raw_gathering_mult",
    "energy_output_mult",
    "propellant_output_mult",
    // 449: Steady Supply's three goods (Titanium, Circuit Boards, Propellant).
    "processed_output_mult",
    "titanium_output_mult",
    "epiphany_output_mult",
    "pad_capacity_mult",
    "project_titanium_mult",
    "project_science_mult",
    "project_circuits_mult",
    // 449: War Footing, the most a project takes a day (`projects::max_rate`).
    "project_rate_mult",
    "research_cost_mult",
    "ideology_gap_decay_mult",
    "earth_concern_growth_mult",
    "gap_concern_growth_mult",
    "intel_growth_mult",
    "building_energy_upkeep_mult",
    "data_center_cost_mult",
    "building_cost_growth_mult",
    "land_cost_growth_mult",
    // 271: Matt's Earth Tech grid (docs/rules/earth_tech_rows.md; each key's one rule is
    // named in docs/rules/modifiers.md).
    "run_simulations_credit_mult",
    "dream_he3_mult",
    "launch_fuel_mult",
    // 513: Momentum Tether's energy, Rapid Cycling's return; 550: Rapid Cycling's Mass Driver energy.
    "launch_energy_mult",
    "pad_return_mult",
    "driver_energy_mult",
    "ice_extractor_output_mult",
    "land_gain_mult",
    "gap_days_mult",
    // 282: an achievements row's reward, every Fund's push to its own axis.
    "ideology_gain_mult",
    // 283: Rationalist's rank-10 passive, every Earth Tech gain on every track.
    "earth_tech_gain_mult",
    // 532: the Hands-free timelines row's reward, the Insight a new timeline starts with.
    "insight_carry_mult",
    // 664: Chorus Tech's Resonant Machines, every building's output but Energy and Science (the
    // buildings that list it).
    "machine_output_mult",
    // 666: the Mind-Machine Interface, the energy every command costs (not a launch's).
    "command_energy_cost_mult",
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
    /// The ideology axis whose rank moves what is made of it (515; `ideology::output_factor`),
    /// if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ideology: Option<String>,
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
    /// The quest is completed (in any run).
    QuestCompleted {
        quest: String,
    },
    /// Researched this run.
    Research {
        research: String,
    },
    /// The flag holds (`career::flag_set`).
    Flag {
        flag: String,
    },
    /// Every one of them holds (544: the Refinery's research and quest).
    AllOf {
        all: Vec<Requirement>,
    },
}

impl Requirement {
    /// What it asks for, one by one: an `all_of`'s parts, else itself.
    pub fn parts(&self) -> &[Requirement] {
        match self {
            Requirement::AllOf { all } => all,
            one => std::slice::from_ref(one),
        }
    }

    /// The research it asks for, if any.
    pub fn research(&self) -> Option<&str> {
        self.parts().iter().find_map(|p| match p {
            Requirement::Research { research } => Some(research.as_str()),
            _ => None,
        })
    }

    /// Every id it names is in the content (`Content::check`).
    fn ids_ok(&self, c: &Content) -> bool {
        match self {
            Requirement::None | Requirement::Flag { .. } => true,
            Requirement::Building { building, .. } => c.building(building).is_some(),
            Requirement::QuestCompleted { quest: q } => c.is_chain_quest(q),
            Requirement::Research { research: x } => c.research_item(x).is_some(),
            // Two or more, none of them an `all_of` itself.
            Requirement::AllOf { all } => {
                all.len() > 1 && all.iter().all(|x| !matches!(x, Requirement::AllOf { .. }) && x.ids_ok(c))
            }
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
    /// Each working one removes speculators from every market a day (speculators.md).
    RemoveSpeculators,
    /// Each one owned adds `amount` × the Gardens' effectiveness to every Dream's relief, before
    /// its factors (271: the Meditation Garden; 587: `dream::gardens`).
    DreamRelief { amount: Fx },
    /// Each working one takes `amount` × its axis's boredom-tool factor off boredom every day, not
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
    /// The ideology axis whose boredom tool it is, if any (the Recreation Dome): its boredom
    /// effects are × that axis's tool factor (ideology.md). Its price never moves with a rank (515).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ideology: Option<String>,
    pub requires: Requirement,
    pub land: u32,
    pub cost_scaling: Fx,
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
    /// (449) Talent sums on one copy's own rates (`economy::base_changes`). Absent: none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub talent_rates: Vec<TalentRate>,
    /// Modifier keys multiplying its price, never its land (266: Lean Grid's, on both Data Centers). Absent: none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cost_modifiers: Vec<String>,
    pub description: String,
}

/// (604) A row of the order buildings are paid their upkeep in on a short day (`economy::upkeep`):
/// its buildings, first paid first. Rows go top down; every building with upkeep is in one (`check`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpkeepRow {
    /// 1 for the first: only a label for a reader, checked against the file's order.
    pub row: u32,
    pub buildings: Vec<String>,
}

/// (449) A talent key's sum (`cortex::bonus`) on one resource of a building's rates, a copy a
/// day, before every factor: added to what it makes (which it needn't make without the
/// talent: a Battery's Energy), or taken off its upkeep, never below 0 (the Fabricator's).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TalentRate {
    pub on: RateOn,
    pub resource: String,
    pub key: String,
}

/// (449) What a [`TalentRate`] acts on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RateOn {
    Output,
    Upkeep,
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
    /// (658, Matt) Raises Earth's alert level by `alert` × its growth multipliers, never past
    /// full (`scouts::warn`); a run with the bar full is done and costs nothing.
    WarnEarth {
        alert: Fx,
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
    /// (417, Matt) A run whose output would pass its cap is done, not skipped, and the cap is
    /// checked before the costs (`buy titanium` with Titanium full: done, credits or not).
    pub full_is_done: bool,
}

/// (351) A grouped row's line form, `(group, target)`: `buy_ice` is `buy` on `ice` (a row's id
/// typed, or named by a sim player). `None` for a row in no group, or no row.
pub fn line_form(id: &str) -> Option<(&'static str, &'static str)> {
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
    /// Flat boredom added per execution (negative: relief, the same at every rank).
    pub boredom: Fx,
    /// The ideology axis whose boredom tool it is, if any (Dream, Theorize):
    /// Dream's relief and Theorize's science are × that axis's tool factor
    /// (`programs::tool_scales`). Using it never moves the axis's score
    /// (Matt, 242: only Fund does).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ideology: Option<String>,
    /// (351) The parameterized command it is one target of (`buy`), and that target (a
    /// resource id): a program line names the group and the target, never this row's id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    pub effect: Option<CommandEffect>,
    /// (525, Matt) A run that would pass its product's cap makes what fits under it, for the same
    /// share of its costs; it is done only at or over the cap (Buy Energy alone).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fills_cap: bool,
    /// (398) The Cortex talents' and Earth Tech's factors on its flows (docs/rules/cortex.md,
    /// *Effects*; `programs::flows`, `programs::flat_boredom`). Absent: none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub factors: Vec<CommandFactor>,
    pub description: String,
}

/// (398) One factor on a command's flows: a modifier key's product on one cost (`cost`), one
/// output (`output`) or its own boredom (`boredom`, no resource), or a talent's sum
/// (`cortex::bonus`) added to one output each execution (`extra`) or taken off one cost (`cut`,
/// 500: a price a multiplier can't hit exactly). Costs and outputs are scaled only
/// while `programs::command_factors_may_be_live`; boredom always.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommandFactor {
    pub on: FactorOn,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
    pub key: String,
}

/// (398) What a [`CommandFactor`] acts on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FactorOn {
    Cost,
    Cut,
    Output,
    Extra,
    Boredom,
}

impl Command {
    /// (393) A pad command (Load Pads, Launch Pads): its program line may name one good,
    /// and is done, the step only, with no pad to work on.
    pub fn pads(&self) -> bool {
        matches!(self.effect, Some(CommandEffect::LoadPads | CommandEffect::LaunchFullPads))
    }

    /// (658) The alert level one run adds before the growth multipliers (Warn Earth).
    pub fn warns(&self) -> Option<Fx> {
        match self.effect {
            Some(CommandEffect::WarnEarth { alert }) => Some(alert),
            _ => None,
        }
    }

    /// (499) A Buy command: it gives exactly its amount, whatever the production bonuses
    /// (docs/rulings/projects.md; Buy Energy's talent is its own term).
    pub fn buys(&self) -> bool {
        self.group.as_deref() == Some("buy")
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
    /// (306, Threat Forecasting) Each met adversary's next action shows beside its countdown
    /// (the speculators' next wave and its split; ATLAS's next action and his timeline), and programs'
    /// forecast readings answer.
    RevealForecast,
    /// Buying it sets a career flag that retirements and a timeline's end keep
    /// (Programming, Accelerated Scheduling: research lasts a run or forever, Matt, 248; Resonance
    /// Theory alone a timeline, 664); once the flag holds the item never shows again.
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
    /// `amount` more cores in the timeline it is bought in (664, Resonance Theory; `chorus::cores`).
    Cores {
        amount: u32,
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
    /// The event fired this run.
    EventCompleted {
        event: String,
    },
    /// (401) The career has seen the event, in this run or any earlier one.
    EventSeen {
        event: String,
    },
    ResearchPurchased {
        research: String,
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
    /// Every flag it names.
    fn flags(&self) -> Vec<&str> {
        match self {
            Visibility::Flag { flag } => vec![flag],
            Visibility::AllOf { all: xs } | Visibility::AnyOf { any: xs } => {
                xs.iter().flat_map(Visibility::flags).collect()
            }
            _ => Vec::new(),
        }
    }

    /// Every id it names is in the content, and no `all_of` or `any_of` is empty
    /// (`Content::check`).
    fn ids_ok(&self, c: &Content) -> bool {
        match self {
            Visibility::Always | Visibility::ShipmentsCompleted { .. } | Visibility::Flag { .. } => true,
            Visibility::EventCompleted { event } | Visibility::EventSeen { event } => c.event(event).is_some(),
            Visibility::EarthTech { tech } => c.earth_tech_any(tech).is_some(),
            Visibility::ResearchPurchased { research: x } => c.research_item(x).is_some(),
            Visibility::QuestCompleted { quest: q } | Visibility::QuestActive { quest: q } => c.is_chain_quest(q),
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
    pub effect: Option<ResearchEffect>,
    pub visible_when: Visibility,
    /// This run's trigger for its group: it must hold even for an item bought in an
    /// earlier run, so each run's research unfolds in the same order.
    pub reveal_when: Visibility,
    /// (664, Matt: the one exception to research lasting a run or for good) Once bought it stays
    /// bought until the timeline ends, its later runs included (`research::lasting`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lasts_timeline: bool,
    pub description: String,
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

/// An act of the story, in order (display only). It opens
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

/// The messages the view reads: the run summary's line on why the run ended, why a
/// building's last copy can't be sold, and the Gardens' effectiveness below 100% (587).
pub const MESSAGES: &[&str] = &[
    "forced_retirement",
    "retired",
    "act1_end",
    "last_unsellable",
    "gardens_rising",
    "gardens_falling",
    "gardens_steady",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Content {
    pub resources: Vec<Resource>,
    pub buildings: Vec<Building>,
    /// (604) Who is paid first when an upkeep resource runs short (`upkeep_order.json`).
    pub upkeep_order: Vec<UpkeepRow>,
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
    /// Chorus Tech's picks, in display order (664).
    pub chorus_tech: Vec<ChorusPick>,
    /// Each list's rows by id, for the lookups below (305: they were scans).
    #[serde(skip)]
    ids: Ids,
}

/// Row positions by id (the first row of each id). Built
/// once content has loaded; a lookup by id checks the row it finds and scans on a miss, so a
/// copy edited since (a test's) still finds what a scan would.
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
            upkeep_order: parse("upkeep_order.json")?,
            commands: parse("commands.json")?,
            command_groups: parse("command_groups.json")?,
            research: parse("research.json")?,
            events: parse("events.json")?,
            projects: parse("projects.json")?,
            achievements: parse("achievements.json")?,
            achievement_rows: parse("achievement_rows.json")?,
            wave_achievements: parse("wave_achievements.json")?,
            nav: parse("nav.json")?,
            earth_tech: earth_tech::labeled(parse("earth_tech.json")?),
            earth_tech_tracks: parse("earth_tech_tracks.json")?,
            acts: parse("acts.json")?,
            messages: parse("messages.json")?,
            scenes: parse("scenes.json")?,
            cortex: Cortex::from_rows(parse("cortex.json")?, parse("cortex_effects.json")?),
            chorus_tech: parse("chorus_tech.json")?,
            ids: Ids::default(),
        };
        c.number_chain()?;
        c.resolve_stores()?;
        for a in &mut c.achievements {
            a.hands_free = c.achievement_rows.iter().find(|row| row.id == a.row).and_then(|row| row.hands_free);
        }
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
    /// `beat` and the head of its displayed title (`1.3 — First Shipment`), so a reorder or a
    /// deletion touches only the chain. The data carries neither (a side quest keeps its own
    /// `beat`, `2.a`, and title).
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
        for e in self.chain() {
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

    /// The main story's quests, in chain order.
    pub fn chain(&self) -> impl DoubleEndedIterator<Item = &Event> + Clone {
        self.events.iter().filter(|e| e.is_chain())
    }

    /// Whether `id` names a chain quest.
    pub fn is_chain_quest(&self, id: &str) -> bool {
        self.event(id).is_some_and(|e| e.is_chain())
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

    /// One of Chorus Tech's picks (664).
    pub fn chorus_pick(&self, id: &str) -> Option<&ChorusPick> {
        self.chorus_tech.iter().find(|p| p.id == id)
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
            Some((t, None)) => &t.label,
            None => id,
        }
    }

    pub fn achievement(&self, id: &str) -> Option<&Achievement> {
        by_id(&self.achievements, &self.ids.achievements, id, |x| &x.id)
    }

    pub fn achievement_row(&self, id: &str) -> Option<&AchievementRow> {
        by_id(&self.achievement_rows, &self.ids.achievement_rows, id, |x| &x.id)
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
