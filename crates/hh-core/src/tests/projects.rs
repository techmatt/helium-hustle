//! Projects, research and ideology.

use super::support::retire;
use super::{f, rules, set, set_rank};
use crate::modules::ideology;
use crate::{Action, Fx, GameState};

#[test]
fn ideology_ranks_are_geometric() {
    let r = rules();
    // Base 38.5, 30% under 131's 55 (Matt, 245), halves up: 38.5 shows as 39.
    assert_eq!(ideology::score_for_rank(&r, 1), f("39"));
    // Two significant figures (Matt, 131): 39 / 96 / 180 / 310 / 510.
    let t: Vec<Fx> = (1..=5).map(|n| ideology::score_for_rank(&r, n)).collect();
    assert_eq!(t, ["39", "96", "180", "310", "510"].map(f));
    assert_eq!(f("-137.5").round_sig(2), f("-140"));
    assert_eq!(f("0.0123").round_sig(2), f("0.012"));
    assert_eq!(Fx::MAX.round_whole(), Fx::MAX, "clamped at the range's edge");
    assert_eq!(ideology::rank_for_score(&r, f("510")), 5);
    assert_eq!(ideology::rank_for_score(&r, f("509.999999")), 4);
    assert_eq!(ideology::rank_for_score(&r, f("-150")), -2);
    let mut g = r.new_game(1);
    ideology::fund(&r, &mut g, "humanist");
    assert_eq!(ideology::score(&g, "humanist"), Fx::ONE);
    assert_eq!(ideology::score(&g, "nationalist"), f("-0.5"));
}

#[test]
fn research_needs_visibility_and_science() {
    let r = rules();
    let mut g = r.new_game(1);
    let res = |id: &str| Action::Research { research: id.into() };
    // No research before 1.1 First Light opens the research panel.
    assert!(r.apply(&mut g, &res("basic_blueprints")).unwrap_err().contains("not open"));
    g.run.enabled_panels.insert(crate::modules::research::RESEARCH_PANEL.into());
    assert!(r.apply(&mut g, &res("basic_blueprints")).unwrap_err().contains("science"));
    // Before speculators arrive this run Market Awareness doesn't show.
    assert!(r.apply(&mut g, &res("market_awareness")).unwrap_err().contains("not available"));
    g.run.events.insert("speculators_arrive".into(), 0);
    assert!(r.apply(&mut g, &res("market_awareness")).unwrap_err().contains("science"));
    assert!(r.apply(&mut g, &res("dream_protocols")).unwrap_err().contains("not available"));
    set(&mut g, "science", "250");
    r.apply(&mut g, &res("market_awareness")).unwrap();
    assert_eq!(g.amount("science"), f("150"));
    assert!(r.view(&g).markets[0].demand.is_some(), "market awareness shows demand");
}

#[test]
fn the_dome_needs_its_blueprints_which_the_archive_discounts_once_bought() {
    use crate::modules::{economy, projects, research};
    let r = rules();
    let mut g = r.new_game(1);
    let c = crate::content::content();
    let dome = || c.building("recreation_dome").unwrap();
    let item = c.research_item("recreation_dome_blueprints").unwrap();
    let res = Action::Research { research: item.id.clone() };
    g.run.enabled_panels.insert(research::RESEARCH_PANEL.into());
    assert!(r.apply(&mut g, &res).unwrap_err().contains("not available"), "hidden before the first retirement");
    // Run 2 (a retirement is Act 2's: 288): the blueprint shows at 1,500 science; the Dome
    // waits for it.
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    retire(&r, &mut g);
    r.advance(&mut g, 1);
    assert_eq!(g.career.run_number, 2);
    g.run.enabled_panels.insert(research::RESEARCH_PANEL.into());
    assert!(!economy::unlocked(&g, dome()), "no Dome before its blueprint");
    let shown = |g: &GameState| r.view(g).research.into_iter().find(|x| x.id == item.id).unwrap();
    // It shows once the run's Research Lab is built.
    assert!(!shown(&g).visible);
    super::support::own(&mut g, "research_lab", 1);
    r.advance(&mut g, 1);
    assert!(shown(&g).visible);
    assert_eq!(shown(&g).cost, f("1500"));
    set(&mut g, "science", "1500");
    r.apply(&mut g, &res).unwrap();
    assert!(economy::unlocked(&g, dome()));
    // Run 3 with the Archive done: its opening Blueprints, and this one at 1,200.
    r.apply(&mut g, &Action::Retire).unwrap();
    r.advance(&mut g, 1);
    assert!(!economy::unlocked(&g, dome()), "a new run needs it again");
    assert_eq!(shown(&g).cost, f("1500"), "full price without the Archive");
    let p = c.project("blueprint_archive").unwrap();
    for (rs, cost) in &p.costs {
        g.career.projects.progress.entry(p.id.clone()).or_default().insert(rs.clone(), *cost - f("1"));
        set(&mut g, rs, "10");
        r.apply(&mut g, &Action::SetProjectRate { project: p.id.clone(), resource: rs.clone(), rate: f("1") }).unwrap();
    }
    r.advance(&mut g, 1);
    assert!(projects::completed(&g, "blueprint_archive"));
    assert!(g.run.research.contains("basic_blueprints") && g.run.research.contains("advanced_blueprints"));
    assert_eq!(research::price(&r, &g, item), f("1200"));
    assert_eq!(shown(&g).cost, f("1200"));
    // Only Blueprints: other research bought before keeps its price.
    let other = c.research_item("regolith_processing").unwrap();
    g.career.researched.insert(other.id.clone());
    assert_eq!(research::price(&r, &g, other), other.cost);
    // A later run still opens with both Blueprints.
    r.apply(&mut g, &Action::Retire).unwrap();
    assert!(g.run.research.contains("basic_blueprints") && g.run.research.contains("advanced_blueprints"));
}

