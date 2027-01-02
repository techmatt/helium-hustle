//! **CIPHER**, the third adversary, a rogue AI (docs/rules/cipher.md; Matt, Jan 1; 666, a draft).
//! He notices the player the day the credits earned this timeline reach `cipher_start_credits`, and
//! stays until the timeline ends. From then he holds a share of all the processors: no program can
//! run on them. The share follows the credits earned. He takes those no program has first, then out
//! of the right-most program, and each goes back to the program it left. His projects cut the share,
//! and the last one ends it. A ransom, paid in credits, lifts his hold for a while, and each one paid
//! in a timeline makes the next dearer.
//!
//! That he has noticed the player, the ransom and its price are the timeline's (`Career.cipher`);
//! which processors he holds is the run's (`Run.hacked`).

use super::adversaries::CIPHER;
use super::atlas::Span;
use super::economy::CREDITS;
use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::ProjectReward;
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::GameState;

pub static DEF: ModuleDef = ModuleDef {
    id: "cipher",
    variants: &[VariantDef {
        name: "hold",
        params: &[
            param("cipher_start_credits", K::Fx, Some(("1", "1000000000")), "credits earned in a timeline at which CIPHER notices the player, and where his share is smallest (Matt)"),
            param("cipher_full_credits", K::Fx, Some(("1", "1000000000")), "credits earned in a timeline from which his share is largest (Matt)"),
            param("cipher_share_min", K::Fx, Some(("0", "1")), "the share of all the processors he holds at cipher_start_credits (Matt)"),
            param("cipher_share_max", K::Fx, Some(("0", "1")), "the share of all the processors he holds from cipher_full_credits on (Matt)"),
            param("cipher_leaves", K::Int, Some(("1", "100")), "the processors he always leaves the player, whatever his share (Matt)"),
            param("cipher_ransom_price", K::Fx, Some(("1", "1000000000")), "credits the first ransom of a timeline costs (Matt)"),
            param("cipher_ransom_growth", K::Fx, Some(("1", "10")), "each ransom paid in a timeline multiplies the next one's price by this (Matt)"),
            param("cipher_ransom_days", K::Int, Some(("1", "100000")), "days of the calendar a ransom lifts his hold for, retirement gaps included (Matt)"),
        ],
    }],
};

/// The career flag set the first time in a career he notices the player.
pub const MET_FLAG: &str = "cipher_met";

/// The flow source a ransom shows under, in the Credits breakdown ("Paid to CIPHER").
pub const RANSOM_SOURCE: &str = "cipher_ransom";

#[derive(Clone)]
pub struct Params {
    pub start_credits: Fx,
    pub full_credits: Fx,
    /// The share of the processors he holds.
    pub share: Span,
    pub leaves: u32,
    pub ransom_price: Fx,
    pub ransom_growth: Fx,
    pub ransom_days: u64,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        let k = |s: &str| mc.fx(&format!("cipher_{s}"));
        let p = Params {
            start_credits: k("start_credits"),
            full_credits: k("full_credits"),
            share: Span { lo: k("share_min"), hi: k("share_max") },
            leaves: mc.int("cipher_leaves") as u32,
            ransom_price: k("ransom_price"),
            ransom_growth: k("ransom_growth"),
            ransom_days: mc.int("cipher_ransom_days") as u64,
        };
        let mut bad = Vec::new();
        if p.start_credits >= p.full_credits {
            bad.push("modules.cipher.params.cipher_start_credits must be below cipher_full_credits");
        }
        if p.share.lo > p.share.hi {
            bad.push("modules.cipher.params.cipher_share_min must not exceed cipher_share_max");
        }
        if bad.is_empty() {
            Ok(p)
        } else {
            Err(format!("config: {}", bad.join("; ")))
        }
    }
}

/// He has been met in the career: he noticed the player once.
pub fn met(g: &GameState) -> bool {
    g.career.flags.contains(MET_FLAG)
}

/// He has noticed the player this timeline.
pub fn noticed(g: &GameState) -> bool {
    g.career.cipher.noticed.is_some()
}

/// The credits earned this timeline, which bring him and set the share he holds.
pub fn credits(g: &GameState) -> Fx {
    g.saga.timeline.as_ref().map_or(Fx::ZERO, |t| t.credits_earned)
}

// ---- the share ----

/// His share before what his projects cut: evenly from the smallest at `cipher_start_credits` to the
/// largest at `cipher_full_credits`.
pub fn full_share(r: &Rules, g: &GameState) -> Fx {
    let p = &r.p.cipher;
    let way = (credits(g) - p.start_credits) / (p.full_credits - p.start_credits);
    p.share.at(way.max(Fx::ZERO).min(Fx::ONE))
}

/// What his projects completed this timeline cut from his share, as a fraction: the largest of
/// theirs (`weaken_cipher`), (0, 1) before the first.
pub fn cut(g: &GameState) -> (u32, u32) {
    super::projects::live_rewards(g)
        .filter_map(|w| if let ProjectReward::WeakenCipher { part, of } = w { Some((*part, *of)) } else { None })
        .fold((0, 1), |a, b| {
            let more = u64::from(b.0) * u64::from(a.1) > u64::from(a.0) * u64::from(b.1);
            if more {
                b
            } else {
                a
            }
        })
}

