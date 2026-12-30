//! **economy**: resources, storage caps, the buildings' multi-pass daily resolution with
//! partial production and stall tracking, and the end-of-tick clamp
//! (docs/rules/economy.md). Buying, pricing, selling and switching off buildings, and land:
//! `economy/buildings.rs` (docs/rules/buildings.md), re-exported here.

use std::collections::BTreeMap;

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::{content, Amounts, Building, BuildingEffect, RateOn, Requirement, ResearchEffect};
use crate::fx::Fx;
use crate::modifiers::{modifier, Memo, Source};
use crate::rules::Rules;
use crate::state::{Flow, GameState, Holding, Short, Stall};

mod buildings;
pub use buildings::*;

pub const ENERGY: &str = "energy";
pub const CREDITS: &str = "credits";
pub const LAND: &str = "land";
pub const PROCESSORS: &str = "processors";
pub const BOREDOM: &str = "boredom";
pub const SCIENCE: &str = "science";

pub static DEF: ModuleDef = ModuleDef {
    id: "economy",
    variants: &[VariantDef {
        name: "arc1",
        params: &[
            param(
                "starting_resources",
                K::FxMap,
                Some(("0", "1000000000")),
                "resources at the start of every run, by id",
            ),
            param(
                "starting_buildings",
                K::IntMap,
                Some(("0", "1000")),
                "buildings owned (and active) at the start of every run",
            ),
            param("land_base_cost", K::Fx, Some(("0", "1000000000")), "credits for the first land purchase"),
            param(
                "land_cost_scaling",
                K::Fx,
                Some(("1", "10")),
                "each land purchase multiplies the next one's price by this",
            ),
            param(
                "building_growth_floor",
                K::Fx,
                Some(("1", "10")),
                "Research's flat growth cuts (Modular Construction) apply to buildings whose cost_scaling is above this, and never take one below it",
            ),
            param("land_per_purchase", K::Fx, Some(("0", "1000000")), "land gained per purchase"),
            param(
                "upkeep_epsilon",
                K::Fx,
                Some(("0", "1")),
                "a building pays full upkeep if short by no more than this",
            ),
            param(
                "flow_average_days",
                K::Int,
                Some(("1", "1000")),
                "days in the resource breakdown's rolling average (display only)",
            ),
            param(
                "sell_refund_share",
                K::Fx,
                Some(("0", "1")),
                "share of a type's average price paid that selling a bought copy refunds",
            ),
            param(
                "days_per_year",
                K::Int,
                Some(("1", "100000")),
                "days in a player-facing year (dates; boredom's yearly escalation)",
            ),
        ],
        rng: &[],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub starting_resources: BTreeMap<String, Fx>,
    pub starting_buildings: BTreeMap<String, u32>,
    pub land_base_cost: Fx,
    pub land_cost_scaling: Fx,
    pub building_growth_floor: Fx,
    pub land_per_purchase: Fx,
    pub upkeep_epsilon: Fx,
    pub flow_average_days: i64,
    pub sell_refund_share: Fx,
    pub days_per_year: i64,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        let c = content();
        let starting_resources = mc.fx_map("starting_resources");
        let starting_buildings: BTreeMap<String, u32> = mc
            .int_map("starting_buildings")
            .into_iter()
            .map(|(k, v)| (k, u32::try_from(v).expect("range-checked")))
            .collect();
        let mut bad: Vec<String> = starting_resources
            .keys()
            .filter(|r| c.resource(r).is_none())
            .map(|r| format!("modules.economy.params.starting_resources.{r}: unknown resource"))
            .collect();
        bad.extend(
            starting_buildings
                .keys()
                .filter(|b| c.building(b).is_none())
                .map(|b| format!("modules.economy.params.starting_buildings.{b}: unknown building")),
        );
        if !bad.is_empty() {
            return Err(format!("config: {}", bad.join("; ")));
        }
        Ok(Params {
            starting_resources,
            starting_buildings,
            land_base_cost: mc.fx("land_base_cost"),
            land_cost_scaling: mc.fx("land_cost_scaling"),
            building_growth_floor: mc.fx("building_growth_floor"),
            land_per_purchase: mc.fx("land_per_purchase"),
            upkeep_epsilon: mc.fx("upkeep_epsilon"),
            flow_average_days: mc.int("flow_average_days"),
            sell_refund_share: mc.fx("sell_refund_share"),
            days_per_year: mc.int("days_per_year"),
        })
    }
}

/// Whether making `products` would put any capped one over its cap (held +
/// output > cap): a command so is skipped (commands.md).
pub fn would_overflow(r: &Rules, g: &GameState, products: &Amounts) -> bool {
    overflow(r, g, products).is_some()
}

/// (581) The first of `products` that would go over its cap so, how much of it would be made and how much
/// there is room for.
pub fn overflow<'a>(r: &Rules, g: &GameState, products: &'a Amounts) -> Option<(&'a str, Fx, Fx)> {
    products.iter().filter(|(_, &v)| v > Fx::ZERO).find_map(|(res, &v)| {
        let (cap, held) = (cap(r, g, res)?, g.amount(res));
        (held.saturating_add(v) > cap).then(|| (res.as_str(), v, (cap - held).max(Fx::ZERO)))
    })
}

