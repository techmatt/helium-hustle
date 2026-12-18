//! ATLAS, Act 2's rival AI (306, 307): his notice at the land mark and his first action,
//! his three actions (never the same twice in a row), his strength from land owned, their
//! effects and fade, appeasement's calm, and the fall.

use super::{f, rules};
use crate::action::Action;
use crate::fx::Fx;
use crate::modules::attention::{self, atlas, ATLAS};
use crate::modules::economy;
use crate::state::GameState;

/// A new game in Act 2 (the reveal's flag set), owning `land` land (all of it free).
fn act2(r: &crate::Rules, land: Fx) -> GameState {
    let mut g = r.new_game(1);
    g.career.flags.insert(attention::ATLAS_FROM_FLAG.into());
    g.run.buildings.clear();
    set_land(&mut g, land);
    g
}

fn set_land(g: &mut GameState, land: Fx) {
    g.run.resources.insert(economy::LAND.into(), land);
}

/// The notice mark, and `k` times it.
fn mark(r: &crate::Rules, k: &str) -> Fx {
    r.p.attention.atlas.notice_land * f(k)
}

/// A game in Act 2 where he has noticed the player (one day past the mark), then owning
/// `k` times the mark, with Insight open.
fn noticed(r: &crate::Rules, k: &str) -> GameState {
    let mut g = act2(r, mark(r, "1.5"));
    attention::day(r, &mut g);
    assert!(atlas::noticed(&g));
    set_land(&mut g, mark(r, k));
    g.career.flags.insert(crate::modules::cortex::UNLOCK_FLAG.into());
    g
}

/// Runs the adversaries' day until ATLAS's next action lands (at most `limit` days);
/// returns the action's activity kind (the action's, though one that changed nothing writes
/// no line: 322).
fn next_action(r: &crate::Rules, g: &mut GameState, limit: u32) -> String {
    let acted = g.career.atlas.acted;
    for _ in 0..limit {
        let due = g.career.atlas.next.as_ref().map(|m| m.action.clone());
        attention::day(r, g);
        if g.career.atlas.acted > acted {
            return format!("atlas_{}", due.expect("an action was rolled"));
        }
    }
    panic!("no action in {limit} days");
}

/// Nothing before Act 2, however much land; in Act 2 nothing while the land owned is at
/// most the mark; past it he notices the player that day (met: the story card's cue) and
/// his first action lands after a countdown; every action is one of the three, never the
/// same one twice in a row, and each adds its Recent Activity line.
#[test]
fn atlas_notices_past_the_land_mark_then_acts_never_repeating_himself() {
    let r = rules();
    let mut g = r.new_game(1);
    set_land(&mut g, mark(&r, "3"));
    for _ in 0..2000 {
        attention::day(&r, &mut g);
    }
    assert!(!atlas::met(&g) && !atlas::noticed(&g) && g.career.atlas.next.is_none(), "nothing before Act 2");
    let mut g = act2(&r, mark(&r, "1"));
    for _ in 0..2000 {
        attention::day(&r, &mut g);
    }
    assert!(!atlas::noticed(&g) && g.career.atlas.next.is_none(), "at the mark, not past it: nothing");
    assert_eq!(atlas::strength(&r, &g), Fx::ZERO);
    set_land(&mut g, mark(&r, "1") + Fx::ONE);
    attention::day(&r, &mut g);
    assert!(atlas::met(&g) && atlas::noticed(&g), "noticed the day the land passes the mark");
    assert_eq!(g.career.atlas.acted, 0, "the card first");
    assert!(g.run.activity.iter().any(|a| a.kind == "atlas_met"));
    attention::day(&r, &mut g);
    assert_eq!(g.career.atlas.acted, 0, "his first action waits for a countdown");
    let mut last = next_action(&r, &mut g, r.p.attention.atlas.interval_max + 1);
    let mut seen = std::collections::BTreeSet::from([last.clone()]);
    for _ in 0..30 {
        let k = next_action(&r, &mut g, r.p.attention.atlas.interval_max + 1);
        assert_ne!(k, last, "never the same action twice in a row");
        seen.insert(k.clone());
        last = k;
    }
    assert_eq!(seen.len(), 3, "all three actions come: {seen:?}");
}

