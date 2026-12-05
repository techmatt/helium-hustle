//! Earth Tech (docs/rules/earth_tech.md; Matt's rulings of 2026-12-03, 224): always on in
//! Act 2, the funnel, Proving Grounds, tracks and their upgrades, and what carries.

use super::{f, rules, set};
use crate::action::Action;
use crate::modules::{earth_tech, timeline};
use crate::state::Holding;
use crate::{Fx, GameState, Rules};

/// An Act 2 game: the reveal's flag set and one day played, so timeline 1 runs.
fn act2(r: &Rules) -> GameState {
    let mut g = r.new_game(7);
    g.career.flags.insert(timeline::REVEAL_FLAG.into());
    g.career.completed_quests.insert("qpower_boot_sequence".into());
    r.advance(&mut g, 1);
    assert!(g.saga.timeline.is_some());
    g
}

fn pts(g: &GameState, track: &str) -> Fx {
    earth_tech::points(g, track)
}

fn science_made_today(g: &GameState) -> Fx {
    g.run.today.produced.get("science").copied().unwrap_or(Fx::ZERO)
}

/// Research Labs running, fed: a steady science income.
fn with_labs(g: &mut GameState) {
    g.run.buildings.insert("research_lab".into(), Holding::starting(4));
    set(g, "energy", "90");
    set(g, "circuits", "9");
}

#[test]
fn earth_tech_runs_from_act_2s_start_and_each_open_track_grows_on_its_own() {
    let r = rules();
    let mut g = r.new_game(7);
    r.advance(&mut g, 3);
    assert!(r.view(&g).earth_tech.is_none(), "nothing in Act 1");
    assert!(r.apply(&mut g, &Action::SetEarthTechFunnel { percent: 50 }).is_err(), "no funnel before Act 2");
    let mut g = act2(&r);
    let passive = r.p.earth_tech.passive_per_day;
    let before = pts(&g, "industry");
    r.advance(&mut g, 10);
    assert_eq!(pts(&g, "industry") - before, passive.mul_int(10));
    assert_eq!(pts(&g, "space"), pts(&g, "industry"));
    assert_eq!(pts(&g, "fringe"), Fx::ZERO, "Fringe opens with Dr. Quinn's forum scene, not at the reveal");
    let v = r.view(&g).earth_tech.unwrap();
    assert!(v.tracks.iter().find(|t| t.id == "fringe").unwrap().locked.is_some());
}

/// The done-when's first bar: a 50% funnel halves science income, and what it takes grows
/// the ticked tracks (and only those), 1:1.
#[test]
fn a_50_percent_funnel_halves_science_income_and_grows_the_ticked_tracks() {
    let r = rules();
    let mut g = act2(&r);
    with_labs(&mut g);
    let mut h = g.clone();
    r.apply(&mut h, &Action::SetEarthTechFunnel { percent: 50 }).unwrap();
    r.apply(&mut h, &Action::SetEarthTechTrack { track: "industry".into(), on: true }).unwrap();
    r.apply(&mut h, &Action::SetEarthTechTrack { track: "society".into(), on: true }).unwrap();
    let (gi, hi, hs, hp) = (pts(&g, "industry"), pts(&h, "industry"), pts(&h, "space"), pts(&h, "society"));
    r.advance(&mut g, 1);
    r.advance(&mut h, 1);
    let full = science_made_today(&g);
    assert!(full > Fx::ZERO, "the labs made science");
    assert_eq!(science_made_today(&h), full - full * f("0.5"), "half the science income");
    let passive = r.p.earth_tech.passive_per_day;
    let sent = full * f("0.5");
    assert_eq!(pts(&g, "industry") - gi, passive, "no funnel: passive only");
    assert_eq!(pts(&h, "industry") - hi, passive + sent.mul_ratio(1, 2), "a ticked track: its share");
    assert_eq!(pts(&h, "society") - hp, passive + sent.mul_ratio(1, 2));
    assert_eq!(pts(&h, "space") - hs, passive, "an unticked track: passive only");
    let v = r.view(&h).earth_tech.unwrap();
    assert_eq!((v.funnel, v.from_funnel, v.from_proving_grounds), (50, sent, Fx::ZERO));
}

/// The view projects the funnel (234): a step set while paused, before any day plays on
/// it, shows the next day's rate at once (it read the last played day's: none).
#[test]
fn a_funnel_step_while_paused_shows_its_rate_at_once() {
    let r = rules();
    let mut g = act2(&r);
    with_labs(&mut g);
    assert_eq!(r.view(&g).earth_tech.unwrap().from_funnel, Fx::ZERO);
    r.apply(&mut g, &Action::SetEarthTechFunnel { percent: 50 }).unwrap();
    let shown = r.view(&g).earth_tech.unwrap().from_funnel;
    assert!(shown > Fx::ZERO, "the step's rate shows before a day plays");
    r.advance(&mut g, 1);
    assert_eq!(science_made_today(&g), shown, "half went to Earth: what was shown");
}