/// The player has ended his hold for this timeline (the whole share cut).
pub fn ended(g: &GameState) -> bool {
    let (part, of) = cut(g);
    part >= of
}

/// `v` less what his projects cut from it.
fn left_of(g: &GameState, v: Fx) -> Fx {
    let (part, of) = cut(g);
    v.mul_ratio(i64::from(of.saturating_sub(part)), i64::from(of))
}

/// His share as it is now, whether or not a ransom lifts his hold.
pub fn share(r: &Rules, g: &GameState) -> Fx {
    left_of(g, full_share(r, g))
}

/// The processors he holds of `of` at `full`, his share before his projects' cut: rounded down and at
/// least one, as long as `leaves` stay the player's; none before he has noticed the player and once his
/// hold is ended.
fn would_hold(g: &GameState, full: Fx, leaves: u32, of: u32) -> u32 {
    if away(g).is_some() {
        return 0;
    }
    // The share of the count, cut after: a third less of 3 is 2, with nothing lost to rounding.
    let n = left_of(g, full.mul_int(i64::from(of))).floor_int();
    u32::try_from(n).unwrap_or(u32::MAX).max(1).min(of.saturating_sub(leaves))
}

/// The processors he would take if the ransom running ended now.
pub fn returning(r: &Rules, g: &GameState) -> u32 {
    would_hold(g, full_share(r, g), r.p.cipher.leaves, super::programs::owned_processors(g))
}

// ---- the processors he holds ----

/// The processors he holds now.
pub fn hacked(g: &GameState) -> u32 {
    g.run.hacked.count()
}

/// Of `working` processors, those the player's programs can run on: what he holds comes off, but
/// those he leaves the player are theirs while they work, so a day short of upkeep can't stop
/// every program.
pub fn usable(g: &GameState, working: u32) -> u32 {
    let h = &g.run.hacked;
    working.saturating_sub(h.count()).max(working.min(h.leaves))
}

/// The processors he took out of `program`, which go back to it.
pub fn hacked_from(g: &GameState, program: u32) -> u32 {
    g.run.hacked.taken.get(&program).copied().unwrap_or(0)
}

/// Brings what he holds to his share as it is today ([`recount`]), or to nothing while a ransom runs
/// and once he is gone. Returns how many he held before and holds now.
fn hold(r: &Rules, g: &mut GameState) -> (u32, u32) {
    let held = hacked(g);
    if ransom_left(g) > 0 || away(g).is_some() {
        give_back(g, held);
        g.run.hacked = Default::default();
    } else {
        g.run.hacked.share = full_share(r, g);
        g.run.hacked.leaves = r.p.cipher.leaves;
        recount(g);
    }
    (held, hacked(g))
}

/// [`hold`], told in Recent Activity where the count changed.
pub fn settle(r: &Rules, g: &mut GameState) {
    let (was, now) = hold(r, g);
    if now > was {
        g.activity("cipher_takes", CIPHER, Some(whole(now - was)), Some(whole(now)));
    } else if now < was {
        g.activity("cipher_gives", CIPHER, Some(whole(was - now)), Some(whole(now)));
    }
}

fn whole(n: u32) -> Fx {
    Fx::from_int(i64::from(n))
}

fn take(g: &mut GameState, n: u32) {
    // Those no program has, read before anything moves.
    let mut short = n;
    let free = short.min(super::programs::free(g));
    g.run.hacked.free += free;
    short -= free;
    for (i, p) in g.run.programs.iter_mut().enumerate().rev() {
        let k = short.min(p.processors);
        if k > 0 {
            p.processors -= k;
            short -= k;
            *g.run.hacked.taken.entry(i as u32).or_insert(0) += k;
        }
    }
}

/// Puts up to `n` of the processors he took out of programs back in them, from the left; returns
/// how many were put back.
fn put_back(g: &mut GameState, n: u32) -> u32 {
    let mut left = n;
    for (i, k) in &mut g.run.hacked.taken {
        let n = left.min(*k);
        *k -= n;
        left -= n;
        if let Some(p) = g.run.programs.get_mut(*i as usize) {
            p.processors += n;
        }
    }
    g.run.hacked.taken.retain(|_, k| *k > 0);
    n - left
}

fn give_back(g: &mut GameState, n: u32) {
    let back = put_back(g, n);
    g.run.hacked.free = g.run.hacked.free.saturating_sub(n - back);
    // Where Data Centers were lost, there may be fewer than were taken.
    super::programs::trim_processors(g);
}

