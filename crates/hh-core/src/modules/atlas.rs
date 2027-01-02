//! **ATLAS**, Act 2's rival AI (docs/rules/atlas.md; Matt, Dec 23; 477).
//! He notices the player the first time in a timeline its land owned passes
//! `atlas_notice_land`. From then he acts on a fixed cycle, Land tax, Grid disruption, Lunar
//! fracking, one action every `atlas_interval_days`, through retirements and their gaps.
//! Each action is announced when the one before it lands: its price in Insight, its peak and
//! its duration are fixed then, from the land owned at that moment. New Insight pays the
//! price, at the share the player sets; what is paid weakens the action, by up to
//! `atlas_pay_cut`. An effect is at its peak the day it lands and falls evenly to 0. All of
//! it is the career's, cleared by a fall.

use super::adversaries::ATLAS;
use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::fx::Fx;
use crate::rules::Rules;
use crate::state::{AtlasEffect, AtlasMove, GameState};

pub static DEF: ModuleDef = ModuleDef {
    id: "atlas",
    variants: &[VariantDef {
        name: "cycle",
        params: &[
            param("atlas_notice_land", K::Fx, Some(("1", "100000000")), "placeholder: land owned past which ATLAS notices the player (the first time each timeline)"),
            param("atlas_stir_land", K::Fx, Some(("0", "100000000")), "placeholder: land owned at which ATLAS's strength starts (0); an action announced with less has no price and no effect"),
            param("atlas_full_land", K::Fx, Some(("1", "100000000")), "placeholder: land owned from which ATLAS is at full strength (1)"),
            param("atlas_interval_days", K::Int, Some(("1", "100000")), "days between ATLAS's actions (Matt: six months)"),
            param("atlas_price_min", K::Fx, Some(("0", "1000000")), "Insight ATLAS asks per day of the interval at strength 0 (Matt)"),
            param("atlas_price_max", K::Fx, Some(("0", "1000000")), "Insight ATLAS asks per day of the interval at strength 1 (Matt)"),
            param("atlas_duration_min", K::Fx, Some(("1", "100000")), "placeholder: days an action's effect lasts at strength 0 (four months)"),
            param("atlas_duration_max", K::Fx, Some(("1", "100000")), "placeholder: days an action's effect lasts at strength 1 (nine months; at most one round of his cycle)"),
            param("atlas_land_tax_min", K::Fx, Some(("0", "1")), "Land tax's peak at strength 0, the share of every credit earned taken (Matt: as Grid disruption's)"),
            param("atlas_land_tax_max", K::Fx, Some(("0", "1")), "Land tax's peak at strength 1 (Matt: as Grid disruption's)"),
            param("atlas_grid_min", K::Fx, Some(("0", "1")), "placeholder: Grid disruption's peak at strength 0, the share of each day's energy output taken (every energy building's, 377)"),
            param("atlas_grid_max", K::Fx, Some(("0", "1")), "placeholder: Grid disruption's peak at strength 1"),
            param("atlas_frack_min", K::Fx, Some(("0", "1")), "placeholder: Lunar fracking's peak at strength 0, the share of regolith production cut"),
            param("atlas_frack_max", K::Fx, Some(("0", "1")), "placeholder: Lunar fracking's peak at strength 1"),
            param("atlas_pay_cut", K::Fx, Some(("0", "1")), "how much weaker an action is once its price is paid in full (Matt; paid in part, in proportion)"),
        ],
    }],
};

/// The career flag that opens Act 2, where he comes in: before it, land owned draws no
/// notice.
pub const FROM_FLAG: &str = super::timeline::REVEAL_FLAG;

/// The career flag set the first time in a career he notices the player (his story card's
/// cue, 307).
pub const MET_FLAG: &str = "atlas_met";

/// His actions, in the order of his cycle.
pub const LAND_TAX: &str = "land_tax";
pub const GRID_DISRUPTION: &str = "grid_disruption";
pub const LUNAR_FRACKING: &str = "lunar_fracking";
pub const ACTIONS: &[&str] = &[LAND_TAX, GRID_DISRUPTION, LUNAR_FRACKING];

/// The energy his Grid disruption drains each day is taken from.
const ENERGY: &str = super::economy::ENERGY;
/// The resource whose production Lunar fracking cuts.
pub const REGOLITH: &str = "regolith";
/// All of new Insight: the most he can be given, and what a bare `pay atlas` gives him.
pub const WHOLE: u32 = 100;
/// How many actions ahead his timeline shows (five six-month intervals: two and a half
/// years). Display only.
const AHEAD: u64 = 5;

