//! **shipments**: launch pads, loading, launching, payouts and pads' return timers
//! (docs/rules/shipments.md).

use std::collections::BTreeMap;

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{content, ResearchEffect};
use crate::fx::Fx;
use crate::modifiers::modifier;
use crate::rules::Rules;
use crate::said::{resource, say, whole, Said};
use crate::state::{Above, GameState, Pad, Short, UpTo};

use super::economy::{CREDITS, ENERGY};

pub const LAUNCH_PAD: &str = "launch_pad";
pub const PROPELLANT: &str = "propellant";
/// 271: each copy is one segment of the Mass Driver's rail.
pub const MASS_DRIVER: &str = "mass_driver";

pub static DEF: ModuleDef = ModuleDef {
    id: "shipments",
    variants: &[VariantDef {
        name: "arc1",
        params: &[
            param(
                "base_values",
                K::FxMap,
                Some(("0", "1000000")),
                "the tradeable goods and each one's credits per unit at demand 1",
            ),
            param("pad_cargo_capacity", K::Fx, Some(("1", "1000000")), "cargo a pad holds when full"),
            param("fuel_per_pad", K::Fx, Some(("0", "1000000")), "propellant burned per launch"),
            param(
                "energy_per_pad",
                K::Fx,
                Some(("0", "1000000")),
                "energy one pad launch draws, before launch_energy_mult (Matt, Dec 18)",
            ),
            param("load_per_execution", K::Fx, Some(("0", "1000000")), "cargo one Load places, before research"),
            param(
                "launch_cooldown",
                K::Int,
                Some(("0", "100000")),
                "days a pad is returning after a launch, before pad_return_mult: it neither loads nor launches",
            ),
            param("driver_capacity", K::Fx, Some(("1", "1000000")), "cargo the Mass Driver launches at once"),
            param(
                "driver_energy",
                K::Fx,
                Some(("0", "1000000")),
                "energy one Mass Driver launch draws, before driver_energy_mult",
            ),
        ],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub base_values: BTreeMap<String, Fx>,
    pub pad_cargo_capacity: Fx,
    pub fuel_per_pad: Fx,
    pub energy_per_pad: Fx,
    pub load_per_execution: Fx,
    pub launch_cooldown: u32,
    pub driver_capacity: Fx,
    pub driver_energy: Fx,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        let base_values = mc.fx_map("base_values");
        if let Some(g) = base_values.keys().find(|g| content().resource(g).is_none()) {
            return Err(format!("config: modules.shipments.params.base_values.{g}: unknown resource"));
        }
        if base_values.is_empty() {
            return Err("config: modules.shipments.params.base_values: no tradeable goods".into());
        }
        Ok(Params {
            base_values,
            pad_cargo_capacity: mc.fx("pad_cargo_capacity"),
            fuel_per_pad: mc.fx("fuel_per_pad"),
            energy_per_pad: mc.fx("energy_per_pad"),
            load_per_execution: mc.fx("load_per_execution"),
            launch_cooldown: mc.int("launch_cooldown") as u32,
            driver_capacity: mc.fx("driver_capacity"),
            driver_energy: mc.fx("driver_energy"),
        })
    }
}

/// A pad may be set to `good` now: the active quest's `pad_goods`, if it
/// names any, hold every pad to them (docs/rules/shipments.md).
pub fn allowed(g: &GameState, good: &str) -> bool {
    super::events::active_quest(g)
        .and_then(|q| q.pad_goods.as_ref())
        .is_none_or(|goods| goods.iter().any(|x| x == good))
}

/// The tradeable goods, in content resource order.
pub fn goods(r: &Rules) -> Vec<String> {
    content()
        .resources
        .iter()
        .filter(|res| r.p.shipments.base_values.contains_key(&res.id))
        .map(|res| res.id.clone())
        .collect()
}

/// One pad per Launch Pad owned: new pads start with No cargo (the player
/// picks the good); selling drops the last pad (and its cargo).
pub fn sync_pads(g: &mut GameState) {
    let n = g.owned(LAUNCH_PAD) as usize;
    g.run.pads.truncate(n);
    while g.run.pads.len() < n {
        g.run.pads.push(Pad { good: None, paused: false, cargo: Fx::ZERO, cooldown: 0 });
    }
}

/// The good pad `i` carries, `None` for No cargo.
pub fn pad_good(g: &GameState, i: usize) -> Option<&str> {
    g.run.pads[i].good.as_deref()
}

/// A pad runs if it is among the first working Launch Pads (active, upkeep paid).
pub fn pad_active(g: &GameState, i: usize) -> bool {
    i < g.working(LAUNCH_PAD) as usize
}

/// Pad `i` is switched on, and idle because its Launch Pad's upkeep went unpaid.
pub fn pad_unpaid(g: &GameState, i: usize) -> bool {
    i < g.active(LAUNCH_PAD) as usize && !pad_active(g, i)
}

/// A pad's cargo when full: `pad_cargo_capacity` × `pad_capacity_mult` (the talents').
pub fn pad_capacity(r: &Rules, g: &GameState) -> Fx {
    r.p.shipments.pad_cargo_capacity * modifier(r, g, "pad_capacity_mult")
}

/// Cargo one Load places (513: one Load's in all, not each pad's), and each Mass Driver
/// segment's a day: the research value if bought, else the config's, times
/// `cargo_capacity_mult`, rounded down to whole units last (651, Matt).
pub fn load_amount(r: &Rules, g: &GameState) -> Fx {
    load_exact(r, g).floor_whole()
}

/// [`load_amount`] before it is rounded down.
pub fn load_exact(r: &Rules, g: &GameState) -> Fx {
    load_base(r, g).0 * modifier(r, g, "cargo_capacity_mult")
}

/// [`load_amount`] before its multipliers, and the research that set it, if one did.
pub fn load_base(r: &Rules, g: &GameState) -> (Fx, Option<&'static crate::content::Research>) {
    let mut out = (r.p.shipments.load_per_execution, None);
    for x in content().research.iter().filter(|x| super::research::owned(g, x)) {
        for effect in x.effects() {
            if let ResearchEffect::LoadPerExecution { value } = effect {
                out = (*value, Some(x));
            }
        }
    }
    out
}

/// Load Pads (513, Matt): one Load places [`load_amount`] of cargo in all. It goes to the
/// highest-priority good's pads first (the loading priority), within a good the fullest pad
/// that isn't full first, ties in pad order; what doesn't fit there, or whose good has run
/// out, goes on to the next pad. Cargo is whole units (651, Matt): a good's fraction stays in its
/// stockpile. Only active, unpaused pads with a good, not returning, load.
/// `work`: just one good's pads (`load pads <good>`), and what stays of each good (`above`).
pub fn load(r: &Rules, g: &mut GameState, work: PadWork) {
    let mut left = load_amount(r, g);
    let cap = pad_capacity(r, g);
    let rank =
        |good: Option<&str>| g.run.loading_priority.iter().position(|x| Some(x.as_str()) == good).unwrap_or(usize::MAX);
    let mut order: Vec<usize> = (0..g.run.pads.len()).filter(|&i| on(g, i, work.good)).collect();
    order.sort_by_key(|&i| (rank(pad_good(g, i)), std::cmp::Reverse(g.run.pads[i].cargo), i));
    for i in order {
        let take = load_take(r, g, i, left, cap, work.above);
        if take > Fx::ZERO {
            left -= take;
            let good = pad_good(g, i).expect("only a pad with a good loads").to_string();
            *g.run.resources.get_mut(&good).expect("content good") -= take;
            g.track("pads", &good, Fx::ZERO, take);
            g.run.pads[i].cargo += take;
        }
    }
}

/// What a pad command's line narrows its run to: `good`, that good's pads alone (393); `above`, a
/// `load pads` line's reserve (561). Neither: every pad and the whole stock.
#[derive(Debug, Clone, Copy, Default)]
pub struct PadWork<'a> {
    pub good: Option<&'a str>,
    pub above: Option<&'a Above>,
}