/// His strength follows the land owned past the wake share of the mark, in proportion;
/// with less land (a new run) he stays noticed but weak; his Attention is set from it
/// each day, with no decay.
#[test]
fn strength_follows_land_owned_past_the_wake_share() {
    let r = rules();
    let p = &r.p.attention.atlas;
    let mut g = noticed(&r, "2");
    let at = |k: Fx| p.attention_scale * (k - p.wake_share).max(Fx::ZERO);
    assert_eq!(atlas::strength(&r, &g), at(f("2")));
    attention::day(&r, &mut g);
    assert_eq!(attention::attention(&g, ATLAS), at(f("2")), "his Attention is his strength (no calm)");
    attention::day(&r, &mut g);
    assert_eq!(attention::attention(&g, ATLAS), at(f("2")), "no decay");
    set_land(&mut g, mark(&r, "1") * p.wake_share);
    attention::day(&r, &mut g);
    assert!(atlas::noticed(&g), "still noticed");
    assert_eq!(attention::attention(&g, ATLAS), Fx::ZERO, "weak until the land nears the mark again");
    assert_eq!(atlas::ask(&g), Fx::ZERO);
    let n = g.career.atlas.acted;
    for _ in 0..=p.interval_max {
        attention::day(&r, &mut g);
    }
    assert!(g.career.atlas.acted > n, "weak, he still acts");
}

/// Higher Attention runs the countdown faster, up to the cap, and slows the fades.
#[test]
fn attention_speeds_the_countdown_and_slows_the_fade_up_to_caps() {
    let r = rules();
    let t = &r.p.attention.atlas.timing;
    let at = |a: &str| {
        let mut g = r.new_game(1);
        g.career.adversaries.insert(ATLAS.into(), crate::state::Adversary { attention: f(a), count: 0 });
        g
    };
    let (low, high) = (at("0"), at("100000000"));
    assert_eq!(attention::speed(&r, &low, ATLAS), Fx::ONE);
    assert_eq!(attention::speed(&r, &high, ATLAS), t.gap_cap);
    assert_eq!(attention::slow(&r, &high, ATLAS), t.fade_cap);
    let mid = at("10");
    assert!(attention::speed(&r, &mid, ATLAS) > Fx::ONE && attention::speed(&r, &mid, ATLAS) <= t.gap_cap);
    let keep1 = attention::keep_day(&r, f("0.5"), Fx::ONE);
    let keep3 = attention::keep_day(&r, f("0.5"), f("3"));
    assert!(keep1 < keep3 && keep3 < Fx::ONE);
    // A year at slow 1 fades half (within rounding).
    let mut v = f("1000");
    for _ in 0..r.p.economy.days_per_year {
        v = v * keep1;
    }
    assert!((v - f("500")).max(f("500") - v) < f("2"), "{v}");
}

