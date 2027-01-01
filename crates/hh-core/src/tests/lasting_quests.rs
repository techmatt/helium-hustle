//! 501: what a pad holds, and the side quests whose rewards last through retirements and
//! falls (2.e Known on Earth, 2.f Early Warning, 2.g Charged Start, 2.h Big Launch), with the
//! debug grant a checkpoint uses.

use super::support::{cheat, done, hold, own, retire};
use super::{complete_chain_before, f, later, revealed, rules, set};
use crate::action::Cheat;
use crate::modules::{economy, research, shipments};
use crate::{Fx, GameState, Rules};

fn started(r: &Rules, g: &GameState, id: &str) -> bool {
    r.view(g).side_quests.iter().any(|q| q.id == id)
}

/// Checks `holds` now, after a retirement and after a fall, each on the new run's day 0.
fn through_resets(r: &Rules, g: &mut GameState, holds: impl Fn(&GameState, &str)) {
    retire(r, g);
    assert_eq!(g.run.day, 0);
    holds(g, "after a retirement");
    super::fall(r, g);
    assert_eq!(g.run.day, 0);
    holds(g, "after a fall");
    r.advance(g, 1);
    holds(g, "a day later");
}

/// 513 (Matt): a pad holds 100 from the start, 125 with the talent, and returns in 20 days;
/// finishing Big Launch changes neither.
#[test]
fn a_pad_holds_100_then_125_and_returns_in_20_days() {
    let r = rules();
    assert_eq!(shipments::pad_capacity(&r, &r.new_game(1)), f("100"), "a new game's first pad");
    let mut g = later(&r, 1);
    own(&mut g, "launch_pad", 1);
    let card = |g: &GameState| r.view(g).pads.remove(0);
    g.career.completed_quests.insert("qbig_launch".into());
    let v = card(&g);
    assert_eq!((v.capacity, v.capacity_math.base, v.capacity_math.factors.len()), (f("100"), f("100"), 0));
    hold(&mut g, "logistics-pads", None);
    let v = card(&g);
    assert_eq!((v.capacity, shipments::pad_capacity(&r, &g)), (f("125"), f("125")));
    let m = &v.capacity_math;
    assert_eq!((m.base, m.value, m.factors.len()), (f("100"), f("125"), 1));
    assert_eq!(m.factors[0].value, f("1.25"));
    full(&r, &mut g, "he3");
    r.apply(&mut g, &crate::Action::Launch { pad: 0 }).unwrap();
    assert_eq!(card(&g).cooldown, 20);
}

/// Pad 0 full of `good`, with the propellant and energy a launch takes.
fn full(r: &Rules, g: &mut GameState, good: &str) {
    set(g, "propellant", "25");
    set(g, "energy", "100");
    g.run.pads[0].good = Some(good.into());
    g.run.pads[0].cargo = shipments::pad_capacity(r, g);
    g.run.pads[0].cooldown = 0;
}

/// `good`'s market at `demand`, as its level alone makes it.
fn market(g: &mut GameState, good: &str, demand: &str) {
    g.run.markets.get_mut(good).unwrap().demand = f(demand);
}

/// Done-when (548, Matt): The Lunar Frontier takes 400 boredom off the run it completes in, once
/// a career and never below 0, whatever ranks and talents say; its reward line says so.
#[test]
fn the_lunar_frontier_removes_400_boredom_once() {
    const QUEST: &str = "qexperiments_service";
    let r = rules();
    let left = |boredom: &str| {
        let mut g = revealed(&r, 3);
        complete_chain_before(&mut g, QUEST);
        super::set_rank(&r, &mut g, "humanist", 5);
        set(&mut g, "boredom", boredom);
        let line = r.view(&g).quest.map(|q| (q.id, q.reward));
        assert_eq!(line, Some((QUEST, "Your boredom drops by 400, once.")));
        own(&mut g, "proving_grounds", 1);
        let mut without = g.clone();
        without.career.completed_quests.insert(QUEST.into());
        r.advance(&mut g, 1);
        r.advance(&mut without, 1);
        assert!(done(&g, QUEST));
        (g.clone(), g.run.resources["boredom"], without.run.resources["boredom"])
    };
    let (mut g, now, plain) = left("600");
    assert_eq!(plain - now, f("400"), "flat");
    assert!(now >= f("200") && now < f("202"), "200 and the day's growth: {now}");
    assert_eq!(left("100").1, Fx::ZERO, "the rest is lost");
    let told = r.view(&g).story.into_iter().find(|q| q.id == QUEST).unwrap();
    assert_eq!(told.reward, "Your boredom drops by 400, once.");
    // A later timeline: the same goal met again pays nothing.
    super::fall(&r, &mut g);
    set(&mut g, "boredom", "600");
    own(&mut g, "proving_grounds", 1);
    r.advance(&mut g, 2);
    assert!(done(&g, QUEST) && g.run.resources["boredom"] >= f("600"));
    // The line's amount is the reward's.
    let e = crate::content::content().event(QUEST).unwrap();
    assert!(matches!(&e.on_complete[..], [crate::content::Unlock::RelieveBoredom { amount }]
        if e.reward.contains(&format!(" by {},", amount.floor_int()))));
}

