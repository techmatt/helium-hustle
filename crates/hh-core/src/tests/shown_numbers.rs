//! 489 (Matt, Dec 24): one launch price for every act, and the numbers the game shows held to
//! what it pays: the pads' table, the command cards, the Power Export Treaty, the land price and
//! the Retirement page's list of what the next run starts with.

use std::collections::BTreeMap;

use super::support::{hold, own, program};
use super::{f, fall, revealed, rules, set, set_rank};
use crate::content::content;
use crate::modules::{career, demand, economy, ideology, income, projects, shipments};
use crate::state::Pad;
use crate::view::{LineMath, StartRow};
use crate::{Action, Fx, GameState, Rules};

/// `a` and `b` agree but for the roundings of a few multiplications.
fn nearly(a: Fx, b: Fx) -> bool {
    let (a, b) = (a.to_f64(), b.to_f64());
    (a - b).abs() <= 1e-4 * b.abs().max(1.0)
}

/// A line's math multiplied out as its hover shows it.
fn worked(m: &LineMath) -> Fx {
    m.factors.iter().fold(m.base, |x, f| if f.add { x + f.value } else { x * f.value })
}

/// Act 2, timeline 2, after a timeline that earned credits: a credits record on every credit.
fn with_record(r: &Rules) -> GameState {
    let mut g = revealed(r, 7);
    g.saga.timeline.as_mut().unwrap().credits_base = f("600000");
    fall(r, &mut g);
    assert!(income::credit_factor(r, &g) > Fx::ONE, "a record multiplies credits");
    g
}

/// Done-when: the same launch pays the same in Act 1 and Act 2: its base value, times demand,
/// times cargo.
#[test]
fn a_launch_pays_the_same_in_every_act() {
    let r = rules();
    let mut g = r.new_game(1);
    assert!(career::act1(&g));
    let mut h = g.clone();
    h.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    assert!(!career::act1(&h));
    for (good, base) in &r.p.shipments.base_values {
        for x in [&mut g, &mut h] {
            x.run.markets.get_mut(good).unwrap().demand = f("0.63");
        }
        let pay = shipments::pay(&r, &g, good, f("100"));
        assert_eq!(pay, shipments::pay(&r, &h, good, f("100")), "{good}");
        assert_eq!(pay, *base * f("0.63") * f("100"), "{good}");
    }
}

/// Done-when: for each good the table's columns multiply to what one unit pays, and a full
/// pad's launch pays its cargo times that.
#[test]
fn the_pads_table_multiplies_to_a_launchs_pay() {
    let r = rules();
    let mut g = with_record(&r);
    g.run.research.insert("market_awareness".into());
    projects::mark_completed(&mut g, "fusion_accord");
    own(&mut g, "launch_pad", 4);
    set(&mut g, "propellant", "500");
    set(&mut g, "energy", "500");
    for (i, (good, crowd)) in
        [("he3", "40"), ("titanium", "0"), ("circuits", "7"), ("propellant", "150")].iter().enumerate()
    {
        let mut m = g.run.markets[*good].clone();
        m.speculators = f(crowd);
        demand::set(&r, &mut m);
        g.run.markets.insert(good.to_string(), m);
        g.run.pads[i] =
            Pad { good: Some(good.to_string()), paused: false, cargo: r.p.shipments.pad_cargo_capacity, cooldown: 0 };
    }
    for i in 0..4 {
        let good = g.run.pads[i].good.clone().unwrap();
        let v = r.view(&g).markets.into_iter().find(|m| m.good == good).unwrap();
        let p = v.pay.into_inner();
        assert!(nearly(p.base * p.demand.unwrap() * p.kept * p.bonus, p.unit), "{good}: {p:?}");
        assert!(nearly(p.bonuses.iter().fold(Fx::ONE, |x, b| x * b.value), p.bonus), "{good}: {p:?}");
        let accord = p.bonuses.iter().any(|b| b.label == "Fusion Accord");
        assert_eq!(accord, good == "he3", "a project's bonus on one good");
        let had = g.amount("credits");
        shipments::launch(&r, &mut g, i, true);
        assert!(nearly(g.amount("credits") - had, p.unit * r.p.shipments.pad_cargo_capacity), "{good}");
    }
    // The exact demand waits for Market Awareness.
    g.run.research.remove("market_awareness");
    let v = r.view(&g);
    assert!(v.markets.iter().all(|m| m.demand.is_none() && m.pay.demand.is_none()));
}

