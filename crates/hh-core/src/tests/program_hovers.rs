//! (512) What each word of a program line says when pointed at (`program_hovers`): each on its own
//! words, the values the interpreter's and the panels', nothing the game hasn't shown.

use std::collections::BTreeSet;

use super::support::{everything_open, put_ok, var};
use super::{f, rules};
use crate::content::{content, panel_texts};
use crate::fx::Fx;
use crate::program_hovers::{draft_line, program_line, Hover, ROWS};
use crate::program_text::{parse, parse_line};
use crate::rules::Rules;
use crate::state::{Entry, GameState, VarType, VarValue};

/// Everything open, a day in.
fn game(r: &Rules) -> GameState {
    let mut g = everything_open(r, &["geopolitical_intelligence", "trade_promotion", "market_awareness"]);
    g.run.enabled_panels.insert(crate::modules::earth_tech::PANEL.into());
    g.career.unlocked.projects.insert("power_exchange".into());
    let mut var = |name: &str, value: VarValue| var(r, &mut g, name, value);
    var("RESERVE", f("7").into());
    var("GOOD", VarValue::named(VarType::Resource, "titanium").unwrap());
    var("SHIP", VarValue::named(VarType::Project, "foundation_grant").unwrap());
    var("AXIS", VarValue::named(VarType::Ideology, "humanist").unwrap());
    g
}

/// (290, 523) `research cheapest` says what it would buy now; `below N` too, or that nothing on
/// sale costs less.
#[test]
fn research_cheapest_says_what_it_would_buy() {
    let r = rules();
    let mut g = game(&r);
    let cheapest = crate::modules::research::cheapest(&r, &g, None).expect("something on sale");
    let price = crate::modules::research::price(&r, &g, cheapest).floor_int();
    let want = (format!("research:{}", cheapest.id), format!("Cheapest now: {}", cheapest.name));
    assert_eq!(on(&r, &g, "research cheapest", "cheapest"), Some(want.clone()));
    let line = format!("research cheapest below {}", price + 1);
    for word in ["cheapest", "below"] {
        assert_eq!(on(&r, &g, &line, word), Some(want.clone()), "{word}");
    }
    let line = format!("research cheapest below {price}");
    assert_eq!(said(&r, &g, &line, "below"), format!("No research below {price} Science is on sale now."));
    // A variable says its own value; the words before it, by that value.
    assert_eq!(on(&r, &g, "research cheapest below RESERVE", "RESERVE").unwrap().1, "RESERVE: 7 now");
    assert_eq!(said(&r, &g, "research cheapest below RESERVE", "below"), "No research below 7 Science is on sale now.");
    g.run.research.extend(content().research.iter().map(|x| x.id.clone()));
    assert_eq!(said(&r, &g, "research cheapest below 500", "below"), "No research is on sale now.");
}

/// (615) A `var` line's keyword says how long each kind lasts; before Act 2 none is a `timeline var`.
#[test]
fn a_var_lines_keyword_says_how_long_each_kind_lasts() {
    let r = rules();
    let mut g = game(&r);
    let row = |id: &str| panel_texts().iter().find(|p| p.id == id).unwrap().text.clone();
    let rows = |ids: &[&str]| ids.iter().map(|id| row(&format!("variables.{id}"))).collect::<Vec<_>>().join(" | ");
    let all = rows(&["lasts", "lasts_run", "lasts_timeline", "lasts_forever"]);
    g.career.flags.insert(crate::modules::timeline::REVEAL_FLAG.into());
    for keyword in ["var", "timeline var", "forever var"] {
        assert_eq!(said(&r, &g, &format!("{keyword} RESERVE = 5"), keyword), all, "{keyword}");
    }
    g.career.flags.remove(crate::modules::timeline::REVEAL_FLAG);
    assert!(crate::modules::career::act1(&g));
    assert_eq!(said(&r, &g, "var RESERVE = 5", "var"), rows(&["lasts", "lasts_run", "lasts_forever"]));
}

/// A hover's sentences as text, numbers bare.
fn words(h: &Hover) -> String {
    h.said.iter().map(crate::said::Said::plain).collect::<Vec<_>>().join(" | ")
}

/// The hover on `word` (its first place) of a one-line draft: its card and its sentences.
fn on(r: &Rules, g: &GameState, line: &str, word: &str) -> Option<(String, String)> {
    at(r, g, line, 0, word)
}

