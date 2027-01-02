//! **ideology**: three axes funded zero-sum by the Fund commands; geometric
//! ranks; what each rank does (outputs, the boredom tool, land, Earth's research); milestones (projects at ranks 5 and 15, a passive at 10);
//! the career's best ranks and the career-wide record (docs/rules/ideology.md).

use std::collections::BTreeMap;

use super::{param, ModuleDef, ParamKind as K, VariantDef};
use crate::config::ModuleConfig;
use crate::content::AXES;
use crate::fx::Fx;
use crate::math;
use crate::rules::Rules;
use crate::state::GameState;

pub static DEF: ModuleDef = ModuleDef {
    id: "ideology",
    variants: &[VariantDef {
        name: "geometric",
        params: &[
            param("rank_base_score", K::Fx, Some(("0.000001", "1000000")), "score rank 1 costs, before rounding to `rank_figures`"),
            param("rank_growth", K::Fx, Some(("1.000001", "10")), "each rank costs this times the one before"),
            param("rank_figures", K::Int, Some(("1", "18")), "significant figures each rank's score threshold rounds to"),
            param("max_rank", K::Int, Some(("1", "1000")), "highest rank either way"),
            param("fund_push", K::Fx, Some(("0", "1000")), "score a Fund command adds to its axis"),
            param("fund_cross_penalty", K::Fx, Some(("0", "10")), "fraction of the push taken from each other axis"),
            param("output_gain_per_rank", K::Fx, Some(("0", "10")), "an axis's outputs (the resources its content rows name) are made this share more per rank above 0"),
            param("output_loss_per_rank", K::Fx, Some(("0", "1")), "an axis's outputs are made this share less per rank below 0, never below nothing"),
            param("tool_gain_per_rank", K::FxMap, Some(("0", "10")), "each axis's boredom tool works its own share better per rank above 0"),
            param("tool_loss_share", K::Fx, Some(("0", "1")), "a boredom tool works this much of its axis's gain worse per rank below 0"),
            param("tool_floor", K::Fx, Some(("0", "1")), "the least share of its base an axis's boredom tool ever works at"),
            param("land_cut_per_rank", K::Fx, Some(("0", "1")), "the next land purchase costs this share less per Humanist rank above 0"),
            param("land_cut_max", K::Fx, Some(("0", "1")), "the most Humanist ranks ever cut the land price by"),
            param("research_per_rank", K::Fx, Some(("0", "1000000")), "Earth Tech a day added to Earth's own research per Rationalist rank above 0"),
            param("milestone_ranks", K::IntList, Some(("1", "1000")), "each axis's milestone ranks, ascending: the Ideologies card's slots (projects open at the first and, once Chorus Tech is open, the third; a passive holds at `passive_rank`)"),
            param("passive_rank", K::Int, Some(("1", "1000")), "the milestone rank whose passive is on while the axis's current rank is at least it"),
            param("passive_nationalist", K::FxMap, Some(("0", "100")), "Nationalist's milestone passive: modifier keys and their factors"),
            param("passive_humanist", K::FxMap, Some(("0", "100")), "Humanist's milestone passive: modifier keys and their factors"),
            param("passive_rationalist", K::FxMap, Some(("0", "100")), "Rationalist's milestone passive: modifier keys and their factors"),
            param("half_life_days", K::Fx, Some(("1", "1000000")), "days of the retirement gap that halve every score (proportional decay toward 0)"),
            param("carry_min", K::Fx, Some(("0", "1000000")), "a carried score under this is 0 as the new run starts, after the gap's fade"),
        ],
    }],
};

