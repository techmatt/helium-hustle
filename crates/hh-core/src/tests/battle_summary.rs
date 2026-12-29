//! The battle summary (273, in points since 528; docs/ui/battle-summary.md): its rows, why a wave
//! was lost, the odds shown and what would have helped.

use super::arrival::{later, revealed, STRONG};
use super::support::cheat;
use super::{f as f_, rules};
use crate::action::Cheat;
use crate::modules::arrival;
use crate::{Fx, Rules};

/// Each column's rows add up to its total, which is the strength as shown (528).
fn adds_up(s: &crate::view::BattleSummary) {
    for (rows, total, strength) in
        [(&s.earth.rows, s.earth.total, s.earth.strength), (&s.swarm.rows, s.swarm.total, s.swarm.strength)]
    {
        assert_eq!(rows.iter().map(|x| x.points).sum::<i64>(), total, "{rows:?}");
        assert_eq!(total, strength.round_whole().floor_int());
        assert!(rows.iter().all(|x| x.points != 0), "no row at 0: {rows:?}");
    }
}

fn row(rows: &[crate::view::Row], key: &str) -> i64 {
    rows.iter().find(|x| x.key == key).map_or(0, |x| x.points)
}

/// A lost wave 1 of `ships` warships, to set as a test needs: as a later timeline's, not endless.
fn lost_fight(r: &Rules, ships: u32) -> crate::state::WaveFight {
    let mut g = revealed(r, 3);
    cheat(r, &mut g, Cheat::Warships { count: ships });
    cheat(r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    let mut f = g.saga.history[0].battles[0].clone();
    f.start.endless = false;
    f
}

/// `f` at intel rank `rank`, its extra units with it.
fn at_rank(r: &Rules, f: &crate::state::WaveFight, rank: u32) -> crate::state::WaveFight {
    let mut f = f.clone();
    f.start.swarm_strength = crate::modules::scouts::arrival_strength(r, rank);
    f.start.extra = arrival::extra(r, rank);
    f
}

/// `f` with whole ships, at the combat strength that puts Earth at `ratio` times wave 1's own
/// strength.
fn at_ratio(r: &Rules, f: &crate::state::WaveFight, ratio: &str) -> crate::state::WaveFight {
    let mut f = f.clone();
    // None recorded is a full hull at any combat strength; the fight's own are full at its own only.
    f.start.hull.clear();
    let now = crate::view::battle_summary(r, &at_rank(r, &f, 0)).ratio;
    f.start.combat_strength = f.start.combat_strength / now * f_(ratio);
    f
}

/// The battle summary (273, in points since 528; docs/ui/battle-summary.md): each side's rows
/// add up to its total; a lost wave says why and what would have helped, a wave won neither.
/// The summaries reach the views: the live arrival's and the ended timeline's.
#[test]
fn the_battle_summary_adds_up_and_says_why_a_wave_was_lost() {
    let r = rules();
    let mut g = later(&r, 3);
    // 337: one ship stands for three, so a third of the old four (rounded down) loses.
    cheat(&r, &mut g, Cheat::Warships { count: 1 });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    let lost = crate::view::battle_summary(&r, &g.saga.history[0].battles[0]);
    assert_eq!((lost.wave, lost.outcome.as_str(), lost.earth.ships), (1, "lost", 1));
    adds_up(&lost);
    assert_eq!(lost.earth.hull_share, Fx::ONE, "a fresh fleet carries its full hull");
    assert_eq!(row(&lost.earth.rows, "hull"), 0, "so no row for it");
    assert_eq!(lost.why, Some("few"), "one ship against wave 1: too few");
    assert_eq!(lost.short, lost.swarm.total - lost.earth.total);
    let v = r.view(&g);
    let end = v.saga.last_end.as_ref().expect("an ended timeline");
    assert_eq!(end.battle_summaries.len(), 1);
    // Timeline 1's first wave says it couldn't be won.
    let mut g = revealed(&r, 3);
    cheat(&r, &mut g, Cheat::Warships { count: 1 });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    assert_eq!(crate::view::battle_summary(&r, &g.saga.history[0].battles[0]).why, Some("endless"));

    let mut g = later(&r, 3);
    cheat(&r, &mut g, Cheat::Warships { count: STRONG });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    let sw = r.view(&g).swarm.into_inner().expect("the swarm view");
    let won = &sw.battle.summaries[0];
    adds_up(won);
    assert_eq!((won.outcome.as_str(), won.why, won.unspent), ("won", None, None));
    assert!(won.helps.is_empty(), "a win names nothing to do");
    assert!(won.earth.strength > won.swarm.strength);
    assert!(won.odds > Fx::ONE.mul_ratio(95, 100), "far ahead: the odds near certain");
}

/// 528: the sentence follows what decided the loss: intel when the wave without it was even or
/// behind, too few ships when it wasn't, damaged ships when full hulls would have evened it,
/// chance when the fleet was ahead. Every case's columns add up, whatever the rounding.
#[test]
fn a_losss_reason_is_what_decided_it() {
    let r = rules();
    let sum = |f: &crate::state::WaveFight| {
        let s = crate::view::battle_summary(&r, f);
        adds_up(&s);
        s
    };
    let fight = lost_fight(&r, 24);
    // Even with the wave itself, then intel rank 4: intel decided it, as in Matt's picture.
    let even = at_ratio(&r, &fight, "1.03");
    let s = sum(&at_rank(&r, &even, 4));
    assert_eq!((s.why, s.even_without_intel), (Some("intel"), true));
    assert_eq!(row(&s.swarm.rows, "wave"), 100, "wave 1 at intel rank 0 reads 100");
    let intel = row(&s.swarm.rows, "intel_units") + row(&s.swarm.rows, "intel_rank");
    let help = |s: &crate::view::BattleSummary, key: &str| s.helps.iter().find(|h| h.key == key).cloned();
    assert_eq!(help(&s, "intel").map(|h| h.points), Some(intel));
    assert!(!sum(&at_rank(&r, &at_ratio(&r, &fight, "1.2"), 4)).even_without_intel, "well ahead without it");
    // Behind the wave itself: too few ships, whatever the intel; at rank 0 no intel row or line.
    let behind = at_ratio(&r, &fight, "0.61");
    assert_eq!(sum(&at_rank(&r, &behind, 4)).why, Some("few"));
    let s = sum(&at_rank(&r, &behind, 0));
    assert_eq!((s.why, s.swarm.rows.len(), help(&s, "intel")), (Some("few"), 1, None));
    // As many more like them as it took: 24 ships at 61, so 16 more (39 of them reach only 99).
    assert_eq!(help(&s, "ships").map(|h| h.count), Some(16));
    // Hurt ships that would have won it whole.
    let mut hurt = at_rank(&r, &even, 0);
    let full = crate::battle::shipped();
    hurt.start.hull = hurt
        .start
        .ships
        .iter()
        .map(|k| crate::battle::full_hull(full, k, hurt.start.combat_strength).mul_ratio(1, 2))
        .collect();
    let s = sum(&hurt);
    assert_eq!(s.why, Some("hull"));
    assert!(row(&s.earth.rows, "hull") < 0, "hull carried in is a loss: {:?}", s.earth.rows);
    // 542: ships enough, but of one color: the mix decided it, by the points it took.
    let mut one = at_rank(&r, &even, 0);
    one.start.ships = vec!["hornet".into(); one.start.ships.len()];
    let one = at_ratio(&r, &one, "0.8");
    let s = sum(&one);
    assert_eq!((s.why, s.earth.mix), (Some("mix"), f_("0.666667")));
    assert_eq!(s.earth.short.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["industry", "society"]);
    // The row is before ship tech and the help line after it, each rounded to a point.
    let took = help(&s, "mix").expect("the mix would have helped").points;
    let tech = s.earth.ship_tech;
    let lost = Fx::from_int(-row(&s.earth.rows, "mix")) * tech;
    assert!(super::support::near(Fx::from_int(took), lost, Fx::ONE + tech), "{took}: {:?}", s.earth.rows);
    // Ahead and lost: chance, and one more ship is the least that would have helped.
    let s = sum(&at_rank(&r, &at_ratio(&r, &fight, "1.4"), 0));
    assert_eq!((s.why, s.short, help(&s, "ships").map(|h| h.count)), (Some("chance"), 0, Some(1)));
    // Timeline 1's endless wave: no odds, and nothing named that would have won it.
    let mut endless = at_rank(&r, &at_ratio(&r, &fight, "1.4"), 4);
    endless.start.endless = true;
    let s = sum(&endless);
    assert_eq!((s.why, s.odds, s.short, s.helps.len()), (Some("endless"), Fx::ZERO, 0, 0));
    // The wave's own ships and intel's are listed apart.
    assert_eq!(s.swarm.extra_by_type.values().sum::<u32>(), s.swarm.extra_units);
    assert_eq!(s.swarm.by_type.values().sum::<u32>() + s.swarm.extra_units, s.swarm.units);
    // Any strength at all: the rows still add up.
    for i in 1..200 {
        let mut x = at_rank(&r, &hurt, i % 7);
        x.start.combat_strength = Fx::ONE.mul_ratio(i64::from(i) * 37, 1000);
        sum(&x);
    }
}

/// 278: the odds are even at ratio 1 and 9 in 10 at `ratio_for_90` (281: the battle's own
/// spread, no hidden luck).
#[test]
fn odds_follow_the_ratio() {
    let r = rules();
    let p = &r.p.arrival;
    let near = |a: Fx, b: Fx| super::support::near(a, b, Fx::ONE.mul_ratio(5, 10_000));
    assert!(near(arrival::win_odds(&r, Fx::ONE), Fx::ONE.mul_ratio(1, 2)));
    assert!(near(arrival::win_odds(&r, p.ratio_for_90), Fx::ONE.mul_ratio(9, 10)));
    assert!(arrival::win_odds(&r, Fx::ONE.mul_ratio(4, 5)) < Fx::ONE.mul_ratio(2, 10));
}

/// 319 (Matt, Dec 9: skill shows): within a timeline, one more ship of any type, or more ship
/// tech, raises the summary's shown odds.
#[test]
fn more_ships_or_ship_tech_raise_the_shown_odds() {
    let r = rules();
    let mut g = revealed(&r, 3);
    cheat(&r, &mut g, Cheat::Warships { count: 8 });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    let mut f = g.saga.history[0].battles[0].clone();
    f.start.hull.clear();
    // A later timeline's: timeline 1's shows no odds.
    f.start.endless = false;
    // The same fleet at the combat strength that makes it an even fight.
    let even = crate::view::battle_summary(&r, &f).ratio;
    f.start.combat_strength = f.start.combat_strength / even;
    let base = crate::view::battle_summary(&r, &f);
    assert!(base.odds > Fx::ONE.mul_ratio(4, 10) && base.odds < Fx::ONE.mul_ratio(6, 10), "even: {:?}", base.odds);
    for t in crate::battle::shipped().cfg.ships.iter().map(|s| &s.id) {
        let mut more = f.clone();
        more.start.ships.push(t.clone());
        let s = crate::view::battle_summary(&r, &more);
        assert!(s.odds > base.odds, "one more {t} raises the odds");
    }
    let mut tech = f.clone();
    tech.start.combat_strength = tech.start.combat_strength.mul_ratio(11, 10);
    assert!(crate::view::battle_summary(&r, &tech).odds > base.odds, "ship tech raises the odds");
}

/// 528: each lever's line is the points it could still have added, most first, left out when
/// small. The credits held show when they covered the cheapest ship.
#[test]
fn a_loss_says_what_would_have_helped_in_points() {
    let r = rules();
    let mut f = lost_fight(&r, 4);
    let l = f.levers.as_mut().expect("the fight keeps its levers");
    l.ship_tech_most = l.ship_tech.mul_ratio(12, 10);
    l.shipyard_most = l.shipyard.mul_ratio(15, 10);
    let d = &mut l.day;
    assert!(d.per_point > Fx::ZERO, "a ship point buys some strength");
    d.made = f_("20000");
    d.made_full = f_("40000");
    let (per_point, combat) = (d.per_point, f.start.combat_strength);
    let s = crate::view::battle_summary(&r, &f);
    let points = |s: &crate::view::BattleSummary, key: &str| s.helps.iter().find(|h| h.key == key).map(|h| h.points);
    let whole = |x: Fx| x.round_whole().floor_int();
    assert_eq!(points(&s, "ship_tech"), Some(whole(s.earth.strength.mul_ratio(2, 10))));
    assert_eq!(points(&s, "shipyard_output"), Some(whole(f_("10000") * per_point * s.earth.mix * combat)));
    assert_eq!(points(&s, "alert_level"), Some(whole(f_("20000") * per_point * s.earth.mix * combat)));
    assert!(s.helps.windows(2).all(|w| w[0].points >= w[1].points), "most first: {:?}", s.helps);
    // Nothing left to raise: no line.
    let l = f.levers.as_mut().unwrap();
    (l.ship_tech_most, l.shipyard_most) = (l.ship_tech, l.shipyard);
    let d = &mut l.day;
    d.made_full = d.made;
    (d.credits, d.cheapest_ship) = (f_("36000"), Some(f_("36000")));
    (d.jammer, d.vigilance) = (true, false);
    let s = crate::view::battle_summary(&r, &at_rank(&r, &f, 2));
    assert_eq!(s.helps.iter().filter(|h| !["ships", "mix", "intel"].contains(&h.key)).count(), 0, "{:?}", s.helps);
    assert_eq!(s.swarm.intel_ways, ["swarm_jammer"], "only the way already met");
    assert_eq!(s.unspent, Some(f_("36000")));
    f.levers.as_mut().unwrap().day.credits = f_("35999");
    assert_eq!(crate::view::battle_summary(&r, &f).unspent, None, "short of the cheapest ship");
}