/// Done-when: Sell Cloud Compute's card shows what its next run pays, the math multiplied out.
#[test]
fn a_command_card_shows_the_credits_its_next_run_pays() {
    let r = rules();
    let mut g = with_record(&r);
    set(&mut g, "energy", "50");
    program(&r, &mut g, &[("cloud_compute", 1)]);
    let v = r.view(&g);
    let c = v.commands.iter().find(|c| c.id == "cloud_compute").unwrap();
    let pays = c.pays.clone().into_inner().expect("it makes credits");
    assert!(pays.value > c.produces["credits"], "the record is in: {pays:?}");
    assert!(nearly(worked(&pays), pays.value), "{pays:?}");
    r.advance(&mut g, 1);
    let paid: Fx = g.run.today.flows["credits"]
        .iter()
        .filter(|(k, _)| k.starts_with("program:"))
        .fold(Fx::ZERO, |a, (_, x)| a + x.produced);
    assert_eq!(paid, pays.value);
    assert!(v.commands.iter().find(|c| c.id == "fund_humanist").unwrap().pays.is_none(), "it makes no credits");
}

/// The Proving Grounds' card shows its credits as paid.
#[test]
fn the_proving_grounds_show_the_credits_they_pay() {
    let r = rules();
    let mut g = with_record(&r);
    own(&mut g, "proving_grounds", 1);
    let v = r.view(&g);
    let b = v.building("proving_grounds").unwrap();
    let line = b.lines.iter().find(|l| l.kind == "produces" && l.resource == "credits").expect("credits a day");
    assert!(nearly(worked(&line.math), line.math.value), "{:?}", line.math);
    assert!(nearly(line.math.value, f("0.5") * income::credit_factor(&r, &g)), "{:?}", line.math);
}

/// The Treaty's energy is sold, not lost, and its income is in the credits rate; its card shows
/// the price paid.
#[test]
fn the_treatys_sale_counts_in_the_rates() {
    let r = rules();
    let mut g = with_record(&r);
    projects::mark_completed(&mut g, "power_exchange");
    own(&mut g, "solar_panel", 10);
    let cap = economy::cap(&r, &g, "energy").unwrap();
    g.run.resources.insert("energy".into(), cap);
    let had = g.amount("credits");
    r.advance(&mut g, 1);
    assert_eq!(g.amount("energy"), cap);
    assert_eq!(g.run.today.overflow.get("energy"), None, "none of it is lost");
    let sold = g.run.today.flows["energy"]["project:power_exchange"].consumed;
    let income = g.run.today.flows["credits"]["project:power_exchange"].produced;
    assert_eq!(income, sold * f("0.25") * income::credit_factor(&r, &g));
    assert_eq!(g.run.day_net["credits"], g.amount("credits") - had, "the income is in the day's rate");
    let v = r.view(&g);
    let of = |id: &str| v.resources.iter().find(|x| x.id == id).unwrap();
    let energy = of("energy");
    assert!(energy.sold > Fx::ZERO && energy.overflow == Fx::ZERO, "{energy:?}");
    assert_eq!(energy.sold, energy.per_day, "all it made past its cap is sold");
    assert!(nearly(of("credits").per_day, energy.sold * f("0.25") * income::credit_factor(&r, &g)));
    let card = v.projects.iter().find(|p| p.id == "power_exchange").unwrap();
    let item = card.effects.iter().flat_map(|x| &x.items).find(|i| i.math.is_some()).expect("the price's math");
    let math = item.math.as_ref().unwrap();
    assert_eq!((math.base, math.value), (f("0.25"), f("0.25") * income::credit_factor(&r, &g)));
}

