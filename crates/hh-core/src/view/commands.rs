//! The Commands list: each command's verb, flows, boredom cost and description with its numbers filled in.

use std::borrow::Cow;

use super::CommandView;
use crate::content::{content, CommandEffect};
use crate::modules::programs as program_rules;
use crate::modules::*;
use crate::rules::Rules;
use crate::state::GameState;

/// Every command, in content order.
pub(super) fn commands(r: &Rules, g: &GameState, skip: bool) -> Vec<CommandView> {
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
            CommandView {
                verb,
                target,
                group: cmd.group.as_deref(),
                target_id: cmd.target.as_deref(),
                pads: cmd.pads(),
                rank_target: crate::modules::ideology::fund_axis(cmd).is_some(),
                id: &cmd.id,
                name: &cmd.name,
                description: command_description(r, g, cmd),
                unlocked: program_rules::unlocked(g, cmd),
                visible: program_rules::visible(g, cmd),
                known: program_rules::visible(g, cmd) || g.career.unlocked.commands.contains(&cmd.id),
                costs,
                produces,
                boredom: program_rules::boredom_effect(r, g, cmd),
                boredom_math: super::Shown::new(skip, "boredom_math", || dream_math(r, g, cmd)),
                ideology: cmd.ideology.as_deref(),
            }
        })
        .collect()
}

/// Dream's relief as its math (289; `dream::relief`): the base relief, each building adding
/// to every Dream (the Meditation Gardens, all copies working), the Humanist modifier and
/// `dream_relief_mult`'s sources, = the total (negative: boredom removed). None for every
/// other command.
fn dream_math(r: &Rules, g: &GameState, cmd: &crate::content::Command) -> Option<super::LineMath> {
    use super::Factor;
    if !matches!(cmd.effect, Some(CommandEffect::Dream)) {
        return None;
    }
    let mut factors = Vec::new();
    for b in &content().buildings {
        for e in &b.effects {
            if let crate::content::BuildingEffect::DreamRelief { amount } = e {
                let n = g.working(&b.id);
                if n > 0 {
                    let label = if n == 1 { format!("1 {}", b.name) } else { format!("{n} {}s", b.name) };
                    factors.push(Factor { label, value: -amount.mul_int(i64::from(n)), divide: false, add: true });
                }
            }
        }
    }
    let m = ideology::modifier(r, g, crate::content::HUMANIST);
    if m != crate::fx::Fx::ONE {
        let label = format!("Humanist rank {}", ideology::rank(r, g, crate::content::HUMANIST));
        factors.push(Factor { label, value: m, divide: false, add: false });
    }
    factors.extend(super::stock::key_factors(r, g, &["dream_relief_mult"]));
    Some(super::LineMath { base: -r.p.dream.relief, factors, value: -dream::relief(r, g) })
}

/// A command's description with its numbers filled in: an overclock's `{days}`, its fixed
/// duration ("4 days", "1 day"); a Fund's `{gain}` and `{loss}` (429, Matt), the config's
/// `fund_push` and `fund_push × fund_cross_penalty`: what one Fund adds and takes before any
/// modifier (the Ideologies panel shows each fund's figures as they stand).
fn command_description(r: &Rules, g: &GameState, cmd: &'static crate::content::Command) -> Cow<'static, str> {
    match &cmd.effect {
        Some(CommandEffect::Fund { .. }) => {
            let p = &r.p.ideology;
            let (gain, loss) = (p.fund_push, p.fund_push * p.fund_cross_penalty);
            Cow::Owned(
                cmd.description
                    .replace("{gain}", &super::numbers::trimmed(gain))
                    .replace("{loss}", &super::numbers::trimmed(loss)),
            )
        }
        Some(CommandEffect::Overclock { duration, .. }) => {
            let n = program_rules::overclock_days(g, *duration);
            let days = if n == 1 { "1 day".to_string() } else { format!("{n} days") };
            Cow::Owned(cmd.description.replace("{days}", &days))
        }
        _ => Cow::Borrowed(&cmd.description),
    }
}
