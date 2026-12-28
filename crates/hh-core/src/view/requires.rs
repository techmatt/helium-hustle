//! (401) What a locked thing waits on, as a few plain words: the `X` of a program line's
//! "Locked: requires X" (its hover card's last line). A quest, research, building or
//! project by its name; a flag by the row that grants it; an event's gate by its
//! condition ("4 shipments"), never its title. Display only.

use super::name;
use crate::content::{
    content, Condition, EarthTech, Event, ProjectReward, Requirement, ResearchEffect, TechEffect, TechPart, Trigger,
    Unlock, Visibility,
};
use crate::rules::Rules;
use crate::state::GameState;
use crate::visibility::shows;

/// "a Research Lab", "Solar Panel ×2" (content names are singular).
fn buildings(id: &str, count: u32) -> String {
    let n = name(id);
    if count == 1 {
        let an = n.chars().next().is_some_and(|c| "AEIOUaeiou".contains(c));
        format!("{} {n}", if an { "an" } else { "a" })
    } else {
        format!("{n} ×{count}")
    }
}

fn counted(count: u32, what: &str) -> String {
    format!("{count} {what}{}", if count == 1 { "" } else { "s" })
}

/// A quest by its title.
pub fn quest(id: &str) -> String {
    content().event(id).map_or_else(|| id.to_string(), |e| e.title.clone())
}

/// A quest by its title without its number: "First Shipment".
pub fn quest_name(id: &str) -> String {
    let title = quest(id);
    title.split_once(" — ").map_or(title.clone(), |(_, t)| t.to_string())
}

fn lower_first(s: &str) -> String {
    let mut ch = s.chars();
    ch.next().map_or_else(String::new, |f| f.to_lowercase().chain(ch).collect())
}

/// (521) `words`, what the thing called `own` waits on, with "(Earth Tech)" after them where they
/// name an Earth Tech row or part of that same name: "requires Rapid Cycling (Earth Tech)".
pub fn apart(own: &str, words: String) -> String {
    let mut rows = content().earth_tech.iter();
    let named = rows.any(|t| t.name == own || t.parts.iter().flatten().any(|p| p.name == own));
    let ends = words.strip_suffix(own).is_some_and(|before| before.is_empty() || before.ends_with(' '));
    if named && ends {
        format!("{words} (Earth Tech)")
    } else {
        words
    }
}

/// The Earth Tech row that grants flag `f` (by its effects or its add-on's), and its part when a
/// part does.
pub(super) fn tech_granting(f: &str) -> Option<(&'static EarthTech, Option<&'static TechPart>)> {
    let gives = |effects: &[TechEffect]| effects.iter().any(|e| matches!(e, TechEffect::Flag { flag } if flag == f));
    content().earth_tech.iter().find_map(|t| {
        if gives(&t.effects) || t.addon.as_ref().is_some_and(|a| gives(&a.effects)) {
            return Some((t, None));
        }
        t.parts.iter().flatten().find(|p| gives(&p.effects)).map(|p| (t, Some(p)))
    })
}

/// A flag by the content row that grants it (a project, Earth Tech row or part, research
/// item or titled event), else its own words.
pub fn flag(r: &Rules, f: &str) -> String {
    let c = content();
    let project = c
        .projects
        .iter()
        .find(|p| p.rewards.iter().any(|w| matches!(w, ProjectReward::Flag { flag, .. } if flag == f)));
    if let Some(p) = project {
        return p.name.clone();
    }
    if let Some((t, part)) = tech_granting(f) {
        return part.map_or(&t.name, |p| &p.name).clone();
    }
    let research =
        c.research.iter().find(|x| matches!(&x.effect, Some(ResearchEffect::CareerFlag { flag, .. }) if flag == f));
    if let Some(x) = research {
        return x.name.clone();
    }
    let event = c.events.iter().find(|e| e.unlocks.iter().any(|u| matches!(u, Unlock::SetFlag { flag } if flag == f)));
    if let Some(e) = event {
        return event_gate(r, e);
    }
    f.replace('_', " ")
}

/// A content requirement's words: an `all_of`'s first part that doesn't hold in `g`.
pub fn requirement(r: &Rules, g: &GameState, req: &Requirement) -> String {
    match crate::modules::economy::waits_on(g, req) {
        Requirement::None => "nothing".to_string(),
        Requirement::Building { building, count } => buildings(building, *count),
        Requirement::QuestCompleted { quest: q } => quest(q),
        Requirement::Research { research } => name(research),
        Requirement::Flag { flag: f } => flag(r, f),
        Requirement::AllOf { .. } => "nothing".to_string(),
    }
}