/// (513) Whether some capped one of `products` is at or over its cap: no room for any of it.
pub fn full(r: &Rules, g: &GameState, products: &Amounts) -> bool {
    products.iter().any(|(res, &v)| v > Fx::ZERO && cap(r, g, res).is_some_and(|c| g.amount(res) >= c))
}

/// The fraction of `needs` the stock covers, at most 1: the scarcest input's (a
/// building's partial run; a command below 1 fails).
pub fn input_fraction(g: &GameState, needs: &Amounts) -> Fx {
    let mut frac = Fx::ONE;
    for (res, &need) in needs {
        if need > Fx::ZERO {
            frac = frac.min(g.amount(res).max(Fx::ZERO) / need);
        }
    }
    frac
}

/// Notes the demand a run of `needs` at `paid` (0 to 1) leaves unmet, for the
/// day's rate (`Run.day_net`): on each input held short of its full need, the need less
/// what is paid. An input held in full but left unused (another input ran
/// short) is no shortage of it and counts nothing. Call before paying.
pub fn note_unmet(g: &mut GameState, needs: &Amounts, paid: Fx) {
    for (res, &need) in needs {
        if need > Fx::ZERO && g.amount(res) < need {
            let left = need - need * paid;
            if left > Fx::ZERO {
                let u = g.run.today.unmet.entry(res.clone()).or_insert(Fx::ZERO);
                *u = u.saturating_add(left);
            }
        }
    }
}

/// The input that limits a run of `needs` to `ran` (its first scarcest, in id
/// order), for the breakdown's shortfalls.
pub fn scarcest(g: &GameState, needs: &Amounts, ran: Fx) -> Option<Short> {
    let mut best: Option<(Fx, Short)> = None;
    for (res, &need) in needs {
        if need > Fx::ZERO {
            let had = g.amount(res).max(Fx::ZERO);
            let f = had / need;
            if f < Fx::ONE && best.as_ref().is_none_or(|(b, _)| f < *b) {
                best = Some((f, Short { resource: res.clone(), need, had, ran }));
            }
        }
    }
    best.map(|(_, s)| s)
}

/// The Resources panel shows `res`: from the start, once a building making it is
/// or was owned, a command making it was ever used, or while some is held.
pub fn shown(g: &GameState, res: &crate::content::Resource) -> bool {
    let c = content();
    res.always_visible
        || c.buildings.iter().any(|b| {
            b.produces.contains_key(&res.id) && (g.owned(&b.id) > 0 || g.career.owned_buildings.contains(&b.id))
        })
        || c.commands.iter().any(|cmd| cmd.produces.contains_key(&res.id) && g.career.used_commands.contains(&cmd.id))
        || g.amount(&res.id) > Fx::ZERO
}

/// `resource`'s storage cap now: its base plus every working (active, upkeep-paid)
/// building's `store` effect, times `storage_cap_mult` for everything but energy.
/// Boredom's is the boredom module's (none in Act 1, 288). `None` is uncapped.
pub fn cap(r: &Rules, g: &GameState, resource: &str) -> Option<Fx> {
    cap_in(&mut Memo::new(r, g), resource)
}

/// [`cap`] through a state's remembered modifiers.
fn cap_in(m: &mut Memo, resource: &str) -> Option<Fx> {
    let (r, g) = (m.r, m.g);
    cap_with(r, g, resource, || m.get(STORAGE_CAP_MULT))
}

/// [`cap`], `storage` giving `storage_cap_mult` when a scaled cap needs it.
fn cap_with(r: &Rules, g: &GameState, resource: &str, storage: impl FnOnce() -> Fx) -> Option<Fx> {
    if resource == BOREDOM {
        return super::boredom::cap(r, g);
    }
    let base = content().resource(resource)?.cap?;
    let cap = base + stored(g, resource);
    Some(if cap_scales(resource) { cap * storage() } else { cap })
}

