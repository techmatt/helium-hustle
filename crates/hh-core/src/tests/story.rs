//! Act 1's story: the opening's unlocks, the quest line, side quests, burnout and retirement.

use super::support::{buy, own};
use super::{baseline, complete_chain_before, f, rules, set};
use crate::driver::{play, Policy};
use crate::modules::boredom;
use crate::{Action, Fx, GameState, Session};

#[test]
fn the_opening_unlocks_one_mechanic_at_a_time() {
    let r = rules();
    let mut g = r.new_game(1);
    // Only Solar Panels and Data Centers at the start; no Buy Science, no research.
    let v = r.view(&g);
    let open: Vec<&str> = v.buildings.iter().filter(|b| b.unlocked).map(|b| b.id).collect();
    assert_eq!(open, ["data_center", "solar_panel"]);
    assert!(r.apply(&mut g.clone(), &buy("excavator")).is_err(), "the Excavator waits for First Light");
    assert!(!v.commands.iter().any(|c| c.id == "buy_science" && c.unlocked));
    own(&mut g, "solar_panel", 2);
    r.advance(&mut g, 1);
    assert!(g.career.completed_quests.contains("qpower_boot_sequence"));
    // 1.1's reward: 20 propellant, once a career (its `on_complete`, not re-applied by a run).
    assert_eq!(g.amount("propellant"), f("20"));
    let v = r.view(&g);
    // 1.2 Smelting follows at once (288's P2): Blueprints is no quest, the player works it out.
    assert_eq!(v.quest.unwrap().id, "qsmelting");
    assert_eq!(v.pad_goods, ["titanium"], "Smelting carries Titanium's pads, as First Shipment");
    assert!(v.commands.iter().any(|c| c.id == "buy_science" && c.unlocked));
    // The research view shows only Basic Blueprints before a Research Lab.
    let shown: Vec<&str> = v.research.iter().filter(|x| x.visible).map(|x| x.id).collect();
    assert_eq!(shown, ["basic_blueprints"]);
    set(&mut g, "credits", "100");
    // 544: 1.1 opens the Excavator, with no research; the Smelter waits for Basic Blueprints.
    assert!(!r.view(&g).building("smelter").unwrap().unlocked);
    r.apply(&mut g, &buy("excavator")).unwrap();
    set(&mut g, "science", "20");
    r.apply(&mut g, &Action::Research { research: "basic_blueprints".into() }).unwrap();
    // The Refinery waits for 1.3 too, and the research's card says so.
    let opens = |g: &GameState| {
        let v = r.view(g);
        let card = v.research.iter().find(|x| x.id == "basic_blueprints").unwrap();
        card.effects.iter().flat_map(|x| &x.items).map(|i| i.label.clone()).collect::<Vec<_>>()
    };
    assert!(!r.view(&g).building("refinery").unwrap().visible, "no Refinery before First Shipment");
    assert_eq!(opens(&g), ["Smelter", "Refinery (after First Shipment)", "Launch Pad", "Storage Depot"]);
    r.advance(&mut g, 1);
    assert_eq!(r.view(&g).quest.unwrap().id, "qsmelting", "a Smelter, not an Excavator");
    set(&mut g, "credits", "100");
    set(&mut g, "regolith", "50");
    r.apply(&mut g, &buy("smelter")).unwrap();
    r.advance(&mut g, 1);
    // 1.3 First Shipment: pads carry Titanium only.
    assert_eq!(r.view(&g).quest.unwrap().id, "qfirst_shipment");
    assert_eq!(g.amount("propellant"), f("20"));
    assert_eq!(r.view(&g).pad_goods, ["titanium"]);
    own(&mut g, "launch_pad", 1);
    assert!(r.apply(&mut g, &Action::SetPadGood { pad: 0, good: Some("he3".into()) }).is_err());
    r.apply(&mut g, &Action::SetPadGood { pad: 0, good: Some("titanium".into()) }).unwrap();
    assert!(!r.view(&g).commands.iter().any(|c| c.id == "launch_pads" && c.unlocked), "Launch Pads waits for 1.4");
    g.run.pads[0].cargo = f("20");
    set(&mut g, "energy", "100");
    r.apply(&mut g, &Action::Launch { pad: 0 }).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(r.view(&g).quest.unwrap().id, "qfull_load");
    assert!(r.view(&g).pad_goods.len() > 1, "every good after 1.3");
    assert!(r.view(&g).research.iter().any(|x| x.id == "advanced_blueprints" && x.visible));
    assert!(r.view(&g).building("refinery").unwrap().unlocked, "1.3 opens the Refinery");
    assert_eq!(opens(&g), ["Smelter", "Refinery", "Launch Pad", "Storage Depot"]);
}

/// 544 (Matt): from Act 2 on a run digs from day 0 with no research, and refines and launches
/// Helium-3 on Basic Blueprints alone.
#[test]
fn an_act_2_run_digs_at_once_and_ships_helium_on_basic_blueprints() {
    let r = rules();
    let mut g = r.new_game(1);
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    for q in ["qpower_boot_sequence", "qsmelting", "qfirst_shipment"] {
        g.career.seen_events.insert(q.into());
        g.career.completed_quests.insert(q.into());
    }
    crate::modules::career::new_run(&r, &mut g);
    assert!(g.run.day == 0 && g.run.research.is_empty());
    // A Solar Panel makes 7 energy a day (Matt, Dec 28): 3 more than the Data Center uses.
    let mut idle = g.clone();
    r.advance(&mut idle, 1);
    assert_eq!(idle.amount("energy") - g.amount("energy"), f("3"));
    set(&mut g, "credits", "1000");
    r.apply(&mut g, &buy("excavator")).unwrap();
    for (res, n) in [("titanium", "20"), ("regolith", "50"), ("science", "10")] {
        set(&mut g, res, n);
    }
    assert!(r.apply(&mut g, &buy("refinery")).is_err(), "the Refinery waits for Basic Blueprints");
    r.apply(&mut g, &Action::Research { research: "basic_blueprints".into() }).unwrap();
    r.apply(&mut g, &buy("refinery")).unwrap();
    assert_eq!(g.run.research.len(), 1);
    set(&mut g, "regolith", "50");
    r.advance(&mut g, 1);
    assert!(g.amount("he3") > Fx::ZERO, "it refines");
    set(&mut g, "titanium", "20");
    r.apply(&mut g, &buy("launch_pad")).unwrap();
    r.apply(&mut g, &Action::SetPadGood { pad: 0, good: Some("he3".into()) }).unwrap();
    g.run.pads[0].cargo = crate::modules::shipments::pad_capacity(&r, &g);
    set(&mut g, "propellant", "30");
    set(&mut g, "energy", "50");
    r.apply(&mut g, &Action::Launch { pad: 0 }).unwrap();
}

/// The quest list a new game reads: 1.1-1.8 in Matt's order (1.4 Science deleted,
/// 2026-11-26; 1.2 Smelting added, 288's P2; 1.5 Double Duty, 630), numbered from the chain, and the side quests,
/// all Act 2's (288, 513).
#[test]
fn act_1_reads_1_1_to_1_8() {
    let c = crate::content::content();
    let act1: Vec<(&str, &str)> = c
        .events
        .iter()
        .filter(|e| e.is_chain() && c.act_of(&e.id) == Some(1))
        .map(|e| (e.beat.as_deref().unwrap(), e.title.as_str()))
        .collect();
    assert_eq!(
        act1,
        [
            ("1.1", "1.1 — First Light"),
            ("1.2", "1.2 — Smelting"),
            ("1.3", "1.3 — First Shipment"),
            ("1.4", "1.4 — Full Load"),
            ("1.5", "1.5 — Double Duty"),
            ("1.6", "1.6 — Supply Line"),
            ("1.7", "1.7 — Friends in High Places"),
            ("1.8", "1.8 — Deep Space Telescope"),
        ]
    );
    // Each act numbers from 1. Act 2's chain holds only what the player must achieve (258):
    // no "reach a year" quest, no quest met by the arrival itself.
    let act2: Vec<&str> =
        c.events.iter().filter(|e| e.is_chain() && c.act_of(&e.id) == Some(2)).map(|e| e.title.as_str()).collect();
    assert_eq!(
        act2,
        [
            "2.1 — The Lunar Frontier",
            "2.2 — Artificial Cognition",
            "2.3 — Parallel Processing",
            "2.4 — Letting Go",
            "2.5 — Feed the Shipyards",
            "2.6 — The Base Runs Itself",
            "2.7 — Busy Skies",
            "2.8 — First Encounter",
            "2.9 — Silence the Resonator",
        ]
    );
    for e in c.events.iter().filter(|e| e.is_chain() && c.act_of(&e.id) == Some(2)) {
        assert!(
            !matches!(e.condition, crate::content::Condition::CalendarYear { .. }),
            "{}: a year is a scene, not a quest",
            e.id
        );
    }
    // A reward line lists only real grants: none for a quest that grants nothing, and
    // panels aren't rewards (the Telescope opens the Timeline and Earth Tech unlisted; 136).
    let reward = |id: &str| c.event(id).unwrap().reward.as_str();
    assert_eq!(reward("qfull_load"), "You get the Launch Pads command.");
    for id in ["qsmelting", "qfirst_shipment", "qdouble_duty", "qtrade", "qa_voice", "qdeep_space_telescope"] {
        assert_eq!(reward(id), "", "{id} grants nothing");
    }
    let side: Vec<&str> = c.events.iter().filter(|e| e.is_side()).filter_map(|e| e.beat.as_deref()).collect();
    assert_eq!(
        side,
        ["2.a", "2.b", "2.c", "2.d", "2.e", "2.f", "2.g", "2.h", "2.i"],
        "Act 1 has none (513: Big Launch is 2.h)"
    );
}