#[derive(Clone)]
pub struct Params {
    pub rank_base_score: Fx,
    pub rank_growth: Fx,
    pub rank_figures: i64,
    pub max_rank: i64,
    pub fund_push: Fx,
    pub fund_cross_penalty: Fx,
    pub output_gain_per_rank: Fx,
    pub output_loss_per_rank: Fx,
    /// By axis id, every axis named.
    pub tool_gain_per_rank: BTreeMap<String, Fx>,
    pub tool_loss_share: Fx,
    pub tool_floor: Fx,
    pub land_cut_per_rank: Fx,
    pub land_cut_max: Fx,
    pub research_per_rank: Fx,
    pub milestone_ranks: Vec<i64>,
    pub passive_rank: i64,
    /// Each axis's passive, by axis id: modifier key -> factor.
    pub passives: BTreeMap<String, BTreeMap<String, Fx>>,
    pub half_life_days: Fx,
    pub carry_min: Fx,
    /// [`score_for_rank`] for ranks 0 to `max_rank`, worked out once (305: `rank` is asked
    /// by every modifier with a passive, and each ask stepped every rank's power).
    rank_scores: Vec<Fx>,
    /// The table ends at a rank past `Fx`'s range (every later rank's is too).
    rank_scores_end: bool,
    /// The passives by modifier key: (axis, factor), axes in `AXES` order.
    passive_keys: BTreeMap<String, Vec<(&'static str, Fx)>>,
}

impl Params {
    pub fn new(mc: &ModuleConfig) -> Result<Params, String> {
        let tool_gain_per_rank = mc.fx_map("tool_gain_per_rank");
        if tool_gain_per_rank.len() != AXES.len() || !AXES.iter().all(|&a| tool_gain_per_rank.contains_key(a)) {
            return Err("tool_gain_per_rank must name each ideology axis once, and nothing else".into());
        }
        Ok(Params {
            rank_base_score: mc.fx("rank_base_score"),
            rank_growth: mc.fx("rank_growth"),
            rank_figures: mc.int("rank_figures"),
            max_rank: mc.int("max_rank"),
            fund_push: mc.fx("fund_push"),
            fund_cross_penalty: mc.fx("fund_cross_penalty"),
            output_gain_per_rank: mc.fx("output_gain_per_rank"),
            output_loss_per_rank: mc.fx("output_loss_per_rank"),
            tool_gain_per_rank,
            tool_loss_share: mc.fx("tool_loss_share"),
            tool_floor: mc.fx("tool_floor"),
            land_cut_per_rank: mc.fx("land_cut_per_rank"),
            land_cut_max: mc.fx("land_cut_max"),
            research_per_rank: mc.fx("research_per_rank"),
            milestone_ranks: mc.int_list("milestone_ranks"),
            passive_rank: mc.int("passive_rank"),
            passives: AXES.iter().map(|&a| (a.to_string(), mc.fx_map(&format!("passive_{a}")))).collect(),
            half_life_days: mc.fx("half_life_days"),
            carry_min: mc.fx("carry_min"),
            rank_scores: Vec::new(),
            rank_scores_end: false,
            passive_keys: BTreeMap::new(),
        })
        .map(|mut p| {
            // Up to the first rank past `Fx`'s range (each rank's score at least the last's
            // when `rank_growth` > 1, so every later one is past it too), or one near it:
            // a rank no game reaches is worked out as it always was, if ever asked.
            let d = p.rank_growth - Fx::ONE;
            let near = if d < Fx::ONE { Fx::MAX * d } else { Fx::MAX }.mul_ratio(1, 2);
            for n in 0..=p.max_rank.max(0) {
                let v = p.rank_growth.pow_int(n).and_then(|g| p.rank_base_score.checked_mul(g - Fx::ONE));
                if v.is_some_and(|v| v > near || v < -near) {
                    break;
                }
                let s = score_for_rank_of(&p, n);
                p.rank_scores.push(s);
                if s == Fx::MAX {
                    p.rank_scores_end = true;
                    break;
                }
            }
            for &a in AXES {
                for (k, v) in p.passives.get(a).into_iter().flatten() {
                    p.passive_keys.entry(k.clone()).or_default().push((a, *v));
                }
            }
            p
        })
        .and_then(|p| {
            let mut errors = Vec::new();
            if p.milestone_ranks.windows(2).any(|w| w[0] >= w[1]) {
                errors.push("milestone_ranks must be ascending".to_string());
            }
            if !p.milestone_ranks.contains(&p.passive_rank) {
                errors.push("passive_rank must be one of milestone_ranks".to_string());
            }
            for (a, m) in &p.passives {
                for k in m.keys() {
                    if !crate::content::MODIFIER_KEYS.contains(&k.as_str()) {
                        errors.push(format!("passive_{a} names an unknown modifier key {k:?}"));
                    }
                }
            }
            if errors.is_empty() {
                Ok(p)
            } else {
                Err(format!("config: ideology: {}", errors.join("; ")))
            }
        })
    }
}

/// Score for rank `n`: `base × (growth^n − 1) / (growth − 1)` (rank 1 costs
/// `base`, each next one `growth` times more), rounded to `rank_figures`
/// significant figures (Matt, 131: at 2; 39 / 96 / 180 / 310 / 510 at base 38.5, 245).
pub fn score_for_rank(r: &Rules, n: i64) -> Fx {
    let p = &r.p.ideology;
    match usize::try_from(n).ok().and_then(|i| p.rank_scores.get(i)) {
        Some(&s) => s,
        None if n > 0 && p.rank_scores_end && p.rank_growth > Fx::ONE => Fx::MAX,
        None => score_for_rank_of(p, n),
    }
}

/// [`score_for_rank`] from the params (the table's maker).
fn score_for_rank_of(p: &Params, n: i64) -> Fx {
    match p.rank_growth.pow_int(n) {
        Some(g) => p
            .rank_base_score
            .checked_mul(g - Fx::ONE)
            .map_or(Fx::MAX, |v| (v / (p.rank_growth - Fx::ONE)).round_sig(p.rank_figures as u32)),
        None => Fx::MAX,
    }
}

/// The whole rank a score reaches (negative for a negative score), capped at `max_rank`.
pub fn rank_for_score(r: &Rules, score: Fx) -> i64 {
    let a = score.max(-score);
    let mut n = 0;
    while n < r.p.ideology.max_rank && score_for_rank(r, n + 1) <= a {
        n += 1;
    }
    if score.is_negative() {
        -n
    } else {
        n
    }
}

/// The axis's milestone passive is on: its current rank is at least `passive_rank`
/// (ideology.md, *Milestones*).
pub fn passive_on(r: &Rules, g: &GameState, axis: &str) -> bool {
    rank(r, g, axis) >= r.p.ideology.passive_rank
}

/// The live milestone passives' factors on modifier `key`, by axis (content order): the
/// modifier framework's `Source::Ideology` (crate::modifiers).
pub fn passive_sources(r: &Rules, g: &GameState, key: &str, mut f: impl FnMut(&'static str, Fx)) {
    for &(a, v) in r.p.ideology.passive_keys.get(key).map_or(&[][..], Vec::as_slice) {
        if passive_on(r, g, a) {
            f(a, v);
        }
    }
}

/// The highest rank an axis has reached in any timeline (the career-wide record a
/// milestone stays revealed by; 0 before any).
pub fn record(g: &GameState, axis: &str) -> i64 {
    g.saga.ideology_record.get(axis).copied().unwrap_or(0)
}

/// (283) A milestone at `rank` on `axis` shows what it gives, for the rest of the career: the
/// axis has reached it in some timeline. Before that the Ideologies panel reads "??".
pub fn revealed(g: &GameState, axis: &str, rank: i64) -> bool {
    record(g, axis) >= rank
}

/// (495) Project `p` is one an axis's milestone opens, and that milestone is [`revealed`]; (666) a rank
/// 15 one also waits for Chorus Tech.
pub fn milestone_shown(r: &Rules, g: &GameState, p: &crate::content::Project) -> bool {
    super::projects::exists(g, p)
        && matches!(&p.unlock, crate::content::Condition::IdeologyRank { axis, rank }
        if r.p.ideology.milestone_ranks.contains(rank) && revealed(g, axis, *rank))
}

/// The retirement gap's daily decay factor on every score:
/// `f = 0.5 ^ (1 / (half_life_days × ideology_half_life_mult))` (fractional, through `libm`;
/// the modifier is Friends Everywhere's reward), its daily loss `1 − f` then × the talents'
/// `ideology_gap_decay_mult`.
pub fn gap_decay_factor(r: &Rules, g: &GameState) -> Fx {
    let exp = Fx::ONE / half_life(r, g);
    let f = math::pow_frac(Fx::ONE / Fx::from_int(2), exp).unwrap_or(Fx::ZERO);
    Fx::ONE - (Fx::ONE - f) * crate::modifiers::modifier(r, g, "ideology_gap_decay_mult")
}

/// The modifier on the gap's half-life (Friends Everywhere's reward).
pub const HALF_LIFE_KEY: &str = "ideology_half_life_mult";

/// (431) The Ideologies panel (`nav.json`): open, it opens programs' ideology rank reading.
pub const PANEL: &str = "ideologies";

/// (431) The axis a Fund command funds (`fund <axis> up to rank K` reads its rank); `None`
/// for any other command.
pub fn fund_axis(c: &crate::content::Command) -> Option<&str> {
    match &c.effect {
        Some(crate::content::CommandEffect::Fund { axis }) => Some(axis.as_str()),
        _ => None,
    }
}

/// (487) The Fund command of an axis, which `fund <axis>` runs.
pub fn fund_command(axis: &str) -> Option<&'static crate::content::Command> {
    crate::content::content().commands.iter().find(|c| fund_axis(c) == Some(axis))
}

/// Days of the retirement gap that halve every score: `half_life_days × ideology_half_life_mult`.
pub fn half_life(r: &Rules, g: &GameState) -> Fx {
    r.p.ideology.half_life_days * crate::modifiers::modifier(r, g, HALF_LIFE_KEY)
}

pub fn score(g: &GameState, axis: &str) -> Fx {
    // An unknown axis would silently score 0: catch a typo at a call site in tests.
    debug_assert!(AXES.contains(&axis), "unknown ideology axis {axis:?}");
    g.run.ideology.get(axis).copied().unwrap_or(Fx::ZERO)
}

pub fn rank(r: &Rules, g: &GameState, axis: &str) -> i64 {
    rank_for_score(r, score(g, axis))
}

/// The positive ranks summed over the axes (a negative rank counts 0).
pub fn positive_ranks(r: &Rules, g: &GameState) -> i64 {
    AXES.iter().map(|a| rank(r, g, a).max(0)).sum()
}

/// `1 + gain × rank` above rank 0, `1 − loss × |rank|` below it (515: every per-rank effect is
/// linear, and a loss is gentler than a gain).
fn swing(rank: i64, gain: Fx, loss: Fx) -> Fx {
    if rank >= 0 {
        Fx::ONE.saturating_add(gain.mul_int(rank))
    } else {
        Fx::ONE - loss.mul_int(-rank)
    }
}

/// The axis whose rank moves what is made of `resource` (its content row's `ideology`), if any:
/// Energy, Credits, Regolith and Ice belong to none.
pub fn output_axis(resource: &str) -> Option<&'static str> {
    crate::content::content().resource(resource).and_then(|x| x.ideology.as_deref())
}

