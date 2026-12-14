//! Scenes (docs/rulings/story-ui.md, *Act scenes*): display only, no rule reads them.
//! An act scene opens an act (Act 1's a new game, each later one at its boundary): a chain
//! of full-screen slides, then one objective modal. A big beat (`trigger`) is a one-off
//! scene inside an act, slides only, or one normal modal (`modal`). A slide's text is its own
//! (`text`) or a paragraph of a quest's story (`from`), so a split story keeps one text
//! (Matt, 141); the objective modal takes its summary from a quest's story paragraphs (or
//! its own `text`, 258) and its goal from that quest's `goal`. When a beat plays is the web's (`story.ts` `beatPages`).

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

use super::{panels, Content};

/// A scene row of `content/scenes.json`: an act scene (`act`, `objective`) or a big beat
/// (`trigger`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    pub id: String,
    /// The act it opens: plays once a career, when the story first reaches that act.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub act: Option<u32>,
    /// A big beat's moment: plays once each time it comes (215).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trigger: Option<SceneTrigger>,
    /// A beat shown as one normal modal (its one slide's painting over its text, its name
    /// the title), not full screen.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub modal: bool,
    /// Its line in the Scenes list (a beat's) or its band's tooltip (an act scene's); a
    /// modal's title.
    pub name: String,
    pub slides: Vec<Slide>,
    /// An act scene's closing modal; a beat has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub objective: Option<Objective>,
}

/// When a big beat plays (display only: the web reads the view's calendar and falls).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "on", rename_all = "snake_case", deny_unknown_fields)]
pub enum SceneTrigger {
    /// The calendar reaches `year` in a timeline numbered within `timelines`.
    Year { year: u32, timelines: Span },
    /// Earth falls (a timeline ends with the swarm's win), the fall counted within `falls`
    /// (1: the first).
    Fall { falls: Span },
    /// A wave of the swarm's scouts comes (225), the wave counted within `waves` (1: the
    /// timeline's first) in a timeline numbered within `timelines`. `once` (357): only in the
    /// first timeline whose scouts reach `waves` (the beat plays once a career).
    Scouts {
        waves: Span,
        timelines: Span,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        once: bool,
    },
    /// Earth destroys a scout, the kill counted within `kills` (1: the timeline's first) in
    /// a timeline numbered within `timelines`.
    ScoutKills { kills: Span, timelines: Span },
    /// (306) ATLAS is met: his countdown ran out for the first time in the career (the
    /// view's `atlas` appears); his first action lands the next day.
    AtlasMet,
}

/// A range of counts from 1: `from` to `to` inclusive, open-ended without `to`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Span {
    pub from: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<u32>,
}

/// One full-screen slide: an image with a few lines in a band at its foot, or an act's
/// card (its image and title, nothing else).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slide {
    pub id: String,
    #[serde(default)]
    pub card: bool,
    /// The panel's file stem (`web/src/assets/scenes/<stem>.webp`); a missing file shows a
    /// plain dark slide.
    pub image: String,
    /// A card's title when it isn't its act's own (none does now); empty, a card shows
    /// "Act N: <its act's name>" from `content/acts.json`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    /// The slide's own text; a card has none, a slide has this or `from`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<Passage>,
    /// A crop of the painting: its focus point and zoom.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<Frame>,
    /// A slow pan from one crop to another, over the slide's time on screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pan: Option<[Frame; 2]>,
    /// Working text awaiting Matt's prose pass (never shown: story-ui.md keeps DRAFT out of
    /// content text).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub draft: bool,
}

/// A paragraph of a quest's story, counted across its panels from 0.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Passage {
    pub quest: String,
    pub paragraph: usize,
}

/// A crop: the focus point (percent of the width and height) and the zoom (percent, 100
/// the whole painting covering the screen).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Frame {
    pub x: u32,
    pub y: u32,
    pub zoom: u32,
}

/// The modal that ends a scene: where things stand (paragraphs of `quest`'s story, or its
/// own `text`, 258) and the act's objective (`quest`'s goal). A `title` replaces the
/// quest's (258: Act 2's "The Countdown").
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Objective {
    pub quest: String,
    #[serde(default)]
    pub paragraphs: Vec<usize>,
    #[serde(default)]
    pub title: String,
    /// Its own summary, paragraphs split by a blank line, in place of `paragraphs`.
    #[serde(default)]
    pub text: String,
    /// The modal shows the arrival's date as a UI line under the narrative (258, Matt's
    /// amendment 8409: narrative carries no digits).
    #[serde(default)]
    pub arrival: bool,
    /// A painting over the modal's text in place of the quest's picture: a scene panel's
    /// stem, as a slide's `image` (261: Act 2's Countdown). Empty for none.
    #[serde(default)]
    pub image: String,
}