/// On the arrival's eve the view's rates are the run's day, not 0 (234): the fall the next
/// day brings is no retirement.
#[test]
fn the_arrivals_eve_shows_the_days_rates() {
    let r = rules();
    let mut g = act2(&r);
    with_labs(&mut g);
    let t = g.saga.timeline.as_mut().unwrap();
    t.day = t.arrival - 2;
    let before = r.view(&g);
    g.saga.timeline.as_mut().unwrap().day += 1;
    let eve = r.view(&g);
    assert!(!eve.retires_next, "a fall is not a retirement");
    let rate = |v: &crate::view::View, id: &str| v.resources.iter().find(|x| x.id == id).unwrap().per_day;
    assert!(rate(&eve, "science") > Fx::ZERO);
    assert_eq!(rate(&eve, "science"), rate(&before, "science"), "the eve's rate is a day's like any other");
    let mut h = g.clone();
    r.advance(&mut h, 1);
    assert_eq!(h.saga.ended, 1, "and the next day falls");
}

#[test]
fn with_nothing_ticked_the_funnel_spreads_over_every_open_track() {
    let r = rules();
    let mut g = act2(&r);
    with_labs(&mut g);
    r.apply(&mut g, &Action::SetEarthTechFunnel { percent: 100 }).unwrap();
    let before = pts(&g, "space");
    r.advance(&mut g, 1);
    assert_eq!(science_made_today(&g), Fx::ZERO, "all of it goes to Earth");
    let sent = r.view(&g).earth_tech.unwrap().from_funnel;
    assert_eq!(pts(&g, "space") - before, r.p.earth_tech.passive_per_day + sent.mul_ratio(1, 3), "three open tracks");
}

#[test]
fn the_funnel_moves_in_its_steps_and_a_locked_track_cant_be_ticked() {
    let r = rules();
    let mut g = act2(&r);
    for bad in [5, 55, 110] {
        assert!(r.apply(&mut g, &Action::SetEarthTechFunnel { percent: bad }).is_err(), "{bad}%");
    }
    r.apply(&mut g, &Action::SetEarthTechFunnel { percent: 0 }).unwrap();
    assert!(r.apply(&mut g, &Action::SetEarthTechTrack { track: "fringe".into(), on: true }).is_err());
    assert!(r.apply(&mut g, &Action::SetEarthTechTrack { track: "nope".into(), on: true }).is_err());
}

/// The done-when's second bar: Proving Grounds, after their research, add Earth Tech and credits.
#[test]
fn proving_grounds_after_their_research_add_earth_tech_and_credits() {
    let r = rules();
    let mut g = act2(&r);
    set(&mut g, "credits", "5000");
    set(&mut g, "science", "1000");
    let buy = Action::Buy { building: "proving_grounds".into() };
    assert!(r.apply(&mut g, &buy).is_err(), "its research first");
    g.run.enabled_panels.insert("research".into());
    r.apply(&mut g, &Action::Research { research: "proving_grounds_charter".into() }).unwrap();
    let land = g.amount("land");
    r.apply(&mut g, &buy).unwrap();
    assert_eq!(land - g.amount("land"), Fx::from_int(8), "it takes 8 land");
    set(&mut g, "energy", "90");
    let made = g.saga.timeline.as_ref().unwrap().earth_tech_made;
    let credits = g.amount("credits");
    let science = g.amount("science");
    let sum = |g: &GameState| ["industry", "space", "society"].iter().map(|t| earth_tech::points(g, t)).fold(Fx::ZERO, |a, x| a + x);
    let before = sum(&g);
    r.advance(&mut g, 1);
    let v = r.view(&g).earth_tech.unwrap();
    assert_eq!(v.from_proving_grounds, f("4"), "its Earth Tech");
    // Split three ways with none lost; Earth Tech made counts what was sent, not passive.
    let gained = g.saga.timeline.as_ref().unwrap().earth_tech_made - made;
    assert_eq!(gained, f("4"));
    assert_eq!(sum(&g) - before, r.p.earth_tech.passive_per_day.mul_int(3) + f("4"), "every share reaches a track");
    assert_eq!(g.amount("credits") - credits, f("0.5"), "its rent");
    assert!(g.amount("science") <= science, "it makes no science");
}

