//! The Ideologies panel's effect list (242): every effect in force that comes from an
//! ideology rank, each with the numbers its formula is shown from. The rules stay in
//! their modules; this reads them (docs/rules/ideology.md).

use serde::Serialize;

use super::Text;
use crate::content::{content, BuildingEffect, CommandEffect, AXES};
use crate::fx::Fx;
use crate::modules::{cortex, earth_tech, economy, ideology, programs};
use crate::rules::Rules;
use crate::state::GameState;

/// One effect in force. `kind` says how to read the numbers:
///
/// - `price`: a tagged building's next copy, or a tagged research category's items (the
///   Abstract Theorems, 361), cost `value` (= 1 ÷ m) times its price, rounded to whole
///   units; `factor` = m = `step ^ rank`.
/// - `cap`: a boredom tool building's boredom cap × `value` (= m = `step ^ rank`).
/// - `relief`: a boredom tool command's relief, or a building's daily cut (the Dome, 361),
///   × `value` (= m = `step ^ rank`).
/// - `passive`: an axis's milestone passive (283), on while its rank is at least `rank`
///   (`passive_rank`): `subject` × `value`.
/// - `insight`: Insight yield × `value` = 1 + `step` × `rank` (positive Humanist ranks).
/// - `focus`: the ideology part of Earth Tech's Focus share of passive (control), `value` =
///   `step` × `rank` (positive ranks summed over the axes, at most 1; the Earth Tech
///   record's base is not ideology's, 246); no axis.
/// - `active`: Rationalist's part of Earth Tech's Active multiplier, `value` = 1 + `step` ×
///   `rank` (positive Rationalist ranks; a Cortex Theorem's per-rank part is told on the
///   Cortex, 266).
/// - `concern`: Earth concern + `value` a day = `step` (`concern_per_rank`) × `rank` × `factor`
///   (`earth_concern_growth_mult`: Cortex talents, Society's track passive), once the concern bar has appeared.
/// - `fade`: through the retirement gap every score halves each `value` days = `step`
///   (`half_life_days`) × `factor` (Friends Everywhere's modifier); no axis. Once
///   Retirement is open.
/// - `fade_talent`: beside `fade` while the Cortex's `ideology_gap_decay_mult` isn't 1: each
///   gap day's loss × `value`; no axis.
#[derive(Debug, Clone, Serialize)]
pub struct IdeologyEffect {
    pub axis: Option<Text>,
    pub kind: Text,
    /// The building or command it acts on, by name.
    pub subject: Option<Text>,
    pub value: Fx,
    pub rank: i64,
    pub step: Fx,
    pub factor: Fx,
}

fn row(axis: Option<Text>, kind: Text, subject: Option<Text>, value: Fx, rank: i64, step: Fx) -> IdeologyEffect {
    IdeologyEffect { axis, kind, subject, value, rank, step, factor: Fx::ONE }
}

