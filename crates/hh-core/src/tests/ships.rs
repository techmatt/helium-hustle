//! Item 299: player-built ships (the Ships group), Act 2's new quests (Feed the Shipyards, Know
//! Thyself, A Ship of Your Own) and excess production funding projects.

use super::support::{hold, nearly_paid};
use super::{complete_chain_before, f, revealed, rules};
use crate::content::content;
use crate::modules::{economy, events, projects, scouts};
use crate::{Action, Fx, GameState, Rules};

/// Timeline 2 with Busy Skies started (its quests before it completed) and the three light classes'
/// Earth Tech rows held: the Ships group is open.
pub(super) fn armada(r: &Rules) -> GameState {
    let mut g = super::later(r, 3);
    open_lights(&mut g);
    super::ended(&mut g, |_| ());
    complete_chain_before(&mut g, "qearths_armada");
    events::check(r, &mut g);
    assert_eq!(events::active_quest(&g).map(|e| e.id.as_str()), Some("qearths_armada"));
    g
}

/// The three light classes' Earth Tech rows held from today.
fn open_lights(g: &mut GameState) {
    let t = g.saga.timeline.as_mut().unwrap();
    for row in ["tender_yards", "hornet_yards", "cutter_yards"] {
        t.earth_tech.reached.insert(row.to_string(), t.day);
    }
}

/// [`armada`] with the Carrier's row reached: two types cost propellant.
fn with_carrier(r: &Rules) -> GameState {
    let mut g = armada(r);
    super::support::cheat(r, &mut g, crate::action::Cheat::EarthTechRow { upgrade: "carrier_yards".into() });
    assert!(crate::modules::earth_tech::open_ships(&g).iter().any(|s| s == "carrier"));
    g
}

fn cutters(g: &GameState) -> usize {
    g.saga.timeline.as_ref().unwrap().swarm.ships.iter().filter(|w| w.yours && w.kind == "cutter").count()
}

/// 611, 625: what a player is offered before Earth Tech opens a class names no ship project: the Projects
/// panel, the instruction list, or a completion of its first letters. (A ship's name typed in full says
/// what it requires.)
#[test]
fn a_ship_is_offered_only_once_its_class_is_open() {
    use crate::program_text::{complete, instructions};
    let r = rules();
    let mut open = armada(&r);
    let mut shut = super::act_2_lines_open(&r);
    complete_chain_before(&mut shut, "qfirst_encounter");
    r.advance(&mut shut, 1);
    super::support::own(&mut open, "data_center", 1);
    open.career.flags.extend(shut.career.flags.iter().cloned());
    open.run.research.extend(shut.run.research.iter().cloned());
    let offered = |g: &GameState, id: &str, name: &str| {
        let list = serde_json::to_string(&instructions(&r, g, "", 0)).unwrap().to_lowercase();
        let line = format!("fund {}", &name.to_lowercase()[..3]);
        let shown = r.view(g).projects.iter().any(|p| p.id == id && p.unlocked);
        let done =
            complete(&r, g, &line, 0).is_some_and(|c| format!("{line}{}", c.show).contains(&name.to_lowercase()));
        [shown, list.contains(&name.to_lowercase()), done]
    };
    let ships: Vec<_> = content().projects.iter().filter(|p| p.is_ship()).collect();
    assert!(!ships.is_empty());
    for p in ships {
        assert_eq!(offered(&shut, &p.id, &p.name), [false; 3], "{}: panel, list, completion", p.id);
    }
    assert_eq!(offered(&open, "ship_cutter", "Cutter"), [true; 3], "the check finds an open one");
}

