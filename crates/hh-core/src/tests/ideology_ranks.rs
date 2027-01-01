//! What an ideology rank does (515, Matt): each axis's outputs, its boredom tool, the Humanist
//! land price and the Rationalist's Earth Tech, all linear in the rank and gentler as losses; and
//! the Mining Charter's land. The gap's research: `earth_tech.rs`.

use super::support::{nearly_paid, own};
use super::{f, revealed, rules, set, set_rank};
use crate::content::{content, AXES};
use crate::modules::{economy, ideology, programs, projects};
use crate::{Action, Fx, GameState, Rules};

/// A day's gross output of `res` by source, with everything a building needs in stock.
fn made(r: &Rules, g: &GameState, res: &str, by: &str) -> Fx {
    let mut g = g.clone();
    for x in ["regolith", "ice", "energy", "circuits"] {
        set(&mut g, x, "40");
    }
    r.advance(&mut g, 1);
    g.run.today.flows[res][by].produced
}

/// Rationalist 5, the others −3: the state the page is read in.
fn five_and_threes(r: &Rules) -> GameState {
    let mut g = revealed(r, 3);
    for id in ["thought_experiments", "dream_protocols", "recreation_dome_blueprints", "propellant_synthesis"] {
        g.run.research.insert(id.into());
    }
    g.career.flags.insert(crate::modules::cortex::UNLOCK_FLAG.into());
    for b in ["smelter", "refinery", "fabricator", "electrolysis", "research_lab", "recreation_dome"] {
        own(&mut g, b, 1);
    }
    set_rank(r, &mut g, "rationalist", 5);
    set_rank(r, &mut g, "nationalist", -3);
    set_rank(r, &mut g, "humanist", -3);
    g
}

#[test]
fn the_page_reads_every_effect_with_its_own_number() {
    let r = rules();
    let g = five_and_threes(&r);
    let v = r.view(&g);
    let rows: Vec<(&str, &str, &str, String)> = v
        .ideology_effects
        .iter()
        .filter_map(|e| Some((e.axis?, e.kind, e.subject.as_deref().unwrap_or(""), e.value.to_string())))
        .collect();
    let rows: Vec<_> = rows.iter().map(|(a, k, s, v)| (*a, *k, *s, v.as_str())).collect();
    assert_eq!(
        rows,
        [
            ("nationalist", "output", "Titanium and Propellant", "0.955000"),
            ("nationalist", "dome", "Recreation Dome", "0.850000"),
            ("humanist", "output", "Helium-3 and Insight", "0.955000"),
            ("humanist", "relief", "Dream", "0.925000"),
            ("rationalist", "output", "Circuit Boards and Science", "1.150000"),
            ("rationalist", "research", "", "2.500000"),
            ("rationalist", "science", "Theorize", "1.500000"),
        ]
    );
}

/// 522 (Matt): each boredom tool's line gives what one Dome, Dream or Theorize really does now, at
/// any rank, with the math that makes it, once the career has unlocked the tool, whether or not
/// this run has.
#[test]
fn each_boredom_tools_line_gives_its_amount_now_once_the_career_has_unlocked_it() {
    let r = rules();
    let mut g = revealed(&r, 3);
    let amounts = |g: &GameState| -> Vec<(&str, Vec<Fx>)> {
        let v = r.view(g);
        let of = |e: &crate::view::IdeologyEffect| (e.kind, e.math.iter().map(|m| m.value).collect());
        v.ideology_effects.iter().filter(|e| !e.math.is_empty()).map(of).collect()
    };
    assert_eq!(amounts(&g), [], "never unlocked: unshown");
    g.career.unlocked.buildings.insert("recreation_dome".into());
    g.career.unlocked.commands.extend(["dream".to_string(), "theorize".to_string()]);
    let dome = content().building("recreation_dome").unwrap();
    assert!(!economy::unlocked(&g, dome) && !programs::unlocked(&g, content().command("theorize").unwrap()));
    for (rank, cap, cut, relief, science) in [
        (0, "100", "0.2", "1", "0.5"),
        (5, "150", "0.3", "1.25", "0.8625"),
        (9, "190", "0.38", "1.45", "1.2065"),
        (-4, "80", "0.16", "0.9", "0.376"),
        (-8, "60", "0.12", "0.8", "0.264"),
        (-20, "20", "0.04", "0.5", "0.07"),
    ] {
        for a in AXES {
            set_rank(&r, &mut g, a, rank);
        }
        let want = [("dome", vec![f(cap), f(cut)]), ("relief", vec![-f(relief)]), ("science", vec![f(science)])];
        assert_eq!(amounts(&g), want, "rank {rank}");
        // The rules' own numbers: a Dome working, a Dream, a Theorize.
        let mut h = g.clone();
        let (was, relieved) =
            (crate::modules::boredom::cap_value(&r, &h), crate::modules::boredom::building_relief(&r, &h));
        own(&mut h, "recreation_dome", 1);
        assert_eq!(crate::modules::boredom::cap_value(&r, &h) - was, f(cap));
        assert_eq!(crate::modules::boredom::building_relief(&r, &h) - relieved, f(cut));
        assert_eq!(crate::modules::dream::relief(&r, &h), f(relief));
        let theorize = content().command("theorize").unwrap();
        assert_eq!(programs::flows(&r, &h, theorize).1["science"], f(science));
        assert_eq!(programs::flat_boredom(&r, &h, theorize), f("-0.2"), "the same at every rank");
    }
}