fn at(r: &Rules, g: &GameState, text: &str, line: usize, word: &str) -> Option<(String, String)> {
    let one = text.split('\n').nth(line).unwrap();
    let k = one.find(word).unwrap_or_else(|| panic!("{word:?} is not in {one:?}"));
    let (from, to) = (one[..k].encode_utf16().count(), one[..k + word.len()].encode_utf16().count());
    let hovers = draft_line(r, g, text, line, 0);
    for (i, a) in hovers.iter().enumerate() {
        assert!(a.from < a.to && hovers.get(i + 1).is_none_or(|b| a.to <= b.from), "{one}: {hovers:?}");
    }
    let h = hovers.into_iter().find(|h| h.from <= from && to <= h.to)?;
    let card = h.card.as_ref().map_or(String::new(), |c| format!("{}:{}", c.kind, c.id));
    Some((card, words(&h)))
}

pub(super) fn said(r: &Rules, g: &GameState, line: &str, word: &str) -> String {
    on(r, g, line, word).unwrap_or_else(|| panic!("{line}: nothing on {word:?}")).1
}

fn card(r: &Rules, g: &GameState, line: &str, word: &str) -> String {
    on(r, g, line, word).unwrap_or_else(|| panic!("{line}: nothing on {word:?}")).0
}

#[test]
fn every_row_is_in_the_content_with_its_placeholders() {
    for (id, vars) in ROWS {
        let row = panel_texts().iter().find(|p| p.id == *id).unwrap_or_else(|| panic!("no row {id}"));
        let have: BTreeSet<&str> = row.vars.iter().map(String::as_str).collect();
        assert_eq!(have, vars.iter().copied().collect(), "{id}");
    }
    for p in panel_texts().iter().filter(|p| p.id.starts_with("now.")) {
        assert!(ROWS.iter().any(|(id, _)| *id == p.id), "{}: no hover says it", p.id);
    }
}

/// (581) The same for what a line or a tab's light says: each row there, filled as the engine
/// fills it, and no `light.` or `line.` row it doesn't say but the two the page picks.
#[test]
fn every_row_a_line_says_is_in_the_content_with_its_placeholders() {
    use crate::{modules::programs::WARNING_ROWS, view::LINE_ROWS};
    for (id, vars) in LINE_ROWS.iter().chain(WARNING_ROWS) {
        let row = panel_texts().iter().find(|p| p.id == *id).unwrap_or_else(|| panic!("no row {id}"));
        let have: BTreeSet<&str> = row.vars.iter().map(String::as_str).collect();
        assert_eq!(have, vars.iter().copied().collect(), "{id}");
    }
    let pages = ["line.load_failed", "line.load_skipped"];
    for p in panel_texts().iter().filter(|p| p.id.starts_with("light.") || p.id.starts_with("line.")) {
        let said = LINE_ROWS.iter().chain(WARNING_ROWS).any(|(id, _)| *id == p.id) || pages.contains(&p.id.as_str());
        assert!(said, "{}: no line says it", p.id);
    }
}

/// (665) A line that names research or a project the player hasn't met shows no card;
/// met, it has one.
#[test]
fn research_and_projects_not_met_have_no_card() {
    let r = rules();
    let mut g = game(&r);
    g.run.research.clear();
    (g.career.unlocked.research, g.career.unlocked.projects) = Default::default();
    let c = crate::content::content();
    let (mut met, mut unmet) = (0, 0);
    let mut seen = |kind: &str, id: &str, name: &str, line: String, known: bool| {
        let want = if known { format!("{kind}:{id}") } else { String::new() };
        // An unmet project's line isn't locked, so its name says nothing at all.
        let card = on(&r, &g, &line, name).map_or(String::new(), |(card, _)| card);
        assert_eq!(card, want, "{line}");
        *(if known { &mut met } else { &mut unmet }) += 1;
    };
    for x in &c.research {
        let name = x.name.to_lowercase();
        seen("research", &x.id, &name, format!("research {name}"), crate::modules::career::research_met(&g, x));
    }
    for p in &c.projects {
        let name = p.name.to_lowercase();
        seen("project", &p.id, &name, format!("fund {name} 1"), crate::modules::career::project_met(&r, &g, p));
    }
    assert!(met > 0 && unmet > 0, "{met} met, {unmet} not");
}