/// 625 (Matt): the player builds exactly the classes Earth Tech has opened, in every timeline, 1
/// included. The group's card and 2.d come with the first one, and a fall closes
/// the group until a class opens again.
#[test]
fn a_ship_can_be_built_once_earth_tech_opens_its_class_in_any_timeline() {
    let r = rules();
    let mut g = revealed(&r, 3);
    let cutter = content().project("ship_cutter").unwrap();
    assert!(cutter.is_ship());
    let open = |g: &GameState| -> Vec<&str> {
        content()
            .projects
            .iter()
            .filter(|p| p.is_ship() && projects::unlocked(&r, g, p))
            .map(|p| p.id.as_str())
            .collect()
    };
    let card = |g: &GameState| r.view(g).event_texts.iter().any(|e| e.id == "ships_card");
    let quest = |g: &GameState| r.view(g).side_quests.iter().any(|q| q.id == "qship_of_your_own");
    // Nothing else opens it: every quest before First Encounter done, no class open.
    complete_chain_before(&mut g, "qfirst_encounter");
    r.advance(&mut g, 1);
    assert!(!projects::ships_open(&r, &g) && open(&g).is_empty() && !card(&g) && !quest(&g));
    super::support::cheat(&r, &mut g, crate::action::Cheat::EarthTechRow { upgrade: "cutter_yards".into() });
    r.advance(&mut g, 1);
    assert_eq!(g.saga.timeline.as_ref().unwrap().number, 1);
    assert_eq!(open(&g), ["ship_cutter"], "that class alone");
    assert!(card(&g) && quest(&g), "with its card and side quest, at once");
    // 635: its picture shows the class opened first, whatever opens later.
    let pictured = |g: &GameState| {
        let e = r.view(g).event_texts.into_iter().find(|e| e.id == "ships_card").unwrap();
        let s = e.shows.expect("a picture");
        (s.panel, s.ship.expect("a ship").id)
    };
    assert_eq!(pictured(&g), ("projects", "ship_cutter"));
    nearly_paid(&r, &mut g, "ship_cutter");
    r.advance(&mut g, 1);
    assert_eq!(cutters(&g), 1, "it joins the fleet in timeline 1");
    assert!(g.career.completed_quests.contains("qship_of_your_own"));
    // Each heavy by its own row, AEGIS by AEGIS Program, and no other condition.
    for (row, id) in [("tender_yards", "ship_tender"), ("ranger_yards", "ship_ranger"), ("aegis_program", "aegis")] {
        let p = content().project(id).unwrap();
        assert!(!projects::unlocked(&r, &g, p), "{id}");
        super::support::cheat(&r, &mut g, crate::action::Cheat::EarthTechRow { upgrade: row.into() });
        assert!(projects::unlocked(&r, &g, p), "{id}");
    }
    assert_eq!(pictured(&g).1, "ship_cutter", "though the Tender comes first on the page");
    // A fall closes the group; the first class of timeline 2 opens it again, with no second card.
    g.saga.timeline.as_mut().unwrap().swarm.ships.truncate(1);
    super::reach_arrival(&r, &mut g);
    assert_eq!(g.saga.ended, 1);
    assert!(!projects::ships_open(&r, &g) && open(&g).is_empty(), "gone on timeline 2's first day");
    super::support::cheat(&r, &mut g, crate::action::Cheat::EarthTechRow { upgrade: "hornet_yards".into() });
    r.advance(&mut g, 1);
    assert_eq!(open(&g), ["ship_hornet"]);
    assert!(!card(&g), "told once a career");
}

/// (667) A finished ship's popup: which of its class it is, and the fleet with it, as the Space
/// screen counted it on that day, whatever the fleet does later.
#[test]
fn a_finished_ship_tells_the_fleet_it_joined() {
    let r = rules();
    let mut g = armada(&r);
    let strength = |g: &GameState| crate::modules::scouts::fleet_strength(&r, g);
    let fleet = |g: &GameState| g.saga.timeline.as_ref().unwrap().swarm.ships.len() as u32;
    let mut seen = Vec::new();
    for n in 1..=2 {
        nearly_paid(&r, &mut g, "ship_cutter");
        r.advance(&mut g, 1);
        let done = r.view(&g).project_done.iter().filter(|p| p.id == "ship_cutter").cloned().collect::<Vec<_>>();
        assert_eq!(done.len(), n);
        let (last, ship) = (&done[n - 1], done[n - 1].ship.as_ref().unwrap());
        assert_eq!((last.completion, ship.id, ship.flagship), (n as u32, "cutter", false));
        assert!(ship.after > ship.before && !ship.story.is_empty());
        seen.push((ship.ships, ship.before, ship.after));
        assert_eq!((ship.ships, ship.after), (fleet(&g), strength(&g)), "as the Space screen has it");
    }
    assert_eq!(seen[1].0, seen[0].0 + 1);
    g.saga.timeline.as_mut().unwrap().swarm.ships.clear();
    let done = r.view(&g).project_done.iter().filter_map(|p| p.ship.clone()).collect::<Vec<_>>();
    assert_eq!(done.iter().map(|s| (s.ships, s.before, s.after)).collect::<Vec<_>>(), seen, "kept as it was");
    let aegis = content().project("aegis").unwrap();
    assert!(aegis.repeat.is_none() && aegis.story.is_some());
}