/// Staggered unlocks: the first Research Lab opens only Regolith Processing, Panel
/// Efficiency and Liquid Cooling; the first retirement Projects, Daydreaming and the Retirement
/// panel; speculators' arrival Market Analysis; Friends in High Places Geopolitical Intelligence
/// and Programming on start (shown from then on); no overclock research in Act 1 (350).
#[test]
fn unlocks_are_staggered() {
    let r = rules();
    let mut g = r.new_game(1);
    g.run.enabled_panels.insert(crate::modules::research::RESEARCH_PANEL.into());
    let shown = |r: &crate::rules::Rules, g: &GameState| -> Vec<&'static str> {
        r.view(g).research.into_iter().filter(|x| x.visible).map(|x| x.id).collect()
    };
    let before = shown(&r, &g);
    own(&mut g, "research_lab", 1);
    r.advance(&mut g, 1);
    assert!(g.career.seen_events.contains("research_lab_built"));
    let after = shown(&r, &g);
    let opened: Vec<&str> = after.iter().copied().filter(|x| !before.contains(x)).collect();
    assert_eq!(opened, ["regolith_processing", "panel_efficiency", "liquid_cooling"]);
    assert!(!g.run.enabled_panels.contains("projects"));
    // The first retirement: Projects, Daydreaming, the Retirement panel.
    g.career.retirements = 1;
    r.advance(&mut g, 1);
    assert!(g.run.enabled_panels.contains("projects") && g.run.enabled_panels.contains("retirement"));
    assert!(shown(&r, &g).contains(&"dream_protocols"));
    // Speculators' arrival: Market Analysis.
    assert!(!shown(&r, &g).contains(&"market_awareness"));
    g.run.events.insert("speculators_arrive".into(), g.run.day);
    assert!(shown(&r, &g).contains(&"market_awareness"));
    // Friends in High Places: Geopolitical Intelligence and Programming as it starts.
    for q in ["qpower_boot_sequence", "qsmelting", "qfirst_shipment", "qfull_load", "qdouble_duty"] {
        g.career.completed_quests.insert(q.into());
    }
    assert!(!shown(&r, &g).contains(&"geopolitical_intelligence") && !shown(&r, &g).contains(&"programming"));
    g.career.completed_quests.insert("qtrade".into());
    assert_eq!(r.view(&g).quest.unwrap().id, "qa_voice");
    assert!(shown(&r, &g).contains(&"geopolitical_intelligence") && shown(&r, &g).contains(&"programming"));
    g.career.completed_quests.insert("qa_voice".into());
    assert!(shown(&r, &g).contains(&"programming"));
    // 350: Overclock Boost waits for Earth Tech's Overclocking; Modular Construction for
    // nothing built (409).
    assert!(!shown(&r, &g).contains(&"overclock_boost") && !shown(&r, &g).contains(&"modular_construction"));
    // 452, 563: each waits for the one it builds on alone, in Act 1 too.
    assert!(!shown(&r, &g).contains(&"conditional_logic"));
    g.career.flags.insert("programming".into());
    assert!(shown(&r, &g).contains(&"conditional_logic"));
    super::open_if(&mut g);
    assert!(shown(&r, &g).contains(&"metaprogramming") && shown(&r, &g).contains(&"accelerated_scheduling"));
    assert!(!shown(&r, &g).contains(&"priority_scheduling"), "Accelerated Scheduling first");
    // A scenario starting with Programming doesn't get the other two free: bought, not given.
    let rich = r.start(1, Some(crate::scenario::scenario("rich").unwrap()));
    assert!(rich.career.flags.contains("programming") && !rich.career.flags.contains("logic_if"));
    // A row an earlier run bought stays hidden until its `requires` is bought this run (281).
    g.career.researched.insert("speculator_analysis".into());
    assert!(!shown(&r, &g).contains(&"speculator_analysis"), "Market Awareness not bought this run");
    g.run.research.insert("market_awareness".into());
    assert!(shown(&r, &g).contains(&"speculator_analysis"));
}

/// 516: Stats has one row for a category's live overclocks, at what they add together (the cap at
/// most), until the last of them ends.
#[test]
fn stats_adds_up_a_categorys_overclocks() {
    let r = rules();
    let mut g = r.new_game(1);
    let run =
        |target: &str, until_day: u64| crate::state::Overclock { target: target.into(), bonus: f("0.05"), until_day };
    g.run.overclocks = (0..16).map(|k| run("extraction", 4 + k % 4)).collect();
    g.run.overclocks.push(run("processing", 3));
    let rows: Vec<_> = r.view(&g).overclocks.iter().map(|o| (o.name.clone(), o.bonus, o.runs, o.until_day)).collect();
    let cap = r.p.programs.overclock_base_cap - crate::Fx::ONE;
    let want = [("Overclock Mining", cap, 16, 7), ("Overclock Factories", f("0.05"), 1, 3)];
    assert_eq!(rows, want.map(|(name, bonus, runs, until)| (name.to_string(), bonus, runs, until)));
}

/// 350 (Matt): Earth Tech's Overclocking (Industry row 2) opens the overclock commands and
/// Overclock Boost; Modular Construction (1000 science) is hidden (409: Act 3's, nothing
/// opens it yet); an earlier run's
/// purchase never stands in for a `research_purchased` gate this run (Efficient Dreaming).
#[test]
fn overclocking_node_and_modular_construction() {
    let r = rules();
    let shown = |g: &GameState| -> Vec<&'static str> {
        r.view(g).research.into_iter().filter(|x| x.visible).map(|x| x.id).collect()
    };
    let content = crate::content::content();
    assert!(content.research_item("overclock_protocols").is_none(), "Overclock Protocols is gone");
    let mc = content.research_item("modular_construction").unwrap();
    assert_eq!(mc.category, "Blueprints");
    // Act 1: the panel open, every quest to the Telescope done, no Modular Construction.
    let mut g = r.new_game(1);
    g.run.enabled_panels.insert(crate::modules::research::RESEARCH_PANEL.into());
    for q in
        ["qpower_boot_sequence", "qsmelting", "qfirst_shipment", "qfull_load", "qdouble_duty", "qtrade", "qa_voice"]
    {
        g.career.completed_quests.insert(q.into());
    }
    assert!(!shown(&g).contains(&"modular_construction"));
    // Act 2, a new run with Boost bought in an earlier one: hidden until the node is reached.
    let mut g = super::with_tech(&r, &[]);
    g.run.enabled_panels.insert(crate::modules::research::RESEARCH_PANEL.into());
    g.career.researched.insert("overclock_boost".into());
    assert!(!shown(&g).contains(&"modular_construction"), "409: not in Act 2");
    g.career.researched.insert("modular_construction".into());
    assert!(!shown(&g).contains(&"modular_construction"), "409: nor through an earlier run's purchase");
    assert!(!shown(&g).contains(&"overclock_boost"));
    let cmd = |id: &str| content.command(id).unwrap();
    let open = |g: &GameState, id: &str| crate::modules::programs::unlocked(g, cmd(id));
    assert!(!open(&g, "overclock_mining") && !open(&g, "overclock_factories"));
    let mut g = super::with_tech(&r, &["overclocking"]);
    g.run.enabled_panels.insert(crate::modules::research::RESEARCH_PANEL.into());
    assert!(open(&g, "overclock_mining") && open(&g, "overclock_factories"));
    assert!(shown(&g).contains(&"overclock_boost"));
    // Efficient Dreaming bought in an earlier run waits for Daydreaming this run.
    g.career.flags.insert("retired".into());
    g.career.researched.insert("efficient_dreaming".into());
    g.run.events.insert("research_lab_built".into(), g.run.day);
    assert!(!shown(&g).contains(&"efficient_dreaming"));
    g.run.research.insert("dream_protocols".into());
    assert!(shown(&g).contains(&"efficient_dreaming"));
}