/// Land rush adds the last land price paid × Attention × its rate to the land price;
/// Grid disruption drains a share of the energy made; Lunar fracking holds a
/// share of one building's copies off; each fades.
#[test]
fn the_three_actions_land_their_effects_and_fade() {
    let r = rules();
    let mut g = noticed(&r, "2");
    // His first action out of the way.
    next_action(&r, &mut g, r.p.attention.atlas.interval_max + 1);
    g.career.atlas.land_rush = Fx::ZERO;
    g.career.atlas.grid_drain = Fx::ZERO;
    g.career.atlas.fracks.clear();
    g.run.resources.insert(economy::CREDITS.into(), f("100000"));
    let before = economy::land_price(&r, &g);
    r.apply(&mut g, &Action::BuyLand).unwrap();
    assert_eq!(g.career.atlas.last_land_price, before, "the price paid");
    set_land(&mut g, mark(&r, "2"));
    let base = economy::land_price(&r, &g);
    // Land rush.
    g.career.atlas.next = Some(crate::state::AtlasMove { action: atlas::LAND_RUSH.into(), target: None });
    g.career.atlas.charge = Fx::from_int(g.career.atlas.interval as i64 + 1);
    attention::day(&r, &mut g);
    let a = attention::attention(&g, ATLAS);
    assert!(a > Fx::ZERO);
    let rush = atlas::land_rush(&r, a, before);
    assert!(rush > Fx::ZERO);
    assert_eq!(economy::land_price(&r, &g), base + rush, "the land price rises by the rush");
    let extra = g.career.atlas.land_rush;
    attention::day(&r, &mut g);
    assert!(g.career.atlas.land_rush < extra, "it fades");
    // Grid disruption.
    g.career.atlas.next = Some(crate::state::AtlasMove { action: atlas::GRID_DISRUPTION.into(), target: None });
    g.career.atlas.charge = Fx::from_int(g.career.atlas.interval as i64);
    attention::day(&r, &mut g);
    let drain = g.career.atlas.grid_drain;
    assert_eq!(drain, atlas::grid_drain(&r, a).min(r.p.attention.atlas.grid_drain_max));
    assert!(drain > Fx::ZERO && drain <= Fx::ONE);
    g.run.resources.insert(economy::ENERGY.into(), f("50"));
    atlas::drain(&mut g, f("20"));
    assert_eq!(g.amount(economy::ENERGY), f("50") - f("20") * drain, "its share of the energy just made");
    g.run.resources.insert(economy::ENERGY.into(), f("1"));
    atlas::drain(&mut g, f("20"));
    assert_eq!(g.amount(economy::ENERGY), (f("1") - f("20") * drain).max(Fx::ZERO), "up to the energy there");
    // Lunar fracking.
    g.run.buildings.insert("excavator".into(), crate::state::Holding::starting(40));
    set_land(&mut g, mark(&r, "2"));
    g.career.atlas.next =
        Some(crate::state::AtlasMove { action: atlas::LUNAR_FRACKING.into(), target: Some("excavator".into()) });
    g.career.atlas.charge = Fx::from_int(g.career.atlas.interval as i64);
    attention::day(&r, &mut g);
    let n = atlas::frack_copies(&r, attention::attention(&g, ATLAS), 40);
    assert!((1..=40).contains(&n), "copies {n}");
    assert_eq!(atlas::frack_copies(&r, attention::attention(&g, ATLAS), 0), 0, "none of none");
    assert_eq!(g.active("excavator"), 40u32.saturating_sub(n), "copies held off (n {n})");
    assert_eq!(g.run.buildings["excavator"].active, 40, "the player's setting stands");
    for _ in 0..(r.p.attention.atlas.frack_days.floor_int() * 4) {
        attention::day(&r, &mut g);
        if g.career.atlas.fracks.is_empty() {
            break;
        }
    }
    let still = g.career.atlas.fracks.iter().filter(|x| x.building == "excavator").count();
    assert!(still == 0 || g.active("excavator") < 40, "a hold lasts until its days run out");
}