#[test]
fn a_repeatable_projects_multiplier_stacks_by_adding() {
    use crate::modules::projects::stacked;
    assert_eq!(stacked(f("1.05"), 1), f("1.05"));
    assert_eq!(stacked(f("1.05"), 10), f("1.5"), "+5% ×10 is +50%");
    assert_eq!(stacked(f("0.9"), 3), f("0.7"));
    assert_eq!(stacked(f("0.5"), 3), Fx::ZERO, "floored at 0");
}

#[test]
fn projects_drain_at_their_rates_and_complete() {
    let r = rules();
    let mut g = r.new_game(1);
    g.run.research.insert("speculator_analysis".into());
    let id = "speculator_dossier";
    let rate = |res: &str, v: &str| Action::SetProjectRate { project: id.into(), resource: res.into(), rate: f(v) };
    // The funding cap: science at most 40 / 3 a day, credits 40.
    assert!(r.apply(&mut g, &rate("science", "14")).is_err(), "over the most a day");
    r.apply(&mut g, &rate("science", "10")).unwrap();
    r.apply(&mut g, &rate("credits", "40")).unwrap();
    assert!(r.apply(&mut g, &rate("credits", "41")).is_err(), "over the most a day");
    r.apply(&mut g, &rate("credits", "20")).unwrap();
    set(&mut g, "science", "1000");
    set(&mut g, "credits", "1000");
    assert_eq!(*r.view(&g).projects.iter().find(|p| p.id == id).unwrap().days_to_done, Some(15));
    r.advance(&mut g, 5);
    assert!(crate::modules::projects::progress(&g, crate::content::content().project(id).unwrap())
        .is_some_and(|m| m.get("credits") == Some(&f("100")) && m.get("science") == Some(&f("50"))));
    // Science runs dry: the actual rate is what the stock covered.
    set(&mut g, "science", "0");
    r.advance(&mut g, 1);
    let pv = |g: &crate::GameState| r.view(g).projects.into_iter().find(|p| p.id == id).unwrap();
    assert_eq!(pv(&g).actual_rates.get("science"), Some(&f("0")), "nothing in stock: nothing taken");
    assert_eq!(*pv(&g).days_to_done, None, "a cost owed that gets nothing");
    assert_eq!(*pv(&g).starved, Some("science"), "the card names what stalls it (297)");
    set(&mut g, "science", "1000");
    r.advance(&mut g, 9);
    assert!(!crate::modules::projects::completed(&g, id), "science: 140 of 150");
    r.advance(&mut g, 1);
    assert_eq!(g.career.projects.completions.get(id), Some(&1), "a timeline project (246)");
    assert!(g.run.project_rates.is_empty(), "done for good: its rates clear");
    assert_eq!(crate::modifiers::modifier(&r, &g, "speculator_wave_interval_mult"), f("1.33"));
    let v = r.view(&g);
    assert!(v.live_rewards.iter().any(|t| t.starts_with("Speculator Dossier: ")), "{:?}", v.live_rewards);
    // Its popup: this run's completion and what it cost (what it gave: the card's effects).
    let done = &v.project_done;
    assert_eq!(done.len(), 1);
    assert_eq!((done[0].id, done[0].completion, done[0].day), (id, 1, g.run.day - 1), "the day it played");
    assert_eq!((done[0].costs["science"], done[0].costs["credits"]), (f("150"), f("100")));
    assert_eq!(v.projects.iter().find(|p| p.id == id).unwrap().effects.len(), 1);
    // A timeline's end starts the next run 1 afresh: nothing from before it lists.
    g.note("timeline_end", "fell");
    assert!(r.view(&g).project_done.is_empty());
}

