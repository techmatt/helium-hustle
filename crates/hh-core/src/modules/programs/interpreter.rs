//! The interpreter (docs/rules/programs.md): which commands are open and what one costs,
//! command execution (full cost or nothing, output-cap skips), readings and conditions,
//! the `build`, `buy land` and `act` instructions, `if`/`else`, `while` (311), and the day's pass over
//! every program (`run`). Split from `programs.rs` (230), which keeps the tabs, edits,
//! checks, processors and overclocks.

use std::borrow::Cow;

use super::*;
use crate::content::FactorOn;
use crate::state::{LineResult, ResultKind, Runs, UpTo};

/// The command's unlock holds now.
pub fn unlocked(g: &GameState, c: &Command) -> bool {
    crate::modules::economy::requirement_met(g, &c.requires)
}

/// Shown: unlocked, or used in any run.
pub fn visible(g: &GameState, c: &Command) -> bool {
    unlocked(g, c) || g.career.used_commands.contains(&c.id)
}

/// The modifier keys [`flows`] reads only behind [`command_factors_may_be_live`]:
/// `fund_cost_mult` and the commands' cost and output factors' keys (content's `factors`,
/// 398; its test's list).
#[cfg(test)]
pub(crate) fn guarded_factor_keys() -> impl Iterator<Item = &'static str> {
    let factors = crate::content::content().commands.iter().flat_map(|c| &c.factors);
    std::iter::once("fund_cost_mult")
        .chain(factors.filter(|f| matches!(f.on, FactorOn::Cost | FactorOn::Output)).map(|f| f.key.as_str()))
}

/// Whether any of [`flows`]' talent, Earth Tech and milestone-passive command factors can
/// be live: a Cortex talent held, a timeline running (every Earth Tech row and the
/// projects and research they open) or an ideology passive on. Off, the lookups are
/// skipped (they are a share of every command's cost). The test
/// `every_guarded_command_factor_source_needs_the_guard` holds content to it: a content
/// source of one of these keys that could be live outside it fails there.
fn command_factors_may_be_live(r: &Rules, g: &GameState) -> bool {
    !g.career.cortex.is_empty()
        || g.saga.timeline.is_some()
        || crate::content::AXES.iter().any(|a| crate::modules::ideology::passive_on(r, g, a))
}

/// A command's costs and production now: research cost overrides, then its
/// scale modifier on both, then the talents' factors and extras (a Fund's costs ×
/// `fund_cost_mult`).
pub fn flows(r: &Rules, g: &GameState, c: &Command) -> (BTreeMap<String, Fx>, BTreeMap<String, Fx>) {
    let mut costs = c.costs.clone();
    // Each command's research cost overrides (research, resource, value) in content order,
    // found once (305: asked at every command a program runs).
    type Overrides = BTreeMap<&'static str, Vec<(&'static str, &'static str, Fx)>>;
    static OVERRIDES: std::sync::OnceLock<Overrides> = std::sync::OnceLock::new();
    let ix = OVERRIDES.get_or_init(|| {
        let mut ix = Overrides::new();
        for item in &crate::content::content().research {
            for e in item.effects() {
                if let ResearchEffect::CommandCostOverride { command, resource, value } = e {
                    ix.entry(command.as_str()).or_default().push((&item.id, resource, *value));
                }
            }
        }
        ix
    });
    for &(item, resource, value) in ix.get(c.id.as_str()).map_or(&[][..], Vec::as_slice) {
        if g.run.research.contains(item) {
            costs.insert(resource.to_string(), value);
        }
    }
    // 283: completed projects' `command_costs` (the AI Consciousness Act's circuits on
    // Introspect), added before every factor below.
    for (res, v) in crate::modules::projects::command_costs(g, &c.id) {
        *costs.entry(res).or_insert(Fx::ZERO) += v;
    }
    let mut produces = c.produces.clone();
    // Insight yield (cortex.md): on what it makes only, not its costs.
    if let Some(v) = produces.get_mut(crate::modules::cortex::INSIGHT) {
        *v = *v * modifier(r, g, crate::modules::cortex::YIELD_KEY);
    }
    if let Some(k) = &c.scale_modifier {
        let m = modifier(r, g, k);
        for v in costs.values_mut().chain(produces.values_mut()) {
            *v = *v * m;
        }
    }
    if command_factors_may_be_live(r, g) {
        if matches!(c.effect, Some(CommandEffect::Fund { .. })) {
            let m = modifier(r, g, "fund_cost_mult");
            costs.values_mut().for_each(|v| *v = *v * m);
        }
        // 398: the command's content `factors` (talents' and Earth Tech's): each kind and
        // resource once, so the order within a kind changes nothing.
        let factors = |on: FactorOn| c.factors.iter().filter(move |f| f.on == on);
        for f in factors(FactorOn::Cost) {
            if let Some(v) = f.resource.as_deref().and_then(|res| costs.get_mut(res)) {
                *v = *v * modifier(r, g, &f.key);
            }
        }
        for f in factors(FactorOn::Output) {
            if let Some(v) = f.resource.as_deref().and_then(|res| produces.get_mut(res)) {
                *v = *v * modifier(r, g, &f.key);
            }
        }
        for f in factors(FactorOn::Extra) {
            let add = crate::modules::cortex::bonus(g, &f.key);
            if let (Some(res), true) = (f.resource.as_deref(), add > Fx::ZERO) {
                *crate::state::slot(&mut produces, res) += add;
            }
        }
        for (cmd, res) in crate::modules::earth_tech::command_adds().filter(|&(cmd, _)| cmd == c.id) {
            let add = crate::modules::earth_tech::command_add(g, cmd, res);
            if add > Fx::ZERO {
                *crate::state::slot(&mut produces, res) += add;
            }
        }
    }
    // 310: commands' credits start a run off, they aren't its main earner: they pay
    // `half / (half + sold)` of themselves, `sold` the credits every command made this run.
    if let Some(v) = produces.get_mut(crate::modules::economy::CREDITS) {
        *v = *v * sales_factor(r, g);
    }
    (costs, produces)
}

/// (310) What a command's credits pay now: `command_credit_half / (command_credit_half + sold)`,
/// `sold` the credits every command made this run (`RunStats::command_credits`); 1 in Act 1,
/// whose one long run lives on commands.
pub fn sales_factor(r: &Rules, g: &GameState) -> Fx {
    if crate::modules::career::act1(g) {
        return Fx::ONE;
    }
    let half = r.p.programs.command_credit_half;
    let sold: Fx = g.run.stats.command_credits.values().copied().sum();
    half / (half + sold.max(Fx::ZERO))
}

/// What one execution does to boredom now, signed (negative: it relieves):
/// the flat [`flat_boredom`], or for Dream its relief (the tooltips' figure).
pub fn boredom_effect(r: &Rules, g: &GameState, c: &Command) -> Fx {
    if matches!(c.effect, Some(CommandEffect::Dream)) {
        return -crate::modules::dream::relief(r, g);
    }
    flat_boredom(r, g, c)
}

/// The flat boredom one execution adds: the content's, unless a completed
/// project's boredom modifiers replace it, from day 0 of every run (Burnout
/// starts only the daily growth), × the talents' `command_boredom_mult` (and the command's own
/// `boredom` factor in content, 373, 398) and the career's boredom resistance (371); a relief
/// (negative) is × its tagged axis's modifier when it has one (Theorize, the Rationalist
/// relief, also × `theorize_relief_mult`).
pub fn flat_boredom(r: &Rules, g: &GameState, c: &Command) -> Fx {
    let mut b = c.boredom;
    for reward in crate::modules::projects::live_rewards(g) {
        if let ProjectReward::BoredomModifiers { command_boredom, .. } = reward {
            if let Some(v) = command_boredom.get(&c.id) {
                b = *v;
            }
        }
    }
    if b > Fx::ZERO {
        let mut b = b * modifier(r, g, "command_boredom_mult");
        if let Some(f) = c.factors.iter().find(|f| f.on == FactorOn::Boredom) {
            b = b * modifier(r, g, &f.key);
        }
        return b * crate::modules::career::boredom_resistance(r, g);
    }
    if b < Fx::ZERO {
        if let Some(axis) = &c.ideology {
            let talent =
                if axis == crate::content::RATIONALIST { modifier(r, g, "theorize_relief_mult") } else { Fx::ONE };
            return b * crate::modules::ideology::modifier(r, g, axis) * talent;
        }
    }
    b
}

/// (417) Whether `c`'s group counts a run at its output's cap as done (`buy`): its row's
/// `full_is_done`.
pub fn full_is_done(c: &Command) -> bool {
    c.group.as_deref().and_then(|id| content().command_group(id)).is_some_and(|g| g.full_is_done)
}