/// The done-when's third bar: a retirement keeps Earth Tech, a fall wipes it (Matt, standing).
#[test]
fn a_retirement_keeps_earth_tech_and_a_fall_wipes_it_but_not_the_settings() {
    let r = rules();
    let mut g = act2(&r);
    r.apply(&mut g, &Action::SetEarthTechFunnel { percent: 30 }).unwrap();
    r.apply(&mut g, &Action::SetEarthTechTrack { track: "space".into(), on: true }).unwrap();
    g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert("space".into(), f("16000"));
    set(&mut g, "earth_tech_points", "10");
    r.advance(&mut g, 1);
    assert!(earth_tech::held(&g, "heavy_pad"), "Space 15,500 reached");
    let space = pts(&g, "space");
    let made = g.saga.timeline.as_ref().unwrap().earth_tech_made;
    g.run.enabled_panels.insert("retirement".into());
    set(&mut g, "earth_tech_points", "6");
    r.apply(&mut g, &Action::Retire).unwrap();
    let grown = r.p.earth_tech.passive_per_day.mul_int(r.p.career.gap_days as i64);
    assert_eq!(pts(&g, "space"), space + f("6") + grown, "kept, the run's stock sent before the gap, and the gap's passive growth (232)");
    assert_eq!(g.saga.timeline.as_ref().unwrap().earth_tech_made, made + f("6"));
    assert!(earth_tech::held(&g, "heavy_pad"), "upgrades kept through the retirement");
    let t = g.saga.timeline.as_mut().unwrap();
    t.day = t.arrival - 1;
    r.advance(&mut g, 1);
    assert_eq!(g.saga.ended, 1, "the fall");
    assert_eq!(pts(&g, "space"), Fx::ZERO, "wiped");
    assert_eq!(g.saga.timeline.as_ref().unwrap().number, 2);
    assert!(!earth_tech::held(&g, "heavy_pad"), "its upgrades go too");
    assert_eq!(g.saga.earth_tech.funnel, 30, "the funnel setting is kept");
    assert!(g.saga.earth_tech.ticked.contains("space"), "ticks kept");
    assert_eq!(g.saga.earth_tech.seen.get("heavy_pad"), Some(&1), "seen in timeline 1");
}

/// A track crossing a threshold in a retirement's gap reaches its upgrade there (232, P1):
/// Space just short of Hornet Yards before the gap holds them after it.
#[test]
fn a_threshold_crossed_in_the_gap_reaches_its_upgrade() {
    let r = rules();
    let mut g = act2(&r);
    let passive = r.p.earth_tech.passive_per_day;
    assert!(passive > Fx::ZERO && r.p.career.gap_days > 0);
    g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert("space".into(), f("9000") - passive);
    set(&mut g, "earth_tech_points", "0");
    assert!(!earth_tech::held(&g, "hornet_yards"));
    g.run.enabled_panels.insert("retirement".into());
    r.apply(&mut g, &Action::Retire).unwrap();
    assert!(pts(&g, "space") >= f("9000"));
    assert!(earth_tech::held(&g, "hornet_yards"), "reached in the gap");
}

#[test]
fn a_pick_one_branch_waits_for_its_pick_and_holds_the_track() {
    let r = rules();
    let mut g = act2(&r);
    g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert("industry".into(), f("39000"));
    r.advance(&mut g, 1);
    let held = |g: &GameState, id: &str| earth_tech::held(g, id);
    assert!(held(&g, "automated_mining"));
    let row = crate::content::content().earth_tech("industry_materials").unwrap();
    assert!(earth_tech::waiting(&g, row), "32,000 waits for its pick");
    assert!(!held(&g, "fusion_ignition") && !held(&g, "grid_batteries"));
    let next = crate::content::content().earth_tech("industry_power").unwrap();
    assert!(!earth_tech::waiting(&g, next), "38,500 is held back, past its threshold");
    assert!(r.view(&g).earth_tech.unwrap().waiting, "the nav's dot");
    let pick = |u: &str, p: &str| Action::EarthTechPick { upgrade: u.into(), part: p.into() };
    assert!(r.apply(&mut g, &pick("industry_materials", "fusion_ignition")).is_err(), "not its part");
    assert!(r.apply(&mut g, &pick("mass_driver", "x")).is_err(), "no parts");
    r.apply(&mut g, &pick("industry_materials", "lunar_concrete")).unwrap();
    assert!(held(&g, "lunar_concrete"));
    assert_eq!(crate::modifiers::modifier(&r, &g, "building_upkeep_mult"), f("0.9"));
    assert!(earth_tech::waiting(&g, next), "38,500 comes at once and waits in turn");
    assert!(r.apply(&mut g, &pick("industry_materials", "regolith_glass")).is_err(), "the pick holds");
}