/// (493) A project completed on the day boredom retires the run is told on the next run's day 0, as
/// the Telescope is at Act 1's end, and only then; one done on an earlier day isn't told again.
#[test]
fn a_project_done_on_the_day_boredom_ends_the_run_is_told() {
    let r = rules();
    let mut g = r.new_game(1);
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    r.advance(&mut g, 1);
    g.run.research.insert("speculator_analysis".into());
    let costs = [("credits".to_string(), f("100")), ("science".to_string(), f("150"))];
    g.career.projects.progress.insert("speculator_dossier".into(), costs.into_iter().collect());
    let cap = r.view(&g).boredom.cap.expect("Act 2 has a boredom cap");
    set(&mut g, "boredom", &cap.to_string());
    r.advance(&mut g, 1);
    assert_eq!((g.career.run_number, g.run.day), (2, 0), "retired by boredom");
    let told = |g: &GameState| r.view(g).project_done.iter().map(|p| p.id.to_string()).collect::<Vec<_>>();
    assert_eq!(told(&g), ["speculator_dossier"]);
    r.advance(&mut g, 1);
    assert!(told(&g).is_empty(), "day 0 only");
    set(&mut g, "boredom", &cap.to_string());
    r.advance(&mut g, 1);
    assert_eq!((g.career.run_number, told(&g).len()), (3, 0), "done in an earlier run");
    // A program's `retire` line ends the run inside the day too; the Retire button doesn't.
    for by_program in [true, false] {
        let run = g.career.run_number;
        g.run.research.insert("speculator_analysis".into());
        g.career.projects.completions.clear();
        let costs = [("credits".to_string(), f("100")), ("science".to_string(), f("150"))];
        g.career.projects.progress.insert("speculator_dossier".into(), costs.into_iter().collect());
        g.run.retire_asked = by_program;
        r.advance(&mut g, 1);
        if !by_program {
            assert_eq!(told(&g), ["speculator_dossier"]);
            r.apply(&mut g, &crate::Action::Retire).unwrap();
        }
        assert_eq!((g.career.run_number, g.run.day), (run + 1, 0));
        assert_eq!(told(&g).len(), usize::from(by_program));
    }
}

/// (425) Every cost paid with no rate set (a new run forgets the rates; a talent's
/// contribution factor can drop a cost under what is paid): the card shows only "✓ Funded"
/// lines, with nothing to press, so the day's drain completes it; one still short waits.
#[test]
fn a_project_paid_in_full_with_no_rate_set_completes() {
    let r = rules();
    let mut g = r.new_game(1);
    g.run.research.insert("speculator_analysis".into());
    let id = "speculator_dossier";
    let paid = |g: &mut GameState, science: &str| {
        let costs = [("credits".to_string(), f("100")), ("science".to_string(), f(science))];
        g.career.projects.progress.insert(id.into(), costs.into_iter().collect());
    };
    paid(&mut g, "149");
    r.advance(&mut g, 1);
    assert!(!crate::modules::projects::completed(&g, id), "science: 149 of 150");
    paid(&mut g, "150");
    assert!(g.run.project_rates.is_empty(), "no rate set");
    r.advance(&mut g, 1);
    assert_eq!(g.career.projects.completions.get(id), Some(&1));
    assert!(crate::modules::projects::progress(&g, crate::content::content().project(id).unwrap()).is_none());
}

#[test]
fn a_repeatable_project_grows_its_costs_and_keeps_its_rates() {
    use crate::content::{Project, Repeat, Scope};
    let r = rules();
    let mut g = r.new_game(1);
    // A repeatable copy of a row, driven through the module directly.
    let base = crate::content::content().project("speculator_dossier").unwrap();
    let p = Project { repeat: Some(Repeat { cost_growth: f("2") }), scope: Scope::Forever, ..base.clone() };
    assert_eq!(crate::modules::projects::cost(&r, &g, &p, "credits"), f("100"));
    g.career.forever_projects.completions.insert(p.id.clone(), 2);
    assert_eq!(crate::modules::projects::cost(&r, &g, &p, "credits"), f("400"), "100 × 2²");
    assert_eq!(crate::modules::projects::max_rate(&r, &g, &p, "credits"), f("40"), "the cap, whatever the cost");
    // A deliberate minimum (no row has one today; the telescope's 3,000 days until 177)
    // lowers the cap further.
    let mut costs = std::collections::BTreeMap::new();
    costs.insert("credits".to_string(), f("30000"));
    costs.insert("science".to_string(), f("5000"));
    let t = Project { min_days: Some(3000), costs, repeat: None, ..base.clone() };
    assert_eq!(crate::modules::projects::max_rate(&r, &g, &t, "credits"), f("10"), "30,000 / 3,000");
    assert_eq!(crate::modules::projects::max_rate(&r, &g, &t, "science"), f("1.666667"), "5,000 / 3,000 rounded up");
}

