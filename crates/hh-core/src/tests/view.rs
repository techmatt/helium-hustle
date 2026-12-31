//! The view: its legality flags, pads, nav tiles, the story timeline and event texts.

use super::support::{buy, own};
use super::{f, rules, set};
use crate::content::content;
use crate::{Action, Fx, GameState};

#[test]
fn the_views_can_apply_flags_agree_with_is_legal() {
    // The view answers "would it apply" with blocker functions, not by playing the
    // action on a copy; they must say what `apply` says.
    // The shared scripted game every 25 ticks (383: its own, seed 7's first 1,500 ticks, before).
    let r = &rules();
    let mut checked = [0u32; 2];
    for g in super::script_game() {
        let v = r.view(g);
        assert_eq!(v.can_buy_land, r.is_legal(g, &Action::BuyLand), "land at tick {}", g.tick);
        assert_eq!(v.can_retire, r.is_legal(g, &Action::Retire), "retire at tick {}", g.tick);
        for b in &v.buildings {
            assert_eq!(b.affordable, r.is_legal(g, &buy(b.id)), "{} at tick {}", b.id, g.tick);
            checked[0] += b.affordable as u32;
        }
        for x in &v.research {
            let legal = r.is_legal(g, &Action::Research { research: x.id.into() });
            assert_eq!(x.affordable, legal, "{} at tick {}", x.id, g.tick);
        }
        checked[1] += v.can_buy_land as u32;
    }
    assert!(checked[0] > 0 && checked[1] > 0, "the game never made a buy or Buy Land legal: {checked:?}");
}

#[test]
fn the_view_shows_pad_readiness_and_the_rate_a_cap_throws_away() {
    let r = rules();
    let mut g = r.new_game(1);
    own(&mut g, "launch_pad", 1);
    own(&mut g, "solar_panel", 3);
    // Full but short of fuel: not fueled, not ready.
    g.run.pads[0].good = Some("he3".into());
    g.run.pads[0].cargo = r.p.shipments.pad_cargo_capacity;
    set(&mut g, "propellant", "15.4");
    let p = &r.view(&g).pads[0];
    assert!(!p.fueled && !p.ready && !p.can_launch);
    // Fuel enough: ready; part loaded, it can launch but isn't ready.
    set(&mut g, "propellant", "16");
    set(&mut g, "energy", "49");
    let p = &r.view(&g).pads[0];
    assert!(p.fueled && !p.powered && !p.ready && !p.can_launch, "405: short of a launch's energy");
    assert_eq!(p.energy, r.p.shipments.energy_per_pad);
    set(&mut g, "energy", "50");
    let p = &r.view(&g).pads[0];
    assert!(p.fueled && p.powered && p.ready);
    g.run.pads[0].cargo = f("5");
    let p = &r.view(&g).pads[0];
    assert!(p.fueled && p.can_launch && !p.ready);
    // Energy at its cap: the change is 0, the rate the uncapped surplus.
    set(&mut g, "energy", "0");
    let below = r.view(&g).resources.iter().find(|x| x.id == "energy").unwrap().clone();
    let cap = below.cap.unwrap();
    set(&mut g, "energy", &cap.to_string());
    let at = r.view(&g).resources.iter().find(|x| x.id == "energy").unwrap().clone();
    assert!(at.per_day > Fx::ZERO && at.overflow == at.per_day, "solar makes a surplus: {:?}", at.per_day);
    assert_eq!(at.change_per_day, Fx::ZERO);
    assert_eq!(below.change_per_day, below.per_day, "below its cap nothing is cut");
    assert!(below.overflow == Fx::ZERO && below.unmet == Fx::ZERO);
}