#[test]
fn a_things_name_opens_its_card() {
    let r = rules();
    let g = game(&r);
    for (line, word, want) in [
        ("build fabricator up to 3", "fabricator", "building:fabricator"),
        ("run fabricator all", "fabricator", "building:fabricator"),
        ("run fabricator 2", "fabricator", "building:fabricator"),
        ("set mass driver titanium", "mass driver", "building:mass_driver"),
        ("set mass driver titanium", "titanium", "res:titanium"),
        ("prioritize titanium", "titanium", "res:titanium"),
        ("prioritize helium-3, titanium", "titanium", "res:titanium"),
        ("prioritize helium-3, titanium", "helium-3", "res:he3"),
        ("if fabricator owned < 3:", "fabricator owned", "building:fabricator"),
        ("if trade promotion researched:", "trade promotion researched", "research:trade_promotion"),
        ("while foundation grant not complete:", "foundation grant", "project:foundation_grant"),
        ("research trade promotion", "trade promotion", "research:trade_promotion"),
        ("fund foundation grant max", "foundation grant", "project:foundation_grant"),
        ("fund foundation grant credits max", "credits", "res:credits"),
        ("4x sell cloud compute", "sell cloud compute", "cmd:cloud_compute"),
        ("RESERVE x sell cloud compute", "sell cloud compute", "cmd:cloud_compute"),
        ("RESERVEx sell cloud compute", "sell cloud compute", "cmd:cloud_compute"),
        ("promote GOOD", "promote", "cmd:promote_titanium"),
        ("promote GOOD", "GOOD", "res:titanium"),
        ("load pads titanium", "load pads", "cmd:load_pads"),
        ("load pads titanium", "titanium", "res:titanium"),
        ("if GOOD = helium-3:", "helium-3", "res:he3"),
        ("SHIP = foundation grant", "foundation grant", "project:foundation_grant"),
        ("ORDER = [foundation grant, power export treaty]", "power export treaty", "project:power_exchange"),
        ("focus industry", "industry", "track:industry"),
        ("fund AXIS", "fund", "cmd:fund_humanist"),
        ("2x fund AXIS", "fund", "cmd:fund_humanist"),
        ("load {run fabricator all; idle} into B", "fabricator", "building:fabricator"),
    ] {
        assert_eq!(card(&r, &g, line, word), want, "{line}: {word}");
    }
    // A keyword has none.
    for (line, word) in [
        ("build fabricator", "build"),
        ("run fabricator all", "run"),
        ("set mass driver titanium", "set"),
        ("if fabricator owned < 3:", "<"),
        ("if fabricator owned < 3:", "3:"),
        ("else:", "else"),
        ("until done:", "until"),
        ("# run fabricator all", "fabricator"),
        ("run fabricatr all", "fabricatr"),
        ("retire", "retire"),
        ("1x fund SHIP", "fund"),
    ] {
        assert_eq!(on(&r, &g, line, word), None, "{line}: {word}");
    }
}

#[test]
fn readings_say_their_value_now() {
    let r = rules();
    let mut g = game(&r);
    g.run.day = 45;
    let line = "if industry tech level < 1:";
    let level = crate::modules::earth_tech::tech_level(&r, &g, "industry");
    assert_eq!(said(&r, &g, line, "industry tech level"), format!("Industry Tech level: {level} now"));
    let truth = if level < 1 { "This condition is true now." } else { "This condition is false now." };
    assert_eq!(said(&r, &g, line, "if"), format!("{truth} | Industry Tech level: {level} now"));
    // Two parts, each its own.
    let line = "while run day > 3 and free land < 0:";
    assert_eq!(said(&r, &g, line, "while"), "This condition is false now. | True: run day > 3 | False: free land < 0");
    assert_eq!(said(&r, &g, line, "run day"), "Run day: 45 now");
    let land = crate::program_text::number(g.amount("land"));
    assert_eq!(said(&r, &g, line, "free land"), format!("Free land: {land} now"));
    assert_eq!(said(&r, &g, "else if run day > 3:", "else if"), "This condition is true now. | Run day: 45 now");
    // The remainder, on the reading and on its `% N`.
    for word in ["run day", "% 7"] {
        assert_eq!(said(&r, &g, "if run day % 7 = 3:", word), "Run day 45; 45 % 7 = 3");
    }
    assert_eq!(said(&r, &g, "if run day % RESERVE = 3:", "run day"), "Run day 45; 45 % 7 = 3");
    assert_eq!(said(&r, &g, "if run day % RESERVE = 3:", "RESERVE"), "RESERVE: 7 now");
    // A capped resource alike in either unit.
    let (amount, percent) = (said(&r, &g, "if energy < 50:", "energy"), said(&r, &g, "if energy < 50%:", "energy"));
    assert_eq!(amount, percent);
    assert!(amount.contains(" of ") && amount.ends_with("full"), "{amount}");
    // Yes or no.
    assert_eq!(said(&r, &g, "if trade promotion researched:", "trade"), "Trade Promotion is researched now");
    // A line that isn't an `if` reads too.
    assert_eq!(said(&r, &g, "RESERVE = run day", "run day"), "Run day: 45 now");
}

