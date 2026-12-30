//! What a command's step is worth and what boredom costs: relief, the price of a point of it,
//! the growth near the cap (docs/generalist-programs.md).

use super::*;

/// Whether a Dream step (command `dream`) is worth more than the earner's (277): its relief
/// at [`boredom_price`] less its costs (energy at `ENERGY_VALUE`, the rest at buy prices).
pub(super) fn dream_pays(v: &View, dream: &str) -> bool {
    let price = boredom_price(v);
    let cost = v.commands.iter().find(|c| c.id == dream).map_or(Fx::ZERO, |c| {
        c.costs
            .iter()
            .fold(Fx::ZERO, |a, (r, n)| a + if r == "energy" { n.mul_int(ENERGY_VALUE) } else { *n * unit_price(r) })
    });
    let worth = (-command_boredom(v, dream)) * price - cost;
    let earn = earner_cmd(v).map_or(Fx::ZERO, |c| step_worth(v, c, price));
    worth > earn.max(Fx::ZERO)
}

/// Dream steps a day the boredom tool program runs (277: the Meditation Garden's worth).
pub(super) fn dreams_a_day(v: &View) -> Fx {
    let d = roles::dream();
    v.programs
        .iter()
        .filter(|x| x.entries.iter().any(|e| e.command_id() == Some(d)))
        .map(|x| Fx::from_int(i64::from(x.processors)))
        .fold(Fx::ZERO, |a, x| a + x)
}

/// Steps a day the player's own programs run command `id`: each program's processors by the line's share of
/// its counts (537: read off the resource's income, Buy Power was credited with all the panels made).
pub(super) fn programmed(v: &View, id: &str) -> Fx {
    v.programs.iter().fold(Fx::ZERO, |a, x| {
        let count = |own: bool| -> i64 {
            x.entries.iter().filter(|e| !own || e.command_id() == Some(id)).map(|e| i64::from(e.count())).sum()
        };
        a + Fx::from_int(i64::from(x.processors)).mul_ratio(count(true), count(false).max(1))
    })
}

/// What a copy of `b` adds to each Dream's relief now: [`dream_relief`] at the Gardens'
/// effectiveness (587).
pub(super) fn dream_relief_now(b: &BuildingView) -> Fx {
    dream_relief(b.id) * b.effectiveness.unwrap_or(Fx::ONE)
}

/// What a copy of building `id` adds to each Dream's relief at full effectiveness (the
/// Meditation Garden's).
pub(super) fn dream_relief(id: &str) -> Fx {
    content().building(id).map_or(Fx::ZERO, |b| {
        b.effects
            .iter()
            .filter_map(|e| match e {
                BuildingEffect::DreamRelief { amount } => Some(*amount),
                _ => None,
            })
            .fold(Fx::ZERO, |a, x| a + x)
    })
}

/// What a working copy of building `id` takes off boredom a day (361: the Recreation Dome's
/// cut), its axis's tool factor in.
pub(crate) fn daily_relief(v: &View, id: &str) -> Fx {
    content().building(id).map_or(Fx::ZERO, |b| {
        let per = b
            .effects
            .iter()
            .filter_map(|e| match e {
                BuildingEffect::BoredomRelief { amount } => Some(*amount),
                _ => None,
            })
            .fold(Fx::ZERO, |a, x| a + x);
        let m = b.ideology.as_deref().and_then(|a| v.ideology.iter().find(|x| x.axis == a)).map_or(Fx::ONE, |x| x.tool);
        per * m
    })
}

/// Steps a day command `id` runs now, read off the day's rate of what it makes over what a
/// step makes (291; its yield's multipliers count as more steps, so its costs read high).
pub(super) fn steps_a_day(v: &View, id: &str) -> Fx {
    content().command(id).and_then(|c| c.produces.iter().find(|(_, n)| **n > Fx::ZERO)).map_or(Fx::ZERO, |(r, n)| {
        v.resources.iter().find(|x| x.id == *r).map_or(Fx::ZERO, |x| x.per_day.max(Fx::ZERO)) / *n
    })
}

