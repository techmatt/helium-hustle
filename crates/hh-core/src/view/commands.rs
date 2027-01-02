//! The Commands list: each command's verb, flows, boredom cost and description with its numbers filled in.

use serde::Serialize;

use std::borrow::Cow;
use std::collections::BTreeMap;

use super::{LineMath, Shown, Text};
use crate::content::{content, CommandEffect};
use crate::fx::Fx;
use crate::modules::programs as program_rules;
use crate::modules::*;
use crate::rules::Rules;
use crate::state::GameState;

#[derive(Debug, Clone, Serialize)]
pub struct CommandView {
    pub id: Text,
    pub name: Text,
    /// Owned only when a placeholder was filled in: an overclock's `{days}` and `{bonus}`, a Fund command's
    /// `{gain}` and `{losses}`, a Promote's and Warn Earth's `{gain}`, Load Pads' `{load}` (the last four left as they stand in the sim
    /// players' view).
    pub description: Cow<'static, str>,
    pub unlocked: bool,
    pub visible: bool,
    /// (376) Unlocked now or at any point this career (`Career.unlocked`): the Programs
    /// editor lists it, grayed while not `unlocked`.
    pub known: bool,
    pub costs: BTreeMap<String, Fx>,
    pub produces: BTreeMap<String, Fx>,
    /// What one run does to boredom now, signed (negative: it relieves),
    /// Dream's relief at the Humanist rank.
    pub boredom: Fx,
    /// A boredom tool's `boredom` as its math (289; Theorize's 499): the base relief, each
    /// upgrade (Dream's Meditation Gardens and the Humanist rank, the talents on it), = the
    /// total. None for every other command.
    pub boredom_math: Shown<Option<LineMath>>,
    /// (489) The credits one run pays as the card shows them: `produces`' credits × the factor
    /// every credit takes (`income::credit_factor`), with the math. None for a command that
    /// makes no credits.
    pub pays: Shown<Option<LineMath>>,
    /// (499) The science one run makes (`produces`' own figure) as its math: its content amount,
    /// what talents add, Theorize's rank (522), then the production bonuses, the Rationalist rank's last. None for Buy Science
    /// and every command that makes none.
    pub science_math: Shown<Option<LineMath>>,
    /// (489) What one Promote adds to its good's demand today, in percentage points, with the
    /// math; none before Market Awareness and for every other command.
    pub promote_math: Shown<Option<LineMath>>,
    /// (513) Buy Energy's credits and energy a run, each with its math; (515) the Insight any
    /// command makes, with the Humanist rank on it; (666) any command's energy cost, while something cuts
    /// every command's. Empty for every other.
    pub flow_math: Shown<BTreeMap<String, LineMath>>,
    /// The axis whose boredom tool it is, if any.
    pub ideology: Option<Text>,
    /// (522) What that axis's rank scales here (`programs::tool_scales`): `boredom` for Dream,
    /// `science` for Theorize. None with no `ideology`.
    pub tool_scales: Option<Text>,
    /// A per-target command folded into one card (docs/rulings/programs.md, the flat
    /// template): its verb (`Buy`, `Promote`, `Fund`, `Overclock`) and its
    /// target's label (the name past the verb). `None` for the rest.
    pub verb: Option<Text>,
    pub target: Option<Text>,
    /// (351) A parameterized command's row (Buy, Promote): its group and target, what a
    /// program line names (`{"command": "buy", "target": "ice"}`). `None` for the rest.
    pub group: Option<Text>,
    pub target_id: Option<Text>,
    /// (393) A pad command (Load Pads, Launch Pads): its program line may name one traded
    /// good (`{"command": "load_pads", "target": "he3"}`), none for every pad.
    pub pads: bool,
    /// (431) A Fund command: its program line may carry `up to rank K`
    /// (`{"command": "fund_humanist", "count": 1, "up_to_rank": 2}`).
    pub rank_target: bool,
}

/// (376) Unlocked now or at any point this career.
pub(super) fn known(g: &GameState, cmd: &crate::content::Command) -> bool {
    program_rules::visible(g, cmd) || g.career.unlocked.commands.contains(&cmd.id)
}

