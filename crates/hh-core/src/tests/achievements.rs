//! The achievements grid (282, 321; docs/rules/achievements.md): rows pay with at most one
//! entry missing, rows reveal, entries count only from Act 2, the fixed program challenge
//! and its hands-off marker, 321's conditions, and the four kinds of row reward.

use super::support::cheat;
use super::{f, rules};
use crate::action::{Action, Cheat};
use crate::content::{content, AchievementCondition as C};
use crate::modules::{achievements, boredom, cortex};
use crate::{Fx, GameState, Rules};

fn earn_row(g: &mut GameState, row: &str, n: usize) {
    for a in achievements::entries(row).take(n) {
        g.career.achievements.insert(a.id.clone());
    }
}

fn new_game(r: &Rules) -> GameState {
    r.new_game(7)
}

/// Act 2 (timeline 1), where entries count.
fn act2(r: &Rules) -> GameState {
    super::revealed(r, 7)
}

fn entry(id: &str) -> &'static crate::content::Achievement {
    content().achievements.iter().find(|a| a.id == id).unwrap_or_else(|| panic!("entry {id}"))
}

fn earned(g: &GameState, id: &str) -> bool {
    g.career.achievements.contains(id)
}

#[test]
fn a_row_pays_with_one_entry_missing_and_not_before() {
    let r = rules();
    let mut g = new_game(&r);
    let gain = || crate::modifiers::modifier(&r, &g, "ideology_gain_mult");
    assert_eq!(gain(), Fx::ONE);
    earn_row(&mut g, "row1", 4);
    assert!(!achievements::row_paid(&r, &g, "row1"), "4 of 6 pay nothing");
    assert_eq!(crate::modifiers::modifier(&r, &g, "ideology_gain_mult"), Fx::ONE);
    earn_row(&mut g, "row1", 5);
    assert!(achievements::row_paid(&r, &g, "row1"), "5 of 6 pay");
    assert_eq!(crate::modifiers::modifier(&r, &g, "ideology_gain_mult"), f("1.1"));
}

#[test]
fn an_old_saves_ids_count_for_nothing() {
    let r = rules();
    let mut g = new_game(&r);
    for id in ["silicon_valley", "bulk_shipper", "strip_mining", "top_of_market", "stockpiler", "x"] {
        g.career.achievements.insert(id.into());
    }
    assert!(content().achievement_rows.iter().all(|row| achievements::earned_in(&g, &row.id) == 0));
}

/// 321: nothing is earned in Act 1, however well its condition holds; the same holds in Act 2.
#[test]
fn entries_are_earned_only_from_act_2() {
    let r = rules();
    let mut g = new_game(&r);
    g.run.stats.shipments = 10_000;
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "freight_line"), "Act 1 earns nothing");
    assert_eq!(achievements::closed(&r, &g, entry("freight_line")), Some("From Act 2"));
    assert_eq!(achievements::hands_off_days(&g), None, "no marker in Act 1");
    // Act 1's last day: the Telescope set Act 2's flag, but the run is Act 1's long one.
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    g.run.day = 7000;
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "long_haul") && !earned(&g, "freight_line"), "nor on Act 1's last day");
    let mut g = act2(&r);
    g.run.stats.shipments = 10_000;
    achievements::check(&r, &mut g);
    assert!(earned(&g, "freight_line"));
}

/// Rank entries count what the run gained, not the score it carried in.
#[test]
fn a_rank_entry_counts_only_the_runs_own_gain() {
    let r = rules();
    let mut g = act2(&r);
    let five = crate::modules::ideology::score_for_rank(&r, 5);
    g.career.ideology.insert("nationalist".into(), five);
    g.run.ideology.insert("nationalist".into(), five);
    g.run.ideology.insert("humanist".into(), five);
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "two_minds"), "the carried rank 5 is no gain");
    g.run.ideology.insert("nationalist".into(), five + five);
    achievements::check(&r, &mut g);
    assert!(earned(&g, "two_minds"));
}