/// 322: an action that would change nothing (a fracking of a building with none running)
/// counts as acted with no hold and no Recent Activity line; a fracking's line gives the
/// days his card shows (the base days at today's slowing).
#[test]
fn an_empty_action_lands_nothing_and_a_frackings_line_gives_the_cards_days() {
    let r = rules();
    let mut g = noticed(&r, "2");
    next_action(&r, &mut g, r.p.attention.atlas.interval_max + 1);
    g.career.atlas.fracks.clear();
    let frack = |g: &mut GameState| {
        g.career.atlas.next =
            Some(crate::state::AtlasMove { action: atlas::LUNAR_FRACKING.into(), target: Some("excavator".into()) });
        g.career.atlas.charge = Fx::from_int(g.career.atlas.interval as i64 + 1);
    };
    frack(&mut g);
    let (acted, lines) = (g.career.atlas.acted, g.run.activity.len());
    attention::day(&r, &mut g);
    assert_eq!(g.career.atlas.acted, acted + 1, "it counts as acted");
    assert!(g.career.atlas.fracks.is_empty(), "no hold of none");
    assert!(
        g.run.activity[lines.min(g.run.activity.len())..].iter().all(|a| a.kind != "atlas_lunar_fracking"),
        "no line"
    );
    g.run.buildings.insert("excavator".into(), crate::state::Holding::starting(40));
    frack(&mut g);
    attention::day(&r, &mut g);
    let line = g.run.activity.iter().rev().find(|a| a.kind == "atlas_lunar_fracking").expect("a line");
    let card = r.view(&g).atlas.expect("his card").fracks[0].days;
    assert_eq!(line.amount, Some(Fx::from_int(card as i64)), "the line's days are the card's");
}

/// Paying the ask buys `calm_per_ask` of calm; half the ask half that; nothing none; more
/// than the ask more calm, up to `calm_max`. His Attention is his strength less the calm.
#[test]
fn appeasement_buys_calm_by_the_share_paid_up_to_a_cap() {
    let r = rules();
    let p = &r.p.attention.atlas;
    for paid_share in ["1", "0.5", "0", "4"] {
        let mut g = noticed(&r, "2");
        attention::day(&r, &mut g); // sets today's ask
        let ask = atlas::ask(&g);
        assert!(ask > Fx::ZERO);
        let strength = atlas::strength(&r, &g);
        let pay = (ask * f(paid_share)).min(atlas::max_rate(&r, &g));
        r.apply(&mut g, &Action::SetAtlasRate { rate: Some(pay) }).unwrap();
        // New Insight pays the rate before it reaches the stock.
        let held = g.amount(crate::modules::cortex::INSIGHT);
        attention::produce(&r, &mut g, "test", crate::modules::cortex::INSIGHT, ask * f("9"));
        let owed = g.career.atlas.paid;
        assert_eq!(g.amount(crate::modules::cortex::INSIGHT) - held, ask * f("9") - owed);
        attention::day(&r, &mut g);
        let asked = g.career.atlas.settled.ask;
        let want = if asked > Fx::ZERO { (owed / asked * p.calm_per_ask).min(p.calm_max) } else { Fx::ZERO };
        assert_eq!(g.career.atlas.calm, want, "paid {paid_share} of the ask");
        assert_eq!(attention::attention(&g, ATLAS), strength - strength * want);
        if paid_share == "4" {
            assert_eq!(want, p.calm_max, "overpaying reaches the cap");
        }
    }
}

/// Insight comes in lumps: the account stays open through unpaid days, and one lump that
/// pays every day's ask buys the calm of the ask paid.
#[test]
fn one_lump_of_insight_pays_the_open_account() {
    let r = rules();
    let mut g = noticed(&r, "2");
    attention::day(&r, &mut g);
    let first = g.career.atlas.days;
    let mut asked = Fx::ZERO;
    for _ in 0..3 {
        asked += atlas::ask(&g);
        attention::day(&r, &mut g);
    }
    assert_eq!(g.career.atlas.days, first + 3, "unpaid days keep the account open");
    assert_eq!(g.career.atlas.calm, Fx::ZERO, "nothing bought yet");
    let open = g.career.atlas.asked;
    let total = open + atlas::ask(&g);
    assert_eq!(atlas::owed(&r, &g), total, "it owes every day's ask, today's too");
    attention::produce(&r, &mut g, "test", crate::modules::cortex::INSIGHT, total * f("2"));
    assert_eq!(g.career.atlas.paid, total);
    attention::day(&r, &mut g);
    let s = &g.career.atlas.settled;
    assert_eq!((s.paid, s.ask), (total, total));
    assert_eq!(g.career.atlas.calm, r.p.attention.atlas.calm_per_ask.min(r.p.attention.atlas.calm_max));
    assert_eq!(g.career.atlas.days, 0, "a new account opens");
    let _ = asked;
}

