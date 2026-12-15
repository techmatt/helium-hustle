//! The Stats panel and retirement: the career's records, the next run's preview and the achievements.

use super::{axes, AchievementRowView, AchievementView, AchievementsView, CareerView, NextRunView, ProgressView};
use crate::content::content;
use crate::modules::*;
use crate::rules::Rules;
use crate::state::GameState;

/// The next run if this one retired now.
pub(super) fn next_run(r: &Rules, g: &GameState) -> NextRunView {
    let after = career::next_run_preview(r, g);
    NextRunView {
        starting_credits: career::starting_credits(r, &after),
        best_run_days: after.career.best_run_days,
        boredom_resistance: career::boredom_resistance(r, &after),
        buy_power_mult: career::buy_power_mult(r, &after),
        ideology: axes(r, &after),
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
            fixed_program: a.fixed_program,
            progress: standing.map(|(now, target, _)| ProgressView { now, target }),
            strictly_above: standing.is_some_and(|s| s.2),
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
            reward: &row.reward_description,
            visible: achievements::row_visible(r, g, row),
            earned: achievements::earned_in(g, &row.id),
            needed: achievements::needed(r, &row.id),
            paid: achievements::row_paid(r, g, &row.id),
            entries: achievements::entries(&row.id).map(entry).collect(),
        })
        .collect();
    AchievementsView {
        rows,
        program_fixed: achievements::program_fixed(g),
        hands_off_days: achievements::hands_off_days(g),
        missing_allowed: r.p.achievements.row_missing_allowed as u32,
        reveal_after: r.p.achievements.reveal_after as u32,
        auto_research: achievements::auto_research_open(r, g),
        waves: content()
            .wave_achievements
            .iter()
            .map(|w| super::WaveAchievementView {
                id: &w.id,
                wave: w.wave,
                name: &w.name,
                description: &w.description,
                earned: g.saga.waves_beaten.contains(&w.wave),
                placeholder: w.placeholder,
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
        best_run_shipments: g.career.best_run_shipments,
        peak_power: g.career.peak_power,
        starting_credits: career::starting_credits(r, g),
        boredom_resistance: career::boredom_resistance(r, g),
        buy_power_mult: career::buy_power_mult(r, g),
        lifetime_shipments: g.career.lifetime.shipments,
        lifetime_credits_earned: g.career.lifetime.credits_earned,
        lifetime_days: g.career.lifetime.days,
        lifetime_buildings_built: g.career.lifetime.buildings_built,
        lifetime_research_completed: g.career.lifetime.research_completed,
        max_ideology_ranks: g.career.max_ideology_ranks.clone(),
    }
}
