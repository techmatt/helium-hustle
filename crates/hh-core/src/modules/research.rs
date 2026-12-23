//! **research**: items bought with science, gated by visibility; reset each
//! run (docs/rules/research.md). Their effects are read where they apply
//! (boredom, programs, shipments); unlocks are the commands' and buildings'
//! own `requires`.

use std::collections::BTreeMap;

use super::{ModuleDef, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{content, ProjectReward, Research, ResearchEffect, Visibility};
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::GameState;
use crate::visibility::shows;

use super::economy::SCIENCE;

/// The panel an event opens before any research can be bought (1.1 First Light's
/// completion).
pub const RESEARCH_PANEL: &str = "research";

pub static DEF: ModuleDef =
    ModuleDef { id: "research", variants: &[VariantDef { name: "arc1", params: &[], rng: &[] }] };

#[derive(Clone)]
pub struct Params;

impl Params {
    pub fn new(_: &ModuleConfig) -> Result<Params, String> {
        Ok(Params)
    }
}

/// Shown (and so buyable): its `reveal_when` (this run's trigger for its group)
/// holds, and it was bought in any run or its `visible_when` holds; never a
/// career-flag item once its flag is set (Programming: bought once, for good). An earlier
/// run's purchase never stands in for a `research_purchased` or `earth_tech` in its
/// `visible_when`: research resets each run, so those gates are read now (350).
pub fn visible(g: &GameState, item: &Research) -> bool {
    !flag_held(g, item) && shows(g, &item.reveal_when) && opened(g, item)
}

/// Its `visible_when` holds, or an earlier run bought it and its `research_purchased` gates
/// hold this run ([`visible`]).
fn opened(g: &GameState, item: &Research) -> bool {
    shows(g, &item.visible_when)
        || (g.career.researched.contains(&item.id) && research_gates_hold(g, &item.visible_when))
}

/// `v` with only its `research_purchased` and `earth_tech` gates read, `never` never met, and
/// every other condition taken as met: what an earlier run's purchase of the item can't stand in for (350: Overclock
/// Boost waits for the Overclocking node that opens the commands it boosts).
fn research_gates_hold(g: &GameState, v: &Visibility) -> bool {
    match v {
        Visibility::ResearchPurchased { .. } | Visibility::EarthTech { .. } => shows(g, v),
        // 409: a row not placed in the game (Modular Construction until an Act 3 gate) stays
        // hidden whatever an earlier run bought.
        Visibility::Never => false,
        Visibility::AllOf { all } => all.iter().all(|x| research_gates_hold(g, x)),
        Visibility::AnyOf { any } => any.iter().any(|x| research_gates_hold(g, x)),
        _ => true,
    }
}

/// Its prerequisite is met: bought this run, or (452) for good, a career-flag item whose flag
/// holds (Programming, bought runs ago, still opens Conditional Logic).
fn requires_met(g: &GameState, item: &Research) -> bool {
    item.requires.as_ref().is_none_or(|q| content().research_item(q).is_some_and(|it| owned(g, it)))
}

/// What the views show (281): [`visible`], and its `requires` met ([`requires_met`]), so a row
/// an earlier run's purchase shows (`career.researched`) waits for its prerequisite, for every
/// player. Display only: a buy is refused by [`blocker`] either way.
pub fn shown(g: &GameState, item: &Research) -> bool {
    visible(g, item) && requires_met(g, item)
}

/// The building whose first copy would show `item` (197, for sim players that plan
/// through the research market): the item is hidden only by its group's `reveal_when`,
/// and that is an event whose condition is owning one of a building. None when it is
/// shown already, or hidden for another reason.
pub fn revealed_by<'a>(g: &GameState, item: &'a Research) -> Option<&'a str> {
    if flag_held(g, item) || shows(g, &item.reveal_when) || !opened(g, item) {
        return None;
    }
    let Visibility::EventCompleted { event } = &item.reveal_when else { return None };
    match crate::content::content().event(event).map(|e| &e.condition) {
        Some(crate::content::Condition::BuildingOwned { building, count: 1 }) => Some(building.as_str()),
        _ => None,
    }
}

