//! The Stats panel and retirement: the career's records, the next run's preview and the achievements.

use super::{
    axes, AchievementRowView, AchievementView, AchievementsView, BestRunView, CareerView, NextRunView, ProgressView,
    RunTotalsView, TimelineRunsView,
};
use crate::content::content;
use crate::fx::Fx;
use crate::modules::*;
use crate::rules::Rules;
use crate::state::{GameState, RunMark, When};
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
        ideology_min: r.p.ideology.carry_min,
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

/// (536) The Selene stipend's rule (`career::starting_credits`), with the credits of the
/// timeline's best run once there is one: read beside its amount wherever that shows.
fn stipend_rule(r: &Rules, best: Fx) -> String {
    let whole = |x: Fx| super::numbers::grouped(x.round_whole().floor_int());
    let earned = if best > Fx::ZERO { format!("{} ", whole(best)) } else { String::new() };
    format!(
        "{}% of your best run's {earned}credits this timeline, at least {}",
        super::numbers::trimmed(r.p.career.credits_bonus_fraction.mul_int(100)),
        whole(r.p.career.credits_bonus_min),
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
    let label = |p: &Part| match &p.origin {
        Origin::EveryRun => "Every run".to_string(),
        // 493: with no days to pass before the arrival, or from it on, nothing fades.
        Origin::Kept if p.kind == Kind::Ideology && career::gap_passes(r, g) > 0 => {
            "Carried over, faded by retiring".to_string()
        }
        Origin::Kept => "Carried over from this run".to_string(),
        // The rule is the credits'; its propellant (541) is the same every run.
        Origin::Stipend if p.id == economy::CREDITS => format!("Selene stipend ({})", stipend_rule(r, best)),
        Origin::Stipend => "Selene stipend".to_string(),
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
        starting_credits: career::starting_credits(r, g),
        starting_credits_rule: stipend_rule(r, g.career.best_run_credits),
        starting_propellant: career::starting_propellant(r, g),
        boredom_resistance: career::boredom_resistance(r, g),
        max_ideology_ranks: g.saga.ideology_record.clone(),
    }
}

/// (535) This timeline's runs so far ([`TimelineRunsView`]).
pub(super) fn timeline_runs(g: &GameState) -> TimelineRunsView {
    let runs = g.saga.timeline.as_ref().map_or(&g.career.act1.runs, |t| &t.chronicle.runs);
    // A Sandbox day moves the run's clock and not the calendar, so a run longer than its
    // stretch of calendar had one (`cheat::sandbox_hold`).
    // Longer by one alone is a run boredom ended, before its last day's calendar moved: so a
    // single Sandbox day isn't told, nor any for a run begun before the calendar. A victory
    // stops the calendar for good: from then on none is told.
    let sandboxed =
        |m: &RunMark, end: &When| !g.saga.victory && !m.start.act1 && m.days > end.day.saturating_sub(m.start.day) + 1;
    let act1_end = Some(career::Ending::Act1End.kind());
    let counted: Vec<&RunMark> = runs
        .iter()
        .filter(|m| m.ended.as_deref() != act1_end && m.end.as_ref().is_some_and(|e| !sandboxed(m, e)))
        .collect();
    // The chronicle keeps no research count: the log has each one, by run, since the last fall.
    let researched = |run: u32| {
        let log = g.career.log.iter().rev().take_while(|e| e.kind != "timeline_end");
        log.filter(|e| e.kind == "research" && e.run == run).count() as u32
    };
    let (c, s) = (&g.career.lifetime, &g.run.stats);
    TimelineRunsView {
        best: (!counted.is_empty()).then(|| BestRunView {
            credits_earned: counted.iter().map(|m| m.credits).max().unwrap_or_default(),
            shipments: g.career.best_run_shipments,
            buildings_built: counted.iter().map(|m| m.buildings).max().unwrap_or_default(),
            research_completed: counted.iter().map(|m| researched(m.run)).max().unwrap_or_default(),
            peak_energy: g.career.peak_power,
            days: counted.iter().map(|m| m.days).max().unwrap_or_default(),
        }),
        total: RunTotalsView {
            credits_earned: c.credits_earned.saturating_add(s.credits_earned),
            shipments: c.shipments + s.shipments,
            buildings_built: c.buildings_built + s.buildings_built,
            research_completed: c.research_completed + s.research_completed,
            days: c.days + g.run.day,
        },
    }
}
