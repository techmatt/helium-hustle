//! The battle summary (273, in points since 528; docs/ui/battle-summary.md): its rows, why a wave
//! was lost, how the wave looked and what would have helped; and the battle ahead (555).

use super::arrival::{later, revealed, STRONG};
use super::support::cheat;
use super::{f as f_, rules};
use crate::action::Cheat;
use crate::modules::arrival::{self, Looks};
use crate::modules::scouts;
use crate::{Fx, Rules};

/// Each column's rows add up to its total, which is the strength as shown (528).
fn adds_up(s: &crate::view::BattleSummary) {
    for (rows, total, strength) in
        [(&s.earth.rows, s.earth.total, s.earth.strength), (&s.swarm.rows, s.swarm.total, s.swarm.strength)]
    {
        assert_eq!(rows.iter().map(|x| x.points).sum::<i64>(), total, "{rows:?}");
        // Reinforcements (605) are in the column and its total, not in the strength.
        assert_eq!(total - row(rows, "reinforcements"), strength.round_whole().floor_int());
        assert!(rows.iter().all(|x| x.points != 0), "no row at 0: {rows:?}");
    }
}

fn row(rows: &[crate::view::Row], key: &str) -> i64 {
    rows.iter().find(|x| x.key == key).map_or(0, |x| x.points)
}