/// The most of a percent reserve counted: past any stock, so a variable of any size fits.
const PERCENT_MOST: u32 = 1_000_000;

/// (561) What a `load pads ... above` line leaves of `good`: its number, or that percent of the
/// good's storage now. A good with no cap has no percent, so all of it stays.
pub fn reserve(r: &Rules, g: &GameState, good: &str, above: &Above) -> Fx {
    let whole = |x: &UpTo| match x {
        UpTo::N(n) => *n,
        UpTo::Var(v) => super::programs::variables::count(g, v),
    };
    match above {
        Above::N(x) => Fx::from_int(i64::from(whole(x))),
        Above::Percent(x) => match super::economy::cap(r, g, good) {
            Some(cap) => cap.mul_div(Fx::from_int(i64::from(whole(x).min(PERCENT_MOST))), Fx::from_int(100)),
            None => g.amount(good),
        },
    }
}

/// Pad `i` is in use, whether or not its upkeep is paid: a good, unpaused, not returning.
fn in_use(g: &GameState, i: usize) -> bool {
    let p = &g.run.pads[i];
    p.good.is_some() && !p.paused && !returning(g, i)
}

/// Pad `i` has room for a Load: in use, active, not full.
fn has_room(g: &GameState, i: usize, cap: Fx) -> bool {
    in_use(g, i) && pad_active(g, i) && g.run.pads[i].cargo < cap
}

/// The whole units of `good` a Load may take: the stock, 561 over the line's reserve.
fn on_hand(r: &Rules, g: &GameState, good: &str, above: Option<&Above>) -> Fx {
    let kept = above.map_or(Fx::ZERO, |a| reserve(r, g, good, a));
    (g.amount(good) - kept).max(Fx::ZERO).floor_whole()
}