/// Society's first upgrade, Introspection (`forever`), opens Introspect and the Cortex for
/// good: a fall keeps it (Matt, 2026-12-03; 224).
#[test]
fn introspection_on_society_opens_the_cortex_and_outlasts_a_fall() {
    let r = rules();
    let mut g = act2(&r);
    assert!(!crate::modules::cortex::unlocked(&g), "not before Society reaches it");
    g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert("society".into(), f("1400"));
    r.advance(&mut g, 1);
    assert!(earth_tech::held(&g, "introspection"));
    assert!(crate::modules::cortex::unlocked(&g));
    let t = g.saga.timeline.as_mut().unwrap();
    t.day = t.arrival - 1;
    r.advance(&mut g, 1);
    assert!(g.saga.ended >= 1, "the fall");
    assert_eq!(earth_tech::points(&g, "society"), Fx::ZERO, "the tracks are wiped");
    assert!(crate::modules::cortex::unlocked(&g), "kept for good");
}

/// Sets `axis` to exactly rank `n` (negative for a negative rank).
fn set_rank(r: &Rules, g: &mut GameState, axis: &str, n: i64) {
    let s = crate::modules::ideology::score_for_rank(r, n.abs());
    g.run.ideology.insert(axis.into(), if n < 0 { -s } else { s });
    assert_eq!(crate::modules::ideology::rank(r, g, axis), n);
}

/// Focus (237): `focus_per_rank` of passive per positive rank, summed over the axes (negative
/// ranks nothing), redirected to the checked tracks; with none checked it redirects nothing.
#[test]
fn focus_redirects_a_share_of_passive_to_the_checked_tracks() {
    let r = rules();
    let mut g = act2(&r);
    set_rank(&r, &mut g, "nationalist", 3);
    set_rank(&r, &mut g, "humanist", 2);
    set_rank(&r, &mut g, "rationalist", -4);
    assert_eq!(earth_tech::focus_share(&r, &g), r.p.earth_tech.focus_per_rank.mul_int(5), "3 + 2, the negative rank nothing");
    let passive = r.p.earth_tech.passive_per_day;
    // Nothing checked: passive stays even.
    let before = pts(&g, "space");
    r.advance(&mut g, 1);
    assert_eq!(pts(&g, "space") - before, passive);
    let v = r.view(&g).earth_tech.unwrap();
    assert_eq!(v.focus, Fx::ZERO, "nothing checked, nothing redirected");
    r.apply(&mut g, &Action::SetEarthTechTrack { track: "space".into(), on: true }).unwrap();
    let share = earth_tech::focus_share(&r, &g);
    let (s0, i0) = (pts(&g, "space"), pts(&g, "industry"));
    let v = r.view(&g).earth_tech.unwrap();
    let redirected = passive * share;
    assert!(v.focus > Fx::ZERO && v.focus_share == share, "live, non-zero Focus on the view");
    assert_eq!(v.focus, redirected.mul_int(3), "three open tracks each give their share");
    let space = v.tracks.iter().find(|t| t.id == "space").unwrap();
    assert_eq!((space.from_passive, space.from_focus), (passive - redirected, redirected.mul_int(3)));
    r.advance(&mut g, 1);
    assert_eq!(pts(&g, "industry") - i0, passive - redirected, "an unchecked track gives up its share");
    assert_eq!(pts(&g, "space") - s0, passive - redirected + redirected.mul_int(3), "the checked one gets it all");
}

/// The Rationalist multiplier (237) multiplies Active (what the player sends) only.
#[test]
fn rationalist_standing_multiplies_active_only() {
    let r = rules();
    let mut g = act2(&r);
    set_rank(&r, &mut g, "rationalist", 4);
    let mult = Fx::ONE + r.p.earth_tech.rationalist_active_per_rank.mul_int(4);
    assert_eq!(earth_tech::active_mult(&r, &g), mult);
    assert!(mult > Fx::ONE);
    r.apply(&mut g, &Action::SetEarthTechTrack { track: "society".into(), on: true }).unwrap();
    let passive = r.p.earth_tech.passive_per_day;
    let share = earth_tech::focus_share(&r, &g);
    let (i0, s0) = (pts(&g, "industry"), pts(&g, "society"));
    let made = g.saga.timeline.as_ref().unwrap().earth_tech_made;
    set(&mut g, "earth_tech_points", "10");
    // The day's last step sends the stock (no production today: a lone stock of 10).
    earth_tech::day(&r, &mut g);
    let redirected = passive * share;
    assert_eq!(pts(&g, "industry") - i0, passive - redirected, "passive unmultiplied");
    assert_eq!(pts(&g, "society") - s0, passive - redirected + redirected.mul_int(3) + f("10") * mult);
    assert_eq!(g.saga.timeline.as_ref().unwrap().earth_tech_made - made, f("10") * mult, "made counts what reached Earth");
    let v = r.view(&g).earth_tech.unwrap();
    assert_eq!(v.active_mult, mult, "live on the view");
}

