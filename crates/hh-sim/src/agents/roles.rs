//! Content rows found by the part they play (197): the command that loads pads, the one
//! that buys a resource, an axis's boredom tool, the building that makes science. The
//! expert's code asks here and names no building, command or research itself (a test
//! holds it to that: `the_sim_players_name_no_content`), so a renamed or new row is picked
//! up from `content/`, and a content variant plays without a code change. The rule binds
//! the expert (Matt, 2026-12-03); the generalist asks here too and names content only in
//! its special-case table (`generalist/cases.rs`), which the test leaves out.
//!
//! Each answer is read from the row's own fields (its effect, what it costs and makes,
//! what it requires, its ideology tag): no ids here either, outside the test that pins
//! today's answers.

use hh_core::content::{content, Building, BuildingEffect, Command, CommandEffect, Requirement, ResearchEffect};
use hh_core::Fx;

fn command(f: impl Fn(&Command) -> bool) -> Option<&'static str> {
    content().commands.iter().find(|c| f(c)).map(|c| c.id.as_str())
}

fn building(f: impl Fn(&Building) -> bool) -> Option<&'static str> {
    content().buildings.iter().find(|b| f(b)).map(|b| b.id.as_str())
}

/// The command that loads the pads; "" when content has none (as for the others below
/// that return a bare id: no command has that id, so nothing runs or unlocks on it).
pub fn load() -> &'static str {
    command(|c| matches!(c.effect, Some(CommandEffect::LoadPads))).unwrap_or("")
}

/// The command that launches full pads.
pub fn launch() -> &'static str {
    command(|c| matches!(c.effect, Some(CommandEffect::LaunchFullPads))).unwrap_or("")
}

/// The building a pad is: the one the load command asks for.
pub fn pad() -> &'static str {
    content()
        .commands
        .iter()
        .find(|c| matches!(c.effect, Some(CommandEffect::LoadPads)))
        .and_then(
            |c| if let Requirement::Building { building, .. } = &c.requires { Some(building.as_str()) } else { None },
        )
        .unwrap_or("")
}

/// The Dream command (the effect of that name).
pub fn dream() -> &'static str {
    command(|c| matches!(c.effect, Some(CommandEffect::Dream))).unwrap_or("")
}

/// The Fund command of an ideology axis.
pub fn fund(axis: &str) -> &'static str {
    command(|c| matches!(&c.effect, Some(CommandEffect::Fund { axis: a }) if a == axis)).unwrap_or("")
}

/// The command that buys energy, and the building it asks for (484); `None` when content has none.
pub fn power() -> Option<(&'static str, &'static str)> {
    content().commands.iter().find(|c| c.produces.get("energy").is_some_and(|e| *e > Fx::ZERO)).and_then(|c| {
        match &c.requires {
            Requirement::Building { building, .. } => Some((c.id.as_str(), building.as_str())),
            _ => None,
        }
    })
}

/// The Overclock commands, each with the building category it speeds up (433).
pub fn overclocks() -> impl Iterator<Item = (&'static str, &'static str)> {
    content().commands.iter().filter_map(|c| match &c.effect {
        Some(CommandEffect::Overclock { target, .. }) => Some((c.id.as_str(), target.as_str())),
        _ => None,
    })
}

/// The Promote command of a good.
pub fn promote(good: &str) -> &'static str {
    command(|c| matches!(&c.effect, Some(CommandEffect::Promote { good: g }) if g == good)).unwrap_or("")
}

/// The command that buys `res` with credits (it costs credits, at most energy beside
/// them, and makes only that resource); the cheapest a unit when there are several.
pub fn buy(res: &str) -> &'static str {
    let per_unit = |c: &Command| {
        c.costs.get("credits").copied().unwrap_or(Fx::ZERO) / c.produces.get(res).copied().unwrap_or(Fx::ONE)
    };
    content()
        .commands
        .iter()
        .filter(|c| c.effect.is_none() && c.produces.len() == 1 && c.produces.get(res).is_some_and(|x| *x > Fx::ZERO))
        .filter(|c| {
            c.costs.get("credits").is_some_and(|x| *x > Fx::ZERO)
                && c.costs.keys().all(|k| k == "credits" || k == "energy")
        })
        .min_by_key(|c| per_unit(c))
        .map_or("", |c| c.id.as_str())
}

/// The resources a building's price may ask for that a command buys, each with that
/// command, dearest a unit first: what a purchase short of an input is bridged with.
pub fn input_bridges() -> Vec<(&'static str, &'static str)> {
    let c = content();
    let price = |cmd: &str| c.command(cmd).and_then(|x| x.costs.get("credits")).copied().unwrap_or(Fx::ZERO);
    let mut out: Vec<(&'static str, &'static str)> = c
        .resources
        .iter()
        .filter(|r| c.buildings.iter().any(|b| b.cost.contains_key(&r.id)))
        .map(|r| (r.id.as_str(), buy(&r.id)))
        .filter(|x| !x.1.is_empty())
        .collect();
    out.sort_by_key(|x| std::cmp::Reverse(price(x.1)));
    out
}

