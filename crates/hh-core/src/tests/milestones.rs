//! Ideology milestones (283): the rank-10 passives, the career-wide record behind the
//! Ideologies card's slots, the rank-5 projects' new rewards and the Microwave Receiver's gate.

use super::{f, revealed, rules, set, set_rank};
use crate::content::content;
use crate::modifiers::modifier;
use crate::modules::{economy, ideology, projects};
use crate::Fx;

#[test]
fn a_rank_10_passive_holds_only_while_the_rank_does() {
    let r = rules();
    let mut g = r.new_game(1);
    let cases = [
        ("humanist", "dream_he3_mult", "0.5"),
        ("nationalist", "earth_production_mult", "1.2"),
        ("rationalist", "earth_tech_gain_mult", "1.2"),
    ];
    for (axis, key, v) in cases {
        set_rank(&r, &mut g, axis, 9);
        assert_eq!(modifier(&r, &g, key), Fx::ONE, "{axis} rank 9: off");
        set_rank(&r, &mut g, axis, 10);
        assert_eq!(modifier(&r, &g, key), f(v), "{axis} rank 10: on");
        set_rank(&r, &mut g, axis, 14);
        assert_eq!(modifier(&r, &g, key), f(v), "{axis} rank 14: still on, not stacked");
        set_rank(&r, &mut g, axis, 0);
    }
    // Rank 5 no longer frees Dream from Helium-3 (283: one thing per milestone); rank 10
    // halves it, before the reveal and with no Cortex talent too (the review's find).
    set_rank(&r, &mut g, "humanist", 5);
    let dream = content().command("dream").unwrap();
    let (costs, _) = crate::modules::programs::flows(&r, &g, dream);
    assert_eq!(costs.get("he3"), dream.costs.get("he3"));
    set_rank(&r, &mut g, "humanist", 10);
    assert!(g.saga.timeline.is_none() && g.career.cortex.is_empty());
    let (costs, _) = crate::modules::programs::flows(&r, &g, dream);
    assert_eq!(costs["he3"], dream.costs["he3"] * f("0.5"));
}

#[test]
fn every_earth_tech_gain_takes_the_rationalist_passive() {
    let r = rules();
    let mut g = revealed(&r, 1);
    let before = crate::modules::earth_tech::gain_mult(&r, &g, "industry");
    set_rank(&r, &mut g, "rationalist", 10);
    for t in ["industry", "space", "society", "fringe"] {
        assert_eq!(crate::modules::earth_tech::gain_mult(&r, &g, t), before * f("1.2"), "{t}");
    }
}

#[test]
fn a_milestone_reached_stays_revealed_after_the_rank_falls_and_the_timeline_ends() {
    let r = rules();
    let mut g = revealed(&r, 1);
    let slots = |g: &crate::GameState| {
        let v = r.view(g);
        let a = v.ideology.iter().find(|a| a.axis == "nationalist").unwrap();
        a.milestones.iter().map(|m| (m.rank, m.revealed, m.on, m.text.is_some())).collect::<Vec<_>>()
    };
    assert_eq!(
        slots(&g),
        [(5, false, false, false), (10, false, false, false), (15, false, false, true), (20, false, false, true)]
    );
    set_rank(&r, &mut g, "nationalist", 10);
    r.advance(&mut g, 1);
    assert_eq!(ideology::record(&g, "nationalist"), 10);
    assert_eq!(
        slots(&g),
        [(5, true, true, true), (10, true, true, true), (15, false, false, true), (20, false, false, true)]
    );
    let v = r.view(&g);
    let a = v.ideology.iter().find(|a| a.axis == "nationalist").unwrap();
    assert_eq!(a.milestones[0].text.as_deref(), Some("Opens the Power Export Treaty project"));
    assert_eq!(a.milestones[1].text.as_deref(), Some("Shipyard output ×1.2 while rank 10 or more"));
    // 15 and 20 (Matt, 2026-12-08): nothing there in Act 2, said whether reached or not.
    assert!(a.milestones[2..].iter().all(|m| m.text.as_deref() == Some("Requires Act 3") && m.cheat_text.is_none()));
    // 349's track: short labels; the circles at 5 and 10 lit, 15 and 20 never.
    let labels: Vec<_> = a.milestones.iter().map(|m| (m.label.as_str(), m.lit)).collect();
    assert_eq!(
        labels,
        [("Power Export Treaty", true), ("Shipyard output ×1.2", true), ("Act 3", false), ("Act 3", false)]
    );
    // Back to rank 3 in the same timeline: the project's circle stays lit (its best reached
    // 5), the passive's goes out (it holds only at 10 or more).
    set_rank(&r, &mut g, "nationalist", 3);
    let lit = |g: &crate::GameState| {
        let v = r.view(g);
        v.ideology
            .iter()
            .find(|a| a.axis == "nationalist")
            .unwrap()
            .milestones
            .iter()
            .map(|m| m.lit)
            .collect::<Vec<_>>()
    };
    assert_eq!(lit(&g), [true, false, false, false]);
    super::reach_arrival(&r, &mut g);
    assert!(g.career.max_ideology_ranks.values().all(|&n| n == 0), "the career's bests clear");
    let best = r.view(&g).career.max_ideology_ranks;
    assert!(best.values().any(|&n| n >= 5), "the card's career best stays (458): {best:?}");
    assert_eq!(slots(&g)[..2], [(5, true, false, true), (10, true, false, true)], "the record stays");
}