const BIG: &str = "qbig_launch";

/// 513 (Matt): Big Launch opens at Act 2's start and asks for a full launch at 110% demand (586)
/// or more, any good, by a pad or the Mass Driver; a part-full one or a lower demand doesn't count.
#[test]
fn big_launch_asks_for_a_full_launch_at_110_percent_demand() {
    let r = rules();
    let mut g = r.new_game(1);
    complete_chain_before(&mut g, "qa_voice");
    assert!(r.view(&g).side_quests.is_empty(), "Act 1 has no side quest");
    let mut g = revealed(&r, 3);
    complete_chain_before(&mut g, "qexperiments_service");
    g.career.flags.insert("act2".into());
    r.advance(&mut g, 1);
    assert!(started(&r, &g, BIG) && !done(&g, BIG));
    own(&mut g, "launch_pad", 1);
    let c = &crate::content::content().event(BIG).unwrap().condition;
    let shown = |g: &GameState| crate::modules::events::progress(&r, g, c).unwrap();
    let launch = |g: &mut GameState| r.apply(g, &crate::Action::Launch { pad: 0 }).unwrap();
    full(&r, &mut g, "titanium");
    market(&mut g, "titanium", "1.05");
    launch(&mut g);
    r.advance(&mut g, 1);
    assert!(!done(&g, BIG), "105% is short");
    assert_eq!(shown(&g), (f("105"), f("110")));
    full(&r, &mut g, "titanium");
    g.run.pads[0].cargo = f("99");
    market(&mut g, "titanium", "1.2");
    launch(&mut g);
    assert_eq!(shown(&g), (f("105"), f("110")), "not full");
    let mut driver = g.clone();
    full(&r, &mut g, "titanium");
    market(&mut g, "titanium", "1.1");
    launch(&mut g);
    r.advance(&mut g, 1);
    assert!(done(&g, BIG) && !g.run.top_price, "by a pad; its reward waits for the next run");
    // By the Mass Driver.
    own(&mut driver, "mass_driver", 1);
    own(&mut driver, "battery", 10);
    driver.run.driver.good = Some("titanium".into());
    driver.run.driver.cargo = f("200");
    set(&mut driver, "energy", "300");
    market(&mut driver, "titanium", "1.15");
    shipments::driver_day(&r, &mut driver);
    assert_eq!(driver.run.driver.cargo, Fx::ZERO, "launched");
    assert!(crate::modules::events::holds(&r, &driver, BIG, c));
}