/// 321's reveal points: row 1 at Act 2's start, each later row at its quest.
#[test]
fn rows_reveal_by_stage_by_an_entry_or_by_the_row_before() {
    let r = rules();
    let mut g = new_game(&r);
    let rows = &content().achievement_rows;
    assert!(!achievements::row_visible(&r, &g, &rows[0]), "row 1 waits for Act 2");
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    assert!(achievements::row_visible(&r, &g, &rows[0]), "row 1 shows from Act 2's start");
    assert!(!achievements::row_visible(&r, &g, &rows[1]), "row 2 waits");
    earn_row(&mut g, "row1", 3);
    assert!(!achievements::row_visible(&r, &g, &rows[1]));
    earn_row(&mut g, "row1", 4);
    assert!(achievements::row_visible(&r, &g, &rows[1]), "4 of row 1 reveal row 2");
    assert!(!achievements::row_visible(&r, &g, &rows[2]));
    let any = achievements::entries("row3").next().unwrap().id.clone();
    g.career.achievements.insert(any);
    assert!(achievements::row_visible(&r, &g, &rows[2]), "an entry earned reveals its row");
    let quests: Vec<String> = rows[1..]
        .iter()
        .map(|row| match &row.reveal {
            crate::content::Visibility::QuestActive { quest } => quest.clone(),
            v => panic!("{v:?}"),
        })
        .collect();
    assert_eq!(quests, ["qartificial_cognition", "qfeed_the_yards", "qearths_armada", "qsilenced"]);
}

#[test]
fn the_fixed_program_challenge_breaks_on_a_purchase_or_a_later_program_change() {
    let r = rules();
    let mut g = new_game(&r);
    assert!(achievements::program_fixed(&g));
    // Day 0: processors may move.
    let _ = r.apply(&mut g, &Action::SetProcessors { program: 0, processors: 1 });
    assert!(achievements::program_fixed(&g), "the first day's setup is allowed");
    r.advance(&mut g, 1);
    let _ = r.apply(&mut g, &Action::Launch { pad: 0 });
    let _ = r.apply(&mut g, &Action::SetActive { building: "solar_panel".into(), active: 0 });
    assert!(achievements::program_fixed(&g), "a refused or allowed non-program action leaves it");
    let mut h = g.clone();
    if r.apply(&mut h, &Action::SetProcessors { program: 0, processors: 1 }).is_ok() {
        assert!(!achievements::program_fixed(&h), "a processor change after day 1 breaks it");
    }
    let mut h = act2(&r);
    assert!(achievements::program_fixed(&h));
    assert_eq!(achievements::hands_off_days(&h), Some(h.run.day + 1), "the hands-off marker counts the days");
    for res in ["credits", "regolith", "titanium", "ice", "circuits", "land"] {
        h.run.resources.insert(res.into(), Fx::from_int(50));
    }
    let bought = content().buildings.iter().any(|b| r.apply(&mut h, &Action::Buy { building: b.id.clone() }).is_ok());
    assert!(bought, "some building is buyable");
    assert!(!achievements::program_fixed(&h), "a hand purchase breaks it");
    assert_eq!(achievements::hands_off_days(&h), None, "and the marker goes");
    // A new run starts fixed again.
    crate::modules::career::retire(&r, &mut h, false);
    assert!(achievements::program_fixed(&h));
}

#[test]
fn a_fixed_program_entry_needs_a_fixed_run() {
    let r = rules();
    let mut g = act2(&r);
    let a = content().achievements.iter().find(|a| a.fixed_program && a.row == "row1").unwrap();
    let C::RunDays { days } = a.condition else { panic!("row 1's is a run length") };
    g.run.day = days;
    g.run.program_touched = true;
    achievements::check(&r, &mut g);
    assert!(!earned(&g, &a.id));
    g.run.program_touched = false;
    achievements::check(&r, &mut g);
    assert!(earned(&g, &a.id));
}

/// A run-length entry is earned on the day its bar first reads full, never shown "365 / 365"
/// unearned (292: the check ran before the day's increment and counted a day short).
#[test]
fn a_run_length_entry_is_earned_the_day_its_bar_fills() {
    let r = rules();
    let mut g = act2(&r);
    let a = entry("long_haul");
    let C::RunDays { days } = a.condition else { panic!("a run length") };
    g.run.day = days - 2;
    r.advance(&mut g, 1);
    assert!(!earned(&g, &a.id), "a day short");
    r.advance(&mut g, 1);
    assert_eq!(g.run.day, days, "the bar reads full");
    assert!(earned(&g, &a.id), "and the entry is earned");
}