/// The effects in force now, in axis order, then the ones of no axis. Only what the
/// player has seen is named: a tagged building or tool not yet visible is left out (ui.md,
/// nothing upcoming telegraphed), as are Insight before the Cortex and Earth Tech before
/// Act 2.
pub(super) fn effects(r: &Rules, g: &GameState) -> Vec<IdeologyEffect> {
    let c = content();
    let p = &r.p.ideology;
    let mut v = Vec::new();
    for &a in AXES {
        let rank = ideology::rank(r, g, a);
        let m = ideology::modifier_at(r, rank);
        if rank != 0 {
            for b in c.buildings.iter().filter(|b| b.ideology.as_deref() == Some(a) && economy::visible(g, b)) {
                // The factor `economy::price` takes (then rounds the price to whole units).
                v.push(IdeologyEffect {
                    factor: m,
                    ..row(Some(a), "price", Some(&b.name), Fx::ONE / m, rank, p.rank_multiplier)
                });
            }
            for b in c.buildings.iter().filter(|b| b.ideology.as_deref() == Some(a) && economy::visible(g, b)) {
                let tool = b
                    .effects
                    .iter()
                    .any(|e| matches!(e, BuildingEffect::Store { resource, .. } if resource == economy::BOREDOM));
                if tool {
                    v.push(row(Some(a), "cap", Some(&b.name), m, rank, p.rank_multiplier));
                }
                // 361: its daily cut × m (boredom.rs `building_relief_of`).
                if b.effects.iter().any(|e| matches!(e, BuildingEffect::BoredomRelief { .. })) {
                    v.push(row(Some(a), "relief", Some(&b.name), m, rank, p.rank_multiplier));
                }
            }
            // 361: tagged research's science price ÷ m, whole units (research.rs `price`), one
            // row for the axis's shown tagged research (the Abstract Theorems), named by its
            // category in the singular (the panel pluralizes a price's subject).
            let shown =
                c.research.iter().find(|x| x.ideology.as_deref() == Some(a) && crate::modules::research::visible(g, x));
            if let Some(x) = shown {
                v.push(IdeologyEffect {
                    factor: m,
                    ..row(
                        Some(a),
                        "price",
                        Some(x.category.trim_end_matches('s')),
                        Fx::ONE / m,
                        rank,
                        p.rank_multiplier,
                    )
                });
            }
            // Dream's relief is always ×m (dream.rs); a flat relief only while it is one
            // (a project may set a command's boredom to none, interpreter.rs `flat_boredom`).
            for cmd in c.commands.iter().filter(|x| x.ideology.as_deref() == Some(a) && programs::visible(g, x)) {
                let dream = matches!(cmd.effect, Some(CommandEffect::Dream));
                if dream || programs::flat_boredom(r, g, cmd) < Fx::ZERO {
                    v.push(row(Some(a), "relief", Some(&cmd.name), m, rank, p.rank_multiplier));
                }
            }
        }
        // The milestone passive (283; crate::modifiers, `Source::Ideology`), while on.
        if ideology::passive_on(r, g, a) {
            for (key, &x) in p.passives.get(a).into_iter().flatten() {
                v.push(row(Some(a), "passive", Some(passive_subject(key)), x, p.passive_rank, Fx::ZERO));
            }
        }
        if a == cortex::YIELD_AXIS && rank > 0 && cortex::unlocked(g) {
            v.push(row(
                Some(a),
                "insight",
                None,
                cortex::humanist_factor(r, g),
                rank,
                r.p.cortex.humanist_yield_per_rank,
            ));
        }
        if a == earth_tech::RATIONALIST && rank > 0 && earth_tech::active(g) {
            v.push(row(
                Some(a),
                "active",
                None,
                earth_tech::rationalist_active(r, rank),
                rank,
                r.p.earth_tech.rationalist_active_per_rank,
            ));
        }
        // Earth concern a day from the axis's positive ranks (its term of scouts.rs
        // `concern_terms`), once the concern bar has appeared and the first scout has come
        // (329: before it Space has no Alert card to name).
        let per = r.p.scouts.concern_per_rank.get(a).copied().unwrap_or(Fx::ZERO);
        let seen = g.career.flags.contains(crate::modules::scouts::SEEN_FLAG);
        let bar = g.saga.timeline.as_ref().map(|t| &t.swarm).filter(|sw| seen && sw.concern_since.is_some());
        let term = bar.filter(|_| per > Fx::ZERO).and_then(|sw| {
            crate::modules::scouts::concern_terms(r, g, sw).into_iter().find_map(|(t, x)| match t {
                crate::modules::scouts::ConcernTerm::Rank { axis, .. } if axis == a => Some(x),
                _ => None,
            })
        });
        if let Some(x) = term {
            let talents = crate::modifiers::modifier(r, g, "earth_concern_growth_mult");
            v.push(IdeologyEffect { factor: talents, ..row(Some(a), "concern", None, x * talents, rank, per) });
        }
    }
    // Focus moves passive only to ticked tracks (earth_tech.rs: none ticked, nothing moves).
    if earth_tech::active(g) && !earth_tech::checked(r, g).is_empty() {
        let ranks: i64 = AXES.iter().map(|a| ideology::rank(r, g, a).max(0)).sum();
        if ranks > 0 {
            v.push(row(None, "focus", None, earth_tech::focus_rank_share(r, g), ranks, r.p.earth_tech.focus_per_rank));
        }
    }
    // The gap's fade, once Retirement is open (nothing upcoming telegraphed).
    if g.run.enabled_panels.contains(crate::modules::career::RETIREMENT_PANEL) || g.career.retirements > 0 {
        let half = ideology::half_life(r, g);
        v.push(IdeologyEffect {
            factor: crate::modifiers::modifier(r, g, ideology::HALF_LIFE_KEY),
            ..row(None, "fade", None, half, 0, p.half_life_days)
        });
        let talents = crate::modifiers::modifier(r, g, "ideology_gap_decay_mult");
        if talents != Fx::ONE {
            v.push(row(None, "fade_talent", None, talents, 0, Fx::ZERO));
        }
    }
    v
}

