//! CIPHER (666; docs/rules/cipher.md): when he notices the player, the processors he holds and gives
//! back, the ransom and its Autopay, the `pay cipher` line, his three projects and the two rank 15
//! ones with their fixed rewards, and that nothing names him before he is met.

use super::support::{assign, cheat, hold, nearly_paid, own, red, retire, why, write};
use super::{baseline_with, f, fall, later, outcomes, rules, set, set_rank};
use crate::action::{Action, Cheat};
use crate::content::content;
use crate::modules::{achievements, chorus, cipher, earth_tech, programs, projects};
use crate::state::{GameState, HandAct, LineOutcome as O, Reserve};
use crate::view::Light;
use crate::{Fx, Rules};

/// A later timeline with every program line open, 4 × `n` Data Centers (a processor each) and
/// `credits` earned in it.
fn game(r: &Rules, n: u32, credits: &str) -> GameState {
    let mut g = later(r, 7);
    g.career.flags.insert(programs::LOGIC_FLAG.into());
    super::open_if(&mut g);
    super::open_meta(&mut g);
    g.run.enabled_panels.insert("projects".into());
    data_centers(&mut g, 4 * n);
    g.saga.timeline.as_mut().unwrap().credits_earned = f(credits);
    g
}

fn data_centers(g: &mut GameState, n: u32) {
    own(g, "data_center", n);
    own(g, "solar_panel", 60);
    crate::modules::economy::refresh(g);
}

/// Each program's processors.
fn laid(g: &GameState) -> Vec<u32> {
    g.run.programs.iter().map(|p| p.processors).collect()
}

/// Nothing lost: what programs have, what is free and what he holds make up all there are.
fn adds_up(g: &GameState) {
    let held = cipher::hacked(g);
    let sum = programs::assigned(g) + programs::free(g) + held;
    assert_eq!(sum, programs::owned_processors(g), "{:?} {:?}", laid(g), g.run.hacked);
}

fn earn(r: &Rules, g: &mut GameState, credits: &str) {
    g.saga.timeline.as_mut().unwrap().credits_earned = f(credits);
    r.advance(g, 1);
}

/// Completes project `id` with its last day of funding.
fn complete(r: &Rules, g: &mut GameState, id: &str) {
    nearly_paid(r, g, id);
    r.advance(g, 1);
    assert!(projects::completed(g, id), "{id}");
}

fn pay(r: &Rules, g: &mut GameState) -> Result<(), String> {
    r.apply(g, &Action::PayCipher)
}

// ---- when he comes, and his share ----

#[test]
fn he_notices_at_two_million_credits_and_stays_until_the_timeline_ends() {
    let r = rules();
    let mut g = game(&r, 5, "1990000");
    let n = programs::owned_processors(&g);
    r.advance(&mut g, 1);
    assert!(!cipher::met(&g) && cipher::hacked(&g) == 0 && r.view(&g).cipher.is_none());
    earn(&r, &mut g, "2000000");
    assert!(cipher::met(&g) && cipher::noticed(&g));
    assert_eq!(cipher::hacked(&g), n / 10);
    let v = r.view(&g);
    let card = v.cipher.as_ref().unwrap();
    assert!(card.noticed && !card.ended && !card.autopay && card.ransom_left == 0);
    assert_eq!((card.price, card.next_price, card.hacked), (f("10000"), f("15000"), n / 10));
    retire(&r, &mut g);
    assert!(cipher::noticed(&g), "through a retirement");
    fall(&r, &mut g);
    assert!(cipher::met(&g) && !cipher::noticed(&g) && cipher::hacked(&g) == 0);
    assert!(!r.view(&g).cipher.as_ref().unwrap().noticed, "his section stays, waiting");
}

/// 10% at 2,000,000 to 80% at 10,000,000, evenly, and no further.
#[test]
fn his_share_follows_the_credits_earned() {
    let r = rules();
    let mut g = game(&r, 25, "2000000");
    r.advance(&mut g, 1);
    let n = programs::owned_processors(&g);
    for (credits, share) in
        [("2000000", "0.1"), ("4000000", "0.275"), ("6000000", "0.45"), ("10000000", "0.8"), ("50000000", "0.8")]
    {
        g.saga.timeline.as_mut().unwrap().credits_earned = f(credits);
        assert_eq!(cipher::share(&r, &g), f(share), "{credits}");
        r.advance(&mut g, 1);
        assert_eq!(cipher::hacked(&g), (f(share) * Fx::from_int(i64::from(n))).floor_int() as u32, "{credits}");
        adds_up(&g);
    }
}

/// (#23667) At least one where that still leaves two; none of two or fewer.
#[test]
fn he_takes_at_least_one_and_leaves_two() {
    let r = rules();
    for (owned, at_10, at_80) in
        [(0, 0, 0), (1, 0, 0), (2, 0, 0), (3, 1, 1), (4, 1, 2), (9, 1, 7), (11, 1, 8), (20, 2, 16)]
    {
        for (credits, holds) in [("2000000", at_10), ("10000000", at_80)] {
            let mut g = game(&r, 0, credits);
            data_centers(&mut g, owned);
            assert_eq!(programs::owned_processors(&g), owned);
            r.advance(&mut g, 1);
            assert_eq!(cipher::hacked(&g), holds, "{owned} processors at {credits}");
        }
    }
}

