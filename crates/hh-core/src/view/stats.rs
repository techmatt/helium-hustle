//! The Stats panel and retirement: the career's records, the next run's preview and the achievements.

use super::{axes, AchievementRowView, AchievementView, AchievementsView, CareerView, NextRunView, ProgressView};
use crate::content::content;
use crate::fx::Fx;
use crate::modules::*;
use crate::rules::Rules;
use crate::state::GameState;
use std::borrow::Cow;

/// The next run if this one retired now.
pub(super) fn next_run(r: &Rules, g: &GameState) -> NextRunView {
    let after = career::next_run_preview(r, g);
    NextRunView {
        best_run_days: after.career.best_run_days,
        boredom_resistance: career::boredom_resistance(r, &after),
        resistance_hint: resistance_hint(r),
        ideology: axes(r, &after),
        ideology_fades: career::gap_passes(r, g) > 0,
        sent: after.career.last_run.and_then(|l| l.sent).filter(|_| career::retire_blocker(g).is_none()),
    }
}

/// (489) Where boredom resistance starts, its most, and what it covers
/// (`career::boredom_resistance`).
fn resistance_hint(r: &Rules) -> String {
    let dpy = r.p.economy.days_per_year;
    let tenth = Fx::ONE.mul_ratio(1, 10);
    let years = |days: u64| super::numbers::trimmed(Fx::ONE.mul_ratio(days as i64, dpy).round_to(tenth));
    format!(
        "Your longest run cuts boredom once it passes {} years, and by {}% at most, at {} years. The cut covers both the daily growth and what your commands add.",
        years(career::idle_run_days(r)),
        super::numbers::trimmed(r.p.career.boredom_resistance_max.mul_int(100)),
        years(career::full_run_days(r)),
    )
}

/// One thing the next run starts with (489, the Retirement page), and where it comes from.
#[derive(Debug, Clone, serde::Serialize)]
pub struct StartRow {
    /// `resource`, `building`, `research`, `ideology` or `program`.
    pub kind: &'static str,
    pub id: String,
    pub name: String,
    /// A research item's category (its chip's color); null for the rest.
    pub category: Option<&'static str>,
    /// The parts' sum: a resource's amount, a building's copies, 1 for research and a program,
    /// an ideology's score.
    pub amount: Fx,
    pub parts: Vec<super::swarm::PartView>,
}

/// Everything the next run starts with if this one retired now (489), by kind in the order
/// `starts::Kind` lists them, each in content order. Plays a retirement on a copy
/// (`career::starts::next`), so the page asks for it apart from the view, only while the
/// Retirement panel is open.
pub fn next_start(r: &Rules, g: &GameState) -> Vec<StartRow> {
    use career::starts::{Kind, Origin, Part};
    let c = content();
    let best =
        g.career.best_run_credits.max(if crate::cheat::sandboxed(g) { Fx::ZERO } else { g.run.stats.credits_earned });
    let share = super::numbers::trimmed(r.p.career.credits_bonus_fraction.mul_int(100));
    let label = |p: &Part| match &p.origin {
        Origin::EveryRun => "Every run".to_string(),
        // 493: with no days to pass before the arrival, or from it on, nothing fades.
        Origin::Kept if p.kind == Kind::Ideology && career::gap_passes(r, g) > 0 => {
            "Carried over, faded by retiring".to_string()
        }
        Origin::Kept => "Carried over from this run".to_string(),
        Origin::BestRun => {
            let best = super::numbers::grouped(best.round_whole().floor_int());
            format!("{share}% of your best run's {best} credits")
        }
        Origin::Act1End => format!(
            "From the end of Act 1, until one of your runs earns more than {} credits",
            super::numbers::grouped(best.floor_int())
        ),
        Origin::Project(id) | Origin::Event(id) => super::name(id),
        Origin::Wave => "Wave achievement".to_string(),
        Origin::Modifier(key) => {
            let by: Vec<String> =
                crate::modifiers::modifier_sources(r, g, key).into_iter().map(|(s, _)| s.label()).collect();
            by.join(", ")
        }
        Origin::Talent(id) => format!("{} (Cortex)", cortex::talent_name(id)),
        Origin::QueuedTalents => "Talents that start with the run (Cortex)".to_string(),
        Origin::Buildings => "The buildings you start with".to_string(),
        Origin::SuperTimeline => "Carried over by the super timeline".to_string(),
        Origin::Startup => "Your startup program".to_string(),
        Origin::ForGood => "Researched for good".to_string(),
    };
    let place = |p: &Part| -> usize {
        match p.kind {
            Kind::Resource => c.resources.iter().position(|x| x.id == p.id),
            Kind::Building => c.buildings.iter().position(|x| x.id == p.id),
            Kind::Research => c.research.iter().position(|x| x.id == p.id),
            Kind::Ideology => crate::content::AXES.iter().position(|a| *a == p.id),
            Kind::Program => None,
        }
        .unwrap_or(usize::MAX)
    };
    let mut parts = career::starts::next(r, g);
    // Stable: a thing's parts stay in the order the run gets them.
    parts.sort_by_key(|p| (p.kind, place(p)));
    let mut rows: Vec<StartRow> = Vec::new();
    for p in &parts {
        let kind = match p.kind {
            Kind::Resource => "resource",
            Kind::Building => "building",
            Kind::Research => "research",
            Kind::Ideology => "ideology",
            Kind::Program => "program",
        };
        if rows.last().is_none_or(|x| x.kind != kind || x.id != p.id) {
            let name = match p.kind {
                Kind::Ideology => super::numbers::capitalize(&p.id),
                Kind::Program => p.id.clone(),
                _ => super::name(&p.id),
            };
            let category = match p.kind {
                Kind::Research => c.research.iter().find(|x| x.id == p.id).map(|x| x.category.as_str()),
                _ => None,
            };
            rows.push(StartRow { kind, id: p.id.clone(), name, category, amount: Fx::ZERO, parts: Vec::new() });
        }
        let row = rows.last_mut().expect("just put in");
        row.amount += p.amount;
        row.parts.push(super::swarm::PartView { label: label(p), amount: p.amount });
    }
    rows
}

