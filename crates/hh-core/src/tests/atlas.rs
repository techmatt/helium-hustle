//! ATLAS, Act 2's rival AI (477): his notice at the land mark, his fixed cycle through runs and
//! gaps, what is fixed when an action is announced, his price and what paying does, his three
//! effects and their even fall, his timeline, an old save, and the fall.

use super::{f, rules};
use crate::action::Action;
use crate::fx::Fx;
use crate::modules::cortex::INSIGHT;
use crate::modules::{atlas, economy, income};
use crate::state::{GameState, Holding};
use crate::Rules;

/// A new game in Act 2 (the reveal's flag set), owning `land` land (all of it free).
fn act2(r: &Rules, land: Fx) -> GameState {
    let mut g = r.new_game(1);
    g.career.flags.insert(atlas::FROM_FLAG.into());
    g.run.buildings.clear();
    set_land(&mut g, land);
    g
}

fn set_land(g: &mut GameState, land: Fx) {
    g.run.resources.insert(economy::LAND.into(), land);
}

/// `n` of his days.
fn days(r: &Rules, g: &mut GameState, n: u64) {
    for _ in 0..n {
        atlas::day(r, g);
    }
}

fn interval(r: &Rules) -> u64 {
    u64::from(r.p.atlas.interval_days)
}

/// He noticed the player (at 121 land) and the first Land rush, announced then, has landed
/// with `land` owned: the Grid disruption announced by it is priced at `land`. Insight is open.
fn cycling(r: &Rules, land: &str) -> GameState {
    let mut g = act2(r, f("121"));
    days(r, &mut g, 1);
    set_land(&mut g, f(land));
    days(r, &mut g, interval(r));
    assert_eq!(g.career.atlas.next.as_ref().unwrap().action, atlas::GRID_DISRUPTION);
    g.career.flags.insert(crate::modules::cortex::UNLOCK_FLAG.into());
    g
}

fn near(a: Fx, b: Fx) -> bool {
    (a - b).max(b - a) <= f("0.00001")
}

#[test]
fn he_notices_past_the_mark_and_announces_land_rush_an_interval_away() {
    let r = rules();
    let mut g = r.new_game(1);
    set_land(&mut g, f("1000"));
    days(&r, &mut g, 400);
    assert!(!atlas::met(&g) && g.career.atlas == Default::default(), "nothing before Act 2");
    let mut g = act2(&r, r.p.atlas.notice_land);
    days(&r, &mut g, 400);
    assert!(!atlas::noticed(&g), "at the mark, not past it: nothing");
    set_land(&mut g, r.p.atlas.notice_land + Fx::ONE);
    days(&r, &mut g, 1);
    assert!(atlas::met(&g) && atlas::noticed(&g));
    assert!(g.run.activity.iter().any(|a| a.kind == "atlas_met"));
    let next = g.career.atlas.next.clone().unwrap();
    assert_eq!((next.action.as_str(), next.until), (atlas::LAND_RUSH, interval(&r)));
    days(&r, &mut g, interval(&r) - 1);
    assert_eq!((atlas::countdown(&g), g.career.atlas.landed), (Some(1), 0));
    days(&r, &mut g, 1);
    assert_eq!(g.career.atlas.landed, 1, "it lands a full interval after the notice");
    assert!(atlas::effect(&g, atlas::LAND_RUSH) > Fx::ZERO);
}

/// The three actions land in order, an interval apart, at the table's sizes, prices and
/// durations for 90, 195 and 300 land (and no more above it), each falling evenly to 0.
#[test]
fn the_cycle_lands_in_order_at_the_tables_sizes_and_fades_on_time() {
    let r = rules();
    // Land, price a day, days, land rush, grid, fracking.
    let table = [
        ("90", "1", 122u64, "1", "0.25", "0.5"),
        ("195", "4.5", 198, "2", "0.425", "0.65"),
        ("300", "8", 274, "3", "0.6", "0.8"),
        ("900", "8", 274, "3", "0.6", "0.8"),
    ];
    for (land, price, lasts, rush, grid, frack) in table {
        let mut g = cycling(&r, land);
        let order = [(atlas::GRID_DISRUPTION, grid), (atlas::LUNAR_FRACKING, frack), (atlas::LAND_RUSH, rush)];
        for (action, size) in order.iter().chain(&order) {
            let next = g.career.atlas.next.clone().unwrap();
            assert_eq!(next.action, *action, "land {land}: his cycle's order");
            assert_eq!(next.price, f(price).mul_int(interval(&r) as i64), "land {land}");
            assert_eq!((next.peak, next.days, next.until), (f(size), lasts, interval(&r)), "land {land} {action}");
            days(&r, &mut g, interval(&r));
            assert_eq!(atlas::effect(&g, action), f(size), "its peak the day it lands, nothing paid");
            let mut later = g.clone();
            days(&r, &mut later, lasts / 2);
            assert!(near(atlas::effect(&later, action), f(size).mul_ratio((lasts - lasts / 2) as i64, lasts as i64)));
            days(&r, &mut later, lasts - lasts / 2 - 1);
            assert!(atlas::effect(&later, action) > Fx::ZERO, "still there on its last day");
            days(&r, &mut later, 1);
            assert_eq!(atlas::effect(&later, action), Fx::ZERO, "gone on time");
        }
        assert_eq!(g.career.atlas.landed, 7);
    }
}

