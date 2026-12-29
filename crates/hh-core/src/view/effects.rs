//! Effect lines (Matt, Dec 7; 289; docs/rulings/ui-cards.md, *Effect lines*): the one renderer from
//! content's effect data to what a card shows. Each group names its target ("Fabricator
//! upgrade", "Opens command") and lists items in the cards' icon-and-number style ("+50%
//! Circuit Boards"); the client draws them with one component and computes nothing. The same
//! shape on buildings, research, projects, Earth Tech rows and Cortex talents, so a number
//! changed in content changes everywhere. Display only: no rule reads it.
//!
//! What the renderer knows is [`KEYS`] (every modifier key), [`TALENT_KEYS`] (every talent
//! sum) and the effect kinds matched below; [`unknown`] lists what content names that it
//! doesn't, and a test holds it empty.

use serde::Serialize;
use std::borrow::Cow;

use super::{LineMath, Text};
use crate::content::{
    content, Building, BuildingEffect, Condition, FactorOn, Project, ProjectReward, RateOn, Requirement, Research,
    ResearchEffect, TalentEffect, TechEffect, TechWhen, Visibility,
};
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::GameState;

/// One target and what changes on it.
#[derive(Debug, Clone, Serialize)]
pub struct EffectGroup {
    /// "Fabricator upgrade", "New power plants", "Opens command". Empty (495): no heading, its
    /// items alone, as a building's production line (a project's daily production).
    pub target: String,
    /// A condition lines can't say, as prose ("while boredom is above 75% of its cap").
    pub when: Option<String>,
    pub items: Vec<EffectItem>,
    /// (334) The group as a full sentence ("Blueprints research you bought earlier this timeline costs 20%
    /// less."), which a project's card shows in place of its target and items. Written for
    /// every project reward ([`project`]) but what it makes a day (495); none on other cards' groups.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sentence: Option<String>,
    /// (535) What a live modifier affects, the card Stats lists it in ([`AREAS`]); absent on
    /// every other group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub area: Option<&'static str>,
}

/// How an item's number reads.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Form {
    /// A signed percent: `value` is the change (0.5 reads "+50%").
    Pct,
    /// A signed amount ("−0.4", "+2,000").
    Add,
    /// A plain amount ("7").
    Num,
    /// No number: the label alone (an opened building's name).
    Name,
}

/// One item: an icon (a resource's chip), its number, its label.
#[derive(Debug, Clone, Serialize)]
pub struct EffectItem {
    pub icon: Option<Text>,
    pub form: Form,
    pub value: Fx,
    /// Decimal places the number needs at most (a tiny nudge needs more than one).
    pub digits: u8,
    /// After the number: "Circuit Boards", "Credits each", "Buy Power".
    pub label: String,
    /// The change helps the player (shown green) or costs them (red).
    pub good: bool,
    /// The math behind a current value (a building's per-copy number with the player's
    /// bonuses in, a target's total), for its hover; none for a content number.
    pub math: Option<LineMath>,
    /// What makes a live modifier's total (Stats' Active modifiers, Matt Dec 14): each source
    /// other than ×1 and its own change (0.25 reads "+25%"); none elsewhere.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<SourceShare>,
    /// What the number comes to now, as a sentence, for its hover ([`escalation_hover`]);
    /// absent on every other item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hover: Option<String>,
    /// (482) The building, command, research item or project an "Opens ..." item names, whose
    /// own card the client draws for it; absent on every other item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opens: Option<Opened>,
}

/// (482) A thing an item opens: `building`, `command`, `research` or `project`, and its id in
/// the view's list of that kind.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Opened {
    pub kind: &'static str,
    pub id: Text,
}

/// One source of a live modifier and its own change (`factor − 1`).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SourceShare {
    pub label: String,
    pub value: Fx,
}

impl EffectItem {
    fn new(icon: Option<&'static str>, form: Form, value: Fx, label: impl Into<String>, good: bool) -> EffectItem {
        EffectItem {
            icon,
            form,
            value,
            digits: digits(value),
            label: label.into(),
            good,
            math: None,
            sources: Vec::new(),
            hover: None,
            opens: None,
        }
    }
    fn name(label: impl Into<String>) -> EffectItem {
        EffectItem::new(None, Form::Name, Fx::ZERO, label, true)
    }
    /// The name of a thing the card opens, with which one it is.
    fn opened(kind: &'static str, id: &'static str, label: &str) -> EffectItem {
        EffectItem { opens: Some(Opened { kind, id }), ..EffectItem::name(label) }
    }
}

/// The places `x` needs (at least one, at most six), trailing zeros dropped.
fn digits(x: Fx) -> u8 {
    let s = x.to_string();
    s.split_once('.').map_or(0, |(_, f)| f.trim_end_matches('0').len()).clamp(1, 6) as u8
}

fn group(target: impl Into<String>, items: Vec<EffectItem>) -> EffectGroup {
    EffectGroup { target: target.into(), when: None, items, sentence: None, area: None }
}

// A number in a sentence: its size, grouped, decimals trimmed (`view::numbers`).
use super::numbers::size_words as words;

/// A change in factor `f` as a percent's size ("20%" for 0.8 or 1.2).
pub(super) fn pct(f: Fx) -> String {
    format!("{}%", words((f - Fx::ONE).mul_int(100)))
}