#[test]
fn an_opened_project_slot_under_its_funding_rank_is_locked_and_says_both_ranks() {
    // 437 (Matt's picture: Humanist best rank 5 this timeline, rank 0 now).
    let r = rules();
    let mut g = revealed(&r, 1);
    let slot = |g: &crate::GameState| {
        let v = r.view(g);
        let m = v.ideology.iter().find(|a| a.axis == "humanist").unwrap().milestones[0].clone();
        let card =
            v.projects.iter().find(|p| Some(p.id) == m.project).unwrap().fund_text.as_deref().map(str::to_string);
        (m.lit, m.opened, m.locked, m.gate.unwrap(), card)
    };
    let then = "Funding it then needs Humanist rank 2.".to_string();
    assert_eq!(slot(&g), (false, false, false, then.clone(), None), "not yet opened");
    set_rank(&r, &mut g, "humanist", 5);
    r.advance(&mut g, 1);
    let open = "Opened at rank 5 this timeline. Funding it needs Humanist rank 2.".to_string();
    assert_eq!(slot(&g), (true, true, false, open.clone(), Some(open.clone())));
    set_rank(&r, &mut g, "humanist", 0);
    let under = "Opened at rank 5 this timeline. Funding it needs Humanist rank 2; yours is 0.".to_string();
    assert_eq!(slot(&g), (true, true, true, under.clone(), Some(under)), "filled, locked, both ranks and yours");
    // The program editor's fund row: "Locked: requires …".
    let fund = super::support::act(crate::state::Verb::Fund, Some("ai_consciousness"), None, None);
    let line = |g: &crate::GameState| crate::modules::programs::thing_locked(&r, g, &fund);
    assert_eq!(line(&g).as_deref(), Some("requires Humanist rank 2; yours is 0 (opened at rank 5 this timeline)"));
    set_rank(&r, &mut g, "humanist", 1);
    assert!(slot(&g).2, "rank 1: still under");
    set_rank(&r, &mut g, "humanist", 2);
    assert_eq!(slot(&g), (true, true, false, open.clone(), Some(open)), "rank 2: the mark goes");
    assert_eq!(line(&g), None);
    // Completed: nothing left to fund, so no lock and no funding rank, at any rank.
    let mut done = g.clone();
    projects::mark_completed(&mut done, "ai_consciousness");
    set_rank(&r, &mut done, "humanist", 0);
    let s = slot(&done);
    assert_eq!((s.0, s.1, s.2, s.3.as_str()), (true, true, false, "Opened at rank 5 this timeline."));
    // A timeline's end clears the best: unfilled, and the words of one not yet opened.
    set_rank(&r, &mut g, "humanist", 0);
    super::reach_arrival(&r, &mut g);
    set_rank(&r, &mut g, "humanist", 0);
    assert_eq!(slot(&g), (false, false, false, then, None));
    assert_eq!(line(&g).as_deref(), Some("requires Humanist rank 5 this timeline, then rank 2 to fund it"));
}