#[test]
fn up_to_and_all_say_what_the_step_does() {
    let r = rules();
    let mut g = game(&r);
    if let Some(b) = g.run.buildings.get_mut("fabricator") {
        b.owned = 6;
    }
    let owned = g.owned("fabricator");
    let have = |n: i64| crate::program_text::number(Fx::from_int(n));
    assert_eq!(said(&r, &g, "build fabricator up to 10", "up to 10"), format!("Have {} of 10 now", have(owned.into())));
    assert_eq!(
        said(&r, &g, "build fabricator up to RESERVE", "up to"),
        format!("Have {} of 7 now", have(owned.into()))
    );
    assert_eq!(said(&r, &g, "build fabricator up to RESERVE", "RESERVE"), "RESERVE: 7 now");
    let land = crate::program_text::number(crate::modules::economy::land_owned(&g));
    assert_eq!(said(&r, &g, "buy land up to 500", "up to 500"), format!("Have {land} of 500 now"));
    let pads = crate::modules::shipments::pads_on(&g, "titanium");
    assert_eq!(said(&r, &g, "set pads titanium 2", "2"), format!("Have {pads} of 2 now"));
    let rank = crate::modules::ideology::rank(&r, &g, "humanist");
    assert_eq!(said(&r, &g, "fund humanists up to rank 9", "up to rank 9"), format!("Rank {rank} of 9 now"));
    assert_eq!(said(&r, &g, "run fabricator all", "all"), format!("all comes to {owned} now"));
    let free = crate::modules::programs::capacity(&g) - crate::modules::programs::assigned(&g);
    let held = |t: usize| g.run.programs[t].processors;
    assert_eq!(said(&r, &g, "assign processors B all", "all"), format!("all comes to {} now", free + held(1)));
    assert_eq!(
        said(&r, &g, "assign processors B 1, this all", "all"),
        format!("all comes to {} now", (free + held(0) + held(1)).saturating_sub(1))
    );
    let this = said(&r, &g, "assign processors B 1, this all", "this");
    assert!(this.contains("here, Program A") && this.contains("Processors on Program A"), "{this}");
    let grant = content().project("foundation_grant").unwrap();
    let max = crate::program_text::number(crate::modules::projects::max_rate(&r, &g, grant, "credits"));
    assert_eq!(
        said(&r, &g, "fund foundation grant credits max", "max"),
        format!("max comes to {max} Credits a day now")
    );
}

#[test]
fn a_good_says_its_stock_and_the_panels_demand() {
    let r = rules();
    let mut g = game(&r);
    let shown = |g: &GameState| r.view(g).markets.iter().find(|m| m.good == "titanium").unwrap().pay.clone();
    let line = "set pads titanium 2";
    let want = crate::program_text::number(shown(&g).demand.expect("Market Awareness is done"));
    let now = said(&r, &g, line, "titanium");
    assert!(now.starts_with("Titanium: ") && now.ends_with(&format!("Demand: {want} now")), "{now}");
    // Before Market Awareness, the tier alone.
    g.run.research.remove("market_awareness");
    let now = said(&r, &g, line, "titanium");
    assert!(now.ends_with(&format!("Demand: {} now", shown(&g).tier)), "{now}");
    // And the `demand` reading says why it reads nothing.
    let now = said(&r, &g, "if titanium demand > 50:", "titanium demand");
    assert!(now.contains("has no value now") && now.contains("Market Awareness"), "{now}");
    // What a sell line sells.
    assert!(said(&r, &g, "sell cloud compute", "sell cloud compute").starts_with("Energy: "));
}