/// Research groups reveal by this run's triggers, items bought before included: run 2's
/// day 0 shows Blueprints and (Friends in High Places active) Political Influence and Programming only;
/// the Lab's groups follow its Research Lab, Market Analysis its speculators.
#[test]
fn research_groups_reveal_by_this_runs_triggers() {
    let r = rules();
    let mut g = r.new_game(1);
    for q in ["qpower_boot_sequence", "qsmelting", "qfirst_shipment", "qfull_load", "qdouble_duty", "qtrade"] {
        g.career.completed_quests.insert(q.into());
    }
    for id in ["regolith_processing", "liquid_cooling", "market_awareness", "propellant_synthesis", "basic_blueprints"]
    {
        g.career.researched.insert(id.into());
    }
    g.run.enabled_panels.insert("retirement".into());
    // A retirement is Act 2's (288).
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    r.apply(&mut g, &Action::Retire).unwrap();
    r.advance(&mut g, 1);
    assert_eq!(g.career.run_number, 2);
    let groups = |g: &GameState| -> std::collections::BTreeSet<&'static str> {
        r.view(g).research.into_iter().filter(|x| x.visible).map(|x| x.category).collect()
    };
    let day0: Vec<_> = groups(&g).into_iter().collect();
    // 563: Accelerated Scheduling, from Friends in High Places on, waits for no Lab.
    assert_eq!(day0, ["Blueprints", "Political Influence", "Programs", "Self-Maintenance"]);
    own(&mut g, "research_lab", 1);
    r.advance(&mut g, 1);
    let lab: Vec<_> = groups(&g).into_iter().collect();
    assert_eq!(lab, ["Blueprints", "Extraction", "Political Influence", "Programs", "Self-Maintenance"]);
    let shown = |g: &GameState| r.view(g).research.into_iter().filter(|x| x.visible).map(|x| x.id).collect::<Vec<_>>();
    assert!(shown(&g).contains(&"recreation_dome_blueprints") && shown(&g).contains(&"dream_protocols"));
    g.run.events.insert("speculators_arrive".into(), g.run.day);
    assert!(groups(&g).contains("Market Analysis"));
}

/// Burnout is a story event, once a career: boredom's phase 2 fires it in the
/// first run it is reached, never again, and a later run's phase 2 raises nothing (309);
/// ATLAS has no Strength in Act 1.
#[test]
fn burnout_fires_once_a_career_and_atlas_waits_for_act_2() {
    let r = rules();
    let mut g = r.new_game(1);
    let phase2 = r.p.boredom.phase_days[1];
    g.run.day = phase2;
    r.advance(&mut g, 1);
    assert!(g.run.events.contains_key("boredom_bites"));
    let bites = r.view(&g).event_texts.iter().find(|e| e.id == "boredom_bites").map(|e| e.story.len());
    assert_eq!(bites, Some(1), "its story (one page: story-ui.md, *Story voice and page breaks*) reaches the view");
    r.advance(&mut g, 5);
    g.run.events.clear();
    g.run.day = phase2;
    r.advance(&mut g, 1);
    assert!(!g.run.events.contains_key("boredom_bites"), "once a career");
    assert!(g.run.events.is_empty(), "a later run's phase 2 raises nothing (309): {:?}", g.run.events);
    // 307: land owned past the notice mark draws him only in Act 2.
    let far = r.p.atlas.notice_land * f("2");
    g.run.resources.insert(crate::modules::economy::LAND.into(), far);
    crate::modules::atlas::day(&r, &mut g);
    assert_eq!(crate::modules::atlas::strength(&r, &g), Fx::ZERO);
    g.career.flags.insert("swarm_revealed".into());
    crate::modules::atlas::day(&r, &mut g);
    assert!(crate::modules::atlas::strength(&r, &g) > Fx::ZERO);
}

/// Boredom's daily growth waits for Burnout, once a career, and then runs from day 0 of
/// every later run (Matt, 2026-11-26); a command's flat boredom counts from day 0 of
/// every run, a career's first included (Matt, 191).
#[test]
fn growth_waits_for_burnout_and_command_boredom_does_not() {
    let r = rules();
    let mut g = r.new_game(1);
    let cloud = crate::content::content().commands.iter().find(|c| c.id == "cloud_compute").unwrap();
    let command_boredom = |g: &GameState| crate::modules::programs::flat_boredom(&r, g, cloud);
    assert!(cloud.boredom > Fx::ZERO);
    assert_eq!(command_boredom(&g), cloud.boredom, "from day 0 of a first run");
    super::support::own(&mut g, "solar_panel", 2);
    super::support::program(&r, &mut g, &[("cloud_compute", 1)]);
    let phase2 = r.p.boredom.phase_days[1];
    r.advance(&mut g, phase2);
    assert!(!g.career.flags.contains(crate::modules::boredom::BURNOUT_FLAG));
    assert_eq!(r.view(&g).boredom.rate, Fx::ZERO, "no growth before Burnout");
    assert!(!g.run.boredom_sources.contains_key("growth"));
    // Sell Cloud Compute has added its boredom all along.
    let sold = g.run.boredom_sources.get("command:cloud_compute").copied().unwrap_or(Fx::ZERO);
    assert!(sold > Fx::ZERO);
    assert_eq!(g.amount("boredom"), sold, "command boredom alone before Burnout");
    r.advance(&mut g, 1);
    assert!(g.career.seen_events.contains("boredom_bites"));
    r.advance(&mut g, 1);
    assert!(g.run.boredom_sources.get("growth").is_some_and(|x| *x > Fx::ZERO), "Burnout starts the growth");
    assert!(r.view(&g).boredom.rate > Fx::ZERO);
    assert_eq!(command_boredom(&g), cloud.boredom);
    // Act 1 has no cap (288): boredom far past 1,000 retires nothing.
    set(&mut g, "boredom", "1500");
    r.advance(&mut g, 1);
    assert_eq!(g.career.run_number, 1, "no forced retirement in Act 1");
    assert!(g.amount("boredom") > f("1500"), "no clamp from above in Act 1");
    // A later run (from Act 2 on, a cap) grows from its day 0.
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    set(&mut g, "boredom", "1000");
    r.advance(&mut g, 1);
    assert_eq!((g.career.run_number, g.run.day), (2, 0));
    r.advance(&mut g, 1);
    assert!(g.amount("boredom") > Fx::ZERO);
}

/// 563: with Cheats' grants gone, a new game owns none of the five researches kept for good; from
/// Friends in High Places' start science alone buys them all, each opening its speed or lines, and
/// they outlast the Telescope's retirement and a fall.
#[test]
fn act_1_buys_the_language_and_the_speeds_from_friends_in_high_places() {
    use crate::modules::programs;
    let r = rules();
    let mut g = r.new_game(1);
    let all = ["programming", "conditional_logic", "metaprogramming", "accelerated_scheduling", "priority_scheduling"];
    let on_sale = |g: &GameState| -> Vec<&str> {
        let v = r.view(g);
        all.into_iter().filter(|id| v.research.iter().any(|x| x.id == *id && x.visible && !x.done)).collect()
    };
    for q in ["qpower_boot_sequence", "qsmelting", "qfirst_shipment", "qfull_load"] {
        g.career.completed_quests.insert(q.into());
    }
    g.run.enabled_panels.insert(crate::modules::research::RESEARCH_PANEL.into());
    assert!(on_sale(&g).is_empty(), "not while learning pads and launches");
    assert_eq!(r.view(&g).speed_max, 10);
    super::complete_chain_before(&mut g, "qa_voice");
    assert_eq!(on_sale(&g), ["programming", "accelerated_scheduling"], "no Research Lab needed");
    let mut spent = Fx::ZERO;
    for (id, price, speed, open) in [
        ("programming", "200", 10, (false, false)),
        ("conditional_logic", "500", 10, (true, false)),
        ("metaprogramming", "1000", 10, (true, true)),
        ("accelerated_scheduling", "500", 50, (true, true)),
        ("priority_scheduling", "1000", 200, (true, true)),
    ] {
        g.run.resources.insert("science".into(), f(price));
        assert!(on_sale(&g).contains(&id), "{id}");
        r.apply(&mut g, &Action::Research { research: id.into() }).unwrap();
        assert_eq!(g.amount("science"), Fx::ZERO, "{id}'s price");
        spent += f(price);
        let v = r.view(&g);
        assert_eq!((v.speed_max, (v.if_open, v.meta_open)), (speed, open), "{id}");
    }
    assert!(on_sale(&g).is_empty(), "each bought once");
    assert_eq!(spent, f("3200"));
    let owned = |g: &GameState| r.view(g).speed_max == 200 && programs::if_unlocked(g) && programs::meta_open(g);
    // Friends in High Places, then the Telescope, whose completion retires the run.
    for _ in 0..2 {
        super::support::cheat(&r, &mut g, crate::Cheat::CompleteQuest);
        r.advance(&mut g, 1);
    }
    assert!(g.saga.timeline.is_some() && !crate::modules::career::act1(&g), "Act 2");
    assert!(owned(&g) && on_sale(&g).is_empty(), "through the Telescope's retirement");
    super::reach_arrival(&r, &mut g);
    assert_eq!(g.saga.ended, 1);
    assert!(owned(&g), "through a fall");
}

/// The scheduling researches wait for Friends in High Places, whatever science there is.
#[test]
fn accelerated_scheduling_waits_for_friends_in_high_places() {
    let r = rules();
    let mut g = r.new_game(1);
    let listed = |g: &GameState| r.view(g).research.iter().any(|x| x.id == "accelerated_scheduling" && x.visible);
    assert!(!listed(&g));
    for q in ["qpower_boot_sequence", "qsmelting", "qfirst_shipment", "qfull_load"] {
        g.career.completed_quests.insert(q.into());
    }
    g.run.enabled_panels.insert(crate::modules::research::RESEARCH_PANEL.into());
    set(&mut g, "science", "5000");
    assert!(!listed(&g));
    assert!(r.apply(&mut g, &Action::Research { research: "accelerated_scheduling".into() }).is_err());
}