/// What pad `i` takes now of the `left` a Load still has (0 with no room, or out of the good).
/// `left` is rounded down too: a save from before 651 may hold a fraction aboard, and the pad it
/// tops up takes the rest of that unit.
fn load_take(r: &Rules, g: &GameState, i: usize, left: Fx, cap: Fx, above: Option<&Above>) -> Fx {
    let Some(good) = pad_good(g, i).filter(|_| has_room(g, i, cap)) else { return Fx::ZERO };
    left.floor_whole().min(on_hand(r, g, good, above)).min(cap - g.run.pads[i].cargo)
}

/// Whether Load would put anything aboard `work`'s pads now (a `load pads`
/// line with nothing to load is done).
pub fn would_load(r: &Rules, g: &GameState, work: PadWork) -> bool {
    let (per, cap) = (load_amount(r, g), pad_capacity(r, g));
    (0..g.run.pads.len()).any(|i| on(g, i, work.good) && load_take(r, g, i, per, cap, work.above) > Fx::ZERO)
}

/// (561) A `load pads ... above` line is at its reserve: a pad has room, and no good over its
/// reserve is left to put there. (With no such pad it waits for one, as a line without `above`.)
pub fn at_reserve(r: &Rules, g: &GameState, work: PadWork) -> bool {
    let cap = pad_capacity(r, g);
    work.above.is_some()
        && (0..g.run.pads.len()).any(|i| on(g, i, work.good) && has_room(g, i, cap))
        && !would_load(r, g, work)
}

/// (651, Matt) One of `work`'s pads idles only because its Launch Pad's upkeep went unpaid: paid, it
/// would take cargo now, or (`launch`) stand full on the pad.
pub fn held_by_upkeep(r: &Rules, g: &GameState, work: PadWork, launch: bool) -> bool {
    let (per, cap) = (load_amount(r, g), pad_capacity(r, g));
    (0..g.run.pads.len()).filter(|&i| on(g, i, work.good) && pad_unpaid(g, i) && in_use(g, i)).any(|i| {
        let full = g.run.pads[i].cargo >= cap;
        let stocked = || pad_good(g, i).is_some_and(|good| per.min(on_hand(r, g, good, work.above)) > Fx::ZERO);
        full == launch && (launch || stocked())
    })
}

/// Whether Launch Pads would launch any of `only`'s pads now (a `launch
/// pads` line with none is done).
pub fn would_launch(r: &Rules, g: &GameState, only: Option<&str>) -> bool {
    (0..g.run.pads.len()).any(|i| launches(r, g, i, only))
}

/// (561, #20569) What keeps `only`'s full pads from launching, the scarcer of a launch's
/// propellant and energy; `None` with no unpaused full pad waiting on either.
pub fn launch_short(r: &Rules, g: &GameState, only: Option<&str>) -> Option<Short> {
    let cap = pad_capacity(r, g);
    let waits = |i: usize| on(g, i, only) && pad_active(g, i) && in_use(g, i) && g.run.pads[i].cargo >= cap;
    if !(0..g.run.pads.len()).any(waits) {
        return None;
    }
    [(ENERGY, launch_energy(r, g), energy_on_hand(r, g)), (PROPELLANT, fuel(r, g), g.amount(PROPELLANT))]
        .into_iter()
        .filter(|&(_, need, had)| had < need)
        .min_by_key(|&(_, need, had)| had / need)
        .map(|(res, need, had)| Short { resource: res.to_string(), need, had, ran: Fx::ZERO })
}

/// Pad `i` launches under Launch Pads for `only`: its good, unpaused,
/// ready.
pub fn launches(r: &Rules, g: &GameState, i: usize, only: Option<&str>) -> bool {
    on(g, i, only) && !g.run.pads[i].paused && ready(r, g, i)
}

/// A pad can launch now: active, not returning, cargo aboard, fuel in stock and (405) the
/// launch's energy on hand (only a pad with a good holds cargo).
pub fn can_launch(r: &Rules, g: &GameState, i: usize) -> bool {
    let p = &g.run.pads[i];
    pad_active(g, i)
        && p.good.is_some()
        && p.cooldown == 0
        && p.cargo > Fx::ZERO
        && g.amount(PROPELLANT) >= fuel(r, g)
        && powered(r, g)
}

/// (405) Energy one pad launch draws: `energy_per_pad` × `launch_energy_mult` (513: Momentum
/// Tether), the full amount however little cargo is aboard.
pub fn launch_energy(r: &Rules, g: &GameState) -> Fx {
    r.p.shipments.energy_per_pad * modifier(r, g, "launch_energy_mult")
}