/// Under 90 land an action is announced with no price and no effect; his turn passes, with no
/// line, and the cycle goes on.
#[test]
fn under_his_mark_a_turn_passes() {
    let r = rules();
    let mut g = cycling(&r, "89");
    let next = g.career.atlas.next.clone().unwrap();
    assert_eq!((next.price, next.peak), (Fx::ZERO, Fx::ZERO));
    set_land(&mut g, f("300"));
    let (landed, lines) = (g.career.atlas.landed, g.run.activity.len());
    days(&r, &mut g, interval(&r));
    assert_eq!((g.career.atlas.landed, g.run.activity.len()), (landed, lines), "land bought since counts for the next");
    assert_eq!(atlas::effect(&g, atlas::GRID_DISRUPTION), Fx::ZERO);
    let next = g.career.atlas.next.as_ref().unwrap();
    assert_eq!((next.action.as_str(), next.peak), (atlas::LUNAR_FRACKING, f("0.8")));
}

/// Land bought or lost mid-interval moves neither the announced price nor the next spike.
#[test]
fn what_is_announced_stays_until_it_lands() {
    let r = rules();
    let mut g = cycling(&r, "195");
    g.run.research.insert("threat_forecasting".into());
    let before = (g.career.atlas.next.clone(), first_ahead(&r, &g));
    for land in ["300", "0"] {
        set_land(&mut g, f(land));
        assert_eq!((g.career.atlas.next.clone(), first_ahead(&r, &g)), before);
    }
    days(&r, &mut g, interval(&r));
    assert_eq!(atlas::effect(&g, atlas::GRID_DISRUPTION), f("0.425"));
    assert_eq!(g.career.atlas.next.as_ref().unwrap().price, Fx::ZERO, "the one after: today's land");
}

/// (from, size, full) of the next action's spike on his timeline.
fn first_ahead(r: &Rules, g: &GameState) -> (u64, Fx, Fx) {
    let v = r.view(g).atlas.unwrap().timeline.unwrap();
    v.spikes.iter().find(|s| s.from > 0).map(|s| (s.from, s.size, s.full)).unwrap()
}

/// New Insight pays the price at the player's share, never the stock, until it is met; then all
/// of it is the player's. Paid in full the action lands 90% weaker, half paid 45%, unpaid full;
/// its duration stays.
#[test]
fn paying_weakens_the_action_by_the_share_of_the_price_paid() {
    let r = rules();
    for (paid, left) in [("1", "0.1"), ("0.5", "0.55"), ("0", "1")] {
        let mut g = cycling(&r, "300");
        let price = g.career.atlas.next.as_ref().unwrap().price;
        assert_eq!(atlas::share(&g), 100, "all of it by default");
        g.run.resources.insert(INSIGHT.into(), f("5000"));
        income::produce(&r, &mut g, "test", INSIGHT, price * f(paid));
        assert_eq!(g.amount(INSIGHT), f("5000"), "from new Insight, not the stock");
        assert_eq!(g.career.atlas.next.as_ref().unwrap().paid, price * f(paid));
        if paid == "1" {
            income::produce(&r, &mut g, "test", INSIGHT, f("10"));
            assert_eq!(g.amount(INSIGHT), f("5010"), "paid off: the stock grows again");
            assert_eq!(atlas::share(&g), 100, "the setting doesn't move");
        }
        days(&r, &mut g, interval(&r));
        assert!(near(atlas::effect(&g, atlas::GRID_DISRUPTION), f("0.6") * f(left)), "paid {paid}");
        assert_eq!(g.career.atlas.effects[atlas::GRID_DISRUPTION].days, 274);
        assert_eq!(atlas::owed(&g), price, "the next price is asked afresh");
        assert_eq!(g.career.atlas.last_share, f(paid));
    }
}