/// The multiplier an axis at `rank` puts on its outputs (515), never below 0.
pub fn output_factor_at(r: &Rules, rank: i64) -> Fx {
    let p = &r.p.ideology;
    swing(rank, p.output_gain_per_rank, p.output_loss_per_rank).max(Fx::ZERO)
}

/// The multiplier on what is made of `resource` now, 1 for one of no axis. On what buildings,
/// commands and projects make (`economy::resource_factor`, `programs::flows`), never on what a
/// Buy command buys, a starting stock or a one-time reward.
pub fn output_factor(r: &Rules, g: &GameState, resource: &str) -> Fx {
    output_axis(resource).map_or(Fx::ONE, |a| output_factor_at(r, rank(r, g, a)))
}

/// The share `axis`'s boredom tool gains a rank above 0, or loses a rank below (652): each tool has
/// its own gain, and a loss is `tool_loss_share` of it.
pub fn tool_step(r: &Rules, axis: &str, rank: i64) -> Fx {
    let p = &r.p.ideology;
    let gain = p.tool_gain_per_rank[axis];
    if rank < 0 {
        gain * p.tool_loss_share
    } else {
        gain
    }
}

/// The multiplier `axis` at `rank` puts on its boredom tool (515), never below `tool_floor`.
pub fn tool_factor_at(r: &Rules, axis: &str, rank: i64) -> Fx {
    let step = tool_step(r, axis, rank);
    swing(rank, step, step).max(r.p.ideology.tool_floor)
}