/// A `forever` row kept from an earlier timeline shows its replacement node (237):
/// Introspection reached in timeline 1 is Quiet Mind in timeline 2, at the same threshold.
#[test]
fn a_kept_forever_row_shows_its_replacement_in_a_later_timeline() {
    let r = rules();
    let mut g = act2(&r);
    g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert("society".into(), f("1400"));
    r.advance(&mut g, 1);
    assert!(earth_tech::held(&g, "introspection"));
    assert!(!earth_tech::held(&g, "quiet_mind"), "no replacement in the timeline it was reached in");
    let t = g.saga.timeline.as_mut().unwrap();
    t.day = t.arrival - 1;
    r.advance(&mut g, 1);
    assert_eq!(g.saga.timeline.as_ref().unwrap().number, 2);
    let node = |g: &GameState| {
        let v = r.view(g).earth_tech.unwrap();
        let tr = v.tracks.into_iter().find(|t| t.id == "society").unwrap();
        tr.upgrades.into_iter().next().unwrap()
    };
    let n = node(&g);
    assert_eq!((n.id, n.replaces, n.reached), ("quiet_mind", Some("Introspection"), false));
    g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert("society".into(), f("1400"));
    r.advance(&mut g, 1);
    assert!(earth_tech::held(&g, "quiet_mind"), "reached at Introspection's threshold");
    assert!(crate::modules::cortex::unlocked(&g), "Introspection still holds for the career");
    assert!(node(&g).held);
    assert!(earth_tech::held(&g, "public_outreach") == (pts(&g, "society") >= f("7500")), "later rows go on");
}

/// Matt's ruling (246, replacing 237's half): without player intervention (funnel 0, no Proving
/// Grounds, nothing checked: passive alone) about a third of each track is reached by the arrival, in
/// timeline 1 (from 2120) and in a later timeline (from 2100). Passive alone reaches
/// `passive_per_day × days` by the arrival, the gap's days included.
#[test]
fn passive_alone_reaches_about_a_third_of_each_track_by_the_arrival() {
    // Matt (246): on its own Earth gets through about a third of each track by the arrival
    // ("a third" a placeholder); finishing every track takes about three times that.
    let r = rules();
    for later in [false, true] {
        let mut g = act2(&r);
        if later {
            let t = g.saga.timeline.as_mut().unwrap();
            t.day = 0;
            t.number = 2;
            t.earth_tech = Default::default();
        }
        // Timeline 1's first day (the reveal's) has played: count from the day it began.
        let start = g.saga.timeline.as_ref().unwrap().day - u64::from(!later);
        loop {
            let t = g.saga.timeline.as_ref().unwrap();
            if t.day >= t.arrival {
                break;
            }
            earth_tech::day(&r, &mut g);
            g.saga.timeline.as_mut().unwrap().day += 1;
        }
        let days = g.saga.timeline.as_ref().unwrap().day - start;
        for track in ["industry", "space", "society"] {
            assert_eq!(pts(&g, track), r.p.earth_tech.passive_per_day.mul_int(days as i64), "the closed form");
            let rows: Vec<_> = crate::content::content().earth_tech.iter().filter(|u| u.track == track).collect();
            let reached = rows.iter().filter(|u| earth_tech::held(&g, &u.id) || earth_tech::waiting(&g, u)).count();
            let end = rows.iter().map(|u| u.threshold).max().unwrap();
            let share = pts(&g, track) / end;
            println!(
                "{} {track}: {share} of the track, {reached} of {} rows ({} days)",
                if later { "later" } else { "timeline 1" },
                rows.len(),
                days
            );
            // About a third: timeline 1 (from the reveal, 2120) a little under, a later one
            // (from 2100) a little over.
            assert!(share >= f("0.25") && share <= f("0.36"), "{track}: {share} of the track by passive alone");
            if later {
                let need = end / pts(&g, track);
                assert!(need >= f("2.8") && need <= f("3.2"), "{track}: the whole track is {need}x Earth's own");
                // The second ship row of each track (Ranger, Dreadnought, Ark) lies past it.
                let ships: Vec<_> = rows.iter().filter(|u| u.effects.iter().any(|e| matches!(e, crate::content::TechEffect::Ship { .. }))).collect();
                assert!(ships.len() == 2 && ships[1].threshold > pts(&g, track), "{track}: its second ship row past passive");
                // And past the track's first half (248).
                assert!(ships[1].threshold > end.mul_ratio(1, 2), "{track}: its second ship row past half the track");
            }
        }
        // Some ship types stay locked without investment.
        assert!(earth_tech::open_ships(&g).len() < crate::battle::shipped().cfg.ships.len());
    }
}