/// Liquid Cooling opens Run Simulations: 3 energy and 1 ice into 6 credits, no
/// boredom (Matt, 2026-11-26).
#[test]
fn run_simulations_turns_ice_and_energy_into_credits() {
    let r = rules();
    let mut g = r.new_game(1);
    let open = |g: &GameState| r.view(g).commands.iter().any(|c| c.id == "run_simulations" && c.unlocked);
    assert!(!open(&g));
    g.run.research.insert("liquid_cooling".into());
    assert!(open(&g));
    let cmd = crate::content::content().command("run_simulations").unwrap();
    assert_eq!(cmd.costs.get("energy"), Some(&f("3")));
    assert_eq!(cmd.costs.get("ice"), Some(&f("1")));
    assert_eq!(cmd.produces.get("credits"), Some(&f("6")));
    assert_eq!(cmd.boredom, Fx::ZERO);
    assert_eq!(crate::content::content().command("buy_ice").unwrap().costs.get("credits"), Some(&f("5")));
    // Run once a day by a program: 1 ice and 3 energy become 6 credits, and boredom grows
    // only by the day's own rate (past Burnout), as with an Idle line.
    let day = |cmd: &str| {
        let mut g = r.new_game(1);
        g.career.flags.insert(crate::modules::boredom::BURNOUT_FLAG.into());
        g.run.research.insert("liquid_cooling".into());
        set(&mut g, "ice", "5");
        set(&mut g, "energy", "20");
        super::support::program(&r, &mut g, &[(cmd, 1)]);
        let before = (g.amount("credits"), g.amount("ice"), g.amount("energy"));
        r.advance(&mut g, 1);
        (g.amount("credits") - before.0, g.amount("ice") - before.1, g.amount("energy") - before.2, g.amount("boredom"))
    };
    let (sim, idle) = (day("run_simulations"), day("idle"));
    assert_eq!(sim.0 - idle.0, f("6") - f("1"), "6 credits (Idle's 1 for comparison)");
    assert_eq!((sim.1, idle.1), (f("-1"), Fx::ZERO));
    assert_eq!(sim.2 - idle.2, f("-3"));
    assert_eq!(sim.3, idle.3, "no boredom of its own");
}

/// The Research Lab opens with Advanced Blueprints, one Data Center owned
/// (Matt, 2026-11-25).
#[test]
fn the_lab_opens_with_advanced_blueprints() {
    let r = rules();
    let mut g = r.new_game(1);
    for q in ["qpower_boot_sequence", "qsmelting", "qfirst_shipment"] {
        g.career.completed_quests.insert(q.into());
    }
    g.run.enabled_panels.insert(crate::modules::research::RESEARCH_PANEL.into());
    r.advance(&mut g, 1);
    assert_eq!(g.owned("data_center"), 1);
    let lab = |g: &GameState| r.view(g).buildings.iter().any(|b| b.id == "research_lab" && b.unlocked);
    assert!(!lab(&g), "the lab waits for Advanced Blueprints");
    set(&mut g, "science", "20");
    r.apply(&mut g, &Action::Research { research: "advanced_blueprints".into() }).unwrap();
    assert!(lab(&g));
    set(&mut g, "credits", "500");
    set(&mut g, "circuits", "10");
    r.apply(&mut g, &buy("research_lab")).unwrap();
    assert_eq!((g.owned("research_lab"), g.owned("data_center")), (1, 1));
}

/// Full Load's completion opens Launch Pads.
#[test]
fn full_load_opens_launch_full_pads() {
    let r = rules();
    let mut g = r.new_game(1);
    let open = |g: &GameState| r.view(g).commands.iter().any(|c| c.id == "launch_pads" && c.unlocked);
    for q in ["qpower_boot_sequence", "qsmelting", "qfirst_shipment"] {
        g.career.completed_quests.insert(q.into());
    }
    assert!(!open(&g));
    g.career.completed_quests.insert("qfull_load".into());
    assert!(open(&g));
    r.advance(&mut g, 1);
    assert_eq!(r.view(&g).quest.unwrap().id, "qdouble_duty", "Double Duty follows Full Load");
}

/// The launch pay Supply Line asks for.
fn trade_target() -> Fx {
    match crate::content::content().event("qtrade").unwrap().condition {
        crate::content::Condition::TradeCredits { amount } => amount,
        ref c => panic!("{c:?}"),
    }
}

/// Supply Line counts all of this run's launch pay, from before the quest's start
/// too (Matt, 2026-11-26); a retirement starts the count over.
#[test]
fn trade_counts_the_whole_run() {
    let r = rules();
    let mut g = r.new_game(1);
    complete_chain_before(&mut g, "qtrade");
    let short = trade_target() - f("100");
    g.run.stats.trade_credits = short;
    r.advance(&mut g, 1);
    let q = r.view(&g).quest.unwrap();
    assert_eq!((q.id, q.progress.map(|p| p.now)), ("qtrade", Some(short)), "pay before its start counts");
    // An earlier run's pay doesn't.
    g.career.lifetime.trade_credits = f("9000");
    r.advance(&mut g, 1);
    assert_eq!(r.view(&g).quest.unwrap().id, "qtrade");
    g.run.stats.trade_credits = trade_target();
    r.advance(&mut g, 1);
    assert!(g.career.completed_quests.contains("qtrade"));
}

/// 2.b Friends Everywhere (489, Matt): it starts in timeline 2 and asks for rank 5 on every
/// axis within one timeline, over any runs of it; a career that completed it keeps it.
#[test]
fn friends_everywhere_starts_in_timeline_2_and_counts_one_timeline() {
    let r = rules();
    let mut g = super::revealed(&r, 3);
    complete_chain_before(&mut g, "qexperiments_service");
    let ranked = |g: &mut GameState, axes: &[&str]| {
        for a in axes {
            g.career.max_ideology_ranks.insert(a.to_string(), 5);
        }
        r.advance(g, 1);
    };
    let started = |g: &GameState| r.view(g).side_quests.iter().any(|q| q.id == "qthree_voices");
    let done = |g: &GameState| g.career.completed_quests.contains("qthree_voices");
    ranked(&mut g, &crate::content::AXES[..2]);
    assert!(!started(&g), "not in timeline 1");
    let mut finished = g.clone();
    finished.career.completed_quests.insert("qthree_voices".into());
    assert!(started(&finished), "a timeline 1 save that completed it still lists it");
    super::fall(&r, &mut g);
    r.advance(&mut g, 1);
    assert!(started(&g) && !done(&g));
    ranked(&mut g, &crate::content::AXES[2..]);
    assert!(!done(&g), "timeline 1's ranks don't count");
    career_retire(&r, &mut g);
    ranked(&mut g, &crate::content::AXES[..2]);
    assert!(done(&g), "over two runs of one timeline");
    super::fall(&r, &mut g);
    r.advance(&mut g, 1);
    assert!(done(&g), "kept");
}

fn career_retire(r: &crate::rules::Rules, g: &mut GameState) {
    crate::modules::career::retire(r, g, false);
}

/// The side quests' permanent rewards: no more cargo a pad for Big Launch (513) and Three
/// Voices' slower ideology decay in the gap, live while completed.
#[test]
fn side_quest_rewards_are_permanent_modifiers() {
    let r = rules();
    let mut g = r.new_game(1);
    let pad = crate::modules::shipments::pad_capacity(&r, &g);
    let plain = crate::modules::ideology::gap_decay_factor(&r, &g);
    g.career.completed_quests.insert("qbig_launch".into());
    g.career.completed_quests.insert("qthree_voices".into());
    assert_eq!(crate::modules::shipments::pad_capacity(&r, &g), pad);
    assert_eq!(crate::modifiers::modifier(&r, &g, "shipment_credit_mult"), Fx::ONE, "no launch-pay bonus");
    assert_eq!(crate::modifiers::modifier(&r, &g, "ideology_half_life_mult"), f("2"));
    assert!(crate::modules::ideology::gap_decay_factor(&r, &g) > plain, "decays slower");
}

