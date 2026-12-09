//! **ATLAS**, Act 2's rival AI (docs/rules/attention.md, *ATLAS*; Matt, Dec 9; 306). His
//! Attention rises with land claimed in Act 2; he acts on a countdown that his Attention
//! runs faster, each action rolled when the last landed and never the same twice in a
//! row: Land rush (the land price rises by the last price paid), Grid disruption (a daily
//! energy drain) and Lunar fracking (copies of one building type off for a while). His
//! effects stack and fade, more slowly as his Attention grows. Each day he asks for
//! Insight; the player's rate, sent from new Insight before it reaches the stock, holds
//! the day's rise in his Attention back by the share of the ask paid, and lowers it when
//! more is paid. All of it is the career's, cleared by a fall.

use super::{add, attention, slow, speed, Timing, ATLAS, ATLAS_FROM_FLAG};
use crate::config::ModuleConfig;
use crate::content::content;
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::{AtlasDay, AtlasMove, Frack, GameState};

/// His random stream: the next action, its target and the countdown's length.
pub const STREAM: &str = "atlas";
/// The career flag set the first time his countdown runs out (his story card's cue): his
/// first action lands the next day.
pub const MET_FLAG: &str = "atlas_met";

/// His actions, in their draw order.
pub const LAND_RUSH: &str = "land_rush";
pub const GRID_DISRUPTION: &str = "grid_disruption";
pub const LUNAR_FRACKING: &str = "lunar_fracking";
pub const ACTIONS: &[&str] = &[LAND_RUSH, GRID_DISRUPTION, LUNAR_FRACKING];

/// The energy his Grid disruptions drain each day is taken from.
const ENERGY: &str = super::super::economy::ENERGY;

#[derive(Clone)]
pub struct Params {
    pub per_land: Fx,
    pub decay: Fx,
    pub timing: Timing,
    pub interval_min: u32,
    pub interval_max: u32,
    pub backlog_days: u32,
    pub land_rush_fade: Fx,
    pub grid_drain_per_attention: Fx,
    pub grid_fade: Fx,
    pub frack_copies_base: Fx,
    pub frack_copies_per_attention: Fx,
    pub frack_days: Fx,
    /// The buildings Lunar fracking may target, by id (content order kept by the map's
    /// order), each with its weight.
    pub frack_weights: Vec<(String, u32)>,
    pub ask_per_attention: Fx,
    pub lower_per_insight: Fx,
    pub rate_max_mult: Fx,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        let k = |s: &str| mc.fx(&format!("atlas_{s}"));
        let weights = mc.int_map("atlas_frack_weights");
        let mut bad: Vec<String> = weights
            .keys()
            .filter(|b| content().building(b).is_none())
            .map(|b| format!("modules.attention.params.atlas_frack_weights.{b}: unknown building"))
            .collect();
        let frack_weights: Vec<(String, u32)> =
            weights.into_iter().map(|(b, w)| (b, u32::try_from(w).expect("range-checked"))).collect();
        if frack_weights.iter().all(|(_, w)| *w == 0) {
            bad.push("modules.attention.params.atlas_frack_weights: some weight must be positive".to_string());
        }
        let (lo, hi) = (mc.int("atlas_interval_min") as u32, mc.int("atlas_interval_max") as u32);
        if lo > hi {
            bad.push("modules.attention.params.atlas_interval_min must not exceed atlas_interval_max".to_string());
        }
        if !bad.is_empty() {
            return Err(format!("config: {}", bad.join("; ")));
        }
        Ok(Params {
            per_land: k("per_land"),
            decay: k("decay"),
            timing: Timing::new(mc, "atlas"),
            interval_min: lo,
            interval_max: hi,
            backlog_days: mc.int("atlas_backlog_days") as u32,
            land_rush_fade: k("land_rush_fade"),
            grid_drain_per_attention: k("grid_drain_per_attention"),
            grid_fade: k("grid_fade"),
            frack_copies_base: k("frack_copies_base"),
            frack_copies_per_attention: k("frack_copies_per_attention"),
            frack_days: k("frack_days"),
            frack_weights,
            ask_per_attention: k("ask_per_attention"),
            lower_per_insight: k("lower_per_insight"),
            rate_max_mult: k("rate_max_mult"),
        })
    }
}

fn p(r: &Rules) -> &Params {
    &r.p.attention.atlas
}

/// He has been met in the career: his countdown ran out once (his story card shown).
pub fn met(g: &GameState) -> bool {
    g.career.flags.contains(MET_FLAG)
}