/// Days a pad is returning after a launch now: `launch_cooldown` × `pad_return_mult` (513:
/// Rapid Cycling), whole days, rounded down.
pub fn return_days(r: &Rules, g: &GameState) -> u32 {
    let days = Fx::from_int(i64::from(r.p.shipments.launch_cooldown)) * modifier(r, g, "pad_return_mult");
    u32::try_from(days.floor_int()).unwrap_or(0)
}

/// Energy one Mass Driver launch draws: `driver_energy` × `driver_energy_mult` (550: Rapid Cycling).
pub fn driver_energy(r: &Rules, g: &GameState) -> Fx {
    r.p.shipments.driver_energy * modifier(r, g, "driver_energy_mult")
}

/// (405) The energy on hand covers a pad launch's draw ([`energy_on_hand`]).
pub fn powered(r: &Rules, g: &GameState) -> bool {
    energy_on_hand(r, g) >= launch_energy(r, g)
}

/// Propellant one pad launch burns now: `fuel_per_pad` × `launch_fuel_mult` (271: Momentum
/// Tether).
pub fn fuel(r: &Rules, g: &GameState) -> Fx {
    r.p.shipments.fuel_per_pad * modifier(r, g, "launch_fuel_mult")
}

/// A pad is ready: full and able to launch now. The one rule behind Launch
/// Pads (unpaused pads: [`launches`]) and the view's Ready badge.
pub fn ready(r: &Rules, g: &GameState, i: usize) -> bool {
    g.run.pads[i].cargo >= pad_capacity(r, g) && can_launch(r, g, i)
}

/// Pad `i` carries `only` (`None`: every pad, No cargo included).
pub fn on(g: &GameState, i: usize, only: Option<&str>) -> bool {
    only.is_none_or(|good| pad_good(g, i) == Some(good))
}

/// Launch Pads: every active, unpaused, full pad that can launch does, in
/// pad order. With `only`, just that good's pads (`launch pads <good>`).
pub fn launch_full(r: &Rules, g: &mut GameState, only: Option<&str>) {
    for i in 0..g.run.pads.len() {
        if launches(r, g, i, only) {
            launch(r, g, i, true);
        }
    }
}

/// Pad `i` is idle: no cargo aboard and not returning (a No-cargo pad not
/// returning always is; 403: an empty pad waiting out its return is not idle).
/// The `idle pads` reading counts them.
pub fn idle(g: &GameState, i: usize) -> bool {
    g.run.pads[i].cargo == Fx::ZERO && !returning(g, i)
}

/// Pad `i` is returning (403): its [`return_days`] after a launch, when it neither
/// loads nor launches. The `returning pads` reading counts these.
pub fn returning(g: &GameState, i: usize) -> bool {
    g.run.pads[i].cooldown > 0
}

/// Pads carrying `good` now.
pub fn pads_on(g: &GameState, good: &str) -> u32 {
    (0..g.run.pads.len()).filter(|&i| on(g, i, Some(good))).count() as u32
}

/// Every pad, in the order a `set pads` line switches them (468): No cargo first, then empty, then
/// returning, then loaded, least cargo first, ties in pad order.
fn switch_order(g: &GameState) -> Vec<usize> {
    let mut order: Vec<usize> = (0..g.run.pads.len()).collect();
    // `false` sorts first, and the sort is stable: ties stay in pad order.
    order.sort_by_key(|&i| {
        let p = &g.run.pads[i];
        let set = p.good.is_some();
        (set, set && !idle(g, i), set && !returning(g, i), p.cargo)
    });
    order
}

/// (569) How `set pads all N` splits the pads: in rounds, one pad to each good a pad may take now
/// ([`allowed`]), in the loading priority's order, until every good has `n` or the pads run out.
/// Goods with none are left out.
pub fn pad_split(g: &GameState, n: u32) -> Vec<(String, u32)> {
    let mut goods: Vec<(String, u32)> =
        g.run.loading_priority.iter().filter(|x| allowed(g, x)).map(|x| (x.clone(), 0)).collect();
    let mut left = g.run.pads.len();
    'rounds: for _ in 0..n {
        for (_, count) in &mut goods {
            if left == 0 {
                break 'rounds;
            }
            left -= 1;
            *count += 1;
        }
        if goods.is_empty() {
            break;
        }
    }
    goods.retain(|(_, count)| *count > 0);
    goods
}