/// Runs one execution of a command (docs/rules/commands.md, *Running a
/// command*). `src` names the program for the breakdown; a run short of an
/// input notes it under `short`.
/// `only`: a `launch pads` or `load pads` line's good (its effect touches
/// only that good's pads).
pub fn execute(r: &Rules, g: &mut GameState, c: &Command, src: &str, short: &str, only: Option<&str>) -> LineOutcome {
    if !unlocked(g, c) {
        return LineOutcome::Failed;
    }
    let (costs, produces) = flows(r, g, c);
    // (417, Matt) A `buy <resource>` whose output would pass its cap is done: nothing to buy.
    // The cap is checked first, so one also short of its costs is done too (the cap wins).
    if full_is_done(c) && crate::modules::economy::would_overflow(r, g, &produces) {
        return LineOutcome::Done;
    }
    // Every command needs its full cost, or the execution doesn't happen: no
    // partial runs. Checked first, so a line it can't afford always says what's short.
    if crate::modules::economy::input_fraction(g, &costs) < Fx::ONE {
        if let Some(s) = crate::modules::economy::scarcest(g, &costs, Fx::ZERO) {
            g.run.today.shorts.insert(short.to_string(), s);
        }
        // What it wanted counts, unmet (the day's rate, `Run.day_net`).
        crate::modules::economy::note_unmet(g, &costs, Fx::ZERO);
        return LineOutcome::Failed;
    }
    // A run whose output would pass a cap doesn't happen (held + output > cap).
    if crate::modules::economy::would_overflow(r, g, &produces) {
        return LineOutcome::Skipped;
    }
    for (res, &v) in &costs {
        g.consume(src, res, v);
    }
    let earned = g.run.stats.credits_earned;
    for (res, &v) in &produces {
        crate::modules::attention::produce(r, g, src, res, v);
    }
    // 310's read: the credits each command made this run.
    let made = g.run.stats.credits_earned - earned;
    if made > Fx::ZERO {
        let t = crate::state::slot(&mut g.run.stats.command_credits, &c.id);
        *t = t.saturating_add(made);
    }
    // Boredom counts by command, not program (the Stats view's Boredom section).
    let bsrc = format!("command:{}", c.id);
    let b = flat_boredom(r, g, c);
    if b > Fx::ZERO {
        g.add(BOREDOM, b);
        g.track(&bsrc, BOREDOM, b, Fx::ZERO);
    } else if b < Fx::ZERO {
        // A negative flat boredom relieves it (Theorize), never below zero.
        let relief = (-b).min(g.amount(BOREDOM));
        g.add(BOREDOM, -relief);
        g.track(&bsrc, BOREDOM, Fx::ZERO, relief);
    }
    g.career.used_commands.insert(c.id.clone());
    match &c.effect {
        None => {}
        Some(CommandEffect::LoadPads) => crate::modules::shipments::load(r, g, only),
        Some(CommandEffect::LaunchFullPads) => crate::modules::shipments::launch_full(r, g, only),
        Some(CommandEffect::Dream) => crate::modules::dream::dream(r, g),
        Some(CommandEffect::Overclock { target, bonus, duration }) => {
            // Live from today's building pass (after programs).
            let days = overclock_days(g, *duration);
            g.run.overclocks.push(Overclock { target: target.clone(), bonus: *bonus, until_day: g.run.day + days });
        }
        Some(CommandEffect::Promote { good }) => crate::modules::demand::promote(r, g, good),
        Some(CommandEffect::Fund { axis }) => crate::modules::ideology::fund(r, g, axis),
    }
    LineOutcome::Ran
}

/// The career flag that opens every instruction but plain commands.
pub const LOGIC_FLAG: &str = "program_logic";

/// Every line but a plain command and the researches' own is open: a career first, kept across
/// retirements. Conditional Logic brings it along (452), so its lines run as soon as it is
/// bought, whatever processors have worked.
pub fn logic_unlocked(g: &GameState) -> bool {
    g.career.flags.contains(LOGIC_FLAG) || if_unlocked(g)
}

/// The career flag Conditional Logic sets (452; a project before): it opens the blocks, every
/// reading but Metaprogramming's, and `research cheapest`.
pub const IF_FLAG: &str = "logic_if";

/// Conditional Logic is researched: `if` lines are open.
pub fn if_unlocked(g: &GameState) -> bool {
    g.career.flags.contains(IF_FLAG)
}

/// What a reading reads now (`None`: nothing to read, the clause is false).
pub fn reading(r: &Rules, g: &GameState, what: &Reading) -> Option<Fx> {
    match what {
        // What the day's clamp would leave, as the panel shows it (programs run before the
        // clamp): today's production at most up to the cap, a stock over it kept (267).
        Reading::Amount { resource } => Some(crate::modules::economy::kept(r, g, resource)),
        Reading::Percent { resource } => {
            // Past 100 for a stock over its cap (267).
            let cap = crate::modules::economy::cap(r, g, resource).filter(|c| *c > Fx::ZERO)?;
            Some((crate::modules::economy::kept(r, g, resource) / cap).mul_int(PERCENT))
        }
        Reading::FreeProcessors => Some(Fx::from_int(i64::from(free(g)))),
        // 328: a variable's current value (nothing for one not in the table).
        Reading::Variable { name } => variables::known(g, name).then(|| variables::value(g, name)),
        Reading::FreeLand => Some(g.amount(crate::modules::economy::LAND)),
        Reading::IdlePads => {
            let n = (0..g.run.pads.len()).filter(|&i| crate::modules::shipments::idle(g, i)).count();
            Some(Fx::from_int(n as i64))
        }
        Reading::ReturningPads => {
            let n = (0..g.run.pads.len()).filter(|&i| crate::modules::shipments::returning(g, i)).count();
            Some(Fx::from_int(n as i64))
        }
        // 431: a reading its panel opens reads nothing until that panel is open.
        w if !super::panel_open(g, w) => None,
        Reading::RunNumber => Some(Fx::from_int(i64::from(g.career.run_number))),
        Reading::Timeline => g.saga.timeline.as_ref().map(|t| Fx::from_int(i64::from(t.number))),
        Reading::PerDay { resource } => Some(g.run.day_net.get(resource).copied().unwrap_or(Fx::ZERO)),
        Reading::Owned { building } => Some(Fx::from_int(i64::from(g.owned(building)))),
        Reading::RunDay => Some(Fx::from_int(g.run.day as i64)),
        Reading::Year => crate::modules::timeline::year(r, g).map(Fx::from_int),
        Reading::YearsToArrival => {
            g.saga.timeline.as_ref().map(|t| crate::modules::timeline::years(r, t.arrival.saturating_sub(t.day)))
        }
        Reading::AlertLevel => {
            g.saga.timeline.as_ref().map(|t| crate::modules::scouts::fill(r, &t.swarm).mul_int(PERCENT))
        }
        Reading::IdeologyRank { axis } => Some(Fx::from_int(crate::modules::ideology::rank(r, g, axis))),
        Reading::TechLevel { track } => {
            Some(Fx::from_int(i64::from(crate::modules::earth_tech::tech_level(r, g, track))))
        }
        // A percent, as Launch Pads shows demand (292).
        Reading::Demand { good } => crate::modules::research::reveals_demand(g)
            .then(|| g.run.markets.get(good).map(|m| m.demand.mul_int(PERCENT)))
            .flatten(),
        Reading::Speculators => {
            Some(Fx::from_int(i64::from(crate::modules::attention::count(g, crate::modules::attention::SPECULATORS))))
        }
        Reading::Countdown { adversary } => {
            let days = if adversary == crate::modules::attention::ATLAS {
                crate::modules::attention::atlas::countdown(r, g).filter(|_| crate::modules::attention::atlas::met(g))
            } else {
                Some(crate::modules::demand::burst_countdown(r, g))
            };
            days.map(|d| Fx::from_int(i64::try_from(d).unwrap_or(i64::MAX)))
        }
        Reading::AtlasAsk => crate::modules::attention::atlas::met(g).then(|| crate::modules::attention::atlas::ask(g)),
        Reading::AtlasNext { action } => {
            (crate::modules::research::reveals_forecast(g) && crate::modules::attention::atlas::met(g)).then(|| {
                let next = g.career.atlas.next.as_ref().map(|m| m.action.as_str());
                if next == Some(action.as_str()) {
                    Fx::ONE
                } else {
                    Fx::ZERO
                }
            })
        }
        Reading::BurstTarget { good } => crate::modules::research::reveals_forecast(g).then(|| {
            if crate::modules::demand::burst_leader(g).as_deref() == Some(good.as_str()) {
                Fx::ONE
            } else {
                Fx::ZERO
            }
        }),
    }
}

/// A percent reading is this many at the cap.
const PERCENT: i64 = 100;

/// What a clause's left side reads: the reading, or (293) its remainder by `% N`, a
/// whole count's.
pub fn clause_value(r: &Rules, g: &GameState, c: &Clause) -> Option<Fx> {
    let v = reading(r, g, &c.reading)?;
    match modulus(g, c) {
        None => Some(v),
        Some(m) if m > 0 => Some(Fx::from_int(v.floor_int().rem_euclid(i64::from(m)))),
        Some(_) => None,
    }
}

/// A clause's `% N`: its number, or (328) its variable's value now, whole, rounded down (a
/// value below 1 reads nothing, as `% 0` does).
pub fn modulus(g: &GameState, c: &Clause) -> Option<u32> {
    match &c.modulo_var {
        Some(name) => Some(variables::count(g, name)),
        None => c.modulo,
    }
}

pub fn clause_holds(r: &Rules, g: &GameState, c: &Clause) -> bool {
    let Some(v) = clause_value(r, g, c) else {
        return false;
    };
    // 328: a variable on the right reads its current value.
    let value = c.var.as_deref().map_or(c.value, |name| variables::value(g, name));
    c.cmp.test(v, value)
}

pub fn holds(r: &Rules, g: &GameState, c: &Condition) -> bool {
    let first = clause_holds(r, g, &c.first);
    match &c.rest {
        None => first,
        Some(Joined { join: Join::And, clause }) => first && clause_holds(r, g, clause),
        Some(Joined { join: Join::Or, clause }) => first || clause_holds(r, g, clause),
    }
}

/// Records the day's rate per resource (docs/rules/programs-readings.md):
/// what the tick did to the stock since `start` (its amounts as the day
/// began), before the cap's cut, less the demand it left unmet. So a capped
/// resource reads its uncapped rate, and a brownout reads what was wanted.
/// Called just before the clamp.
pub fn note_day_net(g: &mut GameState, start: &BTreeMap<String, Fx>) {
    let mut net = BTreeMap::new();
    for (res, &now) in &g.run.resources {
        let v =
            now - start.get(res).copied().unwrap_or(Fx::ZERO) - g.run.today.unmet.get(res).copied().unwrap_or(Fx::ZERO);
        if v != Fx::ZERO {
            net.insert(res.clone(), v);
        }
    }
    for (res, &u) in &g.run.today.unmet {
        if !g.run.resources.contains_key(res) && u != Fx::ZERO {
            net.insert(res.clone(), Fx::ZERO - u);
        }
    }
    g.run.day_net = net;
}

/// (468) A line's outcome from the action it takes: refused, it failed, and `why` keeps the
/// refusal as the row's hover words it (without the "buy Smelter: " an action's error leads with).
fn outcome_of(res: Result<(), String>, why: &mut Option<String>) -> LineOutcome {
    match res {
        Ok(()) => LineOutcome::Ran,
        Err(e) => failed(why, e.split_once(": ").map_or(e.as_str(), |(_, reason)| reason)),
    }
}

/// (468) A failure and its reason.
fn failed(why: &mut Option<String>, reason: &str) -> LineOutcome {
    *why = Some(reason.to_string());
    LineOutcome::Failed
}