/// Each completion adds one ship to the fleet, and the next costs the same.
#[test]
fn each_completion_adds_a_ship_at_a_flat_price() {
    let r = rules();
    let cutter = content().project("ship_cutter").unwrap();
    let mut g = armada(&r);
    let price = projects::costs(&r, &g, cutter);
    let before = cutters(&g);
    for n in 1..=2 {
        nearly_paid(&r, &mut g, "ship_cutter");
        r.advance(&mut g, 1);
        assert_eq!(projects::completions(&g, cutter), n);
        assert!(g.run.project_rates.contains_key("ship_cutter"), "rates stay on after a completion");
        assert_eq!(projects::costs(&r, &g, cutter), price, "the price never grows");
    }
    // Two built, two joined: A Ship of Your Own adds none (608: it gives science).
    assert_eq!(cutters(&g) - before, 2);
    assert!(g.career.completed_quests.contains("qship_of_your_own"));
    // The view: in the Ships group, two built.
    let v = r.view(&g);
    let pv = v.projects.iter().find(|p| p.id == "ship_cutter").unwrap();
    assert_eq!((pv.group, pv.completions), (Some("ships"), 2));
    // A fall takes ships and counts.
    super::reach_arrival(&r, &mut g);
    assert_eq!(g.saga.ended, 2);
    assert_eq!(projects::completions(&g, cutter), 0);
    assert_eq!(cutters(&g), 0);
}

/// 608 (Matt): the career's first ship built gives 2,000 Science, once, flat, and no ship.
#[test]
fn a_ship_of_your_own_gives_science_once() {
    let r = rules();
    let mut g = armada(&r);
    super::set_rank(&r, &mut g, "rationalist", 5);
    let ships = |g: &GameState| g.saga.timeline.as_ref().unwrap().swarm.ships.iter().filter(|w| w.yours).count();
    // The same days played with the quest long finished: the science alone differs.
    let mut before = g.clone();
    before.career.completed_quests.insert("qship_of_your_own".into());
    for n in 1..=2 {
        for g in [&mut g, &mut before] {
            nearly_paid(&r, g, "ship_cutter");
            r.advance(g, 1);
        }
        assert_eq!((ships(&g), ships(&before)), (n, n), "its own ship alone");
        assert_eq!(g.amount("science") - before.amount("science"), f("2000"), "once");
        assert_eq!(g.run.stats, before.run.stats, "nothing made");
    }
}