/// Matt (237, message 7660): on passive alone Introspection comes before a timeline's 2nd
/// run starts (the 1st run plus its retirement gap), however short the 1st run: one day of
/// a run and the gap's passive reach its threshold.
#[test]
fn passive_alone_reaches_introspection_by_a_timelines_second_run() {
    let r = rules();
    let row = crate::content::content().earth_tech("introspection").unwrap();
    let reach = r.p.earth_tech.passive_per_day.mul_int(1 + r.p.career.gap_days as i64);
    assert!(reach >= row.threshold, "{reach} passive by the 2nd run, Introspection at {}", row.threshold);
    // And in play: a day of timeline 1, then a retirement.
    let mut g = act2(&r);
    g.run.enabled_panels.insert("retirement".into());
    r.apply(&mut g, &Action::Retire).unwrap();
    assert!(earth_tech::held(&g, "introspection"), "{} Society points by the 2nd run", pts(&g, "society"));
}

/// Fringe (248): in timeline 1 it opens when Dr. Quinn's forum scene comes (the scene's year);
/// before then it gains nothing and can't be ticked. It has no passive growth and takes no
/// Focus: only what the player sends grows it.
#[test]
fn fringe_opens_with_dr_quinns_scene_and_grows_only_from_what_is_sent() {
    let r = rules();
    let mut g = act2(&r);
    let tick = Action::SetEarthTechTrack { track: "fringe".into(), on: true };
    assert!(r.apply(&mut g, &tick).is_err(), "closed at the reveal");
    let (year, _) = earth_tech::opening_trigger(crate::content::content(), "quinn_forum").expect("a year scene");
    let t = g.saga.timeline.as_mut().unwrap();
    t.day = ((year - r.p.timeline.start_year) * r.p.economy.days_per_year) as u64 - 2;
    r.advance(&mut g, 1);
    assert!(r.apply(&mut g, &tick).is_err(), "the day before the scene's year");
    r.advance(&mut g, 1);
    assert_eq!(timeline::year(&r, &g), Some(year));
    // Open: ticked, it takes no passive and no Focus, even with Focus running.
    r.apply(&mut g, &tick).unwrap();
    set_rank(&r, &mut g, "humanist", 4);
    let f0 = pts(&g, "fringe");
    r.advance(&mut g, 1);
    assert_eq!(pts(&g, "fringe"), f0, "nothing of its own, no Focus");
    let v = r.view(&g).earth_tech.unwrap();
    let fr = v.tracks.iter().find(|t| t.id == "fringe").unwrap();
    assert!(fr.locked.is_none() && !fr.passive && fr.from_passive == Fx::ZERO && fr.from_focus == Fx::ZERO);
    assert_eq!(v.passive_tracks, 3, "three tracks grow on their own");
    // What is sent reaches it.
    set(&mut g, "earth_tech_points", "10");
    earth_tech::day(&r, &mut g);
    assert!(pts(&g, "fringe") > f0, "Active grows it");
}

/// In every timeline after the first, Fringe is open from day 0 (248).
#[test]
fn fringe_is_open_from_day_0_of_a_later_timeline() {
    let r = rules();
    let mut g = act2(&r);
    let t = g.saga.timeline.as_mut().unwrap();
    t.day = t.arrival - 1;
    r.advance(&mut g, 1);
    assert_eq!(g.saga.timeline.as_ref().unwrap().number, 2);
    assert_eq!(timeline::year(&r, &g), Some(r.p.timeline.start_year));
    r.apply(&mut g, &Action::SetEarthTechTrack { track: "fringe".into(), on: true }).unwrap();
}