#[test]
fn the_view_shows_nav_tiles_from_content_and_the_next_run() {
    let r = rules();
    let mut g = r.new_game(1);
    let shown = |g: &GameState| -> Vec<String> {
        r.view(g).nav.into_iter().filter(|t| t.visible).map(|t| t.id.to_string()).collect()
    };
    let start = shown(&g);
    assert!(start.contains(&"buildings".to_string()) && start.contains(&"story".to_string()));
    assert!(!start.contains(&"launch_pads".to_string()) && !start.contains(&"retirement".to_string()));
    g.career.owned_buildings.insert("launch_pad".into());
    g.run.enabled_panels.insert("retirement".into());
    let later = shown(&g);
    assert!(later.contains(&"launch_pads".to_string()) && later.contains(&"retirement".to_string()));
    let v = r.view(&g);
    assert_eq!(v.career.starting_credits, Fx::ZERO, "no stipend in Act 1 (536)");
    assert!(v.last_run.is_none());
}

#[test]
fn story_timeline_view_has_acts_beats_and_started_side_quests() {
    let r = rules();
    let mut g = r.new_game(1);
    let v = r.view(&g);
    // A new game: Act 1 alone, First Light active in it with more to come, no side quest started.
    assert_eq!(v.acts.iter().map(|a| (a.act, a.name)).collect::<Vec<_>>(), vec![(1, "First Light")]);
    let q = v.quest.as_ref().unwrap();
    assert_eq!((q.id, q.beat, q.act, q.more), ("qpower_boot_sequence", Some("1.1"), Some(1), true));
    assert!(v.side_quests.is_empty());
    // Act 1 has no side quest (513); at Act 2's start Big Launch (2.h) has started beside The Lunar
    // Frontier, not done, with its progress.
    let chain: Vec<_> = crate::content::content().events.iter().filter(|e| e.is_chain()).collect();
    let at = chain.iter().position(|e| e.id == "qexperiments_service").unwrap();
    for e in &chain[..at] {
        g.career.completed_quests.insert(e.id.clone());
    }
    assert!(r.view(&g).side_quests.is_empty());
    g.career.flags.insert("act2".into());
    let v = r.view(&g);
    let big = v.side_quests.iter().find(|s| s.id == "qbig_launch").unwrap();
    assert_eq!((big.parent, big.done), (Some("qexperiments_service"), false));
    assert!(big.progress.is_some());
    assert!(v.story.iter().filter(|s| s.chain).all(|s| s.act.is_some_and(|a| a <= 2) && s.beat.is_some()));
    // The whole chain: every act reached, the last quest has none after it.
    for e in &chain {
        g.career.completed_quests.insert(e.id.clone());
    }
    g.career.completed_quests.remove(&chain[chain.len() - 1].id);
    let v = r.view(&g);
    // The acts, each a band in Story.
    let names: Vec<_> = v.acts.iter().map(|a| (a.act, a.name)).collect();
    assert_eq!(names, [(1, "First Light"), (2, "The Arrival")]);
    let q = v.quest.as_ref().unwrap();
    assert_eq!((q.id, q.act, q.more, v.no_quest), ("qsilenced", Some(2), false, None));
    // 609: the last quest done, no quest is active and the view says the story is told.
    g.career.completed_quests.insert("qsilenced".into());
    let v = r.view(&g);
    assert!(v.quest.is_none() && v.no_quest == Some("story_over"));
    // The Base Runs Itself done and no timeline ended: none is open until the fall (602).
    for q in ["qearths_armada", "qfirst_encounter", "qsilenced"] {
        g.career.completed_quests.remove(q);
    }
    assert_eq!(r.view(&g).no_quest, None, "no calendar yet");
    let mut g = super::revealed(&r, 7);
    for q in crate::content::content().events.iter().filter(|e| e.is_chain()).take_while(|e| e.id != "qearths_armada") {
        g.career.completed_quests.insert(q.id.clone());
    }
    let v = r.view(&g);
    assert!(v.quest.is_none() && v.no_quest == Some("swarm_coming"));
    super::reach_arrival(&r, &mut g);
    let v = r.view(&g);
    assert_eq!((v.quest.unwrap().id, v.no_quest), ("qearths_armada", None), "the fall opens Busy Skies");
}