/// Credits a day one project reward is worth now (291), each kind as the rest of the generalist
/// prices it; `projects.rs` prices the kinds that hang on the runs to come.
/// - `sell_excess`: what the cap throws away a day, at the reward's price.
/// - Insight yield ×m: the Insight made a day × (m − 1), at [`INSIGHT_VALUE`].
/// - A command's extra costs, and a change to its boredom: its steps a day at buy prices and
///   at [`boredom_price`].
/// - `produce_per_day`: its amount before modifiers, at [`made_price`].
/// - `replace_command` (513): what the output of its programmed steps a day costs less.
pub(super) fn reward_gain(v: &View, reward: &ProjectReward) -> Fx {
    let per_day = |res: &str| v.resources.iter().find(|x| x.id == res);
    match reward {
        ProjectReward::SellExcess { resource, credits } => {
            per_day(resource).map_or(Fx::ZERO, |x| x.overflow * *credits)
        }
        ProjectReward::Modifier { key, value } if key == hh_core::modules::cortex::YIELD_KEY => {
            per_day("insight").map_or(Fx::ZERO, |x| x.per_day.max(Fx::ZERO))
                * (*value - Fx::ONE)
                * Fx::from_int(INSIGHT_VALUE)
        }
        ProjectReward::CommandCosts { command, costs } => {
            let step = costs.iter().fold(Fx::ZERO, |a, (r, n)| a + *n * unit_price(r));
            -(steps_a_day(v, command) * step)
        }
        ProjectReward::BoredomModifiers { command_boredom, .. } => {
            let price = boredom_price(v);
            command_boredom.iter().fold(Fx::ZERO, |a, (c, x)| a - steps_a_day(v, c) * *x * price)
        }
        ProjectReward::ProducePerDay { resource, amount } => *amount * made_price(v, resource),
        ProjectReward::ReplaceCommand { command, costs, produces } => {
            let Some(c) = content().command(command) else { return Fx::ZERO };
            let paid = |x: &BTreeMap<String, Fx>| x.iter().fold(Fx::ZERO, |a, (r, n)| a + *n * unit_price(r));
            let made = |x: &BTreeMap<String, Fx>| x.values().fold(Fx::ZERO, |a, n| a + *n).max(Fx::EPSILON);
            programmed(v, command) * (paid(&c.costs) - paid(costs) * made(&c.produces) / made(produces))
        }
        _ => Fx::ZERO,
    }
}

/// `res`'s price as a project's cost of it is counted: its buy
/// price, or [`MADE_SHARE`] of it once a building makes it.
fn made_price(v: &View, res: &str) -> Fx {
    if owns_maker(v, res) {
        unit_price(res).mul_int(MADE_SHARE) / Fx::from_int(100)
    } else {
        unit_price(res)
    }
}

/// The credits one step of command `c` makes: the engine's figure now, read off the view's
/// command (its research and talents in), content's for one the view doesn't hold.
pub(super) fn step_credits(v: &View, c: &hh_core::content::Command) -> Fx {
    let now = v.commands.iter().find(|x| x.id == c.id).and_then(|x| x.produces.get("credits"));
    now.or_else(|| c.produces.get("credits")).copied().unwrap_or(Fx::ZERO)
}

/// A credit command's step in credits: its credits, less its costs but energy at their buy
/// prices, less the boredom it adds at `price` a point ([`boredom_price`], 277).
pub(super) fn step_worth(v: &View, c: &hh_core::content::Command, price: Fx) -> Fx {
    step_credits(v, c)
        - c.costs.iter().filter(|(r, _)| *r != "energy").map(|(r, n)| *n * unit_price(r)).fold(Fx::ZERO, |a, x| a + x)
        - command_boredom(v, &c.id).max(Fx::ZERO) * price
}

/// What one run of command `id` does to boredom now, signed (the view's; Dream's relief
/// negative, gardens and the axis's rank included).
pub(super) fn command_boredom(v: &View, id: &str) -> Fx {
    v.commands.iter().find(|c| c.id == id).map_or(Fx::ZERO, |c| c.boredom)
}