/// Fringe's first branch (248): the Fringe Institute part opens a global project that, built,
/// grows Fringe every day (run days and the gap's), not counted as made; the other part is
/// a credit buff.
#[test]
fn fringes_branch_project_grows_fringe_every_day() {
    let r = rules();
    let mut g = act2(&r);
    let t = g.saga.timeline.as_mut().unwrap();
    t.number = 2;
    t.earth_tech.tracks.insert("fringe".into(), f("2000"));
    r.advance(&mut g, 1);
    let row = crate::content::content().earth_tech("fringe_first").unwrap();
    assert!(earth_tech::waiting(&g, row), "the branch waits for its pick");
    let p = crate::content::content().project("fringe_institute").unwrap();
    assert!(!crate::modules::projects::unlocked(&r, &g, p), "not before the pick");
    let mut h = g.clone();
    r.apply(&mut h, &Action::EarthTechPick { upgrade: "fringe_first".into(), part: "fringe_dividends".into() }).unwrap();
    assert_eq!(crate::modifiers::modifier(&r, &h, "credit_income_mult"), f("1.2"));
    r.apply(&mut g, &Action::EarthTechPick { upgrade: "fringe_first".into(), part: "fringe_institute_charter".into() }).unwrap();
    assert!(crate::modules::projects::unlocked(&r, &g, p), "the pick opens it");
    let v = r.view(&g).earth_tech.unwrap();
    let up = &v.tracks.iter().find(|t| t.id == "fringe").unwrap().upgrades[0];
    assert_eq!(up.parts[0].unlocks, Some("Fringe Institute"));
    crate::modules::projects::mark_completed(&mut g, "fringe_institute");
    let per = earth_tech::project_per_day(&r, &g, "fringe");
    assert!(per > Fx::ZERO);
    let (f0, made) = (pts(&g, "fringe"), g.saga.timeline.as_ref().unwrap().earth_tech_made);
    earth_tech::day(&r, &mut g);
    assert_eq!(pts(&g, "fringe") - f0, per, "its grant a day");
    assert_eq!(g.saga.timeline.as_ref().unwrap().earth_tech_made, made, "not counted as made");
    let f1 = pts(&g, "fringe");
    earth_tech::gap_day(&r, &mut g);
    assert_eq!(pts(&g, "fringe") - f1, per, "and in a retirement's gap");
}

/// 252: a pad's "would pay" is what the launch pays, Fringe Dividends' ×1.2 included; the
/// launch's worth before it (`payout`) is what a best launch counts.
#[test]
fn a_pads_pays_is_what_its_launch_pays_with_fringe_dividends() {
    use super::support::own;
    let r = rules();
    let mut g = act2(&r);
    let t = g.saga.timeline.as_mut().unwrap();
    t.number = 2;
    t.earth_tech.tracks.insert("fringe".into(), f("2000"));
    r.advance(&mut g, 1);
    r.apply(&mut g, &Action::EarthTechPick { upgrade: "fringe_first".into(), part: "fringe_dividends".into() }).unwrap();
    own(&mut g, "launch_pad", 1);
    // Set directly: this game's quest holds the pads' goods.
    g.run.pads[0].good = Some("he3".into());
    g.run.pads[0].cargo = f("100");
    set(&mut g, "propellant", "25");
    let pad = &r.view(&g).pads[0];
    let (payout, pays) = (pad.payout, pad.pays);
    assert!(pays > payout, "{pays} > {payout}");
    let before = g.amount("credits");
    r.apply(&mut g, &Action::Launch { pad: 0 }).unwrap();
    assert_eq!(g.amount("credits") - before, pays);
    assert_eq!(g.run.stats.best_launch, payout);
}