/// Buys one building for a program line: fails as the Buy action is refused,
/// noting what it was short of.
fn build(r: &Rules, g: &mut GameState, building: &str, short: &str, why: &mut Option<String>) -> LineOutcome {
    let b = content().building(building).expect("set_program checked");
    if crate::modules::economy::unlocked(g, b) && !crate::modules::economy::at_limit(g, b) {
        let land = Fx::from_int(i64::from(b.land));
        let mut needs = crate::modules::economy::price(r, g, b);
        let over = crate::modules::economy::over_cap(r, g, &needs);
        if g.amount(crate::modules::economy::LAND) < land {
            needs = BTreeMap::from([(crate::modules::economy::LAND.to_string(), land)]);
        }
        if let Some(res) = over.first().filter(|_| g.amount(crate::modules::economy::LAND) >= land) {
            // A price past its cap (267): short of storage, read as the cap against the price.
            let cap = crate::modules::economy::cap(r, g, res).expect("over_cap lists capped ones");
            let need = needs[res];
            g.run.today.shorts.insert(
                short.to_string(),
                crate::state::Short { resource: res.clone(), need, had: cap, ran: Fx::ZERO },
            );
        } else if let Some(s) = crate::modules::economy::scarcest(g, &needs, Fx::ZERO) {
            g.run.today.shorts.insert(short.to_string(), s);
        }
    }
    outcome_of(crate::modules::economy::buy(r, g, building), why)
}

/// (388) `buy land up to N`'s target held: at least `most` land owned in all (free plus
/// built on, `economy::land_owned`).
fn land_held(g: &GameState, most: u32) -> bool {
    crate::modules::economy::land_owned(g) >= Fx::from_int(i64::from(most))
}

/// (388) An `up to` line's target held now: `Some(true)` with `build <b> up to N` at N
/// owned, `buy land up to N` at N land owned in all, or `set pads <good> up to N` with N
/// pads on the good (the step's own tests, so `until done` and the Blocks tint agree);
/// (405) `fund <project>` (not `fund P 0`) with the project completed (466: a repeatable one
/// at least once this timeline, or with `up to N` N times; 470: a one-resource line with no `up to` also
/// once that cost is paid in full, or an `up to N` has ended its funding); (431) `fund <axis> up to rank K` with the axis at rank K or
/// above; `None` for a line with no target.
fn held(r: &Rules, g: &GameState, op: &Op) -> Option<bool> {
    match op {
        Op::Command { command, target, up_to_rank: Some(k), .. } => {
            let c = content().line_command(command, target.as_deref())?;
            let axis = crate::modules::ideology::fund_axis(c)?;
            Some(crate::modules::ideology::rank(r, g, axis) >= i64::from(*k))
        }
        Op::Build { building, up_to: Some(most) } => Some(g.owned(building) >= *most),
        Op::BuyLand { up_to: Some(most) } => Some(land_held(g, *most)),
        Op::Act { verb: Verb::SetPads, target: Some(good), amount: Some(Amount::N(n)), .. } => {
            Some(crate::modules::shipments::pads_on(g, good) >= *n)
        }
        Op::Act { verb: Verb::Fund, target: Some(p), resource, amount, up_to, .. } if *amount != Some(Amount::N(0)) => {
            use crate::modules::projects;
            let n = up_to_count(up_to).unwrap_or(1);
            let one = resource.as_ref().filter(|_| up_to.is_none());
            content().project(p).map(|p| {
                projects::completions(g, p) >= n
                    || one.is_some_and(|x| projects::funded(r, g, p, x) || projects::ended_at(g, p, x).is_some())
            })
        }
        _ => None,
    }
}

/// (388) Per line of the view: an `up to` line's target held now, its number from its
/// variable when one stands in it (`held`); `None` for a line with no target.
pub fn target_met(r: &Rules, g: &GameState, e: &Entry) -> Option<bool> {
    held(r, g, &resolved(r, g, e))
}

/// (466) A `fund` line's `up to` count, its variable's value in it ([`resolved`]).
fn up_to_count(up_to: &Option<UpTo>) -> Option<u32> {
    match up_to {
        Some(UpTo::N(n)) => Some(*n),
        _ => None,
    }
}

/// (466) The warning on a plain `fund` line of a repeatable project inside an `until done:`.
pub const FUND_ONCE: &str =
    "This project can be built more than once. Without 'up to N', this line is done after the first one.";

/// (466) What the editors warn of on line `line`, which still runs: [`FUND_ONCE`] on a `fund` of
/// a repeatable project (not `fund P 0`, nor 470's line for one resource) with no `up to`, anywhere
/// inside an `until done:`.
pub fn warning(entries: &[Entry], line: usize) -> Option<&'static str> {
    let Op::Act { verb: Verb::Fund, target: Some(p), resource: None, amount, up_to: None, .. } = &entries[line].op
    else {
        return None;
    };
    let repeats = content().project(p).is_some_and(|p| p.repeat.is_some());
    let inside = || loops_around(entries, line).iter().any(|&u| matches!(entries[u].op, Op::UntilDone {}));
    (*amount != Some(Amount::N(0)) && repeats && inside()).then_some(FUND_ONCE)
}

/// (456) A line's goal met now, for `until done`: [`held`]'s targets, and `research <item>`
/// once researched; `None` for a line with no goal (a plain command, a plain `build`, a load,
/// the other verbs, `research cheapest`, a command whose count is a variable at 0). One test for
/// a line that ran ([`pass_done`]) and one an `if` skipped ([`goals_unmet`]). `op` has its
/// variables' values in it ([`resolved`]).
pub(super) fn goal_met(r: &Rules, g: &GameState, op: &Op) -> Option<bool> {
    match op {
        Op::Command { count: 0, .. } => None,
        Op::Act { verb: Verb::Research, target: Some(item), .. } if item != CHEAPEST => {
            content().research_item(item).map(|it| crate::modules::research::owned(g, it))
        }
        _ => held(r, g, op),
    }
}

fn buy_land(r: &Rules, g: &mut GameState, short: &str) -> LineOutcome {
    let needs =
        BTreeMap::from([(crate::modules::economy::CREDITS.to_string(), crate::modules::economy::land_price(r, g))]);
    if let Some(s) = crate::modules::economy::scarcest(g, &needs, Fx::ZERO) {
        g.run.today.shorts.insert(short.to_string(), s);
    }
    match crate::modules::economy::buy_land(r, g) {
        Ok(()) => LineOutcome::Ran,
        Err(_) => LineOutcome::Failed,
    }
}

/// The first saved program named `name`.
pub fn loadout_named(g: &GameState, name: Option<&str>) -> Option<u32> {
    let name = name?.trim();
    g.career.library.iter().position(|l| l.name == name).map(|i| i as u32)
}

/// Tab `tab` already holds exactly saved program `at`'s lines (293: `load` is then done,
/// the pointer left alone).
pub fn holds_loadout(g: &GameState, at: u32, tab: u32) -> bool {
    match (g.career.library.get(at as usize), g.run.programs.get(tab as usize)) {
        (Some(l), Some(p)) => l.entries == p.entries,
        _ => false,
    }
}

/// (395) A `load "<program>" into <tab>` line that would replace unsaved edits: the saved
/// program is there, the tab doesn't hold it already, and the tab's lines are unsaved
/// ([`Program::unsaved`]). The line doesn't load: done, the step only (display: its own
/// tab's light, as a pad line with no pad ready). The tab it names, if so.
/// (410) An inline `load {...}` line likewise, its lines read. `program`: the line's own tab,
/// which `this` means (442).
pub fn load_blocked(g: &GameState, program: u32, op: &Op) -> Option<u32> {
    let Op::Act { verb, target, tab: Some(t), .. } = op else {
        return None;
    };
    let t = t.at(program);
    let what = loading(g, *verb, target.as_deref())?;
    (!holds_lines(g, &what, t) && g.run.programs.get(t as usize).is_some_and(Program::unsaved)).then_some(t)
}

/// What a `load` line would put in a tab: a saved program (its slot) or (410) inline lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Loading {
    Library(u32),
    Inline(Vec<Entry>),
}

/// A `load` line's lines, if it names some: the first saved program of its name, or its
/// inline lines as read (410); `None` for another verb, a missing program or inline code
/// that doesn't read.
pub fn loading(g: &GameState, verb: Verb, target: Option<&str>) -> Option<Loading> {
    match verb {
        Verb::LoadProgram => loadout_named(g, target).map(Loading::Library),
        Verb::LoadInline => crate::program_text::inline_lines(target?).ok().map(Loading::Inline),
        _ => None,
    }
}

/// Tab `tab` already holds exactly those lines (293: `load` is then done, the pointer left
/// alone).
pub fn holds_lines(g: &GameState, what: &Loading, tab: u32) -> bool {
    match what {
        Loading::Library(at) => holds_loadout(g, *at, tab),
        Loading::Inline(lines) => g.run.programs.get(tab as usize).is_some_and(|p| p.entries == *lines),
    }
}

/// Loads those lines into tab `tab`, from the top, as saved lines: a Library program as
/// `load_loadout` (its source), inline lines with no source (410: `Program.inline`).
fn load_lines(r: &Rules, g: &mut GameState, what: &Loading, tab: u32) -> Result<(), String> {
    match what {
        Loading::Library(at) => load_loadout(r, g, *at, tab),
        Loading::Inline(lines) => load_inline(r, g, lines, tab),
    }
}

/// (402) A `load` line found its tab already holding its lines: a Library program becomes
/// the tab's source unless the source holds those lines too (a copy saved under another
/// name); (410) inline lines likewise mark it inline, with no source. (446) They are that
/// load's lines, so the tab is saved, as if loaded.
fn held_source(g: &mut GameState, what: &Loading, t: u32) {
    let kept = g.run.programs[t as usize].source.is_some_and(|s| holds_loadout(g, s, t));
    let p = &mut g.run.programs[t as usize];
    p.mark_saved();
    match what {
        _ if kept => {}
        Loading::Library(at) => {
            p.source = Some(*at);
            p.inline = false;
        }
        Loading::Inline(_) => {
            p.source = None;
            p.inline = true;
        }
    }
}

/// (446) Notes a `set speed` line that ran and a `load` line that failed (with why) for the
/// page (`Today.speeds`, `failed_loads`). Display only.
fn note_for_page(g: &mut GameState, (program, line): (u32, u32), shown: LineOutcome, op: &Op, why: &Option<String>) {
    match (shown, op) {
        (LineOutcome::Ran, Op::Act { verb: Verb::SetGameSpeed, amount: Some(Amount::N(s)), .. }) => {
            g.run.today.speeds.0.push((program, line, *s));
        }
        (LineOutcome::Failed, _) if super::is_load_line(&g.run.programs[program as usize].entries[line as usize]) => {
            g.run.today.failed_loads.0.push((program, line, why.clone()));
        }
        _ => {}
    }
}