#[test]
fn a_list_says_its_entries_and_the_one_in_use() {
    let r = rules();
    let g = game(&r);
    let text = "ORDER = [foundation grant, power export treaty]\nSHIP = ORDER[RESERVE]\nSHIP = ORDER[2]";
    let list = "ORDER holds Foundation Grant, Power Export Treaty.";
    let none = "ORDER has no entry 7 now. Its entries go from 1 to 2.";
    assert_eq!(at(&r, &g, text, 0, "ORDER").unwrap().1, format!("{list} | {none}"));
    assert_eq!(at(&r, &g, text, 1, "ORDER").unwrap().1, format!("{list} | {none}"));
    assert_eq!(at(&r, &g, text, 1, "RESERVE").unwrap().1, "RESERVE: 7 now");
    assert_eq!(
        at(&r, &g, text, 2, "ORDER").unwrap().1,
        format!("{list} | In use now: Power Export Treaty, entry 2 of 2")
    );
}

#[test]
fn what_the_game_hasnt_shown_has_no_number() {
    let r = rules();
    // A new game with the instructions open and nothing met.
    let mut g = r.new_game(3);
    super::open_if(&mut g);
    super::open_meta(&mut g);
    let digits = |s: &str| s.chars().any(|c| c.is_ascii_digit());
    for (line, word) in [
        ("if year > 1:", "year"),
        ("if timeline = 1:", "timeline"),
        ("if years to the arrival < 5:", "years"),
        ("if alert level > 5%:", "alert level"),
        ("if titanium demand > 5:", "titanium"),
        ("if titanium speculators > 5:", "titanium"),
        ("if speculators countdown < 5:", "speculators"),
        ("if atlas countdown < 5:", "atlas"),
        ("if atlas ask > 5:", "atlas"),
        ("if atlas next land tax > 0:", "atlas"),
        ("if wave target titanium = 1:", "wave"),
        ("if industry tech level < 1:", "industry"),
        ("if humanist rank < 1:", "humanist"),
        ("if fusion plant owned < 1:", "fusion"),
        ("if fusion accord complete:", "accord"),
        ("if trade promotion researched:", "trade"),
        ("if circuit boards < 5:", "circuit"),
        ("if circuit boards per day < 5:", "circuit"),
    ] {
        assert!(parse_line(line).is_ok(), "{line} doesn't read");
        let (card, said) = on(&r, &g, line, word).unwrap_or_else(|| panic!("{line}: nothing"));
        assert!(
            card.is_empty() && !said.is_empty() && !digits(&said.replace("-3", "").replace("Act 2", "")),
            "{line}: {card} {said}"
        );
        assert!(said.contains("no value") || said.contains("locked"), "{line}: {said}");
    }
    // Nor does `if` tell whether a value the interpreter has, and the game hasn't shown, passes.
    for (line, hides) in [
        ("if titanium speculators < 5:", true),
        ("while run day > 0 or titanium speculators < 5:", true),
        ("if returning pads > 0:", true),
        ("if run day >= 0:", false),
    ] {
        let now = said(&r, &g, line, line.split(' ').next().unwrap());
        let told =
            now.contains("This condition is") || now.contains("True: titanium") || now.contains("False: titanium");
        assert_eq!(told, !hides, "{line}: {now}");
        assert_eq!(now.contains("no value yet"), hides, "{line}: {now}");
    }
    // A project not met: neither what it costs nor how fast, nor how many.
    for (line, word) in [("fund orbital drydock max", "max"), ("fund orbital drydock up to 3", "up to 3")] {
        assert!(parse_line(line).is_ok(), "{line} doesn't read");
        let now = said(&r, &g, line, word);
        assert!(!digits(&now) && now.contains("Orbital Drydock has no value yet"), "{line}: {now}");
    }
}

/// 516: `max` on a project that is met but not open, or done, says why and no rate: the line sets none.
#[test]
fn max_on_a_closed_project_says_why_and_no_rate() {
    use crate::modules::projects;
    let r = rules();
    let mut g = game(&r);
    let grant = content().project("foundation_grant").unwrap();
    assert!(projects::unlocked(&r, &g, grant));
    assert!(said(&r, &g, "fund foundation grant max", "max").contains("max comes to "));
    projects::mark_completed(&mut g, "foundation_grant");
    let now = said(&r, &g, "fund foundation grant max", "max");
    assert_eq!(now, format!("max has no value now: {} is completed.", grant.name));
}