// ---- bar 3: taken and given back ----

/// Free ones first, then the right-most program; back to the program before any is free.
#[test]
fn he_takes_free_processors_then_the_right_most_program() {
    let r = rules();
    let mut g = game(&r, 5, "2000000");
    let n = programs::owned_processors(&g);
    write(&r, &mut g, "idle");
    let (b, c) = (3, 2);
    assign(&r, &mut g, 1, b);
    assign(&r, &mut g, 2, c);
    assign(&r, &mut g, 0, n - b - c - 1);
    let before = laid(&g);
    r.advance(&mut g, 1);
    // One free, and one of C's.
    assert_eq!((cipher::hacked(&g), cipher::hacked_from(&g, 2), programs::free(&g)), (n / 10, n / 10 - 1, 0));
    adds_up(&g);
    earn(&r, &mut g, "6000000");
    let held = cipher::hacked(&g);
    assert_eq!(held, n * 45 / 100);
    assert_eq!((cipher::hacked_from(&g, 2), cipher::hacked_from(&g, 1)), (c, b.min(held - 1 - c)), "C emptied first");
    adds_up(&g);
    // A program edit while he holds some of it.
    let entries = super::support::lines(&r, &g, "idle\nidle");
    r.apply(&mut g, &Action::SetProgram { program: 1, entries }).unwrap();
    assert_eq!(cipher::hacked(&g), held);
    // Paid: every one back where it was.
    set(&mut g, "credits", "10000");
    pay(&r, &mut g).unwrap();
    assert_eq!((laid(&g), programs::free(&g), cipher::hacked(&g)), (before.clone(), 1, 0));
    // And taken again when it ends.
    for _ in 0..183 {
        assert_eq!(cipher::hacked(&g), 0);
        g.saga.timeline.as_mut().unwrap().credits_earned = f("6000000");
        r.advance(&mut g, 1);
    }
    assert_eq!(cipher::hacked(&g), held);
    adds_up(&g);
    for id in ["trace_cipher", "infiltrate_cipher"] {
        let was = cipher::hacked(&g);
        g.saga.timeline.as_mut().unwrap().credits_earned = f("6000000");
        complete(&r, &mut g, id);
        assert!(cipher::hacked(&g) < was, "{id}");
        adds_up(&g);
    }
    complete(&r, &mut g, "dismantle_cipher");
    assert_eq!((laid(&g), programs::free(&g)), (before, 1));
}

/// A third less, two thirds less, then none, rounded once.
#[test]
fn each_project_weakens_him_at_once() {
    let r = rules();
    let mut g = game(&r, 25, "10000000");
    let n = i64::from(programs::owned_processors(&g));
    r.advance(&mut g, 1);
    let holds = |g: &GameState| i64::from(cipher::hacked(g));
    assert_eq!(holds(&g), n * 8 / 10);
    complete(&r, &mut g, "trace_cipher");
    assert_eq!(holds(&g), n * 16 / 30);
    complete(&r, &mut g, "infiltrate_cipher");
    assert_eq!(holds(&g), n * 8 / 30);
    set(&mut g, "credits", "10000");
    pay(&r, &mut g).unwrap();
    r.apply(&mut g, &Action::SetCipherAutopay { on: true }).unwrap();
    complete(&r, &mut g, "dismantle_cipher");
    assert!(cipher::ended(&g) && holds(&g) == 0 && cipher::ransom_left(&g) == 0, "his ransom with him");
    assert!(pay(&r, &mut g).is_err() && r.apply(&mut g, &Action::SetCipherAutopay { on: true }).is_err());
    r.advance(&mut g, 5);
    assert_eq!(holds(&g), 0);
    let once = |g: &GameState, id: &str| !projects::unlocked(&r, g, content().project(id).unwrap());
    assert!(once(&g, "trace_cipher") && once(&g, "dismantle_cipher"), "none repeats");
}

/// A Data Center bought gives a program back what he took from it; one sold never leaves the player
/// fewer than two, and nothing is made or lost.
#[test]
fn a_data_center_bought_or_sold_under_his_hold() {
    let r = rules();
    let mut g = game(&r, 5, "10000000");
    let n = programs::owned_processors(&g);
    write(&r, &mut g, "idle");
    assign(&r, &mut g, 0, n);
    r.advance(&mut g, 1);
    let held = cipher::hacked(&g);
    assert_eq!((held, cipher::hacked_from(&g, 0), programs::free(&g)), (n * 8 / 10, n * 8 / 10, 0));
    // Bought: his share of the new count at once, and A gets back all the rest, none of it free.
    data_centers(&mut g, 24);
    let new = programs::owned_processors(&g) - n;
    assert!(new > 0);
    let now = (n + new) * 8 / 10;
    assert_eq!((cipher::hacked(&g), cipher::hacked_from(&g, 0), programs::free(&g)), (now, n - (n + new - now), 0));
    adds_up(&g);
    r.advance(&mut g, 1);
    assert_eq!(cipher::hacked(&g), now);
    adds_up(&g);
    // Sold, one at a time, to none.
    for left in [20, 12, 9, 4, 3, 2, 1, 0] {
        data_centers(&mut g, left);
        let of = programs::owned_processors(&g);
        assert!(of < 2 || of - cipher::hacked(&g) >= 2, "{left}");
        adds_up(&g);
        r.advance(&mut g, 1);
        assert_eq!(cipher::hacked(&g), (of * 8 / 10).max(1).min(of.saturating_sub(2)));
        adds_up(&g);
    }
}

