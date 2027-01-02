//! The Stats panel and retirement: the career's records, the next run's preview and the achievements.

use serde::Serialize;

use super::{axes, AxisView, ProgressView, Text};
use crate::content::content;
use crate::fx::Fx;
use crate::modules::*;
use crate::rules::Rules;
use crate::state::{GameState, RunMark, SentCredits};
use std::borrow::Cow;
use std::collections::BTreeMap;

/// One entry of the achievements grid (282).
#[derive(Debug, Clone, Serialize)]
pub struct AchievementView {
    pub id: Text,
    pub name: Text,
    pub description: Text,
    pub earned: bool,
    /// Its count now in its scope (today, this run or this timeline), against its target;
    /// `None` for one only an event settles (a launch's pay or demand, a wave won).
    pub progress: Option<ProgressView>,
    /// Why it can't be earned now, though it can later (`achievements::closed`): "Not this
    /// run" (a day limit passed, or the run is no longer hands-free), "Not this timeline" (a
    /// year limit passed, or the timeline is no longer hands-free).
    pub closed: Option<&'static str>,
}

/// One row of the achievements grid (282): it pays its reward once `needed` of its
/// entries are earned (all but one at baseline).
#[derive(Debug, Clone, Serialize)]
pub struct AchievementRowView {
    pub id: Text,
    pub name: Text,
    /// Its stage ("Act 2").
    pub stage: Text,
    /// (532) A hands-free row, its entries done in one hands-free `run` or `timeline`.
    pub hands_free: Option<crate::content::HandsFree>,
    pub reward: Cow<'static, str>,
    /// Shown: its stage reached, an entry of it earned, or enough of the row before it.
    pub visible: bool,
    pub earned: u32,
    pub needed: u32,
    /// The reward is live (`earned >= needed`).
    pub paid: bool,
    pub entries: Vec<AchievementView>,
}

/// (532) What the hands-free marker shows: the run's state, and the timeline's while the
/// Hands-free timelines row shows (566).
#[derive(Debug, Clone, Serialize)]
pub struct HandsFreeView {
    /// The run's days so far, day 1 to the day being run.
    pub days: u64,
    /// What ended the run's, and when; `None` while it is hands-free.
    pub run_ended: Option<crate::state::HandStep>,
    /// The timeline's shows: its row does (`AchievementRowView::visible`).
    pub timeline: bool,
    /// What ended the timeline's, and when; `None` while it is hands-free.
    pub timeline_ended: Option<crate::state::HandStep>,
}