/// The capstones (248): each track's last row. Industry's raises Earth's industry; Society's,
/// Unity, makes Fund leave the other axes alone; Space's and Fringe's open global projects:
/// AEGIS joins the fleet, the Swarm Jammer strips intel every day.
#[test]
fn the_capstones_end_each_track_and_do_what_they_say() {
    let r = rules();
    let c = crate::content::content();
    for tr in &c.earth_tech_tracks {
        let last = c.earth_tech.iter().rfind(|u| u.track == tr.id).unwrap();
        let ends = c.earth_tech.iter().filter(|u| u.track == tr.id).all(|u| u.threshold <= last.threshold);
        assert!(ends, "{}: the capstone is the last row", tr.id);
    }
    let mut g = act2(&r);
    let caps = ["total_mobilization", "aegis_program", "unity"];
    for (track, id) in ["industry", "space", "society"].iter().zip(caps) {
        let th = c.earth_tech(id).unwrap().threshold;
        g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert(track.to_string(), th);
    }
    // K on the capstone's points, before the capstone is held (reached as the day passes).
    assert!(!earth_tech::held(&g, "total_mobilization"));
    let k0 = crate::modules::scouts::points_per_year(&r, &g);
    // Clear the branches on the way so the rows past them are reached.
    r.advance(&mut g, 1);
    for (u, p) in [("industry_materials", "lunar_concrete"), ("industry_power", "fusion_ignition"), ("space_launch", "heavy_lift")] {
        r.apply(&mut g, &Action::EarthTechPick { upgrade: u.into(), part: p.into() }).unwrap();
    }
    for id in caps {
        assert!(earth_tech::held(&g, id), "{id} reached");
    }
    let v = r.view(&g).earth_tech.unwrap();
    assert!(v.tracks.iter().all(|t| t.upgrades.last().unwrap().capstone), "the view marks every capstone");
    // Industry: K × 1.5 (on the points it now has).
    let k = crate::modules::scouts::points_per_year(&r, &g);
    assert!(k >= k0 * f("1.49") && k <= k0 * f("1.51"), "K × 1.5: {k} from {k0}");
    assert_eq!(crate::modifiers::modifier(&r, &g, "earth_industry_mult"), f("1.5"));
    // Society: Unity, Fund no longer lowers the others.
    g.run.ideology.clear();
    crate::modules::ideology::fund(&r, &mut g, "humanist");
    assert_eq!(g.run.ideology.get("nationalist").copied().unwrap_or(Fx::ZERO), Fx::ZERO, "no cross-penalty");
    // Space: AEGIS joins the fleet once its project completes.
    let aegis = c.project("aegis").unwrap();
    assert!(crate::modules::projects::unlocked(&r, &g, aegis));
    let n = g.saga.timeline.as_ref().unwrap().swarm.ships.len();
    for (res, amt) in &aegis.costs {
        g.run.resources.insert(res.clone(), *amt);
    }
    for res in aegis.costs.keys() {
        let rate = crate::modules::projects::max_rate(&r, &g, aegis, res);
        r.apply(&mut g, &Action::SetProjectRate { project: "aegis".into(), resource: res.clone(), rate }).unwrap();
    }
    let mut days = 0;
    while !crate::modules::projects::completed(&g, "aegis") && days < 3000 {
        for (res, amt) in &aegis.costs {
            g.run.resources.insert(res.clone(), *amt);
        }
        r.advance(&mut g, 1);
        days += 1;
    }
    assert!(crate::modules::projects::completed(&g, "aegis"), "AEGIS built");
    let ships = &g.saga.timeline.as_ref().unwrap().swarm.ships;
    assert_eq!(ships.iter().filter(|s| s.kind == "aegis").count(), 1, "one AEGIS");
    assert!(ships.len() > n);
    // Fringe: the Swarm Jammer strips intel every day, never below 0.
    g.saga.timeline.as_mut().unwrap().swarm.intel = f("100");
    crate::modules::projects::mark_completed(&mut g, "swarm_jammer");
    assert!(crate::modules::career::flag_set(&g, crate::modules::scouts::JAMMER_FLAG));
    r.advance(&mut g, 1);
    let intel = g.saga.timeline.as_ref().unwrap().swarm.intel;
    let alive = g.saga.timeline.as_ref().unwrap().swarm.scouts.len() as i64;
    assert_eq!(intel, (f("100") + r.p.scouts.intel_per_scout_day.mul_int(alive) - r.p.scouts.jammer_intel_per_day).max(Fx::ZERO));
}

/// Earth Tech control (Matt, 246): the best Earth Tech made in an ended timeline sets a base,
/// `record_focus_max × E / (E + record_focus_half)`, and positive ranks add theirs on top.
#[test]
fn the_earth_tech_record_sets_a_base_control_the_ranks_add_to() {
    use crate::modules::timeline;
    let r = rules();
    let mut g = act2(&r);
    assert_eq!(earth_tech::focus_share(&r, &g), Fx::ZERO, "timeline 1: no record, no ranks");
    let t = g.saga.timeline.as_mut().unwrap();
    t.earth_tech_made = f("10000");
    t.day = t.arrival - 1;
    r.advance(&mut g, 1);
    assert_eq!(g.saga.ended, 1, "the timeline ended");
    let p = &r.p.timeline;
    let base = p.record_focus_max * (f("10000") / (f("10000") + p.record_focus_half));
    assert!(base > Fx::ZERO);
    assert_eq!(timeline::focus_base(&r, &g), base);
    assert_eq!(earth_tech::focus_share(&r, &g), base, "the base alone at rank 0");
    set_rank(&r, &mut g, "humanist", 4);
    assert_eq!(earth_tech::focus_share(&r, &g), base + r.p.earth_tech.focus_per_rank.mul_int(4));
    let v = r.view(&g);
    let et = v.earth_tech.unwrap();
    assert_eq!((et.focus_record, et.focus_base), (f("10000"), base), "the Focus tile's record");
    assert_eq!(v.saga.records.focus_base, base, "the Timeline records strip's");
    // A better timeline raises it; a worse one leaves it (the best of any).
    assert!(timeline::focus_base_for(&r, f("20000")) > base && timeline::focus_base_for(&r, Fx::ZERO) == Fx::ZERO);
}