/// A row's reward as the player reads it (534): `{share}` and `{was}` are the share of Insight
/// carried into a new timeline with the row paid and without, from the row and the config.
pub fn row_reward(r: &Rules, row: &'static crate::content::AchievementRow) -> Cow<'static, str> {
    match &row.reward {
        crate::content::AchievementReward::Modifier { key, value } if key == cortex::CARRY_KEY => {
            let was = r.p.cortex.timeline_carry;
            let percent = |x: Fx| super::numbers::hundredths(x.mul_int(100));
            let text = row.reward_description.replace("{share}", &percent(was * *value));
            Cow::Owned(text.replace("{was}", &percent(was)))
        }
        _ => Cow::Borrowed(&row.reward_description),
    }
}

/// The achievements grid (282): every row in order, each entry's progress in its scope.
pub(super) fn achievements(r: &Rules, g: &GameState) -> AchievementsView {
    let entry = |a: &'static crate::content::Achievement| {
        let standing = achievements::standing(r, g, &a.condition);
        AchievementView {
            id: &a.id,
            name: &a.name,
            description: &a.description,
            earned: g.career.achievements.contains(&a.id),
            progress: standing.map(|(now, target)| ProgressView { now, target }),
            closed: achievements::closed(r, g, a),
        }
    };
    let rows = content()
        .achievement_rows
        .iter()
        .map(|row| AchievementRowView {
            id: &row.id,
            name: &row.name,
            stage: &row.stage,
            hands_free: row.hands_free,
            reward: row_reward(r, row),
            visible: achievements::row_visible(r, g, row),
            earned: achievements::earned_in(g, &row.id),
            needed: achievements::needed(r, &row.id),
            paid: achievements::row_paid(r, g, &row.id),
            entries: achievements::entries(&row.id).map(entry).collect(),
        })
        .collect();
    AchievementsView {
        rows,
        hands_free: achievements::open_to_earn(g).then(|| super::HandsFreeView {
            days: g.run.day + 1,
            run_ended: g.run.hand,
            timeline: crate::modules::programs::meta_open(g),
            timeline_ended: g.saga.timeline.as_ref().and_then(|t| t.hand),
        }),
        missing_allowed: r.p.achievements.row_missing_allowed as u32,
        reveal_after: r.p.achievements.reveal_after as u32,
        waves: content()
            .wave_achievements
            .iter()
            .map(|w| super::WaveAchievementView {
                id: &w.id,
                wave: w.wave,
                name: &w.name,
                description: &w.description,
                earned: g.saga.waves_beaten.contains(&w.wave),
                lines: super::effects::wave(w),
            })
            .collect(),
        waves_known: career::flag_set(g, arrival::ARRIVED_FLAG),
    }
}

/// The career's records and what it gives every run.
pub(super) fn career(r: &Rules, g: &GameState) -> CareerView {
    CareerView {
        retirements: g.career.retirements,
        best_run_days: g.career.best_run_days,
        best_run_credits: g.career.best_run_credits,
        best_from_act1: career::best_from_act1(r, g),
        best_run_shipments: g.career.best_run_shipments,
        peak_power: g.career.peak_power,
        starting_credits: career::starting_credits(r, g),
        boredom_resistance: career::boredom_resistance(r, g),
        lifetime_shipments: g.career.lifetime.shipments,
        lifetime_credits_earned: g.career.lifetime.credits_earned,
        lifetime_days: g.career.lifetime.days,
        lifetime_buildings_built: g.career.lifetime.buildings_built,
        lifetime_research_completed: g.career.lifetime.research_completed,
        max_ideology_ranks: g.saga.ideology_record.clone(),
    }
}