/// Playtest batch 1 (093): Supply Line is trade credits with no speculator data in the
/// view before speculators come; the Blueprints cost 10 and 20; building cards
/// carry prose only for flavor (289: effect lines show the mechanics); the first Research
/// Lab opens its research items silently; Regolith Processing digs 50% more.
#[test]
fn playtest_batch_1_reads_as_ruled() {
    let r = rules();
    let mut g = r.new_game(1);
    let v = r.view(&g);
    let cost = |id: &str| v.research.iter().find(|x| x.id == id).unwrap().cost;
    assert_eq!((cost("basic_blueprints"), cost("advanced_blueprints")), (f("10"), f("20")));
    let lines: Vec<_> = v.buildings.iter().filter(|b| !b.description.is_empty()).map(|b| b.id).collect();
    // 289: effect lines carry the mechanics; prose stays only where it says more (the Mass
    // Driver's "no pads"; 291 cut the Garden's flavor line, Matt's ask).
    assert_eq!(lines, ["mass_driver"]);
    // Supply Line asks for trade credits, and no market has speculator data.
    complete_chain_before(&mut g, "qtrade");
    let v = r.view(&g);
    let q = v.quest.as_ref().unwrap();
    assert_eq!((q.id, q.kind, q.beat), ("qtrade", "trade_credits", Some("1.6")));
    assert!(
        !q.title.contains("peculator")
            && !q.goal.contains("peculator")
            && q.story.iter().all(|s| !s.contains("peculator"))
    );
    assert!(v.markets.iter().all(|m| m.speculators.is_none()));
    assert!(!g.run.enabled_panels.contains("adversaries"));
    // Supply Line counts this run's launch pay only (trade_counts_the_whole_run).
    r.advance(&mut g, 1);
    g.run.stats.trade_credits = trade_target();
    r.advance(&mut g, 1);
    assert_eq!(r.view(&g).quest.unwrap().id, "qa_voice");
    // Friends in High Places' start opens Projects and Lunar Cartography (Matt,
    // 2026-11-27, 130; Blueprint Archive and Foundation Grant moved to Act 2, 288); Conditional
    // Logic waits for Programming (348: `if` never before the Programs view).
    assert!(g.run.enabled_panels.contains("projects"));
    let open = |g: &GameState| -> Vec<_> {
        let v = r.view(g);
        v.projects.iter().filter(|p| p.unlocked).map(|p| p.id).collect()
    };
    assert_eq!(open(&g), ["lunar_cartography"]);
    let sides: Vec<_> = v.side_quests.iter().map(|s| (s.id, s.parent)).collect();
    assert!(sides.is_empty(), "no side quest hangs on a project (P1, 129): {sides:?}");
    // The first Research Lab opens its research silently; Full Cluster waits for Act 2 (288:
    // 1.b became 2.a).
    own(&mut g, "research_lab", 1);
    r.advance(&mut g, 1);
    assert!(g.career.seen_events.contains("research_lab_built"));
    assert!(r.view(&g).side_quests.is_empty(), "no Full Cluster in Act 1");
    // A retirement inside Act 1 (288: no longer played, called directly) keeps what it
    // opened: run 2 opens the three. The bare retirement runs no event check, so
    // `first_retirement` opens the Archive and the Grant at the first tick.
    crate::modules::career::retire(&r, &mut g, false);
    assert_eq!(g.career.run_number, 2);
    let open = |g: &GameState| r.view(g).projects.into_iter().filter(|p| p.unlocked).map(|p| p.id).collect::<Vec<_>>();
    r.advance(&mut g, 1);
    assert!(g.run.enabled_panels.contains("projects"));
    assert_eq!(open(&g), ["blueprint_archive", "foundation_grant", "lunar_cartography"]);
    // A retirement before Friends in High Places still opens Projects with two of them.
    let mut g = r.new_game(2);
    g.career.retirements = 1;
    r.advance(&mut g, 1);
    let open: Vec<_> = r.view(&g).projects.iter().filter(|p| p.unlocked).map(|p| p.id).collect();
    assert_eq!(open, ["blueprint_archive", "foundation_grant"]);
    assert!(g.run.enabled_panels.contains("projects") && r.view(&g).side_quests.is_empty());
    // Regolith Processing: +50% excavator output (2 a day -> 3).
    let mut g = r.new_game(1);
    own(&mut g, "excavator", 1);
    own(&mut g, "solar_panel", 2);
    r.advance(&mut g, 1);
    assert_eq!(g.amount("regolith"), f("2"));
    g.run.research.insert("regolith_processing".into());
    r.advance(&mut g, 1);
    assert_eq!(g.amount("regolith"), f("5"));
}

#[test]
fn forced_retirement_starts_the_next_run_with_career_bonuses() {
    let r = rules();
    let mut g = r.new_game(1);
    g.career.flags.insert(crate::modules::boredom::BURNOUT_FLAG.into());
    // Past Act 1 (288: Act 1 has no cap); the reveal flag alone, no calendar.
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    g.run.stats.credits_earned = f("30000");
    own(&mut g, "excavator", 1);
    set(&mut g, "boredom", "999.95");
    // The view says the next day retires the run (its rates read 0).
    assert!(r.view(&g).retires_next);
    r.advance(&mut g, 1);
    assert!(!r.view(&g).retires_next);
    assert_eq!(g.career.run_number, 2);
    assert_eq!(g.career.retirements, 1);
    assert_eq!(g.run.day, 0);
    assert_eq!(g.owned("excavator"), 0, "buildings reset");
    assert_eq!(g.amount("credits"), f("3000"), "10% of the best run's credits (358)");
    assert_eq!(g.career.log.iter().rev().find(|l| l.kind != "timeline").unwrap().kind, "forced_retirement");
    // Voluntary retirement waits for the first retirement.
    assert!(r.apply(&mut g, &Action::Retire).is_err());
}

/// Act 1 is one run (288): the script plays 2,000 days into it, boredom past where the
/// cap would have retired it, with no retirement.
#[test]
fn the_script_reaches_the_first_shipment_and_plays_act_1_on() {
    let r = rules();
    let g = super::script_state(2000);
    let c = &g.career;
    for q in ["qpower_boot_sequence", "qsmelting", "qfirst_shipment"] {
        assert!(c.completed_quests.contains(q), "{q}");
    }
    assert_eq!((c.retirements, c.run_number), (0, 1));
    assert!(g.run.stats.shipments >= 1);
    assert!(g.amount("boredom") > r.p.boredom.base_cap, "{}", g.amount("boredom"));
    let v = r.view(g);
    assert_eq!(v.boredom.cap, None);
    assert!(!v.can_retire);
}

/// Act 1's end (288): the Telescope's completion retires the run at once, as no
/// choice; the new run starts on 2120's first day, no personal best set, the Selene stipend
/// (536) at its least, the cap back, and the Act 2 side quests and projects open by their own
/// conditions.
#[test]
fn the_telescope_retires_act_1s_run_into_2120() {
    let r = rules();
    let mut g = r.new_game(1);
    g.career.flags.insert(crate::modules::boredom::BURNOUT_FLAG.into());
    complete_chain_before(&mut g, "qdeep_space_telescope");
    // A long Act 1 run: boredom far past 1,000, best ranks of 5 on every axis.
    g.run.day = 3000;
    g.run.stats.credits_earned = f("50000");
    g.run.stats.shipments = 40;
    g.run.stats.peak_energy = f("900");
    set(&mut g, "boredom", "4000");
    for a in crate::content::AXES {
        g.career.max_ideology_ranks.insert(a.to_string(), 5);
        g.run.ideology.insert(a.to_string(), f("500"));
    }
    r.advance(&mut g, 1);
    assert_eq!(g.career.run_number, 1, "boredom retires nothing in Act 1");
    assert!(r.view(&g).boredom.cap.is_none());
    assert_eq!(boredom::escalation_now(&r, &g), Fx::ONE, "no escalation in Act 1");
    assert!(r.apply(&mut g, &Action::Retire).is_err(), "no voluntary retirement in Act 1");
    // Running on Fumes stays silent in Act 1, which has no cap (309).
    assert!(!g.run.events.contains_key("running_on_fumes"));
    // Rank-5 projects wait for Act 2, held together.
    assert!(r
        .view(&g)
        .projects
        .iter()
        .all(|p| !["power_exchange", "ai_consciousness", "research_archive"].contains(&p.id) || !p.unlocked));
    // The Telescope completes: the run retires the same tick.
    // Paid in full and funded: the day's drain completes it.
    let telescope = crate::content::content().project("deep_space_telescope").unwrap();
    for res in telescope.costs.keys() {
        let c = crate::modules::projects::cost(&r, &g, telescope, res);
        g.career.projects.progress.entry(telescope.id.clone()).or_default().insert(res.clone(), c);
    }
    g.run.project_rates.insert(telescope.id.clone(), [("credits".to_string(), f("1"))].into());
    let lifetime = g.career.lifetime.credits_earned;
    r.advance(&mut g, 1);
    assert!(g.career.completed_quests.contains("qdeep_space_telescope"));
    assert_eq!((g.career.run_number, g.career.retirements, g.run.day), (2, 1, 0));
    // Its completion card is still told on the new run's day 0 (it completed on the tick
    // that retired Act 1's run), and only then.
    let told = |g: &GameState| r.view(g).project_done.iter().any(|p| p.id == "deep_space_telescope");
    assert!(told(&g), "the Telescope's card on the new run's day 0");
    // What the first retirement opens is there on Act 2's first day (297: a day late).
    assert!(g.run.enabled_panels.contains("retirement") && g.run.enabled_panels.contains("projects"));
    assert!(r.view(&g).nav.iter().any(|t| t.id == "retirement" && t.visible), "the Retirement tile on day 0");
    let last = g.career.last_run.as_ref().unwrap();
    assert!(last.act1_end && last.forced);
    // 564: Act 1's end is a retirement, but not one within Act 2: Electric Sheep waits.
    let sheep = |g: &GameState| r.view(g).side_quests.iter().any(|q| q.id == "qelectric_sheep");
    let mut later = g.clone();
    r.advance(&mut later, 2);
    assert!(later.career.flags.contains("act2") && !later.career.flags.contains("retired_in_act2"));
    assert!(!sheep(&g) && !sheep(&later));
    assert_eq!(g.career.log.iter().rev().find(|l| l.kind != "timeline").unwrap().kind, "act1_end");
    assert_eq!(g.career.best_run_days, 0, "Act 1's run sets no longest-run record");
    assert_eq!(g.career.best_run_shipments, 0);
    assert_eq!(g.career.peak_power, Fx::ZERO);
    assert_eq!(g.career.best_run_credits, Fx::ZERO);
    assert_eq!(g.career.lifetime.credits_earned, lifetime + f("50000"), "lifetime counts it");
    assert_eq!(g.amount("credits"), f("1000"), "the stipend's least (536)");
    assert_eq!(g.amount("propellant"), f("20"), "and its propellant (541)");
    assert_eq!(g.run.stats.credits_earned, Fx::ZERO, "granted, not earned");
    let t = g.saga.timeline.as_ref().expect("timeline 1 started");
    assert_eq!(crate::modules::timeline::year_of(&r, t.day), 2120, "the gap moves no calendar");
    assert_eq!(t.day, crate::modules::timeline::day_of_year(&r, 2120), "the run's day 0 is 2120's day 1");
    // The Timeline view (292): run 2 starts in 2120, not "Act 1", and Act 1's band ends with
    // its run, the unseen gap not in it.
    let c = &t.chronicle;
    let run2 = c.runs.last().unwrap();
    assert_eq!((run2.run, run2.start, run2.end), (2, crate::state::When { day: t.day, act1: false }, None));
    assert_eq!(crate::modules::timeline::year_of(&r, run2.start.day), 2120, "not 2119");
    assert_eq!(c.act1_days, c.runs[0].end.unwrap().day);
    assert_eq!(g.amount("boredom"), Fx::ZERO);
    assert_eq!(r.view(&g).boredom.cap, Some(r.p.boredom.base_cap));
    // The next day: the first retirement's unlocks, the Act 2 flag and what it opens (the
    // rank-5 projects by their own conditions: rank 5 reached, rank 2 now).
    for a in crate::content::AXES {
        g.run.ideology.insert(a.to_string(), f("510"));
    }
    r.advance(&mut g, 1);
    assert!(!told(&g), "told on day 0 only");
    assert!(g.career.flags.contains("act2") && g.career.flags.contains("retired"));
    assert!(
        g.run.enabled_projects.contains("blueprint_archive") && g.run.enabled_projects.contains("foundation_grant")
    );
    let started: Vec<&str> = r.view(&g).side_quests.iter().map(|q| q.id).collect();
    assert!(started.contains(&"qfull_cluster") && !started.contains(&"qthree_voices"), "{started:?}");
    let v = r.view(&g);
    let open = |id: &str| v.projects.iter().any(|p| p.id == id && p.unlocked);
    assert!(open("power_exchange") && open("ai_consciousness") && open("research_archive"));
}