/// A milestone passive's modifier key in words (`modifiers::display_name`; the key itself
/// otherwise).
pub(super) fn passive_subject(key: &str) -> Text {
    crate::modifiers::display_name(key)
        .or_else(|| crate::content::MODIFIER_KEYS.iter().find(|k| **k == key).copied())
        .unwrap_or("?")
}

/// One milestone slot on an axis's card (283): `rank`; `revealed` once any timeline's rank
/// on the axis reached it (the career-wide record, `Saga::ideology_record`); `on` while the
/// current rank is at least it; `text` what it gives, only once revealed (the card shows
/// "??" without it), but "Requires Act 3" always for a slot with nothing in it (15 and 20),
/// which is never `on`.
#[derive(Debug, Clone, Serialize)]
pub struct MilestoneView {
    pub rank: i64,
    pub revealed: bool,
    pub on: bool,
    pub text: Option<String>,
    /// What the slot gives, revealed or not, for Cheats' reveal (P8, Matt, Dec 7; 289: display
    /// only); none for a slot with nothing in it, whose `text` always says "Requires Act 3".
    pub cheat_text: Option<String>,
    /// The short label under the slot's circle on the card's track (349): the project's name,
    /// the passive's effect, or "Act 3". Shown under the same rule as `text` (the card shows
    /// "??" while `text` is none, cheats aside).
    pub label: String,
    /// The slot's circle shows filled on the track (349): a project's once reached (the
    /// current rank, or this timeline's best, the career's best that a timeline's end clears,
    /// is at least `rank`), the passive's only while it holds (`on`). Never for a slot with
    /// nothing in it.
    pub lit: bool,
}

/// An axis's milestones, in rank order: the project its rank opens (a project's
/// `ideology_rank` unlock), the passive at `passive_rank`, or none designed yet.
pub(super) fn milestones(r: &Rules, g: &GameState, axis: &str) -> Vec<MilestoneView> {
    let p = &r.p.ideology;
    let rank = ideology::rank(r, g, axis);
    let record = ideology::record(g, axis);
    p.milestone_ranks
        .iter()
        .map(|&m| {
            let revealed = record >= m;
            let project = content().projects.iter().find(|x| {
                matches!(&x.unlock, crate::content::Condition::IdeologyRank { axis: a, rank: n } if a == axis && *n == m)
            });
            let designed = project.is_some() || m == p.passive_rank;
            let (text, label) = if let Some(x) = project {
                // 288: the rank-5 projects open from Act 2 on (`events::holds`).
                let later = if crate::modules::career::act1(g) { " in Act 2" } else { "" };
                (format!("Opens the {} project{later}", x.name), x.name.to_string())
            } else if m == p.passive_rank {
                let parts: Vec<String> = p
                    .passives
                    .get(axis)
                    .into_iter()
                    .flatten()
                    .map(|(k, v)| format!("{} ×{}", passive_subject(k), v.to_string().trim_end_matches('0').trim_end_matches('.')))
                    .collect();
                let label = parts.join("; ");
                (format!("{label} while rank {m} or more"), label)
            } else {
                // Matt, 2026-12-08: nothing at 15 or 20 in Act 2; the slot says so, reached or not.
                ("Requires Act 3".to_string(), "Act 3".to_string())
            };
            let cheat_text = designed.then(|| text.clone());
            let text = (revealed || !designed).then_some(text);
            let best = g.career.max_ideology_ranks.get(axis).copied().unwrap_or(0);
            let on = designed && rank >= m;
            let lit = if project.is_some() { rank.max(best) >= m } else { on };
            // A slot with nothing in it is never shown as on: it gives nothing.
            MilestoneView { rank: m, revealed, on, text, cheat_text, label, lit }
        })
        .collect()
}
