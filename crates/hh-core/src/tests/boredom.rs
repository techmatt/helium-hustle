//! Boredom and ideology (129): one modifier per axis, the boredom tools (which
//! move no score, 242), the yearly escalation, refunds from the price paid, and the
//! run's boredom by source.

use super::support::{buy, own};
use super::{f, rules, set};
use crate::content::content;
use crate::modules::{boredom, economy, ideology, programs};
use crate::{Action, Fx, GameState, Rules};

/// Burnout fired, past Act 1 (288: the cap, its retirement and the escalation are Act 2's
/// on; the reveal flag alone, no calendar yet).
fn burnt(r: &Rules) -> GameState {
    let mut g = r.new_game(1);
    g.career.flags.insert(boredom::BURNOUT_FLAG.into());
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    g
}

fn run(r: &Rules, g: &mut GameState, id: &str) {
    let c = content().commands.iter().find(|c| c.id == id).unwrap();
    programs::execute(r, g, c, "program:0", "program:0:0", None);
}

#[test]
fn an_axis_modifier_is_one_point_one_to_its_rank_either_way() {
    let r = rules();
    let mut g = r.new_game(1);
    assert_eq!(ideology::modifier(&r, &g, "nationalist"), Fx::ONE);
    g.run.ideology.insert("nationalist".into(), f("120"));
    assert_eq!(ideology::rank(&r, &g, "nationalist"), 2);
    assert_eq!(ideology::modifier(&r, &g, "nationalist"), f("1.21"));
    g.run.ideology.insert("nationalist".into(), f("-100"));
    let m = ideology::modifier(&r, &g, "nationalist");
    assert!(m > Fx::ZERO && m < Fx::ONE, "below 1, never zero: {m}");
    assert_eq!(ideology::modifier_at(&r, -1), f("0.909090"));
}

#[test]
fn tagged_buildings_cost_less_with_rank_and_nothing_else_moves() {
    let r = rules();
    let mut g = r.new_game(1);
    let dome = content().building("recreation_dome").unwrap();
    let panel = content().building("solar_panel").unwrap();
    let base = economy::price(&r, &g, dome);
    let land = economy::land_price(&r, &g);
    let panel_price = economy::price(&r, &g, panel);
    assert_eq!(base["credits"], f("300"));
    g.run.ideology.insert("nationalist".into(), f("50"));
    let now = economy::price(&r, &g, dome);
    // 300 ÷ 1.1 = 272.7, rounded to whole credits after ÷m (Matt, 131).
    assert_eq!(now["credits"], f("273"));
    assert!(now["credits"] < base["credits"] && now["circuits"] < base["circuits"]);
    assert_eq!(economy::land_price(&r, &g), land, "land excluded");
    assert_eq!(economy::price(&r, &g, panel), panel_price, "an untagged building keeps its price");
    // Research no longer takes a Rationalist discount.
    let item = content().research_item("thought_experiments").unwrap();
    g.run.ideology.insert("rationalist".into(), f("475"));
    assert_eq!(crate::modules::research::price(&r, &g, item), item.cost);
}

#[test]
fn the_dome_lifts_the_cap_and_cuts_daily_by_nationalist_rank_and_its_purchase_moves_no_score() {
    let r = rules();
    let mut g = burnt(&r);
    own(&mut g, "recreation_dome", 1);
    assert_eq!(boredom::cap(&r, &g), Some(f("1100")));
    g.run.ideology.insert("nationalist".into(), f("50"));
    assert_eq!(boredom::cap(&r, &g), Some(f("1110")), "100 × 1.1");
    set(&mut g, "boredom", "10");
    let rate = boredom::rate(&r, &g);
    r.advance(&mut g, 1);
    // A small daily cut again (361, reversing 191), × the Nationalist modifier.
    assert_eq!(g.amount("boredom"), f("10") + rate - f("0.22"), "0.2 × 1.1");
    assert_eq!(g.run.boredom_sources.get("building:recreation_dome"), Some(&f("-0.22")));
    let v = r.view(&g);
    let card = v.buildings.iter().find(|b| b.id == "recreation_dome").unwrap();
    let kinds: Vec<&str> = card.lines.iter().map(|l| l.kind).collect();
    assert_eq!(kinds, ["stores"]);
    let cut = &card.effects[0].items[0];
    assert_eq!(cut.value, f("-0.22"), "the card's daily cut, its Nationalist rank in");
    // A purchase moves no score (Matt, 242: only Fund moves ideology).
    let mut g = r.new_game(1);
    g.run.research.insert("recreation_dome_blueprints".into());
    // Its circuits are past the base cap: a depot first (267).
    own(&mut g, "storage_depot", 1);
    set(&mut g, "credits", "1000");
    set(&mut g, "circuits", "100");
    g.run.ideology.insert("nationalist".into(), f("54"));
    r.apply(&mut g, &buy("recreation_dome")).unwrap();
    assert_eq!(ideology::score(&g, "nationalist"), f("54"));
}