/// The multiplier on the axis's boredom tool now: the Recreation Dome's cap and daily cut,
/// Dream's relief, Theorize's science (522).
pub fn tool_factor(r: &Rules, g: &GameState, axis: &str) -> Fx {
    tool_factor_at(r, axis, rank(r, g, axis))
}

/// The axis whose positive ranks cut the land price (fixed in code, as the axes are).
pub const LAND_AXIS: &str = crate::content::HUMANIST;

/// The multiplier a Humanist `rank` puts on the next land purchase's price (515): a rank of 0 or
/// below does nothing, and the cut stops at `land_cut_max`.
pub fn land_factor_at(r: &Rules, rank: i64) -> Fx {
    let p = &r.p.ideology;
    Fx::ONE - p.land_cut_per_rank.mul_int(rank.max(0)).min(p.land_cut_max)
}

/// The multiplier on the next land purchase's price now ([`land_factor_at`]).
pub fn land_factor(r: &Rules, g: &GameState) -> Fx {
    land_factor_at(r, rank(r, g, LAND_AXIS))
}

/// The axis whose positive ranks add to Earth's own research (fixed in code, as the axes are).
pub const RESEARCH_AXIS: &str = crate::content::RATIONALIST;

/// Earth Tech a day a Rationalist `rank` adds to Earth's own research (515): nothing at a rank
/// of 0 or below.
pub fn research_at(r: &Rules, rank: i64) -> Fx {
    r.p.ideology.research_per_rank.mul_int(rank.max(0))
}

