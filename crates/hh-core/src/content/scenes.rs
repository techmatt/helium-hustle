//! Act scenes (docs/rulings/story-ui.md, *Act scenes*): display only, no rule reads them.
//! A scene opens an act (Act 1's a new game, each later one at its boundary): a chain of
//! full-screen slides, then one objective modal. A slide's text is its own (`text`) or a
//! paragraph of a quest's story (`from`), so a split story keeps one text (Matt, 141); the
//! objective modal takes its summary from a quest's story paragraphs and its goal from that
//! quest's `goal`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

use super::{panels, Content};

/// A scene row of `content/scenes.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    pub id: String,
    /// The act it opens: plays once a career, when the story first reaches that act.
    pub act: u32,
    /// Its line in the Scenes list.
    pub name: String,
    pub slides: Vec<Slide>,
    pub objective: Objective,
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
    /// A card's title when it isn't its act's own ("Act 2: The Arrival" while acts.json
    /// still names Act 2 "The Swarm"); empty, a card shows "Act N: <its act's name>".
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

/// The modal that ends a scene: where things stand (paragraphs of `quest`'s story) and the
/// act's objective (`quest`'s goal).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Objective {
    pub quest: String,
    pub paragraphs: Vec<usize>,
}

/// A scene as the UI shows it: every text filled in.
#[derive(Debug, Clone, Serialize)]
pub struct SceneView {
    pub id: String,
    pub act: u32,
    pub name: String,
    /// The name of the act it opens (`content/acts.json`).
    pub act_name: String,
    pub slides: Vec<SlideView>,
    /// The objective modal: the quest's numbered title, the summary's paragraphs, its goal.
    pub quest: String,
    pub title: String,
    pub summary: Vec<String>,
    pub goal: String,
    /// The quest's picture stem, over the objective modal's text.
    pub picture: Option<String>,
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
                let q = self.event(&s.objective.quest);
                SceneView {
                    id: s.id.clone(),
                    act: s.act,
                    name: s.name.clone(),
                    act_name: self.acts.iter().find(|a| a.act == s.act).map_or(String::new(), |a| a.name.clone()),
                    slides: s
                        .slides
                        .iter()
                        .map(|l| SlideView {
                            id: l.id.clone(),
                            card: l.card,
                            image: l.image.clone(),
                            title: if l.card { self.card_title(s.act, &l.title) } else { String::new() },
                            text: match &l.from {
                                Some(p) => self.passage(&p.quest, p.paragraph).unwrap_or_default(),
                                None => l.text.clone(),
                            },
                            view: l.view,
                            pan: l.pan,
                        })
                        .collect(),
                    quest: s.objective.quest.clone(),
                    title: q.map_or(String::new(), |e| e.title.clone()),
                    summary: s
                        .objective
                        .paragraphs
                        .iter()
                        .filter_map(|&n| self.passage(&s.objective.quest, n))
                        .collect(),
                    goal: q.map_or(String::new(), |e| e.goal.clone()),
                    picture: q.and_then(|e| e.picture.clone()),
                }
            })
            .collect()
    }

    /// Scenes: ids unique (scenes and slides, a namespace of their own); one per act at
    /// most, each naming a real act and opening it with a quest of that act; a card has no
    /// text and a title only where it isn't its act's own, a slide its own text or a real story paragraph (never
    /// both); an image a plain stem; a crop's focus inside the painting and its zoom 100%
    /// or more; the objective a chain quest of the scene's act with a goal and real
    /// paragraphs.
    pub(super) fn check_scenes(&self, need: &mut dyn FnMut(bool, String)) {
        let mut ids = BTreeSet::new();
        let mut acts = BTreeSet::new();
        let stem = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
        let frame_ok = |f: &Frame| f.x <= 100 && f.y <= 100 && f.zoom >= 100;
        for s in &self.scenes {
            let w = format!("scene {:?}", s.id);
            need(ids.insert(s.id.clone()), format!("{w}: id not unique"));
            need(acts.insert(s.act), format!("{w}: another scene opens act {}", s.act));
            need(self.acts.iter().any(|a| a.act == s.act), format!("{w}: no act {}", s.act));
            need(!s.name.is_empty(), format!("{w}: no name"));
            need(!s.slides.is_empty(), format!("{w}: no slides"));
            for l in &s.slides {
                let w = format!("{w} slide {:?}", l.id);
                need(ids.insert(l.id.clone()), format!("{w}: id not unique"));
                need(stem(&l.image), format!("{w}: image is not a plain stem"));
                if l.card {
                    need(l.text.is_empty() && l.from.is_none(), format!("{w}: a card has no text"));
                    need(l.title != self.card_title(s.act, ""), format!("{w}: its title is its act's own: leave it out (one text per purpose)"));
                } else {
                    need(l.title.is_empty(), format!("{w}: only a card has a title"));
                    need(l.text.is_empty() != l.from.is_none(), format!("{w}: its own text or a story paragraph, one of them"));
                    if let Some(p) = &l.from {
                        need(self.passage(&p.quest, p.paragraph).is_some(), format!("{w}: no paragraph {} in {:?}'s story", p.paragraph, p.quest));
                    }
                }
                need(l.view.iter().chain(l.pan.iter().flatten()).all(frame_ok), format!("{w}: a crop's focus is off the painting or its zoom under 100"));
                need(l.view.is_none() || l.pan.is_none(), format!("{w}: a crop or a pan, not both"));
            }
            let o = &s.objective;
            let q = self.event(&o.quest);
            need(q.is_some_and(|e| e.is_chain() && !e.goal.is_empty()), format!("{w}: objective {:?} is not a chain quest with a goal", o.quest));
            need(self.act_of(&o.quest) == Some(s.act), format!("{w}: objective {:?} is not in act {}", o.quest, s.act));
            need(!o.paragraphs.is_empty(), format!("{w}: an objective with no summary"));
            for &n in &o.paragraphs {
                need(self.passage(&o.quest, n).is_some(), format!("{w}: no paragraph {n} in {:?}'s story", o.quest));
            }
        }
        need(acts.contains(&1), "scenes.json: no scene opens act 1".to_string());
    }
}