#[test]
fn using_a_boredom_tool_leaves_every_ideology_score_unchanged() {
    // Matt, 242: only Fund moves ideology. Each axis's tool, used, leaves all three
    // scores where they were, and nothing counts as a timeline's investment.
    let r = rules();
    let mut g = burnt(&r);
    for id in ["dream_protocols", "thought_experiments", "recreation_dome_blueprints"] {
        g.run.research.insert(id.into());
    }
    for (res, n) in [
        ("boredom", "500"),
        ("energy", "100"),
        ("he3", "10"),
        ("science", "100"),
        ("credits", "5000"),
        ("circuits", "500"),
    ] {
        set(&mut g, res, n);
    }
    for (a, s) in [("nationalist", "30"), ("humanist", "-12"), ("rationalist", "7")] {
        g.run.ideology.insert(a.into(), f(s));
    }
    let before = g.run.ideology.clone();
    for id in ["dream", "theorize"] {
        let c = content().commands.iter().find(|c| c.id == id).unwrap();
        let bored = g.amount("boredom");
        let ran = programs::execute(&r, &mut g, c, "program:0", "program:0:0", None);
        assert!(matches!(ran, crate::state::LineOutcome::Ran) && g.amount("boredom") < bored, "{id} ran and relieved");
    }
    own(&mut g, "storage_depot", 1);
    r.apply(&mut g, &buy("recreation_dome")).unwrap();
    assert_eq!(g.run.ideology, before);
}

#[test]
fn the_view_lists_each_ideology_effect_in_force_and_only_what_was_seen() {
    // The Ideologies panel's effect lines (242; its columns since 423): the engine's numbers, one row each.
    let r = rules();
    let mut g = burnt(&r);
    for id in ["recreation_dome_blueprints", "dream_protocols"] {
        g.run.research.insert(id.into());
    }
    g.run.ideology.insert("nationalist".into(), f("-55"));
    super::set_rank(&r, &mut g, "humanist", 5);
    let v = r.view(&g);
    let rows: Vec<(Option<&str>, &str, Option<&str>, Fx)> =
        v.ideology_effects.iter().map(|e| (e.axis, e.kind, e.subject, e.value)).collect();
    let m5 = f("1.61051");
    let has = |axis: &str, kind: &str, subject: Option<&str>, value: Fx| {
        assert!(rows.contains(&(Some(axis), kind, subject, value)), "{axis} {kind} {subject:?} {value} in {rows:?}");
    };
    // Rank −1: m = 1.1^−1 (0.909090, floored), so the Dome costs ×(1 ÷ m), its cap ×m.
    let m = ideology::modifier_at(&r, -1);
    assert_eq!(m, f("0.90909"));
    has("nationalist", "price", Some("Recreation Dome"), Fx::ONE / m);
    has("nationalist", "cap", Some("Recreation Dome"), m);
    // Rank 5: Data Center ÷1.61051, Dream ×1.61051, and no passive below rank 10 (283).
    has("humanist", "price", Some("Data Center"), Fx::ONE / m5);
    has("humanist", "relief", Some("Dream"), m5);
    assert!(!rows.iter().any(|r| r.1 == "passive"));
    // Not seen yet: the Launch Pad's research, Theorize, the Cortex and Earth Tech.
    assert!(!rows.iter().any(|r| r.2 == Some("Launch Pad") || r.2 == Some("Theorize")));
    assert!(!rows.iter().any(|r| matches!(r.1, "insight" | "focus" | "active")));
    // Rank 0 gives nothing; no fade before Retirement opens, then it closes the list.
    assert!(!rows.iter().any(|r| r.0 == Some("rationalist")));
    assert!(!rows.iter().any(|r| r.1 == "fade"));
    g.run.enabled_panels.insert("retirement".into());
    let v = r.view(&g);
    let last = v.ideology_effects.last().unwrap();
    assert_eq!((last.kind, last.value), ("fade", r.p.ideology.half_life_days));
}

