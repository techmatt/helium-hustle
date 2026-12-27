//! `hh-sim effect-rows`: every effect the content grants, a row each, as JSON for
//! `scripts/effect_audit.py` (428; docs/effect-audit.md): its source card, the text the
//! player is shown, what it modifies and that thing's value before and after. The cards are
//! projects, research, Earth Tech rows (parts, add-ons) and track levers, Cortex talents,
//! buildings, commands, quests and events, achievements and their rows, wave achievements
//! and the ideology ranks and passives. A row's `shown` is what the engine prints for that
//! one effect (`view::effects`, asked with the effect alone); a card's `text` is its written
//! description or reward. `before` and `after` are given where the base is one content number
//! (a building's output, a command's cost, product or boredom); a modifier whose base lives in
//! a config or a formula has none, and its row reads as its factor. Display only.

use std::collections::BTreeMap;

use hh_core::content::{
    content, Building, BuildingEffect, CommandEffect, FactorOn, Project, ProjectReward, RateOn, Research,
    ResearchEffect, TalentEffect, TechEffect, Unlock, WaveReward, AXES,
};
use hh_core::content::{AchievementReward, MODIFIER_KEYS};
use hh_core::fx::Fx;
use hh_core::view::effects::{self, EffectGroup};
use hh_core::Rules;
use serde::Serialize;
use serde_json::Value;

use crate::effect_lines::{line, num};

/// One effect: `op` is `mult` (a factor), `add` (an amount on top), `set` (a replacement),
/// `base` (a card's own number: what a command costs), `flag` or `opens` (no number).
#[derive(Serialize, Default, Clone)]
struct Row {
    what: String,
    op: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    before: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    after: Option<String>,
    /// What kind of number it is: `cost`, `yield`, `boredom` (made each execution or day; a
    /// negative one is relief), `relief` or `price`.
    #[serde(skip_serializing_if = "Option::is_none")]
    unit: Option<&'static str>,
    /// The engine's line or sentence for this effect alone.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    shown: Vec<String>,
    /// The engine's second wording of it, where it has one: a project reward's line in Stats
    /// (`view::reward_text`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    also: Vec<String>,
}

#[derive(Serialize)]
struct Card {
    id: String,
    name: String,
    /// The card's written text: its description, reward or talent line.
    text: String,
    rows: Vec<Row>,
    /// Every number its data holds (effects, costs, conditions), for the text's numbers.
    numbers: Vec<String>,
}

/// A modifier or talent key and the content rows that read it (a building's or resource's
/// `output_modifiers`, a building's `cost_modifiers`, a command's `factors` or
/// `scale_modifier`); a rule naming the key in code is the script's to find.
#[derive(Serialize)]
struct Key {
    key: &'static str,
    kind: &'static str,
    readers: Vec<String>,
}

#[derive(Serialize)]
struct Dump {
    cards: Vec<Card>,
    keys: Vec<Key>,
}

fn row(what: impl Into<String>, op: &'static str) -> Row {
    Row { what: what.into(), op, ..Row::default() }
}

impl Row {
    fn value(mut self, x: Fx) -> Row {
        self.value = Some(num(x));
        self
    }
    fn span(mut self, before: Fx, after: Fx) -> Row {
        self.before = Some(num(before));
        self.after = Some(num(after));
        self
    }
    fn unit(mut self, unit: &'static str) -> Row {
        self.unit = Some(unit);
        self
    }
}

fn res(id: &str) -> &str {
    content().resource(id).map_or(id, |r| r.name.as_str())
}

fn cmd(id: &str) -> &str {
    content().command(id).map_or(id, |c| c.name.as_str())
}

fn bld(id: &str) -> &str {
    content().building(id).map_or(id, |b| b.name.as_str())
}

/// Every number in `v`: JSON numbers and strings that read as one.
fn numbers(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Number(n) => out.push(n.to_string()),
        Value::String(s) => {
            if let Ok(x) = Fx::parse(s) {
                out.push(num(x));
            }
        }
        Value::Array(a) => a.iter().for_each(|x| numbers(x, out)),
        Value::Object(o) => o.values().for_each(|x| numbers(x, out)),
        Value::Null | Value::Bool(_) => {}
    }
}

fn card(kind: &str, id: &str, name: &str, text: &str, rows: Vec<Row>, data: &impl Serialize) -> Card {
    let mut ns = Vec::new();
    numbers(&serde_json::to_value(data).unwrap_or(Value::Null), &mut ns);
    ns.sort();
    ns.dedup();
    Card { id: format!("{kind}:{id}"), name: name.to_string(), text: text.to_string(), rows, numbers: ns }
}