/// Act 2 is on: his Attention and countdown run.
pub fn active(g: &GameState) -> bool {
    g.career.flags.contains(ATLAS_FROM_FLAG)
}

/// Days until his countdown runs out at today's speed (`None` before his countdown starts).
pub fn countdown(r: &Rules, g: &GameState) -> Option<u64> {
    let a = &g.career.atlas;
    a.next.as_ref()?;
    let left = Fx::from_int(i64::try_from(a.interval).unwrap_or(i64::MAX)) - a.charge;
    Some(super::days_left(left, speed(r, g, ATLAS)))
}

/// Today's ask: `ask_per_attention ×` his Attention as the day began.
pub fn ask(g: &GameState) -> Fx {
    g.career.atlas.ask
}

/// The most Insight rate the player may set today: the ask × `rate_max_mult`.
pub fn max_rate(r: &Rules, g: &GameState) -> Fx {
    ask(g).checked_mul(p(r).rate_max_mult).unwrap_or(Fx::MAX)
}

/// The Insight rate in force today: the player's (at most [`max_rate`]), else the ask.
pub fn rate(r: &Rules, g: &GameState) -> Fx {
    match g.career.atlas.rate {
        Some(v) => v.min(max_rate(r, g)),
        None => ask(g),
    }
}

/// Why the player can't share Insight with him now, if so.
pub fn rate_blocker(g: &GameState) -> Option<&'static str> {
    if !met(g) {
        Some("ATLAS has not shown himself yet")
    } else if !super::super::cortex::unlocked(g) {
        Some("Complete Artificial Cognition to share Insight with ATLAS")
    } else {
        None
    }
}

/// The player sets the daily Insight rate (`None`: follow the ask, the default).
pub fn set_rate(r: &Rules, g: &mut GameState, rate: Option<Fx>) -> Result<(), String> {
    if let Some(why) = rate_blocker(g) {
        return Err(why.to_string());
    }
    if let Some(v) = rate {
        if v < Fx::ZERO || v > max_rate(r, g) {
            return Err(format!("rate {v} is outside 0..{}", max_rate(r, g)));
        }
    }
    g.career.atlas.rate = rate;
    Ok(())
}

/// `v` new Insight: the open account's rate, summed over its days, takes what it still
/// wants first; returns what reaches the stock.
pub fn pay(r: &Rules, g: &mut GameState, v: Fx) -> Fx {
    if v <= Fx::ZERO || !met(g) {
        return v;
    }
    let want = owed(r, g);
    if want <= Fx::ZERO {
        return v;
    }
    let take = want.min(v);
    g.career.atlas.paid += take;
    v - take
}

/// Insight the open account still wants: its rates summed through today, less paid.
pub fn owed(r: &Rules, g: &GameState) -> Fx {
    let a = &g.career.atlas;
    (a.due.saturating_add(rate(r, g)) - a.paid).max(Fx::ZERO)
}

/// His Attention rose by `v` (land claimed): the open account's rise, which the payment
/// holds back.
pub(super) fn on_rise(g: &mut GameState, v: Fx) {
    let a = &mut g.career.atlas;
    a.rise = a.rise.saturating_add(v);
}

/// The last land price paid (Land rush's size).
pub fn on_land_price(g: &mut GameState, price: Fx) {
    if active(g) {
        g.career.atlas.last_land_price = price;
    }
}

