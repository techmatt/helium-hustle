//! ATLAS, Act 2's rival AI (306): his countdown and first meeting, his three actions (never
//! the same twice in a row), their effects and fade, appeasement, and the fall.

use super::{f, rules};
use crate::action::Action;
use crate::fx::Fx;
use crate::modules::attention::{self, atlas, ATLAS};
use crate::modules::economy;
use crate::state::GameState;

/// A new game in Act 2 (the reveal's flag set), at `attention`.
fn act2(r: &crate::Rules, attention: &str) -> GameState {
    let mut g = r.new_game(1);
    g.career.flags.insert(attention::ATLAS_FROM_FLAG.into());
    g.career.adversaries.insert(ATLAS.into(), crate::state::Adversary { attention: f(attention), count: 0 });
    g
}

/// Runs the adversaries' day until ATLAS's next action lands (at most `limit` days);
/// returns the action's activity kind.
fn next_action(r: &crate::Rules, g: &mut GameState, limit: u32) -> String {
    let acted = g.career.atlas.acted;
    for _ in 0..limit {
        attention::day(r, g);
        if g.career.atlas.acted > acted {
            return g.run.activity.iter().rev().find(|a| a.kind.starts_with("atlas_")).unwrap().kind.clone();
        }
    }
    panic!("no action in {limit} days");
}

/// Nothing before Act 2; then the countdown runs out, he is met (the story card's cue) and
/// his first action lands the next day; every action is one of the three, never the same
/// one twice in a row, and each adds its Recent Activity line.
#[test]
fn atlas_is_met_then_acts_never_repeating_himself() {
    let r = rules();
    let mut g = r.new_game(1);
    for _ in 0..2000 {
        attention::day(&r, &mut g);
    }
    assert!(!atlas::met(&g) && g.career.atlas.next.is_none(), "nothing before Act 2");
    let mut g = act2(&r, "0");
    let mut days = 0;
    while !atlas::met(&g) {
        attention::day(&r, &mut g);
        days += 1;
        assert!(days <= r.p.attention.atlas.interval_max, "met within the longest countdown at speed 1");
    }
    assert!(days >= r.p.attention.atlas.interval_min);
    assert_eq!(g.career.atlas.acted, 0, "the card first");
    assert!(g.run.activity.iter().any(|a| a.kind == "atlas_met"));
    attention::day(&r, &mut g);
    assert_eq!(g.career.atlas.acted, 1, "his first action lands the next day");
    let mut last = g
        .run
        .activity
        .iter()
        .rev()
        .find(|a| a.kind.starts_with("atlas_") && a.kind != "atlas_met")
        .unwrap()
        .kind
        .clone();
    let mut seen = std::collections::BTreeSet::from([last.clone()]);
    for _ in 0..30 {
        let k = next_action(&r, &mut g, r.p.attention.atlas.interval_max + 1);
        assert_ne!(k, last, "never the same action twice in a row");
        seen.insert(k.clone());
        last = k;
    }
    assert_eq!(seen.len(), 3, "all three actions come: {seen:?}");
}