#[test]
fn the_share_is_set_from_0_to_100_and_waits_for_insight() {
    let r = rules();
    let mut g = cycling(&r, "300");
    let set = |g: &mut GameState, percent| r.apply(g, &Action::SetAtlasShare { percent });
    set(&mut g, 25).unwrap();
    income::produce(&r, &mut g, "test", INSIGHT, f("40"));
    assert_eq!((g.amount(INSIGHT), g.career.atlas.next.as_ref().unwrap().paid), (f("30"), f("10")));
    set(&mut g, 0).unwrap();
    income::produce(&r, &mut g, "test", INSIGHT, f("40"));
    assert_eq!(g.amount(INSIGHT), f("70"));
    assert!(set(&mut g, 101).is_err());
    set(&mut g, 100).unwrap();
    assert_eq!(g.career.atlas.share, None);
    g.career.flags.remove(crate::modules::cortex::UNLOCK_FLAG);
    assert!(set(&mut g, 50).unwrap_err().contains("Artificial Cognition"));
    let v = r.view(&g).atlas.unwrap();
    assert_eq!(v.share_blocked, Some("Complete Artificial Cognition to share Insight with ATLAS"));
    let landed = g.career.atlas.landed;
    days(&r, &mut g, interval(&r));
    assert_eq!(g.career.atlas.landed, landed + 1, "he acts all the same");
}

/// `pay atlas N%` sets the share, bare `pay atlas` all of it, over 100% is an error.
#[test]
fn the_pay_atlas_line_sets_the_share() {
    use crate::program_text::parse_line;
    use crate::tests::support::{put, put_ok};
    let r = rules();
    let mut g = cycling(&r, "300");
    let line = |s: &str| vec![crate::state::Entry::new(parse_line(s).unwrap().0)];
    g.career.flags.insert(crate::modules::programs::LOGIC_FLAG.into());
    super::open_if(&mut g);
    g.run.programs[0].processors = 1;
    put_ok(&r, &mut g, line("pay atlas 30%"));
    r.advance(&mut g, 1);
    assert_eq!(atlas::share(&g), 30);
    put_ok(&r, &mut g, line("pay atlas"));
    r.advance(&mut g, 2);
    assert_eq!(atlas::share(&g), 100);
    assert!(put(&r, &mut g, line("pay atlas 101%")).is_err());
    // 483 (Matt): a variable over 100 is capped at 100, as `send science <variable>` is.
    super::open_meta(&mut g);
    r.apply(&mut g, &Action::SetVariable { name: "SHARE".into(), value: f("400").into() }).unwrap();
    let entries = crate::tests::support::lines(&r, &g, "pay atlas 20%\npay atlas SHARE%");
    put_ok(&r, &mut g, entries);
    r.advance(&mut g, 1);
    assert_eq!(atlas::share(&g), 20);
    r.advance(&mut g, 1);
    assert_eq!(super::outcomes(&g)[1], Some(crate::state::LineOutcome::Ran));
    assert_eq!(atlas::share(&g), 100, "capped");
    // A line saved before 477 may ask for more: kept as text with its error, its program whole.
    put_ok(&r, &mut g, line("pay atlas 90%"));
    let mut v = serde_json::to_value(&g).unwrap();
    v["run"]["programs"][0]["entries"][0]["amount"] = serde_json::json!({"n": 400});
    let old: GameState = serde_json::from_value(v).unwrap();
    let kept = &old.run.programs[0].entries;
    assert_eq!(kept[0].op, crate::state::Op::Unparsed { text: "pay atlas 400%".into() });
    let block = crate::modules::programs::Block::default();
    let lists = crate::modules::programs::lists::Lists::of(kept);
    let why = crate::program_text::unparsed_reason(&r, &old, "pay atlas 400%", 0, &block, (&lists, 0));
    assert_eq!(why, atlas::OVER);
}