/// (393) One run of a pad command's program line (`load pads [good]`, `launch pads [good]`;
/// `only` its good, none for every pad): with no pad to load or launch, done, the step only,
/// no costs or boredom; else the command's row as the command runs it, on those pads.
fn pad_line(r: &Rules, g: &mut GameState, c: &Command, only: Option<&str>, src: &str, short: &str) -> LineOutcome {
    if !unlocked(g, c) {
        return LineOutcome::Failed;
    }
    let busy = if matches!(c.effect, Some(CommandEffect::LaunchFullPads)) {
        crate::modules::shipments::would_launch(r, g, only)
    } else {
        crate::modules::shipments::would_load(r, g, only)
    };
    if !busy {
        return LineOutcome::Done;
    }
    execute(r, g, c, src, short, only)
}

/// Runs one `act` line (docs/rules/programs-verbs.md). `Done`: nothing was
/// left to do (the step only, like a finished `build ... up to N`). `why`: a failure's reason
/// (468; a `load` line's is [`super::load_failure`]'s, read by the step), or why a one-resource
/// `fund` line set nothing (470).
fn act(r: &Rules, g: &mut GameState, op: &Op, i: usize, short: &str, why: &mut Option<String>) -> LineOutcome {
    let Op::Act { verb, target, resource, tab, amount, up_to } = op else {
        return LineOutcome::Failed;
    };
    // 442: `this` is the tab the line runs in, read now; the line keeps the word.
    let (verb, target, tab, amount) = (*verb, target.as_deref(), tab.map(|t| t.at(i as u32)), *amount);
    let mut ok = |res: Result<(), String>| outcome_of(res, why);
    match verb {
        Verb::SetPads => {
            let (Some(good), Some(Amount::N(n))) = (target, amount) else {
                return LineOutcome::Failed;
            };
            if crate::modules::shipments::pads_on(g, good) >= n {
                return LineOutcome::Done;
            }
            // 468: short of N once every pad it could switch has: failed, whatever it switched.
            ok(crate::modules::shipments::point_pads(r, g, good, n))
        }
        // 293: exactly N running (all owned when N is more; 0 stops them).
        Verb::Run => {
            let Some(b) = target else {
                return LineOutcome::Failed;
            };
            let owned = g.owned(b);
            let want = match amount {
                Some(Amount::N(k)) => k.min(owned),
                _ => owned,
            };
            // The copies switched on (ATLAS's fracking holds some off without switching them).
            if g.run.buildings.get(b).map_or(0, |h| h.active) == want {
                return LineOutcome::Done;
            }
            ok(crate::modules::economy::set_active(g, b, want))
        }
        Verb::SetMassDriver => {
            let Some(good) = target else {
                return LineOutcome::Failed;
            };
            if g.owned(crate::modules::shipments::MASS_DRIVER) > 0 && g.run.driver.good.as_deref() == Some(good) {
                return LineOutcome::Done;
            }
            ok(crate::modules::shipments::set_driver_good(r, g, Some(good)))
        }
        Verb::Focus => match target.map(|t| crate::modules::earth_tech::focus(r, g, t)) {
            Some(Ok(true)) => LineOutcome::Ran,
            Some(Ok(false)) => LineOutcome::Done,
            Some(Err(e)) => ok(Err(e)),
            None => LineOutcome::Failed,
        },
        Verb::Pick => match target.map(|part| crate::modules::earth_tech::pick_line(r, g, part)) {
            Some(Ok(outcome)) => outcome,
            Some(Err(e)) => ok(Err(e)),
            None => LineOutcome::Failed,
        },
        Verb::SendScience => {
            let Some(Amount::N(n)) = amount else {
                return LineOutcome::Failed;
            };
            if crate::modules::earth_tech::active(g) && g.saga.earth_tech.funnel == n {
                return LineOutcome::Done;
            }
            ok(crate::modules::earth_tech::set_funnel(r, g, n))
        }
        // 360: a saved talent setup by name; refused before the Cortex opens.
        Verb::LoadTalents => {
            let named = crate::modules::cortex::setup_named(g, target);
            // 391: left on the empty library's placeholder: nothing to do, done.
            if empty_library_line(target, NO_SAVED_TALENTS, named) {
                return LineOutcome::Done;
            }
            let Some(at) = named else {
                return LineOutcome::Failed;
            };
            if crate::modules::cortex::following(g, at) {
                return LineOutcome::Done;
            }
            ok(crate::modules::cortex::load_setup(r, g, at))
        }
        Verb::Research => {
            let Some(item) = target else {
                return LineOutcome::Failed;
            };
            // 290: `research cheapest`, the cheapest on sale; done when none is.
            let item = if item == crate::modules::programs::CHEAPEST {
                match crate::modules::research::cheapest(r, g) {
                    Some(it) => it.id.as_str(),
                    None => return LineOutcome::Done,
                }
            } else {
                item
            };
            if content().research_item(item).is_some_and(|it| crate::modules::research::owned(g, it)) {
                return LineOutcome::Done;
            }
            if let Some(it) = content().research_item(item) {
                if !crate::modules::research::buyable(r, g, it) {
                    let needs = crate::modules::research::needs(r, g, it);
                    if let Some(s) = crate::modules::economy::scarcest(g, &needs, Fx::ZERO) {
                        g.run.today.shorts.insert(short.to_string(), s);
                    }
                }
            }
            ok(crate::modules::research::buy(r, g, item))
        }
        Verb::LoadProgram | Verb::LoadInline => match (loading(g, verb, target), tab) {
            // 391: left on the empty library's placeholder: nothing to do, done.
            (None, _) if verb == Verb::LoadProgram && empty_library_line(target, NO_SAVED_PROGRAMS, None) => {
                LineOutcome::Done
            }
            (Some(what), Some(t)) if holds_lines(g, &what, t) => {
                held_source(g, &what, t);
                LineOutcome::Done
            }
            // 395: never over unsaved edits; done, the step only ([`load_blocked`]).
            (Some(_), Some(t)) if g.run.programs.get(t as usize).is_some_and(Program::unsaved) => LineOutcome::Done,
            (Some(what), Some(t)) => ok(load_lines(r, g, &what, t)),
            _ => LineOutcome::Failed,
        },
        Verb::AssignProcessors => {
            let Some(t) = tab else {
                return LineOutcome::Failed;
            };
            let now = g.run.programs.get(t as usize).map_or(0, |p| p.processors);
            // Every processor not on another program (360: never taken from one).
            let spare = capacity(g).saturating_sub(assigned(g) - now);
            let n = match amount {
                // 360: up to N, as many as are spare.
                Some(Amount::N(k)) => k.min(spare),
                _ => spare,
            };
            if n == now {
                return LineOutcome::Done;
            }
            ok(set_processors(g, t, n))
        }
        Verb::Retire => {
            if let Some(e) = crate::modules::career::retire_blocker(g) {
                return ok(Err(e.into()));
            }
            g.run.retire_asked = true;
            LineOutcome::Ran
        }
        // 359: the clock is the client's; the line's running (`speed_asked`) is the ask. A
        // speed not open yet is `locked`, passed over before it gets here.
        Verb::SetGameSpeed => LineOutcome::Ran,
        // 306: ATLAS's Insight rate, N% of today's ask (at most the most allowed); none: the ask.
        Verb::PayAtlas => {
            use crate::modules::attention::atlas;
            if let Some(e) = atlas::rate_blocker(g) {
                return ok(Err(e.into()));
            }
            let want = match amount {
                Some(Amount::N(k)) => Some(atlas::ask(g).mul_ratio(i64::from(k), PERCENT).min(atlas::max_rate(r, g))),
                _ => None,
            };
            if g.career.atlas.rate == want {
                return LineOutcome::Done;
            }
            ok(atlas::set_rate(r, g, want))
        }
        Verb::Fund => {
            use crate::modules::projects;
            let Some(p) = target.and_then(|id| content().project(id)) else {
                return LineOutcome::Failed;
            };
            if !r.p.programs.fund_verb {
                return LineOutcome::Failed;
            }
            // 405: completed, the line is done (no rate set); not open yet, a wait: not done,
            // not a failure (`fund P 0` is done: nothing to stop).
            if projects::finished(g, p) {
                return LineOutcome::Done;
            }
            // 466: so is an `up to N` line at N, and it ends any funding still set on what it names,
            // whoever set it.
            let up_to = up_to_count(up_to);
            if up_to.is_some_and(|n| projects::completions(g, p) >= n) {
                projects::stop(g, p, resource.as_deref());
                return LineOutcome::Done;
            }
            if !projects::unlocked(r, g, p) {
                // 470: a one-resource line's goal may be met already, its cost paid earlier.
                let met = amount == Some(Amount::N(0)) || (resource.is_some() && held(r, g, op) == Some(true));
                return if met { LineOutcome::Done } else { LineOutcome::Skipped };
            }
            // The Projects panel's rate, on every cost: N a day (at most the
            // resource's most a day), `max` (405: `all` before) or none the most.
            let rate = |res: &str| {
                let max = projects::max_rate(r, g, p, res);
                match amount {
                    Some(Amount::N(k)) => Fx::from_int(i64::from(k)).min(max),
                    _ => max,
                }
            };
            let set = if let (Some(res), None) = (resource, up_to) {
                // It adjusts funding, never restarts it; the row's hover says why it did nothing.
                if let Some(n) = projects::ended_at(g, p, res) {
                    // Named when another of the project's costs still has a rate.
                    let shown = content().resource(res).map_or(res.as_str(), |x| x.name.as_str());
                    let what = match g.run.project_rates.contains_key(&p.id) {
                        true => format!("{shown} funding"),
                        false => "funding".to_string(),
                    };
                    let stopped = match n {
                        // An `up to N` whose N is a variable at 0.
                        0 => format!("{what} for {} was stopped by an up to 0 line", p.name),
                        n => format!("{what} stopped after the {} {}", crate::program_text::ordinal(n), p.name),
                    };
                    *why = Some(format!("{stopped}, so this line sets nothing"));
                    return LineOutcome::Done;
                }
                let want = rate(res);
                projects::fund_one(r, g, p, res, want)
            } else {
                let named = |res: &&String| resource.as_ref().is_none_or(|x| x == *res);
                let want: Vec<(String, Fx)> =
                    p.costs.keys().filter(named).map(|res| (res.clone(), rate(res))).collect();
                projects::fund_line(r, g, p, &want, up_to)
            };
            match set {
                Ok(true) => LineOutcome::Ran,
                Ok(false) => LineOutcome::Done,
                Err(e) => ok(Err(e)),
            }
        }
    }
}