/// Switched off and on again, Data Centers shake nothing loose, even for a day.
#[test]
fn switching_data_centers_off_and_on_loosens_nothing() {
    let r = rules();
    let mut g = game(&r, 5, "10000000");
    write(&r, &mut g, "idle");
    let n = programs::owned_processors(&g);
    r.advance(&mut g, 1);
    let held = cipher::hacked(&g);
    for off in [0, 10] {
        for active in [off, 20] {
            r.apply(&mut g, &Action::SetActive { building: "data_center".into(), active }).unwrap();
            adds_up(&g);
        }
        assert_eq!((programs::owned_processors(&g), cipher::hacked(&g)), (n, held), "through {off}");
        let over = Action::SetProcessors { program: 0, processors: n - held + 1 };
        assert!(r.apply(&mut g, &over).is_err());
    }
}

/// The Retirement page: the next base's hacked processors, and no credits of his in its sources,
/// Autopay on or off.
#[test]
fn the_next_start_shows_his_hold_and_no_payment() {
    let r = rules();
    let mut g = game(&r, 5, "10000000");
    g.career.best_run_credits = f("400000");
    r.advance(&mut g, 1);
    r.apply(&mut g, &Action::SetCipherAutopay { on: true }).unwrap();
    let next = crate::view::next_start(&r, &g);
    assert!(next.rows.iter().flat_map(|x| &x.parts).all(|p| p.amount >= Fx::ZERO || p.label.contains("Carried")));
    let paid = g.career.cipher.paid;
    retire(&r, &mut g);
    assert_eq!((next.hacked, g.career.cipher.paid), (cipher::hacked(&g), paid));
    set(&mut g, "credits", "40000");
    r.advance(&mut g, 1);
    assert_eq!((g.career.cipher.paid, cipher::hacked(&g)), (paid + 1, 0), "at the first day's end");
}

/// A retirement: his share of the new base from its first day, a program's own layout under it.
#[test]
fn his_hold_goes_on_through_a_retirement() {
    let r = rules();
    let mut g = game(&r, 5, "10000000");
    write(&r, &mut g, "idle");
    r.advance(&mut g, 1);
    retire(&r, &mut g);
    let of = programs::owned_processors(&g);
    let should = |of: u32| if of > 2 { (of * 8 / 10).max(1).min(of - 2) } else { 0 };
    assert_eq!(cipher::hacked(&g), should(of));
    adds_up(&g);
    data_centers(&mut g, 20);
    r.advance(&mut g, 1);
    assert_eq!(cipher::hacked(&g), should(programs::owned_processors(&g)));
    adds_up(&g);
}

#[test]
fn a_saved_game_keeps_his_hold_and_ransom() {
    let r = rules();
    let mut g = game(&r, 5, "6000000");
    write(&r, &mut g, "idle");
    let n = programs::owned_processors(&g);
    assign(&r, &mut g, 0, n);
    r.advance(&mut g, 1);
    for paid in [false, true] {
        if paid {
            set(&mut g, "credits", "10000");
            pay(&r, &mut g).unwrap();
        }
        let mut back: GameState = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        assert_eq!(back.fingerprint(), g.fingerprint());
        let mut on = g.clone();
        r.advance(&mut back, 200);
        r.advance(&mut on, 200);
        assert_eq!(back.fingerprint(), on.fingerprint());
    }
}

// ---- the ransom ----

#[test]
fn a_ransom_lifts_his_hold_for_183_days_of_the_calendar() {
    let r = rules();
    let mut g = game(&r, 5, "2000000");
    r.advance(&mut g, 1);
    set(&mut g, "credits", "9999");
    assert!(pay(&r, &mut g).is_err(), "no partial payment");
    assert_eq!(g.amount("credits"), f("9999"));
    set(&mut g, "credits", "10000");
    let made = g.run.stats.credits_earned;
    pay(&r, &mut g).unwrap();
    assert_eq!((g.amount("credits"), g.run.stats.credits_earned), (Fx::ZERO, made));
    assert_eq!((cipher::hacked(&g), cipher::ransom_left(&g), cipher::price(&r, &g)), (0, 183, f("15000")));
    set(&mut g, "credits", "100000");
    assert!(pay(&r, &mut g).is_err(), "one at a time");
    // The gap counts: a retirement in the middle takes its days off the ransom.
    r.advance(&mut g, 10);
    let day = g.saga.timeline.as_ref().unwrap().day;
    retire(&r, &mut g);
    let gap = g.saga.timeline.as_ref().unwrap().day - day;
    assert!(gap > 0);
    assert_eq!(cipher::ransom_left(&g), 173u64.saturating_sub(gap));
    // The price goes on through it, half again each time, in whole credits.
    for price in ["15000", "22500", "33750", "50625", "75938"] {
        g.career.cipher.ransom = 0;
        assert_eq!(cipher::price(&r, &g), f(price));
        set(&mut g, "credits", price);
        pay(&r, &mut g).unwrap();
    }
    fall(&r, &mut g);
    earn(&r, &mut g, "2000000");
    assert_eq!((cipher::price(&r, &g), cipher::ransom_left(&g)), (f("10000"), 0), "the next timeline starts over");
}