/// Names in a sentence: "A", "A and B", "A, B and C".
pub(super) fn listed(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// (334) A modifier key at factor `f` as a project card's sentence: `None` for a key no
/// project reward uses yet (the check `every_project_effect_but_production_reads_as_a_sentence` names it).
fn modifier_sentence(key: &str, f: Fx) -> Option<String> {
    let up = f > Fx::ONE;
    let more = if up { "more" } else { "less" };
    let p = pct(f);
    let cmd = command_name;
    Some(match key {
        "cloud_compute_credit_mult" => format!("{} pays {p} {more} credits.", cmd("cloud_compute")),
        "run_simulations_credit_mult" => format!("{} pays {p} {more} credits.", cmd("run_simulations")),
        "fund_cost_mult" => format!("Fund commands cost {p} {more}."),
        // 428: Introspect's alone (`cortex::YIELD_KEY` scales a command's own Insight; a talent's
        // extra Insight is added after it).
        "insight_yield_mult" => format!("{} makes {p} {more} Insight.", cmd("introspect")),
        "land_cost_mult" => format!("Land costs {p} {more}."),
        // Every land gain (`economy::land_gain`): a purchase's and a run's starting land.
        "land_gain_mult" => {
            format!("You gain {p} {more} land from each purchase and at each run's start, rounded down.")
        }
        // The share of its gap to full demand each Promote closes (`demand::promote_share`).
        "promote_effectiveness_mult" => format!("Each Promote raises demand {p} {more}."),
        "speculator_wave_interval_mult" => {
            format!("Speculator waves come {p} {} apart.", if up { "further" } else { "less far" })
        }
        "earth_production_mult" => format!("Shipyard output is {p} {}.", if up { "higher" } else { "lower" }),
        // 499: all the science the player makes, Buy Science's never.
        "science_output_mult" => format!("You make {p} {more} Science."),
        "excavator_output_mult" | "fabricator_output_mult" | "power_plant_output_mult" => {
            let (bs, res) = output_of(key);
            let names: Vec<String> = bs.iter().map(|b| building_name_n(&b.id, 2).to_string()).collect();
            let res: Vec<String> = res.iter().map(|r| res_name(r)).collect();
            format!("{} make {p} {more} {}.", listed(&names), listed(&res))
        }
        _ => return None,
    })
}

/// (334) What a group of things opened reads as: "Opens the Dream command."
fn opens_sentence(g: &EffectGroup) -> Option<String> {
    let names: Vec<String> = g.items.iter().map(|i| i.label.clone()).collect();
    let n = listed(&names);
    let kind = match g.target.as_str() {
        "Opens building" => " building",
        "Opens buildings" => " buildings",
        "Opens command" => " command",
        "Opens commands" => " commands",
        "Opens project" if names.len() > 1 => " projects",
        "Opens project" => " project",
        "Opens research" => " research",
        "Opens" => "",
        _ => return None,
    };
    Some(format!("Opens the {n}{kind}."))
}

/// A sentence with its full stop.
fn stopped(s: &str) -> String {
    let s = s.trim();
    if s.ends_with(['.', '!', '?']) {
        s.to_string()
    } else {
        format!("{s}.")
    }
}

/// Where a modifier key's change lands.
#[derive(Clone, Copy)]
enum Target {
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
    /// A plain target.
    Plain(&'static str),
}

/// What the renderer says for one modifier key: its target, its item's icon and label, and
/// whether a factor above 1 helps the player; for a talent sum, how its number reads (`form`,
/// an amount unless set: modifier keys' lines read their factors instead).
struct KeyLine {
    key: &'static str,
    target: Target,
    icon: Option<&'static str>,
    label: &'static str,
    higher_good: bool,
    form: Form,
}

/// (535) The cards of Stats' Active modifiers, in order, each titled by
/// `content/panels.json`'s `stats.area_<id>`.
pub const AREAS: &[&str] = &["base", "commands", "trade", "time", "earth", "swarm"];

impl Target {
    /// Which of [`AREAS`] it is in; none for a plain target not placed yet ([`unknown`]).
    fn area(self) -> Option<&'static str> {
        Some(match self {
            Output | Production | Building(_) => "base",
            Command(_) | Factor => "commands",
            Plain(t) => match t {
                "Every building" | "Land" | "Storage" => "base",
                "Promote commands" | "Fund commands" => "commands",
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
fn factor_of(key: &str) -> Option<(&'static str, &'static str)> {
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

use Target::*;

/// The yearly escalation's modifier (`boredom::escalation_per_year`).
pub(super) const ESCALATION_KEY: &str = "escalation_excess_mult";

/// Every modifier key (`content::MODIFIER_KEYS`), in its order.
const KEYS: &[KeyLine] = &[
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
    f("buy_power_energy_mult", "Energy bought", true),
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
    k("data_center_cost_mult", Building("data_center"), None, "Price", false),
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
];

/// Every talent sum (`modules::cortex::TALENT_KEYS`): its target, icon, label, whether more
/// helps, and how it reads (an amount unless marked: a share or a yes/no).
const TALENT_KEYS: &[KeyLine] = &[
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
    k("overclock_days_add", Plain("Overclock commands"), None, "Days", true),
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
const PROSE_FLAGS: &[&str] = &[
    crate::view::FAST_SPEEDS_FLAG,
    crate::modules::scouts::JAMMER_FLAG,
    crate::modules::scouts::TELESCOPE_FLAG,
    "dyson_complete",
    crate::modules::programs::IF_FLAG,
    crate::modules::programs::META_FLAG,
];

fn key_line(key: &str) -> Option<&'static KeyLine> {
    KEYS.iter().find(|x| x.key == key)
}

fn res_name(id: &str) -> String {
    content().resource(id).map_or(id, |r| r.name.as_str()).to_string()
}

fn res_icon(id: &str) -> Option<Text> {
    content().resource(id).map(|r| r.id.as_str())
}

fn upgrade(name: &str) -> String {
    format!("{name} upgrade")
}

fn command_name(id: &str) -> &'static str {
    content().command(id).map_or("", |c| c.name.as_str())
}

fn building_name(id: &str) -> &'static str {
    content().building(id).map_or("", |b| b.name.as_str())
}

/// A building's name for a count of `n` (322: Foundation Grant's "2 Solar Panel"): an `s`
/// added past one, unless the name already ends in one ("Regolith Electrolysis").
fn building_name_n(id: &str, n: u32) -> &'static str {
    static PLURALS: std::sync::OnceLock<std::collections::BTreeMap<&'static str, &'static str>> =
        std::sync::OnceLock::new();
    let name = building_name(id);
    if n == 1 || name.ends_with('s') {
        return name;
    }
    let plurals = PLURALS.get_or_init(|| {
        content()
            .buildings
            .iter()
            .map(|b| (b.id.as_str(), &*Box::leak(format!("{}s", b.name).into_boxed_str())))
            .collect()
    });
    plurals.get(id).copied().unwrap_or(name)
}

/// The buildings that make energy: the power plants (289).
fn power_plants() -> Vec<&'static str> {
    content().buildings.iter().filter(|b| b.produces.contains_key("energy")).map(|b| b.id.as_str()).collect()
}

/// A set of buildings as a target's words: "Fabricator", "power plants", "A and B".
fn buildings_words(ids: &[&str], plural: bool) -> String {
    let plants = power_plants();
    if ids.len() > 1 && ids.len() == plants.len() && ids.iter().all(|b| plants.contains(b)) {
        return if plural { "power plants".to_string() } else { "Power plant".to_string() };
    }
    let names: Vec<&str> = ids.iter().map(|b| building_name(b)).collect();
    names.join(" and ")
}

/// Every modifier off 1 now, as its group (Stats' Active modifiers, 297), groups with one
/// target and condition merged; a key the renderer doesn't know (none: `unknown` holds it)
/// reads its display name. Each item carries its key's sources other than ×1 (Matt, Dec 14).
/// (535) In the order of [`AREAS`], what each affects.
pub fn active_modifiers(r: &Rules, g: &GameState) -> Vec<EffectGroup> {
    let mut groups = merged(
        crate::content::MODIFIER_KEYS
            .iter()
            // 493: Introspect's Insight only once the Cortex is open, as on Ideologies.
            .filter(|&&k| k != crate::modules::cortex::YIELD_KEY || crate::modules::cortex::unlocked(g))
            .filter_map(|&k| {
                // 516: a wave's size also takes the talent's cut per Nationalist rank, no key's.
                let wave = k == "speculator_wave_mult";
                let f = if wave {
                    crate::modules::speculators::wave_mult(r, g)
                } else {
                    crate::modifiers::modifier(r, g, k)
                };
                (f != Fx::ONE).then(|| {
                    let mut grp = modifier(k, f).unwrap_or_else(|| {
                        let label = crate::modifiers::display_name_or_words(k);
                        group(label, vec![EffectItem::new(None, Form::Pct, f - Fx::ONE, "", true)])
                    });
                    grp.area = key_line(k).and_then(|kl| kl.target.area());
                    let ranked = if wave { crate::modules::speculators::rank_cuts(r, g) } else { Vec::new() };
                    let sources: Vec<SourceShare> = crate::modifiers::modifier_sources(r, g, k)
                        .into_iter()
                        .chain(ranked)
                        .filter(|&(_, x)| x != Fx::ONE)
                        .map(|(s, x)| SourceShare { label: s.short_label(), value: x - Fx::ONE })
                        .collect();
                    for item in &mut grp.items {
                        item.sources = sources.clone();
                        item.hover = (k == ESCALATION_KEY).then(|| escalation_hover(r, f, Fx::ONE));
                    }
                    grp
                })
            })
            .chain(resistance_group(r, g))
            .collect(),
    );
    groups.sort_by_key(|x| AREAS.iter().position(|a| x.area == Some(a)));
    groups
}

/// (462, Matt) What the yearly escalation adds with its modifier at `now` against at `was`:
/// "Each year after day 2,000 adds 20% to boredom growth instead of 25%.", to a tenth of a
/// percent. The rule is `boredom::escalation_per_year`'s.
fn escalation_hover(r: &Rules, now: Fx, was: Fx) -> String {
    let b = &r.p.boredom;
    let adds = |k: Fx| words(((b.escalation_per_year - Fx::ONE) * k).mul_int(1000).round_whole().mul_ratio(1, 10));
    let day = b.phase_days.last().map_or(0, |d| *d as i64);
    format!(
        "Each year after day {} adds {}% to boredom growth instead of {}%.",
        super::numbers::grouped(day),
        adds(now),
        adds(was)
    )
}

/// (371) Boredom resistance as an active modifier: the career's longest run cuts boredom
/// growth, beside the `boredom_growth_mult` key's sources (merged into its group).
fn resistance_group(r: &Rules, g: &GameState) -> Option<EffectGroup> {
    let change = crate::modules::career::boredom_resistance(r, g) - Fx::ONE;
    (change != Fx::ZERO).then(|| {
        let mut item = EffectItem::new(Some("boredom"), Form::Pct, change, "Growth", change < Fx::ZERO);
        item.sources = vec![SourceShare { label: "Longest run".to_string(), value: change }];
        EffectGroup { area: Plain("Boredom").area(), ..group("Boredom", vec![item]) }
    })
}

/// The buildings whose output modifier `key` scales, and the resources they make, each once.
fn output_of(key: &str) -> (Vec<&'static Building>, Vec<&'static str>) {
    let bs: Vec<&'static Building> =
        content().buildings.iter().filter(|b| b.output_modifiers.iter().any(|x| x == key)).collect();
    let mut res: Vec<&'static str> = Vec::new();
    for b in &bs {
        for r in b.produces.keys() {
            if !res.contains(&r.as_str()) {
                res.push(r);
            }
        }
    }
    (bs, res)
}

/// A modifier key at factor `f` (the change `f − 1`), as its group; `None` for a key the
/// renderer doesn't know.
pub fn modifier(key: &str, f: Fx) -> Option<EffectGroup> {
    let kl = key_line(key)?;
    let change = f - Fx::ONE;
    let good = (change > Fx::ZERO) == kl.higher_good;
    let c = content();
    Some(match kl.target {
        Output => {
            let (bs, res) = output_of(key);
            let ids: Vec<&str> = bs.iter().map(|b| b.id.as_str()).collect();
            let items =
                res.iter().map(|r| EffectItem::new(res_icon(r), Form::Pct, change, res_name(r), good)).collect();
            group(upgrade(&buildings_words(&ids, false)), items)
        }
        Production => {
            let items = c
                .resources
                .iter()
                .filter(|r| r.output_modifiers.iter().any(|x| x == key))
                .map(|r| EffectItem::new(Some(r.id.as_str()), Form::Pct, change, r.name.clone(), good))
                .collect();
            group("Production", items)
        }
        Command(id) => {
            group(upgrade(command_name(id)), vec![EffectItem::new(kl.icon, Form::Pct, change, kl.label, good)])
        }
        Factor => {
            let (id, res) = factor_of(key)?;
            group(upgrade(command_name(id)), vec![EffectItem::new(Some(res), Form::Pct, change, kl.label, good)])
        }
        Building(id) => {
            group(upgrade(building_name(id)), vec![EffectItem::new(kl.icon, Form::Pct, change, kl.label, good)])
        }
        Plain(t) => group(t, vec![EffectItem::new(kl.icon, Form::Pct, change, kl.label, good)]),
    })
}

/// A talent sum's change `x` as its group.
fn talent_sum(key: &str, x: Fx) -> Option<EffectGroup> {
    let kl = TALENT_KEYS.iter().find(|t| t.key == key)?;
    // (449) A building's upkeep cut, and a command's cost cut (500), is held as what it takes
    // off: shown as the change.
    let rates = content().buildings.iter().flat_map(|b| &b.talent_rates);
    let mut factors = content().commands.iter().flat_map(|c| &c.factors);
    let cut = rates.into_iter().any(|t| t.key == key && t.on == RateOn::Upkeep)
        || factors.any(|f| f.key == key && f.on == FactorOn::Cut);
    let x = if cut { Fx::ZERO - x } else { x };
    let good = (x > Fx::ZERO) == kl.higher_good;
    let (target, icon) = match kl.target {
        Command(id) => (upgrade(command_name(id)), kl.icon),
        Factor => {
            let (id, res) = factor_of(key)?;
            (upgrade(command_name(id)), Some(res))
        }
        Building(id) => (upgrade(building_name(id)), kl.icon),
        Plain(t) => (t.to_string(), kl.icon),
        Output | Production => return None,
    };
    Some(group(target, vec![EffectItem::new(icon, kl.form, x, kl.label, good)]))
}

/// Groups with the same target and condition merged, in first-seen order.
fn merged(gs: Vec<EffectGroup>) -> Vec<EffectGroup> {
    let mut out: Vec<EffectGroup> = Vec::new();
    for g in gs {
        match out.iter_mut().find(|x| x.target == g.target && x.when == g.when) {
            Some(x) => {
                x.items.extend(g.items);
                // (334) Sentences run on, one after another.
                x.sentence = match (x.sentence.take(), g.sentence) {
                    (Some(a), Some(b)) => Some(format!("{a} {b}")),
                    (a, b) => a.or(b),
                };
            }
            None => out.push(g),
        }
    }
    out
}

/// What holding career flag `flag` opens: buildings, commands, panels and projects naming it.
fn opened_by_flag(flag: &str) -> Vec<EffectGroup> {
    let c = content();
    let mut out = opened_by(&Requirement::Flag { flag: flag.to_string() });
    let ps: Vec<EffectItem> = c
        .nav
        .iter()
        .filter(|n| matches!(&n.visible, crate::content::NavCondition::Flag { flag: f } if f == flag))
        .map(|n| EffectItem::name(format!("{} view", n.name)))
        .collect();
    if !ps.is_empty() {
        out.push(group("Opens", ps));
    }
    let pj: Vec<EffectItem> = c
        .projects
        .iter()
        .filter(|p| matches!(&p.unlock, Condition::FlagSet { flag: f } if f == flag))
        .map(|p| EffectItem::opened("project", &p.id, &p.name))
        .collect();
    if !pj.is_empty() {
        out.push(group("Opens project", pj));
    }
    out
}

/// `c` is holding Earth Tech row or part `id`, alone or as one part of an `all_now` (428:
/// AEGIS needs its capstone row and Earth's Armada started).
fn needs_tech(c: &Condition, id: &str) -> bool {
    match c {
        Condition::EarthTech { tech } => tech == id,
        Condition::AllNow { all } => all.iter().any(|x| needs_tech(x, id)),
        _ => false,
    }
}

/// What an Earth Tech row or part `id` opens beside its effects: the projects whose unlock
/// is holding it, the research it makes visible.
fn opened_by_tech(id: &str) -> Vec<EffectGroup> {
    let c = content();
    let mut out = Vec::new();
    let pj: Vec<EffectItem> = c
        .projects
        .iter()
        .filter(|p| needs_tech(&p.unlock, id))
        .map(|p| EffectItem::opened("project", &p.id, &p.name))
        .collect();
    if !pj.is_empty() {
        out.push(group("Opens project", pj));
    }
    let rs: Vec<EffectItem> = c
        .research
        .iter()
        .filter(|x| matches!(&x.visible_when, Visibility::EarthTech { tech } if tech == id))
        .map(|x| EffectItem::opened("research", &x.id, &x.name))
        .collect();
    if !rs.is_empty() {
        out.push(group("Opens research", rs));
    }
    out
}

/// An Earth Tech row's (or part's, or add-on's) effects and what it opens (`id`: the row or
/// part whose holding opens things; none for an add-on).
pub fn tech(effects: &[TechEffect], id: Option<&str>) -> Vec<EffectGroup> {
    let mut out = Vec::new();
    for e in effects {
        match e {
            TechEffect::Modifier { key, value, when } => {
                if let Some(mut g) = modifier(key, *value) {
                    g.when = when.as_ref().map(when_text);
                    out.push(g);
                }
            }
            TechEffect::CommandOutputAdd { command, resource, value } => {
                out.push(group(
                    upgrade(command_name(command)),
                    vec![EffectItem::new(res_icon(resource), Form::Add, *value, res_name(resource), true)],
                ));
            }
            TechEffect::SciencePerScout { value } => out.push(group(
                "Swarm scouts alive",
                vec![EffectItem::new(Some("science"), Form::Add, *value, "Science a day each", true)],
            )),
            TechEffect::Flag { flag } => out.extend(opened_by_flag(flag)),
            TechEffect::Ship { ship } => {
                // Its card is the project that builds one (the Ships group's).
                let builds = content()
                    .projects
                    .iter()
                    .find(|p| p.rewards.iter().any(|w| matches!(w, ProjectReward::Ship { ship: s } if s == ship)));
                let name = super::ship_name(ship);
                let item =
                    builds.map_or_else(|| EffectItem::name(name), |p| EffectItem::opened("project", &p.id, name));
                out.push(group("Opens warship", vec![item]));
            }
            TechEffect::Axiom { sector } => out.push(group(
                "Cortex",
                vec![EffectItem::new(
                    None,
                    Form::Add,
                    Fx::ONE,
                    format!("{} Axiom", crate::modules::cortex::sector_name(sector)),
                    true,
                )],
            )),
            TechEffect::TalentPoints { amount } => {
                let s = if *amount == 1 { "" } else { "s" };
                let n = Fx::from_int(i64::from(*amount));
                out.push(group("Cortex", vec![EffectItem::new(None, Form::Add, n, format!("Talent point{s}"), true)]));
            }
        }
    }
    if let Some(id) = id {
        out.extend(opened_by_tech(id));
    }
    merged(out)
}

/// A row's condition in prose (271's `when`).
fn when_text(w: &TechWhen) -> String {
    match w {
        TechWhen::BoredomAbove { share } => {
            format!("while boredom is above {}% of its cap", super::projects::two_places(share.mul_int(100)))
        }
        TechWhen::ProjectCompleted { project } => {
            format!("once {} is complete", content().project(project).map_or(project.as_str(), |p| p.name.as_str()))
        }
        TechWhen::All { all } => all.iter().map(when_text).collect::<Vec<_>>().join(", "),
    }
}

/// A research item's effects and what it opens.
pub fn research(item: &Research) -> Vec<EffectGroup> {
    research_now(item, true)
}

/// [`research_now`] on its card, with what its escalation cut comes to this run on the line's
/// hover: against the tiers held now, or for one bought this run against the others held.
pub fn research_card(r: &Rules, g: &GameState, item: &Research, act_2: bool) -> Vec<EffectGroup> {
    let mut out = research_now(item, act_2);
    let cut = item.effects().iter().find_map(|e| match e {
        ResearchEffect::Modifier { key, value } if key == ESCALATION_KEY => Some(*value),
        ResearchEffect::Modifiers { values } => values.get(ESCALATION_KEY).copied(),
        _ => None,
    });
    if let Some(cut) = cut {
        let held = crate::modifiers::modifier(r, g, ESCALATION_KEY);
        let (now, was) = if g.run.research.contains(&item.id) { (held, held / cut) } else { (held * cut, held) };
        let line = modifier(ESCALATION_KEY, cut).map(|x| x.target);
        for grp in out.iter_mut().filter(|x| Some(&x.target) == line.as_ref()) {
            for i in &mut grp.items {
                i.hover = Some(escalation_hover(r, now, was));
            }
        }
    }
    // A building that waits on a quest too says so until the quest is done (Matt, 544).
    for i in out.iter_mut().flat_map(|x| &mut x.items) {
        let Some(b) = i.opens.as_ref().filter(|o| o.kind == "building").and_then(|o| content().building(o.id)) else {
            continue;
        };
        let quest = b.requires.parts().iter().find_map(|p| match p {
            Requirement::QuestCompleted { quest } if !g.career.completed_quests.contains(quest) => Some(quest),
            _ => None,
        });
        if let Some(q) = quest {
            i.label = format!("{} (after {})", b.name, super::requires::quest_name(q));
        }
    }
    out
}

/// [`research`] on its card: before Act 2 (`act_2` false) it names no research that waits for it
/// (458: Conditional Logic is bought in Act 1, Metaprogramming opens in Act 2).
pub fn research_now(item: &Research, act_2: bool) -> Vec<EffectGroup> {
    let c = content();
    let mut out = Vec::new();
    for e in item.effects() {
        match e {
            ResearchEffect::CommandCostOverride { command, resource, value } => {
                let was = c.command(command).and_then(|x| x.costs.get(resource)).copied().unwrap_or(Fx::ZERO);
                let d = *value - was;
                out.push(group(
                    upgrade(command_name(command)),
                    vec![EffectItem::new(
                        res_icon(resource),
                        Form::Add,
                        d,
                        format!("{} cost", res_name(resource)),
                        d < Fx::ZERO,
                    )],
                ))
            }
            ResearchEffect::OverclockCap { value } => out.push(group(
                "Overclock commands",
                vec![EffectItem::new(None, Form::Pct, *value - Fx::ONE, "Bonus at most", true)],
            )),
            ResearchEffect::LoadPerExecution { value } => out.push(group(
                upgrade(command_name("load_pads")),
                vec![EffectItem::new(None, Form::Num, *value, "Cargo each Load", true)],
            )),
            ResearchEffect::RevealDemand => out.push(group("Markets", vec![EffectItem::name("Exact demand shown")])),
            ResearchEffect::RevealForecast => {
                out.push(group("Adversaries", vec![EffectItem::name("Next actions forecast")]))
            }
            ResearchEffect::CareerFlag { flag } => out.extend(opened_by_flag(flag)),
            ResearchEffect::Modifier { key, value } => out.extend(modifier(key, *value)),
            ResearchEffect::Modifiers { values } => {
                out.extend(values.iter().filter_map(|(key, value)| modifier(key, *value)))
            }
            ResearchEffect::BuildingOutputAdd { building, resource, value } => out.push(group(
                upgrade(building_name(building)),
                vec![EffectItem::new(res_icon(resource), Form::Add, *value, res_name(resource), true)],
            )),
            ResearchEffect::BuildingScale { building, value } => {
                // Its output a gain and its upkeep a cost, each by the same percent (386).
                let d = *value - Fx::ONE;
                let made = c.building(building).into_iter().flat_map(|b| b.produces.keys());
                let burned = c.building(building).into_iter().flat_map(|b| b.upkeep.keys());
                let items = made
                    .map(|res| EffectItem::new(res_icon(res), Form::Pct, d, res_name(res), d > Fx::ZERO))
                    .chain(burned.map(|res| {
                        EffectItem::new(res_icon(res), Form::Pct, d, format!("{} upkeep", res_name(res)), d < Fx::ZERO)
                    }))
                    .collect();
                out.push(group(upgrade(building_name(building)), items))
            }
            ResearchEffect::BuildingCostAdd { buildings, resource, value } => {
                let ids: Vec<&str> = buildings.iter().map(String::as_str).collect();
                out.push(group(
                    format!("New {}", buildings_words(&ids, true)),
                    vec![EffectItem::new(
                        res_icon(resource),
                        Form::Add,
                        *value,
                        format!("{} each", res_name(resource)),
                        false,
                    )],
                ))
            }
            // Not every one: the row's `except` list and buildings at the growth
            // floor are left out (`economy::growth_cut_applies`).
            ResearchEffect::BuildingGrowthCut { amount, .. } => out.push(group(
                "Most buildings",
                vec![EffectItem::new(None, Form::Add, -*amount, "Price growth per copy", true)],
            )),
            ResearchEffect::All { .. } => {}
        }
    }
    out.extend(opened_by(&Requirement::Research { research: item.id.clone() }));
    out.extend(opened_by_research(&item.id, act_2));
    merged(out)
}

/// `c` is having completed research `id`, alone or as one part of an `all_now`.
fn needs_research(c: &Condition, id: &str) -> bool {
    match c {
        Condition::ResearchCompleted { research } => research == id,
        Condition::AllNow { all } => all.iter().any(|x| needs_research(x, id)),
        _ => false,
    }
}

/// `v` is having bought research `id`, alone or as one part of an `all_of`.
fn shown_by_research(v: &Visibility, id: &str) -> bool {
    match v {
        Visibility::ResearchPurchased { research } => research == id,
        Visibility::AllOf { all } => all.iter().any(|x| shown_by_research(x, id)),
        _ => false,
    }
}

/// `v` waits for the flag Act 1's end sets.
fn waits_for_act_2(v: &Visibility) -> bool {
    match v {
        Visibility::Flag { flag } => flag == crate::modules::timeline::REVEAL_FLAG,
        Visibility::AllOf { all } => all.iter().any(waits_for_act_2),
        _ => false,
    }
}

/// (429) What buying research `id` opens beside buildings and commands, as an Earth Tech row
/// lists them ([`opened_by_tech`]): the projects whose unlock is having it, and the research
/// it is a requirement of or makes visible.
fn opened_by_research(id: &str, act_2: bool) -> Vec<EffectGroup> {
    let c = content();
    let mut out = Vec::new();
    let pj: Vec<EffectItem> = c
        .projects
        .iter()
        .filter(|p| needs_research(&p.unlock, id))
        .map(|p| EffectItem::opened("project", &p.id, &p.name))
        .collect();
    if !pj.is_empty() {
        out.push(group("Opens project", pj));
    }
    let rs: Vec<EffectItem> = c
        .research
        .iter()
        .filter(|x| x.requires.as_deref() == Some(id) || shown_by_research(&x.visible_when, id))
        .filter(|x| act_2 || !waits_for_act_2(&x.visible_when))
        .map(|x| EffectItem::opened("research", &x.id, &x.name))
        .collect();
    if !rs.is_empty() {
        out.push(group("Opens research", rs));
    }
    out
}

/// The buildings and commands whose requirement is `req`, alone or as one part of an `all_of`.
fn opened_by(req: &Requirement) -> Vec<EffectGroup> {
    let c = content();
    let mut out = Vec::new();
    let bs: Vec<EffectItem> = c
        .buildings
        .iter()
        .filter(|b| b.requires.parts().contains(req))
        .map(|b| EffectItem::opened("building", &b.id, &b.name))
        .collect();
    if !bs.is_empty() {
        out.push(group(if bs.len() > 1 { "Opens buildings" } else { "Opens building" }, bs));
    }
    let cs: Vec<EffectItem> = c
        .commands
        .iter()
        .filter(|x| x.requires.parts().contains(req))
        .map(|x| EffectItem::opened("command", &x.id, &x.name))
        .collect();
    if !cs.is_empty() {
        out.push(group(if cs.len() > 1 { "Opens commands" } else { "Opens command" }, cs));
    }
    out
}

/// What a project's excess sells for before the credit factor, if it sells any.
fn sale(p: &Project) -> Option<Fx> {
    p.rewards.iter().find_map(|x| match x {
        ProjectReward::SellExcess { credits, .. } => Some(*credits),
        _ => None,
    })
}

/// `p` with what its excess sells for as the credits paid now (489): the factor every credit
/// takes in (`income::credit_factor`), to a thousandth, as the sentences read it. (516) So a
/// command it replaces, at what that would cost and give now (Buy Power's talent).
pub(super) fn as_paid<'a>(r: &Rules, g: &GameState, p: &'a Project) -> Cow<'a, Project> {
    let replaces = |x: &ProjectReward| matches!(x, ProjectReward::ReplaceCommand { .. });
    if sale(p).is_none() && !p.rewards.iter().any(replaces) {
        return Cow::Borrowed(p);
    }
    let mut now = p.clone();
    for x in &mut now.rewards {
        match x {
            ProjectReward::SellExcess { credits, .. } => {
                *credits =
                    (*credits * crate::modules::income::credit_factor(r, g)).round_to(Fx::ONE.mul_ratio(1, 1000));
            }
            ProjectReward::ReplaceCommand { command, costs, produces } => {
                if let Some(c) = content().command(command) {
                    (*costs, *produces) = crate::modules::programs::flows_of(r, g, c, costs, produces);
                }
            }
            _ => {}
        }
    }
    Cow::Owned(now)
}

/// [`project`] as its card shows it now (489): [`as_paid`], with the math on the item; what
/// `times` completions give together, for Stats (521).
pub(super) fn project_now(r: &Rules, g: &GameState, p: &Project, times: u32) -> Vec<EffectGroup> {
    let factors = super::stock::credit_factors(r, g);
    let mut groups = project_times(r, &as_paid(r, g, p), times);
    let (Some(base), false) = (sale(p), factors.is_empty()) else { return groups };
    let paid = base * crate::modules::income::credit_factor(r, g);
    for i in groups.iter_mut().flat_map(|x| &mut x.items).filter(|i| i.label == SOLD_LABEL) {
        i.math = Some(LineMath { base, factors: factors.clone(), value: paid });
    }
    groups
}

/// What a `sell_excess` reward's item reads after its number.
const SOLD_LABEL: &str = "Credits each";

/// A project's rewards. `r`: the shipped figures a sentence reads (a market's resting demand).
pub fn project(r: &Rules, p: &Project) -> Vec<EffectGroup> {
    project_times(r, p, 1)
}

/// `reward` with the amount `times` completions give, as the rules stack them
/// (`projects::stacked`, `earth_research`, `focus_added`, `starting_bonus`, `projects::day`); a
/// kind that doesn't stack, or has no amount (a ship: [`project_times`] counts them), as it is.
fn summed(reward: &ProjectReward, times: u32) -> ProjectReward {
    let n = i64::from(times);
    let mut x = reward.clone();
    match &mut x {
        ProjectReward::StartingBuildings { buildings } => {
            buildings.values_mut().for_each(|b| *b = b.saturating_mul(times))
        }
        ProjectReward::Modifier { value, .. } => *value = crate::modules::projects::stacked(*value, times),
        ProjectReward::EarthTechPerDay { amount, .. }
        | ProjectReward::EarthResearchPerDay { amount }
        | ProjectReward::FocusAdd { amount }
        | ProjectReward::ProducePerDay { amount, .. } => *amount = amount.mul_int(n),
        _ => {}
    }
    x
}

/// [`project`], what `times` completions give together.
fn project_times(r: &Rules, p: &Project, times: u32) -> Vec<EffectGroup> {
    let c = content();
    let mut out: Vec<EffectGroup> = Vec::new();
    for reward in &p.rewards {
        let reward = &summed(reward, times);
        let start = out.len();
        match reward {
            ProjectReward::StartingBuildings { buildings } => out.push(group(
                "Every run starts with",
                buildings
                    .iter()
                    .map(|(b, n)| {
                        EffectItem::new(None, Form::Num, Fx::from_int(i64::from(*n)), building_name_n(b, *n), true)
                    })
                    .collect(),
            )),
            ProjectReward::Modifier { key, value } => out.extend(modifier(key, *value)),
            // A flag's reward says what it gives in its own words (`text`): prose.
            ProjectReward::Flag { text, flag } => {
                let opens = opened_by_flag(flag);
                if opens.is_empty() {
                    out.push(group("Gives", vec![EffectItem::name(text)]));
                } else {
                    out.extend(opens);
                }
            }
            ProjectReward::StartingResearch { research } => out.push(group(
                "Every run starts with",
                research
                    .iter()
                    .map(|x| EffectItem::name(c.research_item(x).map_or(x.as_str(), |r| r.name.as_str())))
                    .collect(),
            )),
            ProjectReward::BoredomModifiers { command_boredom } => {
                for (cmd, v) in command_boredom {
                    let was = c.command(cmd).map_or(Fx::ZERO, |x| x.boredom);
                    let d = *v - was;
                    out.push(group(
                        upgrade(command_name(cmd)),
                        vec![EffectItem::new(Some("boredom"), Form::Add, d, "Boredom", d < Fx::ZERO)],
                    ));
                }
            }
            ProjectReward::CommandCosts { command, costs } => out.push(group(
                upgrade(command_name(command)),
                costs
                    .iter()
                    .map(|(res, v)| {
                        EffectItem::new(res_icon(res), Form::Add, *v, format!("{} cost", res_name(res)), false)
                    })
                    .collect(),
            )),
            ProjectReward::ReplaceCommand { command, costs, produces } => {
                let of = |m: &'static str, x: &crate::content::Amounts, form: Form, good: bool| -> Vec<EffectItem> {
                    x.iter()
                        .map(|(res, v)| EffectItem::new(res_icon(res), form, *v, format!("{}{m}", res_name(res)), good))
                        .collect()
                };
                let mut items = of(" cost", costs, Form::Num, false);
                items.extend(of("", produces, Form::Add, true));
                out.push(group(format!("Replaces {}", command_name(command)), items));
            }
            ProjectReward::SellExcess { resource, credits } => out.push(group(
                format!("{} past its cap sells", res_name(resource)),
                vec![EffectItem::new(Some("credits"), Form::Add, *credits, SOLD_LABEL, true)],
            )),
            ProjectReward::DemandMult { good, value } => out.push(group(
                "At every launch",
                vec![EffectItem::new(
                    res_icon(good),
                    Form::Pct,
                    *value - Fx::ONE,
                    format!("{} launch pay", res_name(good)),
                    true,
                )],
            )),
            ProjectReward::DemandNudge { amount } => {
                let (was, now) = crate::modules::demand::nudged_rest(r, *amount);
                out.push(group(
                    "Every market",
                    vec![EffectItem::new(None, Form::Pct, now - was, "Resting demand", true)],
                ))
            }
            ProjectReward::StartingResources { resources } => out.push(group(
                "Every run starts with",
                resources
                    .iter()
                    .map(|(res, v)| EffectItem::new(res_icon(res), Form::Add, *v, res_name(res), true))
                    .collect(),
            )),
            ProjectReward::ResearchDiscount { mult, category } => out.push(group(
                "Research",
                vec![EffectItem::new(
                    Some("science"),
                    Form::Pct,
                    *mult - Fx::ONE,
                    match category {
                        Some(cat) => format!("Cost of {cat} research bought earlier this timeline"),
                        None => "Cost of research bought earlier this timeline".to_string(),
                    },
                    true,
                )],
            )),
            ProjectReward::ProducePerDay { resource, amount } => out.push(group(
                "",
                vec![EffectItem::new(
                    res_icon(resource),
                    Form::Add,
                    *amount,
                    format!("{}/day", res_name(resource)),
                    true,
                )],
            )),
            ProjectReward::LandOwnedAdd { share } => out.push(group(
                "Land",
                vec![EffectItem::new(res_icon("land"), Form::Pct, *share, "Of the land you own, once, free", true)],
            )),
            ProjectReward::EarthTechPerDay { track, amount } => out.push(group(
                format!("{} track", c.earth_tech_track(track).map_or(track.as_str(), |t| t.name.as_str())),
                vec![EffectItem::new(Some("earth_tech_points"), Form::Add, *amount, "Earth Tech a day", true)],
            )),
            ProjectReward::EarthResearchPerDay { amount } => out.push(group(
                "Earth's own research",
                vec![EffectItem::new(Some("earth_tech_points"), Form::Add, *amount, "Earth Tech a day", true)],
            )),
            ProjectReward::FocusAdd { amount } => out.push(group(
                "Earth Tech",
                vec![EffectItem::new(Some("earth_tech_points"), Form::Pct, *amount, "Focus", true)],
            )),
            ProjectReward::Ship { ship } => {
                let name = super::ship_name(ship);
                let count = Fx::from_int(i64::from(times));
                out.push(group("Joins Earth's fleet", vec![EffectItem::new(None, Form::Num, count, name, true)]))
            }
        }
        // 334: each group the reward made, as its sentence.
        for (k, g) in out[start..].iter_mut().enumerate() {
            g.sentence = reward_sentence(r, reward, k, g, times);
        }
    }
    merged(out)
}