#[test]
fn the_view_fills_every_text_placeholder() {
    // Every event fired: no `{name}` left in any text the view hands out.
    let r = rules();
    let mut g = r.new_game(1);
    for e in &crate::content::content().events {
        if e.is_chain() {
            g.career.completed_quests.insert(e.id.clone());
        } else {
            g.run.events.insert(e.id.clone(), 0);
        }
    }
    let v = r.view(&g);
    let placeholder = |t: &str| {
        t.split('{').skip(1).any(|rest| {
            rest.split('}')
                .next()
                .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_lowercase() || c == '_'))
        })
    };
    for s in v.event_texts.iter().chain(&v.story) {
        assert!(
            !placeholder(s.body)
                && !placeholder(s.effect)
                && !placeholder(s.title)
                && !placeholder(s.summary)
                && !placeholder(s.goal)
                && !placeholder(s.reward),
            "{}: {}",
            s.id,
            s.body
        );
    }
    for c in &v.commands {
        assert!(!placeholder(&c.description), "{}: {}", c.id, c.description);
    }
    let crate::view::Shown::Built(a) = &v.achievements else { panic!("built") };
    for row in &a.rows {
        assert!(!placeholder(&row.reward), "{}: {}", row.id, row.reward);
    }
}

#[test]
fn story_lists_events_by_the_day_they_fired() {
    // Content order is propellant_discovery before running_on_fumes; fired the other way
    // round, Story lists them the other way round (oldest first: the UI shows newest first).
    let r = rules();
    let mut g = r.new_game(1);
    g.run.events.insert("running_on_fumes".into(), 3);
    g.run.events.insert("propellant_discovery".into(), 40);
    let v = r.view(&g);
    let ids: Vec<&str> = v.event_texts.iter().map(|s| s.id).collect();
    assert_eq!(ids, ["running_on_fumes", "propellant_discovery"]);
    // A same-day pair keeps content order.
    g.run.events.insert("propellant_discovery".into(), 3);
    let v = r.view(&g);
    let ids: Vec<&str> = v.event_texts.iter().map(|s| s.id).collect();
    assert_eq!(ids, ["propellant_discovery", "running_on_fumes"]);
}

/// (535) Stats' Runs compared: a timeline's best and total figures, Sandbox runs in the total
/// alone, and nothing of an ended timeline's but the career's longest run.
#[test]
fn the_timelines_runs_are_compared_and_start_again_after_a_fall() {
    use crate::action::Cheat;
    let r = rules();
    let mut g = super::revealed(&r, 7);
    let ended =
        |g: &GameState| g.saga.timeline.as_ref().unwrap().chronicle.runs.iter().filter(|m| m.end.is_some()).count();
    let before = r.view(&g).timeline_runs.total.clone();
    assert!(r.view(&g).timeline_runs.best.is_none(), "no run of the calendar has ended");
    let play = |g: &mut GameState, days: u64, research: u32, buildings: u32| {
        for _ in 0..days {
            g.run.resources.insert("boredom".into(), Fx::ZERO);
            r.advance(g, 1);
        }
        for _ in 0..research {
            g.run.stats.research_completed += 1;
            g.note("research", "basic_blueprints");
        }
        g.run.stats.buildings_built = buildings;
        g.run.enabled_panels.insert("retirement".into());
        r.apply(g, &Action::Retire).unwrap();
    };
    play(&mut g, 30, 3, 5);
    play(&mut g, 50, 2, 9);
    let runs = r.view(&g).timeline_runs.clone().into_inner();
    let best = runs.best.unwrap();
    assert_eq!((best.days, best.research_completed, best.buildings_built), (50, 3, 9), "each from its own best run");
    assert_eq!(runs.total.days, before.days + 80);
    assert_eq!(runs.total.research_completed, before.research_completed + 5);
    // A run with a Sandbox day sets no best.
    r.apply(&mut g, &Action::Cheat { cheat: Cheat::Sandbox { on: true } }).unwrap();
    r.advance(&mut g, 200);
    r.apply(&mut g, &Action::Cheat { cheat: Cheat::Sandbox { on: false } }).unwrap();
    let n = ended(&g);
    play(&mut g, 3, 9, 99);
    assert_eq!(ended(&g), n + 1);
    let runs = r.view(&g).timeline_runs.clone().into_inner();
    let best = runs.best.unwrap();
    assert_eq!((best.days, best.research_completed, best.buildings_built), (50, 3, 9));
    assert_eq!(runs.total.days, before.days + 283);
    // Runs boredom ends count, one begun inside the day the last ended too.
    for played in [60, 70] {
        let run = g.career.run_number;
        r.advance(&mut g, played);
        let cap = crate::modules::boredom::cap(&r, &g).unwrap();
        while g.career.run_number == run {
            g.run.resources.insert("boredom".into(), cap);
            r.advance(&mut g, 1);
        }
        let days = g.career.last_run.as_ref().unwrap().days;
        assert!(days >= played, "played on to {played} days");
        assert_eq!(r.view(&g).timeline_runs.best.as_ref().unwrap().days, days, "a forced retirement's run counts");
    }
    // The fall: the next timeline has no best and only its own run in the total.
    super::reach_arrival(&r, &mut g);
    assert_eq!(g.saga.ended, 1);
    let v = r.view(&g);
    assert!(v.timeline_runs.best.is_none());
    assert_eq!(v.timeline_runs.total.days, g.run.day);
    assert!(v.career.best_run_days >= 50, "the longest run is the career's");
}