/// The Ideologies panel's effect list (`view/ideology_effects.rs`) is written by hand, so
/// a new rule reading a rank would be missing from it (242: the scouts' concern was, until
/// the review). Every rules file reading a rank or a modifier is listed here with where its
/// effect shows; a new reader fails this until it gets a Details row (or a reason here).
#[test]
fn every_rule_reading_an_ideology_rank_is_accounted_for_in_details() {
    const READERS: &[(&str, &str)] = &[
        ("achievements.rs", "none: the rank entries' conditions (their cards say the rank, 282)"),
        ("boredom.rs", "cap and relief: the Dome's boredom cap and daily cut"),
        ("career.rs", "none: records the best ranks"),
        ("cortex.rs", "insight; credits a rank: a Cortex talent's, told on its node (266)"),
        ("dream.rs", "relief: Dream"),
        ("earth_tech.rs", "focus, active (with a Theorem's per-rank part, told on the Cortex, 266)"),
        ("economy/buildings.rs", "price: tagged buildings"),
        ("events.rs", "none: quest and project conditions (their cards say the rank)"),
        ("ideology.rs", "the rules themselves"),
        ("programs/interpreter.rs", "relief and output: Theorize (its science, 499)"),
        ("research.rs", "price: tagged research (the Abstract Theorems, 361)"),
        ("scouts.rs", "concern"),
        ("speculators.rs", "none: a Cortex talent's (Patriotic cover), told on its Cortex node (266)"),
        ("timeline.rs", "none: the records' cross penalty, on the Timeline view's records strip (242)"),
    ];
    let root = std::path::PathBuf::from("src").join("modules");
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
    walk(&root, &mut paths);
    let mut readers: Vec<String> = paths
        .iter()
        .filter(|p| {
            let s = std::fs::read_to_string(p).unwrap();
            let own = p.file_name().is_some_and(|n| n == "ideology.rs");
            own || ["ideology::rank(", "ideology::major(", "ideology::modifier(", "ideology::rank_for_score("]
                .iter()
                .any(|f| s.contains(f))
        })
        .map(|p| p.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/"))
        .collect();
    readers.sort();
    let listed: Vec<String> = READERS.iter().map(|(f, _)| f.to_string()).collect();
    assert_eq!(
        readers, listed,
        "a rules file reads an ideology rank: add its Details row (view/ideology_effects.rs) and list it here"
    );
}

#[test]
fn dream_and_theorize_relieve_by_their_axis() {
    let r = rules();
    let mut g = burnt(&r);
    g.run.research.insert("dream_protocols".into());
    g.run.research.insert("thought_experiments".into());
    set(&mut g, "boredom", "100");
    set(&mut g, "energy", "100");
    set(&mut g, "he3", "10");
    set(&mut g, "science", "0");
    g.run.ideology.insert("humanist".into(), f("50"));
    run(&r, &mut g, "dream");
    assert_eq!(g.amount("boredom"), f("98.9"), "1 × 1.1 (371)");
    assert_eq!(g.amount("energy"), f("95"), "5 energy a Dream (367)");
    assert_eq!(g.amount("he3"), f("9.75"), "0.25 Helium-3 a Dream (367)");
    assert_eq!(ideology::score(&g, "humanist"), f("50"));
    g.run.ideology.insert("rationalist".into(), f("120"));
    run(&r, &mut g, "theorize");
    assert_eq!(g.amount("boredom"), f("98.658"), "0.2 × 1.21");
    assert_eq!(g.amount("science"), f("0.605"), "Theorize makes science (361): 0.5 × 1.21 (499)");
    assert_eq!(ideology::score(&g, "rationalist"), f("120"));
    assert_eq!(g.run.boredom_sources.get("command:dream"), Some(&f("-1.1")));
    assert_eq!(g.run.boredom_sources.get("command:theorize"), Some(&f("-0.242")));
    // The cards' signed figures.
    let v = r.view(&g);
    let cmd = |id: &str| v.commands.iter().find(|c| c.id == id).unwrap().boredom;
    assert_eq!(cmd("dream"), f("-1.1"));
    assert_eq!(cmd("theorize"), f("-0.242"));
    // Sell Cloud Compute's card shows its +0.5 (Matt, 191).
    assert_eq!(cmd("cloud_compute"), f("0.5"));
}

#[test]
fn growth_escalates_each_full_year_past_the_last_phase() {
    let r = rules();
    let last = *r.p.boredom.phase_days.last().unwrap();
    let e = f("1.25");
    assert_eq!(boredom::escalation(&r, e, last), Fx::ONE);
    assert_eq!(boredom::escalation(&r, e, last + 364), Fx::ONE);
    assert_eq!(boredom::escalation(&r, e, last + 365), f("1.25"));
    assert_eq!(boredom::escalation(&r, e, last + 730), f("1.5625"));
}

/// 361: each Abstract Theorems tier bought this run scales the escalation's excess over 1;
/// Class D shows once Thought Experiments is bought, each later tier once the one before is bought; a
/// tier's science price is ÷ the Rationalist modifier.
#[test]
fn abstract_theorems_tame_the_escalation_tier_by_tier() {
    let r = rules();
    let mut g = burnt(&r);
    g.career.flags.insert("retired".into());
    g.run.events.insert("research_lab_built".into(), g.run.day);
    let tiers: Vec<&str> =
        content().research.iter().filter(|x| x.category == "Abstract Theorems").map(|x| x.id.as_str()).collect();
    assert_eq!(tiers.len(), 5, "Class D, C, B, A, S (Matt, #13560: S*, S**, S*** are Act 3+'s)");
    let shown = |g: &crate::state::GameState, id: &str| {
        crate::modules::research::visible(g, content().research_item(id).unwrap())
    };
    assert!(!shown(&g, tiers[0]), "Class D waits for Thought Experiments");
    g.run.research.insert("thought_experiments".into());
    assert!(shown(&g, tiers[0]));
    assert!(!shown(&g, tiers[1]));
    let per_tier = f("0.8");
    let mut k = Fx::ONE;
    let mut growth = Fx::ONE;
    let excess = r.p.boredom.escalation_per_year - Fx::ONE;
    assert_eq!(boredom::escalation_per_year(&r, &g), f("1.25"));
    // 497 (Matt): the prices; 462: the line's hover: a tier's own change from the tiers held.
    let prices: Vec<Fx> = tiers.iter().map(|id| content().research_item(id).unwrap().cost).collect();
    assert_eq!(prices, ["1000", "2500", "6000", "15000", "40000"].map(f));
    let line = |groups: &[crate::view::effects::EffectGroup]| {
        let x = groups.iter().find(|x| x.target == "Yearly boredom escalation").expect("the escalation's line");
        assert_eq!((x.items.len(), x.items[0].label.as_str()), (1, ""));
        (x.items[0].value, x.items[0].hover.clone().unwrap())
    };
    let card =
        |g: &crate::state::GameState, id: &str| line(&r.view(g).research.iter().find(|x| x.id == id).unwrap().effects);
    let says = |now: &str, was: &str| {
        (f("-0.2"), format!("Each year after day 2,000 adds {now}% to boredom growth instead of {was}%."))
    };
    assert_eq!(card(&g, tiers[0]), says("20", "25"), "none held");
    let mut one = g.clone();
    one.run.research.insert(tiers[0].into());
    assert_eq!(card(&one, tiers[1]), says("16", "20"), "one held: from the current figure");
    assert_eq!(card(&one, tiers[0]), says("20", "25"), "a held tier's own change");
    one.run.research.insert(tiers[1].into());
    let (total, hover) = line(&r.view(&one).active_modifiers);
    assert_eq!((total, hover), (f("-0.36"), says("16", "25").1), "Stats: both tiers against none");
    for (i, id) in tiers.iter().enumerate() {
        g.run.research.insert((*id).into());
        k = k * per_tier;
        growth = growth * f("0.85");
        assert_eq!(boredom::escalation_per_year(&r, &g), Fx::ONE + excess * k, "tier {i}");
        // 367: each tier also slows every phase's growth.
        let m = crate::modifiers::modifier(&r, &g, "boredom_growth_mult");
        assert_eq!(m, growth, "tier {i}'s growth cut");
        assert!(boredom::escalation_per_year(&r, &g) > Fx::ONE, "never flat");
        if let Some(next) = tiers.get(i + 1) {
            assert!(shown(&g, next), "{next} shows once {id} is bought");
        }
    }
    // The day's escalation (and so the growth rate) uses the tamed per-year factor.
    g.run.day = 2000 + 3 * 365;
    let day = boredom::clock(&g);
    let tamed = boredom::escalation(&r, boredom::escalation_per_year(&r, &g), day);
    assert_eq!(boredom::escalation_now(&r, &g), tamed);
    assert!(tamed < boredom::escalation(&r, r.p.boredom.escalation_per_year, day));
    // Rationalist rank cuts a tier's science price.
    let d = content().research_item(tiers[0]).unwrap();
    let before = crate::modules::research::price(&r, &g, d);
    g.run.ideology.insert("rationalist".into(), f("120"));
    let m = ideology::modifier(&r, &g, "rationalist");
    assert!(m > Fx::ONE);
    assert_eq!(crate::modules::research::price(&r, &g, d), (before / m).round_whole(), "÷ m, whole units");
}

/// 361: a working Recreation Dome takes its daily cut × m(Nationalist) off boredom after the
/// day's growth, never below zero, tracked as its building's source.
#[test]
fn domes_cut_boredom_a_little_every_day() {
    let r = rules();
    let mut g = burnt(&r);
    own(&mut g, "recreation_dome", 2);
    let cut = boredom::building_relief(&r, &g);
    assert!(cut > Fx::ZERO);
    set(&mut g, "boredom", "100");
    let rate = boredom::rate(&r, &g);
    boredom::grow(&r, &mut g);
    assert_eq!(g.amount("boredom"), f("100") + rate - cut);
    assert_eq!(g.run.boredom_sources.get("building:recreation_dome"), Some(&-cut));
    g.run.ideology.insert("nationalist".into(), f("120"));
    assert_eq!(boredom::building_relief(&r, &g), cut * ideology::modifier(&r, &g, "nationalist"));
    set(&mut g, "boredom", "0");
    boredom::grow(&r, &mut g);
    assert_eq!(g.amount("boredom"), Fx::ZERO, "never below zero");
}

#[test]
fn selling_refunds_half_the_average_price_paid() {
    let r = rules();
    let mut g = r.new_game(1);
    set(&mut g, "credits", "1000");
    set(&mut g, "titanium", "100");
    let c0 = g.amount("credits");
    r.apply(&mut g, &buy("solar_panel")).unwrap();
    r.apply(&mut g, &buy("solar_panel")).unwrap();
    let paid = c0 - g.amount("credits");
    let avg = paid / Fx::from_int(2);
    let before = g.amount("credits");
    // A rank swing can't change what comes back (the panel is untagged anyway).
    r.apply(&mut g, &Action::Sell { building: "solar_panel".into() }).unwrap();
    assert_eq!(g.amount("credits") - before, avg * f("0.5"));
    let before = g.amount("credits");
    r.apply(&mut g, &Action::Sell { building: "solar_panel".into() }).unwrap();
    assert_eq!(g.amount("credits") - before, (paid - avg) * f("0.5"), "the last bought copy: the rest");
    let before = g.amount("credits");
    let h = g.run.buildings.get_mut("solar_panel").unwrap();
    (h.owned, h.active, h.free) = (2, 2, 2);
    r.apply(&mut g, &Action::Sell { building: "solar_panel".into() }).unwrap();
    assert_eq!(g.amount("credits"), before, "a free copy refunds nothing");
    assert!(g.run.paid.is_empty());
}

#[test]
fn the_runs_boredom_by_source_sums_to_its_boredom() {
    let r = rules();
    let mut g = burnt(&r);
    own(&mut g, "recreation_dome", 1);
    set(&mut g, "credits", "100000");
    set(&mut g, "energy", "1000");
    r.advance(&mut g, 400);
    let v = r.view(&g);
    let total: Fx = v.boredom.sources.iter().map(|(_, _, x)| *x).sum();
    assert_eq!(total, g.amount("boredom"));
    assert!(v.boredom.sources.iter().any(|(k, label, _)| k == "growth" && label == "Daily growth"));
    assert!(
        v.boredom.sources.iter().any(|(k, _, x)| k == "building:recreation_dome" && *x < Fx::ZERO),
        "a Dome's daily cut is its own source (361)"
    );
}

/// 309: the boredom phases raise no popup any more; Running on Fumes fires once a run, in
/// Act 2, the day boredom reaches `fumes_share` of its cap.
#[test]
fn running_on_fumes_fires_once_past_its_share_and_no_phase_popup_does() {
    let r = rules();
    let mut g = burnt(&r);
    let phase_popups = |g: &GameState| g.run.events.keys().filter(|k| k.starts_with("boredom_phase")).count();
    // Through every phase, boredom held low: nothing fires.
    for &day in &r.p.boredom.phase_days[1..] {
        g.run.day = day;
        set(&mut g, "boredom", "0");
        r.advance(&mut g, 1);
    }
    assert_eq!(g.run.boredom_phase, r.p.boredom.phase_days.len() as u32);
    assert_eq!(phase_popups(&g), 0, "no phase popup: {:?}", g.run.events);
    assert!(!g.run.events.contains_key("running_on_fumes"));
    let cap = boredom::cap(&r, &g).unwrap();
    let share = |x: &str| cap * r.p.boredom.fumes_share * f(x);
    // Well under the share (a day's growth is far smaller than the gap): still nothing.
    g.run.resources.insert("boredom".into(), share("0.9"));
    r.advance(&mut g, 1);
    assert!(!g.run.events.contains_key("running_on_fumes"));
    g.run.resources.insert("boredom".into(), share("1"));
    r.advance(&mut g, 1);
    let day = g.run.events.get("running_on_fumes").copied().expect("fires past the share");
    assert!(r.view(&g).event_texts.iter().any(|e| e.id == "running_on_fumes"), "its popup's text reaches the view");
    g.run.resources.insert("boredom".into(), share("1.1"));
    r.advance(&mut g, 3);
    assert_eq!(g.run.events.get("running_on_fumes"), Some(&day), "once a run");
    assert_eq!(phase_popups(&g), 0);
    // Once a run, not a career: a new run's events start empty, and it fires again.
    assert!(!content().event("running_on_fumes").unwrap().once);
    g.run.events.clear();
    r.advance(&mut g, 1);
    assert!(g.run.events.contains_key("running_on_fumes"));
}

/// 363: boredom that crosses `fumes_share` and reaches the cap on one day retires the run
/// that day, before Running on Fumes' popup can show: the run's record keeps the warning,
/// and the run summary shows it beside its cause. A warning seen days before isn't repeated.
#[test]
fn running_on_fumes_fired_on_the_retiring_day_shows_in_the_run_summary() {
    let r = rules();
    let mut g = burnt(&r);
    let run = g.career.run_number;
    let cap = boredom::cap(&r, &g).unwrap();
    // Just under the share: the next day's jump crosses it and reaches the cap.
    g.run.resources.insert("boredom".into(), cap * r.p.boredom.fumes_share * f("0.99"));
    r.advance(&mut g, 1);
    assert!(!g.run.events.contains_key("running_on_fumes"));
    g.run.resources.insert("boredom".into(), cap);
    r.advance(&mut g, 1);
    let last = g.career.last_run.as_ref().expect("retired");
    assert_eq!((last.run, last.forced), (run, true), "the cap retired it that day");
    assert_eq!(last.unseen, ["running_on_fumes"]);
    let v = r.view(&g);
    assert!(v.event_texts.iter().all(|e| e.id != "running_on_fumes"), "the new run never showed it");
    let shown: Vec<&str> = v.last_run_unseen.iter().map(|e| e.id).collect();
    assert_eq!(shown, ["running_on_fumes"], "the run summary shows it");
    assert_eq!(v.last_run_why, Some(content().message("forced_retirement")), "and names the cause");
    // Fired days before the cap: seen as a popup then, not repeated in the summary.
    g.run.resources.insert("boredom".into(), cap * r.p.boredom.fumes_share);
    r.advance(&mut g, 2);
    assert!(g.run.events.contains_key("running_on_fumes"));
    g.run.resources.insert("boredom".into(), cap);
    r.advance(&mut g, 1);
    let last = g.career.last_run.as_ref().unwrap();
    assert_eq!((last.run, last.unseen.len()), (run + 1, 0));
    assert!(r.view(&g).last_run_unseen.is_empty());
}

/// 363's debug scenario `fumes_jump`, played as its description says: four Domes sold at
/// once drop the cap under boredom, so Running on Fumes and the cap come on one day.
#[test]
fn the_fumes_jump_scenario_retires_with_running_on_fumes_in_its_summary() {
    let r = rules();
    let mut g = r.start(1, Some(crate::scenario::scenario("fumes_jump").unwrap()));
    let cap = boredom::cap(&r, &g).expect("Act 2: a cap");
    assert!(g.amount("boredom") < cap * r.p.boredom.fumes_share, "starts short of the share");
    let run = g.career.run_number;
    for _ in 0..4 {
        r.apply(&mut g, &Action::Sell { building: "recreation_dome".into() }).unwrap();
    }
    assert!(g.amount("boredom") >= boredom::cap(&r, &g).unwrap(), "the cap now under boredom");
    r.advance(&mut g, 1);
    let last = g.career.last_run.as_ref().expect("retired that day");
    assert_eq!(
        (last.run, last.forced, last.unseen.as_slice()),
        (run, true, ["running_on_fumes".to_string()].as_slice())
    );
    assert_eq!(r.view(&g).last_run_unseen[0].title, "Running on Fumes");
}

/// Boredom resistance (371, Matt): the career's longest run cuts boredom growth linearly, 0 at
/// an idle run's length (the base growth alone to the base cap, in closed form), the max for
/// a run lasting the whole timeline to the arrival, clamped; it cuts the daily growth and a
/// command's added boredom alike.
#[test]
fn boredom_resistance_reads_the_longest_run_linearly_and_cuts_growth_and_commands() {
    use crate::modules::career;
    let r = rules();
    let idle = career::idle_run_days(&r);
    // Walk the base growth day by day to the cap: the closed form agrees.
    let (b, mut total, mut day) = (&r.p.boredom, Fx::ZERO, 0u64);
    while total < b.base_cap {
        let i = boredom::phase(&r, day) as usize - 1;
        let mut rate = b.phase_rates[i];
        if i + 1 == b.phase_rates.len() {
            rate = rate * boredom::escalation(&r, b.escalation_per_year, day);
        }
        total += rate;
        day += 1;
    }
    assert_eq!(idle, day, "the closed form's idle run");
    let full = career::full_run_days(&r);
    let max = r.p.career.boredom_resistance_max;
    assert_eq!(career::boredom_resistance_cut(&r, 0), Fx::ZERO);
    assert_eq!(career::boredom_resistance_cut(&r, idle), Fx::ZERO);
    assert_eq!(career::boredom_resistance_cut(&r, full), max);
    assert_eq!(career::boredom_resistance_cut(&r, full * 2), max, "clamped");
    let mid = idle + (full - idle) / 2;
    assert_eq!(career::boredom_resistance_cut(&r, mid), max.mul_ratio((mid - idle) as i64, (full - idle) as i64));

    let mut g = burnt(&r);
    let cloud = content().commands.iter().find(|c| c.id == "cloud_compute").unwrap();
    let (rate0, cmd0) = (boredom::rate(&r, &g), programs::flat_boredom(&r, &g, cloud));
    g.career.best_run_days = full;
    let keep = Fx::ONE - max;
    assert_eq!(boredom::rate(&r, &g), rate0 * keep, "the daily growth");
    assert_eq!(programs::flat_boredom(&r, &g, cloud), cmd0 * keep, "a command's added boredom");
}