/// The rate defaults to the ask; before Insight is open the control names what opens it.
#[test]
fn the_rate_follows_the_ask_and_waits_for_insight() {
    let r = rules();
    let mut g = noticed(&r, "2");
    g.career.flags.remove(crate::modules::cortex::UNLOCK_FLAG);
    attention::day(&r, &mut g);
    assert_eq!(atlas::rate(&r, &g), atlas::ask(&g));
    let err = r.apply(&mut g, &Action::SetAtlasRate { rate: Some(f("1")) }).unwrap_err();
    assert!(err.contains("Artificial Cognition"), "{err}");
    assert_eq!(
        r.view(&g).atlas.unwrap().rate_blocked,
        Some("Complete Artificial Cognition to share Insight with ATLAS")
    );
    g.career.flags.insert(crate::modules::cortex::UNLOCK_FLAG.into());
    let max = atlas::max_rate(&r, &g);
    assert!(r.apply(&mut g, &Action::SetAtlasRate { rate: Some(max + f("1")) }).is_err());
    r.apply(&mut g, &Action::SetAtlasRate { rate: Some(Fx::ZERO) }).unwrap();
    assert_eq!(atlas::rate(&r, &g), Fx::ZERO);
    r.apply(&mut g, &Action::SetAtlasRate { rate: None }).unwrap();
    assert_eq!(atlas::rate(&r, &g), atlas::ask(&g));
}

/// The forecast shows only with Threat Forecasting; the countdown always; the view shows
/// the mark and the land owned.
#[test]
fn the_forecast_waits_for_threat_forecasting() {
    let r = rules();
    let mut g = noticed(&r, "1.2");
    attention::day(&r, &mut g);
    let v = r.view(&g).atlas.unwrap();
    assert!(v.countdown.is_some() && v.next_action.is_none() && !v.forecasting);
    assert!(v.noticed && v.notice_land == r.p.attention.atlas.notice_land && v.land_owned == mark(&r, "1.2"));
    g.run.research.insert("threat_forecasting".into());
    let v = r.view(&g).atlas.unwrap();
    assert!(v.forecasting && v.next_action.is_some());
    assert_eq!(
        v.next_action,
        g.career.atlas.next.as_ref().map(|m| atlas::ACTIONS.iter().copied().find(|a| *a == m.action).unwrap())
    );
}

/// 329 (322's deferred row): a new run's first day shows his Attention, ask and strength as
/// his first day will set them from the new run's land, not the last run's; the state keeps
/// the last day's ask for that day's settling, and the day sets what the card showed.
#[test]
fn a_new_runs_first_day_shows_his_numbers_from_its_own_land() {
    let r = rules();
    let mut g = noticed(&r, "3");
    attention::day(&r, &mut g);
    let (was, was_ask) = (attention::attention(&g, ATLAS), atlas::ask(&g));
    assert!(was > Fx::ZERO && was_ask > Fx::ZERO);
    crate::modules::career::new_run(&r, &mut g);
    assert_eq!(g.run.day, 0);
    assert_eq!((attention::attention(&g, ATLAS), atlas::ask(&g)), (was, was_ask), "the state is unchanged");
    let v = r.view(&g).atlas.unwrap();
    let s = atlas::strength(&r, &g);
    assert!(v.attention < was, "the new run owns less land");
    assert_eq!((v.attention, v.strength), (s, s), "no calm bought: his strength");
    assert_eq!(v.ask, s * r.p.attention.atlas.ask_per_attention);
    attention::day(&r, &mut g);
    g.run.day = 1;
    let after = r.view(&g).atlas.unwrap();
    assert_eq!(
        (after.attention, after.ask, after.strength),
        (v.attention, v.ask, v.strength),
        "his day sets what it showed"
    );
    // The countdown read at the shown Attention: one day on, a day less (not the last run's
    // faster speed's figure; 329's browser read showed 75 days, then 222).
    if let (Some(first), Some(next), true) = (v.countdown, after.countdown, after.acted == v.acted) {
        assert!(first >= next && first - next <= 2, "{first} then {next}");
    }
}