/// Autopay pays the day his hold would return, keeps the Credits reserve, and is off in the next
/// timeline.
#[test]
fn autopay_pays_when_the_credits_over_the_reserve_cover_it() {
    let r = rules();
    let mut g = game(&r, 5, "2000000");
    assert!(r.apply(&mut g, &Action::SetCipherAutopay { on: true }).is_err(), "not before he has come");
    r.advance(&mut g, 1);
    assert!(!g.career.cipher.autopay, "off at first");
    r.apply(&mut g, &Action::SetReserve { resource: "credits".into(), reserve: Reserve::N(500) }).unwrap();
    r.apply(&mut g, &Action::SetCipherAutopay { on: true }).unwrap();
    set(&mut g, "credits", "10400");
    r.advance(&mut g, 1);
    assert_eq!((cipher::ransom_left(&g), g.career.cipher.paid), (0, 0), "the reserve is kept");
    set(&mut g, "credits", "30000");
    r.advance(&mut g, 1);
    assert_eq!((g.career.cipher.paid, cipher::hacked(&g), cipher::ransom_left(&g)), (1, 0, 183));
    set(&mut g, "credits", "30000");
    for _ in 0..183 {
        r.advance(&mut g, 1);
        assert_eq!(cipher::hacked(&g), 0, "no day between the two");
    }
    assert_eq!(g.career.cipher.paid, 2);
    // By hand the reserve is no bar.
    g.career.cipher.ransom = 0;
    set(&mut g, "credits", "22500");
    pay(&r, &mut g).unwrap();
    retire(&r, &mut g);
    assert!(g.career.cipher.autopay, "through a retirement");
    fall(&r, &mut g);
    assert!(!g.career.cipher.autopay);
}

#[test]
fn paying_or_switching_by_hand_ends_a_hands_free_streak() {
    let r = rules();
    let mut g = game(&r, 5, "2000000");
    r.advance(&mut g, 1);
    for act in [Action::PayCipher, Action::SetCipherAutopay { on: true }] {
        assert_eq!(achievements::hand_act(&g, &act), Some(HandAct::Cipher));
    }
}

// ---- programs ----

/// A day of `text` in program A with `n` processors, his hold aside: the first line's outcome, why,
/// and the light.
fn day(r: &Rules, g: &mut GameState, text: &str, n: u32) -> (Option<O>, Option<String>, Light) {
    write(r, g, text);
    assign(r, g, 0, n);
    r.advance(g, 1);
    let light = r.view(g).programs[0].status.as_ref().unwrap().light;
    (outcomes(g)[0], why(g, 0), light)
}

fn ends(r: &Rules, g: &GameState, text: &str) -> bool {
    let mut g = g.clone();
    write(r, &mut g, &format!("until done:\n  {text}\nidle"));
    assign(r, &mut g, 0, 1);
    (0..8).any(|_| {
        r.advance(&mut g, 1);
        outcomes(&g)[2].is_some()
    })
}