/// Every command, in content order.
pub(super) fn commands(r: &Rules, g: &GameState, next: Option<&GameState>, skip: bool) -> Vec<CommandView> {
    content()
        .commands
        .iter()
        .map(|cmd| {
            let (costs, produces) = program_rules::flows(r, g, cmd);
            // 351: a parameterized command's rows (Buy, Promote) fold under its group's name.
            let group = cmd.group.as_deref().and_then(|g| content().command_group(g));
            let verb = match (&cmd.effect, group) {
                (_, Some(g)) => Some(g.name.as_str()),
                (Some(CommandEffect::Fund { .. }), _) => Some("Fund"),
                (Some(CommandEffect::Overclock { .. }), _) => Some("Overclock"),
                _ => None,
            };
            let target = verb.and_then(|vb| cmd.name.strip_prefix(vb)).map(str::trim);
            let pays = super::Shown::new(skip, "pays", || credit_math(r, g, cmd, &produces));
            let flow_math = super::Shown::new(skip, "flow_math", || flow_math(r, g, cmd, [&costs, &produces]));
            let science = super::Shown::new(skip, "science_math", || science_math(r, g, cmd, &produces));
            CommandView {
                verb,
                target,
                group: cmd.group.as_deref(),
                target_id: cmd.target.as_deref(),
                pads: cmd.pads(),
                rank_target: crate::modules::ideology::fund_axis(cmd).is_some(),
                id: &cmd.id,
                name: &cmd.name,
                description: command_description(r, g, cmd, skip),
                unlocked: program_rules::unlocked(g, cmd),
                visible: program_rules::visible(g, cmd),
                known: known(g, cmd),
                costs,
                produces,
                boredom: program_rules::boredom_effect(r, g, cmd),
                pays,
                science_math: science,
                flow_math,
                promote_math: super::Shown::new(skip, "promote_math", || promote_math(r, g, cmd)),
                boredom_math: super::Shown::new(skip, "boredom_math", || relief_math(r, g, next, cmd)),
                ideology: cmd.ideology.as_deref(),
                tool_scales: program_rules::tool_scales(cmd).map(|x| x.1),
            }
        })
        .collect()
}

/// (513) What one run of Buy Energy costs and makes, as math: its content's figure, what the
/// project that replaces it changes, then the multipliers `programs::flows` puts on it. (515) For
/// a command that makes Insight, that Insight's ([`insight_math`]).
fn flow_math(
    r: &Rules,
    g: &GameState,
    cmd: &crate::content::Command,
    [costs, produces]: [&BTreeMap<String, Fx>; 2],
) -> BTreeMap<String, super::LineMath> {
    use crate::content::FactorOn;
    if !cmd.fills_cap {
        let insight = insight_math(r, g, cmd, produces).map(|m| (cortex::INSIGHT.to_string(), m));
        let energy = energy_math(r, g, cmd, costs).map(|m| (economy::ENERGY.to_string(), m));
        return insight.into_iter().chain(energy).collect();
    }
    let replaced = projects::replaced_command(g, &cmd.id);
    let line = |on: FactorOn, own: &crate::content::Amounts, res: &String, value: Fx| {
        let base = own.get(res).copied().unwrap_or(Fx::ZERO);
        let mut factors = Vec::new();
        if let Some((p, c, m)) = replaced {
            let now = if on == FactorOn::Cost { c } else { m }.get(res).copied().unwrap_or(Fx::ZERO);
            factors.push(super::Factor { label: p.name.clone(), value: now - base, add: true });
        }
        let own_keys = cmd.factors.iter().filter(|f| f.on == on && f.resource.as_ref() == Some(res)).map(|f| &f.key);
        let keys: Vec<&str> = own_keys.map(String::as_str).collect();
        factors.extend(super::stock::key_factors(r, g, &keys));
        (res.clone(), super::LineMath { base, factors, value })
    };
    let cost = costs.iter().map(|(res, &v)| line(FactorOn::Cost, &cmd.costs, res, v));
    let made = produces.iter().map(|(res, &v)| line(FactorOn::Output, &cmd.produces, res, v));
    cost.chain(made).collect()
}

