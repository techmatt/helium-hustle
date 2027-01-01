//! The Story panel: the active quest, side quests, acts, completed quests and this run's event texts.

use serde::Serialize;

use super::{keep, Text};
use crate::content::{content, panels, Condition, Event, Shows, Trigger};
use crate::fx::Fx;
use crate::modules::*;
use crate::rules::Rules;
use crate::state::GameState;

/// A countable condition's progress.
#[derive(Debug, Clone, Serialize)]
pub struct ProgressView {
    pub now: Fx,
    pub target: Fx,
}

#[derive(Debug, Clone, Serialize)]
pub struct SubObjectiveView {
    pub id: Text,
    pub label: Text,
    pub done: bool,
    pub progress: Option<ProgressView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct QuestView {
    pub id: Text,
    /// The condition's type (`building_owned`, `research_count`, ...).
    pub kind: &'static str,
    pub title: Text,
    /// Its mechanics text: the task line and what completing it does.
    pub goal: Text,
    pub reward: Text,
    /// Its story's panels (`content::panels`), one modal page each, shown as it becomes active.
    pub story: Vec<Text>,
    pub progress: Option<ProgressView>,
    /// Its parts: an `all_of`'s sub-objectives, latched, or a `hands_free_run`'s, each done only
    /// while it holds in a run that counts.
    pub sub_objectives: Vec<SubObjectiveView>,
    /// (564) A `hands_free_run` quest's: whether this run counts for it.
    pub run: Option<QuestRunView>,
    /// (599) A `fleet_share` quest's: how today's intel raises the target, if it does.
    pub intel: Option<QuestIntelView>,
    /// Its number (`1.5`, from the chain), if it carries one.
    pub beat: Option<Text>,
    /// The act it belongs to (`content/acts.json`).
    pub act: Option<u32>,
    /// A later chain quest exists (false on the last, which never completes).
    pub more: bool,
    /// Its picture's file stem (display only; the UI's `src/assets/quests/`), if it has one.
    pub picture: Option<Text>,
}

/// (599) A `fleet_share` quest's target with no intel, and the swarm's multiplier at today's.
#[derive(Debug, Clone, Serialize)]
pub struct QuestIntelView {
    pub base: Fx,
    pub mult: Fx,
}

fn quest_intel(r: &Rules, g: &GameState, c: &Condition) -> Option<QuestIntelView> {
    let Condition::FleetShare { share } = c else { return None };
    let rank = scouts::rank_now(r, g);
    (rank > 0)
        .then(|| QuestIntelView { base: scouts::wave_strength_at(r, 1, 0) * *share, mult: scouts::strength(r, rank) })
}

/// (564) Whether this run counts for a `hands_free_run` quest (`events::RunStanding`).
#[derive(Debug, Clone, Serialize)]
pub struct QuestRunView {
    /// `counts`, `not_yet` (on its first day, when it still can), or why it can't: `before_quest` (595: it
    /// began before the quest opened; told before any other), `locked` (no Metaprogramming),
    /// `no_startup`, `not_loaded` or `by_hand`.
    pub standing: &'static str,
    /// What the player did by hand, and when, on `by_hand`.
    pub ended: Option<crate::state::HandStep>,
    /// What it takes besides (`events::run_needs`): on `not_yet` the step that lets this run count
    /// (`programs::first_day_step`), else what the next run needs, `startup` or `save`.
    pub needs: Option<&'static str>,
}

fn quest_run(r: &Rules, g: &GameState, quest: &str) -> QuestRunView {
    use events::RunStanding as S;
    let (standing, ended) = match events::run_standing(g, quest) {
        S::Counts => ("counts", None),
        S::BeforeQuest => ("before_quest", None),
        S::Locked => ("locked", None),
        S::NotYet => ("not_yet", None),
        S::NoStartup => ("no_startup", None),
        S::NotLoaded => ("not_loaded", None),
        S::ByHand(step) => ("by_hand", Some(step)),
    };
    QuestRunView { standing, ended, needs: events::run_needs(r, g, quest) }
}

/// A side quest started (its trigger happened) or completed, for Story's timeline.
#[derive(Debug, Clone, Serialize)]
pub struct SideQuestView {
    pub id: Text,
    pub beat: Option<Text>,
    pub title: Text,
    /// Its mechanics text: the task line and what completing it does.
    pub goal: Text,
    pub reward: Text,
    /// Its story's panels (`content::panels`), one popup page each.
    pub story: Vec<Text>,
    /// Its payoff's panels once done (its Story card shows them after its story; its
    /// completion modal reads the completed quest's `story` entry); empty while open.
    pub payoff: Vec<Text>,
    /// The chain quest whose completion started it (it branches off that beat).
    pub parent: Option<Text>,
    pub done: bool,
    /// Its condition's progress, while not done.
    pub progress: Option<ProgressView>,
    /// Its picture's file stem (display only; the UI's `src/assets/quests/`), if it has one.
    pub picture: Option<Text>,
    /// Its reward's scope icon: `legacy`, `eternal` or none (no reward; `keep.rs`).
    pub keep: Option<Text>,
}

/// An act the story has reached (its first quest is active or completed).
#[derive(Debug, Clone, Serialize)]
pub struct ActView {
    pub act: u32,
    pub name: Text,
}

/// An event's text (a completed quest or a fired one-off event).
#[derive(Debug, Clone, Serialize)]
pub struct StoryView {
    pub id: Text,
    pub title: Text,
    /// A one-off event's one line (empty on a quest, and on a one-off without one).
    pub summary: Text,
    /// A quest's mechanics text (empty on a one-off event).
    pub goal: Text,
    pub reward: Text,
    /// A one-off event's mechanics text (empty on a quest).
    pub effect: Text,
    /// A one-off event's text (empty on a quest, and on a one-off with a `story`).
    pub body: Text,
    /// A chain quest (not a side quest or one-off event): its transition is
    /// a story modal in the UI.
    pub chain: bool,
    /// A quest's (or `once` one-off's) story (shown as it became active) and a
    /// quest's payoff (shown as it completed): their panels, one modal page each. A quest whose
    /// turn never came (629) has no story, and one skipped so no payoff either.
    pub story: Vec<Text>,
    pub payoff: Vec<Text>,
    /// Its number, on quests that carry one: a chain quest's from the chain, a side quest's from its row.
    pub beat: Option<Text>,
    /// A chain quest's act (`content/acts.json`); `None` for the rest.
    pub act: Option<u32>,
    /// Its picture's file stem (display only; the UI's `src/assets/quests/`), if it has one.
    pub picture: Option<Text>,
    /// (299) A chain quest a later one's goal skipped (`events::skip_to`): completed with
    /// its rewards, but told by no popup or scene of its own: Ahead of Schedule lists it (564).
    pub skipped: bool,
    /// (582, 594) The scene a new system's card waits on (`scene_come`), or the chain quest whose
    /// completion popup it follows: its own popup shows right after that one, and only then.
    pub after_scene: Option<Text>,
    pub after_quest: Option<Text>,
    /// (603) What its popup's picture shows, on a card that introduces a page.
    pub shows: Option<ShowsView>,
    /// (635) Listed in Events with no popup of its own: the Retirement card, once the player has retired
    /// (`events::told_late`).
    pub quiet: bool,
    /// The day a one-off event fired this run (the Events list's order beside the
    /// project completions); `None` on a quest.
    pub day: Option<u64>,
}

/// (603) `content::Shows`, its tracks named.
#[derive(Debug, Clone, Serialize)]
pub struct ShowsView {
    pub panel: Text,
    pub adversary: Option<Text>,
    pub tracks: Vec<ShownTrack>,
    /// On the Projects page, the ship beside the Ships heading: the first class opened this timeline.
    pub ship: Option<ShownShip>,
}

/// A ship in the picture, by its project.
#[derive(Debug, Clone, Serialize)]
pub struct ShownShip {
    pub id: Text,
    pub name: Text,
}

/// A track in the picture: the ones the card names (`sharp`), and around them those no scene opens,
/// so one still hidden is never drawn.
#[derive(Debug, Clone, Serialize)]
pub struct ShownTrack {
    pub id: Text,
    pub name: Text,
    pub sharp: bool,
}

fn shows(r: &Rules, g: &GameState, s: &'static Shows) -> ShowsView {
    let tracks = content().earth_tech_tracks.iter().filter(|_| !s.tracks.is_empty());
    ShowsView {
        panel: &s.panel,
        adversary: s.adversary.as_deref(),
        tracks: tracks
            .map(|t| (t, s.tracks.contains(&t.id)))
            .filter(|(t, sharp)| *sharp || t.opens_with.is_none())
            .map(|(t, sharp)| ShownTrack { id: &t.id, name: &t.name, sharp })
            .collect(),
        ship: if s.ships { projects::first_ship(r, g) } else { None }.map(|p| ShownShip { id: &p.id, name: &p.name }),
    }
}

/// The quest in progress, with its sub-objectives.
pub(super) fn quest(r: &Rules, g: &GameState) -> Option<QuestView> {
    let c = content();
    events::active_quest(g).map(|q| QuestView {
        id: &q.id,
        kind: events::kind(&q.condition),
        title: &q.title,
        goal: &q.goal,
        reward: &q.reward,
        story: panels(&q.story),
        progress: progress(events::progress(r, g, &q.condition)),
        sub_objectives: match &q.condition {
            Condition::AllOf { sub_objectives } => sub_objectives
                .iter()
                .map(|s| SubObjectiveView {
                    id: &s.id,
                    label: &s.label,
                    done: g.career.completed_sub_objectives.contains(&events::sub_key(&q.id, &s.id)),
                    progress: progress(events::progress(r, g, &s.condition)),
                })
                .collect(),
            Condition::HandsFreeRun { parts } => {
                let counts = events::run_standing(g, &q.id) == events::RunStanding::Counts;
                parts
                    .iter()
                    .map(|s| SubObjectiveView {
                        id: &s.id,
                        label: &s.label,
                        done: counts && events::holds(r, g, &q.id, &s.condition),
                        progress: progress(events::progress(r, g, &s.condition)),
                    })
                    .collect()
            }
            _ => Vec::new(),
        },
        run: matches!(q.condition, Condition::HandsFreeRun { .. }).then(|| quest_run(r, g, &q.id)),
        intel: quest_intel(r, g, &q.condition),
        beat: q.beat.as_deref(),
        act: c.act_of(&q.id),
        more: c.events.iter().filter(|e| e.is_chain()).skip_while(|e| e.id != q.id).nth(1).is_some(),
        picture: q.picture.as_deref(),
    })
}

/// The side quests started, done or not, in content order.
pub(super) fn side_quests(r: &Rules, g: &GameState) -> Vec<SideQuestView> {
    content()
        .events
        .iter()
        .filter(|e| events::side_started(g, e))
        .map(|e| {
            let done = g.career.completed_quests.contains(&e.id);
            SideQuestView {
                id: &e.id,
                beat: e.beat.as_deref(),
                title: &e.title,
                goal: &e.goal,
                reward: &e.reward,
                story: panels(&e.story),
                payoff: if done { panels(&e.payoff) } else { Vec::new() },
                parent: match &e.trigger {
                    Trigger::QuestComplete { quest } => Some(quest.as_str()),
                    Trigger::Flag { beside, .. } => Some(beside.as_str()),
                    _ => None,
                },
                done,
                progress: if done { None } else { progress(events::progress(r, g, &e.condition)) },
                picture: e.picture.as_deref(),
                keep: keep::side_quest(g, e),
            }
        })
        .collect()
}

/// The acts whose opening quest is open or done.
pub(super) fn acts(g: &GameState) -> Vec<ActView> {
    content()
        .acts
        .iter()
        .filter(|a| events::quest_open_or_done(g, &a.opens_with))
        .map(|a| ActView { act: a.act, name: &a.name })
        .collect()
}

/// The quests completed in the career, by id in content order.
pub(super) fn completed_quests(g: &GameState) -> Vec<Text> {
    content().events.iter().filter(|e| g.career.completed_quests.contains(&e.id)).map(|e| e.id.as_str()).collect()
}

/// The completed quests' texts, in content order (a skipped one marked, 299). (629) A quest completed
/// or skipped though its turn never came gives no story, as it had no goal left to set up; one skipped so
/// gives no payoff either.
pub(super) fn story_list(g: &GameState) -> Vec<StoryView> {
    content()
        .events
        .iter()
        .filter(|e| g.career.completed_quests.contains(&e.id))
        .map(|e| {
            let skipped = g.career.skipped_quests.contains(&e.id);
            let unopened = g.career.unopened_quests.contains(&e.id);
            let told = |text, untold: bool| if untold { Vec::new() } else { panels(text) };
            let (opening, payoff) = (told(&e.story, unopened), told(&e.payoff, unopened && skipped));
            StoryView { skipped, story: opening, payoff, ..story(e) }
        })
        .collect()
}

fn progress(p: Option<(Fx, Fx)>) -> Option<ProgressView> {
    p.map(|(now, target)| ProgressView { now, target })
}

fn story(e: &'static Event) -> StoryView {
    StoryView {
        id: &e.id,
        title: &e.title,
        summary: &e.summary,
        goal: &e.goal,
        reward: &e.reward,
        effect: &e.effect,
        body: &e.body,
        chain: e.is_chain(),
        story: panels(&e.story),
        payoff: panels(&e.payoff),
        beat: e.beat.as_deref(),
        act: content().act_of(&e.id),
        picture: e.picture.as_deref(),
        skipped: false,
        after_scene: match &e.condition {
            crate::content::Condition::SceneCome { scene } => Some(scene),
            _ => None,
        },
        after_quest: e.after_quest.as_deref(),
        shows: None,
        quiet: false,
        day: None,
    }
}

/// (363) The last run's warnings its forced retirement left unseen (`LastRun::unseen`:
/// Running on Fumes fired on the day the cap retired it), for its summary.
pub(super) fn last_run_unseen(g: &GameState) -> Vec<StoryView> {
    let ids = g.career.last_run.as_ref().map(|l| l.unseen.as_slice()).unwrap_or_default();
    ids.iter().filter_map(|id| content().event(id)).map(story).collect()
}

/// The one-off events (not quests or side quests) fired this run, oldest first by the day
/// each fired (content order within a day).
pub(super) fn event_texts(r: &Rules, g: &GameState) -> Vec<StoryView> {
    let mut fired: Vec<(u64, &'static Event)> = content()
        .events
        .iter()
        .filter(|e| e.is_one_off() && !e.silent)
        .filter_map(|e| g.run.events.get(&e.id).map(|&day| (day, e)))
        .collect();
    // Stable: same-day events keep content order.
    fired.sort_by_key(|&(day, _)| day);
    fired
        .into_iter()
        .map(|(day, e)| StoryView {
            day: Some(day),
            shows: e.shows.as_ref().map(|s| shows(r, g, s)),
            quiet: events::told_late(g, e),
            ..story(e)
        })
        .collect()
}
