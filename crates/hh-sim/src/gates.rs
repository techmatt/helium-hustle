//! `hh-sim gates`: what each quest opens, read from the content in one place.
//! A quest gates content four ways (docs/rules/economy.md, events.md): its own
//! unlocks (on completion: nav panels, projects, flags, grants, modifiers, talent points
//! and what a later run starts with or keeps), a building's or command's `requires` (`quest_completed`),
//! research `visible_when` (`quest_completed`) and a project's `quest_active` unlock. One-off
//! events follow, with the research their firing reveals this run (`reveal_when`)
//! and, as under a quest, what the career flags they set open. docs/arc.md
//! keeps the design's hand-written "Opens" column; this is what is built.

use std::fmt::Write as _;

use hh_core::content::{content, Condition, Content, Requirement, Trigger, Unlock, Visibility};

fn unlock(u: &Unlock) -> String {
    match u {
        Unlock::EnableNavPanel { panel } => format!("panel {panel}"),
        Unlock::EnableProject { project } => format!("project {project}"),
        Unlock::SetFlag { flag } => format!("flag {flag}"),
        Unlock::Grant { resource, amount } => format!("grant {} {resource}", crate::effect_lines::num(*amount)),
        Unlock::Modifier { key, value } => format!("modifier {key} x{value}"),
        Unlock::TalentPoints { count } => format!("talent points +{count}"),
        Unlock::BoredomCap { amount } => format!("boredom cap +{}", crate::effect_lines::num(*amount)),
        Unlock::FirstFullLaunch { demand } => {
            format!("each run's first full launch at {}% demand", crate::effect_lines::num(demand.mul_int(100)))
        }
        Unlock::KeepResearch { research } => format!("keeps research {research}"),
        Unlock::StartWith { resource, amount } => {
            format!("runs start with {} {resource}", crate::effect_lines::num(*amount))
        }
        Unlock::RelieveBoredom { amount } => format!("boredom -{}, once", crate::effect_lines::num(*amount)),
    }
}

fn visible_on(v: &Visibility, q: &str) -> bool {
    match v {
        Visibility::QuestCompleted { quest } | Visibility::QuestActive { quest } => quest == q,
        Visibility::AllOf { all: xs } | Visibility::AnyOf { any: xs } => xs.iter().any(|x| visible_on(x, q)),
        _ => false,
    }
}

/// A research row's `reveal_when` waits on the one-off event `ev` firing this run.
fn revealed_by(v: &Visibility, ev: &str) -> bool {
    match v {
        Visibility::EventCompleted { event } => event == ev,
        Visibility::AllOf { all: xs } | Visibility::AnyOf { any: xs } => xs.iter().any(|x| revealed_by(x, ev)),
        _ => false,
    }
}

fn visible_with(v: &Visibility, f: &str) -> bool {
    match v {
        Visibility::Flag { flag } => flag == f,
        Visibility::AllOf { all: xs } | Visibility::AnyOf { any: xs } => xs.iter().any(|x| visible_with(x, f)),
        _ => false,
    }
}

/// What a career flag opens: research shown, buildings, commands, projects, side quests.
fn flag(c: &Content, f: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut row = |what: &str, items: Vec<String>| {
        if !items.is_empty() {
            out.push(format!("    {what}: {}", items.join(", ")));
        }
    };
    let needs = |r: &Requirement| r.parts().iter().any(|p| matches!(p, Requirement::Flag { flag } if flag == f));
    row(
        "research shown",
        c.research.iter().filter(|r| visible_with(&r.visible_when, f)).map(|r| r.id.clone()).collect(),
    );
    row("buildings", c.buildings.iter().filter(|b| needs(&b.requires)).map(|b| b.id.clone()).collect());
    row("commands", c.commands.iter().filter(|x| needs(&x.requires)).map(|x| x.id.clone()).collect());
    let opens = |p: &&hh_core::content::Project| matches!(&p.unlock, Condition::FlagSet { flag } if flag == f);
    row("projects", c.projects.iter().filter(opens).map(|p| p.id.clone()).collect());
    row(
        "side quests started",
        c.events
            .iter()
            .filter(|e| matches!(&e.trigger, Trigger::Flag { flag, .. } if flag == f))
            .map(|e| e.id.clone())
            .collect(),
    );
    out
}

/// What quest `q` opens, a line each (its unlocks left out: `effect-rows` types those).
pub(crate) fn opened(c: &Content, q: &str) -> Vec<String> {
    quest(c, q).into_iter().filter(|l| !l.trim_start().starts_with("on ")).map(|l| l.trim().to_string()).collect()
}

/// One quest's lines.
fn quest(c: &Content, q: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut row = |what: &str, items: Vec<String>| {
        if !items.is_empty() {
            out.push(format!("  {what}: {}", items.join(", ")));
        }
    };
    let e = c.event(q).expect("a quest id");
    row("on completion", e.unlocks.iter().chain(&e.on_complete).map(unlock).collect());
    let done =
        |r: &Requirement| r.parts().iter().any(|p| matches!(p, Requirement::QuestCompleted { quest } if quest == q));
    row("buildings once done", c.buildings.iter().filter(|b| done(&b.requires)).map(|b| b.id.clone()).collect());
    row("commands once done", c.commands.iter().filter(|x| done(&x.requires)).map(|x| x.id.clone()).collect());
    row(
        "research shown once done",
        c.research.iter().filter(|r| visible_on(&r.visible_when, q)).map(|r| r.id.clone()).collect(),
    );
    row(
        "projects open while active",
        c.projects
            .iter()
            .filter(|p| matches!(&p.unlock, Condition::QuestActive { quest } if quest == q))
            .map(|p| p.id.clone())
            .collect(),
    );
    out
}

/// What each flag `unlocks` sets opens, under it.
fn flags<'a>(c: &Content, unlocks: impl IntoIterator<Item = &'a Unlock>, t: &mut String) {
    for u in unlocks {
        let Unlock::SetFlag { flag: f } = u else { continue };
        let lines = flag(c, f);
        if !lines.is_empty() {
            let _ = writeln!(t, "  flag {f}:");
            for l in lines {
                let _ = writeln!(t, "{l}");
            }
        }
    }
}

/// Every chain and side quest in file order, each with what it opens; then
/// each one-off event that unlocks something or reveals research, with what its flags open.
pub fn run() -> String {
    let c = content();
    let mut t = String::new();
    for e in c.events.iter().filter(|e| !e.is_one_off()) {
        let tag = e.beat.clone().unwrap_or_else(|| e.category.clone());
        let _ = writeln!(t, "{} ({tag}) {}", e.id, e.title);
        for l in quest(c, &e.id) {
            let _ = writeln!(t, "{l}");
        }
        flags(c, e.unlocks.iter().chain(&e.on_complete), &mut t);
    }
    for e in c.events.iter().filter(|e| e.is_one_off()) {
        let revealed: Vec<&str> =
            c.research.iter().filter(|r| revealed_by(&r.reveal_when, &e.id)).map(|r| r.id.as_str()).collect();
        if e.unlocks.is_empty() && revealed.is_empty() {
            continue;
        }
        let _ = writeln!(t, "{} (event{})", e.id, if e.silent { ", silent" } else { "" });
        if !e.unlocks.is_empty() {
            let _ = writeln!(t, "  on firing: {}", e.unlocks.iter().map(unlock).collect::<Vec<_>>().join(", "));
        }
        if !revealed.is_empty() {
            let _ = writeln!(t, "  research revealed this run: {}", revealed.join(", "));
        }
        flags(c, &e.unlocks, &mut t);
    }
    t
}