/// Fund's card reads what one run moves; Promote's what it adds to its good's demand today.
#[test]
fn fund_and_promote_cards_show_what_they_do_now() {
    let r = rules();
    let mut g = with_record(&r);
    let card = |g: &GameState, id: &str| {
        let c = r.view(g).commands.into_iter().find(|c| c.id == id).unwrap();
        (c.description.to_string(), c.promote_math.into_inner())
    };
    let plain = "Each time this command runs, your Humanist score rises by 1 and your Nationalist and \
                 Rationalist scores each fall by 0.5.";
    assert_eq!(card(&g, "fund_humanist").0, plain);
    // A record rank on one axis softens what a Fund takes from it alone.
    std::sync::Arc::make_mut(&mut g.saga.history)[0].invested.insert("nationalist".into(), f("900"));
    let taken = ideology::fund_taken(&r, &g, "nationalist");
    assert!(taken < f("0.5"), "{taken}");
    let (text, _) = card(&g, "fund_humanist");
    let shown = crate::view::numbers::trimmed(taken.round_to(f("0.01")));
    assert_eq!(
        text,
        format!(
            "Each time this command runs, your Humanist score rises by 1 and your Nationalist score falls by {shown} and \
             your Rationalist score falls by 0.5."
        )
    );
    let mut m = g.run.markets["he3"].clone();
    (m.level, m.speculators) = (f("0.4"), f("30"));
    demand::set(&r, &mut m);
    g.run.markets.insert("he3".into(), m);
    let (text, math) = card(&g, "promote_he3");
    assert!(math.is_none(), "its math waits for Market Awareness");
    g.run.research.insert("market_awareness".into());
    let math = card(&g, "promote_he3").1.unwrap();
    assert!(nearly(worked(&math), math.value), "{math:?}");
    let before = g.run.markets["he3"].demand;
    demand::promote(&r, &mut g, "he3");
    let gain = (g.run.markets["he3"].demand - before).mul_int(100);
    assert_eq!(gain, math.value);
    let shown = crate::view::numbers::trimmed(gain.round_to(f("0.01")));
    assert!(text.contains(&format!("adds {shown} percentage points today")), "{text}");
}

/// The land price's math multiplies to the price, purchases, talents and the Humanist rank in.
#[test]
fn the_land_price_shows_its_math() {
    let r = rules();
    let mut g = revealed(&r, 3);
    assert!(r.view(&g).land_math.factors.is_empty(), "the first purchase is the base price");
    for _ in 0..3 {
        set(&mut g, "credits", "100000");
        r.apply(&mut g, &Action::BuyLand).unwrap();
    }
    let v = r.view(&g);
    assert!(nearly(worked(&v.land_math), v.land_price), "{:?}", *v.land_math);
    assert_eq!(v.land_math.factors.len(), 1, "{:?}", *v.land_math);
    super::set_rank(&r, &mut g, "humanist", 3);
    let v = r.view(&g);
    assert!(nearly(worked(&v.land_math), v.land_price), "{:?}", *v.land_math);
    assert!(v.land_math.factors.iter().any(|x| x.label.contains("Humanist") && x.value == f("0.88")));
}

/// Holds [`crate::view::next_start`] to the run a real retirement starts.
fn starts_as_shown(r: &Rules, g: &GameState) -> Vec<StartRow> {
    let rows = crate::view::next_start(r, g).rows;
    let mut h = g.clone();
    career::retire(r, &mut h, false);
    let of = |kind: &str| -> BTreeMap<String, Fx> {
        rows.iter().filter(|x| x.kind == kind).map(|x| (x.id.clone(), x.amount)).collect()
    };
    let held = |m: &BTreeMap<String, Fx>| -> BTreeMap<String, Fx> {
        m.iter().filter(|(_, v)| **v != Fx::ZERO).map(|(k, v)| (k.clone(), *v)).collect()
    };
    assert_eq!(of("resource"), held(&h.run.resources));
    let owned = h.run.buildings.iter().map(|(id, b)| (id.clone(), Fx::from_int(i64::from(b.owned)))).collect();
    assert_eq!(of("building"), held(&owned));
    let researched: std::collections::BTreeSet<String> =
        content().research.iter().filter(|x| crate::modules::research::owned(&h, x)).map(|x| x.id.clone()).collect();
    assert_eq!(of("research").into_keys().collect::<std::collections::BTreeSet<_>>(), researched);
    assert_eq!(of("ideology"), held(&h.run.ideology));
    let started = h.career.startup.is_some() && h.run.programs[0].source == h.career.startup;
    assert_eq!(of("program").len(), usize::from(started));
    for row in &rows {
        assert_eq!(row.parts.iter().fold(Fx::ZERO, |a, p| a + p.amount), row.amount, "{row:?}");
        assert!(row.parts.iter().all(|p| !p.label.is_empty() && !p.label.contains('_')), "{row:?}");
    }
    rows
}