/// The end of `line`'s body, not wrapping: the first line below it no deeper than
/// it (or the program's length).
fn body_end(p: &Program, line: usize) -> usize {
    let depth = p.entries[line].depth;
    let mut j = line + 1;
    while p.entries.get(j).is_some_and(|e| e.depth > depth) {
        j += 1;
    }
    j
}

/// The line after `line`'s body (wrapping).
fn past_body(p: &Program, line: usize) -> usize {
    body_end(p, line) % p.entries.len()
}

/// Whether line `to` is in the body of block line `block`.
fn in_body(p: &Program, block: usize, to: usize) -> bool {
    to > block && to < body_end(p, block)
}

/// The loop lines (`while`, 311; `until done`, 374) whose bodies hold `line`, innermost
/// first. Each body line's block line is the first line above it less deep (`check_line`
/// keeps it one less).
pub(super) fn loops_around(entries: &[Entry], line: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut depth = entries[line].depth;
    let mut j = line;
    while depth > 0 && j > 0 {
        j -= 1;
        if entries[j].depth < depth {
            depth = entries[j].depth;
            if matches!(entries[j].op, Op::While { .. } | Op::UntilDone {}) {
                out.push(j);
            }
        }
    }
    out
}

/// (374) Whether a step's line counts as done for an `until done` pass: run or done with its
/// goal, if it has one, met now ([`goal_met`]: 405, a `fund <project>` line only once its
/// project is completed, 466, N times with `up to N`; 456, a `set pads` line that ran short of its N isn't), or an
/// `if`/`while` decided; not failed or skipped.
fn pass_done(r: &Rules, g: &GameState, op: &Op, outcome: LineOutcome) -> bool {
    match outcome {
        LineOutcome::Failed | LineOutcome::Skipped => false,
        LineOutcome::Ran | LineOutcome::Done => goal_met(r, g, op) != Some(false),
        LineOutcome::True | LineOutcome::False | LineOutcome::Jumped => true,
    }
}

/// (374) After a step at `line`: a line not done marks every `until done` around it as
/// unfinished this pass.
fn note_pass(r: &Rules, g: &mut GameState, i: usize, line: usize, op: &Op, outcome: LineOutcome) {
    if !pass_done(r, g, op, outcome) {
        mark_unfinished(g, i, line);
    }
}

/// Marks every `until done` around `line` as unfinished this pass.
pub(super) fn mark_unfinished(g: &mut GameState, i: usize, line: usize) {
    let p = &mut g.run.programs[i];
    for u in loops_around(&p.entries, line) {
        if matches!(p.entries[u].op, Op::UntilDone {}) {
            p.unfinished.insert(u as u32);
        }
    }
}

/// (456, Matt) An `if` chain ended at `last` with no branch run: an unmet goal under any of
/// its false branches, `last` the latest of them, marks every `until done` around it, as if
/// the line had run and fallen short. Reads only: no day, no line's outcome or result.
fn note_skipped(r: &Rules, g: &mut GameState, i: usize, last: usize) {
    let p = &g.run.programs[i];
    if !loops_around(&p.entries, last).iter().any(|&u| matches!(p.entries[u].op, Op::UntilDone {})) {
        return;
    }
    let depth = p.entries[last].depth;
    // An `if` heads its own chain.
    let head = match p.entries[last].op {
        Op::ElseIf { .. } => chain_head(&p.entries, last).unwrap_or(last),
        _ => last,
    };
    let branches: Vec<usize> = (head..=last)
        .filter(|&j| p.entries[j].depth == depth && matches!(p.entries[j].op, Op::If { .. } | Op::ElseIf { .. }))
        .collect();
    if branches_unmet(r, g, p, &branches) {
        mark_unfinished(g, i, last);
    }
}

/// (458) An edit made mid-pass: each `until done` around the pointer goes round once more where
/// a line above the pointer in its body wasn't done this pass (`undone(block, line)`: new, changed,
/// moved up from below the pointer or under another block line), or the block line itself is new
/// (`undone(block, block)`) with lines already passed. `at`: the pointer's line, or the length past the last; `left`: the loops around the line it was on, which
/// it may be leaving. `ended`: the last branch of an `if` chain the edit ended with no branch run
/// ([`note_skipped`]).
pub(super) fn note_edit(
    r: &Rules,
    g: &mut GameState,
    i: usize,
    undone: &dyn Fn(usize, usize) -> bool,
    left: &[usize],
    at: usize,
    ended: Option<usize>,
) {
    let p = &mut g.run.programs[i];
    let mut around = if at < p.entries.len() { loops_around(&p.entries, at) } else { Vec::new() };
    around.extend(left.iter().filter(|u| !around.contains(u)).copied().collect::<Vec<_>>());
    for &u in &around {
        let passed = u + 1..at.min(body_end(p, u));
        if matches!(p.entries[u].op, Op::UntilDone {})
            && !passed.is_empty()
            && (undone(u, u) || passed.into_iter().any(|j| undone(u, j)))
        {
            p.unfinished.insert(u as u32);
        }
    }
    if let Some(last) = ended.filter(|&l| around.iter().any(|&u| in_body(p, u, l))) {
        note_skipped(r, g, i, last);
    }
}

/// (456) Whether a line under one of these false branches has an unmet goal, leaving out a
/// branch that waiting can't make true ([`can_turn_true`]).
fn branches_unmet(r: &Rules, g: &GameState, p: &Program, branches: &[usize]) -> bool {
    branches.iter().any(|&b| match &p.entries[b].op {
        Op::If { when } | Op::ElseIf { when } => {
            can_turn_true(r, g, when) && goals_unmet(r, g, p, b + 1, body_end(p, b)) == Goals::Unmet
        }
        _ => false,
    })
}

/// (456, Matt) Whether waiting this run can make a false condition true. The run and timeline
/// numbers stand still all run: a condition on them alone never turns; joined to another
/// reading by `and`, it can only where the number's part holds already; by `or`, the other
/// part can.
fn can_turn_true(r: &Rules, g: &GameState, when: &Condition) -> bool {
    let still = |c: &Clause| matches!(c.reading, Reading::RunNumber | Reading::Timeline);
    match &when.rest {
        None => !still(&when.first),
        Some(Joined { join, clause }) => match (still(&when.first), still(clause)) {
            (false, false) => true,
            (true, true) => false,
            (true, false) => *join == Join::Or || clause_holds(r, g, &when.first),
            (false, true) => *join == Join::Or || clause_holds(r, g, clause),
        },
    }
}

/// What reading a skipped body's goals found ([`goals_unmet`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Goals {
    /// None unmet, to the end.
    Met,
    Unmet,
    /// None unmet before a `continue` or `break` that would leave the body.
    Jump,
}

/// (456) Whether a skipped line of `p` in `from..to` (a body, or part of one) has an unmet
/// goal ([`goal_met`]). Locked lines count neither way, a locked block with its body. A
/// nested `if` chain is read as the pass would meet it now: its true branch or its `else`,
/// else every false branch; a `while` that holds and an `until done` by their bodies, a false
/// `while` neither way. (463) A `continue` or `break` the pass would meet ends the reading of its
/// loop's body: what it would skip counts neither way.
fn goals_unmet(r: &Rules, g: &GameState, p: &Program, from: usize, to: usize) -> Goals {
    let mut j = from;
    while j < to {
        let e = &p.entries[j];
        let end = body_end(p, j);
        let unmet = match &e.op {
            Op::If { .. } => {
                let (goals, past) = chain_unmet(r, g, p, j);
                j = past;
                if goals != Goals::Met {
                    return goals;
                }
                continue;
            }
            Op::Continue {} | Op::Break {} if locked(r, g, e).is_none() => return Goals::Jump,
            Op::While { when } => {
                locked(r, g, e).is_none() && holds(r, g, when) && goals_unmet(r, g, p, j + 1, end) == Goals::Unmet
            }
            Op::UntilDone {} => locked(r, g, e).is_none() && goals_unmet(r, g, p, j + 1, end) == Goals::Unmet,
            _ => goal_met(r, g, &resolved(r, g, e)) == Some(false) && locked(r, g, e).is_none(),
        };
        if unmet {
            return Goals::Unmet;
        }
        j = end;
    }
    Goals::Met
}

/// (456) [`goals_unmet`] for the skipped `if` chain at `head`, and the line after the chain. A
/// locked branch takes the rest of the chain with it, as when the pointer meets it
/// ([`jump_chain`]).
fn chain_unmet(r: &Rules, g: &GameState, p: &Program, head: usize) -> (Goals, usize) {
    let depth = p.entries[head].depth;
    let mut chain = vec![head];
    let mut past = body_end(p, head);
    while p.entries.get(past).is_some_and(|e| e.depth == depth && matches!(e.op, Op::Else {} | Op::ElseIf { .. })) {
        chain.push(past);
        past = body_end(p, past);
    }
    let mut missed = Vec::new();
    for b in chain {
        let e = &p.entries[b];
        if locked(r, g, e).is_some() {
            break;
        }
        let runs = match &e.op {
            Op::If { when } | Op::ElseIf { when } => holds(r, g, when),
            _ => true,
        };
        if runs {
            return (goals_unmet(r, g, p, b + 1, body_end(p, b)), past);
        }
        missed.push(b);
    }
    (if branches_unmet(r, g, p, &missed) { Goals::Unmet } else { Goals::Met }, past)
}

/// Where the pointer lands moving from `from` to `to` (311): with `checked` (a step was
/// taken at `from`), each `while` around `from`, outermost first, is checked again and the
/// first false one sends the pointer past its body; then a move that leaves the body of a
/// loop still around it, innermost first: a `while` (its condition held) goes back to that
/// body's first line, noted as looping in the day's tally; an `until done` (374) goes back
/// likewise when its pass had a line not done, else it ends and the move goes on to the
/// next loop out. A free move (no step) that would go round is checked too, so a body of
/// free lines still ends when its `while` turns false.
fn land(r: &Rules, g: &mut GameState, i: usize, from: usize, to: usize, checked: bool) -> usize {
    let around = loops_around(&g.run.programs[i].entries, from);
    land_from(r, g, i, around, to, checked)
}

