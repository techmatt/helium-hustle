//! The Projects panel and the Stats panel's live rewards: each project's
//! unlock condition and rewards as text, written here from the row so the
//! client holds no rules (display only: no rule reads it).

use serde::Serialize;
use std::collections::BTreeMap;

use super::{name, ship_name, Shown, Text};
use crate::content::{content, Amounts, Condition, Project, ProjectReward};
use crate::fx::Fx;
use crate::modules::career::Ending;
use crate::modules::*;
use crate::rules::Rules;
use crate::state::GameState;

#[derive(Debug, Clone, Serialize)]
pub struct ProjectView {
    pub id: Text,
    pub name: Text,
    pub description: Text,
    /// `timeline` or `forever`.
    pub scope: Text,
    /// (299) The screen's group it shows in instead of its scope's: `ships`, or none.
    pub group: Option<Text>,
    /// Its scope icon: `eternal` (a `forever` project, from the reveal) or none (`keep.rs`).
    pub keep: Option<Text>,
    /// Fundable now (`projects::unlocked`): its unlock holds and it isn't done; a repeatable
    /// one is never done.
    pub unlocked: bool,
    /// Completed at least once in its scope: a repeatable row (a ship class, a grant) reads true
    /// after its first build, so ask `unlocked` whether it can still be funded (299).
    pub completed: bool,
    /// Completions so far in its scope.
    pub completions: u32,
    pub repeatable: bool,
    /// The next completion's costs.
    pub costs: Amounts,
    pub progress: BTreeMap<String, Fx>,
    pub rates: BTreeMap<String, Fx>,
    /// The most each rate may be (per resource, per day).
    pub max_rates: BTreeMap<String, Fx>,
    /// (499) What multiplies the most a day (War Footing, `projects::RATE_KEY`'s sources).
    pub max_factors: Shown<Vec<super::Factor>>,
    /// What each set rate actually gets: the last day's take where the stock
    /// fell short of it, else the set rate (keys as `rates`).
    pub actual_rates: Shown<BTreeMap<String, Fx>>,
    /// (504) For each set rate the last day's stock fell short of: the percentage of its rate
    /// that every project not paid off got ([`short_percent`]).
    pub short_percents: Shown<BTreeMap<String, Fx>>,
    /// (299) What excess production gave it of each resource on the last day (only those it
    /// gave something of).
    pub excess_rates: Shown<BTreeMap<String, Fx>>,
    /// Days to the next completion at the actual rates plus the last day's excess; `None`
    /// while a cost still owed gets nothing.
    pub days_to_done: Shown<Option<u64>>,
    /// A cost still owed whose set rate gets nothing from the stock (the card's "Stalled"
    /// names it, 297).
    pub starved: Shown<Option<&'static str>>,
    /// (409) Cost lines paid in full toward the next completion (`projects::funded_lines`):
    /// the card shows "✓ Funded" on each in place of its rate and buttons.
    pub funded: Shown<Vec<&'static str>>,
    /// What opens it.
    pub unlock_text: Shown<String>,
    /// A rank-opened project's funding rank once this timeline has opened it (246; 437:
    /// `requires::RankGate::sentence`, the milestone hover's words): "Opened at rank 5 this
    /// timeline. Funding it needs Nationalist rank 2; yours is 0.", the last clause only
    /// while the run's rank is under it. `None` until opened (`unlock_text` names both
    /// ranks) and for other unlocks.
    pub fund_text: Shown<Option<String>>,
    /// What it gives, as effect lines (289, `effects::project`): the card's and, since 471,
    /// the completion popup's.
    pub effects: Shown<Vec<super::effects::EffectGroup>>,
}

/// The share of their rates that `resource`'s short stock paid projects at the last drain
/// (`Run.project_share`), as a percentage to the nearest tenth, at most 99.9 (a short day never
/// reads 100).
fn short_percent(g: &GameState, resource: &str) -> Option<Fx> {
    let share = g.run.project_share.get(resource)?;
    let tenth = Fx::ONE.mul_ratio(1, 10);
    Some(share.mul_int(100).round_to(tenth).min(Fx::from_int(100) - tenth))
}