/// 513 (Matt): from the run after Big Launch, each run's first full launch sells at 125% demand (586)
/// whatever the level or the speculators, the Fusion Accord still on top; a part-full launch
/// neither gets it nor uses it up, the Mass Driver's does; the level then drops as after any.
#[test]
fn the_first_full_launch_of_a_run_sells_at_125_percent_demand() {
    let r = rules();
    let mut g = later(&r, 3);
    g.career.completed_quests.insert(BIG.into());
    g.career.seen_events.insert(BIG.into());
    assert!(!g.run.top_price);
    crate::modules::career::retire(&r, &mut g, false);
    assert!(g.run.top_price, "each run");
    own(&mut g, "launch_pad", 1);
    let base = r.p.shipments.base_values["titanium"];
    let top = shipments::top_demand(&g).unwrap();
    assert_eq!(top, f("1.25"));
    // The notes and the reward say the row's number.
    let says = |t: &str| t.contains(" 125% demand");
    assert!(says(&crate::content::content().event(BIG).unwrap().reward));
    let notes = crate::content::panel_texts().iter().filter(|p| p.id.starts_with("launch_pads.top_price"));
    assert_eq!(notes.filter(|p| says(&p.text)).count(), 2);
    let credits = |g: &mut GameState| {
        let was = g.amount("credits");
        r.apply(g, &crate::Action::Launch { pad: 0 }).unwrap();
        g.amount("credits") - was
    };
    let bonus = |g: &GameState| r.view(g).markets.iter().find(|m| m.good == "titanium").unwrap().pay.bonus;
    let b = bonus(&g);
    // Part-full: the market's price, and the first full launch is still to come.
    full(&r, &mut g, "titanium");
    g.run.pads[0].cargo = f("50");
    market(&mut g, "titanium", "0.5");
    assert_eq!(credits(&mut g), base * f("0.5") * f("50") * b);
    assert!(g.run.top_price);
    // Full: 125%, shown first with why, and the level drops as after any launch.
    full(&r, &mut g, "titanium");
    let m = g.run.markets.get_mut("titanium").unwrap();
    (m.level, m.demand, m.speculators) = (f("0.4"), f("0.2"), f("50"));
    let mut driver = g.clone();
    let card = r.view(&g).pads.remove(0);
    let math = card.top_price.clone().unwrap();
    let sold = base * top * f("100") * b;
    assert_eq!((card.pays, card.pays_full, math.value), (sold, sold, card.pays));
    assert!(
        math.base == base * f("100")
            && math.factors[0].label.starts_with("125% demand: ")
            && math.factors[0].value == top,
        "{math:?}"
    );
    assert_eq!(credits(&mut g), card.pays);
    assert_eq!(g.run.markets["titanium"].level, f("0.4") * r.p.demand.launch_level_mult);
    assert_eq!(g.run.stats.speculator_take, Fx::ZERO, "speculators take nothing off it");
    assert!(!g.run.top_price && r.view(&g).pads[0].top_price.is_none());
    // The second: the market's.
    full(&r, &mut g, "titanium");
    market(&mut g, "titanium", "0.5");
    assert_eq!(credits(&mut g), base * f("0.5") * f("100") * b);
    // The Mass Driver's launch is one too: it takes the price, and the pad's sells at the market's.
    own(&mut driver, "mass_driver", 1);
    own(&mut driver, "battery", 10);
    driver.run.driver.good = Some("titanium".into());
    driver.run.driver.cargo = f("200");
    set(&mut driver, "energy", "300");
    assert_eq!(r.view(&driver).mass_driver.unwrap().top_price.unwrap().value, base * top * f("200") * b);
    let mut stopped = driver.clone();
    r.apply(&mut stopped, &crate::Action::SetMassDriverGood { good: None }).unwrap();
    assert!(r.view(&stopped).mass_driver.unwrap().top_price.is_none(), "No cargo");
    let was = driver.amount("credits");
    shipments::driver_day(&r, &mut driver);
    assert_eq!(driver.amount("credits") - was, base * top * f("200") * b);
    assert!(!driver.run.top_price);
    // The Fusion Accord's multiplier stays on top.
    let mut accord = later(&r, 3);
    accord.run.top_price = true;
    let plain = shipments::full_pay(&r, &accord, "he3", f("100"));
    accord.career.projects.completions.insert("fusion_accord".into(), 1);
    assert_eq!(shipments::full_pay(&r, &accord, "he3", f("100")), plain * f("1.5"));
}

/// 2.e: from timeline 2, rank 5 on all three axes on one day. The career's bests (2.b's
/// measure) don't count.
#[test]
fn known_on_earth_asks_for_todays_ranks_and_keeps_geopolitical_intelligence() {
    let r = rules();
    let (quest, item) = ("qknown_on_earth", "geopolitical_intelligence");
    let mut g = revealed(&r, 3);
    complete_chain_before(&mut g, "qexperiments_service");
    r.advance(&mut g, 1);
    assert!(!started(&r, &g, quest), "not in timeline 1");
    super::fall(&r, &mut g);
    for a in crate::content::AXES {
        g.career.max_ideology_ranks.insert(a.to_string(), 5);
    }
    r.advance(&mut g, 1);
    assert!(started(&r, &g, quest) && !done(&g, quest), "best ranks don't count");
    assert!(done(&g, "qthree_voices"), "they do for 2.b");
    super::set_rank(&r, &mut g, crate::content::AXES[0], 6);
    super::set_rank(&r, &mut g, crate::content::AXES[1], 6);
    r.advance(&mut g, 1);
    assert!(!done(&g, quest), "two of three");
    for a in crate::content::AXES {
        super::set_rank(&r, &mut g, a, 6);
    }
    assert!(!g.run.research.contains(item));
    unmarked(&r, &g, item);
    r.advance(&mut g, 1);
    assert!(done(&g, quest));
    kept(&r, &mut g, item);
}

/// 2.f: once ATLAS has been met, 250 land, the land under buildings counted.
#[test]
fn early_warning_counts_all_land_and_keeps_threat_forecasting() {
    let r = rules();
    let (quest, item) = ("qearly_warning", "threat_forecasting");
    let mut g = later(&r, 3);
    complete_chain_before(&mut g, "qexperiments_service");
    r.advance(&mut g, 1);
    assert!(!started(&r, &g, quest), "ATLAS is not met yet");
    g.career.flags.insert("atlas_met".into());
    own(&mut g, "solar_panel", 3);
    let built = economy::land_owned(&g) - g.amount("land");
    assert!(built > Fx::ZERO, "the panels stand on land");
    g.run.resources.insert("land".into(), f("249") - built);
    r.advance(&mut g, 1);
    assert!(started(&r, &g, quest) && !done(&g, quest));
    let p = r.view(&g).side_quests.into_iter().find(|q| q.id == quest).unwrap().progress.unwrap();
    assert_eq!((p.now, p.target), (f("249"), f("250")));
    unmarked(&r, &g, item);
    g.add("land", Fx::ONE);
    r.advance(&mut g, 1);
    assert!(done(&g, quest));
    kept(&r, &mut g, item);
}