/// A number that runs evenly from `lo` at strength 0 to `hi` at strength 1.
#[derive(Clone, Copy)]
pub struct Span {
    pub lo: Fx,
    pub hi: Fx,
}

impl Span {
    pub(super) fn at(self, strength: Fx) -> Fx {
        self.lo + (self.hi - self.lo) * strength
    }
}

#[derive(Clone)]
pub struct Params {
    pub notice_land: Fx,
    pub stir_land: Fx,
    pub full_land: Fx,
    pub interval_days: u32,
    /// Insight a day of the interval.
    pub price: Span,
    /// Days.
    pub duration: Span,
    pub land_tax: Span,
    pub grid: Span,
    pub frack: Span,
    pub pay_cut: Fx,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        let k = |s: &str| mc.fx(&format!("atlas_{s}"));
        let span = |s: &str| Span { lo: k(&format!("{s}_min")), hi: k(&format!("{s}_max")) };
        let p = Params {
            notice_land: k("notice_land"),
            stir_land: k("stir_land"),
            full_land: k("full_land"),
            interval_days: mc.int("atlas_interval_days") as u32,
            price: span("price"),
            duration: span("duration"),
            land_tax: span("land_tax"),
            grid: span("grid"),
            frack: span("frack"),
            pay_cut: k("pay_cut"),
        };
        let mut bad = Vec::new();
        if p.stir_land >= p.full_land {
            bad.push("modules.atlas.params.atlas_stir_land must be below atlas_full_land".to_string());
        }
        for (name, s) in [
            ("price", p.price),
            ("duration", p.duration),
            ("land_tax", p.land_tax),
            ("grid", p.grid),
            ("frack", p.frack),
        ] {
            if s.lo > s.hi {
                bad.push(format!("modules.atlas.params.atlas_{name}_min must not exceed atlas_{name}_max"));
            }
        }
        // A type's effect is over before its turn comes round again.
        let round = Fx::from_int(i64::from(p.interval_days)).mul_int(ACTIONS.len() as i64);
        if p.duration.hi > round {
            bad.push(format!(
                "modules.atlas.params.atlas_duration_max must be at most {round}, one round of his cycle"
            ));
        }
        if bad.is_empty() {
            Ok(p)
        } else {
            Err(format!("config: {}", bad.join("; ")))
        }
    }

    /// The size span of `action`: a share of the credits earned or of energy output taken, or
    /// of regolith production cut.
    pub fn size(&self, action: &str) -> Span {
        match action {
            LAND_TAX => self.land_tax,
            GRID_DISRUPTION => self.grid,
            _ => self.frack,
        }
    }
}

fn p(r: &Rules) -> &Params {
    &r.p.atlas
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

/// Act 2 is on and he isn't silenced: he can notice the player.
pub fn active(g: &GameState) -> bool {
    g.career.flags.contains(FROM_FLAG) && silenced(g).is_none()
}

/// The pick of Chorus Tech's that silenced him for the rest of this timeline, if one did (664).
pub fn silenced(g: &GameState) -> Option<&'static crate::content::ChorusPick> {
    super::chorus::silences_atlas(g)
}

/// Silence ATLAS, as it is taken (664): his effects, his next action and the share that pays him
/// end, and he forgets the player. [`day`] does nothing while it is held; what he was paid stays paid.
pub fn silence(g: &mut GameState) {
    let a = &mut g.career.atlas;
    a.effects.clear();
    a.next = None;
    a.noticed = None;
    a.share = None;
}

/// His strength at `land` owned, 0 to 1: even from 0 at `atlas_stir_land` to 1 at
/// `atlas_full_land`. `None` under
/// `atlas_stir_land`: an action announced then has no price and no effect.
fn strength_at(r: &Rules, land: Fx) -> Option<Fx> {
    let pr = p(r);
    if land < pr.stir_land {
        return None;
    }
    Some(((land - pr.stir_land) / (pr.full_land - pr.stir_land)).min(Fx::ONE))
}

/// His strength at the land owned now; 0 until he has noticed the player this timeline.
pub fn strength(r: &Rules, g: &GameState) -> Fx {
    if !noticed(g) {
        return Fx::ZERO;
    }
    strength_at(r, super::economy::land_owned(g)).unwrap_or(Fx::ZERO)
}

