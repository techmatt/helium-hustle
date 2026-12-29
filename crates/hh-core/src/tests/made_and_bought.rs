//! 499 (Matt): a production bonus reaches everything the player makes and nothing a Buy command
//! buys; Theorize's science takes the Rationalist rank twice, as a boredom tool and as science, and
//! its relief never (522); the cards show it.

use super::support::{hold, near};
use super::{f, rules, set, set_rank};
use crate::content::content;
use crate::modules::{cortex, economy, programs, projects};
use crate::view::LineMath;
use crate::{Fx, GameState, Rules};

/// What one run of `id` makes of `res` now.
fn makes(r: &Rules, g: &GameState, id: &str, res: &str) -> Fx {
    programs::flows(r, g, content().command(id).unwrap()).1.get(res).copied().unwrap_or(Fx::ZERO)
}

/// A shown math multiplied out, within a few rounding steps of its value.
fn adds_up(m: &LineMath) -> bool {
    let x = m.factors.iter().fold(m.base, |x, a| if a.add { x + a.value } else { x * a.value });
    near(x, m.value, Fx::EPSILON.mul_int(10))
}

/// 0.5 science and 0.2 boredom at rank 0; the science × the Rationalist rank's tool line and output
/// line, and × the Science gain pick, the relief flat, each on the card as its math.
#[test]
fn theorizes_science_follows_the_rationalist_rank_and_its_relief_does_not() {
    let r = rules();
    let mut g = super::revealed(&r, 3);
    g.run.research.insert("thought_experiments".into());
    set(&mut g, "science", "1");
    for (rank, science) in [(0, "0.5"), (5, "0.8625"), (8, "1.116"), (-2, "0.4365"), (-4, "0.376")] {
        set_rank(&r, &mut g, "rationalist", rank);
        let is = |x: Fx, want: &str| near(x, f(want), Fx::EPSILON.mul_int(5));
        let theorize = content().command("theorize").unwrap();
        let (made, eased) = (makes(&r, &g, "theorize", "science"), -programs::flat_boredom(&r, &g, theorize));
        assert!(is(made, science) && eased == f("0.2"), "rank {rank}: {made}, {eased}");
        let mut with = g.clone();
        hold(&mut with, "logic-science", Some(0));
        let more = makes(&r, &with, "theorize", "science");
        assert!(near(more, made * f("1.2"), Fx::EPSILON), "rank {rank}: 20% more, {more}");
        // The Serenity pick still doubles the relief alone.
        hold(&mut with, "serenity-calm", Some(1));
        assert_eq!(-programs::flat_boredom(&r, &with, theorize), eased.mul_int(2));
        assert_eq!(makes(&r, &with, "theorize", "science"), more);
        let v = r.view(&with);
        let card = v.commands.iter().find(|c| c.id == "theorize").unwrap();
        let (sci, bored) = (card.science_math.as_ref().unwrap(), card.boredom_math.as_ref().unwrap());
        assert_eq!((sci.value, bored.value), (card.produces["science"], card.boredom));
        assert!(adds_up(sci) && adds_up(bored), "{sci:?} {bored:?}");
        let ranked = usize::from(rank != 0);
        assert_eq!((sci.factors.len(), bored.factors.len()), (1 + 2 * ranked, 1));
        assert_eq!((card.tool_scales, sci.factors[0].label.ends_with("on Theorize")), (Some("science"), rank != 0));
        // The Ideologies panel names both parts.
        let told = |kind: &str, of: &str| {
            let mut axis = v.ideology_effects.iter().filter(|e| e.axis == Some("rationalist") && e.kind == kind);
            axis.any(|e| e.subject.as_deref().is_some_and(|s| s.contains(of)))
        };
        assert_eq!((told("science", "Theorize"), told("output", "Science")), (true, rank != 0));
    }
}

/// Every source of science the player makes takes the same bonus: a lab, a project, Theorize,
/// Introspect's talent and the Cortex's daily science (Scout Study's: `grid.rs`).
#[test]
fn science_gain_reaches_all_the_science_made() {
    let r = rules();
    let mut g = super::revealed(&r, 3);
    g.run.research.insert("thought_experiments".into());
    g.career.flags.insert(cortex::UNLOCK_FLAG.into());
    hold(&mut g, "logic-introspect", Some(1));
    hold(&mut g, "logic-research", None);
    super::support::own(&mut g, "research_lab", 2);
    g.career.projects.completions.insert("research_archive".into(), 1);
    let day = |g: &GameState| {
        let mut g = g.clone();
        g.run.resources.insert("circuits".into(), f("10"));
        g.run.resources.insert("energy".into(), f("60"));
        r.advance(&mut g, 1);
        let by = &g.run.today.flows["science"];
        ["building:research_lab", "project:research_archive", "cortex"].map(|s| by[s].produced)
    };
    let (was, had) = (day(&g), makes(&r, &g, "introspect", "science"));
    assert_eq!((had, was[2]), (f("0.1"), f("2")));
    hold(&mut g, "logic-science", Some(0));
    let now = day(&g);
    for (a, b) in was.into_iter().zip(now) {
        assert!(a > Fx::ZERO);
        assert_eq!(b, a * f("1.2"));
    }
    assert_eq!(makes(&r, &g, "introspect", "science"), f("0.12"));
    let v = r.view(&g);
    let math = |id: &str| v.commands.iter().find(|c| c.id == id).unwrap().science_math.clone().into_inner();
    let m = math("introspect").unwrap();
    assert!(adds_up(&m) && m.base == f("0.1"), "{m:?}");
    assert!(math("buy_science").is_none(), "nothing changes what is bought");
}