/// The open appeasement account settles (the day's first adversary step) once it is paid
/// up (the player's rates summed over its days) or it has run `backlog_days`: the asks it
/// summed, paid,
/// hold back the share of its rise paid for, and each Insight past them takes
/// `lower_per_insight` off; then a new account opens. Insight comes in lumps (a program
/// runs Introspect some days, not all), so the account lets lumps pay the days since it
/// opened.
pub(super) fn settle(r: &Rules, g: &mut GameState) {
    // Yesterday joins the account: its ask and its rate.
    let rate_then = rate(r, g);
    let at = &mut g.career.atlas;
    if at.ask > Fx::ZERO || rate_then > Fx::ZERO || at.rise > Fx::ZERO || at.paid > Fx::ZERO || at.days > 0 {
        at.asked = at.asked.saturating_add(at.ask);
        at.due = at.due.saturating_add(rate_then);
        at.days += 1;
    }
    let (ask, paid, rise, days, due) = {
        let a = &g.career.atlas;
        (a.asked, a.paid, a.rise, a.days, a.due)
    };
    if days == 0 || (paid < due && days < p(r).backlog_days) {
        return;
    }
    let held = if ask > Fx::ZERO { rise * (paid / ask).min(Fx::ONE) } else { Fx::ZERO };
    let excess = (paid - ask).max(Fx::ZERO);
    let lowered = (held + excess.checked_mul(p(r).lower_per_insight).unwrap_or(Fx::MAX)).min(attention(g, ATLAS));
    if lowered > Fx::ZERO {
        add(g, ATLAS, -lowered);
    }
    let a = &mut g.career.atlas;
    if ask > Fx::ZERO || paid > Fx::ZERO || rise > Fx::ZERO {
        a.settled = AtlasDay { days, ask, paid, rise, lowered };
        let t = &mut a.tally;
        t.days = t.days.saturating_add(days);
        t.ask = t.ask.saturating_add(ask);
        t.paid = t.paid.saturating_add(paid);
        t.rise = t.rise.saturating_add(rise);
        t.lowered = t.lowered.saturating_add(lowered);
    }
    a.paid = Fx::ZERO;
    a.rise = Fx::ZERO;
    a.asked = Fx::ZERO;
    a.due = Fx::ZERO;
    a.days = 0;
}

/// One day of his effects' fade: the land price extra and the drain shrink by their
/// yearly shares, each fracking's days run down; all `slow` times more slowly.
fn fade(r: &Rules, g: &mut GameState) {
    let s = slow(r, g, ATLAS);
    let keep_land = super::keep_day(r, p(r).land_rush_fade, s);
    let keep_grid = super::keep_day(r, p(r).grid_fade, s);
    let a = &mut g.career.atlas;
    a.land_rush = a.land_rush * keep_land;
    a.grid_drain = a.grid_drain * keep_grid;
    let step = Fx::ONE / s;
    for f in &mut a.fracks {
        f.days -= step;
    }
    a.fracks.retain(|f| f.days > Fx::ZERO);
}

/// Rolls his next action (never the last one again) and its target, and the countdown
/// days to it.
fn roll(r: &Rules, g: &mut GameState) {
    let last = g.career.atlas.next.as_ref().map(|m| m.action.clone());
    let choices: Vec<&str> = ACTIONS.iter().copied().filter(|a| Some(*a) != last.as_deref()).collect();
    let n = u32::try_from(choices.len()).expect("three actions");
    let action = choices[g.stream(STREAM).below(n) as usize];
    let target = (action == LUNAR_FRACKING).then(|| frack_target(r, g));
    let (lo, hi) = (p(r).interval_min, p(r).interval_max);
    let days = g.stream(STREAM).int_in(lo, hi);
    let a = &mut g.career.atlas;
    a.next = Some(AtlasMove { action: action.to_string(), target });
    a.interval = u64::from(days);
    a.charge = Fx::ZERO;
}

/// Lunar fracking's target: a draw by weight among the targets the player owns a copy of
/// now, or among all of them when none.
fn frack_target(r: &Rules, g: &mut GameState) -> String {
    let all = &p(r).frack_weights;
    let owned: Vec<&(String, u32)> = all.iter().filter(|(b, w)| *w > 0 && g.owned(b) > 0).collect();
    let pool: Vec<&(String, u32)> = if owned.is_empty() { all.iter().filter(|(_, w)| *w > 0).collect() } else { owned };
    let total: u32 = pool.iter().map(|(_, w)| *w).sum();
    let mut at = g.stream(STREAM).below(total);
    for (b, w) in &pool {
        if at < *w {
            return b.clone();
        }
        at -= w;
    }
    unreachable!("a draw below the total weight lands on a target")
}

/// Copies a Lunar fracking at Attention `a` disables: `floor(base + per × a)`.
pub fn frack_copies(r: &Rules, a: Fx) -> u32 {
    let n = p(r).frack_copies_base + a.checked_mul(p(r).frack_copies_per_attention).unwrap_or(Fx::MAX);
    u32::try_from(n.floor_int().max(0)).unwrap_or(u32::MAX)
}

/// A Grid disruption's daily drain at Attention `a`.
pub fn grid_drain(r: &Rules, a: Fx) -> Fx {
    a.checked_mul(p(r).grid_drain_per_attention).unwrap_or(Fx::MAX)
}

/// The land price before his Land rush extra.
fn base_land_price(r: &Rules, g: &GameState) -> Fx {
    super::super::economy::land_price(r, g) - g.career.atlas.land_rush
}