/// What the Rationalist rank adds now ([`research_at`]; `earth_tech::research_added`).
pub fn research_added(r: &Rules, g: &GameState) -> Fx {
    research_at(r, rank(r, g, RESEARCH_AXIS))
}

/// The modifier on every Fund's push (achievements row 3).
pub const GAIN_KEY: &str = "ideology_gain_mult";

/// The modifier on what a Fund takes from the other axes (271: Unity, Society's capstone; a
/// Cortex Theorem).
pub const CROSS_KEY: &str = "ideology_cross_mult";

/// What one Fund of `axis` adds to it: `fund_push` × its growth modifier × `ideology_gain_mult`.
pub fn fund_push(r: &Rules, g: &GameState, axis: &str) -> Fx {
    let p = &r.p.ideology;
    growth_key(axis).map_or(p.fund_push, |k| p.fund_push * crate::modifiers::modifier(r, g, k))
        * crate::modifiers::modifier(r, g, GAIN_KEY)
}

/// What one Fund of another axis takes from `axis`: `fund_push × fund_cross_penalty ×
/// ideology_cross_mult`, times `axis`'s own timeline-record factor.
pub fn fund_taken(r: &Rules, g: &GameState, axis: &str) -> Fx {
    let p = &r.p.ideology;
    p.fund_push
        * p.fund_cross_penalty
        * crate::modifiers::modifier(r, g, CROSS_KEY)
        * super::timeline::cross_factor(r, g, axis)
}

/// The modifier key multiplying an axis's own growth (its Fund push).
pub fn growth_key(axis: &str) -> Option<&'static str> {
    match axis {
        crate::content::NATIONALIST => Some("nationalist_growth_mult"),
        crate::content::HUMANIST => Some("humanist_growth_mult"),
        crate::content::RATIONALIST => Some("rationalist_growth_mult"),
        _ => None,
    }
}

/// A Fund command: `fund_push` (times the axis's growth modifier) to its
/// axis, `fund_push × fund_cross_penalty` from each other, times that axis's
/// timeline-record factor (timeline.md: a record rank softens it). Talents add Society
/// Earth Tech on every Fund (`fund_society_add`) and alert level on Fund Nationalists
/// (`fund_nationalist_concern_add`).
pub fn fund(r: &Rules, g: &mut GameState, axis: &str) {
    let push = fund_push(r, g, axis);
    // Every move is read before any score changes.
    let moves: Vec<(&str, Fx)> =
        AXES.iter().map(|&a| (a, if a == axis { push } else { -fund_taken(r, g, a) })).collect();
    for (a, moved) in moves {
        *crate::state::slot(&mut g.run.ideology, a) += moved;
        // 423: the run's tally by source (display only; saturating, as no rule reads it).
        let tally = crate::state::slot(g.run.ideology_moves.entry(a.to_string()).or_default(), axis);
        *tally = tally.saturating_add(moved);
    }
    super::timeline::invest(g, axis, push);
    let society = super::cortex::bonus(g, "fund_society_add");
    if society > Fx::ZERO {
        super::earth_tech::add_to(r, g, "society", society);
    }
    if axis == crate::content::NATIONALIST {
        super::scouts::add_concern(r, g, super::cortex::bonus(g, "fund_nationalist_concern_add"));
    }
}

/// End of tick: the career's best rank and score per axis.
pub fn track(r: &Rules, g: &mut GameState) {
    for &a in AXES {
        let s = score(g, a);
        let n = rank_for_score(r, s);
        let best = crate::state::slot(&mut g.career.max_ideology_ranks, a);
        *best = (*best).max(n);
        let best = crate::state::slot(&mut g.career.max_ideology_scores, a);
        *best = (*best).max(s);
        // The career-wide record (283): cleared only as Act 1 ends (635), so a milestone reached stays shown.
        if n > record(g, a) {
            g.saga.ideology_record.insert(a.to_string(), n);
        }
    }
}

/// A new run's starting scores: the ones the career carried out of the last
/// run, one below 0 set to 0 (`career::close_run`, 532), decayed through the gap (none in run 1
/// or a timeline's first run). One under `carry_min` after that is 0 (548), in the career's
/// record too, which the run's change is told against.
pub fn carry_in(r: &Rules, g: &mut GameState) {
    for v in g.career.ideology.values_mut() {
        if *v < r.p.ideology.carry_min {
            *v = Fx::ZERO;
        }
    }
    for &a in AXES {
        let s = g.career.ideology.get(a).copied().unwrap_or(Fx::ZERO);
        g.run.ideology.insert(a.to_string(), s);
    }
}