/// What `resource`'s cap leaves room for now (never below 0; a stock may sit over its
/// cap), `None` uncapped: a sell refund adds only this far (267).
pub fn room(r: &Rules, g: &GameState, resource: &str) -> Option<Fx> {
    cap(r, g, resource).map(|c| (c - g.amount(resource)).max(Fx::ZERO))
}

/// The resources whose part of `cost` exceeds their cap, in id order: a building or
/// research costing one is refused even if the stock covers it, so storage comes first
/// (267; projects are exempt, Matt: their daily drain is paced by the caps already).
pub fn over_cap(r: &Rules, g: &GameState, cost: &Amounts) -> Vec<String> {
    // A price past `Fx`'s range (`Fx::MAX`) is never affordable, not a storage matter.
    cost.iter()
        .filter(|(res, &c)| c < Fx::MAX && cap(r, g, res).is_some_and(|cap| c > cap))
        .map(|(res, _)| res.clone())
        .collect()
}

/// The refusal message's tail for a cost over a cap: "costs more Titanium than storage holds".
pub fn over_cap_text(resources: &[String]) -> String {
    let names: Vec<&str> =
        resources.iter().map(|id| content().resource(id).map_or(id.as_str(), |x| x.name.as_str())).collect();
    format!("costs more {} than storage holds", names.join(" and "))
}

/// The modifier key scaling storage caps.
pub const STORAGE_CAP_MULT: &str = "storage_cap_mult";

/// Whether `resource`'s cap scales with `storage_cap_mult`: every one but energy's
/// (boredom's cap is the boredom module's own).
pub fn cap_scales(resource: &str) -> bool {
    resource != ENERGY
}

/// The sum of working buildings' `store` effects on `resource`.
pub fn stored(g: &GameState, resource: &str) -> Fx {
    // Each resource's `store` effects (building, amount) in content order, found once
    // (305: every cap asks, many times a day).
    type Stores = BTreeMap<&'static str, Vec<(&'static str, Fx)>>;
    static INDEX: std::sync::OnceLock<Stores> = std::sync::OnceLock::new();
    let ix = INDEX.get_or_init(|| {
        let mut ix = Stores::new();
        for b in &content().buildings {
            for e in &b.effects {
                if let BuildingEffect::Store { resource: res, amount } = e {
                    ix.entry(res.as_str()).or_default().push((b.id.as_str(), *amount));
                }
            }
        }
        ix
    });
    let mut total = Fx::ZERO;
    for &(b, amount) in ix.get(resource).map_or(&[][..], Vec::as_slice) {
        let n = g.working(b);
        if n > 0 {
            total += amount.mul_int(n as i64);
        }
    }
    total
}

/// The sum of every building's `grant` of `resource`, times `count(building)`
/// copies: working copies for the amount held, active ones for processor
/// assignment limits.
pub fn grants(resource: &str, count: impl Fn(&str) -> u32) -> Fx {
    let mut total = Fx::ZERO;
    for b in &content().buildings {
        for e in &b.effects {
            if let BuildingEffect::Grant { resource: r, amount } = e {
                if r == resource {
                    total += amount.mul_int(i64::from(count(&b.id)));
                }
            }
        }
    }
    total
}

/// After any change to buildings (or to how many the day's pass paid):
/// derived resources (processors) from working buildings' `grant` effects, launch pads matched to Launch Pads owned, and processor
/// assignments trimmed to the processors there are (last program first).
pub fn refresh(g: &mut GameState) {
    let mut granted: BTreeMap<String, Fx> = BTreeMap::new();
    for b in &content().buildings {
        for e in &b.effects {
            if let BuildingEffect::Grant { resource, .. } = e {
                granted.entry(resource.clone()).or_insert(Fx::ZERO);
            }
        }
    }
    for (res, v) in &mut granted {
        *v = grants(res, |id| g.working(id));
        if res == PROCESSORS {
            *v = v.saturating_add(super::programs::talent_processors(g));
        }
    }
    for (res, v) in granted {
        g.run.resources.insert(res, v);
    }
    super::shipments::sync_pads(g);
    super::programs::trim_processors(g);
}

/// The multiplier on `b`'s production now, through a state's remembered modifiers: its
/// output modifiers times its category's overclock.
fn output_factor_in<'a>(m: &mut Memo<'a>, b: &'a Building) -> Fx {
    let mut f = super::programs::overclock_factor(m.r, m.g, &b.category);
    for k in &b.output_modifiers {
        f = f * m.get(k);
    }
    f
}