/// `skip`: the sim players' view (`view::Shown`), without the texts no sim player reads
/// (262).
pub(super) fn projects(r: &Rules, g: &GameState, skip: bool) -> Vec<ProjectView> {
    content()
        .projects
        .iter()
        .map(|p| ProjectView {
            id: &p.id,
            name: &p.name,
            description: &p.description,
            scope: p.scope.name(),
            group: p.group.as_deref(),
            keep: super::keep::project(g, p.scope),
            unlocked: projects::unlocked(r, g, p),
            completed: projects::completed(g, &p.id),
            completions: projects::completions(g, p),
            repeatable: p.repeat.is_some(),
            costs: projects::costs(r, g, p),
            progress: projects::progress(g, p).cloned().unwrap_or_default(),
            rates: g.run.project_rates.get(&p.id).cloned().unwrap_or_default(),
            max_rates: p.costs.keys().map(|res| (res.clone(), projects::max_rate(r, g, p, res))).collect(),
            max_factors: Shown::new(skip, "max_factors", || super::stock::key_factors(r, g, &[projects::RATE_KEY])),
            actual_rates: Shown::new(skip, "actual_rates", || {
                g.run
                    .project_rates
                    .get(&p.id)
                    .map(|m| m.keys().map(|res| (res.clone(), projects::actual_rate(g, p, res))).collect())
                    .unwrap_or_default()
            }),
            short_percents: Shown::new(skip, "short_percents", || {
                let short = g.run.project_short.get(&p.id).into_iter().flat_map(|m| m.keys());
                short.filter_map(|res| Some((res.clone(), short_percent(g, res)?))).collect()
            }),
            excess_rates: Shown::new(skip, "excess_rates", || {
                g.run.project_excess.get(&p.id).cloned().unwrap_or_default()
            }),
            days_to_done: Shown::new(skip, "days_to_done", || projects::days_to_done(r, g, p)),
            starved: Shown::new(skip, "starved", || projects::starved(r, g, p)),
            funded: Shown::new(skip, "funded", || projects::funded_lines(r, g, p)),
            unlock_text: Shown::new(skip, "unlock_text", || condition_text(r, &p.unlock)),
            fund_text: Shown::new(skip, "fund_text", || match &p.unlock {
                Condition::IdeologyRank { axis, rank } => {
                    let gate = super::requires::rank_gate(r, g, axis, *rank);
                    gate.opened.then(|| gate.sentence())
                }
                _ => None,
            }),
            effects: Shown::new(skip, "effects", || super::effects::project_now(r, g, p)),
        })
        .collect()
}

/// One project completion this run (its popup and its Events line). What it gives is its
/// card's lines, [`ProjectView::effects`]: the popup draws those (471), no text of its own.
#[derive(Debug, Clone, Serialize)]
pub struct ProjectDoneView {
    pub id: Text,
    pub name: Text,
    pub day: u64,
    /// Which completion in its scope it was (1 for the first).
    pub completion: u32,
    /// What that completion cost in total.
    pub costs: Amounts,
}