/// A career-flag item whose flag is set: bought for good, never shown again.
pub fn flag_held(g: &GameState, item: &Research) -> bool {
    matches!(&item.effect, Some(ResearchEffect::CareerFlag { flag, .. }) if g.career.flags.contains(flag))
}

/// Researched: this run, or for good ([`flag_held`]).
pub fn owned(g: &GameState, item: &Research) -> bool {
    g.run.research.contains(&item.id) || flag_held(g, item)
}

/// (458) Whether the career holds any item bought for good (the Retirement panel names them).
pub fn holds_kept(g: &GameState) -> bool {
    content().research.iter().any(|item| flag_held(g, item))
}

/// A timeline's end (the temporal reset, 219): research goes back to its starting
/// state. The career forgets what it bought (`researched`: no item shows or is
/// discounted as bought before), but for a career-flag item's purchase (Programming,
/// Accelerated Scheduling), kept with its flag.
pub fn timeline_reset(g: &mut GameState) {
    let c = &mut g.career;
    c.researched = content()
        .research
        .iter()
        .filter(|item| {
            matches!(item.effect, Some(ResearchEffect::CareerFlag { .. })) && c.researched.contains(&item.id)
        })
        .map(|item| item.id.clone())
        .collect();
}

/// A state saved before career-flag research existed (`Career::flag_research`
/// false): each career-flag item whose `visible_when` already holds counts as
/// bought, its flag set (Programming for a career past Friends in High Places' start). Called
/// on load only.
pub fn grant_past_flags(g: &mut GameState) {
    if g.career.flag_research.0 {
        return;
    }
    grant_flags_due(g);
    g.career.flag_research.0 = true;
}

/// Sets the flag of each career-flag item whose `visible_when` holds now: a
/// state brought up to date, or a scenario that starts past its quest. Only
/// an item shown by the story's progress (quests, flags): one shown by this
/// run's holdings or panels is bought, not given; so is one that builds on another research
/// (452: Conditional Logic on Programming, Metaprogramming on it).
pub fn grant_flags_due(g: &mut GameState) {
    fn by_story(v: &Visibility) -> bool {
        match v {
            Visibility::QuestCompleted { .. } | Visibility::QuestActive { .. } | Visibility::Flag { .. } => true,
            Visibility::AllOf { all } => all.iter().all(by_story),
            Visibility::AnyOf { any } => any.iter().all(by_story),
            _ => false,
        }
    }
    for item in &content().research {
        if let Some(ResearchEffect::CareerFlag { flag, .. }) = &item.effect {
            if item.requires.is_none() && by_story(&item.visible_when) && shows(g, &item.visible_when) {
                g.career.flags.insert(flag.clone());
            }
        }
    }
}

/// The talents' factor on an item's every cost: `research_cost_mult`, and for an item
/// bought in an ended timeline `research_repeat_cost_mult` too.
pub fn talent_factor(r: &Rules, g: &GameState, item: &Research) -> Fx {
    let m = crate::modifiers::modifier(r, g, "research_cost_mult");
    if g.saga.researched_before.contains(&item.id) {
        m * crate::modifiers::modifier(r, g, "research_repeat_cost_mult")
    } else {
        m
    }
}

/// Its price in science: [`full_price`] times each of its [`discounts`].
pub fn price(r: &Rules, g: &GameState, item: &Research) -> Fx {
    discounts(g, item).into_iter().fold(full_price(r, g, item), |c, (_, mult)| c * mult)
}

/// Its price before the project discounts: `cost` × [`talent_factor`], ÷ its tagged axis's
/// modifier and rounded to whole units (361: the Abstract Theorems' Rationalist rank).
pub fn full_price(r: &Rules, g: &GameState, item: &Research) -> Fx {
    let c = item.cost * talent_factor(r, g, item);
    match item.ideology.as_deref() {
        // Whole units after ÷m, as a tagged building's price (131: what's shown is charged).
        Some(axis) => (c / super::ideology::modifier(r, g, axis)).round_whole(),
        None => c,
    }
}

/// Bought in some run of this career: this timeline's (`career.researched`) or an ended
/// one's (`saga.researched_before`).
pub fn bought_in_career(g: &GameState, item: &Research) -> bool {
    g.career.researched.contains(&item.id) || g.saga.researched_before.contains(&item.id)
}