/// (535) Stats' Active modifiers name a source without saying its effect again.
#[test]
fn an_unnamed_talent_goes_by_its_branch_beside_its_effect() {
    use crate::modifiers::Source;
    let c = &crate::content::content().cortex;
    for n in &c.nodes {
        let ids: Vec<String> = if n.parts.is_empty() {
            vec![n.id.clone()]
        } else {
            (0..n.parts.len()).map(|k| format!("{}#{k}", n.id)).collect()
        };
        for id in ids {
            let id: &'static str = Box::leak(id.into_boxed_str());
            let named = crate::modules::cortex::unnamed_branch(id).is_none();
            let (long, short) = (Source::Cortex(id).label(), Source::Cortex(id).short_label());
            assert_eq!(named, long == short, "{id}: {short}");
            assert!(named || short.ends_with(" talent (Cortex)"), "{id}: {short}");
        }
    }
    assert_eq!(Source::Cortex("serenity-dream").short_label(), "Serenity talent (Cortex)");
    // An upgrade or research named by its percent, by its track or group.
    assert_eq!(Source::EarthTech("building_energy_cut").short_label(), "Industry track upgrade");
    assert_eq!(Source::EarthTech("heavy_lift").short_label(), "Heavy Lift");
    assert_eq!(Source::Research("dream_amplifier").short_label(), "Self-Maintenance research");
}