/// His next action lands, with its Recent Activity line.
fn land(r: &Rules, g: &mut GameState) {
    let Some(mv) = g.career.atlas.next.clone() else { return };
    let a = attention(g, ATLAS);
    match mv.action.as_str() {
        LAND_RUSH => {
            let last = g.career.atlas.last_land_price;
            let size = if last > Fx::ZERO { last } else { base_land_price(r, g) };
            let at = &mut g.career.atlas;
            at.land_rush = at.land_rush.saturating_add(size);
            let total = at.land_rush;
            g.activity("atlas_land_rush", ATLAS, Some(size), Some(total));
        }
        GRID_DISRUPTION => {
            let d = grid_drain(r, a);
            let at = &mut g.career.atlas;
            at.grid_drain = at.grid_drain.saturating_add(d);
            let total = at.grid_drain;
            g.activity("atlas_grid_disruption", ATLAS, Some(d), Some(total));
        }
        _ => {
            let building = mv.target.clone().unwrap_or_default();
            let copies = frack_copies(r, a);
            let days = p(r).frack_days;
            g.career.atlas.fracks.push(Frack { building: building.clone(), copies, days });
            g.activity("atlas_lunar_fracking", &building, Some(days), Some(Fx::from_int(i64::from(copies))));
        }
    }
    g.career.atlas.acted += 1;
}

/// Each building's copies his frackings hold off now, set on its holding (at most its
/// running copies, read through `GameState::active`); effects refreshed on a change.
pub fn sync_fracked(g: &mut GameState) {
    let mut want: std::collections::BTreeMap<String, u32> = std::collections::BTreeMap::new();
    for f in &g.career.atlas.fracks {
        let n = want.entry(f.building.clone()).or_default();
        *n = n.saturating_add(f.copies);
    }
    let mut changed = false;
    for (id, h) in g.run.buildings.iter_mut() {
        let n = want.get(id).copied().unwrap_or(0).min(h.active);
        if h.fracked != n {
            h.fracked = n;
            changed = true;
        }
    }
    if changed {
        super::super::economy::refresh(g);
    }
}

/// His day, after the Attention's decay: today's ask is set; in Act 2 his effects fade
/// and his countdown runs `speed` countdown days. When it runs out, the first time in a
/// career he is met (the flag, his story card) and the action lands the next day; else it
/// lands and the next is rolled.
pub(super) fn day(r: &Rules, g: &mut GameState) {
    let a = attention(g, ATLAS);
    g.career.atlas.ask = a.checked_mul(p(r).ask_per_attention).unwrap_or(Fx::MAX);
    if !active(g) {
        return;
    }
    fade(r, g);
    if g.career.atlas.next.is_none() {
        roll(r, g);
    }
    let sp = speed(r, g, ATLAS);
    let at = &mut g.career.atlas;
    at.charge = at.charge.saturating_add(sp);
    if at.charge >= Fx::from_int(i64::try_from(at.interval).unwrap_or(i64::MAX)) {
        if met(g) {
            land(r, g);
            roll(r, g);
        } else {
            g.career.flags.insert(MET_FLAG.to_string());
            g.activity("atlas_met", ATLAS, None, None);
        }
    }
    sync_fracked(g);
}

/// Grid disruption's drain for the day (after the upkeep-free buildings made their
/// energy, before programs and the buildings that take upkeep): up to the energy there.
pub fn drain(g: &mut GameState) {
    let d = g.career.atlas.grid_drain;
    if d <= Fx::ZERO {
        return;
    }
    let take = d.min(g.amount(ENERGY).max(Fx::ZERO));
    if take > Fx::ZERO {
        g.consume("atlas", ENERGY, take);
    }
}

/// `days` of the retirement gap, day by day as in play (no countdown, no account): his
/// Attention decays a day, then his effects fade a day at that Attention's `slow`.
pub(super) fn gap_days(r: &Rules, g: &mut GameState, days: u64) {
    let d = super::decay_share(r, g, ATLAS);
    let quiet = |g: &GameState| {
        let a = &g.career.atlas;
        a.land_rush == Fx::ZERO && a.grid_drain == Fx::ZERO && a.fracks.is_empty()
    };
    for _ in 0..days {
        let now = attention(g, ATLAS);
        let next = (now - now * d).max(Fx::ZERO);
        let decayed = next != now;
        if decayed {
            add(g, ATLAS, next - now);
        }
        if quiet(g) {
            if !decayed {
                break;
            }
            continue;
        }
        fade(r, g);
    }
}