/// (334) The sentence for the `k`th group `g` reward `reward` made on a project's card;
/// `None` for what it makes a day (its line says it) and for one the renderer can't say yet
/// (the check holds every other project's to one). `times`: how many ships, the one reward
/// without an amount of its own.
fn reward_sentence(r: &Rules, reward: &ProjectReward, k: usize, g: &EffectGroup, times: u32) -> Option<String> {
    let c = content();
    Some(match reward {
        ProjectReward::StartingBuildings { buildings } => {
            let things: Vec<String> =
                buildings.iter().map(|(b, n)| format!("{n} {}", building_name_n(b, *n))).collect();
            format!("Every run starts with {}.", listed(&things))
        }
        ProjectReward::Modifier { key, value } => return modifier_sentence(key, *value),
        ProjectReward::Flag { text, .. } => {
            if g.target == "Gives" {
                stopped(text)
            } else {
                return opens_sentence(g);
            }
        }
        ProjectReward::StartingResearch { research } => {
            let names: Vec<String> =
                research.iter().map(|x| c.research_item(x).map_or(x.clone(), |r| r.name.clone())).collect();
            format!("Every run starts with {} researched.", listed(&names))
        }
        ProjectReward::BoredomModifiers { command_boredom } => {
            let (cmd, v) = command_boredom.iter().nth(k)?;
            let was = c.command(cmd).map_or(Fx::ZERO, |x| x.boredom);
            let d = *v - was;
            let name = command_name(cmd);
            // 428: a command below zero relieves boredom (283's ruling: the Act's Introspect
            // made none and now takes 0.1 off), so it never reads as boredom made.
            if *v < Fx::ZERO && was >= Fx::ZERO {
                format!("{name} relieves {} boredom.", words(*v))
            } else if *v < Fx::ZERO {
                format!("{name} relieves {} {} boredom.", words(d), if d < Fx::ZERO { "more" } else { "less" })
            } else {
                format!("{name} makes {} {} boredom.", words(d), if d < Fx::ZERO { "less" } else { "more" })
            }
        }
        ProjectReward::CommandCosts { command, costs } => {
            let parts: Vec<String> = costs
                .iter()
                .map(|(res, v)| {
                    format!("{} {} {}", words(*v), if v.is_negative() { "less" } else { "more" }, res_name(res))
                })
                .collect();
            format!("{} costs {}.", command_name(command), listed(&parts))
        }
        ProjectReward::ReplaceCommand { command, costs, produces } => {
            let of = |x: &crate::content::Amounts| -> String {
                let parts: Vec<String> =
                    x.iter().map(|(res, v)| format!("{} {}", words(*v), res_name(res).to_lowercase())).collect();
                listed(&parts)
            };
            format!("Replaces {}: {} for {}.", command_name(command), of(costs), of(produces))
        }
        ProjectReward::SellExcess { resource, credits } => {
            format!("{} past its cap sells for {} credits each.", res_name(resource), words(*credits))
        }
        ProjectReward::DemandMult { good, value } => {
            let higher = *value > Fx::ONE;
            format!("{} launches pay {} {}.", res_name(good), pct(*value), if higher { "more" } else { "less" })
        }
        // 513 (Matt): as the level every market comes back to.
        ProjectReward::DemandNudge { amount } => {
            let (was, now) = crate::modules::demand::nudged_rest(r, *amount);
            let pc = |x: Fx| words(x.mul_int(100));
            format!("Every market's resting demand rises from {}% to {}%.", pc(was), pc(now))
        }
        ProjectReward::StartingResources { resources } => {
            let things: Vec<String> =
                resources.iter().map(|(res, v)| format!("{} {}", words(*v), res_name(res))).collect();
            format!("Every run starts with {}.", listed(&things))
        }
        ProjectReward::ResearchDiscount { mult, category } => {
            let less = if *mult < Fx::ONE { "less" } else { "more" };
            match category {
                Some(cat) => format!("{cat} research you bought earlier this timeline costs {} {less}.", pct(*mult)),
                None => format!("Research you bought earlier this timeline costs {} {less}.", pct(*mult)),
            }
        }
        ProjectReward::LandOwnedAdd { share } => {
            format!("You gain {}% more land at once, free.", words(share.mul_int(100)))
        }
        // 495 (Matt): a production line, as a building's ("+2 Science/day").
        ProjectReward::ProducePerDay { .. } => return None,
        ProjectReward::EarthTechPerDay { track, amount } => {
            let name = c.earth_tech_track(track).map_or(track.as_str(), |t| t.name.as_str());
            format!("The {name} track gains {} Earth Tech a day.", words(*amount))
        }
        ProjectReward::EarthResearchPerDay { amount } => {
            format!("Earth's scientists make {} more Earth Tech a day.", words(*amount))
        }
        ProjectReward::FocusAdd { amount } => format!("Focus +{}%.", words(amount.mul_int(100))),
        ProjectReward::Ship { ship } => {
            let name = super::ship_name(ship);
            if times > 1 {
                return Some(format!("{times} {name}s join Earth's fleet."));
            }
            // "An AEGIS" (341).
            let a = if name.starts_with(['A', 'E', 'I', 'O', 'U']) { "An" } else { "A" };
            format!("{a} {name} joins Earth's fleet.")
        }
    })
}