/// The full view with every `Shown` field set to `Skipped`: what the sim players' view
/// should equal.
fn skip_shown(v: &mut crate::view::View) {
    use crate::view::Shown;
    v.land_math = Shown::Skipped("land_math");
    for m in &mut v.markets {
        m.pay = Shown::Skipped("pay");
    }
    for c in &mut v.commands {
        c.pays = Shown::Skipped("pays");
        c.science_math = Shown::Skipped("science_math");
        c.promote_math = Shown::Skipped("promote_math");
        // Fund's, Promote's and Load Pads' figures stay their placeholders in the sim players' view.
        let text = &content().command(c.id).unwrap().description;
        if text.contains("{gain}") || text.contains("{load}") {
            c.description = text.as_str().into();
        }
    }
    v.next_run = Shown::Skipped("next_run");
    v.timeline_runs = Shown::Skipped("timeline_runs");
    v.kept_research = Shown::Skipped("kept_research");
    v.verbs = Shown::Skipped("verbs");
    v.library_order = Shown::Skipped("library_order");
    v.variable_types = Shown::Skipped("variable_types");
    v.story = Shown::Skipped("story");
    v.event_texts = Shown::Skipped("event_texts");
    v.project_done = Shown::Skipped("project_done");
    v.live_rewards = Shown::Skipped("live_rewards");
    v.achievements = Shown::Skipped("achievements");
    v.speculators = Shown::Skipped("speculators");
    v.modifiers = Shown::Skipped("modifiers");
    v.active_modifiers = Shown::Skipped("active_modifiers");
    v.ideology_effects = Shown::Skipped("ideology_effects");
    v.ideology_funding = Shown::Skipped("ideology_funding");
    v.nav = Shown::Skipped("nav");
    v.help = Shown::Skipped("help");
    v.pad_math = Shown::Skipped("pad_math");
    v.activity = Shown::Skipped("activity");
    v.breakdown = Shown::Skipped("breakdown");
    v.names = Shown::Skipped("names");
    v.swarm = Shown::Skipped("swarm");
    v.saga.timeline = Shown::Skipped("saga.timeline");
    v.saga.records = Shown::Skipped("saga.records");
    v.saga.last_end = Shown::Skipped("saga.last_end");
    v.saga.history = Shown::Skipped("saga.history");
    v.saga.pins = Shown::Skipped("saga.pins");
    v.saga.chart_now = Shown::Skipped("saga.chart_now");
    v.saga.record_hints = Shown::Skipped("saga.record_hints");
    for b in &mut v.buildings {
        b.cost_math = Shown::Skipped("cost_math");
        b.lines = Shown::Skipped("lines");
        b.effects = Shown::Skipped("effects");
        b.sell_blocked = Shown::Skipped("sell_blocked");
        b.effectiveness_note = Shown::Skipped("effectiveness_note");
    }
    for p in &mut v.programs {
        p.says = Shown::Skipped("programs.says");
        if let Some(s) = p.status.as_mut() {
            s.tip = Shown::Skipped("programs.status.tip");
        }
    }
    for p in &mut v.projects {
        p.ship = Shown::Skipped("ship");
        p.unlock_text = Shown::Skipped("unlock_text");
        p.fund_text = Shown::Skipped("fund_text");
        p.effects = Shown::Skipped("effects");
        p.max_factors = Shown::Skipped("max_factors");
        p.actual_rates = Shown::Skipped("actual_rates");
        p.short_percents = Shown::Skipped("short_percents");
        p.excess_rates = Shown::Skipped("excess_rates");
        p.days_to_done = Shown::Skipped("days_to_done");
        p.starved = Shown::Skipped("starved");
        p.funded = Shown::Skipped("funded");
    }
    for x in &mut v.research {
        x.effects = Shown::Skipped("effects");
    }
    for c in &mut v.commands {
        c.boredom_math = Shown::Skipped("boredom_math");
        c.flow_math = Shown::Skipped("flow_math");
    }
    for x in &mut v.readings {
        x.label = Shown::Skipped("label");
        x.value = Shown::Skipped("value");
        x.item = Shown::Skipped("item");
    }
    if let Some(et) = v.earth_tech.as_mut() {
        for u in et.tracks.iter_mut().flat_map(|t| t.upgrades.iter_mut()) {
            u.effects = Shown::Skipped("effects");
            u.addon_effects = Shown::Skipped("addon_effects");
            for p in &mut u.parts {
                p.effects = Shown::Skipped("effects");
            }
        }
    }
    if let Some(c) = v.cortex.as_mut() {
        c.talents = Shown::Skipped("talents");
        for n in &mut c.nodes {
            n.remove_blocked = Shown::Skipped("remove_blocked");
            let parts = n.parts.iter_mut().filter_map(|p| p.effect.as_mut());
            for e in n.effect.iter_mut().chain(parts) {
                e.lines = Shown::Skipped("lines");
            }
        }
        for e in c.theorems.iter_mut().filter_map(|t| t.effect.as_mut()) {
            e.lines = Shown::Skipped("lines");
        }
    }
}

/// The sim players' view (`Rules::agent_view`) is the full view without its `Shown` fields:
/// every other field the same, and a left-out one fails loudly when read or serialized.
#[test]
fn the_sim_players_view_is_the_full_view_without_what_they_never_read() {
    let s = super::golden_session();
    let (r, g) = (&s.rules, &s.state);
    let a = r.agent_view(g);
    let mut v = r.view(g);
    assert!(v.earth_tech.is_none() && v.cortex.is_none(), "an Act 1 game: no Earth Tech or Cortex lines");
    skip_shown(&mut v);
    assert_eq!(format!("{a:?}"), format!("{v:?}"));
    let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| a.next_run.best_run_days));
    assert!(read.is_err(), "reading a left-out field panics");
    let e = serde_json::to_string(&a).unwrap_err().to_string();
    // The first left out in field order.
    assert!(e.contains("view.saga.timeline: left out"), "{e}");
    assert!(serde_json::to_string(&r.view(g)).is_ok());
}