/// 321: Powerhouse counts program commands' energy only.
#[test]
fn powerhouse_counts_only_program_commands_energy() {
    let r = rules();
    let mut g = act2(&r);
    let C::ProgramEnergyInADay { at_least } = entry("powerhouse").condition else { panic!() };
    g.track("buy", "energy", Fx::ZERO, at_least * Fx::from_int(10));
    g.track("projects", "energy", Fx::ZERO, at_least * Fx::from_int(10));
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "powerhouse"), "a purchase's or a project's energy is no program's");
    g.track("program:0", "energy", Fx::ZERO, at_least - Fx::ONE);
    g.track("program:1", "energy", Fx::ZERO, Fx::ONE);
    assert_eq!(achievements::program_energy_today(&g), at_least);
    achievements::check(&r, &mut g);
    assert!(earned(&g, "powerhouse"));
}

/// 321's run counts: Promote runs, research by a day, Insight paid to ATLAS.
#[test]
fn the_run_counts_settle_their_entries() {
    let r = rules();
    let mut g = act2(&r);
    let C::PromotesInRun { at_least } = entry("squeeze_play").condition else { panic!() };
    g.run.stats.promotes = at_least - 1;
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "squeeze_play"));
    g.run.stats.promotes = at_least;
    achievements::check(&r, &mut g);
    assert!(earned(&g, "squeeze_play"));

    let C::ResearchByDay { at_least, by_day } = entry("quick_study").condition else { panic!() };
    let mut late = g.clone();
    // 322: the shown day is `run.day + 1`, so "by day 200" ends with run.day 199's tick.
    late.run.day = by_day;
    late.run.stats.research_completed = at_least;
    achievements::check(&r, &mut late);
    assert!(!earned(&late, "quick_study"), "too late in the run: day {}", by_day + 1);
    assert_eq!(achievements::closed(&r, &late, entry("quick_study")), Some("Not this run"));
    let mut last = g.clone();
    last.run.day = by_day - 1;
    last.run.stats.research_completed = at_least;
    achievements::check(&r, &mut last);
    assert!(earned(&last, "quick_study"), "on day {by_day} itself");
    g.run.stats.research_completed = at_least;
    achievements::check(&r, &mut g);
    assert!(earned(&g, "quick_study"));

    // 377: Generous Neighbor counts the timeline's Insight to ATLAS, across its runs.
    let C::AtlasPaidInTimeline { at_least } = entry("generous_neighbor").condition else { panic!() };
    g.saga.timeline.as_mut().unwrap().atlas_paid = at_least - Fx::from_int(1);
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "generous_neighbor"));
    g.saga.timeline.as_mut().unwrap().atlas_paid = at_least;
    achievements::check(&r, &mut g);
    assert!(earned(&g, "generous_neighbor"));
}

/// 453: Boomtown counts each building once, the granted copies (the Foundation Grant's) among
/// them: 15 owned by day 100 earn it, 14 don't.
#[test]
fn boomtown_counts_every_building_once() {
    let r = rules();
    let C::BuildingsByDay { at_least, by_day } = entry("boomtown").condition else { panic!() };
    assert_eq!((at_least, by_day), (15, 100));
    // 7 granted, and the rest bought up to `owned`; `run.day + 1` is the day being run (322).
    let base = |owned: u32, day: u64| {
        let mut g = act2(&r);
        g.run.buildings.clear();
        crate::modules::economy::grant_bonus(&mut g, "solar_panel", 7);
        super::support::own(&mut g, "excavator", owned - 7);
        g.run.day = day - 1;
        achievements::check(&r, &mut g);
        earned(&g, "boomtown")
    };
    assert!(!base(14, 100), "14 owned, 7 of them granted");
    assert!(base(15, 100), "15 owned, on day 100 itself");
    assert!(!base(15, 101), "a day late");
}

