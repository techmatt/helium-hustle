//! Chorus Tech (664; docs/rules/chorus.md): when it opens, its cores, each pick for the timeline it
//! is taken in, Silence ATLAS's silence, the `pick` line's outcomes, and that nothing names it before
//! it opens.

use super::support::{assign, cheat, nearly_paid, own, put_ok, retire, why, write};
use super::{baseline_with, f, fall, later, outcomes, rules, set};
use crate::action::{Action, Cheat};
use crate::content::{content, ChorusEffect};
use crate::modules::{atlas, chorus, cortex, earth_tech, economy, projects, research};
use crate::state::{GameState, HandAct, LineOutcome as O};
use crate::view::{Light, PickState};
use crate::{Fx, Rules};

/// Opens Chorus Tech in a game whose timeline runs, as its card does.
pub(super) fn open(g: &mut GameState) {
    g.career.flags.insert(chorus::OPEN_FLAG.into());
}

pub(super) fn pick(id: &str) -> Action {
    Action::ChorusPick { pick: id.into(), track: None }
}

fn leap(track: &str) -> Action {
    Action::ChorusPick { pick: "leap_ahead".into(), track: Some(track.into()) }
}

/// `id`'s pick, on Industry for one that takes a track.
fn any(id: &str) -> Action {
    if content().chorus_pick(id).unwrap().takes_track() {
        leap("industry")
    } else {
        pick(id)
    }
}

/// Rules whose timelines start with `n` cores.
fn with_cores(n: u32) -> Rules {
    Rules::new(&baseline_with(&[("chorus", "start_cores", serde_json::json!(n))])).unwrap()
}

/// The last day of a timeline whose arrival is won, its third wave not fought yet.
fn eve_of_the_win() -> GameState {
    static G: std::sync::OnceLock<GameState> = std::sync::OnceLock::new();
    G.get_or_init(|| {
        let r = rules();
        let mut g = later(&r, 3);
        cheat(&r, &mut g, Cheat::Warships { count: super::arrival::STRONG });
        cheat(&r, &mut g, Cheat::ToArrival);
        loop {
            let mut next = g.clone();
            r.advance(&mut next, 1);
            if next.saga.ended > 0 {
                return g;
            }
            g = next;
        }
    })
    .clone()
}

/// A later timeline with Chorus Tech open and every program line open.
fn game(r: &Rules) -> GameState {
    let mut g = later(r, 7);
    g.career.flags.insert(crate::modules::programs::LOGIC_FLAG.into());
    super::open_if(&mut g);
    super::open_meta(&mut g);
    g.career.flags.insert(cortex::UNLOCK_FLAG.into());
    open(&mut g);
    g
}

/// [`game`] in timeline 1, before Fringe opens.
fn fringe_shut(r: &Rules) -> GameState {
    let mut g = game(r);
    g.saga.timeline.as_mut().unwrap().number = 1;
    g
}

fn tile(r: &Rules, g: &GameState) -> bool {
    r.view(g).nav.iter().any(|t| t.id == chorus::PANEL && t.visible)
}

fn panel(r: &Rules, g: &GameState) -> crate::view::ChorusView {
    r.view(g).chorus.as_ref().unwrap().clone()
}

#[test]
fn it_opens_with_the_timeline_after_the_first_win() {
    let r = rules();
    let mut g = eve_of_the_win();
    assert!(!tile(&r, &g) && r.view(&g).chorus.is_none() && chorus::cores(&r, &g) == 0);
    assert!(r.apply(&mut g, &pick("both_ways")).is_err());
    r.advance(&mut g, 1);
    assert_eq!(g.saga.history.last().unwrap().outcome, "won");
    // The new timeline's first day, nothing played yet.
    assert_eq!(super::support::date(&g), crate::modules::timeline::first_day(&r));
    assert!(tile(&r, &g));
    let v = r.view(&g);
    let card = v.event_texts.iter().filter(|e| e.id == "chorus_card").count();
    assert_eq!(card, 1, "its card, once");
    let c = v.chorus.as_ref().unwrap();
    assert_eq!((c.free, c.spent, c.start), (1, 0, 1));
    assert!(c.picks.iter().all(|p| p.state != PickState::Taken));
    // Every later timeline, a fall's too, and no second card.
    r.advance(&mut g, 3);
    fall(&r, &mut g);
    assert!(tile(&r, &g) && chorus::cores(&r, &g) == 1);
    assert!(!r.view(&g).event_texts.iter().any(|e| e.id == "chorus_card"));
}