/// (569) What `set pads <good> N`, or with no good `set pads all N` ([`pad_split`]), would switch
/// now: each pad and its new good (`None`: No cargo). Too few on a good: others go to it, in
/// [`switch_order`]; too many: the extras to No cargo, in the same order. A good the active quest
/// doesn't allow gets no more. Empty: the line has nothing to do, its goal met.
pub fn pad_switches(g: &GameState, good: Option<&str>, n: u32) -> Vec<(usize, Option<String>)> {
    let order = switch_order(g);
    if let Some(good) = good {
        let have = pads_on(g, good);
        let others = order.iter().filter(|&&i| on(g, i, Some(good)) == (have > n));
        return if have > n {
            others.take((have - n) as usize).map(|&i| (i, None)).collect()
        } else if allowed(g, good) {
            others.take((n - have) as usize).map(|&i| (i, Some(good.to_string()))).collect()
        } else {
            Vec::new()
        };
    }
    let split = pad_split(g, n);
    // Pads past their good's share, which must switch anyway, go to the goods short of theirs
    // first, then the No-cargo ones: the fewest pads switch.
    let mut seen: BTreeMap<&str, u32> = BTreeMap::new();
    let mut extra = Vec::new();
    let mut bare = Vec::new();
    for i in order {
        let Some(good) = pad_good(g, i) else {
            bare.push(i);
            continue;
        };
        let share = split.iter().find(|(x, _)| x == good).map_or(0, |(_, k)| *k);
        let past = seen.entry(good).or_insert(0);
        if *past < pads_on(g, good).saturating_sub(share) {
            *past += 1;
            extra.push(i);
        }
    }
    let must = extra.len();
    let mut short = split
        .iter()
        .flat_map(|(good, share)| std::iter::repeat_n(good.clone(), share.saturating_sub(pads_on(g, good)) as usize));
    extra
        .into_iter()
        .chain(bare)
        .enumerate()
        .map(|(k, i)| (k, i, short.next()))
        .filter(|(k, _, good)| *k < must || good.is_some())
        .map(|(_, i, good)| (i, good))
        .collect()
}

/// `set pads <good> N` or, with no good, `set pads all N` (569): makes [`pad_switches`]' switches,
/// each as by hand ([`set_pad_good`]: cargo back to its stockpile, the return timer and the pause
/// kept). `false`: no pad had to change.
pub fn point_pads(r: &Rules, g: &mut GameState, good: Option<&str>, n: u32) -> bool {
    let switches = pad_switches(g, good, n);
    for (i, to) in &switches {
        set_pad_good(r, g, *i as u32, to.as_deref()).expect("a traded good the quest allows, or No cargo");
    }
    !switches.is_empty()
}

/// (569) Why fewer than `n` pads carry `good` once its `set pads` line has done what it can, as the
/// player reads it; `None` with `n` on it.
pub fn pads_short(g: &GameState, good: &str, n: u32) -> Option<Said> {
    if pads_on(g, good) >= n {
        return None;
    }
    if !allowed(g, good) {
        return Some(say("line.pads_not_allowed", [("resource", resource(good))]));
    }
    let n = ("n", whole(n));
    Some(match g.run.pads.len() {
        0 => say("line.pads_none", [n]),
        1 => say("line.pads_one", [n]),
        have => say("line.pads_short", [("have", whole(have as i64)), n]),
    })
}

/// The credits a pad's cargo fetches now.
pub fn payout(r: &Rules, g: &GameState, i: usize) -> Fx {
    let Some(good) = pad_good(g, i) else { return Fx::ZERO };
    let cargo = g.run.pads[i].cargo;
    if cargo >= pad_capacity(r, g) {
        full_pay(r, g, good, cargo)
    } else {
        pay(r, g, good, cargo)
    }
}

/// `good`'s demand as a launch reads it: the market's, × completed projects' `demand_mult`
/// for it (271: the Fusion Accord's Helium-3), past the demand ceiling.
pub fn demand_at_launch(g: &GameState, good: &str) -> Fx {
    market_demand(g, good) * super::projects::demand_mult(g, good)
}

/// `good`'s demand on its market now, its speculators counted.
fn market_demand(g: &GameState, good: &str) -> Fx {
    g.run.markets.get(good).map_or(Fx::ZERO, |m| m.demand)
}

/// What `cargo` of `good` fetches launched now: `base value × demand at launch × cargo ×
/// shipment_credit_mult` (a pad's launch and the Mass Driver's alike), the same in every act
/// (489, Matt). What is paid is this × `income::credit_factor`.
pub fn pay(r: &Rules, g: &GameState, good: &str, cargo: Fx) -> Fx {
    pay_at(r, g, good, cargo, demand_at_launch(g, good))
}

/// What a full launch of `cargo` fetches now ([`pay`]): the run's first, once Big Launch is
/// done, sells at [`top_demand`] whatever the market's (513, Matt), the Fusion Accord's
/// multiplier still on top.
pub fn full_pay(r: &Rules, g: &GameState, good: &str, cargo: Fx) -> Fx {
    match top_demand(g) {
        Some(top) => pay_at(r, g, good, cargo, top * super::projects::demand_mult(g, good)),
        None => pay(r, g, good, cargo),
    }
}

/// The demand the run's first full launch sells at (Big Launch's reward) while it is still to
/// come (`run.top_price`); none otherwise.
pub fn top_demand(g: &GameState) -> Option<Fx> {
    super::events::first_full_launch().filter(|_| g.run.top_price).map(|(_, demand)| demand)
}

