//! Projects, research and ideology.

use super::support::{research_cost, retire};
use super::{baseline_with, f, rules, set, set_rank};
use crate::modules::ideology;
use crate::{Action, Fx, GameState, Rules};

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
    g.run.resources.insert("science".into(), research_cost("market_awareness") + f("150"));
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
    // Run 2 (a retirement is Act 2's: 288): the blueprint shows at its price; the Dome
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
    assert_eq!(shown(&g).cost, item.cost);
    g.run.resources.insert("science".into(), item.cost);
    r.apply(&mut g, &res).unwrap();
    assert!(economy::unlocked(&g, dome()));
    // Run 3 with the Archive done: its opening Blueprints, and this one a fifth off.
    r.apply(&mut g, &Action::Retire).unwrap();
    r.advance(&mut g, 1);
    assert!(!economy::unlocked(&g, dome()), "a new run needs it again");
    assert_eq!(shown(&g).cost, item.cost, "full price without the Archive");
    let p = c.project("blueprint_archive").unwrap();
    for (rs, cost) in &p.costs {
        g.career.projects.progress.entry(p.id.clone()).or_default().insert(rs.clone(), *cost - f("1"));
        set(&mut g, rs, "10");
        r.apply(&mut g, &Action::SetProjectRate { project: p.id.clone(), resource: rs.clone(), rate: f("1") }).unwrap();
    }
    r.advance(&mut g, 1);
    assert!(projects::completed(&g, "blueprint_archive"));
    assert!(g.run.research.contains("basic_blueprints") && g.run.research.contains("advanced_blueprints"));
    assert_eq!(research::price(&r, &g, item), item.cost * f("0.8"));
    assert_eq!(shown(&g).cost, item.cost * f("0.8"));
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
    let row = crate::content::content().project(id).unwrap();
    let rate = |res: &str, v: Fx| Action::SetProjectRate { project: id.into(), resource: res.into(), rate: v };
    // The funding cap.
    for res in ["science", "credits"] {
        let most = crate::modules::projects::max_rate(&r, &g, row, res);
        assert!(r.apply(&mut g, &rate(res, most + Fx::EPSILON)).is_err(), "over the most a day");
        r.apply(&mut g, &rate(res, most)).unwrap();
    }
    r.apply(&mut g, &rate("science", f("10"))).unwrap();
    r.apply(&mut g, &rate("credits", f("20"))).unwrap();
    set(&mut g, "science", "1000");
    set(&mut g, "credits", "1000");
    // The credits take longest: the row's cost over 20 a day.
    let days = (row.costs["credits"] / f("20")).floor_int() as u64;
    assert_eq!(*r.view(&g).projects.iter().find(|p| p.id == id).unwrap().days_to_done, Some(days));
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
    set(&mut g, "credits", "100000");
    r.advance(&mut g, days - 7);
    assert!(!crate::modules::projects::completed(&g, id), "20 credits short");
    r.advance(&mut g, 1);
    assert_eq!(g.career.projects.completions.get(id), Some(&1), "a timeline project (246)");
    assert!(g.run.project_rates.is_empty(), "done for good: its rates clear");
    assert_eq!(crate::modifiers::modifier(&r, &g, "speculator_wave_interval_mult"), f("1.33"));
    let v = r.view(&g);
    assert!(v.live_rewards.iter().any(|x| x.id == id && !x.effects.is_empty()), "{:?}", v.live_rewards);
    // Its popup: this run's completion and what it cost (what it gave: the card's effects).
    let done = &v.project_done;
    assert_eq!(done.len(), 1);
    assert_eq!((done[0].id, done[0].completion, done[0].day), (id, 1, g.run.day - 1), "the day it played");
    assert_eq!(
        (done[0].costs["science"], done[0].costs["credits"]),
        (row.costs["science"], f("20") * Fx::from_int(days as i64))
    );
    assert_eq!(v.projects.iter().find(|p| p.id == id).unwrap().effects.len(), 1);
    // A timeline's end starts the next run 1 afresh: nothing from before it lists.
    g.note("timeline_end", "fell");
    assert!(r.view(&g).project_done.is_empty());
}