/// A game won before Chorus Tech was built opens it on the next day it plays.
#[test]
fn a_game_already_won_opens_it_the_next_day() {
    let r = rules();
    let mut g = later(&r, 3);
    super::ended(&mut g, |t| t.outcome = "won".into());
    r.advance(&mut g, 1);
    assert!(chorus::open(&g) && chorus::free(&r, &g) == 1);
}

#[test]
fn a_fall_opens_nothing() {
    let r = rules();
    let mut g = later(&r, 3);
    fall(&r, &mut g);
    r.advance(&mut g, 2);
    assert!(!chorus::open(&g) && !tile(&r, &g));
}

/// Bar 4: with the game as it stands the day before the win, no word of Chorus Tech's in the view,
/// the instructions, or what is completed from a letter. `names` (every content id with its name, for
/// the page's lookups) holds them as it holds every name not met yet, and the Buildings panel's Core
/// group (a `category`) is no core of these.
#[test]
fn nothing_names_it_before_the_first_win() {
    let r = rules();
    let mut g = eve_of_the_win();
    g.career.flags.insert(crate::modules::programs::LOGIC_FLAG.into());
    super::open_if(&mut g);
    super::open_meta(&mut g);
    for p in ["research", "projects"] {
        g.run.enabled_panels.insert(p.into());
    }
    let mut v = serde_json::to_value(r.view(&g)).unwrap();
    // Rows the page draws only once they show, and their hover texts with them.
    let hidden = |x: &serde_json::Value| {
        // A project's row: `web/src/ui/Projects.tsx` draws one open, done, or opened by a rank.
        if x.get("fund_text").is_some() {
            return x["unlocked"] == false && x["completed"] == false && x["fund_text"].is_null();
        }
        ["visible", "known"].iter().all(|k| x.get(k).is_none_or(|b| b == false))
            && (x.get("visible").is_some() || x.get("known").is_some())
    };
    let hidden_rows: Vec<String> = ["nav", "research", "projects"]
        .iter()
        .flat_map(|k| {
            let rows = v[*k].as_array_mut().unwrap();
            let gone: Vec<_> =
                rows.iter().filter(|x| hidden(x)).map(|x| x["id"].as_str().unwrap().to_string()).collect();
            rows.retain(|x| !hidden(x));
            gone
        })
        .collect();
    assert!(hidden_rows.iter().any(|x| x == "chorus"), "the tile is sent as hidden: {hidden_rows:?}");
    for id in ["resonance_theory", "core_reconstruction"] {
        assert!(!hidden_rows.iter().any(|x| x == id), "{id} isn't sent at all: {hidden_rows:?}");
    }
    let mut said: Vec<String> = Vec::new();
    let mut walk = vec![("view".to_string(), v)];
    while let Some((at, x)) = walk.pop() {
        match x {
            serde_json::Value::String(s) => said.push(format!("{at}: {s}")),
            serde_json::Value::Array(xs) => walk.extend(xs.into_iter().map(|x| (at.clone(), x))),
            serde_json::Value::Object(m) => walk.extend(
                m.into_iter().filter(|(k, _)| k != "names" && k != "category").map(|(k, x)| (format!("{at}.{k}"), x)),
            ),
            _ => {}
        }
    }
    let typed = crate::program_text::instructions(&r, &g, "", 0);
    said.push(serde_json::to_string(&typed).unwrap());
    for text in ["pick ", "pick b", "pick l", "if c", "if free ", "X = c", "research r", "fund c", "buy c"] {
        said.extend(crate::program_text::complete(&r, &g, text, 0).map(|c| serde_json::to_string(&c).unwrap()));
    }
    // A line typed from elsewhere reads, and waits without saying what for.
    let waits = [
        "pick both ways",
        "pick leap ahead industry",
        "if cores > 1:",
        "research resonance theory",
        "fund core reconstruction",
    ];
    for text in waits {
        let hover = crate::program_hovers::draft_line(&r, &g, text, 0, 0);
        let hover = serde_json::to_string(&hover).unwrap();
        assert!(!hover.contains("\"card\":{"), "{text} draws no card: {hover}");
        let e = crate::program_text::parse(&r, &g, text).entries.remove(0);
        let lock = crate::modules::programs::locked(&r, &g, &e);
        assert_eq!(lock.as_deref(), Some("not open yet"), "{text}");
    }
    let mut words: Vec<String> = vec!["chorus".into(), "resonance theory".into(), "core reconstruction".into()];
    words.extend(content().chorus_tech.iter().map(|p| p.name.to_lowercase()));
    for s in &said {
        let low = s.to_lowercase();
        let core = low.split(|c: char| !c.is_alphanumeric()).any(|w| w == "core" || w == "cores");
        let named = words.iter().find(|w| low.contains(w.as_str()));
        assert!(named.is_none() && !core, "{named:?} in {s}");
    }
}