#[test]
fn excess_production_at_a_cap_funds_an_open_project_and_the_stock_stays_at_its_cap() {
    let r = rules();
    let mut g = with_carrier(&r);
    // Lunar Cartography costs propellant too (462): done, so the ships share it alone.
    projects::mark_completed(&mut g, "lunar_cartography");
    let cutter = content().project("ship_cutter").unwrap();
    let cap = economy::cap(&r, &g, "propellant").unwrap();
    // Propellant at its cap with 5 more made today, and no rate set anywhere.
    let day = |g: &mut GameState, made: &str| {
        g.run.resources.insert("propellant".into(), cap + f(made));
        g.run.today.produced.insert("propellant".into(), f(made));
        economy::clamp(&r, g);
    };
    let paid =
        |g: &GameState| projects::progress(g, cutter).and_then(|m| m.get("propellant")).copied().unwrap_or(Fx::ZERO);
    let carrier = content().project("ship_carrier").unwrap();
    let carrier_paid =
        |g: &GameState| projects::progress(g, carrier).and_then(|m| m.get("propellant")).copied().unwrap_or(Fx::ZERO);
    day(&mut g, "5");
    assert_eq!(g.amount("propellant"), cap, "the stock stays at its cap");
    // Neither is funded and each may take as much, so they share it evenly (504).
    assert_eq!(g.run.project_excess.keys().collect::<Vec<_>>(), ["ship_carrier", "ship_cutter"]);
    assert_eq!((paid(&g), carrier_paid(&g)), (f("2.5"), f("2.5")), "the bars fill with what the cap would cut");
    assert_eq!(projects::excess_rate(&g, cutter, "propellant"), f("2.5"));
    let v = r.view(&g);
    let pv = v.projects.iter().find(|p| p.id == "ship_cutter").unwrap();
    assert_eq!(pv.excess_rates.get("propellant").copied(), Some(f("2.5")), "the card shows it");
    // The daily limit covers the set rate and the excess together: a rate 2 under it leaves
    // room for 2, which the funded Cutter gets before the Carrier gets any (506).
    let most = projects::max_rate(&r, &g, cutter, "propellant");
    let fund = |g: &mut GameState, project: &str, resource: &str, rate: Fx| {
        r.apply(g, &Action::SetProjectRate { project: project.into(), resource: resource.into(), rate }).unwrap();
    };
    fund(&mut g, "ship_cutter", "propellant", most - f("2"));
    let got = |g: &GameState| [cutter, carrier].map(|p| projects::excess_rate(g, p, "propellant"));
    day(&mut g, "1.5");
    assert_eq!(got(&g), [f("1.5"), Fx::ZERO], "all of it to the funded one while it can take it");
    day(&mut g, "2");
    assert_eq!(got(&g), [f("2"), Fx::ZERO]);
    day(&mut g, "5");
    assert_eq!(got(&g), [f("2"), f("3")], "only the rest reaches the other");
    assert_eq!(g.amount("propellant"), cap);
    // Enough for both: each its whole room, and the clamp cuts the rest.
    day(&mut g, "100");
    assert_eq!(projects::excess_rate(&g, cutter, "propellant"), f("2"));
    assert_eq!(projects::excess_rate(&g, carrier, "propellant"), most);
    // Both funded: the same percentage of the most each may take today, half here.
    fund(&mut g, "ship_carrier", "propellant", most - f("6"));
    day(&mut g, "4");
    assert_eq!(got(&g), [f("1"), f("3")]);
    // A rate on any cost makes a project funded: the Carrier, on credits only, comes first.
    fund(&mut g, "ship_cutter", "propellant", Fx::ZERO);
    fund(&mut g, "ship_carrier", "propellant", Fx::ZERO);
    fund(&mut g, "ship_carrier", "credits", f("1"));
    day(&mut g, "6");
    assert_eq!(got(&g), [Fx::ZERO, f("6")]);
    day(&mut g, &(most + f("1")).to_string());
    assert_eq!(got(&g), [f("1"), most]);
    // Its last rate gone, it is funded no more, and they share evenly again.
    fund(&mut g, "ship_carrier", "credits", Fx::ZERO);
    day(&mut g, "6");
    assert_eq!(got(&g), [f("3"), f("3")]);
    let before = paid(&g);
    g.run.today.overflow.clear();
    // Off: the cap cuts it, as before.
    r.apply(&mut g, &Action::SetExcessFunding { on: false }).unwrap();
    assert!(!r.view(&g).excess_to_projects);
    day(&mut g, "5");
    assert_eq!(paid(&g), before);
    assert_eq!(g.run.today.overflow.get("propellant").copied(), Some(f("5")));
}

