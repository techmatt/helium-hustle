//! The Ideologies panel's effect list (242): every effect in force that comes from an
//! ideology rank, each with the numbers its formula is shown from. The rules stay in
//! their modules; this reads them (docs/rules/ideology.md). Left out: the Cortex talents that grow
//! with a rank, told on their own nodes. `tests/boredom.rs`
//! (`every_rule_reading_an_ideology_rank_is_accounted_for_in_details`) lists every rules file that
//! reads a rank and where its effect shows.

use serde::Serialize;

use super::{LineMath, Text};
use crate::content::{content, AXES};
use crate::fx::Fx;
use crate::modules::{boredom, cortex, earth_tech, economy, ideology, programs};
use crate::rules::Rules;
use crate::state::GameState;

/// One effect in force. `kind` says how to read the numbers (515: every rank's effect is linear,
/// so a factor is `1 + step × rank` unless it stands at `limit`):
///
/// - `output`: what is made of `subject` (the axis's outputs, joined: "Titanium and
///   Propellant") × `value`; `step` the share a rank (the gain's above 0, the loss's below).
/// - `land`: the next land purchase's price × `value` (positive Humanist ranks); `limit` its least.
/// - `research`: Earth's own research + `value` = `step` × `factor` (`earth_tech_gain_mult`, every
///   track's) × `rank` Earth Tech a day (positive Rationalist ranks), once Earth Tech runs.
/// - `dome`, `relief`, `science`: the axis's boredom tool, at any rank once the career has unlocked
///   it (522): `math` holds the amounts one now gives and how each is made up. `dome`: one copy's
///   boredom cap, then its daily cut; `relief`: one run's boredom (negative); `science`: one run's
///   Science. `value` is the rank's own factor on them, `limit` the least it ever is.
/// - `passive`: an axis's milestone passive (283), on while its rank is at least `rank`
///   (`passive_rank`): `subject` × `value`.
/// - `concern`: the alert level + `value` a day = `step` (`concern_per_rank`) × `rank` × `factor`
///   (`earth_concern_growth_mult`: Cortex talents, Society's track passive), once the concern bar has appeared.
/// - `fade`: through the retirement gap every score halves each `value` days = `step`
///   (`half_life_days`) × `factor` (Friends Everywhere's modifier); no axis. Once
///   Retirement is open.
/// - `fade_talent`: beside `fade` while the Cortex's `ideology_gap_decay_mult` isn't 1: each
///   gap day's loss × `value`; no axis.
/// - `carry_min`: closing the fade's lines, a carried score under `value` starts the next run at
///   0; no axis.
#[derive(Debug, Clone, Serialize)]
pub struct IdeologyEffect {
    pub axis: Option<Text>,
    pub kind: Text,
    /// What it acts on, by name: resources, the building or the command.
    pub subject: Option<String>,
    pub value: Fx,
    pub rank: i64,
    pub step: Fx,
    pub factor: Fx,
    /// The limit `value` stands at now, if it does (the land price's least, a tool's).
    pub limit: Option<Fx>,
    /// (522) A boredom tool's amounts now, each with its math; empty for the rest.
    pub math: Vec<LineMath>,
}

fn row(axis: Option<Text>, kind: Text, subject: Option<String>, value: Fx, rank: i64, step: Fx) -> IdeologyEffect {
    IdeologyEffect { axis, kind, subject, value, rank, step, factor: Fx::ONE, limit: None, math: Vec::new() }
}