#[test]
fn the_microwave_receiver_opens_with_earth_grid_expansion_not_a_rank() {
    let r = rules();
    let mut g = r.new_game(1);
    let receiver = content().building("microwave_receiver").unwrap();
    set_rank(&r, &mut g, "nationalist", 12);
    projects::mark_completed(&mut g, "power_exchange");
    assert!(!economy::requirement_met(&g, &receiver.requires));
    projects::mark_completed(&mut g, "earth_grid_expansion");
    assert!(economy::requirement_met(&g, &receiver.requires));
}

#[test]
fn the_ai_consciousness_act_makes_introspect_richer_calmer_and_dearer() {
    let r = rules();
    let mut g = r.new_game(1);
    let intro = content().command("introspect").unwrap();
    let (c0, p0) = crate::modules::programs::flows(&r, &g, intro);
    assert_eq!(c0.get("circuits"), None);
    assert_eq!(crate::modules::programs::flat_boredom(&r, &g, intro), Fx::ZERO);
    projects::mark_completed(&mut g, "ai_consciousness");
    let (c1, p1) = crate::modules::programs::flows(&r, &g, intro);
    assert_eq!(c1["circuits"], f("0.2"));
    assert_eq!(c1["energy"], c0["energy"]);
    assert_eq!(p1["insight"], p0["insight"] * f("1.25"));
    assert_eq!(crate::modules::programs::flat_boredom(&r, &g, intro), f("-0.1"));
    assert_eq!(crate::modules::boredom::multiplier(&r, &g), {
        let mut h = g.clone();
        h.career.projects.completions.clear();
        crate::modules::boredom::multiplier(&r, &h)
    });
}

#[test]
fn the_power_exchange_sells_energy_past_its_cap_at_the_clamp() {
    let r = rules();
    let mut g = r.new_game(1);
    let cap = economy::cap(&r, &g, "energy").unwrap();
    let credits = g.amount("credits");
    set(&mut g, "energy", &(cap + f("40")).to_string());
    let mut plain = g.clone();
    economy::clamp(&r, &mut plain);
    assert_eq!(plain.amount("credits"), credits, "nothing sold without the project");
    projects::mark_completed(&mut g, "power_exchange");
    economy::clamp(&r, &mut g);
    assert_eq!(g.amount("energy"), cap);
    let paid = f("40") * f("0.25") * crate::modules::income::credit_factor(&r, &g);
    assert_eq!(g.amount("credits"), credits + paid);
    // Under its name in the breakdown (`project:<id>`, view/breakdown.rs `source_label`).
    assert!(g.run.today.flows["credits"].contains_key("project:power_exchange"));
}

/// 493: Stats and the Timeline's pin name the credits an energy sells for now, as the card does.
#[test]
fn stats_and_the_pin_show_the_power_export_treatys_price_as_paid() {
    let r = rules();
    let mut g = super::with_tech(&r, &["fringe_dividends"]);
    projects::mark_completed(&mut g, "power_exchange");
    let price = "0.275 credits each";
    let v = r.view(&g);
    assert!(v.live_rewards.iter().any(|t| t.ends_with(price)), "{:?}", v.live_rewards);
    let t = g.saga.timeline.as_mut().unwrap();
    let at = crate::state::When { day: t.day, act1: false };
    let mark = crate::state::PinMark { at, kind: "project".into(), id: "power_exchange".into() };
    std::sync::Arc::make_mut(&mut t.chronicle.pins).push(mark);
    let pin = r.view(&g).saga.pins["project:power_exchange"].clone();
    let card = r.view(&g).projects.into_iter().find(|p| p.id == "power_exchange").unwrap();
    assert_eq!(format!("{:?}", pin.effects), format!("{:?}", *card.effects));
}