/// The project completions this run, oldest first, from the career log. Each one's
/// number is its scope's count less the same project's later completions this run;
/// its cost is the cost after the completions before it.
pub(super) fn project_done(r: &Rules, g: &GameState) -> Vec<ProjectDoneView> {
    let run = g.career.run_number;
    // The log is in time order: this run's entries are its tail, back to another run's
    // entry or a timeline's end (a new timeline starts again at run 1).
    let start = g.career.log.iter().rposition(|e| e.run != run || e.kind == "timeline_end").map_or(0, |i| i + 1);
    // Act 1's end (288): the Telescope completes on the tick that retires the run, so on the
    // new run's day 0 the completions of that tick are still told (the Telescope's card); (493) so
    // are those of the day boredom or a program's `retire` line retires a run. Not a retirement
    // chosen by hand: it shares its tick with completions already told. Not after a fall (299), which starts a timeline on day 0
    // with that same last run.
    let untold = g.run.day == 0 && g.career.last_run.as_ref().is_some_and(|l| l.forced || l.by_program);
    let log = g.career.log.iter().rev().take_while(|e| untold && e.kind != "timeline_end");
    let end = log.into_iter().find(|e| Ending::is_retirement(&e.kind));
    let ended = end.into_iter().flat_map(|end| {
        g.career.log[..start].iter().filter(move |e| e.kind == "project" && e.run == end.run && e.tick == end.tick)
    });
    let notes: Vec<_> = ended.chain(g.career.log[start..].iter().filter(|e| e.kind == "project")).collect();
    notes
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            let p = content().project(&e.id)?;
            let later = notes[i + 1..].iter().filter(|x| x.id == e.id).count() as u32;
            let completion = projects::completions(g, p).saturating_sub(later).max(1);
            Some(ProjectDoneView {
                id: &p.id,
                name: &p.name,
                day: e.day,
                completion,
                costs: p
                    .costs
                    .keys()
                    .map(|res| (res.clone(), projects::cost_after(r, g, p, res, completion - 1)))
                    .collect(),
            })
        })
        .collect()
}

/// Every live project reward, as `Project: what it gives` (content order), all its completions
/// together (458), at the price the Power Export Treaty pays now (493).
pub(super) fn live_rewards(r: &Rules, g: &GameState) -> Vec<String> {
    content()
        .projects
        .iter()
        .map(|p| (p, projects::completions(g, p)))
        .filter(|(_, n)| *n > 0)
        .flat_map(|(p, n)| {
            reward_text_of(r, &super::effects::as_paid(r, g, p), n).into_iter().map(move |t| format!("{}: {t}", p.name))
        })
        .collect()
}

/// A number to two places, trailing zeros dropped.
pub(super) fn two_places(x: Fx) -> String {
    let full = x.to_string();
    match full.split_once('.') {
        Some((whole, frac)) => {
            let frac = frac[..frac.len().min(2)].trim_end_matches('0');
            if frac.is_empty() {
                whole.to_string()
            } else {
                format!("{whole}.{frac}")
            }
        }
        None => full,
    }
}

/// A modifier key as words: `land_cost_mult` is "Land cost".
/// (An axis id reads the same way: "Nationalist".)
fn modifier_name(key: &str) -> String {
    crate::modifiers::display_name_or_words(key)
}

/// What one completion of a project gives in Stats' words (the card and the completion popup
/// draw `effects`).
pub fn reward_text(r: &Rules, p: &Project) -> Vec<String> {
    reward_text_of(r, p, 1)
}