/// The two sources: a project that repeats at 1.5 times the price, and a research item bought once a
/// timeline and held through its runs.
#[test]
fn cores_come_from_the_project_and_the_research() {
    let r = rules();
    let mut g = game(&r);
    let p = content().project("core_reconstruction").unwrap();
    assert!(projects::unlocked(&r, &g, p));
    let price = |g: &GameState| (projects::cost(&r, g, p, "credits"), projects::cost(&r, g, p, "science"));
    assert_eq!(price(&g), (f("100000"), f("3000")));
    nearly_paid(&r, &mut g, "core_reconstruction");
    r.advance(&mut g, 1);
    assert_eq!((chorus::free(&r, &g), price(&g)), (2, (f("150000"), f("4500"))));
    // Bought in one run, held in the next, and bought again only in the next timeline.
    g.run.enabled_panels.insert(research::RESEARCH_PANEL.into());
    set(&mut g, "science", "20000");
    let buy = Action::Research { research: "resonance_theory".into() };
    r.apply(&mut g, &buy).unwrap();
    assert_eq!(chorus::free(&r, &g), 3);
    assert!(r.apply(&mut g, &buy).is_err(), "once");
    r.apply(&mut g, &pick("both_ways")).unwrap();
    assert!(r.apply(&mut g, &pick("both_ways")).is_err(), "once a timeline");
    retire(&r, &mut g);
    assert!(g.run.research.contains("resonance_theory"), "still bought");
    let c = panel(&r, &g);
    assert_eq!((c.free, c.spent), (2, 1));
    let given: Vec<_> = c.sources.iter().map(|s| (s.id, s.given, s.done)).collect();
    assert_eq!(given, [("core_reconstruction", 1, false), ("resonance_theory", 1, true)]);
    fall(&r, &mut g);
    assert!(!g.run.research.contains("resonance_theory"));
    assert_eq!((chorus::free(&r, &g), chorus::spent(&g), price(&g).0), (1, 0, f("100000")));
}

/// What a pick's effect reads now.
fn reads(r: &Rules, g: &GameState, id: &str) -> Fx {
    match &content().chorus_pick(id).unwrap().effect {
        ChorusEffect::EarthResearchPerDay { .. } => earth_tech::research_added(r, g),
        // The rows the leap reached, from a track with no points of its own to speak of.
        ChorusEffect::TrackRows { .. } => Fx::from_int(
            earth_tech::track_rows("industry").iter().filter(|t| earth_tech::reached(g, &t.id)).count() as i64,
        ),
        ChorusEffect::BothSides => {
            Fx::from_int(i64::from(earth_tech::held(g, "heavy_lift") && earth_tech::held(g, "launch_pay")))
        }
        ChorusEffect::Modifier { key, .. } => crate::modifiers::modifier(r, g, key),
        ChorusEffect::TalentPoints { .. } => Fx::from_int(i64::from(cortex::points(r, g).earned)),
        ChorusEffect::BuildingGrowthCut { .. } => {
            let b = content().building("storage_depot").unwrap();
            -economy::cost_step(r, g, b)
        }
        ChorusEffect::SilenceAtlas => Fx::from_int(i64::from(atlas::silenced(g).is_some())),
    }
}

