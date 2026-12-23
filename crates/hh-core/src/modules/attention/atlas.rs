//! **ATLAS**, Act 2's rival AI (docs/rules/atlas.md; Matt, Dec 9; 306, 307).
//! He notices the player the first time in a timeline its land owned passes
//! `atlas_notice_land` (307); from then his strength follows how far the land owned is past
//! a share of that mark, and his Attention is that strength less the calm the player's
//! Insight has bought. He acts on a countdown that his Attention runs faster, each action
//! rolled when the last landed and never the same twice in a row: Land rush (the land price
//! rises by a multiple of the last price paid), Grid disruption (a share of the energy the
//! buildings make each day drained) and Lunar fracking (a share of one building type's copies off for
//! a while). His effects stack and
//! fade, more slowly as his Attention grows. Each day he asks for Insight in proportion to
//! his strength; the player's rate, sent from new Insight before it reaches the stock,
//! buys calm in proportion to the share of the asks paid, more when more is paid, up to a
//! cap. All of it is the career's, cleared by a fall.

use super::{add, attention, slow, speed, Timing, ATLAS, ATLAS_FROM_FLAG};
use crate::config::ModuleConfig;
use crate::content::content;
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::{AtlasDay, AtlasMove, Frack, GameState};

/// His random stream: the next action, its target and the countdown's length.
pub const STREAM: &str = "atlas";
/// The career flag set the first time in a career he notices the player (his story card's
/// cue, 307).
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
    pub notice_land: Fx,
    pub wake_share: Fx,
    pub attention_scale: Fx,
    pub timing: Timing,
    pub interval_min: u32,
    pub interval_max: u32,
    pub backlog_days: u32,
    pub land_rush_per_attention: Fx,
    pub land_rush_fade: Fx,
    pub grid_drain_per_attention: Fx,
    pub grid_drain_max: Fx,
    pub grid_fade: Fx,
    pub frack_share_per_attention: Fx,
    pub frack_share_max: Fx,
    pub frack_days: Fx,
    /// The buildings Lunar fracking may target, by id (content order kept by the map's
    /// order), each with its weight.
    pub frack_weights: Vec<(String, u32)>,
    pub ask_per_attention: Fx,
    pub calm_per_ask: Fx,
    pub calm_max: Fx,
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
            notice_land: k("notice_land"),
            wake_share: k("wake_share"),
            attention_scale: k("attention_scale"),
            timing: Timing::new(mc, "atlas"),
            interval_min: lo,
            interval_max: hi,
            backlog_days: mc.int("atlas_backlog_days") as u32,
            land_rush_per_attention: k("land_rush_per_attention"),
            land_rush_fade: k("land_rush_fade"),
            grid_drain_per_attention: k("grid_drain_per_attention"),
            grid_drain_max: k("grid_drain_max"),
            grid_fade: k("grid_fade"),
            frack_share_per_attention: k("frack_share_per_attention"),
            frack_share_max: k("frack_share_max"),
            frack_days: k("frack_days"),
            frack_weights,
            ask_per_attention: k("ask_per_attention"),
            calm_per_ask: k("calm_per_ask"),
            calm_max: k("calm_max"),
            rate_max_mult: k("rate_max_mult"),
        })
    }
}

fn p(r: &Rules) -> &Params {
    &r.p.attention.atlas
}

/// He has been met in the career: he noticed the player once (his story card shown).
pub fn met(g: &GameState) -> bool {
    g.career.flags.contains(MET_FLAG)
}

/// He has noticed the player this timeline (307): its land owned passed
/// `atlas_notice_land` once since the timeline began.
pub fn noticed(g: &GameState) -> bool {
    g.career.atlas.noticed.is_some()
}

/// The land owned at which he notices the player (307: `atlas_notice_land`).
pub fn notice_land(r: &Rules) -> Fx {
    p(r).notice_land
}

/// The land owned past which his strength starts once he has noticed (307:
/// `atlas_wake_share ×` the notice mark).
pub fn wake_land(r: &Rules) -> Fx {
    p(r).notice_land.max(Fx::ONE) * p(r).wake_share
}

