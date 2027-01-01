//! Effect lines (Matt, Dec 7; 289): every effect in content renders through the one
//! renderer (`view::effects`), and the cards Matt named read as ruled.

use super::support::own;
use super::{f, rules};
use crate::content::content;
use crate::view::effects::{EffectGroup, Form};

/// A group as words, the client's shape without its number formatting: "Target: ±value label".
fn words(g: &EffectGroup) -> String {
    let t = |x: crate::fx::Fx| {
        let s = x.to_string();
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            s
        }
    };
    let items: Vec<String> = g
        .items
        .iter()
        .map(|i| match i.form {
            Form::Name => i.label.clone(),
            Form::Pct => format!("{}% {}", t(i.value.mul_int(100)), i.label),
            Form::Add | Form::Num => format!("{} {}", t(i.value), i.label),
        })
        .collect();
    format!("{}: {}", g.target, items.join(", "))
}

fn all(gs: &[EffectGroup]) -> Vec<String> {
    gs.iter().map(words).collect()
}

/// An effect kind, modifier key, talent key or flag the renderer doesn't know fails here,
/// rather than showing nothing.
#[test]
fn every_effect_in_content_renders() {
    assert_eq!(crate::view::effects::unknown(), Vec::<String>::new());
}

/// 334: a project's card reads its effects as full sentences (Matt's example, Blueprint
/// Archive's discount); every group of every project has one, but (495, Matt) what it makes a
/// day, which is a building's production line: no heading, "+2 Science/day".
#[test]
fn every_project_effect_but_production_reads_as_a_sentence() {
    let r = rules();
    for p in &content().projects {
        for g in crate::view::effects::project(&r, p) {
            if g.target.is_empty() {
                let made = |x: &crate::content::ProjectReward| {
                    matches!(x, crate::content::ProjectReward::ProducePerDay { .. })
                };
                assert!(p.rewards.iter().any(made) && g.sentence.is_none(), "{}: {:?}", p.id, g.items);
                assert!(g.items.iter().all(|i| i.icon.is_some() && i.label.ends_with("/day")), "{}", p.id);
                continue;
            }
            let s = g.sentence.as_deref().unwrap_or_else(|| panic!("{}: no sentence for {:?}", p.id, g.target));
            assert!(s.ends_with('.') && s.chars().next().is_some_and(char::is_uppercase), "{}: {s}", p.id);
        }
    }
    let said = |id: &str| -> Vec<String> {
        let groups = crate::view::effects::project(&r, content().project(id).unwrap());
        groups.into_iter().filter_map(|g| g.sentence).collect()
    };
    assert!(
        said("blueprint_archive")
            .iter()
            .any(|s| s == "Blueprints research you bought earlier this timeline costs 20% less."),
        "{:?}",
        said("blueprint_archive")
    );
    // 513 (Matt): the Microwave Receiver's own words, and the Broadcast Tower's as a resting level.
    assert_eq!(said("microwave_receiver"), ["Replaces Buy Energy: 40 credits for 40 energy."]);
    assert_eq!(said("broadcast_tower"), ["Every market's resting demand rises from 50% to 60%."]);
    // 495: the Archive's other reward stays a sentence, its Science a production line.
    assert_eq!(said("research_archive"), ["Research you bought earlier this timeline costs 50% less."]);
    let archive = all(&crate::view::effects::project(&r, content().project("research_archive").unwrap()));
    assert_eq!(archive[1], ": 2 Science/day");
    // 341: "A AEGIS" reads with its article.
    assert_eq!(said("aegis"), ["An AEGIS joins Earth's fleet."]);
    assert_eq!(said("ship_cutter"), ["A Cutter joins Earth's fleet."]);
}

