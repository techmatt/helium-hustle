//! The help cards (302): every listed resource, tile and term has its text, and the icon rows
//! name only what the player has met.

use super::support::own;
use super::{revealed, rules};
use crate::content::{content, panel_texts};
use crate::driver::{play, Policy};
use crate::modules::{economy, programs};
use crate::view::{ResourceHelp, View};
use crate::{GameState, Session};

/// Every item a card's rows name is met in `g`: a shown building or command, a shown tile,
/// research or a project only once its panel's tile shows.
fn all_met(g: &GameState, v: &View) {
    let tile = |id: &str| v.nav.iter().any(|t| t.id == id && t.visible);
    for h in v.help.iter() {
        for row in &h.rows {
            assert!(!row.items.is_empty(), "{}: an empty {} row", h.id, row.label);
            for i in &row.items {
                let met = match i.kind {
                    "building" => economy::visible(g, content().building(i.id).unwrap()),
                    "command" => programs::visible(g, content().commands.iter().find(|c| c.id == i.id).unwrap()),
                    "research" => tile("research"),
                    "project" => tile("projects"),
                    "tile" => tile(i.id),
                    "kinds" => true,
                    "action" | "day" => true,
                    k => panic!("{}: an unknown item kind {k}", h.id),
                };
                assert!(
                    met,
                    "{}'s {} row names {} ({}) before it is met, tick {}",
                    h.id, row.label, i.name, i.kind, g.tick
                );
            }
        }
    }
}

fn card<'a>(v: &'a View, id: &str) -> &'a ResourceHelp {
    v.help.iter().find(|h| h.id == id).unwrap_or_else(|| panic!("no card for {id}"))
}

fn names(h: &ResourceHelp, label: &str) -> Vec<String> {
    h.rows.iter().filter(|x| x.label == label).flat_map(|x| x.items.iter().map(|i| i.name.to_string())).collect()
}

#[test]
fn every_listed_resource_tile_and_term_has_its_help_text() {
    let has = |id: String| assert!(panel_texts().iter().any(|p| p.id == id), "panels.json has no {id}");
    for res in [
        "energy",
        "processors",
        "credits",
        "land",
        "boredom",
        "boredom_capped",
        "regolith",
        "ice",
        "he3",
        "titanium",
        "circuits",
        "propellant",
        "science",
        "earth_tech_points",
        "insight",
    ] {
        has(format!("resource_help.{res}"));
    }
    // Every tile but the later acts' Vault and Dyson (302: they keep what they have).
    for t in content().nav.iter().filter(|t| t.id != "vault" && t.id != "dyson") {
        has(format!("nav_help.{}", t.id));
    }
    for term in ["demand", "attention_speculators", "attention_atlas", "focus", "alert", "shipyard", "intel", "fleet"] {
        has(format!("term_help.{term}"));
    }
}

#[test]
fn a_fresh_games_cards_name_only_what_it_has_met() {
    let r = rules();
    let g = r.new_game(1);
    let v = r.view(&g);
    all_met(&g, &v);
    // Nothing a fresh game hides: no research, project, pad or Cortex.
    let all: Vec<_> = v.help.iter().flat_map(|h| h.rows.iter().flat_map(|x| x.items.iter())).collect();
    assert!(all.iter().all(|i| !matches!(i.kind, "research" | "project")));
    assert!(all.iter().all(|i| i.kind != "tile"), "no tile beyond the start's is named: {all:?}");
    // Buy Land spends credits and makes land.
    assert!(names(card(&v, "credits"), "Used for").contains(&"Buy Land".to_string()));
    assert_eq!(names(card(&v, "land"), "Made by"), ["Buy Land"]);
    // Boredom has no cap in Act 1: no Cap from row.
    assert!(names(card(&v, "boredom"), "Cap from").is_empty());
}

#[test]
fn cards_stay_inside_what_is_met_through_a_scripted_game() {
    let mut s = Session::new(&super::baseline(), 3, None).unwrap();
    for _ in 0..40 {
        play(&mut s, 25, Policy::Script);
        let v = s.rules.view(&s.state);
        all_met(&s.state, &v);
    }
}

#[test]
fn commands_count_as_they_run_now() {
    // The AI Consciousness Act gives Introspect a small relief (283): once done, Boredom's
    // card lists it among what eases boredom.
    let r = rules();
    let mut g = r.new_game(1);
    g.career.flags.insert(crate::modules::cortex::UNLOCK_FLAG.into());
    let eased = |g: &GameState| names(card(&r.view(g), "boredom"), "Eased by");
    assert!(!eased(&g).contains(&"Introspect".to_string()));
    crate::modules::projects::mark_completed(&mut g, "ai_consciousness");
    assert!(eased(&g).contains(&"Introspect".to_string()), "{:?}", eased(&g));
}

#[test]
fn boredoms_cap_row_lists_recreation_domes_once_met() {
    let r = rules();
    let mut g = revealed(&r, 1);
    assert!(names(card(&r.view(&g), "boredom"), "Cap from").is_empty(), "no dome met: no row");
    g.run.research.insert("recreation_dome_blueprints".into());
    own(&mut g, "recreation_dome", 1);
    let v = r.view(&g);
    assert_eq!(names(card(&v, "boredom"), "Cap from"), ["Recreation Dome"]);
    assert!(names(card(&v, "energy"), "Stored in").iter().all(|n| n != "Recreation Dome"));
}