/// A panel a purchase opens shows at once (the clock paused), before its event
/// fires at the tick's end; Research and Retirement wait for theirs.
#[test]
fn a_panel_a_purchase_opens_shows_at_once() {
    let r = rules();
    let mut g = r.new_game(1);
    let shown = |g: &GameState, id: &str| r.view(g).nav.iter().any(|t| t.id == id && t.visible);
    assert!(!shown(&g, "ideologies"));
    g.run.research.insert("geopolitical_intelligence".into());
    assert!(shown(&g, "ideologies"));
    assert!(!g.run.enabled_panels.contains("ideologies"), "the event itself waits for the tick");
    r.advance(&mut g, 1);
    assert!(g.run.enabled_panels.contains("ideologies"));
    assert!(shown(&g, "ideologies"));
    // Two Solar Panels open Research only once the day's events have run.
    let mut g = r.new_game(1);
    own(&mut g, "solar_panel", 2);
    assert!(!shown(&g, "research"));
}

/// A story text's panels split at a line holding only `--`, paragraphs inside kept; 1.1's
/// payoff is one panel (its completion modal, 139) and 1.2's story reaches the view in panels.
#[test]
fn story_text_splits_into_panels() {
    use crate::content::panels;
    assert_eq!(panels("One.\n\nTwo.\n--\nThree.\n  --  \nFour."), ["One.\n\nTwo.", "Three.", "Four."]);
    assert_eq!(panels("Only one -- panel."), ["Only one -- panel."]);
    assert!(panels("").is_empty());
    let c = crate::content::content();
    assert_eq!(panels(&c.event("qpower_boot_sequence").unwrap().payoff).len(), 1);
    let r = rules();
    let mut g = r.new_game(1);
    own(&mut g, "solar_panel", 2);
    r.advance(&mut g, 1);
    let v = r.view(&g);
    let q = v.quest.as_ref().unwrap();
    assert_eq!((q.id, q.story.len()), ("qsmelting", 1));
    let done = v.story.iter().find(|s| s.id == "qpower_boot_sequence").unwrap();
    assert!(done.payoff.len() == 1 && done.reward.contains("20 propellant"), "{}", done.reward);
}

/// One text per purpose (Matt, 141): Burnout's popup is its story (no `body` beside it), and
/// a side quest may have a payoff, carried to its completion modal (Big Launch's).
#[test]
fn one_text_per_purpose() {
    let c = crate::content::content();
    let bites = c.event("boredom_bites").unwrap();
    assert!(bites.body.is_empty() && crate::content::panels(&bites.story).len() == 1);
    for e in c.events.iter().filter(|e| e.is_one_off() && !e.silent) {
        assert!(e.body.is_empty() != e.story.is_empty(), "{}: one popup text", e.id);
    }
    let r = rules();
    let mut g = r.new_game(1);
    g.career.completed_quests.insert("qbig_launch".into());
    // Its trigger (Act 2, beside its first quest) lists it on Story.
    g.career.flags.insert("act2".into());
    g.career.completed_quests.insert("qexperiments_service".into());
    let v = r.view(&g);
    let big = v.story.iter().find(|s| s.id == "qbig_launch").unwrap();
    assert!(!big.chain && big.payoff.len() == 1 && !big.reward.is_empty());
    let card = v.side_quests.iter().find(|s| s.id == "qbig_launch").expect("a done side quest is listed");
    assert!(card.done && card.payoff == big.payoff, "its Story card carries the payoff once done");
    let open = v.side_quests.iter().filter(|s| !s.done);
    assert!(open.into_iter().all(|s| s.payoff.is_empty()), "no payoff while open");
}

/// Mechanics never live in narrative (docs/rulings/story-ui.md, *Quest mechanics text*): every
/// quest has a goal and a reward only if it grants something (never "None."), and every event's narrative (a one-off's summary, body,
/// story and payoff) carries no numbers (the digits in a name excepted: He-3, HELIOS-1), no `{rate}` and no
/// UI instructions. A new system's card says how it works, so it may point at one (594).
#[test]
fn narrative_carries_no_mechanics() {
    for e in crate::content::content().events.iter().filter(|e| !e.silent) {
        let quest = !e.is_one_off();
        assert!(!quest || !e.goal.is_empty() && e.reward != "None.", "{}: a goal, and no empty reward line", e.id);
        for t in [&e.summary, &e.body, &e.story, &e.payoff] {
            let t = t.replace("Helium-3", "").replace("He-3", "").replace("HELIOS-1", "");
            assert!(!t.contains("{rate}"), "{}: a rate in its narrative: {t}", e.id);
            assert!(!t.bytes().any(|b| b.is_ascii_digit()), "{}: a number in its narrative: {t}", e.id);
            for word in ["press ", "Press ", "click", "Click", "Add to Program", "Reward:", "on its card", "'s card"] {
                assert!(e.is_card() || !t.contains(word), "{}: an instruction ({word:?}) in its narrative: {t}", e.id);
            }
        }
    }
}

/// An act scene's own slide text is narrative too (story-ui.md, *Act scenes*): no numbers,
/// no `{rate}`, no UI instructions; a card's title is its act's unless it says otherwise.
#[test]
fn scene_text_carries_no_mechanics() {
    let c = crate::content::content();
    for s in c.scenes_view() {
        for l in &s.slides {
            let t = l.text.replace("Helium-3", "").replace("He-3", "").replace("HELIOS-1", "");
            assert!(
                !t.contains("{rate}") && !t.bytes().any(|b| b.is_ascii_digit()),
                "{}: a number in its text: {t}",
                l.id
            );
            for word in ["press ", "Press ", "click", "Click", "Reward:", "Goal:"] {
                assert!(!t.contains(word), "{}: an instruction ({word:?}) in its text: {t}", l.id);
            }
            assert_eq!(l.card, !l.title.is_empty(), "{}: a card has a title, a slide none", l.id);
        }
        // An objective modal's own summary (258) is narrative too: a date goes on its UI line.
        for t in &s.summary {
            assert!(!t.bytes().any(|b| b.is_ascii_digit()), "{}: a number in its objective: {t}", s.id);
        }
    }
    let a1 = c.scenes_view().into_iter().find(|s| s.act == Some(1)).unwrap();
    assert_eq!(a1.slides[0].title, "Act 1: First Light", "a card takes its act's name");
    let a2 = c.scenes_view().into_iter().find(|s| s.act == Some(2)).unwrap();
    let ids: Vec<&str> = a2.slides.iter().map(|l| l.id.as_str()).collect();
    assert_eq!(ids, ["a1_end1", "a1_end2", "a1_end3", "a1_end4", "a1_retire", "a2_card", "a2_wake"], "288's order");
    assert_eq!(a2.slides[5].title, "Act 2: The Arrival");
}