/// One number a modifier key multiplies, read from content.
struct Base {
    what: String,
    value: Fx,
    unit: &'static str,
}

/// The content numbers `key` multiplies (or, for a talent sum on a command or a building's
/// rate, adds to or takes off), and
/// each row that reads it.
fn bases(key: &str) -> (Vec<Base>, Vec<String>) {
    let c = content();
    let mut v = Vec::new();
    let mut readers = Vec::new();
    let has = |keys: &[String]| keys.iter().any(|k| k == key);
    for b in &c.buildings {
        if has(&b.output_modifiers) {
            readers.push(format!("buildings:{}.output_modifiers", b.id));
            for (r, a) in &b.produces {
                v.push(Base { what: format!("{} {}", b.name, res(r)), value: *a, unit: "yield" });
            }
            if b.produces.is_empty() {
                v.push(Base { what: format!("{} output", b.name), value: Fx::ZERO, unit: "yield" });
            }
        }
        for t in b.talent_rates.iter().filter(|t| t.key == key) {
            readers.push(format!("buildings:{}.talent_rates", b.id));
            let of = |m: &BTreeMap<String, Fx>| m.get(&t.resource).copied().unwrap_or(Fx::ZERO);
            v.push(match t.on {
                RateOn::Output => {
                    Base { what: format!("{} {}", b.name, res(&t.resource)), value: of(&b.produces), unit: "yield" }
                }
                RateOn::Upkeep => {
                    Base { what: format!("{} {} upkeep", b.name, res(&t.resource)), value: of(&b.upkeep), unit: "cost" }
                }
            });
        }
        if has(&b.cost_modifiers) {
            readers.push(format!("buildings:{}.cost_modifiers", b.id));
            for (r, a) in &b.cost {
                v.push(Base { what: format!("{} price, {}", b.name, res(r)), value: *a, unit: "price" });
            }
        }
    }
    for r in &c.resources {
        if has(&r.output_modifiers) {
            readers.push(format!("resources:{}.output_modifiers", r.id));
            let before = v.len();
            for b in &c.buildings {
                if let Some(a) = b.produces.get(&r.id) {
                    v.push(Base { what: format!("{} {}", b.name, r.name), value: *a, unit: "yield" });
                }
            }
            if v.len() == before {
                v.push(Base { what: format!("{} made by buildings", r.name), value: Fx::ZERO, unit: "yield" });
            }
        }
    }
    for x in &c.commands {
        // 499: science a command makes (never a Buy's) takes the keys a lab's does (`as_produced`).
        let made = !x.buys() && hh_core::modules::economy::output_keys("science").contains(&key);
        if let Some(a) = x.produces.get("science").filter(|_| made) {
            readers.push(format!("commands:{}.produces", x.id));
            v.push(Base { what: format!("{} {}", x.name, res("science")), value: *a, unit: "yield" });
        }
        for f in x.factors.iter().filter(|f| f.key == key) {
            readers.push(format!("commands:{}.factors", x.id));
            let of = |m: &BTreeMap<String, Fx>| f.resource.as_ref().and_then(|r| m.get(r)).copied().unwrap_or(Fx::ZERO);
            let r = f.resource.as_deref().map_or("", res);
            v.push(match f.on {
                FactorOn::Cost | FactorOn::Cut => {
                    Base { what: format!("{} {r} cost", x.name), value: of(&x.costs), unit: "cost" }
                }
                FactorOn::Output => Base { what: format!("{} {r}", x.name), value: of(&x.produces), unit: "yield" },
                FactorOn::Extra => Base { what: format!("{} {r}", x.name), value: of(&x.produces), unit: "extra" },
                FactorOn::Boredom => Base { what: format!("{} boredom", x.name), value: x.boredom, unit: "boredom" },
            });
        }
        if x.scale_modifier.as_deref() == Some(key) {
            readers.push(format!("commands:{}.scale_modifier", x.id));
            for (r, a) in &x.costs {
                v.push(Base { what: format!("{} {} cost", x.name, res(r)), value: *a, unit: "cost" });
            }
        }
    }
    (v, readers)
}

