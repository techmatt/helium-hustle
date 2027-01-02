//! The help cards' icon rows (302): for each shown resource, short rows ("Made by", "Used
//! for", "Stored in"; Boredom's "Raised by", "Eased by", "Cap from") generated from the
//! content's data, never typed. A row names only what the player has met: a building or
//! command shown now, research or a project shown in its open panel, a tile shown in the
//! nav grid. An empty row is left out (Matt, 302). The written text is `content/panels.json`'s
//! `resource_help.<id>` rows; the client puts the two together. Display only.

use serde::Serialize;
use std::collections::BTreeMap;

use super::effects::ESCALATION_KEY;
use super::{NavView, Text};
use crate::content::{content, BuildingEffect, CommandEffect, ProjectReward, ResearchEffect};
use crate::fx::Fx;
use crate::modules::economy::{self, BOREDOM};
use crate::modules::programs as program_rules;
use crate::modules::{achievements, boredom, cortex, events, projects, research};
use crate::rules::Rules;
use crate::state::GameState;

/// A row with more items than this shows each kind once ("Buildings, projects"), not each
/// item by name.
const MAX_NAMED: usize = 3;

/// One thing a row names: a content row (`building`, `command`, `research`, `project`) by
/// id, a nav tile (`tile`: a panel or a system, by its tile id), a player action
/// (`action`: Buy Land), the day's own growth (`day`), or a whole kind (`kinds`: `id` is the
/// kind, `name` its plural).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct HelpItem {
    pub kind: &'static str,
    pub id: Text,
    pub name: Text,
}

/// One icon row: its label and the things it names, never empty.
#[derive(Debug, Clone, Serialize)]
pub struct HelpRow {
    pub label: &'static str,
    pub items: Vec<HelpItem>,
}

/// A resource's card rows (Boredom's written text switches on `View::boredom.cap`).
#[derive(Debug, Clone, Serialize)]
pub struct ResourceHelp {
    pub id: Text,
    pub rows: Vec<HelpRow>,
}

fn item(kind: &'static str, id: Text, name: Text) -> HelpItem {
    HelpItem { kind, id, name }
}

/// A kind's plural, for a row too long to name each item.
fn plural(kind: &str) -> Text {
    match kind {
        "building" => "Buildings",
        "command" => "Commands",
        "research" => "Research",
        "project" => "Projects",
        _ => "Other",
    }
}

/// `items` (in order, duplicates dropped) as a row, or `None` when empty. More than
/// [`MAX_NAMED`] content rows fold each kind of content row into one item; tiles, actions
/// and the day stay as they are.
fn row(label: &'static str, items: Vec<HelpItem>) -> Option<HelpRow> {
    let mut seen: Vec<HelpItem> = Vec::new();
    for i in items {
        if !seen.contains(&i) {
            seen.push(i);
        }
    }
    if seen.is_empty() {
        return None;
    }
    if seen.len() > MAX_NAMED {
        let mut folded: Vec<HelpItem> = Vec::new();
        for i in seen {
            let one = match i.kind {
                "building" | "command" | "research" | "project" => item("kinds", i.kind, plural(i.kind)),
                _ => i,
            };
            if !folded.contains(&one) {
                folded.push(one);
            }
        }
        seen = folded;
    }
    Some(HelpRow { label, items: seen })
}

/// What a fresh game hides until met, read once per view.
struct Met<'a> {
    r: &'a Rules,
    g: &'a GameState,
    nav: &'a [NavView],
    /// The shown commands with what one run costs, makes and does to boredom now
    /// (`programs::flows`, `flat_boredom`: research overrides and project rewards in, so
    /// Introspect's circuits and relief once the AI Consciousness Act is done count).
    cmds: Vec<Cmd>,
    /// What research and talents add to the buildings' own rates (a Battery's Energy, 449).
    base: economy::BaseChanges,
}

struct Cmd {
    c: &'static crate::content::Command,
    costs: BTreeMap<String, Fx>,
    produces: BTreeMap<String, Fx>,
    boredom: Fx,
}

impl Cmd {
    fn item(&self) -> HelpItem {
        item("command", &self.c.id, &self.c.name)
    }
}