/// The event whose unlocks open `building`.
pub(super) fn opens_building(building: &str) -> Option<&'static Event> {
    let opens = |u: &Unlock| matches!(u, Unlock::EnableBuilding { building: x } if x == building);
    content().events.iter().find(|e| e.unlocks.iter().any(opens))
}

/// The event whose unlocks open `project`.
pub(super) fn opens_project(project: &str) -> Option<&'static Event> {
    let opens = |u: &Unlock| matches!(u, Unlock::EnableProject { project: x } if x == project);
    content().events.iter().find(|e| e.unlocks.iter().any(opens))
}

/// An event's gate: a quest's title; a one-off event's condition, or its trigger when the
/// condition is immediate.
pub fn event_gate(r: &Rules, e: &Event) -> String {
    // A quest (main or side) by its name; a one-off event by what makes it fire.
    if (e.is_chain() || e.is_side()) && !e.title.is_empty() {
        return e.title.clone();
    }
    match &e.condition {
        Condition::Immediate => match &e.trigger {
            Trigger::GameStart { run_number: Some(n) } => format!("run {n}"),
            Trigger::GameStart { run_number: None } => "a new run".to_string(),
            Trigger::QuestComplete { quest: q } => quest(q),
            Trigger::BoredomPhase { phase } => format!("boredom phase {phase}"),
            Trigger::Flag { flag: f, .. } => flag(r, f),
            Trigger::Fell { .. } => "a timeline's end".to_string(),
        },
        c => condition(r, c),
    }
}

/// (507) Every way the view would word `e`'s gate and condition, for `hh-sim view-texts` (a page
/// shows one only where it locks something).
pub fn event_words(r: &Rules, e: &Event) -> Vec<String> {
    vec![event_gate(r, e), condition(r, &e.condition), super::projects::condition_text(r, &e.condition)]
}

/// (493) What a closed project waits on now: of several conditions, the first that fails.
pub fn closed(r: &Rules, g: &GameState, c: &Condition) -> String {
    match c {
        Condition::AllNow { all } => {
            let fails = all.iter().find(|c| !crate::modules::events::holds(r, g, "", c));
            fails.or(all.first()).map_or_else(|| "nothing".to_string(), |c| closed(r, g, c))
        }
        c => condition(r, c),
    }
}

/// A condition's words: the common ones short, the rest as a project card says them.
pub fn condition(r: &Rules, c: &Condition) -> String {
    match c {
        Condition::BuildingOwned { building, count } => buildings(building, *count),
        Condition::ShipmentCompleted { count } => counted(*count, "shipment"),
        Condition::ResearchCompleted { research } => name(research),
        Condition::QuestActive { quest: q } => format!("reaching {}", quest(q)),
        Condition::FlagSet { flag: f } => flag(r, f),
        Condition::Retirements { count } => counted(*count, "retirement"),
        Condition::ProjectEnabled { project } => {
            let by = opens_project(project);
            by.map_or_else(|| "an event not in the game yet".to_string(), |e| event_gate(r, e))
        }
        Condition::IdeologyRank { axis, rank } => {
            format!("rank {rank} in the {} ideology", crate::modifiers::display_name_or_words(axis))
        }
        Condition::IdeologyRankAny { rank } => format!("rank {rank} in any ideology"),
        Condition::IdeologyRankEach { rank } => format!("rank {rank} in every ideology"),
        Condition::ProjectCompleted { project } => name(project),
        Condition::EarthTech { tech } => content().earth_tech_name(tech).to_string(),
        Condition::EarthTechPoints { amount } => {
            format!("{} Earth Tech this timeline", super::projects::two_places(*amount))
        }
        Condition::CalendarYear { year } => format!("the year {year}"),
        Condition::SuperTimeline => "a super timeline".to_string(),
        // 493: speculators each run, once a wave has landed in it; ATLAS once in the career.
        Condition::AdversaryPresent { adversary } if adversary == crate::modules::adversaries::SPECULATORS => {
            "a wave of speculators this run".to_string()
        }
        Condition::AdversaryPresent { .. } => "ATLAS noticing you".to_string(),
        // 493: a ship by the Earth Tech row that opens it.
        Condition::EarthBuilds { ship } => {
            let opens = |e: &TechEffect| matches!(e, TechEffect::Ship { ship: s } if s == ship);
            let row = content().earth_tech.iter().find(|t| t.effects.iter().any(opens));
            row.map_or_else(|| name(ship), |t| t.name.clone())
        }
        Condition::Immediate => "nothing".to_string(),
        Condition::Never => "something not in the game yet".to_string(),
        _ => lower_first(&super::projects::condition_text(r, c)),
    }
}