/// The multiplier on every building's output of `resource`: its content row's
/// `output_modifiers` (266: the talents' gathering, Energy and Epiphany keys), ATLAS's
/// Lunar fracking on regolith (477), and its ideology axis's rank (515).
pub fn resource_factor(r: &Rules, g: &GameState, resource: &str) -> Fx {
    resource_factor_in(&mut Memo::new(r, g), resource)
}

/// [`resource_factor`] through a state's remembered modifiers.
fn resource_factor_in(m: &mut Memo, resource: &str) -> Fx {
    let Some(res) = content().resource(resource) else { return Fx::ONE };
    let atlas = super::atlas::output_factor(m.g, resource);
    let made = res.output_modifiers.iter().fold(atlas, |f, k| f * m.get(k));
    made * super::ideology::output_factor(m.r, m.g, resource)
}

/// `amount` of `resource` made by something other than a building (a completed project's
/// `produce_per_day`; 499, Matt: science made by a command, a talent or Scout Study, never what
/// a Buy command buys), times every multiplier a building making it takes: that
/// building's output factor (its modifiers and overclocks) and the resource's own. Every
/// building making such a resource has the same ones (`content/check.rs`); flat additions to a
/// building's rate and `building_scale`s are that building's alone.
pub fn as_produced(r: &Rules, g: &GameState, resource: &str, amount: Fx) -> Fx {
    let mut m = Memo::new(r, g);
    let maker = content().buildings.iter().find(|b| b.produces.contains_key(resource));
    let f = maker.map_or(Fx::ONE, |b| output_factor_in(&mut m, b));
    amount * f * resource_factor_in(&mut m, resource)
}

/// The modifier keys [`as_produced`] takes on `resource`, in its order: the maker's
/// `output_modifiers`, then the resource's own (for a view's math; its axis's rank comes last,
/// `ideology::output_factor`).
pub fn output_keys(resource: &str) -> Vec<&'static str> {
    let c = content();
    let maker = c.buildings.iter().find(|b| b.produces.contains_key(resource));
    let own = c.resource(resource).map(|x| &x.output_modifiers);
    maker.map(|b| &b.output_modifiers).into_iter().chain(own).flatten().map(String::as_str).collect()
}

/// The multiplier on building upkeep of `resource`: `building_upkeep_mult`, and for Energy
/// the talents' `building_energy_upkeep_mult` too.
pub fn upkeep_factor(r: &Rules, g: &GameState, resource: &str) -> Fx {
    upkeep_factor_in(&mut Memo::new(r, g), resource)
}

/// [`upkeep_factor`] through a state's remembered modifiers.
fn upkeep_factor_in(m: &mut Memo, resource: &str) -> Fx {
    let u = m.get("building_upkeep_mult");
    if resource == ENERGY {
        u * m.get("building_energy_upkeep_mult")
    } else {
        u
    }
}

/// The multiplier `b`'s overclock puts on its upkeep of `resource`: a material rises as its
/// output does, Energy never (577, Matt: the energy saved is much of the reason to overclock).
pub fn upkeep_overclock(r: &Rules, g: &GameState, b: &Building, resource: &str) -> Fx {
    if overclock_raises_upkeep(resource) {
        super::programs::overclock_factor(r, g, &b.category)
    } else {
        Fx::ONE
    }
}

/// Whether an overclock raises what buildings use of `resource` ([`upkeep_overclock`]).
pub fn overclock_raises_upkeep(resource: &str) -> bool {
    resource != ENERGY
}

/// What a copy of `b` uses of `resource` a day now, from its row's `base`: its flat cuts, then every
/// multiplier (`resolve_stage` takes the copies in before the multipliers, for the rounding).
pub fn upkeep_each(r: &Rules, g: &GameState, ch: &BaseChanges, b: &Building, resource: &str, base: Fx) -> Fx {
    base_upkeep(ch, b, resource, base) * upkeep_factor(r, g, resource) * upkeep_overclock(r, g, b, resource)
}

/// One live flat change to a copy's rate of `resource`, before every factor: more made
/// (research's `building_output_add`, Panel Efficiency; a talent's `output` rate, 449), or
/// less used (a talent's `upkeep` rate).
pub struct RateChange {
    pub source: Source,
    pub building: &'static str,
    pub resource: &'static str,
    pub value: Fx,
}