impl Met<'_> {
    fn tile(&self, id: &str) -> Option<HelpItem> {
        self.nav.iter().find(|t| t.id == id && t.visible).map(|t| item("tile", t.id, t.name))
    }

    fn buildings(&self) -> impl Iterator<Item = &'static crate::content::Building> + '_ {
        content().buildings.iter().filter(|b| economy::visible(self.g, b))
    }

    fn commands(&self) -> impl Iterator<Item = &Cmd> + '_ {
        self.cmds.iter()
    }

    /// Research shown in an open Research panel.
    fn research(&self) -> Vec<&'static crate::content::Research> {
        if self.tile("research").is_none() {
            return Vec::new();
        }
        content().research.iter().filter(|x| research::shown(self.g, x)).collect()
    }

    /// Projects shown in an open Projects panel (open now, or done).
    fn projects(&self) -> Vec<&'static crate::content::Project> {
        if self.tile("projects").is_none() {
            return Vec::new();
        }
        content()
            .projects
            .iter()
            .filter(|p| projects::unlocked(self.r, self.g, p) || projects::completed(self.g, &p.id))
            .collect()
    }
}

/// Every shown resource's rows, in content order.
pub(super) fn resources(r: &Rules, g: &GameState, nav: &[NavView], shown: &[&str]) -> Vec<ResourceHelp> {
    let cmds = content()
        .commands
        .iter()
        .filter(|c| program_rules::visible(g, c))
        .map(|c| {
            let (costs, produces) = program_rules::flows(r, g, c);
            Cmd { c, costs, produces, boredom: program_rules::flat_boredom(r, g, c) }
        })
        .collect();
    let m = Met { r, g, nav, cmds, base: economy::base_changes(g) };
    content()
        .resources
        .iter()
        .filter(|res| shown.contains(&res.id.as_str()))
        .map(|res| {
            let id = res.id.as_str();
            let rows = if id == BOREDOM { boredom_rows(&m) } else { resource_rows(&m, id) };
            ResourceHelp { id, rows: rows.into_iter().flatten().collect() }
        })
        .collect()
}

fn has(a: &BTreeMap<String, Fx>, res: &str) -> bool {
    a.get(res).is_some_and(|x| *x > Fx::ZERO)
}

fn resource_rows(m: &Met, id: &'static str) -> Vec<Option<HelpRow>> {
    let traded = m.r.p.shipments.base_values.contains_key(id);
    let pads = m.tile("launch_pads");

    let mut made = Vec::new();
    for b in m.buildings() {
        let grants = b.effects.iter().any(|e| matches!(e, BuildingEffect::Grant { resource, .. } if resource == id));
        if has(&b.produces, id) || grants || m.base.adds_to(b, id).next().is_some() {
            made.push(item("building", &b.id, &b.name));
        }
    }
    for x in m.commands().filter(|x| has(&x.produces, id)) {
        made.push(x.item());
    }
    // (493) A completed project makes some each day (the Universal Research Archive) or sells its
    // excess for it (the Power Export Treaty).
    for p in m.projects().into_iter().filter(|p| projects::completed(m.g, &p.id)) {
        let gives = |x: &ProjectReward| match x {
            ProjectReward::ProducePerDay { resource, .. } => resource == id,
            ProjectReward::SellExcess { .. } | ProjectReward::FixedCreditsPerDay { .. } => id == economy::CREDITS,
            _ => false,
        };
        if p.rewards.iter().any(gives) {
            made.push(item("project", &p.id, &p.name));
        }
    }
    // Land comes from Buy Land; credits from launches (every traded good sells for them).
    if id == economy::LAND {
        made.push(item("action", "buy_land", "Buy Land"));
    }
    if id == economy::CREDITS && !m.r.p.shipments.base_values.is_empty() {
        made.extend(pads.clone());
    }

    let mut used = Vec::new();
    for b in m.buildings() {
        if has(&b.cost, id) || has(&b.upkeep, id) || (id == economy::LAND && b.land > 0) {
            used.push(item("building", &b.id, &b.name));
        }
    }
    for x in m.commands().filter(|x| has(&x.costs, id)) {
        used.push(x.item());
    }
    // Buy Land is priced in credits (`economy::land_price`).
    if id == economy::CREDITS {
        used.push(item("action", "buy_land", "Buy Land"));
    }
    // Research is priced in science (`research::price`).
    if id == economy::SCIENCE {
        for x in m.research() {
            used.push(item("research", &x.id, &x.name));
        }
    }
    for p in m.projects().into_iter().filter(|p| has(&p.costs, id)) {
        used.push(item("project", &p.id, &p.name));
    }
    // Launches burn propellant, draw energy (405) and ship every traded good.
    let launch = &m.r.p.shipments;
    if traded
        || (id == crate::modules::shipments::PROPELLANT && launch.fuel_per_pad > Fx::ZERO)
        || (id == economy::ENERGY && launch.energy_per_pad > Fx::ZERO)
    {
        used.extend(pads);
    }
    match id {
        economy::PROCESSORS => used.extend(m.tile("programs")),
        crate::modules::earth_tech::EARTH_TECH_POINTS => used.extend(m.tile("earth_lab")),
        // ATLAS's appeasement takes new Insight too, once he is met (322).
        crate::modules::cortex::INSIGHT => {
            used.extend(m.tile("cortex"));
            if crate::modules::atlas::met(m.g) {
                used.extend(m.tile("adversaries"));
            }
        }
        // CIPHER's ransom, once he is met (666).
        economy::CREDITS if crate::modules::cipher::met(m.g) => used.extend(m.tile("adversaries")),
        _ => {}
    }

    let stored: Vec<HelpItem> = m
        .buildings()
        .filter(|b| b.effects.iter().any(|e| matches!(e, BuildingEffect::Store { resource, .. } if resource == id)))
        .map(|b| item("building", &b.id, &b.name))
        .collect();
    vec![row("Made by", made), row("Used for", used), row("Stored in", stored)]
}