/// Bar 2, for every pick: its effect from the moment it is taken, through a retirement, and gone in the
/// next timeline, which starts with one core and nothing picked.
#[test]
fn each_pick_lasts_the_timeline_and_ends_with_it() {
    let one = rules();
    for p in &content().chorus_tech {
        // Enough to take it; the next timeline is the baseline's.
        let r = with_cores(p.cores);
        let mut g = game(&r);
        // Both Ways' row, waiting for its pick.
        let row = content().earth_tech("space_launch").unwrap();
        g.saga.timeline.as_mut().unwrap().earth_tech.reached.insert(row.id.clone(), 1);
        let before = reads(&r, &g, &p.id);
        r.apply(&mut g, &any(&p.id)).unwrap();
        assert_eq!((chorus::free(&r, &g), chorus::spent(&g)), (0, p.cores), "{}", p.id);
        let taken = reads(&r, &g, &p.id);
        assert!(taken > before, "{}: {before} to {taken}", p.id);
        let v = panel(&r, &g);
        assert_eq!(v.picks.iter().find(|x| x.id == p.id).unwrap().state, PickState::Taken);
        retire(&r, &mut g);
        r.advance(&mut g, 2);
        assert!(reads(&r, &g, &p.id) >= taken && chorus::taken(&g, &p.id).is_some(), "{} after a retirement", p.id);
        fall(&one, &mut g);
        assert!(reads(&one, &g, &p.id) < taken, "{} in the next timeline", p.id);
        assert_eq!((chorus::cores(&one, &g), chorus::spent(&g), chorus::free(&one, &g)), (1, 0, 1), "{}", p.id);
    }
}

/// Every number a pick changes names it.
#[test]
fn what_a_pick_changes_names_it() {
    let r = with_cores(9);
    let mut g = game(&r);
    own(&mut g, "excavator", 3);
    own(&mut g, "storage_depot", 3);
    for id in ["open_channel", "resonant_machines", "clear_mind", "modular_construction"] {
        r.apply(&mut g, &pick(id)).unwrap();
    }
    let v = r.view(&g);
    let tech = v.earth_tech.as_ref().unwrap();
    assert!(
        tech.own_sources.iter().any(|s| s.name == "Open Channel (Chorus Tech)" && s.per_day == f("15")),
        "{:?}",
        tech.own_sources
    );
    let math = serde_json::to_string(&v.buildings).unwrap();
    assert!(math.contains("Resonant Machines (Chorus Tech)") && math.contains("Modular Construction (Chorus Tech)"));
    let points = &v.cortex.as_ref().unwrap().chorus_points;
    assert_eq!(points.iter().map(|p| (p.name.as_str(), p.points)).collect::<Vec<_>>(), [("Clear Mind", 3)]);
    // 25% more of everything buildings make but energy and science, and no command's goods.
    let key = "machine_output_mult";
    for b in &content().buildings {
        let takes = b.output_modifiers.iter().any(|k| k == key);
        let kept_out = ["energy", "science"].iter().any(|x| b.produces.contains_key(*x));
        assert_eq!(takes, !b.produces.is_empty() && !kept_out, "{}", b.id);
    }
    assert!(content().resources.iter().all(|x| !x.output_modifiers.iter().any(|k| k == key)));
}

/// A leap reaches the rows its points come to at once; its points are neither multiplied nor made.
#[test]
fn leap_ahead_gives_a_track_four_rows_at_once() {
    let r = rules();
    let mut g = fringe_shut(&r);
    super::set_rank(&r, &mut g, "rationalist", 3);
    let (at, made) = {
        let t = g.saga.timeline.as_ref().unwrap();
        (t.earth_tech.tracks.get("society").copied().unwrap_or(Fx::ZERO), t.earth_tech_made)
    };
    let ahead = panel(&r, &g);
    let ahead = &ahead.picks.iter().find(|p| p.id == "leap_ahead").unwrap().tracks;
    assert!(ahead.iter().all(|t| t.id != "fringe"), "Fringe isn't open");
    let rows: Vec<u32> = ahead.iter().find(|t| t.id == "society").unwrap().rows.iter().map(|x| x.row).collect();
    assert!(r.apply(&mut g, &leap("fringe")).is_err() && r.apply(&mut g, &pick("leap_ahead")).is_err());
    assert!(r.apply(&mut g, &Action::ChorusPick { pick: "both_ways".into(), track: Some("society".into()) }).is_err());
    r.apply(&mut g, &leap("society")).unwrap();
    let t = g.saga.timeline.as_ref().unwrap();
    assert_eq!(t.earth_tech.tracks["society"] - at, earth_tech::threshold(&r, 4));
    assert_eq!(t.earth_tech_made, made, "no record moves");
    let held: Vec<u32> =
        earth_tech::track_rows("society").iter().filter(|u| earth_tech::reached(&g, &u.id)).map(|u| u.row).collect();
    assert_eq!(held, rows, "the rows the panel named");
    assert_eq!(held, [1, 2, 3], "Society has no row 4");
    assert!(r.view(&g).activity.iter().any(|a| a.kind == "chorus" && a.id == "leap_ahead"));
}