/// The energy one run of `cmd` costs, as math (666), once something cuts every command's: its cost
/// before any factor × its own factors, then `command_energy_cost_mult`'s, as `programs::flows` takes them.
fn energy_math(
    r: &Rules,
    g: &GameState,
    cmd: &crate::content::Command,
    costs: &BTreeMap<String, Fx>,
) -> Option<super::LineMath> {
    let every = super::stock::key_factors(r, g, &[program_rules::ENERGY_KEY]);
    if every.is_empty() {
        return None;
    }
    let own = projects::replaced_command(g, &cmd.id).map_or(&cmd.costs, |(_, costs, _)| costs);
    let base = *program_rules::base_costs(g, cmd, own).get(economy::ENERGY)?;
    let value = *costs.get(economy::ENERGY)?;
    let own = cmd.factors.iter().filter(|f| f.on == crate::content::FactorOn::Cost);
    let own = own.filter(|f| f.resource.as_deref() == Some(economy::ENERGY)).map(|f| f.key.as_str());
    let fund = matches!(cmd.effect, Some(crate::content::CommandEffect::Fund { .. })).then_some("fund_cost_mult");
    let mut factors = super::stock::key_factors(r, g, &fund.into_iter().chain(own).collect::<Vec<_>>());
    factors.extend(every);
    Some(super::LineMath { base, factors, value })
}

/// The Insight one run of `cmd` makes, as math (515), as `programs::flows` takes it: its content
/// amount × the yield's sources, what the Cortex and Earth Tech add, then the Humanist rank on
/// all of it.
fn insight_math(
    r: &Rules,
    g: &GameState,
    cmd: &crate::content::Command,
    produces: &BTreeMap<String, Fx>,
) -> Option<super::LineMath> {
    use crate::content::FactorOn;
    let value = produces.get(cortex::INSIGHT).copied()?;
    let own = cmd.produces.get(cortex::INSIGHT).copied();
    let mut factors = Vec::new();
    if own.is_some() {
        factors.extend(super::stock::key_factors(r, g, &[cortex::YIELD_KEY]));
    }
    let talents = cmd
        .factors
        .iter()
        .filter(|f| f.on == FactorOn::Extra && f.resource.as_deref() == Some(cortex::INSIGHT))
        .fold(Fx::ZERO, |x, f| x + cortex::bonus(g, &f.key));
    let tech = earth_tech::command_add(g, &cmd.id, cortex::INSIGHT);
    let mut adds = [("Cortex", talents), ("Earth Tech", tech)].into_iter().filter(|x| x.1 > Fx::ZERO);
    // A command with no Insight of its own starts from the first thing that gives it some.
    let base = own.or_else(|| adds.next().map(|x| x.1))?;
    factors.extend(adds.map(|(label, value)| super::Factor { label: label.into(), value, add: true }));
    factors.extend(super::stock::output_factor(r, g, cortex::INSIGHT));
    Some(super::LineMath { base, factors, value })
}

/// The credits one run of `cmd` pays, as math (489): its content credits, each factor and
/// addition `programs::flows` puts on them, then the factor every credit takes.
fn credit_math(
    r: &Rules,
    g: &GameState,
    cmd: &crate::content::Command,
    produces: &std::collections::BTreeMap<String, Fx>,
) -> Option<super::LineMath> {
    use crate::content::FactorOn;
    let made = produces.get(economy::CREDITS).copied()?;
    let mut factors = Vec::new();
    let on = |on: FactorOn| {
        cmd.factors.iter().filter(move |f| f.on == on && f.resource.as_deref() == Some(economy::CREDITS))
    };
    for f in on(FactorOn::Output) {
        factors.extend(super::stock::key_factors(r, g, &[&f.key]));
    }
    let mut add = |label: String, value: Fx| {
        if value > Fx::ZERO {
            factors.push(super::Factor { label, value, add: true });
        }
    };
    for f in on(FactorOn::Extra) {
        add("Cortex".into(), cortex::bonus(g, &f.key));
    }
    add("Earth Tech".into(), earth_tech::command_add(g, &cmd.id, economy::CREDITS));
    factors.extend(super::stock::credit_factors(r, g));
    let base = cmd.produces.get(economy::CREDITS).copied().unwrap_or(Fx::ZERO);
    Some(super::LineMath { base, factors, value: made * income::credit_factor(r, g) })
}

