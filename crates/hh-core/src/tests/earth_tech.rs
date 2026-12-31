//! Earth Tech (docs/rules/earth_tech.md; Matt's rulings of 2026-12-03, 224): always on in
//! Act 2, the funnel, Proving Grounds, tracks and their upgrades, and what carries.

use super::support::{assign, hold, near, rewards_told};
use super::{f, later, rules, set, th};
use crate::action::Action;
use crate::modules::{earth_tech, timeline};
use crate::state::Holding;
use crate::{Fx, GameState, Rules};

/// An Act 2 game: the reveal's flag set and one day played, so timeline 1 runs.
fn act2(r: &Rules) -> GameState {
    let g = super::revealed(r, 7);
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

/// Done-when (548, 598, Matt): every timeline starts Earth's own tracks with `track_start`, not
/// counted as made nor multiplied; Fringe starts at 0. A later timeline begun before 598, from
/// 2100, had none, and its view says none.
#[test]
fn every_timeline_starts_earths_own_tracks_with_the_years_of_work_before_it() {
    let r = rules();
    let start = r.p.earth_tech.track_start;
    assert_eq!(start, f("50000"));
    let mut g = act2(&r);
    for track in ["industry", "space", "society"] {
        assert_eq!(pts(&g, track), start + r.p.earth_tech.passive_per_day, "{track}: and the first day's own");
    }
    assert_eq!(pts(&g, "fringe"), Fx::ZERO);
    assert_eq!(g.saga.timeline.as_ref().unwrap().earth_tech_made, Fx::ZERO, "Earth's work, not the player's");
    let told = r.view(&g).earth_tech.unwrap().start.unwrap();
    assert_eq!((told.points, told.year, told.tracks), (start, 2120, vec!["Industry", "Aerospace", "Society"]));
    super::fall(&r, &mut g);
    let t = g.saga.timeline.as_ref().unwrap();
    assert_eq!((t.number, t.earth_tech_made), (2, Fx::ZERO));
    for track in ["industry", "space", "society"] {
        assert_eq!(pts(&g, track), start, "{track}: timeline 2's first day");
    }
    assert_eq!(pts(&g, "fringe"), Fx::ZERO, "open from the first day, and at 0");
    assert_eq!(r.view(&g).earth_tech.unwrap().start.unwrap().points, start);
    // A timeline 2 begun from 2100: its first sample is calendar day 0's.
    let t = g.saga.timeline.as_mut().unwrap();
    std::sync::Arc::make_mut(&mut t.chronicle.samples)[0].day = 0;
    assert!(r.view(&g).earth_tech.unwrap().start.is_none());
}

/// 548: with nothing sent and the Telescope standing, the year of timeline 1 each row is reached
/// (printed), row 1's in the retirement gap after a first Act 2 run, row 4 before the arrival.
#[test]
fn with_nothing_sent_timeline_1_reaches_row_1_in_its_first_gap_and_row_4_before_the_arrival() {
    let r = rules();
    let mut g = act2(&r);
    g.career.projects.completions.insert("deep_space_telescope".into(), 1);
    let year = r.p.economy.days_per_year as u64;
    let (start, arrival) = g.saga.timeline.as_ref().map(|t| (t.day, t.arrival)).unwrap();
    let mut came = Vec::new();
    for day in start..arrival {
        earth_tech::day(&r, &mut g);
        while earth_tech::threshold(&r, came.len() as u32 + 1) <= pts(&g, "industry") {
            came.push(day + 1 - start);
            println!("row {}: day {} ({} years)", came.len(), day + 1 - start, (day + 1 - start) / year);
        }
    }
    assert!((6 * year..9 * year).contains(&came[0]), "{came:?}");
    assert_eq!(came.len(), 4, "{came:?}");
}

/// What a day's flows say was sent of science.
fn sent_today(g: &GameState) -> Fx {
    g.run.today.flows["science"].get(earth_tech::FUNNEL_SOURCE).map_or(Fx::ZERO, |f| f.consumed)
}

/// An Act 2 game with labs running and the funnel at `percent`, `saved` science in stock, and
/// Science Institute Grant asking `tenths` of a day's make in science: with what a day makes.
fn with_project(r: &Rules, percent: u32, tenths: i64, saved: &str) -> (GameState, Fx) {
    let mut g = act2(r);
    with_labs(&mut g);
    set(&mut g, "science", saved);
    let mut h = g.clone();
    r.advance(&mut h, 1);
    let made = science_made_today(&h);
    assert!(made > Fx::ZERO, "the labs made science");
    r.apply(&mut g, &Action::SetEarthTechFunnel { percent }).unwrap();
    if tenths > 0 {
        let rate = made.mul_ratio(tenths, 10);
        g.run.project_rates.entry("science_institute_grant".into()).or_default().insert("science".into(), rate);
    }
    (g, made)
}

/// The done-when's three cases (606, Matt): at 100%, of 10 made a day, projects taking 0, 6 or 15
/// leave Earth 10, 4 or 0; only past what was made does the stock saved before fall. Science's
/// breakdown nets to the stock's change, and Earth's send is its last row.
#[test]
fn earth_gets_what_projects_leave_of_the_days_new_science() {
    let r = rules();
    for (takes, sends, stock) in [(0, 10, 0), (6, 4, 0), (15, 0, -5)] {
        let (mut g, made) = with_project(&r, 100, takes, "100");
        let shown = r.view(&g).earth_tech.unwrap().from_funnel;
        let before = g.amount("science");
        r.advance(&mut g, 1);
        let sent = sent_today(&g);
        assert_eq!(
            g.run.today.flows["science"].get("projects").map_or(Fx::ZERO, |f| f.consumed),
            made.mul_ratio(takes, 10)
        );
        assert!(
            (sent - made.mul_ratio(sends, 10)).max(made.mul_ratio(sends, 10) - sent) <= Fx::EPSILON,
            "{takes}: {sent}"
        );
        let off = g.amount("science") - before - made.mul_ratio(stock, 10);
        assert!(off.max(-off) <= Fx::EPSILON, "{takes} taken: the stock moved {off} more");
        assert_eq!(shown, sent, "{takes} taken: the rate shown is what was sent");
        assert_eq!(g.run.today.produced.get(earth_tech::EARTH_TECH_POINTS).copied().unwrap_or_default(), sent);
        let v = r.view(&g);
        let b = v.breakdown.iter().find(|b| b.resource == "science").unwrap();
        let net = b.rows.iter().fold(Fx::ZERO, |s, x| s + x.produced - x.consumed);
        assert_eq!(net, g.amount("science") - before, "the rows add up");
        assert_eq!(b.rows.last().unwrap().source == earth_tech::FUNNEL_SOURCE, sends > 0);
    }
}

/// 606: the share is of what is left: at 50% with projects taking 6 of 10, Earth gets 2, the stock 2.
#[test]
fn a_part_share_is_of_what_is_left() {
    let r = rules();
    let (mut g, made) = with_project(&r, 50, 6, "100");
    r.advance(&mut g, 1);
    let left = made - made.mul_ratio(6, 10);
    assert_eq!(sent_today(&g), left * f("0.5"));
    assert_eq!(g.amount("science"), f("100") + left - left * f("0.5"));
}

/// 606: research bought by hand counts in the next day, once: dearer than the day makes, that
/// day sends nothing, and the day after sends all it makes again. The rate shown says so at once.
#[test]
fn a_day_whose_research_costs_more_than_was_made_sends_nothing() {
    let r = rules();
    let (mut g, made) = with_project(&r, 100, 0, "5000");
    g.run.enabled_panels.insert("research".into());
    r.advance(&mut g, 1);
    assert_eq!(sent_today(&g), made);
    let item = crate::content::content()
        .research
        .iter()
        .find(|x| crate::modules::research::buyable(&r, &g, x) && crate::modules::research::price(&r, &g, x) > made);
    let id = item.expect("a research item on sale").id.clone();
    assert!(r.view(&g).earth_tech.unwrap().from_funnel > Fx::ZERO);
    r.apply(&mut g, &Action::Research { research: id }).unwrap();
    assert_eq!(r.view(&g).earth_tech.unwrap().from_funnel, Fx::ZERO);
    let stock = g.amount("science");
    set(&mut g, "energy", "90");
    set(&mut g, "circuits", "9");
    r.advance(&mut g, 1);
    assert_eq!(sent_today(&g), Fx::ZERO, "the purchase took more than the day made");
    assert_eq!(g.amount("science"), stock + science_made_today(&g), "the day's make stays");
    set(&mut g, "energy", "90");
    set(&mut g, "circuits", "9");
    r.advance(&mut g, 1);
    assert!(science_made_today(&g) > Fx::ZERO);
    assert_eq!(sent_today(&g), science_made_today(&g), "counted once: the next day sends all of it");
}

/// 606: a grant is no science made, so none of it is sent.
#[test]
fn a_grant_of_science_is_not_sent() {
    let r = rules();
    let (mut g, _) = with_project(&r, 100, 0, "0");
    r.advance(&mut g, 1);
    g.add("science", f("1000"));
    let stock = g.amount("science");
    r.advance(&mut g, 1);
    assert_eq!(g.amount("science"), stock);
}

/// 224: a 50% funnel sends half the science nothing else spent, and it grows the ticked
/// tracks (and only those), 1:1.
#[test]
fn a_50_percent_funnel_sends_half_the_science_and_grows_the_ticked_tracks() {
    let r = rules();
    let mut g = act2(&r);
    with_labs(&mut g);
    let mut h = g.clone();
    r.apply(&mut h, &Action::SetEarthTechFunnel { percent: 50 }).unwrap();
    r.apply(&mut h, &Action::SetEarthTechTrack { track: "industry".into(), on: true }).unwrap();
    r.apply(&mut h, &Action::SetEarthTechTrack { track: "society".into(), on: true }).unwrap();
    let (gi, hi, hs, hp) = (pts(&g, "industry"), pts(&h, "industry"), pts(&h, "space"), pts(&h, "society"));
    let had = h.amount("science");
    r.advance(&mut g, 1);
    r.advance(&mut h, 1);
    let full = science_made_today(&g);
    assert!(full > Fx::ZERO, "the labs made science");
    let sent = full * f("0.5");
    assert_eq!(h.amount("science") - had, full - sent, "half the science stays");
    let passive = r.p.earth_tech.passive_per_day;
    assert_eq!(pts(&g, "industry") - gi, passive, "no funnel: passive only");
    assert_eq!(pts(&h, "industry") - hi, passive + sent.mul_ratio(1, 2), "a ticked track: its share");
    assert_eq!(pts(&h, "society") - hp, passive + sent.mul_ratio(1, 2));
    assert_eq!(pts(&h, "space") - hs, passive, "an unticked track: passive only");
    let v = r.view(&h).earth_tech.unwrap();
    assert_eq!((v.funnel, v.from_funnel, v.from_proving_grounds), (50, sent, Fx::ZERO));
}

/// 392 (Matt's Act 2 career, a 100% funnel): the labs' science all goes to Earth, and
/// Science's breakdown shows the labs' make and the send, netting to the rate (0) and the
/// stock's change (none).
#[test]
fn a_full_funnel_shows_in_sciences_breakdown_netting_to_its_rate() {
    let r = rules();
    let mut g = act2(&r);
    with_labs(&mut g);
    r.apply(&mut g, &Action::SetEarthTechFunnel { percent: 100 }).unwrap();
    r.advance(&mut g, 1);
    let before = g.amount("science");
    r.advance(&mut g, 1);
    assert_eq!(g.amount("science"), before, "every bit of science went to Earth");
    let v = r.view(&g);
    let made = science_made_today(&g);
    assert!(made > Fx::ZERO, "the labs made science");
    let b = v.breakdown.iter().find(|b| b.resource == "science").expect("science has a breakdown");
    let row = |s: &str| b.rows.iter().find(|x| x.source == s).unwrap_or_else(|| panic!("a {s} row"));
    let (lab, sent) = (row("building:research_lab"), row(earth_tech::FUNNEL_SOURCE));
    assert_eq!((lab.produced, lab.consumed), (made, Fx::ZERO), "the labs' make");
    assert_eq!((sent.produced, sent.consumed, sent.label.as_str()), (Fx::ZERO, made, "Sent to Earth Tech"));
    let net = b.rows.iter().fold(Fx::ZERO, |s, x| s + x.produced - x.consumed);
    let rate = v.resources.iter().find(|x| x.id == "science").unwrap().per_day;
    assert_eq!((net, rate), (Fx::ZERO, Fx::ZERO), "the rows net to the rate");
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
    assert_eq!(sent_today(&g), shown, "what was shown");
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
    let (before, had) = (pts(&g, "space"), g.amount("science"));
    r.advance(&mut g, 1);
    assert_eq!(g.amount("science"), had, "all of it goes to Earth");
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
    set(&mut g, "energy", "100"); // 300: its price includes 100 energy
    r.apply(&mut g, &buy).unwrap();
    let row = crate::content::content().building("proving_grounds").unwrap();
    assert_eq!(land - g.amount("land"), Fx::from_int(i64::from(row.land)), "it takes its row's land");
    set(&mut g, "energy", "90");
    let made = g.saga.timeline.as_ref().unwrap().earth_tech_made;
    let credits = g.amount("credits");
    let science = g.amount("science");
    let sum = |g: &GameState| {
        ["industry", "space", "society"].iter().map(|t| earth_tech::points(g, t)).fold(Fx::ZERO, |a, x| a + x)
    };
    let before = sum(&g);
    r.advance(&mut g, 1);
    let v = r.view(&g).earth_tech.unwrap();
    let per_day = row.produces["earth_tech_points"];
    assert_eq!(v.from_proving_grounds, per_day, "its Earth Tech");
    // Split three ways with none lost; Earth Tech made counts what was sent, not passive.
    let gained = g.saga.timeline.as_ref().unwrap().earth_tech_made - made;
    assert_eq!(gained, per_day);
    assert_eq!(sum(&g) - before, r.p.earth_tech.passive_per_day.mul_int(3) + per_day, "every share reaches a track");
    assert_eq!(g.amount("credits") - credits, f("0.5"), "its rent");
    assert!(g.amount("science") <= science, "it makes no science");
}

/// 481: a Proving Grounds makes 2 Earth Tech a day, 2.5 with the Vigilance talent, for the same
/// energy: on its card, in the breakdown and in Earth Tech made, which the Theorem's part per
/// rank raises.
#[test]
fn a_vigilance_talent_adds_half_an_earth_tech_to_each_proving_grounds() {
    let r = rules();
    let mut g = act2(&r);
    super::set_rank(&r, &mut g, "rationalist", 4);
    g.career.cortex.theorems.insert("theorem-logic-vigilance".into());
    super::support::own(&mut g, "proving_grounds", 2);
    let day = |g: &mut GameState| {
        set(g, "energy", "90");
        let v = r.view(g);
        let card = v.buildings.iter().find(|b| b.id == "proving_grounds").unwrap();
        let line = card.lines.iter().find(|l| l.kind == "produces" && l.resource == "earth_tech_points").unwrap();
        let shown = (line.math.value, v.earth_tech.as_ref().unwrap().from_proving_grounds);
        let made = g.saga.timeline.as_ref().unwrap().earth_tech_made;
        r.advance(g, 1);
        let mult = earth_tech::active_mult(&r, g);
        assert!(mult > Fx::ONE);
        let made = g.saga.timeline.as_ref().unwrap().earth_tech_made - made;
        let of = |res: &str| g.run.today.flows[res]["building:proving_grounds"];
        let two = of("earth_tech_points").produced;
        assert_eq!(made, two * mult, "all of it is sent, multiplied");
        (shown, two, of("energy").consumed)
    };
    assert_eq!(day(&mut g), ((f("2"), f("4")), f("4"), f("6")));
    hold(&mut g, "vigilance-profile", None);
    assert_eq!(day(&mut g), ((f("2.5"), f("5")), f("5"), f("6")));
}

/// 516: what the Rhetoric talent adds to Society with each Fund is in the track's rate a day.
#[test]
fn the_fund_talents_earth_tech_is_in_the_tracks_rate() {
    let r = rules();
    let mut g = act2(&r);
    hold(&mut g, "rhetoric-fund", None);
    g.run.research.insert("geopolitical_intelligence".into());
    g.run.programs[0].entries = crate::program_text::parse(&r, &g, "fund humanists").entries;
    assign(&r, &mut g, 0, 1);
    set(&mut g, "energy", "90");
    set(&mut g, "credits", "100");
    let v = r.view(&g).earth_tech.unwrap();
    let society = v.tracks.iter().find(|t| t.id == "society").unwrap();
    assert!(society.from_funds >= f("0.5"), "{}", society.from_funds);
    let (rate, before) = (society.rate, pts(&g, "society"));
    r.advance(&mut g, 1);
    assert_eq!(pts(&g, "society") - before, rate);
}

/// 516: the page names every bonus to a track's gain: together they are its multiplier.
#[test]
fn the_view_names_what_multiplies_each_tracks_gain() {
    let r = rules();
    let mut g = act2(&r);
    assert!(r.view(&g).earth_tech.unwrap().gains.is_empty());
    hold(&mut g, "serenity-x", None);
    super::set_rank(&r, &mut g, "rationalist", 10);
    r.advance(&mut g, 1);
    let v = r.view(&g).earth_tech.unwrap();
    assert!(v.gains.iter().any(|x| x.track == Some("Society")), "{:?}", v.gains);
    let of = |name: Option<&str>| {
        v.gains.iter().filter(|x| x.track.is_none() || x.track == name).fold(Fx::ONE, |a, x| a * x.value)
    };
    assert_eq!(of(Some("Society")), earth_tech::gain_mult(&r, &g, "society"));
    assert_eq!(of(Some("Industry")), earth_tech::gain_mult(&r, &g, "industry"));
}

/// The done-when's third bar: a retirement keeps Earth Tech, a fall wipes it (Matt, standing).
#[test]
fn a_retirement_keeps_earth_tech_and_a_fall_wipes_it_but_not_the_settings() {
    let r = rules();
    let mut g = act2(&r);
    r.apply(&mut g, &Action::SetEarthTechFunnel { percent: 30 }).unwrap();
    r.apply(&mut g, &Action::SetEarthTechTrack { track: "space".into(), on: true }).unwrap();
    let at = th(&r, "momentum_tether_tech");
    g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert("space".into(), at);
    set(&mut g, "earth_tech_points", "10");
    r.advance(&mut g, 1);
    assert!(earth_tech::held(&g, "momentum_tether_tech"), "Momentum Tether's row reached");
    let space = pts(&g, "space");
    // Every point Aerospace gains is × its gain key (1: no row of it moves the key, 271).
    let gain = earth_tech::gain_mult(&r, &g, "space");
    let made = g.saga.timeline.as_ref().unwrap().earth_tech_made;
    g.run.enabled_panels.insert("retirement".into());
    set(&mut g, "earth_tech_points", "6");
    r.apply(&mut g, &Action::Retire).unwrap();
    let grown = r.p.earth_tech.passive_per_day.mul_int(r.p.career.gap_days as i64);
    assert_eq!(
        pts(&g, "space"),
        space + (f("6") + grown) * gain,
        "kept, the run's stock sent before the gap, and the gap's passive growth (232)"
    );
    assert_eq!(g.saga.timeline.as_ref().unwrap().earth_tech_made, made + f("6") * gain);
    assert!(earth_tech::held(&g, "momentum_tether_tech"), "upgrades kept through the retirement");
    super::reach_arrival(&r, &mut g);
    assert_eq!(g.saga.ended, 1, "the fall");
    assert_eq!(pts(&g, "space"), r.p.earth_tech.track_start, "wiped, back to what a timeline starts with");
    assert_eq!(g.saga.timeline.as_ref().unwrap().number, 2);
    assert!(!earth_tech::held(&g, "momentum_tether_tech"), "its upgrades go too");
    assert_eq!(g.saga.earth_tech.funnel, 30, "the funnel setting is kept");
    assert!(g.saga.earth_tech.ticked.contains("space"), "ticks kept");
    assert_eq!(g.saga.earth_tech.seen.get("momentum_tether_tech"), Some(&1), "seen in timeline 1");
}

/// A track crossing a threshold in a retirement's gap reaches its upgrade there (232, P1):
/// Aerospace just short of Hornet-class before the gap holds them after it.
#[test]
fn a_threshold_crossed_in_the_gap_reaches_its_upgrade() {
    let r = rules();
    let mut g = act2(&r);
    let passive = r.p.earth_tech.passive_per_day;
    assert!(passive > Fx::ZERO && r.p.career.gap_days > 0);
    let at = th(&r, "hornet_yards");
    g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert("space".into(), at - passive);
    set(&mut g, "earth_tech_points", "0");
    assert!(!earth_tech::held(&g, "hornet_yards"));
    super::support::retire(&r, &mut g);
    assert!(pts(&g, "space") >= at);
    assert!(earth_tech::held(&g, "hornet_yards"), "reached in the gap");
}

#[test]
fn a_pick_one_branch_waits_for_its_pick_and_holds_up_nothing() {
    let r = rules();
    let mut g = act2(&r);
    let past = th(&r, "space_axiom");
    g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert("space".into(), past);
    r.advance(&mut g, 1);
    let held = |g: &GameState, id: &str| earth_tech::held(g, id);
    assert!(held(&g, "hornet_yards"));
    let row = crate::content::content().earth_tech("space_launch").unwrap();
    assert!(earth_tech::waiting(&g, row), "Aerospace's row 5 waits for its pick");
    assert!(!held(&g, "heavy_lift") && !held(&g, "launch_pay"), "unpicked, it gives nothing");
    // 293 (Matt's ruling 4): the rows after it are reached at their thresholds as usual.
    assert!(held(&g, "lava_tube_vaults") && held(&g, "space_axiom"), "the rows after it don't wait");
    assert!(r.view(&g).earth_tech.unwrap().waiting, "the nav's dot");
    let pick = |u: &str, p: &str| Action::EarthTechPick { upgrade: u.into(), part: p.into() };
    assert!(r.apply(&mut g, &pick("space_launch", "superconductive_data_center_tech")).is_err(), "not its part");
    assert!(r.apply(&mut g, &pick("mass_driver_tech", "x")).is_err(), "no parts");
    r.apply(&mut g, &pick("space_launch", "heavy_lift")).unwrap();
    assert!(held(&g, "heavy_lift"));
    // Heavy Lift's ×2 and the Aerospace Axiom's add-on ×1.1.
    assert_eq!(crate::modifiers::modifier(&r, &g, "cargo_capacity_mult"), f("2.2"));
    assert!(r.apply(&mut g, &pick("space_launch", "launch_pay")).is_err(), "the pick holds");
}

/// Gives Focus half its record's most: an ended timeline that made `record_focus_half`.
fn focus_held(r: &Rules, g: &mut GameState) {
    super::ended(g, |t| t.earth_tech_made = r.p.timeline.record_focus_half);
}

/// Focus (237): its share of passive, which no rank adds to (515), redirected to the checked
/// tracks; with none checked it redirects nothing.
#[test]
fn focus_redirects_a_share_of_passive_to_the_checked_tracks() {
    let r = rules();
    let mut g = act2(&r);
    super::set_rank(&r, &mut g, "nationalist", 3);
    super::set_rank(&r, &mut g, "humanist", 2);
    super::set_rank(&r, &mut g, "rationalist", -4);
    assert_eq!(earth_tech::focus_share(&r, &g), Fx::ZERO, "no rank adds to it");
    focus_held(&r, &mut g);
    assert_eq!(earth_tech::focus_share(&r, &g), r.p.timeline.record_focus_max.mul_ratio(1, 2));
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

/// 515: each Rationalist rank above 0 adds 0.5 a day to Earth's own research, which Focus steers
/// as the rest; no rank multiplies Focus or what is sent. The view names it, and a retirement's
/// gap runs it at the rank the fading score gives each day.
#[test]
fn rationalist_ranks_add_to_earths_own_research_through_the_gap() {
    use crate::modules::ideology;
    let r = rules();
    let mut g = act2(&r);
    let own = |g: &GameState| r.view(g).earth_tech.unwrap().passive;
    let base = r.p.earth_tech.passive_per_day.mul_int(3);
    focus_held(&r, &mut g);
    super::set_rank(&r, &mut g, "rationalist", -4);
    assert_eq!(own(&g), base, "a rank below 0 takes nothing");
    super::set_rank(&r, &mut g, "rationalist", 6);
    assert_eq!(own(&g), base + f("3"), "6 × 0.5");
    assert_eq!(earth_tech::active_mult(&r, &g), Fx::ONE, "what is directed isn't multiplied");
    let v = r.view(&g).earth_tech.unwrap();
    assert!(v.own_sources.iter().any(|x| x.source == "rationalist" && x.per_day == f("3")), "{:?}", v.own_sources);
    r.apply(&mut g, &Action::SetEarthTechTrack { track: "society".into(), on: true }).unwrap();
    let share = earth_tech::focus_share(&r, &g);
    let (i0, s0) = (pts(&g, "industry"), pts(&g, "society"));
    let made = g.saga.timeline.as_ref().unwrap().earth_tech_made;
    set(&mut g, "earth_tech_points", "10");
    // The day's last step sends the stock (no production today: a lone stock of 10).
    earth_tech::day(&r, &mut g);
    let each = (base + f("3")).mul_ratio(1, 3);
    let redirected = each * share;
    assert_eq!(pts(&g, "industry") - i0, each - redirected);
    assert_eq!(pts(&g, "society") - s0, each - redirected + redirected.mul_int(3) + f("10"));
    assert_eq!(g.saga.timeline.as_ref().unwrap().earth_tech_made - made, f("10"), "only what was sent counts as made");
    // The gap: Focus as it stood, the ranks' part a day at a time as the score fades.
    let days = timeline::gap_end(&r, &g).unwrap() - g.saga.timeline.as_ref().unwrap().day;
    let fade = ideology::gap_decay_factor(&r, &g);
    let mut score = ideology::score(&g, "rationalist");
    let (mut ranked, mut seen) = (Fx::ZERO, std::collections::BTreeSet::new());
    for _ in 0..days {
        score = score * fade;
        let rank = ideology::rank_for_score(&r, score);
        seen.insert(rank);
        ranked += f("0.5").mul_int(rank);
    }
    assert!(seen.len() > 1 && ranked < f("3").mul_int(days as i64), "the rank falls in the gap: {seen:?}");
    let all = |g: &GameState| ["industry", "space", "society"].iter().fold(Fx::ZERO, |a, t| a + pts(g, t));
    let t0 = all(&g);
    set(&mut g, "earth_tech_points", "0");
    super::support::retire(&r, &mut g);
    assert_eq!(all(&g) - t0, base.mul_int(days as i64) + ranked);
    assert_eq!(ideology::score(&g, "rationalist"), score, "the next run starts at the same faded score");
}

/// 448: a Science Institute Grant, open from Act 2's start and repeatable at ×1.25: each adds
/// 2 a day to Earth's own research and 1% to Focus's share, for the timeline.
#[test]
fn science_institutes_raise_earths_research_and_focus_for_the_timeline() {
    use crate::modules::projects;
    let r = rules();
    let p = crate::content::content().project("science_institute_grant").unwrap();
    let mut g = act2(&r);
    assert!(projects::unlocked(&r, &g, p), "timeline 1 from the reveal");
    super::set_rank(&r, &mut g, "humanist", 4);
    r.apply(&mut g, &Action::SetEarthTechTrack { track: "society".into(), on: true }).unwrap();
    let read = |g: &GameState| {
        let v = r.view(g).earth_tech.unwrap();
        (v.passive, v.focus_share)
    };
    let (own, share) = read(&g);
    let first = projects::cost(&r, &g, p, "credits");
    assert_eq!(first, p.costs["credits"]);
    g.career.projects.completions.insert(p.id.clone(), 2);
    assert_eq!(read(&g), (own + f("4"), share + f("0.02")));
    assert_eq!(projects::cost(&r, &g, p, "credits"), first * f("1.25") * f("1.25"));
    assert!(projects::unlocked(&r, &g, p), "never done");
    let v = r.view(&g).earth_tech.unwrap();
    assert!(v.own_sources.iter().any(|x| x.source == p.id && x.per_day == f("4")));
    assert_eq!(v.focus_projects.iter().map(|x| (x.name, x.share)).collect::<Vec<_>>(), [(p.name.as_str(), f("0.02"))]);
    // 458: Stats tells the two completions' worth together.
    let told: Vec<String> = rewards_told(&r.view(&g)).into_iter().filter(|t| t.starts_with(&p.name)).collect();
    assert_eq!(told.len(), 2, "{told:?}");
    assert!(told[0].ends_with("make 4 more Earth Tech a day.") && told[1].ends_with("Focus +2%."), "{told:?}");
    let card = r.view(&g).projects.into_iter().find(|x| x.id == p.id).unwrap().effects;
    assert_eq!(card[1].sentence.as_deref(), Some("Focus +1%."), "the card's own: one completion's");
    let mut fleet = g.clone();
    fleet.career.projects.completions.insert("ship_cutter".into(), 3);
    let told = rewards_told(&r.view(&fleet));
    assert!(told.iter().any(|t| t.ends_with(": 3 Cutters join Earth's fleet.")), "{told:?}");
    // Through a retirement.
    super::support::retire(&r, &mut g);
    assert_eq!(read(&g), (own + f("4"), f("0.02")));
    // Gone with the timeline, and open again from the next one's first day.
    super::reach_arrival(&r, &mut g);
    assert_eq!(read(&g).0, own);
    assert!(projects::focus_added(&g).is_empty() && projects::unlocked(&r, &g, p));
    assert_eq!(projects::cost(&r, &g, p, "credits"), first);
    // However many, Focus stops at all of it.
    g.career.projects.completions.insert(p.id.clone(), 150);
    assert_eq!(earth_tech::focus_share(&r, &g), Fx::ONE);
}

/// 449: each branch's Knowledge Exchange adds 3 a day to Earth's own research (448's bonus,
/// moved out of the five capstones), and a capstone gives its own bonus alone.
#[test]
fn each_knowledge_exchange_raises_earths_research_and_a_capstone_keeps_its_bonus() {
    let r = rules();
    let mut g = later(&r, 7);
    let own = r.view(&g).earth_tech.unwrap().passive;
    let gain = |g: &GameState, t: &str| earth_tech::gain_mult(&r, g, t);
    let yards = |g: &GameState| crate::modifiers::modifier(&r, g, "earth_production_mult");
    let (before, yards0) = (gain(&g, "society"), yards(&g));
    hold(&mut g, "serenity-x", None);
    assert_eq!((gain(&g, "society"), gain(&g, "industry")), (before * f("1.1"), before), "its own track's");
    assert_eq!(r.view(&g).earth_tech.unwrap().passive, own, "a capstone adds none");
    hold(&mut g, "serenity-exchange", None);
    let v = r.view(&g).earth_tech.unwrap();
    assert_eq!(v.passive, own + f("3"));
    assert!(v.own_sources.iter().any(|x| x.source == "cortex"));
    for n in ["logic", "rhetoric", "vigilance", "logistics"] {
        hold(&mut g, &format!("{n}-exchange"), None);
    }
    hold(&mut g, "logistics-x", None);
    assert_eq!(yards(&g), yards0 * f("1.05"), "Logistics' is still the shipyards'");
    assert_eq!(r.view(&g).earth_tech.unwrap().passive, own + f("15"));
}

/// Matt's ruling (246, replacing 237's half): without player intervention (funnel 0, no Proving
/// Grounds, nothing checked: passive alone) about a third of each track is reached by the arrival, in
/// every timeline (from 2120, 598). Passive alone reaches
/// `passive_per_day × days` by the arrival, the gap's days included, on top of
/// `track_start` (548). Finishing every track takes about
/// three times that.
#[test]
fn passive_alone_reaches_about_a_third_of_each_track_by_the_arrival() {
    let r = rules();
    for later in [false, true] {
        let mut g = act2(&r);
        if later {
            super::fall(&r, &mut g);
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
            let own = r.p.earth_tech.track_start + r.p.earth_tech.passive_per_day.mul_int(days as i64);
            assert_eq!(pts(&g, track), own, "{track}: the closed form");
            let rows: Vec<_> = crate::content::content().earth_tech.iter().filter(|u| u.track == track).collect();
            let reached = rows.iter().filter(|u| earth_tech::held(&g, &u.id) || earth_tech::waiting(&g, u)).count();
            let end = rows.iter().map(|u| earth_tech::threshold(&r, u.row)).max().unwrap();
            let share = pts(&g, track) / end;
            println!(
                "{} {track}: {share} of the track, {reached} of {} rows ({} days)",
                if later { "later" } else { "timeline 1" },
                rows.len(),
                days
            );
            // About a third (598: near 0.34 in every timeline).
            assert!(share >= f("0.25") && share <= f("0.38"), "{track}: {share} of the track by passive alone");
            if later {
                let need = end / pts(&g, track);
                assert!(need >= f("2.6") && need <= f("3.2"), "{track}: the whole track is {need}x Earth's own");
                // The second ship row of each track (Ranger, Dreadnought, Carrier) lies past it.
                let ships: Vec<_> = rows
                    .iter()
                    .filter(|u| u.effects.iter().any(|e| matches!(e, crate::content::TechEffect::Ship { .. })))
                    .collect();
                assert!(
                    ships.len() == 2 && earth_tech::threshold(&r, ships[1].row) > pts(&g, track),
                    "{track}: its second ship row past passive"
                );
                // And past the track's first half (248).
                let second = earth_tech::threshold(&r, ships[1].row);
                assert!(second > end.mul_ratio(1, 2), "{track}: its second ship row past half the track");
            }
        }
        // Some ship types stay locked without investment.
        assert!(earth_tech::open_ships(&g).len() < crate::battle::shipped().cfg.ships.len());
    }
}

/// Fringe (248): in timeline 1 it opens when Dr. Quinn's forum scene comes (the scene's year);
/// before then it gains nothing and can't be ticked. It has no passive growth of its own:
/// ticked alone it takes the whole redirected pool (444), and what the player sends.
#[test]
fn fringe_opens_with_dr_quinns_scene_and_grows_from_focus_and_what_is_sent() {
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
    // Open and ticked, with no Focus held: nothing of its own.
    r.apply(&mut g, &tick).unwrap();
    let f0 = pts(&g, "fringe");
    r.advance(&mut g, 1);
    assert_eq!(pts(&g, "fringe"), f0, "nothing of its own");
    // 444: alone ticked it takes all of the redirected pool, the three passive tracks' share.
    focus_held(&r, &mut g);
    let own = r.p.earth_tech.passive_per_day;
    let redirected = own * earth_tech::focus_share(&r, &g);
    assert!(redirected > Fx::ZERO);
    let v = r.view(&g).earth_tech.unwrap();
    let fr = v.tracks.iter().find(|t| t.id == "fringe").unwrap();
    assert!(fr.locked.is_none() && !fr.passive && fr.from_passive == Fx::ZERO);
    assert_eq!((fr.from_focus, v.focus), (redirected.mul_int(3), redirected.mul_int(3)));
    assert_eq!(v.checked, ["fringe"]);
    assert_eq!(earth_tech::passive_tracks(&r, &g).len(), 3, "three tracks grow on their own");
    let i0 = pts(&g, "industry");
    r.advance(&mut g, 1);
    assert_eq!(pts(&g, "fringe") - f0, redirected.mul_int(3), "a day's redirected share");
    assert_eq!(pts(&g, "industry") - i0, own - redirected);
    // Ticked with another, an equal share each; Fringe adds nothing to the pool.
    let mut h = g.clone();
    r.apply(&mut h, &Action::SetEarthTechTrack { track: "society".into(), on: true }).unwrap();
    let share = earth_tech::focus_share(&r, &h);
    let split = earth_tech::passive_split(&r, &h, earth_tech::focus_now(&r, &h));
    let of = |t: &str| split.iter().find(|x| x.0 == t).unwrap().2;
    assert_eq!(of("fringe"), of("society"));
    assert_eq!(of("fringe") + of("society"), (own * share).mul_int(3));
    let f0 = pts(&g, "fringe");
    // What is sent reaches it.
    set(&mut g, "earth_tech_points", "10");
    earth_tech::day(&r, &mut g);
    assert!(pts(&g, "fringe") > f0, "Active grows it");
}

/// 444: the gap's Earth research is split by the ticks and Focus's share held at the
/// retirement, Fringe included, and the view says so for the Retirement panel; with nothing
/// ticked it stays even.
#[test]
fn focus_lasts_through_a_retirements_gap() {
    let r = rules();
    let mut g = later(&r, 7);
    focus_held(&r, &mut g);
    let gap = |g: &GameState| {
        let x = r.view(g).earth_tech.unwrap().gap.unwrap();
        (x.focused, x.tracks)
    };
    assert_eq!(gap(&g), (false, vec!["industry", "space", "society"]), "nothing ticked");
    let mut even = g.clone();
    r.apply(&mut g, &Action::SetEarthTechTrack { track: "fringe".into(), on: true }).unwrap();
    assert_eq!(gap(&g), (true, vec!["fringe"]));
    set(&mut g, "earth_tech_points", "0");
    let share = earth_tech::focus_share(&r, &g);
    let passive = r.p.earth_tech.passive_per_day;
    let days = (timeline::gap_end(&r, &g).unwrap() - g.saga.timeline.as_ref().unwrap().day) as i64;
    assert!(share > Fx::ZERO && days > 0);
    let (f0, i0) = (pts(&g, "fringe"), pts(&g, "industry"));
    super::support::retire(&r, &mut g);
    assert_eq!(pts(&g, "fringe") - f0, (passive * share).mul_int(3 * days), "the share held at the retirement");
    assert_eq!(pts(&g, "industry") - i0, (passive - passive * share).mul_int(days));
    // Nothing ticked: even, Fringe nothing.
    let i0 = pts(&even, "industry");
    super::support::retire(&r, &mut even);
    assert_eq!(pts(&even, "industry") - i0, passive.mul_int(days));
    assert_eq!(pts(&even, "fringe"), Fx::ZERO);
    // A tick with no Focus held: even too. On the arrival's eve a retirement costs no days.
    let mut none = later(&r, 7);
    r.apply(&mut none, &Action::SetEarthTechTrack { track: "fringe".into(), on: true }).unwrap();
    assert_eq!(earth_tech::focus_share(&r, &none), Fx::ZERO);
    assert!(!gap(&none).0);
    let t = none.saga.timeline.as_mut().unwrap();
    t.day = t.arrival - 1;
    assert!(r.view(&none).earth_tech.unwrap().gap.is_none());
}

/// 444: projects raise Earth's own research (the Telescope 4 a day, Artificial Cognition 3,
/// the Laser Uplink 1, its total; 613): split over the passive tracks with none lost, Focus takes
/// its share, not counted as made, named on the view, kept through a retirement, gone with
/// the timeline.
#[test]
fn projects_raise_earths_own_research() {
    let r = rules();
    let mut g = later(&r, 7);
    let own = |g: &GameState| r.view(g).earth_tech.unwrap().passive;
    let base = r.p.earth_tech.passive_per_day.mul_int(3);
    assert_eq!(own(&g), base);
    let all = ["industry", "space", "society", "fringe"];
    let sum = |g: &GameState| all.iter().fold(Fx::ZERO, |a, t| a + pts(g, t));
    let mut want = base;
    for (id, amount) in [("deep_space_telescope", "4"), ("artificial_cognition", "3"), ("lunar_laser_uplink", "1")] {
        crate::modules::projects::mark_completed(&mut g, id);
        want += f(amount);
        assert_eq!(own(&g), want, "{id}");
    }
    let v = r.view(&g).earth_tech.unwrap();
    let names: Vec<_> = v.own_sources.iter().map(|x| (x.name.as_str(), x.per_day)).collect();
    assert_eq!(
        names,
        [
            ("Earth's scientists", base),
            ("Deep Space Telescope", f("4")),
            ("Artificial Cognition", f("3")),
            ("Laser Uplink", f("1"))
        ]
    );
    // A day adds all of it, focused or not, and none counts as made.
    focus_held(&r, &mut g);
    r.apply(&mut g, &Action::SetEarthTechTrack { track: "fringe".into(), on: true }).unwrap();
    set(&mut g, "earth_tech_points", "0");
    let made = g.saga.timeline.as_ref().unwrap().earth_tech_made;
    let (s0, f0) = (sum(&g), pts(&g, "fringe"));
    earth_tech::day(&r, &mut g);
    assert_eq!(sum(&g) - s0, want);
    // (To a step: 1 a day splits three ways.)
    let short = want * earth_tech::focus_share(&r, &g) - (pts(&g, "fringe") - f0);
    assert!(short >= Fx::ZERO && short <= Fx::EPSILON, "Focus takes its share of it: {short:?} short");
    assert_eq!(g.saga.timeline.as_ref().unwrap().earth_tech_made, made);
    // The gap runs it too, and it holds after the retirement.
    let days = (timeline::gap_end(&r, &g).unwrap() - g.saga.timeline.as_ref().unwrap().day) as i64;
    let s0 = sum(&g);
    super::support::retire(&r, &mut g);
    assert_eq!(sum(&g) - s0, want.mul_int(days));
    assert_eq!(own(&g), want, "after the retirement");
    super::reach_arrival(&r, &mut g);
    assert_eq!(own(&g), base, "a new timeline starts without them");
}

/// 514 (Matt): Fringe row 8's Lasting research adds 2 a day to Earth's own research as Artificial
/// Cognition's does, but for good: split over the tracks, Focus taking its share, through a
/// retirement's gap, named on the view, and on from the first day of every later timeline.
#[test]
fn lasting_research_raises_earths_own_for_good() {
    let r = rules();
    let mut g = later(&r, 7);
    let base = r.p.earth_tech.passive_per_day.mul_int(3);
    let want = base + f("2");
    let named = |g: &GameState| {
        let v = r.view(g).earth_tech.unwrap();
        (v.passive, v.own_sources.iter().find(|x| x.source == "starting_science").map(|x| (x.name.clone(), x.per_day)))
    };
    assert_eq!(named(&g), (base, None));
    crate::modules::projects::mark_completed(&mut g, "starting_science");
    assert_eq!(named(&g), (want, Some(("Lasting research".to_string(), f("2")))));
    let sum = |g: &GameState| ["industry", "space", "society", "fringe"].iter().fold(Fx::ZERO, |a, t| a + pts(g, t));
    focus_held(&r, &mut g);
    r.apply(&mut g, &Action::SetEarthTechTrack { track: "fringe".into(), on: true }).unwrap();
    set(&mut g, "earth_tech_points", "0");
    let (s0, f0) = (sum(&g), pts(&g, "fringe"));
    earth_tech::day(&r, &mut g);
    assert_eq!(sum(&g) - s0, want);
    // (Three tracks don't divide it: each one's share rounds down.)
    let focused = want * earth_tech::focus_share(&r, &g) - (pts(&g, "fringe") - f0);
    assert!(focused >= Fx::ZERO && focused < f("0.00001"), "Focus takes its share of it: {focused} off");
    let days = (timeline::gap_end(&r, &g).unwrap() - g.saga.timeline.as_ref().unwrap().day) as i64;
    let s0 = sum(&g);
    super::support::retire(&r, &mut g);
    assert_eq!(sum(&g) - s0, want.mul_int(days), "the gap");
    super::reach_arrival(&r, &mut g);
    assert_eq!(named(&g), (want, Some(("Lasting research".to_string(), f("2")))), "the next timeline, from its start");
    let s0 = sum(&g);
    earth_tech::day(&r, &mut g);
    assert_eq!(sum(&g) - s0, want, "and its first day");
    assert!(!g.run.today.flows.get("science").is_some_and(|m| m.contains_key("project:starting_science")));
}

/// An amount that doesn't divide by the tracks loses nothing, and a gain multiplier is in
/// the sources, which add up to what lands.
#[test]
fn a_projects_research_splits_with_none_lost() {
    let r = rules();
    let mut g = later(&r, 7);
    crate::modules::projects::mark_completed(&mut g, "deep_space_telescope");
    g.saga.waves_beaten.insert(2);
    let gain = earth_tech::gain_mult(&r, &g, "space");
    assert!(gain > Fx::ONE, "Second Wave Broken");
    let split = earth_tech::passive_split(&r, &g, earth_tech::Focus::NONE);
    let total = split.iter().fold(Fx::ZERO, |a, x| a + x.1);
    assert_eq!(total, r.p.earth_tech.passive_per_day.mul_int(3) + f("4"));
    let v = r.view(&g).earth_tech.unwrap();
    let lands = v.tracks.iter().fold(Fx::ZERO, |a, t| a + t.from_passive + t.from_focus);
    assert_eq!(v.own_sources.iter().fold(Fx::ZERO, |a, x| a + x.per_day), lands);
    let (scope, want) = (v.own_sources[1].per_day, f("4") * gain);
    assert!(scope > want - f("0.001") && scope <= want, "the Telescope's 4 with the gain: {scope}");
}

/// In every timeline after the first, Fringe is open from day 0 (248).
#[test]
fn fringe_is_open_from_day_0_of_a_later_timeline() {
    let r = rules();
    let mut g = act2(&r);
    super::reach_arrival(&r, &mut g);
    assert_eq!(g.saga.timeline.as_ref().unwrap().number, 2);
    assert_eq!(timeline::year(&r, &g), Some(r.p.timeline.act2_year));
    r.apply(&mut g, &Action::SetEarthTechTrack { track: "fringe".into(), on: true }).unwrap();
}

/// Fringe's first branch (248): the Fringe Institute part opens a global project that, built,
/// grows Fringe every day (run days and the gap's), not counted as made; the other part is
/// a credit buff.
#[test]
fn fringes_branch_project_grows_fringe_every_day() {
    let r = rules();
    let mut g = later(&r, 7);
    let t = g.saga.timeline.as_mut().unwrap();
    t.earth_tech.tracks.insert("fringe".into(), th(&r, "fringe_first"));
    r.advance(&mut g, 1);
    let row = crate::content::content().earth_tech("fringe_first").unwrap();
    assert!(earth_tech::waiting(&g, row), "the branch waits for its pick");
    let p = crate::content::content().project("fringe_institute").unwrap();
    assert!(!crate::modules::projects::unlocked(&r, &g, p), "not before the pick");
    let mut h = g.clone();
    r.apply(&mut h, &Action::EarthTechPick { upgrade: "fringe_first".into(), part: "fringe_dividends".into() })
        .unwrap();
    assert_eq!(crate::modifiers::modifier(&r, &h, "credit_income_mult"), f("1.1"));
    r.apply(&mut g, &Action::EarthTechPick { upgrade: "fringe_first".into(), part: "fringe_institute_charter".into() })
        .unwrap();
    assert!(crate::modules::projects::unlocked(&r, &g, p), "the pick opens it");
    let v = r.view(&g).earth_tech.unwrap();
    let up = v.tracks.iter().find(|t| t.id == "fringe").unwrap().upgrades.iter().find(|u| u.id == "fringe_first");
    let up = up.unwrap();
    let opens = up.parts[0].effects.iter().find(|x| x.target == "Opens project").expect("what the part opens");
    assert_eq!(opens.items[0].label, "Fringe Institute");
    crate::modules::projects::mark_completed(&mut g, "fringe_institute");
    let per = earth_tech::project_per_day(&r, &g, "fringe");
    assert!(per > Fx::ZERO);
    let (f0, made) = (pts(&g, "fringe"), g.saga.timeline.as_ref().unwrap().earth_tech_made);
    earth_tech::day(&r, &mut g);
    // × Fringe's gain key (1 with no talent).
    let per = per * earth_tech::gain_mult(&r, &g, "fringe");
    assert_eq!(pts(&g, "fringe") - f0, per, "its grant a day");
    assert_eq!(g.saga.timeline.as_ref().unwrap().earth_tech_made, made, "not counted as made");
    let f1 = pts(&g, "fringe");
    earth_tech::gap_day(&r, &mut g, earth_tech::Focus::NONE);
    assert_eq!(pts(&g, "fringe") - f1, per, "and in a retirement's gap");
}

/// 252: a pad's "would pay" is what the launch pays, Fringe Dividends' ×1.1 included; 297:
/// a best launch and trade credits count that pay too, not the worth before it (`payout`).
#[test]
fn a_pads_pays_is_what_its_launch_pays_with_fringe_dividends() {
    use super::support::own;
    let r = rules();
    let mut g = later(&r, 7);
    let t = g.saga.timeline.as_mut().unwrap();
    t.earth_tech.tracks.insert("fringe".into(), th(&r, "fringe_first"));
    r.advance(&mut g, 1);
    r.apply(&mut g, &Action::EarthTechPick { upgrade: "fringe_first".into(), part: "fringe_dividends".into() })
        .unwrap();
    own(&mut g, "launch_pad", 1);
    // Set directly: this game's quest holds the pads' goods.
    g.run.pads[0].good = Some("he3".into());
    g.run.pads[0].cargo = r.p.shipments.pad_cargo_capacity;
    set(&mut g, "propellant", "25");
    set(&mut g, "energy", "100");
    let (payout, pays) = (crate::modules::shipments::payout(&r, &g, 0), r.view(&g).pads[0].pays);
    assert!(pays > payout, "{pays} > {payout}");
    // 503: what it would pay full, from an empty pad on.
    let mut part = g.clone();
    for cargo in ["0", "50"] {
        part.run.pads[0].cargo = f(cargo);
        let p = r.view(&part).pads.remove(0);
        assert_eq!(p.pays_full, pays, "at {cargo}");
        assert!(p.pays < pays, "at {cargo}");
    }
    part.run.pads[0].good = None;
    assert_eq!(r.view(&part).pads[0].pays_full, crate::Fx::ZERO);
    let before = g.amount("credits");
    let trade = g.run.stats.trade_credits;
    r.apply(&mut g, &Action::Launch { pad: 0 }).unwrap();
    assert_eq!(g.amount("credits") - before, pays);
    assert_eq!(g.run.stats.best_launch, pays);
    assert_eq!(g.run.stats.trade_credits - trade, pays);
    let line = g.run.activity.iter().rev().find(|a| a.kind == "shipment").map(|a| a.amount);
    assert_eq!(line, Some(Some(pays)), "the feed's line: the credits paid");
}

/// The capstones (248): each track's last row. Industry's raises Earth's production; Society's,
/// Unity, makes Fund leave the other axes alone; Aerospace's and Fringe's open global projects:
/// AEGIS joins the fleet, the Swarm Jammer strips intel every day.
#[test]
fn the_capstones_end_each_track_and_do_what_they_say() {
    let r = rules();
    let c = crate::content::content();
    for tr in &c.earth_tech_tracks {
        let last = c.earth_tech.iter().rfind(|u| u.track == tr.id).unwrap();
        assert_eq!(last.row as usize, earth_tech::thresholds(&r).len(), "{}: the capstone is the last row", tr.id);
    }
    let mut g = act2(&r);
    let caps = ["total_mobilization", "aegis_program", "unity"];
    for (track, id) in ["industry", "space", "society"].iter().zip(caps) {
        g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert(track.to_string(), th(&r, id));
    }
    // K on the capstone's points, before the capstone is held (reached as the day passes).
    assert!(!earth_tech::held(&g, "total_mobilization"));
    let k0 = crate::modules::scouts::points_per_year(&r, &g);
    // Clear the branches on the way so the rows past them are reached.
    r.advance(&mut g, 1);
    for (u, p) in [
        ("electrochemistry", "building_energy_cut"),
        ("space_launch", "heavy_lift"),
        ("meditation_garden_tech", "meditation_garden_build"),
    ] {
        r.apply(&mut g, &Action::EarthTechPick { upgrade: u.into(), part: p.into() }).unwrap();
    }
    for id in caps {
        assert!(earth_tech::held(&g, id), "{id} reached");
    }
    let v = r.view(&g).earth_tech.unwrap();
    assert!(v.tracks.iter().all(|t| t.upgrades.last().unwrap().capstone), "the view marks every capstone");
    // Industry: K × 1.5 (on the points it now has) and the track's lever, ×1.2 for its 10 rows
    // (270; 513: two rows empty, and the Industry Axiom's add-on is upkeep, not production).
    let k = crate::modules::scouts::points_per_year(&r, &g);
    assert!(k >= k0 * f("1.79") && k <= k0 * f("1.81"), "K × 1.5 × 1.2: {k} from {k0}");
    assert_eq!(crate::modifiers::modifier(&r, &g, "earth_production_mult"), f("1.8"));
    // Society: Unity (271), Fund lowers the others half as much.
    g.run.ideology.clear();
    crate::modules::ideology::fund(&r, &mut g, "humanist");
    let cross = r.p.ideology.fund_cross_penalty * f("0.5");
    assert_eq!(g.run.ideology.get("nationalist").copied().unwrap_or(Fx::ZERO), -cross, "half the cross-penalty");
    // Space: AEGIS joins the fleet once its project completes.
    let aegis = c.project("aegis").unwrap();
    // 299, 602: in the Ships group, so a timeline must have ended too. Until then its row names no
    // project, and a class Earth builds has no card of the player's.
    assert!(!crate::modules::projects::unlocked(&r, &g, aegis), "not in timeline 1");
    let effects = |g: &crate::GameState, id: &str| {
        let tracks = r.view(g).earth_tech.unwrap().tracks;
        let row = tracks.into_iter().flat_map(|t| t.upgrades).find(|u| u.id == id).unwrap();
        // The Timeline view's pin says what the row's card does.
        let pin = r.view(g).saga.pins[&format!("earth_tech:{id}")].clone();
        assert_eq!(format!("{:?}", pin.effects), format!("{:?}", *row.effects), "{id}'s pin");
        let items = row.effects.iter().flat_map(|e| &e.items);
        items.map(|x| (x.label.clone(), x.opens.is_some())).collect::<Vec<_>>()
    };
    assert_eq!(effects(&g, "aegis_program"), []);
    assert_eq!(effects(&g, "cutter_yards"), [("Cutter".to_string(), false)]);
    g.career.flags.insert("later_timeline".into());
    assert_eq!(effects(&g, "aegis_program"), [("AEGIS".to_string(), true)]);
    assert_eq!(effects(&g, "cutter_yards"), [("Cutter".to_string(), true)]);
    assert!(crate::modules::projects::unlocked(&r, &g, aegis));
    let n = g.saga.timeline.as_ref().unwrap().swarm.ships.len();
    for (res, amt) in &aegis.costs {
        g.run.resources.insert(res.clone(), *amt);
    }
    for res in aegis.costs.keys() {
        let rate = crate::modules::projects::max_rate(&r, &g, aegis, res);
        r.apply(&mut g, &Action::SetProjectRate { project: "aegis".into(), resource: res.clone(), rate }).unwrap();
        // AEGIS takes its `fund_days` at the most a day, so all but a few days' worth
        // is paid in already (a retirement would clear the rates).
        let cost = crate::modules::projects::cost(&r, &g, aegis, res);
        g.career.projects.progress.entry("aegis".into()).or_default().insert(res.clone(), cost - rate.mul_int(5));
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
    assert_eq!(
        intel,
        (f("100") + r.p.scouts.intel_per_scout_day.mul_int(alive) - r.p.scouts.jammer_intel_per_day).max(Fx::ZERO)
    );
}

/// Earth Tech control (Matt, 246): the best Earth Tech made in an ended timeline sets a base,
/// `record_focus_max × E / (E + record_focus_half)`, and completed grants add theirs on top.
#[test]
fn the_earth_tech_record_sets_a_base_control_the_grants_add_to() {
    use crate::modules::timeline;
    let r = rules();
    let mut g = act2(&r);
    assert_eq!(earth_tech::focus_share(&r, &g), Fx::ZERO, "timeline 1: no record, no grants");
    let t = g.saga.timeline.as_mut().unwrap();
    t.earth_tech_made = f("10000");
    t.day = t.arrival - 1;
    r.advance(&mut g, 1);
    assert_eq!(g.saga.ended, 1, "the timeline ended");
    let p = &r.p.timeline;
    let base = p.record_focus_max * (f("10000") / (f("10000") + p.record_focus_half));
    assert!(base > Fx::ZERO);
    assert_eq!(timeline::focus_base(&r, &g), base);
    assert_eq!(earth_tech::focus_share(&r, &g), base, "the base alone");
    super::set_rank(&r, &mut g, "humanist", 4);
    assert_eq!(earth_tech::focus_share(&r, &g), base, "no rank adds to it");
    g.career.projects.completions.insert("science_institute_grant".into(), 3);
    assert_eq!(earth_tech::focus_share(&r, &g), base + f("0.03"));
    let v = r.view(&g);
    let et = v.earth_tech.unwrap();
    assert_eq!(
        (et.focus_record.value, et.focus_record.timeline, et.focus_base),
        (f("10000"), 1, base),
        "the Focus tile's record"
    );
    assert_eq!(v.saga.records.focus_base, base, "the Timeline records strip's");
    // A better timeline raises it; a worse one leaves it (the best of any).
    let rec = |value| timeline::Record { value, ..Default::default() };
    assert!(
        timeline::focus_base_for(&r, &rec(f("20000"))) > base
            && timeline::focus_base_for(&r, &rec(Fx::ZERO)) == Fx::ZERO
    );
}

/// The shared grid (Matt, Dec 5; 268): every track has the same rows, row k's threshold
/// `track_total × (k / rows)^row_exponent`; a content row names its row, a track may leave a
/// row empty; the view gives the shared scale once and each upgrade its row's threshold.
#[test]
fn every_track_shares_the_rows_and_their_thresholds() {
    let r = rules();
    let ths = earth_tech::thresholds(&r);
    assert_eq!(ths.len(), 12);
    let total = f("1000000");
    assert_eq!(*ths.last().unwrap(), total, "the last row ends the track");
    for (i, &t) in ths.iter().enumerate() {
        let k = i as i64 + 1;
        // Evenly spaced since 289 (Matt, Dec 7: `row_exponent` 1; 2 before).
        let want = total.mul_ratio(k, 12);
        assert!(near(t, want, f("0.01")), "row {k}: {t}, want {want}");
    }
    let v = r.view(&act2(&r)).earth_tech.unwrap();
    assert_eq!(v.thresholds, ths, "one shared scale");
    for tr in &v.tracks {
        for u in &tr.upgrades {
            assert_eq!(u.threshold, ths[u.row as usize - 1], "{}: its row's threshold", u.id);
        }
    }
    // A row bound by the config: content past `rows` is a load error.
    let small = super::baseline_with(&[("earth_tech", "rows", serde_json::json!(11))]);
    assert!(Rules::new(&small).is_err(), "a capstone in row 12 needs 12 rows");
}

/// Matt's rulings on the grid (Dec 5; 268, the layout rules 271): capstones at row 12; each
/// track's second ship row at row 8 (550); five Axiom nodes (one each in Industry, Aerospace and
/// Society, two in Fringe) in rows 9-11, their add-ons never on their track's lever key; the
/// empty rows are 513's, never R1, R2 or R12, never the same rows as another track, and no row
/// is empty in every track; no Placeholder is left.
#[test]
fn the_grid_keeps_matts_row_rulings() {
    let c = crate::content::content();
    let mut pairs: Vec<Vec<u32>> = Vec::new();
    for tr in &c.earth_tech_tracks {
        let rows: Vec<_> = c.earth_tech.iter().filter(|u| u.track == tr.id).collect();
        assert_eq!(rows.last().unwrap().row, 12, "{}: the capstone at row 12", tr.id);
        let ships: Vec<_> = rows
            .iter()
            .filter(|u| u.effects.iter().any(|e| matches!(e, crate::content::TechEffect::Ship { .. })))
            .collect();
        if ships.len() == 2 {
            assert_eq!(ships[1].row, 8, "{}: the second ship row at row 8", tr.id);
        }
        let axioms: Vec<_> = rows
            .iter()
            .filter(|u| u.effects.iter().any(|e| matches!(e, crate::content::TechEffect::Axiom { .. })))
            .collect();
        assert_eq!(axioms.len(), if tr.id == "fringe" { 2 } else { 1 }, "{}: its Axiom nodes", tr.id);
        for a in &axioms {
            assert!((9..=11).contains(&a.row), "{}: rows 9-11", a.id);
            let addon = a.addon.as_ref().expect("its passive bonus, an add-on");
            for e in &addon.effects {
                if let crate::content::TechEffect::Modifier { key, .. } = e {
                    assert_ne!(*key, tr.lever.key, "{}: its add-on repeats its track's lever", a.id);
                }
            }
        }
        let empty: Vec<u32> = (1..=12).filter(|k| !rows.iter().any(|u| u.row == *k)).collect();
        let want: &[u32] = match tr.id.as_str() {
            "industry" => &[6, 10],
            "space" => &[10],
            "society" => &[4, 11],
            _ => &[3, 11],
        };
        assert_eq!(empty, want, "{}: its empty rows (513)", tr.id);
        assert!(empty.iter().all(|k| ![1, 2, 12].contains(k)), "{}: never R1, R2 or R12", tr.id);
        assert!(!pairs.contains(&empty), "{}: never the same pair twice", tr.id);
        pairs.push(empty);
        assert!(!rows.iter().any(|u| u.id.starts_with("placeholder_") || u.name == "Placeholder"), "{}", tr.id);
    }
    for k in 1..=12 {
        assert!(pairs.iter().any(|p| !p.contains(&k)), "row {k}: never a whole empty column");
    }
    // The rows Matt's grid removed (271) are gone.
    for id in
        ["heavy_pad", "fire_control", "quiet_mind", "industrial_policy", "orbital_foundry", "placeholder_fringe_2"]
    {
        assert!(c.earth_tech(id).is_none(), "{id}");
    }
    assert_eq!(c.earth_tech("mass_driver_tech").unwrap().track, "space");
}

/// The Axiom nodes' sectors (Matt, Dec 5; 270): each track's Axiom is the branch whose
/// capstone boosts it (Industry Logic, Aerospace Vigilance, Society Serenity), Fringe's first
/// Rhetoric and its second Logistics.
#[test]
fn each_axiom_node_gives_its_branchs_axiom() {
    let c = crate::content::content();
    let sector = |id: &str| {
        c.earth_tech(id).unwrap().effects.iter().find_map(|e| match e {
            crate::content::TechEffect::Axiom { sector } => Some(sector.as_str()),
            _ => None,
        })
    };
    assert_eq!(sector("industry_axiom"), Some("logic"));
    assert_eq!(sector("space_axiom"), Some("vigilance"));
    assert_eq!(sector("society_axiom"), Some("serenity"));
    assert_eq!(sector("fringe_axiom_1"), Some("rhetoric"));
    assert_eq!(sector("fringe_axiom_2"), Some("logistics"));
    assert_eq!(c.earth_tech("space_axiom").unwrap().name, "Aerospace Axiom");
}

/// The done-when's Axiom bars (268; typed in 270): reaching the Aerospace Axiom node gives the
/// Cortex one free Vigilance Axiom, and its add-on holds with it. A pair Theorem takes one
/// Axiom of each of its branches: Serenity's and Rhetoric's pay for Rhetoric + Serenity, not
/// for Serenity + Logic. A fall wipes them with the timeline (and the Cortex setup).
#[test]
fn an_axiom_node_gives_the_cortex_one_more_free_axiom() {
    let r = rules();
    let mut g = act2(&r);
    g.career.flags.insert(crate::modules::cortex::UNLOCK_FLAG.into());
    let free = |g: &GameState| r.view(g).cortex.unwrap().axioms_free;
    let free_in = |g: &GameState, s: &str| {
        r.view(g).cortex.unwrap().sectors.iter().find(|x| x.id == s).map(|x| x.axioms_free).unwrap()
    };
    let f0 = free(&g);
    assert!(earth_tech::axioms(&g).is_empty());
    // Aerospace's Axiom node: a Vigilance Axiom.
    let strength = crate::modifiers::modifier(&r, &g, "warship_strength_mult");
    let v0 = free_in(&g, "vigilance");
    g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert("space".into(), th(&r, "space_axiom"));
    r.advance(&mut g, 1);
    r.apply(&mut g, &Action::EarthTechPick { upgrade: "space_launch".into(), part: "heavy_lift".into() }).unwrap();
    assert!(earth_tech::held(&g, "space_axiom"));
    assert_eq!(free_in(&g, "vigilance"), v0 + 1, "one more free Vigilance Axiom");
    assert_eq!(free(&g), f0 + 1);
    assert_eq!(earth_tech::axioms(&g).get("vigilance"), Some(&1));
    assert!(
        crate::modifiers::modifier(&r, &g, "warship_strength_mult") > strength * f("1.1"),
        "its add-on, and the track's lever"
    );
    // Society's: a Serenity Axiom.
    let credit = crate::modifiers::modifier(&r, &g, "credit_income_mult");
    g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert("society".into(), th(&r, "society_axiom"));
    r.advance(&mut g, 1);
    let garden =
        Action::EarthTechPick { upgrade: "meditation_garden_tech".into(), part: "meditation_garden_build".into() };
    r.apply(&mut g, &garden).unwrap();
    assert_eq!(free(&g), f0 + 2);
    let cv = r.view(&g).cortex.unwrap();
    assert_eq!(cv.axioms_earth_tech, 2);
    assert_eq!(crate::modifiers::modifier(&r, &g, "credit_income_mult"), credit * f("1.1"), "its add-on");
    let et = r.view(&g).earth_tech.unwrap();
    let u = et.tracks.iter().flat_map(|t| &t.upgrades).find(|u| u.id == "society_axiom").unwrap();
    assert!(!u.addon_effects.is_empty(), "the view gives its add-on");
    // Serenity + Logic needs a Logic Axiom: refused.
    let learn = |id: &str| Action::CortexLearn { theorem: id.into() };
    assert!(r.apply(&mut g, &learn("theorem-serenity-logic")).unwrap_err().contains("Logic"));
    // Fringe's first (past its branch): a Rhetoric Axiom, paying for Rhetoric + Serenity.
    g.saga.timeline.as_mut().unwrap().number = 2;
    g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert("fringe".into(), th(&r, "fringe_axiom_1"));
    r.advance(&mut g, 1);
    let pick = Action::EarthTechPick { upgrade: "fringe_first".into(), part: "fringe_dividends".into() };
    r.apply(&mut g, &pick).unwrap();
    assert_eq!(earth_tech::axioms_total(&g), 3);
    r.apply(&mut g, &learn("theorem-rhetoric-serenity")).unwrap();
    assert!(g.career.cortex.theorems.contains("theorem-rhetoric-serenity"), "learned at once");
    assert_eq!(free(&g), f0 + 1, "the Vigilance Axiom left");
    assert_eq!(free_in(&g, "serenity"), 0);
    // A fall wipes the Earth Tech and the Cortex setup together: no Theorem left unpaid.
    super::reach_arrival(&r, &mut g);
    assert!(g.saga.ended >= 1, "the fall");
    assert!(earth_tech::axioms(&g).is_empty());
    assert!(g.career.cortex.theorems.is_empty());
}

/// Track passives (Matt, Dec 5; 270): every row a track reaches adds to its lever, a "Pick
/// one" once: Industry's Earth production, Aerospace's warship strength, Society's concern
/// growth, Fringe's intel growth (slower).
#[test]
fn each_row_reached_moves_its_tracks_lever() {
    let r = rules();
    let mut g = act2(&r);
    let c = crate::content::content();
    let m = |g: &GameState, k: &str| crate::modifiers::modifier(&r, g, k);
    for (track, key) in [
        ("industry", "earth_production_mult"),
        ("space", "warship_strength_mult"),
        ("society", "earth_concern_growth_mult"),
        ("fringe", "intel_growth_mult"),
    ] {
        assert_eq!(c.earth_tech_track(track).unwrap().lever.key, key);
    }
    let before = m(&g, "intel_growth_mult");
    assert_eq!(before, Fx::ONE);
    // Fringe's first two rows (its first a "Pick one", counted picked or not).
    g.saga.timeline.as_mut().unwrap().number = 2;
    g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert("fringe".into(), th(&r, "scout_study"));
    r.advance(&mut g, 1);
    // 293: the unpicked branch holds up nothing, so both rows are reached.
    assert_eq!(earth_tech::rows_reached(&g, "fringe"), 2, "the branch waits, the row after it doesn't");
    let pick = Action::EarthTechPick { upgrade: "fringe_first".into(), part: "fringe_dividends".into() };
    r.apply(&mut g, &pick).unwrap();
    assert_eq!(earth_tech::rows_reached(&g, "fringe"), 2);
    assert_eq!(m(&g, "intel_growth_mult"), f("0.92"), "4% slower a row");
    let et = r.view(&g).earth_tech.unwrap();
    let tv = et.tracks.iter().find(|t| t.id == "fringe").unwrap();
    assert_eq!((tv.lever_rows, tv.lever), (2, f("0.92")));
    // Industry's first two rows (its first a "Pick one" since 289): Earth production +2% each.
    let prod = m(&g, "earth_production_mult");
    g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert("industry".into(), th(&r, "overclocking"));
    r.advance(&mut g, 1);
    let pick = Action::EarthTechPick { upgrade: "electrochemistry".into(), part: "building_energy_cut".into() };
    r.apply(&mut g, &pick).unwrap();
    assert_eq!(m(&g, "earth_production_mult"), prod * f("1.04"));
    let parts = crate::modifiers::modifier_sources(&r, &g, "earth_production_mult");
    assert!(parts.iter().any(|(s, _)| s.label() == "Industry track, 2 nodes reached"), "{parts:?}");
}

/// Visibility (Matt, Dec 5; 270): each open track's next row not reached shows its name; later
/// unseen rows stay "??"; a row flagged `shown` shows from the start.
#[test]
fn each_tracks_next_row_shows_its_name() {
    let r = rules();
    let g = act2(&r);
    let et = r.view(&g).earth_tech.unwrap();
    for tv in et.tracks.iter().filter(|t| t.locked.is_none()) {
        let next = tv.upgrades.iter().position(|u| !u.reached).unwrap();
        assert!(tv.upgrades[next].known, "{}: its next row is named", tv.id);
        for u in &tv.upgrades[next + 1..] {
            let shown = crate::content::content().earth_tech(u.id).is_some_and(|x| x.shown);
            assert_eq!(u.known, shown, "{}: a later row stays ?? unless flagged shown", u.id);
        }
    }
    // 271: Artificial Cognition (Society row 1, the Earth Tech tutorial) is the one flagged.
    let shown: Vec<_> =
        crate::content::content().earth_tech.iter().filter(|u| u.shown).map(|u| u.id.as_str()).collect();
    assert_eq!(shown, ["artificial_cognition_tech"]);
}

/// Matt's ruling 4 (293): with Industry's row 1 ("Pick one", Electrochemistry) unpicked,
/// Industry's row 2 is still reached at its threshold; the unpicked row gives nothing.
#[test]
fn industry_row_2_is_reached_with_row_1_unpicked() {
    let r = rules();
    let mut g = act2(&r);
    g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert("industry".into(), th(&r, "overclocking"));
    r.advance(&mut g, 1);
    let row1 = crate::content::content().earth_tech("electrochemistry").unwrap();
    assert!(earth_tech::waiting(&g, row1), "row 1 waits for its pick");
    assert!(earth_tech::held(&g, "overclocking"), "row 2 reached and held all the same");
    assert!(!earth_tech::held(&g, "building_energy_cut"), "row 1 gives nothing unpicked");
}