/// A wave achievement's reward (290).
pub fn wave(w: &crate::content::WaveAchievement) -> Vec<EffectGroup> {
    use crate::content::WaveReward as W;
    match &w.reward {
        W::FirstRunCredits { amount } => vec![group(
            "Each later timeline's first run starts with",
            vec![EffectItem::new(res_icon("credits"), Form::Add, *amount, res_name("credits"), true)],
        )],
        W::Modifier { key, value } => modifier(key, *value).into_iter().collect(),
        W::OpensAct3 => vec![group("Opens", vec![EffectItem::name("Act 3")])],
    }
}

/// A Cortex talent's effect at one rank (the per-rank change; a grant's amounts).
pub fn talent(e: &TalentEffect) -> Vec<EffectGroup> {
    let mut out = Vec::new();
    for t in &e.effects {
        if crate::content::MODIFIER_KEYS.contains(&t.key.as_str()) {
            out.extend(modifier(&t.key, Fx::ONE + t.per_rank));
        } else {
            out.extend(talent_sum(&t.key, t.per_rank));
        }
    }
    if !e.grant.is_empty() {
        out.push(group(
            "Every run starts with",
            e.grant.iter().map(|(res, v)| EffectItem::new(res_icon(res), Form::Add, *v, res_name(res), true)).collect(),
        ));
    }
    merged(out)
}