/// The live project rewards that discount `item` now, each with its project and multiplier,
/// in content order (the order [`price`] applies them in): a `research_discount` (its
/// category, if it names one, the item's) if bought in an earlier run of this timeline; a
/// `career_research_discount` (386: the Universal Research Archive) if bought in any run of
/// the career ([`bought_in_career`]).
pub fn discounts(g: &GameState, item: &Research) -> Vec<(&'static crate::content::Project, Fx)> {
    let this_timeline = g.career.researched.contains(&item.id);
    let career = bought_in_career(g, item);
    super::projects::live_rewards_of(g)
        .filter_map(|(p, reward)| match reward {
            ProjectReward::ResearchDiscount { mult, category }
                if this_timeline && category.as_ref().is_none_or(|cat| *cat == item.category) =>
            {
                Some((p, *mult))
            }
            ProjectReward::CareerResearchDiscount { mult } if career => Some((p, *mult)),
            _ => None,
        })
        .collect()
}

/// The effects of every research item done this run, in content order (the order
/// their multipliers apply in, so the products floor the same way everywhere).
pub fn live_effects(g: &GameState) -> impl Iterator<Item = &'static ResearchEffect> + '_ {
    content().research.iter().filter(|item| g.run.research.contains(&item.id)).flat_map(|item| item.effects())
}

/// The flat surcharge on each new copy of `b` from research done this run (289,
/// `building_cost_add`), by resource, with the item that adds each, in content order.
pub fn cost_adds(g: &GameState, b: &str) -> Vec<(&'static str, &'static str, Fx)> {
    cost_add_rows()
        .iter()
        .filter(|(_, buildings, _, _)| buildings.iter().any(|x| x == b))
        .filter(|(item, ..)| g.run.research.contains(*item))
        .map(|&(item, _, resource, value)| (item, resource, value))
        .collect()
}

/// Every `building_cost_add` effect in content order, found once (305: `cost_adds` runs for
/// each building on every look, and few items carry one).
type CostAddRow = (&'static str, &'static [String], &'static str, Fx);
fn cost_add_rows() -> &'static [CostAddRow] {
    static ROWS: std::sync::OnceLock<Vec<CostAddRow>> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        content()
            .research
            .iter()
            .flat_map(|item| item.effects().iter().map(move |e| (item, e)))
            .filter_map(|(item, e)| match e {
                ResearchEffect::BuildingCostAdd { buildings, resource, value } => {
                    Some((item.id.as_str(), buildings.as_slice(), resource.as_str(), *value))
                }
                _ => None,
            })
            .collect()
    })
}

/// Every `building_growth_cut` in content, in content order, found once: the item, its
/// amount and the buildings it leaves out (269's cut, research since 350).
type GrowthCutRow = (&'static str, Fx, &'static [String]);
fn growth_cut_rows() -> &'static [GrowthCutRow] {
    static ROWS: std::sync::OnceLock<Vec<GrowthCutRow>> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        content()
            .research
            .iter()
            .flat_map(|item| item.effects().iter().map(move |e| (item, e)))
            .filter_map(|(item, e)| match e {
                ResearchEffect::BuildingGrowthCut { amount, except } => {
                    Some((item.id.as_str(), *amount, except.as_slice()))
                }
                _ => None,
            })
            .collect()
    })
}

/// Every flat growth cut in content leaves `building` out (269; true with none): no cut can
/// reach it, so the floor doesn't bind it either (`economy::growth_cut_applies`).
pub fn growth_cut_excepted(building: &str) -> bool {
    growth_cut_rows().iter().all(|(_, _, except)| except.iter().any(|b| b == building))
}

/// The flat growth cuts done this run on `building`'s price step, summed (269; Modular
/// Construction since 350): each `building_growth_cut` not leaving it out. Whether the cuts
/// reach the building at all (its step above the floor, not once-only) is
/// `economy::growth_cut_applies`.
pub fn growth_cut(g: &GameState, building: &str) -> Fx {
    growth_cut_rows()
        .iter()
        .filter(|(id, _, except)| g.run.research.contains(*id) && !except.iter().any(|b| b == building))
        .fold(Fx::ZERO, |sum, (_, amount, _)| sum + *amount)
}