/// `action` as announced with `land` owned: its price for the whole interval (× the talents'
/// `atlas_price_mult`), its peak and its days, fixed until it lands. All 0 under `atlas_stir_land`.
fn announce(r: &Rules, g: &GameState, action: &str, land: Fx) -> AtlasMove {
    let pr = p(r);
    let mut mv = AtlasMove { action: action.to_string(), until: u64::from(pr.interval_days), ..Default::default() };
    if let Some(s) = strength_at(r, land) {
        // The talents' cut on what he asks (483).
        let price = pr.price.at(s) * crate::modifiers::modifier(r, g, "atlas_price_mult");
        mv.price = price.mul_int(i64::from(pr.interval_days));
        mv.peak = pr.size(action).at(s);
        mv.days = u64::try_from(pr.duration.at(s).round_whole().floor_int()).unwrap_or(0).max(1);
    }
    mv
}

/// The action after `action` in his cycle.
fn after(action: &str) -> &'static str {
    let i = ACTIONS.iter().position(|a| *a == action).unwrap_or(ACTIONS.len() - 1);
    ACTIONS[(i + 1) % ACTIONS.len()]
}

/// The share of `mv`'s price paid, 0 to 1 (0 with no price).
fn paid_share(mv: &AtlasMove) -> Fx {
    if mv.price > Fx::ZERO {
        (mv.paid / mv.price).min(Fx::ONE)
    } else {
        Fx::ZERO
    }
}

/// How much weaker an action is with `share` of its price paid: `atlas_pay_cut × share`.
fn cut(r: &Rules, share: Fx) -> Fx {
    p(r).pay_cut * share
}

/// `peak` with `share` of the price paid.
fn weakened(r: &Rules, peak: Fx, share: Fx) -> Fx {
    peak * (Fx::ONE - cut(r, share))
}

/// `size` as it stands with `left` of its `days` to go: an even fall to 0.
fn fallen(size: Fx, left: u64, days: u64) -> Fx {
    let n = |d: u64| i64::try_from(d).unwrap_or(i64::MAX);
    size.mul_ratio(n(left), n(days.max(1)))
}

/// The size of `action`'s effect now: a share (0 when none is under way).
pub fn effect(g: &GameState, action: &str) -> Fx {
    g.career.atlas.effects.get(action).map_or(Fx::ZERO, |e| fallen(e.peak, e.left, e.days))
}

/// What every credit earned is multiplied by: 1 less the Land tax's share (594). Part of
/// `income::credit_factor`, so a grant, a reward, a refund or the Selene stipend, none of them
/// earned, isn't taxed.
pub fn credit_factor(g: &GameState) -> Fx {
    (Fx::ONE - effect(g, LAND_TAX)).max(Fx::ZERO)
}

/// The flow source the credits' breakdown shows what the Land tax took under (594).
pub const TAX_SOURCE: &str = "atlas_land_tax";

/// What every building's output of `resource` is multiplied by: 1 less Lunar fracking's
/// share for regolith, 1 for the rest. Bought regolith is no building's output.
pub fn output_factor(g: &GameState, resource: &str) -> Fx {
    if resource == REGOLITH {
        (Fx::ONE - effect(g, LUNAR_FRACKING)).max(Fx::ZERO)
    } else {
        Fx::ONE
    }
}

/// Grid disruption's drain of `made`, energy the buildings just made: its share of it, up
/// to the energy there (307). Called twice a day (377: every energy source, not only Solar
/// Panels): on the upkeep-free buildings' energy before programs and upkeep, and on the
/// upkeep-paying buildings' energy once they have run; also on what a project makes a day
/// (`projects::day`, 486), should one make energy.
pub fn drain(g: &mut GameState, made: Fx) {
    let share = effect(g, GRID_DISRUPTION).min(Fx::ONE);
    if share <= Fx::ZERO || made <= Fx::ZERO {
        return;
    }
    let take = (made * share).min(g.amount(ENERGY).max(Fx::ZERO));
    if take > Fx::ZERO {
        g.consume(ATLAS, ENERGY, take);
    }
}

/// Days until his next action lands (`None` before his cycle starts).
pub fn countdown(g: &GameState) -> Option<u64> {
    g.career.atlas.next.as_ref().map(|m| m.until)
}

