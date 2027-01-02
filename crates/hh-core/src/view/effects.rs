//! Effect lines (Matt, Dec 7; 289; docs/rulings/ui-cards.md, *Effect lines*): the one renderer from
//! content's effect data to what a card shows. Each group names its target ("Fabricator
//! upgrade", "Opens command") and lists items in the cards' icon-and-number style ("+50%
//! Circuit Boards"); the client draws them with one component and computes nothing. The same
//! shape on buildings, research, projects, Earth Tech rows and Cortex talents, so a number
//! changed in content changes everywhere. Display only: no rule reads it.
//!
//! What the renderer knows is [`keys::KEYS`] (every modifier key), [`keys::TALENT_KEYS`] (every
//! talent sum) and the effect kinds matched here and in `sentences.rs`; [`unknown`] lists what content names that it
//! doesn't, and a test holds it empty.
//!
//! `effects/keys.rs`: the two key tables; `effects/sentences.rs`: a project card's sentences;
//! `effects/check.rs`: [`unknown`].

use serde::Serialize;
use std::borrow::Cow;

use super::{LineMath, Text};
use crate::content::{
    content, Building, BuildingEffect, Condition, EarthTechTo, FactorOn, Project, ProjectReward, RateOn, Requirement,
    Research, ResearchEffect, TalentEffect, TechEffect, TechWhen, Visibility,
};
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::GameState;

mod check;
mod keys;
mod sentences;

pub use check::unknown;
pub use keys::AREAS;
pub(super) use keys::ESCALATION_KEY;
use keys::{factor_of, key_line, Target, PROSE_FLAGS, TALENT_KEYS};
use sentences::reward_sentence;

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
    /// After the number: "Circuit Boards", "Credits each", "Buy Energy".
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

/// Names in a sentence: "A", "A and B", "A, B, and C".
pub(super) fn listed(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [one, two] => format!("{one} and {two}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    }
}

use Target::*;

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

/// The buildings whose row names `key`, in its price or a copy's own rates ([`Named`]).
fn named_by(key: &str) -> Vec<&'static str> {
    let names = |b: &Building| b.cost_modifiers.iter().any(|x| x == key) || b.talent_rates.iter().any(|t| t.key == key);
    content().buildings.iter().filter(|b| names(b)).map(|b| b.id.as_str()).collect()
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
        Named => group(
            upgrade(&buildings_words(&named_by(key), false)),
            vec![EffectItem::new(kl.icon, Form::Pct, change, kl.label, good)],
        ),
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
        Named => (upgrade(&buildings_words(&named_by(key), false)), kl.icon),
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

/// `c` is holding Earth Tech row or part `id`.
fn needs_tech(c: &Condition, id: &str) -> bool {
    matches!(c, Condition::EarthTech { tech } if tech == id)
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
            TechEffect::Cores { amount } => out.push(cores(*amount)),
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
            format!("while boredom is above {}% of its cap", super::numbers::hundredths(share.mul_int(100)))
        }
        TechWhen::ProjectCompleted { project } => {
            format!("once {} is complete", content().project(project).map_or(project.as_str(), |p| p.name.as_str()))
        }
        TechWhen::All { all } => all.iter().map(when_text).collect::<Vec<_>>().join(", "),
    }
}

/// [`research`] on its card, with what its escalation cut comes to this run on the line's
/// hover: against the tiers held now, or for one bought this run against the others held.
pub fn research_card(r: &Rules, g: &GameState, item: &Research) -> Vec<EffectGroup> {
    let mut out = research(item);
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

/// The target of a group of cores.
const CORES_TARGET: &str = "Chorus Tech";

/// Cores a research item, a project or (665) an Earth Tech row gives (664).
fn cores(n: u32) -> EffectGroup {
    let label = if n == 1 { "Core" } else { "Cores" };
    group(CORES_TARGET, vec![EffectItem::new(None, Form::Add, Fx::from_int(i64::from(n)), label, true)])
}

/// A research item's effects and what it opens.
pub fn research(item: &Research) -> Vec<EffectGroup> {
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
            ResearchEffect::RevealDemand => out.push(group(
                "Markets",
                vec![EffectItem::name("Exact demand shown"), EffectItem::name("Demand charts shown")],
            )),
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
            ResearchEffect::Cores { amount } => out.push(cores(*amount)),
            ResearchEffect::All { .. } => {}
        }
    }
    out.extend(opened_by(&Requirement::Research { research: item.id.clone() }));
    out.extend(opened_by_research(&item.id));
    merged(out)
}