/// Matt's rule: with every talent, Earth Tech row, project and research held, a Buy command
/// still gives exactly its row's amount. Buy Power alone has terms of its own.
#[test]
fn no_bonus_reaches_a_buy_command() {
    let r = rules();
    let c = content();
    let mut g = super::revealed(&r, 3);
    // Every node, a split's first part (the Science gain pick is one).
    for n in &c.cortex.nodes {
        hold(&mut g, &n.id, c.cortex.effects.iter().any(|t| t.talent == format!("{}#0", n.id)).then_some(0));
    }
    for p in &c.projects {
        g.career.projects.completions.insert(p.id.clone(), 1);
        g.career.forever_projects.completions.insert(p.id.clone(), 1);
    }
    g.run.research.extend(c.research.iter().map(|x| x.id.clone()));
    let day = g.saga.timeline.as_ref().unwrap().day;
    let tech = &mut g.saga.timeline.as_mut().unwrap().earth_tech;
    tech.reached.extend(c.earth_tech.iter().map(|x| (x.id.clone(), day)));
    for axis in crate::content::AXES {
        set_rank(&r, &mut g, axis, 12);
    }
    assert!(makes(&r, &g, "theorize", "science") > f("0.5") * f("1.36"), "bonuses are on");
    let buys: Vec<_> = c.commands.iter().filter(|x| x.buys()).collect();
    assert!(buys.len() >= 6);
    for cmd in buys.into_iter().filter(|x| x.id != "buy_power") {
        assert_eq!(programs::flows(&r, &g, cmd).1, cmd.produces, "{}", cmd.id);
    }
    // Buy Power, the Microwave Receiver's 40 with every project done: its own talent, no Energy
    // production bonus.
    let own = f("40");
    let m = |k: &str| crate::modifiers::modifier(&r, &g, k);
    assert_eq!(makes(&r, &g, "buy_power", "energy"), own * m("buy_power_energy_mult"));
    assert!(m("energy_output_mult") > Fx::ONE);
    // Run, as a program does, the stock rises by exactly that (the Earth Tech funnel at 0).
    g.saga.earth_tech.funnel = 0;
    g.career.completed_quests.insert("qpower_boot_sequence".into());
    set(&mut g, "credits", "1000");
    set(&mut g, "energy", "100");
    set(&mut g, "science", "0");
    programs::execute(
        &r,
        &mut g,
        content().command("buy_science").unwrap(),
        "program:0",
        "program:0:0",
        Default::default(),
    );
    assert_eq!(g.amount("science"), Fx::ONE);
}

/// A command that makes a good no bonus is applied to in `programs::flows` would break the
/// rule quietly: today only science is both made by commands and has production bonuses.
#[test]
fn only_science_is_made_by_commands_under_a_production_bonus() {
    for cmd in content().commands.iter().filter(|x| !x.buys()) {
        let extras = cmd.factors.iter().filter_map(|x| x.resource.as_deref());
        for res in cmd.produces.keys().map(String::as_str).chain(extras.filter(|_| !cmd.produces.is_empty())) {
            let made = cmd.produces.contains_key(res);
            if made && res != economy::SCIENCE {
                assert!(economy::output_keys(res).is_empty(), "{}: {res}", cmd.id);
            }
        }
    }
}

/// Done-when: the most a day of credits, another good and energy; War Footing's half as much
/// again, on the Projects panel with what raised it, and by its wording on the Cortex and in Stats.
#[test]
fn war_footing_funds_half_again_as_much() {
    let r = rules();
    let mut g = super::revealed(&r, 7);
    let p = content().project("science_institute_grant").unwrap();
    let most = |g: &GameState| ["credits", "science", "energy"].map(|res| projects::max_rate(&r, g, p, res));
    let caps = |times: Fx| {
        let p = &r.p.projects;
        let credits = p.credits_per_day * times;
        [credits, credits.mul_ratio(1, p.other_divisor), p.energy_per_day * times]
    };
    assert_eq!(most(&g), caps(Fx::ONE));
    hold(&mut g, "vigilance-footing", None);
    assert_eq!(most(&g), caps(f("1.5")));
    let v = r.view(&g);
    let card = v.projects.iter().find(|x| x.id == p.id).unwrap();
    let from: Vec<_> = card.max_factors.iter().map(|x| (x.label.as_str(), x.value)).collect();
    assert_eq!(from, [("War Footing (Cortex)", f("1.5"))]);
    let live = v.active_modifiers.iter().flat_map(|x| &x.items).find(|x| x.label == "Maximum funding");
    assert_eq!(live.map(|x| x.value), Some(f("0.5")));
}