/// The label (`demand::TIERS`) of the demand a launch of `good` sells at now: the market's, or a
/// full one's [`top_demand`] (`whole`). The color of its pay (644).
pub fn sale_tier(r: &Rules, g: &GameState, good: &str, whole: bool) -> &'static str {
    let demand = top_demand(g).filter(|_| whole).unwrap_or_else(|| market_demand(g, good));
    super::demand::TIERS[super::demand::tier(r, demand)]
}

fn pay_at(r: &Rules, g: &GameState, good: &str, cargo: Fx, demand: Fx) -> Fx {
    let base = r.p.shipments.base_values.get(good).copied().unwrap_or(Fx::ZERO);
    base * demand * cargo * modifier(r, g, "shipment_credit_mult")
}

/// Launches pad `i` (checked by the caller): burns fuel, draws its energy (405), pays `base
/// value × demand × cargo × shipment_credit_mult`, lowers the good's demand level and starts its
/// return timer (403). A full pad's also eases boredom ([`ease_boredom`]). `running`: a day is being
/// played (a program's launch), not a launch by hand between days.
pub fn launch(r: &Rules, g: &mut GameState, i: usize, running: bool) {
    let fuel = fuel(r, g);
    g.consume("launch", PROPELLANT, fuel);
    g.consume("launch", ENERGY, launch_energy(r, g));
    let good = pad_good(g, i).expect("a pad with cargo has a good").to_string();
    let cargo = g.run.pads[i].cargo;
    let cap = pad_capacity(r, g);
    let back = return_days(r, g);
    let p = &mut g.run.pads[i];
    p.cargo = Fx::ZERO;
    p.cooldown = back;
    record_launch(r, g, "launch", &good, cargo, cap, running);
    if cargo >= cap {
        ease_boredom(g);
    }
}

/// The boredom source of [`ease_boredom`].
pub const FULL_LAUNCH_SOURCE: &str = "full_launch";

/// (497) A full pad's launch, a program's or by hand, takes the talents'
/// `pad_launch_boredom_cut` off boredom: flat, no ideology or Dream multiplier, never below
/// zero.
fn ease_boredom(g: &mut GameState) {
    g.relieve_boredom(FULL_LAUNCH_SOURCE, super::cortex::bonus(g, "pad_launch_boredom_cut"));
}

/// A launch's pay and its marks, a pad's or the Mass Driver's (`src`, the credits' flow
/// source; 513, Matt: a Mass Driver launch is a launch wherever a rule says one): pays [`pay`], or
/// [`full_pay`] when full, which uses `run.top_price` up (into `produce`, which applies the credit factor), counts a shipment for the run and (270) the timeline, weighted by
/// how full it was against `cap` (at most 1), raises the run's bests, lowers the good's demand level and
/// checks the shipment achievements. Every mark reads the credits paid: the pay times the
/// credit factor (the credit record, Fringe Dividends; 297), taken before they land.
fn record_launch(r: &Rules, g: &mut GameState, src: &str, good: &str, cargo: Fx, cap: Fx, running: bool) {
    let whole = cargo >= cap;
    let pay = if whole { full_pay(r, g, good, cargo) } else { pay(r, g, good, cargo) };
    let paid = pay * super::income::credit_factor(r, g);
    let demand = market_demand(g, good);
    let top = top_demand(g).filter(|_| whole);
    let tier = sale_tier(r, g, good, whole);
    if whole {
        g.run.top_price = false;
        g.run.stats.best_demand = g.run.stats.best_demand.max(top.unwrap_or(demand));
    }
    super::income::produce(r, g, src, CREDITS, pay);
    g.run.stats.shipments += 1;
    let full = if cap > Fx::ZERO { (cargo / cap).min(Fx::ONE) } else { Fx::ONE };
    // 363: a `quest_launches` quest (Feed the Shipyards) counts only the launches made while open.
    let quest = super::events::active_quest(g)
        .is_some_and(|e| matches!(e.condition, crate::content::Condition::QuestLaunches { .. }));
    if let Some(t) = g.saga.timeline.as_mut() {
        t.launches = t.launches.saturating_add(full);
        if quest {
            t.quest_launches = t.quest_launches.saturating_add(full);
        }
    }
    g.run.stats.best_launch = g.run.stats.best_launch.max(paid);
    g.run.stats.trade_credits = g.run.stats.trade_credits.saturating_add(paid);
    g.run.stats.year_pay = g.run.stats.year_pay.saturating_add(paid);
    // 310's read: what the speculators took off this launch (its pay with none on the market,
    // less what it paid; the demand multipliers cancel). Nothing off one sold at `top_demand`.
    let clean = g.run.markets.get(good).map_or(Fx::ZERO, |m| super::demand::without_speculators(r, m));
    if top.is_none() && demand > Fx::ZERO && clean > demand {
        let take = (paid * clean / demand - paid).max(Fx::ZERO);
        g.run.stats.speculator_take = g.run.stats.speculator_take.saturating_add(take);
        g.run.stats.year_take = g.run.stats.year_take.saturating_add(take);
    }
    let best = crate::state::slot(&mut g.run.stats.best_cargo, good);
    *best = (*best).max(cargo);
    let sent = crate::state::slot(&mut g.run.stats.shipped, good);
    *sent = sent.saturating_add(cargo);
    let today = crate::state::slot(&mut g.run.today.shipped, good);
    *today = today.saturating_add(cargo);
    if whole && src != MASS_DRIVER {
        *crate::state::slot(&mut g.run.stats.full_pads, good) += 1;
    }
    if src == MASS_DRIVER {
        g.run.stats.driver_cargo = g.run.stats.driver_cargo.saturating_add(cargo);
    }
    g.activity_sold("shipment", good, Some(paid), Some(cargo), Some(tier));
    super::demand::on_launch(r, g, good, paid);
    super::achievements::on_shipment(r, g, good, paid, running);
}