/// (437) Where an `ideology_rank` project stands: the rank that opens it for the timeline,
/// the rank that funds it (`events::rank_to_fund`), the run's rank now, and whether this
/// timeline's best has opened it (never in Act 1, as `events::holds`). Display only: the
/// rule is `events::holds`.
#[derive(Debug, Clone)]
pub struct RankGate {
    pub who: String,
    pub open_rank: i64,
    pub fund_rank: i64,
    pub rank: i64,
    pub opened: bool,
}

pub fn rank_gate(r: &Rules, g: &GameState, axis: &str, open_rank: i64) -> RankGate {
    let best = g.career.max_ideology_ranks.get(axis).copied().unwrap_or(0);
    RankGate {
        who: crate::modifiers::display_name_or_words(axis),
        open_rank,
        fund_rank: crate::modules::events::rank_to_fund(r, open_rank),
        rank: crate::modules::ideology::rank(r, g, axis),
        opened: !crate::modules::career::act1(g) && best >= open_rank,
    }
}

impl RankGate {
    /// Opened, and the run's rank is under the funding rank.
    pub fn under(&self) -> bool {
        self.opened && self.rank < self.fund_rank
    }

    /// The one text every surface shows (a milestone's hover, the Projects card). Opened:
    /// "Opened at rank 5 this timeline. Funding it needs Humanist rank 2; yours is 0." (the
    /// last clause only while under it). Not opened, after the surface's own words for what
    /// opens it: "Funding it then needs Humanist rank 2."
    pub fn sentence(&self) -> String {
        let RankGate { who, open_rank, fund_rank, .. } = self;
        let rank = super::stock::signed_rank(self.rank);
        if !self.opened {
            format!("Funding it then needs {who} rank {fund_rank}.")
        } else if self.under() {
            format!(
                "Opened at rank {open_rank} this timeline. Funding it needs {who} rank {fund_rank}; yours is {rank}."
            )
        } else {
            format!("Opened at rank {open_rank} this timeline. Funding it needs {who} rank {fund_rank}.")
        }
    }

    /// The `X` of a program line's "Locked: requires X".
    pub fn requires(&self) -> String {
        let RankGate { who, open_rank, fund_rank, .. } = self;
        let rank = super::stock::signed_rank(self.rank);
        if self.opened {
            format!("{who} rank {fund_rank}; yours is {rank} (opened at rank {open_rank} this timeline)")
        } else {
            format!("{who} rank {open_rank} this timeline, then rank {fund_rank} to fund it")
        }
    }
}

/// What a locked building waits on: its `requires`, else the gate of the event that
/// enables it.
pub fn building(r: &Rules, g: &GameState, b: &crate::content::Building) -> String {
    if !crate::modules::economy::requirement_met(g, &b.requires) {
        return requirement(r, g, &b.requires);
    }
    let by = opens_building(&b.id);
    by.map_or_else(|| requirement(r, g, &b.requires), |e| event_gate(r, e))
}

/// What a hidden research item waits on: its `visible_when` (an earlier run's purchase
/// stands in for it), then its group's `reveal_when`.
pub fn research(r: &Rules, g: &GameState, item: &crate::content::Research) -> String {
    let opened = shows(g, &item.visible_when) || g.career.researched.contains(&item.id);
    if opened && !shows(g, &item.reveal_when) {
        visibility(r, g, &item.reveal_when)
    } else {
        visibility(r, g, &item.visible_when)
    }
}

/// The first condition in `v` that doesn't hold in `g` (an `any_of`'s first when none does).
pub fn visibility(r: &Rules, g: &GameState, v: &Visibility) -> String {
    match v {
        Visibility::Always => "nothing".to_string(),
        Visibility::Never => "something not in the game yet".to_string(),
        Visibility::EventCompleted { event } | Visibility::EventSeen { event } => {
            content().event(event).map_or_else(|| event.clone(), |e| event_gate(r, e))
        }
        Visibility::ResearchPurchased { research } => name(research),
        Visibility::ShipmentsCompleted { count } => counted(*count, "shipment"),
        Visibility::QuestCompleted { quest: q } => quest(q),
        Visibility::QuestActive { quest: q } => format!("reaching {}", quest(q)),
        Visibility::Flag { flag: f } => flag(r, f),
        Visibility::EarthTech { tech } => {
            content().earth_tech_any(tech).map_or_else(|| tech.clone(), |(t, p)| p.map_or(&t.name, |p| &p.name).clone())
        }
        Visibility::AllOf { all } => {
            all.iter().find(|x| !shows(g, x)).map_or_else(|| "nothing".to_string(), |x| visibility(r, g, x))
        }
        Visibility::AnyOf { any } => any.first().map_or_else(|| "nothing".to_string(), |x| visibility(r, g, x)),
    }
}