/// The command a step rests on: it spends nothing and has no effect of its own.
pub fn rest() -> &'static str {
    command(|c| c.costs.is_empty() && c.effect.is_none()).unwrap_or("")
}

/// The plain credit command: open from the start, it spends energy alone and has no
/// effect but its credits; the most credits a step when there are several.
pub fn earner() -> &'static str {
    content()
        .commands
        .iter()
        .filter(|c| {
            c.effect.is_none()
                && matches!(c.requires, Requirement::None)
                && !c.costs.is_empty()
                && c.costs.keys().all(|k| k == "energy")
        })
        .filter(|c| c.produces.len() == 1)
        .max_by_key(|c| c.produces.get("credits").copied().unwrap_or(Fx::ZERO))
        .map_or("", |c| c.id.as_str())
}

/// The first building of content that makes `res`.
pub fn maker(res: &str) -> &'static str {
    building(|b| b.produces.get(res).is_some_and(|x| *x > Fx::ZERO)).unwrap_or("")
}

/// The research `r` names, if research is what it asks for.
fn research_named(r: &'static Requirement) -> Option<&'static str> {
    match r {
        Requirement::Research { research } => Some(research.as_str()),
        _ => None,
    }
}

/// The research the Earth Tech maker (the building that makes Earth Tech points, today's
/// Proving Grounds) requires: its charter (248); "" when it needs none.
pub fn earth_tech_charter() -> &'static str {
    let maker = maker(hh_core::modules::earth_tech::EARTH_TECH_POINTS);
    content().building(maker).and_then(|b| research_named(&b.requires)).unwrap_or("")
}

/// The command that is an axis's boredom tool: tagged with the axis, and it dreams or
/// relieves boredom.
pub fn tool_command(axis: &str) -> Option<&'static str> {
    command(|c| {
        c.ideology.as_deref() == Some(axis) && (matches!(c.effect, Some(CommandEffect::Dream)) || c.boredom < Fx::ZERO)
    })
}

/// The building that is an axis's boredom tool: tagged with the axis, and it raises
/// boredom's cap.
pub fn tool_building(axis: &str) -> Option<&'static str> {
    building(|b| {
        b.ideology.as_deref() == Some(axis)
            && b.effects.iter().any(|e| matches!(e, BuildingEffect::Store { resource, .. } if resource == "boredom"))
    })
}

/// Every axis's boredom-tool building.
pub fn tool_buildings() -> Vec<&'static str> {
    content()
        .buildings
        .iter()
        .filter(|b| {
            b.ideology.is_some()
                && b.effects
                    .iter()
                    .any(|e| matches!(e, BuildingEffect::Store { resource, .. } if resource == "boredom"))
        })
        .map(|b| b.id.as_str())
        .collect()
}

/// The research that opens an axis's boredom tool (its command's, else its building's).
pub fn tool_research(axis: &str) -> Option<&'static str> {
    let c = content();
    match tool_command(axis).and_then(|id| c.command(id)) {
        Some(cmd) => research_named(&cmd.requires),
        None => tool_building(axis).and_then(|id| c.building(id)).and_then(|b| research_named(&b.requires)),
    }
}

/// The research a command asks for, if it asks for one.
pub fn research_of(command_id: &str) -> Option<&'static str> {
    content().command(command_id).and_then(|c| research_named(&c.requires))
}

/// The research a building requires, if it is research (310: the Arbitrage Engine's).
pub fn research_of_building(building_id: &str) -> Option<&'static str> {
    content().building(building_id).and_then(|b| research_named(&b.requires))
}

/// The research that makes Arbitrage Engines remove more speculators (Speculator Analysis,
/// its `engine_removal_mult` modifier).
pub fn engine_booster() -> Option<&'static str> {
    content()
        .research
        .iter()
        .find(|r| matches!(&r.effect, Some(hh_core::content::ResearchEffect::Modifier { key, .. }) if key == "engine_removal_mult"))
        .map(|r| r.id.as_str())
}

/// The research that tames boredom's escalation (the Abstract Theorems' tiers): every row
/// whose effect multiplies `escalation_excess_mult`, in content order.
pub fn escalation_research() -> impl Iterator<Item = &'static str> {
    content()
        .research
        .iter()
        .filter(|r| match &r.effect {
            Some(ResearchEffect::Modifier { key, .. }) => key == "escalation_excess_mult",
            Some(ResearchEffect::Modifiers { values }) => values.contains_key("escalation_excess_mult"),
            _ => false,
        })
        .map(|r| r.id.as_str())
}

