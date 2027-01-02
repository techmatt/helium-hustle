//! Commands (docs/rules/commands.md): which are open, what one costs and makes, what it does to
//! boredom, and one execution (full cost or nothing, output-cap skips), run by a program's line
//! (`interpreter.rs`). Split from it in 572.

use super::*;
use crate::content::FactorOn;

/// The command's unlock holds now.
pub fn unlocked(g: &GameState, c: &Command) -> bool {
    crate::modules::economy::requirement_met(g, &c.requires)
}

/// Shown: unlocked, or used in any run.
pub fn visible(g: &GameState, c: &Command) -> bool {
    unlocked(g, c) || g.career.used_commands.contains(&c.id)
}

/// (666) Every command's energy cost × this, whatever it is called by: its own price, never what a
/// launch takes (`shipments`).
pub const ENERGY_KEY: &str = "command_energy_cost_mult";

/// The modifier keys [`flows`] reads only behind [`command_factors_may_be_live`]:
/// `fund_cost_mult`, [`ENERGY_KEY`] and the commands' cost and output factors' keys (content's
/// `factors`, 398; its test's list).
#[cfg(test)]
pub(crate) fn guarded_factor_keys() -> impl Iterator<Item = &'static str> {
    let factors = crate::content::content().commands.iter().flat_map(|c| &c.factors);
    ["fund_cost_mult", ENERGY_KEY]
        .into_iter()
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

/// A command's costs and production now: a completed project's in place of its own (513:
/// the Microwave Receiver's Buy Energy), research cost overrides, then its
/// scale modifier on both, then the talents' factors and extras (a Fund's costs ×
/// `fund_cost_mult`), and last the production bonuses on the science it makes (499) and the
/// ideology rank on whatever else of an axis's it makes (515); a Buy command's output takes neither.
/// The science of a boredom tool also takes its axis's tool factor (522, [`tool_scales`]).
pub fn flows(r: &Rules, g: &GameState, c: &Command) -> (BTreeMap<String, Fx>, BTreeMap<String, Fx>) {
    let (costs, produces) = match crate::modules::projects::replaced_command(g, &c.id) {
        Some((_, costs, produces)) => (costs, produces),
        None => (&c.costs, &c.produces),
    };
    flows_of(r, g, c, costs, produces)
}

/// `c`'s own costs `costs` before any factor: with its research cost overrides and what completed
/// projects add (666: a cost's math starts from it).
pub fn base_costs(g: &GameState, c: &Command, costs: &BTreeMap<String, Fx>) -> BTreeMap<String, Fx> {
    let mut costs = costs.clone();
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
    costs
}