/// 506: two funded projects sharing a short excess can leave a step of it to rounding, which the
/// clamp cuts: an unfunded project gets none while a funded one could take more.
#[test]
fn rounding_in_the_funded_projects_share_passes_nothing_to_the_others() {
    let r = rules();
    let mut g = with_carrier(&r);
    let ids = ["ship_carrier", "ship_cutter"];
    for id in ids {
        let a = Action::SetProjectRate { project: id.into(), resource: "credits".into(), rate: f("1") };
        r.apply(&mut g, &a).unwrap();
        // Three steps owed each: a third step of three would leave one of them a step short.
        let p = content().project(id).unwrap();
        let paid = projects::cost(&r, &g, p, "propellant") - f("0.000003");
        g.career.projects.progress.entry(id.into()).or_default().insert("propellant".into(), paid);
    }
    let cartography = content().project("lunar_cartography").unwrap();
    g.run.enabled_projects.insert(cartography.id.clone());
    assert!(projects::unlocked(&r, &g, cartography) && cartography.costs.contains_key("propellant"));
    for (over, unfunded) in [("0.000001", "0"), ("0.000003", "0"), ("0.000007", "0.000001")] {
        let mut g = g.clone();
        projects::fund_excess(&r, &mut g, &[("propellant".to_string(), f(over))].into());
        assert_eq!(projects::excess_rate(&g, cartography, "propellant"), f(unfunded), "{over}");
    }
}

/// 363: Feed the Shipyards counts only the launches made while it is open (299 counted the
/// whole timeline's, so a steady shipper finished it the day it opened).
#[test]
fn feed_the_yards_turns_launches_into_shipyard_output_for_good() {
    let r = rules();
    let mut g = revealed(&r, 3);
    let q = content().event("qfeed_the_yards").unwrap();
    let crate::content::Condition::QuestLaunches { count } = q.condition else { panic!("{:?}", q.condition) };
    let cap = crate::modules::shipments::pad_capacity(&r, &g);
    let good = crate::modules::shipments::goods(&r)[0].clone();
    g.run.pads.push(crate::state::Pad { good: Some(good), paused: false, cargo: Fx::ZERO, cooldown: 0 });
    let launch = |g: &mut GameState, cargo: Fx| {
        g.run.pads[0].cargo = cargo;
        g.run.pads[0].cooldown = 0;
        crate::modules::shipments::launch(&r, g, 0, true);
    };
    // Twice the target before the quest opens (Artificial Cognition still active): none count.
    complete_chain_before(&mut g, "qartificial_cognition");
    let whole = count.ceil_int();
    for _ in 0..2 * whole {
        launch(&mut g, cap);
    }
    let t = |g: &GameState| g.saga.timeline.clone().unwrap();
    assert_eq!((t(&g).launches, t(&g).quest_launches), (Fx::from_int(2 * whole), Fx::ZERO));
    complete_chain_before(&mut g, "qfeed_the_yards");
    events::check(&r, &mut g);
    assert_eq!(events::active_quest(&g).map(|e| e.id.as_str()), Some("qfeed_the_yards"), "not done at once");
    // Open: a half-full pad counts half, up to half a launch short of the target.
    launch(&mut g, cap.mul_ratio(1, 2));
    for _ in 1..whole {
        launch(&mut g, cap);
    }
    assert_eq!(t(&g).quest_launches, count - f("0.5"));
    events::check(&r, &mut g);
    assert_eq!(events::active_quest(&g).map(|e| e.id.as_str()), Some("qfeed_the_yards"));
    assert_eq!(scouts::launch_factor(&r, &g), Fx::ONE, "nothing from launches before it is done");
    launch(&mut g, cap.mul_ratio(1, 2));
    events::check(&r, &mut g);
    assert!(g.career.completed_quests.contains("qfeed_the_yards"));
    assert!(scouts::launch_factor(&r, &g) > Fx::ONE, "all the timeline's launches count at once");
    // Done: later launches add to the timeline's count, not the quest's.
    launch(&mut g, cap);
    assert_eq!(t(&g).quest_launches, count);
    // For good: the next timeline's launches count from day 0.
    super::reach_arrival(&r, &mut g);
    g.saga.timeline.as_mut().unwrap().launches = f("1");
    assert!(scouts::launch_factor(&r, &g) > Fx::ONE);
}