/// The Achievements view (282): the grid, and whether this run and timeline are still
/// hands-free.
#[derive(Debug, Clone, Serialize)]
pub struct AchievementsView {
    pub rows: Vec<AchievementRowView>,
    /// (532) The hands-free marker, from Act 2 on.
    pub hands_free: Option<HandsFreeView>,
    /// Entries a row may miss and still pay.
    pub missing_allowed: u32,
    /// Entries earned in an ordinary row that reveal the next.
    pub reveal_after: u32,
    /// The wave achievements (290), apart from the grid; `waves_known` once the arrival
    /// has been seen (before it the client shows "??", Cheats on shows them).
    pub waves: Vec<WaveAchievementView>,
    pub waves_known: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct WaveAchievementView {
    pub id: Text,
    pub wave: u32,
    pub name: Text,
    pub description: Text,
    pub earned: bool,
    /// Its reward as effect lines (289, `effects::wave`).
    pub lines: Vec<super::effects::EffectGroup>,
}

/// The career at a glance: bests and what the next run starts with.
#[derive(Debug, Clone, Serialize)]
pub struct CareerView {
    pub retirements: u32,
    pub best_run_days: u64,
    /// The Selene stipend (536) the next run starts with (from the bests so far, this run excluded).
    pub starting_credits: Fx,
    /// Its rule, for its hover.
    pub starting_credits_rule: String,
    /// (541) The propellant the stipend gives beside them.
    pub starting_propellant: Fx,
    /// The boredom growth multiplier from the career's longest run (371: boredom resistance).
    pub boredom_resistance: Fx,
    /// (458) Over every timeline (`Saga::ideology_record`), not the timeline's bests of that name.
    pub max_ideology_ranks: BTreeMap<String, i64>,
}

/// (535) Stats' Runs compared: this timeline's runs so far. All of it starts again with a new
/// timeline; the career's longest run ([`CareerView::best_run_days`]) alone is kept.
#[derive(Debug, Clone, Serialize)]
pub struct TimelineRunsView {
    /// The best of each figure over the timeline's finished runs (each from whichever run did
    /// best), Act 1's run left out; none before one ends.
    pub best: Option<BestRunView>,
    /// Every run of the timeline together, this one so far included.
    pub total: RunTotalsView,
}

#[derive(Debug, Clone, Serialize)]
pub struct BestRunView {
    pub credits_earned: Fx,
    pub shipments: u32,
    pub buildings_built: u32,
    pub research_completed: u32,
    pub peak_energy: Fx,
    pub days: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct RunTotalsView {
    pub credits_earned: Fx,
    pub shipments: u32,
    pub buildings_built: u32,
    pub research_completed: u32,
    pub days: u64,
}

/// What the next run would start with if this one retired now (forced or not).
#[derive(Debug, Clone, Serialize)]
pub struct NextRunView {
    /// The career's longest run after this one (371: what boredom resistance reads).
    pub best_run_days: u64,
    pub boredom_resistance: Fx,
    /// (489) Where that resistance starts, its most, and what it covers, for its hover.
    pub resistance_hint: String,
    /// (650) The days a run must last to raise that resistance above today's; none at its most.
    pub days_to_raise: Option<u64>,
    /// (650) The Selene stipend's credits after this run, and the credits a run must earn to raise them above
    /// today's ([`CareerView::starting_credits`]); none when no run can.
    pub starting_credits: Fx,
    /// Their rule with this run counted, as [`CareerView::starting_credits_rule`] is without it.
    pub starting_credits_rule: String,
    pub credits_to_raise: Option<Fx>,
    /// (666) What this run has earned toward them: a project's fixed credits don't count.
    pub credits_toward: Fx,
    /// Each axis's starting score and rank (carried through the gap).
    pub ideology: Vec<AxisView>,
    /// (521) Days would pass before the next run, so the scores fade: false on the arrival's
    /// eve and from the arrival on (`career::gap_passes`).
    pub ideology_fades: bool,
    /// (548) The least ideology score a run starts with: one under it starts at 0 (`ideology.carry_min`).
    pub ideology_min: Fx,
    /// (526) The credits a retirement now would send to Earth's shipyards and the ship points
    /// they become; none when nothing would go or the run can't retire.
    pub sent: Option<SentCredits>,
}

/// The next run if this one retired now.
pub(super) fn next_run(r: &Rules, g: &GameState) -> NextRunView {
    let after = career::next_run_preview(r, g);
    NextRunView {
        best_run_days: after.career.best_run_days,
        boredom_resistance: career::boredom_resistance(r, &after),
        resistance_hint: resistance_hint(r),
        days_to_raise: career::days_to_raise(r, g),
        starting_credits: career::starting_credits(r, &after),
        starting_credits_rule: stipend_rule(r, after.career.best_run_credits),
        credits_to_raise: career::credits_to_raise(r, g),
        credits_toward: career::record_credits(&g.run.stats),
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

/// (489, 650) What a retirement now would bring ([`next_start`]).
#[derive(Debug, Clone, serde::Serialize)]
pub struct NextStart {
    pub rows: Vec<StartRow>,
    /// (666) Of its processors, those CIPHER holds from the start.
    pub hacked: u32,
    /// The years between the runs; none without a calendar (Act 1).
    pub away: Option<AwayView>,
}

/// (650) The gap of a retirement now: the days until the next run starts, the calendar year it starts in, and
/// what Earth's tracks gain by then.
#[derive(Debug, Clone, serde::Serialize)]
pub struct AwayView {
    /// 0 when no day passes: on the arrival's eve, and from the arrival on.
    pub days: u64,
    pub year: i64,
    /// Each track that gains something, in content order.
    pub tracks: Vec<TrackGain>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct TrackGain {
    pub id: Text,
    pub name: Text,
    pub gain: Fx,
    /// The names of the upgrades it reaches, lowest row first.
    pub reached: Vec<Text>,
}

/// What came of `g`'s calendar and tracks by the time `h`, the run after its retirement, starts.
fn away(r: &Rules, g: &GameState, h: &GameState) -> Option<AwayView> {
    let (was, now) = (g.saga.timeline.as_ref()?, h.saga.timeline.as_ref()?);
    let c = content();
    let points = |t: &crate::state::Timeline, id: &str| t.earth_tech.tracks.get(id).copied().unwrap_or(Fx::ZERO);
    let tracks = c.earth_tech_tracks.iter().filter_map(|t| {
        let new = |id: &String| now.earth_tech.reached.contains_key(id) && !was.earth_tech.reached.contains_key(id);
        let mut reached: Vec<_> = c.earth_tech.iter().filter(|x| x.track == t.id && new(&x.id)).collect();
        reached.sort_by_key(|x| x.row);
        let gain = points(now, &t.id) - points(was, &t.id);
        let reached = reached.into_iter().map(|x| x.label.as_str()).collect();
        (gain > Fx::ZERO).then_some(TrackGain { id: &t.id, name: &t.name, gain, reached })
    });
    Some(AwayView { days: now.day - was.day, year: timeline::year_of(r, now.day), tracks: tracks.collect() })
}

/// What the credits and propellant of `career.stipend_*` are called; `retirement.stipend` in
/// `content/panels.json` names it too (a test holds the two together).
pub(crate) const STIPEND: &str = "Selene stipend";

/// Everything the next run starts with if this one retired now (489), by kind in the order
/// `starts::Kind` lists them, each in content order, and what passes before it starts (650). Plays a
/// retirement on a copy (`career::starts::next`), so the page asks for it apart from the view, only while
/// the Retirement panel is open.
pub fn next_start(r: &Rules, g: &GameState) -> NextStart {
    use career::starts::{Kind, Origin, Part};
    let c = content();
    let best = g.career.best_run_credits.max(career::record_credits(&g.run.stats));
    let label = |p: &Part| match &p.origin {
        Origin::EveryRun => "Every run".to_string(),
        // 493: with no days to pass before the arrival, or from it on, nothing fades.
        Origin::Kept if p.kind == Kind::Ideology && career::gap_passes(r, g) > 0 => {
            "Carried over, faded by retiring".to_string()
        }
        Origin::Kept => "Carried over from this run".to_string(),
        // The rule is the credits'; its propellant (541) is the same every run.
        Origin::Stipend if p.id == economy::CREDITS => format!("{STIPEND} ({})", stipend_rule(r, best)),
        Origin::Stipend => STIPEND.to_string(),
        Origin::Project(id) | Origin::Event(id) => super::name(id),
        Origin::Wave => "Wave achievement".to_string(),
        Origin::Modifier(key) => {
            let by: Vec<String> =
                crate::modifiers::modifier_sources(r, g, key).into_iter().map(|(s, _)| s.label()).collect();
            by.join(", ")
        }
        // 626: a grant's rows are its effect; any other talent's effect stands beside its name.
        Origin::Talent(id) => match c.cortex.effect(id) {
            Some(e) if e.grant.is_empty() => crate::modifiers::Source::Cortex(&e.talent).label_and_effect(),
            _ => format!("{} (Cortex)", cortex::talent_name(id)),
        },
        Origin::QueuedTalents => "Talents that start with the run (Cortex)".to_string(),
        Origin::Buildings => "The buildings you start with".to_string(),
        Origin::Startup => "Your startup program".to_string(),
        Origin::ForGood => "Researched for good".to_string(),
        Origin::ThisTimeline => "Kept until this timeline ends".to_string(),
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
    let (mut parts, after) = career::starts::next(r, g);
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
    NextStart { rows, hacked: crate::modules::cipher::hacked(&after), away: away(r, g, &after) }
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
    let rows: Vec<AchievementRowView> = content()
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
    let timeline = rows.iter().any(|row| row.visible && row.hands_free == Some(crate::content::HandsFree::Timeline));
    AchievementsView {
        rows,
        hands_free: achievements::open_to_earn(g).then(|| super::HandsFreeView {
            days: g.run.day + 1,
            run_ended: g.run.hand,
            timeline,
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
    let act1_end = Some(career::Ending::Act1End.kind());
    let counted: Vec<&RunMark> = runs.iter().filter(|m| m.ended.as_deref() != act1_end && m.end.is_some()).collect();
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