/// A resource's breakdown names the rank behind its output, and none for a resource of no axis.
#[test]
fn a_breakdown_names_the_rank_behind_an_output() {
    let r = rules();
    let mut g = five_and_threes(&r);
    let row = |g: &GameState, res: &str| {
        let b = r.view(g).breakdown.into_iter().find(|b| b.resource == res).unwrap();
        b.rank.map(|x| (x.label, x.value))
    };
    for res in ["circuits", "titanium", "credits"] {
        let flow = crate::state::Flow { produced: f("2"), ..Default::default() };
        g.run.today.flows.entry(res.into()).or_default().insert("building:smelter".into(), flow);
    }
    assert_eq!(row(&g, "circuits"), Some(("Rationalist rank 5".to_string(), f("1.15"))));
    assert_eq!(row(&g, "titanium"), Some(("Nationalist rank −3".to_string(), f("0.955"))));
    assert_eq!(row(&g, "credits"), None);
    // 516: none over a row the rank didn't move: a purchase, a grant, the Cortex's flat Insight.
    let from = |res: &str, source: &str| {
        let mut g = g.clone();
        let flow = crate::state::Flow { produced: f("2"), ..Default::default() };
        g.run.today.flows.insert(res.into(), [(source.to_string(), flow)].into());
        row(&g, res).is_some()
    };
    assert!(!from("circuits", "events") && !from("insight", "cortex"));
    assert!(from("science", "cortex") && from("science", "project:research_archive"));
    // A program's part by its lines: one swapped since then keeps the note; a locked maker is none.
    for (text, res, ranked) in [
        ("buy titanium", "titanium", false),
        ("buy GOOD", "titanium", false),
        ("introspect", "insight", true),
        ("idle", "science", true),
        ("buy science\ntheorize", "science", false),
    ] {
        let mut g = g.clone();
        let ice = crate::state::VarValue::Named(crate::state::Named::Resource("ice".into()));
        super::support::var(&r, &mut g, "GOOD", ice);
        g.run.programs[0].entries = crate::program_text::parse(&r, &g, text).entries;
        let flow = crate::state::Flow { produced: f("2"), ..Default::default() };
        g.run.today.flows.insert(res.into(), [("program:0".to_string(), flow)].into());
        g.run.research.remove("thought_experiments");
        assert_eq!(row(&g, res).is_some(), ranked, "{text}");
    }
    g.run.ideology.clear();
    assert_eq!(row(&g, "circuits"), None);
}

#[test]
fn outputs_move_with_the_rank_where_they_are_made_and_no_price_does() {
    let r = rules();
    let g = five_and_threes(&r);
    let mut flat = g.clone();
    flat.run.ideology.clear();
    for (res, by, m) in [
        ("titanium", "building:smelter", "0.955"),
        ("propellant", "building:electrolysis", "0.955"),
        ("he3", "building:refinery", "0.955"),
        ("circuits", "building:fabricator", "1.15"),
        ("science", "building:research_lab", "1.15"),
    ] {
        assert_eq!(made(&r, &g, res, by), made(&r, &flat, res, by) * f(m), "{by}");
    }
    // A project's daily make and a command's take it too (486, 499).
    let mut h = g.clone();
    h.career.projects.completions.insert("research_archive".into(), 1);
    assert_eq!(made(&r, &h, "science", "project:research_archive"), f("2") * f("1.15"));
    let makes = |g: &GameState, id: &str| programs::flows(&r, g, content().command(id).unwrap()).1;
    assert_eq!(makes(&g, "introspect")["insight"], makes(&flat, "introspect")["insight"] * f("0.955"));
    assert_eq!(makes(&g, "theorize")["science"], f("0.8625"), "0.5 × 1.5 as a boredom tool × 1.15 (522)");
    // Nothing bought does, and Energy, Credits, Regolith and Ice are no axis's.
    for c in content().commands.iter().filter(|c| c.buys()) {
        assert_eq!(makes(&g, &c.id), makes(&flat, &c.id), "{}", c.id);
    }
    for res in ["energy", "credits", "regolith", "ice"] {
        assert_eq!(ideology::output_factor(&r, &g, res), Fx::ONE, "{res}");
    }
    // The shown math of a building's line names the ranks.
    let v = r.view(&g);
    let line = v.building("smelter").unwrap().lines.iter().find(|l| l.resource == "titanium").unwrap();
    assert!(line.math.factors.iter().any(|x| x.label.contains("Nationalist") && x.value == f("0.955")), "{line:?}");
    // No building's or research's price moves with any rank.
    for b in &content().buildings {
        assert_eq!(economy::price(&r, &g, b), economy::price(&r, &flat, b), "{}", b.id);
    }
    for x in &content().research {
        let price = |g: &GameState| crate::modules::research::price(&r, g, x);
        assert_eq!(price(&g), price(&flat), "{}", x.id);
    }
}