/// A scene as the UI shows it: every text filled in.
#[derive(Debug, Clone, Serialize)]
pub struct SceneView {
    pub id: String,
    pub act: Option<u32>,
    pub trigger: Option<SceneTrigger>,
    pub modal: bool,
    pub name: String,
    /// The name of the act it opens (`content/acts.json`); empty for a beat.
    pub act_name: String,
    pub slides: Vec<SlideView>,
    /// The objective modal: the quest's numbered title, the summary's paragraphs, its goal
    /// (all empty for a beat: it has none).
    pub quest: String,
    pub title: String,
    pub summary: Vec<String>,
    pub goal: String,
    /// The quest's picture stem, over the objective modal's text.
    pub picture: Option<String>,
    /// The objective modal shows the arrival's date (`Objective::arrival`, 258).
    pub arrival: bool,
    /// The objective modal's painting, a scene panel's stem (`Objective::image`, 261), shown
    /// in place of `picture`.
    pub panel: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SlideView {
    pub id: String,
    pub card: bool,
    pub image: String,
    pub title: String,
    pub text: String,
    pub view: Option<Frame>,
    pub pan: Option<[Frame; 2]>,
}

/// A quest story's paragraphs, across its panels, in order: split at lines holding only
/// spaces or tabs, as the web's `paragraphsOf` splits a panel.
pub fn paragraphs(story: &str) -> Vec<String> {
    let mut out = Vec::new();
    for p in panels(story) {
        let mut cur: Vec<&str> = Vec::new();
        for line in p.lines().chain(std::iter::once("")) {
            if line.trim_matches([' ', '\t']).is_empty() {
                let text = cur.join("\n");
                if !text.trim().is_empty() {
                    out.push(text.trim().to_string());
                }
                cur.clear();
            } else {
                cur.push(line);
            }
        }
    }
    out
}

impl Content {
    /// A quest story's paragraph `n`, if both exist.
    fn passage(&self, quest: &str, n: usize) -> Option<String> {
        self.event(quest).and_then(|e| paragraphs(&e.story).into_iter().nth(n))
    }

    /// A card's title: its own, or "Act N: <its act's name>".
    fn card_title(&self, act: u32, own: &str) -> String {
        if !own.is_empty() {
            return own.to_string();
        }
        let name = self.acts.iter().find(|a| a.act == act).map_or("", |a| a.name.as_str());
        format!("Act {act}: {name}")
    }

    /// Every scene, texts filled in (display only).
    pub fn scenes_view(&self) -> Vec<SceneView> {
        self.scenes
            .iter()
            .map(|s| {
                let quest = s.objective.as_ref().map_or("", |o| o.quest.as_str());
                let q = self.event(quest);
                SceneView {
                    id: s.id.clone(),
                    act: s.act,
                    trigger: s.trigger.clone(),
                    modal: s.modal,
                    name: s.name.clone(),
                    act_name: self.acts.iter().find(|a| Some(a.act) == s.act).map_or(String::new(), |a| a.name.clone()),
                    slides: s
                        .slides
                        .iter()
                        .map(|l| SlideView {
                            id: l.id.clone(),
                            card: l.card,
                            image: l.image.clone(),
                            title: if l.card {
                                self.card_title(s.act.unwrap_or_default(), &l.title)
                            } else {
                                String::new()
                            },
                            text: match &l.from {
                                Some(p) => self.passage(&p.quest, p.paragraph).unwrap_or_default(),
                                None => l.text.clone(),
                            },
                            view: l.view,
                            pan: l.pan,
                        })
                        .collect(),
                    quest: quest.to_string(),
                    title: match &s.objective {
                        Some(o) if !o.title.is_empty() => o.title.clone(),
                        _ => q.map_or(String::new(), |e| e.title.clone()),
                    },
                    summary: s
                        .objective
                        .iter()
                        .flat_map(|o| {
                            if o.text.is_empty() {
                                o.paragraphs.iter().filter_map(|&n| self.passage(&o.quest, n)).collect::<Vec<_>>()
                            } else {
                                o.text.split("\n\n").map(str::to_string).collect()
                            }
                        })
                        .collect(),
                    goal: q.map_or(String::new(), |e| e.goal.clone()),
                    picture: q.and_then(|e| e.picture.clone()),
                    arrival: s.objective.as_ref().is_some_and(|o| o.arrival),
                    panel: s.objective.as_ref().map(|o| o.image.clone()).filter(|i| !i.is_empty()),
                }
            })
            .collect()
    }