/// His strength before the calm the player bought (307): 0 until he notices the player,
/// then `attention_scale ×` the land owned past `wake_share ×` the notice mark, as a share
/// of the mark, × the talents' growth factor. Land resets each run, so he is weak again
/// until the land owned nears the mark.
pub fn strength(r: &Rules, g: &GameState) -> Fx {
    if !noticed(g) {
        return Fx::ZERO;
    }
    let pr = p(r);
    let x = pr.notice_land.max(Fx::ONE);
    let past = (super::super::economy::land_owned(g) - wake_land(r)).max(Fx::ZERO);
    (past / x).checked_mul(pr.attention_scale).unwrap_or(Fx::MAX) * super::growth_mult(r, g)
}

/// Act 2 is on: his Attention and countdown run.
pub fn active(g: &GameState) -> bool {
    g.career.flags.contains(ATLAS_FROM_FLAG)
}

/// Days until his countdown runs out at today's speed (`None` before his countdown starts).
pub fn countdown(r: &Rules, g: &GameState) -> Option<u64> {
    countdown_at(r, g, attention(g, ATLAS))
}

/// [`countdown`] at his Attention `a` (329: the card's first day of a run).
pub fn countdown_at(r: &Rules, g: &GameState, a: Fx) -> Option<u64> {
    let at = &g.career.atlas;
    at.next.as_ref()?;
    let left = Fx::from_int(i64::try_from(at.interval).unwrap_or(i64::MAX)) - at.charge;
    Some(super::days_left(left, super::speed_at(r, ATLAS, a)))
}

/// Today's ask: `ask_per_attention ×` his strength as the day began (before calm).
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

/// The flow source Insight's breakdown shows his share under ("Paid to ATLAS", 398).
pub const PAID_SOURCE: &str = "atlas_paid";

/// `v` new Insight from `source`: the open account's rate, summed over its days, takes what
/// it still wants first; returns what reaches the stock. Insight's flows show the share
/// (398, as the Earth Tech funnel's for Science): made by `source`, then sent under
/// [`PAID_SOURCE`], so its breakdown nets to the stock's change. Flows are display only.
pub fn pay(r: &Rules, g: &mut GameState, source: &str, v: Fx) -> Fx {
    if v <= Fx::ZERO || !noticed(g) {
        return v;
    }
    let want = owed(r, g);
    if want <= Fx::ZERO {
        return v;
    }
    let take = want.min(v);
    g.career.atlas.paid += take;
    g.run.stats.atlas_paid = g.run.stats.atlas_paid.saturating_add(take);
    if let Some(t) = g.saga.timeline.as_mut() {
        t.atlas_paid = t.atlas_paid.saturating_add(take);
    }
    // What the stock would have gained: the share takes Insight's debug boost, as the rest does.
    let shown = crate::cheat::boosted(g, crate::modules::cortex::INSIGHT, take);
    g.track(source, crate::modules::cortex::INSIGHT, shown, Fx::ZERO);
    g.track(PAID_SOURCE, crate::modules::cortex::INSIGHT, Fx::ZERO, shown);
    v - take
}

/// Insight the open account still wants: its rates summed through today, less paid.
pub fn owed(r: &Rules, g: &GameState) -> Fx {
    let a = &g.career.atlas;
    (a.due.saturating_add(rate(r, g)) - a.paid).max(Fx::ZERO)
}

/// The last land price paid (Land rush's size).
pub fn on_land_price(g: &mut GameState, price: Fx) {
    if active(g) {
        g.career.atlas.last_land_price = price;
    }
}

/// The open appeasement account settles (the day's first adversary step) once it is paid
/// up (the player's rates summed over its days) or it has run `backlog_days`: the share of
/// its asks paid sets his calm, `min(calm_max, calm_per_ask × paid / asked)` (307), which
/// holds until the next account settles; then a new account opens. An account with nothing
/// asked leaves the calm as it was. Insight comes in lumps (a program runs Introspect some
/// days, not all), so the account lets lumps pay the days since it opened.
pub(super) fn settle(r: &Rules, g: &mut GameState) {
    // Yesterday joins the account: its ask and its rate.
    let rate_then = rate(r, g);
    let at = &mut g.career.atlas;
    if at.ask > Fx::ZERO || rate_then > Fx::ZERO || at.paid > Fx::ZERO || at.days > 0 {
        at.asked = at.asked.saturating_add(at.ask);
        at.due = at.due.saturating_add(rate_then);
        at.days += 1;
    }
    let (ask, paid, days, due) = {
        let a = &g.career.atlas;
        (a.asked, a.paid, a.days, a.due)
    };
    if days == 0 || (paid < due && days < p(r).backlog_days) {
        return;
    }
    let a = &mut g.career.atlas;
    if ask > Fx::ZERO {
        let share = paid / ask;
        a.calm = share.checked_mul(p(r).calm_per_ask).unwrap_or(Fx::MAX).min(p(r).calm_max).max(Fx::ZERO);
    }
    if ask > Fx::ZERO || paid > Fx::ZERO {
        a.settled = AtlasDay { days, ask, paid, calm: a.calm };
        let t = &mut a.tally;
        t.days = t.days.saturating_add(days);
        t.ask = t.ask.saturating_add(ask);
        t.paid = t.paid.saturating_add(paid);
        t.calm = a.calm;
    }
    a.paid = Fx::ZERO;
    a.asked = Fx::ZERO;
    a.due = Fx::ZERO;
    a.days = 0;
}