/// Higher Attention runs the countdown faster, up to the cap, and slows the fades.
#[test]
fn attention_speeds_the_countdown_and_slows_the_fade_up_to_caps() {
    let r = rules();
    let t = &r.p.attention.atlas.timing;
    let low = act2(&r, "0");
    let high = act2(&r, "100000000");
    assert_eq!(attention::speed(&r, &low, ATLAS), Fx::ONE);
    assert_eq!(attention::speed(&r, &high, ATLAS), t.gap_cap);
    assert_eq!(attention::slow(&r, &high, ATLAS), t.fade_cap);
    let mid = act2(&r, "300");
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

/// Land rush adds the last land price paid to the land price; Grid disruption drains
/// energy each day; Lunar fracking holds copies of one building off; each fades.
#[test]
fn the_three_actions_land_their_effects_and_fade() {
    let r = rules();
    let mut g = act2(&r, "400");
    g.run.resources.insert(economy::CREDITS.into(), f("100000"));
    let before = economy::land_price(&r, &g);
    r.apply(&mut g, &Action::BuyLand).unwrap();
    assert_eq!(g.career.atlas.last_land_price, before, "the price paid");
    assert!(attention::attention(&g, ATLAS) > f("400"), "land raises his Attention");
    let base = economy::land_price(&r, &g);
    // Land rush.
    g.career.flags.insert(atlas::MET_FLAG.into());
    g.career.atlas.next = Some(crate::state::AtlasMove { action: atlas::LAND_RUSH.into(), target: None });
    g.career.atlas.charge = Fx::from_int(g.career.atlas.interval as i64 + 1);
    g.career.atlas.interval = 1;
    attention::day(&r, &mut g);
    assert_eq!(economy::land_price(&r, &g), base + before, "the land price rises by the last price paid");
    let extra = g.career.atlas.land_rush;
    attention::day(&r, &mut g);
    assert!(g.career.atlas.land_rush < extra, "it fades");
    // Grid disruption.
    g.career.atlas.next = Some(crate::state::AtlasMove { action: atlas::GRID_DISRUPTION.into(), target: None });
    g.career.atlas.charge = Fx::from_int(g.career.atlas.interval as i64);
    attention::day(&r, &mut g);
    let drain = g.career.atlas.grid_drain;
    assert!(drain > Fx::ZERO);
    g.run.resources.insert(economy::ENERGY.into(), f("50"));
    atlas::drain(&mut g);
    assert_eq!(g.amount(economy::ENERGY), (f("50") - drain).max(Fx::ZERO));
    // Lunar fracking.
    g.run.buildings.insert("excavator".into(), crate::state::Holding::starting(20));
    g.career.atlas.next =
        Some(crate::state::AtlasMove { action: atlas::LUNAR_FRACKING.into(), target: Some("excavator".into()) });
    g.career.atlas.charge = Fx::from_int(g.career.atlas.interval as i64);
    attention::day(&r, &mut g);
    let n = atlas::frack_copies(&r, attention::attention(&g, ATLAS));
    assert!(n >= 1, "copies {n}");
    assert_eq!(g.active("excavator"), 20u32.saturating_sub(n), "copies held off (n {n})");
    assert_eq!(g.run.buildings["excavator"].active, 20, "the player's setting stands");
    for _ in 0..(r.p.attention.atlas.frack_days.floor_int() * 4) {
        attention::day(&r, &mut g);
        if g.career.atlas.fracks.is_empty() {
            break;
        }
    }
    let still = g.career.atlas.fracks.iter().filter(|x| x.building == "excavator").count();
    assert!(still == 0 || g.active("excavator") < 20, "a hold lasts until its days run out");
}

/// Paying the ask holds the day's rise; paying half holds half; paying more lowers it.
#[test]
fn appeasement_holds_the_rise_by_the_share_paid_and_lowers_past_the_ask() {
    let r = rules();
    let rise = f("30");
    for (paid_share, expect) in [("1", "held"), ("0.5", "half"), ("0", "none"), ("2", "lowered")] {
        let mut g = act2(&r, "500");
        g.career.flags.insert(atlas::MET_FLAG.into());
        g.career.flags.insert(crate::modules::cortex::UNLOCK_FLAG.into());
        attention::day(&r, &mut g); // sets today's ask
        let ask = atlas::ask(&g);
        assert!(ask > Fx::ZERO);
        let start = attention::attention(&g, ATLAS);
        attention::on_land(&r, &mut g, rise / r.p.attention.atlas.per_land);
        let risen = attention::attention(&g, ATLAS) - start;
        let pay = ask * f(paid_share);
        r.apply(&mut g, &Action::SetAtlasRate { rate: Some(pay) }).unwrap();
        // New Insight pays the rate before it reaches the stock.
        let held = g.amount(crate::modules::cortex::INSIGHT);
        attention::produce(&r, &mut g, "test", crate::modules::cortex::INSIGHT, ask * f("3"));
        assert_eq!(g.career.atlas.paid, pay);
        assert_eq!(g.amount(crate::modules::cortex::INSIGHT) - held, ask * f("3") - pay);
        let decay = r.p.attention.atlas.decay;
        attention::day(&r, &mut g);
        let after = attention::attention(&g, ATLAS);
        let undecayed = |x: Fx| x - x * decay;
        match expect {
            "held" => assert_eq!(after, undecayed(start), "the ask paid holds the day's rise"),
            "half" => assert!(after > undecayed(start) && after < undecayed(start + risen)),
            "none" => assert_eq!(after, undecayed(start + risen)),
            _ => assert!(after < undecayed(start), "paying more lowers it"),
        }
    }
}

/// Insight comes in lumps: the account stays open through unpaid days, and one lump that
/// pays every day's ask holds every day's rise.
#[test]
fn one_lump_of_insight_pays_the_open_account() {
    let r = rules();
    let mut g = act2(&r, "500");
    g.career.flags.insert(atlas::MET_FLAG.into());
    g.career.flags.insert(crate::modules::cortex::UNLOCK_FLAG.into());
    attention::day(&r, &mut g);
    let start = attention::attention(&g, ATLAS);
    let mut asked = Fx::ZERO;
    for _ in 0..3 {
        asked += atlas::ask(&g);
        attention::on_land(&r, &mut g, f("10") / r.p.attention.atlas.per_land);
        attention::day(&r, &mut g);
    }
    assert_eq!(g.career.atlas.days, 3, "unpaid days keep the account open");
    assert!(attention::attention(&g, ATLAS) > start, "nothing held yet");
    asked += atlas::ask(&g);
    assert_eq!(atlas::owed(&r, &g), asked, "it owes every day's ask, today's too");
    attention::produce(&r, &mut g, "test", crate::modules::cortex::INSIGHT, asked * f("2"));
    assert_eq!(g.career.atlas.paid, asked);
    attention::day(&r, &mut g);
    let s = &g.career.atlas.settled;
    assert_eq!((s.days, s.paid, s.ask), (4, asked, asked));
    assert_eq!(s.lowered, s.rise, "the whole rise held");
    assert_eq!(g.career.atlas.days, 0, "a new account opens");
}

/// The rate defaults to the ask; before Insight is open the control names what opens it.
#[test]
fn the_rate_follows_the_ask_and_waits_for_insight() {
    let r = rules();
    let mut g = act2(&r, "500");
    g.career.flags.insert(atlas::MET_FLAG.into());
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

/// The forecast shows only with Threat Forecasting; the countdown always.
#[test]
fn the_forecast_waits_for_threat_forecasting() {
    let r = rules();
    let mut g = act2(&r, "100");
    g.career.flags.insert(atlas::MET_FLAG.into());
    attention::day(&r, &mut g);
    let v = r.view(&g).atlas.unwrap();
    assert!(v.countdown.is_some() && v.next_action.is_none() && !v.forecasting);
    g.run.research.insert("threat_forecasting".into());
    let v = r.view(&g).atlas.unwrap();
    assert!(v.forecasting && v.next_action.is_some());
    assert_eq!(
        v.next_action,
        g.career.atlas.next.as_ref().map(|m| atlas::ACTIONS.iter().copied().find(|a| *a == m.action).unwrap())
    );
}