/// (536) The Selene stipend: a tenth of the timeline's best run's credits, at least 1,000, in every
/// run after Act 1, a later timeline's first included; none in Act 1. The run's credits, the
/// view's figure and its rule agree, and none of it counts as earned. (541) 20 propellant beside
/// them, more than a launch burns, never produced.
#[test]
fn every_run_after_act_1_starts_with_the_selene_stipend() {
    let r = rules();
    let mut act1 = r.new_game(3);
    assert_eq!((act1.amount("credits"), r.view(&act1).career.starting_credits), (Fx::ZERO, Fx::ZERO));
    crate::modules::career::new_run(&r, &mut act1);
    assert_eq!((act1.amount("credits"), act1.amount("propellant")), (Fx::ZERO, Fx::ZERO));
    assert_eq!(r.view(&act1).career.starting_propellant, Fx::ZERO);
    for (best, stipend) in [("0", "1000"), ("3000", "1000"), ("10009", "1000"), ("30000", "3000")] {
        let mut g = revealed(&r, 3);
        g.run.stats.credits_earned = f(best);
        crate::modules::career::retire(&r, &mut g, false);
        assert_eq!(g.amount("credits"), f(stipend), "after a best run of {best}");
        assert_eq!(r.view(&g).career.starting_credits, f(stipend));
        assert_eq!((g.amount("propellant"), r.view(&g).career.starting_propellant), (f("20"), f("20")));
        assert!(g.amount("propellant") >= crate::modules::shipments::fuel(&r, &g));
        assert!(!g.run.today.produced.contains_key("propellant") && !g.run.today.flows.contains_key("propellant"));
        assert_eq!(g.run.stats.credits_earned, Fx::ZERO);
        assert_eq!(g.career.best_run_credits, f(best), "the stipend is in no record");
        assert_eq!(g.saga.timeline.as_ref().unwrap().credits_earned, Fx::ZERO);
    }
    // The timeline's end clears the record: its next timeline's first run gets the least.
    let mut g = revealed(&r, 3);
    g.career.best_run_credits = f("30000");
    super::support::cheat(&r, &mut g, crate::action::Cheat::ToArrival);
    while g.saga.ended == 0 {
        r.advance(&mut g, 1);
    }
    assert_eq!((g.career.best_run_credits, g.career.run_number, g.run.day), (Fx::ZERO, 1, 0));
    assert_eq!((g.amount("credits"), g.amount("propellant")), (f("1000"), f("20")));
}

/// Done-when: the Retirement page's list is what the next run really starts with, each part from
/// its source.
#[test]
fn the_next_start_is_what_a_retirement_gives() {
    let r = rules();
    let label = |rows: &[StartRow], id: &str| -> Vec<String> {
        rows.iter().find(|x| x.id == id).unwrap().parts.iter().map(|p| p.label.clone()).collect()
    };
    // Act 2's first run: no best run yet, so the stipend's least (536).
    let mut g = revealed(&r, 3);
    let rows = starts_as_shown(&r, &g);
    assert_eq!(
        label(&rows, "credits"),
        ["Selene stipend (10% of your best run's credits this timeline, at least 1,000)"]
    );
    assert_eq!(label(&rows, "propellant"), ["Selene stipend"]);
    // The run summary's name for it is a content row: one name in both.
    let row = crate::content::panel_texts().iter().find(|p| p.id == "retirement.stipend").unwrap();
    assert_eq!(row.text, crate::view::STIPEND);
    assert_eq!(rows.iter().find(|x| x.id == "propellant").unwrap().amount, r.p.career.stipend_propellant);
    assert_eq!(label(&rows, "land"), ["Every run"]);
    assert_eq!(label(&rows, "processors"), ["The buildings you start with"]);
    // This run beats it: the best run is this one.
    g.run.stats.credits_earned = f("48210");
    let rows = starts_as_shown(&r, &g);
    assert_eq!(
        label(&rows, "credits"),
        ["Selene stipend (10% of your best run's 48,210 credits this timeline, at least 1,000)"]
    );
    // Projects, a quest, scores, Insight and talents together.
    for p in ["blueprint_archive", "foundation_grant", "lunar_land_grant", "starting_science"] {
        projects::mark_completed(&mut g, p);
    }
    g.career.completed_quests.insert("qfull_cluster".into());
    g.career.seen_events.insert("qfull_cluster".into());
    let kept = content().research.iter().find_map(|x| match &x.effect {
        Some(crate::content::ResearchEffect::CareerFlag { flag, .. }) => Some((x.id.clone(), flag.clone())),
        _ => None,
    });
    let (kept, flag) = kept.unwrap();
    g.career.flags.insert(flag);
    set_rank(&r, &mut g, "humanist", 6);
    set(&mut g, "insight", "340");
    hold(&mut g, "logistics-head", None);
    let rows = starts_as_shown(&r, &g);
    assert_eq!(label(&rows, "land"), ["Every run", "Mining Charter"]);
    assert_eq!(label(&rows, "solar_panel"), ["Every run", "Foundation Grant"]);
    assert_eq!(label(&rows, "basic_blueprints"), ["Blueprint Archive"]);
    assert_eq!(label(&rows, &kept), ["Researched for good"]);
    assert_eq!(label(&rows, "insight"), ["Carried over from this run"]);
    assert_eq!(label(&rows, "science").len(), 2, "the project's and 2.a's");
    for res in ["credits", "propellant"] {
        assert_eq!(label(&rows, res).len(), 2, "the stipend's and the talent's {res}");
    }
    assert!(rows.iter().any(|x| x.kind == "ideology" && x.id == "humanist"));
    // The scripted game's states, as they come.
    for g in super::script_game().iter().step_by(4) {
        starts_as_shown(&r, g);
    }
}