/// The report's table, a row at a time.
#[test]
fn the_pay_cipher_line() {
    let r = rules();
    let mut fresh = game(&r, 5, "2000000");
    r.advance(&mut fresh, 1);
    set(&mut fresh, "credits", "40000");
    // Paid, then already paid.
    let mut g = fresh.clone();
    assert_eq!(day(&r, &mut g, "pay cipher", 1), (Some(O::Ran), None, Light::Green));
    assert_eq!((g.career.cipher.paid, cipher::ransom_left(&g)), (1, 182), "the day it is paid is the first");
    let again = day(&r, &mut g, "pay cipher", 1);
    assert_eq!((again.0, again.2, g.career.cipher.paid), (Some(O::Done), Light::Green, 1));
    assert!(ends(&r, &fresh, "pay cipher"));
    // Short of credits: as a command short of its cost.
    let mut poor = fresh.clone();
    set(&mut poor, "credits", "100");
    let short = day(&r, &mut poor, "pay cipher", 1);
    assert_eq!((short.0, short.2, poor.career.cipher.paid), (Some(O::Failed), Light::Red, 0));
    let told = r.view(&poor).programs[0].shorts[0].clone().expect("what it was short of, as a command's");
    assert_eq!((told.resource.as_str(), told.need), ("credits", f("10000")));
    assert!(!ends(&r, &poor, "pay cipher"), "the block goes round");
    // The line twice, and several processors: one pays, the rest find it paid.
    for (text, n) in [("pay cipher\npay cipher", 1), ("pay cipher", 3), ("pay cipher\npay cipher", 3)] {
        let mut g = fresh.clone();
        let d = day(&r, &mut g, text, n);
        assert_eq!((d.2, g.career.cipher.paid), (Light::Green, 1), "{text} on {n}");
        r.advance(&mut g, 3);
        assert_eq!(g.career.cipher.paid, 1);
    }
    assert!(red(&r, &fresh, "3x pay cipher").is_some() && red(&r, &fresh, "pay cipher 50%").is_some());
    // Not met: passed over free, naming nothing. Gone or not here yet: passed over, saying so.
    let unmet = game(&r, 5, "0");
    let mut gone = fresh.clone();
    for id in ["trace_cipher", "infiltrate_cipher", "dismantle_cipher"] {
        complete(&r, &mut gone, id);
    }
    let mut waits = unmet.clone();
    waits.career.flags.insert(cipher::MET_FLAG.into());
    for (g, says) in [
        (unmet, "not open yet"),
        (waits, "CIPHER has not noticed you this timeline"),
        (gone, "CIPHER is gone until this timeline ends"),
    ] {
        let mut h = g.clone();
        let locked = day(&r, &mut h, "pay cipher\nidle", 1);
        assert_eq!((locked.0, locked.2, outcomes(&h)[1]), (None, Light::Yellow, Some(O::Ran)), "{says}");
        let e = crate::program_text::parse(&r, &g, "pay cipher").entries.remove(0);
        assert_eq!(programs::locked(&r, &g, &e).as_deref(), Some(says));
        assert!(ends(&r, &g, "pay cipher"), "a locked line holds no block");
    }
}

#[test]
fn his_readings() {
    let r = rules();
    let mut g = game(&r, 5, "6000000");
    r.advance(&mut g, 1);
    let holds = |g: &GameState, c: &str| {
        let mut h = g.clone();
        write(&r, &mut h, &format!("if {c}:\n  idle\nidle"));
        assign(&r, &mut h, 0, 1);
        r.advance(&mut h, 1);
        // Its pointer stands in the `if`'s body, or past it.
        super::support::at(&h) == 1
    };
    let held = cipher::hacked(&g);
    assert!(holds(&g, &format!("cipher processors = {held}")));
    assert!(holds(&g, "cipher ask = 10000") && holds(&g, "cipher countdown = 0"));
    set(&mut g, "credits", "10000");
    pay(&r, &mut g).unwrap();
    assert!(
        holds(&g, "cipher processors = 0") && holds(&g, "cipher ask = 15000") && holds(&g, "cipher countdown = 183")
    );
    let before = game(&r, 5, "0");
    for c in ["cipher processors >= 0", "cipher ask >= 0", "cipher countdown >= 0"] {
        let e = crate::program_text::parse(&r, &before, &format!("if {c}:")).entries.remove(0);
        assert_eq!(programs::locked(&r, &before, &e).as_deref(), Some("not open yet"), "{c}");
    }
}

// ---- bar 2: fixed rewards ----

/// Everything that multiplies what a player makes: every talent, high ranks, every pick, and a
/// record past each of them.
fn rich(r: &Rules, g: &mut GameState) {
    for t in &content().cortex.nodes {
        hold(g, &t.id, None);
    }
    for axis in crate::content::AXES {
        set_rank(r, g, axis, 15);
    }
    g.career.flags.insert(chorus::OPEN_FLAG.into());
    let day = g.saga.timeline.as_ref().unwrap().day;
    for p in content().chorus_tech.iter().filter(|p| p.id != "leap_ahead") {
        let taken = crate::state::ChorusTaken { day, track: None };
        g.saga.timeline.as_mut().unwrap().chorus.insert(p.id.clone(), taken);
    }
}

/// What completing `id` gives over the day it is done and the next: Insight, each track's points and
/// credits, against the same two days with it not done.
fn gives(r: &Rules, g: &GameState, id: &str) -> (Fx, Vec<Fx>, Fx) {
    let read = |g: &GameState| {
        let t = g.saga.timeline.as_ref().unwrap();
        let tracks: Vec<Fx> = content().earth_tech_tracks.iter().map(|x| earth_tech::points(g, &x.id)).collect();
        (g.amount("insight"), tracks, t.credits_earned)
    };
    let (mut with, mut without) = (g.clone(), g.clone());
    for (h, done) in [(&mut with, true), (&mut without, false)] {
        nearly_paid(r, h, id);
        if !done {
            for res in content().project(id).unwrap().costs.keys() {
                let (project, resource) = (id.to_string(), res.clone());
                r.apply(h, &Action::SetProjectRate { project, resource, rate: Fx::ZERO }).unwrap();
            }
        }
        r.advance(h, 1);
        assert_eq!(projects::completed(h, id), done, "{id}");
    }
    let (a, b) = (read(&with), read(&without));
    r.advance(&mut with, 1);
    r.advance(&mut without, 1);
    let credits = read(&with).2 - read(&without).2;
    (a.0 - b.0, a.1.iter().zip(&b.1).map(|(x, y)| *x - *y).collect(), credits)
}