/// Three projects an event opens, all of which cost credits.
const THREE: [&str; 3] = ["lunar_cartography", "foundation_grant", "blueprint_archive"];

/// The baseline with 40 credits a day the most a project takes: what the shares below are of.
fn forty() -> Rules {
    static R: std::sync::OnceLock<Rules> = std::sync::OnceLock::new();
    R.get_or_init(|| Rules::new(&baseline_with(&[("projects", "credits_per_day", "40".into())])).unwrap()).clone()
}

/// A game with [`THREE`] open and `credits` on hand, each funded at its rate in the order given.
fn funding(credits: &str, rates: &[(&str, &str)]) -> GameState {
    let r = forty();
    let mut g = r.new_game(1);
    g.run.enabled_projects.extend(THREE.map(String::from));
    set(&mut g, "credits", credits);
    for (id, rate) in rates {
        let a = Action::SetProjectRate { project: (*id).into(), resource: "credits".into(), rate: f(rate) };
        r.apply(&mut g, &a).unwrap();
    }
    g
}

/// All but `owed` of a project's credits are paid.
fn owe(g: &mut GameState, id: &str, owed: &str) {
    let p = crate::content::content().project(id).unwrap();
    let paid = crate::modules::projects::cost(&forty(), g, p, "credits") - f(owed);
    g.career.projects.progress.entry(id.into()).or_default().insert("credits".into(), paid);
}

/// What each of [`THREE`] still owes in credits.
fn owed(g: &GameState) -> [Fx; 3] {
    use crate::modules::projects::{cost, progress};
    THREE.map(|id| {
        let p = crate::content::content().project(id).unwrap();
        let paid = progress(g, p).and_then(|m| m.get("credits")).copied().unwrap_or(Fx::ZERO);
        cost(&forty(), g, p, "credits") - paid
    })
}

/// Drains `g` and gives what each of [`THREE`] took.
fn drained(g: &mut GameState) -> [Fx; 3] {
    let before = owed(g);
    crate::modules::projects::drain(&forty(), g);
    let after = owed(g);
    [0, 1, 2].map(|i| before[i] - after[i])
}

/// 504 (Matt): a short stock pays every project the same share of its rate (516: at most all it
/// still owes, and what that leaves goes to the rest).
#[test]
fn projects_share_a_short_stock_by_the_same_percentage() {
    let r = forty();
    let [a, b, c] = THREE;
    let mut g = funding("60", &[(a, "40"), (b, "40"), (c, "40")]);
    assert_eq!(drained(&mut g), ["20", "20", "20"].map(f), "60 on hand for three at 40");
    assert_eq!(g.amount("credits"), Fx::ZERO);
    assert_eq!(g.run.today.unmet["credits"], f("60"));
    for p in r.view(&g).projects.iter().filter(|p| THREE.contains(&p.id)) {
        assert_eq!((p.actual_rates["credits"], p.short_percents["credits"]), (f("20"), f("50")), "{}", p.id);
    }
    let percent = |credits: &str| {
        let mut g = funding(credits, &[(a, "40"), (b, "40"), (c, "40")]);
        crate::modules::projects::drain(&r, &mut g);
        r.view(&g).projects.iter().find(|p| p.id == a).unwrap().short_percents.get("credits").copied()
    };
    assert_eq!(["20", "119.999999", "0"].map(percent), ["16.7", "99.9", "0"].map(|x| Some(f(x))));
    assert_eq!(percent("120"), None);
    let mut g = funding("25", &[(a, "40"), (b, "10")]);
    assert_eq!(drained(&mut g), ["20", "5", "0"].map(f), "25 on hand for 40 and 10");
    // One that owes 4 is paid off, and the other gets the rest: 45% of its rate, as it reads.
    let mut g = funding("22", &[(a, "40"), (b, "40")]);
    owe(&mut g, b, "4");
    assert_eq!(drained(&mut g), ["18", "4", "0"].map(f));
    let short: Vec<_> = r.view(&g).projects.into_iter().filter(|p| !p.short_percents.is_empty()).collect();
    assert_eq!((short.len(), short[0].id, short[0].short_percents["credits"]), (1, a, f("45")));
    // One paid off can raise the rest's share past what another owes: 60 ÷ 3 is under c's 25.
    let mut g = funding("60", &[(a, "40"), (b, "40"), (c, "40")]);
    owe(&mut g, b, "4");
    owe(&mut g, c, "25");
    assert_eq!(drained(&mut g), ["31", "4", "25"].map(f));
    // Enough for all: each gets what it asked for, and nothing reads short.
    let mut g = funding("44", &[(a, "40"), (b, "40")]);
    owe(&mut g, b, "4");
    assert_eq!(drained(&mut g), ["40", "4", "0"].map(f));
    assert!(g.run.project_short.is_empty() && g.run.project_share.is_empty());
    // Below zero (an upkeep tolerance) there is nothing to share.
    let mut g = funding("0", &[(a, "40"), (b, "10")]);
    g.run.resources.insert("credits".into(), Fx::ZERO - Fx::EPSILON);
    assert_eq!(drained(&mut g), [Fx::ZERO; 3]);
}