/// The science one run of `cmd` makes, as math (499): its content amount, what its `extra`
/// factors add (Introspect's talent), a boredom tool's rank (522: Theorize), then every production
/// bonus on science (`economy::as_produced`), the Rationalist rank's last, as `programs::flows` takes
/// them. Theorize takes that rank twice, so each says what it is on.
pub(super) fn science_math(
    r: &Rules,
    g: &GameState,
    cmd: &crate::content::Command,
    produces: &std::collections::BTreeMap<String, Fx>,
) -> Option<super::LineMath> {
    use crate::content::FactorOn;
    let value = produces.get(economy::SCIENCE).copied().filter(|_| !cmd.buys())?;
    let own = cmd.produces.get(economy::SCIENCE).copied();
    let mut factors = Vec::new();
    let extra = cmd
        .factors
        .iter()
        .filter(|f| f.on == FactorOn::Extra && f.resource.as_deref() == Some(economy::SCIENCE))
        .fold(Fx::ZERO, |x, f| x + cortex::bonus(g, &f.key));
    // A command with no science of its own starts from what its talent adds.
    let base = own.unwrap_or(extra);
    if own.is_some() && extra > Fx::ZERO {
        factors.push(super::Factor { label: "Cortex".into(), value: extra, add: true });
    }
    let tool = program_rules::tool_scales(cmd).filter(|x| x.1 == economy::SCIENCE);
    let on = |f: super::Factor, what: &str| super::Factor { label: format!("{} on {what}", f.label), ..f };
    factors.extend(tool.and_then(|(axis, _)| super::stock::tool_factor(r, g, axis)).map(|f| on(f, &cmd.name)));
    factors.extend(super::stock::key_factors(r, g, &economy::output_keys(economy::SCIENCE)));
    let made = super::stock::output_factor(r, g, economy::SCIENCE);
    factors.extend(made.map(|f| if tool.is_some() { on(f, "all Science made") } else { f }));
    Some(super::LineMath { base, factors, value })
}

/// What one Promote of `good` adds to its demand now (489; `demand::promote`): the demand
/// before and after, on a copy of the market.
fn promoted(r: &Rules, g: &GameState, good: &str) -> Option<(crate::state::Market, crate::state::Market)> {
    let was = g.run.markets.get(good)?.clone();
    Some((was.clone(), demand::promoted(r, g, was)))
}

/// A Promote's gain in points as math: the level's gain (`promote_gap_share` of its gap to `promote_level_max`),
/// the talents on it, the market's swing and what the speculators leave, then what the ones it
/// removes give back or a demand limit takes.
fn promote_math(r: &Rules, g: &GameState, cmd: &crate::content::Command) -> Option<super::LineMath> {
    let Some(CommandEffect::Promote { good }) = &cmd.effect else { return None };
    if !research::reveals_demand(g) {
        return None;
    }
    let (was, now) = promoted(r, g, good)?;
    let points = |x: Fx| x.mul_int(100);
    let base = points((r.p.demand.promote_level_max - was.level) * r.p.demand.promote_gap_share);
    let mut factors = super::stock::key_factors(r, g, &["promote_effectiveness_mult"]);
    let mut factor = |label: &str, value: Fx, add: bool| {
        factors.push(super::Factor { label: label.into(), value, add });
    };
    let kept = speculators::kept(r, was.speculators);
    factor("the market's own rise and fall", was.swing, false);
    if kept != Fx::ONE {
        factor("what the speculators leave", kept, false);
    }
    let value = points(now.demand - was.demand);
    let rest = value - points((now.level - was.level) * was.swing * kept);
    // A thousandth of a point is the rounding's.
    if rest > Fx::ONE.mul_ratio(1, 1000) {
        factor("speculators it removes", rest, true);
    } else if rest < -Fx::ONE.mul_ratio(1, 1000) {
        factor("demand's limit", rest, true);
    }
    Some(super::LineMath { base, factors, value })
}