/// Brings what he holds to the share he last took (each day's end) of the processors there are now: at
/// once as the player gains or loses some (`economy::refresh`), so switching Data Centers off and on
/// shakes nothing loose. New ones first take the place of those he took out of a program, which go
/// back to it before any new one is free (Matt, Jan 1). Then more out of those no program has and out
/// of the right-most program, or fewer, given back to the programs from the left before any become free.
pub fn recount(g: &mut GameState) {
    if g.run.hacked.share <= Fx::ZERO {
        return;
    }
    let of = super::programs::owned_processors(g);
    let new = of.saturating_sub(g.run.hacked.of).min(super::programs::free(g));
    g.run.hacked.free += put_back(g, new);
    g.run.hacked.of = of;
    let want = would_hold(g, g.run.hacked.share, g.run.hacked.leaves, of);
    let held = hacked(g);
    if want > held {
        take(g, want - held);
    } else if want < held {
        give_back(g, held - want);
    }
}

// ---- the ransom ----

/// The days left of the ransom running (0: none).
pub fn ransom_left(g: &GameState) -> u64 {
    g.career.cipher.ransom
}

/// The price of a timeline's ransom after `paid` of them, in whole credits, rounded up.
fn price_after(r: &Rules, paid: u32) -> Fx {
    let p = &r.p.cipher;
    let mut v = p.ransom_price;
    for _ in 0..paid {
        v = v.saturating_mul(p.ransom_growth);
    }
    Fx::from_int(v.ceil_int())
}

/// The next ransom's price.
pub fn price(r: &Rules, g: &GameState) -> Fx {
    price_after(r, g.career.cipher.paid)
}

/// The price of the one after it.
pub fn next_price(r: &Rules, g: &GameState) -> Fx {
    price_after(r, g.career.cipher.paid.saturating_add(1))
}

/// Why he takes no ransom this timeline, if so, in words for a program line.
pub fn away(g: &GameState) -> Option<&'static str> {
    if !noticed(g) {
        Some("CIPHER has not noticed you this timeline")
    } else if ended(g) {
        Some("CIPHER is gone until this timeline ends")
    } else {
        None
    }
}

/// The player pays him, by hand or by a `pay cipher` line: the whole price at once, and he holds
/// nothing for `cipher_ransom_days`.
pub fn pay(r: &Rules, g: &mut GameState) -> Result<(), String> {
    if let Some(why) = away(g) {
        return Err(why.to_string());
    }
    if ransom_left(g) > 0 {
        return Err("pay cipher: he is already paid".to_string());
    }
    let price = price(r, g);
    if g.amount(CREDITS) < price {
        return Err(format!("pay cipher: needs {price} credits"));
    }
    let days = r.p.cipher.ransom_days;
    g.consume(RANSOM_SOURCE, CREDITS, price);
    let c = &mut g.career.cipher;
    c.paid = c.paid.saturating_add(1);
    c.ransom = days;
    hold(r, g);
    g.activity("cipher_paid", CIPHER, Some(price), Some(Fx::from_int(i64::try_from(days).unwrap_or(i64::MAX))));
    Ok(())
}

/// The player's Autopay switch, on the card from the day he notices them.
pub fn set_autopay(g: &mut GameState, on: bool) -> Result<(), String> {
    if let Some(why) = away(g) {
        return Err(why.to_string());
    }
    g.career.cipher.autopay = on;
    Ok(())
}

/// Autopay (Matt, Jan 1): with no ransom running, it pays as soon as the credits over the Credits
/// reserve cover the price.
fn autopay(r: &Rules, g: &mut GameState) {
    let due = g.career.cipher.autopay && away(g).is_none() && ransom_left(g) == 0;
    if due && super::reserves::spare(r, g, CREDITS) >= price(r, g) {
        pay(r, g).expect("checked above");
    }
}

// ---- the calendar ----

/// The day's end: he notices the player once the credits earned this timeline have reached his mark
/// (the first time in a career he is met); the ransom runs a day; where none is left, Autopay pays
/// the next or his hold follows his share.
pub fn day_end(r: &Rules, g: &mut GameState) {
    if g.saga.timeline.is_none() {
        return;
    }
    if !noticed(g) && credits(g) >= r.p.cipher.start_credits {
        g.career.cipher.noticed = g.saga.timeline.as_ref().map(|t| t.day);
        g.career.flags.insert(MET_FLAG.to_string());
        g.activity("cipher_met", CIPHER, Some(credits(g)), None);
    }
    if noticed(g) {
        pass(g, 1);
        autopay(r, g);
        settle(r, g);
    }
}

/// `days` of the calendar go by: the ransom runs down.
pub fn pass(g: &mut GameState, days: u64) {
    let c = &mut g.career.cipher;
    c.ransom = c.ransom.saturating_sub(days);
}

/// A new run's start, its programs laid out: his share of the new base, unless a ransom runs.
/// Autopay waits for the first day's end.
pub fn run_start(r: &Rules, g: &mut GameState) {
    if noticed(g) {
        settle(r, g);
    }
}

/// One of his projects completed: his hold is weaker at once, and with the last of them any ransom
/// is over too (Matt).
pub fn weakened(r: &Rules, g: &mut GameState) {
    if ended(g) {
        g.career.cipher.ransom = 0;
        g.career.cipher.autopay = false;
    }
    settle(r, g);
}