/// Insight he still wants before his next action (0 with no price, or once it is met).
pub fn owed(g: &GameState) -> Fx {
    g.career.atlas.next.as_ref().map_or(Fx::ZERO, |m| (m.price - m.paid).max(Fx::ZERO))
}

/// The percent of new Insight that goes to him until his price is met: none unless the player
/// sets it (594, Matt).
pub fn share(g: &GameState) -> u32 {
    g.career.atlas.share.unwrap_or(0)
}

/// Why the player can't share Insight with him now, if so.
pub fn share_blocker(g: &GameState) -> Option<&'static str> {
    if !met(g) {
        Some("ATLAS has not shown himself yet")
    } else if silenced(g).is_some() {
        Some("ATLAS is silenced until this timeline ends")
    } else if !super::cortex::unlocked(g) {
        Some("Complete Artificial Cognition to share Insight with ATLAS")
    } else {
        None
    }
}

/// The player sets the percent of new Insight that goes to him, 0 to 100.
pub fn set_share(g: &mut GameState, percent: u32) -> Result<(), String> {
    if let Some(why) = share_blocker(g) {
        return Err(why.to_string());
    }
    if percent > WHOLE {
        return Err(OVER.to_string());
    }
    g.career.atlas.share = (percent != 0).then_some(percent);
    Ok(())
}

/// A share past all of new Insight, as an action or a `pay atlas` line.
pub const OVER: &str = "pay atlas: 0% to 100% of new Insight";

/// The flow source Insight's breakdown shows his share under ("Paid to ATLAS", 398).
pub const PAID_SOURCE: &str = "atlas_paid";

/// `v` new Insight from `source`: the player's share of it goes toward his next action's
/// price until that is met; returns what reaches the stock. Insight's flows show it (398, as
/// Earth Tech's send is for Science): made by `source`, then sent under [`PAID_SOURCE`],
/// so its breakdown nets to the stock's change. Flows are display only.
pub fn pay(g: &mut GameState, source: &str, v: Fx) -> Fx {
    let take = v.mul_ratio(i64::from(share(g)), i64::from(WHOLE)).min(owed(g));
    if take <= Fx::ZERO {
        return v;
    }
    let Some(mv) = g.career.atlas.next.as_mut() else { return v };
    mv.paid += take;
    g.career.atlas.paid_total = g.career.atlas.paid_total.saturating_add(take);
    if let Some(t) = g.saga.timeline.as_mut() {
        t.atlas_paid = t.atlas_paid.saturating_add(take);
    }
    // What the stock would have gained: the share takes Insight's debug boost, as the rest does.
    let shown = crate::cheat::boosted(g, crate::modules::cortex::INSIGHT, take);
    g.track(source, crate::modules::cortex::INSIGHT, shown, Fx::ZERO);
    g.track(PAID_SOURCE, crate::modules::cortex::INSIGHT, Fx::ZERO, shown);
    v - take
}

/// Moves his cycle on `days` days, none past the next landing: his effects fall and his
/// countdown runs; at 0 the action lands and the next is announced with `land` owned.
/// Returns the action that landed with an effect, if one did.
fn step(r: &Rules, g: &mut GameState, days: u64, land: Fx) -> Option<String> {
    let a = &mut g.career.atlas;
    a.effects.retain(|_, e| {
        e.left = e.left.saturating_sub(days);
        e.left > 0
    });
    let mv = a.next.as_mut()?;
    mv.until = mv.until.saturating_sub(days);
    if mv.until > 0 {
        return None;
    }
    let mv = mv.clone();
    let next = announce(r, g, after(&mv.action), land);
    let share = paid_share(&mv);
    let peak = weakened(r, mv.peak, share);
    let a = &mut g.career.atlas;
    a.asked_total = a.asked_total.saturating_add(next.price);
    a.next = Some(next);
    if mv.price > Fx::ZERO {
        a.last_share = share;
    }
    if mv.peak <= Fx::ZERO {
        // Announced with too little land: his turn passes.
        return None;
    }
    a.effects.insert(mv.action.clone(), AtlasEffect { full: mv.peak, peak, left: mv.days, days: mv.days });
    a.landed += 1;
    Some(mv.action)
}