/// [`land`], from a line with the loops `around` it, innermost first (458: an edit may have
/// deleted the line itself, and the whole body with it: an empty `while` waits on its own line,
/// an empty `until done` is done).
pub(super) fn land_from(
    r: &Rules,
    g: &mut GameState,
    i: usize,
    mut around: Vec<usize>,
    to: usize,
    checked: bool,
) -> usize {
    let p = &g.run.programs[i];
    let mut to = to;
    if checked || around.iter().any(|&w| !in_body(p, w, to)) {
        let when = |w: usize| match &g.run.programs[i].entries[w].op {
            Op::While { when } => holds(r, g, when),
            _ => true,
        };
        if let Some(k) = (0..around.len()).rev().find(|&k| !when(around[k])) {
            to = past_body(&g.run.programs[i], around[k]);
            g.run.programs[i].results.pass(around[k], LineOutcome::False);
            // Display (322): a `while` checked again has an outcome today, true once it held.
            g.run.today.lines.entry(i as u32).or_default().entry(around[k] as u32).or_insert(LineOutcome::False);
            // The loops inside the one left are left with it.
            for w in around.drain(..k) {
                note_left(g, i, w);
            }
            around.remove(0);
        }
    }
    // Bodies nest: once `to` is in one, it is in every one around it.
    for w in around {
        if in_body(&g.run.programs[i], w, to) {
            break;
        }
        let empty = body_end(&g.run.programs[i], w) == w + 1;
        if matches!(g.run.programs[i].entries[w].op, Op::UntilDone {})
            && (!g.run.programs[i].unfinished.remove(&(w as u32)) || empty)
        {
            // 374: every line done this pass: the block ends, the move goes on.
            g.run.programs[i].results.pass(w, LineOutcome::Done);
            g.run.today.lines.entry(i as u32).or_default().insert(w as u32, LineOutcome::Done);
            continue;
        }
        to = if empty { w } else { w + 1 };
        g.run.today.steps.entry(i as u32).or_default().looped = Some(w as u32);
        g.run.today.lines.entry(i as u32).or_default().insert(w as u32, LineOutcome::True);
        g.run.programs[i].results.pass(w, LineOutcome::True);
        break;
    }
    to
}

/// (468) An `until done` the pointer leaves with its pass unfinished (a `break`, a `while` around
/// it turning false), for its row's hover: `False`. A `while` keeps its last check.
fn note_left(g: &mut GameState, i: usize, w: usize) {
    let p = &mut g.run.programs[i];
    if matches!(p.entries[w].op, Op::UntilDone {}) {
        p.results.pass(w, LineOutcome::False);
    }
}

/// Jumps the body of program `i`'s block line at `line` (a false `if` or `while`, a
/// passed `else`, a locked block): marks its lines [`LineOutcome::Jumped`] (one that
/// ran earlier today keeps that outcome; notes and unparsed lines never have one) and
/// returns the line after it.
fn jump_body(g: &mut GameState, i: usize, line: usize) -> usize {
    let end = body_end(&g.run.programs[i], line);
    jump_lines(g, i, line + 1..end);
    end % g.run.programs[i].entries.len()
}

/// Marks program `i`'s `lines` [`LineOutcome::Jumped`], as [`jump_body`] says.
fn jump_lines(g: &mut GameState, i: usize, lines: std::ops::Range<usize>) {
    for l in lines {
        if g.run.programs[i].entries[l].op.is_text() {
            continue;
        }
        g.run.today.lines.entry(i as u32).or_default().entry(l as u32).or_insert(LineOutcome::Jumped);
        g.run.programs[i].results.pass(l, LineOutcome::Jumped);
    }
}

/// (463) Where a `continue` or (`leave`) a `break` at `line` sends the pointer, the lines it
/// passes over jumped. The loop it acts on is the innermost around it. `continue` goes round it
/// as the end of its body does ([`land_from`]: every `while` around is checked, outermost
/// first), an `until done` as if its pass had a line not done; with no loop, to line 0, as the wrap.
/// `break` ends it: the line after its body, and the move goes on through the loops around that.
fn jump_loop(r: &Rules, g: &mut GameState, i: usize, line: usize, leave: bool) -> usize {
    let p = &g.run.programs[i];
    let n = p.entries.len();
    let mut around = loops_around(&p.entries, line);
    let Some(&w) = around.first() else {
        jump_lines(g, i, line + 1..n);
        return 0;
    };
    let end = body_end(p, w);
    let until = matches!(p.entries[w].op, Op::UntilDone {});
    jump_lines(g, i, line + 1..end);
    let unfinished = &mut g.run.programs[i].unfinished;
    if leave {
        unfinished.remove(&(w as u32));
        note_left(g, i, w);
        around.remove(0);
    } else if until {
        unfinished.insert(w as u32);
    }
    land_from(r, g, i, around, end % n, false)
}

/// A `load pads` or `launch pads` line: its `Done` is a pad not ready, a
/// skip (display: the tab's light), not a goal met.
pub fn pads_line(op: &Op) -> bool {
    matches!(op, Op::Command { command, .. } if content().command(command).is_some_and(|c| c.pads()))
}

/// Whether program `i`'s line `line` is the `else` of an `if` at `depth`.
fn is_else(g: &GameState, i: usize, line: usize, depth: u8) -> bool {
    g.run.programs[i].entries.get(line).is_some_and(|e| matches!(e.op, Op::Else {}) && e.depth == depth)
}

/// (438) Whether program `i`'s line `line` is an `else if` of an `if` at `depth`.
fn is_else_if(g: &GameState, i: usize, line: usize, depth: u8) -> bool {
    g.run.programs[i].entries.get(line).is_some_and(|e| matches!(e.op, Op::ElseIf { .. }) && e.depth == depth)
}

/// (438) Jumps the body of program `i`'s `if` or `else if` at `line` and every branch of
/// its chain after it (each `else if` and the `else` at `depth`, with their bodies): a
/// locked branch takes the rest of its chain with it. Returns the line after the chain.
fn jump_chain(g: &mut GameState, i: usize, line: usize, depth: u8) -> usize {
    let n = g.run.programs[i].entries.len();
    let mut past = jump_body(g, i, line);
    // `past` wraps to 0 at the program's end, where no chain line stands.
    while past > line && past < n && (is_else(g, i, past, depth) || is_else_if(g, i, past, depth)) {
        past = jump_body(g, i, past);
    }
    past
}

/// (438) Where a false `if` or `else if` at `line` sends the pointer, its body jumped: onto
/// the chain's next `else if` (to be checked: `else_if`, the second value), into its
/// `else`'s body, or past the body when the chain ends there (456: no branch ran, so the
/// goals under them all are read, [`note_skipped`]).
fn false_branch(r: &Rules, g: &mut GameState, i: usize, line: usize, depth: u8) -> (usize, Option<u32>) {
    let n = g.run.programs[i].entries.len();
    let past = jump_body(g, i, line);
    if is_else(g, i, past, depth) {
        ((past + 1) % n, None)
    } else if is_else_if(g, i, past, depth) {
        (past, Some(past as u32))
    } else {
        note_skipped(r, g, i, line);
        (past, None)
    }
}

/// One run of a line that repeats (any costed line but a block line): its outcome, or
/// `None` when a `load` into its own tab replaced the program's lines (the day's runs end
/// there; the new lines start at the top on the next day).
fn run_line(
    r: &Rules,
    g: &mut GameState,
    i: usize,
    (src, short): (&str, &str),
    op: &Op,
    blocked: bool,
    why: &mut Option<String>,
) -> Option<LineOutcome> {
    Some(match op {
        Op::Note { .. } | Op::Unparsed { .. } | Op::Else {} | Op::Continue {} | Op::Break {} | Op::Breakpoint {} => {
            unreachable!("passed over, free")
        }
        Op::If { .. } | Op::ElseIf { .. } | Op::While { .. } | Op::UntilDone {} => {
            unreachable!("a block line is checked once")
        }
        // Done: nothing to buy, the day only.
        // 388 for land: done once that much land is owned in all.
        Op::Build { .. } | Op::BuyLand { .. } if held(r, g, op) == Some(true) => LineOutcome::Done,
        Op::Build { building, .. } => build(r, g, building, short, why),
        Op::BuyLand { .. } => buy_land(r, g, short),
        Op::Act { verb: verb @ (Verb::LoadProgram | Verb::LoadInline), target, tab: Some(t), .. }
            if t.at(i as u32) as usize == i
                && !blocked
                && !loading(g, *verb, target.as_deref()).is_some_and(|what| holds_lines(g, &what, i as u32))
                && !(*verb == Verb::LoadProgram
                    && empty_library_line(
                        target.as_deref(),
                        NO_SAVED_PROGRAMS,
                        loadout_named(g, target.as_deref()),
                    )) =>
        {
            // Loading into its own tab: the new lines start at the top (their first runs
            // the next day). Already holding them: done, below.
            if let Some(what) = loading(g, *verb, target.as_deref()) {
                if load_lines(r, g, &what, i as u32).is_ok() {
                    return None;
                }
            }
            LineOutcome::Failed
        }
        Op::Act { .. } => act(r, g, op, i, short, why),
        Op::Set { var, value } => set_line(r, g, var, value, why),
        // 328: a count from a variable at 0 or less: done, the day only.
        Op::Command { count: 0, .. } => LineOutcome::Done,
        // 431: `fund <axis> up to rank K` with the axis at K or above: done, the day only.
        Op::Command { up_to_rank: Some(_), .. } if held(r, g, op) == Some(true) => LineOutcome::Done,
        Op::Command { command, target, .. } => {
            // 351: a grouped command runs its target's row.
            let c = content()
                .line_command(command, target.as_deref())
                .expect("set_program checked; `locked` passes over a removed one");
            if c.pads() {
                pad_line(r, g, c, target.as_deref(), src, short)
            } else {
                execute(r, g, c, src, short, None)
            }
        }
    })
}

/// How a free line passed: why it is locked, if it is; whether it opens a block; whether it is
/// an `else` or `else if` whose chain is already decided.
struct FreeLine {
    lock: Option<String>,
    block: bool,
    decided: bool,
}