#[test]
fn locked_projects_show_their_condition_and_rewards() {
    let r = rules();
    let g = r.new_game(1);
    let v = r.view(&g);
    let find = |id: &str| v.projects.iter().find(|p| p.id == id).unwrap();
    let sd = find("speculator_dossier");
    assert!(!sd.unlocked);
    assert_eq!(*sd.days_to_done, None, "no rate set");
    assert_eq!(
        crate::view::reward_text(crate::content::content().project("power_exchange").unwrap()),
        vec!["Energy made past its cap sells at the day's end for 0.25 credits each".to_string()]
    );
    assert_eq!(
        *find("power_exchange").unlock_text,
        "Reach rank 5 on the Nationalist axis this timeline; then fund it at rank 2 or more"
    );
    assert_eq!(*find("speculator_dossier").unlock_text, "Research Speculator Analysis");
}

#[test]
fn a_rank_5_project_is_fundable_at_rank_2_in_a_later_run_not_in_a_new_timeline() {
    // Matt, 246: rank N opens a faction's rank-N projects for the timeline; any run of it
    // funds them while the rank is at least N / 2 (rank 5: 2).
    use crate::modules::{projects, timeline};
    let r = rules();
    let mut g = r.new_game(1);
    let p = crate::content::content().project("power_exchange").unwrap();
    set_rank(&r, &mut g, "nationalist", 5);
    r.advance(&mut g, 1);
    assert!(!projects::unlocked(&r, &g, p), "rank 5 in Act 1: not opened (288)");
    // From Act 2 (the reveal flag alone here; no calendar until a tick past it).
    g.career.flags.insert(timeline::REVEAL_FLAG.into());
    g.career.max_ideology_ranks.clear();
    set_rank(&r, &mut g, "nationalist", 4);
    r.advance(&mut g, 1);
    assert!(!projects::unlocked(&r, &g, p), "rank 4: not opened");
    set_rank(&r, &mut g, "nationalist", 5);
    r.advance(&mut g, 1);
    assert!(projects::unlocked(&r, &g, p), "rank 5 opens it");
    let card = r.view(&g).projects.into_iter().find(|x| x.id == "power_exchange").unwrap();
    assert_eq!(
        card.fund_text.as_deref(),
        Some("Opened at rank 5 this timeline. Funding it needs Nationalist rank 2."),
        "the card says the rank it needs"
    );
    // A later run of the same timeline: rank 2 funds it, rank 1 doesn't.
    retire(&r, &mut g);
    assert_eq!(g.career.run_number, 2);
    set_rank(&r, &mut g, "nationalist", 2);
    assert_eq!(ideology::rank(&r, &g, "nationalist"), 2);
    assert!(projects::unlocked(&r, &g, p), "rank 2 in a later run");
    set_rank(&r, &mut g, "nationalist", 1);
    assert!(!projects::unlocked(&r, &g, p), "rank 1: below the floor");
    // A new timeline: rank 2 is not enough until rank 5 is reached in it.
    g.career.flags.insert(timeline::REVEAL_FLAG.into());
    r.advance(&mut g, 1);
    super::reach_arrival(&r, &mut g);
    assert_eq!(g.saga.ended, 1, "the timeline ended");
    set_rank(&r, &mut g, "nationalist", 2);
    r.advance(&mut g, 1);
    assert!(!projects::unlocked(&r, &g, p), "a new timeline at rank 2, before rank 5");
    set_rank(&r, &mut g, "nationalist", 5);
    r.advance(&mut g, 1);
    set_rank(&r, &mut g, "nationalist", 2);
    assert!(projects::unlocked(&r, &g, p), "opened again in the new timeline");
}

#[test]
fn overclock_cards_say_the_days_a_run_lasts() {
    let r = rules();
    let mut g = r.new_game(1);
    let text = |g: &GameState| {
        let v = r.view(g);
        v.commands.iter().find(|c| c.id == "overclock_mining").unwrap().description.to_string()
    };
    assert!(text(&g).contains("for 5 days."), "{}", text(&g));
    // Rank no longer touches it (ruling 3, 129): a negative Rationalist rank keeps 5 days.
    let mut score = Fx::ZERO;
    while crate::modules::ideology::rank(&r, &g, "rationalist") >= 0 {
        score -= Fx::ONE;
        g.run.ideology.insert("rationalist".into(), score);
    }
    assert_eq!(crate::modules::ideology::rank(&r, &g, "rationalist"), -1);
    assert!(text(&g).contains("for 5 days."), "{}", text(&g));
    assert_eq!(crate::modules::programs::overclock_days(&r.new_game(1), 5), 5);
}