/// The good the Mass Driver loads and launches: its good, none while the player has it on No
/// cargo (513), whatever is still aboard.
pub fn driver_good(g: &GameState) -> Option<&str> {
    g.run.driver.good.as_deref().filter(|_| !g.run.driver.stopped)
}

/// The energy a launch can draw (the Mass Driver's pulse; 405, a pad's): on hand, but no more
/// than the energy cap holds (the day's production past the cap is cut at the clamp), so the
/// pulse needs storage for it and the view's reading after the day agrees with the launch.
pub fn energy_on_hand(r: &Rules, g: &GameState) -> Fx {
    let e = g.amount(ENERGY);
    super::economy::cap(r, g, ENERGY).map_or(e, |c| e.min(c))
}

/// Cargo the Mass Driver loads a day now: one free Load ([`load_amount`]) for each working
/// segment (513, Matt).
pub fn driver_per_day(r: &Rules, g: &GameState) -> Fx {
    load_amount(r, g).mul_int(i64::from(g.working(MASS_DRIVER)))
}

/// (398) The Mass Driver's cargo is full (`driver_capacity`): it launches once the energy on
/// hand covers its pulse.
pub fn driver_ready(r: &Rules, g: &GameState) -> bool {
    g.run.driver.cargo >= r.p.shipments.driver_capacity
}

/// The Mass Driver's day (271; after the buildings' day, so today's energy is in): with a
/// good and a segment working, it loads [`driver_per_day`] from the good's stockpile, whole units
/// only (651), up to `driver_capacity`; once full ([`driver_ready`]), it launches if the energy on hand covers its pulse
/// ([`driver_energy`]), paying as a pad launch does (a full launch for the timeline's count).
/// No pad, no processor, no propellant, no return wait. On No cargo ([`driver_good`]) it does
/// neither and keeps what is aboard.
pub fn driver_day(r: &Rules, g: &mut GameState) {
    let Some(good) = driver_good(g).map(str::to_string) else { return };
    if g.working(MASS_DRIVER) == 0 {
        return;
    }
    let cap = r.p.shipments.driver_capacity;
    let take = driver_per_day(r, g).min(on_hand(r, g, &good, None)).min(cap - g.run.driver.cargo).max(Fx::ZERO);
    if take > Fx::ZERO {
        g.consume(MASS_DRIVER, &good, take);
        g.run.driver.cargo += take;
    }
    let pulse = driver_energy(r, g);
    if driver_ready(r, g) && energy_on_hand(r, g) >= pulse {
        g.consume(MASS_DRIVER, ENERGY, pulse);
        let cargo = std::mem::take(&mut g.run.driver.cargo);
        record_launch(r, g, MASS_DRIVER, &good, cargo, cap, true);
    }
}

/// Sets the good the Mass Driver carries (`None`: No cargo, which stops it and keeps what is
/// aboard, 513): refused without a Mass Driver segment owned, for a good that isn't tradeable
/// or that the active quest holds pads off. Given the good it holds, it starts again; given
/// another, its cargo returns to the old good's stockpile, past the cap if need be (as a pad's).
pub fn set_driver_good(r: &Rules, g: &mut GameState, good: Option<&str>) -> Result<(), String> {
    if g.owned(MASS_DRIVER) == 0 {
        return Err("set mass driver good: no Mass Driver built".into());
    }
    if let Some(good) = good {
        if !r.p.shipments.base_values.contains_key(good) {
            return Err(format!("set mass driver good: {good:?} is not a tradeable good"));
        }
        if !allowed(g, good) {
            return Err(format!("set mass driver good: the active quest holds launches off {good:?}"));
        }
    }
    let Some(good) = good else {
        // The good stays known while its cargo is aboard.
        let d = &mut g.run.driver;
        d.stopped = d.cargo > Fx::ZERO;
        if !d.stopped {
            d.good = None;
        }
        return Ok(());
    };
    g.run.driver.stopped = false;
    if g.run.driver.good.as_deref() == Some(good) {
        return Ok(());
    }
    unload_driver(g);
    g.run.driver.good = Some(good.to_string());
    Ok(())
}