/// `c` is having completed research `id`.
fn needs_research(c: &Condition, id: &str) -> bool {
    matches!(c, Condition::ResearchCompleted { research } if research == id)
}

/// `v` is having bought research `id`, alone or as one part of an `all_of`.
fn shown_by_research(v: &Visibility, id: &str) -> bool {
    match v {
        Visibility::ResearchPurchased { research } => research == id,
        Visibility::AllOf { all } => all.iter().any(|x| shown_by_research(x, id)),
        _ => false,
    }
}

/// (429) What buying research `id` opens beside buildings and commands, as an Earth Tech row
/// lists them ([`opened_by_tech`]): the projects whose unlock is having it, and the research
/// it is a requirement of or makes visible.
fn opened_by_research(id: &str) -> Vec<EffectGroup> {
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
/// command it replaces, at what that would cost and give now (Buy Energy's talent).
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
    // 666 (Matt): before Chorus Tech opens, a core is something the player can't make sense of.
    if !crate::modules::chorus::open(g) {
        for x in groups.iter_mut().filter(|x| x.target == CORES_TARGET) {
            let text = crate::content::panel_texts().iter().find(|t| t.id == "projects.unknown_gift");
            let text = text.map_or(String::new(), |t| t.text.clone());
            *x = EffectGroup { sentence: Some(text.clone()), ..group("", vec![EffectItem::name(text)]) };
        }
    }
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
            ProjectReward::Cores { amount } => out.push(cores(*amount)),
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
            ProjectReward::GiveOnce { resource, amount } => out.push(group(
                "Once",
                vec![EffectItem::new(res_icon(resource), Form::Add, *amount, res_name(resource), true)],
            )),
            ProjectReward::EarthTechOnce { amount, to } => out.push(group(
                "Once",
                vec![EffectItem::new(
                    Some("earth_tech_points"),
                    Form::Add,
                    *amount,
                    match to {
                        EarthTechTo::Ticked => "Earth Tech over your ticked tracks",
                        EarthTechTo::EachOpen => "Earth Tech on every open track",
                    },
                    true,
                )],
            )),
            ProjectReward::FixedCreditsPerDay { amount } => out
                .push(group("Every day", vec![EffectItem::new(Some("credits"), Form::Add, *amount, "Credits", true)])),
            ProjectReward::WeakenCipher { part, of } => {
                let cut = Fx::from_int(i64::from(*part)) / Fx::from_int(i64::from(*of));
                out.push(group(
                    "CIPHER",
                    vec![EffectItem::new(Some("processors"), Form::Pct, -cut, "Processors he holds", true)],
                ))
            }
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

/// A wave achievement's reward (290).
pub fn wave(w: &crate::content::WaveAchievement) -> Vec<EffectGroup> {
    use crate::content::WaveReward as W;
    match &w.reward {
        None => Vec::new(),
        Some(W::FirstRunCredits { amount }) => vec![group(
            "Each later timeline's first run starts with",
            vec![EffectItem::new(res_icon("credits"), Form::Add, *amount, res_name("credits"), true)],
        )],
        Some(W::Modifier { key, value }) => modifier(key, *value).into_iter().collect(),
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
pub fn building(r: &Rules, g: &GameState, next: Option<&GameState>, b: &Building) -> Vec<EffectGroup> {
    let mut out = Vec::new();
    for e in &b.effects {
        match e {
            BuildingEffect::DreamRelief { amount } => {
                // Dream's relief is `(relief + gardens)` × the Humanist rank × `dream_relief_mult`
                // (`dream::relief`): one copy's part is its amount times those factors, and the
                // Gardens' effectiveness while it is below 100% (587).
                let m = crate::modules::ideology::tool_factor(r, g, crate::content::HUMANIST);
                let mut factors = Vec::from_iter(super::stock::tool_factor(r, g, crate::content::HUMANIST));
                factors.extend(super::stock::key_factors(r, g, &["dream_relief_mult"]));
                let e = crate::modules::dream::effectiveness(g);
                if let Some(label) = super::stock::card_note(g, next, b) {
                    factors.push(super::Factor { label, value: e, add: false });
                }
                let value = *amount * m * crate::modifiers::modifier(r, g, "dream_relief_mult") * e;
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
                let mut item = EffectItem::new(Some("boredom"), Form::Add, -value, "a day", true);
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
pub(super) fn short_name(b: &Building) -> String {
    b.name.rsplit(' ').next().unwrap_or(&b.name).to_lowercase()
}