/// Both Ways: a row reached before it, one picked already, and one reached after.
#[test]
fn both_ways_gives_both_sides_before_and_after() {
    let r = rules();
    let mut g = game(&r);
    let parted: Vec<_> = content().earth_tech.iter().filter(|t| t.parts.is_some() && t.track != "fringe").collect();
    let (a, b, c) = (parted[0], parted[1], parted[2]);
    for t in [a, b] {
        g.saga.timeline.as_mut().unwrap().earth_tech.reached.insert(t.id.clone(), 1);
    }
    let part = |t: &crate::content::EarthTech, k: usize| t.parts.as_ref().unwrap()[k].id.clone();
    r.apply(&mut g, &Action::EarthTechPick { upgrade: a.id.clone(), part: part(a, 1) }).unwrap();
    r.apply(&mut g, &pick("both_ways")).unwrap();
    let all = |g: &GameState, t: &crate::content::EarthTech| {
        t.parts.as_ref().unwrap().iter().all(|p| earth_tech::held(g, &p.id)) && !earth_tech::waiting(g, t)
    };
    assert!(all(&g, a) && all(&g, b) && !all(&g, c));
    assert!(
        r.apply(&mut g, &Action::EarthTechPick { upgrade: b.id.clone(), part: part(b, 0) }).is_err(),
        "nothing to choose"
    );
    let past = earth_tech::threshold(&r, c.row);
    g.saga.timeline.as_mut().unwrap().earth_tech.tracks.insert(c.track.clone(), past);
    r.advance(&mut g, 1);
    assert!(all(&g, c), "a row reached after it");
}

/// Bar 3: taken while an effect of his runs, he leaves no effect, price, or countdown for the rest of
/// the timeline, its gap included, and can notice the player again in the next.
#[test]
fn silence_atlas_ends_him_until_the_next_timeline() {
    let r = with_cores(2);
    let mut g = game(&r);
    let much = r.p.atlas.full_land + f("10");
    g.run.resources.insert(economy::LAND.into(), much);
    for _ in 0..=u64::from(r.p.atlas.interval_days) {
        atlas::day(&r, &mut g);
    }
    r.apply(&mut g, &Action::SetAtlasShare { percent: 50 }).unwrap();
    assert!(
        atlas::effect(&g, atlas::LAND_TAX) > Fx::ZERO && atlas::owed(&g) > Fx::ZERO && atlas::countdown(&g).is_some()
    );
    assert!(atlas::credit_factor(&g) < Fx::ONE);
    r.apply(&mut g, &pick("silence_atlas")).unwrap();
    let quiet = |g: &GameState| {
        let v = r.view(g).atlas.unwrap();
        assert!(!atlas::noticed(g) && atlas::countdown(g).is_none() && atlas::owed(g) == Fx::ZERO);
        assert!(atlas::ACTIONS.iter().all(|a| atlas::effect(g, a) == Fx::ZERO));
        assert!(atlas::credit_factor(g) == Fx::ONE && atlas::share(g) == 0);
        assert!(v.price == Fx::ZERO && v.countdown.is_none() && v.silenced == Some("Silence ATLAS"));
        assert!(v.effects.iter().all(|e| e.size == Fx::ZERO) && v.timeline.is_none_or(|t| t.spikes.is_empty()));
    };
    quiet(&g);
    assert!(r.apply(&mut g, &Action::SetAtlasShare { percent: 50 }).is_err());
    for _ in 0..3 {
        g.run.resources.insert(economy::LAND.into(), much);
        r.advance(&mut g, 30);
        quiet(&g);
    }
    retire(&r, &mut g);
    quiet(&g);
    g.run.resources.insert(economy::LAND.into(), much);
    r.advance(&mut g, 5);
    quiet(&g);
    fall(&r, &mut g);
    assert!(atlas::silenced(&g).is_none());
    g.run.resources.insert(economy::LAND.into(), much);
    r.advance(&mut g, 1);
    assert!(atlas::noticed(&g), "the next timeline, he can notice the player again");
}