/// A research item revealing exact demand is done this run.
pub fn reveals_demand(g: &GameState) -> bool {
    live_effects(g).any(|e| matches!(e, ResearchEffect::RevealDemand))
}

/// (306) Threat Forecasting is done this run: adversaries' next actions show.
pub fn reveals_forecast(g: &GameState) -> bool {
    live_effects(g).any(|e| matches!(e, ResearchEffect::RevealForecast))
}

/// (452) The research whose lines and readings took over an unlock's that is gone, by the
/// unlock's id or name as a program line has it (`fund Bootstrap`, `research process
/// telemetry`): the line buys that research instead (`Op::unlegacy`, the text form), so a saved
/// program naming one still loads.
pub fn replaced_unlock(name: &str) -> Option<&'static str> {
    match name.trim().to_lowercase().replace('_', " ").as_str() {
        "conditional logic" | "process telemetry" => Some("conditional_logic"),
        "bootstrap" => Some("metaprogramming"),
        _ => None,
    }
}

/// (452) A save from before Conditional Logic and Metaprogramming were research, called on load
/// only: the `forever` projects that opened them become their flags, either part of
/// Metaprogramming (Bootstrap built, or the Fringe Institute's variables) all of it; what the
/// two projects held goes.
pub fn grant_past_projects(g: &mut GameState) {
    use super::programs::{IF_FLAG, META_FLAG};
    let mut built = |id: &str| {
        let book = &mut g.career.forever_projects;
        book.progress.remove(id);
        g.run.project_rates.remove(id);
        g.run.enabled_projects.remove(id);
        g.career.unlocked.projects.remove(id);
        g.cost_overrides.remove(id);
        book.completions.remove(id).is_some_and(|n| n > 0)
    };
    let (logic, meta) = (built("conditional_logic"), built("bootstrap"));
    // What is gone leaves the career's log and its research too: neither has a name to show.
    let gone = ["bootstrap", "program_variables", "process_telemetry"];
    if g.career.log.iter().any(|e| gone.contains(&e.id.as_str())) {
        std::sync::Arc::make_mut(&mut g.career.log).retain(|e| !gone.contains(&e.id.as_str()));
    }
    for bought in [&mut g.run.research, &mut g.career.researched, &mut g.saga.researched_before] {
        bought.remove("process_telemetry");
    }
    let flags = &mut g.career.flags;
    let meta = flags.remove("program_variables") || meta;
    flags.remove("program_readings");
    if meta {
        flags.insert(META_FLAG.to_string());
    }
    if logic || meta {
        flags.insert(IF_FLAG.to_string());
    }
}

/// Why `item` can't be bought now, if it can't.
pub fn blocker(r: &Rules, g: &GameState, item: &Research) -> Option<String> {
    Some(match blocked(r, g, item)? {
        Blocked::Closed => "research: not open yet".into(),
        Blocked::Done => format!("research {}: already done", item.name),
        Blocked::Hidden => format!("research {}: not available yet", item.name),
        Blocked::Prerequisite(req) => format!("research {}: needs {req} first", item.name),
        Blocked::OverCap(over) => format!("research {}: {}", item.name, super::economy::over_cap_text(&over)),
        Blocked::Short => format!("research {}: not enough science", item.name),
    })
}

/// Why [`blocker`] refuses, in the order it checks (`action::classify` maps it to a
/// `Refusal`).
pub(crate) enum Blocked<'a> {
    /// The Research panel isn't open.
    Closed,
    Done,
    /// Not shown yet (its `visible_when`).
    Hidden,
    /// Its prerequisite isn't met ([`requires_met`]).
    Prerequisite(&'a str),
    /// A cost past its resource's cap is refused even if the stock covers it (267).
    OverCap(Vec<String>),
    /// Not enough science.
    Short,
}