/// First Profit counts a circuit-board launch alone.
#[test]
fn first_profit_counts_a_circuit_launch_only() {
    let r = rules();
    let mut g = act2(&r);
    let C::ShipmentRevenue { at_least, .. } = entry("first_profit").condition else { panic!() };
    achievements::on_shipment(&r, &mut g, "he3", at_least * Fx::from_int(2));
    assert!(!earned(&g, "first_profit"), "Helium-3 is no circuit board");
    achievements::on_shipment(&r, &mut g, "circuits", at_least);
    assert!(earned(&g, "first_profit"));
}

/// Arbitrageur: settled at a run-year's end, on that run-year's launches, which then start over.
#[test]
fn the_speculator_share_is_read_at_each_run_years_end() {
    let r = rules();
    let mut g = act2(&r);
    let C::SpeculatorShareInYear { share_under, pay_at_least } = entry("arbitrageur").condition else { panic!() };
    let dpy = r.p.economy.days_per_year as u64;
    // Too dear a share: missed, and the run-year's counts start over.
    g.run.day = dpy - 1;
    g.run.stats.year_pay = pay_at_least;
    g.run.stats.year_take = pay_at_least;
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "arbitrageur"));
    assert_eq!((g.run.stats.year_pay, g.run.stats.year_take), (Fx::ZERO, Fx::ZERO));
    // A cheap share mid-year waits for the year's end.
    let take = pay_at_least * share_under / Fx::from_int(2);
    g.run.day = dpy + 10;
    g.run.stats.year_pay = pay_at_least;
    g.run.stats.year_take = take;
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "arbitrageur"), "mid-year");
    // Under the floor: missed however cheap.
    let mut thin = g.clone();
    thin.run.day = 2 * dpy - 1;
    thin.run.stats.year_pay = pay_at_least - Fx::ONE;
    achievements::check(&r, &mut thin);
    assert!(!earned(&thin, "arbitrageur"), "launches paid too little");
    g.run.day = 2 * dpy - 1;
    achievements::check(&r, &mut g);
    assert!(earned(&g, "arbitrageur"));
}

#[test]
fn a_rank_5_project_and_talent_points_spent() {
    let r = rules();
    let mut g = act2(&r);
    // Conscience Vote: all three rank-5 projects in one timeline (Matt, Dec 10; 324).
    g.career.projects.completions.insert("research_archive".into(), 1);
    g.career.projects.completions.insert("ai_consciousness".into(), 1);
    let C::TalentPointsSpent { at_least } = entry("full_mind").condition else { panic!() };
    g.career.cortex.ranks.insert("a".into(), at_least - 1);
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "conscience_vote"), "two of three");
    // 330 (Matt, Dec 11): two carried into a super timeline from the one before and the
    // third built in it don't earn it: only projects completed in the timeline count.
    let mut carried = g.clone();
    for id in ["research_archive", "ai_consciousness"] {
        carried.saga.timeline.as_mut().unwrap().projects_carried.insert(id.into(), 1);
    }
    carried.career.projects.completions.insert("power_exchange".into(), 1);
    achievements::check(&r, &mut carried);
    assert!(!earned(&carried, "conscience_vote"), "two carried, one built here");
    g.career.projects.completions.insert("power_exchange".into(), 1);
    achievements::check(&r, &mut g);
    assert!(earned(&g, "conscience_vote"));
    assert!(!earned(&g, "full_mind"));
    g.career.cortex.ranks.insert("b".into(), 1);
    achievements::check(&r, &mut g);
    assert!(earned(&g, "full_mind"));
}