/// An axis's rank project: the first project content unlocks by a rank on that axis.
pub fn rank_project(axis: &str) -> Option<&'static str> {
    content()
        .projects
        .iter()
        .find(|p| matches!(&p.unlock, hh_core::content::Condition::IdeologyRank { axis: a, .. } if a == axis))
        .map(|p| p.id.as_str())
}

/// Whether a research only sets a career flag (a view or a speed the UI opens): nothing a
/// sim player plays with, so none buys it.
pub fn only_a_flag(research: &str) -> bool {
    content().research.iter().any(|r| r.id == research && matches!(r.effect, Some(ResearchEffect::CareerFlag { .. })))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Today's content, role by role: the ids the code named before 197.
    #[test]
    fn each_role_finds_its_row_in_todays_content() {
        assert_eq!((load(), launch(), pad()), ("load_pads", "launch_pads", "launch_pad"));
        assert_eq!((dream(), rest(), earner()), ("dream", "idle", "cloud_compute"));
        assert_eq!((fund("humanist"), promote("he3")), ("fund_humanist", "promote_he3"));
        assert_eq!((buy("science"), buy("propellant"), buy("circuits")), ("buy_science", "buy_propellant", ""));
        // Energy since 271: the Fusion Plant's price includes its ignition energy.
        assert_eq!(
            input_bridges(),
            vec![
                ("energy", "buy_power"),
                ("titanium", "buy_titanium"),
                ("regolith", "buy_regolith"),
                ("ice", "buy_ice")
            ]
        );
        assert_eq!((maker("science"), maker("he3")), ("research_lab", "refinery"));
        assert_eq!(earth_tech_charter(), "proving_grounds_charter");
        assert_eq!(
            (tool_command("humanist"), tool_command("rationalist"), tool_command("nationalist")),
            (Some("dream"), Some("theorize"), None)
        );
        assert_eq!(tool_building("nationalist"), Some("recreation_dome"));
        assert_eq!(tool_buildings(), vec!["recreation_dome"]);
        assert_eq!(
            (tool_research("humanist"), tool_research("rationalist"), tool_research("nationalist")),
            (Some("dream_protocols"), Some("thought_experiments"), Some("recreation_dome_blueprints"))
        );
        assert_eq!(research_of(fund("nationalist")), Some("geopolitical_intelligence"));
        assert!(only_a_flag("programming") && !only_a_flag("liquid_cooling"));
        assert_eq!(
            (rank_project("humanist"), rank_project("rationalist"), rank_project("nationalist")),
            (Some("ai_consciousness"), Some("research_archive"), Some("power_exchange"))
        );
    }

    /// Bar D (197): no source file the expert runs names a building, a command or a
    /// research of content (a string literal equal to one's id), outside its tests; nor
    /// does the generalist outside its special-case table (221).
    /// `builder.rs` holds the `greedy` fixture's weights and the Blueprints list
    /// (docs/planner.md, *Names*).
    #[test]
    fn the_sim_players_name_no_content() {
        let c = content();
        let ids: Vec<&str> = c
            .buildings
            .iter()
            .map(|b| b.id.as_str())
            .chain(c.commands.iter().map(|x| x.id.as_str()))
            .chain(c.research.iter().map(|r| r.id.as_str()))
            .collect();
        let root = std::path::PathBuf::from("src");
        // Every file under `agents/` and `strategize/` (229: a new one is held to it without a list to edit),
        // and the search, but these, each with its reason.
        const EXEMPT: &[&str] = &[
            "agents/generalist/cases.rs", // the generalist's special-case table: its one place for names
            "agents/builder.rs",          // the `greedy` fixture's hand: a fixture, not a player the rule binds
            "agents/arc.rs", // the expert's draft later-act hand (042): names its buildings (open: 229's report)
        ];
        fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(dir).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    out.push(p);
                }
            }
        }
        let mut paths = Vec::new();
        walk(&root.join("agents"), &mut paths);
        walk(&root.join("strategize"), &mut paths);
        let mut files: Vec<String> =
            paths.iter().map(|p| p.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/")).collect();
        files.retain(|f| !EXEMPT.contains(&f.as_str()));
        files.sort();
        let mut found = Vec::new();
        for f in &files {
            let text = std::fs::read_to_string(root.join(f)).unwrap_or_else(|e| panic!("{f}: {e}"));
            for (n, line) in text.lines().enumerate() {
                let code = line.trim_start();
                if code.starts_with("#[cfg(test)]") {
                    break;
                }
                if code.starts_with("//") {
                    continue;
                }
                for part in code.split('"').skip(1).step_by(2) {
                    if ids.contains(&part)
                        || part.starts_with("fund_{")
                        || part.starts_with("buy_{")
                        || part.starts_with("promote_{")
                    {
                        found.push(format!("{f}:{}: {part:?}", n + 1));
                    }
                }
            }
        }
        assert!(
            found.is_empty(),
            "content named in a sim player's code (the generalist's belongs in cases.rs):\n{}",
            found.join("\n")
        );
    }
}