#[test]
fn know_thyself_gives_one_more_talent_point_for_good() {
    let r = rules();
    let mut g = revealed(&r, 3);
    complete_chain_before(&mut g, "qfeed_the_yards");
    events::check(&r, &mut g);
    let started = |g: &GameState| r.view(g).side_quests.iter().any(|s| s.id == "qknow_thyself");
    assert!(started(&g), "open once Artificial Cognition is done");
    let points = crate::modules::cortex::bonus_points(&r, &g);
    let nodes: Vec<String> = content().cortex.nodes.iter().take(3).map(|n| n.id.clone()).collect();
    for n in &nodes[..2] {
        hold(&mut g, n, None);
    }
    events::check(&r, &mut g);
    assert!(!g.career.completed_quests.contains("qknow_thyself"), "two spent");
    hold(&mut g, &nodes[2], None);
    events::check(&r, &mut g);
    assert!(g.career.completed_quests.contains("qknow_thyself"), "three spent");
    assert_eq!(crate::modules::cortex::bonus_points(&r, &g), points + 1);
    super::reach_arrival(&r, &mut g);
    assert_eq!(crate::modules::cortex::bonus_points(&r, &g), points + 1, "kept through a fall");
}

#[test]
fn a_full_cost_line_draws_nothing_keeps_its_rate_and_the_next_ship_fills_at_it() {
    let r = rules();
    let mut g = with_carrier(&r);
    projects::mark_completed(&mut g, "lunar_cartography");
    let cutter = content().project("ship_cutter").unwrap();
    let paid =
        |g: &GameState, res: &str| projects::progress(g, cutter).and_then(|m| m.get(res)).copied().unwrap_or(Fx::ZERO);
    let cost = |g: &GameState, res: &str| projects::cost(&r, g, cutter, res);
    // Propellant paid in full, credits two and a half days short.
    let day = projects::max_rate(&r, &g, cutter, "credits");
    let short = day.mul_ratio(5, 2);
    let (pr, cr) = (cost(&g, "propellant"), cost(&g, "credits"));
    let book = g.career.projects.progress.entry(cutter.id.clone()).or_default();
    book.insert("propellant".into(), pr);
    book.insert("credits".into(), cr - short);
    // A rate on the full line is stored all the same (Max, or a program's `fund`).
    for res in ["credits", "propellant"] {
        let rate = projects::max_rate(&r, &g, cutter, res);
        r.apply(&mut g, &Action::SetProjectRate { project: cutter.id.clone(), resource: res.into(), rate }).unwrap();
    }
    let set = g.run.project_rates[&cutter.id].clone();
    let pv = |g: &GameState| r.view(g).projects.into_iter().find(|p| p.id == "ship_cutter").unwrap();
    assert_eq!(*pv(&g).funded, vec!["propellant"], "only the full line shows Funded");
    assert_eq!(*pv(&g).days_to_done, Some(3), "two and a half days' credits; the full line counts no rate");
    g.run.resources.insert("credits".into(), f("100000"));
    // Excess propellant skips the full line: it goes on to the Carrier.
    let cap = economy::cap(&r, &g, "propellant").unwrap();
    g.run.resources.insert("propellant".into(), cap + f("5"));
    g.run.today.produced.insert("propellant".into(), f("5"));
    economy::clamp(&r, &mut g);
    assert_eq!(projects::excess_rate(&g, cutter, "propellant"), Fx::ZERO, "nothing to a full line");
    assert_eq!(paid(&g, "propellant"), pr);
    let carrier = content().project("ship_carrier").unwrap();
    assert_eq!(projects::excess_rate(&g, carrier, "propellant"), f("5"));
    r.advance(&mut g, 1);
    assert_eq!(paid(&g, "propellant"), pr, "a full line draws nothing");
    assert_eq!(paid(&g, "credits"), cr - short + day);
    assert_eq!(g.run.project_rates[&cutter.id], set, "its rate is kept");
    r.advance(&mut g, 2);
    assert_eq!(projects::completions(&g, cutter), 1);
    assert!(pv(&g).funded.is_empty(), "the next ship's lines start empty");
    // The next ship fills at the kept rates, nobody re-funding it.
    r.advance(&mut g, 1);
    assert_eq!(paid(&g, "propellant"), cap.min(set["propellant"]), "its rate, or all the stock holds");
    assert_eq!(paid(&g, "credits"), set["credits"]);
}