/// One live research `building_scale` (386: Rich Fuel Mix): each copy of `building` makes
/// and burns `value` times as much, before every factor.
pub struct BaseScale {
    pub research: &'static str,
    pub building: &'static str,
    pub value: Fx,
}

/// What research done this run and the talents held do to buildings' base rates: more made,
/// less used and `building_scale`s, research's then the talents', each in content order.
#[derive(Default)]
pub struct BaseChanges {
    pub adds: Vec<RateChange>,
    pub cuts: Vec<RateChange>,
    pub scales: Vec<BaseScale>,
}

impl BaseChanges {
    /// What one copy of `b` makes: each resource with its `produces` amount, then each only
    /// an add gives it (449: a Battery's Energy) with 0, for [`base_output`].
    pub fn made<'a>(&'a self, b: &'static Building) -> impl Iterator<Item = (&'static str, Fx)> + 'a {
        let own = b.produces.iter().map(|(res, &v)| (res.as_str(), v));
        let added = self.adds.iter().enumerate().filter(move |(i, a)| {
            let first = !self.adds[..*i].iter().any(|x| x.building == b.id && x.resource == a.resource);
            a.building == b.id && !b.produces.contains_key(a.resource) && first
        });
        own.chain(added.map(|(_, a)| (a.resource, Fx::ZERO)))
    }
    /// The changes in `list` to `b`'s rate of `res`.
    fn of<'a>(list: &'a [RateChange], b: &'a Building, res: &'a str) -> impl Iterator<Item = &'a RateChange> + 'a {
        list.iter().filter(move |a| a.building == b.id && a.resource == res)
    }
    /// What adds to `b`'s output of `res`.
    pub fn adds_to<'a>(&'a self, b: &'a Building, res: &'a str) -> impl Iterator<Item = &'a RateChange> + 'a {
        Self::of(&self.adds, b, res)
    }
    /// What cuts `b`'s upkeep of `res`.
    pub fn cuts_to<'a>(&'a self, b: &'a Building, res: &'a str) -> impl Iterator<Item = &'a RateChange> + 'a {
        Self::of(&self.cuts, b, res)
    }
    /// The scales naming `b`.
    pub fn scales_of<'a>(&'a self, b: &'a Building) -> impl Iterator<Item = &'a BaseScale> + 'a {
        self.scales.iter().filter(move |s| s.building == b.id)
    }
}

/// The live changes to buildings' base rates ([`BaseChanges`]).
pub fn base_changes(g: &GameState) -> BaseChanges {
    let mut out = BaseChanges::default();
    let done = content().research.iter().filter(|item| g.run.research.contains(&item.id));
    for (item, e) in done.flat_map(|item| item.effects().iter().map(move |e| (item, e))) {
        match e {
            ResearchEffect::BuildingOutputAdd { building, resource, value } => {
                out.adds.push(RateChange { source: Source::Research(&item.id), building, resource, value: *value })
            }
            ResearchEffect::BuildingScale { building, value } => {
                out.scales.push(BaseScale { research: &item.id, building, value: *value })
            }
            _ => {}
        }
    }
    if !g.career.cortex.is_empty() {
        for (b, t) in content().buildings.iter().flat_map(|b| b.talent_rates.iter().map(move |t| (b, t))) {
            let list = match t.on {
                RateOn::Output => &mut out.adds,
                RateOn::Upkeep => &mut out.cuts,
            };
            super::cortex::parts(g, &t.key, |talent, value| {
                list.push(RateChange { source: Source::Cortex(talent), building: &b.id, resource: &t.resource, value })
            });
        }
    }
    out
}

/// One copy of `b`'s `res` production before its output factor: its `produces` amount
/// `base` plus each of the adds naming it, times each of the scales naming `b`.
pub fn base_output(ch: &BaseChanges, b: &Building, res: &str, base: Fx) -> Fx {
    let added = ch.adds_to(b, res).fold(base, |x, a| x + a.value);
    ch.scales_of(b).fold(added, |x, s| x * s.value)
}

/// One copy of `b`'s `res` upkeep before its upkeep factor: its `upkeep` amount `base` less
/// each of the cuts naming it, not below 0, times each of the scales naming `b`.
pub fn base_upkeep(ch: &BaseChanges, b: &Building, res: &str, base: Fx) -> Fx {
    let left = ch.cuts_to(b, res).fold(base, |x, c| x - c.value).max(Fx::ZERO);
    ch.scales_of(b).fold(left, |x, s| x * s.value)
}