/// [`flows`] were `c`'s own amounts `costs` and `produces` (a project that replaces them, before it
/// is done).
pub fn flows_of(
    r: &Rules,
    g: &GameState,
    c: &Command,
    costs: &BTreeMap<String, Fx>,
    produces: &BTreeMap<String, Fx>,
) -> (BTreeMap<String, Fx>, BTreeMap<String, Fx>) {
    let (mut costs, mut produces) = (base_costs(g, c, costs), produces.clone());
    // Insight yield (cortex.md): on what it makes only, not its costs.
    if let Some(v) = produces.get_mut(crate::modules::cortex::INSIGHT) {
        *v = *v * modifier(r, g, crate::modules::cortex::YIELD_KEY);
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
        if let Some(v) = costs.get_mut(crate::modules::economy::ENERGY) {
            *v = *v * modifier(r, g, ENERGY_KEY);
        }
        // 500: a talent's flat cut, off the factored cost, never below 0.
        for f in factors(FactorOn::Cut) {
            if let Some(v) = f.resource.as_deref().and_then(|res| costs.get_mut(res)) {
                *v = (*v - crate::modules::cortex::bonus(g, &f.key)).max(Fx::ZERO);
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
    // (522, Matt) Theorize's science by the Rationalist rank, as a boredom tool.
    if let Some((axis, res)) = tool_scales(c) {
        if let Some(v) = produces.get_mut(res) {
            *v = *v * crate::modules::ideology::tool_factor(r, g, axis);
        }
    }
    // (499, Matt) Bonuses apply to what the player makes, never to what is bought.
    if !c.buys() {
        for (res, v) in &mut produces {
            *v = if res == crate::modules::economy::SCIENCE {
                crate::modules::economy::as_produced(r, g, res, *v)
            } else {
                *v * crate::modules::ideology::output_factor(r, g, res)
            };
        }
    }
    (costs, produces)
}

/// The axis whose boredom tool `c` is, and what its rank scales by `ideology::tool_factor`: Dream's
/// relief, any other's (Theorize's) science (522, Matt). None for a command that is no axis's tool.
pub fn tool_scales(c: &Command) -> Option<(&str, &'static str)> {
    let dream = matches!(c.effect, Some(CommandEffect::Dream));
    c.ideology.as_deref().map(|axis| (axis, if dream { BOREDOM } else { crate::modules::economy::SCIENCE }))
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
/// starts only the daily growth), × the command's own `boredom` factor in content (373, 398;
/// Theorize's relief has one, 522: the same at every rank) and, when it adds boredom, the career's
/// boredom resistance (371).
pub fn flat_boredom(r: &Rules, g: &GameState, c: &Command) -> Fx {
    let mut b = c.boredom;
    for reward in crate::modules::projects::live_rewards(g) {
        if let ProjectReward::BoredomModifiers { command_boredom, .. } = reward {
            if let Some(v) = command_boredom.get(&c.id) {
                b = *v;
            }
        }
    }
    if let Some(key) = boredom_key(c) {
        b = b * modifier(r, g, key);
    }
    if b > Fx::ZERO {
        b = b * crate::modules::career::boredom_resistance(r, g);
    }
    b
}

/// The modifier that scales the command's own flat boredom, up or down (its `boredom` factor row).
pub fn boredom_key(c: &Command) -> Option<&str> {
    c.factors.iter().find(|f| f.on == FactorOn::Boredom).map(|f| f.key.as_str())
}

/// (417) Whether `c`'s group counts a run at its output's cap as done (`buy`): its row's
/// `full_is_done`.
pub fn full_is_done(c: &Command) -> bool {
    c.group.as_deref().is_some_and(group_full_is_done)
}

/// [`full_is_done`] for a line's command word, a group's id (`buy`).
pub fn group_full_is_done(group: &str) -> bool {
    content().command_group(group).is_some_and(|g| g.full_is_done)
}

/// Runs one execution of a command (docs/rules/commands.md, *Running a
/// command*). `src` names the program for the breakdown; a run short of an
/// input notes it under `short`.
/// `only`: the one good a `launch pads` or `load pads` line narrows its effect to; `None`, every pad.
pub fn execute(r: &Rules, g: &mut GameState, c: &Command, src: &str, short: &str, only: Option<&str>) -> LineOutcome {
    if !unlocked(g, c) {
        return LineOutcome::Failed;
    }
    // (658, Matt) With the alert level full there is nothing left to warn of: done, at no cost.
    if c.warns().is_some() && crate::modules::scouts::alert_full(r, g) {
        return LineOutcome::Done;
    }
    let (mut costs, mut produces) = flows(r, g, c);
    // A run whose output would pass a cap doesn't happen (held + output > cap); (525, Matt)
    // Buy Energy's shrinks to what fits, and doesn't happen only with no room at all.
    let no_room = if c.fills_cap {
        crate::modules::economy::full(r, g, &produces)
    } else {
        crate::modules::economy::would_overflow(r, g, &produces)
    };
    // (417, Matt) A `buy <resource>` so is done: nothing to buy.
    // The cap is checked first, so one also short of its costs is done too (the cap wins).
    if full_is_done(c) && no_room {
        return LineOutcome::Done;
    }
    if c.fills_cap && !no_room {
        fit(r, g, &mut costs, &mut produces);
    }
    // Every command needs its full cost, or the execution doesn't happen: no
    // partial runs. Checked first, so a line it can't afford always says what's short.
    if let Some(s) = crate::modules::economy::scarcest(g, &costs) {
        g.run.today.shorts.insert(short.to_string(), s);
        // What it wanted counts, unmet (the day's rate, `Run.day_net`).
        crate::modules::economy::note_unmet(g, &costs);
        return LineOutcome::Failed;
    }
    if no_room {
        return LineOutcome::Skipped;
    }
    for (res, &v) in &costs {
        g.consume(src, res, v);
    }
    let earned = g.run.stats.credits_earned;
    for (res, &v) in &produces {
        crate::modules::income::produce(r, g, src, res, v);
    }
    // 310's read: the credits each command made this run.
    let made = g.run.stats.credits_earned - earned;
    if made > Fx::ZERO {
        let t = crate::state::slot(&mut g.run.stats.command_credits, &c.id);
        *t = t.saturating_add(made);
    }
    g.run.today.ran.0.push(c.id.clone());
    // Boredom counts by command, not program (the Stats view's Boredom section).
    let bsrc = format!("command:{}", c.id);
    let b = flat_boredom(r, g, c);
    if b > Fx::ZERO {
        g.add(BOREDOM, b);
        g.track(&bsrc, BOREDOM, b, Fx::ZERO);
        g.note_boredom(&bsrc, b, b);
    } else if b < Fx::ZERO {
        // A negative flat boredom relieves it (Theorize), never below zero.
        g.relieve_boredom(&bsrc, -b);
    }
    g.career.used_commands.insert(c.id.clone());
    match &c.effect {
        None => {}
        Some(CommandEffect::LoadPads) => crate::modules::shipments::load(r, g, only),
        Some(CommandEffect::LaunchFullPads) => crate::modules::shipments::launch_full(r, g, only),
        Some(CommandEffect::Dream) => crate::modules::dream::dream(r, g),
        Some(CommandEffect::Overclock { target, bonus, duration }) => {
            // Live from today's building pass (after programs).
            let bonus = overclock_bonus(g, *bonus);
            let until_day = g.run.day + u64::from(*duration);
            g.run.overclocks.push(Overclock { target: target.clone(), bonus, until_day });
        }
        Some(CommandEffect::Promote { good }) => crate::modules::demand::promote(r, g, good),
        Some(CommandEffect::Fund { axis }) => crate::modules::ideology::fund(r, g, axis),
        Some(CommandEffect::WarnEarth { alert }) => crate::modules::scouts::warn(r, g, *alert),
    }
    LineOutcome::Ran
}

/// (581) Which output of command `c` has no room now, for a run that was skipped for it.
pub(super) fn no_room(r: &Rules, g: &GameState, c: &Command) -> Option<Said> {
    let (_, produces) = flows(r, g, c);
    let (res, made, room) = crate::modules::economy::overflow(r, g, &produces)?;
    let room = Fill::Had { had: room, need: made };
    Some(say("line.no_room", [("made", Fill::Cost(made)), ("resource", resource(res)), ("room", room)]))
}

/// (525, Matt) Cuts one run's flows to what fits under its products' caps: past a cap, all of
/// them by the share there is room for. So nothing is lost, and each unit costs the same.
fn fit(r: &Rules, g: &GameState, costs: &mut BTreeMap<String, Fx>, produces: &mut BTreeMap<String, Fx>) {
    for res in produces.keys().cloned().collect::<Vec<_>>() {
        let made = produces[&res];
        let Some(room) = crate::modules::economy::room(r, g, &res) else { continue };
        if made > room {
            for v in costs.values_mut().chain(produces.values_mut()) {
                *v = v.mul_div(room, made);
            }
        }
    }
}