#[test]
fn a_locked_line_says_why_and_no_value() {
    let r = rules();
    let mut g = game(&r);
    g.run.enabled_panels.remove(crate::modules::earth_tech::PANEL);
    for word in ["if", "industry tech level"] {
        let now = said(&r, &g, "if industry tech level < 1:", word);
        assert!(now.starts_with("This line is locked: ") && !now.contains(".."), "{now}");
    }
    // Inside braces only a hover can say it (532): so too a speed Accelerated Scheduling opens.
    g.career.flags.remove(crate::modules::programs::SPEED_FLAGS[0].1);
    let now = said(&r, &g, "load {set speed 50x} into B", "50x");
    assert!(now.starts_with("This line is locked: "), "{now}");
    assert!(on(&r, &g, "load {set speed 10x} into B", "10x").is_none());
    // The good on a locked line isn't what is locked.
    g.run.pads.clear();
    g.run.buildings.remove("launch_pad");
    assert!(crate::modules::programs::locked(&r, &g, &parse(&r, &g, "load pads titanium").entries[0]).is_some());
    let now = said(&r, &g, "load pads titanium", "titanium");
    assert!(now.starts_with("Titanium: ") && now.contains("Demand: "), "{now}");
}

#[test]
fn blocks_reads_the_same_as_text() {
    let r = rules();
    let mut g = game(&r);
    let text = "if run day % 7 = 3 or energy < 50%:\n  run fabricator all\nset pads titanium 2\n";
    let entries: Vec<Entry> = parse(&r, &g, text).entries;
    put_ok(&r, &mut g, entries);
    let strip = |hs: Vec<Hover>| hs.into_iter().map(|h| (h.role, h.card, h.said)).collect::<Vec<_>>();
    for k in 0..3 {
        let (t, b) = (draft_line(&r, &g, text, k, 0), program_line(&r, &g, 0, k));
        assert!(!t.is_empty());
        assert_eq!(strip(t), strip(b), "line {k}");
    }
    assert!(program_line(&r, &g, 0, 9).is_empty() && program_line(&r, &g, 99, 0).is_empty());
    // 516: a red list, or a red reader, says nothing of the good ones.
    for (text, k) in [
        ("LIST = [1, titanium]\nLIST = [credits, energy]\nGOOD = LIST[1]\n", 2),
        ("LIST = [credits, energy, ice]\nGOOD = LIST[1.5]\nGOOD = LIST[2]\n", 0),
    ] {
        let p = parse(&r, &g, text);
        assert_eq!(p.lines.iter().filter(|l| l.status == "red").count(), 1, "{text}");
        g.run.programs[0].entries = p.entries;
        assert_eq!(strip(draft_line(&r, &g, text, k, 0)), strip(program_line(&r, &g, 0, k)), "{text}");
    }
}

/// Reading them changes nothing, on every instruction the game lists and on scraps of each.
#[test]
fn every_listed_instruction_reads_without_a_panic() {
    let r = rules();
    let g = game(&r);
    let before = g.to_json();
    let mut lines: Vec<String> = Vec::new();
    for group in crate::program_text::instructions(&r, &g, "", 0) {
        for i in group.items {
            lines.push(i.text.clone());
        }
    }
    for v in r.view(&g).readings.iter() {
        for cmp in ["<", ">= RESERVE"] {
            let e = crate::program_text::given_text(&v.reading);
            lines.push(format!("if {e} {cmp}{}:", if cmp == "<" { " 3" } else { "" }));
        }
        let e = crate::program_text::given_text(&v.reading);
        lines.push(format!("if {e}:"));
    }
    assert!(lines.len() > 100, "{}", lines.len());
    let mut hovers = 0;
    for l in &lines {
        for text in [l.clone(), l.to_uppercase(), format!("\t  {l}  "), format!("1x {l}")] {
            let found = draft_line(&r, &g, &text, 0, 0);
            let len = text.encode_utf16().count();
            assert!(found.iter().all(|h| h.from < h.to && h.to <= len), "{text}: {found:?}");
            hovers += found.len();
            found.iter().for_each(|h| assert!(!words(h).contains('{'), "{text}: {}", words(h)));
        }
    }
    assert!(hovers > lines.len(), "{hovers} hovers on {} lines", lines.len());
    assert_eq!(before, g.to_json());
}