/// 486 (Matt, Dec 24): with the Archive a run starts without the timeline's research, and each
/// item bought in an earlier run of the timeline shows and charges half, the Blueprint
/// Archive's cut multiplied in on Blueprints; one never bought, or bought only in an ended
/// timeline, is full price.
#[test]
fn the_research_archive_halves_research_bought_earlier_this_timeline() {
    use crate::modules::research;
    let r = rules();
    let mut g = super::logic_open(&r);
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    g.career.completed_quests.insert("qpower_boot_sequence".into());
    projects::mark_completed(&mut g, "research_archive");
    projects::mark_completed(&mut g, "blueprint_archive");
    let item = |id: &str| content().research_item(id).unwrap();
    let blueprint = "proving_grounds_charter";
    for id in ["regolith_processing", blueprint] {
        g.career.researched.insert(id.into());
    }
    g.saga.researched_before.insert("liquid_cooling".into());
    super::support::retire(&r, &mut g);
    assert!(!g.run.research.contains("regolith_processing") && !g.run.research.contains(blueprint), "bought again");
    let v = r.view(&g);
    let card = |id: &str| v.research.iter().find(|x| x.id == id).unwrap();
    let cases: [(&str, &str, &[&str]); 4] = [
        ("regolith_processing", "0.5", &["Universal Research Archive"]),
        (blueprint, "0.4", &["Blueprint Archive", "Universal Research Archive"]),
        ("panel_efficiency", "1", &[]),
        ("liquid_cooling", "1", &[]),
    ];
    for (id, mult, by) in cases {
        let (row, full) = (card(id), research::full_price(&r, &g, item(id)));
        assert_eq!((row.full_cost, row.cost), (full, full * f(mult)), "{id}");
        assert_eq!(research::price(&r, &g, item(id)), row.cost, "{id}: the card's price is what's charged");
        assert_eq!(row.discounts.iter().map(|d| d.project).collect::<Vec<_>>(), by, "{id}");
    }
    // What a purchase takes.
    g.run.enabled_panels.insert(research::RESEARCH_PANEL.into());
    g.run.events.insert("research_lab_built".into(), 0);
    set(&mut g, "science", "1000");
    research::buy(&r, &mut g, "regolith_processing").unwrap();
    assert_eq!(g.amount("science"), f("1000") - item("regolith_processing").cost * f("0.5"));
}

/// 486 (Matt, Dec 24): the Archive's science a day is its own line in the breakdown, from the
/// day after its completion and in later runs, and a science modifier raises it by the factor it
/// raises a Research Lab's by.
#[test]
fn the_research_archives_daily_science_takes_a_labs_multipliers() {
    let r = rules();
    let mut g = r.new_game(1);
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    let made = |g: &crate::GameState, src: &str| {
        g.run.today.flows.get("science").and_then(|m| m.get(src)).map_or(Fx::ZERO, |x| x.produced)
    };
    let a_day = |g: &mut crate::GameState| {
        for res in ["energy", "circuits"] {
            set(g, res, "50");
        }
        g.run.buildings.insert("research_lab".into(), crate::state::Holding::starting(2));
        r.advance(g, 1);
        (made(g, "project:research_archive"), made(g, "building:research_lab"))
    };
    assert_eq!(a_day(&mut g), (Fx::ZERO, f("2")), "nothing before it is built");
    projects::mark_completed(&mut g, "research_archive");
    assert_eq!(a_day(&mut g), (f("2"), f("2")));
    let v = r.view(&g);
    let science = v.breakdown.iter().find(|b| b.resource == "science").unwrap();
    assert!(science.rows.iter().any(|x| x.label == "Universal Research Archive" && x.produced == f("2")));
    // The Telescope's ×1.1.
    projects::mark_completed(&mut g, "deep_space_telescope");
    assert_eq!(modifier(&r, &g, "science_output_mult"), f("1.1"));
    assert_eq!(a_day(&mut g), (f("2.2"), f("2.2")));
    super::support::retire(&r, &mut g);
    assert_eq!(made(&g, "project:research_archive"), Fx::ZERO, "none in the gap");
    assert_eq!(a_day(&mut g), (f("2.2"), f("2.2")), "and in the next run");
}