#[test]
fn each_fixed_reward_is_the_same_with_and_without_multipliers() {
    let r = rules();
    let mut plain = game(&r, 5, "2000000");
    plain.career.flags.insert(chorus::OPEN_FLAG.into());
    set_rank(&r, &mut plain, "rationalist", 15);
    r.advance(&mut plain, 1);
    let mut strong = plain.clone();
    rich(&r, &mut strong);
    // A timeline in the history with a record to beat in every measure.
    let mut recorded = game(&r, 5, "2000000");
    fall(&r, &mut recorded);
    assert!(!recorded.saga.history.is_empty());
    let last = std::sync::Arc::make_mut(&mut recorded.saga.history).last_mut().unwrap();
    last.credits_base = f("5000000");
    last.credits_earned = f("5000000");
    last.earth_tech_made = f("500000");
    last.insight = f("100000");
    rich(&r, &mut recorded);
    earn(&r, &mut recorded, "2000000");
    for axis in crate::content::AXES {
        set_rank(&r, &mut recorded, axis, 15);
    }
    // They would multiply each of the four, made the usual way.
    assert!(crate::modules::timeline::credit_mult(&r, &recorded) > Fx::ONE);
    assert!(crate::modifiers::modifier(&r, &strong, "credit_income_mult") > Fx::ONE);
    for (name, g) in [("plain", &plain), ("talents, ranks and picks", &strong), ("and a record", &recorded)] {
        let mut g = g.clone();
        let open: Vec<bool> = content().earth_tech_tracks.iter().map(|t| earth_tech::track_open(&r, &g, t)).collect();
        let n = open.iter().filter(|o| **o).count() as i64;
        let on = |v: Fx| -> Vec<Fx> { open.iter().map(|o| if *o { v } else { Fx::ZERO }).collect() };
        let none = on(Fx::ZERO);
        assert_eq!(gives(&r, &g, "trace_cipher"), (f("6000"), none.clone(), Fx::ZERO), "{name}");
        complete(&r, &mut g, "trace_cipher");
        let (insight, tracks, credits) = gives(&r, &g, "infiltrate_cipher");
        assert_eq!((insight, credits), (Fx::ZERO, Fx::ZERO), "{name}");
        assert_eq!(tracks.iter().fold(Fx::ZERO, |a, b| a + *b), f("80000"), "{name}: split over {n}");
        complete(&r, &mut g, "infiltrate_cipher");
        assert_eq!(gives(&r, &g, "dismantle_cipher"), (Fx::ZERO, none, f("50")), "{name}");
        assert_eq!(gives(&r, &g, "grand_synthesis"), (Fx::ZERO, on(f("40000")), Fx::ZERO), "{name}");
    }
}

/// The ticked tracks share Infiltrate CIPHER's points.
#[test]
fn infiltrate_follows_the_ticked_tracks() {
    let r = rules();
    let mut g = game(&r, 5, "2000000");
    r.advance(&mut g, 1);
    complete(&r, &mut g, "trace_cipher");
    g.saga.earth_tech.ticked.insert("society".into());
    let (_, tracks, _) = gives(&r, &g, "infiltrate_cipher");
    for (t, v) in content().earth_tech_tracks.iter().zip(tracks) {
        assert_eq!(v, if t.id == "society" { f("80000") } else { Fx::ZERO }, "{}", t.id);
    }
}

/// None of it moves a record: what the records measure is the same with the reward and without.
#[test]
fn fixed_rewards_move_no_record() {
    let r = rules();
    let mut g = game(&r, 5, "2000000");
    g.career.flags.insert(chorus::OPEN_FLAG.into());
    r.advance(&mut g, 1);
    let made = |g: &GameState| {
        let t = g.saga.timeline.as_ref().unwrap();
        let best = crate::modules::career::record_credits(&g.run.stats);
        (t.insight_made, t.earth_tech_made, t.credits_base, best)
    };
    for id in ["trace_cipher", "infiltrate_cipher", "dismantle_cipher"] {
        let mut without = g.clone();
        complete(&r, &mut g, id);
        r.advance(&mut g, 1);
        r.advance(&mut without, 2);
        assert_eq!(made(&g), made(&without), "{id}");
    }
}

// ---- the rank 15 projects and the income pick ----