/// Passes line `line` (at `depth`) of program `i` without running it (a note, an unparsed
/// line, a `breakpoint`, a decided `else`, a locked line; 463: a `continue` or `break`, which
/// says where) and moves the pointer on.
fn pass_free(
    r: &Rules,
    g: &mut GameState,
    i: usize,
    (line, depth): (usize, u8),
    op: &Op,
    free: FreeLine,
    passed_locked: &mut Vec<usize>,
) {
    let n = g.run.programs[i].entries.len();
    let locked = free.lock.is_some();
    // (413) A locked line fails this pass (a block's body is jumped, no result).
    if let (Some(why), false) = (free.lock, free.block) {
        let result = LineResult {
            kind: ResultKind::Failed,
            outcome: LineOutcome::Failed,
            short: None,
            locked: Some(why),
            why: None,
            runs: Runs::default(),
        };
        g.run.programs[i].results.set(line, result);
        passed_locked.push(line);
    }
    // (456) A locked `else if` ends its chain with no branch run: the false ones above it count.
    if let (Op::ElseIf { .. }, false) = (op, free.decided) {
        let entries = &g.run.programs[i].entries;
        let above = (0..line)
            .rev()
            .find(|&j| entries[j].depth == depth && matches!(entries[j].op, Op::If { .. } | Op::ElseIf { .. }));
        if let Some(b) = above {
            note_skipped(r, g, i, b);
        }
    }
    let to = match op {
        Op::Continue {} | Op::Break {} if !locked => jump_loop(r, g, i, line, matches!(op, Op::Break {})),
        // Locked: the rest of its chain goes with it (438: a locked `else if` too,
        // as the `if` under an `else` it stands for).
        Op::If { .. } | Op::ElseIf { .. } if !free.decided => {
            let to = jump_chain(g, i, line, depth);
            land(r, g, i, line, to, false)
        }
        Op::Else {} | Op::ElseIf { .. } | Op::While { .. } | Op::UntilDone {} => {
            let to = jump_body(g, i, line);
            land(r, g, i, line, to, false)
        }
        _ => land(r, g, i, line, (line + 1) % n, false),
    };
    let p = &mut g.run.programs[i];
    p.step = 0;
    p.entry = to as u32;
    // (413) Back at the top, and this step goes on into the new pass: it starts now.
    // What this step itself marked on the way (a locked line at the bottom, which
    // would otherwise never show red) stays.
    if to == 0 {
        let kept: Vec<_> = passed_locked.iter().filter_map(|&l| p.results.get(l).cloned().map(|x| (l, x))).collect();
        p.results = Default::default();
        for (l, x) in kept {
            p.results.set(l, x);
        }
    }
}

/// Checks a block line, once whatever the processors: its outcome, where the pointer goes and
/// (438) the `else if` a false branch sends it to; `None` for a line that opens no block.
fn check_block(
    r: &Rules,
    g: &mut GameState,
    i: usize,
    (line, depth): (usize, u8),
    op: &Op,
) -> Option<(LineOutcome, usize, Option<u32>)> {
    let next = (line + 1) % g.run.programs[i].entries.len();
    match op {
        Op::If { when } | Op::ElseIf { when } => Some(if holds(r, g, when) {
            (LineOutcome::True, next, None)
        } else {
            let (to, else_if) = false_branch(r, g, i, line, depth);
            (LineOutcome::False, to, else_if)
        }),
        // 311: true, into the body (an empty one: the pointer stays, a wait); false, past it.
        Op::While { when } => Some(if !holds(r, g, when) {
            (LineOutcome::False, jump_body(g, i, line), None)
        } else if body_end(&g.run.programs[i], line) == line + 1 {
            // A wait is a loop too: the light's ↻.
            g.run.today.steps.entry(i as u32).or_default().looped = Some(line as u32);
            (LineOutcome::True, line, None)
        } else {
            (LineOutcome::True, next, None)
        }),
        // 374: into its body, a fresh pass (an empty body: done at once, past it).
        Op::UntilDone {} => {
            g.run.programs[i].unfinished.remove(&(line as u32));
            Some((LineOutcome::Ran, next, None))
        }
        _ => None,
    }
}

/// (413) Records the day's runs of line `line`: its result this pass, and (430) a repeated
/// command line's day in its pass's record (the gutter's segments). `why`: [`LineResult::why`].
fn note_runs(
    g: &mut GameState,
    (i, line): (usize, usize),
    short: &str,
    (shown, why): (LineOutcome, Option<String>),
    day: &Runs,
    count: u32,
) {
    let p = &mut g.run.programs[i];
    // (413) The line's result this pass: a repeated command line's over all its days.
    let mut runs = match p.results.get(line) {
        Some(was) if count > 1 && p.step > 0 && was.locked.is_none() => was.runs,
        _ => Runs::default(),
    };
    runs.runs += day.runs;
    runs.ok += day.ok;
    runs.failed += day.failed;
    runs.skipped += day.skipped;
    runs.full += day.full;
    runs.per_day = day.per_day;
    let short_of = g.run.today.shorts.get(short).cloned();
    // What it was short of says more than the refusal's words.
    let why = why.filter(|_| short_of.is_none());
    p.results.set(line, LineResult { kind: runs.kind(), outcome: shown, short: short_of, locked: None, why, runs });
    if count > 1 {
        // A pass's first day starts its record afresh.
        let rep = p.repeats.entry(line as u32).or_default();
        if p.step == 0 {
            *rep = Repeat::default();
        }
        let bit = if rep.done < u8::BITS { 1 << rep.done } else { 0 };
        if day.did() == 0 && day.failed > 0 {
            rep.failed += 1;
            rep.first_fails |= bit;
        } else if day.did() == 0 {
            // Every run skipped at its cap (417: a `buy`'s done, drawn with the cap's skips).
            if day.full == day.runs {
                rep.full += 1;
            }
            rep.skipped += 1;
            rep.first_skips |= bit;
        } else if day.did() < day.runs {
            rep.partial += 1;
            rep.first_partials |= bit;
        }
        rep.done += 1;
    }
}