/// Buildings that take no upkeep produce (the day's first stage, before
/// programs pay); returns the energy they made, for [`resolve`].
pub fn produce_free(r: &Rules, g: &mut GameState) -> Fx {
    resolve_stage(r, g, true)
}

/// The day's building production after programs, in content order
/// (docs/rules/economy.md, *Daily resolution*): of the buildings that take
/// upkeep, passes in which every one that can pay its full upkeep (within
/// `upkeep_epsilon`) pays and produces, repeated while any succeeds; then one
/// pass where the rest run at the fraction their scarcest input allows
/// (`input_starved`). `free_energy`: what [`produce_free`] made today.
pub fn resolve(r: &Rules, g: &mut GameState, free_energy: Fx) {
    // Who goes unpaid is decided afresh each day: the partial pass sets it below.
    let before: Vec<u32> = g.run.buildings.values().map(|h| h.unpaid).collect();
    for h in g.run.buildings.values_mut() {
        h.unpaid = 0;
    }
    super::programs::note_overclocks(r, g);
    let paid_energy = resolve_stage(r, g, false);
    // 377: Grid disruption drains every energy source's output, the paid ones' too.
    super::atlas::drain(g, paid_energy);
    let energy_made = free_energy + paid_energy;
    // Effects follow the copies paid for (processors, pads, caps, decay): from
    // the next day on, as the effects are read after this pass.
    if g.run.buildings.values().map(|h| h.unpaid).ne(before) {
        refresh(g);
    }
    let stats = &mut g.run.stats;
    stats.peak_energy = stats.peak_energy.max(energy_made);
}

/// Each building's flow source, `building:<id>`, in content order (305: made once).
pub(crate) fn building_sources() -> &'static [String] {
    static S: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    S.get_or_init(|| content().buildings.iter().map(|b| format!("building:{}", b.id)).collect())
}