#[test]
fn a_rank_is_linear_a_loss_is_half_a_gain_and_a_tool_keeps_a_fifth() {
    let r = rules();
    let output = |rank: i64| ideology::output_factor_at(&r, rank);
    assert_eq!([0, 10, -10, -30].map(output), ["1", "1.3", "0.85", "0.55"].map(f));
    assert_eq!(output(-1000), Fx::ZERO, "never below nothing");
    // 652 (Matt): each tool has its own gain a rank, Dream's half the others'.
    let ranks = [0, 9, 10, -8, -10, -16, -30, -32, -40];
    for (axis, factors) in [
        ("nationalist", ["1", "1.9", "2", "0.6", "0.5", "0.2", "0.2", "0.2", "0.2"]),
        ("humanist", ["1", "1.45", "1.5", "0.8", "0.75", "0.6", "0.25", "0.2", "0.2"]),
        ("rationalist", ["1", "1.9", "2", "0.6", "0.5", "0.2", "0.2", "0.2", "0.2"]),
    ] {
        assert_eq!(ranks.map(|n| ideology::tool_factor_at(&r, axis, n)), factors.map(f), "{axis}");
    }
    // Every axis has outputs and a tool.
    let c = content();
    for a in AXES {
        let of = |x: &Option<String>| x.as_deref() == Some(*a);
        assert_eq!(c.resources.iter().filter(|x| of(&x.ideology)).count(), 2, "{a}");
        let tools = c.commands.iter().filter(|x| of(&x.ideology)).count()
            + c.buildings.iter().filter(|x| of(&x.ideology)).count();
        assert_eq!(tools, 1, "{a}");
    }
}

#[test]
fn the_next_land_purchase_is_cheaper_by_the_humanist_rank_held_then() {
    let r = rules();
    let mut g = revealed(&r, 3);
    let first = economy::land_price(&r, &g);
    assert_eq!(first, f("200"));
    for (rank, share) in [(-5, "1"), (0, "1"), (10, "0.6"), (20, "0.2"), (25, "0.2")] {
        set_rank(&r, &mut g, "humanist", rank);
        assert_eq!(economy::land_price(&r, &g), first * f(share), "rank {rank}");
    }
    // Bought at rank 20, kept at rank 0: the land and the growth stay, the cut goes.
    set_rank(&r, &mut g, "humanist", 20);
    let land = economy::land_owned(&g);
    set(&mut g, "credits", "40");
    r.apply(&mut g, &Action::BuyLand).unwrap();
    assert_eq!(g.amount("credits"), Fx::ZERO);
    let owned = economy::land_owned(&g);
    assert!(owned > land);
    set_rank(&r, &mut g, "humanist", 0);
    assert_eq!((economy::land_owned(&g), economy::land_price(&r, &g)), (owned, f("300")), "×1.5 a purchase");
}

/// 520 (Matt): the first three purchases of a run, at rank 0 and at Humanist rank 10.
#[test]
fn the_first_three_land_purchases_cost_what_matt_set() {
    let r = rules();
    for (rank, prices) in [(0, ["200", "300", "450"]), (10, ["120", "180", "270"])] {
        let mut g = revealed(&r, 3);
        set_rank(&r, &mut g, "humanist", rank);
        for price in prices {
            set(&mut g, "credits", price);
            r.apply(&mut g, &Action::BuyLand).unwrap();
            assert_eq!(g.amount("credits"), Fx::ZERO, "rank {rank}, {price}");
        }
    }
}

/// 515: completing the Mining Charter grants a quarter of the land owned, built on or free,
/// whole, once each completion, as free land; and its share on later land stays.
#[test]
fn the_mining_charter_grants_a_quarter_of_the_land_owned_when_it_completes() {
    let r = rules();
    let mut g = super::with_tech(&r, &["lunar_land_grant_tech"]);
    own(&mut g, "smelter", 3);
    set(&mut g, "land", "41");
    let owned = economy::land_owned(&g);
    assert_eq!(owned, f("47"));
    nearly_paid(&r, &mut g, "lunar_land_grant");
    r.advance(&mut g, 1);
    assert!(projects::completed(&g, "lunar_land_grant"));
    assert_eq!((economy::land_owned(&g), g.amount("land")), (f("58"), f("52")), "11 more, free");
    assert_eq!(g.run.today.flows["land"]["project:lunar_land_grant"].produced, f("11"));
    r.advance(&mut g, 1);
    assert_eq!(economy::land_owned(&g), f("58"), "once");
}