/// Program `i`'s step of the day, with `k` processors running on it (430, Matt: processors
/// repeat, they never make a program read faster). Free lines (notes, unparsed and
/// locked lines; a locked `if` with its body and every later branch of its chain, a locked
/// `while` with its body; an `else`, or 438 an `else if`, reached from a branch's body, with
/// its own body; 463: a `continue` or `break`, which moves the pointer: [`jump_loop`]) are
/// passed over until a line that costs the day. An `if`, `while` or
/// `until done:` is checked once and can't fail, and so is an `else if` the branch before
/// it sent the pointer to; a false one jumps its whole body (an `if`'s or `else if`'s onto
/// the chain's next `else if`, or into an `else`'s body, when one follows). Any other line runs once per processor, one run after
/// another, each paying its own costs: the runs end early at a run that finds nothing
/// left to do (done: an `up to N` at its target, a goal already held, no pad left; but a
/// `buy` found full goes on, 417's "bought 1 of 3, at cap") or when a run cuts the
/// program's processors below the runs done. Then the pointer moves once (a repeated
/// command line after `count` days) and every `while` around the line is checked again,
/// once ([`land`]). A whole loop of free lines idles the day.
fn step(r: &Rules, g: &mut GameState, i: usize, src: &str, k: u32) {
    let n = g.run.programs[i].entries.len();
    // (413) The pointer wrapped since the last step: this one starts a new pass.
    let results = &mut g.run.programs[i].results;
    if results.stale {
        results.clear();
    }
    // (413) The locked lines this step passed: a wrap inside the step keeps their results.
    let mut passed_locked: Vec<usize> = Vec::new();
    for _ in 0..n {
        // (438) An `else if` is checked only when the branch before it just sent the pointer
        // here; whichever line this is, the mark is spent.
        let sent = g.run.programs[i].else_if.take() == Some(g.run.programs[i].entry);
        let p = &g.run.programs[i];
        let line = p.entry as usize;
        let op = p.entries[line].op.clone();
        let depth = p.entries[line].depth;
        // (446) An `else` standing where an `else if` waited (an edit): every branch above it
        // was false, so its body runs.
        if sent && matches!(op, Op::Else {}) && p.entries.get(line + 1).is_some_and(|e| e.depth > depth) {
            g.run.programs[i].entry += 1;
            continue;
        }
        let var = p.entries[line].var.clone();
        let short = format!("{src}:{line}");
        // The line's note is today's last run's.
        g.run.today.shorts.remove(&short);
        // A run's outcome, and the tab's tally of runs (display: its light):
        // a failure; a skip (an output would pass its cap, but 417 a `buy`'s is done and
        // counts in full, `load`/`launch pads`
        // with no pad ready, or 395 a `load` into a tab with unsaved edits) or a run that noted a short, neither; anything else in full (a verb with its
        // goal already met is done, like `build ... up to N`).
        // (393) A pad line whose count is a variable at 0 is done as any command's is: in full.
        // (395) A `load` held back by its tab's unsaved edits likewise: its `Done` is no load.
        let held_by = load_blocked(g, i as u32, &op);
        let blocked = held_by.is_some();
        let verb = blocked || pads_line(&op) && !var.as_ref().is_some_and(|v| variables::count(g, v) == 0);
        // 293: a `pick` on a row not reached yet is skipped, not trouble: in full. (405) So is
        // a `fund` line whose project isn't open yet: a wait.
        let pick = matches!(op, Op::Act { verb: Verb::Pick | Verb::Fund, .. });
        // (413) Blocks never fail: no result of their own.
        let block = matches!(op, Op::If { .. } | Op::ElseIf { .. } | Op::While { .. } | Op::UntilDone {});
        // Counts one run in the tab's tally and says how it went (413: as the line's result
        // counts it).
        let mark = |g: &mut GameState, o: LineOutcome| {
            let short_of = g.run.today.shorts.contains_key(&short);
            let t = g.run.today.steps.entry(i as u32).or_default();
            t.taken += 1;
            match o {
                LineOutcome::Failed => {
                    t.failed += 1;
                    ResultKind::Failed
                }
                LineOutcome::Skipped if pick => {
                    t.full += 1;
                    ResultKind::Success
                }
                LineOutcome::Skipped => ResultKind::Skipped,
                LineOutcome::Done if verb => ResultKind::Skipped,
                _ if !short_of => {
                    t.full += 1;
                    ResultKind::Success
                }
                _ => ResultKind::Skipped,
            }
        };
        let next = (line + 1) % n;
        // Free, never run, no outcome: notes, unparsed lines and lines this
        // run hasn't unlocked (programs.md, *Locked lines*). A locked `if` or
        // `while` passes over its body too.
        // An `else` reached here comes from its `if`'s body (a false `if`
        // jumps into its body): it passes over its own body.
        // (438) An `else if` reached the same way (its chain is decided) likewise.
        let is_else_line = matches!(op, Op::Else {}) || (matches!(op, Op::ElseIf { .. }) && !sent);
        // 416: a `breakpoint` is free; its passing is noted for the page.
        if matches!(op, Op::Breakpoint {}) {
            g.run.today.breakpoints.0.push((i as u32, line as u32));
        }
        // 463: `continue` and `break` are free too, once unlocked: locked, they are passed over.
        let free = op.is_text() || is_else_line || op.is_free_control();
        let lock = if op.is_text() || is_else_line { None } else { locked(r, g, &g.run.programs[i].entries[line]) };
        if free || lock.is_some() {
            pass_free(r, g, i, (line, depth), &op, FreeLine { lock, block, decided: is_else_line }, &mut passed_locked);
            continue;
        }
        // 441: a `load` its tab's unsaved edits hold back, noted as it runs (a later line today
        // may leave that tab saved).
        if let Some(tab) = held_by {
            g.run.today.held_loads.0.push((i as u32, line as u32, tab));
        }
        // 328: a variable standing for the line's number reads its value now, once for the day.
        let op = match resolved(r, g, &g.run.programs[i].entries[line]) {
            Cow::Owned(op) => op,
            Cow::Borrowed(_) => op,
        };
        if let Some((outcome, to, send)) = check_block(r, g, i, (line, depth), &op) {
            mark(g, outcome);
            g.run.today.lines.entry(i as u32).or_default().insert(line as u32, outcome);
            g.run.programs[i].results.pass(line, outcome);
            note_pass(r, g, i, line, &op, outcome);
            let to = land(r, g, i, line, to, true);
            let p = &mut g.run.programs[i];
            p.step = 0;
            p.entry = to as u32;
            // (438) The next `else if` is checked only if the pointer did land on it (a
            // `while` around the chain turning false takes it elsewhere).
            p.else_if = send.filter(|&l| l == to as u32);
            p.results.stale |= to == 0;
            return;
        }
        // (430) Any other line runs once per processor running on the program today.
        let buy = matches!(&op, Op::Command { count, .. } if *count > 0) && !pads_line(&op);
        // 431: a Fund line with `up to rank K`: done at its target ends the day's runs, as
        // an `up to N` line's does.
        let ranked = matches!(&op, Op::Command { up_to_rank: Some(_), .. });
        let mut day = Runs::default();
        let (mut any_ran, mut any_failed, mut any_skipped) = (false, false, false);
        let mut last = LineOutcome::Done;
        // 468: the last failed run's reason (470: or why a line did nothing), for the row's hover.
        let mut why = None;
        // A run (`assign processors`) may cut this program's processors: the runs stop at
        // the new count.
        while day.runs < k.min(g.run.programs[i].processors) {
            let Some(outcome) = run_line(r, g, i, (src, &short), &op, blocked, &mut why) else {
                // A load into its own tab: the lines are new, the day's runs end here.
                let tally = g.run.today.steps.entry(i as u32).or_default();
                tally.taken += 1;
                tally.full += 1;
                return;
            };
            // Nothing left to do: the day's runs end here, a later one unmarked (the line
            // did what there was). 417: a `buy` found full is counted, each run.
            // 468: a `set pads` short of its count has switched every pad it can: no later run
            // can do more.
            let spent = outcome == LineOutcome::Failed && matches!(&op, Op::Act { verb: Verb::SetPads, .. });
            let at_rank = ranked && outcome == LineOutcome::Done && held(r, g, &op) == Some(true);
            let ends = (outcome == LineOutcome::Done && (!buy || at_rank)) || spent;
            if ends && day.runs > 0 {
                break;
            }
            let kind = mark(g, outcome);
            day.runs += 1;
            match kind {
                ResultKind::Failed => day.failed += 1,
                ResultKind::Skipped => day.skipped += 1,
                ResultKind::Success | ResultKind::Partial => {
                    day.ok += 1;
                    // 417: a `buy` at its cap (done, nothing bought).
                    if buy && outcome == LineOutcome::Done && !at_rank {
                        day.full += 1;
                    }
                }
            }
            any_ran |= outcome == LineOutcome::Ran;
            any_failed |= outcome == LineOutcome::Failed;
            any_skipped |= outcome == LineOutcome::Skipped;
            last = outcome;
            if ends {
                break;
            }
        }
        day.per_day = day.runs;
        // The day's outcome for the gutter: it ran if any run did, else as its last run went.
        let shown = if any_ran { LineOutcome::Ran } else { last };
        g.run.today.lines.entry(i as u32).or_default().insert(line as u32, shown);
        // 359, 416: what the page stops on, noted now (446: a later line today may load over
        // this tab).
        if super::is_load_line(&g.run.programs[i].entries[line]) {
            // 442: one held back names the tab whose edits held it.
            why = match held_by {
                Some(tab) => Some(super::load_held_why(tab)),
                None if any_failed => {
                    let entry = g.run.programs[i].entries[line].clone();
                    super::load_failure(r, g, i as u32, &entry)
                }
                None => None,
            };
        }
        note_for_page(g, (i as u32, line as u32), shown, &op, &why);
        // 374: for an `until done` pass the line is not done with any run failed or skipped;
        // an `up to N` line by what is owned after the day's runs.
        let passed = if any_failed {
            LineOutcome::Failed
        } else if any_skipped {
            LineOutcome::Skipped
        } else if any_ran {
            LineOutcome::Ran
        } else {
            last
        };
        note_pass(r, g, i, line, &op, passed);
        let count = match &op {
            Op::Command { count, .. } => *count,
            _ => 1,
        };
        // 431: at its rank the line is through, whatever days its count has left.
        let at_rank = ranked && held(r, g, &op) == Some(true);
        note_runs(g, (i, line), &short, (shown, why), &day, count);
        let p = &mut g.run.programs[i];
        p.step += 1;
        // 374: in an `until done` body a failed run moves on to the next line (the
        // pass is already not done), so cheaper lines still go ahead.
        let moves_on =
            any_failed && loops_around(&p.entries, line).iter().any(|&u| matches!(p.entries[u].op, Op::UntilDone {}));
        // A repeated command line stays lit for `count` days. 311: a `while` around it is
        // checked after each day; false, the pass ends there and the pointer leaves the body.
        let through = p.step >= count || moves_on || at_rank;
        let to = land(r, g, i, line, if through { next } else { line }, true);
        if through || to != line {
            let p = &mut g.run.programs[i];
            p.step = 0;
            p.entry = to as u32;
            // (413) Back at the top (a loop going round lands below its block line, never at
            // 0): the pass is over.
            p.results.stale |= to == 0;
        }
        return;
    }
}

/// (328, 466) The line's instruction with its variables' values now in it: its own number's
/// ([`with_var`]) and a `fund` line's `up to`.
pub fn resolved<'a>(r: &Rules, g: &GameState, e: &'a Entry) -> Cow<'a, Op> {
    let mut op = match &e.var {
        Some(v) => Cow::Owned(with_var(r, g, e.op.clone(), v)),
        None => Cow::Borrowed(&e.op),
    };
    if let Op::Act { up_to: Some(UpTo::Var(v)), .. } = &e.op {
        if let Op::Act { up_to, .. } = op.to_mut() {
            *up_to = Some(UpTo::N(variables::count(g, v)));
        }
    }
    op
}

/// (328) The line's own number from variable `v`'s value now, whole and at least 0: a
/// command's count, `build`'s and `buy land`'s `up to`, a verb's amount (`send science`'s down to the
/// funnel's step, at most 100).
fn with_var(r: &Rules, g: &GameState, op: Op, v: &str) -> Op {
    let n = variables::count(g, v);
    match op {
        Op::Command { command, target, up_to_rank, .. } => Op::Command { command, target, count: n, up_to_rank },
        Op::Build { building, up_to: Some(_) } => Op::Build { building, up_to: Some(n) },
        Op::BuyLand { up_to: Some(_) } => Op::BuyLand { up_to: Some(n) },
        Op::Act { verb, target, resource, tab, amount: Some(Amount::N(_)), up_to } => {
            let n = if verb == Verb::SendScience {
                let step = r.p.earth_tech.funnel_step.max(1);
                n.min(100) / step * step
            } else {
                n
            };
            Op::Act { verb, target, resource, tab, amount: Some(Amount::N(n)), up_to }
        }
        // `SET X = X + STEP`: the step's value as it is (not rounded).
        Op::Set { var, value: SetValue::Add(_) } => Op::Set { var, value: SetValue::Add(variables::value(g, v)) },
        Op::Set { var, value: SetValue::Sub(_) } => Op::Set { var, value: SetValue::Sub(variables::value(g, v)) },
        op => op,
    }
}

/// (328) A `SET` line: the variable takes a number, a reading's value now, or itself plus or
/// minus a number. A reading that reads nothing leaves it as it was: failed.
fn set_line(r: &Rules, g: &mut GameState, var: &str, value: &SetValue, why: &mut Option<String>) -> LineOutcome {
    let now = variables::value(g, var);
    let new = match value {
        SetValue::Number(v) => *v,
        SetValue::Reading(w) => match reading(r, g, w) {
            Some(v) => v,
            None => return failed(why, &format!("{} has no value yet", crate::program_text::reading_text(w))),
        },
        SetValue::Add(v) => now.saturating_add(*v),
        SetValue::Sub(v) => now.saturating_sub(*v),
    };
    g.run.variables.insert(var.to_string(), new);
    LineOutcome::Ran
}

/// Each program in order takes one step of its day ([`step`]): its pointer moves at most
/// one costed line, which runs once per processor running on the program (430). The first
/// day `logic_unlock_processors` processors work latches the career's [`LOGIC_FLAG`].
pub fn run(r: &Rules, g: &mut GameState) {
    if !g.career.flags.contains(LOGIC_FLAG) && processors(g) >= r.p.programs.logic_unlock_processors {
        // No unlock to log where Conditional Logic had already opened those lines.
        if !if_unlocked(g) {
            g.note("unlock", LOGIC_FLAG);
        }
        g.career.flags.insert(LOGIC_FLAG.to_string());
    }
    let running = running(g);
    for i in 0..g.run.programs.len() {
        let src = format!("program:{i}");
        // An earlier program's line (`run data_center 0`) may have cut this one's
        // processors today: it runs at the new count.
        let k = running[i].min(g.run.programs[i].processors);
        if k > 0 && !g.run.programs[i].entries.is_empty() {
            step(r, g, i, &src, k);
        }
    }
}