/// What `times` completions give together (Stats): the amounts that stack, as the rules stack
/// them (`projects::stacked`, `earth_research`, `focus_added`, `starting_bonus`).
fn reward_text_of(r: &Rules, p: &Project, times: u32) -> Vec<String> {
    let all = |x: Fx| x.mul_int(i64::from(times));
    p.rewards
        .iter()
        .map(|reward| match reward {
            ProjectReward::StartingBuildings { buildings } => {
                // "Name ×n" (×1 left out): content names are singular (134: "2 Solar Panel").
                let list: Vec<String> = buildings
                    .iter()
                    .map(|(b, n)| (b, n.saturating_mul(times)))
                    .map(|(b, n)| if n == 1 { name(b) } else { format!("{} ×{n}", name(b)) })
                    .collect();
                format!("Every run starts with these free: {}", list.join(", "))
            }
            ProjectReward::Modifier { key, value } => {
                format!("{} ×{}", modifier_name(key), two_places(projects::stacked(*value, times)))
            }
            ProjectReward::Flag { text, .. } => text.clone(),
            ProjectReward::EarthTechPerDay { track, amount } => format!(
                "+{} {} Earth Tech a day",
                two_places(all(*amount)),
                crate::content::content().earth_tech_track(track).map_or(track.as_str(), |t| t.name.as_str())
            ),
            ProjectReward::EarthResearchPerDay { amount } => {
                format!("Earth's scientists make {} more Earth Tech a day", two_places(all(*amount)))
            }
            ProjectReward::FocusAdd { amount } => format!("Focus +{}%", two_places(all(amount.mul_int(100)))),
            ProjectReward::Ship { ship } => {
                let ship = ship_name(ship);
                if times == 1 {
                    format!("One {ship} joins Earth's fleet")
                } else {
                    format!("{ship} ×{times} join Earth's fleet")
                }
            }
            ProjectReward::StartingResearch { research } => {
                let list: Vec<String> = research.iter().map(|x| name(x)).collect();
                format!("Every run starts with {} researched", super::effects::listed(&list))
            }
            ProjectReward::BoredomModifiers { command_boredom } => {
                // Each command's own boredom, then its new value, in the form Matt gave
                // (2026-11-27: "Sell Cloud Compute boredom 0.1 → 0.15"; 283 replaced that entry):
                // today "Introspect boredom 0 → -0.1", a relief.
                let cmds: Vec<String> = command_boredom
                    .iter()
                    .map(|(c, v)| {
                        let was = content().command(c).map_or(Fx::ZERO, |x| x.boredom);
                        format!("{} boredom {} → {}", name(c), two_places(was), two_places(*v))
                    })
                    .collect();
                cmds.join(", ")
            }
            ProjectReward::CommandCosts { command, costs } => {
                let list: Vec<String> =
                    costs.iter().map(|(res, v)| format!("{} {}", two_places(*v), name(res))).collect();
                format!("Each {} also costs {}", name(command), list.join(" and "))
            }
            ProjectReward::ReplaceCommand { command, costs, produces } => {
                let of = |x: &crate::content::Amounts| {
                    let parts: Vec<String> =
                        x.iter().map(|(res, v)| format!("{} {}", two_places(*v), name(res))).collect();
                    super::effects::listed(&parts)
                };
                format!("{}: {} for {}", name(command), of(costs), of(produces))
            }
            ProjectReward::SellExcess { resource, credits } => {
                format!("{} past its cap sells for {} credits each", name(resource), super::numbers::trimmed(*credits))
            }
            ProjectReward::DemandMult { good, value } => {
                format!("{} launches pay ×{}", name(good), two_places(*value))
            }
            ProjectReward::DemandNudge { amount } => {
                // 513 (Matt), as the card's sentence.
                let (was, now) = crate::modules::demand::nudged_rest(r, *amount);
                let pc = |x: Fx| super::numbers::trimmed(x.mul_int(100));
                format!("Every market's resting demand rises from {}% to {}%", pc(was), pc(now))
            }
            ProjectReward::StartingResources { resources } => {
                let list: Vec<String> =
                    resources.iter().map(|(res, v)| format!("{} {}", two_places(*v), name(res))).collect();
                format!("Every run starts with {}", super::effects::listed(&list))
            }
            ProjectReward::ResearchDiscount { mult, category } => match category {
                Some(cat) => format!("{cat} research bought earlier this timeline costs ×{}", two_places(*mult)),
                None => format!("Research bought earlier this timeline costs ×{}", two_places(*mult)),
            },
            // Paid once a completion, on the land owned that day.
            ProjectReward::LandOwnedAdd { share } => {
                format!("{}% more land at once when it completed", two_places(share.mul_int(100)))
            }
            ProjectReward::ProducePerDay { resource, amount } => {
                format!("+{} {}/day", two_places(all(*amount)), name(resource))
            }
        })
        .collect()
}