/// Matt's examples: the Meditation Garden, Precision Lithography, Grid Recalibration, the
/// Microwave Receiver (a project since 513); the shape on a project, an Earth Tech row and a Cortex talent too.
#[test]
fn the_cards_matt_named_read_as_ruled() {
    let r = rules();
    let mut g = super::revealed(&r, 3);
    let v = r.view(&g);
    let card = |v: &crate::view::View, id: &str| all(&v.building(id).unwrap().effects);
    assert_eq!(card(&v, "meditation_garden"), ["Dream upgrade (per garden): -0.25 Boredom"]);
    // 361: the Dome's daily cut, its own line beside the cap.
    assert_eq!(card(&v, "recreation_dome"), ["Boredom (per dome): -0.2 a day"]);
    assert_eq!(card(&v, "arbitrage_engine")[0], "Speculators (per engine): -0.15 From every market a day");
    let research = |id: &str| all(&crate::view::effects::research(content().research_item(id).unwrap()));
    assert_eq!(research("precision_lithography"), ["Fabricator upgrade: 50% Circuit Boards"]);
    assert_eq!(
        research("grid_recalibration"),
        ["Power plant upgrade: 15% Energy", "New power plants: 2000 Credits each"]
    );
    assert_eq!(research("liquid_cooling"), ["Opens command: Run Simulations"]);
    let project = all(&crate::view::effects::project(&r, content().project("microwave_receiver").unwrap()));
    assert_eq!(project, ["Replaces Buy Energy: 40 Credits cost, 40 Energy"]);
    let grid = content().earth_tech("earth_grid_expansion_tech").unwrap();
    let opens = all(&crate::view::effects::tech(&grid.effects, Some(&grid.id)));
    assert_eq!(opens, ["Opens command: Buy Energy", "Opens project: Microwave Receiver"]);
    let row = content().earth_tech("meditation_garden_tech").unwrap();
    let parts: Vec<_> =
        row.parts.iter().flatten().map(|p| all(&crate::view::effects::tech(&p.effects, Some(&p.id)))).collect();
    assert_eq!(parts, [vec!["Opens building: Meditation Garden"], vec!["Fund commands: 15% Gain to its own ideology"]]);
    let talent = all(&crate::view::effects::talent(content().cortex.effect("serenity-sleep#0").unwrap()));
    assert_eq!(talent, ["Dream upgrade: 20% Boredom relief"]);
    // 635: Lean Grid names both buildings its keys are on.
    let grid = all(&crate::view::effects::talent(content().cortex.effect("bridge-logistics-logic").unwrap()));
    assert_eq!(grid, ["Data Center and Cryo Data Center upgrade: -40% Price, -1 Energy upkeep a day"]);
    // A Garden's per-copy number is the current one, the player's bonuses in (the math on
    // hover): the Humanist rank scales it.
    g.run.resources.insert("boredom".into(), crate::fx::Fx::ZERO);
    super::set_rank(&r, &mut g, "humanist", 3);
    let v = r.view(&g);
    let m = crate::modules::ideology::tool_factor(&r, &g, "humanist");
    assert!(m > crate::fx::Fx::ONE, "a Humanist rank");
    let item = &v.building("meditation_garden").unwrap().effects[0].items[0];
    assert_eq!(item.value, -(f("0.25") * m));
    let math = item.math.as_ref().unwrap();
    assert_eq!((math.base, math.factors.len()), (f("-0.25"), 1));
}

/// 482: every "Opens building / command / research / project / warship" item says which row it
/// names, so the client can draw that thing's own card.
#[test]
fn every_opened_thing_is_named_by_kind_and_id() {
    use crate::view::effects;
    let c = content();
    let mut groups: Vec<EffectGroup> = Vec::new();
    for t in &c.earth_tech {
        groups.extend(effects::tech(&t.effects, Some(&t.id)));
        t.parts.iter().flatten().for_each(|p| groups.extend(effects::tech(&p.effects, Some(&p.id))));
    }
    c.research.iter().for_each(|x| groups.extend(effects::research(x)));
    c.projects.iter().for_each(|x| groups.extend(effects::project(&rules(), x)));
    let g = super::revealed(&rules(), 3);
    rules().view(&g).buildings.iter().for_each(|b| groups.extend(b.effects.iter().cloned()));
    let mut seen = 0;
    for g in &groups {
        let kind = match g.target.as_str() {
            "Opens building" | "Opens buildings" => "building",
            "Opens command" | "Opens commands" => "command",
            "Opens research" => "research",
            "Opens project" | "Opens warship" => "project",
            _ => {
                assert!(g.items.iter().all(|i| i.opens.is_none()), "{}", g.target);
                continue;
            }
        };
        for i in &g.items {
            let o = i.opens.as_ref().unwrap_or_else(|| panic!("{}: {} names no row", g.target, i.label));
            assert_eq!(o.kind, kind, "{}", i.label);
            let name = match kind {
                "building" => c.building(o.id).map(|x| &x.name),
                "command" => c.command(o.id).map(|x| &x.name),
                "research" => c.research_item(o.id).map(|x| &x.name),
                _ => c.project(o.id).map(|x| &x.name),
            };
            assert!(name.is_some_and(|n| n.contains(&i.label)), "{}: {}", i.label, o.id);
            seen += 1;
        }
    }
    assert!(seen > 40, "{seen}");
    let ids = |id: &str| -> Vec<&str> {
        let t = c.earth_tech(id).unwrap();
        let gs = effects::tech(&t.effects, Some(&t.id));
        gs.into_iter().flat_map(|g| g.items).filter_map(|i| i.opens).map(|o| o.id).collect()
    };
    assert_eq!(ids("rapid_cycling_tech"), ["rapid_cycling"]);
    assert_eq!(ids("overclocking"), ["overclock_mining", "overclock_factories", "overclock_boost"]);
    assert_eq!(ids("tender_yards"), ["ship_tender"]);
}

/// The target's own card shows its total with every upgrade in, its sources on hover: Dream's
/// relief with the Gardens counted.
#[test]
fn dreams_card_counts_the_gardens() {
    let r = rules();
    let mut g = super::revealed(&r, 3);
    own(&mut g, "meditation_garden", 2);
    let v = r.view(&g);
    let dream = v.commands.iter().find(|c| c.id == "dream").unwrap();
    let math = dream.boredom_math.as_ref().unwrap();
    assert_eq!(math.value, dream.boredom);
    assert_eq!(dream.boredom, -crate::modules::dream::relief(&r, &g));
    assert!(math.factors.iter().any(|x| x.add && x.label == "2 Meditation Gardens" && x.value == f("-0.5")));
    assert!(v.commands.iter().filter(|c| c.ideology.is_none()).all(|c| c.boredom_math.is_none()));
}