/// Full Roster: Ships-group ships of the entry's count of classes this timeline (327: any of
/// the classes Earth's yards build; was every one of them).
#[test]
fn full_roster_needs_its_count_of_classes_built() {
    let r = rules();
    let mut g = act2(&r);
    let open = crate::modules::earth_tech::open_ships(&g);
    let class_project = |kind: &str| {
        content()
            .projects
            .iter()
            .find(|p| {
                p.is_ship()
                    && p.rewards
                        .iter()
                        .any(|x| matches!(x, crate::content::ProjectReward::Ship { ship } if ship == kind))
            })
            .unwrap()
            .id
            .clone()
    };
    let C::ShipClassesBuilt { classes } = entry("full_roster").condition else { panic!() };
    assert!((open.len() as u32) < classes, "the start's classes alone are under the floor");
    for kind in &open {
        g.career.projects.completions.insert(class_project(kind), 1);
    }
    assert_eq!(achievements::ship_classes(&g), (open.len() as u32, open.len() as u32));
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "full_roster"), "every open class built, but fewer than {classes}");
    // Open classes up to the floor through their Earth Tech rows: one unbuilt, then built.
    for (upgrade, kind) in [("tender_yards", "tender"), ("hornet_yards", "hornet"), ("carrier_yards", "carrier")] {
        if (crate::modules::earth_tech::open_ships(&g).len() as u32) >= classes {
            break;
        }
        cheat(&r, &mut g, Cheat::EarthTechRow { upgrade: upgrade.into() });
        assert!(crate::modules::earth_tech::open_ships(&g).iter().any(|s| s == kind), "{upgrade} opens {kind}");
    }
    let open = crate::modules::earth_tech::open_ships(&g);
    assert!(open.len() as u32 >= classes);
    achievements::check(&r, &mut g);
    assert!(!earned(&g, "full_roster"), "a newly open class unbuilt");
    // 322: a super timeline's carried ships were the timeline before's, not this one's.
    let mut carried = g.clone();
    for kind in &open {
        carried.career.projects.completions.insert(class_project(kind), 1);
        carried.saga.timeline.as_mut().unwrap().projects_carried.insert(class_project(kind), 1);
    }
    assert_eq!(achievements::ship_classes(&carried).0, 0, "carried ships count none");
    achievements::check(&r, &mut carried);
    assert!(!earned(&carried, "full_roster"), "only carried ships");
    // 327: any `classes` classes earn it, with an open class still unbuilt.
    cheat(&r, &mut g, Cheat::EarthTechRow { upgrade: "dreadnought_yards".into() });
    let open = crate::modules::earth_tech::open_ships(&g);
    assert!(open.len() as u32 > classes, "a class past the count is open");
    for kind in open.iter().take(classes as usize) {
        g.career.projects.completions.insert(class_project(kind), 1);
    }
    achievements::check(&r, &mut g);
    assert!(earned(&g, "full_roster"), "{classes} classes built, one open class not");
}

/// The battle entries settle at a won wave: ships kept and the shown odds.
#[test]
fn a_won_wave_settles_the_battle_entries() {
    let r = rules();
    let mut g = super::later(&r, 3);
    g.run.enabled_panels.insert("retirement".into());
    cheat(&r, &mut g, Cheat::Warships { count: 160 });
    cheat(&r, &mut g, Cheat::ToArrival);
    let mut days = 0;
    while g.saga.timeline.as_ref().is_some_and(|t| t.battle.fights.is_empty()) && days < 2000 {
        r.advance(&mut g, 1);
        days += 1;
    }
    let f = g.saga.timeline.as_ref().unwrap().battle.fights[0].clone();
    assert_eq!(f.outcome, "won", "a strong fleet wins wave 1");
    let C::WaveWonKeepingShips { wave, .. } = entry("iron_wall").condition else { panic!() };
    assert!(wave.is_some_and(|w| w != 1) && !earned(&g, "iron_wall"), "Iron Wall's is a later wave");
    let C::WaveWonAtRatio { ratio_at_least } = entry("overwhelming_force").condition else { panic!() };
    let ratio = achievements::wave_ratio(&r, &f);
    assert_eq!(earned(&g, "overwhelming_force"), ratio >= ratio_at_least, "at ratio {ratio:?}");
    // Iron Wall in isolation: the same win, counted as its wave, keeping every ship.
    let mut h = g.clone();
    h.career.achievements.clear();
    let t = h.saga.timeline.as_mut().unwrap();
    let last = t.battle.fights.last_mut().unwrap();
    last.wave = wave.unwrap();
    last.ships_left = last.start.ships.len() as u32;
    achievements::on_wave(&r, &mut h, wave.unwrap(), true, &[]);
    assert!(earned(&h, "iron_wall"), "every ship kept");
    // One ship short of its share kept (339: the share is every ship that met the wave).
    let C::WaveWonKeepingShips { share_at_least, .. } = entry("iron_wall").condition else { panic!() };
    let t = h.saga.timeline.as_mut().unwrap();
    let last = t.battle.fights.last_mut().unwrap();
    let met = last.start.ships.len() as u32;
    last.ships_left = (share_at_least.to_f64() * f64::from(met)).ceil() as u32 - 1;
    h.career.achievements.clear();
    achievements::on_wave(&r, &mut h, wave.unwrap(), true, &[]);
    assert!(!earned(&h, "iron_wall"), "a ship under its share kept");
}