/// Retires a copy of `g` and holds what the Retirement page said of it to what came (650): the year, the days, each
/// track's gain and the upgrades reached, the stipend and boredom resistance; and a bonus rises exactly
/// when the run has what the page says raises it. Returns the page's two readings.
fn retires_as_told(r: &Rules, g: &GameState) -> (crate::view::AwayView, crate::view::NextRunView) {
    let away = crate::view::next_start(r, g).away.unwrap();
    let was = r.view(g);
    let told = was.next_run.clone().into_inner();
    let mut h = g.clone();
    r.apply(&mut h, &Action::Retire).unwrap();
    let now = r.view(&h);
    assert_eq!(Some(away.year), now.saga.year);
    assert_eq!(Some(away.year), was.saga.back_online_year, "the status bar's");
    let (t0, t1) = (g.saga.timeline.as_ref().unwrap(), h.saga.timeline.as_ref().unwrap());
    assert_eq!(away.days, t1.day - t0.day);
    for t in &content().earth_tech_tracks {
        let points = |t1: &crate::state::Timeline| t1.earth_tech.tracks.get(&t.id).copied().unwrap_or(Fx::ZERO);
        let row = away.tracks.iter().find(|x| x.id == t.id);
        assert_eq!(row.map_or(Fx::ZERO, |x| x.gain), points(t1) - points(t0), "{}", t.id);
        let reached: Vec<&str> = content()
            .earth_tech
            .iter()
            .filter(|x| x.track == t.id)
            .filter(|x| t1.earth_tech.reached.contains_key(&x.id) && !t0.earth_tech.reached.contains_key(&x.id))
            .map(|x| x.label.as_str())
            .collect();
        assert_eq!(row.map_or(Vec::new(), |x| x.reached.clone()), reached);
    }
    assert_eq!(told.starting_credits, now.career.starting_credits);
    assert_eq!(
        (told.best_run_days, told.boredom_resistance),
        (now.career.best_run_days, now.career.boredom_resistance)
    );
    assert_eq!(
        told.credits_to_raise.is_some_and(|x| g.run.stats.credits_earned >= x),
        now.career.starting_credits > was.career.starting_credits
    );
    assert_eq!(
        told.days_to_raise.is_some_and(|x| g.run.day >= x),
        now.career.boredom_resistance < was.career.boredom_resistance
    );
    (away, told)
}