/// A retirement near the arrival moves the calendar less than a whole gap, and his cycle with it.
#[test]
fn a_gap_the_arrival_cuts_short_moves_his_cycle_as_far_as_the_calendar() {
    let r = rules();
    let mut g = super::revealed(&r, 1);
    set_land(&mut g, f("300"));
    days(&r, &mut g, 1);
    let t = g.saga.timeline.as_mut().unwrap();
    t.day = t.arrival - 101;
    let before = atlas::countdown(&g).unwrap();
    crate::modules::career::retire(&r, &mut g, false);
    let t = g.saga.timeline.as_ref().unwrap();
    assert_eq!(t.day, t.arrival - 1);
    assert_eq!(atlas::countdown(&g), Some(before - 100));
}

/// The cycle runs on by the calendar through a retirement's gap, where no land is owned.
#[test]
fn the_cycle_runs_through_the_gap_with_no_land() {
    let r = rules();
    let mut g = cycling(&r, "300");
    r.apply(&mut g, &Action::SetAtlasShare { percent: 40 }).unwrap();
    let i = interval(&r);
    // A gap ending inside the Grid disruption's effect: it lands as announced, then falls.
    let mut short = g.clone();
    atlas::gap_days(&r, &mut short, i + 100);
    assert_eq!(atlas::effect(&short, atlas::GRID_DISRUPTION), f("0.6").mul_ratio(174, 274));
    assert_eq!(atlas::countdown(&short), Some(i - 100));
    assert_eq!(short.career.atlas.next.as_ref().unwrap().price, Fx::ZERO, "no land in the gap");
    // The same as day by day, over a whole gap.
    let gap = r.p.career.gap_days;
    let mut by_day = g.clone();
    for _ in 0..gap {
        atlas::gap_days(&r, &mut by_day, 1);
    }
    atlas::gap_days(&r, &mut g, gap);
    assert_eq!(g.career.atlas, by_day.career.atlas);
    assert_eq!(atlas::countdown(&g), Some(i - gap % i), "never shifted");
    assert!(g.career.atlas.effects.is_empty());
    assert_eq!(atlas::share(&g), 40, "the setting is the career's");
}

/// Land rush multiplies the land price; Grid disruption takes its share of every energy
/// source's output, up to the energy there; Lunar fracking cuts what Excavators make, not
/// bought regolith; the Excavator's card shows it.
#[test]
fn each_effect_bites_its_part_of_the_economy() {
    let r = rules();
    let mut g = cycling(&r, "300");
    g.career.atlas.effects.clear();
    let effect = |v: &str| crate::state::AtlasEffect { peak: f(v), full: f(v), left: 100, days: 100 };
    let price = economy::land_price(&r, &g);
    g.career.atlas.effects.insert(atlas::LAND_RUSH.into(), effect("1.7"));
    assert_eq!(economy::land_price(&r, &g), price * f("2.7"));

    g.run.buildings.insert("excavator".into(), Holding::starting(4));
    let made = |g: &GameState| {
        let v = r.view(g);
        let b = v.buildings.iter().find(|b| b.id == "excavator").unwrap();
        b.lines.iter().find(|l| l.kind == "produces").unwrap().math.value
    };
    let before = made(&g);
    g.career.atlas.effects.insert(atlas::LUNAR_FRACKING.into(), effect("0.8"));
    assert!(near(made(&g), before * f("0.2")));
    g.run.resources.insert("regolith".into(), Fx::ZERO);
    g.run.resources.insert(economy::ENERGY.into(), f("100"));
    economy::produce_free(&r, &mut g);
    economy::resolve(&r, &mut g, Fx::ZERO);
    assert!(near(g.amount("regolith"), before * f("0.8")), "4 Excavators at a fifth");
    let had = g.amount("regolith");
    income::produce(&r, &mut g, "buy_regolith", "regolith", Fx::ONE);
    assert_eq!(g.amount("regolith"), had + Fx::ONE, "bought regolith is untouched");

    g.career.atlas.effects.insert(atlas::GRID_DISRUPTION.into(), effect("0.4"));
    g.run.resources.insert(economy::ENERGY.into(), f("50"));
    atlas::drain(&mut g, f("20"));
    assert_eq!(g.amount(economy::ENERGY), f("42"));
    g.run.resources.insert(economy::ENERGY.into(), f("1"));
    atlas::drain(&mut g, f("20"));
    assert_eq!(g.amount(economy::ENERGY), Fx::ZERO, "up to the energy there");
}