// ---- the `pick` line ----

/// A day of `text` in program A with `n` processors: its first line's outcome, why, and the light.
fn day(r: &Rules, g: &mut GameState, text: &str, n: u32) -> (Option<O>, Option<String>, Light) {
    own(g, "data_center", 4);
    own(g, "solar_panel", 30);
    write(r, g, text);
    assign(r, g, 0, n);
    r.advance(g, 1);
    let light = r.view(g).programs[0].status.as_ref().unwrap().light;
    (outcomes(g)[0], why(g, 0), light)
}

/// Whether `until done:` over `text` ends within a few passes.
fn ends(r: &Rules, g: &GameState, text: &str) -> bool {
    let mut g = g.clone();
    own(&mut g, "data_center", 4);
    own(&mut g, "solar_panel", 30);
    write(r, &mut g, &format!("until done:\n  {text}\nidle"));
    assign(r, &mut g, 0, 1);
    for _ in 0..8 {
        r.advance(&mut g, 1);
        if outcomes(&g)[2].is_some() {
            return true;
        }
    }
    false
}

/// The report's table, a row at a time.
#[test]
fn a_pick_line_goes_as_an_earth_tech_pick_does() {
    let r = rules();
    let fresh = game(&r);
    // Taken, then already taken.
    let mut g = fresh.clone();
    assert_eq!(day(&r, &mut g, "pick both ways", 1), (Some(O::Ran), None, Light::Green));
    assert!(chorus::taken(&g, "both_ways").is_some());
    assert_eq!(day(&r, &mut g, "pick both ways", 1), (Some(O::Done), None, Light::Green));
    assert!(ends(&r, &fresh, "pick both ways"), "until done: taken, then done");
    // Too few cores: it waits, as for a row not reached.
    let short = day(&r, &mut g.clone(), "pick clear mind", 1);
    assert_eq!(short, (Some(O::Skipped), Some("it waits for one more core".into()), Light::Green));
    let two = day(&r, &mut g.clone(), "pick silence atlas", 1);
    assert_eq!(two.1.as_deref(), Some("it waits for 2 more cores"));
    assert!(!ends(&r, &g, "pick clear mind"), "until done: goes round until the core comes");
    let row = day(&r, &mut fresh.clone(), "pick heavy lift", 1);
    assert_eq!((row.0, row.2), (Some(O::Skipped), Light::Green), "a row not reached, for comparison");
    // A track that isn't open waits too.
    let shut = fringe_shut(&r);
    let fringe = day(&r, &mut shut.clone(), "pick leap ahead fringe", 1);
    assert_eq!(fringe, (Some(O::Skipped), Some("the Fringe track isn't open yet".into()), Light::Green));
    assert!(!ends(&r, &shut, "pick leap ahead fringe"));
    assert_eq!(day(&r, &mut fresh.clone(), "pick leap ahead fringe", 1).0, Some(O::Ran), "open from timeline 2");
    assert_eq!(day(&r, &mut fresh.clone(), "pick leap ahead industry", 1).0, Some(O::Ran));
    // A leap already taken is done, whichever track the line names.
    let mut h = fresh.clone();
    r.apply(&mut h, &leap("society")).unwrap();
    assert_eq!(day(&r, &mut h, "pick leap ahead industry", 1).0, Some(O::Done));
    // Locked until it opens: passed over free, the next line run the same day.
    let mut shut = fresh.clone();
    shut.career.flags.remove(chorus::OPEN_FLAG);
    let locked = day(&r, &mut shut, "pick both ways\nidle", 1);
    assert_eq!((locked.0, locked.2, outcomes(&shut)[1]), (None, Light::Yellow, Some(O::Ran)));
    assert!(ends(&r, &shut, "pick both ways"), "a locked line holds no block");
    // `3x` repeats commands alone: red on a pick, as on an Earth Tech row's.
    for text in ["3x pick both ways", "3x pick heavy lift"] {
        assert!(super::support::red(&r, &fresh, text).is_some(), "{text}");
    }
    // The line twice, and several processors: one takes it, the rest find it done.
    for (text, n) in [("pick both ways\npick both ways", 1), ("pick both ways", 3)] {
        let mut g = fresh.clone();
        let d = day(&r, &mut g, text, n);
        assert_eq!(d.2, Light::Green, "{text} on {n}");
        r.advance(&mut g, 3);
        assert_eq!((chorus::spent(&g), r.view(&g).programs[0].status.as_ref().unwrap().light), (1, Light::Green));
    }
}