/// What the engine's groups name: "Boredom: Growth".
fn named(gs: &[EffectGroup]) -> String {
    gs.iter()
        .map(|g| {
            let labels: Vec<&str> = g.items.iter().map(|i| i.label.as_str()).filter(|l| !l.is_empty()).collect();
            if labels.is_empty() {
                g.target.clone()
            } else {
                format!("{}: {}", g.target, labels.join(", "))
            }
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// A modifier key at factor `f`: on its content base when it has one (the first that isn't
/// zero, with how many more it has), else on the key's own name with no base.
fn modifier_row(key: &str, f: Fx) -> Row {
    let (bs, _) = bases(key);
    let r = match bs.iter().find(|b| b.value != Fx::ZERO).or(bs.first()) {
        Some(b) => {
            let more = if bs.len() > 1 { format!(" (+{} more)", bs.len() - 1) } else { String::new() };
            row(format!("{}{more}", b.what), "mult").span(b.value, b.value * f).unit(b.unit)
        }
        None => {
            let name = effects::modifier(key, f)
                .map_or_else(|| hh_core::modifiers::display_name_or_words(key), |g| named(&[g]));
            row(name, "mult")
        }
    };
    Row { key: Some(key.to_string()), ..r.value(f) }
}

/// The rows of one effect with the engine's lines for it: line `k` on row `k` when they
/// pair off, else every line on every row.
fn with_shown(mut rows: Vec<Row>, shown: Vec<String>) -> Vec<Row> {
    if rows.len() == shown.len() {
        for (r, s) in rows.iter_mut().zip(shown) {
            r.shown = vec![s];
        }
    } else {
        for r in &mut rows {
            r.shown = shown.clone();
        }
    }
    rows
}

fn lines(gs: &[EffectGroup]) -> Vec<String> {
    gs.iter().map(line).collect()
}

/// What a card opens, as one row.
fn opens(lines: Vec<String>) -> Option<Row> {
    (!lines.is_empty()).then(|| Row { shown: lines, ..row("opens", "opens") })
}

fn ship_name(id: &str) -> String {
    hh_core::battle::shipped().cfg.ship(id).map_or(id, |s| s.name.as_str()).to_string()
}

fn project_reward(r: &ProjectReward) -> Vec<Row> {
    let c = content();
    match r {
        ProjectReward::StartingBuildings { buildings } => buildings
            .iter()
            .map(|(b, n)| row(format!("run start: {}", bld(b)), "add").value(Fx::from_int(i64::from(*n))))
            .collect(),
        ProjectReward::Modifier { key, value } => vec![modifier_row(key, *value)],
        ProjectReward::Flag { flag, .. } => {
            vec![row(format!("flag {flag}"), "flag")]
        }
        ProjectReward::StartingResearch { research } => {
            let names: Vec<&str> =
                research.iter().map(|x| c.research_item(x).map_or(x.as_str(), |i| i.name.as_str())).collect();
            vec![row(format!("run start: research {}", names.join(", ")), "flag")]
        }
        ProjectReward::BoredomModifiers { command_boredom } => {
            let mut v: Vec<Row> = Vec::new();
            for (x, to) in command_boredom {
                let was = c.command(x).map_or(Fx::ZERO, |x| x.boredom);
                v.push(row(format!("{} boredom", cmd(x)), "set").value(*to).span(was, *to).unit("boredom"));
            }
            v
        }
        ProjectReward::ResearchDiscount { mult, category } => {
            let of = category.as_deref().map_or(String::new(), |x| format!("{x} "));
            vec![row(format!("{of}research bought before: cost"), "mult").value(*mult).unit("cost")]
        }
        ProjectReward::EarthTechPerDay { track, amount } => {
            vec![row(format!("{track} track Earth Tech a day"), "add").value(*amount).unit("yield")]
        }
        ProjectReward::EarthResearchPerDay { amount } => {
            vec![row("Earth's own research a day", "add").value(*amount).unit("yield")]
        }
        ProjectReward::FocusAdd { amount } => vec![row("Focus's share", "add").value(*amount).unit("yield")],
        ProjectReward::Ship { ship } => vec![row(format!("fleet: {}", ship_name(ship)), "add").value(Fx::ONE)],
        ProjectReward::DemandMult { good, value } => {
            vec![row(format!("{} demand at launch", res(good)), "mult").value(*value).unit("yield")]
        }
        ProjectReward::DemandNudge { amount } => {
            vec![row("every market's demand a day", "add").value(*amount).unit("yield")]
        }
        ProjectReward::StartingResources { resources } => resources
            .iter()
            .map(|(x, a)| row(format!("run start: {}", res(x)), "add").value(*a).unit("yield"))
            .collect(),
        ProjectReward::CommandCosts { command, costs } => costs
            .iter()
            .map(|(x, a)| {
                let was = c.command(command).and_then(|k| k.costs.get(x)).copied().unwrap_or(Fx::ZERO);
                row(format!("{} {} cost", cmd(command), res(x)), "add").value(*a).span(was, was + *a).unit("cost")
            })
            .collect(),
        ProjectReward::ReplaceCommand { command, costs, produces } => {
            let k = c.command(command).expect("content's check names a command");
            let of =
                |x: &hh_core::content::Amounts, own: &hh_core::content::Amounts, word: &str, unit: &'static str| {
                    x.iter()
                        .map(|(r, v)| {
                            let was = own.get(r).copied().unwrap_or(Fx::ZERO);
                            row(format!("{} {}{word}", cmd(command), res(r)), "set").value(*v).span(was, *v).unit(unit)
                        })
                        .collect::<Vec<Row>>()
                };
            let mut v = of(costs, &k.costs, " cost", "cost");
            v.extend(of(produces, &k.produces, "", "yield"));
            v
        }
        ProjectReward::SellExcess { resource, credits } => {
            vec![row(format!("{} past its cap sells, credits each", res(resource)), "set")
                .value(*credits)
                .span(Fx::ZERO, *credits)
                .unit("yield")]
        }
        ProjectReward::ProducePerDay { resource, amount } => {
            vec![row(format!("{} a day", res(resource)), "add").value(*amount).unit("yield")]
        }
    }
}

fn research_effect(e: &ResearchEffect) -> Vec<Row> {
    let c = content();
    match e {
        ResearchEffect::CommandCostOverride { command, resource, value } => {
            let was = c.command(command).and_then(|k| k.costs.get(resource)).copied().unwrap_or(Fx::ZERO);
            vec![row(format!("{} {} cost", cmd(command), res(resource)), "set")
                .value(*value)
                .span(was, *value)
                .unit("cost")]
        }
        ResearchEffect::OverclockCap { value } => vec![row("overclock bonus at most", "set").value(*value)],
        ResearchEffect::LoadPerExecution { value } => vec![row("cargo each Load", "set").value(*value)],
        ResearchEffect::RevealDemand => vec![row("exact demand shown", "flag")],
        ResearchEffect::RevealForecast => vec![row("adversaries' next actions shown", "flag")],
        ResearchEffect::CareerFlag { flag } => vec![row(format!("flag {flag}"), "flag")],
        ResearchEffect::Modifier { key, value } => vec![modifier_row(key, *value)],
        ResearchEffect::Modifiers { values } => values.iter().map(|(k, v)| modifier_row(k, *v)).collect(),
        ResearchEffect::BuildingOutputAdd { building, resource, value } => {
            let was = c.building(building).and_then(|b| b.produces.get(resource)).copied().unwrap_or(Fx::ZERO);
            vec![row(format!("{} {}", bld(building), res(resource)), "add")
                .value(*value)
                .span(was, was + *value)
                .unit("yield")]
        }
        ResearchEffect::BuildingScale { building, value } => {
            let b = c.building(building);
            let made = b
                .into_iter()
                .flat_map(|b| &b.produces)
                .map(|(r, a)| (format!("{} {}", bld(building), res(r)), *a, "yield"));
            let burned = b
                .into_iter()
                .flat_map(|b| &b.upkeep)
                .map(|(r, a)| (format!("{} {} upkeep", bld(building), res(r)), *a, "cost"));
            let v: Vec<Row> =
                made.chain(burned).map(|(w, a, u)| row(w, "mult").value(*value).span(a, a * *value).unit(u)).collect();
            if v.is_empty() {
                vec![row(format!("{} output and upkeep", bld(building)), "mult").value(*value).span(Fx::ZERO, Fx::ZERO)]
            } else {
                v
            }
        }
        ResearchEffect::BuildingCostAdd { buildings, resource, value } => buildings
            .iter()
            .map(|b| {
                let was = c.building(b).and_then(|x| x.cost.get(resource)).copied().unwrap_or(Fx::ZERO);
                row(format!("new {}: {} each", bld(b), res(resource)), "add")
                    .value(*value)
                    .span(was, was + *value)
                    .unit("price")
            })
            .collect(),
        ResearchEffect::BuildingGrowthCut { amount, except } => {
            let b = c.buildings.iter().find(|b| !except.contains(&b.id));
            let was = b.map_or(Fx::ZERO, |b| b.cost_scaling);
            vec![row("every building's price growth per copy", "add")
                .value(-*amount)
                .span(was, was - *amount)
                .unit("price")]
        }
        ResearchEffect::All { effects } => effects.iter().flat_map(research_effect).collect(),
    }
}

fn tech_effect(e: &TechEffect) -> Vec<Row> {
    let c = content();
    match e {
        TechEffect::Modifier { key, value, .. } => vec![modifier_row(key, *value)],
        TechEffect::CommandOutputAdd { command, resource, value } => {
            let was = c.command(command).and_then(|k| k.produces.get(resource)).copied().unwrap_or(Fx::ZERO);
            vec![row(format!("{} {}", cmd(command), res(resource)), "add")
                .value(*value)
                .span(was, was + *value)
                .unit("yield")]
        }
        TechEffect::SciencePerScout { value } => {
            vec![row("Science a day per swarm scout alive", "add").value(*value).unit("yield")]
        }
        TechEffect::Flag { flag } => vec![row(format!("flag {flag}"), "flag")],
        TechEffect::Ship { ship } => vec![row(format!("opens warship {}", ship_name(ship)), "flag")],
        TechEffect::Axiom { sector } => vec![row(format!("{sector} Axiom"), "add").value(Fx::ONE)],
        TechEffect::TalentPoints { amount } => {
            vec![row("talent points", "add").value(Fx::from_int(i64::from(*amount)))]
        }
    }
}

fn unlock(u: &Unlock) -> Row {
    match u {
        Unlock::EnableBuilding { building } => row(format!("opens building {}", bld(building)), "flag"),
        Unlock::EnableNavPanel { panel } => row(format!("opens panel {panel}"), "flag"),
        Unlock::EnableProject { project } => {
            let name = content().project(project).map_or(project.as_str(), |p| p.name.as_str());
            row(format!("opens project {name}"), "flag")
        }
        Unlock::SetFlag { flag } => row(format!("flag {flag}"), "flag"),
        Unlock::Grant { resource, amount } => {
            row(format!("grant: {}", res(resource)), "add").value(*amount).unit("yield")
        }
        Unlock::Modifier { key, value } => modifier_row(key, *value),
        Unlock::TalentPoints { count } => row("talent points", "add").value(Fx::from_int(i64::from(*count))),
        Unlock::FirstFullLaunch => row("the first full launch of every run sells at 100% demand", "flag"),
        Unlock::KeepResearch { research } => {
            let name = content().research_item(research).map_or(research.as_str(), |x| x.name.as_str());
            row(format!("every run starts with {name} researched"), "flag")
        }
        Unlock::StartWith { resource, amount } => {
            row(format!("every run starts with: {}", res(resource)), "set").value(*amount).unit("yield")
        }
        Unlock::BonusShip => row("a second ship of the first class built", "flag"),
    }
}

fn building_rows(b: &Building) -> Vec<Row> {
    let mut v = Vec::new();
    for (r, a) in &b.produces {
        v.push(row(format!("makes {} a day", res(r)), "base").value(*a).unit("yield"));
    }
    for (r, a) in &b.upkeep {
        v.push(row(format!("uses {} a day", res(r)), "base").value(*a).unit("cost"));
    }
    for e in &b.effects {
        v.push(match e {
            BuildingEffect::Grant { resource, amount } => {
                row(format!("grants {}", res(resource)), "add").value(*amount)
            }
            BuildingEffect::Store { resource, amount } => row(format!("{} cap", res(resource)), "add").value(*amount),
            BuildingEffect::StoreAs { building, times } => {
                row(format!("stores as {}", bld(building)), "mult").value(*times)
            }
            BuildingEffect::RemoveSpeculators => row("removes speculators from every market", "flag"),
            BuildingEffect::DreamRelief { amount } => row("Dream relief, each", "add").value(*amount).unit("relief"),
            BuildingEffect::BoredomRelief { amount } => row("boredom a day", "add").value(-*amount).unit("boredom"),
        });
    }
    v
}

fn command_rows(x: &hh_core::content::Command) -> Vec<Row> {
    let mut v = Vec::new();
    for (r, a) in &x.costs {
        v.push(row(format!("costs {}", res(r)), "base").value(*a).unit("cost"));
    }
    for (r, a) in &x.produces {
        v.push(row(format!("makes {}", res(r)), "base").value(*a).unit("yield"));
    }
    if x.boredom != Fx::ZERO {
        v.push(row("boredom", "base").value(x.boredom).unit("boredom"));
    }
    match &x.effect {
        Some(CommandEffect::Overclock { target, bonus, duration }) => {
            v.push(row(format!("{target} output for {duration} days"), "mult").value(Fx::ONE + *bonus).unit("yield"));
        }
        Some(CommandEffect::Promote { good }) => v.push(row(format!("lifts {} demand", res(good)), "flag")),
        Some(CommandEffect::Fund { axis }) => v.push(row(format!("pushes {axis}"), "flag")),
        Some(CommandEffect::LoadPads) => v.push(row("loads pads", "flag")),
        Some(CommandEffect::LaunchFullPads) => v.push(row("launches full pads", "flag")),
        Some(CommandEffect::Dream) => v.push(row("Dream's relief", "flag")),
        None => {}
    }
    v
}

/// What an ideology rank does: through a tag, a tagged building's or research item's price
/// (rounded as charged), a tagged tool command's relief, a tagged building's boredom relief
/// and cap; and from the config, the Humanist rank's Insight, the Rationalist rank's
/// multiplier on Focus and Active Earth Tech and an axis's Earth concern a day. Not rowed: Focus's share per rank, which
/// every axis's ranks sum into (`earth_tech.focus_per_rank`).
fn rank_rows(r: &Rules, config: &Value, axis: &str) -> Vec<Row> {
    let c = content();
    // One rank's factor (`rank_multiplier`).
    let m = hh_core::modules::ideology::modifier_at(r, 1);
    let mut v = Vec::new();
    for b in c.buildings.iter().filter(|b| b.ideology.as_deref() == Some(axis)) {
        match b.cost.iter().next() {
            Some((x, a)) => v.push(
                row(format!("{} price, {}", b.name, res(x)), "mult")
                    .value(Fx::ONE / m)
                    .span(*a, (*a / m).round_whole())
                    .unit("price"),
            ),
            None => v.push(
                row(format!("{} price", b.name), "mult").value(Fx::ONE / m).span(Fx::ZERO, Fx::ZERO).unit("price"),
            ),
        }
        for e in &b.effects {
            match e {
                BuildingEffect::DreamRelief { amount } => v.push(
                    row(format!("{} Dream relief", b.name), "mult").value(m).span(*amount, *amount * m).unit("relief"),
                ),
                BuildingEffect::BoredomRelief { amount } => v.push(
                    row(format!("{} boredom cut a day", b.name), "mult")
                        .value(m)
                        .span(*amount, *amount * m)
                        .unit("relief"),
                ),
                BuildingEffect::Store { resource, amount } if resource == "boredom" => v.push(
                    row(format!("{} boredom cap", b.name), "mult").value(m).span(*amount, *amount * m).unit("cap"),
                ),
                _ => {}
            }
        }
    }
    for x in c.commands.iter().filter(|x| x.ideology.as_deref() == Some(axis)) {
        // Dream's relief is the dream module's (a config number), not the command's own boredom.
        let r = row(format!("{} relief", x.name), "mult").value(m).unit("relief");
        v.push(if x.effect == Some(CommandEffect::Dream) { r } else { r.span(-x.boredom, -x.boredom * m) });
    }
    for x in c.research.iter().filter(|x| x.ideology.as_deref() == Some(axis)) {
        v.push(
            row(format!("{} price", x.name), "mult")
                .value(Fx::ONE / m)
                .span(x.cost, (x.cost / m).round_whole())
                .unit("price"),
        );
    }
    let param = |module: &str, key: &str| config["modules"][module]["params"][key].clone();
    let fx = |v: &Value| v.as_str().and_then(|s| Fx::parse(s).ok());
    if axis == hh_core::modules::cortex::YIELD_AXIS {
        if let Some(per) = fx(&param("cortex", "humanist_yield_per_rank")) {
            v.push(row("Introspect: Insight made", "mult").value(Fx::ONE + per).unit("yield"));
        }
    }
    if axis == hh_core::modules::earth_tech::RATIONALIST {
        v.push(
            row("Earth Tech: Focus and Active", "mult").value(hh_core::modules::earth_tech::rationalist_active(r, 1)),
        );
    }
    if let Some(per) = fx(&param("scouts", "concern_per_rank")[axis]) {
        v.push(row("Earth concern a day", "add").value(per));
    }
    v
}

fn dump(r: &Rules, config: &Value) -> Dump {
    let c = content();
    let mut cards = Vec::new();
    for p in &c.projects {
        let bare = lines(&effects::project(r, &Project { rewards: Vec::new(), ..p.clone() }));
        let mut rows = Vec::new();
        for reward in &p.rewards {
            let one = Project { rewards: vec![reward.clone()], ..p.clone() };
            let shown = lines(&effects::project(r, &one)).into_iter().filter(|l| !bare.contains(l)).collect();
            let stats: Vec<String> = hh_core::view::reward_text(r, &one).into_iter().take(1).collect();
            rows.extend(
                with_shown(project_reward(reward), shown).into_iter().map(|r| Row { also: stats.clone(), ..r }),
            );
        }
        rows.extend(opens(bare));
        cards.push(card("projects", &p.id, &p.name, &p.description, rows, &(&p.rewards, &p.costs)));
    }
    for x in &c.research {
        let bare = lines(&effects::research(&Research { effect: None, ..x.clone() }));
        let mut rows = Vec::new();
        for e in x.effects() {
            let one = Research { effect: Some(e.clone()), ..x.clone() };
            let shown = lines(&effects::research(&one)).into_iter().filter(|l| !bare.contains(l)).collect();
            rows.extend(with_shown(research_effect(e), shown));
        }
        rows.extend(opens(bare));
        cards.push(card("research", &x.id, &x.name, &x.description, rows, &(&x.effect, x.cost)));
    }
    for t in &c.earth_tech {
        let tech = |id: String, name: &str, text: &str, es: &[TechEffect], own: Option<&str>| {
            let mut rows = Vec::new();
            for e in es {
                let shown = lines(&effects::tech(std::slice::from_ref(e), None));
                rows.extend(with_shown(tech_effect(e), shown));
            }
            rows.extend(own.and_then(|id| opens(lines(&effects::tech(&[], Some(id))))));
            card("earth_tech", &id, name, text, rows, &es)
        };
        cards.push(tech(t.id.clone(), &t.name, &t.description, &t.effects, Some(&t.id)));
        for part in t.parts.iter().flatten() {
            let id = format!("{}.parts.{}", t.id, part.id);
            cards.push(tech(id, &part.name, &part.description, &part.effects, Some(&part.id)));
        }
        if let Some(a) = &t.addon {
            cards.push(tech(format!("{}.addon", t.id), &t.name, &a.description, &a.effects, None));
        }
    }
    for t in &c.earth_tech_tracks {
        let f = Fx::ONE + t.lever.per_node;
        let shown = lines(&effects::modifier(&t.lever.key, f).into_iter().collect::<Vec<_>>());
        let rows = with_shown(vec![modifier_row(&t.lever.key, f)], shown);
        cards.push(card("earth_tech_tracks", &format!("{}.lever", t.id), &t.name, &t.lever.text, rows, &t.lever));
    }
    for e in &c.cortex.effects {
        let mut rows = Vec::new();
        for term in &e.effects {
            let one = TalentEffect { effects: vec![term.clone()], grant: BTreeMap::new(), ..e.clone() };
            let gs = effects::talent(&one);
            let rs = if MODIFIER_KEYS.contains(&term.key.as_str()) {
                vec![modifier_row(&term.key, Fx::ONE + term.per_rank)]
            } else {
                // A talent sum: on the command output or building rate it moves when a row
                // names it.
                let (bs, _) = bases(&term.key);
                // A cut lowers its base.
                let cut = bs.first().is_some_and(|b| b.unit == "cost");
                let r = match bs.first() {
                    Some(b) if b.unit == "cost" => {
                        row(b.what.clone(), "add").span(b.value, (b.value - term.per_rank).max(Fx::ZERO)).unit("cost")
                    }
                    Some(b) => row(b.what.clone(), "add").span(b.value, b.value + term.per_rank).unit("yield"),
                    None => row(named(&gs), "add"),
                };
                let by = if cut { Fx::ZERO - term.per_rank } else { term.per_rank };
                vec![Row { key: Some(term.key.clone()), ..r.value(by) }]
            };
            rows.extend(with_shown(rs, lines(&gs)));
        }
        if !e.grant.is_empty() {
            let one = TalentEffect { effects: Vec::new(), ..e.clone() };
            let rs = e.grant.iter().map(|(x, a)| row(format!("run start: {}", res(x)), "add").value(*a).unit("yield"));
            rows.extend(with_shown(rs.collect(), lines(&effects::talent(&one))));
        }
        cards.push(card(
            "cortex_effects",
            &e.talent,
            &hh_core::modules::cortex::talent_name(&e.talent),
            &e.text,
            rows,
            &(&e.effects, &e.grant),
        ));
    }
    for b in &c.buildings {
        cards.push(card(
            "buildings",
            &b.id,
            &b.name,
            &b.description,
            building_rows(b),
            &(&b.produces, &b.upkeep, &b.effects, &b.cost),
        ));
    }
    for x in &c.commands {
        // An overclock's description names its cap: the config's, and the research that lifts it.
        let mut caps: Vec<Value> = Vec::new();
        if matches!(x.effect, Some(CommandEffect::Overclock { .. })) {
            caps.push(config["modules"]["programs"]["params"]["overclock_base_cap"].clone());
            for e in c.research.iter().flat_map(|i| i.effects()) {
                if let ResearchEffect::OverclockCap { value } = e {
                    caps.push(Value::String(num(*value)));
                }
            }
        }
        let data = (&x.costs, &x.produces, x.boredom, &x.effect, caps);
        cards.push(card("commands", &x.id, &x.name, &x.description, command_rows(x), &data));
    }
    for e in &c.events {
        let mut rows: Vec<Row> = e.unlocks.iter().chain(&e.on_complete).map(unlock).collect();
        if !e.is_one_off() {
            rows.extend(crate::gates::opened(c, &e.id).into_iter().map(|l| row(l, "opens")));
        }
        // What names it inside a condition (a project's `all_now`, a research row's reveal).
        let me = format!("\"{}\"", e.id);
        let names = |v: &dyn Fn() -> String| v().contains(&me);
        let projects: Vec<&str> = c
            .projects
            .iter()
            .filter(|p| names(&|| serde_json::to_string(&p.unlock).unwrap_or_default()))
            .map(|p| p.id.as_str())
            .collect();
        if !projects.is_empty() && !rows.iter().any(|r| r.what.starts_with("projects open")) {
            rows.push(row(format!("projects whose unlock names it: {}", projects.join(", ")), "opens"));
        }
        let research: Vec<&str> = c
            .research
            .iter()
            .filter(|x| names(&|| serde_json::to_string(&(&x.visible_when, &x.reveal_when)).unwrap_or_default()))
            .map(|x| x.id.as_str())
            .collect();
        if !research.is_empty() && !rows.iter().any(|r| r.what.starts_with("research shown")) {
            rows.push(row(format!("research whose showing names it: {}", research.join(", ")), "opens"));
        }
        let text = [e.reward.as_str(), e.effect.as_str()].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>();
        if text.is_empty() && rows.iter().all(|r| r.op == "flag" || r.op == "opens") {
            continue;
        }
        cards.push(card("events", &e.id, &e.title, &text.join(" "), rows, &(&e.unlocks, &e.on_complete, &e.condition)));
    }
    for a in &c.achievements {
        cards.push(card("achievements", &a.id, &a.name, &a.description, Vec::new(), &a.condition));
    }
    for a in &c.achievement_rows {
        let rows = match &a.reward {
            AchievementReward::Modifier { key, value } => {
                let shown = lines(&effects::modifier(key, *value).into_iter().collect::<Vec<_>>());
                with_shown(vec![modifier_row(key, *value)], shown)
            }
            AchievementReward::TalentPoints { count } => {
                vec![row("talent points", "add").value(Fx::from_int(i64::from(*count)))]
            }
            AchievementReward::BoredomCap { amount } => vec![row("Boredom cap", "add").value(*amount)],
        };
        cards.push(card("achievement_rows", &a.id, &a.name, &a.reward_description, rows, &a.reward));
    }
    for w in &c.wave_achievements {
        let rs = match &w.reward {
            WaveReward::FirstRunCredits { amount } => {
                vec![row("each later timeline's first run: Credits", "add").value(*amount).unit("yield")]
            }
            WaveReward::Modifier { key, value } => vec![modifier_row(key, *value)],
            WaveReward::OpensAct3 => vec![row("opens Act 3", "flag")],
        };
        let rows = with_shown(rs, lines(&effects::wave(w)));
        cards.push(card("wave_achievements", &w.id, &w.name, &w.description, rows, &(&w.reward, w.wave)));
    }
    for &axis in AXES {
        let m = hh_core::modules::ideology::modifier_at(r, 1);
        cards.push(card("ideology", &format!("{axis}.rank"), axis, "", rank_rows(r, config, axis), &m));
        // The axis's milestone passive: the config's `passive_<axis>` map of key to factor.
        let passive: BTreeMap<String, Fx> = config["modules"]["ideology"]["params"][format!("passive_{axis}")]
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(k, v)| Some((k.clone(), Fx::parse(v.as_str()?).ok()?)))
            .collect();
        let rows = passive.iter().map(|(k, v)| modifier_row(k, *v)).collect();
        cards.push(card("ideology", &format!("{axis}.passive"), axis, "", rows, &passive));
    }
    let key = |kind: &'static str| move |k: &&'static str| Key { key: k, kind, readers: bases(k).1 };
    let keys = MODIFIER_KEYS
        .iter()
        .map(key("modifier"))
        .chain(hh_core::modules::cortex::TALENT_KEYS.iter().map(key("talent")))
        .collect();
    Dump { cards, keys }
}

pub fn run(c: &hh_core::Config) -> Result<String, String> {
    let r = Rules::new(c)?;
    let config: Value = serde_json::from_str(&c.to_json()).map_err(|e| e.to_string())?;
    let mut s = serde_json::to_string_pretty(&dump(&r, &config)).expect("rows serialize");
    s.push('\n');
    Ok(s)
}