/// No talent weakens him; Serenity's cuts the Insight he asks for by a quarter, set when an
/// action is announced (483, Matt).
#[test]
fn a_talent_cuts_his_price_when_an_action_is_announced() {
    let r = rules();
    let mut g = cycling(&r, "300");
    let plain = g.career.atlas.next.as_ref().unwrap().price;
    let strength = atlas::strength(&r, &g);
    for talent in ["serenity-attention", "vigilance-attention", "bridge-rhetoric-vigilance"] {
        g.career.cortex.ranks.insert(talent.into(), 1);
    }
    g.run.ideology.insert("nationalist".into(), f("100000"));
    assert_eq!(atlas::strength(&r, &g), strength);
    assert_eq!(g.career.atlas.next.as_ref().unwrap().price, plain, "the announced price stands");
    let mut without = g.clone();
    without.career.cortex.ranks.clear();
    days(&r, &mut g, interval(&r));
    days(&r, &mut without, interval(&r));
    let next = |g: &GameState| g.career.atlas.next.clone().unwrap();
    assert!(near(next(&g).price, next(&without).price * f("0.75")));
    assert_eq!(next(&g).peak, next(&without).peak);
}

/// His timeline: the next spike follows what is paid, not the share set; the later ones the
/// share of the last price paid, or this one's once higher; all only with Threat Forecasting.
#[test]
fn his_timeline_follows_what_is_paid() {
    let r = rules();
    let mut g = cycling(&r, "300");
    let v = r.view(&g).atlas.unwrap();
    assert!(v.countdown.is_some() && v.next_action.is_none() && v.timeline.is_none());
    g.run.research.insert("threat_forecasting".into());
    let i = interval(&r);
    let spikes = |g: &GameState| r.view(g).atlas.unwrap().timeline.unwrap().spikes;
    let ahead = |g: &GameState| spikes(g).into_iter().filter(|s| s.from > 0).collect::<Vec<_>>();
    assert_eq!(r.view(&g).atlas.unwrap().next_action, Some(atlas::GRID_DISRUPTION));
    let s = ahead(&g);
    assert_eq!(s.iter().map(|x| x.from).collect::<Vec<_>>(), (1..=4).map(|k| k * i).collect::<Vec<_>>());
    assert_eq!(
        s.iter().map(|x| x.action).collect::<Vec<_>>()[..3],
        [atlas::ACTIONS[1], atlas::ACTIONS[2], atlas::ACTIONS[0]]
    );
    assert!(s.iter().all(|x| x.height == Fx::ONE && x.full_height == Fx::ONE && x.to == x.from + 274));
    // The Land rush under way: from today, what is left of it.
    let now = &spikes(&g)[0];
    assert_eq!((now.action, now.from, now.size), (atlas::LAND_RUSH, 0, atlas::effect(&g, atlas::LAND_RUSH)));

    r.apply(&mut g, &Action::SetAtlasShare { percent: 10 }).unwrap();
    assert_eq!(ahead(&g)[0].size, f("0.6"), "never the slider");
    let half = atlas::owed(&g) * f("5");
    income::produce(&r, &mut g, "test", INSIGHT, half);
    let s = ahead(&g);
    assert!(near(s[0].size, f("0.33")) && s[0].full == f("0.6"));
    assert!(near(s[1].size, f("0.44")), "the later ones at this price's share, once higher");
    days(&r, &mut g, i);
    assert!(near(ahead(&g)[0].size, f("0.8")), "nothing paid yet toward the next");
    assert!(near(ahead(&g)[1].size, f("1.65")), "the last price's share");
    set_land(&mut g, f("50"));
    assert_eq!(ahead(&g).len(), 1, "too little land today: only the one announced");
}

/// The view's price, what is paid and what a day would cover it.
#[test]
fn the_card_says_what_would_cover_the_price() {
    let r = rules();
    let mut g = cycling(&r, "300");
    income::produce(&r, &mut g, "test", INSIGHT, f("732"));
    let v = r.view(&g).atlas.unwrap();
    assert_eq!((v.price, v.paid, v.owed), (f("1464"), f("732"), f("732")));
    assert_eq!((v.cut, v.full_cut), (f("0.45"), f("0.9")));
    // 183 days to go, the landing day's Insight too late.
    assert_eq!(v.a_day, Some(f("732").mul_ratio(1, 182)));
    days(&r, &mut g, interval(&r) - 1);
    assert_eq!(r.view(&g).atlas.unwrap().a_day, None, "he acts before the next day's Insight");
}