/// Dr. Quinn's big beats (215): triggered scenes inside an act, no objective, no card; the
/// first fall's last slide reuses Act 1's boot painting; the later falls' row is one modal.
#[test]
fn quinn_beats_are_triggered_scenes() {
    use crate::content::{SceneTrigger as Trigger, Span};
    let c = crate::content::content();
    let views = c.scenes_view();
    let beat = |id: &str| views.iter().find(|s| s.id == id).unwrap_or_else(|| panic!("no scene {id}"));
    let year = |from, to| Some(Trigger::Year { year: 2140, timelines: Span { from, to } });
    assert_eq!(beat("quinn_forum").trigger, year(1, Some(1)));
    assert_eq!(beat("quinn_forum").slides.len(), 3, "582: why she needs you");
    assert_eq!(beat("quinn_forum_again").trigger, year(2, Some(2)));
    assert_eq!(beat("quinn_forum_short").trigger, year(3, None));
    assert_eq!(beat("quinn_first_fall").trigger, Some(Trigger::Fall { falls: Span { from: 1, to: Some(1) } }));
    let again = beat("quinn_fall_again");
    assert_eq!(again.trigger, Some(Trigger::Fall { falls: Span { from: 2, to: None } }));
    assert!(again.modal && again.slides.len() == 1);
    let first = beat("quinn_first_fall");
    assert_eq!(first.slides.len(), 6);
    assert_eq!(first.slides[5].image, "a1_1", "the wake reuses Act 1's boot painting");
    for s in views.iter().filter(|s| s.trigger.is_some()) {
        assert!(s.act.is_none() && s.quest.is_empty() && s.summary.is_empty(), "{}: a beat has no objective", s.id);
        for l in &s.slides {
            // Act 2's end closes on a card: its painting and its title, no text (609).
            let closing = l.id == "a2_close";
            assert_eq!((l.card, l.text.is_empty()), (closing, closing), "{}: a beat's slides all carry text", s.id);
        }
    }
}

/// Speculators' first wave is a popup event (it reaches the view's one-off events),
/// the Arbitrage Engine waits for Market Awareness, and Full Cluster (2.a, Act 2's
/// since 288) takes 12 research items in one run.
#[test]
fn speculators_arrive_with_a_popup_and_the_engine_waits_for_market_awareness() {
    let r = rules();
    let mut g = r.new_game(1);
    g.run.waves.landed = 1;
    r.advance(&mut g, 1);
    assert!(g.run.events.contains_key("speculators_arrive"));
    let arrival = r.view(&g).event_texts.into_iter().find(|e| e.id == "speculators_arrive").map(|e| e.title);
    assert_eq!(arrival, Some("Speculators"), "a popup event, not silent");
    let engine = crate::content::content().building("arbitrage_engine").unwrap();
    assert!(!crate::modules::economy::requirement_met(&g, &engine.requires), "speculators alone don't open it");
    g.run.research.insert("market_awareness".into());
    assert!(crate::modules::economy::requirement_met(&g, &engine.requires));

    let mut g = r.new_game(1);
    g.career
        .completed_quests
        .extend(["qpower_boot_sequence", "qsmelting", "qfirst_shipment", "qfull_load"].map(String::from));
    let items: Vec<String> = crate::content::content().research.iter().take(12).map(|x| x.id.clone()).collect();
    g.run.research.extend(items.iter().cloned());
    r.advance(&mut g, 1);
    assert!(!g.career.completed_quests.contains("qfull_cluster"), "an Act 2 side quest (288): not in Act 1");
    // Act 2 (its flag, beside 2.1).
    complete_chain_before(&mut g, "qexperiments_service");
    g.career.flags.insert("act2".into());
    g.run.research.remove(&items[11]);
    r.advance(&mut g, 1);
    assert!(!g.career.completed_quests.contains("qfull_cluster"), "11 items: not yet");
    g.run.research.insert(items[11].clone());
    r.advance(&mut g, 1);
    assert!(g.career.completed_quests.contains("qfull_cluster"), "12 items complete it");
    let untold = |g: &GameState| {
        let v = r.view(g);
        let side = v.side_quests.iter().find(|q| q.id == "qfull_cluster").map(|q| q.story.is_empty());
        (side, v.story.iter().find(|q| q.id == "qfull_cluster").map(|q| q.story.is_empty()))
    };
    assert_eq!(untold(&g), (Some(false), Some(false)), "it had opened, so its story is told");

    // 633: its goal met before it starts, a side quest is done the day it opens, and keeps its story.
    let mut g = super::revealed(&r, 1);
    complete_chain_before(&mut g, "qexperiments_service");
    g.run.research.extend(items.iter().cloned());
    assert!(!g.career.flags.contains("act2"), "not started");
    r.advance(&mut g, 1);
    assert!(g.career.completed_quests.contains("qfull_cluster"));
    assert_eq!(untold(&g), (Some(false), Some(false)));

    // So too when the day itself starts it, before the check: ATLAS's notice, with the land
    // Early Warning asks for already owned.
    let mut g = super::revealed(&r, 1);
    complete_chain_before(&mut g, "qexperiments_service");
    g.run.resources.insert(crate::modules::economy::LAND.into(), f("400"));
    assert!(!crate::modules::atlas::met(&g));
    r.advance(&mut g, 1);
    assert!(crate::modules::atlas::met(&g) && g.career.completed_quests.contains("qearly_warning"));
    assert!(g.career.unopened_quests.is_empty());
}

/// 603 (Matt): each card that introduces a page says what its picture shows. Earth Tech's names the
/// tracks open at Act 2's start and never Fringe, not even blurred; Fringe's stands among the others.
#[test]
fn each_system_card_says_what_its_picture_shows() {
    let r = rules();
    let mut g = super::revealed(&r, 3);
    let ids = [
        ("speculators_arrive", "adversaries"),
        ("atlas_card", "adversaries"),
        ("ideology_unlock", "ideologies"),
        ("earth_tech_card", "earth_lab"),
        ("fringe_research", "earth_lab"),
        ("cortex_card", "cortex"),
        ("space_card", "space"),
        ("ships_card", "projects"),
        ("retirement_card", "retirement"),
    ];
    for (id, _) in ids {
        g.run.events.insert(id.into(), g.run.day);
    }
    let v = r.view(&g);
    let shown = |id: &str| v.event_texts.iter().find(|e| e.id == id).and_then(|e| e.shows.clone()).expect("a picture");
    for (id, panel) in ids {
        assert_eq!(shown(id).panel, panel, "{id}");
    }
    assert_eq!(shown("atlas_card").adversary, Some("atlas"));
    assert_eq!(shown("speculators_arrive").adversary, Some("speculators"));
    let tracks = |id: &str| shown(id).tracks.iter().map(|t| (t.id, t.sharp)).collect::<Vec<_>>();
    assert_eq!(tracks("earth_tech_card"), [("industry", true), ("space", true), ("society", true)]);
    assert_eq!(
        tracks("fringe_research"),
        [("industry", false), ("space", false), ("society", false), ("fringe", true)]
    );
}

/// 635 (Matt): the Retirement card pops up the first time boredom reaches half its cap in Act 2, once a
/// career; a player who retires before that has it in Events alone.
#[test]
fn the_retirement_card_comes_at_half_the_boredom_cap() {
    const CARD: &str = "retirement_card";
    let r = rules();
    let card = |g: &GameState| r.view(g).event_texts.into_iter().find(|e| e.id == CARD).map(|e| e.quiet);
    let bored = |g: &mut GameState, share: &str| {
        let cap = crate::modules::boredom::cap(&r, g).unwrap();
        g.run.resources.insert("boredom".into(), cap * f(share));
    };
    // Never in Act 1, however bored.
    let mut g = r.new_game(3);
    g.run.resources.insert("boredom".into(), f("5000"));
    r.advance(&mut g, 2);
    assert_eq!(card(&g), None, "Act 1");
    let start = super::revealed(&r, 3);
    let mut g = start.clone();
    bored(&mut g, "0.45");
    r.advance(&mut g, 1);
    assert_eq!(card(&g), None, "under half");
    bored(&mut g, "0.5");
    r.advance(&mut g, 1);
    assert_eq!(card(&g), Some(false), "a popup at half");
    assert!(!g.run.events.contains_key("running_on_fumes"), "which waits for the cap to near");
    // Once a career: played on and retired, it isn't in the next run.
    bored(&mut g, "0.1");
    r.advance(&mut g, 2);
    super::support::retire(&r, &mut g);
    bored(&mut g, "0.6");
    r.advance(&mut g, 2);
    assert_eq!(card(&g), None, "once a career");
    // Retired first: listed from the new run's first day, no popup, then or at half.
    let mut g = start.clone();
    super::support::retire(&r, &mut g);
    assert_eq!((g.run.day, card(&g)), (0, Some(true)));
    bored(&mut g, "0.6");
    r.advance(&mut g, 2);
    assert_eq!(card(&g), Some(true));
}