fn boredom_rows(m: &Met) -> Vec<Option<HelpRow>> {
    let mut raised = Vec::new();
    // The day's own growth, once Burnout has started it.
    if boredom::started(m.g) {
        raised.push(item("day", "growth", "Each day"));
    }
    for x in m.commands().filter(|x| x.boredom > Fx::ZERO) {
        raised.push(x.item());
    }

    let mut eased = Vec::new();
    for x in m.commands() {
        if x.boredom < Fx::ZERO || matches!(x.c.effect, Some(CommandEffect::Dream)) {
            eased.push(x.item());
        }
    }
    for b in m.buildings() {
        if b.effects
            .iter()
            .any(|e| matches!(e, BuildingEffect::DreamRelief { .. } | BuildingEffect::BoredomRelief { .. }))
        {
            eased.push(item("building", &b.id, &b.name));
        }
    }
    // 497: full pads' launches, with their talent.
    if cortex::bonus(m.g, "pad_launch_boredom_cut") > Fx::ZERO {
        eased.extend(m.tile("launch_pads"));
    }
    // 361: the Abstract Theorems' tiers, which tame the yearly escalation.
    for x in m.research() {
        if x.effects()
            .iter()
            .any(|e| matches!(e, ResearchEffect::Modifiers { values } if values.contains_key(ESCALATION_KEY)))
        {
            eased.push(item("research", &x.id, &x.name));
        }
    }

    // The cap's sources (`boredom::cap_value`), only while it has one: each building
    // storing boredom, the Cortex once a talent adds to it, Achievements once a row does and Story
    // once a quest does.
    let mut cap = Vec::new();
    if boredom::cap(m.r, m.g).is_some() {
        for b in m.buildings() {
            if b.effects.iter().any(|e| matches!(e, BuildingEffect::Store { resource, .. } if resource == BOREDOM)) {
                cap.push(item("building", &b.id, &b.name));
            }
        }
        if cortex::bonus(m.g, "boredom_cap_add") > Fx::ZERO {
            cap.extend(m.tile("cortex"));
        }
        if achievements::boredom_cap_add(m.r, m.g) > Fx::ZERO {
            cap.extend(m.tile("achievements"));
        }
        // 564: a completed quest's `boredom_cap` (Electric Sheep's).
        if events::boredom_cap_add(m.g) > Fx::ZERO {
            cap.extend(m.tile("story"));
        }
    }
    vec![row("Raised by", raised), row("Eased by", eased), row("Cap from", cap)]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn it(kind: &'static str, id: Text) -> HelpItem {
        item(kind, id, id)
    }

    #[test]
    fn rows_fold_long_lists_and_drop_empty_ones() {
        assert!(row("Made by", vec![]).is_none(), "an empty row is left out");
        let short = row("Used for", vec![it("building", "a"), it("building", "a"), it("command", "b")]).unwrap();
        assert_eq!(short.items.len(), 2, "duplicates dropped, a short row names each");
        let long = row(
            "Used for",
            vec![
                it("building", "a"),
                it("building", "b"),
                it("command", "c"),
                it("project", "d"),
                it("tile", "launch_pads"),
            ],
        )
        .unwrap();
        let names: Vec<_> = long.items.iter().map(|i| i.name).collect();
        assert_eq!(names, ["Buildings", "Commands", "Projects", "launch_pads"]);
    }
}