/// A save from before 477 loads: his old countdown, effects, account and rolled action are
/// dropped, and his cycle starts afresh, since he had noticed the player.
#[test]
fn a_save_from_before_the_cycle_starts_it_afresh() {
    let r = rules();
    let mut g = act2(&r, f("300"));
    g.run.buildings.insert("excavator".into(), Holding::starting(2));
    let mut v: serde_json::Value = serde_json::from_str(&g.to_json()).unwrap();
    v["run"]["buildings"]["excavator"]["fracked"] = 1.into();
    let old = r#"{"charge":"12.5","interval":200,"next":{"action":"lunar_fracking","target":"excavator"},
        "acted":4,"land_rush":"300","grid_drain":"0.4","fracks":[{"building":"excavator","copies":1,"days":"90"}],
        "last_land_price":"100","rate":"2","ask":"1.5","paid":"3","asked":"4","due":"4","days":3,
        "settled":{"days":2,"ask":"1","paid":"1","calm":"0.9"},"tally":{"ask":"9","paid":"8","calm":"0.9"},
        "noticed":77,"calm":"0.9"}"#;
    v["career"]["atlas"] = serde_json::from_str(old).unwrap();
    let mut g = GameState::from_json(&v.to_string()).unwrap();
    assert_eq!(g.career.atlas, crate::state::Atlas { noticed: Some(77), ..Default::default() });
    assert_eq!(g.active("excavator"), 2);
    r.view(&g);
    days(&r, &mut g, 1);
    let next = g.career.atlas.next.as_ref().unwrap();
    assert_eq!((next.action.as_str(), next.until), (atlas::LAND_RUSH, interval(&r)));
    assert_eq!(GameState::from_json(&g.to_json()).unwrap(), g, "and a new save keeps all of it");
}

/// Land owned counts the land under paid copies, not free ones.
#[test]
fn land_owned_counts_land_under_paid_copies() {
    let r = rules();
    let mut g = act2(&r, f("10"));
    let b = crate::content::content().buildings.iter().find(|b| b.land > 0).unwrap();
    let mut h = Holding::starting(3);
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
    g.career.flags.insert(atlas::FROM_FLAG.into());
    g.run.buildings.clear();
    g.run.buildings.insert("fuel_cell".into(), Holding::starting(4));
    g.run.resources.insert("propellant".into(), f("100"));
    g.run.resources.insert(economy::ENERGY.into(), Fx::ZERO);
    let half = crate::state::AtlasEffect { peak: f("0.5"), full: f("0.5"), left: 100, days: 100 };
    g.career.atlas.effects.insert(atlas::GRID_DISRUPTION.into(), half);
    r.advance(&mut g, 1);
    let flow = |src: &str| g.run.today.flows[economy::ENERGY].get(src).copied().unwrap_or_default();
    let made = flow("building:fuel_cell").produced;
    assert!(made > Fx::ZERO, "the Fuel Cells ran");
    assert_eq!(flow("atlas").consumed, made * f("0.5"), "half the Fuel Cells' energy drained");

    // The timeline's count of Insight paid.
    let mut g = super::revealed(&r, 3);
    g.career.flags.insert(crate::modules::cortex::UNLOCK_FLAG.into());
    set_land(&mut g, f("300"));
    days(&r, &mut g, 1);
    let owed = atlas::owed(&g);
    assert!(owed > Fx::ZERO);
    income::produce(&r, &mut g, "test", INSIGHT, owed * f("2"));
    assert_eq!(g.saga.timeline.as_ref().unwrap().atlas_paid, owed);
    // 398: Insight's flows show his share, made by the source and sent to him, netting to
    // what reached the stock; its breakdown row reads "Paid to ATLAS".
    let flow = |src: &str| g.run.today.flows[INSIGHT].get(src).copied().unwrap_or_default();
    assert_eq!((flow("test").produced, flow(atlas::PAID_SOURCE).consumed), (owed * f("2"), owed));
    let v = r.view(&g);
    let b = v.breakdown.iter().find(|b| b.resource == INSIGHT).expect("Insight has a breakdown");
    let row = b.rows.iter().find(|x| x.source == atlas::PAID_SOURCE).expect("a Paid to ATLAS row");
    assert_eq!(row.label, "Paid to ATLAS");
}