/// The cargo aboard the Mass Driver goes back to its good's stockpile, past the cap if need be.
fn unload_driver(g: &mut GameState) {
    let Some(good) = g.run.driver.good.clone() else { return };
    let cargo = std::mem::take(&mut g.run.driver.cargo);
    if cargo > Fx::ZERO {
        g.add(&good, cargo);
        g.track(MASS_DRIVER, &good, cargo, Fx::ZERO);
    }
}

/// The last Mass Driver segment sold (290): the cargo aboard returns to its good's stockpile,
/// as a change of good does.
pub fn driver_sold(g: &mut GameState) {
    if g.owned(MASS_DRIVER) > 0 {
        return;
    }
    unload_driver(g);
    // On No cargo with nothing aboard: no good.
    if std::mem::take(&mut g.run.driver.stopped) {
        g.run.driver.good = None;
    }
}

/// A player's manual launch: works on a paused pad, needs only some cargo.
pub fn launch_action(r: &Rules, g: &mut GameState, pad: u32) -> Result<(), String> {
    let i = pad as usize;
    if i >= g.run.pads.len() {
        return Err(format!("launch: no pad {}", pad + 1));
    }
    if !can_launch(r, g, i) {
        return Err(format!(
            "launch: pad {} can't launch (inactive, returning, empty, no fuel, or short of energy)",
            pad + 1
        ));
    }
    launch(r, g, i, false);
    Ok(())
}

/// Sets the good a pad carries (`None`: No cargo). A loaded pad switching
/// goods returns all its cargo to the stockpile, past its cap if need be (267: an
/// unload is a one-off transfer).
pub fn set_pad_good(r: &Rules, g: &mut GameState, pad: u32, good: Option<&str>) -> Result<(), String> {
    if let Some(good) = good.filter(|x| !r.p.shipments.base_values.contains_key(*x)) {
        return Err(format!("pad {}: {good:?} is not a tradeable good", pad + 1));
    }
    if let Some(good) = good.filter(|x| !allowed(g, x)) {
        return Err(format!("pad {}: {good:?} can't be picked during this quest", pad + 1));
    }
    let p = g.run.pads.get_mut(pad as usize).ok_or_else(|| format!("pad {}: no such pad", pad + 1))?;
    if p.good.as_deref() == good {
        return Ok(());
    }
    let old = p.good.clone();
    let back = switch_returns(g, pad as usize);
    let p = &mut g.run.pads[pad as usize];
    p.good = good.map(str::to_string);
    p.cargo = Fx::ZERO;
    // A No-cargo pad holds no cargo: nothing to return.
    if let Some(old) = old {
        g.add(&old, back);
        g.track("pads", &old, back, Fx::ZERO);
    }
    Ok(())
}

/// How much of pad `i`'s cargo a switch to another good returns to the
/// stockpile: all of it, past the stockpile's cap if need be (267).
pub fn switch_returns(g: &GameState, i: usize) -> Fx {
    let p = &g.run.pads[i];
    if p.good.is_none() {
        return Fx::ZERO;
    }
    p.cargo
}

pub fn set_pad_paused(g: &mut GameState, pad: u32, paused: bool) -> Result<(), String> {
    let p = g.run.pads.get_mut(pad as usize).ok_or_else(|| format!("pad {}: no such pad", pad + 1))?;
    p.paused = paused;
    Ok(())
}

/// Sets the loading priority: every tradeable good once.
pub fn set_loading_priority(r: &Rules, g: &mut GameState, order: &[String]) -> Result<(), String> {
    let mut sorted = order.to_vec();
    sorted.sort();
    let mut want = goods(r);
    want.sort();
    if sorted != want {
        return Err(format!("loading priority: list each tradeable good once ({})", want.join(", ")));
    }
    g.run.loading_priority = order.to_vec();
    Ok(())
}

/// `prioritize <good>[, <good>...]` (560): the named goods first in the loading priority, in the
/// order written (one named again keeps its first place), the rest behind them in the order they
/// had. `false`: already so (done).
pub fn prioritize(g: &mut GameState, target: &str) -> bool {
    let now = &g.run.loading_priority;
    let mut order: Vec<String> = Vec::with_capacity(now.len());
    for good in
        crate::state::target_names(target).filter(|x| now.iter().any(|n| n == x)).chain(now.iter().map(String::as_str))
    {
        if !order.iter().any(|x| x == good) {
            order.push(good.to_string());
        }
    }
    let moved = order != *now;
    g.run.loading_priority = order;
    moved
}

/// Each day, returning pads' timers run down.
pub fn tick(g: &mut GameState) {
    for p in &mut g.run.pads {
        p.cooldown = p.cooldown.saturating_sub(1);
    }
}