/// The done-when's line: a startup program's `pick both ways` takes it on the next timeline's first day.
#[test]
fn a_startup_program_takes_its_pick_on_the_first_day() {
    let r = rules();
    let mut g = game(&r);
    write(&r, &mut g, "pick both ways\npick clear mind\nidle");
    r.apply(&mut g, &Action::SaveLoadout { program: 0, slot: None, name: "Start".into() }).unwrap();
    r.apply(&mut g, &Action::SetStartup { loadout: Some(0) }).unwrap();
    fall(&r, &mut g);
    assert!(chorus::taken(&g, "both_ways").is_none());
    r.advance(&mut g, 1);
    assert_eq!(chorus::taken(&g, "both_ways").unwrap().day, crate::modules::timeline::first_day(&r));
}

/// The line's text both ways, and its mistakes.
#[test]
fn a_pick_line_reads_and_writes() {
    use crate::program_text::{op_text, parse_op};
    for (typed, written) in [
        ("pick both ways", "pick both ways"),
        ("PICK Both_Ways", "pick both ways"),
        ("pick leap ahead fringe", "pick leap ahead fringe"),
        ("pick Leap Ahead, Aerospace", "pick leap ahead aerospace"),
        ("pick silence atlas", "pick silence atlas"),
    ] {
        let op = parse_op(typed).unwrap();
        assert_eq!(op_text(&op), written, "{typed}");
        assert_eq!(parse_op(&op_text(&op)).unwrap(), op);
    }
    assert_eq!(parse_op("pick leap ahead").unwrap_err(), "pick leap ahead <track>");
    assert_eq!(parse_op("pick leap ahead nowhere").unwrap_err(), "no Earth Tech track \"nowhere\"");
    assert_eq!(parse_op("pick both ways fringe").unwrap_err(), "nothing goes after pick both ways");
    assert!(parse_op("pick nothing").is_err());
}

/// The free cores as a reading, and a variable named CORES still one.
#[test]
fn a_condition_reads_the_free_cores() {
    let r = with_cores(2);
    let mut g = game(&r);
    for text in ["if cores > 1:\n  pick both ways", "if free cores > 1:\n  pick both ways"] {
        let mut h = g.clone();
        day(&r, &mut h, text, 1);
        r.advance(&mut h, 2);
        assert_eq!(chorus::spent(&h), 1, "{text}");
    }
    r.apply(&mut g, &pick("clear_mind")).unwrap();
    assert!(r.view(&g).readings.iter().any(|x| x.label.as_str() == "Free cores" && *x.value == Some(Fx::ONE)));
    day(&r, &mut g, "if cores > 1:\n  pick both ways", 1);
    r.advance(&mut g, 2);
    assert_eq!(chorus::spent(&g), 1);
    let red = super::support::red(&r, &g, "var CORES = 2\nif CORES > 1:\n  idle");
    assert_eq!(red, None);
}

#[test]
fn a_pick_by_hand_ends_a_hands_free_streak() {
    let g = game(&rules());
    assert_eq!(crate::modules::achievements::hand_act(&g, &pick("both_ways")), Some(HandAct::ChorusTech));
}

/// A saved game keeps its picks.
#[test]
fn picks_survive_a_save() {
    let r = rules();
    let mut g = game(&r);
    r.apply(&mut g, &leap("industry")).unwrap();
    let json = serde_json::to_string(&g).unwrap();
    let back: GameState = serde_json::from_str(&json).unwrap();
    assert_eq!(chorus::taken(&back, "leap_ahead"), chorus::taken(&g, "leap_ahead"));
    put_ok(&r, &mut g, vec![]);
}