/// Land owned counts the land under paid copies, not free ones.
#[test]
fn land_owned_counts_land_under_paid_copies() {
    let r = rules();
    let mut g = act2(&r, f("10"));
    let b = crate::content::content().buildings.iter().find(|b| b.land > 0).unwrap();
    let mut h = crate::state::Holding::starting(3);
    h.free = 1;
    g.run.buildings.insert(b.id.clone(), h);
    assert_eq!(economy::land_owned(&g), f("10") + Fx::from_int(2 * b.land as i64));
}

/// 377: Grid disruption drains every energy source's output, an upkeep-paying Fuel Cell's
/// once it has run; and the timeline counts the Insight paid him (Generous Neighbor).
#[test]
fn grid_disruption_drains_every_source_and_the_timeline_counts_insight() {
    let r = rules();
    let mut g = super::revealed(&r, 3);
    g.career.flags.insert(attention::ATLAS_FROM_FLAG.into());
    g.run.buildings.clear();
    g.run.buildings.insert("fuel_cell".into(), crate::state::Holding::starting(4));
    g.run.resources.insert("propellant".into(), f("100"));
    g.run.resources.insert(economy::ENERGY.into(), Fx::ZERO);
    g.career.atlas.grid_drain = f("0.5");
    r.advance(&mut g, 1);
    let flow = |src: &str| g.run.today.flows[economy::ENERGY].get(src).copied().unwrap_or_default();
    let made = flow("building:fuel_cell").produced;
    assert!(made > Fx::ZERO, "the Fuel Cells ran");
    assert_eq!(flow("atlas").consumed, made * f("0.5"), "half the Fuel Cells' energy drained");

    // The timeline's count of Insight paid.
    let mut g = super::revealed(&r, 3);
    g.career.flags.insert(attention::ATLAS_FROM_FLAG.into());
    g.career.flags.insert(crate::modules::cortex::UNLOCK_FLAG.into());
    set_land(&mut g, mark(&r, "1.5"));
    attention::day(&r, &mut g);
    assert!(atlas::noticed(&g));
    set_land(&mut g, mark(&r, "2"));
    attention::day(&r, &mut g);
    let owed = atlas::owed(&r, &g);
    assert!(owed > Fx::ZERO);
    attention::produce(&r, &mut g, "test", crate::modules::cortex::INSIGHT, owed * f("2"));
    assert_eq!(g.run.stats.atlas_paid, owed);
    assert_eq!(g.saga.timeline.as_ref().unwrap().atlas_paid, owed, "the timeline counts it too");
    // 398: Insight's flows show his share, made by the source and sent to him, netting to
    // what reached the stock; its breakdown row reads "Paid to ATLAS".
    let flow = |src: &str| g.run.today.flows[crate::modules::cortex::INSIGHT].get(src).copied().unwrap_or_default();
    assert_eq!((flow("test").produced, flow(atlas::PAID_SOURCE).consumed), (owed * f("2"), owed));
    let v = r.view(&g);
    let b =
        v.breakdown.iter().find(|b| b.resource == crate::modules::cortex::INSIGHT).expect("Insight has a breakdown");
    let row = b.rows.iter().find(|x| x.source == atlas::PAID_SOURCE).expect("a Paid to ATLAS row");
    assert_eq!(row.label, "Paid to ATLAS");
}