#[test]
fn the_rank_15_projects_open_with_chorus_tech() {
    let r = rules();
    for (axis, id) in [("humanist", "mind_machine_interface"), ("rationalist", "grand_synthesis")] {
        let p = content().project(id).unwrap();
        let mut g = game(&r, 5, "0");
        set_rank(&r, &mut g, axis, 15);
        assert!(!projects::unlocked(&r, &g, p) && projects::unsaid(&g, p), "{id} before Chorus Tech");
        assert!(!r.view(&g).projects.iter().any(|x| x.id == id));
        // Nor does an axis's record of the rank, from an earlier timeline, name it (495).
        g.saga.ideology_record.insert(axis.into(), 15);
        assert!(!crate::modules::career::project_known(&r, &g, p), "{id}: its name waits too");
        let hover = serde_json::to_string(&crate::program_hovers::draft_line(&r, &g, &format!("fund {id}"), 0, 0));
        assert!(!hover.unwrap().contains(&p.description), "{id}");
        g.career.flags.insert(chorus::OPEN_FLAG.into());
        r.advance(&mut g, 1);
        assert!(projects::unlocked(&r, &g, p), "{id}");
        // Opened at 15, and funded at half that.
        for (rank, funds) in [(6, false), (7, true)] {
            set_rank(&r, &mut g, axis, rank);
            assert_eq!(projects::unlocked(&r, &g, p), funds, "{id} at {rank}");
        }
        set_rank(&r, &mut g, axis, 15);
        let free = chorus::free(&r, &g);
        complete(&r, &mut g, id);
        assert_eq!(chorus::free(&r, &g), free + 1, "{id}");
        assert!(!projects::unlocked(&r, &g, p), "once a timeline");
        let mut h = game(&r, 5, "0");
        h.career.flags.insert(chorus::OPEN_FLAG.into());
        set_rank(&r, &mut h, axis, 14);
        r.advance(&mut h, 1);
        assert!(!projects::unlocked(&r, &h, p), "{id} at 14");
    }
}

#[test]
fn mind_machine_interface_cuts_every_commands_energy() {
    let r = rules();
    let mut g = game(&r, 5, "0");
    g.career.flags.insert(chorus::OPEN_FLAG.into());
    set_rank(&r, &mut g, "humanist", 15);
    let energy = |g: &GameState| -> Vec<(String, Fx)> {
        let all = content().commands.iter();
        all.filter_map(|c| {
            let costs = programs::flows(&r, g, c).0;
            costs.get("energy").map(|v| (c.id.clone(), *v))
        })
        .collect()
    };
    let before = energy(&g);
    let launch = crate::modules::shipments::launch_energy(&r, &g);
    g.career.projects.completions.insert("mind_machine_interface".into(), 1);
    let after = energy(&g);
    assert!(before.len() > 3);
    for ((id, a), (_, b)) in before.iter().zip(&after) {
        assert_eq!(*b, *a * f("0.8"), "{id}");
    }
    assert_eq!(crate::modules::shipments::launch_energy(&r, &g), launch, "not a launch's");
    // The card's math comes to the cost, a research's own cost for a command included.
    g.run.research.insert("efficient_dreaming".into());
    let v = r.view(&g);
    let dream = v.commands.iter().find(|c| c.id == "dream").unwrap();
    let m = &dream.flow_math["energy"];
    assert_eq!(m.factors.iter().fold(m.base, |x, f| x * f.value), m.value, "{m:?}");
    retire(&r, &mut g);
    set_rank(&r, &mut g, "humanist", 0);
    assert_eq!(crate::modifiers::modifier(&r, &g, "command_energy_cost_mult"), f("0.8"), "for the timeline");
}

#[test]
fn market_foresight_pays_a_fifth_more() {
    let r = rules();
    let mut g = game(&r, 5, "0");
    g.career.flags.insert(chorus::OPEN_FLAG.into());
    let before = crate::modifiers::modifier(&r, &g, "credit_income_mult");
    r.apply(&mut g, &Action::ChorusPick { pick: "market_foresight".into(), track: None }).unwrap();
    assert_eq!(crate::modifiers::modifier(&r, &g, "credit_income_mult"), before * f("1.2"));
    let told = serde_json::to_string(&r.view(&g)).unwrap();
    assert!(told.contains("Market Foresight"));
}

// ---- bar 4: what is said before ----

/// Every text in the view a page could draw (rows hidden or unknown left out, `names` a lookup of
/// every id), what the instructions say, and what the editor completes.
fn said(r: &Rules, g: &GameState) -> Vec<String> {
    let mut v = serde_json::to_value(r.view(g)).unwrap();
    for k in ["nav", "research"] {
        let shown = |x: &serde_json::Value| ["visible", "known"].iter().all(|f| x.get(f).is_none_or(|b| b == true));
        v[k].as_array_mut().unwrap().retain(shown);
    }
    let mut out = Vec::new();
    let mut walk = vec![("view".to_string(), v)];
    while let Some((at, x)) = walk.pop() {
        match x {
            serde_json::Value::String(s) => out.push(format!("{at}: {s}")),
            serde_json::Value::Array(xs) => walk.extend(xs.into_iter().map(|x| (at.clone(), x))),
            serde_json::Value::Object(m) => walk.extend(
                m.into_iter().filter(|(k, _)| k != "names" && k != "category").map(|(k, x)| (format!("{at}.{k}"), x)),
            ),
            _ => {}
        }
    }
    out.push(serde_json::to_string(&crate::program_text::instructions(r, g, "", 0)).unwrap());
    for text in ["", "p", "pay ", "if c", "if ", "X = c", "fund ", "fund t", "fund d", "fund i", "fund m", "until c"] {
        out.extend(crate::program_text::complete(r, g, text, 0).map(|c| serde_json::to_string(&c).unwrap()));
    }
    for text in [
        "pay cipher",
        "if cipher ask > 1:",
        "fund trace cipher",
        "fund dismantle cipher",
        "fund mind-machine interface",
    ] {
        let hover = serde_json::to_string(&crate::program_hovers::draft_line(r, g, text, 0, 0)).unwrap();
        assert!(!hover.contains("\"card\":{"), "{text} draws no card: {hover}");
    }
    out
}