    /// Scenes: ids unique (scenes and slides, a namespace of their own); each an act scene
    /// (`act` and `objective`) or a big beat (`trigger`, no objective, no card), never both;
    /// one act scene per act at most, each naming a real act and opening it with a quest of
    /// that act, Act 1's there; a trigger's span from 1 and never ending before it starts; a
    /// modal a beat of one slide; a card has no text and a title only where it isn't its
    /// act's own, a slide its own text or a real story paragraph (never both); an image a
    /// plain stem; a crop's focus inside the painting and its zoom 100% or more; the
    /// objective a chain quest of the scene's act with a goal and real paragraphs.
    pub(super) fn check_scenes(&self, need: &mut dyn FnMut(bool, String)) {
        let mut ids = BTreeSet::new();
        let mut acts = BTreeSet::new();
        let stem =
            |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
        let frame_ok = |f: &Frame| f.x <= 100 && f.y <= 100 && f.zoom >= 100;
        let span_ok = |s: &Span| s.from >= 1 && s.to.is_none_or(|t| t >= s.from);
        for s in &self.scenes {
            let w = format!("scene {:?}", s.id);
            need(ids.insert(s.id.clone()), format!("{w}: id not unique"));
            need(
                s.act.is_some() != s.trigger.is_some(),
                format!("{w}: an act scene (act) or a big beat (trigger), one of them"),
            );
            need(s.act.is_some() == s.objective.is_some(), format!("{w}: an act scene has an objective, a beat none"));
            if let Some(act) = s.act {
                need(acts.insert(act), format!("{w}: another scene opens act {act}"));
                need(self.acts.iter().any(|a| a.act == act), format!("{w}: no act {act}"));
            }
            match &s.trigger {
                Some(SceneTrigger::Year { year, timelines }) => {
                    need(
                        *year > 0 && span_ok(timelines),
                        format!("{w}: a year trigger needs a year and timelines from 1, `to` not before `from`"),
                    );
                }
                Some(SceneTrigger::Fall { falls }) => {
                    need(span_ok(falls), format!("{w}: a fall trigger's falls run from 1, `to` not before `from`"))
                }
                Some(SceneTrigger::Scouts { waves, timelines, .. }) => {
                    need(
                        span_ok(waves) && span_ok(timelines),
                        format!("{w}: a scouts trigger's waves and timelines run from 1, `to` not before `from`"),
                    );
                }
                Some(SceneTrigger::ScoutKills { kills, timelines }) => {
                    need(
                        span_ok(kills) && span_ok(timelines),
                        format!("{w}: a scout kills trigger's kills and timelines run from 1, `to` not before `from`"),
                    );
                }
                Some(SceneTrigger::AtlasMet) | None => {}
            }
            need(
                !s.modal || (s.trigger.is_some() && s.slides.len() == 1),
                format!("{w}: a modal is a beat of one slide"),
            );
            need(!s.name.is_empty(), format!("{w}: no name"));
            need(!s.slides.is_empty(), format!("{w}: no slides"));
            for l in &s.slides {
                let w = format!("{w} slide {:?}", l.id);
                need(ids.insert(l.id.clone()), format!("{w}: id not unique"));
                need(stem(&l.image), format!("{w}: image is not a plain stem"));
                if l.card {
                    need(s.act.is_some(), format!("{w}: only an act scene has a card"));
                    need(l.text.is_empty() && l.from.is_none(), format!("{w}: a card has no text"));
                    need(
                        l.title != self.card_title(s.act.unwrap_or_default(), ""),
                        format!("{w}: its title is its act's own: leave it out (one text per purpose)"),
                    );
                } else {
                    need(l.title.is_empty(), format!("{w}: only a card has a title"));
                    need(
                        l.text.is_empty() != l.from.is_none(),
                        format!("{w}: its own text or a story paragraph, one of them"),
                    );
                    if let Some(p) = &l.from {
                        need(
                            self.passage(&p.quest, p.paragraph).is_some(),
                            format!("{w}: no paragraph {} in {:?}'s story", p.paragraph, p.quest),
                        );
                    }
                }
                need(
                    l.view.iter().chain(l.pan.iter().flatten()).all(frame_ok),
                    format!("{w}: a crop's focus is off the painting or its zoom under 100"),
                );
                need(l.view.is_none() || l.pan.is_none(), format!("{w}: a crop or a pan, not both"));
            }
            let (Some(o), Some(act)) = (&s.objective, s.act) else { continue };
            let q = self.event(&o.quest);
            need(
                q.is_some_and(|e| e.is_chain() && !e.goal.is_empty()),
                format!("{w}: objective {:?} is not a chain quest with a goal", o.quest),
            );
            need(self.act_of(&o.quest) == Some(act), format!("{w}: objective {:?} is not in act {act}", o.quest));
            need(
                o.paragraphs.is_empty() != o.text.is_empty(),
                format!("{w}: an objective's summary is its quest's paragraphs or its own text, one of them"),
            );
            need(o.image.is_empty() || stem(&o.image), format!("{w}: objective image is not a plain stem"));
            for &n in &o.paragraphs {
                need(self.passage(&o.quest, n).is_some(), format!("{w}: no paragraph {n} in {:?}'s story", o.quest));
            }
        }
        need(acts.contains(&1), "scenes.json: no scene opens act 1".to_string());
    }
}