/// One stage of the building pass: the upkeep-free buildings (`free`) or the
/// rest. Returns the energy made.
fn resolve_stage(r: &Rules, g: &mut GameState, free: bool) -> Fx {
    let eps = r.p.economy.upkeep_epsilon;
    let adds = base_changes(g);
    let mut energy_made = Fx::ZERO;
    // Per running building: (id, production, upkeep) for its active count, all read from
    // the day's state before any building runs (its modifiers remembered: 305).
    // Each building's production and upkeep in its maps' (resource) order.
    type Flows = Vec<(&'static str, Fx)>;
    let mut pending: Vec<(&'static str, &'static str, Flows, Flows)> = Vec::new();
    let mut capped: Vec<&'static str> = Vec::new();
    {
        let mut m = Memo::new(r, g);
        // Per resource, found once a pass: its output factor (`resource_factor_in`) and its upkeep factor.
        let mut res_f: BTreeMap<&str, Fx> = BTreeMap::new();
        let mut upk_f: BTreeMap<&str, Fx> = BTreeMap::new();
        for (b, src) in content().buildings.iter().zip(building_sources()) {
            let n = g.active(&b.id) as i64;
            if n == 0 || b.upkeep.is_empty() != free {
                continue;
            }
            let f = output_factor_in(&mut m, b);
            let prod: Flows = adds
                .made(b)
                .map(|(res, v)| {
                    let rf = *res_f.entry(res).or_insert_with(|| resource_factor_in(&mut m, res));
                    (res, base_output(&adds, b, res, v).mul_int(n) * f * rf)
                })
                .collect();
            let upk: Flows = b
                .upkeep
                .iter()
                .map(|(res, &v)| {
                    let uf = *upk_f.entry(res.as_str()).or_insert_with(|| upkeep_factor_in(&mut m, res));
                    (res.as_str(), base_upkeep(&adds, b, res, v).mul_int(n) * uf * upkeep_overclock(r, g, b, res))
                })
                .collect();
            if !prod.is_empty() && prod.iter().all(|&(res, _)| cap_in(&mut m, res).is_some_and(|c| g.amount(res) >= c))
            {
                capped.push(&b.id);
            }
            pending.push((&b.id, src, prod, upk));
        }
    }
    for id in capped {
        g.run.today.stalls.insert(id.to_string(), Stall::OutputCapped);
    }
    loop {
        let mut progressed = false;
        let mut retry = Vec::new();
        for (id, src, prod, upk) in pending {
            if upk.iter().all(|&(res, need)| g.amount(res) >= need - eps) {
                for &(res, v) in &upk {
                    g.consume(src, res, v);
                }
                for &(res, v) in &prod {
                    super::income::produce(r, g, src, res, v);
                    if res == ENERGY {
                        energy_made += v;
                    }
                }
                progressed = true;
            } else {
                retry.push((id, src, prod, upk));
            }
        }
        pending = retry;
        if !progressed || pending.is_empty() {
            break;
        }
    }
    for (id, src, prod, upk) in pending {
        let upk: Amounts = upk.into_iter().map(|(res, v)| (res.to_string(), v)).collect();
        let frac = input_fraction(g, &upk);
        if let Some(s) = scarcest(g, &upk, frac) {
            g.run.today.shorts.insert(src.to_string(), s);
        }
        // An earlier partial building may have made what this one lacked: run in full,
        // it is not starved.
        if frac < Fx::ONE {
            // Copies left unpaid: whole copies short of the fraction paid.
            if let Some(h) = g.run.buildings.get_mut(id) {
                let paid = frac.mul_int(i64::from(h.active)).floor_int().clamp(0, i64::from(h.active));
                h.unpaid = h.active - paid as u32;
            }
            g.run.today.stalls.insert(id.to_string(), Stall::InputStarved);
        }
        note_unmet(g, &upk, frac.max(Fx::ZERO));
        if frac <= Fx::ZERO {
            continue;
        }
        for (res, &v) in &upk {
            g.consume(src, res, v * frac);
        }
        for &(res, v) in &prod {
            super::income::produce(r, g, src, res, v * frac);
            if res == ENERGY {
                energy_made += v * frac;
            }
        }
    }
    energy_made
}

/// Whether `resource` keeps a hard cap, cut to it at the day's clamp however it got past:
/// boredom (the forced-retirement line) and energy (Matt, message 8643: as before 267).
pub fn hard_capped(resource: &str) -> bool {
    resource == BOREDOM || resource == ENERGY
}

/// What the day's clamp would leave of `resource` now ([`clamp`]): over its cap, the cap
/// or the stock less today's production, whichever is more (a [`hard_capped`] one: its
/// cap); the stock itself otherwise. A program's reading sees this (programs run before
/// the clamp).
pub fn kept(r: &Rules, g: &GameState, resource: &str) -> Fx {
    kept_in(&mut Memo::new(r, g), resource)
}

/// [`kept`] through a state's remembered modifiers.
fn kept_in(m: &mut Memo, resource: &str) -> Fx {
    let g = m.g;
    kept_under(g, resource, cap_in(m, resource))
}

/// [`kept`] under the cap `cap`.
fn kept_under(g: &GameState, resource: &str, cap: Option<Fx>) -> Fx {
    let held = g.amount(resource);
    match cap {
        Some(c) if held > c && hard_capped(resource) => c,
        Some(c) if held > c => {
            let made = g.run.today.produced.get(resource).copied().unwrap_or(Fx::ZERO);
            c.max(held - made)
        }
        _ => held,
    }
}

/// The end-of-tick clamp. A stock over its cap keeps what it held without today's
/// production, down to the cap at least: production adds only up to the cap, and a
/// one-off transfer's excess (a start grant, pad returns, rewards) stays, with no decay
/// (267). Boredom and energy over their caps are cut to them ([`hard_capped`]). What is cut is
/// today's overflow. Anything below zero (an upkeep tolerance) is lifted to zero.
///
/// 299: what each stock would lose is read first (`keep`, before any take changes today's
/// stock), and goes first to projects (`projects::fund_excess`), then to the Power Export
/// Treaty's sale; the clamp cuts what is left.
pub fn clamp(r: &Rules, g: &mut GameState) {
    // In key order, so `keeps[i]` is `ids[i]`'s and an id is found by a binary search.
    let ids: Vec<String> = g.run.resources.keys().cloned().collect();
    // Read before anything moves: one state, its modifiers remembered.
    let keeps: Vec<Fx> = {
        let mut m = Memo::new(r, g);
        ids.iter().map(|id| kept_in(&mut m, id)).collect()
    };
    let over: BTreeMap<String, Fx> = ids
        .iter()
        .zip(&keeps)
        .map(|(id, keep)| (id, (g.amount(id) - *keep).max(Fx::ZERO)))
        .filter(|(_, v)| *v > Fx::ZERO)
        .map(|(id, v)| (id.clone(), v))
        .collect();
    let taken = super::projects::fund_excess(r, g, &over);
    let sold = sell_excess(r, g, |res| ids.binary_search_by(|id| id.as_str().cmp(res)).ok().map(|i| keeps[i]));
    // The cuts below move stocks only, and `storage_cap_mult` reads a stock only through an
    // Earth Tech row's condition (`boredom_above`): with none on it, read once (305).
    let storage = (!super::earth_tech::conditional(STORAGE_CAP_MULT)).then(|| modifier(r, g, STORAGE_CAP_MULT));
    // Nothing taken and nothing sold: the caps read only what `keeps` was read from (only
    // the projects' excess display was cleared, and a cap reads no stock with `storage`
    // unconditional), so each keep stands though earlier cuts move stocks (305).
    let unmoved = taken.is_empty() && !sold && storage.is_some();
    for (i, id) in ids.iter().enumerate() {
        let id = id.as_str();
        // A stock with nothing over read now (credits the sale just paid included).
        let keep = if unmoved || over.contains_key(id) {
            keeps[i]
        } else {
            let cap = cap_with(r, g, id, || storage.unwrap_or_else(|| modifier(r, g, STORAGE_CAP_MULT)));
            kept_under(g, id, cap)
        };
        let v = g.run.resources.get_mut(id).expect("listed");
        if *v > keep {
            let over = *v - keep;
            *v = keep;
            g.overflow(id, over);
        }
        let v = g.run.resources.get_mut(id).expect("listed");
        if v.is_negative() {
            *v = Fx::ZERO;
        }
    }
}

/// 283: each completed project's `sell_excess` (the Power Export Treaty) sells what the
/// clamp is about to cut of its resource at its own price. Both sides count under its name
/// (`project:<id>`): the resource it takes, so the clamp cuts none of it (489), and the
/// credits, which join the day's credits rate (`Run.day_net`, noted before the clamp).
fn sell_excess(r: &Rules, g: &mut GameState, keeps: impl Fn(&str) -> Option<Fx>) -> bool {
    let sales: Vec<(&'static str, &'static str, Fx)> = super::projects::sell_excess(g);
    let mut sold = false;
    for (project, resource, price) in sales {
        let keep = keeps(resource).unwrap_or_else(|| kept(r, g, resource));
        let over = g.amount(resource) - keep;
        if over > Fx::ZERO {
            let source = format!("project:{project}");
            g.consume(&source, resource, over);
            let had = g.amount(CREDITS);
            super::income::produce(r, g, &source, CREDITS, over * price);
            let paid = g.amount(CREDITS) - had;
            let rate = crate::state::slot(&mut g.run.day_net, CREDITS);
            *rate = rate.saturating_add(paid);
            sold = true;
        }
    }
    sold
}

/// Folds the day just ended (`today.flows`) into the rolling average:
/// `avg += (day − avg) / k`, `k` the days folded this run (this one included) up
/// to `flow_average_days`, for every source, one absent from the day counting
/// zero and one new to the average entering at zero: a true mean over the run's
/// first `k` days, so a one-off flow on day 30 reads 1/20 of itself. Counting
/// starts at the run's first fold with a flow in it (actions before its first
/// tick are one; an empty one is not). A step too small to move the average
/// lands on the day's value, so a source gone quiet reaches zero and drops out.
/// Display only.
pub fn fold_flow_average(r: &Rules, g: &mut GameState) {
    let n = r.p.economy.flow_average_days as u64;
    if g.run.flow_days > 0 || !g.run.today.flows.is_empty() {
        g.run.flow_days = (g.run.flow_days + 1).min(n);
    }
    let k = g.run.flow_days.max(1) as i64;
    let step = |avg: Fx, day: Fx| {
        let next = avg + (day - avg).mul_ratio(1, k);
        if next == avg {
            day
        } else {
            next
        }
    };
    let today = &g.run.today.flows;
    let avg = &mut g.run.flow_average;
    for (res, by) in today {
        let a = avg.entry(res.clone()).or_default();
        for src in by.keys() {
            a.entry(src.clone()).or_default();
        }
    }
    for (res, a) in avg.iter_mut() {
        let day = today.get(res);
        for (src, f) in a.iter_mut() {
            let d = day.and_then(|d| d.get(src)).copied().unwrap_or_default();
            *f = Flow { produced: step(f.produced, d.produced), consumed: step(f.consumed, d.consumed) };
        }
        a.retain(|_, f| *f != Flow::default());
    }
    avg.retain(|_, a| !a.is_empty());
}

/// The building holding for a new run (the config's starting buildings).
pub fn starting_buildings(r: &Rules) -> BTreeMap<String, Holding> {
    r.p.economy
        .starting_buildings
        .iter()
        .filter(|(_, &n)| n > 0)
        .map(|(id, &n)| (id.clone(), Holding::starting(n)))
        .collect()
}