/// The effects in force now, in axis order, then the ones of no axis. Only what the
/// player has seen is named: an output not yet shown and a tool never unlocked in the career
/// (522) are left out (ui.md, nothing upcoming telegraphed), as are Insight before the Cortex and Earth Tech before Act 2.
pub(super) fn effects(r: &Rules, g: &GameState, next: Option<&GameState>) -> Vec<IdeologyEffect> {
    let c = content();
    let p = &r.p.ideology;
    let mut v = Vec::new();
    for &a in AXES {
        let rank = ideology::rank(r, g, a);
        if rank != 0 {
            // What is made of its resources (515).
            let made: Vec<String> = c
                .resources
                .iter()
                .filter(|x| x.ideology.as_deref() == Some(a))
                .filter(|x| if x.id == cortex::INSIGHT { cortex::unlocked(g) } else { economy::shown(g, x) })
                .map(|x| x.name.clone())
                .collect();
            if !made.is_empty() {
                let step = if rank > 0 { p.output_gain_per_rank } else { p.output_loss_per_rank };
                let made = super::effects::listed(&made);
                v.push(row(Some(a), "output", Some(made), ideology::output_factor_at(r, rank), rank, step));
            }
        }
        if a == ideology::LAND_AXIS && rank > 0 {
            let value = ideology::land_factor_at(r, rank);
            let least = Fx::ONE - p.land_cut_max;
            v.push(IdeologyEffect {
                limit: (value == least).then_some(least),
                ..row(Some(a), "land", None, value, rank, p.land_cut_per_rank)
            });
        }
        if a == ideology::RESEARCH_AXIS && rank > 0 && earth_tech::active(g) {
            let gain = crate::modifiers::modifier(r, g, "earth_tech_gain_mult");
            let value = ideology::research_added(r, g) * gain;
            v.push(IdeologyEffect { factor: gain, ..row(Some(a), "research", None, value, rank, p.research_per_rank) });
        }
        // Its boredom tool, once the career has unlocked it (522), at any rank.
        let m = ideology::tool_factor_at(r, a, rank);
        let step = ideology::tool_step(r, a, rank);
        let tool = |kind: Text, name: &str, math: Vec<LineMath>| IdeologyEffect {
            limit: (rank < 0 && m == p.tool_floor).then_some(m),
            math,
            ..row(Some(a), kind, Some(name.to_string()), m, rank, step)
        };
        let is_known = |b: &crate::content::Building| super::stock::building_known(g, b);
        for b in c.buildings.iter().filter(|b| b.ideology.as_deref() == Some(a) && is_known(b)) {
            let (cap, cut) = boredom::tool_amounts(b);
            let math = |base: Fx| LineMath {
                base,
                factors: super::stock::tool_factor(r, g, a).into_iter().collect(),
                value: base * m,
            };
            v.push(tool("dome", &b.name, vec![math(cap), math(cut)]));
        }
        for cmd in &c.commands {
            let Some((_, scales)) = programs::tool_scales(cmd).filter(|x| x.0 == a) else { continue };
            if !super::commands::known(g, cmd) {
                continue;
            }
            let (kind, math) = if scales == economy::BOREDOM {
                ("relief", super::commands::relief_math(r, g, next, cmd))
            } else {
                ("science", super::commands::science_math(r, g, cmd, &programs::flows(r, g, cmd).1))
            };
            v.extend(math.map(|x| tool(kind, &cmd.name, vec![x])));
        }
        // The milestone passive (283; crate::modifiers, `Source::Ideology`), while on.
        if ideology::passive_on(r, g, a) {
            for (key, &x) in p.passives.get(a).into_iter().flatten() {
                v.push(row(Some(a), "passive", Some(passive_subject(key).to_string()), x, p.passive_rank, Fx::ZERO));
            }
        }
        // The alert level a day from the axis's positive ranks (its term of scouts.rs
        // `concern_terms`), once the bar shows: the first scout has come, or timeline 1 is over
        // (329: before it Space has no Alert card to name).
        let per = r.p.scouts.concern_per_rank.get(a).copied().unwrap_or(Fx::ZERO);
        let seen = g.career.flags.contains(crate::modules::scouts::SEEN_FLAG);
        let bar = g.saga.timeline.as_ref().map(|t| &t.swarm).filter(|_| seen);
        let term = bar.filter(|_| per > Fx::ZERO).and_then(|sw| {
            crate::modules::scouts::concern_terms(r, g, sw, false).into_iter().find_map(|(t, x)| match t {
                crate::modules::scouts::ConcernTerm::Rank { axis, .. } if axis == a => Some(x),
                _ => None,
            })
        });
        if let Some(x) = term {
            let talents = crate::modifiers::modifier(r, g, "earth_concern_growth_mult");
            v.push(IdeologyEffect { factor: talents, ..row(Some(a), "concern", None, x * talents, rank, per) });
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
        if p.carry_min > Fx::ZERO {
            v.push(row(None, "carry_min", None, p.carry_min, 0, Fx::ZERO));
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

/// A factor as a signed percent ("+20%" for 1.2, "−50%" for 0.5).
fn signed_percent(f: Fx) -> String {
    let sign = if f < Fx::ONE { "−" } else { "+" };
    format!("{sign}{}", super::effects::pct(f))
}

/// One milestone slot on an axis's card (283): `rank`; `revealed` once any timeline's rank
/// on the axis reached it (the career-wide record, `Saga::ideology_record`); `on` while the
/// current rank is at least it; `text` what it gives, only once revealed (the card shows
/// "??" without it), but "Requires Act 3" or "Requires Act 4" always for a slot with nothing in it (15, 20),
/// which is never `on`.
#[derive(Debug, Clone, Serialize)]
pub struct MilestoneView {
    pub rank: i64,
    pub revealed: bool,
    pub on: bool,
    pub text: Option<String>,
    /// What the slot gives, revealed or not, for Cheats' reveal (P8, Matt, Dec 7; 289: display
    /// only); none for a slot with nothing in it, whose `text` always says the act it waits for.
    pub cheat_text: Option<String>,
    /// The short label under the slot's circle on the card's track (349): the project's name,
    /// the passive's effect, or the act ("Act 3", "Act 4"). Shown under the same rule as `text` (the card shows
    /// "??" while `text` is none, cheats aside).
    pub label: String,
    /// The slot's circle shows filled on the track (349): a project's once reached (the
    /// current rank, or this timeline's best, the career's best that a timeline's end clears,
    /// is at least `rank`), the passive's only while it holds (`on`). Never for a slot with
    /// nothing in it.
    pub lit: bool,
    /// (423) The project the slot opens, by id (the panel's hover draws its Projects card
    /// once the slot's text shows); none for a passive or a slot with nothing in it.
    pub project: Option<Text>,
    /// (437) A project slot's ranks in words (`requires::RankGate::sentence`): once this
    /// timeline has opened it, the hover's whole top line ("Opened at rank 5 this timeline.
    /// Funding it needs Humanist rank 2; yours is 0."); before, the sentence after `text`
    /// ("Funding it then needs Humanist rank 2."). None for a passive or an empty slot.
    pub gate: Option<String>,
    /// (437) This timeline has opened the slot's project (`gate` is the opened form).
    pub opened: bool,
    /// (437) The circle's lock mark: a project's circle is filled and its project, not yet
    /// completed, can't be funded now (the run's rank is under the funding rank; or Act 1,
    /// where none opens). One completed this timeline has no lock, and its `gate` is only
    /// "Opened at rank 5 this timeline."
    pub locked: bool,
}

/// An axis's milestones, in rank order: the project its rank opens (a project's
/// `ideology_rank` unlock), the passive at `passive_rank`, or none designed yet.
pub(super) fn milestones(r: &Rules, g: &GameState, axis: &str) -> Vec<MilestoneView> {
    let p = &r.p.ideology;
    let rank = ideology::rank(r, g, axis);
    p.milestone_ranks
        .iter()
        .map(|&m| {
            let revealed = ideology::revealed(g, axis, m);
            let project = content().projects.iter().find(|x| {
                // 666: one that waits for Chorus Tech leaves its slot as an empty one until then.
                crate::modules::projects::exists(g, x)
                    && matches!(&x.unlock, crate::content::Condition::IdeologyRank { axis: a, rank: n } if a == axis && *n == m)
            });
            let designed = project.is_some() || m == p.passive_rank;
            let (text, label) = if let Some(x) = project {
                // 288, 635: the rank-5 projects open on a rank reached in Act 2, never on one from Act 1.
                let later = if crate::modules::career::act1(g) { " once you reach this rank in Act 2" } else { "" };
                (format!("Opens the {} project{later}", x.name), x.name.to_string())
            } else if m == p.passive_rank {
                let parts: Vec<String> = p
                    .passives
                    .get(axis)
                    .into_iter()
                    .flatten()
                    .map(|(k, v)| format!("{} {}", passive_subject(k), signed_percent(*v)))
                    .collect();
                let label = parts.join("; ");
                (format!("{label} while rank {m} or more"), label)
            } else {
                // Matt, 2026-12-08: nothing at 15 or 20 in Act 2; the slot says so, reached or not. The last
                // slot waits for Act 4, any before it for Act 3 (609).
                let act = if p.milestone_ranks.last() == Some(&m) { "Act 4" } else { "Act 3" };
                (format!("Requires {act}"), act.to_string())
            };
            let cheat_text = designed.then(|| text.clone());
            let text = (revealed || !designed).then_some(text);
            let best = g.career.max_ideology_ranks.get(axis).copied().unwrap_or(0);
            let on = designed && rank >= m;
            let lit = if project.is_some() { rank.max(best) >= m } else { on };
            let gate = project.map(|_| super::requires::rank_gate(r, g, axis, m));
            let opened = gate.as_ref().is_some_and(|x| x.opened);
            // Completed (a one-off): nothing left to fund, so no lock and no funding rank.
            let done = project.is_some_and(|x| crate::modules::projects::finished(g, x));
            let locked = lit
                && !done
                && gate.as_ref().is_some_and(|x| x.rank < x.fund_rank || crate::modules::career::act1(g));
            let gate = gate.map(|x| {
                if done && x.opened {
                    format!("Opened at rank {m} this timeline.")
                } else {
                    x.sentence()
                }
            });
            // A slot with nothing in it is never shown as on: it gives nothing.
            let project = project.map(|x| x.id.as_str());
            MilestoneView { rank: m, revealed, on, text, cheat_text, label, lit, project, gate, opened, locked }
        })
        .collect()
}

/// A named factor on a per-fund figure (423): "record", or a modifier source's label ("Unity").
#[derive(Debug, Clone, Serialize)]
pub struct FundFactor {
    pub label: String,
    pub value: Fx,
}

/// What funding one other faction has cost an axis this run (423).
#[derive(Debug, Clone, Serialize)]
pub struct FundLoss {
    /// The faction funded.
    pub axis: Text,
    /// The score its Fund commands took this run (zero or negative; `Run::ideology_moves`).
    pub moved: Fx,
}

/// Why an axis's score is where it is (423, the Ideologies panel's column): this run's
/// change by source, and what one Fund does now. The rule is `ideology::fund`; this reads
/// its two figures (`fund_push`, `fund_taken`) and the run's tally.
#[derive(Debug, Clone, Serialize)]
pub struct AxisFunding {
    pub axis: Text,
    /// The score the run started with (the career's carried score), and the change since.
    pub start: Fx,
    pub change: Fx,
    /// This run's own Fund commands' pushes.
    pub gained: Fx,
    /// Each other faction's funding, in axis order.
    pub losses: Vec<FundLoss>,
    /// One Fund of this axis adds `gain` = `gain_base` (`fund_push`) × `gain_factors`.
    pub gain: Fx,
    pub gain_base: Fx,
    pub gain_factors: Vec<FundFactor>,
    /// One Fund of another axis takes `loss` = `loss_base` (`fund_push × fund_cross_penalty`)
    /// × `loss_factors`: this axis's timeline-record factor ("record", when not 1), then
    /// `ideology_cross_mult`'s live sources (Unity, a Cortex Theorem).
    pub loss: Fx,
    pub loss_base: Fx,
    pub loss_factors: Vec<FundFactor>,
}

fn factors(r: &Rules, g: &GameState, key: &str, v: &mut Vec<FundFactor>) {
    for (s, x) in crate::modifiers::modifier_sources(r, g, key) {
        v.push(FundFactor { label: s.label(), value: x });
    }
}

/// Each axis's [`AxisFunding`], in axis order.
pub(super) fn funding(r: &Rules, g: &GameState) -> Vec<AxisFunding> {
    let p = &r.p.ideology;
    AXES.iter()
        .map(|&a| {
            let start = g.career.ideology.get(a).copied().unwrap_or(Fx::ZERO);
            let change = ideology::score(g, a) - start;
            let moves = g.run.ideology_moves.get(a);
            let moved = |by: &str| moves.and_then(|m| m.get(by)).copied().unwrap_or(Fx::ZERO);
            let gained = moved(a);
            let losses: Vec<FundLoss> =
                AXES.iter().filter(|&&b| b != a).map(|&b| FundLoss { axis: b, moved: moved(b) }).collect();
            let mut gain_factors = Vec::new();
            if let Some(k) = ideology::growth_key(a) {
                factors(r, g, k, &mut gain_factors);
            }
            factors(r, g, ideology::GAIN_KEY, &mut gain_factors);
            let mut loss_factors = Vec::new();
            let record = crate::modules::timeline::cross_factor(r, g, a);
            if record != Fx::ONE {
                loss_factors.push(FundFactor { label: "record".to_string(), value: record });
            }
            factors(r, g, ideology::CROSS_KEY, &mut loss_factors);
            AxisFunding {
                axis: a,
                start,
                change,
                gained,
                losses,
                gain: ideology::fund_push(r, g, a),
                gain_base: p.fund_push,
                gain_factors,
                loss: ideology::fund_taken(r, g, a),
                loss_base: p.fund_push * p.fund_cross_penalty,
                loss_factors,
            }
        })
        .collect()
}