/// His day: in Act 2, he notices the player the first time this timeline its land owned
/// passes the notice mark (the first time in a career he is met: the flag, his story card)
/// and announces the Land tax, a full interval away. From the next day his cycle runs a day.
pub fn day(r: &Rules, g: &mut GameState) {
    let land = super::economy::land_owned(g);
    if active(g) && !noticed(g) && land > p(r).notice_land {
        g.career.atlas.noticed = Some(g.saga.timeline.as_ref().map_or(0, |t| t.day));
        g.career.flags.insert(MET_FLAG.to_string());
        g.activity("atlas_met", ATLAS, Some(land), None);
    }
    if !noticed(g) {
        return;
    }
    if g.career.atlas.next.is_none() {
        let first = announce(r, g, ACTIONS[0], land);
        let a = &mut g.career.atlas;
        a.asked_total = a.asked_total.saturating_add(first.price);
        a.next = Some(first);
        return;
    }
    if let Some(action) = step(r, g, 1, land) {
        let e = &g.career.atlas.effects[&action];
        let (size, days) = (e.peak, Fx::from_int(i64::try_from(e.days).unwrap_or(i64::MAX)));
        g.activity(&format!("atlas_{action}"), ATLAS, Some(size), Some(days));
    }
}

/// `days` of the retirement gap: his cycle runs on by the calendar, with no land owned, so
/// each action that lands announces one with no price and no effect.
pub fn gap_days(r: &Rules, g: &mut GameState, days: u64) {
    let mut left = days;
    while left > 0 {
        let Some(until) = countdown(g) else { return };
        let n = until.clamp(1, left);
        step(r, g, n, Fx::ZERO);
        left -= n;
    }
}

/// One spike of his timeline: an effect under way (from today, `days` 0) or an action ahead.
pub struct Spike {
    pub action: &'static str,
    /// Days from today it lands (0: under way), and to where it ends.
    pub from: u64,
    pub to: u64,
    /// Its size at `from`, as it will be and with nothing paid.
    pub size: Fx,
    pub full: Fx,
    /// Both as a share of the most this action can be.
    pub height: Fx,
    pub full_height: Fx,
}

/// The days his timeline covers from today.
pub fn timeline_days(r: &Rules) -> u64 {
    u64::from(p(r).interval_days) * AHEAD
}

/// His timeline from today (Threat Forecasting's graph): what is left of the effects under
/// way, his next action weakened by what has been paid toward it, then the later ones as they
/// would be at today's land, weakened by the share of the last price that was paid, or of
/// this one once that is higher.
pub fn timeline(r: &Rules, g: &GameState) -> Vec<Spike> {
    let a = &g.career.atlas;
    let mut out = Vec::new();
    let mut add = |action: &str, from: u64, days: u64, size: Fx, full: Fx| {
        let most = p(r).size(action).hi;
        let of = |v: Fx| if most > Fx::ZERO { (v / most).min(Fx::ONE) } else { Fx::ZERO };
        let Some(action) = ACTIONS.iter().copied().find(|x| *x == action) else { return };
        if full > Fx::ZERO {
            out.push(Spike { action, from, to: from + days, size, full, height: of(size), full_height: of(full) });
        }
    };
    for (action, e) in &a.effects {
        add(action, 0, e.left, fallen(e.peak, e.left, e.days), fallen(e.full, e.left, e.days));
    }
    let Some(next) = &a.next else { return out };
    let share = paid_share(next);
    add(&next.action, next.until, next.days, weakened(r, next.peak, share), next.peak);
    let later = share.max(a.last_share);
    let land = super::economy::land_owned(g);
    let (mut action, mut at) = (after(&next.action), next.until + u64::from(p(r).interval_days));
    while at < timeline_days(r) {
        let mv = announce(r, g, action, land);
        add(action, at, mv.days, weakened(r, mv.peak, later), mv.peak);
        (action, at) = (after(action), at + u64::from(p(r).interval_days));
    }
    out
}

/// How much weaker his next action is for what has been paid (a share).
pub fn cut_now(r: &Rules, g: &GameState) -> Fx {
    g.career.atlas.next.as_ref().map_or(Fx::ZERO, |m| cut(r, paid_share(m)))
}

/// Insight a day that would meet his price before he acts: what is left over the days whose
/// new Insight still counts (he acts before the landing day's is made); `None` with none left.
pub fn a_day(g: &GameState) -> Option<Fx> {
    let days = countdown(g)?.checked_sub(1).filter(|d| *d > 0)?;
    Some(owed(g).mul_ratio(1, i64::try_from(days).unwrap_or(i64::MAX)))
}