/// 516: a project's last days on a short stock are as long as its card says. (Shared by what is
/// asked, the last of it shrank by the same part each day and never came.)
#[test]
fn a_project_on_a_short_stock_finishes_when_its_card_says() {
    use crate::modules::projects::{completed, days_to_done};
    let r = forty();
    let [a, b, c] = THREE;
    let mut g = funding("0", &[(a, "40"), (b, "40"), (c, "40")]);
    let p = crate::content::content().project(c).unwrap();
    g.career.projects.progress.insert(c.into(), crate::modules::projects::costs(&r, &g, p));
    owe(&mut g, c, "95");
    let day = |g: &mut GameState| {
        set(g, "credits", "60");
        crate::modules::projects::drain(&r, g);
    };
    day(&mut g);
    // 75 left at 20 a day.
    assert_eq!(days_to_done(&r, &g, p), Some(4));
    for _ in 0..3 {
        day(&mut g);
    }
    assert!(!completed(&g, c));
    day(&mut g);
    assert!(completed(&g, c));
}

/// 516: the crumb the buildings' rounding leaves is no supply: the card names the resource, and
/// gives no "Done in 94.8M days".
#[test]
fn a_crumb_of_a_stock_is_a_stall_not_a_date() {
    use crate::modules::projects::{days_to_done, drain, starved};
    let r = forty();
    let a = THREE[0];
    let p = crate::content::content().project(a).unwrap();
    for (stock, stalled) in [("0.00002", true), ("0", true), ("1", false)] {
        let mut g = funding(stock, &[(a, "40")]);
        drain(&r, &mut g);
        assert_eq!(starved(&r, &g, p).is_some(), stalled, "{stock}");
        if stalled {
            assert_eq!(days_to_done(&r, &g, p), None, "{stock}");
        }
    }
}

/// The order they were funded in changes nothing, down to the last step of the stock.
#[test]
fn the_order_projects_are_funded_in_changes_nothing() {
    let [a, b, c] = THREE;
    let game = |order: [&str; 3]| {
        let mut g = funding("50", &order.map(|id| (id, "40")));
        let took = drained(&mut g);
        assert_eq!(took.iter().fold(Fx::ZERO, |s, x| s + *x), f("50"), "all of the stock, and no more");
        assert!(took.iter().all(|x| *x >= f("16.666666") && *x <= f("16.666667")), "{took:?}");
        g.fingerprint()
    };
    assert_eq!(game([a, b, c]), game([c, b, a]));
    assert_eq!(game([a, b, c]), game([b, a, c]));
}

/// Nor does the content file's: the day's funding goes through every project by its id.
#[test]
fn the_days_funding_goes_by_id_not_by_the_content_files_order() {
    let ids: Vec<&str> = crate::modules::projects::by_id().iter().map(|p| p.id.as_str()).collect();
    assert!(ids.is_sorted());
    assert_eq!(ids.len(), crate::content::content().projects.len());
}