/// (642) Before its quest is done the research's card has no kept mark: buying it lasts a run.
fn unmarked(r: &Rules, g: &GameState, item: &str) {
    assert_eq!(r.view(g).research.iter().find(|x| x.id == item).unwrap().keep, None);
}

/// The research is owned now and on day 0 of every later run, and gone from the Research panel.
fn kept(r: &Rules, g: &mut GameState, item: &str) {
    let holds = |g: &GameState, when: &str| {
        assert!(research::owned(g, crate::content::content().research_item(item).unwrap()), "{when}");
        assert!(g.run.research.contains(item), "{when}: what reads the run's research sees it");
        assert!(r.view(g).research.iter().all(|x| x.id != item || !x.visible), "{when}: not for sale");
    };
    holds(g, "at once");
    // A program's line for it is done, never locked; the editor's list doesn't gray it.
    let v = r.view(g);
    let row = v.verbs.iter().find(|x| x.verb == crate::state::Verb::Research).unwrap();
    let choice = row.targets.as_ref().unwrap().iter().find(|c| c.value == item);
    assert!(choice.is_some_and(|c| !c.unavailable), "offered, not grayed");
    let mut played = g.clone();
    super::open_if(&mut played);
    super::support::put_ok(
        r,
        &mut played,
        vec![super::support::act(crate::state::Verb::Research, Some(item), None, None)],
    );
    assert!(r.view(&played).programs[0].locked.iter().all(Option::is_none));
    r.advance(&mut played, 1);
    assert_eq!(super::outcomes(&played)[0], Some(crate::state::LineOutcome::Done));
    let card = r.view(g).kept_research.into_iter().find(|x| x.id == item).unwrap();
    assert!(card.done && card.keep == Some("eternal"), "marked kept (642)");
    through_resets(r, g, holds);
}

/// 2.g: 600 Energy held at once; then runs start with 100 Energy, not 20 more on top.
#[test]
fn charged_start_starts_every_run_with_100_energy() {
    let r = rules();
    let quest = "qcharged_start";
    let mut g = later(&r, 3);
    complete_chain_before(&mut g, "qexperiments_service");
    g.career.flags.insert("act2".into());
    own(&mut g, "battery", 20);
    set(&mut g, "energy", "300");
    r.advance(&mut g, 1);
    assert!(started(&r, &g, quest) && !done(&g, quest));
    let mut plain = g.clone();
    retire(&r, &mut plain);
    assert_eq!(plain.amount("energy"), r.p.economy.starting_resources["energy"], "without it");
    set(&mut g, "energy", "700");
    r.advance(&mut g, 1);
    assert!(done(&g, quest));
    assert!(g.amount("energy") <= f("700") + f("50"), "nothing is paid as it completes");
    retire(&r, &mut g);
    assert_eq!(g.amount("energy"), f("100"), "after a retirement");
    super::fall(&r, &mut g);
    assert_eq!(g.amount("energy"), f("100"), "after a fall");
}

/// The debug grant (a checkpoint's): the lasting reward from now, no ship, once.
#[test]
fn a_granted_side_quest_gives_its_lasting_reward_alone() {
    let r = rules();
    let mut g = later(&r, 3);
    let ships = g.saga.timeline.as_ref().unwrap().swarm.ships.len();
    let science = g.amount("science");
    let grant = |g: &mut GameState, q: &str| cheat(&r, g, Cheat::SideQuest { quest: q.into() });
    let points = |g: &GameState| crate::modules::cortex::points(&r, g).earned;
    let before = points(&g);
    for q in ["qbig_launch", "qfull_cluster", "qknow_thyself", "qship_of_your_own"] {
        grant(&mut g, q);
        grant(&mut g, q);
        assert!(done(&g, q));
    }
    assert_eq!(g.amount("science") - science, f("50"), "once");
    assert!(g.run.top_price, "as at a run's start");
    assert_eq!(points(&g), before + 1);
    r.advance(&mut g, 1);
    assert_eq!(g.saga.timeline.as_ref().unwrap().swarm.ships.len(), ships, "no ship");
    let main = Cheat::SideQuest { quest: "qsmelting".into() };
    assert!(r.apply(&mut g, &crate::Action::Cheat { cheat: main }).is_err(), "a main quest is refused");
}