/// (394) `Rules::agent_view_no_peek` is the sim players' view but for the resources' rates
/// (the last played day's, from the state) and `retires_next`; in Act 1, with no Earth Tech.
#[test]
fn the_view_without_a_peek_differs_only_in_its_rates() {
    let s = super::golden_session();
    let (r, g) = (&s.rules, &s.state);
    let mut a = r.agent_view(g);
    let b = r.agent_view_no_peek(g);
    assert!(a.earth_tech.is_none(), "an Act 1 game");
    for (x, y) in a.resources.iter().zip(&b.resources) {
        assert_eq!((x.id, x.amount, x.cap, x.visible, x.known), (y.id, y.amount, y.cap, y.visible, y.known));
        assert_eq!(y.per_day, g.run.day_net.get(y.id).copied().unwrap_or(Fx::ZERO), "{}", y.id);
    }
    assert!(b.resources.iter().any(|x| x.change_per_day != Fx::ZERO), "some stock moved the day before");
    a.resources = b.resources.clone();
    a.retires_next = false;
    assert_eq!(format!("{a:?}"), format!("{b:?}"));
}

/// The same in Act 2, where the Earth Tech and Cortex views and their `Shown` fields are
/// built: the Cortex open and an Earth Tech row reached.
#[test]
fn the_sim_players_view_is_the_full_view_without_what_they_never_read_in_act_2() {
    let r = rules();
    let mut g = super::with_tech(&r, &["artificial_cognition_tech"]);
    g.career.flags.insert(crate::modules::cortex::UNLOCK_FLAG.into());
    r.advance(&mut g, 1);
    let a = r.agent_view(&g);
    let mut v = r.view(&g);
    let et = v.earth_tech.as_ref().expect("Act 2: Earth Tech");
    assert!(et.tracks.iter().flat_map(|t| &t.upgrades).any(|u| u.reached), "a row reached");
    assert!(v.cortex.is_some(), "the Cortex open");
    skip_shown(&mut v);
    assert_eq!(format!("{a:?}"), format!("{v:?}"));
}

#[test]
fn building_lines_show_lasting_modifiers_with_their_math() {
    let r = rules();
    let mut g = r.new_game(1);
    let line = |g: &GameState, b: &str, kind: &str, res: &str| {
        let v = r.view(g);
        let card = v.building(b).unwrap();
        card.lines.iter().find(|l| l.kind == kind && l.resource == res).map(|l| l.math.clone()).unwrap()
    };
    // Unmodified: the content rate, no factors.
    let dig = line(&g, "excavator", "produces", "regolith");
    assert_eq!((dig.base, dig.value), (f("2"), f("2")));
    assert!(dig.factors.is_empty());
    // Regolith Processing: Excavators dig 50% more, and touches nothing it doesn't name.
    g.run.research.insert("regolith_processing".into());
    let dig = line(&g, "excavator", "produces", "regolith");
    assert_eq!((dig.base, dig.value), (f("2"), f("3")));
    assert_eq!(dig.factors.len(), 1);
    assert_eq!((dig.factors[0].label.as_str(), dig.factors[0].value), ("Regolith Processing", f("1.5")));
    let smelt = line(&g, "smelter", "upkeep", "regolith");
    assert_eq!((smelt.value, smelt.factors.len()), (f("2"), 0));
    let ice = line(&g, "ice_extractor", "produces", "ice");
    assert_eq!((ice.value, ice.factors.len()), (f("1"), 0));
    let upkeep = line(&g, "excavator", "upkeep", "energy");
    assert_eq!((upkeep.value, upkeep.factors.len()), (f("1"), 0));
    // The card's number is the one the sim makes: one Excavator digs 3 that day.
    own(&mut g, "excavator", 1);
    own(&mut g, "solar_panel", 3);
    r.advance(&mut g, 1);
    assert_eq!(g.run.today.flows["regolith"]["building:excavator"].produced, f("3"));
}

