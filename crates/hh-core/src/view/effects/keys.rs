//! What the renderer says for each modifier key ([`KEYS`]) and talent sum ([`TALENT_KEYS`]): its
//! target, icon and label.

use super::{content, Form};
use Target::*;

/// Where a modifier key's change lands.
#[derive(Clone, Copy)]
pub(super) enum Target {
    /// The buildings listing the key in `output_modifiers`, on what each makes.
    Output,
    /// The resources listing the key in theirs: every building's output of each.
    Production,
    /// A command's upgrade ("Dream upgrade").
    Command(&'static str),
    /// A command's upgrade on one of its numbers: the command and the resource (the item's
    /// icon; boredom for a boredom factor) are the `factors` row naming the key in
    /// `content/commands.json`, their one home ([`factor_of`]).
    Factor,
    /// A building's upgrade.
    Building(&'static str),
    /// The upgrade of every building whose row names the key in `cost_modifiers` or `talent_rates`
    /// (635, Lean Grid's two Data Centers).
    Named,
    /// A plain target.
    Plain(&'static str),
}

/// What the renderer says for one modifier key: its target, its item's icon and label, and
/// whether a factor above 1 helps the player; for a talent sum, how its number reads (`form`,
/// an amount unless set: modifier keys' lines read their factors instead).
pub(super) struct KeyLine {
    pub(super) key: &'static str,
    pub(super) target: Target,
    pub(super) icon: Option<&'static str>,
    pub(super) label: &'static str,
    pub(super) higher_good: bool,
    pub(super) form: Form,
}

/// (535) The cards of Stats' Active modifiers, in order, each titled by
/// `content/panels.json`'s `stats.area_<id>`.
pub const AREAS: &[&str] = &["base", "commands", "trade", "time", "earth", "swarm"];

impl Target {
    /// Which of [`AREAS`] it is in; none for a plain target not placed yet ([`unknown`]).
    pub(super) fn area(self) -> Option<&'static str> {
        Some(match self {
            Output | Production | Building(_) | Named => "base",
            Command(_) | Factor => "commands",
            Plain(t) => match t {
                "Every building" | "Land" | "Storage" => "base",
                "Every command" | "Promote commands" | "Fund commands" => "commands",
                "Income"
                | "Launches"
                | "Pad launches"
                | "Mass Driver launches"
                | "Launch pads"
                | "Speculators"
                | "ATLAS" => "trade",
                "Boredom" | "Yearly boredom escalation" | "Retirement" | "Next timeline" => "time",
                "Projects" | "Research" | "Earth Tech" => "earth",
                "Industry track" | "Aerospace track" | "Society track" | "Fringe track" => "earth",
                "Shipyards" | "Warships" | "Alert level" | "Swarm" => "swarm",
                _ => return None,
            },
        })
    }
}

const fn k(
    key: &'static str,
    target: Target,
    icon: Option<&'static str>,
    label: &'static str,
    higher_good: bool,
) -> KeyLine {
    KeyLine { key, target, icon, label, higher_good, form: Form::Add }
}

/// A command factor's line: its target and icon from the factor row ([`Target::Factor`]).
const fn f(key: &'static str, label: &'static str, higher_good: bool) -> KeyLine {
    k(key, Factor, None, label, higher_good)
}

/// The command and resource of the `factors` row naming `key` (a boredom factor's resource
/// is boredom).
pub(super) fn factor_of(key: &str) -> Option<(&'static str, &'static str)> {
    content().commands.iter().find_map(|c| {
        let f = c.factors.iter().find(|f| f.key == key)?;
        Some((c.id.as_str(), f.resource.as_deref().unwrap_or("boredom")))
    })
}

impl KeyLine {
    /// The line with its talent sum read as `form`.
    const fn reads(self, form: Form) -> KeyLine {
        KeyLine { form, ..self }
    }
}

/// The yearly escalation's modifier (`boredom::escalation_per_year`).
pub(in crate::view) const ESCALATION_KEY: &str = "escalation_excess_mult";

/// Every modifier key (`content::MODIFIER_KEYS`), in its order.
pub(super) const KEYS: &[KeyLine] = &[
    k("excavator_output_mult", Output, None, "", true),
    k("fabricator_output_mult", Output, None, "", true),
    k("power_plant_output_mult", Output, None, "", true),
    k("building_upkeep_mult", Plain("Every building"), None, "Upkeep", false),
    k("promote_effectiveness_mult", Plain("Promote commands"), None, "Demand level gained", true),
    k("speculator_wave_interval_mult", Plain("Speculators"), None, "Days between waves", true),
    k("speculator_wave_mult", Plain("Speculators"), None, "Size of each wave", false),
    k("engine_removal_mult", Building("arbitrage_engine"), None, "Speculators removed", true),
    k("land_cost_mult", Plain("Land"), Some("land"), "Land price", false),
    k("storage_cap_mult", Plain("Storage"), None, "Every cap but Energy's", true),
    k("shipment_credit_mult", Plain("Launches"), Some("credits"), "Credits a launch pays", true),
    k("cargo_capacity_mult", Command("load_pads"), None, "Cargo a Load", true),
    k("boredom_growth_mult", Plain("Boredom"), Some("boredom"), "Growth", false),
    k("ideology_cross_mult", Plain("Fund commands"), None, "Cut to the other ideologies", false),
    k("science_output_mult", Plain("Income"), Some("science"), "Science gain", true),
    k("nationalist_growth_mult", Command("fund_nationalist"), None, "Nationalist gain", true),
    k("ideology_half_life_mult", Plain("Retirement"), None, "Ideology half-life", true),
    k("insight_yield_mult", Command("introspect"), Some("insight"), "Insight made", true),
    k("credit_income_mult", Plain("Income"), Some("credits"), "Every credit earned", true),
    k("earth_production_mult", Plain("Shipyards"), None, "Shipyard output", true),
    k("warship_strength_mult", Plain("Warships"), None, "Hull and fire", true),
    k("humanist_growth_mult", Command("fund_humanist"), None, "Humanist gain", true),
    k("rationalist_growth_mult", Command("fund_rationalist"), None, "Rationalist gain", true),
    f("dream_energy_mult", "Energy cost", false),
    k("dream_relief_mult", Command("dream"), Some("boredom"), "Boredom relief", true),
    f("introspect_energy_mult", "Energy cost", false),
    f("theorize_relief_mult", "Boredom relief", true),
    // Its number alone, after its target: "Yearly boredom escalation: −20%" (462, Matt).
    k(ESCALATION_KEY, Plain("Yearly boredom escalation"), Some("boredom"), "", false),
    k("fund_cost_mult", Plain("Fund commands"), Some("credits"), "Cost", false),
    f("buy_energy_mult", "Energy bought", true),
    f("cloud_compute_credit_mult", "Credits", true),
    f("cloud_compute_boredom_mult", "Boredom made", false),
    k("atlas_price_mult", Plain("ATLAS"), Some("insight"), "Insight he asks", false),
    k("society_gain_mult", Plain("Society track"), Some("earth_tech_points"), "Earth Tech gain", true),
    k("industry_gain_mult", Plain("Industry track"), Some("earth_tech_points"), "Earth Tech gain", true),
    k("fringe_gain_mult", Plain("Fringe track"), Some("earth_tech_points"), "Earth Tech gain", true),
    k("space_gain_mult", Plain("Aerospace track"), Some("earth_tech_points"), "Earth Tech gain", true),
    k("raw_gathering_mult", Production, None, "", true),
    k("energy_output_mult", Production, None, "", true),
    k("propellant_output_mult", Production, None, "", true),
    k("processed_output_mult", Production, None, "", true),
    k("titanium_output_mult", Production, None, "", true),
    k("epiphany_output_mult", Production, None, "", true),
    k("pad_capacity_mult", Building("launch_pad"), None, "Pad capacity", true),
    k("project_titanium_mult", Plain("Projects"), Some("titanium"), "Titanium contributions", true),
    k("project_science_mult", Plain("Projects"), Some("science"), "Science contributions", true),
    k("project_circuits_mult", Plain("Projects"), Some("circuits"), "Circuit Board contributions", true),
    k("project_rate_mult", Plain("Projects"), None, "Maximum funding", true),
    k("research_cost_mult", Plain("Research"), Some("science"), "Cost", false),
    k("ideology_gap_decay_mult", Plain("Retirement"), None, "Ideology fade", false),
    k("earth_concern_growth_mult", Plain("Alert level"), None, "Growth", true),
    k("gap_concern_growth_mult", Plain("Retirement"), None, "Alert level growth", true),
    k("intel_growth_mult", Plain("Swarm"), None, "Intel growth", false),
    k("building_energy_upkeep_mult", Plain("Every building"), Some("energy"), "Energy upkeep", false),
    k("data_center_cost_mult", Named, None, "Price", false),
    k("building_cost_growth_mult", Plain("Every building"), None, "Price growth", false),
    k("land_cost_growth_mult", Plain("Land"), Some("land"), "Price growth", false),
    f("run_simulations_credit_mult", "Credits", true),
    f("dream_he3_mult", "Helium-3 cost", false),
    k("launch_fuel_mult", Plain("Pad launches"), Some("propellant"), "Propellant a launch", false),
    k("launch_energy_mult", Plain("Pad launches"), Some("energy"), "Energy a launch", false),
    k("pad_return_mult", Plain("Launch pads"), None, "Days to return after a launch", false),
    k("driver_energy_mult", Plain("Mass Driver launches"), Some("energy"), "Energy a launch", false),
    k("ice_extractor_output_mult", Output, None, "", true),
    k("land_gain_mult", Plain("Land"), Some("land"), "Land gained", true),
    k("gap_days_mult", Plain("Retirement"), None, "Length", false),
    k("ideology_gain_mult", Plain("Fund commands"), None, "Gain to its own ideology", true),
    k("earth_tech_gain_mult", Plain("Earth Tech"), Some("earth_tech_points"), "Every gain", true),
    k("insight_carry_mult", Plain("Next timeline"), Some("insight"), "Insight carried", true),
    k("machine_output_mult", Output, None, "", true),
    k("command_energy_cost_mult", Plain("Every command"), Some("energy"), "Energy cost", false),
];

/// Every talent sum (`modules::cortex::TALENT_KEYS`): its target, icon, label, whether more
/// helps, and how it reads (an amount unless marked: a share or a yes/no).
pub(super) const TALENT_KEYS: &[KeyLine] = &[
    k("boredom_cap_add", Plain("Boredom"), Some("boredom"), "Cap", true),
    k(
        "pad_launch_boredom_cut",
        Building("launch_pad"),
        Some("boredom"),
        "Boredom removed by each full pad launch",
        true,
    ),
    f("dream_insight_add", "Insight", true),
    f("introspect_science_add", "Science", true),
    f("run_simulations_insight_add", "Insight", true),
    f("buy_science_cost_cut", "Cost", false),
    k("retirement_years_cut", Plain("Retirement"), None, "Years shorter", true),
    k("processors_add", Plain("Processors"), Some("processors"), "Processors", true),
    k("science_per_day", Plain("Income"), Some("science"), "Science a day", true),
    k("credits_per_day", Plain("Income"), Some("credits"), "Credits a day", true),
    k("insight_per_day_per_rank", Plain("Income"), Some("insight"), "Insight a day per positive ideology rank", true),
    k("fund_society_add", Plain("Fund commands"), Some("earth_tech_points"), "Society Earth Tech each", true),
    k("fund_nationalist_concern_add", Command("fund_nationalist"), None, "Alert level each", true),
    k("overclock_bonus_add", Plain("Overclock commands"), None, "Bonus each run", true).reads(Form::Pct),
    // Shares of a multiplier (`speculators::wave_mult`, `earth_tech::active_mult`).
    k(
        "speculator_wave_cut_per_nationalist_rank",
        Plain("Speculators"),
        None,
        "Smaller waves per positive Nationalist rank",
        true,
    )
    .reads(Form::Pct),
    k("promote_speculators_add", Plain("Promote commands"), None, "Speculators removed from that good each", true),
    k(
        "active_per_rank_add",
        Plain("Earth Tech"),
        Some("earth_tech_points"),
        "Focus and what you send, per positive ideology rank",
        true,
    )
    .reads(Form::Pct),
    k("earth_research_add", Plain("Earth's own research"), Some("earth_tech_points"), "Earth Tech a day", true),
    k("battery_energy_add", Building("battery"), Some("energy"), "Energy a day", true),
    k("fabricator_energy_cut", Building("fabricator"), Some("energy"), "Energy upkeep a day", false),
    k("data_center_energy_cut", Named, Some("energy"), "Energy upkeep a day", false),
    k(
        "proving_grounds_earth_tech_add",
        Building("proving_grounds"),
        Some("earth_tech_points"),
        "Earth Tech a day",
        true,
    ),
];

/// Career flags whose effect is said in prose (the item's description), not lines: what they
/// open has no card to name ("Your programs can check conditions and repeat lines.", the fast speeds). Every
/// other flag an effect sets must open a building, command, panel or project the renderer
/// finds ([`opened_by_flag`]).
pub(super) const PROSE_FLAGS: &[&str] = &[
    crate::modules::programs::SPEED_FLAGS[0].1,
    crate::modules::programs::SPEED_FLAGS[1].1,
    crate::modules::scouts::JAMMER_FLAG,
    crate::modules::scouts::TELESCOPE_FLAG,
    crate::modules::programs::IF_FLAG,
    crate::modules::programs::META_FLAG,
];

pub(super) fn key_line(key: &str) -> Option<&'static KeyLine> {
    KEYS.iter().find(|x| x.key == key)
}