/// Credits a point of boredom is worth in Act 2 (277; none in Act 1, which is a tutorial and
/// not a balance target): boredom is the run's clock, so a point brings the forced
/// retirement, and its years-long gap, nearer by a day over the day's boredom at the run's
/// end, and a day of this run earns its average so far. The day's boredom is growth plus what
/// commands added a day on average this run (their relief not counted); at the run's end
/// (430, [`end_growth`]) the growth is the phase boredom reaches its cap in, read from the
/// config's phases at today's modifiers, never less than today's. (Priced at today's growth,
/// a run's first 200 days at 0.1 a day valued a point ten times what it costs at the end:
/// Act 2 runs idled at 1 credit a day for 500-600 days rather than sell cloud compute.)
pub(super) fn boredom_price(v: &View) -> Fx {
    if v.earth_tech.is_none() || v.day == 0 {
        return Fx::ZERO;
    }
    let mult = BOREDOM_VALUE.with(std::cell::Cell::get);
    let days = Fx::from_int(v.day as i64);
    let added = v
        .boredom
        .sources
        .iter()
        .filter(|(s, _, x)| s.starts_with("command:") && *x > Fx::ZERO)
        .fold(Fx::ZERO, |a, (_, _, x)| a + *x);
    // Saturating (345): escalation saturates the rate at `Fx::MAX` deep into a long run.
    let net = end_growth(v).saturating_add(added / days);
    if net <= Fx::ZERO {
        return Fx::ZERO;
    }
    ((v.run_stats.credits_earned / days) / net).mul_int(mult) / Fx::from_int(100)
}

/// The growth a day when boredom would reach its cap (430): the config's phases from today
/// on, each at today's multiplier on its base rate (the phase rate today over its base),
/// commands' boredom a day so far added, walked until the cap; today's growth if that is more
/// (escalation past the last phase is not forecast), or with no cap or no phases.
pub(super) fn end_growth(v: &View) -> Fx {
    let now = v.boredom.rate;
    let Some(cap) = v.boredom.cap else { return now };
    BOREDOM_PHASES.with(|p| {
        let p = p.borrow();
        let i = (v.boredom.phase as usize).saturating_sub(1);
        let Some(&(_, base)) = p.get(i).filter(|(_, b)| *b > Fx::ZERO) else { return now };
        let days = Fx::from_int(i64::try_from(v.day.max(1)).unwrap_or(i64::MAX));
        let added = v
            .boredom
            .sources
            .iter()
            .filter(|(s, _, x)| s.starts_with("command:") && *x > Fx::ZERO)
            .fold(Fx::ZERO, |a, (_, _, x)| a + *x)
            / days;
        let (mut day, mut amount) = (v.day, v.boredom.amount);
        for (k, &(_, rate)) in p.iter().enumerate().skip(i) {
            // Today's phase at today's rate; a later one at its base rate times today's
            // multiplier. Checked (345): escalation can saturate today's rate at `Fx::MAX`.
            let growth = if k == i { now } else { rate.checked_mul(now).map_or(Fx::MAX, |x| x / base) };
            let Some(&(next, _)) = p.get(k + 1) else { return growth.max(now) };
            let span = i64::try_from(next.saturating_sub(day)).unwrap_or(i64::MAX).min(1_000_000);
            let grown = growth.saturating_add(added).checked_mul(Fx::from_int(span)).unwrap_or(Fx::MAX);
            amount = amount.saturating_add(grown);
            if amount >= cap {
                return growth.max(now);
            }
            day = next;
        }
        now
    })
}

thread_local! {
    /// The `boredom_value` knob (378, percent): [`boredom_price`] × it / 100. Set by the player
    /// at each look, as `cases::set_barred`; a career plays on one thread.
    static BOREDOM_VALUE: std::cell::Cell<i64> = const { std::cell::Cell::new(100) };
    /// The boredom module's phases from the config (430: each phase's first run day and base
    /// rate), for [`end_growth`]. Set by the player at each look.
    static BOREDOM_PHASES: std::cell::RefCell<Vec<(u64, Fx)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Sets the `boredom_value` knob's percent for [`boredom_price`].
pub(super) fn set_boredom_value(percent: i64) {
    BOREDOM_VALUE.with(|x| x.set(percent));
}

/// Sets the boredom phases [`end_growth`] reads (each phase's first day and base rate).
pub(super) fn set_boredom_phases(phases: Vec<(u64, Fx)>) {
    BOREDOM_PHASES.with(|x| *x.borrow_mut() = phases);
}