/// Done-when (650): the Retirement page's years away, track gains, stipend and boredom resistance are what the
/// retirement brings: for a run that raises nothing, one that beats the best and still raises nothing,
/// one that raises both, one the arrival cuts short, and on the arrival's eve.
#[test]
fn the_retirement_page_tells_what_retiring_brings() {
    let r = rules();
    let year = r.p.economy.days_per_year as u64;
    let mut g = revealed(&r, 3);
    g.run.enabled_panels.insert("retirement".into());
    let idle = career::idle_run_days(&r);

    // Nothing earned, and then a best run that is still under the stipend's least.
    let (away, told) = retires_as_told(&r, &g);
    assert_eq!(away.days, r.p.career.gap_days);
    assert!(away.tracks.len() >= 3, "{away:?}");
    assert_eq!((told.credits_to_raise, told.days_to_raise), (Some(f("10010")), Some(idle + 1)));
    g.run.stats.credits_earned = f("10009.999999");
    g.run.day = idle;
    retires_as_told(&r, &g);
    // By a whole credit more, and by a day more, both rise.
    g.run.stats.credits_earned = f("10010");
    g.run.day = idle + 1;
    let (_, told) = retires_as_told(&r, &g);
    assert_eq!(told.starting_credits, f("1001"));

    // Over an earlier best: past the best run, but by less than a credit of stipend.
    g.career.best_run_credits = f("110004");
    g.career.best_run_days = 3000;
    g.run.stats.credits_earned = f("110009");
    g.run.day = 3000;
    let (_, told) = retires_as_told(&r, &g);
    assert_eq!((told.credits_to_raise, told.days_to_raise), (Some(f("110010")), Some(3001)));
    g.run.stats.credits_earned = f("200000");
    g.run.day = 4000;
    retires_as_told(&r, &g);

    // An upgrade a little way off is reached in the gap, and named.
    let first = |track: &str| content().earth_tech.iter().find(|x| x.track == track && x.row == 1).unwrap();
    let close = r.p.earth_tech.thresholds[0] - f("100");
    g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert("industry".into(), close);
    let (away, _) = retires_as_told(&r, &g);
    let industry = away.tracks.iter().find(|x| x.id == "industry").unwrap();
    assert_eq!(industry.reached, [first("industry").name.as_str()]);

    // A branch the design leaves unnamed is told by its parts there and in Recent Activity (656).
    let launch = content().earth_tech("space_launch").unwrap();
    assert_eq!(launch.label, "Pick one: Heavy Lift or Launch pay +20%");
    let names = r.view(&g).names.clone().into_inner();
    assert_eq!(names["space_launch"], launch.label);
    assert!(names.values().all(|n| *n != "Pick one"));

    // Two years before the arrival, and on its eve.
    let arrival = g.saga.timeline.as_ref().unwrap().arrival;
    g.saga.timeline.as_mut().unwrap().day = arrival - 1 - 2 * year;
    assert_eq!(retires_as_told(&r, &g).0.days, 2 * year);
    g.saga.timeline.as_mut().unwrap().day = arrival - 1;
    let (away, _) = retires_as_told(&r, &g);
    assert_eq!((away.days, away.tracks.len()), (0, 0));

    // At the most boredom resistance gives, no run raises it.
    g.career.best_run_days = career::full_run_days(&r);
    assert_eq!(r.view(&g).next_run.days_to_raise, None);
    // Act 1 has no calendar.
    assert!(crate::view::next_start(&r, &r.new_game(3)).away.is_none());
}

/// The hovers on what levels off (rows 15 and 16), and on the credits record, which doesn't (550), state
/// the rules' own numbers.
#[test]
fn the_level_off_hovers_state_the_params() {
    let r = rules();
    let g = revealed(&r, 3);
    let v = r.view(&g);
    let h = &v.saga.record_hints;
    assert_eq!(
        h.credits,
        "This bonus never levels off, but each credit adds a little less than the one before. Before the bonus for waves won, 1,000,000 credits made in a timeline give ×1.27, and 10,000,000 give ×2.31. The credits counted leave out this bonus itself, so playing the same timeline again doesn't raise it."
    );
    assert_eq!(
        h.axis,
        "This bonus levels off. Before the bonus for waves won, a rank 5 record cuts the loss by 9%, a rank 10 one by 17%, and each further rank adds less."
    );
    assert_eq!(
        h.earth_tech,
        "This bonus levels off. Before the bonus for waves won, 100,000 Earth Tech made in a timeline gives 12.5%, and no amount gives more than 25%."
    );
    assert_eq!(
        v.next_run.resistance_hint,
        "Your longest run cuts boredom once it passes 4.6 years, and by 25% at most, at 80 years. The cut covers both the daily growth and what your commands add."
    );
}

/// Every resource a start row may name has a display name (no id reaches the page).
#[test]
fn a_start_row_is_named() {
    let r = rules();
    let g = revealed(&r, 3);
    for row in crate::view::next_start(&r, &g).rows {
        if row.kind == "resource" {
            assert_eq!(row.name, content().resource(&row.id).unwrap().name);
        }
    }
}