/// Why `item` can't be bought now, if it can't: [`blocker`]'s reason before it is worded.
pub(crate) fn blocked<'a>(r: &Rules, g: &GameState, item: &'a Research) -> Option<Blocked<'a>> {
    blocked_before_price(g, item).or_else(|| {
        let price = price(r, g, item);
        let over = super::economy::over_cap(r, g, &needs_at(price));
        blocked_at_price(g, price, &over)
    })
}

/// The checks that don't need the price: the panel, done, shown, the prerequisite.
fn blocked_before_price<'a>(g: &GameState, item: &'a Research) -> Option<Blocked<'a>> {
    if !g.run.enabled_panels.contains(RESEARCH_PANEL) {
        return Some(Blocked::Closed);
    }
    if g.run.research.contains(&item.id) {
        return Some(Blocked::Done);
    }
    if !visible(g, item) {
        // An earlier run's purchase waiting on its `requires` this run is told as that (272),
        // though its own `research_purchased` gate hides it too (350).
        let earlier = !flag_held(g, item) && shows(g, &item.reveal_when) && g.career.researched.contains(&item.id);
        return Some(match &item.requires {
            Some(req) if earlier && !requires_met(g, item) => Blocked::Prerequisite(req),
            _ => Blocked::Hidden,
        });
    }
    match &item.requires {
        Some(req) if !requires_met(g, item) => Some(Blocked::Prerequisite(req)),
        _ => None,
    }
}

fn blocked_at_price(g: &GameState, price: Fx, over: &[String]) -> Option<Blocked<'static>> {
    if !over.is_empty() {
        return Some(Blocked::OverCap(over.to_vec()));
    }
    if short_of(g, price).is_some() {
        return Some(Blocked::Short);
    }
    None
}

/// (398) The science still missing at `price` (its [`price`]): none once the stock covers it
/// (the card's "Short of Science (N more)").
pub fn short_of(g: &GameState, price: Fx) -> Option<Fx> {
    let more = price - g.amount(SCIENCE);
    (more > Fx::ZERO).then_some(more)
}

/// [`blocker`] is none: `item` can be bought now (a yes/no that words no refusal).
pub fn buyable(r: &Rules, g: &GameState, item: &Research) -> bool {
    blocked(r, g, item).is_none()
}

/// [`buyable`], at `price` (its [`price`]) with `over` (its cost's resources past their
/// caps, `economy::over_cap` of [`needs`]), worked out already (305: the view asks for every
/// item).
pub fn buyable_at(g: &GameState, item: &Research, price: Fx, over: &[String]) -> bool {
    blocked_before_price(g, item).is_none() && blocked_at_price(g, price, over).is_none()
}

/// What `research cheapest` buys (290): of the research on sale (the panel open, shown,
/// not bought, its prerequisite held), the one
/// cheapest in science, ties in content order; none when nothing is on sale.
pub fn cheapest(r: &Rules, g: &GameState) -> Option<&'static Research> {
    content().research.iter().filter(|it| blocked_before_price(g, it).is_none()).min_by_key(|it| price(r, g, it))
}

/// Everything it costs now: its science price (the research `also` cost went in 297).
pub fn needs(r: &Rules, g: &GameState, item: &Research) -> BTreeMap<String, Fx> {
    needs_at(price(r, g, item))
}

/// [`needs`] at `price`, the item's [`price`] worked out already.
pub fn needs_at(price: Fx) -> BTreeMap<String, Fx> {
    BTreeMap::from([(SCIENCE.to_string(), price)])
}

pub fn buy(r: &Rules, g: &mut GameState, id: &str) -> Result<(), String> {
    let item = content().research_item(id).ok_or_else(|| format!("research: unknown item {id:?}"))?;
    if let Some(e) = blocker(r, g, item) {
        return Err(e);
    }
    let cost = price(r, g, item);
    *g.run.resources.get_mut(SCIENCE).expect("content has science") -= cost;
    g.track("research", SCIENCE, Fx::ZERO, cost);
    g.run.research.insert(item.id.clone());
    g.career.researched.insert(item.id.clone());
    if let Some(ResearchEffect::CareerFlag { flag, .. }) = &item.effect {
        g.career.flags.insert(flag.clone());
    }
    g.run.stats.research_completed += 1;
    g.note("research", &item.id);
    Ok(())
}