/// A boredom tool's relief as its math (289; negative: boredom removed). Dream's
/// (`dream::relief`): the base relief, each building adding to every Dream (the Meditation
/// Gardens owned, at their effectiveness: 587, its direction read from the day ahead, `next`),
/// the Humanist rank and `dream_relief_mult`'s sources, = the total. Theorize's (499; `programs::flat_boredom`): its row's and its `boredom` factor's
/// sources, no rank (522). None for a command that relieves none, or whose relief nothing scales.
pub(super) fn relief_math(
    r: &Rules,
    g: &GameState,
    next: Option<&GameState>,
    cmd: &crate::content::Command,
) -> Option<super::LineMath> {
    use super::Factor;
    if !matches!(cmd.effect, Some(CommandEffect::Dream)) {
        let value = program_rules::flat_boredom(r, g, cmd);
        let key = program_rules::boredom_key(cmd).filter(|_| value < Fx::ZERO)?;
        let factors = super::stock::key_factors(r, g, &[key]);
        return Some(super::LineMath { base: cmd.boredom, factors, value });
    }
    let mut factors = Vec::new();
    for b in &content().buildings {
        let n = g.owned(&b.id);
        if let Some(amount) = dream::garden_amount(b).filter(|_| n > 0) {
            let count = if n == 1 { format!("1 {}", b.name) } else { format!("{n} {}s", b.name) };
            let value = -(amount.mul_int(i64::from(n)) * dream::effectiveness(g));
            let label = super::stock::gardens_note(g, next, &count).unwrap_or(count);
            factors.push(Factor { label, value, add: true });
        }
    }
    factors.extend(super::stock::tool_factor(r, g, crate::content::HUMANIST));
    factors.extend(super::stock::key_factors(r, g, &["dream_relief_mult"]));
    Some(super::LineMath { base: -r.p.dream.relief, factors, value: -dream::relief(r, g) })
}

/// A command's description with its numbers filled in: an overclock's `{days}`, its fixed
/// duration ("4 days", "1 day"), and `{bonus}`, what one run is worth now ("5%"); a Fund's `{gain}` and `{losses}`, what one run adds and
/// takes now (489, Matt; the Ideologies panel's figures: `ideology::fund_push`, `fund_taken`);
/// a Promote's `{gain}`, the points of demand one run adds now; (658) Warn Earth's `{gain}`, the alert level one
/// run adds now; Load Pads' `{load}`, the cargo one Load places. `skip`: the sim players' view keeps those four
/// templates as they are.
fn command_description(
    r: &Rules,
    g: &GameState,
    cmd: &'static crate::content::Command,
    skip: bool,
) -> Cow<'static, str> {
    use super::numbers::hundredths as two;
    match &cmd.effect {
        Some(CommandEffect::Fund { axis }) if !skip => {
            let taken: Vec<(String, String)> = crate::content::AXES
                .iter()
                .filter(|a| *a != axis)
                .map(|a| (super::numbers::capitalize(a), two(ideology::fund_taken(r, g, a))))
                .collect();
            let losses = match taken.as_slice() {
                [(a, x), (b, y)] if x == y => format!("your {a} and {b} scores each fall by {x}"),
                _ => super::effects::listed(
                    &taken.iter().map(|(a, x)| format!("your {a} score falls by {x}")).collect::<Vec<_>>(),
                ),
            };
            let gain = two(ideology::fund_push(r, g, axis));
            Cow::Owned(cmd.description.replace("{gain}", &gain).replace("{losses}", &losses))
        }
        Some(CommandEffect::Promote { good }) if !skip => {
            let gain = promoted(r, g, good).map_or(Fx::ZERO, |(was, now)| (now.demand - was.demand).mul_int(100));
            let gain = two(gain);
            let text = cmd.description.replace("{gain}", &gain);
            Cow::Owned(if gain == "1" { text.replace("percentage points", "percentage point") } else { text })
        }
        Some(CommandEffect::Overclock { bonus, duration, .. }) => {
            let days = if *duration == 1 { "1 day".to_string() } else { format!("{duration} days") };
            let bonus = super::numbers::trimmed(program_rules::overclock_bonus(g, *bonus).mul_int(100));
            Cow::Owned(cmd.description.replace("{days}", &days).replace("{bonus}", &format!("{bonus}%")))
        }
        Some(CommandEffect::WarnEarth { alert }) if !skip => {
            Cow::Owned(cmd.description.replace("{gain}", &two(scouts::warn_gain(r, g, *alert))))
        }
        // 513: what one Load places in all.
        Some(CommandEffect::LoadPads) if !skip => {
            let load = super::numbers::trimmed(shipments::load_amount(r, g));
            Cow::Owned(cmd.description.replace("{load}", &load))
        }
        _ => Cow::Borrowed(&cmd.description),
    }
}