/// Wave 1 fought by `ships` warships and recorded as lost, whatever came of it, to set as a test needs.
fn lost_fight(r: &Rules, ships: u32) -> crate::state::WaveFight {
    let mut g = revealed(r, 3);
    cheat(r, &mut g, Cheat::Warships { count: ships });
    cheat(r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    let now = g.saga.timeline.as_ref().and_then(|t| t.battle.fights.first());
    let mut f = now.unwrap_or_else(|| &g.saga.history[0].battles[0]).clone();
    f.outcome = "lost".into();
    f
}

/// Timeline 1's certain fall, to wave 2 (625), with `ships` fresh warships meeting it, as it was recorded.
fn timeline_1_fall(r: &Rules, ships: u32) -> crate::state::WaveFight {
    let mut g = revealed(r, 3);
    cheat(r, &mut g, Cheat::Warships { count: STRONG });
    cheat(r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, arrival::gap_days(r));
    let sw = &mut g.saga.timeline.as_mut().expect("wave 1 beaten").swarm;
    sw.ships.clear();
    sw.building.clear();
    cheat(r, &mut g, Cheat::Warships { count: ships });
    r.advance(&mut g, 1);
    g.saga.history[0].battles[1].clone()
}

/// 605: a fight records how many times timeline 1's wave 2 came again, counted here from the battle's
/// own arrivals; the summary's swarm then reads above the fleet.
#[test]
fn timeline_1s_reinforcements_are_counted_as_they_came() {
    let r = rules();
    let rules = crate::battle::shipped();
    let f = timeline_1_fall(&r, 36);
    let mut b = crate::battle::new_battle(rules, &f.start).unwrap();
    let mut came = std::collections::BTreeSet::new();
    while b.outcome.is_none() {
        crate::battle::step(rules, &mut b);
        if b.wave_size > 0 {
            came.insert(b.wave_arrived_at);
        }
    }
    assert!(f.came_again > 1, "36 ships clear the second group too: {}", f.came_again);
    assert_eq!(f.came_again as usize, came.len() - 1);
    let s = crate::view::battle_summary(&r, &f);
    adds_up(&s);
    // 612: the row is the groups after the first, each 1.25 times the one before.
    let groups: Vec<i64> = s.swarm.groups.iter().map(|x| x.points).collect();
    assert_eq!((groups.len(), groups[0]), (came.len(), s.swarm.wave_total));
    assert_eq!(row(&s.swarm.rows, "reinforcements"), groups[1..].iter().sum::<i64>());
    for (k, g) in s.swarm.groups.iter().enumerate() {
        let want = s.swarm.strength.to_f64() * libm::pow(1.25, k as f64);
        assert!((g.points as f64 - want).abs() <= 0.51, "group {k}: {} for {want}", g.points);
    }
    assert_eq!(s.why, Some("reinforcements"));
    // 625: credits that could have paid for a ship are not named where no ship was enough.
    let mut rich = f.clone();
    let d = &mut rich.levers.as_mut().expect("recorded").day;
    (d.credits, d.cheapest_ship) = (f_("36000"), Some(f_("36000")));
    assert_eq!(crate::view::battle_summary(&r, &rich).unspent, None);
    assert!(s.swarm.total > s.earth.total, "{} against {}", s.swarm.total, s.earth.total);
}

/// `f` at intel rank `rank`.
fn at_rank(r: &Rules, f: &crate::state::WaveFight, rank: u32) -> crate::state::WaveFight {
    let mut f = f.clone();
    f.start.swarm_strength = crate::modules::scouts::arrival_strength(r, rank);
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
    // Timeline 1's fall to the first group: the reason any other loss gets (605).
    let first = timeline_1_fall(&r, 1);
    let s = crate::view::battle_summary(&r, &first);
    assert_eq!((first.came_again, s.why, s.swarm.total), (0, Some("few"), s.swarm.wave_total));
    assert_eq!((s.looks, s.short, s.helps.len()), (None, 0, 0), "nothing would have been enough");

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
    assert_eq!(won.looks, Some(Looks::Clear), "far ahead");
    assert!(won.left > won.earth.strength.mul_ratio(9, 10) && won.left < won.earth.strength, "{:?}", won.left);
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
    assert_eq!(row(&s.swarm.rows, "wave"), 130, "wave 1 at intel rank 0 reads 130");
    let intel = row(&s.swarm.rows, "intel_rank");
    let help = |s: &crate::view::BattleSummary, key: &str| s.helps.iter().find(|h| h.key == key).cloned();
    assert_eq!(help(&s, "intel").map(|h| h.points), Some(intel));
    assert!(!sum(&at_rank(&r, &at_ratio(&r, &fight, "1.2"), 4)).even_without_intel, "well ahead without it");
    // Behind the wave itself: too few ships, whatever the intel; at rank 0 no intel row or line.
    let behind = at_ratio(&r, &fight, "0.61");
    assert_eq!(sum(&at_rank(&r, &behind, 4)).why, Some("few"));
    let s = sum(&at_rank(&r, &behind, 0));
    assert_eq!((s.why, s.swarm.rows.len(), help(&s, "intel")), (Some("few"), 1, None));
    // As many more like them as it took: 24 ships at 79 (0.61 of 130), so 16 more (39 of them reach only 129).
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
    assert_eq!(s.why, Some("mix"));
    assert!(super::support::near(s.earth.mix, f_("0.57735"), f_("0.00001")), "{:?}", s.earth.mix);
    // Its strength in each color combines to its total (555).
    let colors: Vec<Fx> = s.earth.colors.iter().map(|c| c.strength).collect();
    assert_eq!((colors[0], colors[2]), (Fx::ZERO, Fx::ZERO));
    let combined = crate::math::soft_mean(&colors, &[Fx::ONE; 3], full.cfg.colors.mix_power);
    assert!(super::support::near(combined, s.earth.strength, f_("0.001")), "{colors:?} {:?}", s.earth.strength);
    assert_eq!(s.earth.short.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["industry", "society"]);
    // The row is before ship tech and the help line after it, each rounded to a point.
    let took = help(&s, "mix").expect("the mix would have helped").points;
    let tech = s.earth.ship_tech;
    let lost = Fx::from_int(-row(&s.earth.rows, "mix")) * tech;
    assert!(super::support::near(Fx::from_int(took), lost, Fx::ONE + tech), "{took}: {:?}", s.earth.rows);
    // Ahead and lost: chance, and one more ship is the least that would have helped.
    let s = sum(&at_rank(&r, &at_ratio(&r, &fight, "1.4"), 0));
    assert_eq!((s.why, s.short, help(&s, "ships").map(|h| h.count)), (Some("chance"), 0, Some(1)));
    // Timeline 1's endless wave: no word on how it looked, and nothing named that would have won it.
    let mut endless = at_rank(&r, &at_ratio(&r, &fight, "1.4"), 4);
    endless.start.endless = true;
    endless.came_again = 0;
    let s = sum(&endless);
    assert_eq!((s.why, s.looks, s.left, s.short, s.helps.len()), (Some("intel"), None, Fx::ZERO, 0, 0));
    // The wave came again twice: a row of the wave with its intel, 1.25 times and 1.5625 times (612), and
    // that is why (605).
    endless.came_again = 2;
    let again = sum(&endless);
    assert_eq!((again.why, again.looks, again.short, again.helps.len()), (Some("reinforcements"), None, 0, 0));
    let more: i64 = again.swarm.groups[1..].iter().map(|x| x.points).sum();
    assert!((more as f64 - 2.8125 * s.swarm.strength.to_f64()).abs() <= 1.01, "{more}: {:?}", again.swarm.groups);
    assert_eq!(again.swarm.rows.last().map(|x| (x.key, x.points)), Some(("reinforcements", more)));
    assert_eq!((again.swarm.total, again.swarm.wave_total), (s.swarm.total + more, s.swarm.total));
    assert_eq!(
        (again.ratio, again.swarm.strength),
        (s.ratio, s.swarm.strength),
        "the wave's strength stays the wave's"
    );
    // The same ships at any rank.
    assert_eq!(s.swarm.by_type, sum(&at_rank(&r, &endless, 0)).swarm.by_type);
    assert_eq!(s.swarm.by_type.values().sum::<u32>(), s.swarm.units);
    // Any strength at all: the rows still add up.
    for i in 1..200 {
        let mut x = at_rank(&r, &hurt, i % 7);
        x.start.combat_strength = Fx::ONE.mul_ratio(i64::from(i) * 37, 1000);
        sum(&x);
    }
}

/// 555 (Matt): a wave leaves `(F^e − W^e)^(1/e)` of a fleet, none when it is as strong, and its word
/// goes by the ratio of the two; the gap's repair adds a little, never past the fleet as it was.
#[test]
fn a_wave_leaves_less_of_a_fleet_the_closer_it_is() {
    let r = rules();
    let p = &r.p.arrival;
    let w = Fx::from_int(100);
    let left = |f: i64| arrival::strength_left(&r, Fx::from_int(f), w);
    assert_eq!([left(0), left(90), left(100)], [Fx::ZERO; 3]);
    assert!(left(101) > Fx::ZERO && left(110) < left(120) && left(300) < Fx::from_int(300));
    let e = p.left_power.to_f64();
    let want = libm::pow(libm::pow(150.0, e) - libm::pow(100.0, e), 1.0 / e);
    assert!((left(150).to_f64() - want).abs() < 0.001, "{:?} {want}", left(150));
    // The plain square law, for the shape: 125 against 100 leaves 75.
    assert_eq!(crate::math::strength_left(Fx::from_int(125), w, Fx::from_int(2)).round_whole(), Fx::from_int(75));
    assert_eq!(arrival::strength_left(&r, w, Fx::ZERO), w, "no wave takes nothing");
    let looks = |x: Fx| arrival::looks(&r, w * x, w);
    assert_eq!([looks(p.looks_clear), looks(p.looks_lost)], [Looks::Clear, Looks::Close]);
    assert_eq!([looks(p.looks_clear - Fx::EPSILON), looks(p.looks_lost - f_("0.01"))], [Looks::Close, Looks::Lost]);
    assert_eq!(arrival::looks(&r, Fx::ZERO, Fx::ZERO), Looks::Lost, "no fleet wins nothing");
    let mended = arrival::strength_mended(&r, left(150), Fx::from_int(150));
    assert!(mended > left(150) && mended < Fx::from_int(150));
    assert_eq!(arrival::strength_mended(&r, f_("99.9"), w), w);
}

/// 319 (Matt, Dec 9: skill shows): within a timeline, one more ship of any type, or more ship
/// tech, raises the strength shown.
#[test]
fn more_ships_or_ship_tech_raise_the_shown_strength() {
    let r = rules();
    let mut f = lost_fight(&r, 8);
    f.start.hull.clear();
    let base = crate::view::battle_summary(&r, &f).earth.strength;
    for t in crate::battle::shipped().cfg.ships.iter().map(|s| &s.id) {
        let mut more = f.clone();
        more.start.ships.push(t.clone());
        assert!(crate::view::battle_summary(&r, &more).earth.strength > base, "one more {t}");
    }
    f.start.combat_strength = f.start.combat_strength.mul_ratio(11, 10);
    assert!(crate::view::battle_summary(&r, &f).earth.strength > base, "ship tech");
}

/// 555 (Matt): the battle ahead: none in timeline 1; after its fall wave 1 with its strength at
/// today's intel and what it would leave, waves 2 and 3 unknown and nothing past them; a wave met in
/// any timeline carries what the one before left; a wave beaten this timeline is only beaten.
#[test]
fn the_battle_ahead_shows_the_waves_met_and_no_other() {
    let r = rules();
    let mut g = revealed(&r, 3);
    g.career.flags.insert(scouts::SEEN_FLAG.into());
    let swarm = |g: &crate::GameState| r.view(g).swarm.into_inner().expect("the swarm view");
    let ahead = |g: &crate::GameState| swarm(g).battle.ahead.expect("the battle ahead");
    cheat(&r, &mut g, Cheat::Warships { count: 4 });
    assert!(swarm(&g).battle.ahead.is_none(), "timeline 1: no wave met");
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    assert_eq!(g.saga.ended, 1);
    cheat(&r, &mut g, Cheat::Warships { count: 12 });
    let a = ahead(&g);
    assert_eq!(a.waves.iter().map(|w| w.state).collect::<Vec<_>>(), ["ahead", "unknown", "unknown"]);
    assert_eq!((a.ships, a.strength), (12, scouts::fleet_strength(&r, &g)));
    let w1 = &a.waves[0];
    assert_eq!(
        (w1.strength, w1.base, w1.fleet),
        (Some(scouts::wave_strength(&r, &g, 1)), w1.strength, Some(a.strength))
    );
    assert_eq!(w1.left, Some(arrival::strength_left(&r, a.strength, w1.strength.unwrap())));
    for w in &a.waves[1..] {
        assert_eq!((w.strength, w.base, w.fleet, w.left, w.looks), (None, None, None, None, None));
    }
    let sw = swarm(&g);
    assert_eq!(sw.battle.makeup.iter().map(|m| m.wave).collect::<Vec<_>>(), [1], "nor does the matchup tell of them");
    // Intel makes the wave shown stronger, and says by how much (599: the matchup card alike).
    let mut known = g.clone();
    known.saga.timeline.as_mut().unwrap().swarm.intel = r.p.scouts.intel_per_rank.mul_int(2);
    let w = &ahead(&known).waves[0];
    assert_eq!(w.base, w1.strength);
    let sw = swarm(&known);
    assert_eq!((Some(sw.battle.makeup[0].base), Some(sw.battle.makeup[0].strength)), (w.base, w.strength));
    assert!(super::support::near(w.strength.unwrap(), w.base.unwrap() * sw.strength, f_("0.01")));
    // Every wave met in an earlier timeline: each meets what the last left, repaired.
    let history = std::sync::Arc::make_mut(&mut g.saga.history);
    for wave in [2, 3] {
        let mut f = history[0].battles[0].clone();
        f.wave = wave;
        history[0].battles.push(f);
    }
    cheat(&r, &mut g, Cheat::Warships { count: 12 });
    let a = ahead(&g);
    assert!(a.waves.iter().all(|w| w.state == "ahead"));
    let mended = arrival::strength_mended(&r, a.waves[0].left.unwrap(), a.strength);
    assert_eq!(a.waves[1].fleet, Some(mended));
    // A fleet too weak for the first: no estimate past it, but the waves' strengths stay.
    let mut weak = g.clone();
    weak.saga.timeline.as_mut().unwrap().swarm.ships.truncate(1);
    let a = ahead(&weak);
    assert_eq!((a.waves[0].left, a.waves[0].looks), (Some(Fx::ZERO), Some(Looks::Lost)));
    assert!(a.waves[1..].iter().all(|w| w.strength.is_some() && w.fleet.is_none() && w.left.is_none()));
    // The arrival itself: a wave beaten is only that, the next meets the fleet as it stands.
    cheat(&r, &mut g, Cheat::Warships { count: STRONG });
    cheat(&r, &mut g, Cheat::ToArrival);
    r.advance(&mut g, 1);
    let a = ahead(&g);
    assert_eq!((a.waves[0].state, a.waves[0].strength), ("beaten", None));
    assert_eq!(a.waves[1].fleet, Some(scouts::fleet_strength(&r, &g)));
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