#[test]
fn row_3_adds_a_talent_point() {
    let r = rules();
    let mut g = new_game(&r);
    g.career.flags.insert(cortex::UNLOCK_FLAG.into());
    let before = cortex::points(&r, &g).earned;
    let kept = |g: &GameState| r.view(g).cortex.unwrap().bonus_points;
    let kept_before = kept(&g);
    earn_row(&mut g, "row3", 5);
    assert_eq!(cortex::points(&r, &g).earned, before + 1);
    assert_eq!(kept(&g), kept_before + 1, "told as permanent (458)");
}

/// Row 4 raises the boredom cap by 200 at once, in later runs and in later timelines, and
/// Boredom's card names Achievements among the cap's sources (502).
#[test]
fn row_4_raises_the_boredom_cap_for_good() {
    let r = rules();
    let mut g = act2(&r);
    g.run.enabled_panels.insert("retirement".into());
    g.career.flags.insert("act2".into()); // the Achievements tile shows
    let named = |g: &GameState| serde_json::to_string(&r.view(g).help).unwrap().contains("\"achievements\"");
    let base = r.p.boredom.base_cap;
    assert_eq!(boredom::cap(&r, &g), Some(base));
    assert!(!named(&g));
    earn_row(&mut g, "row4", 5);
    let raised = Some(base + Fx::from_int(200));
    assert_eq!(boredom::cap(&r, &g), raised, "at once");
    assert_eq!(r.view(&g).boredom.cap, raised);
    assert!(named(&g), "a source on Boredom's card");
    let run = g.career.run_number;
    r.apply(&mut g, &Action::Retire).unwrap();
    assert!(g.career.run_number > run);
    assert_eq!(boredom::cap(&r, &g), raised, "in a later run");
    let ended = g.saga.ended;
    cheat(&r, &mut g, Cheat::ToArrival);
    for _ in 0..3000 {
        if g.saga.ended > ended {
            break;
        }
        r.advance(&mut g, 1);
    }
    assert!(g.saga.ended > ended, "the timeline ended");
    assert_eq!(boredom::cap(&r, &g), raised, "in a later timeline");
}

/// Row 5 multiplies shipyard output, its row named among the sources (502).
#[test]
fn row_5_raises_shipyard_output() {
    let r = rules();
    let mut g = act2(&r);
    let key = "earth_production_mult";
    let before = crate::modifiers::modifier(&r, &g, key);
    earn_row(&mut g, "row5", 5);
    assert_eq!(crate::modifiers::modifier(&r, &g, key), before * f("1.1"));
    let parts = crate::modifiers::modifier_sources(&r, &g, key);
    assert!(parts.iter().any(|(s, x)| s.label() == "Achievements: Row 5" && *x == f("1.1")), "{parts:?}");
}

#[test]
fn row_2_cuts_the_gap() {
    let r = rules();
    let mut g = new_game(&r);
    assert_eq!(crate::modifiers::modifier(&r, &g, "gap_days_mult"), Fx::ONE);
    earn_row(&mut g, "row2", 5);
    assert_eq!(crate::modifiers::modifier(&r, &g, "gap_days_mult"), f("0.9"));
}

#[test]
fn the_view_lays_out_five_rows_of_six_with_progress() {
    let r = rules();
    let g = act2(&r);
    let v = r.view(&g);
    let crate::view::Shown::Built(a) = &v.achievements else { panic!("built") };
    assert_eq!(a.rows.len(), 5);
    assert!(a.rows.iter().all(|row| row.entries.len() == 6 && row.needed == 5));
    assert!(a.rows[0].entries.iter().any(|e| e.progress.is_some()));
    assert_eq!(a.hands_off_days, Some(g.run.day + 1));
}