/// One day of his effects' fade: the land price extra and the drain shrink by their
/// yearly shares, each fracking's days run down; all `slow` times more slowly.
fn fade(r: &Rules, g: &mut GameState) {
    fade_at(r, g, Fx::ONE);
}

/// [`fade`] `extra` times more slowly again (a retirement gap's day: `gap_fade_slow`).
fn fade_at(r: &Rules, g: &mut GameState, extra: Fx) {
    let s = slow(r, g, ATLAS) * extra;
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

/// The share of a building's running copies a Lunar fracking at Attention `a` holds off
/// (307): `min(frack_share_max, frack_share_per_attention × a)`.
fn frack_share(r: &Rules, a: Fx) -> Fx {
    a.checked_mul(p(r).frack_share_per_attention).unwrap_or(Fx::MAX).min(p(r).frack_share_max).max(Fx::ZERO)
}

/// Copies a Lunar fracking at Attention `a` holds off of `running` copies: the share of
/// them, rounded up (none of none).
pub fn frack_copies(r: &Rules, a: Fx, running: u32) -> u32 {
    let n = Fx::from_int(i64::from(running)) * frack_share(r, a);
    u32::try_from(n.ceil_int().max(0)).unwrap_or(u32::MAX).min(running)
}

/// A Land rush's extra at Attention `a` on land price `price`: `price × a ×
/// land_rush_per_attention` (307).
pub fn land_rush(r: &Rules, a: Fx, price: Fx) -> Fx {
    a.checked_mul(p(r).land_rush_per_attention).and_then(|m| price.checked_mul(m)).unwrap_or(Fx::MAX)
}

/// The share of each day's energy output a Grid disruption at Attention `a` adds to
/// the drain (307): `grid_drain_per_attention × a`.
pub fn grid_drain(r: &Rules, a: Fx) -> Fx {
    a.checked_mul(p(r).grid_drain_per_attention).unwrap_or(Fx::MAX)
}

/// The land price before his Land rush extra.
fn base_land_price(r: &Rules, g: &GameState) -> Fx {
    super::super::economy::land_price(r, g) - g.career.atlas.land_rush
}

/// His next action lands, with its Recent Activity line. One that would change nothing
/// (Attention 0: all calmed; a fracking of a building with no copies running) still counts
/// as acted, with no effect and no line (322: "0 copies off for 3,000 days").
fn land(r: &Rules, g: &mut GameState) {
    let Some(mv) = g.career.atlas.next.clone() else { return };
    let a = attention(g, ATLAS);
    match mv.action.as_str() {
        LAND_RUSH => {
            let last = g.career.atlas.last_land_price;
            let price = if last > Fx::ZERO { last } else { base_land_price(r, g) };
            let size = land_rush(r, a, price);
            if size > Fx::ZERO {
                let at = &mut g.career.atlas;
                at.land_rush = at.land_rush.saturating_add(size);
                let total = at.land_rush;
                g.activity("atlas_land_rush", ATLAS, Some(size), Some(total));
            }
        }
        GRID_DISRUPTION => {
            let at = &mut g.career.atlas;
            let was = at.grid_drain;
            at.grid_drain = at.grid_drain.saturating_add(grid_drain(r, a)).min(p(r).grid_drain_max);
            let total = at.grid_drain;
            if total > was {
                g.activity("atlas_grid_disruption", ATLAS, Some(total - was), Some(total));
            }
        }
        _ => {
            let building = mv.target.clone().unwrap_or_default();
            let copies = frack_copies(r, a, g.active(&building));
            if copies > 0 {
                let days = p(r).frack_days;
                g.career.atlas.fracks.push(Frack { building: building.clone(), copies, days });
                // The line gives the days the hold lasts at today's slowing, as his card does.
                let shown = super::days_left(days, Fx::ONE / super::slow(r, g, ATLAS));
                let shown = Fx::from_int(i64::try_from(shown).unwrap_or(i64::MAX));
                g.activity("atlas_lunar_fracking", &building, Some(shown), Some(Fx::from_int(i64::from(copies))));
            }
        }
    }
    g.career.atlas.acted += 1;
}

/// His strength as today's Attention and ask were set from it (at his day): the card's
/// "of S" beside the Attention, so the two agree while the player buys land paused (322).
fn day_strength(r: &Rules, g: &GameState) -> Fx {
    let k = p(r).ask_per_attention;
    if k > Fx::ZERO {
        g.career.atlas.ask / k
    } else {
        strength(r, g)
    }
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

/// His Attention as his day sets it: his strength less the calm bought.
fn attention_from(strength: Fx, calm: Fx) -> Fx {
    (strength - strength * calm).max(Fx::ZERO)
}

/// Today's ask as his day sets it, from his strength.
fn ask_from(r: &Rules, strength: Fx) -> Fx {
    strength.checked_mul(p(r).ask_per_attention).unwrap_or(Fx::MAX)
}

/// His card's (Attention, ask, strength) (329): as his last day set them, but on a run's
/// first day, before his day has run, as that day will set them from the new run's land
/// (322: the new run's first day showed the last run's numbers). Display only: the state
/// keeps the last day's ask, which that first day settles.
pub fn card_numbers(r: &Rules, g: &GameState) -> (Fx, Fx, Fx) {
    if g.run.day == 0 && active(g) {
        let s = strength(r, g);
        return (attention_from(s, g.career.atlas.calm), ask_from(r, s), s);
    }
    (attention(g, ATLAS), ask(g), day_strength(r, g))
}

/// His day (307): in Act 2, he notices the player the first time this timeline its land
/// owned passes the notice mark (the first time in a career he is met: the flag, his story
/// card) and his first countdown is rolled, so a player paying from the notice has bought
/// calm before he first acts. His Attention is set from his strength less the calm bought,
/// and today's ask from his strength. Once he has noticed, his effects fade and his
/// countdown runs `speed` countdown days; when it runs out his action lands and the next is
/// rolled.
pub(super) fn day(r: &Rules, g: &mut GameState) {
    let fresh = active(g) && !noticed(g) && super::super::economy::land_owned(g) > p(r).notice_land;
    if fresh {
        g.career.atlas.noticed = Some(g.saga.timeline.as_ref().map_or(0, |t| t.day));
        g.career.flags.insert(MET_FLAG.to_string());
        let land = super::super::economy::land_owned(g);
        g.activity("atlas_met", ATLAS, Some(land), None);
    }
    let raw = strength(r, g);
    let was = attention(g, ATLAS);
    add(g, ATLAS, attention_from(raw, g.career.atlas.calm) - was);
    g.career.atlas.ask = ask_from(r, raw);
    if !active(g) || !noticed(g) {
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
        land(r, g);
        roll(r, g);
    }
    sync_fracked(g);
}

/// Grid disruption's drain of `made`, energy the buildings just made: its share of it, up
/// to the energy there (307). Called twice a day (377: every energy source, not only Solar
/// Panels): on the upkeep-free buildings' energy before programs and upkeep, and on the
/// upkeep-paying buildings' energy once they have run.
pub fn drain(g: &mut GameState, made: Fx) {
    let share = g.career.atlas.grid_drain.min(Fx::ONE);
    if share <= Fx::ZERO || made <= Fx::ZERO {
        return;
    }
    let take = (made * share).min(g.amount(ENERGY).max(Fx::ZERO));
    if take > Fx::ZERO {
        g.consume(super::ATLAS, ENERGY, take);
    }
}

/// `days` of the retirement gap, day by day as in play (no countdown, no account): his
/// effects fade a day at a time at his Attention's `slow` × `gap_fade_slow` (358: an
/// 8-year gap fades what a 5-year one did; his Attention has no decay, 307: the next day
/// of play sets it from the new run's land).
pub(super) fn gap_days(r: &Rules, g: &mut GameState, days: u64) {
    let gap = r.p.attention.gap_fade_slow;
    for _ in 0..days {
        let a = &g.career.atlas;
        if a.land_rush == Fx::ZERO && a.grid_drain == Fx::ZERO && a.fracks.is_empty() {
            break;
        }
        fade_at(r, g, gap);
    }
}