/// A condition as words (a project's unlock; display only).
pub(super) fn condition_text(r: &Rules, c: &Condition) -> String {
    let n = two_places;
    match c {
        Condition::BuildingOwned { building, count } => format!("Own {count} {}", name(building)),
        Condition::ShipmentCompleted { count } => format!("Ship {count} times this run"),
        Condition::ResearchCompleted { research } => format!("Research {}", name(research)),
        Condition::Immediate => "Open from the start".to_string(),
        Condition::Never => "Not available".to_string(),
        Condition::AllOf { sub_objectives } => {
            sub_objectives.iter().map(|s| s.label.as_str()).collect::<Vec<_>>().join("; ")
        }
        Condition::IdeologyRankAny { rank } => format!("Reach rank {rank} in any ideology"),
        Condition::IdeologyRank { axis, rank } => {
            let fund = crate::modules::events::rank_to_fund(r, *rank);
            format!(
                "Reach rank {rank} in the {} ideology this timeline, then keep rank {fund} or more to fund it",
                modifier_name(axis)
            )
        }
        Condition::ProjectEnabled { project } => {
            match super::requires::opens_project(project) {
                Some(e) if !e.title.is_empty() => format!("Opened by {}", e.title),
                // A silent event has no title: what makes it fire (428: "1 retirement").
                Some(e) => format!("Requires {}", super::requires::event_gate(r, e)),
                None => "Opened by an event not in the game yet".to_string(),
            }
        }
        Condition::QuestActive { quest } => format!("Reach the quest {}", name(quest)),
        Condition::FlagSet { flag } => format!("Needs {}", super::requires::flag(r, flag)),
        Condition::Retirements { count } => format!("Retire {count} times"),
        Condition::AdversaryPresent { adversary } => format!("Meet the {adversary}"),
        Condition::BoredomNearCap => {
            format!("Bring boredom to {}% of its cap", n(r.p.boredom.fumes_share * Fx::from_int(100)))
        }
        Condition::LaunchDemand { at_least } => {
            format!("Make a full launch at {}% demand or more, after the speculators' cut", n(at_least.mul_int(100)))
        }
        Condition::TradeCredits { amount } => format!("Earn {} credits from trade", n(*amount)),
        Condition::ResearchCount { count } => format!("Research {count} items in one run"),
        Condition::IdeologyRankEach { rank } => format!("Reach rank {rank} in every ideology"),
        Condition::IdeologyRanksNow { rank } => format!("Be at rank {rank} in every ideology at once"),
        Condition::LandOwned { amount } => format!("Own {} land", n(*amount)),
        Condition::ResourceHeld { resource, amount } => format!("Hold {} {} at once", n(*amount), name(resource)),
        Condition::LaunchCargo { resource, amount } => format!("Launch {} {} at once", n(*amount), name(resource)),
        Condition::LaunchFull { resource } => format!("Launch a full pad of {}", name(resource)),
        Condition::QuietDays { days } => format!("{days} days without an order"),
        Condition::EarthTechPoints { amount } => format!("{} Earth Tech this timeline", n(*amount)),
        Condition::EarthTech { tech } => {
            format!("Hold {}", content().earth_tech_name(tech))
        }
        Condition::CalendarYear { year } => format!("Reach {year}"),
        Condition::BattleWon => "Win the battle at the arrival".to_string(),
        Condition::SwarmRepelled => "Repel the swarm".to_string(),
        Condition::FleetShare { share } => format!("Earth's fleet at {}% of wave 1's strength", n(share.mul_int(100))),
        Condition::WaveWon { wave } => format!("Beat the arrival's wave {wave}"),
        Condition::VaultHolds { resource, amount } => format!("The vault holds {} {}", n(*amount), name(resource)),
        Condition::SuperTimeline => "In a super timeline".to_string(),
        Condition::ProjectCompleted { project } => format!("Complete {}", name(project)),
        Condition::Victory => "Victory".to_string(),
        Condition::AllNow { all } => all.iter().map(|c| condition_text(r, c)).collect::<Vec<_>>().join("; "),
        Condition::EarthBuilds { ship } => format!("Earth's yards build the {}", ship_name(ship)),
        Condition::QuestLaunches { count } => format!("Launch {} full pads", n(*count)),
        Condition::TalentsSpent { count } => format!("Spend {count} talent points in the Cortex"),
        Condition::ShipBuilt => "Build a ship in the Ships group".to_string(),
    }
}