/// A building's lines beside its production and stores (`BuildingView::lines`): what one
/// working copy does to a command or a system, at its current value with the player's bonuses
/// in (the math on hover), and what owning one opens.
pub fn building(r: &Rules, g: &GameState, b: &Building) -> Vec<EffectGroup> {
    let mut out = Vec::new();
    for e in &b.effects {
        match e {
            BuildingEffect::DreamRelief { amount } => {
                // Dream's relief is `(relief + gardens)` × the Humanist rank × `dream_relief_mult`
                // (`dream::relief`): one copy's part is its amount times those factors.
                let m = crate::modules::ideology::tool_factor(r, g, crate::content::HUMANIST);
                let mut factors = Vec::from_iter(super::stock::tool_factor(r, g, crate::content::HUMANIST));
                factors.extend(super::stock::key_factors(r, g, &["dream_relief_mult"]));
                let value = *amount * m * crate::modifiers::modifier(r, g, "dream_relief_mult");
                let mut item = EffectItem::new(Some("boredom"), Form::Add, -value, res_name("boredom"), true);
                item.digits = digits(value).min(2);
                item.math = Some(LineMath { base: -*amount, factors, value: -value });
                out.push(group(format!("{} (per {})", upgrade(command_name("dream")), short_name(b)), vec![item]));
            }
            BuildingEffect::BoredomRelief { amount } => {
                // 361: each working copy's daily cut, × its axis's rank
                // (`boredom::building_relief_of`).
                let factors = b.ideology.as_deref().and_then(|a| super::stock::tool_factor(r, g, a));
                let factors = Vec::from_iter(factors);
                let value = *amount * crate::modules::boredom::tool_factor(r, g, b);
                let mut item = EffectItem::new(Some("boredom"), Form::Add, -value, "A day", true);
                item.digits = digits(value).min(2);
                item.math = Some(LineMath { base: -*amount, factors, value: -value });
                out.push(group(format!("{} (per {})", res_name("boredom"), short_name(b)), vec![item]));
            }
            BuildingEffect::RemoveSpeculators => out.push(group(
                format!("Speculators (per {})", short_name(b)),
                vec![EffectItem::new(
                    None,
                    Form::Add,
                    -crate::modules::speculators::engine_removal(r, g),
                    "From every market a day",
                    true,
                )],
            )),
            // Resolved at load into `store` lines; never seen here.
            BuildingEffect::StoreAs { .. } | BuildingEffect::Grant { .. } | BuildingEffect::Store { .. } => {}
        }
    }
    if b.id == crate::modules::shipments::MASS_DRIVER {
        let s = &r.p.shipments;
        out.push(group(
            format!("Loads (per {})", short_name(b)),
            vec![EffectItem {
                math: Some(super::trade::load_math(r, g)),
                ..EffectItem::new(None, Form::Add, crate::modules::shipments::load_amount(r, g), "Cargo a day", true)
            }],
        ));
        out.push(group(
            "Each launch",
            vec![
                EffectItem::new(None, Form::Num, s.driver_capacity, "Cargo", true),
                EffectItem {
                    math: Some(LineMath {
                        base: -s.driver_energy,
                        factors: super::stock::key_factors(r, g, &["driver_energy_mult"]),
                        value: -crate::modules::shipments::driver_energy(r, g),
                    }),
                    ..EffectItem::new(
                        Some("energy"),
                        Form::Add,
                        -crate::modules::shipments::driver_energy(r, g),
                        res_name("energy"),
                        false,
                    )
                },
            ],
        ));
    }
    let owned = Requirement::Building { building: b.id.clone(), count: 1 };
    out.extend(opened_by(&owned));
    merged(out)
}