fn words(s: &str) -> Vec<String> {
    s.to_lowercase().split(|c: char| !c.is_alphanumeric()).map(str::to_string).collect()
}

#[test]
fn nothing_names_cipher_before_he_is_met() {
    let r = rules();
    for (open, credits) in [(false, "1900000"), (true, "1900000")] {
        let mut g = game(&r, 5, credits);
        if open {
            g.career.flags.insert(chorus::OPEN_FLAG.into());
            g.run.enabled_panels.insert("chorus".into());
        }
        g.run.enabled_panels.insert("adversaries".into());
        g.career.flags.insert(crate::modules::atlas::MET_FLAG.into());
        r.advance(&mut g, 1);
        for s in said(&r, &g) {
            let w = words(&s);
            let hit = ["cipher", "hacked", "ransom", "hacks"].iter().find(|x| w.iter().any(|y| y == *x));
            assert!(hit.is_none(), "Chorus Tech open {open}: {hit:?} in {s}");
        }
    }
}

/// Met, and Dismantle done, before the first Resonator win: his project gives a thing with no name.
#[test]
fn meeting_him_first_names_no_core_and_no_chorus() {
    let r = rules();
    let mut g = game(&r, 5, "2000000");
    g.run.enabled_panels.insert("adversaries".into());
    r.advance(&mut g, 1);
    let check = |g: &GameState| {
        for s in said_met(&r, g) {
            let w = words(&s);
            let core = w.iter().any(|x| x == "core" || x == "cores" || x == "chorus");
            assert!(!core, "{s}");
        }
    };
    check(&g);
    for id in ["trace_cipher", "infiltrate_cipher", "dismantle_cipher"] {
        complete(&r, &mut g, id);
        check(&g);
    }
    let told = serde_json::to_string(&r.view(&g)).unwrap();
    assert!(told.contains("make sense of"), "his card says he had something else");
    // It carries nothing into a later timeline.
    fall(&r, &mut g);
    g.career.flags.insert(chorus::OPEN_FLAG.into());
    assert_eq!(chorus::spent(&g) + chorus::free(&r, &g), 1, "the core every timeline starts with");
}

/// [`said`], with his lines open.
fn said_met(r: &Rules, g: &GameState) -> Vec<String> {
    let mut v = serde_json::to_value(r.view(g)).unwrap();
    for k in ["nav", "research"] {
        let shown = |x: &serde_json::Value| ["visible", "known"].iter().all(|f| x.get(f).is_none_or(|b| b == true));
        v[k].as_array_mut().unwrap().retain(shown);
    }
    let mut out = Vec::new();
    let mut walk = vec![("view".to_string(), v)];
    while let Some((at, x)) = walk.pop() {
        match x {
            serde_json::Value::String(s) => out.push(format!("{at}: {s}")),
            serde_json::Value::Array(xs) => walk.extend(xs.into_iter().map(|x| (at.clone(), x))),
            serde_json::Value::Object(m) => walk.extend(
                m.into_iter().filter(|(k, _)| k != "names" && k != "category").map(|(k, x)| (format!("{at}.{k}"), x)),
            ),
            _ => {}
        }
    }
    for text in ["fund trace cipher", "fund dismantle cipher", "pay cipher", "if cipher ask > 1:"] {
        out.push(serde_json::to_string(&crate::program_hovers::draft_line(r, g, text, 0, 0)).unwrap());
    }
    out
}

// ---- bar 1 ----

/// Under his mark nothing of his is in the state: a game's fingerprint holds no word of him.
#[test]
fn before_his_mark_the_state_says_nothing() {
    let r = rules();
    let mut g = game(&r, 5, "1000000");
    r.advance(&mut g, 30);
    let v = serde_json::to_value(&g).unwrap();
    for part in ["run", "career", "saga"] {
        let json = v[part].to_string();
        assert!(v[part].is_object() && !json.contains("cipher") && !json.contains("hacked"), "{json}");
    }
}

/// The credits cheat's production counts as earned, so it brings him.
#[test]
fn the_credits_cheat_can_bring_him() {
    let r = rules();
    let mut g = game(&r, 5, "1999000");
    set(&mut g, "credits", "100");
    for _ in 0..3 {
        cheat(&r, &mut g, Cheat::CheatBuilding);
    }
    r.advance(&mut g, 40);
    assert!(cipher::met(&g), "{}", cipher::credits(&g));
}

/// A share param out of order is a load error.
#[test]
fn his_params_must_be_in_order() {
    let bad = baseline_with(&[("cipher", "cipher_share_min", serde_json::json!("0.9"))]);
    assert!(Rules::new(&bad).is_err());
}