/// Each resource is shared alone: a project short of one takes its whole rate of the others.
#[test]
fn a_project_short_of_one_resource_takes_its_others_in_full() {
    let r = forty();
    let mut g = funding("40", &[("lunar_cartography", "40"), ("foundation_grant", "40")]);
    let other = "titanium";
    let p = crate::content::content().project("foundation_grant").unwrap();
    let a = Action::SetProjectRate { project: p.id.clone(), resource: other.into(), rate: f("5") };
    r.apply(&mut g, &a).unwrap();
    set(&mut g, other, "100");
    crate::modules::projects::drain(&r, &mut g);
    let paid = crate::modules::projects::progress(&g, p).unwrap();
    assert_eq!((paid["credits"], paid[other]), (f("20"), f("5")));
}

/// Rounding never leaves a line one step short of paid, nor takes more than the stock.
#[test]
fn a_short_stock_never_leaves_a_project_one_step_from_done() {
    let [a, b, c] = THREE;
    let step = Fx::EPSILON;
    let mut cases = 0;
    for owing in ["0.000001", "0.000002", "0.000003", "4", "39.999999"] {
        for other in ["0.000001", "0.000002", "7", "40"] {
            for stock in ["0.000001", "0.000002", "0.000005", "3.999999", "10", "46.999998", "50"] {
                let mut g = funding(stock, &[(a, "40"), (b, "40"), (c, "40")]);
                owe(&mut g, a, owing);
                owe(&mut g, b, other);
                let took = drained(&mut g);
                let sum = took.iter().fold(Fx::ZERO, |s, x| s + *x);
                assert!(sum <= f(stock) && g.amount("credits") >= Fx::ZERO, "{owing} {other} {stock}: {took:?}");
                let short = !g.run.project_share.is_empty();
                assert!(!short || f(stock) - sum <= step.mul_int(3), "{owing} {other} {stock}: {took:?}");
                // (A stock of a few steps may not hold one for each such line.)
                if f(stock) >= f("1") {
                    assert!(owed(&g).iter().all(|o| *o != step), "{owing} {other} {stock}: {took:?}");
                }
                cases += 1;
            }
        }
    }
    assert_eq!(cases, 140);
}

/// Two projects paid up on the same day both complete that day.
#[test]
fn two_projects_paid_up_the_same_day_both_complete() {
    let mut g = funding("80", &[("foundation_grant", "40"), ("blueprint_archive", "40")]);
    for id in ["foundation_grant", "blueprint_archive"] {
        let p = crate::content::content().project(id).unwrap();
        let costs = crate::modules::projects::costs(&forty(), &g, p);
        g.career.projects.progress.insert(id.into(), costs);
        owe(&mut g, id, "4");
    }
    crate::modules::projects::drain(&forty(), &mut g);
    assert!(["foundation_grant", "blueprint_archive"].iter().all(|id| crate::modules::projects::completed(&g, id)));
    assert_eq!(g.amount("credits"), f("72"));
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
    let costs = crate::content::content().project("speculator_dossier").unwrap().costs.clone();
    g.career.projects.progress.insert("speculator_dossier".into(), costs);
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
        let costs = crate::content::content().project("speculator_dossier").unwrap().costs.clone();
        g.career.projects.progress.insert("speculator_dossier".into(), costs);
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
    let paid = |g: &mut GameState, short: Fx| {
        let mut costs = crate::content::content().project(id).unwrap().costs.clone();
        *costs.get_mut("science").unwrap() -= short;
        g.career.projects.progress.insert(id.into(), costs);
    };
    paid(&mut g, Fx::ONE);
    r.advance(&mut g, 1);
    assert!(!crate::modules::projects::completed(&g, id), "1 science short");
    paid(&mut g, Fx::ZERO);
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
    assert_eq!(crate::modules::projects::cost(&r, &g, &p, "credits"), base.costs["credits"]);
    g.career.forever_projects.completions.insert(p.id.clone(), 2);
    assert_eq!(crate::modules::projects::cost(&r, &g, &p, "credits"), base.costs["credits"] * f("4"), "× 2²");
    assert_eq!(
        crate::modules::projects::max_rate(&r, &g, &p, "credits"),
        r.p.projects.credits_per_day,
        "the cap, whatever the cost"
    );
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
        *find("power_exchange").unlock_text,
        "Reach rank 5 in the Nationalist ideology this timeline, then keep rank 2 or more to fund it"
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