/// A building's name as "per …" reads it: its last word, lowercase ("garden", "engine").
fn short_name(b: &Building) -> String {
    b.name.rsplit(' ').next().unwrap_or(&b.name).to_lowercase()
}

/// What content names that the renderer doesn't know: a modifier key or talent key with no
/// line, a flag that opens nothing it can name and isn't prose. Empty when every effect
/// renders (a test holds it: an unknown kind fails it rather than showing nothing).
pub fn unknown() -> Vec<String> {
    let c = content();
    let mut out = Vec::new();
    for key in crate::content::MODIFIER_KEYS {
        if key_line(key).is_none() {
            out.push(format!("modifier key {key:?} has no line"));
        }
        if key_line(key).is_some_and(|kl| kl.target.area().is_none_or(|a| !AREAS.contains(&a))) {
            out.push(format!("modifier key {key:?} has no card in Stats' Active modifiers"));
        }
    }
    for key in crate::modules::cortex::TALENT_KEYS {
        if !TALENT_KEYS.iter().any(|t| t.key == *key) {
            out.push(format!("talent key {key:?} has no line"));
        }
    }
    let mut flags: Vec<&str> = Vec::new();
    for u in &c.earth_tech {
        let parts = u.parts.iter().flatten().flat_map(|p| &p.effects);
        let addon = u.addon.iter().flat_map(|a| &a.effects);
        for e in u.effects.iter().chain(parts).chain(addon) {
            if let TechEffect::Flag { flag } = e {
                flags.push(flag);
            }
        }
    }
    for x in &c.research {
        for e in x.effects() {
            if let ResearchEffect::CareerFlag { flag } = e {
                flags.push(flag);
            }
        }
    }
    for p in &c.projects {
        for rw in &p.rewards {
            if let ProjectReward::Flag { flag, .. } = rw {
                flags.push(flag);
            }
        }
    }
    for f in flags {
        if !PROSE_FLAGS.contains(&f) && opened_by_flag(f).is_empty() {
            out.push(format!("flag {f:?} opens nothing the lines can name"));
        }
    }
    for t in &c.cortex.effects {
        for e in &t.effects {
            let known = if crate::content::MODIFIER_KEYS.contains(&e.key.as_str()) {
                key_line(&e.key).is_some()
            } else {
                TALENT_KEYS.iter().any(|x| x.key == e.key)
            };
            if !known {
                out.push(format!("talent {:?}: key {:?} has no line", t.talent, e.key));
            }
        }
    }
    for (b, kl) in KEYS.iter().filter_map(|kl| match kl.target {
        Output => Some((c.buildings.iter().any(|b| b.output_modifiers.iter().any(|x| x == kl.key)), kl)),
        Production => Some((c.resources.iter().any(|r| r.output_modifiers.iter().any(|x| x == kl.key)), kl)),
        _ => None,
    }) {
        // A derived target needs a building or resource listing the key, or it renders empty.
        let used = content_names_key(kl.key);
        if used && !b {
            out.push(format!("modifier key {:?}: no building or resource lists it", kl.key));
        }
    }
    // A command factor's line takes its command and resource from the `factors` row
    // (`Target::Factor`): every factor key's line is one, and each such key has one row.
    for cmd in &c.commands {
        for f in &cmd.factors {
            let line = KEYS.iter().chain(TALENT_KEYS).find(|x| x.key == f.key);
            if !line.is_some_and(|l| matches!(l.target, Factor)) {
                out.push(format!("command {:?}: factor {:?}'s line is not a factor line", cmd.id, f.key));
            }
        }
    }
    for kl in KEYS.iter().chain(TALENT_KEYS).filter(|kl| matches!(kl.target, Factor)) {
        let rows = c.commands.iter().flat_map(|cmd| &cmd.factors).filter(|f| f.key == kl.key).count();
        if rows != 1 {
            out.push(format!("factor line {:?}: {rows} command factors name it, not one", kl.key));
        }
    }
    out
}

/// Some content effect names modifier key `key`.
fn content_names_key(key: &str) -> bool {
    let c = content();
    let tech = c.earth_tech.iter().any(|u| {
        let parts = u.parts.iter().flatten().flat_map(|p| &p.effects);
        let addon = u.addon.iter().flat_map(|a| &a.effects);
        u.effects.iter().chain(parts).chain(addon).any(|e| matches!(e, TechEffect::Modifier { key: k, .. } if k == key))
    });
    let research = c.research.iter().any(|x| {
        x.effects().iter().any(|e| match e {
            ResearchEffect::Modifier { key: k, .. } => k == key,
            ResearchEffect::Modifiers { values } => values.contains_key(key),
            _ => false,
        })
    });
    let projects = c
        .projects
        .iter()
        .any(|p| p.rewards.iter().any(|rw| matches!(rw, ProjectReward::Modifier { key: k, .. } if k == key)));
    let talents = c.cortex.effects.iter().any(|t| t.effects.iter().any(|e| e.key == key));
    tech || research || projects || talents
}