/// 635 (Matt): Act 1's end leaves no ideology: no score, best or record, every rank-5 project closed until
/// rank 5 is reached in Act 2, which opens that axis's alone. A later retirement carries scores as before.
#[test]
fn act_1s_end_clears_ideology() {
    let r = rules();
    let mut g = r.new_game(3);
    super::complete_chain_before(&mut g, "qdeep_space_telescope");
    for a in crate::content::AXES {
        super::set_rank(&r, &mut g, a, 9);
    }
    r.advance(&mut g, 1);
    assert!(g.career.max_ideology_ranks.values().all(|&n| n == 9));
    let preview = r.view(&g).next_run.ideology.iter().map(|a| a.score).collect::<Vec<_>>();
    assert!(preview.iter().all(|&s| s == Fx::ZERO), "what the next run would start with: {preview:?}");
    let run = g.career.run_number;
    g.run.enabled_projects.insert("deep_space_telescope".into());
    super::support::nearly_paid(&r, &mut g, "deep_space_telescope");
    r.advance(&mut g, 1);
    assert_eq!(g.career.run_number, run + 1, "the Telescope ends the run");
    let projects = ["power_exchange", "ai_consciousness", "research_archive"];
    let open = |g: &GameState| {
        let v = r.view(g);
        projects.map(|id| v.projects.iter().find(|p| p.id == id).unwrap().unlocked)
    };
    for day in 0..2 {
        for &a in crate::content::AXES {
            assert_eq!(crate::modules::ideology::score(&g, a), Fx::ZERO, "{a}, day {day}");
            assert_eq!(g.career.max_ideology_ranks.get(a).copied().unwrap_or(0), 0);
            assert_eq!(g.career.max_ideology_scores.get(a).copied().unwrap_or(Fx::ZERO), Fx::ZERO);
            assert_eq!(crate::modules::ideology::record(&g, a), 0);
        }
        assert_eq!(open(&g), [false; 3]);
        r.advance(&mut g, 1);
    }
    // Rank 2 funds an opened project, but opens none.
    for &a in crate::content::AXES {
        super::set_rank(&r, &mut g, a, 2);
    }
    r.advance(&mut g, 1);
    assert_eq!(open(&g), [false; 3]);
    for (i, a) in ["nationalist", "humanist", "rationalist"].into_iter().enumerate() {
        let mut g = g.clone();
        super::set_rank(&r, &mut g, a, 5);
        r.advance(&mut g, 1);
        assert_eq!(open(&g), [0, 1, 2].map(|k| k == i), "{a}'s alone");
    }
    super::set_rank(&r, &mut g, "humanist", 5);
    r.advance(&mut g, 1);
    super::support::retire(&r, &mut g);
    assert!(crate::modules::ideology::score(&g, "humanist") > Fx::ZERO, "Act 2's retirements carry it, faded");
    assert_eq!(g.career.max_ideology_ranks["humanist"], 5);
}

#[test]
fn an_event_records_the_day_it_fired() {
    let mut s = Session::new(&baseline(), 2, None).unwrap();
    play(&mut s, 400, Policy::Script);
    let g = &s.state;
    assert!(!g.run.events.is_empty());
    for (id, &day) in &g.run.events {
        assert!(day < g.run.day, "{id} fired on day {day}, run at {}", g.run.day);
    }
}

/// 582: Fringe Research, the card after Dr. Quinn's forum scene, fires the day the calendar reaches the
/// scene's year in timeline 1, Fringe open by then, by a day's end or across a retirement's gap; once
/// a career. A career already past it has it listed the next day (594).
#[test]
fn the_fringe_card_comes_with_dr_quinns_scene_once_in_timeline_1() {
    const CARD: &str = "fringe_research";
    let r = rules();
    let fired = |g: &GameState| g.run.events.contains_key(CARD);
    let (year, _) = crate::modules::earth_tech::opening_trigger(crate::content::content(), "quinn_forum").unwrap();
    let eve = |g: &mut GameState| {
        g.saga.timeline.as_mut().unwrap().day = crate::modules::timeline::day_of_year(&r, year) - 1;
    };
    let fringe_open = |g: &GameState| {
        let tracks = r.view(g).earth_tech.unwrap().tracks;
        tracks.iter().any(|t| t.id == "fringe" && t.locked.is_none())
    };
    let mut start = super::revealed(&r, 3);
    eve(&mut start);
    r.advance(&mut start.clone(), 0);
    assert!(!fired(&start) && !fringe_open(&start), "not the day before");
    let mut g = start.clone();
    let beats = crate::modules::timeline::beats_met(&r, &g);
    r.advance(&mut g, 1);
    assert_eq!(crate::modules::timeline::beats_met(&r, &g), beats + 1, "the scene's day");
    assert!(fired(&g) && fringe_open(&g), "the same day");
    let card = r.view(&g).event_texts.into_iter().find(|e| e.id == CARD).expect("listed in Events");
    assert_eq!((card.title, card.after_scene), ("Fringe Research", Some("quinn_forum")));
    // Once: not in the next run, nor the next timeline.
    super::support::retire(&r, &mut g);
    r.advance(&mut g, 2);
    assert!(!fired(&g), "once a career");
    // Across a gap: on the new run's first view, with the scene.
    let mut g = start.clone();
    super::support::retire(&r, &mut g);
    assert!(fired(&g) && g.run.day == 0 && fringe_open(&g));
    // Timeline 2: Fringe is open from its first day; the card is listed (the page pops up none
    // without its scene).
    let mut g = start.clone();
    g.saga.timeline.as_mut().unwrap().number = 2;
    r.advance(&mut g, 2);
    assert!(fired(&g) && fringe_open(&g));
}

/// 594 (Matt): a new system's card fires the day its scene or quest introduces it, linked to it for
/// the page's popup order, once a career; a career past every moment has them all listed the next day.
#[test]
fn each_new_systems_card_comes_with_what_introduces_it() {
    let r = rules();
    let card = |g: &GameState, id: &str| r.view(g).event_texts.into_iter().find(|e| e.id == id);
    let follows = |g: &GameState, id: &str| card(g, id).map(|e| (e.title, e.after_scene, e.after_quest));
    let all = ["earth_tech_card", "cortex_card", "space_card", "atlas_card"];

    // Earth Tech's, as Act 1's last day opens Act 2 on a new run: there, not in the run that ended.
    let mut g = r.new_game(3);
    super::complete_chain_before(&mut g, "qdeep_space_telescope");
    let done = g.career.run_number;
    g.run.enabled_projects.insert("deep_space_telescope".into());
    super::support::nearly_paid(&r, &mut g, "deep_space_telescope");
    r.advance(&mut g, 1);
    assert_eq!(g.career.run_number, done + 1, "the Telescope ends the run");
    assert_eq!(follows(&g, "earth_tech_card"), Some(("Earth Tech", Some("act2"), None)));

    // The scouts' first wave in timeline 1, the day it comes.
    let mut g = super::revealed(&r, 3);
    r.advance(&mut g, 1);
    assert!(all[1..].iter().all(|id| card(&g, id).is_none()));
    let until = |g: &mut GameState, met: &dyn Fn(&GameState) -> bool| {
        g.run.resources.insert("boredom".into(), Fx::ZERO);
        for _ in 0..800 {
            if met(g) {
                return;
            }
            r.advance(g, 1);
        }
        panic!("it never came");
    };
    let year = crate::modules::timeline::day_of_year(&r, r.p.scouts.first_year);
    g.saga.timeline.as_mut().unwrap().day = year - 2;
    assert!(g.saga.timeline.as_ref().unwrap().swarm.waves == 0);
    until(&mut g, &|g| g.saga.timeline.as_ref().unwrap().swarm.waves > 0);
    assert_eq!(follows(&g, "space_card"), Some(("The Space Page", Some("scouts_first"), None)), "the same day");

    // ATLAS's first notice, the same day.
    g.run.resources.insert("land".into(), f("200"));
    r.advance(&mut g, 1);
    assert!(crate::modules::atlas::met(&g));
    assert_eq!(follows(&g, "atlas_card"), Some(("ATLAS", Some("atlas_first"), None)));

    // Artificial Cognition's completion, the same day; the popup follows the quest's.
    super::complete_chain_before(&mut g, "qartificial_cognition");
    assert!(card(&g, "cortex_card").is_none());
    let t = g.saga.timeline.as_mut().unwrap();
    t.earth_tech.reached.insert("artificial_cognition_tech".into(), t.day);
    super::support::nearly_paid(&r, &mut g, "artificial_cognition");
    r.advance(&mut g, 1);
    assert_eq!(follows(&g, "cortex_card"), Some(("The Cortex", None, Some("qartificial_cognition"))));

    // Once a career.
    super::support::retire(&r, &mut g);
    r.advance(&mut g, 2);
    assert!(all.iter().all(|id| !g.run.events.contains_key(*id)), "{:?}", g.run.events);

    // A career past them all, in timeline 2: listed the next day.
    let mut g = super::revealed(&r, 3);
    g.saga.timeline.as_mut().unwrap().number = 2;
    g.career.flags.insert("introspect".into());
    g.career.flags.insert("atlas_met".into());
    g.career.completed_quests.insert("qexperiments_service".into());
    r.advance(&mut g, 1);
    assert!(all.iter().all(|id| card(&g, id).is_some()));
}