/// 386 (Matt, Dec 16): with Rich Fuel Mix researched a Fuel Cell Array's card reads 22.5
/// energy for 1.5 propellant, and the day makes and burns that.
#[test]
fn rich_fuel_mix_makes_a_fuel_cell_make_and_burn_half_again() {
    let r = rules();
    let mut g = r.new_game(1);
    let line = |g: &GameState, kind: &str, res: &str| {
        let v = r.view(g);
        let card = v.building("fuel_cell").unwrap();
        card.lines.iter().find(|l| l.kind == kind && l.resource == res).map(|l| l.math.clone()).unwrap()
    };
    assert_eq!((line(&g, "produces", "energy").value, line(&g, "upkeep", "propellant").value), (f("15"), f("1")));
    g.run.research.insert("rich_fuel_mix".into());
    let (made, burned) = (line(&g, "produces", "energy"), line(&g, "upkeep", "propellant"));
    assert_eq!((made.base, made.value), (f("15"), f("22.5")));
    assert_eq!((burned.base, burned.value), (f("1"), f("1.5")));
    assert_eq!((made.factors[0].label.as_str(), made.factors[0].value), ("Rich Fuel Mix", f("1.5")));
    assert_eq!(burned.factors.len(), 1);
    // The day's numbers are the card's.
    g.run.buildings.insert("fuel_cell".into(), crate::state::Holding::starting(1));
    g.run.resources.insert("propellant".into(), f("100"));
    g.run.resources.insert("energy".into(), Fx::ZERO);
    r.advance(&mut g, 1);
    let flow = |res: &str| g.run.today.flows[res]["building:fuel_cell"];
    assert_eq!((flow("energy").produced, flow("propellant").consumed), (f("22.5"), f("1.5")));
}

/// Panel Efficiency (195): each Solar Panel makes 1 more energy, on the card (a `+` factor)
/// and in the day.
#[test]
fn panel_efficiency_adds_one_energy_per_panel() {
    let r = rules();
    let mut g = r.new_game(1);
    let sun = |g: &GameState| {
        let v = r.view(g);
        let card = v.building("solar_panel").unwrap();
        card.lines.iter().find(|l| l.kind == "produces" && l.resource == "energy").map(|l| l.math.clone()).unwrap()
    };
    let before = sun(&g);
    assert_eq!((before.base, before.value, before.factors.len()), (f("7"), f("7"), 0));
    g.run.research.insert("panel_efficiency".into());
    let after = sun(&g);
    assert_eq!((after.base, after.value), (f("7"), f("8")));
    assert_eq!(after.factors.len(), 1);
    let fac = &after.factors[0];
    assert_eq!((fac.label.as_str(), fac.value, fac.add), ("Panel Efficiency", f("1"), true));
    // Nothing else moves, and the day makes what the card says.
    let dig = r.view(&g);
    assert!(dig.building("excavator").unwrap().lines.iter().all(|l| l.math.factors.is_empty()));
    let n = i64::from(g.active("solar_panel"));
    r.advance(&mut g, 1);
    assert_eq!(g.run.today.flows["energy"]["building:solar_panel"].produced, f("8").mul_int(n));
}

#[test]
fn a_price_shows_its_per_copy_scaling() {
    let r = rules();
    let mut g = r.new_game(1);
    let v = r.view(&g);
    assert!(v.building("excavator").unwrap().cost_math["credits"].factors.is_empty());
    own(&mut g, "excavator", 2);
    let v = r.view(&g);
    let card = v.building("excavator").unwrap();
    let m = &card.cost_math["credits"];
    assert_eq!(m.base, f("35"));
    assert_eq!(m.value, card.cost["credits"]);
    assert_eq!(m.factors.len(), 1);
    assert_eq!(m.factors[0].value, f("2.25"));
    assert_eq!(m.factors[0].label, "×1.5 per copy, 2 counted");
}
